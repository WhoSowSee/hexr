use std::process::Command;

fn run_hexr(args: &[&str]) -> std::process::Output {
    let exe = env!("CARGO_BIN_EXE_hexr");
    Command::new(exe)
        .args(args)
        .output()
        .expect("failed to run hexr")
}

#[test]
fn help_shows_default_standard_keymap() {
    let out = run_hexr(&["--help"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("default keymap: standard"));
    assert!(stdout.contains("default view: pretty"));
}

#[test]
fn accepts_vim_via_keymap_flag() {
    let out = run_hexr(&["--keymap", "vim", "--help"]);
    assert!(out.status.success());
}

#[test]
fn accepts_simple_view_flag() {
    let out = run_hexr(&["--view", "simple", "--help"]);
    assert!(out.status.success());
}

#[test]
fn accepts_view_short_flag() {
    let out = run_hexr(&["-w", "pretty", "--help"]);
    assert!(out.status.success());
}

#[test]
fn accepts_pretty_view_flag() {
    let out = run_hexr(&["--view", "pretty", "--help"]);
    assert!(out.status.success());
}

#[test]
fn help_mentions_x_command_alias() {
    let out = run_hexr(&["--help"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("x [filename]     save and quit"));
}

#[test]
fn help_mentions_shortcuts_popup_toggle() {
    let out = run_hexr(&["--help"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("~                toggle shortcuts popup"));
}
