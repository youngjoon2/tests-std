//! The second causes of the UI state store (`hbs_workspace.md` 27.22, ER-4), which row a2
//! wrote with their bodies: why a refused file stayed where it was, and the step and the
//! leftover temporary file of a failed write. Each is read by a subscriber while it handles the
//! answer that carries the first cause, as the assembly does.

use std::cell::RefCell;
use std::fs;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AppContext, Entity, Subscription, TestAppContext};
use hbs_workspace::{
    AppFolders, IoFailure, SaveStep, UI_STATE_FILE, UI_STATE_MAX_BYTES, UiState, UiStateEvent,
    UiStateFault, UiStateLoad, UiStateSaveFailure, UiStateStore, UiStateWriteFailure,
};

use super::{shared_between_threads, value};
use crate::support::{Scratch, app_folders, hold_target_open};

/// One answer of the store with the two second causes as they stood when it was handled.
type Seen = (UiStateEvent, Option<IoFailure>, Option<UiStateWriteFailure>);

/// A store over `folders` and what a subscriber saw at each answer.
fn start(
    folders: AppFolders,
    cx: &mut TestAppContext,
) -> (Entity<UiStateStore>, Rc<RefCell<Vec<Seen>>>, Subscription) {
    let store = cx.new(|cx| UiStateStore::new(Ok(folders), cx));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let subscription = cx.update(|cx| {
        cx.subscribe(&store, move |store, event: &UiStateEvent, cx| {
            let store = store.read(cx);
            sink.borrow_mut().push((
                event.clone(),
                store.kept_aside_failure().cloned(),
                store.write_failure().cloned(),
            ));
        })
    });
    (store, seen, subscription)
}

fn empty_state() -> UiState {
    UiState {
        conversation_choices: Default::default(),
        layout: None,
        layout_rejected: None,
        recent_folders: Vec::new(),
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    }
}

#[test]
fn the_write_failure_is_a_comparable_value() {
    value::<UiStateWriteFailure>();
    shared_between_threads::<UiStateWriteFailure>();
}

/// A refused file that another handle holds cannot be renamed: the answer is `Rejected`
/// without `kept_as`, and the store names why while that answer is handled. The file stays
/// with its bytes. A store whose load found no file has no such cause.
#[gpui::test]
fn a_refused_file_that_stays_has_its_second_cause(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-ui-kept");
    let folders = app_folders(&scratch);
    let target = folders.local.join(UI_STATE_FILE);
    let oversized = vec![b' '; UI_STATE_MAX_BYTES + 1];
    fs::write(&target, &oversized).unwrap();
    let held = hold_target_open(&target);
    let (store, seen, _subscription) = start(folders.clone(), cx);
    store.update(cx, |store, cx| store.load(cx));
    cx.run_until_parked();
    let seen = seen.take();
    let [(UiStateEvent::Loaded(answer), Some(failure), None)] = seen.as_slice() else {
        panic!("not one answer with a kept-aside failure: {seen:?}");
    };
    let size = oversized.len() as u64;
    assert_eq!(
        **answer,
        UiStateLoad::Rejected {
            kept_as: None,
            reason: UiStateFault::TooLarge {
                size,
                limit: size - 1
            }
        }
    );
    assert!(failure.os_code.is_some(), "{failure:?}");
    assert!(!failure.message.trim().is_empty(), "{failure:?}");
    assert_eq!(
        store.read_with(cx, |store, _| store.kept_aside_failure().cloned()),
        Some(failure.clone())
    );
    drop(held);
    assert_eq!(fs::read(&target).unwrap(), oversized);

    let other = Scratch::new("ws2b-ui-missing");
    let (missing, seen, _subscription) = start(app_folders(&other), cx);
    missing.update(cx, |store, cx| store.load(cx));
    cx.run_until_parked();
    assert_eq!(
        seen.take(),
        [(
            UiStateEvent::Loaded(Arc::new(UiStateLoad::Missing)),
            None,
            None
        )]
    );
    other.finish();
    scratch.finish();
}

/// A write that cannot create its temporary file answers `SaveFailed(Io(failure))`, and while
/// that answer is handled the store holds the step, the same failure and no leftover (none was
/// made). The next write that ends `Saved` clears it.
///
/// The write makes the local `hbstudio` folder when it is not there, one level only (the
/// contract change of package S2-G3b, `hbs_workspace.md` 27.27), so the failing write here has
/// a local folder whose parent is gone; once the parent is there, the next write makes the
/// folder and succeeds.
#[gpui::test]
fn a_failed_write_has_its_step_and_leftover(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-ui-write");
    let parent = scratch.root().join("gone");
    let folders = AppFolders {
        local: Arc::from(parent.join("local").as_path()),
        ..app_folders(&scratch)
    };
    let (store, seen, _subscription) = start(folders.clone(), cx);
    store.update(cx, |store, cx| store.load(cx));
    cx.run_until_parked();
    assert_eq!(
        seen.take(),
        [(
            UiStateEvent::Loaded(Arc::new(UiStateLoad::Missing)),
            None,
            None
        )]
    );

    store.update(cx, |store, cx| store.save(empty_state(), cx));
    cx.run_until_parked();
    let seen_now = seen.take();
    let [(UiStateEvent::SaveFailed(UiStateSaveFailure::Io(failure)), None, Some(full))] =
        seen_now.as_slice()
    else {
        panic!("not one failed write with its step: {seen_now:?}");
    };
    assert_eq!(
        *full,
        UiStateWriteFailure {
            step: SaveStep::WriteTemporary,
            failure: failure.clone(),
            leftover: None,
        }
    );
    assert_eq!(failure.kind, std::io::ErrorKind::NotFound);
    assert!(!parent.exists(), "no parent is made");

    fs::create_dir(&parent).unwrap();
    store.update(cx, |store, cx| store.save(empty_state(), cx));
    cx.run_until_parked();
    assert_eq!(seen.take(), [(UiStateEvent::Saved, None, None)]);
    assert_eq!(
        store.read_with(cx, |store, _| store.write_failure().cloned()),
        None
    );
    scratch.finish();
}
