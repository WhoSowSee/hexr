use std::process::Command;

fn run_hexr(args: &[&str]) -> std::process::Output {
    let exe = env!("CARGO_BIN_EXE_hexr");
    Command::new(exe)
        .args(args)
        .output()
        .expect("failed to run hexr")
}

#[test]
fn help_documents_defaults_and_shortcuts() {
    let out = run_hexr(&["--help"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(stdout.contains("default keymap: standard"));
    assert!(stdout.contains("default view: pretty"));
    assert!(stdout.contains("x [filename]     save and quit"));
    assert!(stdout.contains("~                toggle shortcuts popup"));
}

#[test]
fn accepts_supported_keymap_and_view_flags() {
    assert!(
        run_hexr(&["--keymap", "vim", "--view", "simple", "--help"])
            .status
            .success()
    );
    assert!(run_hexr(&["-w", "pretty", "--help"]).status.success());
}
