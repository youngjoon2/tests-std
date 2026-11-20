//! Sections 22 to 25 on any text (quality rule ER-5): `block_of`, `edit`, `quick_fix` and
//! `format` do not panic on any document and its script; every patch list they give applies to
//! the snapshot; an edit leaves the lines it does not touch as they were and adds no finding;
//! a fix and the standard form apply, and the standard form of a standard text is no patch.

use std::collections::HashMap;

use hbs_schema::{Diagnostic, Layer, Severity};
use hbs_script::{
    ChildPlace, EditOp, EditPlan, FormatRefusal, Script, block_of, edit, format, parse, quick_fix,
};
use hbs_text::{Patch, TextBuffer, TextDocument};
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

use super::{any_text, document, document_text};
use crate::support::nodes;

/// The document the patches give, or the failure of the test when they do not apply.
fn applied(document: &TextDocument, patches: &[Patch]) -> Result<TextDocument, TestCaseError> {
    let mut buffer = TextBuffer::new(document.clone());
    buffer
        .apply(patches)
        .map_err(|error| TestCaseError::fail(format!("{error:?}: {patches:?}")))?;
    Ok((*buffer.snapshot()).clone())
}

/// The number of findings of each kind.
fn counts(diagnostics: &[Diagnostic]) -> HashMap<&'static str, usize> {
    let mut counts = HashMap::new();
    for diagnostic in diagnostics {
        *counts.entry(diagnostic.kind.0).or_default() += 1;
    }
    counts
}

/// What every planned edit promises: the patches apply; a line that lies wholly outside every
/// patch, not even touching one at its ends, keeps its id and its content; no kind of finding
/// is more frequent after the edit.
fn check_plan(
    document: &TextDocument,
    script: &Script,
    plan: &EditPlan,
) -> Result<(), TestCaseError> {
    let after = applied(document, &plan.patches)?;
    for line in document.lines() {
        let outside = plan
            .patches
            .iter()
            .all(|patch| line.range.end < patch.range.start || line.range.start > patch.range.end);
        if !outside {
            continue;
        }
        let kept = after.line(line.id);
        prop_assert!(kept.is_some(), "line {} lost its id", line.number);
        if let Some(kept) = kept {
            prop_assert_eq!(after.text(kept.content), document.text(line.content));
        }
    }
    let before = counts(&script.diagnostics);
    for (kind, count) in counts(&parse(&after).diagnostics) {
        prop_assert!(
            count <= before.get(kind).copied().unwrap_or(0),
            "{} more often after the edit\n{}",
            kind,
            after.as_str()
        );
    }
    for id in plan.reparented.iter().chain(&plan.reindented) {
        prop_assert!(document.line(*id).is_some());
    }
    Ok(())
}

fn check_tools(text: &str) -> Result<(), TestCaseError> {
    let document = document(text)?;
    let script = parse(&document);
    let all = nodes(&script);
    let errors = script.diagnostics.iter().any(|diagnostic| {
        diagnostic.severity == Severity::Error
            && matches!(diagnostic.layer, Layer::Syntax | Layer::Structure)
    });
    match format(&document, &script) {
        Ok(patches) => {
            prop_assert!(!errors);
            let after = applied(&document, &patches)?;
            let again = parse(&after);
            prop_assert_eq!(format(&after, &again), Ok(Vec::new()), "{}", after.as_str());
        }
        Err(FormatRefusal::HasErrors) => prop_assert!(errors),
    }
    for diagnostic in &script.diagnostics {
        if let Ok(patches) = quick_fix(&document, &script, diagnostic) {
            prop_assert!(!patches.is_empty());
            applied(&document, &patches)?;
        }
    }
    for (index, node) in all.iter().enumerate() {
        let block = block_of(&document, &script, node.line);
        prop_assert!(block.is_ok(), "{:?}", block);
        let other = all[(index * 7 + 3) % all.len()];
        let ops = [
            EditOp::RemoveBlock { node: node.line },
            EditOp::MoveBlock {
                node: node.line,
                parent: Some(other.line),
                before: None,
            },
            EditOp::MoveBlock {
                node: node.line,
                parent: None,
                before: Some(other.line),
            },
            EditOp::InsertChild {
                parent: node.line,
                at: ChildPlace::Last,
                text: "wait 1 s".to_owned(),
            },
            EditOp::InsertChild {
                parent: node.line,
                at: ChildPlace::First,
                text: "main.on".to_owned(),
            },
            EditOp::AddArgument {
                line: node.line,
                name: hbs_schema::fixtures::name("rate"),
                value: "1kHz".to_owned(),
            },
            EditOp::ReplaceToken {
                range: node.range,
                text: "main.off".to_owned(),
            },
        ];
        for op in &ops {
            if let Ok(plan) = edit(&document, &script, op) {
                check_plan(&document, &script, &plan)?;
            }
        }
    }
    if let Ok(plan) = edit(
        &document,
        &script,
        &EditOp::InsertUses {
            type_name: hbs_schema::TypeName::new("supply")
                .unwrap_or_else(|| panic!("`supply` is a type name")),
            role: hbs_schema::fixtures::name("aux"),
        },
    ) {
        check_plan(&document, &script, &plan)?;
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 256, ..ProptestConfig::default() })]

    #[test]
    fn the_tools_on_a_document_of_hbt_words_give_patches_that_apply(text in document_text()) {
        check_tools(&text)?;
    }

    #[test]
    fn the_tools_on_any_text_give_patches_that_apply(text in any_text()) {
        check_tools(&text)?;
    }
}
