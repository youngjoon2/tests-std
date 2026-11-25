//! FR-UXA-58 (the skeleton): `파일: 새 테스트` makes a test file that starts with the smallest
//! test of the grammar, in the window's language (`hbs_workspace.md` 27.3.1, `hbstudio.md`
//! 49.11.1).

use gpui::TestAppContext;

use super::language;
use crate::scenario::{run_title, start_scenario};
use crate::support::ScratchApp;

/// Catches a new test file that starts empty, with a title in another language than the
/// window's, or as a document the save would not write: `파일: 새 테스트` with the name `first`
/// opens `first.hbt` holding `test 새 테스트` (`test New test` in English), unsaved, with
/// nothing to undo. Before FX-AUTH a new test file was empty.
#[gpui::test]
fn a_new_test_file_starts_with_the_skeleton_of_one_test(cx: &mut TestAppContext) {
    for (code, title, text) in [
        ("ko", "파일: 새 테스트", "test 새 테스트\n"),
        ("en", "File: New test", "test New test\n"),
    ] {
        let scratch = ScratchApp::new(&format!("fx-auth-skeleton-{code}"));
        language(&scratch, code);
        let mut h = start_scenario(cx, &scratch, None);
        run_title(&mut h, title);
        h.settle();
        assert!(h.cx.did_prompt_for_new_path(), "{code}");
        let chosen = scratch.project_path("tests/first");
        h.cx.simulate_new_path_selection(move |_| Some(chosen));
        h.settle();
        let made = scratch.project_path("tests/first.hbt");
        let snapshot = h.read(|a, cx| {
            let documents = a.models().documents().read(cx);
            documents
                .ids()
                .into_iter()
                .filter_map(|id| documents.snapshot(id))
                .find(|s| *s.path == *made)
        });
        let snapshot = snapshot.unwrap_or_else(|| panic!("{code}: first.hbt is not open"));
        assert_eq!(snapshot.text.as_str(), text, "{code}");
        assert!(snapshot.dirty && !snapshot.can_undo, "{code}");
        assert!(scratch.read(&made).is_none(), "{code}: nothing is written");
        drop(h);
        scratch.finish();
    }
}
