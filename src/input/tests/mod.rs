use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::theme::Theme;
use crate::view::View;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

fn test_blob(data: &[u8]) -> Blob {
    let mut blob = Blob::default();
    if !data.is_empty() {
        blob.insert(0, data, false);
    }
    blob
}

fn test_view(rows: usize, cols: usize, height: usize) -> View {
    let mut view = View::with_style(false, Theme::terminal(), crate::view::ViewStyle::Pretty);
    view.rows = rows;
    view.cols = cols;
    view.height = height;
    view.dirty = vec![false; rows];
    view
}

fn temp_path(prefix: &str) -> PathBuf {
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("{prefix}-{}-{id}.bin", std::process::id()))
}

include!("parse.rs");
include!("quit_save.rs");
include!("shortcuts.rs");
include!("standard.rs");
include!("vim.rs");
