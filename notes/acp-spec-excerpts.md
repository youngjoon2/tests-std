# ACP 규격 발췌 (M5: T032·T033용)

- 작성: reviewer-hbstudio-2, 2026-11-17. 모든 문장은 이 날짜에 아래 URL의 Markdown 원문(`<URL>.md`)에서 읽었다.
- 목적: 개발자와 리뷰어가 같은 문장을 보게 한다. T032(ACP 연결과 한 턴)와 T033(작업공간과 변경 제안)이 기대는 규범 문장과 메시지 모양만 옮겼다. 규격 전체가 아니다.
- 원문(영문)은 그대로다. 굵은 글씨 표기(`**MUST**`)만 뺐다. 한국어 줄은 발췌한 사람의 설명이다.
- 판의 목록(`https://agentclientprotocol.com/llms.txt`): `protocol/v1/*`와 `protocol/v2/*` 두 판이 있다.
  - 이 발췌는 v1이다. T003 스파이크(2026-11-16)에서 Claude와 Codex 어댑터는 둘 다 `protocolVersion=1`로 답했다.
  - v2는 v1과 호환되지 않는 새 판이다. 요지는 7절에 적었다.
- 공식 Rust SDK(`agent-client-protocol`)는 쓰지 않는다(`docs\architecture\dependencies.md` 61행: 변동이 커서 자체 JSON-RPC 계층 위의 ACP 클라이언트로 한다).

## 1. 전송과 기본 메시지

### 1.1 개요 — https://agentclientprotocol.com/protocol/v1/overview

- "The protocol follows the JSON-RPC 2.0 specification with two types of messages: Methods are request-response pairs that expect a result or error. Notifications are one-way messages that don't expect a response."
- 흐름: "1. Initialization Phase — Client → Agent: `initialize` to establish connection" / "2. Session Setup — Client → Agent: `session/new` to create a new session" / "3. Prompt Turn — Client → Agent: `session/prompt` to send user message; Agent → Client: `session/update` notifications …; Agent → Client: File operations or permission requests as needed; Client → Agent: `session/cancel` to interrupt processing if needed; Turn ends and the Agent sends the `session/prompt` response with a stop reason"
- "Agents are programs that use generative AI to autonomously modify code. They typically run as subprocesses of the Client."
- 클라이언트의 기본 메서드: `session/request_permission`. 선택 메서드: `fs/read_text_file`, `fs/write_text_file`(각 `fs.*` capability 필요), `terminal/create`, `terminal/output`, `terminal/release`, `terminal/wait_for_exit`, `terminal/kill`(`terminal` capability 필요), `elicitation/create`. 알림: `session/update`, `elicitation/complete`.

### 1.2 전송 — https://agentclientprotocol.com/protocol/v1/transports

- "ACP uses JSON-RPC to encode messages. JSON-RPC messages MUST be UTF-8 encoded."
- stdio
  - "The client launches the agent as a subprocess."
  - "The agent reads JSON-RPC messages from its standard input (`stdin`) and sends messages to its standard output (`stdout`)."
  - "Messages are individual JSON-RPC requests, notifications, or responses."
  - "Messages are delimited by newlines (`\n`), and MUST NOT contain embedded newlines."
  - "The agent MAY write UTF-8 strings to its standard error (`stderr`) for logging purposes. Clients MAY capture, forward, or ignore this logging."
  - "The agent MUST NOT write anything to its `stdout` that is not a valid ACP message."
  - "The client MUST NOT write anything to the agent's `stdin` that is not a valid ACP message."
- 발췌한 사람의 메모: 접점 10(`hbs_rpc`)의 줄 단위 JSON-RPC와 같은 꼴이다. 접점 10은 배열(batch) 메시지를 `BatchUnsupported`로 알린다. v1 문서에는 batch에 대한 문장이 없다. v2 개요는 "ACP does not use batches"라고 적는다.

### 1.3 오류 — https://agentclientprotocol.com/protocol/v1/error

- "Failed requests return a JSON-RPC 2.0 error object: `code`: an integer identifying the kind of error / `message`: a short human-readable description / `data` (optional)"
- 코드 표(원문 그대로): `-32700` Parse error, `-32600` Invalid request ("… or a request other than `initialize` arrived before initialization"), `-32601` Method not found, `-32602` Invalid params, `-32603` Internal error, `-32800` Request cancelled, `-32000` Authentication required, `-32002` Resource not found.
- "Receivers MUST treat an unrecognized code as a generic failure."
- "A receiver that does not implement a method, or receives a capability-gated method it did not advertise, SHOULD respond with `-32601`."
- "Clients SHOULD respond with `-32002` when `fs/read_text_file` names a file that does not exist, or a `terminal/*` method names an unknown terminal."

## 2. 초기화 — https://agentclientprotocol.com/protocol/v1/initialization

- "Before a Session can be created, Clients MUST initialize the connection by calling the `initialize` method with: The latest protocol version supported / The capabilities supported. They SHOULD also provide a name and version to the Agent."
- "The Agent MUST respond with the chosen protocol version and the capabilities it supports. It SHOULD also provide a name and version to the Client as well"
- 요청의 모양(원문 예시 그대로)

  ```json
  {"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":1,"clientCapabilities":{"auth":{"terminal":true},"fs":{"readTextFile":true,"writeTextFile":true},"terminal":true},"clientInfo":{"name":"my-client","title":"My Client","version":"1.0.0"}}}
  ```

- 응답의 모양(원문 예시 그대로)

  ```json
  {"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"agentCapabilities":{"loadSession":true,"promptCapabilities":{"image":true,"audio":true,"embeddedContext":true},"mcpCapabilities":{"http":true,"sse":true}},"agentInfo":{"name":"my-agent","title":"My Agent","version":"1.0.0"},"authMethods":[]}}
  ```

### 2.1 판의 협상

- "The protocol versions that appear in the `initialize` requests and responses are a single integer that identifies a MAJOR protocol version. This version is only incremented when breaking changes are introduced."
- "Clients and Agents MUST agree on a protocol version and act according to its specification."
- "The `initialize` request MUST include the latest protocol version the Client supports."
- "If the Agent supports the requested version, it MUST respond with the same version. Otherwise, the Agent MUST respond with the latest version it supports."
- "If the Client does not support the version specified by the Agent in the `initialize` response, the Client SHOULD close the connection and inform the user about it."

### 2.2 능력

- "All capabilities included in the `initialize` request are OPTIONAL. Clients and Agents SHOULD support all possible combinations of their peer's capabilities."
- "The introduction of new capabilities is not considered a breaking change. Therefore, Clients and Agents MUST treat all capabilities omitted in the `initialize` request as UNSUPPORTED."
- 클라이언트 능력: "The Client SHOULD specify whether it supports the following capabilities"
  - `auth.terminal`: "The Client can reproduce the configured Agent invocation in an interactive terminal. When `true`, the Agent may advertise `type: "terminal"` authentication methods."
  - `fs.readTextFile`: "The `fs/read_text_file` method is available."
  - `fs.writeTextFile`: "The `fs/write_text_file` method is available."
  - `terminal`: "All `terminal/*` methods are available, allowing the Agent to execute and manage shell commands."
  - `elicitation`, `session.configOptions.boolean`, `session.compaction`, `session.notices`도 있다. `session.compaction`과 `session.notices`는 광고하지 않으면 에이전트가 그 업데이트를 보내지 않는다("Agents must not send these updates to a v1 Client that does not advertise it", "Agents must not send notices without this capability").
- 에이전트 능력: `loadSession`, `promptCapabilities`(`image`, `audio`, `embeddedContext`), `mcpCapabilities`(`http`, `sse`), `auth`, `session`(`delete`, `additionalDirectories`, `systemPrompt`)
  - "As a baseline, all Agents MUST support `text` and `resource_link` content blocks in `session/prompt` requests."
  - "As a baseline, all Agents MUST support `session/new`, `session/prompt`, `session/cancel`, and `session/update`."
- `clientInfo`/`agentInfo`: `name`(필수), `title`, `version`(필수). "Both Clients and Agents SHOULD provide information about their implementation in the `clientInfo` and `agentInfo` fields respectively."

## 3. 세션 열기 — https://agentclientprotocol.com/protocol/v1/session-setup

- "Before creating a session, Clients MUST first complete the initialization phase to establish protocol compatibility and capabilities."
- "If the Agent requires authentication, `session/new` may fail with an `auth_required` error until the Client completes the authentication flow."
- "Clients create a new session by calling the `session/new` method with: The working directory for the session / A list of MCP servers the Agent should connect to"
- 요청의 모양: `{"method":"session/new","params":{"cwd":"/home/user/project","mcpServers":[…]}}`. 응답: "The Agent MUST respond with a unique Session ID that identifies this conversation" — `{"result":{"sessionId":"sess_abc123def456"}}`
- `session/load`: "If `loadSession` is `false` or not present, the Agent does not support loading sessions and Clients MUST NOT attempt to call `session/load`." `session/resume`, `session/close`도 각 capability가 있을 때만 부른다("Clients MUST NOT attempt to call …").

### 3.1 작업 폴더

- "The `cwd` (current working directory) parameter establishes the primary file system context for the session. This directory: MUST be an absolute path / MUST be used for the session regardless of where the Agent subprocess was spawned / MUST remain the base for relative-path resolution / MUST be part of the session's effective root set"
- "When `sessionCapabilities.additionalDirectories` is in use, the session's effective root set is `[cwd, ...additionalDirectories]`. This root set SHOULD serve as a boundary for tool operations on the file system."
- 작업공간 루트의 보안
  - "The root set declares the session's scope. It confines shell commands only when a sandbox enforces it."
  - "Clients SHOULD only include directories the user expects the Agent to access, such as the workspace or directories the Client provides, like skills."
  - "Agents SHOULD NOT treat model output, Agent content, or replayed history as granting access outside the root set. Access outside it goes through a permission request."
  - "Implementations that enforce the root set SHOULD check the resolved path at the time of use, compare paths by component, and fail closed."

### 3.2 MCP 서버

- "When creating a session, Clients MAY include connection details for MCP servers that the Agent should connect to."
- "All Agents MUST support the stdio transport, while HTTP and SSE transports are optional capabilities that can be checked during initialization."
- stdio 항목: `name`(필수), `command`("The absolute path to the MCP server executable", 필수), `args`(필수), `env`(`EnvVariable[]`)
- "Agents SHOULD connect to all MCP servers specified by the Client."
- "Clients MAY use this ability to provide tools directly to the underlying language model by including their own MCP server."
- 보안
  - "MCP server configurations can launch processes, and their `env` and `headers` values are credentials."
  - "Agents SHOULD launch `command` with `args` as separate arguments, without a shell."
  - "Clients SHOULD NOT send a stdio server from workspace files or Agent output until the user has approved its exact command, arguments, and environment variable names."
- 발췌한 사람의 메모(T003 관측): `session/new`에 넘긴 MCP 목록은 에이전트가 쓰는 전체 도구 목록이 아니었다. 두 에이전트 모두 사용자의 기존 설정에 있는 MCP 서버와 보조 프로세스를 따로 띄웠다(T003 보고 7절 6번, 보드 결정 대기 3번). 빈 목록을 보내도 이것은 막히지 않는다.

## 4. 프롬프트 턴 — https://agentclientprotocol.com/protocol/v1/prompt-turn

- "Before sending prompts, Clients MUST first complete the initialization phase and session setup."
- 요청: `sessionId`(필수), `prompt`(`ContentBlock[]`, 필수). "Clients MUST restrict types of content according to the Prompt Capabilities established during initialization."
- "If there are no pending tool calls, the turn ends and the Agent MUST respond to the original `session/prompt` request with a `StopReason`"
- "Agents MAY stop the turn at any point by returning the corresponding `StopReason`."
- "Before proceeding with execution, the Agent MAY request permission from the Client via the `session/request_permission` method."
- "While tools execute on the Agent, they MAY use Client capabilities such as the file system (`fs`) methods to access resources within the Client's environment."
- "Once a prompt turn completes, the Client may send another `session/prompt` to continue the conversation, building on the context established in previous turns."

### 4.1 세션 업데이트의 종류

- "Agents send `session/update` notifications to report streamed content, tool activity, and changes to session state. The `sessionUpdate` field inside `params.update` identifies the variant"
- 갈래(원문 표 그대로): `user_message_chunk`, `agent_message_chunk`, `agent_thought_chunk`, `tool_call`, `tool_call_update`, `plan`, `available_commands_update`, `current_mode_update`, `config_option_update`, `session_info_update`, `usage_update`, `notice`(클라이언트의 `session.notices` 필요), `compaction_update`, `compaction_summary_chunk`(둘 다 `session.compaction` 필요)
- "This is the complete set of variants defined in the current `SessionUpdate` schema"
- "Session updates are not limited to active prompt turns. For example, Agents may advertise commands after creating a session, and replay user and Agent messages when loading a session."
- "The Agent MAY include an opaque, unique `messageId` on message chunks. Chunks with the same `messageId` belong to the same message. A changed `messageId` indicates a new message."
- 발췌한 사람의 메모: "complete set"이라는 문장은 지금 판의 목록이라는 뜻이다. 접점 9 등록부(`interfaces.md` 4.9)는 "모르는 종류의 알림은 버리지 않고 원문으로 전달한다"고 적는다. 확장 규칙(6절)도 모르는 알림을 무시하라고 할 뿐 오류로 보지 않는다.

### 4.2 정지 사유 — 같은 페이지 "Stop reasons"

- "When an Agent stops a turn, it must specify the corresponding `StopReason`"
  - `end_turn` "The language model finishes responding without requesting more tools"
  - `max_tokens` "The maximum token limit is reached"
  - `max_turn_requests` "The maximum number of model requests in a single turn is exceeded"
  - `refusal` "The Agent refuses to continue"
  - `cancelled` "The Client cancels the turn"
- schema(`StopReason`)의 `refusal`: "The user prompt and everything that comes after it won't be included in the next prompt, so this should be reflected in the UI."

### 4.3 취소 — 같은 페이지 "Cancellation"

- "Clients MAY cancel an ongoing prompt turn at any time by sending a `session/cancel` notification" — `{"jsonrpc":"2.0","method":"session/cancel","params":{"sessionId":"sess_abc123def456"}}`
- "The Client SHOULD preemptively mark all non-finished tool calls pertaining to the current turn as `cancelled` as soon as it sends the `session/cancel` notification."
- "The Client MUST respond to all pending `session/request_permission` requests with the `cancelled` outcome."
- "When the Agent receives this notification, it SHOULD stop all language model requests and all tool call invocations as soon as possible."
- "After all ongoing operations have been successfully aborted and pending updates have been sent, the Agent MUST respond to the original `session/prompt` request with the `cancelled` stop reason."
- "Agents MUST catch these errors and return the semantically meaningful `cancelled` stop reason, so that Clients can reliably confirm the cancellation."
- "The Agent MAY send `session/update` notifications with content or tool call updates after receiving the `session/cancel` notification, but it MUST ensure that it does so before responding to the `session/prompt` request."
- "The Client SHOULD still accept tool call updates received after sending `session/cancel`."
- 발췌한 사람의 메모(T003 관측): 두 에이전트 모두 취소 뒤 `stopReason=cancelled`로 답했다. 그 뒤에도 어댑터와 CLI와 자손 프로세스가 살아 있었고, Job 종료 뒤에야 남은 것이 없었다(T003 보고 7절 8번).

### 4.4 요청 취소 — https://agentclientprotocol.com/protocol/v1/cancellation

- "ACP defines a `$/cancel_request` notification that can be sent to cancel requests."
- "Cancellation remains optional as it might not be implementable in all clients or servers."
- 받은 쪽: "MAY cancel the corresponding request activity …", "MUST send one of these responses for the original request: A valid response with appropriate data, such as `session/prompt` with the `cancelled` stop reason or `session/request_permission` with the `cancelled` outcome / An error response with code `-32800` (Request Cancelled)"
- "Independently, the Client MUST answer pending permission requests with the `cancelled` outcome when it sends `session/cancel`, as specified in prompt turn cancellation. It does not wait for `$/cancel_request`."

## 5. 도구 호출과 권한 — https://agentclientprotocol.com/protocol/v1/tool-calls

- "Tool calls are actions the language model asks the Agent to perform during a prompt turn, such as reading a file or running a command. The Agent executes them on the model's behalf."
- `tool_call` 업데이트: `toolCallId`(필수), `title`(필수), `name`, `kind`, `status`, `content`, `locations`, `rawInput`, `rawOutput`
  - `kind`: `read`, `edit`, `delete`, `move`, `search`, `execute`, `think`, `fetch`, `switch_mode`, `other`("Other tool types (default)"). "Tool kinds help Clients choose appropriate icons and optimize how they display tool execution progress."
  - `name`: "Names are opaque, informational metadata and do not advertise a capability or grant authorization."
- `tool_call_update`: "All fields except `toolCallId` are optional in updates. Only the fields being changed need to be included."
- 상태: `pending` "The tool call hasn't started running yet because the input is either streaming or awaiting approval", `in_progress`, `completed`, `failed`
- diff 내용: `{"type":"diff","path":…,"oldText":…,"newText":…}` — `path` "The absolute file path being modified", `oldText` "The original content (null for new files)", `newText` "The new content after modification"

### 5.1 권한 요청

- "The Agent MAY request permission from the user before executing a tool call by calling the `session/request_permission` method"
- 요청: `sessionId`(필수), `toolCall`(`ToolCallUpdate`, 필수), `options`(`PermissionOption[]`, 필수)
- 응답: `{"result":{"outcome":{"outcome":"selected","optionId":"allow-once"}}}`. 턴이 취소되면 `{"result":{"outcome":{"outcome":"cancelled"}}}`
- "Clients MAY automatically allow or reject permission requests according to the user settings."
- "If the current prompt turn gets cancelled, the Client MUST respond with the `"cancelled"` outcome"
- 선택지: `optionId`(필수), `name`(필수), `kind`(필수)
  - `allow_once` "Allow this operation only this time"
  - `allow_always` "Allow this operation and remember the choice"
  - `reject_once` "Reject this operation only this time"
  - `reject_always` "Reject this operation and remember the choice"
- "The Agent owns remembered decisions. When the user selects an `allow_always` or `reject_always` option, the Agent stores the decision, decides its scope (for example a tool, a command, or a directory) and how long it lasts, and applies it by not asking again. `kind` is only a UI hint. The option `name` describes the scope."
- 보안
  - "Clients SHOULD describe the operation from the tool call's `kind`, `locations`, and content, present `title` as Agent-authored text, and show commands and paths in full."
  - "Automatic approval SHOULD NOT rely only on `title` or option `name`."
  - "Agents SHOULD NOT treat an outcome they don't recognize as approval."
  - "Agents SHOULD perform only the operation the approved request described, and SHOULD request again if the command or resolved target changes."
- 발췌한 사람의 메모
  - v1의 결과는 `selected`와 `cancelled` 둘뿐이다. "턴은 계속하되 이 작업만 거절"은 `reject_once` 선택지를 고르는 것이다. 에이전트가 `reject_once`를 주지 않으면(예: `reject_always`만 있을 때) 클라이언트는 "항상"을 고르지 않고는 거절할 길이 없다. 이 경우의 처리는 T032 지시서의 "매니저가 정해야 하는 것"에 올렸다.
  - T003 관측: Codex(workspace-write 모드)는 일반 편집과 셸 쓰기를 권한 요청 없이 실행했다. 권한 요청에 거절로 답하는 것만으로 모든 셸 실행이 막힌다고 볼 수 없다(T003 보고 7절 1번). `tool_call` 상태만으로 파일 상태를 정하면 안 된다(같은 절 3번).

## 6. 클라이언트 쪽 메서드

### 6.1 파일 시스템 — https://agentclientprotocol.com/protocol/v1/file-system

- "If `readTextFile` or `writeTextFile` is `false` or not present, the Agent MUST NOT attempt to call the corresponding filesystem method."
- `fs/read_text_file`: `sessionId`, `path`("Absolute path to the file to read"), `line`("Optional line number to start reading from (1-based)"), `limit`. 응답 `{"result":{"content":"…"}}`. "including unsaved changes in the editor"
- `fs/write_text_file`: `sessionId`, `path`, `content`. "The Client MUST create the file if it doesn't exist." 응답 `{"result":{}}`
- 보안
  - "The Client performs these operations itself, so it is responsible for checking them. A permission request from the Agent does not replace the Client's own checks."
  - "Clients SHOULD check requested paths against the session's root set at the time of use, and deny the request or ask the user outside them."
  - "Clients SHOULD ask the user before `fs/write_text_file` changes files that control execution or approval, such as version-control hooks, editor or Agent settings, and MCP configuration."
- 발췌한 사람의 메모(T003 관측): 클라이언트 fs와 terminal을 `false`로 광고해도 두 에이전트 모두 자체 도구로 파일을 바꿨다. 광고를 끄는 것은 차단 수단이 아니다. 작업공간 복사본과 턴 끝의 바이트 비교가 필요하다(T003 보고 7절 2번).

### 6.2 터미널 — https://agentclientprotocol.com/protocol/v1/terminals

- "If `terminal` is `false` or not present, the Agent MUST NOT attempt to call any terminal methods."
- `terminal/create`: `sessionId`, `command`, `args`, `env`, `cwd`("Must be an absolute path"), `outputByteLimit`. "The Client returns a Terminal ID immediately without waiting for completion"
- 보안: "The Client runs these commands itself, so it is responsible for checking them. A permission request from the Agent does not replace the Client's own checks." / "Clients SHOULD require `cwd` to be inside the session's root set and apply their own permission policy to the full `command`, `args`, and `env`."

## 7. 확장, 보안, 그리고 v2

### 7.1 확장 — https://agentclientprotocol.com/protocol/v1/extensibility

- "Implementations can add custom behavior without breaking peers that don't know about it. They can attach custom data in `_meta` fields, define custom methods whose names start with `_`, and advertise custom capabilities during initialization."
- "Implementations MUST NOT add any custom fields at the root of a type that's part of the specification. All possible names are reserved for future protocol versions."
- "If the receiving end doesn't recognize the custom method name, it should respond with the standard "Method not found" error"
- "Unlike with custom requests, implementations SHOULD ignore unrecognized notifications."
- schema의 `_meta`: "Implementations MUST NOT make assumptions about values at these keys."

### 7.2 보안 — https://agentclientprotocol.com/protocol/v1/security

- "The Agent runs with whatever permissions its process is given. ACP itself does not sandbox it."
- "Treat every Agent-authored string, URI, and path as untrusted, including replayed content."
- "Permission requests are advisory: the Agent performs its own operations and is responsible for honoring the user's decision. The Client performs file system and terminal operations itself."
- "`clientInfo` and `agentInfo` are self-reported. Implementations SHOULD NOT use them for security decisions, and Clients SHOULD identify the Agent from their own launch configuration."
- "Out of scope: a malicious Agent binary, detecting prompt injection, and operating-system sandboxing."
- "Clients SHOULD reveal or remove bidirectional, zero-width, and tag characters in commands, paths, URLs, diffs, and permission requests."
- "Clients MAY bound or throttle permission requests, elicitations, and output."
- "Residual risk: A user can approve a harmful operation, prompt injection can steer operations the user allowed, and an Agent can act without asking."

### 7.3 인증 — https://agentclientprotocol.com/protocol/v1/authentication

- `session/new`는 인증이 필요하면 `auth_required`(`-32000`)로 실패할 수 있다(3절).
- 터미널 인증의 실행 안전: "Clients SHOULD pass `args` as separate arguments rather than building a shell command line from them, and SHOULD NOT offer terminal authentication when the launch target re-parses arguments, such as a remote shell or a Windows batch file."
- 발췌한 사람의 메모: hbstudio는 토큰을 다루지 않고 로그인은 각 벤더 CLI가 한다(D6, `interfaces.md` 4.9). T003에서 두 에이전트는 새 로그인 없이 세션을 열었다.

### 7.4 v2 (이 작업들은 v1로 한다)

- https://agentclientprotocol.com/protocol/v2/migration 의 요지(요약, 원문 아님)
  - `session/prompt`의 응답이 턴의 끝이 아니라 받아들였다는 확인이 되고, 정지 사유는 `state_update` 알림으로 옮겨 간다.
  - 클라이언트의 fs·terminal 메서드와 그 능력이 없어진다. 원문: "v2 removes all of the v1 Client-provided file and terminal methods".
  - 권한 요청은 `title`과 `subject`를 갖게 된다. v2에서는 클라이언트가 정책으로 거절할 때도 `cancelled`를 보낸다(v1에서 `cancelled`는 턴 취소를 뜻했다).
  - 판의 협상: "A legacy v1-only Agent can return `"protocolVersion": 1` to a Client requesting v2."
- 발췌한 사람의 메모: v1만 내는 클라이언트는 v2 전용 에이전트를 만나면 초기화 오류를 받는다("a v1 Client talking to a v2-only Agent receives an ordinary initialization error"). 이것을 "사용 불가(판 불일치)"로 보이는 것이 v1 클라이언트의 몫이다.
