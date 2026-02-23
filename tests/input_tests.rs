#![allow(dead_code)]

#[path = "../src/ansi.rs"]
mod ansi;
#[path = "../src/blob.rs"]
mod blob;
#[path = "../src/common.rs"]
mod common;
#[path = "../src/theme.rs"]
mod theme;
#[path = "../src/view.rs"]
mod view;

mod input {
    include!("../src/input.rs");

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::theme::Theme;
        use crate::view::View;

        #[test]
        fn unhex_parses_with_spaces() {
            assert_eq!(unhex("41 42 43"), Some(vec![0x41, 0x42, 0x43]));
            assert_eq!(unhex("0a0B"), Some(vec![0x0a, 0x0b]));
        }

        #[test]
        fn utf8_to_ucs2_little_endian() {
            assert_eq!(utf8_to_ucs2("A"), Some(vec![0x41, 0x00]));
            assert_eq!(utf8_to_ucs2("Ж"), Some(vec![0x16, 0x04]));
        }

        #[test]
        fn parse_number_like_strtoull_base0() {
            assert_eq!(parse_u64_auto("42"), Some(42));
            assert_eq!(parse_u64_auto("052"), Some(42));
            assert_eq!(parse_u64_auto("0x2a"), Some(42));
        }

        #[test]
        fn key_bindings_parse_aliases() {
            assert_eq!(
                KeyBindings::from_name("standard"),
                Some(KeyBindings::Standard)
            );
            assert_eq!(KeyBindings::from_name("vim"), Some(KeyBindings::Vim));
            assert_eq!(KeyBindings::from_name("unknown"), None);
        }

        #[test]
        fn short_file_name_extracts_basename() {
            let path = std::path::PathBuf::from("nested")
                .join("dir")
                .join("sample.bin");
            let path_string = path.to_string_lossy().to_string();
            assert_eq!(short_file_name(Some(path_string.as_str())), "sample.bin");
        }

        #[test]
        fn short_file_name_fallback_for_missing_name() {
            assert_eq!(short_file_name(None), "[no name]");
        }

        #[test]
        fn standard_quit_confirm_can_discard_changes() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x01], true);
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            let mut keys = [Some(Key::Char('n'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));

            input
                .do_quit_standard_confirm(&mut view, &mut blob, &mut quit, &mut read_key)
                .expect("confirmation should succeed");

            assert!(quit);
        }

        #[test]
        fn standard_quit_confirm_can_cancel() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x01], true);
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            let mut keys = [Some(Key::Esc)].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));

            input
                .do_quit_standard_confirm(&mut view, &mut blob, &mut quit, &mut read_key)
                .expect("confirmation should succeed");

            assert!(!quit);
        }

        #[test]
        fn standard_mode_does_not_use_vim_insert_toggle_key() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], false);
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Char('i'))
                .expect("standard handler should succeed");

            assert!(!input.mode_insert);
        }

        #[test]
        fn standard_mode_does_not_use_vim_paste_move_key() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], false);
            blob.clipboard = vec![0xBB];
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Char('P'))
                .expect("standard handler should succeed");

            assert_eq!(blob.lookup(0), &[0xAA]);
        }

        #[test]
        fn standard_mode_ctrl_p_pastes_and_moves_cursor() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA, 0xBB], false);
            blob.clipboard = vec![0x11, 0x22];
            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Ctrl('p'))
                .expect("standard handler should succeed");

            assert_eq!(blob.lookup(0), &[0x11, 0x22]);
            assert_eq!(input.cur, 1);
        }

        #[test]
        fn standard_mode_ctrl_o_requests_suspend() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], false);
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            let out = input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Ctrl('o'))
                .expect("standard handler should succeed");

            assert_eq!(out, InputOutcome::Suspend);
        }

        #[test]
        fn standard_mode_ctrl_w_jumps_not_save_quit() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[1, 2, 3, 4], false);
            input.cur = 3;
            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Ctrl('w'))
                .expect("standard handler should succeed");

            assert_eq!(input.cur, 0);
            assert!(!quit);
        }

        #[test]
        fn standard_mode_ctrl_n_toggles_insert_mode() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], false);
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Ctrl('n'))
                .expect("standard handler should succeed");

            assert!(input.mode_insert);
        }

        #[test]
        fn standard_mode_ctrl_d_deletes_current_byte() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA, 0xBB], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Ctrl('d'))
                .expect("standard handler should succeed");

            assert_eq!(blob.lookup(0), &[0xBB]);
        }

        #[test]
        fn standard_mode_ctrl_y_redoes_change() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x01], true);
            blob.replace(0, &[0x02], true);
            let _ = blob.undo();
            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Ctrl('y'))
                .expect("standard handler should succeed");

            assert_eq!(blob.lookup(0), &[0x02]);
        }

        #[test]
        fn standard_mode_ctrl_r_does_not_redo() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x01], true);
            blob.replace(0, &[0x02], true);
            let _ = blob.undo();
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Ctrl('r'))
                .expect("standard handler should succeed");

            assert_eq!(blob.lookup(0), &[0x01]);
        }

        #[test]
        fn vim_mode_t_toggles_ascii_mode() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_vim_key(&mut blob, &mut view, &mut quit, Key::Char('t'))
                .expect("vim handler should succeed");

            assert!(input.mode_ascii);
        }

        #[test]
        fn vim_mode_r_redoes_change() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x01], true);
            blob.replace(0, &[0x02], true);
            let _ = blob.undo();
            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_vim_key(&mut blob, &mut view, &mut quit, Key::Char('r'))
                .expect("vim handler should succeed");

            assert_eq!(blob.lookup(0), &[0x02]);
        }

        #[test]
        fn vim_mode_ctrl_d_decrements_byte() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x10], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_vim_key(&mut blob, &mut view, &mut quit, Key::Ctrl('d'))
                .expect("vim handler should succeed");

            assert_eq!(blob.lookup(0), &[0x0f]);
        }

        #[test]
        fn vim_mode_ctrl_w_and_ctrl_e_scroll_pages() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0u8; 20], false);
            input.cur = 9;
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 4;
            view.dirty = vec![0, 0];
            let mut quit = false;

            input
                .handle_vim_key(&mut blob, &mut view, &mut quit, Key::Ctrl('w'))
                .expect("vim handler should succeed");
            assert_eq!(input.cur, 1);

            input
                .handle_vim_key(&mut blob, &mut view, &mut quit, Key::Ctrl('e'))
                .expect("vim handler should succeed");
            assert_eq!(input.cur, 9);
        }
    }
}
