        #[test]
        fn standard_mode_ctrl_s_prompts_filename_for_new_file() {
            let mut input = InputState::with_key_bindings(KeyBindings::Standard);
            let mut blob = Blob::default();
            blob.insert(0, &[0xAB], true);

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
            path.push(format!("hexr-ctrls-save-{nonce}.bin"));
            let path_string = path.to_string_lossy().to_string();

            let mut seq: Vec<Option<Key>> = Vec::with_capacity(path_string.len() + 2);
            seq.push(Some(Key::Ctrl('s')));
            seq.extend(path_string.chars().map(|c| Some(Key::Char(c))));
            seq.push(Some(Key::Enter));

            let mut keys = seq.into_iter();
            let mut read_key = || Ok(keys.next().expect("enough keys expected"));
            input
                .get(&mut blob, &mut view, &mut quit, &mut read_key)
                .expect("ctrl+s should save with prompt");

            assert_eq!(blob.filename.as_deref(), Some(path_string.as_str()));
            assert!(blob.is_saved());
            assert!(path.exists());

            let _ = std::fs::remove_file(path);
        }
