#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../fixtures/relations.rs"]
mod fixture;

use hbs_doc::{Document, LookupUncertainty, Uncertainty};
use hbs_plan::*;

fn assert_reason<T>(fact: &Fact<T>, reason: &Reason) {
    assert!(
        matches!(&fact.outcome, Outcome::Undetermined(issues) if issues.iter().any(|i| &i.reason == reason))
    );
}

#[test]
fn classification_and_roles_use_the_document_name_reader_without_trimming() {
    let catalog = fixture::snapshot();
    for space in [" ", "\t", "\u{a0}", "\u{3000}"] {
        for name in [format!("{space}FakeBegin"), format!("FakeBegin{space}")] {
            for cell in [name.clone(), format!("\"{name}\"")] {
                let source = format!("{}1,1,{cell},token=FAKE-A,0,fake\n", fixture::HEADER);
                let doc = Document::from_text(&source);
                // HC-191 / T018: CSV quoting makes no difference to name reading.
                assert_eq!(
                    doc.rows()[0].command_name(),
                    Err(LookupUncertainty::Unresolved(
                        Uncertainty::SurroundingWhitespace
                    ))
                );
                let a = calculate_analysis(&doc, Some(&catalog));
                let reason = Reason::DocumentInput(Uncertainty::SurroundingWhitespace);
                assert_reason(&a.plan.rows[0].classification, &reason);
                assert_reason(&a.relations.unknown_roles[0], &reason);
                assert!(
                    a.plan.rows[0]
                        .classification
                        .basis
                        .assumptions
                        .contains(&"HC-191")
                );
                assert!(
                    a.relations.unknown_roles[0]
                        .basis
                        .assumptions
                        .contains(&"HC-191")
                );
                assert_eq!(a.plan.inputs.document_source, source);
                assert_eq!(doc.source(), source);
                assert!(a.relations.events.is_empty());
                assert_reason(&a.evidence[0].kind, &reason);
            }
        }
    }
}

#[test]
fn other_command_failures_keep_the_existing_reasons() {
    let known = calculate_analysis(
        &Document::from_text(fixture::CONTEXT),
        Some(&fixture::snapshot()),
    );
    assert_eq!(
        known.plan.rows[0].classification.value(),
        Some(&RowKind::Action)
    );
    assert_eq!(
        known.plan.rows[1].classification.value(),
        Some(&RowKind::Expect)
    );
    // T017 acceptance 13: the only changed expectation is surrounding whitespace.
    for (body, reason) in [
        ("1,1,,token=FAKE-A,0,fake\n", Reason::CommandCellEmpty),
        (
            "1,1,-,token=FAKE-A,0,fake\n",
            Reason::DocumentInput(Uncertainty::DashIdentity),
        ),
        ("1,1,FakeBegin\n", Reason::CommandCellUnavailable),
        ("1,1,Unknown,token=FAKE-A,0,fake\n", Reason::CommandMissing),
        (
            "1,1,\"open,token=FAKE-A,0,fake\n",
            Reason::CommandCellUnavailable,
        ),
    ] {
        let a = calculate_analysis(
            &Document::from_text(&format!("{}{body}", fixture::HEADER)),
            Some(&fixture::snapshot()),
        );
        assert_reason(&a.plan.rows[0].classification, &reason);
        assert_reason(&a.relations.unknown_roles[0], &reason);
    }
}
