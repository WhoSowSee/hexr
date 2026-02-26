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
use crate::input::{InputOutcome, InputState, Key, KeyBindings};
use crate::term::TermState;
use crate::theme::Theme;
use crate::view::{View, ViewStyle};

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
                        KeyCode::Insert => Key::Insert,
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
    println!(
        "{} {}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
}

fn help(st: i32) -> ! {
    let tty = io::stdout().is_terminal();
    let y = if tty { ansi::COLOR_YELLOW } else { "" };
    let g = if tty { ansi::COLOR_GREEN } else { "" };
    let n = if tty { ansi::COLOR_NORMAL } else { "" };

    println!();
    println!("    {g}hexr: a minimalistic terminal hex editor{n}");
    println!("    -------------------------------");
    println!();
    println!("    {y}invocation:{n} hexr");
    println!("    {y}invocation:{n} hexr [filename]");
    println!("    {y}invocation:{n} [command] | hexr");
    println!("    {y}invocation:{n} hexr [--theme <name>] [filename]");
    println!("    {y}invocation:{n} hexr [--keymap <standard|vim>] [filename]");
    println!("    {y}invocation:{n} hexr [--view <pretty|simple>] [filename]");
    println!();
    println!(
        "                themes: terminal, kanagawa, tokyonight, catppuccin\n                 gruvbox, material-ocean, nord, monokai"
    );
    println!("                default theme: terminal color scheme");
    println!("                default keymap: standard");
    println!("                default view: pretty");
    println!();
    println!("    {y}shared keys (standard & vim):{n}");
    println!();
    println!("arrow keys      move cursor");
    println!("escape          abort selection / reset soft input state");
    println!(":               enter command");
    println!("/               search");
    println!("n N             jump to next/previous match");
    println!("[ ]             increase/decrease number of columns");
    println!("ctrl+g          show file name and current position");
    println!("ctrl+l          redraw screen");
    println!();
    println!("    {y}standard keymap (default):{n}");
    println!();
    println!("tab             switch between hex and ascii input");
    println!("ctrl+q          quit");
    println!("ctrl+w ctrl+e   jump to start/end of screen/file");
    println!("ctrl+k ctrl+j   scroll up/down one page");
    println!("ctrl+d          delete current byte or selection");
    println!("ctrl+n          switch between replace and insert modes");
    println!("ctrl+s          save");
    println!("ctrl+f          search");
    println!("ctrl+z          undo");
    println!("ctrl+y          redo");
    println!("ctrl+c/x/v      copy, cut, paste");
    println!("ctrl+p          paste and move cursor");
    println!("ctrl+t          start/stop selection");
    println!("ctrl+a          select all");
    println!("+ -             increment/decrement current byte");
    println!("ctrl+o          suspend editor; use \"fg\" to continue");
    println!();
    println!("    {y}vim keymap (--keymap vim):{n}");
    println!();
    println!("q               quit");
    println!("h j k l         move cursor");
    println!("i               switch between replace and insert modes");
    println!("u               undo");
    println!("r               redo");
    println!("t               switch between hex and ascii input");
    println!("v               start a selection");
    println!("x               delete current byte or selection");
    println!("s               substitute current byte or selection");
    println!("y               copy current byte or selection to clipboard");
    println!("p               paste");
    println!("P               paste and move cursor");
    println!("ctrl+w ctrl+e   scroll up/down one page");
    println!("g G             jump to start/end of screen or file");
    println!("^ $             jump to start/end of current line");
    println!("ctrl+a ctrl+d   increment/decrement current byte");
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
    println!("    {y}search syntax:{n}");
    println!();
    println!("/x (hex string) search for hexadecimal bytes");
    println!("/s (characters) search for unicode string (utf8)");
    println!("/w (characters) search for unicode string (ucs2)");

    std::process::exit(st);
}

#[derive(Clone, Debug)]
struct CliOptions {
    filename: Option<String>,
    theme: Theme,
    key_bindings: KeyBindings,
    view_style: ViewStyle,
}

fn parse_args() -> Result<CliOptions, String> {
    parse_args_from(env::args().skip(1))
}

fn parse_key_bindings(name: &str) -> Result<KeyBindings, String> {
    KeyBindings::from_name(name)
        .ok_or_else(|| format!("Unknown keymap \"{name}\". Available: standard, vim"))
}

fn parse_view_style(name: &str) -> Result<ViewStyle, String> {
    ViewStyle::from_name(name).ok_or_else(|| {
        format!(
            "Unknown view \"{name}\". Available: {}",
            ViewStyle::available_names().join(", ")
        )
    })
}

fn parse_args_from<I>(args: I) -> Result<CliOptions, String>
where
    I: IntoIterator<Item = String>,
{
    let mut filename: Option<String> = None;
    let mut theme = Theme::terminal();
    let mut key_bindings = KeyBindings::default();
    let mut view_style = ViewStyle::default();
    let mut parse_flags = true;
    let mut args = args.into_iter();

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
        if parse_flags && (arg == "--keymap" || arg == "--keys" || arg == "-k") {
            let Some(name) = args.next() else {
                return Err("Missing value for --keymap".to_string());
            };
            key_bindings = parse_key_bindings(&name)?;
            continue;
        }
        if parse_flags && arg == "--view" {
            let Some(name) = args.next() else {
                return Err("Missing value for --view".to_string());
            };
            view_style = parse_view_style(&name)?;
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
        if parse_flags
            && let Some(name) = arg
                .strip_prefix("--keymap=")
                .or_else(|| arg.strip_prefix("--keys="))
        {
            key_bindings = parse_key_bindings(name)?;
            continue;
        }
        if parse_flags && let Some(name) = arg.strip_prefix("--view=") {
            view_style = parse_view_style(name)?;
            continue;
        }
        if parse_flags && arg == "--vim" {
            key_bindings = KeyBindings::Vim;
            continue;
        }
        if parse_flags && arg == "--simple" {
            view_style = ViewStyle::Simple;
            continue;
        }
        if parse_flags && arg == "--pretty" {
            view_style = ViewStyle::Pretty;
            continue;
        }
        if parse_flags && arg.starts_with('-') {
            return Err(format!("Unknown option: {arg}"));
        }
        if filename.is_none() {
            filename = Some(arg);
        } else {
            return Err("too many positional arguments".to_string());
        }
    }
    Ok(CliOptions {
        filename,
        theme,
        key_bindings,
        view_style,
    })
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
    view.style = cli.view_style;
    let mut input = InputState::with_key_bindings(cli.key_bindings);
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
