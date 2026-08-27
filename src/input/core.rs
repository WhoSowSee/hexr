impl InputState {
    pub(crate) fn with_key_bindings(key_bindings: KeyBindings) -> Self {
        Self {
            key_bindings,
            ..Self::default()
        }
    }

    fn reset_soft(&mut self) {
        self.low_nibble = false;
        self.cur_val = 0;
    }

    fn cur_bound(&self, blob: &Blob) -> usize {
        let mut bound = blob.len();
        if bound == 0 || (self.mode == Mode::Input && self.mode_insert) {
            bound += 1;
        }
        debug_assert!(bound >= 1);
        bound
    }

    fn sat_sub_step(x: usize, y: usize, z: usize, _: usize) -> usize {
        debug_assert!(z > 0);
        if x >= y * z {
            x - y * z
        } else {
            x % z
        }
    }

    fn sat_add_step(x: usize, y: usize, z: usize, bound: usize) -> usize {
        debug_assert!(z > 0);
        debug_assert!(x < bound);
        if x + y * z < bound {
            x + y * z
        } else {
            bound - 1 - (bound - 1 - x) % z
        }
    }

    fn cur_move_rel(
        &mut self,
        view: &mut View,
        blob: &Blob,
        dir: CurMoveDirection,
        off: usize,
        step: usize,
    ) {
        debug_assert!(self.cur <= self.cur_bound(blob));

        self.reset_soft();
        view.dirty_at(self.cur);
        self.cur = match dir {
            CurMoveDirection::Left => Self::sat_sub_step(self.cur, off, step, self.cur_bound(blob)),
            CurMoveDirection::Right => {
                Self::sat_add_step(self.cur, off, step, self.cur_bound(blob))
            }
        };
        debug_assert!(self.cur < self.cur_bound(blob));
        view.dirty_at(self.cur);
        view.adjust(blob, self);
    }

    fn cur_adjust(&mut self, view: &mut View, blob: &Blob) {
        self.reset_soft();
        let bound = self.cur_bound(blob);
        if self.cur >= bound {
            view.dirty_at(self.cur);
            self.cur = bound - 1;
            view.dirty_at(self.cur);
            view.adjust(blob, self);
        }
    }

    fn toggle_mode_select(&mut self, view: &mut View, blob: &Blob) {
        match self.mode {
            Mode::Input => {
                if blob.is_empty() {
                    return;
                }
                self.mode = Mode::Select;
                view.dirty_at(self.cur);
                if self.cur >= blob.len() {
                    self.cur -= 1;
                }
                self.sel = self.cur;
                view.dirty_at(self.cur);
            }
            Mode::Select => {
                self.mode = Mode::Input;
                view.dirty_from_to(self.sel, self.cur + 1);
                view.dirty_from_to(self.cur, self.sel + 1);
            }
            _ => unreachable!(),
        }
    }

    fn reset_hard(&mut self, view: &mut View, blob: &Blob) {
        if self.mode == Mode::Select {
            self.toggle_mode_select(view, blob);
        }
        self.reset_soft();
        self.cur_adjust(view, blob);
        view.dirty_at(self.cur);
    }

    fn toggle_mode_insert(&mut self, view: &mut View, blob: &Blob) {
        if !blob.can_resize() {
            view.error("Can't insert: file has fixed size");
            return;
        }
        if self.mode != Mode::Input {
            return;
        }
        self.mode_insert = !self.mode_insert;
        self.cur_adjust(view, blob);
        view.dirty_at(self.cur);
    }

    fn toggle_mode_ascii(&mut self, view: &mut View) {
        if self.mode != Mode::Input {
            return;
        }
        self.mode_ascii = !self.mode_ascii;
        view.dirty_at(self.cur);
    }

    fn reset_insert_mode_if_buffer_emptied(&mut self, view: &mut View, blob: &Blob) {
        if !blob.is_empty() || !self.mode_insert {
            return;
        }
        self.reset_soft();
        self.mode_insert = false;
        view.dirty_at(self.cur);
    }

    fn do_yank(&mut self, view: &mut View, blob: &mut Blob) {
        match self.mode {
            Mode::Input => {
                self.sel = self.cur;
                self.mode = Mode::Select;
            }
            Mode::Select => {}
            _ => unreachable!(),
        }
        blob.yank(min(self.sel, self.cur), self.sel.abs_diff(self.cur) + 1);
        self.toggle_mode_select(view, blob);
    }

    fn do_paste(&mut self, view: &mut View, blob: &mut Blob) -> usize {
        if self.mode != Mode::Input {
            return 0;
        }
        view.adjust(blob, self);
        self.reset_soft();
        let ty = if self.mode_insert {
            ChangeType::Insert
        } else {
            ChangeType::Replace
        };
        let retval = blob.paste(self.cur, ty);
        view.recompute(false, blob, self);
        if self.mode_insert {
            view.dirty_from(self.cur);
        } else {
            view.dirty_from_to(self.cur, self.cur + blob.clipboard.len());
        }
        retval
    }

    fn do_delete(&mut self, view: &mut View, blob: &mut Blob, back: bool) -> bool {
        if !blob.can_resize() {
            view.error("Can't delete: file has fixed size");
            return false;
        }
        if blob.is_empty() {
            return false;
        }

        if back && self.mode != Mode::Select {
            if self.cur == 0 {
                return false;
            }
            self.cur_move_rel(view, blob, CurMoveDirection::Left, 1, 1);
        }

        match self.mode {
            Mode::Input => {
                if self.cur >= blob.len() {
                    return false;
                }
                self.mode = Mode::Select;
                self.cur_adjust(view, blob);
                self.sel = self.cur;
            }
            Mode::Select => {}
            _ => unreachable!(),
        }

        self.reset_soft();
        self.do_yank(view, blob);
        if self.cur > self.sel {
            std::mem::swap(&mut self.cur, &mut self.sel);
        }

        blob.delete(self.cur, self.sel - self.cur + 1, true);
        view.recompute(false, blob, self);
        self.cur_adjust(view, blob);
        self.reset_insert_mode_if_buffer_emptied(view, blob);
        view.dirty_from(self.cur);
        view.adjust(blob, self);
        true
    }
}
