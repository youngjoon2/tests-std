use hbs_doc::{Document, Edit, EditError, Editor, Span};

#[test]
fn display_distinguishes_revisions_through_edits_undo_and_redo() -> Result<(), EditError> {
    let mut editor = Editor::new(Document::from_text("# fake\n"));
    let original = editor.snapshot();
    let mut revisions = vec![editor.revision()];

    for text in ["# fake changed\n", "# fake\n"] {
        let outcome = editor.apply(&[Edit::Replace {
            span: Span {
                start: 0,
                end: editor.document().source().len(),
            },
            text: text.into(),
        }])?;
        assert!(outcome.changed);
        assert_eq!(outcome.revision, editor.revision());
        revisions.push(outcome.revision);
    }
    assert!(editor.document().same_content(&original));

    for _ in 0..5 {
        let undone = editor.undo()?;
        assert!(undone.changed);
        assert_eq!(undone.revision, editor.revision());
        revisions.push(undone.revision);
        let redone = editor.redo()?;
        assert!(redone.changed);
        assert_eq!(redone.revision, editor.revision());
        revisions.push(redone.revision);
        assert!(editor.document().same_content(&original));
    }

    let labels: Vec<_> = revisions.iter().map(ToString::to_string).collect();
    // Human-facing contract, including the first two-digit label; no Debug/type syntax.
    assert_eq!(
        labels,
        [
            "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11", "r12"
        ]
    );
    for (left, left_label) in revisions.iter().zip(&labels) {
        for (right, right_label) in revisions.iter().zip(&labels) {
            assert_eq!(left == right, left_label == right_label);
        }
        // A retained revision keeps its label after the Editor advances.
        assert_eq!(format!("{left}"), *left_label);
    }
    Ok(())
}

#[test]
fn unchanged_and_rejected_edits_keep_the_display_label() -> Result<(), EditError> {
    let mut editor = Editor::new(Document::from_text("# fake\n"));
    let revision = editor.revision();
    let label = revision.to_string();
    for outcome in [editor.apply(&[])?, editor.undo()?, editor.redo()?] {
        assert!(!outcome.changed);
        assert_eq!(outcome.revision, revision);
        assert_eq!(outcome.revision.to_string(), label);
    }
    let outcome = editor.apply(&[Edit::Replace {
        span: Span {
            start: 0,
            end: editor.document().source().len(),
        },
        text: editor.document().source().into(),
    }])?;
    assert!(!outcome.changed);
    assert_eq!(outcome.revision, revision);
    assert_eq!(outcome.revision.to_string(), label);

    let invalid = Span {
        start: 0,
        end: editor.document().source().len() + 1,
    };
    assert_eq!(
        editor.apply(&[Edit::Replace {
            span: invalid,
            text: String::new(),
        }]),
        Err(EditError::InvalidSpan(invalid))
    );
    assert_eq!(editor.revision(), revision);
    assert_eq!(editor.revision().to_string(), label);
    Ok(())
}
