impl View {
    fn render_frame_border(&self, top: bool) -> String {
        let (left, join, right) = if top {
            (BOX_TOP_LEFT, BOX_TOP_JOIN, BOX_TOP_RIGHT)
        } else {
            (BOX_BOTTOM_LEFT, BOX_BOTTOM_JOIN, BOX_BOTTOM_RIGHT)
        };

        let offset_seg = BOX_HORIZONTAL.to_string().repeat(self.pos_digits + 1);
        let hex_seg = BOX_HORIZONTAL.to_string().repeat(self.cols * 3);
        let ascii_seg = BOX_HORIZONTAL.to_string().repeat(self.cols);

        format!("{left}{offset_seg}{join}{hex_seg}{join}{ascii_seg}{right}")
    }

    fn draw_frame_border(&self, top: bool, line: usize) {
        ansi::cursor_line(self.clamp_line(line));
        print!("{}", ansi::CLEAR_LINE);
        if self.color {
            print!("{}", self.theme.normal);
        }
        print!("{}", self.render_frame_border(top));
    }

    fn printable_byte(b: u8) -> char {
        if (b as char).is_ascii_graphic() || b == b' ' {
            b as char
        } else {
            '.'
        }
    }

    fn render_line(&self, blob: &Blob, input: &InputState, off: usize, last: usize) -> String {
        let mut hex = String::new();
        let mut ascii = String::new();

        let sel_start = min(input.cur, input.sel);
        let sel_end = max(input.cur, input.sel);
        let mut last_color: Option<&'static str> = None;

        if self.color && self.style == ViewStyle::Pretty {
            hex.push_str(self.theme.normal);
        }

        if off <= input.cur && input.cur < off + self.cols {
            let marker = if input.mode_insert { '+' } else { '>' };
            match self.style {
                ViewStyle::Pretty => {
                    hex.push(BOX_VERTICAL);
                    if self.color {
                        hex.push_str(self.theme.yellow);
                    }
                    hex.push_str(&format!(
                        "{:0width$x}{marker}",
                        input.cur,
                        width = self.pos_digits
                    ));
                    if self.color {
                        hex.push_str(self.theme.normal);
                    }
                    hex.push(BOX_VERTICAL);
                }
                ViewStyle::Simple => {
                    if self.color {
                        hex.push_str(self.theme.yellow);
                    }
                    let digits_width = self.pos_digits * 4;
                    let max_visible = u32::try_from(digits_width)
                        .ok()
                        .and_then(|width| 1usize.checked_shl(width))
                        .unwrap_or(usize::MAX);
                    let space = if input.cur >= max_visible { "" } else { " " };
                    hex.push_str(&format!(
                        "{:0width$x}{marker}{space}",
                        input.cur,
                        width = self.pos_digits
                    ));
                    if self.color {
                        hex.push_str(self.theme.normal);
                    }
                }
            }
        } else {
            match self.style {
                ViewStyle::Pretty => {
                    hex.push_str(&format!(
                        "{}{:0width$x} {}",
                        BOX_VERTICAL,
                        off,
                        BOX_VERTICAL,
                        width = self.pos_digits
                    ));
                }
                ViewStyle::Simple => {
                    hex.push_str(&format!("{:0width$x}: ", off, width = self.pos_digits));
                }
            }
        }

        for j in 0..self.cols {
            let idx = off + j;
            let (b, digits) = if idx < blob.len() {
                let b = blob.at(idx);
                (b, format!("{b:02x}"))
            } else {
                (b' ', "  ".to_string())
            };

            let in_selection = input.mode == Mode::Select && idx >= sel_start && idx <= sel_end;

            if idx >= last {
                for _ in j..self.cols {
                    hex.push_str("   ");
                    ascii.push(' ');
                }
                break;
            }

            if idx == input.cur {
                let next_color = if idx >= blob.len() {
                    self.theme.red
                } else {
                    self.theme.yellow
                };
                if self.color && Some(next_color) != last_color {
                    hex.push_str(next_color);
                    ascii.push_str(next_color);
                }
                hex.push_str(ansi::INVERSE_VIDEO_ON);
                ascii.push_str(ansi::INVERSE_VIDEO_ON);

                if !input.mode_ascii {
                    let mut chars = digits.chars();
                    let first = chars.next().unwrap_or('0');
                    let second = chars.next().unwrap_or('0');

                    hex.push_str(ansi::BOLD_ON);
                    if input.mode == Mode::Input && !input.low_nibble {
                        hex.push_str(ansi::UNDERLINE_ON);
                    }
                    hex.push(first);
                    if input.mode == Mode::Input {
                        if input.low_nibble {
                            hex.push_str(ansi::UNDERLINE_ON);
                        } else {
                            hex.push_str(ansi::UNDERLINE_OFF);
                        }
                    }
                    hex.push(second);
                    if input.mode == Mode::Input && input.low_nibble {
                        hex.push_str(ansi::UNDERLINE_OFF);
                    }
                    hex.push_str(ansi::BOLD_OFF);
                } else {
                    hex.push_str(&digits);
                }

                if input.mode == Mode::Input && input.mode_ascii {
                    ascii.push_str(ansi::BOLD_ON);
                    ascii.push_str(ansi::UNDERLINE_ON);
                    ascii.push(Self::printable_byte(b));
                    ascii.push_str(ansi::UNDERLINE_OFF);
                    ascii.push_str(ansi::BOLD_OFF);
                } else {
                    ascii.push(Self::printable_byte(b));
                }

                hex.push_str(ansi::INVERSE_VIDEO_OFF);
                ascii.push_str(ansi::INVERSE_VIDEO_OFF);
                last_color = Some(next_color);
            } else {
                let next_color = if in_selection {
                    self.theme.yellow
                } else if (b as char).is_ascii_alphanumeric() {
                    self.theme.cyan
                } else if (b as char).is_ascii_graphic() || b == b' ' {
                    self.theme.blue
                } else if b == 0 {
                    self.theme.red
                } else {
                    self.theme.normal
                };

                if self.color && Some(next_color) != last_color {
                    hex.push_str(next_color);
                    ascii.push_str(next_color);
                }

                ascii.push(Self::printable_byte(b));
                hex.push_str(&digits);
                last_color = Some(next_color);
            }

            if self.color {
                hex.push(' ');
            } else if input.mode == Mode::Select && idx + 1 == sel_start {
                hex.push('<');
            } else if input.mode == Mode::Select && idx == sel_end {
                hex.push('>');
            } else if in_selection {
                hex.push('_');
            } else {
                hex.push(' ');
            }
        }

        if self.color {
            hex.push_str(self.theme.normal);
        }
        let normal = if self.color { self.theme.normal } else { "" };
        let reset = if self.color { self.theme.reset } else { "" };
        match self.style {
            ViewStyle::Pretty => {
                format!("{hex}{normal}{BOX_VERTICAL}{ascii}{normal}{BOX_VERTICAL}{reset}")
            }
            ViewStyle::Simple => format!("{hex}{normal}|{ascii}{normal}|{reset}"),
        }
    }

    pub(crate) fn update(&mut self, blob: &Blob, input: &InputState) {
        if matches!(input.mode, Mode::Command | Mode::Search) || self.shortcuts_visible {
            print!("{}", ansi::HIDE_CURSOR);
        }

        let visible_rows = self.visible_rows(input);
        let last = max(blob.len(), input.cur + 1);

        let row_offset = match self.style {
            ViewStyle::Pretty => {
                self.draw_frame_border(true, 0);
                1
            }
            ViewStyle::Simple => 0,
        };

        for line in 0..visible_rows {
            if !self.dirty[line] {
                continue;
            }
            self.dirty[line] = false;
            let off = self.start + line * self.cols;
            ansi::cursor_line(self.clamp_line(line + row_offset));
            print!("{}", ansi::CLEAR_LINE);
            let rendered = self.render_line(blob, input, off, last);
            print!("{rendered}");
        }

        if self.style == ViewStyle::Pretty {
            self.draw_frame_border(false, visible_rows + 1);
        }

        self.draw_shortcuts_popup(input);
        let _ = io::stdout().flush();
    }
}
