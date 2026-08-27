use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::FileTypeExt;

use crate::common::{CONFIG_LARGE_FILESIZE, ChangeType};

const PAGE_SIZE: usize = 0x1000;

#[derive(PartialEq, Eq)]
enum BlobStorage {
    Resizable,
    Fixed,
}

struct Change {
    ty: ChangeType,
    pos: usize,
    data: Vec<u8>,
    len: usize,
}

pub(crate) enum BlobSaveError {
    Filename,
    Nonexistent,
    Permissions,
    #[cfg(unix)]
    Busy,
    Io,
}

pub(crate) struct Blob {
    storage: BlobStorage,
    data: Vec<u8>,
    pub(crate) filename: Option<String>,
    started_empty_unnamed: bool,
    dirty_pages: Option<Vec<u8>>,
    undo: Vec<Change>,
    redo: Vec<Change>,
    saved_dist: i64,
    pub(crate) clipboard: Vec<u8>,
}

impl Default for Blob {
    fn default() -> Self {
        Self {
            storage: BlobStorage::Resizable,
            data: Vec::new(),
            filename: None,
            started_empty_unnamed: true,
            dirty_pages: None,
            undo: Vec::new(),
            redo: Vec::new(),
            saved_dist: 0,
            clipboard: Vec::new(),
        }
    }
}

impl Blob {
    pub(crate) fn len(&self) -> usize {
        self.data.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub(crate) fn can_resize(&self) -> bool {
        self.storage == BlobStorage::Resizable
    }

    pub(crate) fn is_fixed_size(&self) -> bool {
        self.storage == BlobStorage::Fixed
    }

    pub(crate) fn is_saved(&self) -> bool {
        self.saved_dist == 0 || self.matches_pristine_empty_unnamed_state()
    }

    fn matches_pristine_empty_unnamed_state(&self) -> bool {
        self.started_empty_unnamed && self.filename.is_none() && self.data.is_empty()
    }

    fn ensure_range(&self, pos: usize, len: usize) {
        assert!(pos <= self.len());
        assert!(pos + len <= self.len());
    }

    fn clear_contents(&mut self) {
        self.storage = BlobStorage::Resizable;
        self.data.clear();
        self.dirty_pages = None;
        self.undo.clear();
        self.redo.clear();
        self.saved_dist = 0;
        self.clipboard.clear();
    }

    fn inverse_change(&self, ty: ChangeType, pos: usize, len: usize) -> Change {
        let mut out = Change {
            ty,
            pos,
            data: Vec::new(),
            len,
        };
        match ty {
            ChangeType::Delete => {
                out.ty = ChangeType::Insert;
                out.data.extend_from_slice(&self.data[pos..pos + len]);
            }
            ChangeType::Replace => {
                out.data.extend_from_slice(&self.data[pos..pos + len]);
            }
            ChangeType::Insert => {
                out.ty = ChangeType::Delete;
            }
        }
        out
    }

    fn apply_change(&mut self, change: &Change) {
        match change.ty {
            ChangeType::Replace => self.replace(change.pos, &change.data, false),
            ChangeType::Insert => self.insert(change.pos, &change.data, false),
            ChangeType::Delete => self.delete(change.pos, change.len, false),
        }
    }

    fn mark_dirty(&mut self, pos: usize, len: usize) {
        if len == 0 {
            return;
        }
        let Some(bits) = self.dirty_pages.as_mut() else {
            return;
        };
        let first = pos / PAGE_SIZE;
        let last_exclusive = (pos + len).div_ceil(PAGE_SIZE);
        for page in first..last_exclusive {
            let idx = page / 8;
            let bit = page % 8;
            bits[idx] |= 1 << bit;
        }
    }

    pub(crate) fn replace(&mut self, pos: usize, data: &[u8], save_history: bool) {
        self.ensure_range(pos, data.len());
        if data.is_empty() {
            return;
        }

        if save_history {
            self.redo.clear();
            let inverse = self.inverse_change(ChangeType::Replace, pos, data.len());
            self.undo.push(inverse);
            self.saved_dist += 1;
        }

        self.mark_dirty(pos, data.len());
        self.data[pos..pos + data.len()].copy_from_slice(data);
    }

    pub(crate) fn insert(&mut self, pos: usize, data: &[u8], save_history: bool) {
        assert!(pos <= self.len());
        assert!(!data.is_empty());
        assert!(self.can_resize());
        assert!(self.dirty_pages.is_none());

        if save_history {
            self.redo.clear();
            let inverse = self.inverse_change(ChangeType::Insert, pos, data.len());
            self.undo.push(inverse);
            self.saved_dist += 1;
        }

        self.data.splice(pos..pos, data.iter().copied());
    }

    pub(crate) fn delete(&mut self, pos: usize, len: usize, save_history: bool) {
        self.ensure_range(pos, len);
        assert!(len > 0);
        assert!(self.can_resize());
        assert!(self.dirty_pages.is_none());

        if save_history {
            self.redo.clear();
            let inverse = self.inverse_change(ChangeType::Delete, pos, len);
            self.undo.push(inverse);
            self.saved_dist += 1;
        }

        self.data.drain(pos..pos + len);
    }

    pub(crate) fn undo(&mut self) -> Option<usize> {
        let change = self.undo.pop()?;
        let inverse = self.inverse_change(change.ty, change.pos, change.len);
        self.redo.push(inverse);
        let pos = change.pos;
        self.apply_change(&change);
        self.saved_dist -= 1;
        Some(pos)
    }

    pub(crate) fn redo(&mut self) -> Option<usize> {
        let change = self.redo.pop()?;
        let inverse = self.inverse_change(change.ty, change.pos, change.len);
        self.undo.push(inverse);
        let pos = change.pos;
        self.apply_change(&change);
        self.saved_dist += 1;
        Some(pos)
    }

    pub(crate) fn yank(&mut self, pos: usize, len: usize) {
        self.clipboard.clear();
        if pos >= self.len() {
            return;
        }
        let end = pos.saturating_add(len).min(self.len());
        self.clipboard.extend_from_slice(&self.data[pos..end]);
    }

    pub(crate) fn paste(&mut self, pos: usize, ty: ChangeType) -> usize {
        if self.clipboard.is_empty() {
            return 0;
        }

        match ty {
            ChangeType::Replace => {
                let available = self.len().saturating_sub(pos);
                let replace_len = self.clipboard.len().min(available);
                let buf = self.clipboard[..replace_len].to_vec();
                self.replace(pos, &buf, true);
            }
            ChangeType::Insert => {
                let buf = self.clipboard.clone();
                self.insert(pos, &buf, true);
            }
            ChangeType::Delete => unreachable!("paste does not use delete operation"),
        }

        self.clipboard.len()
    }

    pub(crate) fn lookup(&self, pos: usize) -> &[u8] {
        assert!(pos < self.len());
        &self.data[pos..]
    }

    pub(crate) fn at(&self, pos: usize) -> u8 {
        self.lookup(pos)[0]
    }

    pub(crate) fn search(&self, needle: &[u8], start: usize, dir: isize) -> Option<usize> {
        let blob_len = self.len();
        if needle.is_empty() || needle.len() > blob_len {
            return None;
        }
        assert!(start < blob_len);
        assert!(dir == 1 || dir == -1);

        let needle_len = needle.len();
        let matches_at = |index: usize| {
            index + needle_len <= blob_len && &self.data[index..index + needle_len] == needle
        };

        if dir > 0 {
            (start..blob_len)
                .chain(0..start)
                .find(|&index| matches_at(index))
        } else {
            (0..=start)
                .rev()
                .chain((start + 1..blob_len).rev())
                .find(|&index| matches_at(index))
        }
    }
}

include!("blob/io.rs");

#[cfg(test)]
mod tests {
    include!("blob/tests.rs");
}
