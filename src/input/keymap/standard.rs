impl InputState {
    fn handle_standard_key(
        &mut self,
        blob: &mut Blob,
        view: &mut View,
        key: Key,
    ) -> InputOutcome {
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
            Key::Ctrl('e') => self.do_screen_or_file_end(view, blob),
            Key::Ctrl('k') => {
                self.do_pgup_pgdown(view, blob, Self::sat_sub_step);
            }
            Key::Ctrl('j') => {
                self.do_pgup_pgdown(view, blob, Self::sat_add_step);
            }
            Key::Tab => self.toggle_mode_ascii(view),
            Key::Char(':') => self.enter_command_mode(),
            Key::Char('/') | Key::Ctrl('f') => self.enter_search_mode(),
            Key::Char('n') => self.do_search_cont(view, blob, 1),
            Key::Char('N') => self.do_search_cont(view, blob, -1),
            Key::Char('[') => view.set_cols(true, -1, blob, self),
            Key::Char(']') => view.set_cols(true, 1, blob, self),
            Key::Ctrl('z') => self.do_undo(view, blob),
            Key::Ctrl('y') => self.do_redo(view, blob),
            Key::Ctrl('c') => self.do_yank(view, blob),
            Key::Ctrl('x') | Key::Ctrl('d') => {
                self.do_delete(view, blob, false);
            }
            Key::Ctrl('v') => {
                self.do_paste(view, blob);
            }
            Key::Ctrl('p') => {
                let offset = self.do_paste(view, blob);
                self.cur_move_rel(view, blob, CurMoveDirection::Right, offset, 1);
            }
            Key::Ctrl('n') => self.toggle_mode_insert(view, blob),
            Key::Ctrl('t') => self.toggle_mode_select(view, blob),
            Key::Ctrl('a') => self.do_select_all(view, blob),
            Key::Ctrl('g') => self.do_show_status(view, blob),
            Key::Ctrl('l') => view.dirty_from(0),
            Key::Char('+') => self.do_inc_dec(view, blob, 1),
            Key::Char('-') => self.do_inc_dec(view, blob, 0xff),
            Key::Ctrl('o') => return InputOutcome::Suspend,
            _ => {}
        }

        InputOutcome::Continue
    }
}
