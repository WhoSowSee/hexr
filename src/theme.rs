use crate::ansi;

pub(crate) struct Theme {
    pub(crate) normal: &'static str,
    pub(crate) red: &'static str,
    pub(crate) yellow: &'static str,
    pub(crate) blue: &'static str,
    pub(crate) cyan: &'static str,
    pub(crate) reset: &'static str,
}

impl Theme {
    pub(crate) const fn terminal() -> Self {
        Self {
            normal: ansi::COLOR_NORMAL,
            red: ansi::COLOR_RED,
            yellow: ansi::COLOR_YELLOW,
            blue: ansi::COLOR_BLUE,
            cyan: ansi::COLOR_CYAN,
            reset: ansi::COLOR_NORMAL,
        }
    }

    pub(crate) fn available_names() -> &'static [&'static str] {
        &[
            "terminal",
            "kanagawa",
            "tokyonight",
            "catppuccin",
            "gruvbox",
            "material-ocean",
            "nord",
            "monokai",
        ]
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match canonicalize(name).as_str() {
            "terminal" | "default" => Some(Self::terminal()),
            "kanagawa" => Some(Self::kanagawa()),
            "tokyonight" => Some(Self::tokyonight()),
            "catppuccin" => Some(Self::catppuccin()),
            "gruvbox" => Some(Self::gruvbox()),
            "materialocean" => Some(Self::material_ocean()),
            "nord" => Some(Self::nord()),
            "monokai" => Some(Self::monokai()),
            _ => None,
        }
    }

    const fn kanagawa() -> Self {
        Self {
            normal: "\x1b[38;2;220;215;186m",
            red: "\x1b[38;2;195;64;67m",
            yellow: "\x1b[38;2;192;163;110m",
            blue: "\x1b[38;2;126;156;216m",
            cyan: "\x1b[38;2;122;168;159m",
            reset: ansi::COLOR_NORMAL,
        }
    }

    const fn tokyonight() -> Self {
        Self {
            normal: "\x1b[38;2;192;202;245m",
            red: "\x1b[38;2;247;118;142m",
            yellow: "\x1b[38;2;224;175;104m",
            blue: "\x1b[38;2;122;162;247m",
            cyan: "\x1b[38;2;125;207;255m",
            reset: ansi::COLOR_NORMAL,
        }
    }

    const fn catppuccin() -> Self {
        Self {
            normal: "\x1b[38;2;205;214;244m",
            red: "\x1b[38;2;243;139;168m",
            yellow: "\x1b[38;2;249;226;175m",
            blue: "\x1b[38;2;137;180;250m",
            cyan: "\x1b[38;2;148;226;213m",
            reset: ansi::COLOR_NORMAL,
        }
    }

    const fn gruvbox() -> Self {
        Self {
            normal: "\x1b[38;2;235;219;178m",
            red: "\x1b[38;2;251;73;52m",
            yellow: "\x1b[38;2;250;189;47m",
            blue: "\x1b[38;2;131;165;152m",
            cyan: "\x1b[38;2;142;192;124m",
            reset: ansi::COLOR_NORMAL,
        }
    }

    const fn material_ocean() -> Self {
        Self {
            normal: "\x1b[38;2;176;190;197m",
            red: "\x1b[38;2;240;113;120m",
            yellow: "\x1b[38;2;255;203;107m",
            blue: "\x1b[38;2;130;170;255m",
            cyan: "\x1b[38;2;137;221;255m",
            reset: ansi::COLOR_NORMAL,
        }
    }

    const fn nord() -> Self {
        Self {
            normal: "\x1b[38;2;216;222;233m",
            red: "\x1b[38;2;191;97;106m",
            yellow: "\x1b[38;2;235;203;139m",
            blue: "\x1b[38;2;94;129;172m",
            cyan: "\x1b[38;2;136;192;208m",
            reset: ansi::COLOR_NORMAL,
        }
    }

    const fn monokai() -> Self {
        Self {
            normal: "\x1b[38;2;248;248;242m",
            red: "\x1b[38;2;249;38;114m",
            yellow: "\x1b[38;2;230;219;116m",
            blue: "\x1b[38;2;120;220;232m",
            cyan: "\x1b[38;2;161;239;228m",
            reset: ansi::COLOR_NORMAL,
        }
    }
}

fn canonicalize(input: &str) -> String {
    input
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_')
        .collect()
}
