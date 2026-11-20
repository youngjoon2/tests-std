//! The additions of contract 27 to the documents service: create, overwrite, reload
//! (`hbs_workspace.md` 27.3). Package S2-G3 writes the behaviour tests from the case list of
//! 27.10 here.
//!
//! Until then this module holds the tests that see the stage stubs (S2-CG decisions 9): each
//! call answers `NotInThisStage`, emits nothing and touches no file.

use std::ffi::OsString;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{DOC_LF, FILE_NAMES};
use hbs_workspace::{CreateError, DiskVersion, DocumentEvent, ReloadError, SaveError, SaveMode};

use crate::support::{Scratch, documents, file_names};

#[gpui::test]
fn the_three_stubs_answer_not_in_this_stage_and_change_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-stubs");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let folder = path.parent().unwrap().to_path_buf();
    let created = folder.join("새 문서.hbt");
    let (documents, events) = documents(cx);
    let request = documents.update(cx, |documents, cx| documents.open(&path, cx));
    assert!(request.is_ok());
    cx.run_until_parked();
    let id = match events.take().as_slice() {
        [DocumentEvent::Opened { id, .. }] => *id,
        other => panic!("the open did not answer: {other:?}"),
    };
    let before = documents.read_with(cx, |documents, _| documents.snapshot(id).unwrap());

    let create = documents.update(cx, |documents, cx| documents.create(&created, cx));
    assert_eq!(create, Err(CreateError::NotInThisStage));
    let overwrite = documents.update(cx, |documents, cx| {
        documents.save_with(
            id,
            SaveMode::Overwrite {
                seen: DiskVersion::of(DOC_LF),
            },
            cx,
        )
    });
    assert_eq!(overwrite, Err(SaveError::NotInThisStage));
    let reload = documents.update(cx, |documents, cx| documents.reload(id, cx));
    assert_eq!(reload, Err(ReloadError::NotInThisStage));
    cx.run_until_parked();

    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    let after = documents.read_with(cx, |documents, _| documents.snapshot(id).unwrap());
    assert!(std::sync::Arc::ptr_eq(&before, &after));
    assert_eq!(file_names(&folder), [OsString::from(FILE_NAMES[1])]);
    scratch.finish();
}
