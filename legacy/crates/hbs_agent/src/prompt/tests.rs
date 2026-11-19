use super::*;
use hbs_doc::Editor;
use std::sync::Arc;

// Independently written from T062 decision 5, AI-1/4/5 and document 01 §3/§5.
// Do not build expectations from the production constants or generated output (TS-5).
const EXPECTED_HEADER: &str = concat!(
    "Studio 문맥\n",
    "붙인 파일은 사용자 파일의 사본입니다. 변경은 사용자가 검토해 고른 구간만 원본 문서에 반영됩니다.\n",
    "범위는 이번 턴에 붙인 사본의 물리 행 번호(1부터)를 가리키는 안내입니다. 파일 전체가 붙으며, 범위 밖 변경도 제안에 포함됩니다.\n",
    "ID, payload, 기대값, 관측 시간처럼 모르는 값은 지어내지 말고 그 값 자리에 ⟦미확정: <이유>⟧를 쓰십시오. 예시값을 실제 DUT 값으로 채우지 마십시오.\n",
    "명령 이름과 허용 키는 hbstudio-knowledge 지식 도구로 확인하십시오. 도구가 알려 주지 않는 것은 미확정으로 두십시오.\n",
    "TC에 장비 초기화·실행·Flash를 자동으로 붙이지 마십시오.\n",
    "붙인 파일과 범위:\n",
);

// T062 decision 4: physical lines are counted here from these exact bytes.
const SOURCE: &str = concat!(
    "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n", // 1
    "2,7,Fake,,0,first\r\n",                                          // 2
    "1,1,Fake,,0,other TC\r\n",                                       // 3
    "2,7,Fake,,0,second\r\n",                                         // 4: nonadjacent same slot
    "# unchanged comment\r\n",                                        // 5
    "2,9,Fake,,0,other slot\r\n",                                     // 6
    "3,4,Fake,,0,last",                                               // 7: no ending
);

fn attachment(id: u64, name: &str, source: &str) -> Attachment {
    let editor = Editor::new(Document::from_text(source));
    Attachment {
        id: AttachmentId(id),
        name: name.to_owned(),
        document: editor.snapshot(),
        revision: editor.revision(),
    }
}

fn scope(id: u64, scope: PromptScope) -> AttachmentScope {
    AttachmentScope {
        id: AttachmentId(id),
        scope,
    }
}

fn selected(id: u64, items: Vec<ScopeItem>) -> AttachmentScope {
    scope(id, PromptScope::Selected(items))
}

#[test]
fn exact_context_has_two_text_blocks_and_snapshot_physical_lines() {
    // T062 criteria 1/2/5; HC-149. BOM is not a physical line; CRLF is one ending.
    let attachments = vec![
        attachment(1, "선택.csv", SOURCE),
        attachment(2, "whole.csv", SOURCE),
    ];
    let snapshot = Arc::clone(&attachments[0].document);
    let scopes = vec![
        selected(
            1,
            vec![
                ScopeItem::Slot(SlotKey { tc: 2, sequence: 7 }),
                ScopeItem::TestCase(1),
            ],
        ),
        scope(2, PromptScope::WholeDocument),
    ];
    let message = "  사용자 원문\r\n\"인용\"\\ 경로 😀\0끝\n";
    let prompt = PreparedPrompt::new(attachments.clone(), &scopes, message).unwrap();
    let expected = format!(
        "{EXPECTED_HEADER}{}",
        concat!(
            "- 파일: \"선택.csv\"\n",
            "  범위:\n",
            "    - TC 2 / Sequence 7: 물리 행 2, 4\n",
            "    - TC 1: 모든 슬롯\n",
            "      - Sequence 1: 물리 행 3\n",
            "- 파일: \"whole.csv\"\n",
            "  범위: 문서 전체\n",
        )
    );
    assert_eq!(prompt.context().as_bytes(), expected.as_bytes());
    assert_eq!(prompt.blocks().len(), 2);
    for (block, expected_text) in prompt.blocks().iter().zip([expected.as_str(), message]) {
        let value: serde_json::Value = serde_json::from_str(block.get()).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"type": "text", "text": expected_text})
        );
    }
    assert!(Arc::ptr_eq(&snapshot, &prompt.attachments()[0].document));
    assert_eq!(
        prompt.attachments()[0].document.as_bytes(),
        SOURCE.as_bytes()
    );
    assert_eq!(snapshot.bom().unwrap().end, 3);
    assert_eq!(snapshot.lines().len(), 7);
    assert!(
        snapshot.lines()[..6]
            .iter()
            .all(|line| line.ending == hbs_doc::LineEnding::CrLf)
    );
    let again = PreparedPrompt::new(attachments, &scopes, message).unwrap();
    assert_eq!(
        prompt
            .blocks()
            .iter()
            .map(|block| block.get())
            .collect::<Vec<_>>(),
        again
            .blocks()
            .iter()
            .map(|block| block.get())
            .collect::<Vec<_>>()
    );
}

#[test]
fn selecting_a_tc_lists_every_slot_and_nonadjacent_row() {
    // T062 criterion 2: TC selection uses hbs_doc's original slot/row order.
    let prompt = PreparedPrompt::new(
        vec![attachment(1, "case.csv", SOURCE)],
        &[selected(1, vec![ScopeItem::TestCase(2)])],
        "",
    )
    .unwrap();
    assert_eq!(
        prompt.context(),
        format!(
            "{EXPECTED_HEADER}{}",
            concat!(
                "- 파일: \"case.csv\"\n",
                "  범위:\n",
                "    - TC 2: 모든 슬롯\n",
                "      - Sequence 7: 물리 행 2, 4\n",
                "      - Sequence 9: 물리 행 6\n",
            )
        )
    );
}

#[test]
fn adjacent_rows_are_compacted_using_physical_numbers() {
    // T062 decision 4 permits compact ranges; these are physical rows 2 and 3.
    let source =
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,0,a\n1,1,Fake,,0,b\n";
    let prompt = PreparedPrompt::new(
        vec![attachment(1, "case.csv", source)],
        &[selected(
            1,
            vec![ScopeItem::Slot(SlotKey { tc: 1, sequence: 1 })],
        )],
        "",
    )
    .unwrap();
    assert_eq!(
        prompt.context(),
        format!(
            "{EXPECTED_HEADER}{}",
            concat!(
                "- 파일: \"case.csv\"\n",
                "  범위:\n",
                "    - TC 1 / Sequence 1: 물리 행 2-3\n",
            )
        )
    );
}

#[test]
fn every_invalid_scope_returns_its_cause_without_a_prompt() {
    // T062 decision 4/criterion 3: no omitted, widened, or substituted scope.
    let id = AttachmentId(1);
    let slot = SlotKey { tc: 2, sequence: 7 };
    for (scopes, expected) in [
        (
            vec![selected(1, vec![ScopeItem::TestCase(99)])],
            PromptError::UnknownTestCase { id, tc: 99 },
        ),
        (
            vec![selected(
                1,
                vec![ScopeItem::Slot(SlotKey {
                    tc: 2,
                    sequence: 99,
                })],
            )],
            PromptError::UnknownSlot {
                id,
                slot: SlotKey {
                    tc: 2,
                    sequence: 99,
                },
            },
        ),
        (
            vec![selected(
                1,
                vec![ScopeItem::Slot(SlotKey {
                    tc: 99,
                    sequence: 7,
                })],
            )],
            PromptError::UnknownSlot {
                id,
                slot: SlotKey {
                    tc: 99,
                    sequence: 7,
                },
            },
        ),
        (
            vec![selected(
                1,
                vec![ScopeItem::TestCase(2), ScopeItem::TestCase(2)],
            )],
            PromptError::DuplicateItem {
                id,
                item: ScopeItem::TestCase(2),
            },
        ),
        (
            vec![selected(
                1,
                vec![ScopeItem::Slot(slot), ScopeItem::Slot(slot)],
            )],
            PromptError::DuplicateItem {
                id,
                item: ScopeItem::Slot(slot),
            },
        ),
        (
            vec![selected(
                1,
                vec![ScopeItem::TestCase(2), ScopeItem::Slot(slot)],
            )],
            PromptError::OverlappingItems { id, slot },
        ),
        (
            vec![selected(
                1,
                vec![ScopeItem::Slot(slot), ScopeItem::TestCase(2)],
            )],
            PromptError::OverlappingItems { id, slot },
        ),
        (
            vec![scope(9, PromptScope::WholeDocument)],
            PromptError::UnknownAttachment(AttachmentId(9)),
        ),
        (vec![], PromptError::MissingScope(id)),
        (
            vec![
                scope(1, PromptScope::WholeDocument),
                scope(1, PromptScope::WholeDocument),
            ],
            PromptError::DuplicateScope(id),
        ),
        (vec![selected(1, vec![])], PromptError::EmptySelection(id)),
    ] {
        assert_eq!(
            PreparedPrompt::new(vec![attachment(1, "case.csv", SOURCE)], &scopes, "message")
                .unwrap_err(),
            expected
        );
    }
}

#[test]
fn unreadable_rows_reject_tc_and_slot_selection_but_preserve_whole_attachment() {
    // T062 v2 criterion 2 / hbs_doc §3.4 / HC-146: quoted newlines leave
    // the tail unresolved. Neither apparent row's numbers may be inferred.
    // Hand-counted physical lines: BOM + header=1, quote start=2,
    // apparent quote end=3, apparent next record=4. CRLF is one ending.
    let source = concat!(
        "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
        "1,1,Fake,,0,\"first\r\n",
        "second\"\r\n",
        "2,3,Fake,,0,apparent next record\r\n",
    );
    let file = attachment(1, "multiline.csv", source);
    assert!(file.document.test_cases().is_empty());
    assert_eq!(file.document.lines().len(), 4);
    assert_eq!(file.document.bom().unwrap().end, 3);
    assert!(
        file.document
            .lines()
            .iter()
            .all(|line| line.ending == hbs_doc::LineEnding::CrLf)
    );
    let prompt = PreparedPrompt::new(
        vec![file.clone()],
        &[scope(1, PromptScope::WholeDocument)],
        "",
    )
    .unwrap();
    assert_eq!(
        prompt.attachments()[0].document.as_bytes(),
        source.as_bytes()
    );
    assert!(Arc::ptr_eq(
        &prompt.attachments()[0].document,
        &file.document
    ));
    assert_eq!(prompt.attachments()[0].revision, file.revision);
    assert_eq!(
        prompt.context(),
        format!("{EXPECTED_HEADER}- 파일: \"multiline.csv\"\n  범위: 문서 전체\n")
    );
    for (tc, sequence) in [(1, 1), (2, 3)] {
        let slot = SlotKey { tc, sequence };
        for (item, expected) in [
            (
                ScopeItem::TestCase(tc),
                PromptError::UnknownTestCase { id: file.id, tc },
            ),
            (
                ScopeItem::Slot(slot),
                PromptError::UnknownSlot { id: file.id, slot },
            ),
        ] {
            assert_eq!(
                PreparedPrompt::new(vec![file.clone()], &[selected(1, vec![item])], "")
                    .unwrap_err(),
                expected
            );
        }
    }
}

#[test]
fn no_attachments_still_have_promises_and_user_message_has_no_context_limit() {
    // T062 decisions 5/6, criterion 5: every turn is self-contained; user text is exact.
    let message = "사용자 원문😀\r\n".repeat(8192);
    let prompt = PreparedPrompt::new(vec![], &[], &message).unwrap();
    assert_eq!(prompt.context(), format!("{EXPECTED_HEADER}없음\n"));
    let block: serde_json::Value = serde_json::from_str(prompt.blocks()[1].get()).unwrap();
    assert_eq!(
        block["text"].as_str().unwrap().as_bytes(),
        message.as_bytes()
    );
    assert!(message.len() > MAX_CONTEXT_BYTES);
}

#[test]
fn context_accepts_exact_byte_budget_and_rejects_one_more_byte() {
    // T062 decision 6/criterion 4: calculate lengths from the hand-written format,
    // never infer a budget by copying or measuring generated context.
    let overhead = "- 파일: \"\"\n  범위: 문서 전체\n".len();
    let count = (65_536 - EXPECTED_HEADER.len() - overhead - 1) / (overhead + 200);
    let last_name_len = 65_536 - EXPECTED_HEADER.len() - count * (overhead + 200) - overhead;
    assert!((1..255).contains(&last_name_len));
    let base = attachment(0, "base.csv", "");
    let mut files = Vec::new();
    for index in 0..count {
        let mut file = base.clone();
        file.id = AttachmentId(index as u64);
        file.name = format!("{index:04}{}", "x".repeat(196));
        files.push(file);
    }
    let mut last = base;
    last.id = AttachmentId(count as u64);
    last.name = "z".repeat(last_name_len);
    files.push(last);
    let scopes: Vec<_> = files
        .iter()
        .map(|file| scope(file.id.0, PromptScope::WholeDocument))
        .collect();
    let prompt = PreparedPrompt::new(files.clone(), &scopes, "").unwrap();
    assert_eq!(prompt.context().len(), 65_536);
    files.last_mut().unwrap().name.push('z');
    assert_eq!(
        PreparedPrompt::new(files, &scopes, "").unwrap_err(),
        PromptError::ContextTooLarge {
            size: 65_537,
            limit: 65_536
        }
    );
}

#[test]
fn invalid_names_and_duplicate_document_identity_never_enter_context() {
    // T062 decision 5: context contains relative names only; reuse T033 name rules.
    for name in [
        "C:\\fake\\case.csv",
        "/fake/case.csv",
        "../case.csv",
        "NUL",
        "line\nname.csv",
    ] {
        assert_eq!(
            PreparedPrompt::new(
                vec![attachment(1, name, "")],
                &[scope(1, PromptScope::WholeDocument)],
                ""
            )
            .unwrap_err(),
            PromptError::InvalidAttachmentName {
                id: AttachmentId(1),
                name: name.to_owned()
            }
        );
    }
    assert_eq!(
        PreparedPrompt::new(
            vec![attachment(1, "a.csv", ""), attachment(1, "b.csv", "")],
            &[scope(1, PromptScope::WholeDocument)],
            ""
        )
        .unwrap_err(),
        PromptError::DuplicateAttachment(AttachmentId(1))
    );
}
