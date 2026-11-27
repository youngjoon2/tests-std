# AIC-W 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-W | status: done
- branch: pkg/AIC-W | commit: 5b7e007f271d76d4424c3d64d3d1c94071d66827 | gate: PASS

## 변경 요약
- `crates/hbs_wire/src/operate.rs`: 골격의 `NotInThisStage`를 없앴다. `OperateError`를 원인마다의 갈래로 다시 지었다: `Wire`, `UnknownMember(경로)`, `UnknownTool`, `UnknownMethod`, `TicketVersion(n)`, `NotCanonical`, `LineTooLong { bytes }`, 영어 `Display`.
  - 더한 것: 철자 표의 `ALL`·`SPELLINGS`·`as_str`·`parse`(`RecordFormat`, `LookSetting`, `RunTargetChoice`, `DebugAction`), `Approval`·`Refusal`의 `ALL`·`parse`, `OutcomeKind::parse`, `RequestId::{nth, is_well_formed}`.
  - 동작의 표(`Operation`의 갈래와 인자 타입, `OPERATIONS`, `OutcomeKind`)는 바꾸지 않았다. 코덱은 아래 하위 모듈 다섯이다.
- `operate/ticket.rs`: `Ticket::{encode, decode}`(6.2).
- `operate/arguments.rs`: 동작마다의 인자 표 하나.
  - 그 표에서 `tools/list`의 입력 스키마를 짓고, `tools/call`과 `operate.request`의 `arguments`를 읽는다.
  - 서버가 넘기는 `arguments`를 쓴다: 표의 차례, 없는 선택 멤버 없음, `debug`는 참일 때만. 쓴 글은 다시 읽어 같은 `Operation`인지 본다.
- `operate/channel.rs`: 통로의 줄 양쪽. 줄 한도, `op:<n>` id, 모르는 멤버 거부.
  - 서버가 쓰고 앱이 읽는 것: `encode_channel_message`, `encode_request`, `decode_channel_line`.
  - 앱이 쓰고 서버가 읽는 것: `encode_outcome`, `encode_hello_reply`, `encode_channel_fault`와 `ChannelFault`, `decode_reply_line`과 `ChannelReply`, `decode_outcome`.
- `operate/mcp.rs`:
  - `initialize`: 계약 41의 협상에 이 서버의 `serverInfo`·`instructions`.
  - `tool_list`, `operation_of_tool_call`, `tool_result`, `channel_closed_result`.
  - `ServerFault`(-32020, -32021과 `data.detail`), `tool_call_fault`(-32602 `unknown_tool`/`invalid_params`), `SERVER_NAME`, `INSTRUCTIONS`.
- `operate/facts.rs`: 타입 있는 사실 입력 `Facts`(동작 서른넷, `get_run` 없음)와 `performed(operation, card, approval, facts)`.
  - `performed`는 사실이 그 동작의 것인지, 승인이 등급과 맞는지 본다.
  - 어떤 id의 답 줄이든 한도 안에 들게 쪽을 줄인다.
- 시험: `crates/hbs_wire/tests/operate/`(`mod.rs`, `ticket`, `channel`, `tools`, `facts`, `bound`)에 스물일곱. 시험 뿌리 `tests/hbs_wire.rs`에 `mod operate`를 더했다.
- 문서:
  - `docs/interfaces/hbs_wire.md`: 「AI 조작」(코덱의 표면, 읽기 규칙, 사실, 고른 읽기, 없는 것, 시험), 머리의 상태 줄, 하지 않는 일에 envelope를 쓰는 예외 한 문장.
  - `docs/interfaces/hbs_control_mcp.md`: 상태 줄, 9절의 시험 줄, 10절의 `hbs_wire::operate` 줄.

## 수용 기준별 근거
1. **`p>` 줄과 `p<` 줄.**
   - `channel::every_pipe_line_toward_the_app_reads_and_is_written_back_as_its_bytes`: 모든 `p>` 줄을 `decode_channel_line`이 읽고, `encode_channel_message`(요청은 `encode_request`도)가 같은 바이트로 쓴다. 줄 수는 인사 16(판 2의 인사 포함), 요청 28(인사 전의 요청 포함), 철회 2.
   - `channel::the_messages_read_are_the_hand_values`: 읽은 값이 손으로 친 값이다.
   - `channel::the_apps_replies_written_from_typed_values_are_the_references_lines`: 손 값으로 쓴 줄이 그 손 기준의 `p<` 줄이다.
     - 인사의 답.
     - `refused`의 `by` 다섯.
     - `unavailable` 둘(역빗금 경로 포함).
     - `could_not_perform` 둘.
     - `withdrawn`.
     - -32030, -32031(`data.supported`), -32032.
     - `performed`는 기준 5에서 본다.
   - `channel::every_app_reply_reads_on_the_servers_side_and_is_written_back`: 모든 `p<` 줄을 서버 쪽에서 읽고 다시 써 같은 바이트이고, 종류 열셋이 모두 나온다.
2. **도구 목록과 도구 결과.**
   - `tools::the_tool_list_is_the_hand_references_bytes`: `tool_list()`가 `look.operate`의 `tools/list` `result`와 바이트로 같다(도구 35).
   - `tools::every_tool_result_is_the_apps_result_as_its_text`: 손 기준의 도구 결과 24개를 본다.
     - 글이 그 대화록의 앱 `result` 바이트다.
     - `tool_result(&decode_outcome(글))`이 같은 바이트다.
     - `isError`가 `performed`가 아닐 때만 참이다.
     - `knowledge::mcp::success`로 지은 줄이 `a<` 줄 그대로다.
     - `channel_closed_result()`가 `channel-closed.operate`의 `a<` 결과와 같다.
3. **`tools/call`의 읽기.**
   - `tools::every_tool_call_becomes_the_references_request_or_its_error`: 손 기준의 `tools/call` 29개 가운데 26개가 다음 `p>` 줄의 요청이 된다. 셋은 거부된다: `"file":3`은 `Wire(WrongType{file})`, `arm_bench`와 `install_pack`은 `UnknownTool`. 그 오류를 `knowledge::mcp::failure`로 쓴 줄이 다음 `a<` 줄과 같다.
   - `tools::every_operation_reads_from_its_call_and_is_passed_on_as_written`: 손으로 쓴 사례 표다. 서른다섯 동작 모두, 선택 멤버 모두, `set_setting`은 글과 정수 둘.
   - `tools::the_reader_keeps_every_schema_of_the_hand_tool_list`: 손 기준 스키마의 속성 44개마다 본다.
     - 빠진 필수 멤버는 `Missing`.
     - 배열, `enum` 밖, 빈 글, 최솟값 아래, 분수, 글로 쓴 참거짓은 `WrongType`.
     - 모르는 멤버는 `UnknownMember`.
   - `tools::a_call_reads_as_mcp_has_it`: `arguments` 없음, `_meta`, `debug: false`.
   - `channel::a_line_that_is_not_the_contracts_is_refused_with_its_cause`: 통로 쪽의 모르는 멤버와 모르는 동작.
4. **표.**
   - `ticket::the_hand_ticket_reads_and_is_written_as_its_bytes`: `ticket.json`을 읽고 같은 바이트(끝의 LF 포함)로 쓴다.
   - `ticket::a_ticket_not_of_this_version_is_refused_with_its_cause`: 열다섯 경우를 원인과 함께 거부한다.
     - 다른 판은 `TicketVersion(2)`이고, 다른 멤버를 보기 전에 거부한다.
     - 글로 쓴 판, 모르는 멤버, 겹친 키.
     - 대문자 hex, 짧은 hex, 다른 접두의 파이프 이름.
     - 짧은 비밀, 대문자 비밀, 없는 비밀.
     - 흰 칸, 다른 차례, LF 없음, CRLF는 `NotCanonical`.
     - BOM, UTF-8이 아님.
   - `ticket::a_ticket_not_of_the_form_is_not_written`.
5. **사실 짓기.**
   - `facts::every_performed_reply_of_the_references_is_written_from_typed_facts`: 손 입력으로 지은 `encode_outcome`이 그 `p<` 줄이다. 손 기준의 `performed` 답 열하나가 모두 그렇게 지어진다.
     - `get_state`, `import_test`, `new_project`.
     - 두 벤치 대화록의 `arming`(`armed_by_person`, `confirmed_by_person`).
     - 시뮬레이션 시작 둘, `stop_run`, `save_document` 셋.
   - `facts::an_unknown_value_is_never_written_as_a_value`:
     - 빈 글은 `Text`가 되지 않는다.
     - 쓸 수 없는 고르기는 `{"unavailable":…}`, 없는 프로젝트는 `null`이다.
     - 빈 짝은 거부한다.
     - 모르는 철자는 철자와 `이 버전이 모르는 값 {철자}`를 함께 쓴다.
     - 턴과 줄은 `NonZero`라 0을 받지 않는다.
   - `facts::no_input_carries_where_a_device_is`:
     - `bench_discover`의 입력을 나머지 없이 푼다. 필드가 더해지면 컴파일되지 않는다.
     - 쓴 사실의 멤버는 `driver`, `transport`, `found`뿐이다.
     - 장비는 `name`, `device_type`, `driver`뿐이다.
6. **줄 한도.**
   - `bound::a_test_list_over_the_bound_keeps_the_longest_prefix_and_says_so`: 한도를 넘는 `list_tests`가 앞의 테스트를 차례대로 남기고 `truncated: true`다.
     - 가장 긴 id(`op:18446744073709551615`)의 줄도 한도 안이다.
     - 남긴 수만큼이면 줄이지 않고 하나 더면 줄인다(최대성).
   - `bound::a_diagnostics_list_over_the_bound_is_cut_and_says_so`.
   - `bound::a_record_page_over_the_bound_is_shorter_with_its_next_offset`.
   - `bound::a_line_over_the_bound_is_not_written`: 줄일 쪽이 없는 `get_plan`은 `LineTooLong`이고, 한도를 넘는 `encode_outcome`은 거부된다.
   - 읽기 쪽: 한도+1 바이트 줄은 `LineTooLong`이고, 한도 바이트 줄은 길이로 거부하지 않는다.
7. **gate와 `NotInThisStage`.** 핵심 gate PASS(아래). `git grep NotInThisStage -- crates/hbs_wire`가 비었다. `hbs_control_mcp`, `hbs_assist`는 고치지 않았고 gate의 시험이 지났다.
8. **새 시험과 잡을 변이.** 시험의 문서 주석에도 "Catches"로 적었다.

| 시험 | 잡을 변이 |
|---|---|
| `ticket::the_hand_ticket_reads_and_is_written_as_its_bytes` | 끝의 LF를 빠뜨린 `encode` |
| `ticket::a_ticket_not_of_this_version_is_refused_with_its_cause` | 대문자 hex를 받는 `is_lower_hex` |
| `ticket::a_ticket_not_of_the_form_is_not_written` | 꼴 검사를 뺀 `encode` |
| `channel::every_pipe_line_toward_the_app_reads_and_is_written_back_as_its_bytes` | 인사의 `secret`과 `server` 차례를 바꾼 쓰기 |
| `channel::the_messages_read_are_the_hand_values` | 판 1만 읽는 인사 읽기 |
| `channel::the_apps_replies_written_from_typed_values_are_the_references_lines` | `could_not_perform`의 `approval`과 `reason` 차례를 바꾼 쓰기 |
| `channel::every_app_reply_reads_on_the_servers_side_and_is_written_back` | -32031의 `data`를 `null`로 쓰는 오류 짓기 |
| `channel::a_line_that_is_not_the_contracts_is_refused_with_its_cause` | 모르는 멤버를 넘기는 envelope 읽기(`closed` 없음) |
| `channel::a_reply_that_is_not_the_apps_is_refused_with_its_cause` | 서버 쪽 결과 읽기에서 `NotCanonical` 검사를 뺀 것 |
| `channel::nothing_is_written_that_would_not_read_back` | `encode_outcome`에서 card 0 검사를 뺀 것 |
| `tools::the_tool_list_is_the_hand_references_bytes` | 필수 멤버 없는 도구에도 `"required":[]`를 쓰는 스키마 |
| `tools::the_handshake_result_is_the_references` | 계약 41의 `instructions`를 남긴 `initialize` |
| `tools::every_tool_call_becomes_the_references_request_or_its_error` | 이름보다 인자를 먼저 보는 읽기(`install_pack`이 `invalid_params`가 됨) |
| `tools::every_tool_result_is_the_apps_result_as_its_text` | `isError`를 반대로 쓰는 `tool_result` |
| `tools::the_servers_handshake_errors_are_the_references` | `detail`을 `data`에 바로 싣는 `ServerFault::fault` |
| `tools::every_operation_reads_from_its_call_and_is_passed_on_as_written` | `start_simulation`의 `test`와 `tag`를 바꿔 읽는 `build` |
| `tools::a_call_reads_as_mcp_has_it` | `debug: false`를 넘기는 쓰기 |
| `tools::the_reader_keeps_every_schema_of_the_hand_tool_list` | `line` 0을 받는 읽기 |
| `facts::every_performed_reply_of_the_references_is_written_from_typed_facts` | `arming`을 빠뜨린 `start_bench_run`의 사실 |
| `facts::the_facts_of_every_operation_are_the_columns_members_in_order` | `get_record`의 `exit_code`와 `complete` 차례를 바꾼 쓰기 |
| `facts::an_unknown_value_is_never_written_as_a_value` | `Choice::Unavailable`을 `null`로 쓰는 것 |
| `facts::facts_and_approval_must_be_the_operations` | 승인과 등급의 검사를 뺀 `performed` |
| `facts::no_input_carries_where_a_device_is` | `Facts::BenchDiscover`에 주소 필드를 더한 것(컴파일되지 않음) |
| `bound::a_test_list_over_the_bound_keeps_the_longest_prefix_and_says_so` | 실제 id로 재는 맞춤, 한 항목 덜 남기는 탐색 |
| `bound::a_diagnostics_list_over_the_bound_is_cut_and_says_so` | 줄인 뒤 `truncated`를 거짓으로 쓰는 것 |
| `bound::a_record_page_over_the_bound_is_shorter_with_its_next_offset` | 줄인 쪽에 원래 쪽의 `next_offset`을 쓰는 것 |
| `bound::a_line_over_the_bound_is_not_written` | `encode_outcome`의 길이 검사를 뺀 것 |

9. **문서의 시험 줄과 상태 줄.** `hbs_control_mcp.md`의 상태 줄(코덱과 사실 짓기는 AIC-W, `get_run` 사실 없음), 9절에 AIC-W의 시험 줄, 10절의 `hbs_wire::operate` 줄(골격에서 구현으로, 더한 짝)을 맞췄다.

## 설계 결정과 이유
- **통로의 양쪽을 모두 이 모듈에 두었다.**
  - 서버(M)와 앱 쪽 끝(M의 `host`, A)은 `hbs_wire`를 고칠 수 없다.
  - 통로와 결과의 철자 대부분이 `wire-fields.txt`에 있어 다른 크레이트는 글자로 쓰지 못한다: `operate.hello`, `ticket_refused`, `channel_unavailable`, `channel_closed`, 동작 이름 서른다섯 같은 것.
  - 그래서 골격이 이름 붙인 일곱 함수 곁에 짝을 더했다. 손 기준의 모든 줄을 이 모듈로 쓰고 읽을 수 있다:
    - 인사와 철회의 쓰기: `encode_channel_message`.
    - 인사의 답과 첫 메시지의 거부: `encode_hello_reply`, `encode_channel_fault`.
    - 서버가 읽는 답: `decode_reply_line`, `decode_outcome`.
    - 악수의 결과: `initialize`.
    - 서버가 짓는 결과와 오류: `channel_closed_result`, `ServerFault`, `tool_call_fault`.
  - 골격 함수의 서명은 바꾸지 않았다.
- **읽기는 엄격하고, 쓰기는 다시 읽어 확인한다.**
  - 모르는 멤버는 어느 층이든 거부한다: envelope, `params`, `server`, `arguments`, 결과.
  - 쓴 인자와 통로의 메시지는 다시 읽어 같은 값인지 본다.
  - 인사는 판과 비밀이 무엇이든 읽는다. 그 판단(-32030, -32031)은 앱이 한다(6.3).
- **요청 id는 `op:<n>`만 읽고 쓴다.**
  - 근거는 6.3이다.
  - 가장 긴 id가 23바이트로 정해진다. 그래서 id를 모르는 조립이 사실을 지어도 `performed`가 어떤 답 줄이든 한도 안에 맞출 수 있다.
- **한 꼴을 요구하는 곳(`NotCanonical`).**
  - 표는 값을 다 본 뒤 `encode`의 바이트와 같아야 한다.
  - 서버가 읽는 결과 객체도 `encode_outcome`이 쓰는 꼴이어야 한다. 그래서 `tool_result(&decode_outcome(글))`이 앱의 바이트 그대로이고(6.5의 "다시 쓰지 않는다"), 서명 `tool_result(&Outcome)`도 지킨다.
  - `facts`는 받은 글 그대로 지닌다.
- **MCP의 규칙은 계약 41을 다시 쓴다.**
  - `initialize`는 `knowledge::mcp::initialize`에 `serverInfo`와 `instructions`만 바꾼다.
  - 오류의 몸은 `knowledge::mcp::Fault`이고, 줄은 `knowledge::mcp::failure`·`success`가 쓴다.
  - `arguments`가 없으면 빈 객체로 읽고(MCP), `_meta`는 받는다(계약 41).
  - 이름을 인자보다 먼저 본다.
  - `debug`가 없으면 `false`다(3.3의 기본값).
- **인자 표는 하나다.** 스키마, 읽기, 쓰기의 차례가 한 표에서 나오므로 서로 어긋날 수 없다. 시험은 그 표를 코드가 아니라 손 기준의 도구 목록에서 다시 읽는다.
- **사실은 갈래가 있는 입력이다.**
  - `Facts`의 갈래 이름은 `Operation`의 갈래와 같다.
  - 모르는 값은 타입이 받지 않는다:
    - 글은 `Text`(빈 글이 아님).
    - 줄과 턴은 `NonZeroU32`·`NonZeroU64`.
    - 모를 수 있는 자리는 `Choice`, `Fact`(7절의 `unavailable`/`unknown`).
    - `Option`은 칸이 `null`을 적은 자리에만.
  - 모르는 철자의 짝은 `hbs_schema`의 `StatusWord::ValueUnknownToThisVersion`에서 짓는다.
- **쪽 줄임.**
  - 가장 긴 id로 잰 줄이 넘으면 항목 수를 이진 탐색해 드는 가장 긴 앞부분을 남긴다.
  - `list_tests`는 테스트 하나를 한 항목으로 센다. 테스트가 없거나 읽지 못한 파일도 한 항목이다.

## gate 출력
```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\AIC-W\scope.txt base=e50fbfff34f40b9c2e3657c1c52c17acfe53be2f; 15 changed path(s)
[gate] Paths: 15 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 821 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1435 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Scans: 3217 files (3205 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 28 time(s)
[gate] Selection: owners of changed files [hbs_wire]; crate entries [hbs_control_mcp, hbs_assist]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Compiled sources: 1018 file(s) from 22 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 357 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
트리의 `NotInThisStage` 28개는 다른 크레이트의 골격이다. `hbs_wire`에는 없다. 이 gate는 커밋 앞의 작업 트리로 돌았고, 커밋은 그 트리 그대로다.

## 계약과 다른 점, 남은 것
- **`get_run`의 사실을 짓지 않았다.**
  - 3.1절의 `verdicts`(접은 기록의 판정별 수)에 꼴이 없다. 객체인지 목록인지, 멤버 이름이 무엇인지 적혀 있지 않다. 지시의 "추측 금지"대로 짓지 않았다.
  - `Facts`에 `GetRun` 갈래가 없으므로 조립(P)은 아직 `get_run`의 사실을 지을 수 없다.
- **칸이 그대로 말하지 않아 고른 읽기(확인 요청).**
  1. 늘 있는 목록 멤버의 "글"은 짝의 목록으로 읽었다: `get_diagnostics`의 `not_run`, `list_packs`의 `problems`. 빈 목록은 없음이다.
  2. 읽지 못한 테스트 파일은 `"tests":[]`와 `unreadable`로 쓴다.
  3. `list_benches`의 `unreadable`은 `list_profiles`와 같은 `{"path","reason"}`의 목록으로 읽었다.
  4. `get_record`의 `flags`는 머리의 철자 목록이다.
  5. `list_records`의 `started_utc`, `target`, `started_by`는 읽지 못한 기록에서 7절의 `Fact`(`unavailable`/`unknown`)를 받는다. `started_by`의 `null`은 모름에 쓰지 않는다.
  6. 진단의 `line`과 `column`은 1부터다.
  7. 증거의 `value`와 `unit`은 빈 글이 아닌 글 또는 `null`이다.
- **`list_records`·`get_record`의 줄임에 `truncated`가 없다.** 7절은 "그 쪽을 줄이고 `truncated`가 참"이라 적지만 두 칸에는 그 멤버가 없다. 칸을 따라 짧은 쪽과 그 `next_offset`으로 줄였다.
- **MCP 줄의 한도가 계약에 없다.** 사실은 6.3의 통로 줄 한도에 맞춘다. 그런데 서버의 도구 결과는 그 글을 이스케이프해 싣는다. 그래서 통로 줄이 한도 안이어도 `a<` 줄이 `hbs_rpc::MAX_LINE_BYTES`를 넘을 수 있다. 그때 서버가 어떻게 답할지는 계약에 없다.
- **통로 쪽의 일반 오류는 짓지 않았다.** -32602, -32601, -32011, -32013이 그것이다. `host.rs` 골격은 인사 뒤의 읽지 못한 줄을 `ChannelEnd::Protocol`로 끝낸다. 그 철자는 `wire-fields.txt`에 없으므로 필요하면 `knowledge::mcp::failure`로 쓸 수 있다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. `get_run`의 `verdicts` 꼴을 정해 주세요. 정해지면 `Facts::GetRun`을 더하는 일이 남는다.
   - 제안: 결과 패널의 판정별 수(`hbs_runs::verdict_counts_in`)와 같은 단위의 목록 `[{"verdict": 낱말, "count": n}]`.
   - 차례는 판정 축의 차례이고, 없는 판정은 쓰지 않는다.
2. 위 "고른 읽기" 1~7을 확인해 주세요.
3. `list_records`·`get_record`의 쪽 줄임에 `truncated`를 둘지 정해 주세요(7절과 칸의 차이).
4. 이스케이프 뒤 MCP 줄의 한도를 계약에 정해 주세요. 서버 꾸러미 M이 닿는다.
5. `wire-keys.txt` 정리: 이 꾸러미가 `hbs_wire` 안에서만 쓰는 새 키가 그 목록에 없다. 예: `spelling`, `unrecognized`, `already_open`, `interval_ns`, `truncated`, `found`, `arming`, `via`, `review`, `freshness`, `basis`, `not_run`, `end_states`, `total_tests`, `extends`, `devices`, `levels`, `capability`, `subject`, `documents`, `choices`, `supported`, `secret`, `pipe`. 막히지 않았고 정책은 고치지 않았다. 병합 뒤에 정해 주세요.

REPORT AIC-W 5b7e007f271d76d4424c3d64d3d1c94071d66827 gate=PASS
