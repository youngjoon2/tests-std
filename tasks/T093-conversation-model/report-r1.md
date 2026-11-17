# T093 r1 보고
- Instruction-Rev: 13
- task: T093-conversation-model | round: 1 | status: done
- branch: task/T093-conversation-model | commit: 086e93cb85a11eab6874727833f56330f05ba050 | gate: PASS

## 변경 요약

- Workspace당 대화 서비스 하나를 추가했다. 확인·지식 가용성·열기·턴·권한·취소·한 칸 대기열·명시적 닫기를 관찰 가능한 상태로 연결했다.
- 같은 Workspace의 LoadedKnowledge를 백그라운드에서 지식 Snapshot으로 옮긴다. 원래 Catalog와 대역 시나리오·근거를 유지하고, 열린 뒤 지식이 바뀌어도 파일은 다시 쓰지 않는다.
- 첨부를 게시된 문서/Editor/revision과 묶었다. 제안은 그 엔터티에만 연결하고 기존 DocumentCommand::ApplyProposal로 선택 반영한다.
- 원래 사건·오류·턴 결과·정리 결과를 보존한다. 완료 응답과 늦은 제어 결과, 닫기로 중단한 턴을 구분한다. 접점 문서 17절과 소비자 fixture를 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | gate paths: 허용된 12개 파일. 기존 시험의 의미·기대값 변경 없음. 매니페스트와 lock은 승인된 경로 의존 한 줄씩만 추가 |
| 2 | `process_free_injection_gates_confirmation_knowledge_and_queue`, `unavailable_locations_failed_knowledge_and_oversized_snapshot_never_launch`: Absent/Querying/Failed 및 확인 없음에서 실행/폴더 생성 없음. `scripted_conversation_snapshot_unsaved_proposals_permissions_queue_and_cleanup`: peer가 받은 MCP 스냅샷 경로, 해당 파일의 decode/재인코딩과 원래 지식 비교, 대역 시나리오, 지식 재조회 후 표시 변경·파일 바이트 불변 |
| 3 | 위 시험과 `scripted_scope_format_idle_permission_cancelled_proposal_and_fresh_directory`: 다음 열기에도 재확인, 새 경로, 기존 이름/내용 보존. 위치 부재·오류와 크기 초과는 원인 및 빈 루트 정리 결과를 보임 |
| 4 | `scripted_conversation_snapshot_unsaved_proposals_permissions_queue_and_cleanup`: peer의 assert_file로 미저장 바이트 확인. `scripted_scope_format_idle_permission_cancelled_proposal_and_fresh_directory`: 형식/생성 CSV 거절, 잘못된 범위에서 resync·prompt 없음, 점유된 첨부의 문서별 준비 실패와 prompt/collection 부재 |
| 5 | process-free 시험의 대기 글 추가/수정/삭제/둘째 거절. scripted 시험의 cancel 한 번, 권한 cancelled 한 번, 원래 응답 뒤 다음 prompt와 다음 턴의 cancelled=false |
| 6 | scripted 시험의 메시지/도구/미지 알림 순서 및 숫자 원문, 항상 선택지 거절, 정확한 턴·권한 token에 일회 결정과 쓰기 receipt, 유휴 권한 오류 응답, NoResponse와 cleanup 및 다음 send 거절. `event_retention_counts_losses_without_changing_raw_events`, `completed_turn_retention_and_cancellation_require_observed_response`, `late_control_receipt_stays_with_its_completed_turn`의 한도·버린 수·응답 없는 취소 구분·늦은 결과 귀속 |
| 7 | scripted 시험의 제안 기준 원문/revision, Unconfirmed 원자 거절, 선택 구간 반영과 undo 한 번, Stale, 닫은 뒤 같은 파일을 다시 열어도 DocumentClosed, 취소한 턴 제안의 명시적 반영. 제안 밖 파일은 extras에 남음. Diff를 포함한 원래 반영 결과는 기존 명령 경로를 그대로 사용 |
| 8 | 정상 close의 process/workspace/snapshot 단계 성공과 실제 경로 부재. `scripted_authentication_failure_preserves_cleanup_and_raw_error`의 -32000 원문·인증 필요 구분·OpenError.cleanup. 진행 중 결정 직후 close도 쓰기 결과를 closed_turn에 보관 |
| 9 | `conversation/backend.rs`의 소유 작업과 독립 Events 작업, 백그라운드 sampler. Snapshot 생성·파일/프로세스·resync/collect·Proposal 복제는 worker. foreground는 준비된 값 게시와 기존 문서 명령 전송 |
| 10 | `fixtures/conversation.rs::Manual`, 공개 ConversationBackend/Updates와 Workspace의 with_backend 자리. process-free 시험에서 실행 없이 상태·대기열을 검증 |
| 11 | `docs/interfaces/hbs_project.md`에 17절만 추가. 앞 절은 불변 |
| 12 | 아래 최종 gate PASS. 전체 통과 1,147개, 실패 0개. hbs_project 단위 시험 217개(5.34s), 대화 공개 계약 7개(2.20s). 새 시험은 단위 3개 + 공개 계약 본문 5개 + 공유 peer 진입 2개. gate 282.56s |

## 설계 결정과 이유

- Workspace가 엔터티를 소유하고 서비스는 Workspace/KnowledgeSupply를 약한 참조로 보관한다. 순환 소유 없이 한 서비스와 계속 구동하는 사건 스트림을 유지한다.
- Conversation은 worker가 소유한다. Turn의 가변 빌림 중에도 제어 채널을 선택해 처리하고 Events는 독립 task로 계속 구동한다. 제한된 기록 저장소와 합치는 신호, 한 슬롯 게시 채널로 느린 화면이 사건 처리를 막지 않게 했다.
- 열기 때 공급자의 입력을 재확인한다. 재조회 중의 옛 loaded 값도 거절한다. 에이전트 실행 줄·격리 값은 조립자가 주며 모델은 이름에 따라 조립하지 않는다.
- 첨부는 캡처 당시 게시된 Document Arc와 전체 RevisionStamp를 분리할 수 없게 했다. AttachmentId와 열린 문서 엔터티 대응은 서비스가 만든다. 권한은 서비스 수명 동안 증가하는 TurnId와 ACP token을 함께 검사한다.
- 기본 부모는 제공된 Local AppData의 hbstudio/conversations다. 배타 생성하는 작업공간과 그 밖의 스냅샷 파일은 같은 시각/단조 번호 이름을 쓴다. 충돌 시 재시도하거나 기존 이름을 쓰지 않는다.
- 사건 128개, 완료 턴·제안 8개, 턴당 첨부 8개, 턴별 결정 receipt 128개로 제한한다. 거절·버린 개수로 한도를 드러낸다. 값은 Studio 메모리 정책이며 외부 제품 제한을 추정한 것이 아니다.
- 제안 반영 길을 추가하지 않았다. 기존 DocumentCommand의 stamp 검사와 Proposal::apply의 Stale/Unconfirmed/Diff 검사를 그대로 통과한다.

## gate 출력

최종 실행의 종료 코드는 0이다. 마지막 출력 원문:

```text
[gate] START paths
[gate] Paths: 12 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 접점 2에 `conversation` 모듈과 `Workspace::conversation/conversation_with_backend`를 더하는 제안이다. 기존 공개 표면은 바꾸지 않았다.
- 소비자용 fixture: `crates/hbs_project/fixtures/conversation.rs`. 공개 표면 계약: `crates/hbs_project/tests/conversation.rs`.
- 지식 공급의 Workspace 대응/입력 재확인은 crate 내부 메서드다. hbs_agent/hbs_knowledge_mcp/hbs_hilbench의 접점과 구현은 변경하지 않았다.

## 지시서와 다른 점, 남은 것

- 범위 변경 없음. 슬롯 단위 검토 묶음, A4 실행 줄, 실제 UI/조립, 비정상 종료 잔여물 검색·정리는 수행하지 않았다.
- 기존 Opening.completion은 초기화·세션 열기를 소유한다. Opening 중 close 요청은 completion 뒤 소비하며 무응답이면 대기한다. 임의 timeout이나 정리 완료를 만들어 내지 않는다(새 접점 17.2에 명시).
- 스냅샷 시험은 가짜 peer가 받은 세션의 스냅샷 경로와 그 파일의 바이트를 확인한다. 실제 지식 서버 또는 벤더 에이전트가 스냅샷을 읽었다고 주장하지 않는다.
- 실제 창·외관·키 입력, 확인 UI 동선과 창 닫기 조립은 사용자 확인 필요다. 이 작업에서는 창을 띄우거나 화면을 읽지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 승인된 `hbs_project → hbs_knowledge_mcp` 경로 의존 한 줄과 해당 lock 항목 한 줄. 새 외부 패키지 없음.
- 기존 저장소의 `hbs_agent/tests/acp_support/peer.rs` 및 T040/T056 감독을 path include로 재사용했다. 외부 소스 복사 없음. gpui의 허용된 공개 API와 test-support를 사용했다.

## "연동 미검증"으로 둔 가정

- 실제 에이전트의 격리 옵션, MCP 상속 차단, 지식 통로 실행·읽기 및 프롬프트 준수는 기존 ADR 0012/접점 9·11대로 연동 미검증이다.
- 새 hilbench wire 가정은 없다. 가정 목록에 추가할 항목 없음.

## 매니저에게 요청

없음. 제안한 접점과 fixture를 UI 후속 작업의 입력으로 검토하면 된다.

## 사용자 지시

> [dev-a] T093 r1: D:\hbstudio-wt\coord\tasks\T093-conversation-model\brief.md를 읽고 수행
