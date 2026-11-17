# T053 r2 보고
- Instruction-Rev: 10
- task: T053-run-state | round: 2 | status: done
- branch: task/T053-run-state | commit: 09b50b6c3478a1a53cfc266d3235b85c6ee63e9c | gate: PASS

## 변경 요약

gpui 없는 `hbs_project::run` 실행 서비스를 구현했다. 작업 폴더별 시작 차단·불투명 JobId·저장 바이트/revision·취소/요약 시도를 보관하고, 사용자 재연결과 주입 시각의 1초 조회를 제공한다. 사건 소비는 별도 지속 future이며 연결 종료를 job 상태와 분리한다. terminal 뒤 요약 사실·이유·어긋남을 내고 종합 판정은 만들지 않는다. T051의 AclGuard 이중 panic 결함도 수정했다.

r2는 brief-v2.md 상단의 재검증 지시에 따라 코드를 바꾸지 않고 기존 커밋을 다시 검증했다. v2가 수정 가능 경로에 Cargo.lock을 추가하여 r1의 경로 차단을 해소했다. 추가 커밋은 없고 기존 커밋 09b50b6c3478a1a53cfc266d3235b85c6ee63e9c를 그대로 보고한다.

## 수용 기준별 근거

실행 시험은 `crates/hbs_project/src/run/tests.rs`, 저장·해석·사건·소유권 시험은 같은 디렉터리의 각 모듈에 있다. 모든 새 실행 시험은 메모리 상대와 자기 target 폴더만 쓰며 프로세스·네트워크·장비·sleep을 쓰지 않는다. 기대값 옆에 HC/결정/수용 기준을 주석으로 적었다.

| 기준 | 시험 또는 관찰 |
|---|---|
| 1 | `unsaved_external_and_script_mismatch_send_no_start`, `omitted_or_uncreatable_storage_prevents_any_connection_or_start`, `start_once_keeps_opaque_job_and_only_explicit_optional_inputs`. MockRun만 공개하며 Client는 Session::start_mock만 호출 |
| 2 | `start_once_keeps_opaque_job_and_only_explicit_optional_inputs`, `busy_is_original_evidence_without_retention_or_automatic_retry`, `unknown_start_survives_reopen_and_time_without_reconnection`; 송신 수·원문·재시도 없음 |
| 3 | `retained_job_reopens_stopped_and_blocks_only_its_workspace`; 같은 상태 폴더에서도 다른 workspace는 독립 |
| 4 | 위 복원 시험 둘, codec `interrupted_intent_reopens_unknown_with_exact_source_and_opaque_revision` |
| 5 | `damaged_and_unknown_version_state_block_without_rewrite`, store `corrupt_and_non_utf8_state_are_preserved_with_original_bytes`, `unreadable_and_write_failure_preserve_the_previous_record`, `duplicate_keys_at_every_depth_and_excessive_structure_are_rejected` |
| 6 | `explicit_forget_resolves_unknown_or_job_without_sending_cancel`; 취소 송신 0, 다른 기록 보존 |
| 7~8 | `injected_one_second_schedule_continues_unknown_status_and_stops_when_idle`; 주입한 0/999/1000ms, 모르는 status 원문, 멈춤·terminal의 조회 없음 |
| 9 | `stopped_observation_reconnects_same_workspace_and_job_once_without_start`; 관찰 멈춤은 취소 0 |
| 10 | `unknown_cancel_is_once_and_terminal_query_releases_start_block`, `pending_cancel_allows_queries_and_late_reply_updates_only_its_original_run`; 취소 한 번, 무응답 중 조회, 늦은 답의 원래 기록 적용 |
| 11 | 재연결 시험과 `not_found_retains_exact_reason_and_never_infers_terminal`; 동일 workspace/JobId 조회 1, 시작 0 |
| 12 | `connection_end_preserves_job_status_identifier_and_disk_record`, events `queue_full_fault_and_bare_stream_end_keep_original_reason`, `nonterminal_fault_is_not_disconnection_and_ended_survives_history_eviction`, `idle_end_is_visible_before_event_stream_or_process_finishes` |
| 13 | events `idle_driver_drains_without_response_or_ui_consumer_and_bounds_history`, `pending_start_is_observable_allows_edit_and_drop_preserves_unknown_intent`; 실제 시각이나 부하에 기대지 않는 수동 poll/메모리 스트림 |
| 14 | `terminal_summary_is_once_and_keeps_facts_limitations_and_disagreement`, `missing_summary_verdict_stays_missing_even_when_job_passed_and_exit_zero`, `summary_failure_survives_new_start_and_restart_without_resending_summary` |
| 15 | `source_bytes_revision_and_freshness_survive_edit_save_and_reopen`, pending start 시험; BOM/CRLF 바이트, revision, 편집·저장 뒤 불변, 새 Editor와 구별 |
| 16 | `docs/interfaces/hbs_project.md` 도입·7절 대조표·9절. 공개 서비스와 이벤트 수명·보관·한계·가정 금지 명시 |
| 17 | 승인된 의존과 hbs_project lock 항목만 변경. brief-v2 기준 inputs/toolchain/format/clippy/tests/dependencies/paths 전부 통과 |
| 결정 9 | `windows::tests::followup::acl_restore_failure_preserves_original_panic_and_fails_normal_drop`; unwind 중 복원 실패는 원래 panic 보존, 정상 Drop 실패는 시험 실패 |

## 설계 결정과 이유

- 모델의 실행 기록과 연결 상태를 나눴다. Unknown은 시작 여부를 모르는 값이며 취소 응답의 Unknown과 합치지 않는다. 보관한 nonterminal 기록이 있을 때만 새 실행을 막는다(I7, 결정 4).
- 파일 저장은 기존 T038/T051 저장 표면을 재사용한다. 쓰기뿐 아니라 삭제 전에도 기대한 디스크 상태를 비교하며, 실패 후 저장소를 닫힌 상태로 둔다. 실패한 백업에서 자동 복구하지 않는다.
- terminal 요약 미수집 기록과 새 실행을 목록으로 함께 보관한다. 새 실행으로 이전 실패 기록을 덮지 않는다.
- EventDriver가 응답·UI와 독립적으로 계속 사건을 소비한다. 표시 이력은 Arc 사건 16개와 제거 수이며 원문 payload 복사는 UI 스냅샷 잠금 안에서 하지 않는다. 공식 Session::end_reason을 weak monitor로 함께 읽어, stdout EOF 뒤 프로세스/사건 스트림이 아직 안 끝난 경우도 구분한다. 관찰자가 세션 소유권을 연장하지 않는다.
- RunObserver로 요청 대기 중 상태를 읽는다. start future는 Editor를 빌리지 않아 그 동안 편집할 수 있다. 취소는 소유 future로 분리하여 답을 기다리는 동안 조회할 수 있다. 다른 가변 모델 조작의 대기를 그만둘 때는 future를 버린 뒤 명시적 조작을 한다. 이미 보낸 요청을 취소하거나 재전송하지 않는다.
- Revision은 숫자 접근/직렬화 표면이 없다. 실행 중에는 실제 Revision과 문서 Arc 정체성을 비교한다. 디스크에는 Debug 표시를 불투명하게 보관하며 파싱하지 않는다. 복원한 기록은 새 Editor와 같은 revision으로 판정하지 않는다.

## gate 출력

실행: powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T053-run-state\brief-v2.md

Rust 1.98.1 MSVC 확인 후 cargo를 직렬로 실행했다. 종료 코드 0. 전체 567개 시험(문서 시험 포함), hbs_project 60개가 통과했으며 실패/ignored는 0이다. inputs/toolchain/format/clippy/tests/dependencies/paths 모두 PASS. 아래는 시험 수와 각 gate 단계의 출력 원문이다.

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T053-run-state\brief-v2.md; change-base=f5645e4c112eaed20d948c6a9ed6fb603d5ff5b5
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\dev-b
[gate] START format
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked -j 4 --target-dir D:\hbstudio-wt\dev-b\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[gate] START tests
> cargo test --workspace --all-features --locked -j 4 --target-dir D:\hbstudio-wt\dev-b\target
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.66s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.95s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.92s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.42s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.89s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.76s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.45s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.95s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.82s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.78s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.40s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.17s
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.05s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 10 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-37d8f0a7f933411b95534d75471ff3c9.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 12 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

기존 파일 함수·타입의 시그니처는 유지한다. 새 공개 표면은 `run::RunModel`, `RunObserver/RunSnapshot`, `RunRecord/RunSource`, 분리 상태 enum, `EventDriver/ConnectionSnapshot`, `PendingCancel/CancelReply`, `RunError/StoreError`, `QUERY_INTERVAL`, `INTEGRATION_NOTICE`다. 호출 순서와 전체 표는 접점 문서 9.1~9.2에 있다. 상대 트랙이 참고할 가짜 요청·응답과 동시 구동 fixture는 `src/run/tests.rs`의 `FakeBackend`, `Harness`, pending 시험이고, 상태 판 1의 손 fixture는 `src/run/codec.rs`의 `checkpoint`/`started_checkpoint`다.

| 상태·전이 | 보관·새 실행 |
|---|---|
| 사용 불가 | 이유·원문, 송신 없음 |
| Requesting → Unknown | intent가 앱 재시작 후에도 차단 |
| Requesting → Started/Watching | JobId 원문 보관, terminal 조회 전 차단 |
| Requesting → NotStarted/로컬 거절 | 실행 없음을 확인한 intent 해소, 자동 재시작 없음 |
| Watching → Stopped/연결 끊김/NotFound | job 원문·기록 유지; 취소나 terminal로 바꾸지 않음 |
| terminal 조회 → Requested | terminal 근거와 요약 시도를 순서대로 보관, 새 실행 차단 해소 |
| 요약 실패·중단 | 기존 terminal 기록 유지, 새 실행과 병존, 재요청 없음 |
| 요약 성공 | 해당 영구 기록만 해소, 메모리 결과 유지 |
| 사용자 forget | 선택 기록만 해소, 원격 요청 없음 |

상태 파일은 호출자가 준 workspace 밖 폴더의 `run-<정규 workspace 해시>.json`이며 `.lock` handle로 같은 쌍의 중복 소유를 막는다. 폴더의 실제 위치를 찾거나 정하지 않는다. 판 1은 `format/workspace/next/runs`; 실행 하나에 원래 입력·저장 source text/revision·remote_id·start/last_query/observed/cancel/summary 증거·cancel_sent/summary_sent를 둔다. 16MiB/깊이64/구조토큰65536 한도를 적용하고 중복키·미지판·깨진 참조를 거절한다. 원문을 읽을 수 없으면 없는 그대로 표시한다. 원 파일은 덮지 않는다.

쓰기 순서와 실제와 어긋날 수 있는 순간:

1. 저장 바이트·revision·확정 입력으로 intent를 쓰고 flush/검증한다. 실패하면 송신하지 않는다.
2. start_mock를 한 번 호출한다. 접점 7은 이때 바로 enqueue하므로 실제 wire arguments를 송신 전에 얻을 표면이 없다.
3. 응답 future가 끝나면 실제 arguments·있는 원문·확인된 JobId를 추가한다.
4. **1 직후/2 직전 종료:** 전송하지 않았어도 복원 후 Unknown으로 차단된다. **2 직후/3 이전 종료:** 실행됐을 수 있지만 실제 인자/응답/ID가 없는 intent만 남을 수 있다. 재전송이나 추측으로 채우지 않는다.
5. terminal 응답을 먼저 보관하고 요약 시도 표시를 보관한 뒤 요약을 보낸다. 취소도 시도 표시가 먼저다. 표시 후 송신 전 종료는 실제로 보내지 않은 시도일 수 있으나 다시 보내지 않는다.
6. 성공 요약 또는 사용자의 명시적 해소로만 실행 기록을 지운다. busy/로컬 거절은 실행 기록이 아니라 사전 intent의 해소다. 모든 기록이 해소되면 JSON을 삭제하며 lock 이름은 남는다. 확인/교체/삭제 사이 경쟁·전원 차단의 한계는 기존 파일 접점 6절과 같다.

사건 구동: 호출자는 EventDriver를 prepare/응답/유휴/관찰 멈춤/close 동안 계속 백그라운드에서 poll해야 한다. 프레임 또는 1초 타이머에 묶지 않는다. 재연결은 이전 세션을 cooperative close하고 사건 종료를 기다린 다음 사용자 동작당 한 번만 연결·준비·같은 ID 조회를 한다. 시각은 호출자 주입이며 조회 조건이 참일 때만 호출한다. timer/thread/sleep은 만들지 않았다.

gpui 후속 작업은 이 지속 driver의 Task 수명, 서비스 조작의 직렬화·중단, 단조 시각, RunObserver 스냅샷을 포그라운드 Entity에 적용하는 변경 알림, 사용자가 지정하는 실행 파일·상태 폴더를 이어 받아야 한다. 화면·실제 입력·시각 확인은 이번 범위 밖이고 수행하지 않았다.

## 지시서와 다른 점, 남은 것

- r2 코드 변경은 없다. brief-v2.md로 재검증하여 r1의 Cargo.lock 경로 차단이 해소됐고 gate 전체 PASS를 확인했다. 지시서 하단의 r1 경로 안내보다 v2 상단의 명시적인 report-r2.md 지시를 적용했다.
- 상태 폴더 실제 위치, gpui 연결, RESULT 대응, hardware/Batch, 실제 hilbench 연동은 지시서의 범위 밖 그대로다.
- 상태 폴더는 재시작 때 같은 것을 전달해야 한다. 다른 지정 폴더까지 탐색하여 과거 기록을 찾는 기능은 없다.
- 손상 상태 파일을 자동으로 덮거나 삭제하지 않는다. 사용자가 외부에서 명시적으로 복구한 다음 모델을 다시 연다.
- 새 시험은 T040 감독을 사용하지 않는다. 전체 gate의 기존 다른 패키지 시험은 기존 감독을 사용하며 T056이 그 지원 코드를 다루는 별도 작업이다. 이번에는 그 코드를 바꾸지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 hbs_hilbench/hbs_rpc, futures =0.3.34(std, async-await; 시험 executor), serde_json =1.0.154(preserve_order, raw_value)만 추가했다. 루트 workspace에 hbs_hilbench 별칭이 없어 패키지 안의 상대 path 의존을 썼다. 새 외부 패키지는 없고 Cargo.lock은 hbs_project 항목의 네 의존 이름만 추가됐다. 대역 의존도 gpui 의존도 추가하지 않았다.

외부 소스 코드는 가져오지 않았다. Windows 경로 포함 여부의 ordinal 대소문자 비교는 Microsoft CompareStringOrdinal 문서의 서명을 참고한 직접 FFI이며 이미 허용된 Windows 링크 환경을 사용한다: https://learn.microsoft.com/windows/win32/api/stringapiset/nf-stringapiset-comparestringordinal . 기존 파일 교체 구현과 내부 공개 접점을 재사용했다. gate의 licenses/sources 검사는 통과했다.

## "연동 미검증"으로 둔 가정

HC-168·215~224와 기존 접점 7의 근거를 그대로 유지한다. `INTEGRATION_NOTICE`는 "연동 미검증"이고 `RunRecord::contracts()`로 근거를 제공한다. hilbench state-dir 위치, 시작 응답 유실 뒤 job 찾기, 실제 조회 비용·권장 주기, 실행 복사본 경로를 만들지 않았다(Q-11/32/58/37). 1초 주기와 보관 판은 Studio 정책이며 새 hilbench 가정 제안은 없다.

## 매니저에게 요청

없음. r1에서 요청한 Cargo.lock 수정 가능 경로 보완은 brief-v2.md에 반영되어 해소됐다.

## 사용자 지시

> [dev-b] T053 r2: D:\hbstudio-wt\coord\tasks\T053-run-state\brief-v2.md를 읽고 수행
