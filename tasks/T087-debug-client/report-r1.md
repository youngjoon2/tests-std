# T087 r1 보고
- Instruction-Rev: 13
- task: T087-debug-client | round: 1 | status: done
- branch: task/T087-debug-client | commit: ec56490b3f8e79153e018abd77ae26115135997b | gate: PASS

## 변경 요약

- P1 제안 계약 HC-231~235의 사용 가능 판정, mock 디버그 시작, 제어 넷, 조회 debug, 이벤트 페이지 읽기를 추가했다.
- capability와 MCP 목록을 함께 확인하고 부재·미지원 schema·slot_start 없음·mock 없음·형태 오류·도구 문제를 구별한다. 원문과 연동 미검증 근거를 보관한다.
- 제어의 수락/거절/결과 불명, 알려진 오류 네 갈래, 모르는 상태·이유·예약·이벤트 kind의 원문을 보존한다. 타이머·재전송·강제 종료·행 연결은 추가하지 않았다.
- 제안 포함 대역 시나리오 아홉 개, 독립 수기 fixture, 새로 작성한 시험 15개(해석 7, 클라이언트 peer 3, 대역 계약 5), 접점 7의 13절과 대역 README를 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | gate dependencies/paths PASS. 두 패키지와 docs/interfaces/hbs_hilbench.md만 변경. 매니페스트·lock·hbs_rpc·hbs_debug·hbs_project 변경 없음 |
| 2 | capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug 및 기존 run_contract 전체. normal은 CapabilityAbsent, 정식 요청에 debug 키 없음, 조회·취소 유지 |
| 3 | capability_failures_are_distinct_and_preserve_raw; every_tool_must_be_unique_and_declares_sent_arguments. 부재·schema·slot_start·mock·형태·도구 부재/중복·debug property 부재·unknown required를 구별 |
| 4 | debug_start_enqueues_once_with_exact_options_and_drives_server_ping; debug_start_control_and_get_share_strict_snapshot_reading; control_rejection_and_uncertainty_keep_their_evidence. false·중복 breakpoint·정수 그대로 한 번 송신, Started/NotStarted/Unknown |
| 5 | proposal_controls_follow_entry_slot_breakpoint_pause_replace_and_finish. entry 1 → slot step 2 → breakpoint 3 → pause_request 4 → 교체한 breakpoint 5 → passed. tc_step_cancel_and_false_entry_option_use_the_same_session은 TC step·진입 정지 false·기존 취소를 추가 확인 |
| 6 | control_rejection_and_uncertainty_keep_their_evidence 및 rejection_timeout_and_event_gap_injections_are_not_success. 알려진 네 code와 모르는 code/message 원문 |
| 7 | silent_control_is_enqueued_once_observable_by_get_and_unknown_on_eof. 대역 제어 수신 수 1, 조회 pause_seq 2; EOF 뒤 Unknown. 새 recovery 세션은 시작·제어 없이 get. abandoned_controls_do_not_retry_and_transport_errors_remain_unknown은 제어 넷의 future 포기 뒤 실제 송신 기록 각 1회 |
| 8 | 정상 대역 계약의 seq 1~30 페이지 이어 읽기와 동일 페이지 재조회. event_pages_preserve_kind_fields_source_and_large_integers와 event_gaps_duplicates_reversals_and_malformed_fields_fail_whole_page는 모르는 kind·source_line 원문·큰 수·간격/누락/중복/잘못된 형태 확인 |
| 9 | terminal_and_unknown_debug_values_never_invent_a_state_or_reason 및 job-debug-limit 계약 시험. 받은 error, paused_ms 600001, 자리표시 사유 원문만 보존 |
| 10 | tests/debug_decode.rs의 수기 carrier/envelope와 fixtures/debug-paused.json. 모든 새 outcome 갈래, 상태의 필수/선택/null/중복/잘못된 타입을 프로세스 없이 검증 |
| 11 | docs/interfaces/hbs_hilbench.md 13절: 표면·판정·요청/결과·조회·이벤트·근거·가정 금지 |
| 12 | 대역 README의 P1 절: 아홉 시나리오, 고정 슬롯 다섯, 조회 구동 상태 전이, 시간·수신 수·복구 fixture 설명 |
| 13 | 아래 gate와 시험 시간. 커밋 경로를 최종 확인했고 작업 트리는 깨끗함 |

## 설계 결정과 이유

- 기존 Feature는 모델 계층에서 전수 매칭한다. 허용 범위 밖을 바꾸지 않도록 별도 DebugFeature를 추가했다. 시작·제어·이벤트는 같은 Session과 McpEvents를 사용한다.
- 공용 세션 준비와 정식 job의 근거 목록은 기존 계약 그대로다. 실제 debug 데이터 또는 그 내부 형태 오류를 읽은 start/get outcome·response에만 P1 근거를 더한다. 기존 검사 계약 시험의 정확한 목록 단정으로 이 경계를 확인한다.
- StartedJob의 기존 공개 구조는 유지하고 debug() accessor를 추가했다. StartOutcome 해석에서도 debug를 먼저 검증한다. JobSnapshot에는 선택 Box<DebugSnapshot>을 추가했다.
- start_mock과 start_debug_mock은 같은 경로/선택 인자 검증을 공유한다. 실제 송신은 wire 모듈에만 있고, 각 호출은 future를 돌려주기 전에 한 번 큐에 넣는다.
- DebugNumber는 기계 정수 상한을 추가하지 않고 정수 토큰을 보관한다. 이벤트 순번 연속성도 십진 문자열에서 확인하므로 큰 수를 반올림하지 않는다.
- HC-235가 부가 값의 상세 타입을 정하지 않았으므로 fields와 source_line은 RawJson으로 보존한다. 알려지지 않은 구조를 추측해 추가 shape 규칙이나 행 대응을 만들지 않았다.
- 대역은 script를 읽지 않고 고정 슬롯 (1,1),(1,2),(2,1),(2,2),(3,1)을 사용한다. get 한 번에 실행 중 슬롯 하나를 진행하고, 이벤트와 정지 경과는 고정 값이다.
- 응답 없는 요청을 제품 타이머로 끝내지 않는다. silent 시험은 대기 중 get으로 수신 수와 적용 상태를 확인하고 EOF에서 Unknown을 받는다. 그 뒤 별도 job-debug-recovery 고정 자료로 저장 ID 조회를 확인한다. 실제 worker 상태 저장/상속의 증명으로 삼지 않는다.

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T087-debug-client\brief.md`. cargo는 한 번에 하나, gate의 `-j 2`를 그대로 사용했다. 별도 cargo test로 검증을 나누지 않았다.

최종 gate: **PASS, 273.332초**. Cargo의 성공 결과 행을 합산하면 **1,060 passed / 0 failed / 0 ignored**, 표시된 시험 시간 합계는 **165.12초**다. 합계는 각 시험 바이너리/문서 시험이 표시한 시간이며 gate의 벽시계 시간과 구별한다.

| 범위 | 시험 수 | Cargo 표시 시간 |
|---|---:|---:|
| hbs_hilbench 전체 | 90 | 18.75초 합계 |
| hbs_hilbench lib (새 peer 시험 3 포함) | 30 | 17.71초 |
| debug_decode (새 해석 시험) | 7 | 0.00초 |
| hbs_hilbench_double 전체 | 49 | 78.69초 합계 |
| debug_contract | 7 (새 계약 시험 5 + 공용 helper 시험 2) | 2.27초 |

새로 작성한 시험은 15개다. 기존 정식 시작·조회·취소 및 검사 계약 시험의 기대값은 변경하지 않았다. 최종 gate에서 이들도 모두 통과했다.

최종 gate 마지막 출력 원문:
```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-d74a7b9512524dea94bad30e7b089e4a.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 20 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

이전 gate 실패와 수정:

1. 10.616초, E0618: 새 시험의 지역 변수 calls가 helper 함수를 가림. 지역 변수 이름 수정.
2. 13.329초, E0507: 새 시험의 pattern guard에서 문자열 이동. 참조 매칭으로 수정.
3. 176.831초, 새 peer 시험 3개 실패: 여러 줄 fixture를 MCP 한 줄 프레임으로 보내지 못함. 시험용 도구 목록을 한 줄 JSON으로 직렬화.
4. 120.753초, 정식 시작 계약 시험 실패: JSON 문자열 전체에서 debug를 찾으면서 임시 경로의 글자도 인자로 오인. JSON 객체의 debug 키 부재로 단정 변경.
5. 118.442초, 기존 검사 계약 시험 실패: 공용 근거 목록에 HC-234를 더해 정식 세션의 계약이 바뀜. 공용 목록을 복원하고 실제 debug 해석 결과에만 P1 근거를 붙임. 새 시험에도 outcome/response 근거와 정식 결과 불변 단정을 더함.

아래는 각 실패 구간과 마지막 실패 요약의 원문이다. 최종 gate에서 해결됐으며, 전체 로그와 시간 파일은 자기 target의 T087-gate-r1*에 남긴다.

실패 1

```text
error[E0618]: expected function, found `std::vec::Vec<&serde_json::Value>`
   --> crates\hbs_hilbench\src\debug_tests.rs:153:17
    |
 55 | fn calls(journal: &[Value]) -> Vec<&Value> {
    | ------------------------------------------ this function of the same name is available here, but it's shadowed by
 the local binding
...
123 |     let calls = calls(&journal);
    |         ----- `calls` has type `std::vec::Vec<&serde_json::Value>`
...
153 |         assert!(calls(&f.finish()).is_empty());
    |                 ^^^^^-------------
    |                 |
    |                 call expression requires function
    |
   ::: crates\hbs_hilbench\src\job_tests.rs:38:1
    |
 38 | fn calls(journal: &[Value]) -> Vec<&Value> {
    | ------------------------------------------ this function of the same name is available here, but it's shadowed by
 the local binding
    |
   ::: crates\hbs_hilbench\src\summary_tests.rs:44:1
    |
 44 | fn calls(journal: &[Value]) -> Vec<&Value> {
    | ------------------------------------------ this function of the same name is available here, but it's shadowed by
 the local binding

For more information about this error, try `rustc --explain E0618`.
error: could not compile `hbs_hilbench` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

실패 2

```text
error[E0507]: cannot move out of `reason` in pattern guard
   --> crates\hbs_hilbench\tests\debug_decode.rs:139:159
    |
139 | ...ture::Start,reason}) if matches!(*reason,UnavailableReason::ArgumentAbsent(k) if k == "debug"))
    |                                     ^^^^^^^                                   - data moved here because `k` has t
ype `std::string::String`, which does not implement the `Copy` trait
    |
    = note: variables bound in patterns cannot be moved from until after the end of the pattern guard
help: consider borrowing here
    |
139 |         matches!(DebugAvailability::assess(&caps(Some(CAP)),&tools).result,Err(DebugUnavailableReason::Tool {feat
ure:DebugFeature::Start,reason}) if matches!(&*reason,UnavailableReason::ArgumentAbsent(k) if k == "debug"))
    |                                                                                                                  
                                             +

For more information about this error, try `rustc --explain E0507`.
error: could not compile `hbs_hilbench` (test "debug_decode") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

실패 3

```text
failures:

---- debug_tests::abandoned_controls_do_not_retry_and_transport_errors_remain_unknown stdout ----

thread 'debug_tests::abandoned_controls_do_not_retry_and_transport_errors_remain_unknown' (74380) panicked at crates\hbs_hilbench\src\..\..\hbs_rpc\tests\support\bounded.rs:231:5:
waiting for test debug_tests::abandoned_controls_do_not_retry_and_transport_errors_remain_unknown (all peer replies/events and cleanup), limit=30s, elapsed=30.0217789s: Err("deadline exceeded")
transport end: Some(StdoutClosed)
decode JSON-RPC: InvalidJson: EOF while parsing a value at line 1 column 0
decode JSON-RPC: InvalidJson: expected value at line 1 column 1 [excerpt: running 1 test]

worker-stdout.tail:

running 1 test

worker-stderr.tail:
waiting at crates\hbs_hilbench\src\inspect_tests.rs:207:36 for core::result::Result<(hbs_rpc::rpc::Connection, hbs_rpc::rpc::Events), hbs_rpc::error::Error>
waiting at crates\hbs_hilbench\src\inspect_tests.rs:233:9 for (core::result::Result<hbs_hilbench::session::SessionReady, hbs_hilbench::session::Unavailable>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)


---- debug_tests::debug_start_enqueues_once_with_exact_options_and_drives_server_ping stdout ----

thread 'debug_tests::debug_start_enqueues_once_with_exact_options_and_drives_server_ping' (70672) panicked at crates\hbs_hilbench\src\..\..\hbs_rpc\tests\support\bounded.rs:231:5:
waiting for test debug_tests::debug_start_enqueues_once_with_exact_options_and_drives_server_ping (all peer replies/events and cleanup), limit=30s, elapsed=30.0147267s: Err("deadline exceeded")
transport end: Some(StdoutClosed)
decode JSON-RPC: InvalidJson: EOF while parsing a value at line 1 column 0
decode JSON-RPC: InvalidJson: expected value at line 1 column 1 [excerpt: running 1 test]

worker-stdout.tail:

running 1 test

worker-stderr.tail:
waiting at crates\hbs_hilbench\src\inspect_tests.rs:207:36 for core::result::Result<(hbs_rpc::rpc::Connection, hbs_rpc::rpc::Events), hbs_rpc::error::Error>
waiting at crates\hbs_hilbench\src\inspect_tests.rs:233:9 for (core::result::Result<hbs_hilbench::session::SessionReady, hbs_hilbench::session::Unavailable>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)
error: test failed, to rerun pass `-p hbs_hilbench --lib`


---- debug_tests::rejected_debug_inputs_never_send_and_event_options_are_not_implicit stdout ----

thread 'debug_tests::rejected_debug_inputs_never_send_and_event_options_are_not_implicit' (21320) panicked at crates\hbs_hilbench\src\..\..\hbs_rpc\tests\support\bounded.rs:231:5:
waiting for test debug_tests::rejected_debug_inputs_never_send_and_event_options_are_not_implicit (all peer replies/events and cleanup), limit=30s, elapsed=30.0167771s: Err("deadline exceeded")
transport end: Some(StdoutClosed)
decode JSON-RPC: InvalidJson: EOF while parsing a value at line 1 column 0
decode JSON-RPC: InvalidJson: expected value at line 1 column 1 [excerpt: running 1 test]

worker-stdout.tail:

running 1 test

worker-stderr.tail:
waiting at crates\hbs_hilbench\src\inspect_tests.rs:207:36 for core::result::Result<(hbs_rpc::rpc::Connection, hbs_rpc::rpc::Events), hbs_rpc::error::Error>
waiting at crates\hbs_hilbench\src\inspect_tests.rs:233:9 for (core::result::Result<hbs_hilbench::session::SessionReady, hbs_hilbench::session::Unavailable>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)



failures:
    debug_tests::abandoned_controls_do_not_retry_and_transport_errors_remain_unknown
    debug_tests::debug_start_enqueues_once_with_exact_options_and_drives_server_ping
    debug_tests::rejected_debug_inputs_never_send_and_event_options_are_not_implicit

test result: FAILED. 27 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.23s

[gate] FAIL [tests]: cargo failed (exit 101)
```

실패 4

```text
failures:

---- capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug stdout ----

thread 'capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug' (70240) panicked at crates\hbs_hilbench_double\tests\support\bounded.rs:90:5:
waiting for capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug: all double replies/events/cleanup; limit=60s, elapsed=226.5608ms, status=exit code: 101

running 1 test
test capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug ... FAILED

failures:

failures:
    capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.18s


waiting at crates\hbs_hilbench_double\tests\debug_contract.rs:25:38 for core::result::Result<hbs_hilbench::model::Reply, hbs_hilbench::error::Error>
waiting at crates\hbs_hilbench_double\tests\debug_contract.rs:389:9 for core::result::Result<(hbs_hilbench::session::Session, hbs_rpc::mcp::McpEvents), hbs_hilbench::session::Unavailable>
waiting at crates\hbs_hilbench_double\tests\debug_contract.rs:389:9 for core::result::Result<hbs_hilbench::session::SessionReady, hbs_hilbench::session::Unavailable>
waiting at crates\hbs_hilbench_double\tests\debug_contract.rs:408:24 for hbs_hilbench::job::JobResponse<hbs_hilbench::job::StartRecord, hbs_hilbench::job::StartOutcome>

thread 'capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug' (74296) panicked at crates\hbs_hilbench_double\tests\debug_contract.rs:412:9:
assertion failed: !ordinary.request.call.arguments.as_str().contains("debug")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    capability_and_missing_tool_disable_only_debug_and_ordinary_start_has_no_debug

test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.52s

error: test failed, to rerun pass `-p hbs_hilbench_double --test debug_contract`
[gate] FAIL [tests]: cargo failed (exit 101)
```

실패 5

```text
failures:

---- invalid_executables_are_rejected_before_any_mcp_process_launch stdout ----

thread 'invalid_executables_are_rejected_before_any_mcp_process_launch' (56020) panicked at crates\hbs_hilbench_double\tests\support\bounded.rs:90:5:
waiting for invalid_executables_are_rejected_before_any_mcp_process_launch: all double replies/events/cleanup; limit=60s, elapsed=46.3851ms, status=exit code: 101

running 1 test
test invalid_executables_are_rejected_before_any_mcp_process_launch ... FAILED

failures:

failures:
    invalid_executables_are_rejected_before_any_mcp_process_launch

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s



thread 'invalid_executables_are_rejected_before_any_mcp_process_launch' (55424) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- every_mcp_scenario_obeys_the_independent_inspection_contract stdout ----

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (62800) panicked at crates\hbs_hilbench_double\tests\support\bounded.rs:90:5:
waiting for every_mcp_scenario_obeys_the_independent_inspection_contract: all double replies/events/cleanup; limit=60s, elapsed=84.8303ms, status=exit code: 101

running 1 test
test every_mcp_scenario_obeys_the_independent_inspection_contract ... FAILED

failures:

failures:
    every_mcp_scenario_obeys_the_independent_inspection_contract

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.05s



thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]
error: test failed, to rerun pass `-p hbs_hilbench_double --test inspect_contract`

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:197:5:
assertion `left == right` failed
  left: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222", "HC-234"]
 right: ["HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090", "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101", "HC-102", "HC-103", "HC-107", "HC-108", "HC-109", "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171", "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221", "HC-222"]

thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (4100) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:669:5:
contract failures: ["normal", "mcp-no-tools", "mcp-no-path", "mcp-extra-required", "mcp-duplicate-properties", "mcp-extra-tool", "mcp-non-text", "mcp-two-content", "mcp-tool-error", "mcp-tool-error-text", "mcp-busy", "mcp-unknown-error", "mcp-schema-2", "mcp-duplicate-envelope", "mcp-duplicate-data", "mcp-duplicate-result", "mcp-duplicate-content", "mcp-null", "mcp-extra-keys", "mcp-no-message", "mcp-location-type", "mcp-truncated", "mcp-no-truncated", "mcp-empty-errors", "mcp-ping", "mcp-silent", "mcp-exit", "mcp-rpc-error", "mcp-init-error", "mcp-unknown-scenario"]



failures:
    every_mcp_scenario_obeys_the_independent_inspection_contract
    invalid_executables_are_rejected_before_any_mcp_process_launch

test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

- 접점 7 제안: docs/interfaces/hbs_hilbench.md 13절.
- 새 공개 표면: DebugAvailability, DebugOptions, DebugControl, DebugSnapshot, DebugControlOutcome, DebugEventsRequest/Outcome, DebugRecord와 Session의 start_debug_mock/debug_control/debug_events.
- 상대 트랙 fixture: crates/hbs_hilbench/fixtures/debug-README.md, debug-tools.json, debug-paused.json. 프로세스 없는 사용 예는 tests/debug_decode.rs.
- 기존 접점 10과 모델 계층은 변경하지 않았다. D2/D6는 이 제안이 리뷰·병합으로 확정된 뒤 별도 작업에서 연결한다.

## 지시서와 다른 점, 남은 것

- 범위 변경 없음. hardware·Batch·모델 조율·UI·TIMING/요약의 디버그 표시는 범위 밖이다.
- 결과 불명 뒤 복구 조회는 위의 별도 고정 자료로 검증했다. 실제 hilbench가 연결 종료 뒤 worker 상태를 어떻게 보존하는지는 검증하지 않았다.
- 데스크톱 입력·창 읽기·실제 AI/장비/hilbench 실행을 하지 않았다. 이번 요청에 UI 점검은 포함되지 않는다.
- 초기 실패 gate의 기록과 감독 시험 진단은 자기 target 아래에 남아 있다. 제품에 들어가지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트·lock 변경 없음. 외부에서 가져온 코드 없음. 기존 저장소의 시험 감독·사건 구동 패턴과 공유 helper를 사용했다. 대역 실행 파일은 클라이언트 코드/타입/fixture에 의존하지 않는다.

## "연동 미검증"으로 둔 가정

HC-231~235는 P1 제안이며 기존 HC-165·169·196·197·215~222 등도 확인됨으로 올리지 않았다. 새 제안 행은 기존 ContractStatus::AssumedUnverified로 노출한다. 한도 초과 사유 표기, 실제 정지의 판정 영향, t_ms와 TIMING 시계 관계, source_line 식별 규약, worker 지속은 여전히 미검증/미정이다. 새 가정 행 추가 요청은 없다.

## 매니저에게 요청

추가 권한·경로·의존성 요청 없음. 접점 7의 P1 표면을 리뷰 후 확정해 주면 후속 D2/D6에서 사용할 수 있다.

## 사용자 지시

> [dev-a] T087 r1: D:\hbstudio-wt\coord\tasks\T087-debug-client\brief.md를 읽고 수행

