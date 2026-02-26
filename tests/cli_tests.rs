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
fn accepts_vim_short_flag() {
    let out = run_hexr(&["--vim", "--help"]);
    assert!(out.status.success());
}

#[test]
fn accepts_simple_view_flag() {
    let out = run_hexr(&["--view=simple", "--help"]);
    assert!(out.status.success());
}

#[test]
fn accepts_pretty_view_flag() {
    let out = run_hexr(&["--view=pretty", "--help"]);
    assert!(out.status.success());
}

#[test]
fn accepts_simple_alias_flag() {
    let out = run_hexr(&["--simple", "--help"]);
    assert!(out.status.success());
}

#[test]
fn accepts_pretty_alias_flag() {
    let out = run_hexr(&["--pretty", "--help"]);
    assert!(out.status.success());
}

#[test]
fn rejects_unknown_keymap() {
    let out = run_hexr(&["--keymap=invalid-keymap"]);
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout).to_lowercase();
    let stderr = String::from_utf8_lossy(&out.stderr).to_lowercase();
    assert!(stderr.contains("unknown keymap") || stdout.contains("unknown keymap"));
}

#[test]
fn rejects_unknown_view() {
    let out = run_hexr(&["--view=legacy"]);
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout).to_lowercase();
    let stderr = String::from_utf8_lossy(&out.stderr).to_lowercase();
    assert!(stderr.contains("unknown view") || stdout.contains("unknown view"));
}
