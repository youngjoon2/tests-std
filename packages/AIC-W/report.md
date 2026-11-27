# AIC-W 보고 (수정 회차 1)
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-W | status: done
- branch: pkg/AIC-W | commit: 9eafc9f3fe7d448ed93a009d73cd381295113ee6 | gate: PASS
- 앞 보고: `report-r1.md`(커밋 5b7e007f271d76d4424c3d64d3d1c94071d66827).

## 변경 요약

### fix.md의 번호마다 한 일
- **W1, 고침.** `get_run`의 사실 짓기를 더했다.
  - 코드: `Facts::GetRun(Option<RunFacts>)`. 함께 더한 타입은 `RunFacts`, `RunSelection`, `Frame`, `PersonQuestion`, `PersonLineKind`, `TimeLeft`, `Halt`, `VerdictCount { verdict: Word, count: NonZeroU64 }`다.
  - 꼴: `verdicts`는 `[{"verdict": 낱말, "count": n}]`이고 차례는 받은 대로(판정 축의 차례)다.
  - 수 0은 `NonZeroU64`라 타입이 받지 않는다.
  - 기록이 없으면 `null`, 테스트가 없는 기록은 `[]`다.
  - 계약 59의 3.1절 `get_run` 칸에 같은 말을 적었다. `left.seconds`, `position`, `selection`의 뜻도 함께 적었다.
- **W2, 고침.** 고른 읽기 1~7을 계약 59에 적었다. 코드는 앞 회차에 이미 그 읽기였다.
  1. 3.1절 `get_diagnostics`의 `not_run`과 `list_packs`의 `problems`는 짝의 목록이다. 7절에 「글의 목록」을 더했다.
  2. 3.1절 `list_tests`: 읽지 못한 파일은 `"tests":[]`와 `unreadable`이다.
  3. 3.1절 `list_benches`: `unreadable`은 `{"path","reason"}`의 목록이다.
  4. 3.1절 `get_record`: `flags`는 머리의 철자 목록이다.
  5. 3.1절 `list_records`: 읽지 못한 기록의 `started_utc`, `target`, `started_by`는 7절의 `unavailable`/`unknown`이다. `started_by`의 `null`은 모름에 쓰지 않는다.
  6. 3.1절 `get_diagnostics`: `line`과 `column`은 1부터다.
  7. 3.1절 `get_record`: 증거의 `value`와 `unit`은 빈 글이 아닌 글 또는 `null`이다.
- **W3, 고침.** 7절의 「크기」를 다시 썼다.
  - 쪽으로 주는 결과(`list_records`, `get_record`)는 더 짧은 쪽과 그 `next_offset`으로 말하고 `truncated`가 없다.
  - 쪽이 없는 결과(`list_tests`, `get_diagnostics`)만 `truncated`로 말한다.
  - `list_tests`가 항목을 세는 법과 줄일 수 없는 결과를 쓰지 않는 것도 적었다.
  - 코드는 앞 회차에 이미 그 뜻이었다. `performed`의 문서를 맞췄다.
- **W4, 고침.**
  - 코드:
    - 상수 `MCP_LINE_BYTES`(`hbs_rpc::MAX_LINE_BYTES`의 수)와 `MCP_ID_BYTES` = 256을 더했다.
    - `check_mcp_id(id: &str) -> Result<(), ServerFault>`는 id의 JSON 글이 257바이트 이상이면 `RequestIdTooLong { bytes }`를 낸다.
    - `ServerFault::RequestIdTooLong`의 `fault()`는 -32600 `request_id_limit`과 `data.detail` "The request id is <n> bytes of JSON; the bound is 256 bytes"다. 서버(M)는 `knowledge::mcp::failure(None, …)`로 쓰고 답의 id는 `null`이다(계약 41의 `invalid_id`와 같은 꼴).
    - `performed`의 쪽 줄임이 두 줄을 함께 잰다. 앱의 통로 답 줄(가장 긴 `op:<n>`)과 서버의 MCP 답 줄(이스케이프된 `tool_result`, id 몫 256바이트)이다. 하나라도 넘으면 줄이고, 줄일 수 없으면 `LineTooLong`이다.
  - 계약: 6.5절에 「MCP 줄의 한도와 요청 id」, 6.6절의 오류 표에 -32600 행, 7절 「크기」에 두 줄의 한도를 적었다.
- **W5, 짓지 않음.** 통로 쪽의 일반 오류는 지시대로 짓지 않았다.

### 그 밖
- `docs/interfaces/hbs_control_mcp.md`: 상태 줄, 9절의 시험 줄, 10절의 표면 줄(`check_mcp_id`, `MCP_LINE_BYTES`, `MCP_ID_BYTES`, `Facts`는 서른다섯 동작 모두)을 맞췄다.
- `docs/interfaces/hbs_wire.md`의 「AI 조작」: `RequestIdTooLong`, `check_mcp_id`, 두 줄의 한도, W3, 칸의 읽기는 계약으로 옮겼다는 것, `get_run`의 타입, 시험.
- 시험 넷을 더했다. `operate`의 시험은 서른하나다.

## 수용 기준별 근거
1. **W1~W4가 계약과 코드에 같은 말로 있다.**
   - W1: 3.1절의 `get_run` 칸과 `facts.rs`의 `RunFacts`·`VerdictCount` 문서.
   - W2: 3.1절의 일곱 자리와 7절의 「글의 목록」.
   - W3: 7절의 「크기」와 `performed`의 문서.
   - W4: 6.5절, 6.6절의 표, 7절과 `MCP_ID_BYTES`·`MCP_LINE_BYTES`·`check_mcp_id`·`ServerFault::RequestIdTooLong`의 문서.
2. **`get_run`의 손 사례.** `facts::get_runs_facts_are_the_columns_members_in_order`가 손으로 쓴 바이트와 견준다.
   - 판정이 여럿인 실행: 위치 둘, 사람의 물음 `ask`와 남은 초, `started_by`.
   - 판정이 하나인 실행: 멈춤, `operator`의 `left`가 `unavailable`, `started_by` `null`.
   - 기록이 없는 실행: `verdicts`가 `null`.
   - 실행이 없음: `{"run":null}`.
   - 덧붙여 테스트가 없는 기록의 `"verdicts":[]`와, 틀이 없는 위치를 쓰지 않음을 본다.
   - `facts::the_facts_of_every_operation_are_the_columns_members_in_order`는 이제 서른다섯 행 모두를 센다.
3. **이스케이프가 많은 결과.** `bound::a_result_the_server_escapes_is_cut_to_fit_the_mcp_line`.
   - 테스트 제목이 따옴표·역빗금·제어 문자(U+0001)뿐인 `list_tests` 400개를 쓴다.
   - 줄인 결과에서 `truncated`가 참이다.
   - 256바이트 id로 `knowledge::mcp::success`가 쓴 MCP 답 줄이 `MCP_LINE_BYTES` 안이고, 통로 줄도 한도 안이다.
   - 통로 줄은 한도의 4/5 밑이다: 통로만 재는 맞춤이라면 훨씬 많이 남겼을 것이다.
   - 남긴 수만큼이면 줄이지 않고 하나 더면 줄인다.
   - 줄일 수 없으면 쓰지 않는다: `bound::a_result_whose_mcp_line_would_pass_its_bound_is_not_written`. 따옴표 10만 개의 `get_plan`은 통로 줄로는 맞지만 MCP 줄이 넘어 `LineTooLong`이다.
4. **id 한도.** `tools::a_tool_call_with_an_id_over_the_bound_is_refused_before_the_app`.
   - 256바이트 id(글, 수)는 받는다.
   - 257바이트 id는 `RequestIdTooLong { bytes: 257 }`이다.
   - `failure(None, fault())`가 손으로 쓴 줄과 같다: `{"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"request_id_limit","data":{"detail":"The request id is 257 bytes of JSON; the bound is 256 bytes"}}}`.
5. **gate.** 핵심 gate PASS(아래). 새 시험의 변이는 다음 표다.

| 시험 | 잡을 변이 |
|---|---|
| `facts::get_runs_facts_are_the_columns_members_in_order` | `verdicts`를 기록이 없는 실행에 `[]`로 쓰는 것, `left`의 `clock`을 빠뜨린 것 |
| `bound::a_result_the_server_escapes_is_cut_to_fit_the_mcp_line` | 통로 줄만 재는 맞춤 |
| `bound::a_result_whose_mcp_line_would_pass_its_bound_is_not_written` | MCP 줄을 재지 않고 통과시키는 `performed` |
| `tools::a_tool_call_with_an_id_over_the_bound_is_refused_before_the_app` | `>` 대신 `>=`인 한도, 따옴표를 빼고 잰 id, id를 되울리는 거부 |

`performed`의 MCP 줄 검사를 지운 변이로 `bound`의 새 시험 둘이 실패하는 것을 실제로 돌려 확인하고 되돌렸다.

## 설계 결정과 이유
- **MCP 줄은 계약 41의 `success`가 쓰는 꼴로 잰다.** `{"jsonrpc":"2.0","id":<id>,"result":<tool_result>}`, id 몫은 `MCP_ID_BYTES`다. 서버는 그 함수로 쓸 것이므로 시험도 실제 `knowledge::mcp::success`의 줄로 견준다. 두 줄 가운데 먼저 넘는 줄의 길이가 `LineTooLong`의 `bytes`다.
- **id의 길이는 받은 JSON 글 그대로 잰다.** 서버가 `RawValue`의 글을 되쓰기 때문이다.
- **거부의 꼴.**
  - 철자 `request_id_limit`은 계약 41의 `request_frame_limit`, `response_id_limit`과 같은 짓기다.
  - 원인의 글은 `data.detail`에 둔다(다른 `ServerFault`와 같은 자리).
  - 답의 id가 `null`인 까닭: JSON-RPC가 받지 않는 id에 그렇게 답하고(계약 41의 `invalid_id`), 긴 id를 되울리면 그 줄이 다시 한도에 닿을 수 있다.
- **`get_run`의 입력.** `verdicts`의 차례는 입력이 준 대로다. 판정 축은 `hbs_runs::verdict_counts_in`이 지은 순서이고 이 모듈은 이유가 붙은 낱말의 축 자리를 모른다. 수 0과 빈 위치는 타입이나 쓰기가 받지 않는다. `left`의 시계는 칸대로 `engine`이다.
- **정책 파일은 고치지 않았다.** 막히지 않았다.

## gate 출력
```
[gate] Paths: 15 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 821 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3217 files (3205 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 28 time(s)
[gate] Selection: owners of changed files [hbs_wire]; crate entries [hbs_control_mcp, hbs_assist]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1018 file(s) from 22 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 357 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
`NotInThisStage` 28개는 다른 크레이트의 골격이다. `hbs_wire`에는 없다. gate는 커밋 앞의 작업 트리로 돌았고, 커밋은 그 트리 그대로다.

## 계약과 다른 점, 남은 것
- **`left.seconds`는 남은 시간을 내린 정수 초로 적었다.** 판정 W1~W4가 정하지 않은 자리라 이 회차의 읽기다. 확인을 요청한다. 3.1절의 `get_run` 칸에 적었다.
- **`left`의 시계.** 계약은 `"clock":"engine"`이다. 그런데 모델(`hbs_runs::PersonWait::left`)은 엔진의 한도를 모델의 실제 시계로 잰다. 이 꾸러미는 칸대로 썼다. 조립(P)이 채울 때 볼 자리다.
- **M이 할 일.** MCP id가 256바이트를 넘는 `tools/call`의 실제 거부는 서버 꾸러미 M의 몫이다(판정대로). 이 꾸러미는 상수와 짝만 두었다.
- W5는 짓지 않았다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. `left.seconds`의 "내린 정수 초" 읽기를 확인해 주세요.
2. `left`의 시계 이름(`engine`)과 모델이 실제 시간으로 재는 것 사이의 뜻을 P 앞에 확인해 주세요. 계약을 고칠 일인지는 주도 세션이 정할 것이다.

REPORT AIC-W 9eafc9f3fe7d448ed93a009d73cd381295113ee6 gate=PASS
