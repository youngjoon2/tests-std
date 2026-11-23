//! Hand copy of contract 49.31, and the test seam for a refused quick fix.
use gpui::App;
use hbs_text::ByteRange;
use hbs_workspace::{AnalysisEvent, CheckLayer, DocumentId, FixState};
use std::sync::Arc;

use crate::Assembly;

pub fn expected_commands_stage3() -> Vec<(&'static str, &'static str)> {
    vec![
        ("hbstudio.editor.view_source", "보기: 원문"),
        ("hbstudio.editor.view_steps", "보기: 단계"),
        ("hbstudio.editor.view_diagram", "보기: 다이어그램"),
        ("shell.problems.show", "문제: 문제 보기"),
        ("hbstudio.workspace.pick_dut", "작업공간: DUT 프로필 고르기"),
    ]
}

pub fn expected_panels_stage3() -> [&'static str; 2] {
    ["hbstudio.panel.command", "hbstudio.panel.problems"]
}

/// Publish a hand finding through the assembled analysis service, retaining the current key,
/// range and all the other findings. The caller supplies the refused fix from the source-view
/// fixture. Returns its range so a test can ask the real editor to fix that mark.
pub fn publish_refused_fix(
    assembly: &Assembly,
    document: DocumentId,
    refusal: FixState,
    cx: &mut App,
) -> Option<ByteRange> {
    if !matches!(refusal, FixState::Refused(_)) {
        return None;
    }
    let service = assembly.models().analysis()?;
    let published = service.read(cx).snapshot(document)?;
    let mut replacement = (*published).clone();
    let findings = Arc::make_mut(&mut replacement.findings);
    let finding = findings.iter_mut().find(|finding| {
        finding.layer == CheckLayer::Text && matches!(finding.fix, FixState::Fix(_))
    })?;
    let range = finding.diagnostic.range;
    finding.fix = refusal;
    service.update(cx, |_, cx| {
        cx.emit(AnalysisEvent::Updated {
            id: document,
            analysis: Arc::new(replacement),
        });
    });
    Some(range)
}
