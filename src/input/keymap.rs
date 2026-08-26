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

    fn handle_standard_key(
        &mut self,
        blob: &mut Blob,
        view: &mut View,
        _quit: &mut bool,
        key: Key,
    ) -> io::Result<InputOutcome> {
        match key {
            Key::Esc => self.reset_hard(view, blob),
            Key::Down => {
                self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, view.cols);
            }
            Key::Up => {
                self.cur_move_rel(view, blob, CurMoveDirection::Left, 1, view.cols);
            }
            Key::Right => {
                self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
            }
            Key::Left => {
                self.cur_move_rel(view, blob, CurMoveDirection::Left, 1, 1);
            }
            Key::Ctrl('w') => {
                self.do_home_end(view, blob, min(view.start, self.cur_bound(blob) - 1), 0);
            }
            Key::Ctrl('e') => {
                let soft = min(
                    view.start + view.rows * view.cols - 1,
                    self.cur_bound(blob) - 1,
                );
                self.do_home_end(view, blob, soft, self.cur_bound(blob) - 1);
            }
            Key::Ctrl('k') => {
                self.do_pgup_pgdown(view, blob, Self::sat_sub_step);
            }
            Key::Ctrl('j') => {
                self.do_pgup_pgdown(view, blob, Self::sat_add_step);
            }
            Key::Tab => self.toggle_mode_ascii(view),
            Key::Char(':') => self.enter_command_mode(),
            Key::Char('/') => self.enter_search_mode(),
            Key::Char('n') => self.do_search_cont(view, blob, 1),
            Key::Char('N') => self.do_search_cont(view, blob, -1),
            Key::Char('[') => {
                view.set_cols(true, -1, blob, self);
            }
            Key::Char(']') => {
                view.set_cols(true, 1, blob, self);
            }
            Key::Ctrl('f') => {
                self.enter_search_mode();
            }
            Key::Ctrl('z') => {
                self.do_undo(view, blob);
            }
            Key::Ctrl('y') => {
                self.do_redo(view, blob);
            }
            Key::Ctrl('c') => {
                self.do_yank(view, blob);
            }
            Key::Ctrl('x') => {
                self.do_delete(view, blob, false);
            }
            Key::Ctrl('d') => {
                self.do_delete(view, blob, false);
            }
            Key::Ctrl('v') => {
                self.do_paste(view, blob);
            }
            Key::Ctrl('p') => {
                let off = self.do_paste(view, blob);
                self.cur_move_rel(view, blob, CurMoveDirection::Right, off, 1);
            }
            Key::Ctrl('n') => self.toggle_mode_insert(view, blob),
            Key::Ctrl('t') => {
                self.toggle_mode_select(view, blob);
            }
            Key::Ctrl('a') => {
                self.do_select_all(view, blob);
            }
            Key::Ctrl('g') => {
                self.do_show_status(view, blob);
            }
            Key::Ctrl('l') => {
                view.dirty_from(0);
            }
            Key::Char('+') => {
                self.do_inc_dec(view, blob, 1);
            }
            Key::Char('-') => {
                self.do_inc_dec(view, blob, 0xff);
            }
            Key::Ctrl('o') => return Ok(InputOutcome::Suspend),
            _ => {}
        }

        Ok(InputOutcome::Continue)
    }

    fn handle_vim_key(
        &mut self,
        blob: &mut Blob,
        view: &mut View,
        quit: &mut bool,
        key: Key,
    ) -> io::Result<Option<InputOutcome>> {
        match key {
            Key::Esc => self.reset_hard(view, blob),
            Key::Char('x') => {
                self.do_delete(view, blob, false);
            }
            Key::Char('q') => self.do_quit(view, blob, quit, false),
            Key::Char('v') => self.toggle_mode_select(view, blob),
            Key::Char('y') => self.do_yank(view, blob),
            Key::Char('s') => {
                if self.mode == Mode::Select && self.cur > self.sel {
                    std::mem::swap(&mut self.sel, &mut self.cur);
                }
                if self.do_delete(view, blob, false) && !self.mode_insert {
                    self.toggle_mode_insert(view, blob);
                }
            }
            Key::Char('p') => {
                self.do_paste(view, blob);
            }
            Key::Char('P') => {
                let off = self.do_paste(view, blob);
                self.cur_move_rel(view, blob, CurMoveDirection::Right, off, 1);
            }
            Key::Char('i') => self.toggle_mode_insert(view, blob),
            Key::Char('u') => self.do_undo(view, blob),
            Key::Char('r') => self.do_redo(view, blob),
            Key::Char('t') => self.toggle_mode_ascii(view),
            Key::Ctrl('g') => self.do_show_status(view, blob),
            Key::Ctrl('l') => view.dirty_from(0),
            Key::Char(':') => self.enter_command_mode(),
            Key::Char('/') => self.enter_search_mode(),
            Key::Char('n') => self.do_search_cont(view, blob, 1),
            Key::Char('N') => self.do_search_cont(view, blob, -1),
            Key::Ctrl('a') => self.do_inc_dec(view, blob, 1),
            Key::Ctrl('d') => self.do_inc_dec(view, blob, 0xff),
            Key::Char('j') | Key::Down => {
                self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, view.cols);
            }
            Key::Char('k') | Key::Up => {
                self.cur_move_rel(view, blob, CurMoveDirection::Left, 1, view.cols);
            }
            Key::Char('l') | Key::Right => {
                self.cur_move_rel(view, blob, CurMoveDirection::Right, 1, 1);
            }
            Key::Char('h') | Key::Left => {
                self.cur_move_rel(view, blob, CurMoveDirection::Left, 1, 1);
            }
            Key::Char('^') => {
                let off = (self.cur - view.start) % view.cols;
                self.cur_move_rel(view, blob, CurMoveDirection::Left, off, 1);
            }
            Key::Char('$') => {
                let off = view.cols - 1 - (self.cur - view.start) % view.cols;
                self.cur_move_rel(view, blob, CurMoveDirection::Right, off, 1);
            }
            Key::Char('g') => {
                self.do_home_end(view, blob, min(view.start, self.cur_bound(blob) - 1), 0);
            }
            Key::Char('G') => {
                let soft = min(
                    view.start + view.rows * view.cols - 1,
                    self.cur_bound(blob) - 1,
                );
                self.do_home_end(view, blob, soft, self.cur_bound(blob) - 1);
            }
            Key::Ctrl('w') => {
                self.do_pgup_pgdown(view, blob, Self::sat_sub_step);
            }
            Key::Ctrl('e') => {
                self.do_pgup_pgdown(view, blob, Self::sat_add_step);
            }
            Key::Char('[') => {
                view.set_cols(true, -1, blob, self);
            }
            Key::Char(']') => {
                view.set_cols(true, 1, blob, self);
            }
            Key::Ctrl('z') => return Ok(Some(InputOutcome::Suspend)),
            _ => return Ok(None),
        }

        Ok(Some(InputOutcome::Continue))
    }

    pub fn get<F>(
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
            let line = self.get_line(prefix, "", view.theme.yellow, view.theme.normal, read_key)?;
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
            self.do_quit_standard_confirm(view, blob, quit, read_key)?;
            return Ok(InputOutcome::Continue);
        }

        if self.key_bindings == KeyBindings::Vim
            && let Some(outcome) = self.handle_vim_key(blob, view, quit, k)?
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
            let _ = self.do_save_with_prompt(view, blob, None, read_key)?;
            return Ok(InputOutcome::Continue);
        }

        if matches!(k, Key::Backspace | Key::Delete) {
            self.do_delete(view, blob, matches!(k, Key::Backspace));
            return Ok(InputOutcome::Continue);
        }

        match self.key_bindings {
            KeyBindings::Standard => self.handle_standard_key(blob, view, quit, k),
            KeyBindings::Vim => Ok(InputOutcome::Continue),
        }
    }
}
