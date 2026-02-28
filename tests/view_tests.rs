#![allow(dead_code)]

#[path = "../src/ansi.rs"]
mod ansi;
#[path = "../src/blob.rs"]
mod blob;
#[path = "../src/common.rs"]
mod common;
#[path = "../src/input.rs"]
mod input;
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
    }
}
