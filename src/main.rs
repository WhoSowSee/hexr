mod ansi;
mod blob;
mod common;
mod input;
mod term;
mod theme;
mod view;

use std::env;
use std::io::{self, IsTerminal, Read};
use std::process::ExitCode;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::blob::Blob;
use crate::input::{InputOutcome, InputState, Key};
use crate::term::TermState;
use crate::theme::Theme;
use crate::view::View;

struct EventReader {
    pending_resize: bool,
}

impl EventReader {
    fn new() -> Self {
        Self {
            pending_resize: true,
        }
    }

    fn read_key(&mut self) -> io::Result<Option<Key>> {
        loop {
            let event = event::read()?;
            match event {
                Event::Resize(_, _) => {
                    self.pending_resize = true;
                    return Ok(None);
                }
                Event::Key(k) => {
                    if !matches!(k.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                        continue;
                    }
                    let mapped = match k.code {
                        KeyCode::Esc => Key::Esc,
                        KeyCode::Backspace => Key::Backspace,
                        KeyCode::Enter => Key::Enter,
                        KeyCode::Tab => Key::Tab,
                        KeyCode::Delete => Key::Delete,
                        KeyCode::Up => Key::Up,
                        KeyCode::Down => Key::Down,
                        KeyCode::Right => Key::Right,
                        KeyCode::Left => Key::Left,
                        KeyCode::PageUp => Key::PgUp,
                        KeyCode::PageDown => Key::PgDown,
                        KeyCode::Home => Key::Home,
                        KeyCode::End => Key::End,
                        KeyCode::Char(c) => {
                            if k.modifiers.contains(KeyModifiers::CONTROL) {
                                Key::Ctrl(c.to_ascii_lowercase())
                            } else {
                                Key::Char(c)
                            }
                        }
                        _ => continue,
                    };
                    return Ok(Some(mapped));
                }
                _ => {}
            }
        }
    }
}

struct TerminalGuard<'a> {
    term: &'a TermState,
}

impl Drop for TerminalGuard<'_> {
    fn drop(&mut self) {
        let _ = self.term.text(true);
    }
}

fn version() {
    println!("This is hexr version 2026.01.11-rs.");
}

fn help(st: i32) -> ! {
    let tty = io::stdout().is_terminal();
    let y = if tty { ansi::COLOR_YELLOW } else { "" };
    let g = if tty { ansi::COLOR_GREEN } else { "" };
    let n = if tty { ansi::COLOR_NORMAL } else { "" };

    println!();
    println!("    {g}hexr: a minimalistic hex editor{n}");
    println!("    ------------------------------");
    println!();
    println!("    {y}invocation:{n} hexr [filename]");
    println!("    {y}invocation:{n} [command] | hexr");
    println!("    {y}invocation:{n} hexr [--theme <name>|--theme=<name>] [filename]");
    println!(
        "                  themes: terminal, kanagawa, tokyonight, catppuccin, gruvbox, material-ocean, nord, monokai"
    );
    println!("                  default: terminal color scheme");
    println!();
    println!("    {y}keys:{n}");
    println!();
    println!("q               quit");
    println!();
    println!("h, j, k, l      move cursor");
    println!("(hex digits)    edit bytes (in hex mode)");
    println!("(printable)     edit bytes (in ascii mode)");
    println!("i               switch between replace and insert modes");
    println!("tab             switch between hex and ascii input");
    println!();
    println!("u               undo");
    println!("ctrl+r          redo");
    println!();
    println!("v               start a selection");
    println!("escape          abort a selection");
    println!("x               delete current byte or selection");
    println!("s               substitute current byte or selection");
    println!("y               copy current byte or selection to clipboard");
    println!("p               paste");
    println!("P               paste and move cursor");
    println!();
    println!("], [            increase/decrease number of columns");
    println!();
    println!("ctrl+u, ctrl+d  scroll up/down one page");
    println!("g, G            jump to start/end of screen or file");
    println!("^, $            jump to start/end of current line");
    println!();
    println!(":               enter command (see below)");
    println!();
    println!("/x (hex string) search for hexadecimal bytes");
    println!("/s (characters) search for unicode string (utf8)");
    println!("/w (characters) search for unicode string (ucs2)");
    println!("n, N            jump to next/previous match");
    println!();
    println!("ctrl+a, ctrl+x  increment/decrement current byte");
    println!();
    println!("ctrl+g          show file name and current position");
    println!("ctrl+z          suspend editor; use \"fg\" to continue");
    println!();
    println!("    {y}commands:{n}");
    println!();
    println!("(offset)        jump to offset (supports hex/dec/oct)");
    println!("q               quit");
    println!("w [filename]    save");
    println!("wq [filename]   save and quit");
    println!("colors y/n      toggle colors");
    println!();

    std::process::exit(st);
}

#[derive(Clone, Debug)]
struct CliOptions {
    filename: Option<String>,
    theme: Theme,
}

fn parse_args() -> Result<CliOptions, String> {
    let mut filename: Option<String> = None;
    let mut theme = Theme::terminal();
    let mut parse_flags = true;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        if arg == "--" {
            parse_flags = false;
            continue;
        }
        if parse_flags && (arg == "-h" || arg == "--help") {
            help(0);
        }
        if parse_flags && (arg == "-v" || arg == "--version") {
            version();
            std::process::exit(0);
        }
        if parse_flags && (arg == "--theme" || arg == "-t") {
            let Some(name) = args.next() else {
                return Err("missing value for --theme".to_string());
            };
            theme = Theme::from_name(&name).ok_or_else(|| {
                format!(
                    "unknown theme \"{name}\". Available: {}",
                    Theme::available_names().join(", ")
                )
            })?;
            continue;
        }
        if parse_flags && let Some(name) = arg.strip_prefix("--theme=") {
            theme = Theme::from_name(name).ok_or_else(|| {
                format!(
                    "unknown theme \"{name}\". Available: {}",
                    Theme::available_names().join(", ")
                )
            })?;
            continue;
        }
        if parse_flags && arg.starts_with('-') {
            return Err(format!("unknown option: {arg}"));
        }
        if filename.is_none() {
            filename = Some(arg);
        } else {
            return Err("too many positional arguments".to_string());
        }
    }
    Ok(CliOptions { filename, theme })
}

#[cfg(unix)]
fn suspend_terminal(term: &TermState, view: &mut View, reader: &mut EventReader) -> io::Result<()> {
    term.text(true)?;
    unsafe {
        libc::raise(libc::SIGSTOP);
    }
    term.visual()?;
    view.dirty_from(0);
    reader.pending_resize = true;
    Ok(())
}

#[cfg(not(unix))]
fn suspend_terminal(
    _term: &TermState,
    view: &mut View,
    _reader: &mut EventReader,
) -> io::Result<()> {
    view.error("suspend is not supported on this platform.");
    Ok(())
}

fn run() -> io::Result<()> {
    let cli = match parse_args() {
        Ok(opts) => opts,
        Err(msg) => {
            eprintln!("{msg}");
            help(1);
        }
    };

    let mut blob = Blob::default();
    if !io::stdin().is_terminal() {
        if cli.filename.is_some() {
            help(1);
        }
        let mut stdin = io::stdin().lock();
        let mut buf = Vec::new();
        stdin.read_to_end(&mut buf)?;
        blob.load_stream(buf.as_slice())?;
    } else {
        blob.load(cli.filename.as_deref())?;
    }

    let mut term = TermState::default();
    term.init();
    term.visual()?;
    let _guard = TerminalGuard { term: &term };

    let mut view = View::new(term.is_basic, cli.theme);
    let mut input = InputState::default();
    let mut reader = EventReader::new();
    let mut quit = false;

    loop {
        if reader.pending_resize {
            let (w, h) = term.size()?;
            view.width = w;
            view.height = h;
            view.recompute(true, &blob, &input);
            reader.pending_resize = false;
        }

        debug_assert!(input.cur >= view.start && input.cur < view.start + view.rows * view.cols);
        view.update(&blob, &input, term.is_basic);

        if quit {
            break;
        }

        let mut key_read = || reader.read_key();
        match input.get(&mut blob, &mut view, &mut quit, &mut key_read)? {
            InputOutcome::Continue => {}
            InputOutcome::Suspend => suspend_terminal(&term, &mut view, &mut reader)?,
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
