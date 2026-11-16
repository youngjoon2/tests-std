# T020 r1 보고
- Instruction-Rev: 8
- task: T020-rpc-mcp | round: 1 | status: done
- branch: task/T020-rpc-mcp | commit: 1fa34fe0b5a724c1245174c76f3232021a3af978 | gate: PASS
- base: 8a0a23ae3f22c13288a1ca6ac44a98d02231d8a9
- commits: 6cdfa5c3e9415fd207e3576a05046660197d0344 (MCP), 1fa34fe0b5a724c1245174c76f3232021a3af978 (추가 1의 종료 경합)

## 변경 요약

- 접점 10 위에 stdio MCP 초기화·도구 나열·호출과 사건 스트림을 추가했다. 내는 개정은 2025-11-25, 허용 개정은 2025-11-25 / 2025-06-18 / 2024-11-05다. 초기화 거절·미지원 개정 뒤 stdin을 닫고 재시도하지 않는다.
- 요청·결과를 RawValue/Message로 보관한다. 큰 정수, 긴 소수, 모르는 필드, 인자 중복 키, isError 부재를 보존한다. 필수 envelope/descriptor 필드 누락·타입 오류·JSON-RPC 오류·응답 없음은 구분되는 값이다.
- 도구 나열은 반복 cursor, 페이지 64개, 누적 응답 4 MiB, 도구 4096개 한도를 구분한다. 서버 ping과 미지원 요청에는 각각 빈 결과와 -32601 오류로 한 번 답하고 사건으로 보인다.
- T014 r2 F5의 종료 보장 설명을 고쳤다. 이어 받은 추가 1에 따라 Job 조회가 성공하면서 배정 수 양수 / 반환 PID 0개인 상태를 Changing으로 구분해 정리 중 재조회한다. 완료나 가짜 OS 오류로 바꾸지 않는다.
- 8개 변경 경로 모두 지시서 범위 안이다. manifest·lock·설정·환경 변수 읽기·외부 의존 추가는 없다. 최종 작업 트리는 깨끗하다.

## 수용 기준별 근거

시험 이름은 별도 표기가 없으면 `crates/hbs_rpc/tests/mcp.rs`다. MCP 기대값의 근거는 지시서 동봉 발췌 1.1~1.6·2절 및 공식 스키마/페이지다. 실제 hilbench를 실행한 결과가 아니다.

| 기준 | 근거 |
|---|---|
| 1 | `accepted_revisions_order_raw_fields_and_tools`: 수신 journal 전체를 initialize → initialized → list → list(cursor) → call과 대조. 대역도 initialized 전 도구 요청을 거절한다. 초기화 전 공개 API는 NotReady |
| 2 | 같은 시험: 협상 개정, capabilities/serverInfo/instructions와 전체 응답의 raw 비교. instructions 부재는 capability 시험에서 None 확인 |
| 3 | 같은 시험을 세 개정 각각 실행. 허용 목록과 차이는 `src/mcp/wire.rs`, 근거와 제외 이유는 접점 문서 |
| 4 | `failed_initialization_is_terminal_with_original_response`: 미지원 두 문자열, 현대 계열을 흉내 낸 initialize 오류(data.supported 포함), 필수 필드/서버 정보의 누락·타입 오류, capability/instructions 타입 오류. 초기화 future 실패 뒤 재초기화/도구 요청 거절, journal에 initialize 하나뿐. `silence_is_pending_until_close_and_abnormal_exit_ends_all_requests`는 초기화 stdout EOF·exit도 확인 |
| 5 | silence 시험: 대역의 request_seen 사건 뒤 future가 Pending임을 확인하고 stdin을 닫는다. NoResponse이며 initialize 하나뿐. 시계·sleep 없음 |
| 6 | `wire.rs`가 내는 개정·받는 목록·개정별 필드 검사·메시지 모양을 가진다. 같은 초기화 계열 추가/제거는 그 파일의 ACCEPTED와 해당 검증 정책, 계약 fixture를 바꾸면 된다. 호출자 API에는 개정 분기가 없다 |
| 7 | accepted 시험의 두 페이지, `tools_capability_empty_list_and_bad_arguments_are_explicit`의 빈 목록/미선언 capability, `pagination_has_cursor_page_tool_and_byte_bounds`의 반복 cursor·페이지·바이트·도구 수 한도. cursor 문자열은 opaque 그대로 전달 |
| 8 | accepted 시험의 raw 결과와 isError=true. `rpc_errors_and_no_response_never_become_tool_results`의 RPC 오류/EOF/exit. `malformed_tool_envelopes_are_distinct_and_preserve_source`의 content 누락·타입, isError 타입 등 |
| 9 | 위 실패 시험들의 journal 길이/메서드 전체 대조. `dropping_pending_sends_no_cancel_and_dropping_initialization_cannot_restart`는 도구 future 포기와 초기화 future 포기 뒤 추가 메시지가 없음을 확인 |
| 10 | 세 개정 결과를 같은 Message로 넘긴다. 텍스트 여러 개/빈 content/structuredContent/isError=true/없는 isError를 raw로 대조. envelope 의미 해석 없음 |
| 11 | malformed 시험에서 tools, Tool.name/inputSchema/type, nextCursor, content/isError/structuredContent/_meta를 검사. 초기화 시험과 합쳐 아래 엄격함 목록을 검증. 모든 서버 응답 오류는 전체 원문을 보관. list/call 각각 EOF·exit가 빈 결과로 바뀌지 않음 |
| 12 | `server_requests_and_unrecognized_messages_are_visible_and_connection_continues`: 비 JSON stdout 줄, tools/list_changed·message·미지 알림을 보존하고 뒤 도구 호출 성공. T014 오류 사건과 종료 규칙을 재사용 |
| 13 | 같은 시험: initialize 응답 전에 ping에 {}, 이후 roots/sampling/elicitation/미지 메서드에 -32601. 대역은 각 응답을 실제로 읽고 다음 단계로 진행하며 journal에 응답 각각 하나 |
| 14 | Fixture의 Cooperative 연결을 close_stdin/close로 정상 종료. MCP 강제 종료 API 없음. 접점 문서에 Cooperative 사용 순서와 SIGTERM/SIGKILL 권고를 따르지 않는 이유 명시 |
| 15 | silence 시험에서 두 미완료 호출 후 대역 exit 7, 둘 다 NoResponse. 원래 종료 코드 7, 재전송·재실행 없음 |
| 16 | 대역은 integration test의 `tests/mcp_support/peer.rs`뿐. 제품 lib/bin/example/feature에 연결하지 않았다. 아래 release 확인 |
| 17 | 제품 src 검색 및 최종 release rlib 바이트 검색에서 hilbench 및 대역 문자열 없음 |
| 18 | 최종 gate PASS. hbs_rpc 단위 7, 기존 contract 1, MCP 10(계약 9 + peer entry 1), 기존 transport 21 통과. 기존 시험 파일과 기대값을 수정하지 않았다. 아래 일반 의존 tree 원문, manifest/lock 변경 없음 |
| 19 | `docs/interfaces/hbs_rpc.md` MCP 절: 표면, 쓰는 순서, 개정 근거, 검증 범위, 권고·JSON Schema 해석, 서버 요청 처리, 미검증/비보장 항목과 기준 표 |
| 20 | OwnedTree 순회 중 남은 구성원 실행·추가 생성, 지속 생성에 따른 미완료, 중간 OS 오류 뒤 남은 트리와 kill-on-close 시점, IO worker 때문에 오류 반환도 지연될 수 있음을 명시. F5 자체는 문서 수정으로 처리 |
| 21 | 추가 1 수행. 아래 OS 직접 관측, `windows.rs`의 `changing_membership_is_neither_an_error_nor_completion` 및 `partial_membership_and_real_query_errors_stay_distinct`, 기존 transport 21개 순차 5회 모두 PASS, 최종 gate PASS |

엄격함 목록: result 객체와 선택 `_meta` 객체, protocolVersion 문자열/허용 목록, capabilities 객체와 tools 객체/listChanged boolean, serverInfo 객체/name/version 문자열, 선택 instructions 문자열, tools 배열, 각 Tool 객체/name 문자열/inputSchema 객체/type=object, 선택 description 문자열, schema의 properties 객체/required 문자열 배열, 선택 nextCursor 문자열, content 배열, 선택 isError boolean, 이를 정의한 개정의 structuredContent 객체/outputSchema descriptor. 누락은 MissingField, 타입은 WrongType, type의 잘못된 값은 InvalidValue다. content 블록 내부·JSON Schema 의미/방언/인스턴스는 검사하지 않으며 그 경계를 접점에 적었다. 모르는 필드·구형 개정의 확장 필드는 원문으로 보존한다.

## 설계 결정과 이유

### MCP

1. 기존 Connection/Events를 감싸며 런타임이나 백그라운드 MCP 작업을 추가하지 않았다. McpEvents를 응답 future와 함께 구동하면 초기화 중/유휴 중 서버 요청에도 답할 수 있다. 호출자는 스트림을 계속 구동해야 한다. 이벤트나 응답 future가 프로세스 소유권을 연장하지 않도록 내부 연결은 클라이언트만 소유하고 다른 쪽은 Weak 참조를 쓴다.
2. 초기화는 New → Initializing → Ready이며 실패/포기는 terminal이다. initialize를 다시 보내거나 다른 계열을 시험하지 않는다. 초기화 완료 알림의 쓰기 완료 전에는 도구 요청을 받지 않는다. 도구 응답 future는 독립적이라 여러 미완료 요청을 동시에 기다릴 수 있다.
3. raw 결과와 파싱용 조각을 같이 보관한다. 외부 숫자/인자는 serde_json::Value로 바꾸지 않는다. 도구의 성공 의미나 envelope 위치, isError 부재 기본값은 상위 계층의 일이다.
4. 페이지 수와 bytes/tools를 각각 제한해 빈 페이지 무한 순회, 큰 원문, 작은 객체 다수를 함께 제한한다. 오류 때 부분 목록을 완전한 결과로 주지 않는다. 정상 목록의 raw/fields/tool 조각 payload 사본은 약 12 MiB 이내이고 메타데이터·cursor·현재 프레임이 더해진다.
5. 타임아웃·재연결·주기적 ping·자동 취소를 추가하지 않았다. JSON Schema 검증 의무 문장은 지시서 매니저 결정 5의 해석을 적용했고 접점 문서에 다른 읽기가 가능한 점을 적었다.

### 추가 1: Job 목록의 변동 상태

원인은 성공한 Job 조회에서 `NumberOfAssignedProcesses > 0`이면 반드시 PID 한 개도 반환되었다고 단정하던 제품 분기다. 이 단정은 [Microsoft PID 목록 구조체 문서](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list)나 [조회 함수 문서](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-queryinformationjobobject)의 보장이 아니다. 구조체 문서는 배정 수와 반환 수를 분리하고, 함수는 실제 OS 호출 성공 여부를 돌려준다.

직접 관측은 자기 test 실행 파일만 창 없이 띄운 작은 임시 integration test로 했다. Job에 연결한 대역 하나를 끝내면서 최대 2000회씩 상태를 관측했다. 이 횟수는 관측 부하 한도이며 제품 종료 판단의 한도가 아니다. 네트워크·실제 에이전트·장비·sleep을 사용하지 않았다.

- 정지 대역 강제 종료 64회: 해당 불일치 관측 0회, 프로세스 wait 후 목록 모두 (0,0).
- 정상 EOF 종료 256회, 종료 전 중심 관측: 해당 불일치 관측 0회. wait 직후에도 (1,1)이 남는 경우를 보아 프로세스 종료와 Job 목록 갱신을 동일 시점으로 볼 수 없음을 확인했다.
- 정상 EOF 종료 64회, wait 뒤에도 관측: 불일치 **1회**. 관측 tuple은 `(trial=32, query_index=679, query_error=None, assigned=1, returned=0, process_signaled=true)`다. 이 상태는 살아 있는 PID가 누락되었다고 단정할 증거가 아니며, 이미 종료 신호가 켜진 프로세스의 Job 정리 도중에도 나타났다.
- OS 내부 갱신 순서나 불일치가 지속되는 시간은 확정하지 않았다. 이 상태를 항상 발생시키는 공개 OS 조작도 확인하지 못했다. 그래서 자연 발생 횟수를 테스트의 통과 조건으로 삼지 않았다. 관측용 소스와 로그는 target 아래 로컬 생성물로 남기고, 임시 integration test는 제품/커밋에서 뺐다.

수정은 `Empty / Changing / Process(pid)` 구분이다. 성공 + assigned 양수 + 반환 0이면 Changing이며, 진행 중인 정리 루프에서 `yield_now` 후 재조회한다. 시간·횟수로 성공/실패를 정하지 않는다. 반환 PID가 생기면 기존 핸들 고정/Job 소속 확인/종료/종료 신호 대기를 하고, 두 수가 모두 0인 성공 결과에서만 완료한다. 변동이 계속되면 정리도 계속되며 완료 시간 상한은 없다. 유휴 상태에 새 폴링 작업을 만들지 않고 완료 포트 알림에도 기대지 않는다. `ERROR_MORE_DATA`는 실제 PID 하나가 있을 때만 기존 부분 목록 계약으로 받으며 다른 OS 실패는 그대로 오류다.

결정적 회귀 시험은 관측한 성공 응답 (1,0)을 3번 주입하고, 그 뒤 실제 소유 Job의 정지 대역을 종료시킨다. 예전처럼 오류를 내면 실패하고, 그 상태를 완료로 취급해도 대역의 종료 신호 단정에서 실패한다. 별도 시험은 부분 목록과 실제 OS 오류를 구분한다. Cooperative 경로는 수정하지 않았다.

추가 지시의 `missing process identifier`가 이번 gate에서 발생한 횟수는 **0회**다. 위 1회는 별도 관측 도구에서 실제 API 반환을 직접 본 횟수다. 기존 transport 전체를 `cargo test --locked -p hbs_rpc --test transport -- --test-threads=1`로 5회 순차 실행해 각 21개, 총 105개 실행이 모두 통과했다. cargo는 동시에 하나만 실행했다.

## gate 출력

최종 명령: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T020-rpc-mcp\brief.md`. 자기 worktree에서 ops/env.ps1로 Rust 1.98.1 MSVC를 확인한 뒤 실행했다. 마지막 출력 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-6f985f2cae8a4eac8130f46049fada8f.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

처음 MCP gate는 시험 fixture의 Drop에서 실행기 안에 다시 block_on하는 정리 코드로 실패했고, 종료 중 중첩 panic으로 test 프로세스가 비정상 종료했다. fixture 정리를 해당 프로세스 핸들의 종료 사건 대기로 바꾼 뒤 두 번의 gate가 통과했고, 추가 1 적용 뒤 최종 gate도 통과했다. 첫 실패 출력의 마지막 부분 원문:

```text
     Running tests\mcp.rs (target\debug\deps\mcp-8a83a2a7ee2ecab6.exe)

running 10 tests
test peer::entry ... ok
test server_requests_and_unrecognized_messages_are_visible_and_connection_continues ... FAILED
test rpc_errors_and_no_response_never_become_tool_results ... FAILED
test failed_initialization_is_terminal_with_original_response ... FAILED
test accepted_revisions_order_raw_fields_and_tools ... FAILED
test malformed_tool_envelopes_are_distinct_and_preserve_source ... FAILED
test pagination_has_cursor_page_tool_and_byte_bounds ... FAILED
error: test failed, to rerun pass `-p hbs_rpc --test mcp`

Caused by:
  process didn't exit successfully: `D:\hbstudio-wt\dev-a\target\debug\deps\mcp-8a83a2a7ee2ecab6.exe` (exit code: 0xc00
00409, STATUS_STACK_BUFFER_OVERRUN)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
[gate] FAIL [tests]: cargo failed (exit -1073740791)
```

추가 1 이후 기존 transport 반복 결과 원문:

```text
PASS 1 START
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.56s
PASS 2 START
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.49s
PASS 3 START
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.67s
PASS 4 START
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.72s
PASS 5 START
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.97s
```

## 접점

- 공개 표면: `hbs_rpc::mcp::{McpClient, McpEvents, McpEvent, McpError, ServerInfo, ToolList, Operation, InvalidKind, PaginationLimit}` 및 고정 한도. 기존 전송 공개 표면의 의미는 유지한다. rpc.rs에는 MCP가 잠금 밖에서 완료를 기다릴 수 있도록 crate-private completion future 복제 메서드만 더했다.
- 상대 트랙이 쓸 컴파일되는 사용 예/대역: `crates/hbs_rpc/tests/mcp.rs`, `tests/mcp_support/peer.rs`. 실제 프로세스 입력부터 협상/나열/호출/사건 처리/정리까지 보여 준다.
- 개정 격리: `crates/hbs_rpc/src/mcp/wire.rs`. ACCEPTED와 Revision의 structured 정책 및 모든 wire 구성/결과 검사를 이 파일에 뒀다.
- 설명: `docs/interfaces/hbs_rpc.md`. 종료 보장, 스키마 검증 경계, 사용자가 가정하면 안 되는 것까지 갱신했다.
- 실제 hilbench 전송·도구 존재·결과 위치에 새 주장을 하지 않는다.

## 지시서와 다른 점, 남은 것

- 작업 중 추가 지시 `addendum-1.md`를 받아 수용 기준 21을 함께 수행했다. 먼저 만든 MCP 커밋을 수정하지 않고 후속 커밋으로 기록했다.
- 기준 20의 F5는 문서 정정으로 충분하다고 판단했다. 추가 기준 21 때문에 실제 종료 구현의 조회 분류를 고쳤으며, 기존 정책·시험 기대값은 유지했다.
- 실제 서버/장비/에이전트/node 실행, 다른 OS 실행, content 내부 의미·JSON Schema 인스턴스 검증, 2026-07-28 계열은 지시서대로 범위 밖이다.
- Job 불일치를 매번 강제로 발생시키는 OS 조작은 확인하지 못했다. 자연 발생을 직접 한 번 관측했고 그 응답을 결정적으로 주입하는 회귀 시험으로 검증했다. 내부 OS 정리 시점은 미확정이며 불일치가 계속되면 정리 순회도 계속된다.
- 모든 테스트/관측을 마친 뒤 자신이 실행한 네 종류의 정확한 test exe 경로만 조건으로 남은 프로세스를 확인했다. mcp, job_probe, hbs_rpc 단위 시험, transport 모두 0개였다. 창 목록/스크린샷/사용자 데스크톱 입력은 사용하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- Cargo.toml/Cargo.lock 변경 없음. 일반 직접 의존은 futures 0.3.31, serde_json 1.0.154(raw_value), windows 0.62.2 그대로다. serde derive·tokio·새 windows feature 없음.
- 외부 구현 코드를 가져오지 않았다. MCP 공식 schema.ts 및 규격, Microsoft Win32 API 계약을 읽어 구현했다. schema 원문 다운로드는 target/t020-spec 아래의 확인용 로컬 자료뿐이다.
- MCP 공식 lifecycle, pagination, 세 개정 tools와 schema.ts를 직접 확인했다. 동봉 발췌 1~3절도 대조했다. 2026-07-28 배경/호환표 설명은 동봉 발췌 3절을 근거로 하고 구현 대상에 넣지 않았다.
- 공식 schema URL: [2025-11-25](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2025-11-25/schema.ts), [2025-06-18](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2025-06-18/schema.ts), [2024-11-05](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2024-11-05/schema.ts).
- 개정 제외 근거: [2025-03-26 basic/index](https://modelcontextprotocol.io/specification/2025-03-26/basic/index)의 batch 수신 의무. 나열 cursor 근거: [pagination](https://modelcontextprotocol.io/specification/2025-11-25/server/utilities/pagination). 세부 URL은 접점 문서에도 있다.
- `cargo build --release --locked -p hbs_rpc -j 4` 최종 성공. 제품 src 검색 및 `target/release/libhbs_rpc.rlib` 전체 바이트 검색에서 `hilbench`, `MCP_T020_FIXTURE`, `RPC_FIXTURE`, `fixture_tool`, `fixture/request_seen`, `legacy refused`가 모두 없었다. 추가한 단위 시험 함수 이름도 release rlib에 없었다. 대역 모듈은 integration test에서만 참조하고 Cargo bin/example/feature를 추가하지 않았음을 함께 확인했다.
- `cargo tree --locked -p hbs_rpc -e normal` 출력 원문:

```text
hbs_rpc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_rpc)
├── futures v0.3.31
│   ├── futures-channel v0.3.34
│   │   ├── futures-core v0.3.34
│   │   └── futures-sink v0.3.34
│   ├── futures-core v0.3.34
│   ├── futures-io v0.3.34
│   ├── futures-sink v0.3.34
│   ├── futures-task v0.3.34
│   └── futures-util v0.3.34
│       ├── futures-channel v0.3.34 (*)
│       ├── futures-core v0.3.34
│       ├── futures-io v0.3.34
│       ├── futures-macro v0.3.34 (proc-macro)
│       │   ├── proc-macro2 v1.0.107
│       │   │   └── unicode-ident v1.0.27
│       │   ├── quote v1.0.47
│       │   │   └── proc-macro2 v1.0.107 (*)
│       │   └── syn v3.0.10
│       │       ├── proc-macro2 v1.0.107 (*)
│       │       ├── quote v1.0.47 (*)
│       │       └── unicode-ident v1.0.27
│       ├── futures-sink v0.3.34
│       ├── futures-task v0.3.34
│       ├── memchr v2.8.3
│       ├── pin-project-lite v0.2.17
│       └── slab v0.4.12
├── serde_json v1.0.154
│   ├── itoa v1.0.19
│   ├── memchr v2.8.3
│   ├── serde_core v1.0.229
│   └── zmij v1.0.23
└── windows v0.62.2
    ├── windows-collections v0.3.2
    │   └── windows-core v0.62.2
    │       ├── windows-implement v0.60.2 (proc-macro)
    │       │   ├── proc-macro2 v1.0.107 (*)
    │       │   ├── quote v1.0.47 (*)
    │       │   └── syn v2.0.119
    │       │       ├── proc-macro2 v1.0.107 (*)
    │       │       ├── quote v1.0.47 (*)
    │       │       └── unicode-ident v1.0.27
    │       ├── windows-interface v0.59.3 (proc-macro)
    │       │   ├── proc-macro2 v1.0.107 (*)
    │       │   ├── quote v1.0.47 (*)
    │       │   └── syn v2.0.119 (*)
    │       ├── windows-link v0.2.1
    │       ├── windows-result v0.4.1
    │       │   └── windows-link v0.2.1
    │       └── windows-strings v0.5.1
    │           └── windows-link v0.2.1
    ├── windows-core v0.62.2 (*)
    ├── windows-future v0.3.2
    │   ├── windows-core v0.62.2 (*)
    │   ├── windows-link v0.2.1
    │   └── windows-threading v0.2.1
    │       └── windows-link v0.2.1
    └── windows-numerics v0.3.1
        ├── windows-core v0.62.2 (*)
        └── windows-link v0.2.1
```

## "연동 미검증"으로 둔 가정

| 항목 | 상태 |
|---|---|
| HC-163 / Q-08 실제 MCP 개정·초기화 계열 | 연동 미검증. 대역으로 세 개정 및 거절을 확인했을 뿐 실제 서버와 연결하지 않음 |
| HC-192 실제 framing/UTF-8/줄 한도 | 연동 미검증. LF 전송은 이 접점 계약이며 실제 서버 검증이 아님 |
| HC-193 서버의 역방향 요청 | 연동 미검증. 빈 클라이언트 capability와 ping/미지원 요청 정책을 대역으로 검증 |
| HC-164 / Q-10 도구 결과 envelope·실패 의미 | 상위 hbs_hilbench 계약으로 남김. 이 계층은 해석하지 않음 |
| HC-005·HC-095 실제 서버·도구 목록 | 문서의 stdio 및 목록 조회 원칙을 따르되 대역 통과를 실제 연동 완료로 세지 않음 |

새 hilbench 가정 제안은 없다.

## 매니저에게 요청

없음. 접점 10의 MCP 추가 표면과 추가 1의 종료 경합 수정을 함께 검토하면 된다.

## 사용자 지시

> [dev-a] T020 r1: D:\hbstudio-wt\coord\tasks\T020-rpc-mcp\brief.md를 읽고 수행

> [dev-a] T020 r1 추가: D:\hbstudio-wt\coord\tasks\T020-rpc-mcp\addendum-1.md를 읽고 지시서에 더해 함께 수행
