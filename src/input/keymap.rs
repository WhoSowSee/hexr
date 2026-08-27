impl InputState {
    fn clear_status_if_needed(view: &mut View) {
        if view.has_status_line() {
            view.clear_status_line();
            view.dirty_from(0);
        }
    }

    fn handle_shortcuts_overlay_key(&self, view: &mut View, key: Key) -> bool {
        match key {
            Key::Up => {
                let _ = view.scroll_shortcuts_by(self, -1);
                true
            }
            Key::Down => {
                let _ = view.scroll_shortcuts_by(self, 1);
                true
            }
            Key::PgUp => {
                let _ = view.scroll_shortcuts_page(self, -1);
                true
            }
            Key::PgDown => {
                let _ = view.scroll_shortcuts_page(self, 1);
                true
            }
            Key::Home => {
                let _ = view.scroll_shortcuts_to_top();
                true
            }
            Key::End => {
                let _ = view.scroll_shortcuts_to_bottom(self);
                true
            }
            Key::Char('k') if self.key_bindings == KeyBindings::Vim => {
                let _ = view.scroll_shortcuts_by(self, -1);
                true
            }
            Key::Char('j') if self.key_bindings == KeyBindings::Vim => {
                let _ = view.scroll_shortcuts_by(self, 1);
                true
            }
            Key::Ctrl('w') if self.key_bindings == KeyBindings::Vim => {
                let _ = view.scroll_shortcuts_page(self, -1);
                true
            }
            Key::Ctrl('e') if self.key_bindings == KeyBindings::Vim => {
                let _ = view.scroll_shortcuts_page(self, 1);
                true
            }
            Key::Char('g') if self.key_bindings == KeyBindings::Vim => {
                let _ = view.scroll_shortcuts_to_top();
                true
            }
            Key::Char('G') if self.key_bindings == KeyBindings::Vim => {
                let _ = view.scroll_shortcuts_to_bottom(self);
                true
            }
            _ => false,
        }
    }

    pub(crate) fn get<F>(
        &mut self,
        blob: &mut Blob,
        view: &mut View,
        quit: &mut bool,
        read_key: &mut F,
    ) -> io::Result<InputOutcome>
    where
        F: FnMut() -> io::Result<Option<Key>>,
    {
        if matches!(self.mode, Mode::Command | Mode::Search) {
            view.clear_status_line();

            let prefix = if self.mode == Mode::Command { ':' } else { '/' };
            let line = Self::get_line(prefix, "", view.theme.yellow, view.theme.normal, read_key)?;
            view.clear_status_line();
            if let Some(line) = line {
                match self.mode {
                    Mode::Command => self.input_cmd(view, blob, &line, quit, read_key)?,
                    Mode::Search => self.input_search(view, blob, &line),
                    _ => unreachable!(),
                }
            }
            self.mode = self.old_mode;
            view.dirty_from(0);
            return Ok(InputOutcome::Continue);
        }

        debug_assert!(matches!(self.mode, Mode::Input | Mode::Select));

        let Some(k) = read_key()? else {
            return Ok(InputOutcome::Continue);
        };

        if matches!(k, Key::Char('~')) {
            Self::clear_status_if_needed(view);
            view.toggle_shortcuts();
            view.dirty_from(0);
            return Ok(InputOutcome::Continue);
        }

        if view.has_shortcuts_overlay() {
            if self.handle_shortcuts_overlay_key(view, k) {
                return Ok(InputOutcome::Continue);
            }

            view.hide_shortcuts();
            view.dirty_from(0);
            if matches!(k, Key::Esc) {
                return Ok(InputOutcome::Continue);
            }
        }

        Self::clear_status_if_needed(view);

        if self.key_bindings == KeyBindings::Standard
            && matches!(k, Key::Char('q') | Key::Ctrl('q'))
        {
            Self::do_quit_standard_confirm(view, blob, quit, read_key)?;
            return Ok(InputOutcome::Continue);
        }

        if self.key_bindings == KeyBindings::Vim
            && let Some(outcome) = self.handle_vim_key(blob, view, quit, k)
        {
            return Ok(outcome);
        }

        if self.mode == Mode::Input {
            if self.mode_ascii
                && let Key::Char(c) = k
                && is_printable_ascii(c)
            {
                if blob.is_empty() {
                    self.mode_insert = true;
                }

                let b = c as u8;
                if self.mode_insert {
                    blob.insert(self.cur, &[b], true);
                    view.recompute(false, blob, self);
                    view.dirty_from(self.cur);
                } else {
                    blob.replace(self.cur, &[b], true);
                    view.dirty_at(self.cur);
                }
                self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
                return Ok(InputOutcome::Continue);
            }

            if let Key::Char(c @ ('0'..='9' | 'a'..='f')) = k {
                if blob.is_empty() {
                    self.mode_insert = true;
                }

                let nibble = if c <= '9' {
                    c as u8 - b'0'
                } else {
                    c as u8 - b'a' + 10
                };

                if self.mode_insert {
                    if !self.low_nibble {
                        self.cur_val = 0;
                    }
                    self.low_nibble = !self.low_nibble;
                    self.cur_val |= nibble << (4 * self.low_nibble as u8);
                    if self.low_nibble {
                        blob.insert(self.cur, &[self.cur_val], true);
                        view.recompute(false, blob, self);
                        view.dirty_from(self.cur);
                    } else {
                        blob.replace(self.cur, &[self.cur_val], true);
                        view.dirty_at(self.cur);
                        self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
                        return Ok(InputOutcome::Continue);
                    }
                } else {
                    self.cur_val = if self.cur < blob.len() {
                        blob.at(self.cur)
                    } else {
                        0
                    };
                    self.cur_val &= 0x0f << (4 * self.low_nibble as u8);
                    self.low_nibble = !self.low_nibble;
                    self.cur_val |= nibble << (4 * self.low_nibble as u8);
                    blob.replace(self.cur, &[self.cur_val], true);
                    view.dirty_at(self.cur);
                    if !self.low_nibble {
                        self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
                        return Ok(InputOutcome::Continue);
                    }
                }
                view.adjust(blob, self);
                return Ok(InputOutcome::Continue);
            }
        }

        if self.key_bindings == KeyBindings::Standard && matches!(k, Key::Ctrl('s')) {
            let _ = Self::do_save_with_prompt(view, blob, None, read_key)?;
            return Ok(InputOutcome::Continue);
        }

        if matches!(k, Key::Backspace | Key::Delete) {
            self.do_delete(view, blob, matches!(k, Key::Backspace));
            return Ok(InputOutcome::Continue);
        }

        match self.key_bindings {
            KeyBindings::Standard => Ok(self.handle_standard_key(blob, view, k)),
            KeyBindings::Vim => Ok(InputOutcome::Continue),
        }
    }
}

include!("keymap/standard.rs");
include!("keymap/vim.rs");
