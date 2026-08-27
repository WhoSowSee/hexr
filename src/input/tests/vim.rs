#[test]
fn vim_t_toggles_ascii_mode() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = test_blob(&[0xaa]);
    let mut view = test_view(1, 16, 1);
    let mut quit = false;

    input.handle_vim_key(&mut blob, &mut view, &mut quit, Key::Char('t'));

    assert!(input.mode_ascii);
}

#[test]
fn vim_r_redoes_change() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = Blob::default();
    blob.insert(0, &[0x01], true);
    blob.replace(0, &[0x02], true);
    let _ = blob.undo();
    let mut view = test_view(1, 16, 1);
    let mut quit = false;

    input.handle_vim_key(&mut blob, &mut view, &mut quit, Key::Char('r'));

    assert_eq!(blob.lookup(0), &[0x02]);
}

#[test]
fn vim_ctrl_d_decrements_byte() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = test_blob(&[0x10]);
    let mut view = test_view(1, 16, 1);
    let mut quit = false;

    input.handle_vim_key(&mut blob, &mut view, &mut quit, Key::Ctrl('d'));

    assert_eq!(blob.lookup(0), &[0x0f]);
}

#[test]
fn vim_x_at_insert_eof_preserves_append_mode() {
    let mut input = InputState {
        key_bindings: KeyBindings::Vim,
        mode_ascii: true,
        mode_insert: true,
        cur: 2,
        ..InputState::default()
    };
    let mut blob = test_blob(b"AB");
    let mut view = test_view(1, 16, 1);
    let mut quit = false;

    input.handle_vim_key(&mut blob, &mut view, &mut quit, Key::Char('x'));
    let mut keys = [Some(Key::Char('Z'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("one key expected"));
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("ascii input should succeed");

    assert!(input.mode_insert);
    assert_eq!(input.cur, 3);
    assert_eq!(blob.lookup(0), b"ABZ");
}

#[test]
fn vim_ctrl_w_and_ctrl_e_scroll_pages() {
    let mut input = InputState {
        key_bindings: KeyBindings::Vim,
        cur: 9,
        ..InputState::default()
    };
    let mut blob = test_blob(&[0; 20]);
    let mut view = test_view(2, 4, 2);
    let mut quit = false;

    input.handle_vim_key(&mut blob, &mut view, &mut quit, Key::Ctrl('w'));
    assert_eq!(input.cur, 1);

    input.handle_vim_key(&mut blob, &mut view, &mut quit, Key::Ctrl('e'));
    assert_eq!(input.cur, 9);
}

#[test]
fn vim_colon_enters_command_mode_and_runs_q() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = Blob::default();
    let mut view = test_view(4, 16, 8);
    let mut quit = false;

    let mut keys = [Some(Key::Char(':'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("colon expected"));
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("colon should enter command mode");
    assert_eq!(input.mode, Mode::Command);

    let mut keys = [Some(Key::Char('q')), Some(Key::Enter)].into_iter();
    let mut read_key = || Ok(keys.next().expect("q command expected"));
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("q command should run");

    assert!(quit);
    assert_eq!(input.mode, Mode::Input);
}

#[test]
fn vim_slash_enters_search_mode() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = test_blob(b"hello");
    let mut view = test_view(4, 16, 8);
    let mut quit = false;

    let mut keys = [Some(Key::Char('/'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("slash expected"));
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("slash should enter search mode");

    let mut keys = [Some(Key::Char('h')), Some(Key::Enter)].into_iter();
    let mut read_key = || Ok(keys.next().expect("search text expected"));
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("search should run");

    assert_eq!(input.mode, Mode::Input);
    assert_eq!(input.search_needle, b"h");
}

#[test]
fn vim_key_runs_after_status_message() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = test_blob(&[0x01, 0x02]);
    let mut view = test_view(2, 1, 6);
    let mut quit = false;
    view.message("status", None);
    let mut keys = [Some(Key::Char('l'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("movement expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("movement should be handled");

    assert_eq!(input.cur, 1);
}

#[test]
fn vim_colon_has_priority_over_ascii_editing() {
    let mut input = InputState {
        key_bindings: KeyBindings::Vim,
        mode_ascii: true,
        ..InputState::default()
    };
    let mut blob = test_blob(&[0x41]);
    let mut view = test_view(2, 16, 6);
    let mut quit = false;
    let mut keys = [Some(Key::Char(':'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("colon expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("colon should be handled");

    assert_eq!(input.mode, Mode::Command);
    assert_eq!(blob.lookup(0), &[0x41]);
}

#[test]
fn vim_movement_has_priority_over_ascii_editing() {
    let mut input = InputState {
        key_bindings: KeyBindings::Vim,
        mode_ascii: true,
        cur: 1,
        ..InputState::default()
    };
    let mut blob = test_blob(&[0x41, 0x42]);
    let mut view = test_view(2, 16, 6);
    let mut quit = false;
    let mut keys = [Some(Key::Char('h'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("movement expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("movement should be handled");

    assert_eq!(input.cur, 0);
    assert_eq!(blob.lookup(0), &[0x41, 0x42]);
}
