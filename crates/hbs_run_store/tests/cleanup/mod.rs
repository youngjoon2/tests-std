use crate::support::*;
use hbs_record::{EventBody, fixtures::events_pass};
use hbs_run_store::{CleanupError, RunStore, delete_selected, list_runs, select_run};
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
    let entries = list_runs(&out).unwrap();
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
    assert_eq!(list_runs(&out).unwrap(), entries[1..]);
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
    let e = list_runs(&out).unwrap().remove(0);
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
