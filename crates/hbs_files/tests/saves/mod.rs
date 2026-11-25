//! CX-b: the shared save contract, using real file states and Windows sharing rules.

use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use crate::support::{remove, scratch, write};
use hbs_files::{
    MissingFile, SaveBaseline, SaveFailure, SaveStep, SaveVersion, prepare_save, save_file,
};

fn unchanged(bytes: &[u8]) -> SaveBaseline<'_> {
    SaveBaseline::Unchanged {
        bytes,
        missing: MissingFile::Refuse,
    }
}

fn held(path: &Path, sharing: u32) -> File {
    match OpenOptions::new().read(true).share_mode(sharing).open(path) {
        Ok(file) => file,
        Err(error) => panic!("could not establish the required lock: {error}"),
    }
}

#[test]
fn one_save_replaces_exact_bytes_and_preserves_every_changed_or_missing_target() {
    let (root, folder) = scratch("files-save-compare");
    let path = folder.join("문서 one.hbt");
    for disk in [&b"olD"[..], b"old ", b"ol", b"", &vec![b'x'; 131_089]] {
        write(&path, disk);
        let target = prepare_save(&path).unwrap();
        let temporary = target.temporary().to_path_buf();
        assert_eq!(
            save_file(target, b"new", unchanged(b"old")),
            Err(SaveFailure::ChangedOnDisk {
                disk: SaveVersion::of(disk)
            })
        );
        assert_eq!(fs::read(&path).unwrap(), disk);
        assert!(!temporary.exists());
    }
    fs::remove_file(&path).unwrap();
    assert_eq!(
        save_file(prepare_save(&path).unwrap(), b"new", unchanged(b"old")),
        Err(SaveFailure::ChangedOnDisk {
            disk: SaveVersion::missing()
        })
    );
    assert!(!path.exists());
    write(&path, b"old");
    let target = prepare_save(&path).unwrap();
    let temporary = target.temporary().to_path_buf();
    assert_eq!(target.path(), path);
    assert_eq!(temporary.parent(), Some(folder.as_path()));
    let name = temporary.file_name().unwrap().to_str().unwrap();
    assert!(
        name.starts_with(&format!(".hbs-save-{}-", std::process::id())) && name.ends_with(".tmp")
    );
    save_file(target, b"\xef\xbb\xbfnew\r\n", unchanged(b"old")).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xef\xbb\xbfnew\r\n");
    assert!(!temporary.exists());
    remove(&root);
}

#[test]
fn editor_creation_seen_version_and_intentional_replacement_have_explicit_baselines() {
    let (root, folder) = scratch("files-save-baselines");
    let path = folder.join("새 문서.hbt");
    save_file(prepare_save(&path).unwrap(), b"first", SaveBaseline::Absent).unwrap();
    assert_eq!(
        save_file(prepare_save(&path).unwrap(), b"wrong", SaveBaseline::Absent),
        Err(SaveFailure::ChangedOnDisk {
            disk: SaveVersion::of(b"first")
        })
    );
    let seen = SaveVersion::of(b"first");
    write(&path, b"changed");
    assert_eq!(
        save_file(
            prepare_save(&path).unwrap(),
            b"wrong",
            SaveBaseline::Seen(&seen)
        ),
        Err(SaveFailure::ChangedOnDisk {
            disk: SaveVersion::of(b"changed")
        })
    );
    let seen = SaveVersion::of(b"changed");
    save_file(
        prepare_save(&path).unwrap(),
        b"second",
        SaveBaseline::Seen(&seen),
    )
    .unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(
        save_file(
            prepare_save(&path).unwrap(),
            b"wrong",
            SaveBaseline::Seen(&seen)
        ),
        Err(SaveFailure::ChangedOnDisk {
            disk: SaveVersion::missing()
        })
    );
    save_file(
        prepare_save(&path).unwrap(),
        b"recreated",
        SaveBaseline::Unchanged {
            bytes: b"second",
            missing: MissingFile::Create,
        },
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"recreated");
    save_file(
        prepare_save(&path).unwrap(),
        b"settings",
        SaveBaseline::Replace,
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"settings");
    fs::remove_file(&path).unwrap();
    save_file(
        prepare_save(&path).unwrap(),
        b"accepted absence",
        SaveBaseline::Seen(&SaveVersion::missing()),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"accepted absence");
    remove(&root);
}

#[test]
fn exclusive_lock_delete_lock_and_read_only_fail_at_their_steps_without_temp_files() {
    let (root, folder) = scratch("files-save-locks");
    let path = folder.join("잠긴 문서.hbt");
    write(&path, b"old");
    // A held name (D-18) needs DELETE access: a reader that does not share deletion, like one
    // that shares nothing, keeps the save from holding the file for its comparison.
    for (sharing, expected) in [(0, SaveStep::Compare), (1, SaveStep::Compare)] {
        let lock = held(&path, sharing);
        let target = prepare_save(&path).unwrap();
        let temporary = target.temporary().to_path_buf();
        let failure = save_file(target, b"new", unchanged(b"old")).unwrap_err();
        drop(lock);
        assert!(
            matches!(failure, SaveFailure::Step { step, failure, leftover: None }
            if step == expected && !failure.detail.is_empty() && failure.os_code.is_some())
        );
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert!(!temporary.exists());
    }
    let permissions = fs::metadata(&path).unwrap().permissions();
    let mut readonly = permissions.clone();
    readonly.set_readonly(true);
    fs::set_permissions(&path, readonly).unwrap();
    let target = prepare_save(&path).unwrap();
    let temporary = target.temporary().to_path_buf();
    let failure = save_file(target, b"new", unchanged(b"old")).unwrap_err();
    fs::set_permissions(&path, permissions).unwrap();
    assert!(matches!(
        failure,
        SaveFailure::Step {
            step: SaveStep::Replace,
            leftover: None,
            ..
        }
    ));
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert!(!temporary.exists());
    remove(&root);
}

#[test]
fn a_taken_temporary_is_never_owned_removed_or_reused_by_the_next_save() {
    let (root, folder) = scratch("files-save-taken");
    let path = folder.join("문서.hbt");
    write(&path, b"old");
    let first = prepare_save(&path).unwrap();
    let taken = first.temporary().to_path_buf();
    write(&taken, b"belongs to another writer");
    assert!(matches!(
        save_file(first, b"new", unchanged(b"old")),
        Err(SaveFailure::Step {
            step: SaveStep::WriteTemporary,
            leftover: None,
            ..
        })
    ));
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert_eq!(fs::read(&taken).unwrap(), b"belongs to another writer");
    let second = prepare_save(&path).unwrap();
    assert_ne!(second.temporary(), taken);
    save_file(second, b"new", unchanged(b"old")).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"new");
    assert_eq!(fs::read(&taken).unwrap(), b"belongs to another writer");
    remove(&root);
}

#[test]
fn concurrent_preparations_never_share_a_name_or_create_a_file() {
    let (root, folder) = scratch("files-save-names");
    let path = folder.join("a.hbt");
    let threads: Vec<_> = (0..16)
        .map(|_| {
            let path = path.clone();
            std::thread::spawn(move || prepare_save(&path))
        })
        .collect();
    let names: std::collections::HashSet<_> = threads
        .into_iter()
        .map(|thread| thread.join().unwrap().unwrap().temporary().to_path_buf())
        .collect();
    assert_eq!(names.len(), 16);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
    remove(&root);
}
