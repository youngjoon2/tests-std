//! The UI state store (`hbs_workspace.md` 27.8). Package S2-G3 writes the behaviour tests from
//! the case list of 27.10 here, in the local folder of `support::app_folders`; the text form
//! is tested in `surface/contract27/ui_state.rs`.
//!
//! Until then this module holds the test that sees the stage stubs (S2-CG decisions 9):
//! `load` and `save` read and write nothing and answer nothing.

use gpui::{AppContext, TestAppContext};
use hbs_workspace::{UiState, UiStateEvent, UiStateStore};

use crate::support::{Recorder, Scratch, app_folders, file_names};

#[gpui::test]
fn load_and_save_do_nothing_in_the_skeleton(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-ui-state-stub");
    let folders = app_folders(&scratch);
    let local = folders.local.to_path_buf();
    let store = cx.new(|cx| UiStateStore::new(Ok(folders), cx));
    let events = Recorder::<UiStateEvent>::new(&store, cx);

    store.update(cx, |store, cx| store.load(cx));
    let state = UiState {
        layout: None,
        layout_rejected: None,
        recent_folders: Vec::new(),
        session: None,
    };
    store.update(cx, |store, cx| store.save(state, cx));
    assert!(store.read_with(cx, |store, _| store.idle()));
    cx.run_until_parked();

    assert_eq!(events.take(), Vec::<UiStateEvent>::new());
    assert!(file_names(&local).is_empty());
    scratch.finish();
}
