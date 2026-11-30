//! Opening (`hbs_workspace.md` 3.1 and 3.2): the request and its one answer, the three open
//! errors, and one document per file.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use hbs_workspace::fixtures::{
    DOC_CRLF_BOM, DOC_LF, FILE_NAMES, NOT_UTF8, NOT_UTF8_ERROR, OVER_LIMIT_ERROR, doc_at_limit,
    doc_over_limit,
};
use hbs_workspace::{
    DOCUMENT_MAX_BYTES, DocumentEvent, DocumentId, Documents, IoFailure, OpenError, OpenRequest,
};

use super::{folder, open, request_open, snapshot};
use crate::support::{EventLog, Scratch, documents};

/// Opens `path`, parks the executor and returns the error of the one `OpenFailed` event,
/// which must answer the request with the path as given. No document is open afterwards.
fn open_error(
    documents: &Entity<Documents>,
    events: &EventLog,
    path: &Path,
    cx: &mut TestAppContext,
) -> OpenError {
    let request = request_open(documents, path, cx);
    cx.run_until_parked();
    let mut answers = events.take();
    let answer = match answers.pop() {
        Some(answer) if answers.is_empty() => answer,
        _ => panic!("open of {}: not one answer", path.display()),
    };
    let DocumentEvent::OpenFailed {
        request: answered,
        path: failed,
        error,
    } = answer
    else {
        panic!("open of {} did not fail", path.display());
    };
    assert_eq!(answered, request);
    assert_eq!(&*failed, path);
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        Vec::<DocumentId>::new()
    );
    error
}

/// The kind and system code of an `Io` open error.
fn io_cause(error: OpenError) -> (ErrorKind, Option<i32>) {
    match error {
        OpenError::Io(IoFailure { kind, os_code, .. }) => (kind, os_code),
        other => panic!("not an IO error: {other:?}"),
    }
}

#[gpui::test]
fn selected_document_reads_the_handle_after_the_link_changes(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-selected-open");
    let first = scratch.write(&["inside.hbt"], b"first fixture");
    let second = scratch.write(&["other.hbt"], b"second fixture");
    let link = first.with_file_name("alias.hbt");
    std::os::windows::fs::symlink_file(&first, &link).unwrap();
    let selected = Arc::new(hbs_workspace::HeldPath::open(&link, false).unwrap());
    assert_eq!(selected.path(), fs::canonicalize(&first).unwrap());
    let (docs, events) = documents(cx);
    docs.update(cx, |docs, cx| {
        docs.open_selected(&link, Some(selected.clone()), cx)
    })
    .unwrap();
    fs::remove_file(&link).unwrap();
    std::os::windows::fs::symlink_file(&second, &link).unwrap();
    cx.run_until_parked();
    let received = events.take();
    let [DocumentEvent::Opened { id, .. }] = received.as_slice() else {
        panic!("{received:?}");
    };
    assert_eq!(snapshot(&docs, *id, cx).text.as_bytes(), b"first fixture");
    // Review FU3 C-F18: the document is bound to the location the handle was checked at
    // (judgments J69, J72), not to what the link's name resolves to after the change: the
    // selection finds it. Catches the location resolved again by the link's name (it would be
    // the other file's) while the bytes still come from the handle.
    assert_eq!(
        docs.read_with(cx, |docs, _| docs.selected_document(&selected)),
        Some(*id)
    );
    drop(selected);
    scratch.finish();
}

#[gpui::test]
fn a_relative_path_is_refused_by_the_call_without_a_request(cx: &mut TestAppContext) {
    let (documents, events) = documents(cx);
    let relative: PathBuf = FILE_NAMES.iter().collect();
    let answer = documents.update(cx, |documents, cx| documents.open(&relative, cx));
    assert_eq!(answer, Err(OpenError::NotAbsolute));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        Vec::<DocumentId>::new()
    );
}

/// Nothing of an open is seen before the executor runs; then the one `Opened` answers the
/// request, and the first snapshot holds the path as given.
#[gpui::test]
fn an_open_is_seen_only_after_the_executor_ran(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-open");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let request = request_open(&documents, &path, cx);
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        Vec::<DocumentId>::new()
    );

    cx.run_until_parked();
    let id = match events.take().as_slice() {
        [
            DocumentEvent::Opened {
                request: answered,
                id,
            },
        ] if *answered == request => *id,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [id]
    );
    let opened = snapshot(&documents, id, cx);
    assert_eq!(opened.id, id);
    assert_eq!(&*opened.path, path.as_path());
    assert_eq!(opened.text.as_bytes(), DOC_LF);
    assert_eq!((opened.saving, opened.save_error.clone()), (None, None));
    scratch.finish();
}

#[gpui::test]
fn bytes_that_are_not_utf8_are_an_open_error_with_the_offset(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-utf8");
    let path = scratch.write(&FILE_NAMES, NOT_UTF8);
    let (documents, events) = documents(cx);
    assert_eq!(open_error(&documents, &events, &path, cx), NOT_UTF8_ERROR);
    scratch.finish();
}

/// ER-6 and decision 4.5: one byte over the limit is not opened; the limit itself is.
#[gpui::test]
fn a_file_over_the_limit_is_too_large_and_a_file_at_the_limit_opens(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-limit");
    let over = scratch.write(&[FILE_NAMES[0], "넘는 문서.hbt"], &doc_over_limit());
    let at_limit = doc_at_limit();
    let at = scratch.write(&[FILE_NAMES[0], "한도 문서.hbt"], &at_limit);
    let (documents, events) = documents(cx);

    assert_eq!(open_error(&documents, &events, &over, cx), OVER_LIMIT_ERROR);

    let id = open(&documents, &events, &at, cx);
    let opened = snapshot(&documents, id, cx);
    assert_eq!(opened.text.as_bytes().len() as u64, DOCUMENT_MAX_BYTES);
    // Compared without `assert_eq`, which would print two megabytes on a failure.
    assert!(opened.text.as_bytes() == at_limit.as_slice());
    scratch.finish();
}

/// The order of two open errors of one file (decision 8.2, chosen by S1-G3): the size is
/// checked before a byte is read, so a file over the limit is `TooLarge` also when its bytes
/// are not UTF-8.
#[gpui::test]
fn a_file_over_the_limit_that_is_not_utf8_is_too_large(cx: &mut TestAppContext) {
    let mut bytes = doc_over_limit();
    bytes[0] = 0xC0;
    assert!(std::str::from_utf8(&bytes).is_err());
    let scratch = Scratch::new("ws-two-errors");
    let path = scratch.write(&FILE_NAMES, &bytes);
    let (documents, events) = documents(cx);
    assert_eq!(open_error(&documents, &events, &path, cx), OVER_LIMIT_ERROR);
    scratch.finish();
}

/// A file that cannot be read is `Io` with the system's cause (WU-10): a missing file, a
/// folder, and a file another program holds without sharing it.
#[gpui::test]
fn a_file_that_cannot_be_read_is_an_io_error_with_its_cause(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-io");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);

    // ERROR_FILE_NOT_FOUND.
    let missing = folder(&path).join("없는 문서.hbt");
    assert_eq!(
        io_cause(open_error(&documents, &events, &missing, cx)),
        (ErrorKind::NotFound, Some(2))
    );
    // ERROR_ACCESS_DENIED: a folder is not opened as a file.
    assert_eq!(
        io_cause(open_error(&documents, &events, &folder(&path), cx)),
        (ErrorKind::PermissionDenied, Some(5))
    );
    // ERROR_SHARING_VIOLATION: the file is held open with no sharing at all.
    let held = match OpenOptions::new().read(true).share_mode(0).open(&path) {
        Ok(held) => held,
        Err(error) => panic!("holding {} failed: {error}", path.display()),
    };
    let (_, code) = io_cause(open_error(&documents, &events, &path, cx));
    assert_eq!(code, Some(32));
    drop(held);
    scratch.finish();
}

/// 3.2: another letter case and another spelling (`.` and `..`) of an open file's path answer
/// with the open document, whatever the file holds now (its bytes are not UTF-8 any more), and
/// the snapshot stays the same `Arc` with the path of the first open.
#[gpui::test]
fn other_spellings_and_letter_cases_of_a_path_are_one_document(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-spelling");
    let path = scratch.write(&FILE_NAMES, DOC_CRLF_BOM);
    let folder = folder(&path);
    if let Err(error) = fs::create_dir(folder.join("sub")) {
        panic!("{error}");
    }
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let first = snapshot(&documents, id, cx);
    if let Err(error) = fs::write(&path, NOT_UTF8) {
        panic!("{error}");
    }

    let Some(text) = path.to_str() else {
        panic!("{} is not Unicode", path.display());
    };
    let variants = [
        PathBuf::from(text.to_ascii_uppercase()),
        PathBuf::from(text.to_ascii_lowercase()),
        folder.join(".").join(FILE_NAMES[1]),
        folder.join("sub").join("..").join(FILE_NAMES[1]),
    ];
    for variant in &variants {
        assert_ne!(variant.as_os_str(), path.as_os_str());
        assert_eq!(
            open(&documents, &events, variant, cx),
            id,
            "{}",
            variant.display()
        );
    }
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [id]
    );
    let after = snapshot(&documents, id, cx);
    assert!(Arc::ptr_eq(&first, &after));
    assert_eq!(&*after.path, path.as_path());
    assert_eq!(after.text.as_bytes(), DOC_CRLF_BOM);
    scratch.finish();
}

/// Two requests for one file that run at the same time still end with one document. The
/// scheduler seeds of the iterations order the two requests' steps differently; in some of
/// them both requests read the file before either has opened it.
#[gpui::test(iterations = 32)]
fn two_opens_of_one_file_at_once_give_one_document(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-together");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let Some(text) = path.to_str() else {
        panic!("{} is not Unicode", path.display());
    };
    let other = PathBuf::from(text.to_ascii_uppercase());
    let (documents, events) = documents(cx);
    let first = request_open(&documents, &path, cx);
    let second = request_open(&documents, &other, cx);
    cx.run_until_parked();

    let answers = events.take();
    assert_eq!(answers.len(), 2, "{answers:?}");
    let mut ids = HashSet::new();
    let mut requests = HashSet::new();
    for answer in answers {
        let DocumentEvent::Opened { request, id } = answer else {
            panic!("{answer:?}");
        };
        requests.insert(request);
        ids.insert(id);
    }
    assert_eq!(requests, HashSet::from([first, second]));
    assert_eq!(ids.len(), 1);
    assert_eq!(
        documents
            .read_with(cx, |documents, _| documents.ids())
            .len(),
        1
    );
    scratch.finish();
}

/// `ids()` follows the order of the first `Opened` of each document; request numbers and ids
/// are never reused, also not for a file opened again after it was closed.
#[gpui::test]
fn ids_keep_the_opening_order_and_are_never_reused(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-order");
    let first_path = scratch.write(&FILE_NAMES, DOC_LF);
    let second_path = scratch.write(&[FILE_NAMES[0], "둘째 문서.hbt"], DOC_CRLF_BOM);
    let (documents, events) = documents(cx);

    let mut requests: HashSet<OpenRequest> = HashSet::new();
    let mut opened = Vec::new();
    for path in [&first_path, &second_path, &first_path] {
        requests.insert(request_open(&documents, path, cx));
        cx.run_until_parked();
        for event in events.take() {
            match event {
                DocumentEvent::Opened { id, .. } => opened.push(id),
                other => panic!("{other:?}"),
            }
        }
    }
    let first = opened[0];
    let second = opened[1];
    assert_ne!(first, second);
    assert_eq!(opened[2], first, "the open file answers with its document");
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [first, second]
    );

    let closed = documents.update(cx, |documents, cx| documents.close(first, cx));
    assert_eq!(closed, Ok(()));
    assert_eq!(events.take(), [DocumentEvent::Closed { id: first }]);
    requests.insert(request_open(&documents, &first_path, cx));
    cx.run_until_parked();
    let again = match events.take().as_slice() {
        [DocumentEvent::Opened { id, .. }] => *id,
        other => panic!("{other:?}"),
    };
    assert_ne!(again, first, "a closed document's id is not reused");
    assert_ne!(again, second);
    assert_eq!(requests.len(), 4, "a request number was reused");
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [second, again]
    );
    scratch.finish();
}

/// Review FU3 C-F21 (`create_selected`): a new document whose checked destination has no
/// parent folder is not made, with `부모 폴더가 없음`, and nothing is made on disk. Catches the
/// parent's absence skipped (a dirty document bound where its first save cannot go).
#[gpui::test]
fn a_new_document_whose_checked_parent_is_missing_is_not_made(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-selected-parent-missing");
    let base = folder(&scratch.write(&["kept.txt"], b"EXAMPLE"));
    let path = base.join("missing").join("new.hbt");
    let selected = Arc::new(hbs_workspace::HeldPath::open(&path, false).unwrap());
    assert!(!selected.parent_exists() && !selected.existing());
    let (docs, events) = documents(cx);
    docs.update(cx, |docs, cx| {
        docs.create_selected(&path, None, Some(selected), cx)
    })
    .unwrap();
    cx.run_until_parked();
    let received = events.take();
    assert!(
        matches!(
            received.as_slice(),
            [DocumentEvent::CreateFailed {
                failure: hbs_workspace::CreateFailure::ParentMissing,
                ..
            }]
        ),
        "{received:?}"
    );
    assert_eq!(
        docs.read_with(cx, |docs, _| docs.ids()),
        Vec::<DocumentId>::new()
    );
    assert!(!base.join("missing").exists());
    scratch.finish();
}

/// Review FU3 C-F21 (`save_selected`): a save handed the selection of another file than the
/// document's is refused at once (the comparison step) and writes neither file. Catches the
/// check left out: the document's text would be saved over the other file through its handle.
#[gpui::test]
fn a_save_with_the_selection_of_another_file_writes_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-selected-save-other");
    let mine = scratch.write(&["mine.hbt"], b"mine bytes");
    let other = scratch.write(&["other.hbt"], b"other bytes");
    let (docs, events) = documents(cx);
    let id = open(&docs, &events, &mine, cx);
    let held = Arc::new(hbs_workspace::HeldPath::open(&other, true).unwrap());
    let answer = docs.update(cx, |docs, cx| {
        docs.save_selected(
            id,
            hbs_workspace::SaveMode::IfUnchanged,
            Some(held.clone()),
            cx,
        )
    });
    assert!(
        matches!(
            answer,
            Err(hbs_workspace::SaveError::Io {
                step: hbs_workspace::SaveStep::Compare,
                ..
            })
        ),
        "{answer:?}"
    );
    cx.run_until_parked();
    assert_eq!(fs::read(&mine).unwrap(), b"mine bytes");
    assert_eq!(fs::read(&other).unwrap(), b"other bytes");
    assert!(snapshot(&docs, id, cx).saving.is_none());
    drop(held);
    scratch.finish();
}
