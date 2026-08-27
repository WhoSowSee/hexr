#[test]
fn quit_prompt_formats_named_and_unnamed_buffers() {
    let path = PathBuf::from("nested").join("dir").join("sample.bin");
    let path = path.to_string_lossy();

    assert_eq!(short_file_name(None), "[no name]");
    assert_eq!(short_file_name(Some(&path)), "sample.bin");
    assert_eq!(
        quit_confirm_prompt(None),
        "Save changes before closing? (y,n,esc)"
    );
    assert_eq!(
        quit_confirm_prompt(Some(&path)),
        "Save changes to sample.bin before closing? (y,n,esc)"
    );
}

#[test]
fn standard_q_can_discard_unsaved_changes() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0x01]);
    blob.replace(0, &[0x02], true);
    let mut view = test_view(4, 16, 8);
    let mut quit = false;
    let mut keys = [Some(Key::Char('q')), Some(Key::Char('n'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("q and confirmation expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("quit confirmation should succeed");

    assert!(quit);
}

#[test]
fn standard_q_can_cancel() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0x01]);
    blob.replace(0, &[0x02], true);
    let mut view = test_view(4, 16, 8);
    let mut quit = false;
    let mut keys = [Some(Key::Char('q')), Some(Key::Esc)].into_iter();
    let mut read_key = || Ok(keys.next().expect("q and escape expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("quit confirmation should succeed");

    assert!(!quit);
    assert!(!view.has_status_line());
}

#[test]
fn standard_q_can_save_new_file() {
    let mut input = InputState::default();
    let mut blob = Blob::default();
    blob.insert(0, b"AB", true);
    let mut view = test_view(4, 16, 8);
    let mut quit = false;
    let path = temp_path("hexr-quit-save");
    let path_string = path.to_string_lossy().into_owned();

    let mut sequence = Vec::with_capacity(path_string.len() + 3);
    sequence.push(Some(Key::Char('q')));
    sequence.push(Some(Key::Char('y')));
    sequence.extend(path_string.chars().map(|c| Some(Key::Char(c))));
    sequence.push(Some(Key::Enter));
    let mut keys = sequence.into_iter();
    let mut read_key = || Ok(keys.next().expect("complete save sequence expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("quit and save should succeed");

    assert!(quit);
    assert!(blob.is_saved());
    assert_eq!(blob.filename.as_deref(), Some(path_string.as_str()));
    assert!(path.exists());
    let _ = std::fs::remove_file(path);
}

#[test]
fn command_x_saves_and_quits() {
    let mut input = InputState::default();
    let mut blob = Blob::default();
    blob.insert(0, b"AB", true);
    let mut view = test_view(4, 16, 8);
    let mut quit = false;
    let path = temp_path("hexr-command-x");
    let path_string = path.to_string_lossy().into_owned();
    let mut read_key = || Ok(None);

    input
        .input_cmd(
            &mut view,
            &mut blob,
            &format!("x {path_string}"),
            &mut quit,
            &mut read_key,
        )
        .expect("x command should execute");

    assert!(quit);
    assert!(blob.is_saved());
    assert_eq!(blob.filename.as_deref(), Some(path_string.as_str()));
    assert!(path.exists());
    let _ = std::fs::remove_file(path);
}

#[test]
fn command_q_rejects_unsaved_changes() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0x01]);
    blob.replace(0, &[0x02], true);
    let mut view = test_view(4, 16, 8);
    let mut quit = false;
    let mut read_key = || Ok(None);

    input
        .input_cmd(&mut view, &mut blob, "q", &mut quit, &mut read_key)
        .expect("q command should execute");

    assert!(!quit);
    assert!(view.has_status_line());
}

#[test]
fn standard_ctrl_s_prompts_for_new_filename() {
    let mut input = InputState::default();
    let mut blob = Blob::default();
    blob.insert(0, &[0xab], true);
    let mut view = test_view(4, 16, 8);
    let mut quit = false;
    let path = temp_path("hexr-ctrl-s");
    let path_string = path.to_string_lossy().into_owned();

    let mut sequence = Vec::with_capacity(path_string.len() + 2);
    sequence.push(Some(Key::Ctrl('s')));
    sequence.extend(path_string.chars().map(|c| Some(Key::Char(c))));
    sequence.push(Some(Key::Enter));
    let mut keys = sequence.into_iter();
    let mut read_key = || Ok(keys.next().expect("complete save sequence expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("ctrl+s should save");

    assert!(blob.is_saved());
    assert_eq!(blob.filename.as_deref(), Some(path_string.as_str()));
    assert!(path.exists());
    let _ = std::fs::remove_file(path);
}

#[test]
fn command_w_prompts_for_new_filename() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = Blob::default();
    blob.insert(0, &[0xaa], true);
    let mut view = test_view(4, 16, 8);
    let mut quit = false;
    let path = temp_path("hexr-command-w");
    let path_string = path.to_string_lossy().into_owned();

    let mut sequence = Vec::with_capacity(path_string.len() + 1);
    sequence.extend(path_string.chars().map(|c| Some(Key::Char(c))));
    sequence.push(Some(Key::Enter));
    let mut keys = sequence.into_iter();
    let mut read_key = || Ok(keys.next().expect("filename input expected"));

    input
        .input_cmd(&mut view, &mut blob, "w", &mut quit, &mut read_key)
        .expect("w command should save");

    assert!(blob.is_saved());
    assert_eq!(blob.filename.as_deref(), Some(path_string.as_str()));
    assert!(path.exists());
    let _ = std::fs::remove_file(path);
}

#[test]
fn cancelling_command_w_clears_prompt() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = Blob::default();
    blob.insert(0, &[0xaa], true);
    let mut view = test_view(4, 16, 8);
    let mut quit = false;
    let mut keys = [Some(Key::Esc)].into_iter();
    let mut read_key = || Ok(keys.next().expect("escape expected"));

    input
        .input_cmd(&mut view, &mut blob, "w", &mut quit, &mut read_key)
        .expect("cancelled w command should succeed");

    assert!(!quit);
    assert!(blob.filename.is_none());
    assert!(!view.has_status_line());
}
