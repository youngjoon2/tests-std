//! The additions of contract 27 to the documents service that work in the skeleton
//! (`hbs_workspace.md` 27.3): the new value types, `DiskVersion`, the calls' signatures and
//! `writes_running`. The disk version and the leftover of a failed save are asserted by the
//! adapted save tests of contract 45 (`documents/save.rs`, S2-CG plan G-13).

use std::path::Path;

use gpui::{Context, EventEmitter, TestAppContext};
use hbs_text::Revision;
use hbs_workspace::fixtures::{DOC_CRLF_BOM, DOC_LF, FILE_NAMES};
use hbs_workspace::{
    ChangeCause, CreateError, CreateFailure, CreateRequest, DiskVersion, DocumentEvent, DocumentId,
    Documents, EditMerge, Leftover, ReloadError, SaveError, SaveMode,
};

use super::{copied, hashed, value};
use crate::support::{Scratch, documents};

fn emits<T: EventEmitter<E>, E: 'static>() {}

#[test]
fn the_new_types_are_comparable_values() {
    value::<DiskVersion>();
    value::<SaveMode>();
    value::<Leftover>();
    value::<CreateRequest>();
    value::<CreateError>();
    value::<CreateFailure>();
    value::<ReloadError>();
    copied::<CreateRequest>();
    hashed::<CreateRequest>();
    hashed::<DiskVersion>();
    copied::<ChangeCause>();
    assert_ne!(ChangeCause::Reload, ChangeCause::Edit);
    emits::<Documents, DocumentEvent>();
}

/// A version is the digest of all the bytes, so bytes of the same length that differ in one
/// byte are two versions, and an empty file is not "no file".
#[test]
fn a_disk_version_names_the_bytes_or_no_file() {
    let copy: Vec<u8> = DOC_LF.to_vec();
    assert_eq!(DiskVersion::of(DOC_LF), DiskVersion::of(copy.as_slice()));
    assert_ne!(DiskVersion::of(DOC_LF), DiskVersion::of(DOC_CRLF_BOM));
    assert_ne!(DiskVersion::of(b"abc"), DiskVersion::of(b"abd"));
    assert_ne!(DiskVersion::of(b"abc"), DiskVersion::of(b"cba"));
    assert_ne!(DiskVersion::of(b""), DiskVersion::missing());
    assert_eq!(DiskVersion::missing(), DiskVersion::missing());
    assert!(DiskVersion::missing().is_missing());
    assert!(!DiskVersion::of(b"").is_missing());
    assert!(!DiskVersion::of(DOC_LF).is_missing());
}

type CreateCall =
    fn(&mut Documents, &Path, &mut Context<Documents>) -> Result<CreateRequest, CreateError>;
type SaveWithCall = fn(
    &mut Documents,
    DocumentId,
    SaveMode,
    &mut Context<Documents>,
) -> Result<Revision, SaveError>;
type ReloadCall =
    fn(&mut Documents, DocumentId, &mut Context<Documents>) -> Result<(), ReloadError>;

#[test]
fn the_new_calls_have_their_listed_signatures() {
    let _: CreateCall = Documents::create;
    let _: SaveWithCall = Documents::save_with;
    let _: ReloadCall = Documents::reload;
    let _: fn(&Documents) -> usize = Documents::writes_running;
}

/// `writes_running` counts the saves whose result event has not been emitted: one per running
/// save, over all documents, back to zero when each has answered, a failed one included.
#[gpui::test]
fn writes_running_counts_the_saves_whose_result_has_not_come(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws27-writes");
    let first = scratch.write(&[FILE_NAMES[0], "a.hbt"], DOC_LF);
    let second = scratch.write(&[FILE_NAMES[0], FILE_NAMES[1]], DOC_CRLF_BOM);
    let (documents, events) = documents(cx);
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.writes_running()),
        0
    );
    for path in [&first, &second] {
        let opened = documents.update(cx, |documents, cx| documents.open(path, cx));
        assert!(opened.is_ok());
    }
    cx.run_until_parked();
    let ids: Vec<DocumentId> = events
        .take()
        .into_iter()
        .map(|event| match event {
            DocumentEvent::Opened { id, .. } => id,
            other => panic!("not opened: {other:?}"),
        })
        .collect();
    for &id in &ids {
        let snapshot = documents.read_with(cx, |documents, _| documents.snapshot(id).unwrap());
        let patch = hbs_text::Patch {
            range: hbs_text::ByteRange { start: 0, end: 0 },
            text: "# ".to_owned(),
        };
        let edited = documents.update(cx, |documents, cx| {
            documents.edit(id, snapshot.revision, &[patch], EditMerge::NewStep, cx)
        });
        assert!(edited.is_ok());
    }
    // The second file changes on disk, so its save fails.
    std::fs::write(&second, b"changed").unwrap();

    let saved = documents.update(cx, |documents, cx| documents.save(ids[0], cx));
    assert!(saved.is_ok());
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.writes_running()),
        1
    );
    let saved = documents.update(cx, |documents, cx| documents.save(ids[1], cx));
    assert!(saved.is_ok());
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.writes_running()),
        2
    );
    // A refused call starts no write.
    let refused = documents.update(cx, |documents, cx| documents.save(ids[1], cx));
    assert_eq!(refused, Err(SaveError::InProgress));
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.writes_running()),
        2
    );
    events.take();

    cx.run_until_parked();
    // The two writes may end in either order.
    let ended = events.take();
    assert_eq!(ended.len(), 2);
    assert!(
        ended
            .iter()
            .any(|event| matches!(event, DocumentEvent::Saved { id, .. } if *id == ids[0]))
    );
    assert!(ended.iter().any(|event| matches!(
        event,
        DocumentEvent::SaveFailed { id, error: SaveError::ChangedOnDisk { .. }, .. } if *id == ids[1]
    )));
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.writes_running()),
        0
    );
    scratch.finish();
}
