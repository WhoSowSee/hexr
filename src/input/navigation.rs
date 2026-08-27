impl InputState {
    fn enter_command_mode(&mut self) {
        self.old_mode = self.mode;
        self.mode = Mode::Command;
    }

    fn enter_search_mode(&mut self) {
        self.old_mode = self.mode;
        self.mode = Mode::Search;
    }

    fn do_search_cont(&mut self, view: &mut View, blob: &Blob, dir: isize) {
        let blen = blob.len();
        if blen == 0 || self.search_needle.is_empty() {
            return;
        }
        let cur = if dir > 0 {
            min(self.cur, blen - 1)
        } else {
            self.cur
        };
        let start = if dir > 0 {
            (cur + 1) % blen
        } else {
            cur.checked_sub(1).unwrap_or(blen - 1)
        };

        let Some(pos) = blob.search(&self.search_needle, start, dir) else {
            return;
        };
        view.dirty_at(self.cur);
        self.cur = pos;
        view.dirty_at(self.cur);
        view.adjust(blob, self);
    }

    fn do_inc_dec(&self, view: &mut View, blob: &mut Blob, diff: u8) {
        if self.mode != Mode::Input || self.cur >= blob.len() {
            return;
        }
        let byte = blob.at(self.cur).wrapping_add(diff);
        blob.replace(self.cur, &[byte], true);
        view.dirty_at(self.cur);
    }

    fn do_home_end(&mut self, view: &mut View, blob: &Blob, soft: usize, hard: usize) {
        debug_assert!(soft <= self.cur_bound(blob));
        debug_assert!(hard <= self.cur_bound(blob));

        self.reset_soft();
        view.dirty_at(self.cur);
        self.cur = if self.cur == soft { hard } else { soft };
        view.dirty_at(self.cur);
        if self.mode == Mode::Select {
            view.dirty_from(0);
        }
        view.adjust(blob, self);
    }

    fn do_screen_or_file_end(&mut self, view: &mut View, blob: &Blob) {
        let soft = min(
            view.start + view.rows * view.cols - 1,
            self.cur_bound(blob) - 1,
        );
        self.do_home_end(view, blob, soft, self.cur_bound(blob) - 1);
    }

    fn do_pgup_pgdown(
        &mut self,
        view: &mut View,
        blob: &Blob,
        movement: fn(usize, usize, usize, usize) -> usize,
    ) {
        let prev_start = view.start;
        let prev_cur = self.cur;

        self.reset_soft();
        self.cur = movement(self.cur, view.rows, view.cols, self.cur_bound(blob));
        view.start = movement(view.start, view.rows, view.cols, self.cur_bound(blob));
        if prev_start != view.start {
            view.dirty_from(0);
        } else if prev_cur != self.cur {
            view.dirty_at(prev_cur);
            view.dirty_at(self.cur);
        }
        view.adjust(blob, self);
    }
}
