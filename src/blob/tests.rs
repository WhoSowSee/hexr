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

#[test]
fn successful_fixed_size_save_clears_dirty_pages() {
    let path = std::env::temp_dir().join(format!(
        "hexr-fixed-save-dirty-pages-{}.bin",
        std::process::id()
    ));
    std::fs::write(&path, [0; 4]).expect("create temporary file");

    let mut blob = Blob {
        storage: BlobStorage::Fixed,
        data: vec![1, 2, 3, 4],
        filename: Some(path.to_string_lossy().into_owned()),
        dirty_pages: Some(vec![1]),
        saved_dist: 1,
        ..Blob::default()
    };

    assert!(blob.save(None).is_ok());

    assert_eq!(blob.dirty_pages.as_deref(), Some([0].as_slice()));
    let _ = std::fs::remove_file(path);
}

#[test]
fn fixed_size_save_as_writes_the_entire_buffer() {
    let path = std::env::temp_dir().join(format!(
        "hexr-fixed-save-as-{}.bin",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);

    let mut blob = Blob {
        storage: BlobStorage::Fixed,
        data: vec![1, 2, 3, 4],
        dirty_pages: Some(vec![0]),
        ..Blob::default()
    };

    assert!(blob.save(Some(&path.to_string_lossy())).is_ok());

    assert_eq!(std::fs::read(&path).expect("read saved file"), blob.data);
    let _ = std::fs::remove_file(path);
}

#[test]
fn failed_save_as_preserves_original_filename() {
    let mut blob = Blob {
        filename: Some("original.bin".to_string()),
        data: vec![1],
        saved_dist: 1,
        ..Blob::default()
    };
    let missing = std::env::temp_dir()
        .join(format!("hexr-missing-dir-{}", std::process::id()))
        .join("new.bin");

    let result = blob.save(Some(&missing.to_string_lossy()));

    assert!(matches!(result, Err(BlobSaveError::Nonexistent)));
    assert_eq!(blob.filename.as_deref(), Some("original.bin"));
    assert!(!blob.is_saved());
}
