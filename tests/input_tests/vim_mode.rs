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
        fn vim_mode_x_at_insert_eof_keeps_insert_mode_and_allows_append() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            input.mode_ascii = true;
            input.mode_insert = true;

            let mut blob = Blob::default();
            blob.insert(0, b"AB", false);
            input.cur = blob.len();

            let mut view = View::new(false, Theme::terminal());
            view.rows = 1;
            view.cols = 16;
            view.dirty = vec![0];
            let mut quit = false;

            input
                .handle_vim_key(&mut blob, &mut view, &mut quit, Key::Char('x'))
                .expect("vim handler should succeed");

            assert!(input.mode_insert);
            assert_eq!(input.cur, 2);
            assert_eq!(blob.lookup(0), b"AB");

            let mut keys = [Some(Key::Char('Z'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("ascii input should succeed");

            assert_eq!(blob.lookup(0), b"ABZ");
            assert_eq!(input.cur, 3);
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

        #[test]
        fn vim_shortcuts_overlay_scrolls_with_vim_keys() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            blob.insert(0, &[0x01, 0x02], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 1;
            view.height = 10;
            view.dirty = vec![0; 2];
            let mut quit = false;

            let mut keys = [Some(Key::Char('~')), Some(Key::Char('j'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("tilde should open shortcuts");
            assert!(view.has_shortcuts_overlay());
            assert_eq!(view.shortcuts_scroll_offset(), 0);

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("j should scroll shortcuts");
            assert!(view.has_shortcuts_overlay());
            assert!(view.shortcuts_scroll_offset() > 0);
            assert_eq!(input.cur, 0);
        }

        #[test]
        fn vim_mode_action_key_closes_shortcuts_overlay_and_still_runs() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            blob.insert(0, &[0x01, 0x02], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 1;
            view.height = 6;
            view.dirty = vec![0; 2];
            let mut quit = false;

            let mut keys = [Some(Key::Char('~')), Some(Key::Char('l'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("tilde should open shortcuts");
            assert!(view.has_shortcuts_overlay());

            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("vim motion should close shortcuts and still execute");
            assert!(!view.has_shortcuts_overlay());
            assert_eq!(input.cur, 1);
        }

        #[test]
        fn vim_mode_colon_enters_command_mode_and_runs_q() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            let mut view = View::new(false, Theme::terminal());
            view.rows = 4;
            view.cols = 16;
            view.height = 8;
            view.dirty = vec![0; 4];
            let mut quit = false;

            let mut keys = [Some(Key::Char(':'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("first key should be handled");
            assert_eq!(input.mode, Mode::Command);

            let mut keys = [Some(Key::Char('q')), Some(Key::Enter)].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("command should be handled");

            assert!(quit);
            assert_eq!(input.mode, Mode::Input);
        }

        #[test]
        fn vim_mode_slash_enters_search_mode() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            blob.insert(0, b"hello", false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 4;
            view.cols = 16;
            view.height = 8;
            view.dirty = vec![0; 4];
            let mut quit = false;

            let mut keys = [Some(Key::Char('/'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("first key should be handled");
            assert_eq!(input.mode, Mode::Search);

            let mut keys = [Some(Key::Char('h')), Some(Key::Enter)].into_iter();
            let mut read_key = || Ok(keys.next().expect("two keys expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("search should be handled");
            assert_eq!(input.mode, Mode::Input);
            assert_eq!(input.search_needle, b"h");
        }

        #[test]
        fn vim_mode_key_still_works_after_status_message() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            blob.insert(0, &[0x01, 0x02], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 1;
            view.height = 6;
            view.dirty = vec![0; 2];
            let mut quit = false;

            view.message("status", None);
            input.cur = 0;

            let mut keys = [Some(Key::Char('l'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("vim movement should be handled");

            assert_eq!(input.cur, 1);
        }

        #[test]
        fn vim_mode_colon_still_works_after_status_message() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            blob.insert(0, &[0x01, 0x02], false);
            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 1;
            view.height = 6;
            view.dirty = vec![0; 2];
            let mut quit = false;

            view.message("status", None);

            let mut keys = [Some(Key::Char(':'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("vim command key should be handled");

            assert_eq!(input.mode, Mode::Command);
        }

        #[test]
        fn vim_mode_ctrl_w_still_works_after_status_message() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            blob.insert(0, &[0u8; 64], false);
            input.cur = 20;

            let mut view = View::new(false, Theme::terminal());
            view.rows = 4;
            view.cols = 4;
            view.height = 8;
            view.dirty = vec![0; 4];
            let mut quit = false;

            view.message("status", None);

            let mut keys = [Some(Key::Ctrl('w'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("vim ctrl-w should be handled");

            assert!(input.cur < 20);
        }

        #[test]
        fn vim_mode_colon_has_priority_over_ascii_editing() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            input.mode_ascii = true;

            let mut blob = Blob::default();
            blob.insert(0, &[0x41], false);

            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 16;
            view.height = 6;
            view.dirty = vec![0; 2];
            let mut quit = false;

            let mut keys = [Some(Key::Char(':'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("vim key should be handled");

            assert_eq!(input.mode, Mode::Command);
            assert_eq!(blob.lookup(0), &[0x41]);
        }

        #[test]
        fn vim_mode_movement_has_priority_over_ascii_editing() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            input.mode_ascii = true;
            input.cur = 1;

            let mut blob = Blob::default();
            blob.insert(0, &[0x41, 0x42], false);

            let mut view = View::new(false, Theme::terminal());
            view.rows = 2;
            view.cols = 16;
            view.height = 6;
            view.dirty = vec![0; 2];
            let mut quit = false;

            let mut keys = [Some(Key::Char('h'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("vim key should be handled");

            assert_eq!(input.cur, 0);
            assert_eq!(blob.lookup(0), &[0x41, 0x42]);
        }

        #[test]
        fn vim_mode_command_w_prompts_filename_for_new_file() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], true);

            let mut view = View::new(false, Theme::terminal());
            view.rows = 4;
            view.cols = 16;
            view.height = 8;
            view.dirty = vec![0; 4];
            let mut quit = false;

            let mut path = std::env::temp_dir();
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock before unix epoch")
                .as_nanos();
            path.push(format!("hexr-vim-save-{nonce}.bin"));
            let path_string = path.to_string_lossy().to_string();

            let mut keys = [Some(Key::Char(':'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("enter command mode");
            assert_eq!(input.mode, Mode::Command);

            let mut seq: Vec<Option<Key>> = Vec::with_capacity(path_string.len() + 3);
            seq.push(Some(Key::Char('w')));
            seq.push(Some(Key::Enter));
            seq.extend(path_string.chars().map(|c| Some(Key::Char(c))));
            seq.push(Some(Key::Enter));
            let mut keys = seq.into_iter();
            let mut read_key = || Ok(keys.next().expect("enough keys expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("run :w and prompt filename");

            assert_eq!(blob.filename.as_deref(), Some(path_string.as_str()));
            assert!(blob.is_saved());
            assert!(path.exists());

            let _ = std::fs::remove_file(path);
        }

        #[test]
        fn vim_mode_command_w_cancel_does_not_show_status_message() {
            let mut input = InputState::with_key_bindings(KeyBindings::Vim);
            let mut blob = Blob::default();
            blob.insert(0, &[0xAA], true);

            let mut view = View::new(false, Theme::terminal());
            view.rows = 4;
            view.cols = 16;
            view.height = 8;
            view.dirty = vec![0; 4];
            let mut quit = false;

            let mut keys = [Some(Key::Char(':'))].into_iter();
            let mut read_key = || Ok(keys.next().expect("one key expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("enter command mode");
            assert_eq!(input.mode, Mode::Command);

            let mut keys = [Some(Key::Char('w')), Some(Key::Enter), Some(Key::Esc)].into_iter();
            let mut read_key = || Ok(keys.next().expect("three keys expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("run :w and cancel filename");

            assert!(!quit);
            assert_eq!(input.mode, Mode::Input);
            assert!(blob.filename.is_none());
            assert!(!view.has_status_line());
        }
