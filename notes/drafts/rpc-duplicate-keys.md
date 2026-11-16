# 조사: `hbs_rpc`(접점 10)가 받은 JSON의 겹친 키를 어떻게 다루는가

- 작성: reviewer-hbstudio-1, 2026-11-17. 요청: manager-hbstudio(T026 판단용). 사실만 적었다. 고칠 방법과 권고는 쓰지 않았다.
- 기준: main 64c1aa2. `crates/hbs_rpc`의 마지막 변경은 1fa34fe(T020)다.
- 방법은 두 가지다.
  - 코드 읽기
  - review worktree의 임시 단위 시험 하나: `src/mcp/` 아래 자식 모듈로 두고, `Message::parse`와 `wire::{initialization, tool_page, tool_result, invalid_server_message}`를 직접 불렀다. 프로세스는 띄우지 않았다.
  - 시험은 출력만 찍었고 단정하지 않았다. 시험과 모듈 등록 줄은 지웠고, worktree는 clean이다.
- 비교 대상: T022 r1 F1(`hbs_hilbench`가 객체를 `BTreeMap`으로 읽어 겹친 키의 앞 값을 버림). 그 뒤 HC-196 ⑦이 생겼다. ⑦은 조회 응답에서 겹친 키를 형태 오류로 정한다.

## 1. 요약

1. `hbs_rpc`는 겹친 키를 오류로 보지 않는다. 겹친 키를 알리는 오류 종류도 사건도 없다. 어느 층에서든 **같은 이름의 마지막 값**만 보고 검사하고 분류한다.
2. 원문은 남는다.
   - `Message::raw()`는 받은 줄 그대로다. 모든 경우에 `raw() == 받은 줄`이었다.
   - 호출자에게 주는 **조각**(`field()`, `ServerInfo`의 접근자, `ToolList.tools`)은 다르다.
     - 겹친 키가 읽는 객체 바로 그 층에 있으면, 마지막 값의 조각만 준다. 앞 값은 그 접근자에서 사라지고 `raw()`(또는 `pages`, `ServerInfo.response`)에만 남는다.
     - 겹친 키가 조각 **안쪽**에 있으면 조각이 원문이라 둘 다 남는다. 이때 `hbs_rpc`가 검사한 값은 마지막 것이다.
3. 접점 문서는 Message 층만 말한다. `docs/interfaces/hbs_rpc.md` L29: "`fields()`는 키별 접근용이므로 중복 키를 포함한 원문을 조사할 때는 `raw()`를 사용한다."
   - 어느 값이 이기는지는 적혀 있지 않다.
   - MCP 검사 표(같은 문서의 "검증 범위, 오류와 사건")와 `ServerInfo`의 주석(`src/mcp/mod.rs:93`)에는 겹친 키에 대한 말이 없다.
4. 지금 `hbs_rpc`의 공개 표면을 쓰는 제품 코드는 없다(다른 크레이트에서 `hbs_rpc`의 Message·MCP 표면을 부르는 곳을 검색했고 0건이었다). 영향은 앞으로의 호출자(T027의 검사, ACP)에게 간다.

## 2. 어디서 그렇게 되는가

| 층 | 코드 | 읽는 방식 |
|---|---|---|
| JSON-RPC 메시지 | `src/protocol.rs:93-94` | `serde_json::from_str::<BTreeMap<String, Box<RawValue>>>`. 같은 이름은 마지막 값만 남는다(관찰). 앞 줄(L82-83)의 `Box<RawValue>` 검증은 JSON 문법만 본다 |
| 오류 객체 | `src/protocol.rs:137` | 같은 방식으로 `code`·`message`를 검사한다 |
| 메시지 분류 | `src/protocol.rs:95-105` 등 | `jsonrpc`, `id`, `method`, `result`/`error`의 있음을 위 map에서 본다 |
| 응답 짝짓기 | `src/rpc.rs:157-193` | `MessageKind::Response`의 `id`로 미완료 요청을 찾는다. 문자열 id가 아니면 L170의 `(None, false)`라서 `UnknownId` 사건이 된다 |
| MCP 결과 검사 | `src/mcp/wire.rs:153-155`(`Check::object`) | 같은 `BTreeMap` 읽기다. `result`, `capabilities`, `capabilities.tools`, `serverInfo`, 각 도구, `inputSchema`를 이것으로 읽는다 |
| 서버 요청 | `src/mcp/mod.rs:379`, `wire.rs:114` | `message.kind`의 `method`와 `field("params")`로 답과 형식 위반을 정한다 |

(같은 이름의 마지막 값이 이기는 것은 아래 관찰 결과다. serde_json 내부의 보장으로 확인한 것은 아니다.)

## 3. 관찰 결과

표의 "받은 것"은 시험에 넣은 줄의 핵심 부분이다. 모든 줄에서 `raw()`는 받은 줄과 같았다.

### 3.1 JSON-RPC 메시지(`Message::parse`)

| # | 받은 것 | 결과 | 호출자에게 가는 것 |
|---|---|---|---|
| J1 | `"id":"rpc:1","id":"rpc:2","result":{}` | 통과. `Response { id: "rpc:2" }` | 이 응답은 `rpc:2` 요청을 끝낸다(`rpc.rs` 짝짓기). `rpc:1`은 계속 기다린다 |
| J2 | `"id":"rpc:1","id":null,"result":{}` | 통과. `Response { id: Null }` | 짝짓기에서 `UnknownId` 사건(`rpc.rs:170`). `rpc:1`은 계속 기다린다 |
| J3 | `"jsonrpc":"1.0","jsonrpc":"2.0"` | 통과 | `field("jsonrpc")`는 `"2.0"` |
| J4 | `"jsonrpc":"2.0","jsonrpc":"1.0"` | `InvalidVersion` | 사건(Fault) |
| J5 | `"result":{"a":1},"result":{"b":2}` | 통과 | `field("result")`는 `{"b":2}`. `{"a":1}`은 `raw()`에만 |
| J6 | `"error":"bad","error":{"code":-1,"message":"m"}` | 통과. `is_error: true` | `field("error")`는 뒤의 객체 |
| J7 | J6의 순서를 뒤집음 | `InvalidResponse`("error must be object") | 사건 |
| J8 | `"error":{"code":"x","code":-1,"message":"m"}` | 통과 | `field("error")`는 겹친 `code`를 둘 다 가진 원문 조각 |
| J9 | J8의 `code` 순서를 뒤집음 | `InvalidResponse` | 사건 |
| J10 | `"id":7,"method":"other","method":"ping"` | 통과. `Request { method: "ping" }` | MCP 층은 `ping`으로 보고 `{}`로 답한다(`wire::server_reply`) |
| J11 | `"method":"ping","method":"other"` | 통과. `method: "other"` | `-32601`로 답한다 |
| J12 | `"method":"ping","params":[],"params":{}` | 통과 | `invalid_server_message`는 None(위반 아님). 순서를 뒤집으면 `"params"` 위반 |

### 3.2 initialize 결과(`wire::initialization`, `ServerInfo`)

| # | 받은 것(결과 객체 안) | 결과 | 호출자에게 가는 것 |
|---|---|---|---|
| I1 | `"protocolVersion":"2099-01-01","protocolVersion":"2025-11-25"` | 통과 | `protocol_version()`는 `2025-11-25` |
| I2 | 순서를 뒤집음 | `UnsupportedVersion 2099-01-01` | 오류에 전체 Message |
| I3 | `"capabilities":{"tools":{}},"capabilities":{}` | 통과. 도구 능력 없음 | `capabilities()`는 `{}`. 뒤의 나열·호출은 `ToolsUnavailable`이 된다. 앞의 `{"tools":{}}`는 `response.raw()`에만 |
| I4 | `"capabilities":{"tools":{"listChanged":"x"},"tools":{}}` | 통과(뒤의 `tools`만 검사) | `capabilities()`는 겹친 `tools`를 둘 다 가진 원문 |
| I5 | `"serverInfo":{"name":1,"name":"p","version":"1"}` | 통과 | `server_info()`는 둘 다 가진 원문 |
| I6 | `"instructions":"a","instructions":"b"` | 통과 | `instructions()`는 `"b"` |

### 3.3 tools/list 결과(`wire::tool_page`, `ToolList`)

| # | 받은 것 | 결과 | 호출자에게 가는 것 |
|---|---|---|---|
| L1 | `"tools":[{…"first"…}],"tools":[{…"second"…}]` | 통과 | `ToolList.tools`에는 `second`만 들어간다(`mod.rs:275`). `first`는 `pages`의 원문에만 |
| L2 | `"nextCursor":"c1","nextCursor":"c2"` | 통과 | 다음 요청의 cursor는 `c2`. 반복 cursor 검사도 `c2`로 한다 |
| L3 | 도구 하나에 `"name":"a","name":"hilbench_inspect_script"` | 통과 | 도구 조각은 이름 둘을 모두 가진 원문 |
| L4 | `"name":"hilbench_inspect_script","name":5` | `InvalidResult WrongType result.tools[0].name` | 목록 전체가 오류 |
| L5 | `"inputSchema":{"type":"array"},"inputSchema":{"type":"object"}` | 통과(뒤의 것만 검사) | 조각은 둘 다 가진 원문 |
| L6 | `inputSchema` 안에 `"properties":{"path":…},"properties":{}` | 통과 | 조각은 원문(둘 다) |
| L7 | `inputSchema` 안에 `"required":["path"],"required":["path","x"]` | 통과 | 조각은 원문(둘 다) |

### 3.4 tools/call 결과(`wire::tool_result`, `call_tool`이 주는 Message)

| # | 받은 것 | 결과 | 호출자에게 가는 것 |
|---|---|---|---|
| C1 | `"content":"x","content":[]` | 통과(뒤의 것만 검사) | `field("result")`는 둘 다 가진 원문 |
| C2 | `"isError":true,"isError":false` | 통과 | 같은 원문. 어느 값을 도구 실패로 볼지는 호출자의 해석에 달렸다 |
| C3 | `"isError":"x","isError":true` | 통과 | 같다 |
| C4 | `content`의 text 원소에 `"text":"a","text":"b"` | 통과(원소 안은 검사하지 않는다) | 원문 |
| C5 | `"structuredContent":1,"structuredContent":{}` | 통과(뒤의 것만 검사) | 원문 |
| C6 | 메시지 층에서 `"result":{"content":"bad"},"result":{"content":[]}` | 통과 | `field("result")`는 `{"content":[]}`. 앞 결과는 `raw()`에만 |

## 4. T022 r1 F1과 같은 종류인가

같은 점:
- 같은 방식(`BTreeMap`)으로 객체를 읽는다. 그래서 같은 이름의 앞 값을 보지 않고 마지막 값으로 검사하고 분류한다.
- 겹친 키가 정상 응답처럼 통과한다(J1, J3, J5, J6, J10, I1, I3, L1, C6 등).

다른 점:
- `hbs_rpc`는 원문을 함께 준다. `raw()`는 늘 원문이고, 접점 문서가 겹친 키는 `raw()`로 보라고 적는다(L29).
  - T022 r1 때의 `hbs_hilbench`는 "필드 접근은 serde_json의 map 읽기 결과를 따른다"고만 적었다(T022 r1 리뷰 F1).
- 다만 `ServerInfo`의 접근자와 `ToolList.tools`처럼 호출자가 원문 대신 쓰게 될 값에서는, 그 층에서 겹친 앞 값이 빠진다(I3, I6, L1, C6).
  - 이 접근자들의 문서는 "원문 조각"이라고만 하고, 어느 조각인지는 말하지 않는다.
- 응답 짝짓기와 서버 요청의 분류도 마지막 값을 따른다. 이것은 호출자가 원문을 다시 읽어도 바뀌지 않는 동작이다.
  - J1: 다른 요청이 끝난다.
  - J2: 기다리던 요청이 끝나지 않는다.
  - J10, J11: 어느 메서드로 답할지가 순서로 정해진다.

가정 대장과의 관계:
- HC-196 ⑦은 조회 응답의 객체(최상위와 행이 구조를 정한 안쪽)에만 적용된다.
- `assumed-inspect-shapes.patch`의 HC-208도 ⑦을 HC-207의 `text`에 실린 envelope에만 넓힌다.
- 그래서 다음은 지금 어느 행도 정하지 않는다.
  - JSON-RPC 메시지 자체(J1~J12)
  - MCP 결과 객체(`initialize` 결과, `tools/list` 결과와 도구 객체, `tools/call` 결과의 `content`·`isError`·`structuredContent`)
- 위의 C1~C3처럼 `tools/call` 결과에서 `content`나 `isError`가 겹치면, `hbs_rpc`는 통과시킨다. 그 뒤 T027의 해석이 무엇을 할지도 HC-207은 말하지 않는다. 이 패치는 내가 썼고, 이 빈칸은 이번 조사에서 알았다.
- 규격 쪽 참고: RFC 8259 §4는 객체의 이름이 "SHOULD be unique"이고, 겹치면 받는 쪽의 동작은 예측할 수 없다고 적는다. 기억으로 옮긴 것이라 원문과 대조하지 않았다. JSON-RPC 2.0과 MCP 규격에서는 겹친 키에 대한 문장을 확인하지 않았다.

## 5. 확인하지 못한 것

- 실제 프로세스를 거친 끝에서 끝까지의 동작(J1·J2의 짝짓기 결과)은 코드 읽기로 정했다. 시험은 `Message::parse`의 분류까지만 봤다.
- ACP 쪽(`hbs_agent`)에서 같은 Message를 쓸 때의 영향은 보지 않았다. `hbs_agent`는 지금 `hbs_rpc`의 Message 표면을 쓰지 않는다.
- serde_json이 이 동작(마지막 값)을 판(version)이 바뀌어도 보장하는지는 확인하지 않았다. 지금 lock의 판(1.0.154)에서 관찰한 것이다.
