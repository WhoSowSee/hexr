#[test]
fn tilde_toggles_shortcuts_overlay() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0xaa]);
    let mut view = test_view(2, 16, 6);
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
    assert_eq!(blob.lookup(0), &[0xaa]);
}

#[test]
fn escape_closes_overlay_without_changing_selection() {
    let mut input = InputState::default();
    let mut blob = test_blob(b"AB");
    let mut view = test_view(2, 16, 6);
    let mut quit = false;
    input.do_select_all(&mut view, &blob);
    let mut keys = [Some(Key::Char('~')), Some(Key::Esc)].into_iter();
    let mut read_key = || Ok(keys.next().expect("two keys expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("tilde should open shortcuts");
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("escape should close shortcuts");

    assert!(!view.has_shortcuts_overlay());
    assert_eq!(input.mode, Mode::Select);
}

#[test]
fn standard_overlay_scrolls_without_moving_cursor() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0xaa]);
    let mut view = test_view(2, 16, 10);
    let mut quit = false;
    let mut keys = [Some(Key::Char('~')), Some(Key::Down)].into_iter();
    let mut read_key = || Ok(keys.next().expect("two keys expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("tilde should open shortcuts");
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("down should scroll shortcuts");

    assert!(view.has_shortcuts_overlay());
    assert!(view.shortcuts_scroll > 0);
    assert_eq!(input.cur, 0);
}

#[test]
fn scroll_key_at_limit_keeps_overlay_open() {
    let mut input = InputState::default();
    let mut blob = test_blob(&[0xaa]);
    let mut view = test_view(2, 16, 10);
    let mut quit = false;
    let mut keys = [Some(Key::Char('~')), Some(Key::End), Some(Key::Down)].into_iter();
    let mut read_key = || Ok(keys.next().expect("three keys expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("tilde should open shortcuts");
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("end should jump to bottom");
    let bottom = view.shortcuts_scroll;
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("down at bottom should be consumed");

    assert!(bottom > 0);
    assert!(view.has_shortcuts_overlay());
    assert_eq!(view.shortcuts_scroll, bottom);
    assert_eq!(input.cur, 0);
}

#[test]
fn vim_overlay_scrolls_with_vim_keys() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = test_blob(&[0x01, 0x02]);
    let mut view = test_view(2, 1, 10);
    let mut quit = false;
    let mut keys = [Some(Key::Char('~')), Some(Key::Char('j'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("two keys expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("tilde should open shortcuts");
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("j should scroll shortcuts");

    assert!(view.has_shortcuts_overlay());
    assert!(view.shortcuts_scroll > 0);
    assert_eq!(input.cur, 0);
}

#[test]
fn vim_action_closes_overlay_and_still_runs() {
    let mut input = InputState::with_key_bindings(KeyBindings::Vim);
    let mut blob = test_blob(&[0x01, 0x02]);
    let mut view = test_view(2, 1, 6);
    let mut quit = false;
    let mut keys = [Some(Key::Char('~')), Some(Key::Char('l'))].into_iter();
    let mut read_key = || Ok(keys.next().expect("two keys expected"));

    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("tilde should open shortcuts");
    input
        .get(&mut blob, &mut view, &mut quit, &mut read_key)
        .expect("vim movement should execute");

    assert!(!view.has_shortcuts_overlay());
    assert_eq!(input.cur, 1);
}
