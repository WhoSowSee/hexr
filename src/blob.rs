use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::FileTypeExt;

use crate::common::{CONFIG_LARGE_FILESIZE, ChangeType};

const PAGE_SIZE: usize = 0x1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobAlloc {
    Malloc,
    Mmap,
}

#[derive(Clone, Debug)]
struct Change {
    ty: ChangeType,
    pos: usize,
    data: Vec<u8>,
    len: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobSaveError {
    Filename,
    Nonexistent,
    Permissions,
    #[cfg_attr(not(unix), allow(dead_code))]
    Busy,
    Io,
}

#[derive(Clone, Debug)]
pub struct Blob {
    pub alloc: BlobAlloc,
    data: Vec<u8>,
    pub filename: Option<String>,
    dirty_pages: Option<Vec<u8>>,
    undo: Vec<Change>,
    redo: Vec<Change>,
    pub saved_dist: i64,
    pub clipboard: Vec<u8>,
}

impl Default for Blob {
    fn default() -> Self {
        Self {
            alloc: BlobAlloc::Malloc,
            data: Vec::new(),
            filename: None,
            dirty_pages: None,
            undo: Vec::new(),
            redo: Vec::new(),
            saved_dist: 0,
            clipboard: Vec::new(),
        }
    }
}

impl Blob {
    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn can_move(&self) -> bool {
        self.alloc == BlobAlloc::Malloc
    }

    pub fn is_saved(&self) -> bool {
        self.saved_dist == 0
    }

    fn ensure_range(&self, pos: usize, len: usize) {
        assert!(pos <= self.len());
        assert!(pos + len <= self.len());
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

    pub fn replace(&mut self, pos: usize, data: &[u8], save_history: bool) {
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

    pub fn insert(&mut self, pos: usize, data: &[u8], save_history: bool) {
        assert!(pos <= self.len());
        assert!(!data.is_empty());
        assert!(self.can_move());
        assert!(self.dirty_pages.is_none());

        if save_history {
            self.redo.clear();
            let inverse = self.inverse_change(ChangeType::Insert, pos, data.len());
            self.undo.push(inverse);
            self.saved_dist += 1;
        }

        self.data.splice(pos..pos, data.iter().copied());
    }

    pub fn delete(&mut self, pos: usize, len: usize, save_history: bool) {
        self.ensure_range(pos, len);
        assert!(len > 0);
        assert!(self.can_move());
        assert!(self.dirty_pages.is_none());

        if save_history {
            self.redo.clear();
            let inverse = self.inverse_change(ChangeType::Delete, pos, len);
            self.undo.push(inverse);
            self.saved_dist += 1;
        }

        self.data.drain(pos..pos + len);
    }

    pub fn undo(&mut self) -> Option<usize> {
        let change = self.undo.pop()?;
        let inverse = self.inverse_change(change.ty, change.pos, change.len);
        self.redo.push(inverse);
        let pos = change.pos;
        self.apply_change(&change);
        self.saved_dist -= 1;
        Some(pos)
    }

    pub fn redo(&mut self) -> Option<usize> {
        let change = self.redo.pop()?;
        let inverse = self.inverse_change(change.ty, change.pos, change.len);
        self.undo.push(inverse);
        let pos = change.pos;
        self.apply_change(&change);
        self.saved_dist += 1;
        Some(pos)
    }

    pub fn yank(&mut self, pos: usize, len: usize) {
        self.clipboard.clear();
        if pos >= self.len() {
            return;
        }
        let end = pos.saturating_add(len).min(self.len());
        self.clipboard.extend_from_slice(&self.data[pos..end]);
    }

    pub fn paste(&mut self, pos: usize, ty: ChangeType) -> usize {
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

    pub fn load(&mut self, filename: Option<&str>) -> io::Result<()> {
        self.alloc = BlobAlloc::Malloc;
        self.data.clear();
        self.dirty_pages = None;
        self.undo.clear();
        self.redo.clear();
        self.saved_dist = 0;
        self.clipboard.clear();

        let Some(name) = filename else {
            self.filename = None;
            return Ok(());
        };

        self.filename = Some(name.to_string());

        let path = Path::new(name);
        let metadata = match path.metadata() {
            Ok(m) => m,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(err) => return Err(err),
        };

        let mut file = File::open(path)?;
        let mut len = metadata.len() as usize;

        #[cfg(unix)]
        let is_block = metadata.file_type().is_block_device();
        #[cfg(not(unix))]
        let is_block = false;

        if metadata.is_file() {
            self.alloc = if len >= CONFIG_LARGE_FILESIZE {
                BlobAlloc::Mmap
            } else {
                BlobAlloc::Malloc
            };
        } else if is_block {
            len = file.seek(SeekFrom::End(0))? as usize;
            file.seek(SeekFrom::Start(0))?;
            self.alloc = BlobAlloc::Mmap;
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsupported file type",
            ));
        }

        if len > 0 {
            self.data.resize(len, 0);
            file.read_exact(&mut self.data)?;
        }

        if self.alloc == BlobAlloc::Mmap && len > 0 {
            let pages = len.div_ceil(PAGE_SIZE);
            self.dirty_pages = Some(vec![0; pages.div_ceil(8)]);
        }

        Ok(())
    }

    pub fn load_stream<R: Read>(&mut self, mut input: R) -> io::Result<()> {
        self.alloc = BlobAlloc::Malloc;
        self.data.clear();
        self.filename = None;
        self.dirty_pages = None;
        self.undo.clear();
        self.redo.clear();
        self.saved_dist = 0;
        self.clipboard.clear();

        input.read_to_end(&mut self.data)?;
        Ok(())
    }

    pub fn save(&mut self, filename: Option<&str>) -> Result<(), BlobSaveError> {
        if let Some(name) = filename {
            self.filename = Some(name.to_string());
        }

        let Some(path) = self.filename.clone() else {
            return Err(BlobSaveError::Filename);
        };

        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .map_err(map_open_error)?;

        let metadata = file.metadata().map_err(|_| BlobSaveError::Io)?;
        if metadata.is_file() {
            file.set_len(self.len() as u64)
                .map_err(|_| BlobSaveError::Io)?;
        }

        if let Some(dirty) = &self.dirty_pages {
            for i in (0..self.len()).step_by(PAGE_SIZE) {
                let page = i / PAGE_SIZE;
                let idx = page / 8;
                let bit = page % 8;
                if dirty[idx] & (1 << bit) == 0 {
                    continue;
                }
                let n = PAGE_SIZE.min(self.len() - i);
                file.seek(SeekFrom::Start(i as u64))
                    .map_err(|_| BlobSaveError::Io)?;
                file.write_all(&self.data[i..i + n])
                    .map_err(|_| BlobSaveError::Io)?;
            }
        } else {
            file.seek(SeekFrom::Start(0))
                .map_err(|_| BlobSaveError::Io)?;
            file.write_all(&self.data).map_err(|_| BlobSaveError::Io)?;
        }

        file.flush().map_err(|_| BlobSaveError::Io)?;
        self.saved_dist = 0;
        Ok(())
    }

    pub fn lookup(&self, pos: usize) -> &[u8] {
        assert!(pos < self.len());
        &self.data[pos..]
    }

    pub fn at(&self, pos: usize) -> u8 {
        self.lookup(pos)[0]
    }

    pub fn search(&self, needle: &[u8], start: usize, dir: isize) -> Option<usize> {
        let blen = self.len();
        if needle.is_empty() || needle.len() > blen {
            return None;
        }
        assert!(start < blen);
        assert!(dir == 1 || dir == -1);

        let nlen = needle.len();
        let matches_at =
            |i: usize| -> bool { i + nlen <= blen && &self.data[i..i + nlen] == needle };

        if dir > 0 {
            for i in start..blen {
                if matches_at(i) {
                    return Some(i);
                }
            }
            for i in 0..start {
                if matches_at(i) {
                    return Some(i);
                }
            }
        } else {
            let mut i = start as isize;
            while i >= 0 {
                let idx = i as usize;
                if matches_at(idx) {
                    return Some(idx);
                }
                i -= 1;
            }
            let mut i = blen as isize - 1;
            while i > start as isize {
                let idx = i as usize;
                if matches_at(idx) {
                    return Some(idx);
                }
                i -= 1;
            }
        }

        None
    }
}

fn map_open_error(err: io::Error) -> BlobSaveError {
    match err.kind() {
        io::ErrorKind::NotFound => BlobSaveError::Nonexistent,
        io::ErrorKind::PermissionDenied => BlobSaveError::Permissions,
        _ => {
            #[cfg(unix)]
            {
                if err.raw_os_error() == Some(libc::ETXTBSY) {
                    return BlobSaveError::Busy;
                }
            }
            BlobSaveError::Io
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_insert_delete_undo_redo() {
        let mut blob = Blob::default();
        blob.insert(0, &[0x01, 0x02, 0x03], true);
        assert_eq!(blob.data, vec![0x01, 0x02, 0x03]);

        blob.replace(1, &[0xaa], true);
        assert_eq!(blob.data, vec![0x01, 0xaa, 0x03]);

        blob.delete(0, 1, true);
        assert_eq!(blob.data, vec![0xaa, 0x03]);

        assert_eq!(blob.undo(), Some(0));
        assert_eq!(blob.data, vec![0x01, 0xaa, 0x03]);
        assert_eq!(blob.undo(), Some(1));
        assert_eq!(blob.data, vec![0x01, 0x02, 0x03]);
        assert_eq!(blob.redo(), Some(1));
        assert_eq!(blob.data, vec![0x01, 0xaa, 0x03]);
    }

    #[test]
    fn search_wraps_both_directions() {
        let mut blob = Blob::default();
        blob.insert(0, b"abc--abc", false);
        assert_eq!(blob.search(b"abc", 1, 1), Some(5));
        assert_eq!(blob.search(b"abc", 6, -1), Some(5));
        assert_eq!(blob.search(b"bc", 0, -1), Some(6));
    }

    #[test]
    fn paste_replace_uses_min_remaining() {
        let mut blob = Blob::default();
        blob.insert(0, &[1, 2, 3], false);
        blob.clipboard = vec![9, 8, 7, 6];
        let pasted = blob.paste(2, ChangeType::Replace);
        assert_eq!(pasted, 4);
        assert_eq!(blob.data, vec![1, 2, 9]);
    }
}
