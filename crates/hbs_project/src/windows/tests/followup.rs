use super::*;

#[test]
fn selected_junction_root_preserves_listing_contract_and_rejects_missing_target() {
    // T051 decision 3 / AC 5: selection follows the root, never its children.
    let tree = Tree::new(b"fake original");
    let folder = tree.file.parent().unwrap();
    fs::write(folder.join("a.CsV"), b"fake visible").unwrap();
    attrs(&folder.join("a.CsV"), 6);
    fs::write(folder.join("omit.txt"), b"fake omitted").unwrap();
    let odd = OsString::from_wide(&[0xd800, 46, 99, 115, 118]);
    fs::write(folder.join(&odd), b"fake odd").unwrap();
    fs::create_dir(folder.join("subfolder")).unwrap();
    fs::write(
        tree.root.join("outside/never-enumerated.csv"),
        b"fake outside",
    )
    .unwrap();
    junction(&folder.join("linked"), &tree.root.join("outside"));
    let selected = tree.root.join("selected");
    junction(&selected, folder);
    let listing = list_directory(&selected, 20).unwrap();
    assert_eq!(listing.path, selected);
    assert!(!listing.truncated);
    let names: Vec<_> = listing.entries.iter().map(|e| e.name.clone()).collect();
    assert_eq!(
        names,
        vec![
            "a.CsV".into(),
            "linked".into(),
            "subfolder".into(),
            "가짜 파일😀.csv".into(),
            odd
        ]
    );
    assert!(listing.entries[0].facts.hidden() && listing.entries[0].facts.system());
    assert_eq!(listing.entries[1].kind, EntryKind::Junction);
    assert_eq!(listing.entries[2].kind, EntryKind::Directory);
    let limited = list_directory(&selected, 2).unwrap();
    assert!(limited.truncated);
    assert_eq!(limited.entries, listing.entries[..2]);
    assert_eq!(list_directory(&selected, 20).unwrap(), listing);
    assert!(matches!(
        list_directory(&tree.file, 20).unwrap_err().kind,
        FileErrorKind::NotFile(EntryKind::File)
    ));

    let doomed = tree.root.join("doomed");
    fs::create_dir(&doomed).unwrap();
    let dangling = tree.root.join("dangling");
    junction(&dangling, &doomed);
    fs::remove_dir(&doomed).unwrap();
    let error = list_directory(&dangling, 20).unwrap_err();
    assert!(
        matches!(error.kind, FileErrorKind::Io { code: Some(2 | 3), ref message }
        if !message.is_empty())
    );
    assert_eq!(error.path, dangling);
    assert_eq!(
        fs::read(tree.root.join("outside/never-enumerated.csv")).unwrap(),
        b"fake outside"
    );
}

struct AclGuard<F: FnMut() -> Result<(), String>>(F);

impl<F: FnMut() -> Result<(), String>> Drop for AclGuard<F> {
    fn drop(&mut self) {
        if let Err(error) = (self.0)() {
            if std::thread::panicking() {
                // A failed diagnostic write must not replace the original panic either.
                let _ = std::io::Write::write_fmt(
                    &mut std::io::stderr().lock(),
                    format_args!("ACL restoration failed while unwinding: {error}\n"),
                );
            } else {
                panic!("ACL restoration failed: {error}");
            }
        }
    }
}

fn restore_acl(tree: &Tree) -> Result<(), String> {
    let file_name = tree
        .file
        .file_name()
        .ok_or_else(|| "ACL restoration: missing fixture filename".to_owned())?;
    try_run_script(
        &tree.root,
        "delete-acl.ps1",
        &[OsStr::new("Restore"), file_name],
    )
}

#[test]
fn acl_restore_failure_preserves_original_panic_and_fails_normal_drop() {
    // T053 decision 9 / T051 F1: injected failures exercise Drop without a process.
    for unwinding in [false, true] {
        let calls = std::cell::Cell::new(0);
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = AclGuard(|| {
                calls.set(calls.get() + 1);
                Err("fake restore failure".to_owned())
            });
            assert!(!unwinding, "fake original assertion");
        }))
        .unwrap_err();
        assert_eq!(calls.get(), 1);
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap();
        assert_eq!(
            message,
            if unwinding {
                "fake original assertion"
            } else {
                "ACL restoration failed: fake restore failure"
            }
        );
    }
}

#[test]
fn readable_file_with_both_delete_rights_denied_can_open_but_cannot_save() {
    // T051 decision 1 / AC 3 (P3b): deny DELETE on the file AND
    // FILE_DELETE_CHILD on its parent. All ACL changes are fixture-local.
    let tree = Tree::new(b"fake original");
    let guard = AclGuard(|| restore_acl(&tree)); // Restore even if setup or an assertion fails.
    run_script(
        &tree.root,
        "delete-acl.ps1",
        &[OsStr::new("Deny"), tree.file.file_name().unwrap()],
    );
    // Independently prove the intended fixture, not just the product result.
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake original");
    let denied = OpenOptions::new()
        .access_mode(DELETE)
        .share_mode(SHARE_ALL)
        .open(&tree.file)
        .unwrap_err();
    assert_eq!(denied.raw_os_error(), Some(5));
    let opened = open_file(&tree.file).unwrap();
    assert_eq!(opened.document.as_bytes(), b"fake original");
    assert!(matches!(
        detect_change(&opened.disk),
        Detection::Unchanged(_)
    ));
    let (cause, original, cleanup) =
        failure(save_file(&opened.disk, &Document::from_text("fake new")));
    assert_io_code(&cause, 5);
    assert_eq!(original, tree.file);
    assert!(cleanup.is_empty());
    assert_eq!(fs::read(&tree.file).unwrap(), b"fake original");
    tree.no_side_files();
    drop(guard);
    // Restoration must actually permit deletion again; Tree then removes the rest.
    fs::remove_file(&tree.file).unwrap();
}

fn units(path: &Path) -> usize {
    path.as_os_str().encode_wide().count()
}

fn io_outcome(error: &FileError) -> String {
    format!("{}: {:?}", error.operation, error.kind)
}

#[test]
fn long_normal_and_verbatim_paths_preserve_files_on_failure_or_save_exact_bytes() {
    // T051 decision 5 / AC 6, ER-5: 250 has only side names beyond MAX_PATH;
    // 280 has the target AND listing root beyond it. No oversized allocation.
    for target_units in [250, 280] {
        let tree = Tree::new(b"fake untouched sibling tree");
        let ordinary_root =
            PathBuf::from(tree.root.to_str().unwrap().strip_prefix("\\\\?\\").unwrap());
        let mut parent = ordinary_root.join("long").join("p".repeat(70));
        let file_name = "case.csv";
        let padding = target_units - units(&parent) - 2 - file_name.len();
        assert!(padding > 0 && padding < 255);
        parent.push("q".repeat(padding));
        let target = parent.join(file_name);
        assert_eq!(units(&target), target_units);
        fs::create_dir_all(&parent).unwrap();
        let sentinel = parent.join("other.csv");
        fs::write(&sentinel, b"fake sentinel").unwrap();
        let (temporary, backup) = side_names(&target).unwrap();
        assert!(units(&temporary) > 260 && units(&backup) > 260);
        assert_eq!(units(&parent) > 260, target_units > 260);
        for verbatim in [false, true] {
            fs::write(&target, b"fake original").unwrap();
            let path = if verbatim {
                fs::canonicalize(&target).unwrap()
            } else {
                target.clone()
            };
            let listing = list_directory(path.parent().unwrap(), 20);
            match &listing {
                Ok(listing) => {
                    assert_eq!(
                        listing
                            .entries
                            .iter()
                            .map(|e| e.name.clone())
                            .collect::<Vec<_>>(),
                        vec![OsString::from("case.csv"), "other.csv".into()]
                    );
                    assert!(!listing.truncated);
                }
                Err(error) => assert!(
                    matches!(&error.kind,
                    FileErrorKind::Io { code: Some(_), message } if !message.is_empty()),
                    "{error:?}"
                ),
            }
            assert_eq!(fs::read(&target).unwrap(), b"fake original");
            assert_eq!(fs::read(&sentinel).unwrap(), b"fake sentinel");
            let opened = open_file(&path);
            // Rust's file-open path supports these fixture lengths. A regression
            // in read access/path handling must not silently skip the save check.
            let opened = opened.unwrap();
            assert_eq!(opened.document.as_bytes(), b"fake original");
            let result = save_file(&opened.disk, &Document::from_text("fake requested"));
            match &result {
                Ok(saved) => {
                    assert!(saved.remaining_backup.is_none());
                    assert_eq!(fs::read(&target).unwrap(), b"fake requested");
                    assert!(matches!(
                        detect_change(&saved.disk),
                        Detection::Unchanged(_)
                    ));
                }
                Err(_) => {
                    let (cause, original, cleanup) = failure(result.clone());
                    assert!(
                        matches!(&cause.kind, FileErrorKind::Io { code: Some(_), message }
                        if !message.is_empty()),
                        "{cause:?}"
                    );
                    assert_eq!(original, path);
                    assert!(cleanup.is_empty());
                    assert_eq!(fs::read(&target).unwrap(), b"fake original");
                }
            }
            eprintln!(
                "long path: target={target_units}, verbatim={verbatim}, list={}, open=ok, save={}",
                match &listing {
                    Ok(_) => "ok".to_owned(),
                    Err(e) => io_outcome(e),
                },
                match &result {
                    Ok(_) => "ok".to_owned(),
                    Err(SaveError::Failed { cause, .. }) => io_outcome(cause),
                    Err(SaveError::Conflict { .. }) => "unexpected conflict".to_owned(),
                }
            );
            assert_eq!(fs::read(&sentinel).unwrap(), b"fake sentinel");
            assert_eq!(
                fs::read(&tree.file).unwrap(),
                b"fake untouched sibling tree"
            );
            assert_eq!(fs::read_dir(&parent).unwrap().count(), 2);
        }
    }
}
