impl InputState {
    fn get_line<F>(
        &mut self,
        prefix: char,
        prefix_suffix: &str,
        prompt_color: &str,
        normal_color: &str,
        read_key: &mut F,
    ) -> io::Result<Option<String>>
    where
        F: FnMut() -> io::Result<Option<Key>>,
    {
        print!(
            "{}{}{}{}{}{}",
            ansi::BOLD_ON,
            prompt_color,
            prefix,
            prefix_suffix,
            ansi::BOLD_OFF,
            normal_color
        );
        print!("{}", ansi::SHOW_CURSOR);
        io::stdout().flush()?;

        let mut out = String::new();
        loop {
            let Some(k) = read_key()? else {
                print!("{}", ansi::HIDE_CURSOR);
                io::stdout().flush()?;
                return Ok(None);
            };

            match k {
                Key::Esc => {
                    print!("{}", ansi::HIDE_CURSOR);
                    io::stdout().flush()?;
                    return Ok(None);
                }
                Key::Enter => {
                    print!("{}", ansi::HIDE_CURSOR);
                    io::stdout().flush()?;
                    return Ok(Some(out));
                }
                Key::Backspace => {
                    if out.is_empty() {
                        print!("{}", ansi::HIDE_CURSOR);
                        io::stdout().flush()?;
                        return Ok(None);
                    }
                    out.pop();
                    print!("\x08 \x08");
                    io::stdout().flush()?;
                }
                Key::Char(c) if is_printable_ascii(c) => {
                    out.push(c);
                    print!("{c}");
                    io::stdout().flush()?;
                }
                _ => {}
            }
        }
    }

    fn prompt_save_as_filename<F>(
        &mut self,
        view: &mut View,
        read_key: &mut F,
    ) -> io::Result<Option<String>>
    where
        F: FnMut() -> io::Result<Option<Key>>,
    {
        view.begin_status_prompt();
        if view.color {
            print!(
                "{}{}Save as {}",
                ansi::BOLD_ON,
                view.theme.yellow,
                ansi::BOLD_OFF
            );
            print!("{}", view.theme.normal);
        } else {
            print!("Save as ");
        }
        io::stdout().flush()?;

        let line = self.get_line('>', " ", view.theme.yellow, view.theme.normal, read_key)?;
        view.clear_status_line();
        view.dirty_from(0);
        Ok(line.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
    }

    fn do_save_with_prompt<F>(
        &mut self,
        view: &mut View,
        blob: &mut Blob,
        filename: Option<&str>,
        read_key: &mut F,
    ) -> io::Result<bool>
    where
        F: FnMut() -> io::Result<Option<Key>>,
    {
        if filename.is_none() && blob.filename.is_none() {
            let filename = self.prompt_save_as_filename(view, read_key)?;
            let Some(filename) = filename else {
                return Ok(false);
            };
            return Ok(self.do_save(view, blob, Some(&filename)));
        }
        Ok(self.do_save(view, blob, filename))
    }

    fn input_cmd<F>(
        &mut self,
        view: &mut View,
        blob: &mut Blob,
        str_: &str,
        quit: &mut bool,
        read_key: &mut F,
    ) -> io::Result<()>
    where
        F: FnMut() -> io::Result<Option<Key>>,
    {
        let line = str_.trim();
        if line.is_empty() {
            return Ok(());
        }

        let mut it = line.split_whitespace();
        let Some(cmd) = it.next() else {
            return Ok(());
        };

        let save_and_quit = cmd == "wq" || cmd == "x";
        if cmd == "w" || save_and_quit {
            let filename = it.next();
            if self.do_save_with_prompt(view, blob, filename, read_key)? && save_and_quit {
                self.do_quit(view, blob, quit, false);
            }
            return Ok(());
        }

        if cmd == "q" || cmd == "q!" {
            self.do_quit(view, blob, quit, cmd == "q!");
            return Ok(());
        }

        if cmd == "colors" || cmd == "color" {
            if let Some(arg) = it.next() {
                view.color = matches!(arg.chars().next(), Some('1' | 'y' | 'Y'));
            }
            return Ok(());
        }

        if cmd == "columns" {
            if let Some(arg) = it.next() {
                if arg == "auto" {
                    view.set_cols(false, 0, blob, self);
                } else if let Some(n) = parse_u64_auto(arg) {
                    view.set_cols(false, n as isize, blob, self);
                }
            }
            return Ok(());
        }

        if cmd == "digits" {
            if let Some(arg) = it.next() {
                if arg == "auto" {
                    view.pos_digits = 4;
                } else if let Some(n) = parse_u64_auto(arg) {
                    view.pos_digits = n as usize;
                }
                view.recompute(true, blob, self);
            }
            return Ok(());
        }

        if let Some(n) = parse_u64_auto(cmd) {
            view.dirty_at(self.cur);
            if (n as usize) < self.cur_bound(blob) {
                self.cur = n as usize;
            }
            view.dirty_at(self.cur);
            view.adjust(blob, self);
        }

        Ok(())
    }

    fn input_search(&mut self, view: &mut View, blob: &Blob, str_: &str) {
        self.search_len = 0;
        self.search_needle.clear();

        let line = str_.trim_start();
        if line.is_empty() {
            return;
        }

        let mut split = line.splitn(2, char::is_whitespace);
        let p = split.next().unwrap_or_default();
        let rest = split.next().unwrap_or("").trim_start();

        if p == "x" || p == "w" {
            let q = rest.split_whitespace().next().unwrap_or(p);
            let parsed = if p == "x" { unhex(q) } else { utf8_to_ucs2(q) };
            if let Some(bytes) = parsed {
                self.search_len = bytes.len();
                self.search_needle = bytes;
            }
        } else if p == "s" {
            let q = if rest.is_empty() { p } else { rest };
            self.search_needle = q.as_bytes().to_vec();
            self.search_len = self.search_needle.len();
        } else if let Some(bytes) = unhex(p) {
            self.search_len = bytes.len();
            self.search_needle = bytes;
        } else {
            self.search_needle = p.as_bytes().to_vec();
            self.search_len = self.search_needle.len();
        }

        self.do_search_cont(view, blob, 1);
    }

    fn do_select_all(&mut self, view: &mut View, blob: &Blob) {
        if blob.is_empty() {
            return;
        }
        self.reset_soft();
        self.mode = Mode::Select;
        self.sel = 0;
        self.cur = blob.len() - 1;
        view.dirty_from(0);
        view.adjust(blob, self);
    }
}
