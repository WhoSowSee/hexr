#![allow(dead_code)]

#[path = "../src/common.rs"]
mod common;

mod blob {
    include!("../src/blob.rs");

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

        #[test]
        fn unnamed_empty_buffer_is_saved_after_roundtrip_edits() {
            let mut blob = Blob::default();

            blob.insert(0, b"A", true);
            assert!(!blob.is_saved());

            blob.delete(0, 1, true);
            assert!(blob.is_saved());
        }

    }
}
