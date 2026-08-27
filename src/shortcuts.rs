pub(crate) struct ShortcutEntry {
    pub(crate) keys: &'static str,
    pub(crate) description: &'static str,
}

pub(crate) const HELP_SHARED_TITLE: &str = "shared keys (standard & vim)";
pub(crate) const HELP_STANDARD_TITLE: &str = "standard keymap (default)";
pub(crate) const HELP_VIM_TITLE: &str = "vim keymap (--keymap vim)";

pub(crate) const SHARED_SHORTCUTS: &[ShortcutEntry] = &[
    ShortcutEntry {
        keys: "arrow keys",
        description: "move cursor",
    },
    ShortcutEntry {
        keys: "escape",
        description: "abort selection / reset soft input state",
    },
    ShortcutEntry {
        keys: "backspace",
        description: "delete previous byte or selection",
    },
    ShortcutEntry {
        keys: "delete",
        description: "delete current byte or selection",
    },
    ShortcutEntry {
        keys: ":",
        description: "enter command",
    },
    ShortcutEntry {
        keys: "/",
        description: "search",
    },
    ShortcutEntry {
        keys: "~",
        description: "toggle shortcuts popup",
    },
    ShortcutEntry {
        keys: "n N",
        description: "jump to next/previous match",
    },
    ShortcutEntry {
        keys: "[ ]",
        description: "increase/decrease number of columns",
    },
    ShortcutEntry {
        keys: "ctrl+g",
        description: "show file name and current position",
    },
    ShortcutEntry {
        keys: "ctrl+l",
        description: "redraw screen",
    },
];

pub(crate) const STANDARD_SHORTCUTS: &[ShortcutEntry] = &[
    ShortcutEntry {
        keys: "tab",
        description: "switch between hex and ascii input",
    },
    ShortcutEntry {
        keys: "ctrl+q",
        description: "quit",
    },
    ShortcutEntry {
        keys: "ctrl+w ctrl+e",
        description: "jump to start/end of screen/file",
    },
    ShortcutEntry {
        keys: "ctrl+k ctrl+j",
        description: "scroll up/down one page",
    },
    ShortcutEntry {
        keys: "ctrl+d",
        description: "delete current byte or selection",
    },
    ShortcutEntry {
        keys: "ctrl+n",
        description: "switch between replace and insert modes",
    },
    ShortcutEntry {
        keys: "ctrl+s",
        description: "save",
    },
    ShortcutEntry {
        keys: "ctrl+f",
        description: "search",
    },
    ShortcutEntry {
        keys: "ctrl+z ctrl+y",
        description: "undo/redo",
    },
    ShortcutEntry {
        keys: "ctrl+c/x/v",
        description: "copy/cut/paste",
    },
    ShortcutEntry {
        keys: "ctrl+p",
        description: "paste and move cursor",
    },
    ShortcutEntry {
        keys: "ctrl+t",
        description: "start/stop selection",
    },
    ShortcutEntry {
        keys: "ctrl+a",
        description: "select all",
    },
    ShortcutEntry {
        keys: "ctrl+o",
        description: "suspend editor; use \"fg\" to continue",
    },
    ShortcutEntry {
        keys: "+ -",
        description: "increment/decrement current byte",
    },
];

pub(crate) const VIM_SHORTCUTS: &[ShortcutEntry] = &[
    ShortcutEntry {
        keys: "t",
        description: "switch between hex and ascii input",
    },
    ShortcutEntry {
        keys: "q",
        description: "quit",
    },
    ShortcutEntry {
        keys: "h j k l",
        description: "move cursor",
    },
    ShortcutEntry {
        keys: "i",
        description: "switch between replace and insert modes",
    },
    ShortcutEntry {
        keys: "u r",
        description: "undo/redo",
    },
    ShortcutEntry {
        keys: "v",
        description: "start a selection",
    },
    ShortcutEntry {
        keys: "x",
        description: "delete current byte or selection",
    },
    ShortcutEntry {
        keys: "s",
        description: "substitute current byte or selection",
    },
    ShortcutEntry {
        keys: "y",
        description: "copy current byte or selection to clipboard",
    },
    ShortcutEntry {
        keys: "p",
        description: "paste",
    },
    ShortcutEntry {
        keys: "P",
        description: "paste and move cursor",
    },
    ShortcutEntry {
        keys: "ctrl+w ctrl+e",
        description: "scroll up/down one page",
    },
    ShortcutEntry {
        keys: "g G",
        description: "jump to start/end of screen or file",
    },
    ShortcutEntry {
        keys: "^ $",
        description: "jump to start/end of current line",
    },
    ShortcutEntry {
        keys: "ctrl+z",
        description: "suspend editor; use \"fg\" to continue",
    },
    ShortcutEntry {
        keys: "ctrl+a ctrl+d",
        description: "increment/decrement current byte",
    },
];
