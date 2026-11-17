# T061 r2 보고
- Instruction-Rev: 10
- task: T061-model-services | round: 2 | status: blocked
- branch: task/T061-model-services | commit: 2f714ea9a9f9ee75910f6c4d8eae6f71050cbc00 | gate: PASS

## 변경 요약

문서·편집·저장·재읽기·파생 계산·공유 선택과 gpui 실행 상태 연결을 구현했다. 최종 gate의 시험 합계는 644개 통과, 실패 0개이며 hbs_project는 83개 통과다. 18개 변경 파일은 전부 허용 범위 안이다. r1의 빈 중간 커밋 위에 새 커밋을 만들었고 작업 트리는 깨끗하다.

**전체 작업 완료는 아니다.** 수용 기준 16의 한 경우, 즉 전송 계층이 stdout EOF만 기록하고 사건을 보내지 않을 때 자동 포그라운드 통지가 남았다. 현재 공개 접점에는 종료 이유 변경을 기다리는 신호가 없다. hbs_rpc·hbs_hilbench 수정은 이번 허용 범위 밖이라 건드리지 않았다. 이 차단의 재현·근거·요청은 아래에 적었다. gate PASS를 이 미완료 항목의 통과로 세지 않는다.

## 수용 기준별 근거

시험 이름은 crates/hbs_project/src 아래다. 모든 새 gpui 시험은 창 없는 TestAppContext로 수행했다.

| 기준 | 근거 |
|---|---|
| 1 | service/tests.rs의 open_preserves_bytes_deduplicates_identity_and_reports_read_failures. MIXED_TC의 바이트 동일성과 비 UTF-8·없는 파일 오류. 읽기·Editor 생성·초기 미저장 계산은 백그라운드다. |
| 2 | 같은 시험의 hard link·경로 대소문자·동시 열기. concurrent_open_and_own_file_replacement_keep_one_document_in_both_orders는 열기와 자기 저장의 파일 ID 교체가 겹치는 양쪽 순서에서도 엔터티 하나임을 확인한다. |
| 3 | queued_edits_failures_history_and_notifications_keep_request_order와 raw_form_and_proposal_share_one_history_and_reload_invalidates_the_proposal. 원문·폼·실제 Workspace에서 수집한 Proposal 적용이 한 이력을 쓴다. 성공·실패·후속 요청의 순서와 개별 DocumentEvent의 revision을 확인한다. |
| 4~5 | queued_edits_failures_history_and_notifications_keep_request_order. undo로 바이트가 같으면 dirty=false지만 원래 결과는 낡음. 시험 실행기의 시각을 1시간 전진해도 파일 바이트가 변하지 않는다. |
| 6 | save_snapshot_allows_edits_and_rejects_overlapping_save_or_reload 및 explicit_disk_detection_conflict_failure_and_reload_preserve_state. Saved·Conflict·Failed, 저장 중 편집, 저장 입력 stamp와 완료 시 현재 stamp, 중복 저장·재읽기 거절, 남은 미저장을 확인한다. |
| 7 | explicit_disk_detection_conflict_failure_and_reload_preserve_state. 감지 호출 전에는 바깥 변경 알림이 없고, 감지·충돌은 편집본을 교체하지 않는다. 명시적 Reload만 Editor를 바꾸고 이력을 끊는다. 비 UTF-8 재읽기 실패는 기존 편집본을 유지한다. |
| 8 | derived::tests::calculation_matches_public_analysis_and_notifies_prepared_revision와 service/tests/derived_integration.rs의 published_edits_and_catalog_updates_recalculate_the_unmodified_public_analysis. 공개 calculate_analysis의 원래 결과와 같다. |
| 9 | derived::tests::paused_calculation_discards_old_revision_and_coalesces_all_intermediate_edits. oneshot으로 계산을 멈추고 편집 세 번을 넣은 뒤 해제한다. 초기 계산을 포함하여 시작 3회·적용 2회이며, 중간 입력별 계산을 줄 세우지 않는다. 마지막 적용 결과와 갱신 중 표시도 확인한다. |
| 10 | derived::tests::catalog_changes_win_without_document_revision_change_and_none_stays_distinct 및 위 서비스 통합 시험. 문서 revision이 그대로여도 명령 지식 세대 변경으로 계산하고, 같은 Arc의 재공급은 no-op, None 복귀는 다시 계산한다. |
| 11 | revision::tests::freshness_requires_document_editor_and_revision_and_keeps_result 및 문서 undo/reload 시험. 문서·Editor·revision 각각의 불일치, 동일 바이트 복귀, 결과 보존을 확인한다. |
| 12 | run::tests::source_bytes_revision_and_freshness_survive_edit_save_and_reopen. RunSource도 공통 stamp.freshness를 호출하며 복원 기록은 stamp=None으로 낡음이다. |
| 13 | selection::tests::selected_row_follows_insert_move_delete_and_cannot_rebind_after_reload와 서비스 통합 시험 document_publication_refreshes_selected_row_after_edit_delete_undo_and_reload. 삽입·이동·삭제·undo·새 Editor에서의 행 ID 재사용을 다룬다. |
| 14 | selection::tests::lookup_preserves_four_outcomes_and_never_selects_ambiguous_candidates. 정확·모호/모든 후보·슬롯까지·없음. lookup_uncertainty_is_retained_and_does_not_move_selection은 접점 1의 typed 오류도 보존한다. |
| 15 | selection::tests::notifications_expose_the_document_and_revision_already_selected. stale_lookup_result_is_kept_without_replacing_selection 및 newer_selection_and_newer_lookup_win_over_pending_navigation은 늦은 결과의 선택 덮어쓰기를 막는다. |
| 16 | **일부 구현, 차단 하나 남음.** run::tests::gpui_service_drains_idle_events_notifies_disconnect_and_releases_all_owners와 gpui_service_runs_operations_in_order_and_drop_cancels_pending_local_work는 유휴 사건·실제 종료 사건/스트림 끝의 자동 게시, job 상태 불변, 작업 순서, 해제 후 모델·driver·대기 작업 소유권 해제를 확인한다. Project::open_run의 수명은 project_run_open_is_owned_once_and_waiter_cancellation_does_not_abandon_it로 확인한다. 사건 없이 종료 getter만 바뀌는 경우는 아래 차단 설명을 참조한다. |
| 17 | 위 FIFO·동일 계산·바이트 보존 시험과 기존 windows::tests::small_generated_bytes_and_names_are_deterministic_without_panics, hbs_doc 속성 시험을 gate에서 함께 통과했다. 새 서비스는 기존 해석·편집 엔진을 그대로 호출하고 외부 바이트를 직접 인덱싱하거나 unwrap하지 않는다. |
| 18 | docs/interfaces/hbs_project.md의 머리말, 7절, 9절, 새 10절. 표면·순서·알림·수명·사용자가 가정하면 안 되는 것과 남은 통지 한계까지 기록했다. |
| 19 | 일반 의존은 승인된 gpui/hbs_plan/hbs_catalog/hbs_agent만 추가했다. lock은 hbs_project 항목의 네 줄뿐이다. 최종 gate의 dependencies·paths PASS. |
| 20 | 아래 debug/release 측정. |

## 설계 결정과 이유

### 엔터티와 소비 순서

Project가 열린 문서 목록, 하나의 SelectionModel, 공급된 Catalog, 선택적으로 열린 RunService를 소유한다. OpenDocument는 문서·이력·디스크 기준의 불변 DocumentSnapshot을 게시하고, 별도 DerivedModel이 계획·Studio 검사 결과를 게시한다. 그리기 코드는 없다.

뷰는 Project::open 결과의 문서 엔터티를 구독하고 준비된 snapshot을 읽는다. 명령은 submit(DocumentCommand)으로 보내며, Operation future는 해당 상태가 포그라운드에 게시된 뒤 완료된다. 각 완료는 source/current stamp를 가진 DocumentEvent로도 전달한다. observe는 gpui에 의해 합쳐질 수 있으므로 모든 완료를 받는 쪽은 DocumentEvent를 쓴다. 파생 결과·선택·실행 상태는 각각의 엔터티를 관찰한다. 알림 순서 대신 stamp와 catalog_generation을 비교한다.

### 단일 Editor와 요청 순서

문서별 백그라운드 작업 하나가 Editor 하나를 소유한다. 원문·폼·Proposal::apply·undo·redo는 보내진 순서로 실행한다. 실패는 해당 receipt에 남고 다음 요청은 계속 처리한다. 처리 중 도착한 요청도 같은 큐에 들어간다. Edit의 선택적 base는 표시된 좌표의 최신성 검사에 쓰며, base=None은 앞 요청들이 적용된 상태의 좌표를 뜻한다. Proposal은 필수 base stamp와 자체 revision 검사를 모두 거친다.

전체 해석, same_content, Editor 생성, IO, 계획과 위치 조회는 백그라운드다. 포그라운드는 완성된 값과 엔터티를 교체한다. 대형 이전 스냅샷·파생 결과의 교체 후 해제도 백그라운드로 보냈다. hbs_doc에는 변경이 없다.

### 저장·감지·재읽기와 열기의 순서

Save는 앞선 편집들이 적용된 문서 스냅샷을 캡처한 뒤 별도 백그라운드 IO를 시작한다. Editor는 계속 다음 편집을 처리한다. 저장이 끝나면 저장 기준만 캡처한 문서로 바꾸고 현재 문서와 바이트를 비교한다. 그동안의 편집은 미저장으로 남는다. 저장 중 두 번째 Save와 Reload는 SaveInProgress로 거절한다. 완료와 요청이 함께 준비되면 완료부터 적용한다.

프로젝트 공통 비동기 permit이 자기 open/save/reload의 IO 시작부터 포그라운드 게시까지를 직렬화한다. 이로써 ReplaceFile로 바뀐 파일 ID가 게시되기 전후에 열기가 끼어 같은 파일의 엔터티를 둘 만드는 경쟁을 막는다. 편집은 이 permit을 쓰지 않는다. 경로 글자 비교를 파일 정체성의 대체 수단으로 사용하지 않았다. 외부 프로그램의 교체 경쟁까지 막는다는 주장은 하지 않는다(T038 계약 6절 그대로).

DetectChange는 명시 호출 때만 관찰하고, 감지·저장 실패는 원인과 디스크 상태를 별도로 보존한다. Reload는 큐에서 순서대로 읽고, 성공한 경우만 새 Editor·새 EditorId와 저장 기준을 게시한다. 실패하면 이력·바이트·stamp는 유지한다.

### 최신 승리와 현재/낡음

DerivedModel은 진행 중인 계산 하나와 교체 가능한 최신 입력 하나만 가진다. 입력은 document/editor/revision stamp와 Catalog의 공급 세대다. 끝난 계산이 현재 입력과 다르면 적용하지 않고 최신 입력으로 한 번 더 계산한다. 마지막 적용 결과는 보존하며 갱신 중 여부와 그 stamp를 따로 읽는다. None 지식과 제공된 Catalog를 합치지 않는다.

DocumentId·EditorId는 복제 가능한 수명 토큰이다. RevisionStamp는 두 토큰과 hbs_doc::Revision이 모두 같을 때만 Current다. RevisionBound는 외부 결과와 이 stamp를 보관한다. 바이트 동일성은 미저장 판정에만 쓰고 결과의 신선도를 복구하지 않는다.

### 실행 상태 수명

RunService가 EventDriver, 모델 소유 작업, 변경 신호를 읽는 스냅샷 준비 작업, 포그라운드 게시 작업을 소유한다. 이벤트는 프레임·응답·타이머와 독립적으로 소비한다. RunChanges는 상태 전체를 줄 세우지 않고 변화 신호를 합친다. 모델 해제는 로컬 작업 소유권을 회수하며 원격 취소나 재전송을 하지 않는다.

Project::open_run은 호출자가 준 상태 폴더만 사용한다. 열기 작업은 Project가 소유하여 반환 Task만 놓아도 중간에 버려지지 않는다. 중복 진행 중 열기는 RunOpening, 완료 뒤 재호출은 같은 RunService다. 실행 패널의 시작·취소·재연결·조회 반복은 추가하지 않았다.

### 성능 측정

명령은 자기 worktree에서 env.ps1 실행 후 각각 `cargo run --locked -p hbs_project --example model_services_perf -j 4`, 같은 명령에 `--release`를 더한 것이다. 동시에 cargo를 돌리지 않았다.

가짜 CSV 10,000행, 408,981바이트, 6,000슬롯과 가짜 명령 지식으로 측정했다. 워밍업 1회 후 7회, 따뜻한 파일 캐시이며 값 해제 시간은 제외했다. open_file에는 IO·디스크 관찰·해석이 포함된다. 별도 parse는 메모리 입력의 독립 측정이다. analysis는 공개 calculate_analysis의 계획·관계·증거·Studio 검사 21,000개를 포함한다. 포그라운드 큐·알림·그리기 전체의 시간은 아니다. 시험에 시간 단정을 넣지 않았다.

| 빌드 | 측정 | 최소 ms | 중앙값 ms | 최대 ms |
|---|---|---:|---:|---:|
| debug | open_file | 42.806 | 47.309 | 51.934 |
| debug | parse | 40.998 | 47.195 | 50.846 |
| debug | analysis | 171.280 | 201.196 | 227.350 |
| debug | open_file + analysis | 214.086 | 248.088 | 279.285 |
| release | open_file | 9.493 | 10.077 | 11.441 |
| release | parse | 8.051 | 8.227 | 10.518 |
| release | analysis | 58.904 | 64.559 | 68.043 |
| release | open_file + analysis | 68.676 | 74.763 | 79.485 |

이번 가짜 입력의 release 측정은 100ms 목표 안에 들었다. 다른 문서·콜드 캐시·실제 화면까지 이 수치로 보장하지 않는다. 측정 파일과 폴더는 성공 후 지웠다.

## gate 출력

최종 실행은 PowerShell 도구에서 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T061-model-services\brief-v2.md`로 수행했다. 아래는 단계·시험 결과 줄과 마지막 요약부를 원문 그대로 발췌한 것이다. 전체 시험 요약의 passed 합계는 644, hbs_project 요약은 83이다.

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T061-model-services\brief-v2.md; change-base=dd96b087e3326d3832296889a40244bcdff51460
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\dev-b
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.95s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.82s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.88s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.31s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.40s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.12s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.33s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.57s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.04s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.64s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.63s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.17s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 83 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.44s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.75s
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.14s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] START dependencies
[gate] Architecture: 12 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 18 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

개발 중 첫 직접 시험에서는 문서 해제 시험이 gpui의 release 효과 처리 전에 단정하여 1개 실패했다. 엔터티 해제를 App update 안에서 수행하도록 시험을 고친 뒤 해당 시험과 최종 전체 gate를 통과했다. 그 실패 시험의 진단용 폴더 하나는 target 아래에 남아 있다. 성공한 시험은 자기 폴더를 지우며 이전 실패 폴더를 채택하거나 지우지 않는다. 최초 compile에서 남아 있던 옛 RunSource.document 시험 참조도 stamp로 갱신했다.

세션 실행 맥락은 High 무결성(S-1-16-12288), SeBackupPrivilege Disabled, SeRestorePrivilege Disabled다. 권한·토큰·툴체인을 바꾸지 않았다. 다른 권한 맥락의 재검증은 이번 세션에서 하지 않았으며 지시서대로 리뷰어의 확인 항목이다.

## 접점

T038·T051 파일 함수와 공개 타입·시그니처는 그대로다. 새 공개 모듈은 service, revision, derived, selection, run_service이며 RunObserver에 changes()/RunChanges를 더했다. 호출 순서·오류·수명·소비자 가정은 docs/interfaces/hbs_project.md 10절에 있다. 소비자 fixture는 기존 fixtures::MIXED_TC/PLAIN_TC 및 새 service/tests.rs·service/tests/derived_integration.rs의 창 없는 조립 예다. 가짜 실행 상대는 run/tests.rs 안에 있다.

T053의 변경 전후:

| 전 | 후 | 이유 |
|---|---|---|
| start_availability(disk, &Editor) | start_availability(disk, &Document) | 뷰가 백그라운드 소유 Editor를 빌리지 않고 게시된 불변 문서를 전달한다. |
| start(disk, &Editor, input, now) | start(disk, &Document, RevisionStamp, input, now) | 동일 게시 상태의 문서·stamp를 실행 소스로 연결한다. |
| RunSource::freshness(&Editor), 실행 전용 Freshness | freshness(&RevisionStamp), 공통 revision::Freshness | 판정 규칙을 하나로 통합한다. revision/revision_label은 표시·기록용으로 유지한다. |
| 메모리의 스냅샷 Arc 정체성 | RunSource.stamp: Option<RevisionStamp> | 문서·Editor·revision 세 값으로 비교한다. 디스크 복원은 None이어서 낡음이며 바이트나 숫자로 재구성하지 않는다. |

소스 저장 형식은 바꾸지 않았고 새 수명 토큰을 디스크에 직렬화하지 않는다. 다른 패키지에서 이 변경된 표면을 쓰는 호출부는 없었으며 워크스페이스 gate가 컴파일을 확인했다.

## 지시서와 다른 점, 남은 것

v2 머리말에 따른 r2 보고서와 brief-v2 gate를 사용했다. 문서 끝에 남은 r1 보고 경로·brief.md·마지막 줄 표기는 v2 머리말의 회차 변경을 따랐다.

남은 차단은 **수용 기준 16의 사건 없는 EOF 자동 알림**이다.

1. hbs_rpc/src/rpc.rs의 Core::end(141행 부근)는 종료 이유를 저장하고 미결 요청의 reply만 깨운다.
2. stdout EOF(509행 부근)는 이 end를 호출하지만 별도 사건을 보내지 않는다.
3. Event::Ended(576행 부근)는 자식과 reader들의 종료를 기다린 뒤 나온다. 자식·stderr가 계속 살아 있으면 아직 오지 않는다.
4. hbs_hilbench/src/session.rs의 end_reason(415행 부근)은 동기 getter만 제공한다. 이 값의 변경을 기다리는 future/통지 표면은 없다.
5. 따라서 응답을 기다리는 요청도 다른 사건도 없는 상태에서는 RunObserver를 직접 읽으면 끊김이 보이지만 RunService의 스냅샷 준비 작업을 깨울 수 없다.

가짜 상대의 종료 getter만 바꾸고 사건 큐를 열어 둔 임시 진단을 실행하여 다음을 관측했다. 실제 hilbench·자식 프로세스·sleep은 쓰지 않았다.

```text
monitor-only diagnostic: observer=Disconnected(Transport(StdoutClosed)); gpui=Connected
```

이 결함 상태를 정상 계약으로 고정하지 않도록 임시 진단 시험은 관측 후 제거했다. 최종 gate에는 포함하지 않았다. 일반 사건·스트림 종료의 통지 시험은 남아 있고 통과했다. 이 한계를 접점 문서 머리말·7절·10.6절에 드러냈다. 외부 접점을 고치거나 유휴 폴링·타이머로 우회하지 않았다.

프로그램 창을 띄우거나 화면·창 상태를 읽지 않았고 데스크톱 입력을 합성하지 않았다. 실제 AI 에이전트 실행, hilbench 탐색·실행, 네트워크·장비 확인은 하지 않았다. UI 그리기는 요청 범위 밖이라 눈으로 확인할 새 화면은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 gpui 일반 의존과 test-support dev 의존, hbs_plan/hbs_catalog/hbs_agent 내부 일반 의존을 추가했다. hbs_agent는 루트 workspace.dependencies에 항목이 없어 기존 같은 저장소의 상대 path로 선언했다. Cargo.lock은 hbs_project 항목에 gpui·hbs_agent·hbs_catalog·hbs_plan 네 이름이 더해진 것뿐이다. gpui_platform·새 외부 패키지·tokio 의존은 추가하지 않았다.

코드는 직접 작성했다. gpui의 고정 커밋 e8bc16acee5ae1937600d571d441c4b5d7b0d288의 Apache-2.0 공개 API와 창 없는 시험 실행기 소스를 확인했고 다른 Zed 모듈 코드를 옮기지 않았다. 비동기 permit은 이미 의존하던 futures 0.3.34의 공개 async mutex API를 사용했다. 외부 코드 복사 없음. gate의 라이선스·출처 검사가 통과했다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 기존 연동 미검증·MCP mock·HW 결과 구분을 유지한다. 계획과 검사는 공급받은 Catalog와 hbs_plan 결과를 그대로 쓴다. 가짜 상대의 실행 상태 시험 통과를 실제 hilbench 연동 완료로 세지 않는다.

## 매니저에게 요청

수용 기준 16을 끝내려면 hbs_rpc의 종료 이유 변경 통지와 hbs_hilbench의 전달 접점이 필요하다. 사건 스트림·자식 종료·미결 요청 유무와 독립적으로 종료 관측자를 깨우는 공개 표면을 담당 트랙의 선행 작업으로 제공하거나, 그 경로를 수정할 수 있도록 다음 지시서의 범위·접점 변경을 승인해 주십시오. 그 후 RunService가 이 신호를 기존 변경 통지에 연결하면 된다. 현재 수정 가능 경로 밖이라 직접 바꾸지 않았다.

## 사용자 지시

> [dev-b] T061 r2: D:\hbstudio-wt\coord\tasks\T061-model-services\brief-v2.md를 읽고 수행
