//! Public-interface fixture for the turn coordinator (T047, interface 9).
#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use hbs_agent::{
    Attachment, AttachmentId, DocumentResult, Resync, ResyncErrorKind, Workspace, fixtures,
};
use hbs_doc::{Document, Edit, Editor, Span};
use std::fs;
use std::path::{Path, PathBuf};

fn new_root() -> PathBuf {
    let target =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
    for index in 0_u64.. {
        let root = target.join(format!("t047-contract-{}-{index}", std::process::id()));
        match fs::create_dir(&root) {
            Ok(()) => return root,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("reserve public fixture root: {e}"),
        }
    }
    panic!("fixture name space exhausted")
}

fn attach(id: u64, name: &str, editor: &Editor) -> Attachment {
    Attachment {
        id: AttachmentId(id),
        name: name.into(),
        document: editor.snapshot(),
        revision: editor.revision(),
    }
}

fn ready(report: &Resync) -> bool {
    report.documents.iter().all(|d| d.result.is_ok())
        && report.retired.iter().all(|d| d.result.is_ok())
}

#[test]
fn occupied_agent_file_is_not_retired_on_the_next_turn() {
    let root = new_root();
    let mut workspace = Workspace::prepare(&root, vec![]).unwrap();
    let path = root.join("agent.csv");
    let agent_bytes = b"fake agent content\r\n# preserved";
    fs::write(&path, agent_bytes).unwrap();
    let editor = Editor::new(Document::parse(fixtures::BASE).unwrap());

    let rejected = workspace
        .resync(vec![attach(1, "agent.csv", &editor)])
        .unwrap();
    // T047 decision 10 / AC9: a newly attached name cannot overwrite agent content.
    assert_eq!(rejected.documents.len(), 1);
    assert_eq!(
        rejected.documents[0].result.as_ref().unwrap_err().kind,
        ResyncErrorKind::Occupied
    );
    assert_eq!(fs::read(&path).unwrap(), agent_bytes);

    let next = workspace.resync(vec![]).unwrap();
    // T047 r3 AC21 / interface 10.2: rejection must not claim this name. With no
    // accepted attachment ever present, the next turn has no name to retire.
    assert!(next.documents.is_empty());
    assert!(next.retired.is_empty(), "unexpected retirement: {next:?}");
    assert_eq!(fs::read(&path).unwrap(), agent_bytes);

    Workspace::cleanup(&root).unwrap();
    assert!(!root.exists());
}

#[test]
fn coordinator_fixture_keeps_one_root_and_collects_only_successful_current_baselines() {
    let root = new_root();
    let mut editor = Editor::new(Document::parse(fixtures::BASE).unwrap());
    let mut workspace = Workspace::prepare(&root, vec![]).unwrap();
    let first = workspace
        .resync(vec![attach(1, "fake.csv", &editor)])
        .unwrap();
    assert!(ready(&first));
    fs::write(root.join("fake.csv"), fixtures::TARGET).unwrap();
    assert!(matches!(
        workspace.collect().unwrap().documents[0].result,
        DocumentResult::Proposal(_)
    ));

    editor
        .apply(&[Edit::Replace {
            span: Span {
                start: 0,
                end: editor.document().as_bytes().len(),
            },
            text: "\u{feff}# second turn\r\n# no final newline".into(),
        }])
        .unwrap();
    fs::write(root.join("agent-owned.csv"), b"fake agent content").unwrap();
    let second = workspace
        .resync(vec![
            attach(1, "fake.csv", &editor),
            attach(2, "agent-owned.csv", &editor),
        ])
        .unwrap();
    // Decisions 5/10 and AC14: the caller rejects this turn even though one file
    // succeeded. Collection has exactly that success, with the NEW revision.
    assert!(!ready(&second));
    assert_eq!(
        second.documents[1].result.as_ref().unwrap_err().kind,
        ResyncErrorKind::Occupied
    );
    assert_eq!(workspace.root(), root);
    assert_eq!(
        fs::read(root.join("agent-owned.csv")).unwrap(),
        b"fake agent content"
    );
    let collection = workspace.collect().unwrap();
    assert_eq!(collection.documents.len(), 1);
    assert_eq!(collection.documents[0].id, AttachmentId(1));
    assert_eq!(collection.documents[0].base_revision, editor.revision());
    assert!(matches!(
        collection.documents[0].result,
        DocumentResult::Unchanged
    ));
    Workspace::cleanup(&root).unwrap();
    assert!(!root.exists());
}
