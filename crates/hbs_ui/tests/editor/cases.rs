//! `editor_cases()` replayed against the widget with the recording host, as the module
//! documentation of `hbs_ui::fixtures::cases` says (acceptance 1).
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use super::{Editor, source_bytes};
use gpui::{Modifiers, TestAppContext};
use hbs_ui::{
    editor::{EditorEvent, EditorOptions, FindMatches},
    fixtures::{
        cases::{EditorCase, Step, editor_cases},
        text::PlainText,
    },
};

/// Runs one case in an application of its own and returns what differs from the case.
fn replay(case: &EditorCase) -> Result<(), String> {
    let mut app = TestAppContext::single();
    let options = EditorOptions::new(
        case.options.indent_width,
        case.options.comment_prefix.map(Into::into),
        case.options.line_break,
    )
    .map_err(|error| format!("options: {error:?}"))?;
    let mut editor = Editor::with_options(
        &mut app,
        PlainText::new(case.bom, &case.lines),
        options,
        &[],
    );
    let selection = case.selection;
    editor
        .harness
        .update(|widget, window, cx| widget.set_selection(selection, window, cx))
        .map_err(|error| format!("set_selection of the case: {error:?}"))?;
    editor.harness.draw();
    let recorder = editor.events();
    let mut events: Vec<EditorEvent> = Vec::new();
    for (index, step) in case.steps.iter().enumerate() {
        let at = format!("step {index} {step:?}");
        match step {
            Step::Key(key) => {
                editor.harness.key(key);
            }
            Step::Commit(text) => {
                let part = editor.harness.part.clone();
                editor.harness.commit(&part, None, text);
            }
            Step::Mark { text, caret } => {
                let part = editor.harness.part.clone();
                editor.harness.mark(&part, None, text, Some(*caret..*caret));
            }
            Step::Unmark => {
                let part = editor.harness.part.clone();
                editor.harness.unmark(&part);
            }
            Step::Blur => {
                let root = editor.harness.root_focus();
                editor.harness.focus(&root);
            }
            Step::Deactivate => {
                editor.harness.deactivate();
                editor.harness.activate();
            }
            Step::Clipboard(text) => editor.harness.set_clipboard(text),
            Step::Perform(action) => {
                let action = *action;
                editor
                    .harness
                    .update(|widget, window, cx| widget.perform(action, window, cx))
                    .map_err(|error| format!("{at}: perform returned {error:?}"))?;
            }
            Step::Click { offset, shift } => {
                let position = editor.point_of(*offset);
                let modifiers = if *shift {
                    Modifiers::shift()
                } else {
                    Modifiers::none()
                };
                editor.harness.click(position, modifiers);
            }
            Step::DoubleClick { offset } => {
                let position = editor.point_of(*offset);
                editor.harness.double_click(position);
            }
            Step::Drag { from, to } => {
                let from = editor.point_of(*from);
                let to = editor.point_of(*to);
                editor.harness.drag(from, to);
            }
            Step::RefuseNext => editor.host.refuse_next(),
            Step::SetSource {
                lines,
                change,
                result,
            } => {
                editor.host.set_text(PlainText::new(case.bom, lines));
                let source = editor.host.source();
                let change = change.clone();
                let got = editor
                    .harness
                    .update(|widget, window, cx| widget.set_source(source, change, window, cx));
                if got != *result {
                    return Err(format!("{at}: set_source returned {got:?}"));
                }
            }
            Step::SetSelection { selection, result } => {
                let selection = *selection;
                let got = editor
                    .harness
                    .update(|widget, window, cx| widget.set_selection(selection, window, cx));
                if got != *result {
                    return Err(format!("{at}: set_selection returned {got:?}"));
                }
            }
            Step::Answer {
                ranges,
                complete,
                result,
            } => {
                events.extend(recorder.take());
                let request = events
                    .iter()
                    .rev()
                    .find_map(|event| match event {
                        EditorEvent::FindRequested(request) => Some(request.clone()),
                        _ => None,
                    })
                    .ok_or_else(|| format!("{at}: no FindRequested to answer"))?;
                let matches = FindMatches {
                    ranges: ranges.clone(),
                    complete: *complete,
                };
                let got = editor
                    .harness
                    .update(|widget, _, cx| widget.set_find_matches(&request, matches, cx));
                if got != *result {
                    return Err(format!("{at}: set_find_matches returned {got:?}"));
                }
            }
            Step::OwnerEdit {
                generation,
                edits,
                kind,
                selection_after,
                result,
            } => {
                let current = editor.harness.read(|widget, _| widget.generation());
                let generation = generation.unwrap_or(current);
                let (edits, kind, selection_after) = (edits.clone(), *kind, *selection_after);
                let got = editor.harness.update(|widget, window, cx| {
                    widget.edit(generation, edits, kind, selection_after, window, cx)
                });
                if got != *result {
                    return Err(format!("{at}: edit returned {got:?}"));
                }
            }
        }
        editor.settle();
        events.extend(recorder.take());
    }
    let mut differences = Vec::new();
    let requests = editor.host.requests();
    if requests != case.requests {
        differences.push(format!(
            "requests:\n  got  {requests:?}\n  want {:?}",
            case.requests
        ));
    }
    let bytes = editor
        .harness
        .read(|widget, _| source_bytes(widget.source().as_ref()));
    if bytes != case.bytes {
        differences.push(format!("bytes: got {bytes:?}, want {:?}", case.bytes));
    }
    let selection = editor.selection();
    if selection != case.selection_after {
        differences.push(format!(
            "selection: got {selection:?}, want {:?}",
            case.selection_after
        ));
    }
    let composition = editor
        .harness
        .read(|widget, _| widget.composition().map(str::to_owned));
    if composition.as_deref() != case.composition {
        differences.push(format!(
            "composition: got {composition:?}, want {:?}",
            case.composition
        ));
    }
    let status = editor.harness.read(|widget, _| widget.frame().find_status);
    if status != case.find_status {
        differences.push(format!(
            "find status: got {status:?}, want {:?}",
            case.find_status
        ));
    }
    let clipboard = editor.harness.clipboard();
    if clipboard.as_deref() != case.clipboard {
        differences.push(format!(
            "clipboard: got {clipboard:?}, want {:?}",
            case.clipboard
        ));
    }
    let rejected: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            EditorEvent::Rejected(error) => Some(*error),
            _ => None,
        })
        .collect();
    if rejected != case.rejected {
        differences.push(format!(
            "rejected: got {rejected:?}, want {:?}",
            case.rejected
        ));
    }
    let finds: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            EditorEvent::FindRequested(request) => Some(request.clone()),
            _ => None,
        })
        .collect();
    if finds != case.finds {
        differences.push(format!("finds: got {finds:?}, want {:?}", case.finds));
    }
    let replaces: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            EditorEvent::ReplaceRequested(request) => Some(request.clone()),
            _ => None,
        })
        .collect();
    if replaces != case.replaces {
        differences.push(format!(
            "replaces: got {replaces:?}, want {:?}",
            case.replaces
        ));
    }
    if differences.is_empty() {
        Ok(())
    } else {
        Err(differences.join("\n"))
    }
}

#[test]
fn every_editor_case_gives_its_requests_bytes_selection_and_rejections() {
    let cases = editor_cases();
    assert!(
        cases.len() > 250,
        "the contract wrote {} cases",
        cases.len()
    );
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            replay(case)
                .err()
                .map(|difference| format!("case {:?}:\n{difference}", case.name))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n\n")
    );
}

/// The replay sees the groups of plan 1.3 that this package's acceptance names: the IME
/// group and the pointer group are among the replayed cases, not left out.
#[test]
fn the_replayed_cases_hold_the_ime_and_pointer_groups() {
    let cases = editor_cases();
    let marks = cases
        .iter()
        .filter(|case| {
            case.steps
                .iter()
                .any(|step| matches!(step, Step::Mark { .. }))
        })
        .count();
    let pointer = cases
        .iter()
        .filter(|case| {
            case.steps.iter().any(|step| {
                matches!(
                    step,
                    Step::Click { .. } | Step::DoubleClick { .. } | Step::Drag { .. }
                )
            })
        })
        .count();
    assert!(marks >= 15, "{marks} composition cases");
    assert!(pointer >= 10, "{pointer} pointer cases");
}
