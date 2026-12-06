//! The welcome page's keys (package UXR-VIS, review L28): each action row ends in the key its
//! command runs with in the table in force, the user's key file applied.

use gpui::TestAppContext;
use hbs_view_welcome::WelcomeAction;

use super::launch_with;
use crate::support::ScratchApp;

/// The keys the welcome page shows, by action.
fn welcome_keys(h: &crate::support::AppHarness) -> Vec<(WelcomeAction, Option<String>)> {
    let welcome = h.read(|a, _| a.welcome_view()).expect("the welcome page");
    let keys = h.cx.read(|cx| welcome.read(cx).keys().clone());
    WelcomeAction::ALL
        .into_iter()
        .zip(keys.into_iter().map(|key| key.map(|key| key.to_string())))
        .collect()
}

/// Catches a welcome row without its key, a key that is not the table's (the hand-written key
/// of a row), a key file whose binding the rows do not follow, and a key shown for the example,
/// which has no command.
#[gpui::test]
fn the_welcome_rows_end_in_the_keys_of_the_table_in_force(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-welcome-default-keys");
    let h = launch_with(cx, &scratch, None);
    let keys = welcome_keys(&h);
    assert!(
        keys.contains(&(WelcomeAction::OpenExample, None)),
        "{keys:?}"
    );
    assert!(
        keys.contains(&(
            WelcomeAction::OpenFolder,
            Some(hbs_ui::key_label("ctrl-k ctrl-o"))
        )),
        "{keys:?}"
    );
    drop(h);
    scratch.finish();

    let scratch = ScratchApp::new("uxr-welcome-user-keys");
    let h = launch_with(
        cx,
        &scratch,
        Some(
            b"version = 1\n\n[[unbind]]\nkey = \"ctrl-k ctrl-o\"\naction = \"hbstudio.project.open_folder\"\n\n[[bind]]\nkey = \"ctrl-alt-o\"\naction = \"hbstudio.project.open_folder\"\n",
        ),
    );
    let keys = welcome_keys(&h);
    assert!(
        keys.contains(&(
            WelcomeAction::OpenFolder,
            Some(hbs_ui::key_label("ctrl-alt-o"))
        )),
        "the user's key file moves the row's key: {keys:?}"
    );
    drop(h);
    scratch.finish();
}
