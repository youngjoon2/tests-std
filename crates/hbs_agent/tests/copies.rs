// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod session;
use hbs_agent::{Attachment, AttachmentId, DocumentResult, Workspace};
use hbs_text::{TextBuffer, TextDocument};
use std::{fs, sync::Arc};

#[test]
fn collection_compares_only_the_copies_with_their_attached_revision() {
    let sandbox = hbs_testkit::scratch_dir("agent-copies");
    let original = sandbox.join("original.hbt");
    let root = sandbox.join("session");
    fs::create_dir(&root).unwrap();
    let before = b"\xEF\xBB\xBFtest Example\r\n  wait 1 s";
    let changed = b"\xEF\xBB\xBFtest Example\r\n  wait 2 s";
    fs::write(&original, before).unwrap();
    let buffer = TextBuffer::new(TextDocument::parse(before).unwrap());
    let base = buffer.snapshot();
    let revision = buffer.revision();
    let workspace = Workspace::prepare(
        &root,
        vec![Attachment {
            id: AttachmentId(7),
            name: "edit.hbt".into(),
            document: Arc::clone(&base),
            revision,
        }],
    )
    .unwrap();
    assert!(matches!(
        workspace.collect().unwrap().documents[0].result,
        DocumentResult::Unchanged
    ));
    let copy = root.join("edit.hbt");
    fs::write(&copy, changed).unwrap();
    let collected = workspace.collect().unwrap();
    let DocumentResult::Proposal(proposed) = &collected.documents[0].result else {
        panic!("expected a proposal for the changed copy")
    };
    assert_eq!(proposed.id, AttachmentId(7));
    assert_eq!(proposed.base_revision, revision);
    assert_eq!(proposed.base.as_bytes(), before);
    assert_eq!(proposed.target.as_bytes(), changed);
    fs::write(&copy, [255, 0, 1]).unwrap();
    assert!(
        matches!(&workspace.collect().unwrap().documents[0].result,DocumentResult::InvalidUtf8{size:3,excerpt} if excerpt==&[255,0,1])
    );
    fs::remove_file(&copy).unwrap();
    assert!(matches!(
        workspace.collect().unwrap().documents[0].result,
        DocumentResult::Missing
    ));
    Workspace::cleanup(&root).unwrap();
    assert!(!root.exists());
    assert_eq!(fs::read(&original).unwrap(), before);
    fs::remove_file(original).unwrap();
    fs::remove_dir(sandbox).unwrap();
}

#[cfg(windows)]
#[test]
fn closing_one_session_keeps_another_and_refuses_a_replaced_directory() {
    let scratch = hbs_testkit::scratch_dir("session-ownership");
    let root = scratch.join("local/conversations");
    let a = hbs_agent::SessionPlaces::allocate(&root).unwrap();
    let b = hbs_agent::SessionPlaces::allocate(&root).unwrap();
    let replaced = a.edits.clone();
    fs::rename(&replaced, replaced.with_file_name("moved")).unwrap();
    fs::create_dir(&replaced).unwrap();
    fs::write(replaced.join("unrelated"), b"preserve").unwrap();
    let errors = a.cleanup();
    assert!(errors.iter().any(|e| e.path == replaced), "{errors:?}");
    assert_eq!(fs::read(replaced.join("unrelated")).unwrap(), b"preserve");
    assert!(b.edits.is_dir());
    let home = b.edits.parent().unwrap().to_owned();
    assert!(b.cleanup().is_empty());
    assert!(!home.exists());
    fs::remove_dir_all(scratch).unwrap();
}
