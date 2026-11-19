use super::*;

#[test]
fn new_file_is_verified_and_existing_names_or_invalid_paths_are_never_replaced() {
    let tree = Tree::new(b"original");
    let path = tree.root.join("new.hbtc");
    let saved = crate::create_file(&path, b"tc 1\n").unwrap();
    assert!(
        matches!(saved.disk.state(), DiskState::File { contents, .. } if contents.bytes.as_ref() == b"tc 1\n")
    );
    assert!(saved.remaining_backup.is_none());
    assert!(
        matches!(crate::create_file(&path, b"different"), Err(SaveError::Failed { cause, .. }) if cause.kind == FileErrorKind::NameOccupied)
    );
    assert_eq!(fs::read(&path).unwrap(), b"tc 1\n");
    assert!(crate::create_file(&tree.root.join("outside"), b"must not replace directory").is_err());
    assert!(tree.root.join("outside").is_dir());
    // PathBuf::join normalizes parent components for this verbatim Windows root.
    // Keep the invalid parent component intact until the file API validates it.
    let mut invalid = tree.root.as_os_str().to_os_string();
    invalid.push(r"\outside\..\new.csv");
    assert!(
        matches!(crate::create_file(Path::new(&invalid), b"bad path"), Err(SaveError::Failed { cause, .. }) if cause.kind == FileErrorKind::InvalidPath)
    );
    assert_eq!(fs::read(&tree.file).unwrap(), b"original");
}

#[test]
fn new_file_verification_failure_removes_only_its_own_file() {
    let tree = Tree::new(b"neighbor");
    let path = tree.root.join("new.csv");
    let _hook = hook(|stage, path, _| {
        if stage == Stage::NewFileFlushed {
            fs::write(path, b"corrupted same file").unwrap();
        }
    });
    let failure = crate::create_file(&path, b"expected bytes").unwrap_err();
    assert!(
        matches!(failure, SaveError::Failed { cause, cleanup_errors, .. }
        if cause.kind == FileErrorKind::VerificationMismatch && cleanup_errors.is_empty())
    );
    assert!(!path.exists());
    assert_eq!(fs::read(&tree.file).unwrap(), b"neighbor");
}

#[test]
fn new_file_replacement_during_verification_does_not_delete_the_replacement() {
    let tree = Tree::new(b"neighbor");
    let path = tree.root.join("new.csv");
    let moved = tree.root.join("moved-owned.csv");
    let moved_for_hook = moved.clone();
    let _hook = hook(move |stage, path, _| {
        if stage == Stage::NewFileFlushed {
            fs::rename(path, &moved_for_hook).unwrap();
            fs::write(path, b"external replacement").unwrap();
        }
    });
    let failure = crate::create_file(&path, b"expected bytes").unwrap_err();
    assert!(
        matches!(failure, SaveError::Failed { cause, cleanup_errors, .. }
        if cause.kind == FileErrorKind::VerificationMismatch
            && cleanup_errors.iter().any(|e| e.kind == FileErrorKind::TemporaryChanged))
    );
    assert_eq!(fs::read(&path).unwrap(), b"external replacement");
    assert_eq!(fs::read(&moved).unwrap(), b"expected bytes");
    assert_eq!(fs::read(&tree.file).unwrap(), b"neighbor");
}

#[test]
fn import_rechecks_original_csv_after_verified_source_creation_and_preserves_both_observations() {
    let tree = Tree::new(b"neighbor");
    let original = tree.root.join("routing.csv");
    fs::write(
        &original,
        b"TC#,Sequence,Command,Params,WindowTime,Description\r\n1,1,Fake,,300,\r\n",
    )
    .unwrap();
    let identity = Arc::new(());
    let preview =
        crate::authoring::prepare_import(&tree.root, Path::new("routing.csv"), identity.clone())
            .unwrap();
    let original_for_hook = original.clone();
    let _hook = hook(move |stage, _, _| {
        if stage == Stage::NewFileFlushed {
            fs::write(&original_for_hook, b"# external CSV\n").unwrap();
        }
    });
    let result = crate::authoring::apply_import(&preview, &identity).unwrap();
    assert!(matches!(result.csv, Err(SaveError::Conflict { .. })));
    assert_eq!(
        fs::read(tree.root.join("routing.hbtc")).unwrap(),
        preview.imported().source.as_bytes()
    );
    assert_eq!(fs::read(&original).unwrap(), b"# external CSV\n");
    assert!(matches!(
        result.artifact.state,
        crate::authoring::ArtifactState::Differs(_)
    ));
}
