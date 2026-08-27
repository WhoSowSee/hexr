const POPUP_MARGIN: usize = 2;
const POPUP_MIN_INNER_WIDTH: usize = 20;

struct PopupFrame {
    top_left: char,
    top_right: char,
    bottom_left: char,
    bottom_right: char,
    horizontal: char,
    vertical: char,
}

impl View {
    pub(crate) fn has_shortcuts_overlay(&self) -> bool {
        self.shortcuts_visible
    }

    pub(crate) fn toggle_shortcuts(&mut self) {
        if self.shortcuts_visible {
            self.hide_shortcuts();
        } else {
            self.shortcuts_visible = true;
            self.shortcuts_scroll = 0;
        }
    }

    pub(crate) fn hide_shortcuts(&mut self) {
        self.shortcuts_visible = false;
        self.shortcuts_scroll = 0;
    }

    fn popup_frame(&self) -> PopupFrame {
        match self.style {
            ViewStyle::Pretty => PopupFrame {
                top_left: BOX_TOP_LEFT,
                top_right: BOX_TOP_RIGHT,
                bottom_left: BOX_BOTTOM_LEFT,
                bottom_right: BOX_BOTTOM_RIGHT,
                horizontal: BOX_HORIZONTAL,
                vertical: BOX_VERTICAL,
            },
            ViewStyle::Simple => PopupFrame {
                top_left: '+',
                top_right: '+',
                bottom_left: '+',
                bottom_right: '+',
                horizontal: '-',
                vertical: '|',
            },
        }
    }

    fn shortcut_keymap_label(key_bindings: KeyBindings) -> &'static str {
        match key_bindings {
            KeyBindings::Standard => "standard",
            KeyBindings::Vim => "vim",
        }
    }

    fn shortcut_mode_label(mode: Mode) -> &'static str {
        match mode {
            Mode::Input => "input",
            Mode::Select => "select",
            Mode::Command => "command",
            Mode::Search => "search",
        }
    }

    fn shortcut_keymap_entries(key_bindings: KeyBindings) -> &'static [ShortcutEntry] {
        match key_bindings {
            KeyBindings::Standard => STANDARD_SHORTCUTS,
            KeyBindings::Vim => VIM_SHORTCUTS,
        }
    }

    fn shortcut_popup_lines(input: &InputState) -> Vec<String> {
        let keymap = Self::shortcut_keymap_label(input.key_bindings);
        let mode = Self::shortcut_mode_label(input.mode);
        let summary = if input.mode == Mode::Input {
            let edit_mode = if input.mode_insert {
                "insert"
            } else {
                "replace"
            };
            let input_mode = if input.mode_ascii { "ascii" } else { "hex" };
            format!("{keymap} | {mode} | {edit_mode} | {input_mode}")
        } else {
            format!("{keymap} | {mode}")
        };
        let mut lines = vec![summary, String::new()];

        let sections = [
            SHARED_SHORTCUTS,
            Self::shortcut_keymap_entries(input.key_bindings),
        ];
        let key_width = sections
            .iter()
            .flat_map(|section| section.iter())
            .map(|entry| entry.keys.chars().count())
            .max()
            .unwrap_or(0);

        for (idx, section) in sections.iter().enumerate() {
            for entry in *section {
                lines.push(format!(
                    "{:width$}  {}",
                    entry.keys,
                    entry.description,
                    width = key_width
                ));
            }

            if idx + 1 != sections.len() {
                lines.push(String::new());
            }
        }

        lines
    }

    fn shortcut_popup_inner_width(input: &InputState, max_inner_width: usize) -> usize {
        Self::shortcut_popup_lines(input)
            .iter()
            .map(|line| line.chars().count().saturating_add(2))
            .max()
            .unwrap_or(0)
            .clamp(POPUP_MIN_INNER_WIDTH.min(max_inner_width), max_inner_width)
    }

    fn shortcut_popup_content_capacity(&self) -> usize {
        self.height
            .saturating_sub(POPUP_MARGIN * 2)
            .max(3)
            .saturating_sub(2)
    }

    fn shortcut_popup_max_scroll(&self, input: &InputState) -> usize {
        Self::shortcut_popup_lines(input)
            .len()
            .saturating_sub(self.shortcut_popup_content_capacity())
    }

    pub(crate) fn scroll_shortcuts_by(&mut self, input: &InputState, delta: isize) -> bool {
        let max_scroll = self.shortcut_popup_max_scroll(input);
        let next = if delta >= 0 {
            self.shortcuts_scroll
                .saturating_add(delta.unsigned_abs())
                .min(max_scroll)
        } else {
            self.shortcuts_scroll
                .saturating_sub(delta.unsigned_abs())
                .min(max_scroll)
        };

        if next == self.shortcuts_scroll {
            return false;
        }

        self.shortcuts_scroll = next;
        true
    }

    pub(crate) fn scroll_shortcuts_page(&mut self, input: &InputState, pages: isize) -> bool {
        let page = isize::try_from(self.shortcut_popup_content_capacity()).unwrap_or(isize::MAX);
        self.scroll_shortcuts_by(input, pages.saturating_mul(page))
    }

    pub(crate) fn scroll_shortcuts_to_top(&mut self) -> bool {
        if self.shortcuts_scroll == 0 {
            return false;
        }

        self.shortcuts_scroll = 0;
        true
    }

    pub(crate) fn scroll_shortcuts_to_bottom(&mut self, input: &InputState) -> bool {
        let max_scroll = self.shortcut_popup_max_scroll(input);
        if self.shortcuts_scroll == max_scroll {
            return false;
        }

        self.shortcuts_scroll = max_scroll;
        true
    }

    fn shortcut_popup_visible_lines(&self, input: &InputState) -> Vec<(usize, String)> {
        let lines = Self::shortcut_popup_lines(input);
        let capacity = self.shortcut_popup_content_capacity();
        if lines.is_empty() {
            return Vec::new();
        }

        let scroll = self
            .shortcuts_scroll
            .min(lines.len().saturating_sub(capacity));
        lines
            .into_iter()
            .enumerate()
            .skip(scroll)
            .take(capacity)
            .collect()
    }

    fn clip_text(text: &str, max_width: usize) -> String {
        text.chars().take(max_width).collect()
    }

    fn centered_text(text: &str, width: usize) -> String {
        let clipped = Self::clip_text(text, width);
        let clipped_width = clipped.chars().count();
        let padding = width.saturating_sub(clipped_width);
        let left = padding / 2;
        let right = padding - left;
        format!("{}{}{}", " ".repeat(left), clipped, " ".repeat(right))
    }

    fn popup_top_border(&self, title: &str, inner_width: usize) -> String {
        let frame = self.popup_frame();
        let title = format!(
            " {} ",
            Self::clip_text(title, inner_width.saturating_sub(2))
        );
        let title_width = title.chars().count().min(inner_width);

        if title_width >= inner_width {
            return format!(
                "{}{}{}",
                frame.top_left,
                Self::clip_text(&title, inner_width),
                frame.top_right
            );
        }

        let left = (inner_width - title_width) / 2;
        let right = inner_width - title_width - left;
        format!(
            "{}{}{}{}{}",
            frame.top_left,
            frame.horizontal.to_string().repeat(left),
            title,
            frame.horizontal.to_string().repeat(right),
            frame.top_right
        )
    }

    fn popup_content_line(&self, text: &str, content_width: usize, centered: bool) -> String {
        let frame = self.popup_frame();
        let content = if centered {
            Self::centered_text(text, content_width)
        } else {
            format!("{:content_width$}", Self::clip_text(text, content_width))
        };
        format!("{} {} {}", frame.vertical, content, frame.vertical)
    }

    fn draw_shortcuts_popup(&self, input: &InputState) {
        if !self.shortcuts_visible || self.width < 4 || self.height < 3 {
            return;
        }

        let frame = self.popup_frame();
        let max_outer_width = self.width.saturating_sub(POPUP_MARGIN * 2).max(4);
        let max_inner_width = max_outer_width.saturating_sub(2);
        let lines = self.shortcut_popup_visible_lines(input);
        if lines.is_empty() {
            return;
        }

        let inner_width = Self::shortcut_popup_inner_width(input, max_inner_width);
        let content_width = inner_width.saturating_sub(2);
        if content_width == 0 {
            return;
        }

        let border = frame.horizontal.to_string().repeat(inner_width);
        let mut popup_lines = Vec::with_capacity(lines.len() + 2);
        popup_lines.push(self.popup_top_border("Shortcuts", inner_width));
        for (line_idx, line) in lines {
            popup_lines.push(self.popup_content_line(&line, content_width, line_idx == 0));
        }
        popup_lines.push(format!(
            "{}{}{}",
            frame.bottom_left, border, frame.bottom_right
        ));

        let outer_width = inner_width + 2;
        let top = self.height.saturating_sub(popup_lines.len()) / 2;
        let left = self.width.saturating_sub(outer_width) / 2;

        for (idx, line) in popup_lines.iter().enumerate() {
            ansi::cursor_line(self.clamp_line(top + idx));
            ansi::cursor_column(left);
            if self.color {
                print!("{}", self.theme.normal);
            }
            print!("{line}");
            if self.color {
                print!("{}", self.theme.reset);
            }
        }
    }
}
