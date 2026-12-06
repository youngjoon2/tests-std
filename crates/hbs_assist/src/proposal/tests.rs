use super::*;
use hbs_plan::impact::ImpactKind;
use hbs_text::TextBuffer;

fn input(base: &[u8], target: &[u8]) -> (TextBuffer, Proposal) {
    let buffer = TextBuffer::new(TextDocument::parse(base).unwrap());
    let p = Proposal {
        id: AttachmentId(12),
        base_revision: buffer.revision(),
        base: buffer.snapshot(),
        target: Arc::new(TextDocument::parse(target).unwrap()),
    };
    (buffer, p)
}
fn checked(_: &TextDocument) -> Result<Assessment, ReviewRefusal> {
    Ok(Assessment::default())
}

#[test]
fn protected_toml_keeps_its_bytes_when_adjacent_variables_are_accepted_and_undone() {
    let before =
        b"\xEF\xBB\xBFfeatures = [\r\n  'a',\r\n]\r\n[limits]\nmax = '9 V'\n[var]\nx = 4\r\ny = 2";
    let after=b"\xEF\xBB\xBFfeatures = [\r\n  'b',\r\n  'c',\r\n]\r\n[limits]\nmax = '90 V'\n[var]\nx = 8\r\ny = 3";
    let (mut buffer, p) = input(before, after);
    let doc = ReviewedDocument::prepare(p, ReviewKind::DutProfile, checked).unwrap();
    assert_eq!(doc.units.len(), 4);
    assert!(
        matches!(&doc.units[1].assessment,Err(ReviewRefusal::ProtectedKey(path)) if path==&["limits","max"])
    );
    let id = doc.base().id;
    assert!(matches!(
        doc.select(
            id,
            buffer.revision(),
            Selection::One {
                index: 1,
                confirmed: true
            },
            checked
        ),
        Err(ReviewRefusal::ProtectedKey(_))
    ));
    let change = doc
        .select(id, buffer.revision(), Selection::All, checked)
        .unwrap();
    buffer.apply_at(change.revision, &change.patches).unwrap();
    assert_eq!(buffer.snapshot().as_bytes(),b"\xEF\xBB\xBFfeatures = [\r\n  'b',\r\n  'c',\r\n]\r\n[limits]\nmax = '9 V'\n[var]\nx = 8\r\ny = 3");
    assert!(matches!(
        doc.select(id, buffer.revision(), Selection::All, checked),
        Err(ReviewRefusal::Stale)
    ));
    buffer.undo().unwrap();
    assert_eq!(buffer.snapshot().as_bytes(), before);
    assert!(!buffer.can_undo());
}

#[test]
fn all_skips_a_risky_step_and_rechecks_the_combined_text() {
    let before = b"hbt 1\ntest example\n  step first\n    wait 1 s\n  step second\n    wait 2 s\n";
    let after = b"hbt 1\ntest example\n  step first\n    wait 3 s\n  step next\n    wait 4 s\n";
    let (mut buffer, p) = input(before, after);
    let classify = |doc: &TextDocument| {
        let mut assessment = Assessment::default();
        if doc.as_bytes().windows(8).any(|w| w == b"wait 4 s") {
            assessment.risks.push(Impact {
                kind: ImpactKind::Observer,
                subject: hbs_schema::language::LocalizedText::raw("example observation".to_owned()),
                before: None,
                after: None,
            });
        }
        Ok(assessment)
    };
    let doc = ReviewedDocument::prepare(p, ReviewKind::Script, classify).unwrap();
    assert_eq!(doc.units.len(), 2);
    let id = doc.base().id;
    let risk = Selection::One {
        index: 1,
        confirmed: false,
    };
    assert!(matches!(
        doc.select(id, buffer.revision(), risk, classify),
        Err(ReviewRefusal::IndividualConfirmation)
    ));
    assert_eq!(
        doc.select(
            id,
            buffer.revision(),
            Selection::One {
                index: 1,
                confirmed: true
            },
            classify
        )
        .unwrap()
        .risks[0]
            .kind,
        ImpactKind::Observer
    );
    assert!(matches!(
        doc.select(id, buffer.revision(), Selection::All, |_| Err(
            ReviewRefusal::NoAnalysis("inputs changed".into())
        )),
        Err(ReviewRefusal::NoAnalysis(_))
    ));
    let clean = doc
        .select(id, buffer.revision(), Selection::All, classify)
        .unwrap();
    buffer.apply_at(clean.revision, &clean.patches).unwrap();
    assert_eq!(
        buffer.snapshot().as_bytes(),
        b"hbt 1\ntest example\n  step first\n    wait 3 s\n  step second\n    wait 2 s\n"
    );
}

#[test]
fn unparsable_target_and_protected_table_rename_cannot_be_applied() {
    let (_, p) = input(b"[var]\nx=1\n", b"[var\nx=1\n");
    assert!(matches!(
        ReviewedDocument::prepare(p, ReviewKind::DutProfile, checked),
        Err(ReviewRefusal::Toml(_))
    ));
    let (buffer, p) = input(b"[var]\nx=1\n", b"[limits]\nx=1\n");
    let doc = ReviewedDocument::prepare(p, ReviewKind::DutProfile, checked).unwrap();
    assert!(matches!(
        doc.select(doc.base().id, buffer.revision(), Selection::All, checked),
        Err(ReviewRefusal::NoSelection)
    ));
}

#[test]
fn explicit_bench_attachment_maps_only_its_selected_driver_back_to_the_original() {
    let original=b"# private host EXAMPLE.invalid\r\n[device.alias]\r\ndriver = 'demo.one' # keep\r\naddress = 'tcp:192.0.2.4:20'\r\n[device.alias.expect]\r\nserial = 'EXAMPLE0001'\r\n[wiring]\r\nsupply = 'alias'";
    let base = TextBuffer::new(TextDocument::parse(original).unwrap());
    let bench = BenchAttachment::selected(base.snapshot(), "alias").unwrap();
    assert_eq!(
        bench.copy.as_bytes(),
        b"[device.selected]\ndriver = \"demo.one\"\n"
    );
    let target = b"[device.selected]\ndriver = \"demo.two\"\n";
    let mut p = Proposal {
        id: AttachmentId(7),
        base_revision: base.revision(),
        base: Arc::clone(&bench.copy),
        target: Arc::new(TextDocument::parse(target).unwrap()),
    };
    let check = |doc: &TextDocument| {
        assert!(doc.as_bytes().windows(11).any(|w| w == b"EXAMPLE0001"));
        Ok(Assessment::default())
    };
    let doc = ReviewedDocument::prepare_bench(p.clone(), bench.clone(), check).unwrap();
    let change = doc
        .select(p.id, base.revision(), Selection::All, check)
        .unwrap();
    let mut buffer = base;
    buffer.apply_at(change.revision, &change.patches).unwrap();
    let expected = String::from_utf8(original.to_vec())
        .unwrap()
        .replace("'demo.one'", "\"demo.two\"");
    assert_eq!(buffer.snapshot().as_bytes(), expected.as_bytes());
    p.target = Arc::new(
        TextDocument::parse(
            b"[device.selected]\ndriver = \"demo.one\"\n[wiring]\nsupply = 'changed'\n",
        )
        .unwrap(),
    );
    let denied = ReviewedDocument::prepare_bench(p, bench, checked).unwrap();
    assert!(denied.units.iter().all(|u| u.assessment.is_err()));
}

#[test]
fn an_unresolved_line_blocks_its_own_step_and_repairing_that_step_is_allowed() {
    let old = b"test Example\n  step broken\n    wait\n    wait 1 s\n  step clear\n    wait 2 s\n";
    let new = b"test Example\n  step broken\n    wait\n    wait 3 s\n  step clear\n    wait 4 s\n";
    let (buffer, p) = input(old, new);
    let doc = ReviewedDocument::prepare(p, ReviewKind::Script, checked).unwrap();
    assert_eq!(doc.units.len(), 2);
    assert!(matches!(
        doc.units[0].assessment,
        Err(ReviewRefusal::Syntax(_) | ReviewRefusal::Unresolved(_))
    ));
    assert!(doc.units[1].assessment.is_ok());
    let edit = doc
        .select(doc.base().id, buffer.revision(), Selection::All, checked)
        .unwrap();
    assert_eq!(edit.patches.len(), 1);
    let (_, p) = input(
        old,
        b"test Example\n  step broken\n    wait 1 s\n    wait 3 s\n  step clear\n    wait 2 s\n",
    );
    let fixed = ReviewedDocument::prepare(p, ReviewKind::Script, checked).unwrap();
    assert!(fixed.units.iter().all(|unit| unit.assessment.is_ok()));
}

#[test]
fn projected_profile_sends_only_public_values_and_maps_accepted_changes_to_original_bytes() {
    let raw = include_str!("../../../../fixtures/s6/review/profile-private.dut.toml")
        .replace("\n", "\r\n");
    let hand = include_str!("../../../../fixtures/s6/review/profile-copy.dut.toml");
    let base = TextBuffer::new(TextDocument::parse(raw.as_bytes()).unwrap());
    let projection = ProfileAttachment::new(base.snapshot()).unwrap();
    assert_eq!(projection.copy.as_bytes(), hand.as_bytes());
    let target = hand.replace("= 7", "= 13");
    let doc = |s: &str| Arc::new(TextDocument::parse(s.as_bytes()).unwrap());
    let p = Proposal {
        id: AttachmentId(8),
        base_revision: base.revision(),
        base: projection.copy.clone(),
        target: doc(&target),
    };
    let review = ReviewedDocument::prepare_projected(
        p,
        RedactedAttachment::Profile(projection.clone()),
        checked,
    )
    .unwrap();
    let edit = review
        .select(AttachmentId(8), base.revision(), Selection::All, checked)
        .unwrap();
    let mut original = base;
    original.apply_at(edit.revision, &edit.patches).unwrap();
    assert_eq!(
        original.snapshot().as_bytes(),
        raw.replace("amount = 7", "amount = 13").as_bytes()
    );
    let candidate = doc(&format!("{hand}extra = [1, 2]\n"));
    let mut with_array = TextBuffer::new((*projection.original).clone());
    with_array
        .apply(&projection.merge(&candidate).unwrap())
        .unwrap();
    assert_eq!(
        with_array.snapshot().as_bytes(),
        format!("{raw}extra = [1, 2]\r\n").as_bytes()
    );
    assert!(matches!(
        projection.merge(&doc(&hand.replace("[redacted]", "changed"))),
        Err(ReviewRefusal::RedactedProfile)
    ));
    assert!(matches!(
        projection.merge(&doc(&format!("{hand}[image]\napp = 'changed'\n"))),
        Err(ReviewRefusal::ProtectedKey(_))
    ));
}

#[test]
fn new_table_and_test_headers_cannot_leave_their_children_in_another_parent() {
    let (buffer, p) = input(b"[var]\nx=1\n", b"[var]\nx=1\n[role.extra]\ntype='relay'\n");
    let doc = ReviewedDocument::prepare(p, ReviewKind::DutProfile, checked).unwrap();
    assert_eq!(doc.units.len(), 1);
    assert!(matches!(
        &doc.units[0].assessment,
        Err(ReviewRefusal::ProtectedKey(_))
    ));
    assert!(matches!(
        doc.select(doc.base().id, buffer.revision(), Selection::All, checked),
        Err(ReviewRefusal::NoSelection)
    ));
    let old = b"hbt 1\ntest A\n  step one\n    wait 1 s\n";
    let new = b"hbt 1\ntest A\n  step one\n    wait 1 s\ntest B\n  step two\n    wait 2 s\n";
    let (mut buffer, p) = input(old, new);
    let doc = ReviewedDocument::prepare(p, ReviewKind::Script, checked).unwrap();
    assert_eq!(doc.units.len(), 1);
    let choice = doc
        .select(doc.base().id, buffer.revision(), Selection::All, checked)
        .unwrap();
    buffer.apply_at(choice.revision, &choice.patches).unwrap();
    assert_eq!(buffer.snapshot().as_bytes(), new);
}

#[test]
fn array_element_values_and_added_elements_each_form_one_unit() {
    let old = b"[[rule]]\nwhen=[\n 'a',\n 'b',\n]\n";
    let new = b"[[rule]]\nwhen=[\n 'c',\n 'd',\n]\n[[rule]]\nname='extra'\n";
    let (mut buffer, p) = input(old, new);
    let doc = ReviewedDocument::prepare(p, ReviewKind::Simulation, checked).unwrap();
    assert_eq!(doc.units.len(), 2);
    for unit in doc.units.iter() {
        assert!(unit.assessment.is_ok(), "{:?}", unit.assessment);
    }
    let choice = doc
        .select(
            doc.base().id,
            buffer.revision(),
            Selection::One {
                index: 0,
                confirmed: false,
            },
            checked,
        )
        .unwrap();
    buffer.apply_at(choice.revision, &choice.patches).unwrap();
    assert_eq!(
        buffer.snapshot().as_bytes(),
        b"[[rule]]\nwhen=[\n 'c',\n 'd',\n]\n"
    );
    let (_, p) = input(b"[[x]]\nk=1\n[[x]]\nk=2\n", b"[[x]]\nk=1\n[[x]]\nk=3\n");
    let old = parse_toml(p.base.as_bytes()).unwrap();
    let new = parse_toml(p.target.as_bytes()).unwrap();
    let keys = profile_edit((&old, p.base.as_bytes()), (&new, p.target.as_bytes())).unwrap();
    assert!(
        keys.iter()
            .any(|k| k.path == ["x", "[1]", "k"] && !k.permitted)
    );
}

#[test]
fn changing_an_open_revision_keeps_its_review_visible_and_disables_every_accept() {
    use crate::{ReviewFile, ReviewSnapshot};
    let (mut buffer, p) = input(b"[var]\nx=1\n", b"[var]\nx=2\n");
    let id = p.id;
    let doc = ReviewedDocument::prepare(p, ReviewKind::DutProfile, checked).unwrap();
    let mut frame = ReviewSnapshot::prepare(vec![ReviewFile {
        id,
        name: "Example".into(),
        comparison: Ok(doc),
    }]);
    assert!(frame.bulk_available && frame.rows[0].selectable);
    let previous = buffer.revision();
    buffer
        .apply(&[Patch {
            range: hbs_text::ByteRange { start: 8, end: 9 },
            text: "3".into(),
        }])
        .unwrap();
    assert!(frame.invalidate_revisions(|_| Some(buffer.revision())));
    assert!(!frame.bulk_available && !frame.rows[0].selectable && frame.rows[0].stale);
    assert_eq!(frame.rows[0].after.as_ref(), "x=2\n");
    assert!(
        frame.rows[0]
            .notes
            .iter()
            .any(|(caption, _)| caption.english == "Stale" && caption.korean == "낡음")
    );
    assert!(!frame.invalidate_revisions(|_| Some(previous)));
    assert!(!frame.rows[0].selectable);
}

#[test]
fn selecting_only_a_child_of_an_omitted_header_fails_the_reparsed_membership_check() {
    let (_, p) = input(b"[var]\nx=1\n", b"[var]\nx=1\n[role.extra]\ntype='relay'\n");
    let start = p.base.as_bytes().len();
    let changes = [hbs_text::ChangedLines {
        before: hbs_text::ByteRange { start, end: start },
        after: p.target.lines()[3].range,
    }];
    let patch = changes[0].patch(&p.target).unwrap();
    let target = layout(ReviewKind::DutProfile, &p.target).unwrap();
    assert!(matches!(
        assess(
            &p,
            &target,
            &changes,
            &[patch],
            ReviewKind::DutProfile,
            None,
            &mut checked
        ),
        Err(ReviewRefusal::DifferentParent)
    ));
}

#[test]
fn a_line_ending_only_review_row_distinguishes_crlf_from_lf_before_acceptance() {
    let (_, proposal) = input(b"test T\r\n  wait 1 ms\r\n", b"test T\n  wait 1 ms\n");
    let id = proposal.id;
    let doc = ReviewedDocument::prepare(proposal, ReviewKind::Script, checked).unwrap();
    let review = crate::ReviewSnapshot::prepare(vec![crate::ReviewFile {
        id,
        name: "sample.hbt".into(),
        comparison: Ok(doc),
    }]);
    assert!(
        review
            .rows
            .iter()
            .any(|r| r.before.contains("␍␊") && r.after.contains("␊") && !r.after.contains("␍"))
    );
}

/// ux 8.1, FR-UXB-17 (the change summary bar above the input): the summary counts the files
/// with a proposed change and the lines their compared fragments remove and add; a file whose
/// change could not be compared is counted apart and its lines are not counted. Catches a
/// summary that counts rows for files, and a refused file counted as changing 0 lines.
#[test]
fn the_change_summary_counts_files_and_compared_lines_and_keeps_the_uncompared_apart() {
    use crate::{ReviewFile, ReviewSnapshot, ReviewSummary};
    let (_, p) = input(
        b"test T\n  step A\n    wait 1 ms\n  step B\n    wait 2 ms\n",
        b"test T\n  step A\n    wait 5 ms\n  step B\n    wait 2 ms\n    wait 3 ms\n",
    );
    let id = p.id;
    let doc = ReviewedDocument::prepare(p, ReviewKind::Script, checked).unwrap();
    let review = ReviewSnapshot::prepare(vec![
        ReviewFile {
            id,
            name: "a.hbt".into(),
            comparison: Ok(doc),
        },
        ReviewFile {
            id: AttachmentId(13),
            name: "b.hbt".into(),
            comparison: Err(ReviewRefusal::Stale),
        },
    ]);
    // Two fragments of the first file (steps A and B) and the refused second file.
    assert_eq!(review.rows.len(), 3);
    assert_eq!(
        review.summary(),
        Some(ReviewSummary {
            files: 2,
            removed: 1,
            added: 2,
            uncounted: 1,
        })
    );
    assert_eq!(ReviewSnapshot::default().summary(), None);
}

/// Package FX-AI2: what a review still proposes for an attachment is the copy the next request
/// works on. A rejected fragment is not in it, every change rejected leaves nothing to carry,
/// a refused file carries nothing, and a row gone `낡음` says so. The review a failed request
/// leaves keeps only the rows of the copies it carried. Catches a carried copy that keeps a
/// rejected change, one made of the agent's whole copy, a refused file's bytes carried, a stale
/// row taken as current, and rows of a dropped attachment restored.
#[gpui::test]
fn what_a_review_still_proposes_is_the_next_copy_without_the_rejected_changes(
    cx: &mut gpui::TestAppContext,
) {
    use crate::{Assist, ReviewFile, ReviewSnapshot};
    use gpui::AppContext;
    let (_, p) = input(
        b"test T\n  step A\n    wait 1 ms\n  step B\n    wait 2 ms\n",
        b"test T\n  step A\n    wait 5 ms\n  step B\n    wait 2 ms\n    wait 3 ms\n",
    );
    let id = p.id;
    let doc = ReviewedDocument::prepare(p, ReviewKind::Script, checked).unwrap();
    let review = ReviewSnapshot::prepare(vec![
        ReviewFile {
            id,
            name: "a.hbt".into(),
            comparison: Ok(doc),
        },
        ReviewFile {
            id: AttachmentId(13),
            name: "b.hbt".into(),
            comparison: Err(ReviewRefusal::RedactedProfile),
        },
    ]);
    let whole = review.remaining(id).unwrap();
    assert_eq!(
        (whole.file, &whole.units[..], whole.stale),
        (0, &[0, 1][..], false)
    );
    assert_eq!(
        review.copy_of(&whole).unwrap().as_bytes(),
        b"test T\n  step A\n    wait 5 ms\n  step B\n    wait 2 ms\n    wait 3 ms\n"
    );
    assert_eq!(review.remaining(AttachmentId(13)), None);
    assert_eq!(review.remaining(AttachmentId(99)), None);
    let kept = review.keeping(&[id]);
    assert_eq!(kept.rows.len(), 2);
    assert!(kept.rows.iter().all(|r| r.file == 0) && kept.bulk_available);
    assert_eq!(review.keeping(&[]).rows.len(), 0);
    assert!(!review.keeping(&[]).bulk_available);

    let assist = cx.new(Assist::new);
    assist.update(cx, |m, cx| {
        let shown = m.review();
        assert!(m.publish_review(&shown, review.clone(), cx));
        // Step A's fragment rejected: only step B's change is carried.
        let shown = m.review();
        assert!(m.reject_review(&shown, Some(0), cx));
        let rest = m.review().remaining(id).unwrap();
        assert_eq!(rest.units, [1]);
        assert_eq!(
            m.review().copy_of(&rest).unwrap().as_bytes(),
            b"test T\n  step A\n    wait 1 ms\n  step B\n    wait 2 ms\n    wait 3 ms\n"
        );
        // A row gone stale is told.
        let mut stale = (*m.review()).clone();
        assert!(stale.invalidate_revisions(|_| None));
        assert!(stale.remaining(id).unwrap().stale);
        // Every change rejected: nothing is carried.
        let shown = m.review();
        assert!(m.reject_review(&shown, Some(0), cx));
        assert_eq!(m.review().remaining(id), None);
    });
}
