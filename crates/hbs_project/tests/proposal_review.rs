#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used)] // Contract assertions.
use futures::FutureExt;
use hbs_project::{
    conversation::{script::*, *},
    proposal_review::*,
    service::*,
};
#[path = "../fixtures/proposal_review.rs"]
mod fixture;
use fixture::{BASE, HEADER, Scene, TARGET};

#[test]
fn public_fixture_builds_slot_components_sides_markers_and_summary() {
    let scene = Scene::new(BASE);
    scene.target(TARGET);
    let proposal = scene.proposal();
    let task = scene
        .h
        .cx
        .update(|cx| prepare(cx.background_executor(), proposal.clone()));
    scene.h.cx.run_until_parked();
    let review = task.now_or_never().unwrap();
    assert!(std::sync::Arc::ptr_eq(review.proposal(), &proposal));
    assert_eq!(
        review
            .units()
            .iter()
            .map(|u| u.changes.clone())
            .collect::<Vec<_>>(),
        vec![
            vec![0],
            vec![1, 2],
            vec![3],
            vec![4],
            vec![5],
            vec![6],
            vec![7]
        ]
    );
    assert_eq!(review.summary().slots, 7);
    assert_eq!(
        review.summary().rows,
        RowCounts {
            added: 0,
            removed: 0,
            modified: 9,
            base: 9,
            target: 9
        }
    );
    assert_eq!(review.summary().units, 7);
    assert_eq!(review.summary().unknown_markers, 2);
    assert_eq!(
        review.summary().description,
        "변경 제안: 슬롯 7개, 행 9개 · 검토 단위 7개 · 미확정 표시 2개"
    );
    for i in [0, 6] {
        assert_eq!(review.units()[i].slot_notice(), Some(NO_SLOT));
    }
    let slots = |index: usize| {
        review.units()[index]
            .slots
            .iter()
            .map(|s| (s.key.tc, s.key.sequence, s.in_base, s.in_target))
            .collect::<Vec<_>>()
    };
    assert_eq!(slots(1), vec![(1, 1, true, true)]);
    assert_eq!(slots(2), vec![(1, 2, true, true), (1, 3, true, true)]);
    assert_eq!(slots(3), vec![(1, 4, true, false), (1, 5, false, true)]);
    assert_eq!(
        review.units()[3].slots[0].description,
        "기준 · TC 1 / Sequence 4"
    );
    assert_eq!(
        review.units()[3].slots[1].description,
        "대상 · TC 1 / Sequence 5"
    );
    assert_eq!(review.units()[4].blocked_reason(), Some(UNCONFIRMED));
    assert_eq!(review.units()[1].blocked_reason(), None);
    let marker = review.marker(0).unwrap();
    assert_eq!(marker.target_line, 11);
    assert_eq!(marker.reason, Some("  \"\"FAKE\"\"  "));
    let original = proposal
        .unknown_reason(&proposal.unknown_markers()[0])
        .unwrap();
    assert_eq!(marker.reason.unwrap().as_ptr(), original.as_ptr());
    assert_eq!(review.marker(1).unwrap().reason, None);
    assert_eq!(review.marker(1).unwrap().description, "깨진 미확정 표시");
    assert!(review.marker(2).is_none());
    let all = review
        .units()
        .iter()
        .flat_map(|u| u.changes.iter().copied())
        .collect::<Vec<_>>();
    let mut sorted = all.clone();
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        (0..proposal.diff().changes().len()).collect::<Vec<_>>()
    );
    assert_eq!(
        (0..8)
            .map(|c| review.unit_for_change(c).unwrap())
            .collect::<Vec<_>>(),
        vec![0, 1, 1, 2, 3, 4, 5, 6]
    );
    assert_eq!(review.unit_for_change(8), None);
    assert!(matches!(
        scene
            .h
            .cx
            .read(|cx| scene.h.service.read(cx).proposal_availability(
                scene.turn,
                scene.attachment,
                cx
            )),
        Ok(ProposalAvailability::Current)
    ));
    let snapshot = scene.h.snapshot();
    let report = snapshot.turns[0].result.as_ref().unwrap();
    let text = collection_text(report);
    assert_eq!(text.documents[0].result.description, "변경 제안");
    assert_eq!(report.attachments[0].id, scene.attachment);
    assert_eq!(
        std::fs::read(&report.attachments[0].path).unwrap(),
        TARGET.as_bytes()
    );
    scene.close();
    assert_eq!(proposal.diff().target_source(), TARGET);
}

#[test]
fn transitive_slot_bridges_merge_nonadjacent_changes_in_file_order() {
    let base = format!(
        "{HEADER}1,1,Fake,,,a\n# A\n1,2,Fake,,,b\n# B\n1,1,Fake,,,c\n1,2,Fake,,,d\n# C\n2,1,Fake,,,e\n"
    );
    let target = base.replace(",,,", ",,,FAKE-");
    let scene = Scene::new(&base);
    scene.target(&target);
    let review = ProposalReview::new(scene.proposal());
    assert_eq!(
        review
            .units()
            .iter()
            .map(|u| u.changes.clone())
            .collect::<Vec<_>>(),
        vec![vec![0, 1, 2], vec![3]]
    );
    assert_eq!(review.summary().slots, 3);
    assert_eq!(review.summary().rows.total(), 5);
    scene.close();
}

#[test]
fn no_slot_changes_and_asymmetric_physical_line_counts() {
    let cases = [
        (
            format!("{HEADER}1,1,Fake,,,same\n"),
            format!("\u{feff}{HEADER}1,1,Fake,,,same\n"),
            RowCounts::default(),
            1,
        ),
        (
            format!("{HEADER}1,1,Fake,,,same\n"),
            format!(
                "{}1,1,Fake,,,same\n",
                HEADER.replace("Description", "FAKE-header")
            ),
            RowCounts {
                modified: 1,
                base: 1,
                target: 1,
                ..Default::default()
            },
            1,
        ),
        (
            "# old\n\n# keep\n".into(),
            "# new\n \n# keep\n".into(),
            RowCounts {
                modified: 2,
                base: 2,
                target: 2,
                ..Default::default()
            },
            1,
        ),
        (
            "# keep\n".into(),
            "# added\n# keep\n".into(),
            RowCounts {
                added: 1,
                target: 1,
                ..Default::default()
            },
            1,
        ),
        (
            "# removed\n# keep\n".into(),
            "# keep\n".into(),
            RowCounts {
                removed: 1,
                base: 1,
                ..Default::default()
            },
            1,
        ),
        (
            "# old1\n# old2\n# keep\n# old3\n".into(),
            "# new1\n# keep\n# new2\n# new3\n".into(),
            RowCounts {
                modified: 4,
                base: 3,
                target: 3,
                ..Default::default()
            },
            2,
        ),
        (
            format!("{HEADER}?,1,Fake,,,old\n"),
            format!("{HEADER}?,1,Fake,,,new\n"),
            RowCounts {
                modified: 1,
                base: 1,
                target: 1,
                ..Default::default()
            },
            1,
        ),
    ];
    for (base, target, counts, units) in cases {
        let scene = Scene::new(&base);
        scene.target(&target);
        let review = ProposalReview::new(scene.proposal());
        assert_eq!(review.summary().rows, counts);
        assert_eq!(review.summary().slots, 0);
        assert_eq!(review.summary().units, units);
        assert!(
            review
                .units()
                .iter()
                .all(|u| u.slot_notice() == Some(NO_SLOT))
        );
        scene.close();
    }
}

#[test]
fn selected_unit_applies_once_preserves_other_bytes_and_undo_restores_original() {
    let scene = Scene::new(BASE);
    scene.target(TARGET);
    let review = ProposalReview::new(scene.proposal());
    let apply = |selected| {
        let task = scene.h.cx.update(|cx| {
            scene.h.service.update(cx, |s, cx| {
                s.apply(scene.turn, scene.attachment, selected, cx)
            })
        });
        scene.h.cx.run_until_parked();
        task.now_or_never().unwrap()
    };
    let rejected = apply(vec![1, 2, 5]);
    assert_eq!(
        apply_result_description(&rejected, Some(&review)),
        "미확정값으로 반영 전체 거절 · 구간 5 (검토 단위 4)"
    );
    assert_eq!(
        scene.h.cx.read(|cx| scene
            .document
            .read(cx)
            .snapshot()
            .document
            .source()
            .to_owned()),
        BASE
    );
    let empty = apply(vec![]);
    assert_eq!(
        apply_result_description(&empty, Some(&review)),
        "변경 없음: 새 되돌리기 단계가 생기지 않음"
    );
    let result = apply(review.units()[1].changes.clone());
    assert_eq!(
        apply_result_description(&result, Some(&review)),
        "반영됨: 이번 반영은 되돌리기 한 번으로 돌아갑니다"
    );
    assert_eq!(
        scene.h.cx.read(|cx| scene
            .document
            .read(cx)
            .snapshot()
            .document
            .source()
            .to_owned()),
        BASE.replace("first", "FIRST").replace("second", "SECOND")
    );
    assert!(matches!(
        scene
            .h
            .cx
            .read(|cx| scene.h.service.read(cx).proposal_availability(
                scene.turn,
                scene.attachment,
                cx
            )),
        Ok(ProposalAvailability::Stale)
    ));
    let stale = apply(vec![6]);
    assert_eq!(
        apply_result_description(&stale, Some(&review)),
        "낡음: 기준 revision r0 · 지금 revision r1"
    );
    let undo = scene
        .h
        .cx
        .read(|cx| scene.document.read(cx).submit(DocumentCommand::Undo));
    scene.h.cx.run_until_parked();
    undo.now_or_never().unwrap().unwrap();
    assert_eq!(
        scene.h.cx.read(|cx| scene
            .document
            .read(cx)
            .snapshot()
            .document
            .source()
            .to_owned()),
        BASE
    );
    assert!(
        !scene
            .h
            .cx
            .read(|cx| scene.document.read(cx).snapshot().can_undo)
    );
    scene.close();
}

#[test]
fn collection_script_produces_unchanged_missing_invalid_large_and_extras() {
    for case in 0..5 {
        let scene = Scene::new(BASE);
        let edits = match case {
            0 => vec![],
            1 => vec![ScriptEdit::RemoveAttachment {
                id: scene.attachment,
            }],
            2 => vec![ScriptEdit::WriteAttachment {
                id: scene.attachment,
                bytes: vec![0xff, 0x80, 0, 0x41],
            }],
            3 => vec![ScriptEdit::ResizeAttachment {
                id: scene.attachment,
                size: 1_048_577,
            }],
            _ => vec![
                ScriptEdit::ExtraFile {
                    name: "FAKE-extra.txt".into(),
                    bytes: b"FAKE".to_vec(),
                },
                ScriptEdit::ExtraDirectory {
                    name: "FAKE-folder".into(),
                },
            ],
        };
        scene.collect(edits);
        let snapshot = scene.h.snapshot();
        let report = snapshot.turns[0].result.as_ref().unwrap();
        let collection = report.collection.as_ref().unwrap().as_ref().unwrap();
        let text = collection_text(report);
        assert_eq!(text.documents[0].id, scene.attachment);
        assert_eq!(text.documents[0].name, "document-1.csv");
        match case {
            0 => assert_eq!(text.documents[0].result.description, "바뀌지 않음"),
            1 => {
                assert!(matches!(
                    collection.documents[0].result,
                    DocumentResult::Missing
                ));
                assert_eq!(
                    text.documents[0].result.description,
                    "없어짐: 문서 전체 삭제 제안이 아님"
                );
            }
            2 => {
                assert_eq!(
                    text.documents[0].result.raw_excerpt,
                    Some(vec![0xff, 0x80, 0, 0x41])
                );
                assert_eq!(
                    text.documents[0].result.description,
                    "UTF-8 아님: 4바이트 · 앞부분 원시 바이트"
                );
            }
            3 => assert_eq!(
                text.documents[0].result.description,
                "크기 한도 초과: 1048577바이트 · 한도 1048576바이트"
            ),
            _ => {
                assert_eq!(collection.extras.entries.len(), 2);
                assert_eq!(text.extra_groups.len(), 2);
                let entries = &text.extras.as_ref().unwrap().entries;
                assert_eq!(entries[0].size, Some(4));
                assert_eq!(entries[1].size, None);
                for entry in entries {
                    assert!(entry.description.contains(EXTRA_NOTICE));
                    assert!(entry.description.contains(EXTRA_ORIGIN));
                }
            }
        }
        assert!(snapshot.turns[0].proposals.is_empty());
        scene.close();
    }
}

#[test]
fn collection_resync_uses_each_turns_captured_revision_and_cleans_up() {
    let mut scene = Scene::new(BASE);
    scene.target(TARGET);
    let task = scene.h.cx.read(|cx| {
        scene.document.read(cx).submit(DocumentCommand::Edit {
            base: None,
            edits: vec![hbs_doc::Edit::Replace {
                span: hbs_doc::Span { start: 0, end: 0 },
                text: "# FAKE unsaved\n".into(),
            }],
        })
    });
    scene.h.cx.run_until_parked();
    task.now_or_never().unwrap().unwrap();
    let attached = scene.h.attach(&scene.document, PromptScope::WholeDocument);
    scene.attachment = attached.info().id;
    scene.turn = scene
        .h
        .send(Draft {
            message: "FAKE second turn".into(),
            attachments: vec![attached],
        })
        .unwrap()
        .unwrap();
    scene.h.cx.run_until_parked();
    scene.target(&format!("# FAKE unsaved\n{TARGET}"));
    let proposal = scene.proposal();
    assert_eq!(proposal.base_revision().to_string(), "r1");
    assert_eq!(
        proposal.diff().base_source(),
        format!("# FAKE unsaved\n{BASE}")
    );
    assert!(matches!(
        scene
            .h
            .cx
            .read(|cx| scene.h.service.read(cx).proposal_availability(
                scene.turn,
                scene.attachment,
                cx
            )),
        Ok(ProposalAvailability::Current)
    ));
    let snapshot = scene.h.snapshot();
    let report = snapshot.turns[1].result.as_ref().unwrap();
    assert_eq!(report.preparation.as_ref().unwrap().retired.len(), 1);
    scene.close();
}

#[test]
fn ten_thousand_physical_lines_prepare_without_copying_source_per_unit() {
    let mut base = HEADER.to_owned();
    for i in 1..=10_000 {
        base.push_str(&format!("{i},1,Fake,,,FAKE-{i}\n"));
    }
    // Deleting every line has a linear diff fast path; the review still visits
    // 10,000 distinct slots, without an input-size-squared test allocation.
    let scene = Scene::new(&base);
    scene.target(HEADER);
    let proposal = scene.proposal();
    let now = std::time::Instant::now();
    let review = ProposalReview::new(proposal.clone());
    eprintln!("T121 review 10000 lines: {:?}", now.elapsed());
    assert_eq!(review.summary().slots, 10_000);
    assert_eq!(review.summary().rows.removed, 10_000);
    assert_eq!(review.summary().units, 1);
    assert_eq!(review.units()[0].slots.len(), 10_000);
    assert!(std::sync::Arc::ptr_eq(review.proposal(), &proposal));
    scene.close();
}
