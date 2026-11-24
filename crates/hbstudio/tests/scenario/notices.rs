//! The part-2 notices (`hbstudio.md` 49.22 item 2, 49.23 item 2, 49.26 "알림"): the view's
//! notices of part 2 and the outline panel's refusal go to the notice log with their level.
//! `CompletionUnavailable` is in `commands` (the assembly without the analysis). `FixRefused`
//! cannot be made here: its value is `hbs_script`'s, which is no dependency of this crate, and
//! the real analysis refuses a fix only on an internal mismatch (49.29).

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_ui::tree::TreeError;
use hbs_view_source::fixtures::scenario::BOOT_PATH;
use hbs_workspace::fixtures::ANALYSIS_TEXT;
use hbs_workspace::{AnalysisEvent, CheckLayer, FixState, NavTarget};
use hbstudio::NoticeLevel;

use super::{
    OUTLINE_PANEL, analysis, caret_at, focus_view, line_start, menu, notices, open, outline_frame,
    press, set_clipboard, start_scenario, text,
};
use crate::support::ScratchApp;

/// Catches a fix of a stale analysis that is not a notice, or not a warning (the user can act
/// on it: the next analysis brings a fix of the current text).
#[gpui::test]
fn a_fix_of_a_stale_analysis_is_a_warning(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-notice-stale");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let relative = "tests/analysis.hbt";
    scratch.write(&scratch.project_path(relative), ANALYSIS_TEXT.as_bytes());
    let id = open(&mut h, &scratch, relative, NavTarget::Start);
    h.main_window().draw();
    let Some(published) = analysis(&h, id) else {
        panic!("nothing published");
    };
    let Some(finding) = published.findings.iter().find(|finding| {
        finding.layer == CheckLayer::Text && matches!(finding.fix, FixState::Fix(_))
    }) else {
        panic!("no text-layer finding with a fix: {:?}", published.findings);
    };
    let start = finding.diagnostic.range.start;
    // An edit after the mark, with nothing run after it: the text layer is stale.
    let before = text(&h, id);
    focus_view(&mut h, id);
    caret_at(&mut h, id, before.as_bytes().len());
    set_clipboard(&h, "\n");
    press(&mut h, "ctrl-v");
    caret_at(&mut h, id, start);
    press(&mut h, "ctrl-.");
    assert_eq!(menu(&h, id), None, "a fix menu over a stale analysis");
    assert_eq!(
        notices(&h),
        vec![(
            NoticeLevel::Warning,
            "빠른 수정: 쓸 수 없음(분석이 낡음)".to_owned()
        )]
    );
    // Nothing was fixed: the text is the text before plus the pasted line break.
    assert_eq!(text(&h, id).as_str(), format!("{}\n", before.as_str()));
    drop(h);
    scratch.finish();
}

/// Catches an outline refusal that is not a notice, not a warning, or not in the window's
/// language (the tree's refusal was Korean in an English window before S7-LANG4): an analysis
/// whose outline the kit's tree refuses at the caret's row (a depth jump) is told in the log.
#[gpui::test]
fn the_outline_panels_refusal_is_a_warning(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-notice-outline");
    let mut h = start_scenario(cx, &scratch, Some(OUTLINE_PANEL));
    let id = open(&mut h, &scratch, BOOT_PATH, NavTarget::Start);
    h.main_window().draw();
    let Some(published) = analysis(&h, id) else {
        panic!("nothing published");
    };
    // The caret on line 22, inside the step `Start the target` (row 3, depth 1, line 21).
    let shown = text(&h, id);
    focus_view(&mut h, id);
    caret_at(&mut h, id, line_start(&shown, 22));
    h.main_window().draw();
    assert_eq!(outline_frame(&h).caret_row, Some(3));
    assert_eq!(notices(&h), Vec::new());
    // The same analysis with that row two levels deeper than the row before it, emitted from
    // the analysis entity's update as the service emits (S2-CG decisions 29 item 6).
    let mut jumped = (*published).clone();
    let mut outline = jumped.outline.to_vec();
    assert_eq!(outline[3].depth, 1);
    outline[3].depth = 2;
    jumped.outline = Arc::from(outline);
    let service = h.read(|assembly, _| assembly.models().analysis().unwrap().clone());
    h.cx.update(|cx| {
        service.update(cx, |_, cx| {
            cx.emit(AnalysisEvent::Updated {
                id,
                analysis: Arc::new(jumped),
            })
        })
    });
    h.main_window().draw();
    assert_eq!(
        notices(&h),
        vec![(
            NoticeLevel::Warning,
            // The window draws in English (the default): the panel's refusal is in that
            // language, not in Korean (S7-LANG4).
            TreeError::DepthJump { index: 3 }.message_in(hbs_ui::UiLanguage::English)
        )]
    );
    drop(h);
    scratch.finish();
}
