#![allow(dead_code)]

#[path = "../src/ansi.rs"]
mod ansi;
#[path = "../src/blob.rs"]
mod blob;
#[path = "../src/common.rs"]
mod common;
#[path = "../src/shortcuts.rs"]
mod shortcuts;
#[path = "../src/theme.rs"]
mod theme;
#[path = "../src/view.rs"]
mod view;

mod input {
    include!("../src/input.rs");

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::theme::Theme;
        use crate::view::View;

        include!("input_tests/basic_and_standard.rs");
        include!("input_tests/vim_mode.rs");
        include!("input_tests/standard_save.rs");
    }
}
