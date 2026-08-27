impl InputState {
    fn handle_vim_key(
        &mut self,
        blob: &mut Blob,
        view: &mut View,
        quit: &mut bool,
        key: Key,
    ) -> Option<InputOutcome> {
        match key {
            Key::Esc => self.reset_hard(view, blob),
            Key::Char('x') => {
                self.do_delete(view, blob, false);
            }
            Key::Char('q') => Self::do_quit(view, blob, quit, false),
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
                let offset = self.do_paste(view, blob);
                self.cur_move_rel(view, blob, CurMoveDirection::Right, offset, 1);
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
                let offset = (self.cur - view.start) % view.cols;
                self.cur_move_rel(view, blob, CurMoveDirection::Left, offset, 1);
            }
            Key::Char('$') => {
                let offset = view.cols - 1 - (self.cur - view.start) % view.cols;
                self.cur_move_rel(view, blob, CurMoveDirection::Right, offset, 1);
            }
            Key::Char('g') => {
                self.do_home_end(view, blob, min(view.start, self.cur_bound(blob) - 1), 0);
            }
            Key::Char('G') => self.do_screen_or_file_end(view, blob),
            Key::Ctrl('w') => {
                self.do_pgup_pgdown(view, blob, Self::sat_sub_step);
            }
            Key::Ctrl('e') => {
                self.do_pgup_pgdown(view, blob, Self::sat_add_step);
            }
            Key::Char('[') => view.set_cols(true, -1, blob, self),
            Key::Char(']') => view.set_cols(true, 1, blob, self),
            Key::Ctrl('z') => return Some(InputOutcome::Suspend),
            _ => return None,
        }

        Some(InputOutcome::Continue)
    }
}
