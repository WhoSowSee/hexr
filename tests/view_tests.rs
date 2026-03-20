#![allow(dead_code)]

#[path = "../src/ansi.rs"]
mod ansi;
#[path = "../src/blob.rs"]
mod blob;
#[path = "../src/common.rs"]
mod common;
#[path = "../src/input.rs"]
mod input;
#[path = "../src/shortcuts.rs"]
mod shortcuts;
#[path = "../src/theme.rs"]
mod theme;

mod view {
    include!("../src/view.rs");

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn max_cols_uses_separator_display_width() {
            let mut view = View::new(true, Theme::terminal());
            view.width = 80;
            view.pos_digits = 4;

            assert_eq!(view.max_cols(), 17);
        }

        #[test]
        fn max_cols_accounts_for_simple_layout_width() {
            let mut view = View::with_style(true, Theme::terminal(), ViewStyle::Simple);
            view.width = 80;
            view.pos_digits = 4;

            assert_eq!(view.max_cols(), 18);
        }

        #[test]
        fn render_line_uses_box_drawing_separators() {
            let mut blob = Blob::default();
            blob.insert(0, b"ABCD", false);

            let mut view = View::new(true, Theme::terminal());
            view.cols = 4;
            view.rows = 4;
            view.pos_digits = 4;

            let input = InputState {
                cur: 10,
                sel: 10,
                ..InputState::default()
            };

            let line = view.render_line(&blob, &input, 0, blob.len());

            assert!(line.starts_with("│0000 │"));
            assert!(line.contains("│ABCD│"));
            assert!(!line.contains("0000: "));
            assert!(!line.contains("|ABCD|"));
        }

        #[test]
        fn render_line_in_simple_mode_uses_legacy_separators() {
            let mut blob = Blob::default();
            blob.insert(0, b"ABCD", false);

            let mut view = View::with_style(true, Theme::terminal(), ViewStyle::Simple);
            view.cols = 4;
            view.rows = 4;
            view.pos_digits = 4;

            let input = InputState {
                cur: 10,
                sel: 10,
                ..InputState::default()
            };

            let line = view.render_line(&blob, &input, 0, blob.len());

            assert!(line.starts_with("0000: "));
            assert!(line.contains("|ABCD|"));
            assert!(!line.starts_with("│"));
            assert!(!line.contains("│ABCD│"));
        }

        #[test]
        fn cursor_line_keeps_marker_and_border() {
            let mut blob = Blob::default();
            blob.insert(0, b"01234567", false);

            let mut view = View::new(true, Theme::terminal());
            view.cols = 4;
            view.rows = 4;
            view.pos_digits = 4;

            let input = InputState {
                cur: 1,
                sel: 1,
                ..InputState::default()
            };

            let line = view.render_line(&blob, &input, 0, blob.len());

            assert!(line.starts_with("│0001>│"));
        }

        #[test]
        fn simple_mode_cursor_line_keeps_legacy_marker_prefix() {
            let mut blob = Blob::default();
            blob.insert(0, b"01234567", false);

            let mut view = View::with_style(true, Theme::terminal(), ViewStyle::Simple);
            view.cols = 4;
            view.rows = 4;
            view.pos_digits = 4;

            let input = InputState {
                cur: 1,
                sel: 1,
                ..InputState::default()
            };

            let line = view.render_line(&blob, &input, 0, blob.len());

            assert!(line.starts_with("0001> "));
            assert!(!line.starts_with("│0001>│"));
        }

        #[test]
        fn middle_rows_do_not_use_rounded_corners_when_scrolled() {
            let mut blob = Blob::default();
            blob.insert(0, &[0x41; 0x40], false);

            let mut view = View::new(true, Theme::terminal());
            view.cols = 0x10;
            view.rows = 8;
            view.pos_digits = 4;

            let input = InputState {
                cur: 0x20,
                sel: 0x20,
                ..InputState::default()
            };

            let line = view.render_line(&blob, &input, 0x20, blob.len());

            assert!(line.starts_with("│0020>│"));
            assert!(line.ends_with('│'));
            assert!(!line.starts_with("╭"));
            assert!(!line.starts_with("╰"));
        }

        #[test]
        fn frame_border_uses_rounded_corners_and_horizontal_edges() {
            let mut view = View::new(true, Theme::terminal());
            view.cols = 4;
            view.pos_digits = 4;

            assert_eq!(view.render_frame_border(true), "╭─────┬────────────┬────╮");
            assert_eq!(view.render_frame_border(false), "╰─────┴────────────┴────╯");
        }

        #[test]
        fn cursor_row_borders_stay_normal_in_color_mode() {
            let mut blob = Blob::default();
            blob.insert(0, b"01234567", false);

            let mut view = View::new(false, Theme::terminal());
            view.cols = 4;
            view.rows = 4;
            view.pos_digits = 4;

            let input = InputState {
                cur: 1,
                sel: 1,
                ..InputState::default()
            };

            let line = view.render_line(&blob, &input, 0, blob.len());
            let prefix = format!(
                "{}│{}0001>{}│",
                view.theme.normal, view.theme.yellow, view.theme.normal
            );

            assert!(line.starts_with(&prefix));
            let suffix = format!("{}│{}", view.theme.normal, view.theme.reset);
            assert!(line.ends_with(&suffix));
        }

        #[test]
        fn command_mode_uses_last_line_for_prompt_without_reserved_status_row() {
            let mut view = View::new(true, Theme::terminal());
            view.rows = 6;

            let input = InputState {
                mode: Mode::Input,
                ..InputState::default()
            };
            assert_eq!(view.visible_rows(&input), 6);

            let command = InputState {
                mode: Mode::Command,
                ..InputState::default()
            };
            assert_eq!(view.visible_rows(&command), 5);
            assert_eq!(view.status_line(), 7);
        }

        #[test]
        fn render_line_keeps_table_shape_beyond_last_offset() {
            let blob = Blob::default();

            let mut view = View::new(true, Theme::terminal());
            view.cols = 4;
            view.pos_digits = 4;

            let input = InputState {
                cur: 0,
                sel: 0,
                ..InputState::default()
            };

            let line = view.render_line(&blob, &input, 0x10, 1);

            assert!(line.starts_with("│0010 │"));
            assert!(line.ends_with('│'));
            assert!(!line.contains('\n'));
        }

        #[test]
        fn simple_mode_renders_full_ascii_column_beyond_last_offset() {
            let blob = Blob::default();

            let mut view = View::with_style(true, Theme::terminal(), ViewStyle::Simple);
            view.cols = 4;
            view.pos_digits = 4;

            let input = InputState {
                cur: 0,
                sel: 0,
                ..InputState::default()
            };

            let line = view.render_line(&blob, &input, 0x10, 1);

            assert!(line.starts_with("0010: "));
            assert!(line.contains("|    |"));
            assert!(!line.contains('\n'));
        }

        #[test]
        fn shortcuts_popup_lines_follow_standard_input_mode() {
            let view = View::new(true, Theme::terminal());
            let input = InputState::default();

            let lines = view.shortcut_popup_lines(&input);
            let joined = lines.join("\n");

            assert_eq!(
                lines.first().map(String::as_str),
                Some("standard | input | replace | hex")
            );
            assert!(joined.contains("arrow keys"));
            assert!(joined.contains("backspace"));
            assert!(joined.contains("delete"));
            assert!(joined.contains("standard | input | replace | hex"));
            assert!(joined.contains("ctrl+q"));
            assert!(joined.contains("ctrl+f"));
            assert!(joined.contains("toggle shortcuts popup"));
            assert!(!joined.contains("Common:"));
            assert!(!joined.contains("Standard:"));
            assert!(!joined.contains("Current Mode:"));
            assert!(!joined.contains("h j k l"));

            let arrow_pos = joined.find("arrow keys").expect("shared arrow keys");
            let escape_pos = joined.find("escape").expect("shared escape");
            let ctrl_q_pos = joined.find("ctrl+q").expect("standard quit");
            let ctrl_f_pos = joined.find("ctrl+f").expect("standard search");
            assert!(arrow_pos < escape_pos);
            assert!(escape_pos < ctrl_q_pos);
            assert!(ctrl_q_pos < ctrl_f_pos);
        }

        #[test]
        fn shortcuts_popup_lines_follow_vim_select_mode() {
            let view = View::with_style(true, Theme::terminal(), ViewStyle::Simple);
            let input = InputState {
                key_bindings: KeyBindings::Vim,
                mode: Mode::Select,
                ..InputState::default()
            };

            let lines = view.shortcut_popup_lines(&input);
            let joined = lines.join("\n");

            assert!(joined.contains("vim | select"));
            assert!(joined.contains("h j k l"));
            assert!(!joined.contains("ctrl+q"));
            assert!(!joined.contains("Vim:"));
            assert!(!joined.contains("Current Mode:"));
        }

        #[test]
        fn popup_top_border_centers_shortcuts_title() {
            let view = View::new(true, Theme::terminal());

            assert_eq!(
                view.popup_top_border("Shortcuts", 20),
                "╭──── Shortcuts ─────╮"
            );
        }

        #[test]
        fn popup_content_line_keeps_one_space_padding_from_borders() {
            let view = View::new(true, Theme::terminal());

            assert_eq!(
                view.popup_content_line("ctrl+q  quit", 18, false),
                "│ ctrl+q  quit       │"
            );
            assert_eq!(
                view.popup_content_line("standard | input | replace | hex", 36, true),
                "│   standard | input | replace | hex   │"
            );
        }

        #[test]
        fn shortcuts_popup_visible_lines_scroll_instead_of_truncating() {
            let input = InputState::default();
            let mut view = View::new(true, Theme::terminal());
            view.height = 10;

            let first_page = view.shortcut_popup_visible_lines(&input);
            assert!(!first_page.iter().any(|(_, line)| line == "..."));
            assert_eq!(
                first_page.first().map(|(_, line)| line.as_str()),
                Some("standard | input | replace | hex")
            );

            assert!(view.scroll_shortcuts_by(&input, 1));
            let second_page = view.shortcut_popup_visible_lines(&input);
            assert_ne!(first_page, second_page);
            assert!(!second_page.iter().any(|(_, line)| line == "..."));
            assert_eq!(second_page.first().map(|(idx, _)| *idx), Some(1));

            assert!(view.scroll_shortcuts_to_bottom(&input));
            let lines = view.shortcut_popup_visible_lines(&input);
            let joined = lines
                .into_iter()
                .map(|(_, line)| line)
                .collect::<Vec<_>>()
                .join("\n");

            assert!(joined.contains("increment/decrement current byte"));
        }

        #[test]
        fn shortcuts_popup_width_stays_stable_while_scrolling() {
            let input = InputState::default();
            let mut view = View::new(true, Theme::terminal());
            view.height = 10;

            let initial_width = view.shortcut_popup_inner_width(&input, 120);
            assert!(view.scroll_shortcuts_by(&input, 4));
            let scrolled_width = view.shortcut_popup_inner_width(&input, 120);

            assert_eq!(initial_width, scrolled_width);
        }
    }
}
