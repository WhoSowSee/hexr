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
        fn quit_confirm_prompt_omits_name_for_new_buffer() {
            assert_eq!(
                quit_confirm_prompt(None),
                "Save changes before closing? (y,n,esc)"
            );
        }

        #[test]
        fn quit_confirm_prompt_keeps_name_for_existing_file() {
            let path = std::path::PathBuf::from("nested")
                .join("dir")
                .join("sample.bin");
            let path_string = path.to_string_lossy().to_string();
            assert_eq!(
                quit_confirm_prompt(Some(path_string.as_str())),
                "Save changes to sample.bin before closing? (y,n,esc)"
            );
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
            view.rows = 4;
            view.height = 8;
            view.cols = 16;
            view.dirty = vec![0; 4];
            let mut quit = false;

            let mut keys = [Some(Key::Esc)].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));

            input
                .do_quit_standard_confirm(&mut view, &mut blob, &mut quit, &mut read_key)
                .expect("confirmation should succeed");

            assert!(!quit);
            assert!(!view.has_status_line());
        }

        #[test]
        fn standard_quit_confirm_can_save_new_file_after_prompting_filename() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x41, 0x42], true);
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            let mut path = std::env::temp_dir();
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock before unix epoch")
                .as_nanos();
            path.push(format!("hexr-save-{nonce}.bin"));
            let path_string = path.to_string_lossy().to_string();

            let mut seq: Vec<Option<Key>> = Vec::with_capacity(path_string.len() + 2);
            seq.push(Some(Key::Char('y')));
            seq.extend(path_string.chars().map(|c| Some(Key::Char(c))));
            seq.push(Some(Key::Enter));

            let mut keys = seq.into_iter();
            let mut read_key = || Ok(keys.next().expect("enough key events expected"));

            input
                .do_quit_standard_confirm(&mut view, &mut blob, &mut quit, &mut read_key)
                .expect("confirmation should succeed");

            assert!(quit);
            assert_eq!(blob.filename.as_deref(), Some(path_string.as_str()));
            assert!(path.exists());

            let _ = std::fs::remove_file(path);
        }

        #[test]
        fn command_x_saves_and_quits_like_wq() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x41, 0x42], true);
            let mut view = View::new(false, Theme::terminal());
            let mut quit = false;

            let mut path = std::env::temp_dir();
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock before unix epoch")
                .as_nanos();
            path.push(format!("hexr-cmd-x-save-{nonce}.bin"));
            let path_string = path.to_string_lossy().to_string();

            let mut read_key = || Ok(None);
            input
                .input_cmd(
                    &mut view,
                    &mut blob,
                    &format!("x {}", path_string),
                    &mut quit,
                    &mut read_key,
                )
                .expect("command should execute");

            assert!(quit);
            assert!(blob.is_saved());
            assert_eq!(blob.filename.as_deref(), Some(path_string.as_str()));
            assert!(path.exists());

            let _ = std::fs::remove_file(path);
        }

        #[test]
        fn vim_command_q_on_unsaved_data_shows_error_and_stays_open() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0x01], true);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 4;
            view.height = 8;
            let mut quit = false;
            let mut read_key = || Ok(None);

            input
                .input_cmd(&mut view, &mut blob, "q", &mut quit, &mut read_key)
                .expect("command should execute");

            assert!(!quit);
            assert!(view.has_status_line());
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
        fn tilde_toggles_shortcuts_overlay_in_standard_mode() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 16;
            view.height = 6;
            view.dirty = vec![0; 2];
            let mut quit = false;

            let mut keys = [Some(Key::Char('~')), Some(Key::Char('~'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("first tilde should open shortcuts");
            assert!(view.has_shortcuts_overlay());

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("second tilde should close shortcuts");
            assert!(!view.has_shortcuts_overlay());
            assert_eq!(blob.lookup(0), &[0xAA]);
        }

        #[test]
        fn escape_closes_shortcuts_overlay_without_changing_selection() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, b"AB", false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 16;
            view.height = 6;
            view.dirty = vec![0; 2];
            let mut quit = false;

            input.do_select_all(&mut view, &blob);
            assert_eq!(input.mode, Mode::Select);

            let mut keys = [Some(Key::Char('~')), Some(Key::Esc)].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("tilde should open shortcuts");
            assert!(view.has_shortcuts_overlay());

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("escape should close shortcuts");
            assert!(!view.has_shortcuts_overlay());
            assert_eq!(input.mode, Mode::Select);
        }

        #[test]
        fn standard_shortcuts_overlay_scrolls_with_arrow_keys() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 16;
            view.height = 10;
            view.dirty = vec![0; 2];
            let mut quit = false;

            let mut keys = [Some(Key::Char('~')), Some(Key::Down)].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("tilde should open shortcuts");
            assert!(view.has_shortcuts_overlay());
            assert_eq!(view.shortcuts_scroll_offset(), 0);

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("down should scroll shortcuts");
            assert!(view.has_shortcuts_overlay());
            assert!(view.shortcuts_scroll_offset() > 0);
            assert_eq!(input.cur, 0);
        }

        #[test]
        fn shortcuts_scroll_keys_do_not_close_overlay_at_scroll_limits() {
            let mut input = InputState::default();
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 16;
            view.height = 10;
            view.dirty = vec![0; 2];
            let mut quit = false;

            let mut keys = [Some(Key::Char('~')), Some(Key::End), Some(Key::Down)].into_iter();
            let mut read_key = || Ok(keys.next().expect("three keys expected"));

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("tilde should open shortcuts");
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("end should jump to bottom of shortcuts");

            let bottom = view.shortcuts_scroll_offset();
            assert!(bottom > 0);

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("down at bottom should be ignored by shortcuts overlay");
            assert!(view.has_shortcuts_overlay());
            assert_eq!(view.shortcuts_scroll_offset(), bottom);
            assert_eq!(input.cur, 0);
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
        fn standard_mode_ctrl_d_at_insert_eof_keeps_insert_mode_and_allows_append() {
            let mut input = InputState {
                mode_ascii: true,
                mode_insert: true,
                ..InputState::default()
            };

            let mut blob = Blob::default();
            blob.insert(0, b"AB", false);
            input.cur = blob.len();

            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_standard_key(&mut blob, &mut view, &mut quit, Key::Ctrl('d'))
                .expect("standard handler should succeed");

            assert!(input.mode_insert);
            assert_eq!(input.cur, 2);
            assert_eq!(blob.lookup(0), b"AB");

            let mut keys = [Some(Key::Char('C'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("ascii input should succeed");

            assert_eq!(blob.lookup(0), b"ABC");
            assert_eq!(input.cur, 3);
        }

        #[test]
        fn standard_mode_delete_and_backspace_keys_work_while_editing() {
            let mut input = InputState {
                mode_ascii: true,
                mode_insert: true,
                ..InputState::default()
            };

            let mut blob = Blob::default();
            blob.insert(0, b"AB", false);
            input.cur = blob.len();

            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            let mut keys = [Some(Key::Delete), Some(Key::Char('C'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("delete key should be handled");
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("ascii input should succeed");

            assert_eq!(blob.lookup(0), b"ABC");
            assert_eq!(input.cur, 3);
            assert!(input.mode_insert);

            let mut keys = [Some(Key::Backspace), Some(Key::Char('D'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("backspace should be handled");
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("ascii input should succeed");

            assert_eq!(blob.lookup(0), b"ABD");
            assert_eq!(input.cur, 3);
            assert!(input.mode_insert);
        }

        #[test]
        fn deleting_all_bytes_resets_insert_mode_for_empty_unnamed_buffer() {
            let mut input = InputState {
                mode_insert: true,
                ..InputState::default()
            };

            let mut blob = Blob::default();
            blob.insert(0, b"AB", false);

            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];

            input.do_select_all(&mut view, &blob);
            assert_eq!(input.mode, Mode::Select);

            let deleted = input.do_delete(&mut view, &mut blob, true);

            assert!(deleted);
            assert!(blob.is_empty());
            assert_eq!(input.mode, Mode::Input);
            assert!(!input.mode_insert);
            assert_eq!(input.cur, 0);
        }

        #[test]
        fn undo_back_to_empty_resets_insert_mode() {
            let mut input = InputState {
                mode_insert: true,
                ..InputState::default()
            };

            let mut blob = Blob::default();
            blob.insert(0, b"A", true);

            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];

            input.do_undo(&mut view, &mut blob);

            assert!(blob.is_empty());
            assert!(!input.mode_insert);
            assert_eq!(input.cur, 0);
        }

        #[test]
        fn escape_clears_selection_but_preserves_insert_and_ascii_modes() {
            let mut input = InputState {
                mode_insert: true,
                mode_ascii: true,
                low_nibble: true,
                ..InputState::default()
            };

            let mut blob = Blob::default();
            blob.insert(0, b"AB", false);

            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input.do_select_all(&mut view, &blob);
            assert_eq!(input.mode, Mode::Select);

            let mut keys = [Some(Key::Esc)].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("escape should be handled");

            assert_eq!(input.mode, Mode::Input);
            assert!(input.mode_insert);
            assert!(input.mode_ascii);
            assert!(!input.low_nibble);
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

