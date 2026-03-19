impl InputState {
    pub fn with_key_bindings(key_bindings: KeyBindings) -> Self {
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
        if x >= y * z { x - y * z } else { x % z }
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
        if !blob.can_move() {
            view.error("Can't insert: file is memory-mapped");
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
        blob.yank(min(self.sel, self.cur), absdiff(self.sel, self.cur) + 1);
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
        if !blob.can_move() {
            view.error("Can't delete: file is memory-mapped");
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

    fn do_quit(&self, view: &mut View, blob: &Blob, quit: &mut bool, force: bool) {
        if force || blob.is_saved() {
            *quit = true;
        } else {
            view.error("Unsaved changes! use :q! if you are sure");
        }
    }

    fn do_quit_standard_confirm<F>(
        &mut self,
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
                        let filename = self.prompt_save_as_filename(view, read_key)?;
                        let Some(filename) = filename else {
                            return Ok(());
                        };
                        if self.do_save(view, blob, Some(&filename)) {
                            *quit = true;
                        }
                    } else if self.do_save(view, blob, None) {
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

    fn do_save(&mut self, view: &mut View, blob: &mut Blob, filename: Option<&str>) -> bool {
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

    fn do_undo(&mut self, view: &mut View, blob: &mut Blob) {
        if self.mode != Mode::Input {
            return;
        }
        if let Some(pos) = blob.undo() {
            self.cur = pos;
            view.recompute(false, blob, self);
            self.cur_adjust(view, blob);
            self.reset_insert_mode_if_buffer_emptied(view, blob);
            view.adjust(blob, self);
            view.dirty_from(0);
        }
    }

    fn do_redo(&mut self, view: &mut View, blob: &mut Blob) {
        if self.mode != Mode::Input {
            return;
        }
        if let Some(pos) = blob.redo() {
            self.cur = pos;
            view.recompute(false, blob, self);
            self.cur_adjust(view, blob);
            self.reset_insert_mode_if_buffer_emptied(view, blob);
            view.adjust(blob, self);
            view.dirty_from(0);
        }
    }

    fn do_show_status(&mut self, view: &mut View, blob: &Blob) {
        let name = blob.filename.as_deref().unwrap_or("[no name]");
        let alloc = if blob.alloc == BlobAlloc::Mmap {
            "[mmap]"
        } else {
            ""
        };
        let saved = if !blob.is_saved() {
            "[modified]"
        } else {
            "[saved]"
        };
        let percent = if blob.is_empty() {
            100
        } else {
            ((self.cur + 1) * 100) / blob.len()
        };
        let msg = format!(
            "\"{name}\" {alloc}{saved} {}/{} bytes --{percent}%--",
            self.cur,
            blob.len()
        );
        view.message(&msg, None);
    }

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
        if blen == 0 || self.search_len == 0 {
            return;
        }
        let cur = if dir > 0 {
            min(self.cur, blen - 1)
        } else {
            self.cur
        };
        let start = ((cur as isize + blen as isize + dir) % blen as isize) as usize;

        let Some(pos) = blob.search(&self.search_needle[..self.search_len], start, dir) else {
            return;
        };
        view.dirty_at(self.cur);
        self.cur = pos;
        view.dirty_at(self.cur);
        view.adjust(blob, self);
    }

    fn do_inc_dec(&mut self, view: &mut View, blob: &mut Blob, diff: u8) {
        if self.mode != Mode::Input || self.cur >= blob.len() {
            return;
        }
        let b = blob.at(self.cur).wrapping_add(diff);
        blob.replace(self.cur, &[b], true);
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

    fn do_pgup_pgdown(
        &mut self,
        view: &mut View,
        blob: &Blob,
        f: fn(usize, usize, usize, usize) -> usize,
    ) {
        let prev_start = view.start;
        let prev_cur = self.cur;

        self.reset_soft();
        self.cur = f(self.cur, view.rows, view.cols, self.cur_bound(blob));
        view.start = f(view.start, view.rows, view.cols, self.cur_bound(blob));
        if prev_start != view.start {
            view.dirty_from(0);
        } else if prev_cur != self.cur {
            view.dirty_at(prev_cur);
            view.dirty_at(self.cur);
        }
        view.adjust(blob, self);
    }
}

