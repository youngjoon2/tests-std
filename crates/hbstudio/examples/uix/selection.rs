//! Drive the same source selection as the Slots and Diagram controls.
use super::{Result, wait_for};
use gpui::{AnyWindowHandle, App, AsyncApp, Entity};
use hbs_plan::{Length, ProjectedKind, SourceMap};
use hbs_view_diagram::MarkKind;
use hbs_workspace::{DerivedState, DocumentId};
use hbstudio::Assembly;

/// The timed action window in the boot test's local step. Imported group windows can
/// have the same line IDs; the projection's file identity disambiguates them.
fn boot_window(app: &Assembly, doc: DocumentId, cx: &App) -> Option<SourceMap> {
    let analysis = app.models().analysis()?.read(cx).snapshot(doc)?;
    let projection = analysis.projection.as_ref()?;
    let steps = projection.tests.iter().flat_map(|test| &test.body);
    for step in steps {
        let ProjectedKind::Step { parts, .. } = &step.kind else {
            continue;
        };
        for part in parts {
            if let ProjectedKind::Action(action) = &part.kind
                && let Some(window) = action.windows.iter().find(|window| {
                    window.source.file == projection.file
                        && matches!(window.length, Length::Known(_))
                })
            {
                return Some(window.source);
            }
        }
    }
    None
}

pub(super) async fn steps(
    app: &Entity<Assembly>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (view, call, source) = wait_for("current boot slot and its action window", cx, |cx| {
        let a = app.read(cx);
        let view = a.steps_view(&a.shell()?.read(cx).active_tab()?)?;
        let frame = view.read(cx).frame(cx);
        if frame.state != DerivedState::Current || frame.cards.is_empty() {
            return None;
        }
        let id = view.read(cx).document();
        let source = boot_window(a, id, cx)?;
        let doc = a.models().documents().read(cx).snapshot(id)?;
        let call = doc.text.lines().iter().find(|line| {
            doc.text
                .text(line.content)
                .is_some_and(|raw| raw.trim_start().starts_with("call power_up "))
        })?;
        Some((view, call.id, source))
    })
    .await?;
    window
        .update(cx, |_, w, cx| {
            view.update(cx, |v, cx| v.set_folded(call, true, w, cx))
        })
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("Folding imported steps: {e:?}"))?;
    wait_for("folded power_up call", cx, |cx| {
        view.read(cx).frame(cx).folded.contains(&call).then_some(())
    })
    .await?;
    window
        .update(cx, |_, w, cx| {
            view.update(cx, |v, cx| v.select_line(source.line, w, cx))
        })
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("Selecting local slot window: {e:?}"))?;
    wait_for(
        "selected slot, its timeline lane and source row",
        cx,
        |cx| {
            let frame = view.read(cx).frame(cx);
            let lanes = frame.lanes?;
            (frame.highlighted == Some(source.line)
                && frame.card == Some(lanes.card.line)
                && lanes.card.file == source.file
                && lanes.lanes.iter().any(|lane| lane.source == source)
                && frame.lane_rows_built > 0
                && frame.visible.contains(&source.line))
            .then_some(())
        },
    )
    .await
}

pub(super) async fn diagram(
    app: &Entity<Assembly>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (view, source) = wait_for("current diagram of the boot document", cx, |cx| {
        let a = app.read(cx);
        let view = a.diagram_view(&a.shell()?.read(cx).active_tab()?)?;
        let doc = view.read(cx).document();
        let source = boot_window(a, doc, cx)?;
        (view.read(cx).frame(cx).state == DerivedState::Current).then_some((view, source))
    })
    .await?;
    window
        .update(cx, |_, w, cx| {
            view.update(cx, |v, cx| v.select_line(source.line, w, cx))
        })
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("Selecting local diagram window: {e:?}"))?;
    wait_for(
        "selected diagram row with its timed window marker",
        cx,
        |cx| {
            let frame = view.read(cx).frame(cx);
            let selected = frame.chain?.iter().position(|node| node.source == source)?;
            (frame.highlighted == Some(source.line)
                && frame
                    .painted
                    .iter()
                    .any(|row| row.index == selected && row.selected)
                && frame.timeline?.iter().any(|mark| {
                    mark.source == source
                        && mark.kind == MarkKind::WindowBar
                        && mark.interval.is_some()
                }))
            .then_some(())
        },
    )
    .await
}
