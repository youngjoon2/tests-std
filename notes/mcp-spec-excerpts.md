# MCP 규격 발췌 (T020용)

- 작성: reviewer-hbstudio-2, 2026-11-17. 모든 문장은 이 날짜에 아래 URL에서 읽었다.
- 목적: 개발자와 리뷰어가 같은 문장을 보게 한다. T020이 기대는 규범 문장과 메시지 모양만 옮겼다. 규격 전체가 아니다.
- 원문(영문)은 그대로다. 굵은 글씨 표기(`**MUST**`)만 뺐다. 한국어 줄은 발췌한 사람의 설명이다.
- 개정 목록: `https://modelcontextprotocol.io/llms.txt`에 2024-11-05, 2025-03-26, 2025-06-18, 2025-11-25, 2026-07-28, draft가 있다.
  - 현재 개정은 2026-07-28이다(`https://modelcontextprotocol.io/specification/versioning`: "The current protocol version is 2026-07-28.").
- 이 저장소의 결정(T020 지시서): 내는 개정은 2025-11-25이다. `initialize` 절차를 쓰는 계열만 다룬다.

## 1. 2025-11-25 (내는 개정)

### 1.1 기본 메시지 — https://modelcontextprotocol.io/specification/2025-11-25/basic/index

- "All implementations MUST support the base protocol and lifecycle management components."
- "All messages between MCP clients and servers MUST follow the JSON-RPC 2.0 specification."
- 요청
  - "Requests MUST include a string or integer ID."
  - "Unlike base JSON-RPC, the ID MUST NOT be `null`."
  - "The request ID MUST NOT have been previously used by the requestor within the same session."
- 응답
  - "Result responses MUST include the same ID as the request they correspond to."
  - "Result responses MUST include a `result` field."
  - "Error responses MUST include an `error` field with a `code` and `message`."
  - "Error codes MUST be integers."
- 알림
  - "The receiver MUST NOT send a response."
  - "Notifications MUST NOT include an ID."
- JSON Schema 사용 절(이 개정에서 새로 있다. 2025-06-18의 같은 페이지에는 없다)
  - "Clients and servers MUST support JSON Schema 2020-12 for schemas without an explicit `$schema` field"
  - "Clients and servers MUST validate schemas according to their declared or default dialect. They MUST handle unsupported dialects gracefully by returning an appropriate error indicating the dialect is not supported."
  - 발췌한 사람의 메모: T020의 MCP 층은 스키마로 아무것도 검사하지 않고 `inputSchema`, `outputSchema`를 원문 그대로 넘긴다. 이 MUST를 "검사할 때는 선언한 방언으로 검사한다"로 읽으면 해당하는 동작이 없다. "클라이언트는 스키마를 검사해야 한다"로 읽으면 부딪힌다. 어느 쪽으로 읽을지는 T020 지시서의 "매니저가 정해야 하는 것"에 올렸다.

### 1.2 수명 — https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle

- "The initialization phase MUST be the first interaction between client and server."
- "The client MUST initiate this phase by sending an `initialize` request containing: Protocol version supported / Client capabilities / Client implementation information"
- "The server MUST respond with its own capabilities and information"
- "After successful initialization, the client MUST send an `initialized` notification to indicate it is ready to begin normal operations"
  - 메시지: `{"jsonrpc": "2.0", "method": "notifications/initialized"}`
- 초기화 전
  - "The client SHOULD NOT send requests other than pings before the server has responded to the `initialize` request."
  - "The server SHOULD NOT send requests other than pings and logging before receiving the `initialized` notification."
- 개정 맞추기
  - "In the `initialize` request, the client MUST send a protocol version it supports. This SHOULD be the latest version supported by the client."
  - "If the server supports the requested protocol version, it MUST respond with the same version. Otherwise, the server MUST respond with another protocol version it supports. This SHOULD be the latest version supported by the server."
  - "If the client does not support the version in the server's response, it SHOULD disconnect."
- 운영: "Both parties MUST: Respect the negotiated protocol version / Only use capabilities that were successfully negotiated"
- stdio 종료: "the client SHOULD initiate shutdown by: 1. First, closing the input stream to the child process (the server) 2. Waiting for the server to exit, or sending `SIGTERM` if the server does not exit within a reasonable time 3. Sending `SIGKILL` if the server does not exit within a reasonable time after `SIGTERM`"
- 타임아웃: "Implementations SHOULD establish timeouts for all sent requests, to prevent hung connections and resource exhaustion. When the request has not received a success or error response within the timeout period, the sender SHOULD issue a cancellation notification for that request and stop waiting for a response."
- 초기화 오류의 예시(같은 페이지 "Error Handling"). 규칙은 위의 "MUST respond with another protocol version"이지만 예시는 오류다.
  ```json
  {"jsonrpc": "2.0", "id": 1, "error": {"code": -32602, "message": "Unsupported protocol version", "data": {"supported": ["2024-11-05"], "requested": "1.0.0"}}}
  ```
- `initialize` 요청 예시의 모양: `params`에 `protocolVersion`, `capabilities`, `clientInfo`(`name`, `version` 등)
- 결과 예시의 모양: `result`에 `protocolVersion`, `capabilities`, `serverInfo`, `instructions`(선택)

### 1.3 stdio 전송 — https://modelcontextprotocol.io/specification/2025-11-25/basic/transports

- "JSON-RPC messages MUST be UTF-8 encoded."
- "Clients SHOULD support stdio whenever possible."
- "Messages are individual JSON-RPC requests, notifications, or responses."
- "Messages are delimited by newlines, and MUST NOT contain embedded newlines."
- "The server MAY write UTF-8 strings to its standard error (`stderr`) for any logging purposes including informational, debug, and error messages."
- "The client MAY capture, forward, or ignore the server's `stderr` output and SHOULD NOT assume `stderr` output indicates error conditions."
- "The server MUST NOT write anything to its `stdout` that is not a valid MCP message."
- "The client MUST NOT write anything to the server's `stdin` that is not a valid MCP message."

### 1.4 ping — https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/ping

- "Either the client or server can initiate a ping by sending a `ping` request."
- "The receiver MUST respond promptly with an empty response"
  - 메시지: 요청 `{"jsonrpc": "2.0", "id": "123", "method": "ping"}` → 응답 `{"jsonrpc": "2.0", "id": "123", "result": {}}`
- 이 저장소와 부딪히는 권고: "If no response is received within a reasonable timeout period, the sender MAY: Consider the connection stale / Terminate the connection / Attempt reconnection procedures", "Implementations SHOULD periodically issue pings to detect connection health"

### 1.5 도구 — https://modelcontextprotocol.io/specification/2025-11-25/server/tools

- "Servers that support tools MUST declare the `tools` capability"
- 나열
  - 요청: `{"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {"cursor": "optional-cursor-value"}}`
  - 응답: `result`에 `tools`(배열)와 `nextCursor`
  - 페이지는 `…/2025-11-25/server/utilities/pagination`(발췌한 사람은 읽지 않았다)
- 호출
  - 요청: `{"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "get_weather", "arguments": {"location": "New York"}}}`
  - 응답: `result`에 `content`(배열)와 `isError`
- Tool
  - "`inputSchema`: JSON Schema defining expected parameters … MUST be a valid JSON Schema object (not `null`)"
  - "For trust & safety and security, clients MUST consider tool annotations to be untrusted unless they come from trusted servers."
- 구조화 결과
  - "Structured content is returned as a JSON object in the `structuredContent` field of a result."
  - "For backwards compatibility, a tool that returns structured content SHOULD also return the serialized JSON in a TextContent block."
  - 출력 스키마: "Clients SHOULD validate structured results against this schema."
- 오류 두 가지
  - "Protocol Errors: Standard JSON-RPC errors for issues like: Unknown tools / Malformed requests … / Server errors"
  - "Tool Execution Errors: Reported in tool results with `isError: true`"
- 이 저장소와 부딪히는 권고: 보안 절의 "Clients SHOULD: … Implement timeouts for tool calls"

### 1.6 스키마 요약 — https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2025-11-25/schema.ts

**원문이 아니라 요약이다.** 조회 도구가 원문 전체를 옮겨 주지 않았다. 구현은 schema.ts를 직접 읽어 확인한다. `?`는 선택이다.

| 타입 | 필드 |
|---|---|
| InitializeRequest params | `protocolVersion`, `capabilities`, `clientInfo`, `_meta?` |
| InitializeResult | `protocolVersion`, `capabilities`, `serverInfo`, `instructions?`, `_meta?` |
| Implementation | `name`, `version`, `title?`, `icons?`, `description?`, `websiteUrl?` |
| ListToolsResult | `tools`, `nextCursor?`, `_meta?` |
| Tool | `name`, `inputSchema`(`type: "object"`), `title?`, `icons?`, `description?`, `execution?`, `outputSchema?`, `annotations?`, `_meta?` |
| CallToolRequest params | `name`, `arguments?`, `task?`, `_meta?` |
| CallToolResult | `content`, `structuredContent?`, `isError?`, `_meta?` |
| JSONRPCMessage | `JSONRPCRequest \| JSONRPCNotification \| JSONRPCResponse`(batch 없음) |
| LATEST_PROTOCOL_VERSION | `"2025-11-25"` |

## 2. 이전 개정 셋

T020의 MCP 층이 쓰는 것은 셋이다: 초기화(`initialize` + `notifications/initialized`), 도구 나열(`tools/list`), 도구 호출(`tools/call`). 이 셋을 2025-11-25와 견주었다. 그리고 그 개정이 클라이언트에 요구하는 MUST 가운데 이 층에 닿는 것을 적었다.

출처
- lifecycle: `…/specification/<개정>/basic/lifecycle`
- 기본 메시지: `…/<개정>/basic/index`
- stdio: `…/<개정>/basic/transports`
- 도구: `…/<개정>/server/tools`
- 변경 기록: `…/<개정>/changelog`
- 스키마 요약: `…/schema/<개정>/schema.ts`(요약이다)

| 개정 | 세 조작이 2025-11-25와 다른 점 | 클라이언트가 반드시 받아야 하거나 지켜야 하는 것 | 판단 |
|---|---|---|---|
| 2025-06-18 | 초기화의 모양이 같다(lifecycle의 예시와 개정 맞추기 문장이 같다). Tool에 `icons`, `execution`이 없다. 결과의 `content`는 필수이고 `structuredContent`, `isError`는 선택이다(스키마 요약). JSON Schema 사용 절이 없다 | 변경 기록: "Remove support for JSON-RPC batching", "Change SHOULD to MUST in Lifecycle Operation". `ping`에 답하기(같은 문장). "clients MUST consider tool annotations to be untrusted" | **받아들임.** batch가 없고, 세 조작의 메시지가 같다. 이 층이 보내는 필드(빈 `capabilities`, `clientInfo`의 `name`·`version`, `tools/call`의 `name`·`arguments`)는 이 개정의 스키마에도 있다 |
| 2025-03-26 | 초기화의 모양이 같다. 단, "The initialize request MUST NOT be part of a JSON-RPC batch". Tool은 `name`, `inputSchema`, `description?`, `annotations?`. 결과 `content`에 audio가 더해졌다 | basic/index: **"MCP implementations MAY support sending JSON-RPC batches, but MUST support receiving JSON-RPC batches."** 스키마 요약: JSONRPCMessage에 `JSONRPCBatchRequest`, `JSONRPCBatchResponse`가 있다 | **뺌.** 접점 10(T014 확정)은 배열 메시지를 `BatchUnsupported`로 처리한다. 그래서 이 개정의 "MUST support receiving JSON-RPC batches"를 지키지 못한다. 넣으려면 접점 10의 동작을 바꾸는 별도 작업이 필요하다 |
| 2024-11-05 | 초기화의 모양이 같다. `clientInfo`는 `name`, `version`(스키마 요약). 운영 절은 "Both parties SHOULD: Respect the negotiated protocol version …"(MUST가 아니다). Tool은 `name`, `inputSchema`, `description?`. 결과는 `content`(text, image, resource), `isError?`(스키마 요약: 없으면 false로 본다) | `ping`: "The receiver MUST respond promptly with an empty response"(`…/2024-11-05/basic/utilities/ping`). 기본 메시지 페이지에 batch 문장이 없고, 스키마 요약의 JSONRPCMessage에 batch가 없다. 변경 기록(2025-03-26)이 batch를 그때 "Added"라고 적었다. stdio: "Messages are delimited by newlines, and MUST NOT contain embedded newlines." 이 개정의 stdio 절에는 UTF-8 문장이 없다 | **받아들임.** 세 조작의 메시지가 같고, 클라이언트 MUST를 이 층이 지킬 수 있다. UTF-8이 아닌 줄은 접점 10이 이미 구분되는 사건으로 올린다 |

- 받아들이는 개정 목록: 2025-11-25(내는 개정), 2025-06-18, 2024-11-05
- 목록 밖: 2025-03-26(위 이유), 2026-07-28(아래 3절), 그 밖의 모든 문자열
- 스키마 요약의 "`isError`가 없으면 false로 본다"
  - MCP 층은 없는 것을 false로 바꾸지 않고 원문대로 넘긴다.
  - 그 기본값의 해석은 `hbs_hilbench`의 일이다. 출처를 함께 적는다.

## 3. 2026-07-28 (배경. 이번에 다루지 않는다)

- 변경 기록(`…/2026-07-28/changelog`): "Make MCP stateless: remove the `initialize`/`notifications/initialized` handshake. Every request now carries its protocol version and client capabilities in `_meta` …"
- 호환표(`…/2026-07-28/basic/versioning`): "Legacy | Modern | Fails. stdio: the server rejects `initialize` with a JSON-RPC error; the exact code is implementation-defined (`initialize` is an unknown method and the request also lacks the required `_meta` fields)."
- 같은 페이지: "A server that supports only modern versions SHOULD name the protocol versions it supports in any error it returns to an `initialize` request, on any transport: legacy clients have no fall-forward mechanism, and this message may be the only diagnostic they can surface to users."
- 같은 호환표: "Legacy | Dual-era | Works. The server answers `initialize` and serves the client according to the negotiated legacy revision."
- 이 저장소와 부딪히는 권고(`…/2026-07-28/basic/transports/stdio`): "If the server process exits unexpectedly, the client SHOULD restart it." "If the server does not exit within a reasonable time, forcibly terminating the process …"

## 4. 읽지 않은 것과 원문이 아닌 것

- 각 개정의 pagination 페이지, cancellation 페이지, schema.ts 원문 전체. 1.6절과 2절의 스키마 내용은 요약이다.
- 2025-03-26과 2024-11-05의 tools 페이지는 2024-11-05만 읽었다. 2025-03-26은 스키마 요약과 변경 기록으로 판단했다.
- 규격 문서는 고쳐질 수 있다. Current 개정은 "may continue to receive backwards compatible changes"다(versioning). 공식 페이지를 직접 읽을 수 있으면 그것이 이 발췌보다 우선한다.
