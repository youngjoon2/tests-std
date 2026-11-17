# T088 r1 보고
- Instruction-Rev: 13
- task: T088-debug-live | round: 1 | status: done
- branch: task/T088-debug-live | commit: 58e0ce29474150b074aebda64cb96e7dac44d396 | gate: PASS

## 변경 요약

`hbs_debug`에 실행 CSV의 계획과 job 하나에 묶이는 순수 live 세션을 추가했다. 받은 상태·이벤트·terminal에 근거한 위치, 정지 순번을 그대로 담는 제어 요청, 중복 진행 방지, 결과 불명/지난 정지의 조회 복구, 슬롯 breakpoint 해소·서버 확인 결과 비교, 개수 상한이 있는 이벤트 기록을 제공한다.

접점 8 문서의 1·8절을 갱신하고 10절에 전체 live 계약을 적었다. 변경은 허용된 9개 파일뿐이며 기존 계획 재생의 계약/속성 시험 파일은 수정하지 않았다. 커밋 후 worktree는 깨끗하다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1. 범위·순수 계층·기존 재생 | gate paths: 9 changed paths authorized. 일반 의존/매니페스트/lock 무변경. 기존 `tests/contract.rs` 20개와 `tests/properties.rs` 2개 통과. |
| 2. live 위치와 근거 | `entry_and_breakpoint_are_live_boundaries_with_exact_snapshot_evidence`, `unknown_and_oversized_slots_keep_original_tokens_without_nearest_slot_fallback`, `running_positions_follow_slot_events_and_never_command_or_pause_events`, `missing_slot_fields_and_unknown_state_are_not_fabricated_positions`, `terminal_is_sticky_and_preserves_unclassified_status_and_raw_data`. 모든 위치는 Live 출처와 원래 관측, 연동 미검증 표시를 동반한다. |
| 3. 조작 | `paused_operations_emit_exact_tokens_without_changing_observed_position`, `step_in_and_stop_are_always_unavailable_with_specific_reasons`, `pause_is_a_request_and_pending_unknown_or_missing_stop_is_visible`, `breakpoint_resolution_and_verification_are_separate_and_unresolved_keys_are_sent`. |
| 4. 한 번만·불명·stale_pause | `unknown_result_and_stale_pause_require_observation_not_retransmission`, `late_control_results_cannot_reblock_newer_observations_or_overwrite_newer_requests`, `all_rejections_keep_raw_details_and_never_reuse_the_same_pause`. 수락 후에도 같은 정지 순번을 재사용하지 않는다. |
| 5. 슬롯 breakpoint | `breakpoint_resolution_and_verification_are_separate_and_unresolved_keys_are_sent`, `missing_breakpoints_are_not_an_empty_list_and_order_does_not_create_a_difference`. 미해소 키도 요청에 포함, 계획 해소와 verified를 분리, 보낸/받은 목록의 빠짐·추가·중복 제공. |
| 6. 이벤트 | `event_batches_join_exactly_and_reject_gaps_duplicates_and_bad_tails_atomically`, `retention_is_bounded_counts_evictions_and_keeps_position_evidence`, `raw_unknown_event_fields_source_line_and_received_times_are_unchanged`. 배치 이음 실패는 로그·커서·위치·버린 수를 바꾸지 않는다. |
| 7. 시간·번호 | `paused_operations_emit_exact_tokens_without_changing_observed_position`, `unknown_and_oversized_slots_keep_original_tokens_without_nearest_slot_fallback`, `raw_unknown_event_fields_source_line_and_received_times_are_unchanged`, `decimal_tokens_are_exact_and_comparison_is_numeric_without_machine_range_limit`, 단위 시험 `event_cursor_carry_crosses_decimal_and_machine_integer_boundaries`. |
| 8. 접점 문서 | `docs/interfaces/hbs_debug.md` 8절의 방식/공개 표면 변경, 10.1~10.7의 입력·출력·실행 복사본·위치 근거·조작 표·중복 방지·breakpoint·이벤트·금지 추론. |
| 9. 시험·gate·경로 | 아래 검증 결과. gate 1회 PASS, 변경 경로 9개 모두 승인됨. `git diff --check` 통과, Rust 소스 LF 확인. |

추가 경계 시험: `wrong_job_and_regressing_snapshots_do_not_mutate_the_session`, `execution_copy_is_owned_independently_of_current_editor_and_gaps_stay_visible`, `constructors_reject_missing_job_or_inconsistent_plan_and_accept_empty_copy`.

검증 수와 시간:

- `hbs_debug` 총 43개 통과: 기존 재생 계약 20개(0.00s), 기존 속성 2개(0.06s), 새 live 계약 20개(0.00s), 새 숫자 단위 1개(0.00s). 시간은 각 시험 바이너리의 출력 정밀도를 그대로 적었다.
- 전체 workspace: 시험 결과 요약 114개 그룹에 1081 passed, 실패·ignore 0. 개수는 gate의 `test result` 출력 합계다.
- gate 경과: **217.0602648초**. PowerShell Stopwatch로 gate 프로세스 시작부터 종료까지 측정. Rust 1.98.1 MSVC, gate의 cargo 병렬 수 -j 2, cargo 동시 실행 없음.

## 설계 결정과 이유

1. `Session<B = Replay>` 하나의 세션 모델에서 `Session::start`와 `Session::start_live` 생성자를 나눴다. live의 백엔드는 `Live`다. 방식에 맞지 않는 revision/행 ID 입력을 컴파일 시점에 막으면서 기존 재생 호출·동작·시험을 유지한다. 두 방식은 mode/state/position/availability/execute와 breakpoint 해소의 같은 계약을 사용하고, 위치의 입력 묶임은 각각 Revision 또는 job ID로 표현한다.
2. 상태를 바꾸는 것은 호출자의 관측이다. 요청 발급이나 수락으로 정지/실행 위치를 바꾸지 않는다. 정지 위치는 snapshot의 next_slot, 실행 위치는 슬롯 시작/끝 이벤트, terminal은 원문 그대로다. 명령 이벤트나 미확정 계획에서 명령 위치를 만들지 않는다.
3. 정지 순번·시간·이벤트 순번은 기계 정수 상한이 없는 검증된 십진 토큰이다. 정지 순번은 비교·복사만 하고 요청에 그대로 되돌린다. 이벤트 이음의 +1만 십진수로 계산한다. 슬롯 토큰이 u64/알려진 실행 키와 맞지 않으면 원문과 함께 계획에 없는 슬롯이다.
4. 진행 요청 발급 때 그 정지 순번을 소비한다. 결과 대기·불명·stale_pause는 명시적인 불가 사유다. 수락 또는 running/더 큰 순번의 조회가 대기를 풀어도 소비한 순번은 다시 열지 않는다. 로컬 RequestId는 늦거나 중복된 결과가 새 요청을 덮지 않게 하며 송신용 인자가 아니다. 동시 결과 대응을 단순하고 명확하게 하기 위해 해결되지 않은 제어 요청은 한 번에 하나다.
5. pause 수락 후 예약은 독립적으로 보존해 다른 breakpoint 조작이 이를 지우지 않게 했다. pending_stop 미제공을 예약 없음으로 채우지 않고 불가 사유로 드러낸다. 호출자는 조회로 제공된 예약 상태를 확인한다.
6. live breakpoint는 TC/Sequence 정렬·중복 제거 집합이다. 미해소도 송신하고 슬롯 경계뿐이라는 이유를 붙인다. 서버 verified는 별도 사실이다. 목록 차이는 missing/unexpected/duplicates로 제공하며 미제공과 빈 목록도 분리한다.
7. 이벤트는 전체 배치를 먼저 검증해 거절의 원자성을 보장한다. 최근 1024개와 앞에서 버린 누계를 유지하며 현재 위치 근거는 Arc로 남겨 로그에서 버려져도 확인할 수 있게 했다. 1024는 장시간 job에서 보존 개수가 무제한 증가하지 않게 하는 코드 상수이며 ST-3 근거를 주석에 적었다. 단일 이벤트 원문은 자르지 않으므로 절대 바이트 상한은 아니다.

## gate 출력

실패 단계 없음. 마지막 요약부 원문:

```text
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
```

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 제안: 접점 8의 live 방식. 상세 공개 표면과 입력 변환 책임은 `docs/interfaces/hbs_debug.md` 8·10절.
- 공용 손작성 fixture: `crates/hbs_debug/fixtures/live.rs`. 실행 계획, 초기 슬롯 breakpoint, 진입/다음 정지, 슬롯 시작/끝 이벤트를 제공한다.
- D6 연결은 `Session<Live>`를 보유하고 같은 job의 관측을 순서대로 공급한다. 실행 복사본 계획 생성, capability 판정, 제어 요청의 한 번 송신, 상태·이벤트 조회, 현재 편집기와의 차이 표시는 D6 책임이다. IO 이벤트의 원문 슬롯 필드는 유효한 숫자 토큰일 때만 typed slot으로 옮긴다.
- `OperationOutcome`는 소유한 요청 갈래가 추가되어 Copy가 아니다. enum exhaustive match 호출부는 새 갈래 처리가 필요하다. 현재 다른 패키지의 호출부는 없다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. live 생성·관측·조작·breakpoint·이벤트 기능과 문서/fixture를 완료했다. 모델 조율(D6), 관찰 방식(D1), 화면, hardware·Batch, 이벤트의 행 잇기(P4)는 지시서대로 범위 밖이다. 실제 입력이나 창 확인은 이 순수 모델 작업의 검증에 필요하지 않다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·Cargo.toml·Cargo.lock 변경 없음. 외부 코드를 가져오지 않았다. 기존 재생 구조 검증을 재사용했고 새 live 모델·시험·fixture는 이 저장소에서 작성했다.

## "연동 미검증"으로 둔 가정

HC-178 및 HC-231~235/P1의 제안 계약 전체는 연동 미검증이다. `LIVE_CONTRACT_NOTICE`와 live 위치에 그 상태를 표시한다. HC-181/P4 source_line은 원문만 보존한다. 경계 정지가 판정에 영향이 없거나 이벤트 순서가 실제 실행기의 명령 순서로 확인됐다고 주장하지 않는다. HC-073의 계획/실제 시간 경계를 지키며 시간 합산·남은 시간 계산·자동 terminal 전이는 없다. 추가 hilbench 가정 등록 요청은 없다.

## 매니저에게 요청

추가 의존성·범위·다른 접점 변경 요청 없음. 접점 8의 T088 제안 및 fixture를 리뷰한 뒤 D6에서 연결하면 된다.

## 사용자 지시

> [dev-a] T088 r1: D:\hbstudio-wt\coord\tasks\T088-debug-live\brief.md를 읽고 수행
