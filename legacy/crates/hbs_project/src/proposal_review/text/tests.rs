#![allow(clippy::unwrap_used)] // Tests construct otherwise unreachable error receipts.
use super::*;
use crate::{
    revision::{DocumentId, EditorId, RevisionStamp},
    service::OperationReceipt,
};
use hbs_doc::{Document, Edit, EditOutcome, Editor, Span};
use std::sync::Arc;

fn error() -> WorkspaceError {
    WorkspaceError {
        path: "FAKE/원문 경로".into(),
        kind: WorkspaceErrorKind::Io(IoFailure {
            kind: std::io::ErrorKind::PermissionDenied,
            raw_os_error: Some(73),
            message: "FAKE 원래 원인".into(),
        }),
    }
}
fn report() -> TurnReport {
    TurnReport {
        workspace: "FAKE".into(),
        attachments: vec![],
        preparation: Err(error()),
        prompt: None,
        collection: None,
        extras: vec![],
        cancelled: false,
        usable: true,
    }
}
fn stamp(revision: hbs_doc::Revision) -> RevisionStamp {
    RevisionStamp::new(DocumentId::new(), EditorId::new(), revision)
}
fn plain(text: &str) {
    for debug in [
        "ServiceError",
        "ApplyError",
        "WorkspaceError",
        "Unconfirmed {",
        "Stale {",
        "Some(",
        "None",
        "IoFailure",
        "Diff(",
        "Edit(",
    ] {
        assert!(!text.contains(debug), "{text}");
    }
}

#[test]
fn collection_absence_failure_and_unreadable_keep_original_causes() {
    let mut report = report();
    let text = collection_text(&report);
    assert_eq!(
        text.description,
        format!(
            "수집하지 않음: 준비 실패로 프롬프트를 보내지 않음 · {}",
            workspace_error_description(&error())
        )
    );
    assert!(text.documents.is_empty() && text.extras.is_none());
    report.collection = Some(Err(error()));
    assert_eq!(
        collection_text(&report).description,
        format!("수집 전체 실패: {}", workspace_error_description(&error()))
    );
    report.collection = None;
    report.prompt = Some(Err(acp::Error {
        kind: acp::ErrorKind::TurnInProgress,
        message: None,
        cleanup: None,
    }));
    assert_eq!(collection_text(&report).description, "수집하지 않음");
    let unreadable = document_result_text(&DocumentResult::Unreadable(error()));
    assert_eq!(
        unreadable.description,
        format!("읽지 못함: {}", workspace_error_description(&error()))
    );
    assert!(
        unreadable
            .description
            .contains("FAKE 원래 원인 · OS 오류 73")
    );
    assert!(unreadable.raw_excerpt.is_none());
    plain(&unreadable.description);
    let invalid = document_result_text(&DocumentResult::InvalidUtf8 {
        size: 918,
        excerpt: vec![0, 0xff, 0xfe, 0xc0, 0x80],
    });
    assert_eq!(
        invalid.description,
        "UTF-8 아님: 918바이트 · 앞부분 원시 바이트"
    );
    assert_eq!(invalid.raw_excerpt, Some(vec![0, 0xff, 0xfe, 0xc0, 0x80]));
    assert!(!invalid.description.contains('\u{fffd}'));
}

#[test]
fn failed_per_attachment_preparation_is_explained_without_a_collection() {
    let mut report = report();
    let failure = ResyncError {
        path: "FAKE/첨부.csv".into(),
        kind: ResyncErrorKind::Directory,
    };
    let revision = Editor::new(Document::from_text("")).revision();
    report.preparation = Ok(Resync {
        documents: vec![ResyncedDocument {
            id: AttachmentId(7),
            name: "첨부.csv".into(),
            base_revision: revision,
            result: Err(failure.clone()),
        }],
        retired: vec![RetiredAttachment {
            id: AttachmentId(8),
            name: "옛 첨부.csv".into(),
            result: Err(failure.clone()),
        }],
    });
    assert_eq!(
        collection_text(&report).description,
        format!(
            "수집하지 않음: 준비 실패로 프롬프트를 보내지 않음 · {} · {}",
            resync_error_description(&failure),
            resync_error_description(&failure)
        )
    );
}

#[test]
fn all_extra_kinds_sizes_truncation_errors_and_prior_failure_are_visible() {
    let entries = [
        (EntryKind::File, Some(0), "파일", "0바이트"),
        (EntryKind::Directory, None, "폴더", "크기 없음"),
        (EntryKind::Link, None, "링크", "크기 없음"),
        (EntryKind::Other, None, "기타", "크기 없음"),
    ]
    .into_iter()
    .map(|(kind, size, label, size_text)| {
        let entry = ExtraEntry {
            relative_path: "FAKE 원문".into(),
            kind,
            size,
        };
        let text = extra_entry_text(&entry);
        assert_eq!(text.relative_path, entry.relative_path);
        assert_eq!(text.kind, label);
        assert_eq!(text.size, size);
        assert_eq!(
            text.description,
            format!("FAKE 원문 · {label} · {size_text} · {EXTRA_NOTICE} · {EXTRA_ORIGIN}")
        );
        plain(&text.description);
        entry
    })
    .collect::<Vec<_>>();
    let listing = extra_listing_text(&ExtraListing {
        entries: entries.clone(),
        truncated: true,
        errors: vec![error()],
    });
    assert_eq!(
        listing.truncation,
        Some("제안 밖 목록 잘림: 전체 목록이 아님")
    );
    assert_eq!(
        listing.errors,
        vec![format!(
            "제안 밖 목록 오류: {}",
            workspace_error_description(&error())
        )]
    );
    let failure = ResyncError {
        path: error().path,
        kind: ResyncErrorKind::Changed,
    };
    let group = extra_group_text(&ExtraGroup {
        path: error().path,
        entries,
        errors: vec![error()],
        preparation_failure: Some(failure.clone()),
    });
    assert_eq!(
        group.preparation_failure,
        Some(format!(
            "이 자리의 앞선 준비 실패: {}",
            resync_error_description(&failure)
        ))
    );
    assert_eq!(group.notice, EXTRA_NOTICE);
    assert_eq!(group.origin, EXTRA_ORIGIN);
    assert_eq!(group.entries.len(), 4);
    assert_eq!(group.errors, listing.errors);
    let empty = extra_listing_text(&ExtraListing::default());
    assert!(empty.entries.is_empty() && empty.truncation.is_none());
    assert_eq!(empty.notice, EXTRA_NOTICE);
    assert_eq!(empty.origin, EXTRA_ORIGIN);
}

#[test]
fn apply_and_service_error_branches_never_claim_inspection_or_success() {
    let mut editor = Editor::new(Document::from_text("# FAKE\n"));
    let base = editor.revision();
    editor
        .apply(&[Edit::Replace {
            span: Span { start: 2, end: 6 },
            text: "CHANGED".into(),
        }])
        .unwrap();
    let current = editor.revision();
    let requested = stamp(base);
    let current_stamp = RevisionStamp::new(
        requested.document_id().clone(),
        requested.editor_id().clone(),
        current,
    );
    let cases = vec![
        (ServiceError::Closed, "반영 불가: 문서 서비스 닫힘".to_owned()),
        (ServiceError::SaveInProgress, "반영 불가: 저장 중".into()),
        (ServiceError::RunOpening, "반영 불가: 실행 서비스를 여는 중".into()),
        (ServiceError::Stale { requested:requested.clone(), current:current_stamp }, "낡음: 기준 revision r0 · 지금 revision r1".into()),
        (ServiceError::Proposal(ApplyError::Stale {base,current}), "낡음: 기준 revision r0 · 지금 revision r1".into()),
        (ServiceError::Proposal(ApplyError::Unconfirmed {changes:vec![3,9]}), "미확정값으로 반영 전체 거절 · 구간 3 (검토 단위 제공 안 됨) · 구간 9 (검토 단위 제공 안 됨)".into()),
        (ServiceError::Proposal(ApplyError::Diff(DiffApplyError::BaseMismatch)), "비교 반영 거절: 현재 원문과 제안 기준이 다름".into()),
        (ServiceError::Proposal(ApplyError::Diff(DiffApplyError::UnknownChange(47))), "비교 반영 거절: 없는 구간 47".into()),
        (ServiceError::Proposal(ApplyError::Diff(DiffApplyError::DuplicateChange(51))), "비교 반영 거절: 겹친 선택, 구간 51를 두 번 고름".into()),
        (ServiceError::Proposal(ApplyError::Diff(DiffApplyError::Edit(EditError::IdentityExhausted))), "비교 반영 거절: 편집 엔진 거절 · 행 식별 번호 발급 한도 도달".into()),
        (ServiceError::Edit(EditError::RevisionExhausted), "문서 편집 거절: revision 발급 한도 도달".into()),
    ];
    for (error, expected) in cases {
        assert_eq!(service_error_description(&error, None), expected);
        plain(&expected);
        let outer = ApplyResult::Applied(Err(error.clone()));
        assert_eq!(apply_result_description(&outer, None), expected);
        for result in [
            OperationResult::Edited(Err(error.clone())),
            OperationResult::Rejected(error),
        ] {
            let receipt = Arc::new(OperationReceipt {
                source: requested.clone(),
                current: requested.clone(),
                result,
            });
            assert_eq!(
                apply_result_description(&ApplyResult::Applied(Ok(receipt)), None),
                expected
            );
        }
    }
    let file = crate::FileError {
        path: "FAKE/원래.csv".into(),
        operation: "FAKE read",
        kind: crate::FileErrorKind::Io {
            code: Some(987),
            message: "FAKE cause".into(),
        },
    };
    assert_eq!(
        service_error_description(&ServiceError::File(file.clone()), None),
        crate::connection::file_error_text(&file)
    );
    for changed in [true, false] {
        let receipt = Arc::new(OperationReceipt {
            source: requested.clone(),
            current: requested.clone(),
            result: OperationResult::Edited(Ok(EditOutcome {
                changed,
                revision: current,
            })),
        });
        let text = apply_result_description(&ApplyResult::Applied(Ok(receipt)), None);
        assert_eq!(
            text,
            if changed {
                "반영됨: 이번 반영은 되돌리기 한 번으로 돌아갑니다"
            } else {
                "변경 없음: 새 되돌리기 단계가 생기지 않음"
            }
        );
        for word in ["PASS", "완료", "검사 통과", "유효"] {
            assert!(!text.contains(word));
        }
    }
    let receipt = Arc::new(OperationReceipt {
        source: requested.clone(),
        current: requested.clone(),
        result: OperationResult::Saving,
    });
    assert_eq!(
        apply_result_description(&ApplyResult::Applied(Ok(receipt)), None),
        "반영 결과 확인 불가: 문서 편집 결과가 아닌 응답"
    );
    let equal_revisions_different_identity = ServiceError::Stale {
        requested: requested.clone(),
        current: stamp(base),
    };
    assert_eq!(
        service_error_description(&equal_revisions_different_identity, None),
        "낡음: 기준 revision r0 · 지금 revision r0 · 문서가 다름 · 편집기가 바뀜"
    );
}

#[test]
fn request_rejections_reuse_t118_and_all_availability_values_have_text() {
    for rejection in [
        Rejection::Closed,
        Rejection::DocumentClosed,
        Rejection::ProposalNotFound,
        Rejection::ProjectChanged,
        Rejection::FormatUndecided,
    ] {
        let expected = rejection.to_string();
        assert_eq!(
            apply_result_description(&ApplyResult::Rejected(rejection), None),
            expected
        );
        plain(&expected);
    }
    assert_eq!(
        availability_description(&ProposalAvailability::Current),
        "현재: 지금 문서에 대한 제안"
    );
    assert_eq!(
        availability_description(&ProposalAvailability::Stale),
        "낡음: 제안의 기준 이후 문서가 바뀜"
    );
    assert_eq!(
        availability_description(&ProposalAvailability::DocumentClosed),
        "반영 불가: 문서가 닫힘"
    );
}

#[test]
fn unreachable_edit_engine_errors_use_explicit_human_reasons() {
    let doc = Document::from_text("1,1,Fake,,,FAKE\n");
    let row = doc.rows()[0].id;
    let cases = [
        (
            EditError::InvalidSpan(Span { start: 23, end: 89 }),
            "올바르지 않은 바이트 범위 23..89",
        ),
        (EditError::MissingRow(row), "해당 행이 없음"),
        (
            EditError::UnavailableColumn {
                row,
                column: hbs_doc::Column::Params,
            },
            "해당 행의 Params 컬럼을 읽을 수 없음",
        ),
        (
            EditError::UnsupportedColumn(hbs_doc::Column::Description),
            "지원하지 않는 컬럼 Description",
        ),
        (EditError::UnavailableHeader, "머리를 읽을 수 없음"),
        (
            EditError::UnresolvedParams {
                row,
                reason: Uncertainty::ParamsQuoteSyntax,
            },
            "Params 미확정: Params 인용 문법",
        ),
        (
            EditError::ParamIndex { row, index: 63 },
            "해당 행에 없는 Params 항목 63",
        ),
        (
            EditError::Notation(Uncertainty::SingleQuotedParams),
            "표기 미확정: Params 작은따옴표",
        ),
        (
            EditError::InvalidSeparator(LineEnding::None),
            "사용할 수 없는 줄바꿈: 없음",
        ),
        (
            EditError::UnresolvedRowBoundary {
                row,
                reason: Uncertainty::UnclosedCsvQuote,
            },
            "행 경계 미확정: 닫히지 않은 CSV 인용",
        ),
        (
            EditError::RowUnavailableAtDestination(row),
            "옮길 자리에 해당 행을 만들 수 없음",
        ),
        (EditError::IdentityExhausted, "행 식별 번호 발급 한도 도달"),
        (EditError::RevisionExhausted, "revision 발급 한도 도달"),
    ];
    for (error, expected) in cases {
        assert_eq!(edit_error_description(&error), expected);
        plain(expected);
    }
}
