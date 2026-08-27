impl InputState {
    fn do_quit(view: &mut View, blob: &Blob, quit: &mut bool, force: bool) {
        if force || blob.is_saved() {
            *quit = true;
        } else {
            view.error("Unsaved changes! use :q! if you are sure");
        }
    }

    fn do_quit_standard_confirm<F>(
        view: &mut View,
        blob: &mut Blob,
        quit: &mut bool,
        read_key: &mut F,
    ) -> io::Result<()>
    where
        F: FnMut() -> io::Result<Option<Key>>,
    {
        if blob.is_saved() {
            *quit = true;
            return Ok(());
        }

        let prompt = quit_confirm_prompt(blob.filename.as_deref());
        view.message(&prompt, Some(view.theme.yellow));

        loop {
            let Some(key) = read_key()? else {
                continue;
            };

            match key {
                Key::Char('y') | Key::Char('Y') => {
                    if blob.filename.is_none() {
                        let filename = Self::prompt_save_as_filename(view, read_key)?;
                        let Some(filename) = filename else {
                            return Ok(());
                        };
                        if Self::do_save(view, blob, Some(&filename)) {
                            *quit = true;
                        }
                    } else if Self::do_save(view, blob, None) {
                        *quit = true;
                    }
                    return Ok(());
                }
                Key::Char('n') | Key::Char('N') => {
                    *quit = true;
                    return Ok(());
                }
                Key::Esc => {
                    view.clear_status_line();
                    view.dirty_from(0);
                    return Ok(());
                }
                _ => {}
            }
        }
    }

    fn do_save(view: &mut View, blob: &mut Blob, filename: Option<&str>) -> bool {
        match blob.save(filename) {
            Ok(()) => true,
            Err(BlobSaveError::Filename) => {
                view.error("Can't save: no filename");
                false
            }
            Err(BlobSaveError::Nonexistent) => {
                view.error("Can't save: nonexistent path");
                false
            }
            Err(BlobSaveError::Permissions) => {
                view.error("Can't save: insufficient permissions");
                false
            }
            #[cfg(unix)]
            Err(BlobSaveError::Busy) => {
                view.error("Can't save: file is busy");
                false
            }
            Err(BlobSaveError::Io) => {
                view.error("Can't save: unknown error");
                false
            }
        }
    }

    fn restore_history_position(&mut self, view: &mut View, blob: &Blob, pos: Option<usize>) {
        let Some(pos) = pos else {
            return;
        };
        self.cur = pos;
        view.recompute(false, blob, self);
        self.cur_adjust(view, blob);
        self.reset_insert_mode_if_buffer_emptied(view, blob);
        view.adjust(blob, self);
        view.dirty_from(0);
    }

    fn do_undo(&mut self, view: &mut View, blob: &mut Blob) {
        if self.mode == Mode::Input {
            let pos = blob.undo();
            self.restore_history_position(view, blob, pos);
        }
    }

    fn do_redo(&mut self, view: &mut View, blob: &mut Blob) {
        if self.mode == Mode::Input {
            let pos = blob.redo();
            self.restore_history_position(view, blob, pos);
        }
    }

    fn do_show_status(&self, view: &mut View, blob: &Blob) {
        let name = blob.filename.as_deref().unwrap_or("[no name]");
        let storage = if blob.is_fixed_size() {
            "[fixed]"
        } else {
            ""
        };
        let saved = if blob.is_saved() {
            "[saved]"
        } else {
            "[modified]"
        };
        let percent = if blob.is_empty() {
            100
        } else {
            ((self.cur + 1) * 100) / blob.len()
        };
        let msg = format!(
            "\"{name}\" {storage}{saved} {}/{} bytes --{percent}%--",
            self.cur,
            blob.len()
        );
        view.message(&msg, None);
    }
}
