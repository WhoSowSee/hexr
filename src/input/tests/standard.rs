#[test]
fn standard_keymap_ignores_vim_only_keys() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0xaa]);
    blob.clipboard = vec![0xbb];
    let mut view = test_view(1, 16, 1);

    input.handle_standard_key(&mut blob, &mut view, Key::Char('i'));
    input.handle_standard_key(&mut blob, &mut view, Key::Char('P'));

    assert!(!input.mode_insert);
    assert_eq!(blob.lookup(0), &[0xaa]);
}

#[test]
fn standard_ctrl_p_pastes_and_moves_cursor() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0xaa, 0xbb]);
    blob.clipboard = vec![0x11, 0x22];
    let mut view = test_view(1, 16, 1);

    input.handle_standard_key(&mut blob, &mut view, Key::Ctrl('p'));

    assert_eq!(blob.lookup(0), &[0x11, 0x22]);
    assert_eq!(input.cur, 1);
}

#[test]
fn standard_ctrl_o_requests_suspend() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0xaa]);
    let mut view = test_view(1, 16, 1);

    let outcome = input.handle_standard_key(&mut blob, &mut view, Key::Ctrl('o'));

    assert_eq!(outcome, InputOutcome::Suspend);
}

#[test]
fn standard_ctrl_w_jumps_to_start() {
    let mut input = InputState {
        cur: 3,
        ..InputState::default()
    };
    let mut blob = test_blob(&[1, 2, 3, 4]);
    let mut view = test_view(1, 16, 1);

    input.handle_standard_key(&mut blob, &mut view, Key::Ctrl('w'));

    assert_eq!(input.cur, 0);
}

#[test]
fn standard_ctrl_n_toggles_insert_mode() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0xaa]);
    let mut view = test_view(1, 16, 1);

    input.handle_standard_key(&mut blob, &mut view, Key::Ctrl('n'));

    assert!(input.mode_insert);
}

#[test]
fn standard_ctrl_d_deletes_current_byte() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0xaa, 0xbb]);
    let mut view = test_view(1, 16, 1);

    input.handle_standard_key(&mut blob, &mut view, Key::Ctrl('d'));

    assert_eq!(blob.lookup(0), &[0xbb]);
}

#[test]
fn delete_at_insert_eof_preserves_append_mode() {
    let mut input = InputState {
        mode_ascii: true,
        mode_insert: true,
        cur: 2,
        ..InputState::default()
    };
    let mut blob = test_blob(b"AB");
    let mut view = test_view(1, 16, 1);
    let mut quit = false;

    input.handle_standard_key(&mut blob, &mut view, Key::Ctrl('d'));
    let mut keys = [Some(Key::Char('C'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("one key expected"));
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("ascii input should succeed");

    assert!(input.mode_insert);
    assert_eq!(input.cur, 3);
    assert_eq!(blob.lookup(0), b"ABC");
}

#[test]
fn delete_and_backspace_work_while_editing() {
    let mut input = InputState {
        mode_ascii: true,
        mode_insert: true,
        cur: 2,
        ..InputState::default()
    };
    let mut blob = test_blob(b"AB");
    let mut view = test_view(1, 16, 1);
    let mut quit = false;

    let mut keys = [Some(Key::Delete), Some(Key::Char('C'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("delete and input expected"));
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("delete should be handled");
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("ascii input should succeed");
    assert_eq!(blob.lookup(0), b"ABC");

    let mut keys = [Some(Key::Backspace), Some(Key::Char('D'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("backspace and input expected"));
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
fn deleting_selection_to_empty_resets_insert_mode() {
    let mut input = InputState {
        mode_insert: true,
        ..InputState::default()
    };
    let mut blob = test_blob(b"AB");
    let mut view = test_view(1, 16, 1);

    input.do_select_all(&mut view, &blob);
    let deleted = input.do_delete(&mut view, &mut blob, true);

    assert!(deleted);
    assert!(blob.is_empty());
    assert_eq!(input.mode, Mode::Input);
    assert!(!input.mode_insert);
    assert_eq!(input.cur, 0);
}

#[test]
fn undo_to_empty_resets_insert_mode() {
    let mut input = InputState {
        mode_insert: true,
        ..InputState::default()
    };
    let mut blob = Blob::default();
    blob.insert(0, b"A", true);
    let mut view = test_view(1, 16, 1);

    input.do_undo(&mut view, &mut blob);

    assert!(blob.is_empty());
    assert!(!input.mode_insert);
    assert_eq!(input.cur, 0);
}

#[test]
fn escape_clears_selection_but_preserves_edit_modes() {
    let mut input = InputState {
        mode_insert: true,
        mode_ascii: true,
        low_nibble: true,
        ..InputState::default()
    };
    let mut blob = test_blob(b"AB");
    let mut view = test_view(1, 16, 1);
    let mut quit = false;

    input.do_select_all(&mut view, &blob);
    let mut keys = [Some(Key::Esc)].into_iter();
    let mut read_key = || Ok(keys.next().expect("escape expected"));
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("escape should be handled");

    assert_eq!(input.mode, Mode::Input);
    assert!(input.mode_insert);
    assert!(input.mode_ascii);
    assert!(!input.low_nibble);
}

#[test]
fn standard_ctrl_y_redoes_while_ctrl_r_is_ignored() {
    let mut input = InputState::default();
    let mut blob = Blob::default();
    blob.insert(0, &[0x01], true);
    blob.replace(0, &[0x02], true);
    let _ = blob.undo();
    let mut view = test_view(1, 16, 1);

    input.handle_standard_key(&mut blob, &mut view, Key::Ctrl('y'));
    assert_eq!(blob.lookup(0), &[0x02]);

    let _ = blob.undo();
    input.handle_standard_key(&mut blob, &mut view, Key::Ctrl('r'));
    assert_eq!(blob.lookup(0), &[0x01]);
}
