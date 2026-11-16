# T029 r1 보고
- Instruction-Rev: 9
- task: T029-double-mcp | round: 1 | status: done
- branch: task/T029-double-mcp | commit: c8209374edeb055be03442c7eb545860c67629ca | gate: PASS

## 변경 요약

- 정확한 `mcp serve --workspace <dir>` argv를 받아 stdio MCP 서버를 실행한다. 초기화·알림·도구 나열·검사 호출·ping·EOF 수명을 구현했다.
- 실행 파일 이름으로 고르는 MCP 주입 시나리오 27개와 정상 응답을 추가했다. 검사 결과 표는 `crates/hbs_hilbench_double/src/mcp_responses.rs`, 서버 흐름은 `src/mcp.rs`다.
- 일반 의존은 승인된 `serde_json =1.0.154` 하나만 추가했다. 기존 CLI 응답 표, CLI 시험, T024 계약 시험은 수정하지 않았다.
- README에 입력/오류/종료 계약, 시나리오별 받는 층, 응답 출처 및 미검증 상태를 기록했다.

## 수용 기준별 근거

시험 경로는 별도 표기가 없으면 `crates/hbs_hilbench_double/tests/mcp.rs`다.

| 기준 | 근거 |
|---|---|
| 1 | `argv_shape_is_exact_while_workspace_is_opaque`: 정확한 argv와 빈 workspace 허용, 누락·순서 변경·추가 인자 exit 64. `Peer::new`의 한글·공백 workspace 및 실행 파일 경로 |
| 2 | `Peer::finish`에서 stdin을 닫고 stdout EOF·종료 코드를 확인. `each_injection_uses_one_process_with_its_own_ordered_session`의 silent/ping 미완료 호출에서 EOF 종료 |
| 3 | `Peer::line`의 UTF-8·LF·한 JSON 문서·jsonrpc 확인. 정상 흐름 stderr 공백 확인 |
| 4 | `normal_session_enforces_order_preserves_ids_and_reports_own_errors`: 초기화 전/응답 후 알림 전의 list와 call 거절, 알림 뒤 정상 요청, 두 번째 initialize 거절. `src/mcp.rs`의 `rejected_initialization_cannot_be_retried`: 첫 인자 오류 뒤 재초기화 거절 |
| 5 | 정상 시험의 `assert_tool`, `check_list`: 도구 이름·object schema·문자열 path·required·nextCursor 부재 |
| 6 | 정상 시험: 미지 메서드, 비JSON, 비UTF-8, ID 없음, 미지 도구, path 없음/다른 타입, 초과 줄, 겹친 요청 키 오류와 이후 정상 호출. `notifications_and_unmatched_responses_are_diagnostic_without_replies`: 응답할 수 없는 알림·응답은 stderr, 중복 초기화 알림은 상태를 바꾸지 않음 |
| 7 | `assert_normal`: text 원소 하나, envelope 정수 버전·ok·data, 필수 errors, 문자열/위치 객체의 모든 알려진 키·타입, samples, truncated. 경로 값을 바꿔도 결과 동일 |
| 8 | `each_injection_uses_one_process_with_its_own_ordered_session`: 아래 27개 시나리오. 네 중복 시나리오는 wire 원문(내부 envelope은 escape된 원문도)에서 키가 두 번 있는지 검사. 반복 호출의 ID 외 바이트 동일 |
| 9 | 같은 ping 세션에서 결과 전 client ping 장벽, 틀린 응답 ID·비어 있지 않은 결과·겹친 결과 키가 호출을 풀지 않음, 올바른 빈 결과 뒤 검사 완료, 다음 호출은 ping 답 없이 EOF 종료 |
| 10 | 기존 `tests/cli.rs` 10개와 `tests/contract.rs` 4개 기대값 그대로. `mcp_scenario_names_leave_all_five_cli_responses_normal`의 다섯 CLI 조회 비교 및 capabilities scenario 표시. `argv_shape_is_exact_while_workspace_is_opaque`의 CLI `empty-output` 이름에서 정상 MCP |
| 11 | gate의 개발 전용 의존/경로/라이선스 검사 통과. 아래 normal cargo tree. build·dev 의존 변경 없음 |
| 12 | 응답 필드 묶음별 HC/규격 주석과 README 출처 표. 수정 예는 아래 설계 절 |
| 13 | README의 MCP 검사 서버·시나리오·오류와 종료·응답 출처·지원 범위 절 |
| 14 | 신규 통합 시험 5개에서 프로세스 43개, 단위 시험 2개에서 0개. 프로세스별 세부와 최종 gate 시간은 아래 |

## 설계 결정과 이유

1. CLI 응답 표와 MCP 응답 표를 분리했다. MCP 접미사는 CLI 표의 기존 조건에 걸리지 않고, CLI 접미사는 MCP 표에서 정상으로 처리된다. 정상 CLI 바이트를 유지하면서 두 호출 방식의 주입을 독립시킨다.
2. JSON 문법과 문자열 escaping은 serde_json으로 처리한다. 출력의 겹친 키는 손으로 구성한 객체 필드 열에 남겨 map 재직렬화로 사라지지 않게 했다. 입력은 문법 검증 뒤 객체 키만 훑어 escape를 푼 같은 키를 거절한다(FB-9). 요청에는 오류, 응답·알림에는 stderr만 내며 정상 상태로 진행하지 않는다.
3. 상태는 New / Initialized / Ready / Rejected다. 알림까지 받아야 도구를 처리하고, 잘못된 첫 초기화 뒤에도 두 번째 초기화를 수락하지 않는다. ping은 ID 한 쌍만 보관하며, 올바른 빈 결과 전까지 검사 응답을 보내지 않는다. silent 시나리오는 요청을 누적하지 않는다.
4. 입력 줄은 1 MiB로 제한하고 초과분을 다음 LF까지 버린 뒤 명시적 오류를 낸다. 이는 대역 자신의 메모리 한도다. 파일·환경 변수·시계·네트워크·자식 프로세스·sleep은 서버에서 사용하지 않는다.
5. ID 없는 `initialize`·`tools/list`·`tools/call`·`ping`은 수용 기준 6에 따라 잘못된 요청으로 -32600 처리한다. 일반 알림에는 응답하지 않는다. 초기화 전 도구 요청의 -32002, 주입 오류, 17/64/74 종료 코드는 대역 자체의 계약이다.
6. HC-211의 `truncated` 이름 변경 예: `src/mcp_responses.rs`의 `TRUNCATED` 상수와 `data`에서 그 상수를 쓰는 정상/true/null/누락 주입을 검토한다. 독립 기대값은 `tests/mcp.rs`의 `assert_normal`과 `check_result`에 있으며 README의 해당 표도 함께 바꾼다. 해석기 소스·타입·fixture를 읽거나 복사해 응답을 만들지 않았다.

### 시나리오 목록

모두 파일명 `hbs_hilbench_double-<이름>`의 접미사이며 정상은 `normal`이다. 각 출력·HC·거절 또는 수락 층은 README 표에 있다.

- 도구 목록: `mcp-no-tools`, `mcp-no-path`, `mcp-extra-required`, `mcp-extra-tool`
- 자리·실패·버전: `mcp-non-text`, `mcp-two-content`, `mcp-tool-error`, `mcp-tool-error-text`, `mcp-busy`, `mcp-unknown-error`, `mcp-schema-2`
- 중복: `mcp-duplicate-envelope`, `mcp-duplicate-data`, `mcp-duplicate-result`, `mcp-duplicate-content`
- 결과 데이터: `mcp-null`, `mcp-extra-keys`, `mcp-no-message`, `mcp-location-type`, `mcp-truncated`, `mcp-no-truncated`, `mcp-empty-errors`
- 수명·프로토콜: `mcp-ping`, `mcp-silent`, `mcp-exit`, `mcp-rpc-error`, `mcp-init-error`

### 규격 확인

지시서의 `mcp-spec-excerpts.md` 1.1~1.5와 로컬 HC 행을 대조했다. 발췌 1.6은 요약이므로 2026-11-17에 [공식 2025-11-25 schema.ts](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2025-11-25/schema.ts)를 직접 열어 InitializeResult·Implementation·Tool·CallToolResult·TextContent·ImageContent 및 오류 코드를 확인했다. 오류 code/message/id 규칙은 [JSON-RPC 2.0 §4~5](https://www.jsonrpc.org/specification)에서 확인했다. 외부 구현 코드를 가져오지 않았고 규격의 필드와 형태만 직접 작성했다.

### 프로세스 수

신규 MCP 통합 시험 한 실행에서 총 43개다. 주입 27개는 각각 한 프로세스이며 ping 성공/답 없는 EOF도 같은 프로세스에서 두 호출로 확인한다. 추가 16개는 정상 순서·오류 1, 응답 불가 입력의 stderr 1, argv 오류 3과 빈 workspace/CLI 이름으로 정상 MCP 1, 다섯 CLI 조회의 정상 사본/새 MCP 이름 사본 비교 10이다. CLI는 응답 뒤 종료하므로 비교에는 조회마다 두 프로세스가 필요하다. 새 단위 시험 두 개는 메모리 스트림으로 실행하며 프로세스를 띄우지 않는다. sleep·폴링 없이 메시지 장벽과 EOF 사건을 쓰고, 시험 실패 정리는 시험이 생성한 자식만 대상으로 한다.

## gate 출력

검증 명령:

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T029-double-mcp\brief.md
```

최종 gate exit 0, PASS. 첫 gate도 PASS였으나 진행 중 독립 검토에서 중복 키 알림의 무응답 처리를 보완했으므로 그 실행을 최종 증거로 사용하지 않고, 수정본으로 gate 전체를 다시 통과시켰다. gate 실패 부분은 없다.

최종 실행의 패키지 전체 시험은 **82.22초**(libtest 보고 시간 합계: 단위 0.00 + CLI 45.61 + 계약 22.09 + MCP 14.52초, 빌드 시간 제외)였다. 총 21개(2 + 10 + 4 + 5) 통과다. 아래는 해당 패키지 출력과 마지막 gate 출력 그대로다.

```text
Running unittests src\main.rs (target\debug\deps\hbs_hilbench_double-38a133e1d84f8b43.exe)

running 2 tests
test mcp::tests::duplicate_scan_compares_keys_within_each_object_after_json_validation ... ok
test mcp::tests::rejected_initialization_cannot_be_retried ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\cli.rs (target\debug\deps\cli-1e1d386009d75fd2.exe)

running 10 tests
test search_rejects_type_in_the_fourth_argument_position ... ok
test normal_catalog_demonstrates_missing_empty_and_populated_optional_values ... ok
test executable_name_matching_is_ascii_case_insensitive ... ok
test unknown_names_include_original_name_in_the_error ... ok
test unpaired_utf16_arguments_and_file_names_never_panic ... ok
test built_name_and_normal_copy_answer_all_five_queries ... ok
test positional_values_are_opaque_including_empty_unicode_and_spaces ... ok
test unsupported_commands_missing_flags_and_reordered_arguments_are_errors ... ok
test duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries ... ok
test all_scenarios_are_deterministic_and_only_change_the_documented_queries ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 45.61s

     Running tests\contract.rs (target\debug\deps\contract-5f56c54f23357d30.exe)

running 4 tests
test invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics ... ok
test unknown_scenario_preserves_double_stderr_and_exit_64 ... ok
test normal_snapshot_exposes_unverified_values_absence_and_alias_collisions ... ok
test every_scenario_runs_all_five_queries_against_independent_contract_expectations ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.09s

     Running tests\mcp.rs (target\debug\deps\mcp-64d6d1ecfb0b1825.exe)

running 5 tests
test normal_session_enforces_order_preserves_ids_and_reports_own_errors ... ok
test notifications_and_unmatched_responses_are_diagnostic_without_replies ... ok
test argv_shape_is_exact_while_workspace_is_opaque ... ok
test mcp_scenario_names_leave_all_five_cli_responses_normal ... ok
test each_injection_uses_one_process_with_its_own_ordered_session ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.52s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-8b5e591e28ef4c5ba06546e49057d491.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

공개 접점 변경·제안 없음. 대역은 `hbs_hilbench`나 `hbs_rpc`의 코드·타입을 실행에 사용하지 않는다. T030은 README의 파일명과 argv 계약, `src/mcp_responses.rs`의 fixture를 대역으로 사용할 수 있다.

## 지시서와 다른 점, 남은 것

- 지시서는 기존 시험에 완전한 `mcp serve --workspace <dir>`의 unsupported 단정이 있다고 설명하지만 실제 `tests/cli.rs`에는 `["mcp", "serve"]`만 있었다. 이 불완전 argv는 여전히 exit 64여야 하므로 기존 단정을 바꾸지 않았다. 변경 전 완전 argv도 query의 기본 오류로 끝났고, 변경 후 완전 argv는 MCP 서버를 시작한다. 새 시험이 완전 argv의 성공과 잘못된 argv의 거절을 확인한다.
- T030의 해석기 상대 계약 시험은 이번 범위 밖이며 수행하지 않았다.
- 스크린샷·창 조회·합성 입력·실제 hilbench/장비/AI 실행은 하지 않았다. 콘솔 서버 작업이므로 별도 사용자 화면 확인 항목은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반 의존 `serde_json =1.0.154`만 승인대로 추가했다. 이 패키지의 기존 dev 의존과 Cargo.lock에 이미 같은 연결이 있어 lock 바이트 변경은 없었다. 새 외부 패키지와 build 의존이 없고 dev 의존은 그대로다. gate의 라이선스·출처 검사가 통과했다. 외부 구현 코드 복사 없음.

`cargo tree --locked -p hbs_hilbench_double -e normal` 출력:

```text
hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_hilbench_double)
└── serde_json v1.0.154
    ├── itoa v1.0.19
    ├── memchr v2.8.3
    ├── serde_core v1.0.229
    └── zmij v1.0.23
```

## "연동 미검증"으로 둔 가정

HC-163·164·166·167·192·193·196·200·207~212의 미검증 상태를 유지한다. 실제 개정, 서버 ping 여부, 검사 키·줄 번호 기준, 경로 처리, 중복 키 출력 여부는 미정이다. 서버 정보·명령·좌표·메시지·추가 도구는 모두 자리표시다. 대역의 성공은 실제 hilbench 연동 완료나 TC PASS가 아니다. 새 HC 행 제안은 없다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T029 r1: D:\hbstudio-wt\coord\tasks\T029-double-mcp\brief.md를 읽고 수행

