# T026 r1 보고
- Instruction-Rev: 9
- task: T026-rpc-followup | round: 1 | status: done
- branch: task/T026-rpc-followup | commit: 59cf621e23849b7ff22acfac8a5540a783d58c66 | gate: PASS

## 변경 요약

접점 10이 키를 읽는 JSON 객체에서 중복을 발견하면 한 값을 고르지 않고 거절한다. JSON-RPC는 DuplicateKey 사건으로 알리고 연결과 미완료 요청을 유지한다. MCP는 해당 조작 전체를 InvalidResult로 끝내며 키·객체 경로·전체 응답을 보존한다. 해석하지 않는 값 내부는 원문으로 넘긴다.

run 실패 반환을 RunError로 바꿔 원래 Error와 관측한 stdout/stderr/종료 값을 함께 준다. 각 스트림은 기존 8 MiB 한도 안이고, 미관측 None과 관측한 빈 스트림을 구별한다. hbs_hilbench 조회 오류는 그 관측값을 기존 Diagnostics의 512바이트 발췌와 종료 값으로 옮긴다. 기존 조회 해석의 중복 키 판독을 공통 object_fields로 옮겨 visitor 중복 구현을 없앴다.

T020 F1의 Job 조회 상태를 관측 근거와 CPU 사용·종료 미완료 조건까지 문서화했다. F2의 stdin 자동 닫기 및 2024-11-05 확장 값 보존 시험을 더했고 두 변이가 모두 실패하는 것을 확인했다.

## 수용 기준별 근거

| 기준 | 시험 / 근거 |
|---|---|
| 1, 3, 4 | protocol::tests::duplicate_survey_rpc_rows_and_decoded_keys_are_rejected. J1~J12·C6, 알려진 키 양쪽 순서, 모르는 키, error 내부, escape를 푼 같은 키. 오류 종류·키·원문을 단정한다. |
| 2 | transport::duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work. J1·J2와 역순 중복 뒤 사건 장벽에서 두 future가 모두 Pending이고 정상 응답으로 각각 완료된다. mcp::duplicate_server_methods_are_faults_without_replies는 J10·J11을 사건 두 개로 받고 송신 journal에 답이 없는 것을 확인한다. |
| 5 | mcp::duplicate_survey_initialize_rows_fail_the_session 및 duplicate_survey_list_and_call_rows_fail_whole_operations. I1~I6·L1~L7·C1~C5, capabilities.tools·outputSchema·미지 키를 추가로 검사한다. InvalidResult의 operation·객체 경로·키·원문을 모두 단정하고 후속 페이지/재전송 없음, 초기화 후 NotReady를 확인한다. |
| 6 | opaque_rpc_values_keep_duplicate_keys_and_spelling 및 opaque_interiors_and_old_revision_extensions_are_preserved. params, error data, _meta, schema 안의 schema, structuredContent, content 원소의 값, 확장 필드의 중복·escape·숫자 토큰을 보존한다. |
| 7 | 아래 31행 표와 접점 문서의 같은 표. 조사 사례별 입력과 기대 경로/키를 시험에 직접 적었다. |
| 8, 11 | 기존 성공 결과와 기존 시험의 의미상 기대값은 그대로다. run 오류 접근은 error.kind/path로, Query::finish의 합성 입력은 RunError로 타입만 맞췄다. capture 내부 단위 시험도 이전 ErrorKind·excerpt 기대값을 유지하고 새 관측 바이트 단정을 더했다. |
| 9, 10 | transport::failed_runs_preserve_bounded_streams_and_actual_exit. stdout/stderr 각각 8 MiB 초과 시 정확한 접두사와 반대 스트림, 종료 23을 확인한다. 상대 경로 거절과 가짜 비실행 exe의 Spawn 실패는 세 관측값 모두 None이다. process::tests::read_and_wait_failures_keep_only_observed_values는 첫 읽기 실패/부분 읽기 실패/대기 실패/종료 관측 후 정리 실패를 결정적으로 주입한다. 실제 OS 읽기·대기 실패의 한계는 아래 참조. |
| 12 | queries::execution_failures_attach_supplied_observations_without_inventing_values. 손으로 만든 CaptureLimit 오류와 600바이트 출력, stderr 원문, 미관측/비숫자 종료/4294967295를 검증한다. 부분 미관측과 관측한 빈 스트림도 서로 다르다. |
| 13 | 기존 T022 duplicates 7개, properties 2개, queries의 기존 13개 시험을 변경된 의미 없이 유지했다. |
| 14 | 접점 문서의 Job Changing 설명. 리뷰어 400회 중 337회와 아래 직접 관측 80회 중 69회, 종료 신호 뒤·다음 조회에서 빈 Job, 쉬지 않는 재조회와 계속되면 완료되지 않음. 제품 windows.rs는 최종 diff에 없다. |
| 15 | initialization_failure_and_abandonment_close_stdin_before_explicit_close와 opaque_interiors_and_old_revision_extensions_are_preserved. 아래 변이 결과. |
| 16, 17 | 두 접점 문서를 현재 타입과 처리 범위에 맞췄다. serde 1.0.229 직접 연결 한 줄만 lock에 추가. 최종 gate 전체 통과. |

### F1 직접 관측

자기 Cargo 단위 시험 실행 파일을 정지 상태로 생성해 자기 Job에 넣었다. 자연 종료는 최초 스레드를 재개하고 없는 시험 필터로 정상 종료시켰다. 강제 종료는 자기 정지 대역의 핸들로만 요청했다. 조회는 sleep·시간 제한 없이 수행했다. 임시 관측 코드는 실행 후 원래 바이트로 복원했고 커밋하지 않는다. Windows 종료 동작은 바꾸지 않았다.

```text
T026 job observation: forced=false, trials=40, affected=38, changing_queries=38, max_queries=1, before_signal=0, ended_empty=38
T026 job observation: forced=true, trials=40, affected=31, changing_queries=31, max_queries=1, before_signal=0, ended_empty=31
```

69회 모두 종료 신호 뒤였고, Changing은 한 번의 조회, 다음은 빈 Job이었다. 시간은 측정하지 않았다. 리뷰어의 400회 관측(자연 166/200, 강제 171/200, 다음 조회에서 종료)과 같은 형태다. OS 보장으로 일반화하지 않는다. 이 상태가 지속되면 yield_now 뒤 재조회가 CPU를 쓰고 정리도 끝나지 않는다.

### F2 변이 검증

정상 코드의 대상 시험 둘은 각각 PASS. 다음 변이는 하나씩 적용하고 같은 시험을 실행했으며, 매번 소스 바이트를 복원했다. 변이 중 cargo는 하나만 실행했다. 뒤의 최종 gate는 복원한 코드로 수행했다.

| 변이 | 실패 관측 |
|---|---|
| InitializationGuard에서 connection.close_stdin() 삭제 | cargo exit 101. initialization_failure_and_abandonment_close_stdin_before_explicit_close가 `stdin writer still open: failure`로 실패. 테스트의 명시적 close/Drop 전에 실제 Writer에 새 쓰기가 거절되는지 검사하므로 끝 정리가 결함을 숨기지 않는다. 정상 코드에서는 peer의 실제 stdin EOF 알림과 자발적 종료까지 명시적 close 전에 관측한다. |
| 2024-11-05의 structured: false를 true로 변경 | cargo exit 101. opaque_interiors_and_old_revision_extensions_are_preserved가 `InvalidResult { operation: ListTools, kind: WrongType, field: "result.tools[0].outputSchema", ... }`로 실패. 정상 코드는 배열 outputSchema와 숫자 structuredContent를 원문으로 반환한다. |

## 설계 결정과 이유

1. 중복 검사 공통 단위는 검증된 RawValue의 바로 한 객체다. 키는 디코딩하고 값은 빌린 RawValue로 둔다. hbs_rpc와 hbs_hilbench가 같은 판독을 쓰며 각자의 오류·경로·발췌 정책만 유지한다. 재귀 전체 검사로 불투명한 값의 계약을 바꾸지 않는다.
2. MCP에서 객체 타입 확인과 키 읽기를 분리했다. _meta/properties/structuredContent에는 기존 타입 확인만 한다. content의 객체 원소에는 중복 키 검사만 더하며 필수 필드/필드 타입/비객체 원소의 기존 수락 정책은 바꾸지 않는다. outputSchema는 알려진 개정에서만 읽는다.
3. RunError는 원래 Error와 ObservedOutput을 별도로 가진다. 일반 연결의 Error를 키우거나 프로토콜 오류에 실행 관측값을 붙이지 않는다. 관측 전 오류에는 From<Error>로 빈 관측 집합(None 세 개)을 만들 수 있다.
4. 캡처는 성공/실패와 받은 바이트를 독립적으로 보관한다. 한도 초과도 기존대로 끝까지 비우며 양쪽 reader와 wait를 회수한다. 정리 실패 전 관측한 root 종료 값을 잃지 않는다. 복수 오류의 대표 오류 선택 순서(stdout, stderr, wait/정리)는 기존과 같다.
5. 기존 성공 경로·종료 정책·재전송 없음은 유지한다. 새 타임아웃, 환경 변수 읽기, fallback 경로, 런타임 설정은 없다. 시험 전용 가짜 환경 변수는 기존 대역 방식 안에서만 쓴다.

## gate 출력

첫 gate는 새 수작업 J7 시험 문자열의 마지막 따옴표 누락으로 FAIL했다. J10·J11의 같은 실수도 수정했다. 제품의 정상 경로 기대값 변경은 없다. 실행 중 검토에서 새 transport 시험이 RPC 응답을 Events에서도 기다리던 잘못과 새 MCP 시험의 사건 수집 경쟁도 수정했다. 실패한 gate는 RPC 단위 시험에서 끝났으므로 그 transport 대기는 실행되지 않았다.

```text
failures:

---- protocol::tests::duplicate_survey_rpc_rows_and_decoded_keys_are_rejected stdout ----

thread 'protocol::tests::duplicate_survey_rpc_rows_and_decoded_keys_are_rejected' (34348) panicked at crates\hbs_rpc\src\protocol.rs:300:13:
assertion `left == right` failed: J7
  left: InvalidJson
 right: DuplicateKey
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    protocol::tests::duplicate_survey_rpc_rows_and_decoded_keys_are_rejected

test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.28s

error: test failed, to rerun pass `-p hbs_rpc --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

최종 gate 명령은 지시서의 명령 그대로다. 아래는 마지막 검증 출력 원문이다.

```text
Running unittests src\lib.rs (target\debug\deps\hbs_rpc-5ddfd4828ed64dea.exe)

running 12 tests
test mcp::tests::stdin_peer ... ok
test framing::tests::bounded_frames_and_endings ... ok
test platform::implementation::tests::empty_job_finishes_without_any_completion_notification ... ok
test process::tests::capture_limit_is_explicit_and_drains_the_source ... ok
test process::tests::read_and_wait_failures_keep_only_observed_values ... ok
test protocol::tests::opaque_rpc_values_keep_duplicate_keys_and_spelling ... ok
test protocol::tests::duplicate_survey_rpc_rows_and_decoded_keys_are_rejected ... ok
test protocol::tests::pretty_payload_is_one_line_without_number_or_string_changes ... ok
test platform::implementation::tests::partial_membership_and_real_query_errors_stay_distinct ... ok
test protocol::tests::external_shapes_and_deep_values_never_panic ... ok
test platform::implementation::tests::changing_membership_is_neither_an_error_nor_completion ... ok
test mcp::tests::initialization_failure_and_abandonment_close_stdin_before_explicit_close ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s

     Running tests\contract.rs (target\debug\deps\contract-a9f9c4816111819b.exe)

running 1 test
test raw_message_is_the_lossless_extension_surface ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\mcp.rs (target\debug\deps\mcp-e0bcbe661c06721b.exe)

running 14 tests
test peer::entry ... ok
test duplicate_server_methods_are_faults_without_replies ... ok
test server_requests_and_unrecognized_messages_are_visible_and_connection_continues ... ok
test dropping_pending_sends_no_cancel_and_dropping_initialization_cannot_restart ... ok
test tools_capability_empty_list_and_bad_arguments_are_explicit ... ok
test accepted_revisions_order_raw_fields_and_tools ... ok
test opaque_interiors_and_old_revision_extensions_are_preserved ... ok
test pagination_has_cursor_page_tool_and_byte_bounds ... ok
test silence_is_pending_until_close_and_abnormal_exit_ends_all_requests ... ok
test rpc_errors_and_no_response_never_become_tool_results ... ok
test duplicate_survey_initialize_rows_fail_the_session ... ok
test malformed_tool_envelopes_are_distinct_and_preserve_source ... ok
test duplicate_survey_list_and_call_rows_fail_whole_operations ... ok
test failed_initialization_is_terminal_with_original_response ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.36s

     Running tests\transport.rs (target\debug\deps\transport-be3ccb8b68035493.exe)

running 23 tests
test inherited_environment_preserves_and_overrides ... ok
test rejects_launch_before_spawn_and_keeps_original_paths ... ok
test all_pending_finish_on_stdout_eof_before_process_exit ... ok
test duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work ... ok
test both_policies_isolate_a_windowless_console_with_inheritance_control ... ok
test malformed_input_is_visible_and_connection_continues ... ok
test support::peer::entry ... ok
test argv_unicode_environment_and_hidden_console ... ok
test owned_capture_reaps_stdout_holding_descendant_on_root_exit ... ok
test rpc_stderr_is_separate_and_complete ... ok
test stdout_close_finishes_pending_without_killing_cooperative_child ... ok
test oversized_line_and_unread_events_are_bounded_and_fatal ... ok
test cancelling_capture_future_obeys_the_launch_policy ... ok
test owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended ... ok
test write_failure_ends_pending_without_retry ... ok
test captures_bytes_stderr_numeric_exit_and_true_empty_output ... ok
test failed_runs_preserve_bounded_streams_and_actual_exit ... ok
test reordered_responses_unique_ids_and_last_reply_survive_exit ... ok
test requests_are_sent_once_and_dropping_wait_does_not_send_cancel ... ok
test cooperative_close_drop_and_caller_unwind_never_force_termination ... ok
test duplex_ids_precision_extensions_and_explicit_notification ... ok
test pending_capacity_and_id_history_are_bounded ... ok
test owned_tree_explicit_drop_and_owner_process_exit_reap_descendants ... ok

test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.83s

   Doc-tests hbs_agent

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_catalog

running 1 test
test crates\hbs_catalog\src\lib.rs - (line 7) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

   Doc-tests hbs_debug

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_doc

running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s


running 1 test
test crates\hbs_doc\src\model.rs - model::RowId (line 173) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s

all doctests ran in 1.52s; merged doctests compilation took 0.90s
   Doc-tests hbs_hilbench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_plan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_rpc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-6b362831d5d04b39adbcc95bd6eda9bb.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 20 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

| 접점 | 전 | 후 |
|---|---|---|
| 10 run | Result<Output, Error>. 실패 때 두 스트림과 종료 값 없음 | Result<Output, RunError>. error: Box<Error>, observed: ObservedOutput { stdout: Option<Vec<u8>>, stderr: Option<Vec<u8>>, exit: Option<Exit> }. 성공 Output은 동일 |
| 10 JSON-RPC | 같은 키가 map에서 덮여 분류/짝짓기에 사용됨 | ErrorKind::DuplicateKey. Error detail에 객체/키, excerpt에 앞 512바이트. Message를 만들지 않고 연결·대기 요청 유지 |
| 10 MCP | 객체 map이 중복을 덮고 마지막 값을 검사 | InvalidKind::DuplicateKey { key }; InvalidResult.field에 객체 경로, response에 원문. InvalidKind는 Copy 제거, Clone 유지 |
| 10 공통 JSON 판독 | 공개 표면 없음; hilbench 내부 별도 visitor | object_fields(&RawValue) -> Result<BTreeMap<String, &RawValue>, ObjectError>. ExpectedObject / DuplicateKey { key }. 값 내부에는 관여하지 않음 |
| 7 Query::finish | Result<Output, hbs_rpc::Error> 입력; 실행 오류의 Diagnostics 전부 None | Result<Output, hbs_rpc::RunError> 입력; 제공된 관측값만 Diagnostics에 전달. ErrorKind::Execution(Box<hbs_rpc::Error>)과 조회 Reply/Shape/원문 의미는 동일 |

상대 트랙이 쓸 컴파일되는 예/fixture: 기존 tests/contract.rs, tests/transport.rs의 실패 실행/중복 ID 시험, tests/mcp.rs의 중복과 불투명 값 시험, hbs_hilbench/tests/queries.rs의 손으로 만든 RunError. 문서: docs/interfaces/hbs_rpc.md, docs/interfaces/hbs_hilbench.md.

### 조사 31개 경우

| Case | Duplicate key | Object / outcome |
|---|---|---|
| J1 | id (문자열 둘) | 메시지 / Fault |
| J2 | id (문자열·null) | 메시지 / Fault |
| J3 | jsonrpc (1.0→2.0) | 메시지 / Fault |
| J4 | jsonrpc (2.0→1.0) | 메시지 / Fault |
| J5 | result | 메시지 / Fault |
| J6 | error (문자열→객체) | 메시지 / Fault |
| J7 | error (객체→문자열) | 메시지 / Fault |
| J8 | code (문자열→정수) | error / Fault |
| J9 | code (정수→문자열) | error / Fault |
| J10 | method (other→ping) | 메시지 / Fault, 답 없음 |
| J11 | method (ping→other) | 메시지 / Fault, 답 없음 |
| J12 | params | 메시지 / Fault |
| I1 | protocolVersion (미지원→지원) | result / 초기화 실패 |
| I2 | protocolVersion (지원→미지원) | result / 초기화 실패 |
| I3 | capabilities | result / 초기화 실패 |
| I4 | tools | result.capabilities / 초기화 실패 |
| I5 | name | result.serverInfo / 초기화 실패 |
| I6 | instructions | result / 초기화 실패 |
| L1 | tools | result / 목록 전체 실패 |
| L2 | nextCursor | result / 목록 전체 실패, 다음 요청 없음 |
| L3 | name (문자열 둘) | result.tools[0] / 목록 전체 실패 |
| L4 | name (문자열·숫자) | result.tools[0] / 목록 전체 실패 |
| L5 | inputSchema | result.tools[0] / 목록 전체 실패 |
| L6 | properties | result.tools[0].inputSchema / 목록 전체 실패 |
| L7 | required | result.tools[0].inputSchema / 목록 전체 실패 |
| C1 | content | result / 호출 실패 |
| C2 | isError (true→false) | result / 호출 실패 |
| C3 | isError (문자열→true) | result / 호출 실패 |
| C4 | text | result.content[0] / 호출 실패 |
| C5 | structuredContent | result / 호출 실패 |
| C6 | result | 메시지 / Fault |

위 31개는 모두 직접 키를 읽는 객체에 생긴 중복이므로 거절이다. 원문 전달을 검증하는 별도 사례는 params 내부, _meta 내부, properties의 한 값 내부, structuredContent 내부, content 객체의 값 내부, 확장 값 내부다. 2024-11-05의 outputSchema도 확장 값으로 원문 전달한다.

## 지시서와 다른 점, 남은 것

실제 OS의 pipe Read 오류나 Child::wait 실패는 재현하지 않았다. 대역이 파이프를 닫거나 종료하는 것은 정상 EOF/정상 종료 관측이다. 안전하게 소유한 유효 핸들의 오류를 만들기 위해 외부에서 핸들을 무효화하는 시험은 넣지 않았다. 대신 같은 캡처 경로에 실패하는 Read를 넣고, 결과 조립 경로에 대기·정리 오류를 넣어 관측 보존을 검증했다. worker 자체 패닉/생성 실패에서 이미 잃은 관측을 복원하지 않으며 관측 미제공으로 남긴다.

그 밖의 범위 이탈 없음. 트리 종료 제품 코드, hilbench 응답 의미·가정 행, MCP 위 검사 기능은 바꾸지 않았다. 실제 hilbench·에이전트·네트워크·장비 실행, 데스크톱 입력·창 내용 읽기 없음. UI 확인은 이 작업에 해당 없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

hbs_rpc에 승인된 serde =1.0.229 일반 의존을 추가했다(derive 사용 없음). 이미 lock에 있던 패키지이며 Cargo.lock의 hbs_rpc.dependencies에 serde 한 줄만 추가했다. 새 외부 패키지·판 변경 없음. hbs_hilbench의 기존 serde manifest 항목은 해당 보호 경로 수정 허용이 없으므로 그대로다. 자체 visitor 구현은 제거했다.

공통 visitor는 같은 저장소 T022의 hbs_hilbench/src/wire.rs에서 옮겨 공통 표면에 맞췄다. 외부 소스 코드를 가져오지 않았다. 외부 라이선스 추가 사항 없음. gate의 의존/라이선스 검사 통과.

## "연동 미검증"으로 둔 가정

기존 HC-005·163·164·192·193 및 조회 HC-196~HC-204의 미검증 상태는 그대로다. 실제 서버가 중복을 보내는지, catalog 크기가 얼마인지, 미관측 종료 값에 어떤 의미가 있는지 추론하지 않았다. Job의 관측은 Windows 일반 보장이 아니다. 가정 대장에 추가로 올릴 hilbench 가정 제안 없음.

## 매니저에게 요청

없음. 접점 10과 7의 표면 변경은 이 지시서가 승인한 범위다.

## 사용자 지시

> [dev-a] T026 r1: D:\hbstudio-wt\coord\tasks\T026-rpc-followup\brief.md를 읽고 수행
