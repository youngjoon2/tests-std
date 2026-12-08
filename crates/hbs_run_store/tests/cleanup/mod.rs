use crate::support::*;
use hbs_record::{EventBody, fixtures::events_pass};
use hbs_run_store::{CleanupError, RunStore, delete_selected, select_run};
use hbs_schema::{Source, fixtures::name};
use std::{fs, path::Path};

fn sample(out: &Path, id: &str) -> Result<RunStore, hbs_run_store::StoreError> {
    let mut store = created(out, id, Source::Simulated);
    let EventBody::Header(mut header) = events_pass().remove(0).body else {
        panic!("header fixture")
    };
    header.started_utc = STARTED.into();
    header.run = id.into();
    store.append(&EventBody::Header(header))?;
    store.append_attachment(&name("trace"), &EventBody::Tail)?;
    Ok(store)
}

#[test]
fn only_the_confirmed_closed_folder_is_removed_and_input_and_neighbor_remain_byte_exact() {
    let root = scratch("cleanup-confirm");
    let out = out_in(&root);
    let mut live = sample(&out, "00000001").unwrap();
    let mut neighbor = sample(&out, "00000002").unwrap();
    let text = b"independent shared fixture";
    let digest = hbs_files::digest(text);
    live.store_input(text, &digest).unwrap();
    neighbor.store_input(text, &digest).unwrap();
    drop(neighbor);
    let entries = runs(&out);
    let other = fs::read(entries[1].folder.join(RECORD)).unwrap();
    let trace = fs::read(entries[1].folder.join("attachments/trace.jsonl")).unwrap();
    assert!(select_run(&out, &entries[0]).is_err());
    drop(live);
    let chosen = select_run(&out, &entries[0]).unwrap();
    let owned = fs::read(entries[0].folder.join(RECORD)).unwrap().len()
        + fs::read(entries[0].folder.join("attachments/trace.jsonl"))
            .unwrap()
            .len();
    assert_eq!(chosen.owned_bytes().unwrap(), owned as u64);
    assert!(entries[0].folder.is_dir());
    delete_selected(&chosen).unwrap();
    assert_eq!(runs(&out), entries[1..]);
    assert!(!entries[0].folder.exists());
    assert_eq!(fs::read(entries[1].folder.join(RECORD)).unwrap(), other);
    assert_eq!(
        fs::read(entries[1].folder.join("attachments/trace.jsonl")).unwrap(),
        trace
    );
    assert_eq!(hbs_run_store::read_input(&out, &digest).unwrap(), text);
    remove(&root);
}

#[test]
fn replacement_or_unknown_contents_refuse_before_deleting_any_member() {
    let root = scratch("cleanup-replaced");
    let out = out_in(&root);
    drop(sample(&out, "00000001").unwrap());
    let e = runs(&out).remove(0);
    let chosen = select_run(&out, &e).unwrap();
    let foreign = e.folder.join("unknown.bin");
    fs::write(&foreign, b"example").unwrap();
    assert!(matches!(delete_selected(&chosen),Err(CleanupError::UnexpectedEntry(p)) if p==foreign));
    assert_eq!(fs::read(&foreign).unwrap(), b"example");
    fs::remove_file(foreign).unwrap();
    let backup = root.join("original");
    fs::rename(&e.folder, &backup).unwrap();
    drop(sample(&out, "00000001").unwrap());
    assert_eq!(
        delete_selected(&chosen),
        Err(CleanupError::IdentityChanged(e.folder.clone()))
    );
    assert!(backup.join(RECORD).exists());
    assert!(e.folder.join(RECORD).exists());
    let mut wrong = e.clone();
    wrong.folder = backup;
    assert!(matches!(
        select_run(&out, &wrong),
        Err(CleanupError::OutsideSelection)
    ));
    remove(&root);
}

#[test]
fn occupied_removal_destination_preserves_the_record_attachment_and_existing_marker() {
    let root = scratch("cleanup-collision");
    let out = out_in(&root);
    drop(sample(&out, "00000001").unwrap());
    let item = runs(&out).remove(0);
    let selection = select_run(&out, &item).unwrap();
    let bin = out.join(".hbs-removed");
    fs::create_dir(&bin).unwrap();
    let occupied = bin.join(item.folder.file_name().unwrap());
    fs::create_dir(&occupied).unwrap();
    let file = occupied.join("marker");
    fs::write(&file, b"independent destination").unwrap();
    let before = fs::read(item.folder.join(RECORD)).unwrap();
    let attachment = item.folder.join("attachments/trace.jsonl");
    let trace = fs::read(&attachment).unwrap();
    assert!(
        matches!(delete_selected(&selection),Err(CleanupError::Access{path,..}) if path==occupied)
    );
    assert_eq!(fs::read(item.folder.join(RECORD)).unwrap(), before);
    assert_eq!(fs::read(attachment).unwrap(), trace);
    assert_eq!(fs::read(file).unwrap(), b"independent destination");
    assert_eq!(runs(&out), [item]);
    remove(&root);
}

#[test]
fn resumed_partial_cleanup_accepts_only_a_subset_of_the_original_file_identities() {
    let root = scratch("partial-cleanup");
    let out = out_in(&root);
    drop(sample(&out, "00000001").unwrap());
    let entry = runs(&out).remove(0);
    let selection = select_run(&out, &entry).unwrap();
    let bin = out.join(".hbs-removed");
    fs::create_dir(&bin).unwrap();
    let moved = bin.join(entry.folder.file_name().unwrap());
    fs::rename(&entry.folder, &moved).unwrap();
    let trace = moved.join("attachments/trace.jsonl");
    let original = root.join("original-trace");
    fs::rename(&trace, &original).unwrap();
    fs::write(&trace, b"new trace").unwrap();
    assert!(
        matches!(delete_selected(&selection),Err(CleanupError::Pending{cause,..}) if matches!(*cause,CleanupError::IdentityChanged(_)))
    );
    assert!(moved.join(RECORD).exists());
    assert_eq!(fs::read(&trace).unwrap(), b"new trace");
    fs::remove_file(&trace).unwrap();
    fs::create_dir(&entry.folder).unwrap();
    let neighbor = entry.folder.join("neighbor.txt");
    fs::write(&neighbor, b"other record").unwrap();
    delete_selected(&selection).unwrap();
    assert!(!moved.exists());
    assert!(original.exists());
    assert_eq!(fs::read(neighbor).unwrap(), b"other record");
    remove(&root);
}

#[test]
fn a_different_run_or_start_in_the_header_preserves_every_selected_byte() {
    let root = scratch("cleanup-ownership");
    let out = out_in(&root);
    drop(sample(&out, "00000001").unwrap());
    let item = runs(&out).remove(0);
    let path = item.folder.join(RECORD);
    let header = fs::read_to_string(&path).unwrap();
    for mismatch in [
        header.replace("00000001", "00000009"),
        header.replace(STARTED, "2000-01-01T01:02:03Z"),
    ] {
        assert_ne!(mismatch, header);
        fs::write(&path, &mismatch).unwrap();
        assert!(matches!(
            select_run(&out, &item),
            Err(CleanupError::IdentityChanged(_))
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), mismatch);
        assert!(item.folder.join("attachments/trace.jsonl").is_file());
    }
    remove(&root);
}

#[cfg(windows)]
#[test]
fn a_linked_attachment_directory_is_refused_at_selection() {
    use std::os::windows::fs::symlink_dir;
    let root = scratch("cleanup-link");
    let out = out_in(&root);
    drop(sample(&out, "00000001").unwrap());
    let entry = runs(&out).remove(0);
    let dir = entry.folder.join("attachments");
    let original = root.join("own-attachments");
    fs::rename(&dir, &original).unwrap();
    let empty = root.join("empty");
    fs::create_dir(&empty).unwrap();
    symlink_dir(&empty, &dir).unwrap();
    assert!(matches!(select_run(&out,&entry),Err(CleanupError::UnexpectedEntry(p)) if p==dir));
    assert!(empty.is_dir());
    fs::remove_dir(&dir).unwrap();
    fs::rename(original, dir).unwrap();
    assert!(select_run(&out, &entry).is_ok());
    remove(&root);
}

#[test]
fn empty_or_unterminated_record_heads_refuse_removal_with_the_actual_cause() {
    use hbs_run_store::StoreError;
    let root = scratch("cleanup-header");
    let out = out_in(&root);
    drop(sample(&out, "00000001").unwrap());
    let entry = runs(&out).remove(0);
    let path = entry.folder.join(RECORD);
    fs::write(&path, b"").unwrap();
    assert!(matches!(
        select_run(&out, &entry),
        Err(CleanupError::Record(e)) if matches!(*e, StoreError::Fold {error:hbs_record::FoldError::NoHeader})
    ));
    fs::write(&path, b"partial").unwrap();
    assert!(
        matches!(select_run(&out,&entry),Err(CleanupError::Record(e)) if matches!(*e,StoreError::MissingLf{number:1,ref raw} if raw==b"partial"))
    );
    assert_eq!(fs::read(&path).unwrap(), b"partial");
    remove(&root);
}

/// `hbs_run_store.md` "P3-C2": everything below a run's `artifacts` folder is the run's: its bytes
/// are counted, whatever a pack wrote and however deep, and it goes with the run; a file written
/// after the selection keeps the run whole, and a link in it refuses the selection. Catches a run
/// with artifacts that cannot be removed, one removed with a file nobody confirmed, and a removal
/// that follows a link out of the run.
#[cfg(windows)]
#[test]
fn a_run_s_artifacts_are_counted_and_removed_with_it() {
    use std::os::windows::fs::symlink_dir;
    let root = scratch("cleanup-artifacts");
    let out = out_in(&root);
    drop(sample(&out, "00000001").unwrap());
    let entry = runs(&out).remove(0);
    let before = select_run(&out, &entry).unwrap().owned_bytes().unwrap();
    let call = entry.folder.join("artifacts/c1");
    let deep = call.join("made/by the pack");
    fs::create_dir_all(&deep).unwrap();
    fs::create_dir(entry.folder.join("artifacts/cmd2")).unwrap();
    fs::write(call.join("trace"), b"12345").unwrap();
    fs::write(deep.join("more.bin"), b"1234567").unwrap();
    let chosen = select_run(&out, &entry).unwrap();
    assert_eq!(chosen.owned_bytes().unwrap(), before + 12);

    let late = deep.join("late.bin");
    fs::write(&late, b"late").unwrap();
    assert_eq!(
        delete_selected(&chosen),
        Err(CleanupError::IdentityChanged(entry.folder.clone()))
    );
    assert_eq!(fs::read(&late).unwrap(), b"late");
    fs::remove_file(late).unwrap();

    let outside = root.join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("kept.txt"), b"kept").unwrap();
    let link = call.join("link");
    symlink_dir(&outside, &link).unwrap();
    assert!(matches!(select_run(&out, &entry), Err(CleanupError::UnexpectedEntry(p)) if p == link));
    fs::remove_dir(&link).unwrap();

    delete_selected(&chosen).unwrap();
    assert!(!entry.folder.exists() && runs(&out).is_empty());
    assert_eq!(fs::read(outside.join("kept.txt")).unwrap(), b"kept");
    remove(&root);
}
