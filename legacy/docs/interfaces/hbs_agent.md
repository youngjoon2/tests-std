# 접점 9: 에이전트 백엔드 — ACP v1 제안

T032의 `hbs_agent::acp`는 연결·세션·프롬프트·권한·취소·소유 트리 종료를 맡는다. T046은 띄우기 전 확인과 세션 옵션 전달, 턴 밖 권한 요청의 오류 응답을 더하고, 아래 11절에서 대화의 수명과 턴을 조율한다. T062는 12절의 범위·문맥 프롬프트와 제안의 미확정 표시·반영 거절을 더한다. 실제 에이전트 연동은 **연동 미검증**이다. 가짜 에이전트 시험 통과가 Claude·Codex·Copilot 연동 완료를 뜻하지 않는다.

## 범위와 등록부 대조

`architecture/interfaces.md` 4.9의 각 줄을 다음처럼 나눈다.

| 등록부 | 이번 표면 / 남은 작업 |
|---|---|
| L131 별도 작업공간 | 호출자가 준 절대 경로를 프로세스 CWD와 `session/new.cwd`에 사용한다. T046이 T033·T047의 작업공간 조작을 순서대로 부른다. ACP 부분 자체는 파일 IO를 하지 않는다 |
| L132 revision에 묶인 변경 제안·선택 반영 | T046이 턴 시작 revision으로 다시 맞추고 응답 뒤 수집한다. T062는 T033의 `Proposal::apply`에 미확정 표시가 든 구간의 원자적 거절을 더한다. ACP의 턴 완료를 편집 완료로 해석하지 않는다 |
| L133 미확정값 전달 | T062는 제안의 대상 행에 적힌 `⟦미확정` 표시를 원문 위치·이유와 함께 전달하고 선택한 구간에 표시가 있으면 반영 전체를 거절한다. 대화 메시지에서의 선언이나 표시 없이 지어낸 값은 판별하지 않는다(12절) |
| L134 권한 정책 | 아래 고정 거절 규칙과 호출자의 일회 선택. 자체 도구의 동작을 차단한다는 보장은 없다 |
| L135 조회 전용 지식 통로 | T046이 `hbs_knowledge_mcp` 스냅샷과 stdio 항목 하나를 세션에 넣는다. `hbs_hilbench` 의존·실행 표면은 없다. 이 목록과 격리 옵션은 사용자 MCP 상속 차단의 증거가 아니다 |
| L136 알 수 없는 알림 보존 | `UnknownNotification`, `UpdateKind::Unknown`, 전체 `Message` |
| L137 토큰·로그인 | 취급하지 않는다. `-32000`을 인증 필요로 구분해 원문과 전달한다. `authenticate`는 보내지 않는다 |
| L138 에이전트 트리 종료 | 항상 `hbs_rpc::Termination::OwnedTree`. `close().await` 성공 또는 오류의 `cleanup=Some(Ok(exit))`가 프로세스·IO 회수 완료다 |
| L139 에이전트별 차이 | 실행 파일·argv는 호출자가 준다. 이름·`agentInfo`·실행 파일 이름에 따른 분기가 없다 |

화면, 기록 저장, 설정 2~5 해석, 실행 줄 조립, 세션 저장·불러오기·이어서 하기, 모드·설정 변경, 인증, ACP v2는 이 표면의 범위가 아니다. 작업공간 복사·변경 제안은 아래 T033·T047 부분이고 대화 조율은 T046 부분이다. T062의 프롬프트 내용과 미확정 표시는 12절에 정의한다. 이미지·오디오·내장 자원 프롬프트도 지원하지 않는다.

## 공개 표면

| 표면 | 계약 |
|---|---|
| `Launch { executable, args, workspace, environment, confirmation }` | 호출자가 해석한 실행 파일·인자·작업공간과 자식 환경 덮어쓰기 쌍. PATH 탐색·기본 경로·환경 변수 읽기 없음 |
| `LaunchConfirmation::UserConfirmedMcpInheritance` | 이번 띄우기에서 사용자가 사용자 설정의 MCP 서버를 함께 띄울 수 있음을 확인했다는 호출자의 선언. `confirmation: None`이면 프로세스 실행 전 `LaunchNotConfirmed`. 확인을 기억하거나 생략하는 설정은 없다 |
| `Client::launch(Launch).await` | `(Client, Events)`. 부모 환경에 호출자가 준 `environment` 쌍만 덮어쓴다. `.exe`·절대 경로·CWD 검증과 숨은 콘솔 실행은 접점 10에 맡긴다 |
| `initialize(&mut self)` | 최초 한 번 큐에 넣고 독립적인 응답 future를 준다. v1, 빈 클라이언트 능력, 코드 상수 `hbstudio/0.1.0`. 성공은 `Initialization` |
| `new_session(&mut self, SessionOptions)` | 초기화 성공 뒤 한 번. `cwd`, 호출자가 준 stdio `mcpServers`, 선택적 raw `_meta`를 전달한다. `SessionInfo { id, response }` |
| `SessionOptions { mcp_servers, meta }` | stdio 목록과 `Option<Box<RawValue>>`. `meta=None`이면 `_meta` 필드가 없다. 주어진 raw 값의 내부 키·숫자·공백을 재해석하지 않는다 |
| `StdioMcpServer { name, command, args, env }` | 이름, 절대 실행 파일 경로, argv, 이름·값 쌍의 환경 목록. 상대 command나 JSON 문자열로 표현할 수 없는 command·argv는 `InvalidSessionOptions`. 대화 조율은 지식 통로 항목 하나와 빈 `env`만 넣는다 |
| `prompt(&mut self, &[Box<RawValue>])` | 열린 세션, 진행 중 턴 없음 조건. `text`(필수 `text`)와 `resource_link`(필수 `uri`, `name`)만 받는다. 그 밖은 전송 전에 오류. `TurnResult { stop_reason, response }` |
| `decide(token, Decision::Select(id))` | 그 요청의 `allow_once` / `reject_once`만 선택. 항상·미지 종류·없는 ID는 로컬 오류이며 요청은 미결정 상태로 남는다 |
| `decide(token, Decision::Reject)` | `reject_once`를 고른다. 없으면 턴 취소. 반환 future는 `DecisionResult`와 실제 쓰기 결과를 준다 |
| `cancel(&mut self)` | 진행 중 턴에 한 번만 알림을 큐에 넣고 미결정 권한 요청 모두에 `cancelled`. `Cancellation`의 알림 쓰기 결과와 권한별 쓰기 결과를 확인해야 한다 |
| `close(self).await` | 세션 소유권을 소비하고 소유 Job 전체 종료·회수를 기다린다. `session/close`는 보내지 않는다. 다른 PID를 인자로 받지 않는다 |
| `session()`, `pid()`, `end_reason()` | 열린 세션 사본, 자기 PID, 아직 소유 중인 전송의 종료 원인. 회수 뒤 원인은 해당 오류의 `kind` / `cleanup`에 남는다 |
| `is_usable()`, `is_cancelled()` | Ready이고 연결이 있으며 종료 원인이 없는지, 현재 또는 가장 최근 프롬프트에 취소를 요청했는지. 정책에 따른 자동 취소도 포함하며 다음 프롬프트를 큐에 넣을 때 취소 표시를 초기화한다 |

응답·결정 future는 `BoxFuture<'static, ...>`이며 클라이언트를 빌리지 않는다. 따라서 프롬프트 응답을 기다리는 동안 같은 클라이언트로 `decide`, `cancel`을 호출할 수 있다. `Events`는 `Stream<Item=Event>`다. 다른 실행기를 설치하지 않는다.

`Initialization.response`에는 전체 원문이 있다. `capabilities`, `agent_info`, `auth_methods`는 손대지 않은 JSON 조각이다. `SessionInfo.response`도 모드·설정 선택지·확장 값을 보존한다. 이 표면은 종합 ACP schema 검사기가 아니다. 초기화의 판·능력 객체 존재, 세션 ID, 정지 사유, 업데이트 envelope·갈래, 권한 정책에 필요한 필드와 프롬프트 기본 필드만 읽는다. `agentInfo`를 신원으로 쓰지 않는다.

## 구동과 수명

호출자는 초기화 중, 턴 중, 유휴 중 모두 요청 future와 `Events`를 함께 구동한다. 사건 스트림을 구동하지 않으면 역방향 요청에 답하지 못해 에이전트가 멈출 수 있다. `tests/acp_support/mod.rs::drive`와 `tests/acp.rs`가 컴파일되는 사용 예다. 기본 순서는 다음과 같다.

1. `Client::launch` → `initialize` future와 사건을 함께 구동.
2. 성공한 뒤 `new_session` future와 사건을 함께 구동.
3. `prompt` future와 사건을 함께 구동. `AwaitingDecision` 사건의 토큰으로만 `decide`한다. 결정 future도 끝까지 구동하여 쓰기 결과를 관찰한다.
4. 취소할 때 `cancel`의 쓰기 결과를 확인한 뒤에도 사건과 원래 prompt future를 계속 구동한다. 취소 자체는 턴 응답도 프로세스 종료도 아니다.
5. 마지막에 `close().await`. 스트림 종료만으로 프로세스가 회수되었다고 판단하지 않는다.

`Client`만 프로세스를 소유하며, 사건·응답 future는 소유권을 늘리지 않는다. `Client` Drop은 접점 10의 Job 핸들을 놓는다. 완료 확인은 명시적 close의 결과로 한다. 초기화/세션 열기 future 포기는 반쯤 열린 연결을 재사용하지 못하게 하고 소유 연결을 놓는다. 초기화/세션 열기 실패는 트리 종료·회수를 수행한 뒤 원래 오류와 회수 결과를 함께 반환한다.

프롬프트 future 포기는 원격 취소가 아니다. 응답 또는 전송 종료를 볼 때까지 그 턴이 남으며, 다음 조작·사건 처리에서 완료 응답을 확인한다. 완료 응답을 호출자가 아직 소비하지 않았어도 늦은 권한 결정은 전송하지 않는다. 일반적인 턴 거절·잘못된 result 뒤에는 명시적으로 다음 프롬프트를 보낼 수 있다. 응답 없이 전송이 끊기면 연결은 재사용하지 않고 자기 트리를 회수하며, `NoResponse(EndReason)`와 `cleanup`의 종료 코드/회수 오류를 반환한다. 이 코드가 강제 정리의 결과일 수도 있으므로 정상 대화 종료 코드로 해석하지 않는다.

타임아웃·재시도·재전송·재연결은 없다. `initialize`, `session/new`, 각 명시적 prompt, 턴별 cancel과 각 권한 결정은 한 번만 큐에 넣는다. 부분 쓰기 실패도 다시 보내지 않는다. 쓰기 성공은 상대가 실행했다는 보장이 아니다. 사용자 결정 후 반환된 write future를 버려도 다시 결정할 수 없다.

## 메시지와 규격 근거

근거는 T032에 동봉된 ACP v1 발췌(2026-11-17)다. 아래 URL의 v1을 대상으로 하며 v2의 다른 턴 종료 의미를 적용하지 않는다. 내용 블록의 필수 필드는 [content](https://agentclientprotocol.com/protocol/v1/content)에서 추가 확인했다.

| 방향·메시지 | 처리 | 규격 |
|---|---|---|
| 송신 initialize / 수신 결과 | 판 1, capabilities `{}`, clientInfo 상수. 판 불일치는 원문과 오류·연결 종료 | 발췌 2·2.1·2.2, [initialization](https://agentclientprotocol.com/protocol/v1/initialization) |
| 송신 session/new / 수신 결과 | 하나의 절대 cwd, 호출자의 stdio MCP 목록과 선택적 `_meta`, 필수 문자열 sessionId | 발췌 3·3.1·3.2, [session-setup](https://agentclientprotocol.com/protocol/v1/session-setup), T046 결정 12 |
| 송신 session/prompt / 수신 결과 | text/resource_link만. end_turn/max_tokens/max_turn_requests/refusal/cancelled 구분; 나머지는 `Unknown(String)` | 발췌 4·4.2, [prompt-turn](https://agentclientprotocol.com/protocol/v1/prompt-turn) |
| 수신 session/update | 수신 순서. 알려진 14종은 `Known`, 그 밖은 `Unknown`. 다른 세션·필드 누락은 별도 사건, 다음 메시지 계속 | 발췌 4.1, 같은 prompt-turn; 접점 4.9 L136 |
| 수신 session/request_permission / 송신 답 | 정책 또는 호출자 결정으로 selected(optionId), 턴 취소는 cancelled | 발췌 5.1, [tool-calls](https://agentclientprotocol.com/protocol/v1/tool-calls) |
| 송신 session/cancel | 한 번. 미결정 권한 전부 cancelled. 이후 업데이트도 받음 | 발췌 4.3, prompt-turn |
| 수신 fs/*, terminal/*, elicitation/create, 미지 요청 | -32601 한 번과 원문·쓰기 결과 사건. 경로·명령·내용은 실행하지 않음 | 결정 1, 발췌 1.3·6, [error](https://agentclientprotocol.com/protocol/v1/error) |
| 수신 미지 알림, `_` 확장 | 응답 없이 원문 사건 | 발췌 7.1, [extensibility](https://agentclientprotocol.com/protocol/v1/extensibility) |
| JSON-RPC error | code/message/data를 포함한 전체 원문, -32000 별도 표시. 미지 코드는 일반 거절 | 발췌 1.3·7.3, error |
| 깨진 전송 바이트, EOF, 프로세스 종료 | 접점 10 `Transport`, `NoResponse`, 종료 코드. 성공/정상 stop으로 바꾸지 않음 | 발췌 1.2, [transports](https://agentclientprotocol.com/protocol/v1/transports) |

`refusal`은 다음 프롬프트 문맥에서 해당 프롬프트와 이후 내용이 제외된다는 v1 규격 설명을 갖는다. 이 백엔드는 기록/UI를 만들지 않고 구분된 사유와 원문을 전달한다.

## 권한 규칙과 사건

`Event::Permission`은 원문, `toolCallId`, 선택적인 kind/title/locations, 선택지의 optionId/name/kind, 토큰과 처리 상태를 포함한다. title·name·path는 에이전트가 쓴 신뢰할 수 없는 텍스트다. 없는 title/kind/locations는 `None`으로 유지한다. 자동 허용은 없다.

| 조건 | 결과 |
|---|---|
| `toolCall.kind=execute` | `reject_once` 선택. kind는 UI 힌트이며 거절하는 데만 사용 |
| 위치 중 하나라도 상대 경로 또는 작업공간 밖, 장치 이름 구성요소 포함 | 같은 거절 |
| 그 밖의 유효한 요청 | `AwaitingDecision`. 호출자의 일회 허용/거절 |
| 정책·호출자가 거절하지만 reject_once 없음 | cancel 알림 + 모든 미결정 요청 cancelled. `NoRejectOption`에 **거절할 선택지가 없어 턴을 취소함**이 구조적으로 남음 |
| allow_always / reject_always / 미지 선택지 선택 | `OptionNotSelectable`, 전송 없음. 다른 유효한 선택을 기다림 |
| 같은 토큰 재사용·턴 완료 뒤 결정 | `PermissionNotPending`, 전송 없음 |
| 이미 취소한 턴에 새 권한 요청 | cancelled 한 번, `TurnCancelled` 사건 |
| 잘못된 권한 필드·겹친 키·다른 sessionId | 원문과 `InvalidMessage`, -32602 쓰기 결과. 잘못된 옵션을 골라 진행하지 않음 |
| 활성 턴 없는 권한 요청 | `-32600`, `Permission request requires an active prompt turn` 오류 한 번. `InactivePermission { request, written }`으로 원문과 쓰기 결과를 전달하며 `cancelled`로 답하지 않음(T046 결정 3) |

소유자가 없어졌거나 연결이 이미 닫혀 답할 수 없는 메시지는 `InactiveMessage`다. 이는 살아 있는 세션의 턴 사이 권한 요청에 답하는 `InactivePermission`과 다르다.

경로 판단은 파일 IO 없는 보수적 **문자열 구성요소 검사**다. 절대 경로를 요구하고 `..`를 계산한 뒤 루트의 구성요소 접두사와 비교한다. 드라이브와 verbatim-disk 표기는 맞추지만 파일명 대소문자를 추정해 합치지 않는다. ADS·device namespace·끝 점/공백처럼 모호한 경로와 `NUL`, `COM1`, `CON.txt` 같은 장치 이름 구성요소는 거절한다. 중간 폴더의 구성요소도 검사하며 이름의 대소문자나 확장자로 거절을 우회할 수 없다. 원문 경로는 사건에 그대로 있다. 존재·symlink·junction·시점별 실제 대상은 검사하지 않는다. 권한 요청의 위치가 실제 대상과 같다는 보장도 없다. 이는 샌드박스 또는 실제 경로 사용 시점의 보안 검증이 아니다([security](https://agentclientprotocol.com/protocol/v1/security), 발췌 3.1·7.2, T046 결정 7).

ST-3 메모리 한도: 미결정 권한은 8개. 초과 요청은 고정 거절로 처리하며 reject_once가 없으면 취소한다. cancel 한 번과 8개(초과 요청을 포함하는 경우 9개)의 답을 넣을 공간을 접점 10의 16칸 송신 큐 안에 둔다. 큐가 다른 이유로 차면 개별 쓰기 오류를 그대로 전달한다. 동시에 기억하는 역방향 요청/미완료 쓰기는 16개이며 한도를 넘으면 `RequestLimit`, stdin 닫기와 이후 송신 거부다. 메시지별 256 KiB와 사건 큐 16개는 접점 10의 한도다. 결정 토큰은 단조 증가하며 소진 시 같은 명시적 제한으로 종료한다. 완료한 요청 ID는 보관하지 않는다. 상대가 이전 답이 쓰인 뒤 같은 wire ID를 재사용하면 새 토큰을 발급한다. 진행 중인 ID 중복은 `DuplicateRequest`이며 추가 답을 보내지 않는다.

## 오류와 원문 보존

표시용 콘텐츠 해석에서 추가로 읽는 객체와 형태 오류는 14절을 따른다.

`Error.kind`는 원래 `Transport` 오류, `NoResponse`, `Rejected { operation, authentication_required }`, `VersionMismatch`, 필드 경로와 종류가 있는 `Invalid`, `InvalidPrompt`, `InvalidSessionOptions`, `WorkspaceNotUnicode`, `LaunchNotConfirmed`, `WrongPhase`, `TurnInProgress`, `AlreadyCancelled`, `PermissionNotPending`, `OptionNotSelectable`을 구분한다. 상대 응답 오류에는 전체 `message`, 정리를 수행한 경우에는 `cleanup`이 붙는다. 원래 실패와 정리 실패를 덮어쓰지 않는다.

모르는 업데이트·정지 사유·알림·필드·`_meta`·rawInput 내부와 숫자 표기를 보존한다. 키를 읽는 객체마다 `hbs_rpc::object_fields`를 쓰며, escape를 푼 같은 키가 겹치면 `InvalidKind::DuplicateKey`다. 검사 객체는 result, update의 params/update, 권한 params/toolCall/location/option과 프롬프트 블록이다. 키를 읽지 않는 capabilities/agentInfo/authMethods/모드/콘텐츠/rawInput/rawOutput/`_meta` 내부는 다시 해석하지 않는다. 전송 메시지·error 객체의 중복 처리는 접점 10이 맡는다. 비 UTF-8·JSON 손상과 큐 초과도 접점 10 사건이며 해당 원문 발췌를 없애지 않는다.

## 호출자가 가정하면 안 되는 것

- 권한 거절이 에이전트의 실제 행동을 막는다. T003은 권한 요청 없이 편집·셸 실행하는 경우도 관측했다.
- fs·terminal 능력을 알리지 않으면 자체 파일·셸 도구를 쓰지 못한다.
- 작업 폴더가 샌드박스다. cwd는 문맥과 범위 선언이다.
- `mcpServers`와 `_meta`, 자식 환경 덮어쓰기로 사용자 설정의 다른 MCP 서버 사용이 차단된다. 값 전달은 격리의 증거가 아니며 연동 미검증이다(ADR 0012).
- stopReason이나 tool_call 상태가 파일 변경·편집 완료·TC 성공을 증명한다.
- 응답이 반드시 온다. 타임아웃은 없고 권한 거절·취소도 원격 응답을 보장하지 않는다.
- agentInfo가 신원 증명이다.
- `Events` 종료나 Client Drop이 모든 자손의 종료 완료 증명이다. 명시적 회수 결과를 확인해야 한다.

따르지 않는 SHOULD: v1 초기화의 클라이언트 능력별 지원 여부 명시는 결정 1에 따라 빈 객체로 나타낸다(생략은 미지원). 경로를 사용 시점에 resolve하라는 3.1 권고는 이 모듈이 파일·터미널을 실행하지 않으므로 수행하지 않는다. 취소 때 비완료 도구 호출을 화면에서 cancelled로 표시하는 4.3 권고와, title/path 전체 표시 및 보이지 않는 문자 표시 등 5.1·7.2 UI 권고는 화면 계층에 남긴다. 알 수 없는 알림을 무시한다는 7.1 권고는 의미 해석·응답을 하지 않는 것으로 적용하되 접점 4.9에 따라 원문 사건은 보존한다. 선택적 `$/cancel_request`는 지원하지 않으며 미지 알림으로 전달한다.

## 시험 대역과 다른 작업의 재사용

`crates/hbs_agent/tests/acp_support/peer.rs`는 손으로 쓴 메시지 대본을 실행하는 **가짜 에이전트**다. 제품 라이브러리에 링크되지 않는다. 별도 bin/example/feature/build script가 없고 Cargo integration test 실행 파일 자신을 `--exact peer::entry --nocapture --quiet`로 실행한다. T032 fixture는 대역의 CWD에 `acp-fixture-plan.json`을 둔다. 빈 작업공간으로 시작해야 하는 T046 fixture는 시험 자식에만 `HBS_TEST_ACP_PLAN`을 줘 대본을 작업공간 밖에서 읽힌다. 이는 제품 설정이나 제품의 환경 변수 읽기가 아니다. 모든 생성 파일은 각 시험이 독점 예약한 worktree의 `target/` 하위 폴더에 있다. 실제 T003 기록을 가져오지 않았다.

계획의 `initialize`, `new`는 각각 raw result 문자열, `initialize_error`, `new_error`는 선택적 raw error 문자열이다. `turns`는 각 프롬프트의 단계 배열이다. 단계는 다음 중 하나다.

| 단계 | 의미 |
|---|---|
| `{"send":"<raw JSON line>"}` | 알림 또는 역방향 요청 출력 |
| `{"receive":N}` | 정확히 N개의 클라이언트 메시지를 읽는 결정적 장벽 |
| `{"result":"<raw result>"}` / `{"error":"<raw error>"}` | 현재 prompt ID에 답 |
| `{"exit":7}` | 응답 없이 지정 코드로 종료 |
| `{"descendant":true}` | 같은 시험 exe의 가짜 자손을 띄우고 준비 완료 후 `_fixture/descendant`로 PID 전달 |
| `{"write":{"path":"...","content":"..."}}` | 지정한 시험 파일에 UTF-8 가짜 바이트 쓰기 |
| `{"mkdir":"..."}` / `{"remove":"..."}` | 시험 폴더 만들기 또는 시험 파일 지우기 |
| `{"rename":{"from":"...","to":"..."}}` | 시험 항목의 이름 변경 |
| `{"assert_file":{"path":"...","content":"..."}}` | 프롬프트 수신 뒤 첨부가 이번 턴의 가짜 기준 바이트인지 단정 |

T046 대본의 `journal`은 별도 수신 기록 파일이며 `require_files`는 프로세스 시작 직후 존재해야 할 표시·스냅샷 목록이다. `startup_probe`에 현재 폴더·직계 항목 이름·자기 PID를 쓰고, `observe_env`로 지정한 시험 환경 키의 값만 `environment.json`에 쓴다. 이 기록은 실제 에이전트나 사용자 환경을 수집하는 기능이 아니며, 시험이 직접 공급한 가짜 값과 자기 폴더만 확인한다.

수신 원문은 대역만 `received.jsonl` 또는 대본의 `journal` 파일에 쓴다. 제품은 ACP 기록을 쓰지 않는다. libtest의 시작 문구는 전송의 `InvalidJson` 사건으로 남으며 제품에서 숨기지 않는다. T033·화면 작업은 동일 peer 모듈을 자기 integration test에 포함하고 위 대본과 자기 target 하위 CWD를 사용하면 된다. 사용 예·장벽·Drop 정리는 `tests/acp_support/mod.rs`; 모든 규격 기대값과 출처는 `tests/acp.rs`, 해석 손상 시험은 `src/acp/tests.rs`에 있다. 대화 조율 fixture는 11.6절을 따른다. 실제 입력 합성, 화면 캡처, 창 열거, 실제 AI 실행은 하지 않는다.

# 에이전트 백엔드 접점 제안 — hbs_agent

- 상태: T033의 작업공간·변경 제안 부분 제안. 리뷰·병합 전에는 확정 접점이 아니다.
- 범위: 문서 전체의 현재 스냅샷 복사, 턴 종료 뒤 파일 수집, 기준 revision에 묶인 행 비교, 선택 반영, 소유 표시를 확인한 정리. ACP 연결·턴은 T032이며 이 구현에 의존하지 않는다.
- 근거: 계획 5.4, AI-1·AI-4·AI-5, `architecture/interfaces.md` 4.1·4.9, I1·I3·I6, T033 r4 지시서의 매니저 결정과 이전 결정 중 유지한 항목. 파일 내용 IO는 표준 라이브러리, Windows의 handle 기준 열기·대상 확인·디렉터리 열거는 결정 5의 API, 행 비교와 적용은 확정된 `hbs_doc` 접점 1을 쓴다.

## 1. 접점 9 보장과 이번 범위

| `architecture/interfaces.md` 4.9의 보장 | T033의 표면과 범위 |
|---|---|
| 사용자의 파일에 쓰지 않고 별도 작업공간에서 일한다 | 이 모듈은 사용자 TC 경로를 받지 않고 `Arc<Document>`와 revision만 받는다. 쓰기는 호출자가 제공한 작업공간 안에 한정된다. 에이전트 프로세스 자체의 외부 접근을 차단하는 sandbox는 아니다. |
| 제안은 기준 revision에 묶이며 사용자가 수락한 부분만 반영한다 | `Proposal`에 기준 revision과 불변 `DocumentDiff`를 보관한다. 호출자가 선택한 구간을 `Proposal::apply`로 넘기면 낡음과 T062의 미확정 표시 검사 후 `Editor::apply_diff` 한 번으로 반영한다. |
| 에이전트가 모른다고 밝힌 값은 구분하고 확정 전에는 반영하지 않는다 | T062가 대상 변경 행의 `⟦미확정` 표시를 구분하고, 그 표시가 든 구간의 반영을 거절한다. 읽기 규칙과 원자적 거절은 12절이다. 대화에서만 선언한 미확정값과 표시 없이 지어낸 값은 판별하지 않는다. |
| 셸 요청 기본 거부, 작업공간 밖 쓰기·실행 기능 권한 거절 | T033 범위 밖. ACP 권한 정책의 일이며 이 모듈에는 권한 응답이나 프로세스 실행 표면이 없다. |
| 지식 통로에는 조회 도구만 있고 실행 도구가 없다 | T033 범위 밖. 지식 통로는 이 구현에 없다. |
| 모르는 알림을 원문으로 전달한다 | T033 범위 밖. ACP 알림을 받거나 해석하지 않는다. |
| 토큰을 읽거나 저장하지 않고 로그인은 벤더 CLI가 한다 | 이 모듈에는 로그인·토큰 표면이 없고 설정·환경 변수를 읽지 않는다. 지정된 첨부 파일의 바이트에 credential이 없다고 보장하는 기능은 아니다. |
| 에이전트만 트리 강제 종료하며 고아 프로세스를 남기지 않는다 | T033 범위 밖. 어떤 프로세스도 시작·종료하지 않는다. |
| 에이전트별 차이는 S6·S7 관측 전까지 가정이다 | 편집 알림·도구 이름·셸 실행 여부를 변경 판단에 쓰지 않는다. T003 관측에 따라 턴 종료 뒤 실제 바이트만 비교한다. |

사용자 TC 파일 열기·저장은 `hbs_project`의 책임이다. 작업공간 복사본의 읽기·쓰기는 `overview.md` 5장의 보충에 따라 `hbs_agent`가 맡는다. 위 표에서 "이 구현"은 T033의 작업공간 부분이며, ACP의 표면과 책임은 이 파일 앞부분의 T032 절에 있다. AI 작업공간의 미저장 편집 복사는 저장이나 hilbench 검사·실행을 뜻하지 않는다(I9).

준비·수집·정리 중에도 에이전트와 자손 프로세스가 살아 있으며 작업공간 안의 항목을 만들고, 지우고, 이름을 바꾸고, 폴더를 링크로 바꾸었다가 되돌릴 수 있다고 본다. 이는 호출자가 막아야 할 조건이 아니라 이 모듈이 견디는 조건이다. 루트·조상·내부 항목 모두에서 작업공간 밖에 쓰거나 지우지 않고, 링크 너머에서 읽은 내용·이름·종류·크기를 문서별 결과, 새 항목 목록, 정리 실패의 남은 목록에 넣지 않는다. 안전하게 읽을 수 없는 항목은 `Link` 등 종류가 있는 오류와 경로로 드러낸다(T033 r4 결정 1·2). 소유 표시 위조·hardlink·관리자 고정 우회의 범위는 8절에 별도로 적는다.

## 2. 공개 표면과 호출 순서

| 공개 표면 | 계약 |
|---|---|
| `AttachmentId(pub u64)` | 호출자가 부여한 열린 문서의 정체성. 파일 경로나 revision이 아니다. |
| `Attachment { id, name, document, revision }` | 작업공간의 파일 이름 하나, `Arc<Document>` 스냅샷, 그 스냅샷의 기준 `Revision`. |
| `Workspace::prepare(&Path, Vec<Attachment>) -> Result<Workspace, WorkspaceError>` | 이미 존재하는 빈 폴더에 소유 표시와 첨부 원문을 쓴다. 작업공간의 자리를 고르거나 폴더를 만들지 않는다. |
| `Workspace::root() -> &Path` | 호출자가 제공한 작업공간 경로. 화면 표시와 ACP `cwd` 연결은 호출자의 일이다. |
| `Workspace::resync(&mut self, Vec<Attachment>) -> Result<Resync, WorkspaceError>` | 대화의 루트와 소유 표시를 유지하며 이번 턴의 첨부만 다시 맞춘다. 문서별 결과·실패 상태·경로 안전은 10절. |
| `Workspace::collect() -> Result<Collection, WorkspaceError>` | 소유 표시와 루트를 검사하고 첨부별 결과와 제안에 들지 않은 목록을 반환한다. 작업공간은 바꾸지 않는다. |
| `Proposal::id()/base_revision()/diff()` | 문서 식별자, 기준 revision, 양쪽 원문과 행 변경 구간. |
| `Proposal::unknown_markers()/unknown_reason(&UnknownMarker)` | 수집 때 한 번 읽은 미확정 표시 목록과 대상 원문에서 빌린 이유. 원문과 비교 구간은 바꾸지 않는다(12절). |
| `Proposal::freshness(Revision) -> Freshness` | revision 동등성만으로 `Current` 또는 `Stale`. 같은 Editor의 revision을 전달해야 한다. |
| `Proposal::apply(&mut Editor, &[usize]) -> Result<EditOutcome, ApplyError>` | 낡음과 선택 구간의 미확정 표시를 검사한 뒤 한 이력 단계로 반영한다. `Unconfirmed` 거절을 추가한다(12절). 파일 IO는 없다. |
| `Workspace::cleanup(&Path) -> Result<(), CleanupError>` | 디스크의 소유 표시를 다시 읽어 작업공간과 그 안을 지운다. 기존 `Workspace` 값 없이 다른 프로세스에서도 호출할 수 있다. |

호출자는 작업공간 자리를 정하고, 한 작업공간에 이 모듈의 조작을 한 번에 하나만 실행한다. 이 직렬화는 에이전트의 파일 작업이 멈췄다는 전제가 아니다. 문서 식별자와 Editor·revision의 대응도 호출자가 유지한다. 호출 순서는 다음과 같다.

1. 한 자리의 작업공간 경로를 정한다. 이전 대화의 표시 있는 잔여 폴더를 찾는 일과 빈 폴더 생성은 호출자의 책임이다. 실패하면 이유를 드러내고 다른 임시 경로로 대신하지 않는다(T033의 자리·정리 결정, I6).
2. 대화 시작에 `prepare`를 한 번 호출한다(첨부 0개도 가능). 매 턴 시작에는 붙일 문서의 현재 `Editor::snapshot()`과 `revision()`을 짝지어 준다. 문서 전체만 붙이며, 호출자가 고른 TC·슬롯 범위는 12절의 `turn_with_context`가 같은 스냅샷의 프롬프트로 만든다. 전체 오류뿐 아니라 `Resync`의 문서별 실패와 이전 이름 제거 실패도 확인한다. 실패한 턴의 처리와 프롬프트 전송 판단은 조율 계층의 일이다.
3. 복사했다는 사실과 경로를 화면에 보이고, 준비된 경로를 ACP 세션에 전달한다.
4. 턴이 끝나면 `collect`한다. 턴 완료·취소를 에이전트와 자손의 종료 또는 파일 쓰기의 중단으로 해석하지 않는다. 파일별 결과와 목록의 오류·잘림을 함께 보여 준다. 파일 IO와 비교 계산을 UI 프레임에서 수행하지 않는다(`overview.md` 7장).
5. 사용자가 수락한 구간 인덱스를 한 번에 모아 해당 문서의 Editor에 반영한다. 제안과 Editor의 대응은 모델 계층이 확인한다.
6. 대화 끝에 세션을 닫아 프로세스를 회수한 뒤 `cleanup`한다. 턴 사이에는 같은 루트에서 `resync`하며 루트를 정리하거나 다시 만들지 않는다. 세션 닫기·정리 순서의 조율은 호출자의 일이고, 소멸자에서 자동 정리하지 않는다.

## 3. 준비, 이름과 소유 표시

`prepare`는 첨부의 이름·문서 ID, 루트의 존재·종류·링크 여부, 비어 있는지를 쓰기 전에 검사한다. 루트는 절대 경로여야 하며 파일시스템 루트 자체나 상위 이동이 든 경로는 받지 않는다. Windows에서는 로컬 드라이브 경로와 그 verbatim 표기를 받으며 UNC·장치 네임스페이스는 거절한다. 루트와 조상에 reparse point가 있어도 거절한다. 위치를 설정·환경 변수에서 읽거나 대체 경로를 만들지 않는다.

파일 이름은 경로가 아닌 한 구성요소다. 한글·공백·BMP 밖 문자를 허용하고 원문 이름을 바꾸지 않는다. 다음은 거절한다.

- 빈 이름, `.`·`..`, `/`·`\` 구분자, 드라이브·ADS에 쓰이는 `:`, Windows 금지 문자 `<>"|?*`, 제어문자, 끝 점·공백, UTF-16 255단위를 넘는 이름. `~`도 Windows 8.3 짧은 별칭과의 충돌을 사전 차단하기 위한 보수적 Studio 정책으로 거절한다.
- 확장자 앞 장치명 `CON`, `PRN`, `AUX`, `NUL`, `CONIN$`, `CONOUT$`, `COM1`~`COM9`, `LPT1`~`LPT9`. 숫자 1·2·3의 윗첨자 표기도 거절한다.
- Rust Unicode 대문자 변환으로 같은 이름이 되는 첨부 쌍과 소유 표시 이름의 충돌. Windows에서는 대소문자를 무시하는 `CompareStringOrdinal` 비교도 추가해 OS의 ordinal 비교상 같은 이름을 쓰기 전에 거절한다. Unicode 대문자 변환 검사는 더 보수적인 Studio 정책이며 실제 파일 이름을 정규화하거나 Windows의 동등성을 다시 정의하지 않는다.
- 같은 `AttachmentId`의 중복. 서로 다른 문서가 같은 바이트를 가지는 것은 허용한다. 동일 문서에 다른 ID를 붙여 중복을 우회하지 않는 것은 호출자의 계약이다.

쓰기에는 `create_new`를 사용해 기존 항목을 덮어쓰지 않는다. 일반적인 입력 거절은 아무 파일도 쓰지 않는다. 쓰기 단계의 IO 오류는 부분 작업공간을 남길 수 있으며 오류의 경로와 원인을 호출자에게 반환한다. 자동 rollback·재시도는 없다. 파일 원문은 `Document::as_bytes()` 그대로이며 BOM·줄바꿈·끝 줄바꿈·인용·깨진 행을 바꾸지 않는다(I1, WU-7).

소유 표시 파일 이름은 공개 상수 `WORKSPACE_MARKER`의 `hbstudio-workspace-v1.marker`다. r3의 내용 판은 2이며, 고정 식별 문자열·Windows 볼륨 일련번호와 128비트 파일 ID·canonical 작업공간 경로의 바이트를 담는다. 경로는 UTF-16LE로 기록해 문자를 손실 변환하지 않는다. 수집·정리 때 표시의 길이와 내용을 정확히 비교하며 일반 파일이 아니거나 링크이면 거절한다. 다른 폴더로 표시를 복사하거나, 원래 경로에 다른 폴더를 만들고 표시를 복사해도 거절한다. 이전 내용 판 1은 정리 권한으로 인정하지 않고 오류로 남긴다. 이 표시는 재시작 뒤 소유를 구별하기 위한 기록이며 비밀·서명·위조 방지 인증 수단은 아니다. 작업공간을 옮기거나 표시를 없애면 정상 정리 대상으로 인정되지 않는다.

표시는 첨부보다 먼저 쓴다. 첨부 쓰기가 실패하면 유효한 표시가 있는 부분 작업공간을 명시적으로 정리할 수 있다. 표시 자체를 쓰다가 실패하면 불완전한 표시가 남아 정리의 소유 검사도 거절할 수 있으므로 오류 경로를 그대로 드러내야 한다.

## 4. 수집 결과와 제안에 들지 않은 것

`Collection::documents`는 첨부 입력 순서이며 각 `CollectedDocument`에 `id`, `name`, `base_revision`, `result`가 있다. 루트·소유 표시 검사 실패는 전체 `collect`의 오류다. 개별 첨부를 읽지 못해도 다른 첨부의 결과를 버리지 않는다.

| `DocumentResult` | 표시와 데이터 |
|---|---|
| `Unchanged` | **변경 없음.** 읽은 바이트가 기준 스냅샷과 같다. |
| `Proposal(Proposal)` | **변경 제안.** UTF-8이며 바이트가 다르다. 기준 revision과 두 원문을 소유한 `DocumentDiff`가 있다. |
| `InvalidUtf8 { size, excerpt }` | **UTF-8 아님.** 실제 바이트 수와 앞부분 원시 바이트 발췌. 대체 문자로 복구하지 않고 제안도 만들지 않는다. |
| `Missing` | **없어짐.** 첨부 경로가 없다. 문서 전체 삭제 제안으로 바꾸지 않는다. |
| `TooLarge { size, limit }` | **너무 큼.** 읽기 한도를 초과했다. metadata에서 초과를 알면 내용은 읽지 않는다. |
| `Unreadable(WorkspaceError)` | **읽지 못함.** 경로와 종류별 원인. 파일 자리에 폴더가 있으면 `NotFile`, 심볼릭 링크·junction·그 밖의 reparse point이면 `Link`다. 대상은 따라가지 않는다. |

빈 파일은 UTF-8 결과다. 기준이 비어 있지 않으면 전체 원문 삭제에 해당하는 **명시적 제안**이 되며, 파일 자체가 없어진 `Missing`과 다르다. CSV 형식이 깨져도 UTF-8이면 `Document::parse`의 결과를 그대로 비교한다. 명령 지원 여부·실행 가능 여부를 판정하거나 행을 고치지 않는다. 호출자가 결과 진단이 필요하면 `diff().target_source()`를 `Document::from_text`로 읽을 수 있다.

BOM 변경은 `ChangePart::Bom`, 줄바꿈 변경은 원문과 물리 행 범위로 드러난다. 모든 줄의 CRLF 변환, BOM 제거, 마지막 줄바꿈 제거를 정규화해 숨기지 않는다. `DocumentDiff`의 구간·행 ID·슬롯·범위와 적용 규칙은 [hbs_doc 접점 8절](hbs_doc.md#8-행-비교와-선택-적용-t012-제안)을 그대로 따른다. 양쪽 RowId가 동일한 논리 행이라는 추정은 하지 않는다.

`Collection::extras`는 첨부 이름과 루트 소유 표시를 제외한 항목의 `ExtraListing`이다. Windows에서 이 제외 비교는 `CompareStringOrdinal`의 대소문자 무시 비교를 쓴다. 따라서 첨부 `ä.csv`가 `Ä.csv`로 이름만 바뀌어도 새 파일로 중복 표시하지 않으며, `SS.csv`에 붙인 문서와 별도로 생긴 `ß.csv`처럼 OS ordinal 비교가 구별하는 이름은 목록에서 누락하지 않는다. 준비 때의 보수적 Unicode 대문자 검사를 수집 제외에 재사용하지 않는다.

각 `ExtraEntry`는 원래 이름을 보존하는 `relative_path: PathBuf`, `kind`, `size`를 가진다. Windows의 짝 없는 UTF-16 surrogate가 든 이름도 손실 변환 없이 보관한다. 종류는 `File`, `Directory`, `Link`, `Other`이며 일반 파일에만 `Some(byte_length)`가 있다. 폴더·링크·그 밖의 항목은 내용 크기를 알 수 없으므로 `None`이고 0으로 표시하면 안 된다.

목록은 각 폴더의 `OsString` 순서로 정렬한 깊이 우선 순회다. 일반 폴더 안은 재귀 열거하지만 파일 내용은 읽지 않는다. 링크는 항목 자체만 기록하고 내려가지 않는다. 검사 뒤 폴더가 링크로 바뀌어도 그 대상의 항목을 열거하지 않는다. 열린 폴더 handle의 재확인에서 링크가 관찰되면 그 경로의 `Link` 오류를 기록하고, 열기·열거에 실패하면 원래 IO 오류를 기록한다. 이미 얻은 `Directory` 항목과 그 경로의 오류가 함께 있을 수 있으므로 항목의 종류만 보고 재귀 수집이 성공했다고 판단하면 안 된다. 첨부 자리가 폴더로 바뀌면 그 자리 자체는 첨부의 `Unreadable`에 있고 안의 새 항목은 목록에 들어갈 수 있다. 일반 파일도 문서로 해석하거나 제안에 넣지 않으므로 적용할 수 없다. metadata·열거 오류는 `errors`에 경로와 함께 남고, 항목·깊이 한도 초과는 `truncated=true`다. 이 두 값을 확인하지 않고 전체 목록이라고 표시하면 안 된다.

수집은 쓰지 않는다. 파일시스템이 동일하고 IO가 성공한다면 반복 수집은 같은 순서·상태·바이트·변경 구간을 반환한다. 동시 수정 중인 여러 파일을 하나의 원자적 파일시스템 스냅샷으로 만드는 API는 아니다. 디렉터리 열거가 반환하는 metadata도 파일의 현재 정보보다 늦을 수 있다. 따라서 관찰한 이름·종류·크기의 조합이 모두 한 시점의 상태라는 뜻은 아니다.

## 5. 한도와 비용

| 상수 | 값 | 이유와 한도 도달 시 결과 |
|---|---|---|
| `MAX_RESULT_BYTES` | 1,048,576바이트(1 MiB), 파일별 | 원시 버퍼를 파싱·비교하기 전 제한해 작은 메모리 환경의 큰 결과를 차단한다. 초과하면 `TooLarge`. hilbench나 TC 형식의 최대 크기라는 뜻은 아니다. |
| `INVALID_UTF8_EXCERPT_BYTES` | 64바이트 | 인코딩 오류의 바이트 근거를 남기되 잘못된 전체 결과를 보관하지 않는다. |
| `MAX_EXTRA_ENTRIES` | 256 | 파일 목록 항목과 오류를 합친 한도. 한도를 넘긴 사실은 `truncated`로 남긴다. |
| `MAX_EXTRA_DEPTH` | 32 | 루트 깊이를 0으로 한 재귀 탐색 한도. 해당 깊이에서 발견한 폴더 자체는 표시하고 그 안으로 더 내려가지 않으며 `truncated`를 남긴다. |

한도는 설정이 아닌 코드 상수이며 ST-3에 따른 이유를 소스 주석에도 남긴다. 파일은 metadata 검사와 별개로 최대 `MAX_RESULT_BYTES + 1`바이트까지만 읽어 수집 중 크기 변화에도 원시 버퍼가 무한 증가하지 않게 한다. metadata 이후 성장으로 한도를 넘겼을 때 반환된 크기는 실제 읽은 하한일 수 있다. Windows에서는 읽는 동안 파일 쓰기·삭제 공유를 허용하지 않는다.

목록은 전체 경로를 무제한 벡터에 쌓고 나중에 자르지 않는다. Windows 열거는 128 KiB 버퍼를 재사용한다. u16 바이트 길이로 표현하는 최대 65,534바이트의 UTF-16 이름과 레코드 머리를 함께 담는 고정 작업 메모리이며 디렉터리 크기에 비례해 늘리지 않는다. 폴더별로 남은 출력 예산에 해당하는 앞쪽 항목만 유지한다. 열거 시간은 폴더 항목 수에 비례할 수 있다. 파일 비교의 최악 시간은 `hbs_doc` 접점 8.4의 행 수 곱에 비례하며 1 MiB 제한은 응답시간 보장이 아니다. 기준 스냅샷 수·크기와 보관한 제안 수의 총합은 호출자가 관리한다.

## 6. 선택 반영과 낡음

`Proposal::freshness`는 표시용 revision 검사다. `apply`에서도 현재 Editor revision을 다시 검사한다. 다르면 `ApplyError::Stale { base, current }`이며 원문·행 ID·undo·redo·revision을 바꾸지 않는다. 내용이 우연히 원래와 같아도 편집·undo 이후 revision이 달라졌으면 낡음이다(I3).

revision이 같으면 T062의 미확정 표시 검사를 한다. 고른 구간 가운데 표시가 든 구간이 있으면 `ApplyError::Unconfirmed { changes }`로 모두 알리고 아무 편집도 하지 않는다(12.4절). 표시가 없는 선택만 `Editor::apply_diff`를 정확히 한 번 호출한다. 원문이 다르면 `ApplyError::Diff(DiffApplyError::BaseMismatch)`가 그대로 올라온다. 모르는 구간 인덱스, 중복 선택, 편집 엔진 거절도 `Diff` 안에 보존한다. 빈 선택은 현재성·기준 바이트 검사 후 무변경이며 이력을 만들지 않는다. 선택한 모든 구간은 한 번의 undo로 함께 되돌아가고 선택하지 않은 바이트는 그대로다(AI-4). 부분 적용 뒤 나머지를 같은 제안으로 다시 적용하려 하면 revision이 바뀌었으므로 낡음이다.

제안은 수집한 원문을 소유한다. `apply`는 작업공간 파일을 다시 열지 않으므로 수집 뒤 파일이 바뀌거나 공간을 정리해도 제안의 내용은 바뀌지 않는다. 이 적용은 메모리의 Editor 편집이며 사용자 파일 저장은 호출자의 별도 동작이다.

## 7. 경로 검사와 정리 실패

Windows에서는 로컬 드라이브 루트에서 시작해, 열린 부모 handle을 기준으로 단일 이름씩 `NtOpenFile`로 연다. `FILE_OPEN_REPARSE_POINT`로 항목 자체를 열고 handle의 metadata에서 모든 reparse point와 비디렉터리를 거절한다. 앞서 검사한 조상의 절대 경로로 자식을 다시 열지 않으므로 고정을 얻는 도중의 일시 junction 전환·원복이 다른 트리로 유도하지 않는다. 조상은 READ·WRITE를 공유하고 DELETE는 공유하지 않는다. 작업공간 루트는 READ만 공유한다. 열린 자식이 조상을 비어 있지 않게 유지하므로 정상적인 reparse 전환과 이름 치환이 막힌다. 링크 검사 전에 canonical 경로로 바꾸지 않는다.

준비 때 비어 있는지 보는 열거와 최초 표시 생성은 열린 루트 handle을 기준으로 한다. 표시는 `NtCreateFile(FILE_CREATE)`로 만든다. 빈 루트가 속성 전용 접근으로 reparse point가 되는 경우에도 링크 대상에 파일을 생성하지 않는다. 이후 표시 handle을 작업 내내 DELETE 공유 없이 유지한다. 수집·정리도 표시를 루트 handle 기준으로 읽고, 표시의 경로·디렉터리 식별자를 검증한 뒤 handle을 유지한다.

새 항목 목록과 정리 실패의 남은 목록은 이 검증된 루트 handle에서 시작한다. 각 폴더는 `GetFileInformationByHandleEx`의 `FileFullDirectoryRestartInfo`(15)로 열거를 시작하고 `FileFullDirectoryInfo`(14)로 이어 간다. 이름·종류·크기는 `FILE_FULL_DIR_INFO` 레코드에서 함께 얻으며, 이름을 얻은 뒤 절대 경로의 metadata를 다시 읽지 않는다. 하위 폴더는 열린 부모 handle 아래의 단일 이름으로 `NtOpenFile`을 호출하고, reparse point와 비디렉터리를 거절한 뒤 그 handle로 열거한다. 열거 전후에도 폴더 handle의 종류를 확인하고, 확인한 링크나 열거 오류는 해당 경로의 오류로 돌린다.

이 API와 클래스·구조체의 근거는 [GetFileInformationByHandleEx](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex), [FILE_FULL_DIR_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_full_dir_info)다. [MS-FSA 2.1.5.6.3](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/fa8194e0-53ec-413b-8315-e8fa85396fd8)는 열린 객체의 `Open.File.DirectoryList`에서 항목을 열거하도록 정의한다. 이 계약에 따라 열린 폴더의 조회는 경로를 다시 해석해 junction 대상에 들어가지 않는다. 전환 후 원복을 모두 발견하는 보장은 아니며, 외부 내용을 결과로 삼지 않는 근거는 반복 검사만이 아니라 객체 handle을 사용하는 데 있다.

데이터 읽기·쓰기·동기화와 내부 트리 삭제는 표준 라이브러리를 사용한다. Windows API 사용은 T033 r4 결정 5의 handle 기준 열기·대상 확인·폴더 열거와 T047 결정 8의 handle 기준 이름 삭제(10절)다. 직접 선언한 API의 공식 문서와 unsafe 전제는 `src/filesystem/windows.rs`에 있다.

첨부와 소유 표시는 `OPEN_REPARSE_POINT`만으로 열고 일반 파일 여부를 확인한 뒤 읽는다. 일반 파일에는 `BACKUP_SEMANTICS`를 사용하지 않는다. 다른 handle이 읽기 공유를 거부하거나 현재 쓰기 접근과 이 모듈의 공유 조건이 충돌하면 파일 열기가 실패한다. 첨부는 `Unreadable`, 표시는 전체 수집·정리 오류이며 OS 종류·번호·원문 메시지를 보존한다. 관리자 권한을 이유로 배타 잠금 너머의 내용으로 제안을 만들지 않는다. 종류·이름·길이 조회는 내용 읽기와 다르다. 배타로 열린 새 파일도 metadata 목록에 나타날 수 있으며, 그 내용은 읽지 않는다.

준비·수집·정리 동안에도 조상 폴더 안의 다른 항목은 만들기·삭제·이름 변경·옮겨 넣기가 가능하다. 이 공유 조건은 내부 트리 전체를 정리하는 동안에도 유지한다. 루트·조상 폴더 자체의 이동·삭제·이름 변경은 막히며, 작업공간 내부에서는 이름 변경과 현재 열린 파일의 쓰기·삭제가 막힐 수 있다. 정리 시간에는 상한이 없지만 그동안 조상 폴더 안의 다른 항목에 대한 쓰기 공유를 막지 않는다.

`cleanup`은 루트를 먼저 `DELETE` 접근 권한을 포함해 열고 소유 검사에 성공해야 처음 삭제를 시작한다. 이미 다른 handle이 루트 삭제를 막고 있으면 내용과 표시를 지우기 전에 오류를 반환한다. 표시가 없거나 다르거나 루트가 링크인 경우에도 아무것도 지우지 않는다. 소유 확인 뒤에는 표시 handle이 루트를 보호하는 동안 기존 루트 handle만 교체해 부모 handle 아래에서 `FILE_DELETE_ON_CLOSE`로 다시 연다. 작업공간 안의 파일·폴더와 링크 항목을 지우되 링크 대상은 따라가지 않는다. 일반 폴더 삭제는 표준 라이브러리의 링크 경쟁 방어가 있는 `remove_dir_all`을 사용한다. 마지막 표시도 루트 handle 아래에서 delete-on-close로 열고 닫으며, 루트 handle을 닫아 검증했던 루트 객체를 제거한다. 루트 고정을 놓은 뒤 그 경로로 다른 폴더를 삭제하는 단계는 없다. readonly 속성을 바꾸거나 다른 경로로 우회하거나 삭제를 재시도하지 않는다.

실패는 `CleanupError { cause, remaining_root, remaining }`다. `cause`는 경로와 종류별 원인이고 IO에는 `ErrorKind`, 원래 OS 오류 번호, 원문 오류 메시지가 남는다. `remaining`은 `Box<ExtraListing>`이다. 삭제 중 실패하면 그 시점까지 일부 항목은 이미 지워졌을 수 있고 남은 목록도 앞 절의 한도·오류를 가진다. 남은 목록을 만드는 도중 하위 폴더가 junction으로 바뀌어도 위의 handle 기반 열거로 링크 너머의 이름·종류·크기를 결과에 넣지 않는다. 소유 검사를 통과하지 못하면 `remaining`을 비워 반환하고 내부를 열거하지 않는다. 이 경우 빈 목록을 정리 완료로 보지 말고 `remaining_root`와 실패 원인을 보여 줘야 한다.

소유 표시는 내용 정리 뒤 마지막에 지운다. 표시에 대한 삭제용 열기 실패 때는 원래 OS 오류를 반환하되, 표시 고정을 놓은 이후이므로 남은 목록은 다시 열거하지 않는다. `File`을 닫을 때 Windows가 삭제 결과를 직접 반환하지 않으므로, 마지막 close 뒤 같은 경로가 여전히 존재하면 `WorkspaceErrorKind::CleanupIncomplete`를 반환한다. 이는 남은 원래 루트이거나 그 자리에 새로 생긴 폴더일 수 있다. 원래 OS 삭제 원인을 안다고 주장하지 않으며, 목록을 열거하거나 그 경로를 다시 지우지 않는다. 존재 확인 자체가 실패하면 그 IO 오류를 보존한다. 호출자는 실패를 숨기거나 표시를 임의로 복구해 다른 폴더를 정리 대상으로 만들면 안 된다.

## 8. 호출자가 가정하면 안 되는 것

- **이 모듈이 만든 파일에 에이전트가 밖에서 새 hardlink를 붙일 수 없다.** 그 새 이름으로도 이 모듈이 쓴 문서 바이트가 보일 수 있다. 이미 밖에 있던 파일을 덮는 경우와 다르며, 에이전트가 제공받은 바이트를 자기가 쓸 수 있는 곳으로 복사하는 것과 같은 결과라서 차단·탐지 대상에서 제외한다(T047 r2 결정 12). [CreateHardLinkW의 공식 설명](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createhardlinkw)은 여러 이름이 같은 파일 데이터와 공유 조건을 갖는다고 한다. 공유를 금지한 handle을 유지한 동안 새 이름 생성까지 성공한 것은 **이 PC에서의 관측**이며 모든 Windows 환경의 보장으로 일반화하지 않는다. 앞 턴에 생긴 외부 이름은 다음 `resync` 때에는 기존 외부 파일이다. 다음 턴은 그 파일에 쓰지 않고 내부 이름만 제거한 뒤 새 파일을 만든다(결정 13, 수용 기준 20).
- **다시 맞춘 뒤에도 그 자리가 그대로다.** 각 문서의 성공은 새 파일에 원문 쓰기·동기화·종류 확인을 마쳤다는 뜻이다. handle을 놓은 뒤 에이전트가 다시 바꾸는 것과 여러 파일 사이의 원자적 스냅샷은 보장하지 않는다.
- **작업공간 밖은 바뀌지 않았다.** 이 모듈은 자기 IO를 제한할 뿐 에이전트를 격리하지 않는다. T003 관측과 ACP 작업 폴더 계약상 `cwd`만으로 외부 접근 차단이 성립하지 않는다. 외부 파일을 감사하거나 복원하지 않는다.
- **변경 없음이면 에이전트가 아무것도 하지 않았다.** 관찰한 종료 시점의 바이트가 같다는 뜻뿐이다. 중간 편집·원복·외부 변경 여부는 알 수 없다.
- **수집된 제안은 현재 문서에 맞는다.** 수집 뒤 사용자가 편집할 수 있다. 표시와 반영 때 같은 Editor의 revision을 검사해야 한다.
- **같은 revision이면 제안과 Editor가 같은 문서다.** `Revision`은 Editor 안에서만 의미가 있다. `AttachmentId`와 Editor의 대응은 호출자의 계약이며 `BaseMismatch`도 이 정체성 검사를 대신하지 못한다.
- **새 파일 목록이 에이전트가 만든 것 전부다.** 작업공간 안의 현재 항목만 제한적으로 관찰한다. 이미 삭제한 파일, 외부 파일, 링크 대상, 한도 밖·읽지 못한 항목은 알 수 없다.
- **수집이 끝난 뒤에도 작업공간이 그대로다.** 에이전트와 자손은 이후에도 파일을 바꿀 수 있다. 제안은 수집한 바이트의 불변 사본이며 이후의 작업공간 상태를 보장하지 않는다.
- **쓰는 중인 파일에서 읽은 바이트가 한 순간의 완성본이다.** 결과와 목록은 원자적 스냅샷이 아니다. 파일 내용이나 metadata의 모든 동시 변경·전환 후 원복을 탐지하지 않는다. 읽은 바이트를 정규화하거나 성공한 편집의 증거로 바꾸지 않는다.
- **소유 표시와 경로 검사는 공격자 인증이나 완전한 파일 격리다.** 표시는 비밀이 아니며 위조 방지나 hardlink의 외부 별칭 판별 기능은 없다. hardlink 삭제는 내부 이름만 제거하고 공유 파일의 속성을 변경하지 않는다.
- **관리자인 다른 프로세스의 고정 우회까지 막는다.** 관리자 권한으로 이 모듈의 공유 고정을 넘는 경우는 보장하지 않는다. 일반 파일 내용 읽기와 handle 상대 열기에는 백업 의도를 사용하지 않으며, 다른 handle의 배타 잠금은 원래 IO 오류로 드러낸다. 드라이브 루트의 표준 라이브러리 디렉터리 열기에만 `BACKUP_SEMANTICS`를 사용한다. 모든 ACL·파일시스템 조합을 검증한 것은 아니다. root identity 조회나 handle 기반 열거를 지원하지 않거나 권한이 부족하면 IO 오류로 끝내며 경로 기반 조회로 대신하지 않는다.
- **변경 제안은 TC의 유효성 또는 HW 결과다.** 원문 비교일 뿐이다. 미지원 명령·깨진 행·미확정값을 자동 수리하지 않으며 hilbench 검사·실행·장비 판정도 하지 않는다.

## 9. 다른 작업이 쓸 fixture

`hbs_agent::fixtures::BASE`와 `TARGET`은 파일 IO 없이 쓸 수 있는 작은 가짜 주석 문서다. 두 개의 같은 행을 사이에 둔 세 변경 구간을 가지므로 전체·빈·부분 선택과 한 번의 undo 검증에 쓸 수 있다. 둘 다 LF이며 끝 줄바꿈이 있다. 별도의 실제 장비 값이나 사용자 경로는 없다.

다음은 이미 존재하는 빈 절대 경로를 받는 계약 시험 예시다. 가운데 `std::fs::write`는 실제 에이전트를 실행하지 않고 시험이 턴 결과를 만드는 부분이다. 제품의 선택·승인·저장 흐름은 호출자가 연결한다.

```rust
use std::path::Path;
use hbs_agent::{Attachment, AttachmentId, DocumentResult, Workspace, fixtures};
use hbs_doc::{Document, Editor};

fn proposal_fixture(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut editor = Editor::new(Document::parse(fixtures::BASE)?);
    let workspace = Workspace::prepare(root, vec![Attachment {
        id: AttachmentId(1),
        name: "fake.csv".into(),
        document: editor.snapshot(),
        revision: editor.revision(),
    }])?;
    std::fs::write(root.join("fake.csv"), fixtures::TARGET)?;
    let collected = workspace.collect()?;
    Workspace::cleanup(root)?;
    if let Some(document) = collected.documents.first() {
        if let DocumentResult::Proposal(proposal) = &document.result {
            proposal.apply(&mut editor, &[1])?; // 사용자가 가운데 구간을 골랐다는 시험 입력
            editor.undo()?; // 선택한 구간을 한 번에 복원
        }
    }
    Ok(())
}
```

계약 시험은 `crates/hbs_agent/tests/`에 있다. 실제 에이전트·hilbench·네트워크·장비·sleep 없이 시험 코드가 작은 작업공간 파일을 바꾼다. 이름·바이트의 작은 결정적 임의 입력, BOM·혼합 줄바꿈·끝 줄바꿈, 낡음·기준 불일치·부분 적용, 크기·목록 한도와 소유 표시를 검증한다. 링크 생성 가능 여부와 정리 뒤 잔여 폴더 확인은 T033 보고서에 기록한다.

T047의 `src/filesystem/resync_tests.rs`는 파일 symlink를 실제로 만든다(결정 9, 수용 기준 7·10). [Rust `symlink_file`의 권한 제약](https://doc.rust-lang.org/std/os/windows/fs/fn.symlink_file.html#limitations)에 따라 개발자 모드, `SeCreateSymbolicLinkPrivilege`, 관리자 실행 등 symlink 생성이 허용된 Windows 맥락이 필요하다. 생성할 수 없으면 시험을 건너뛰지 않고 준비 단계에서 실패하며, 메시지에 권한 전제·링크와 대상 경로·OS 오류의 종류, 번호, 원문을 남긴다(T047 r3 결정 1). 시험이 권한이나 시스템 설정을 바꾸지는 않는다.

## 10. 작업공간 다시 맞추기 (T047)

`resync`는 같은 `Workspace` 값과 루트를 대화 동안 유지하며 호출한다. 관리하는 이름의 이력이 그 값 안에 있으므로 다른 프로세스가 경로만으로 다시 맞추는 표면은 없다. `cleanup`의 경로만 받는 재시작 정리 계약은 그대로다. 입력은 기존 `Attachment`이고 이름/ID 검증도 `prepare`와 동일하다(3절).

### 10.1 문서별 결과와 자리별 처리

| 표면 | 의미 |
|---|---|
| `Resync { documents, retired }` | 이번 첨부 결과와 이번 이름 집합에서 빠진 기존 이름의 제거 결과. |
| `ResyncedDocument { id, name, base_revision, result }` | 이번 입력 순서. `result: Result<(), ResyncError>`이고 성공한 문서의 기준은 이번 스냅샷과 revision이다. |
| `RetiredAttachment { id, name, result }` | 이전 관리 순서. 이름이 이미 없으면 성공이다. 이름 변경 시 이전 이름은 여기에, 새 이름은 `documents`에 나온다. |
| `ResyncError { path, kind }` | 실패한 자리와 구분 가능한 원인. 외부 파일의 내용·크기·식별자는 결과로 내지 않는다. |

입력 전체를 검증하고 Windows 대소문자 비교를 마친 뒤 루트·조상·소유 표시를 검사한다. 이 단계의 실패는 전체 `Err(WorkspaceError)`다. 디스크와 `Workspace` 값을 바꾸지 않으며 그전 성공 호출의 기준본도 남는다. 이를 이번 턴의 준비 성공으로 해석하면 안 된다.

검사가 끝나면 이번 이름 집합에 없는 이전 이름을 먼저 처리하고, 이번 첨부를 입력 순서대로 처리한다. 이름의 대응은 `CompareStringOrdinal`의 대소문자 무시 비교다. 같은 이름을 다른 ID로 붙이면 이번 문서가 그 자리를 사용하며 별도의 제거 결과는 만들지 않는다. 입력 안의 중복 ID/이름은 먼저 거절한다. 하나가 실패해도 나머지를 처리하므로 호출자는 **두 목록 모두** 확인해야 한다. 자동 rollback·재시도는 없다.

| 관찰한 자리 | 이번 첨부 | 이번에 빠진 이전 이름 |
|---|---|---|
| 없음 | 새 일반 파일 생성 | 제거 성공 |
| 이 값이 관리하던 이름의 일반 파일/hardlink | 그 이름만 제거하고 새 일반 파일 생성. 기존 파일에 데이터·속성을 쓰지 않는다 | 그 이름만 제거 |
| 새 이름에 있는 일반 파일/hardlink | `Occupied`. 이름과 바이트를 그대로 둔다 | 해당 없음 |
| 파일 symlink, junction, 그 밖의 reparse point | 대상에 들어가지 않고 그 이름만 제거한 뒤 새 일반 파일 생성 | 링크 이름만 제거 |
| 일반 폴더 | `Directory`. 폴더와 내용을 남긴다 | `Directory`. 폴더와 내용을 남긴다 |
| 위 종류로 다룰 수 없는 항목 | `Other` | `Other` |

확인 뒤 정체성/종류가 바뀌면 `Changed`, OS가 열기·삭제·생성·쓰기·동기화를 거절하면 `Workspace(WorkspaceErrorKind::Io(IoFailure))`다. IO에는 원래 `ErrorKind`, OS 번호, 원문 메시지가 남는다. `Workspace(...)`는 재사용한 helper의 다른 원인도 보존한다. 공유 충돌로 종류를 확인할 수 없으면 추정하지 않고 IO 오류로 낸다. 삭제와 생성 사이에 들어온 항목은 `FILE_CREATE` 오류로 남기며 덮어쓰거나 다시 지우지 않는다. Windows 밖에서는 handle 상대 조작을 대신 구현하지 않고 문서별 `Unsupported` IO 오류를 낸다.

### 10.2 일부 실패 뒤의 상태

문서별 처리에 들어간 호출 뒤 `collect`의 비교 대상은 **이번 호출에서 성공한 문서만**이다. 실패한 첨부는 `Resync.documents`의 오류에 남고 이후 `collect.documents`에는 나오지 않는다. 남은 파일/폴더는 기존 `collect.extras` 규칙으로 보인다. 그 바이트를 이번 기준본으로 삼거나 실패한 문서에 대해 이전 기준본으로 제안을 만들지 않는다. 성공한 다른 문서는 새 revision 기준으로 수집한다.

성공적으로 제거한 이전 이름은 관리 이력에서도 빠진다. 제거하지 못한 이전 이름과 이전부터 관리하던 첨부 이름은 소유 이름 이력에 남는다. 이번에 파일을 생성했지만 쓰기/동기화가 실패한 경우도 그 이름은 이력에 남되 비교 기준은 등록하지 않는다. 이후 호출자가 **명시적으로** 다시 호출하면 자기 부분 파일을 복구하거나 남은 이전 이름을 다시 처리할 수 있다. 이는 매번 handle로 검사할 내부 자리의 기록이지 외부 파일을 소유한다는 뜻이 아니다. 새 이름의 기존 일반 파일을 `Occupied`로 거절한 경우에는 이력에 넣지 않는다.

쓰기 실패 때 이미 제거한 파일이나 생성한 부분 파일을 복원하지 않는다. 경로·원인을 반드시 표시해야 한다. 쓰는 데이터는 `Document::as_bytes()` 그대로다. 입력/관리 이름 수에 비례한 이력과 결과만 보관하며 전체 트리를 열거하지 않고 다른 항목의 내용을 열어 읽지 않는다. 전체 문서 수·크기 예산은 기존 준비처럼 호출자가 관리한다.

### 10.3 동시 변경과 Windows 근거

에이전트 트리가 살아 있고 루트·조상·내부 항목을 바꿀 수 있다는 결정 1을 전제로 한다. 이 조작 전에 이미 밖에 있던 파일의 바이트를 바꾸거나 지우지 않고, 링크 너머의 내용/metadata를 결과로 내지 않는다(결정 2·13). 새 외부 이름, 표시 위조, 관리자 프로세스의 고정 우회는 8절의 보장 밖이다.

루트까지는 기존의 부모 handle 기준 단일 구성요소 열기·reparse 검사·소유 표시 검증을 재사용한다. `resync`의 루트는 조상과 같이 READ·WRITE를 공유하고 DELETE를 공유하지 않는다. 검증한 표시 handle을 호출 내내 유지하므로 루트를 비우거나 다른 폴더/링크로 바꿀 수 없다. 조상 폴더 안에서 다른 프로세스의 만들기·삭제·이름 변경·옮겨 넣기가 가능하다. 내부 이름도 바뀔 수 있다고 보고 항목마다 보호를 얻는다. 기존 `prepare`·`collect`·`cleanup`의 공유 조건은 바꾸지 않는다.

각 항목은 루트 handle 아래에서 `NtOpenFile(FILE_OPEN_REPARSE_POINT)`로 연다. 최초 handle은 속성 조회만 요청하고 모든 공유를 허용한다. 다음 열기는 데이터 읽기 권한(폴더에서는 같은 비트의 열거 권한)과 DELETE를 요청하고 WRITE·DELETE 공유를 거절한다. **내용은 읽지 않는다.** 두 handle의 file ID와 종류가 같아야 삭제한다. 최초 handle을 비교가 끝날 때까지 유지해 ID 재사용과 바꿔치기를 구별한다. 그 뒤 최초 handle만 놓고, 고정한 handle의 종류를 재확인하여 그 handle에 삭제를 지정한다. readonly 속성이나 ACL은 바꾸지 않는다.

`SetFileInformationByHandle(FileDispositionInfo)`로 삭제를 지정하고 handle을 닫는다. 내부 이름이 여전히 남아 있거나 새 항목이 들어왔으면 원인을 반환하며 재시도하지 않는다. 새 파일은 루트 handle 아래의 `NtCreateFile(FILE_CREATE)`로 만들고 handle을 놓지 않은 채 표준 라이브러리로 원문을 쓰고 동기화한다. **시작 때 존재했던 파일에는 쓰지 않는다.** 앞 턴에 외부 hardlink가 붙은 파일도 내부 이름만 제거하고 새 파일로 바꾼다(결정 13).

일반 파일 열기에 백업 의도를 사용하지 않는다. 배타 잠금은 원래 공유 오류로 올라오고 권한을 켜거나 상승하지 않는다. 지원하지 않는 파일시스템 기능이나 권한 문제는 오류이며 다른 경로나 API로 우회하지 않는다.

| API/계약 | 공식 근거와 쓰임 |
|---|---|
| `NtOpenFile`, `NtCreateFile`, 공유·생성 옵션 | [NtOpenFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntopenfile), [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile). 부모 handle 아래의 단일 이름으로 항목 자체를 열며 `FILE_CREATE`는 기존 이름을 거절한다. 기존 직접 선언 재사용. |
| `GetFileInformationByHandleEx(FileIdInfo)` | [API](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex), [FILE_ID_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info). 볼륨 번호와 128비트 ID 비교. 기존 직접 선언 재사용. |
| **추가: `SetFileInformationByHandle(FileDispositionInfo)`** | [API](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle), [FILE_DISPOSITION_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_disposition_info). DELETE 접근의 열린 handle에 단일 BOOLEAN `DeleteFile=true` 전달. 직접 선언/unsafe 전제는 `filesystem/windows.rs`. |
| 삭제는 열린 이름을 대상으로 한다 | [MS-FSA 2.1.5.15.3](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/386d9ec5-e0f6-4853-b175-c05be01419e0)는 `Open.Link`의 삭제 표시와 readonly/비어 있지 않은 디렉터리의 실패를 정의한다. [2.1.5.5](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/d142c93a-72bc-4b05-9d96-8e00371c3308)는 닫을 때의 링크 제거를 정의한다. |

모든 파일시스템/권한 조합이나 종류 확인 뒤의 모든 일시 전환을 관측한다는 보장은 아니다. 외부 기존 파일을 보호하는 근거는 반복 검사만이 아니라, 기존 객체에는 쓰지 않고 삭제도 검증한 handle에만 지정하며 새 파일만 쓰는 것이다.

`fixtures::BASE`/`TARGET`을 턴별 스냅샷으로 재사용할 수 있다. `crates/hbs_agent/tests/workspace_resync.rs`는 공개 표면의 준비 → 턴별 다시 맞추기 → 결과 확인 → 수집 → 정리를 연결하는 가짜 fixture다. 경쟁·실제 잠금·쓰기 실패·조상 비간섭 시험은 `src/filesystem/resync_tests.rs`에 있다.

## 11. 대화와 턴의 조율 (T046)

`hbs_agent::conversation`은 대화 하나에 ACP 세션 하나와 `Workspace` 값 하나를 소유한다. gpui, 실행기, 타이머, 재시도, 자동 적용은 없다. 호출자가 future와 `acp::Events`를 함께 구동하고, 필요한 권한 결정을 전달한다. 파일 IO와 비교는 호출자가 선택한 백그라운드 작업에서 구동하며 UI 프레임에서 호출하지 않는다.

### 11.1 공개 표면과 대화 열기

| 표면 | 계약 |
|---|---|
| `Open { launch, knowledge_executable, snapshot_path, snapshot, meta }` | 호출자가 제공한 ACP 실행 요청, 지식 통로 실행 파일의 절대 경로, 작업공간 밖 스냅샷 절대 경로, `hbs_knowledge_mcp::Snapshot`, 선택적 raw `session/new._meta`. 경로와 값은 탐색하거나 설정에서 읽지 않는다 |
| `Conversation::open(Open).await` | 확인·준비·스냅샷 쓰기·프로세스 실행을 순서대로 수행한 뒤 `Opening`을 반환한다. 전송과 세션 초기화의 완료는 아래 completion으로 확인한다 |
| `Opening { events, completion }` | `events: acp::Events`와 `completion: BoxFuture<'static, Result<Conversation, OpenError>>`. 호출자는 둘을 함께 구동한다. completion이 initialize 성공 뒤 session/new를 한 번 보내고 열린 Conversation을 반환한다 |
| `Conversation::turn(&mut self, Vec<Attachment>, &[Box<RawValue>])` | 턴의 준비와 프롬프트를 조율하는 `Turn`을 반환한다. 프롬프트 내용은 호출자가 준 그대로다. 한 대화에는 한 턴만 진행한다 |
| `Conversation::turn_with_context(&mut self, Vec<Attachment>, &[AttachmentScope], &str)` | T062의 범위 검증과 문맥 생성 후 같은 첨부로 턴을 시작한다. `Result<Turn<'_>, ContextTurnError>`. 문맥 실패는 resync·프롬프트 전에 반환한다(12절) |
| `Turn` | `Future<Output=Result<TurnReport, TurnStartError>>`. 대화를 가변으로 빌리므로 구동 중 다음 턴의 resync와 대화 close를 함께 호출할 수 없다. `decide`와 `cancel`로 현재 턴에만 결정을 보낸다 |
| `Conversation::resume_turn()` | 놓은 Turn의 응답과 수집을 다시 구동한다. 프롬프트를 재전송하지 않는다 |
| `Conversation::close(self).await` | 대화 소유권을 소비한다. 프로세스 회수 → 작업공간 정리 → 스냅샷 정리의 단계별 결과를 `CloseReport`로 반환한다 |
| `workspace()`, `pid()`, `is_usable()` | 같은 작업공간 경로, 자기 프로세스 ID, ACP 대화의 현재 사용 가능 여부. 초기화와 세션 원문은 공개 `initialization`, `session` 값에 보존한다 |

`TurnStartError`는 `TurnInProgress`, `NoPendingTurn`, `ConversationUnavailable`을 구분한다. `OpenFailure`는 확인 없음, 지식 통로 실행 파일, 스냅샷 직렬화·인자·파일, 작업공간, ACP 실패를 각각 구분하며 원래 오류를 보존한다. `OpenError.cleanup: Box<CloseReport>`와 `CloseReport`는 작업공간·스냅샷 경로와 `process`, `preparation`, `workspace`, `snapshot`의 결과를 담는다. `preparation`은 빈 작업공간의 소유 표시를 만드는 도중 실패했을 때 이번에 만든 표시만 제거한 결과다. `Step::NotNeeded`는 그 단계를 수행할 소유물이 없었다는 뜻이고, `Step::Finished(Result)`는 실제 시도의 성공 또는 실패이며, `Step::ProcessNotReaped`는 회수 증명이 없어 작업공간 삭제를 시작하지 않았다는 뜻이다. 셋을 성공 하나로 합치지 않는다.

지식 통로 실행 파일은 문자열로 표현할 수 있는 절대 `.exe` 일반 파일이어야 한다. 스냅샷 부모 경로는 3절·7절의 로컬 드라이브 경로와 reparse 거절 규칙을 따르고, 마지막 파일 이름은 3절의 한 구성요소 이름 규칙을 따른다. 지원하지 않는 경로를 탐색·정규화한 다른 자리로 대체하지 않는다.

대화 열기의 순서는 T046 결정 6·8·11·12다.

1. 이번 `launch.confirmation`이 `Some(UserConfirmedMcpInheritance)`인지 확인한다. 확인이 없으면 프로세스를 띄우거나 작업공간·스냅샷에 쓰지 않고 사용 불가 원인을 반환한다. 확인을 받고 경고를 보이는 것은 화면의 일이다. 모듈은 확인을 저장하거나 다음 대화에 재사용하는 상태를 두지 않는다.
2. 호출자가 준 빈 작업공간을 첨부 0개로 한 번 준비한다. 공개 `Workspace::prepare(root, vec![])`와 같은 경로·빈 폴더 검사와 표시 초기화를 공유하며, 대화 내부 진입점은 표시 쓰기 실패 때 이번에 생성한 표시 handle만으로 정리하고 그 결과를 `preparation`에 더한다. 이 경우 호출자가 준 원래 빈 루트는 남긴다. 공개 `Workspace::prepare`의 부분 실패 계약은 바꾸지 않는다. 첫 턴을 포함해 첨부는 매번 `resync`로 넣으며, 대화 동안 이 루트와 Workspace 값을 유지한다.
3. `encode_snapshot`의 바이트를 지정된 새 스냅샷 파일에 쓴다. 지식 통로 실행 파일이 없거나 상대 경로이면 사용 불가다. 스냅샷 자리가 작업공간 안이거나 이미 있거나, 직렬화·파일 쓰기가 실패하면 프로세스 실행으로 진행하지 않는다. 기존 스냅샷을 덮어쓰거나 다른 자리로 대신하지 않는다.
4. 작업공간을 현재 폴더로 에이전트를 한 번 띄운다. 부모 환경을 상속하고 호출자가 준 덮어쓰기 쌍만 접점 10에 전달한다. 이 모듈은 환경 변수를 읽지 않는다.
5. completion과 events를 함께 구동해 `initialize`와 `session/new`를 순서대로 한 번씩 완료한다. 클라이언트 능력은 빈 객체 그대로다. `session/new.cwd`는 같은 작업공간이며 `mcpServers`에는 지식 통로의 stdio 항목이 정확히 하나다. command는 호출자가 준 경로, args는 `server_args(snapshot_path)`의 결과, env는 빈 목록이다. 주어진 `_meta`는 그대로 전달하고 없으면 생략한다.

`OpenError`는 원래 실패와 이미 수행한 정리 결과를 함께 보존한다. 빈 폴더가 아니라는 준비 거절에서는 기존 내용을 정리하지 않는다. 새 스냅샷의 쓰기가 실패하면 생성 handle을 소유한 채 작업공간을 먼저 정리하고 그 뒤 부분 스냅샷을 정리한다. 초기화·세션 열기 실패는 ACP의 소유 트리 회수를 먼저 마친 뒤 작업공간과 스냅샷 정리를 시도한다. 단순 준비 거절과 정리 실패를 성공한 대화로 바꾸지 않는다. 비정상 종료나 future 포기로 남은 파일을 다음 시작에 찾아 정리하는 일은 호출자의 책임이다. Drop을 명시적인 단계별 정리 완료로 해석하면 안 된다.

지식 스냅샷은 대화를 열 때 한 번만 쓴다. 이후 턴의 시작에는 문서만 다시 맞추며 스냅샷을 갱신하지 않는다. 지식 통로 서버를 띄우는 주체는 에이전트다. 이 모듈은 서버를 별도로 띄우거나 서버의 읽기 성공을 확인하지 않는다. 스냅샷 문제는 지식 통로의 initialize 오류 `-32020`으로 알려지며, 실제 에이전트가 그 오류를 사용자에게 전달하는지는 연동 미검증이다(접점 11).

### 11.2 한 턴과 준비 실패

턴의 순서는 `resync` → prompt 한 번 → 사건과 응답 구동 → 응답 또는 전송 종료 확인 → `collect` 한 번 → 결과다. `TurnReport`는 작업공간, 붙인 파일의 경로, 원래 `Resync` 두 목록, ACP 결과 또는 오류, 원래 `Collection` 또는 수집 오류, 새 항목의 경로별 묶음, 취소 여부와 대화 사용 가능 여부를 담는다. 원문과 revision, 문서별 실패, 목록의 잘림과 오류를 버리지 않는다.

| 준비 결과 | 그 턴의 처리 |
|---|---|
| `resync` 전체 `Err(WorkspaceError)` | 준비 실패. 원인 보존. 프롬프트와 수집 없음 |
| `Resync.documents`에 하나라도 실패 | 준비 실패. 성공한 다른 문서도 포함해 두 목록을 모두 반환. 프롬프트와 수집 없음 |
| 이전 이름 제거 실패가 `Directory` | 경고를 보존하고 이번 첨부로 진행. 폴더와 내용을 자동 삭제하지 않음 |
| 이전 이름 제거 실패가 `Changed`, 일반 IO 오류, 그 밖의 실패 | 준비 실패. 이전 문서 바이트가 남았을 수 있으므로 프롬프트와 수집 없음 |
| 이번 문서 전부 성공하고 차단하는 제거 실패 없음 | 준비한 문서들의 이번 revision을 기준으로 프롬프트를 전송 |

준비가 실패하면 `prompt`와 `collection`이 `None`이다. 빈 문서 목록이나 `Unchanged`로 대체하지 않는다. 명시적으로 다음 턴을 시작할 수 있으나 실패한 호출을 자동 재시도하지 않는다. 이전 제안은 호출자가 보유한다. 턴 중과 턴 사이의 Editor 편집을 잠그지 않으며, 결과의 제안은 그 턴 시작 revision에 묶인다. 선택 반영은 `Proposal::apply`가 현재 revision과 T062의 미확정 표시를 다시 확인한다.

Turn을 놓는 것은 원격 취소가 아니다. 진행 중인 응답은 Conversation에 남으며 `resume_turn`으로 이어서 구동한다. 그동안 새 턴은 `TurnInProgress`로 거절되어 다음 `resync`가 시작되지 않는다. close는 자기 트리를 회수한 뒤 파일 정리로 진행한다. 작업공간의 resync·collect·cleanup은 중첩되지 않는다.

### 11.3 권한, 취소와 턴 이후 상태

사건은 기존 `acp::Event` 그대로다. 결정이 필요한 `AwaitingDecision`을 받으면 호출자가 `Turn::decide`로 답할 때까지 원격 턴이 기다릴 수 있다. 모듈이 자동으로 일회 허용을 고르거나 "항상" 선택지를 고르지 않는다. 셸 실행, 작업공간 밖·상대 경로, 장치 이름 구성요소는 고정 거절이다. 유휴 시간에도 Events를 구동해야 턴 밖 권한 요청에 오류 답을 보낼 수 있다.

취소는 한 번만 전송되고 미결정 권한에는 모두 `cancelled`가 한 번 나간다. 선택·취소 future의 쓰기 결과를 확인한 뒤에도 원래 턴과 Events를 구동해야 한다. 취소 자체는 완료 응답이 아니며 파일 변경의 원복도 아니다. 프롬프트 응답 또는 전송 종료를 본 뒤 수집하고, `TurnReport.cancelled`에 취소한 턴임을 남긴다. 거절할 선택지가 없어 정책이 턴을 취소한 경우도 포함한다. 취소된 턴의 제안도 사용자가 선택할 때만 반영할 수 있다(T046 결정 4).

`Client::cancel`과 `Turn::cancel`의 중복 호출은 **진행 중인 취소된 턴**에는 `AlreadyCancelled`, 완료 응답 또는 전송 종료가 관측되어 활성 턴이 없어졌으면 `WrongPhase`다. 둘 다 추가 전송하지 않는다. 호출자가 prompt/Turn future를 아직 소비하지 않았어도 공유 응답의 완료를 확인하므로, 취소 쓰기 future의 완료만으로 다음 취소의 오류 종류를 정할 수 없다. `is_cancelled()`와 `TurnReport.cancelled`는 활성 여부와 별개로 취소 사실을 보존한다. 다음 프롬프트를 큐에 넣을 때 클라이언트의 취소 표시를 초기화하며, 이미 받은 보고서는 바꾸지 않는다(T095: 기존 동작 명시).

| 실패 | 다음 상태 |
|---|---|
| 준비 실패 | 그 턴만 종료. 프롬프트·수집 없음. 원인 해결 뒤 다음 턴을 명시적으로 시작할 수 있음 |
| 프롬프트 내용의 로컬 오류 또는 에이전트의 JSON-RPC 거절 | 오류와 원문 보존. 사용 가능한 세션에서는 다음 턴을 명시적으로 시작할 수 있음 |
| 응답의 정지 사유·형태 오류 | 성공한 턴으로 바꾸지 않음. 전송이 살아 있으면 다음 턴 가능 |
| 응답 없이 전송 종료 | `NoResponse`와 소유 트리 회수 결과 보존. 대화 재사용 불가. 재연결·세션 다시 열기·재전송 없음 |
| 수집 전체 실패 | 제안 없음, 수집 원인 보존. 전송 사용 가능 여부와 별개이며 자동 재수집 없음 |
| 첨부 하나의 읽기 실패·없어짐·UTF-8 오류·크기 초과 | 기존 문서별 결과 그대로. 다른 문서의 결과와 제안을 버리지 않음 |

시간 상한은 없다. 권한 결정을 기다리거나 취소 후 응답이 없는 턴은 원격 응답 또는 전송 종료를 기다리며, 호출자는 대화를 닫아 자기 트리를 회수할 수 있다. 가짜 에이전트를 기다리는 시험의 상한은 T040·T056 감독에만 있고 제품 계약과 다르다.

### 11.4 제안에 들지 않은 것의 경로별 표시

`Collection.extras` 원본은 그대로 둔다. 조율 결과의 `ExtraGroup { path, entries, errors, preparation_failure }`은 같은 절대 경로의 항목과 오류를 함께 보여 주기 위한 별도 묶음이다. 부모 목록에서 본 `Directory` 항목과 뒤에 확인한 `Link` 오류가 같은 경로에 있어도 둘 다 남긴다. 오류가 있는 묶음을 종류만으로 정상인 폴더로 표시하면 안 된다. 새 목록의 `truncated`도 원본대로 확인한다(T033 r4 관찰 1).

대화의 앞선 `resync`가 실패했던 자리와 같은 경로에는 그 준비 실패 사실을 함께 전달한다. 실패 이력은 경로별 최근 실패 하나이며 해당 자리의 다시 맞추기 또는 제거가 성공하면 지운다. 반복 실패마다 이력을 계속 쌓지 않고 호출자가 붙인 이름 수에 비례해 보관한다. 특히 새 파일을 만든 뒤 쓰기에 실패한 부분 파일은 이후 수집에서 extras로 보일 수 있다. 이를 에이전트가 만든 파일이라고 단정하지 않는다(T047 r2 관찰 4, T046 결정 13). 새 항목 목록은 현재 수집에서 보인 제안 밖 항목이며, 이번 턴에 새로 만들어졌다는 출처 증명이 아니다. 그 내용은 읽거나 변경 제안으로 만들지 않는다.

### 11.5 대화 끝내기와 남은 것

`close`는 세션과 프로세스 소유권을 끝내고 회수 결과를 얻은 다음 작업공간, 마지막에 이 대화가 만든 스냅샷을 정리한다. `session/close`라는 별도 ACP 메시지는 보내지 않으며 T032의 자기 트리 종료를 사용한다. 다른 PID나 외부 파일을 찾아 지우지 않는다. 한 단계의 실패가 뒤 단계의 결과를 숨기지 않으며, 원래 원인과 남은 경로를 각각 돌려준다. 회수 성공을 확인하지 못하면 살아 있을 수 있는 세션의 루트를 삭제하지 않고 `workspace=ProcessNotReaped`로 남긴다. 그래도 스냅샷 정리는 시도한다. 작업공간 정리 실패 뒤에도 스냅샷 정리를 시도한다.

작업공간 정리는 T033의 소유 표시·handle 검증을 사용한다. 스냅샷 생성은 부모 handle을 따라 각 구성요소를 열고 reparse point를 거절한다. 부모들의 파일 ID를 작업공간 ID와 대조해 대소문자·짧은 이름 별칭으로도 작업공간 안에 만들지 않는다. 기존 항목은 `FILE_CREATE`가 거절한다. 생성에 성공한 파일 handle과 부모 고정을 대화 동안 유지한다. READ·WRITE는 공유하고 DELETE는 공유하지 않으므로 스냅샷 바이트는 바뀔 수 있어도 그 이름을 교체해 다른 파일을 삭제 대상으로 바꿀 수는 없다. 부모 폴더의 다른 항목에 대한 만들기·쓰기·이름 변경을 막지 않는다.

스냅샷 정리는 동일 생성 handle에 삭제를 지정한다. handle을 닫은 뒤 이름이 남아 있으면 `CleanupIncomplete`이며 그 이름을 다시 삭제하지 않는다. 기존 파일이나 같은 이름에 새로 들어온 다른 파일의 소유권을 주장하지 않는다. 사용하는 handle 상대 열기·file ID·삭제 API와 공식 근거는 7절·10.3절의 것과 같다. 정리 실패는 원인과 남은 것을 보여 주며 재시도·속성 변경·대체 경로를 사용하지 않는다. 정상 close와 초기화 실패 뒤에는 단계별 결과로 완료 여부를 확인한다. 비정상 종료의 잔여물을 다음 시작에 찾는 것은 호출자의 일이다.

### 11.6 호출자가 가정하면 안 되는 것과 fixture

- 턴이 끝났으므로 에이전트나 그 자손이 파일을 더 바꾸지 않는다. 수집 뒤에도 쓰기가 계속될 수 있다.
- 권한 결정을 기다리는 턴이 언젠가 저절로 끝난다. 시간 상한이 없고 취소도 원격 응답을 보장하지 않는다.
- 취소하면 에이전트가 하던 일이 되돌려진다. 취소 뒤의 수집도 관찰한 바이트에 대한 제안이다.
- 새 항목 목록에는 이번 턴에 만든 것만 있다. 앞 턴의 항목이나 Studio의 실패한 쓰기로 남은 항목도 있을 수 있다.
- 대화 도중에 Studio의 명령 지식이 바뀌면 지식 통로도 갱신된다. 이 대화에는 처음에 쓴 스냅샷 하나만 제공한다.
- 지식 통로 목록과 격리 옵션을 넘겼으므로 에이전트가 사용자 설정의 다른 MCP 서버를 사용하지 않는다. 격리는 연동 미검증이며 목록은 허용 목록이 아니다(ADR 0012).
- 스냅샷이 서버가 읽을 때까지 그대로다. 에이전트가 바꿀 수 있고, 서버의 initialize 오류가 실제 에이전트를 거쳐 표시되는지는 연동 미검증이다(접점 11).
- 제안이 지금 문서에 맞는다. 표시와 반영 시 낡음, 문서 ID와 Editor의 대응을 확인해야 한다.
- 다시 맞춘 뒤에도 그 자리가 그대로다. 에이전트가 다시 바꿀 수 있으며 원자적인 다중 파일 스냅샷을 보장하지 않는다.
- 이 모듈이 만든 파일에 에이전트가 밖에서 새 hardlink를 붙이는 것을 막거나 그 이름으로 보이는 내용의 범위를 감사한다. 이 경우는 보장 밖이다. 새 이름으로 제공한 바이트가 보일 수 있으며 다음 resync는 기존 파일에 쓰지 않고 내부 이름만 바꾼다(8절, T047 r2 결정 12·13).

컴파일되는 사용 예와 계약 시험은 `crates/hbs_agent/tests/conversation.rs`다. 실제 AI 에이전트를 띄우지 않고 `tests/acp_support/peer.rs`의 손으로 쓴 대본으로 초기화·세션·프롬프트·권한·취소·전송 종료를 재현한다. 기다리는 모든 시험에는 T040·T056의 감독을 적용하며, 응답과 사건의 도착 순서를 서로의 완료 조건으로 삼지 않는다. 경로·제안·정리의 기대는 이 절과 T033·T047 계약에 근거한다.

## 12. 붙인 범위·문맥 프롬프트와 미확정 표시 (T062)

T062는 `hbs_agent` 안에서 IO·프로세스·gpui 없이 프롬프트 내용을 만들고 미확정 표시를 읽는다. 화면에서 범위를 고르거나 값을 고치는 기능, 모델 계층의 상태 연결, 범위 밖 변경의 표시·필터링은 이 접점에 없다. 실제 에이전트가 약속을 따르는지는 **연동 미검증**이다. 문서 01 §3·§5, AI-1·AI-4·AI-5, `ux.md` 8절·8.1과 T062 결정 1~8이 근거다.

### 12.1 공개 표면과 스냅샷 대응

| 표면 | 계약 |
|---|---|
| `AttachmentScope { id: AttachmentId, scope: PromptScope }` | 이번 턴 첨부 하나의 범위. 첨부마다 정확히 하나를 명시한다. |
| `PromptScope::WholeDocument` | 범위 안내를 `문서 전체`로 적는다. |
| `PromptScope::Selected(Vec<ScopeItem>)` | 비어 있지 않은 TC·슬롯 선택 목록. 순서는 호출자가 준 순서다. |
| `ScopeItem::TestCase(u64)` | `Document::test_cases()`가 읽은 TC 번호. 해당 TC의 각 슬롯을 나열한다. |
| `ScopeItem::Slot(SlotKey)` | `SlotKey { tc, sequence }`로 가리키는 슬롯. |
| `PreparedPrompt::new(Vec<Attachment>, &[AttachmentScope], &str) -> Result<PreparedPrompt, PromptError>` | 첨부의 바로 그 문서 스냅샷에서 범위를 검증하고 text 블록 둘을 만든다. IO와 프로세스 실행이 없다. |
| `PreparedPrompt::context()/blocks()/attachments()` | 각각 `&str`, `&[Box<RawValue>]`, `&[Attachment]`. 문맥과 첨부를 바꿀 수 없는 읽기 표면이다. |
| `Conversation::turn_with_context(Vec<Attachment>, &[AttachmentScope], &str) -> Result<Turn<'_>, ContextTurnError>` | 문맥을 만든 첨부를 그대로 기존 `turn`에 넘긴다. `ContextTurnError::Prompt(PromptError)`와 `Start(TurnStartError)`를 구분한다. |
| `MAX_CONTEXT_BYTES` | 문맥 문자열의 UTF-8 바이트 한도 65,536(64 KiB). 한도와 같으면 허용한다. |

`turn_with_context`는 검증·문맥 생성이 성공한 뒤에만 T046의 resync와 프롬프트를 시작한다. 범위 오류나 문맥 한도 초과에서는 resync도 전송도 일어나지 않는다. 성공 뒤의 준비 실패·턴 결과·취소·수집·정리는 11절 그대로다. 재시도·재전송은 없다.

T046의 `Conversation::turn(attachments, blocks)` 표면은 바꾸지 않는다. `PreparedPrompt`의 읽기 표면으로 블록을 얻어 직접 `turn`을 호출한다면, **그 PreparedPrompt의 첨부·문서 스냅샷·revision·파일 이름을 그대로 함께 전달해야 한다.** 다른 첨부와 결합하면 문맥의 행 번호와 실제 사본이 어긋난다. `turn_with_context`는 첨부를 한 번 받아 이 대응을 지킨다. `AttachmentId`와 Editor의 정체성 대응 및 snapshot/revision의 짝은 기존처럼 호출자가 보장한다.

범위는 각 첨부의 스냅샷에서 해소한다. 없는 TC·슬롯(`UnknownTestCase`·`UnknownSlot`), 같은 항목의 중복(`DuplicateItem`), TC와 그 안의 슬롯을 함께 고른 겹침(`OverlappingItems`), 이번 첨부에 없는 ID(`UnknownAttachment`)는 원인이 있는 `PromptError`다. 첨부 ID 중복(`DuplicateAttachment`), 첨부의 범위 누락·중복(`MissingScope`·`DuplicateScope`), 빈 선택(`EmptySelection`)도 오류이며 임의로 `문서 전체`로 바꾸지 않는다. 잘못된 이름은 `InvalidAttachmentName`, 색인이 참조한 행이 없는 불변식 위반은 `MissingRow`, JSON 인코딩 실패는 `Encoding`이다. 파일 이름은 경로가 아닌 3절의 상대 이름이고, 문맥 안에서는 JSON 문자열로 인용하여 이름의 경계를 보존한다.

TC 선택은 `TC N: 모든 슬롯` 아래에 각 Sequence와 물리 행을 적는다. 슬롯 선택은 `TC N / Sequence M: 물리 행 ...`으로 적는다. 번호는 1부터 시작하고 BOM은 별도 물리 행을 만들지 않는다. 원문이 CRLF여도 행을 같은 방식으로 센다. 같은 슬롯의 떨어진 행도 빠짐없이 파일 순서로 적는다(HC-149). 이어진 번호는 `2-3`, 떨어진 범위는 `2-3, 5`처럼 쓴다. 번호를 읽지 못해 색인에 없는 행은 TC·슬롯 선택으로 가리킬 수 없다. 그래도 첨부 자체는 문서 전체 원문이므로 에이전트는 그 행도 받는다.

**읽지 못한 행의 범위 규칙(T062 v2 수용 기준 2):** 접점 1 3절 4번은 인용 안 줄바꿈을 여러 줄 CSV 레코드로 해석하지 않는다. 시작 행부터 파일 끝까지 `QuotedLineBreak` 미확정으로 두고 그 구역의 TC·슬롯 색인을 만들지 않는다. 이런 행은 TC·슬롯 범위로 고를 수 없으며 `WholeDocument` 첨부에 원문 그대로 보존한다. 그 미확정 구역에만 적힌 번호를 고르면 `UnknownTestCase` 또는 `UnknownSlot`이다. 원문에서 번호나 닫는 인용을 따로 추측해 범위를 만들거나 다른 범위로 대신하지 않는다. 접점 1과 HC-146의 해석은 바꾸지 않는다.

이 행 번호는 **턴 시작에 쓴 사본의 물리 행 좌표**다. hilbench 검사 오류의 외부 줄 번호(HC-166)와 같다는 계약이 아니다. 에이전트가 파일을 바꾸면 이후 위치가 달라질 수 있다. 범위는 안내이고, 제안은 범위와 관계없이 첨부 파일 전체를 비교한 결과다.

### 12.2 문맥 블록과 고정 문장

프롬프트는 정확히 text 블록 둘이다. 첫 블록의 `text`는 다음 고정 문장과 첨부별 범위이고, 둘째 블록의 `text`는 사용자 메시지 원문이다. 사용자 메시지의 공백·줄바꿈·빈 문자열을 바꾸거나 자르지 않는다. 이 생성기는 사용자 메시지 한도를 추가하지 않는다. 기존 ACP/전송의 오류 계약은 그대로다. resource_link나 파일 URI를 만들지 않고 세션 cwd에 대한 상대 파일 이름만 쓴다(ACP 발췌 2.2·4, T062 결정 5).

고정 부분 전문은 다음과 같다. 각 행은 LF로 끝난다. 첨부가 없어도 이 전문을 넣고 마지막에 `없음` 한 행을 더한다. 매 턴 처음부터 다시 만들며 앞 턴 내용에 기대지 않는다.

```text
Studio 문맥
붙인 파일은 사용자 파일의 사본입니다. 변경은 사용자가 검토해 고른 구간만 원본 문서에 반영됩니다.
범위는 이번 턴에 붙인 사본의 물리 행 번호(1부터)를 가리키는 안내입니다. 파일 전체가 붙으며, 범위 밖 변경도 제안에 포함됩니다.
ID, payload, 기대값, 관측 시간처럼 모르는 값은 지어내지 말고 그 값 자리에 ⟦미확정: <이유>⟧를 쓰십시오. 예시값을 실제 DUT 값으로 채우지 마십시오.
명령 이름과 허용 키는 hbstudio-knowledge 지식 도구로 확인하십시오. 도구가 알려 주지 않는 것은 미확정으로 두십시오.
TC에 장비 초기화·실행·Flash를 자동으로 붙이지 마십시오.
붙인 파일과 범위:
```

| 문장 | 근거 |
|---|---|
| 사본과 사용자 검토·선택 반영 | AI-1·AI-4, `ux.md` 8절 3·7·8, T062 결정 5.1 |
| 범위·물리 행·파일 전체 | T062 결정 4·5.2, 접점 1의 `test_cases()`·물리 행, HC-149 |
| 모르는 값의 표시·DUT 예시 추측 금지 | AI-5, 문서 01 §3, `ux.md` 8절 5, T062 결정 2·5.3 |
| 명령 이름·허용 키의 지식 조회 | 문서 01 §5, T062 결정 5.4 |
| 장비 초기화·실행·Flash 자동 연결 금지 | AI-5, 문서 01 §3, T062 결정 5.5 |

문장 조각은 `src/prompt.rs`의 코드 상수에 있고 각 근거를 주석으로 남긴다. 표시의 prefix·separator·suffix는 12.3절의 상수에서 조합하며, `hbstudio-knowledge`는 세션의 `mcpServers` 항목과 같은 `KNOWLEDGE_SERVER_NAME` 상수를 쓴다. 설정이나 환경 변수로 문장을 바꾸는 길은 없다(ST-3·ST-4).

문맥은 첨부 입력 순서, 선택 입력 순서, 각 슬롯 행의 파일 순서로 출력하여 같은 입력이면 같은 바이트다. 첨부가 있는 경우 고정 부분 뒤의 모양은 다음과 같다.

```text
- 파일: "whole.csv"
  범위: 문서 전체
- 파일: "selected.csv"
  범위:
    - TC 1 / Sequence 2: 물리 행 2-3, 5
    - TC 2: 모든 슬롯
      - Sequence 1: 물리 행 6
```

문맥의 UTF-8 문자열이 64 KiB를 넘으면 `PromptError::ContextTooLarge { size, limit }`로 한도를 알리며 전송하지 않는다. 문장을 자르거나 범위를 줄여 대신하지 않는다. 이 한도는 에이전트의 실제 수용량을 안다는 뜻이 아니라, 범위 목록의 크기를 제한하는 Studio 정책이다(T062 결정 6).

문서 전체 범위에서는 첨부 이름과 범위 안내만 만들며 행 원문을 훑지 않는다. 선택 범위는 기존 `test_cases()`의 TC 색인을 한 번 순회하고, 요청한 TC의 슬롯 색인도 각각 한 번 순회하여 조회 표를 만든다. 고른 항목을 찾기 위한 이 색인 순회는 T062 v2의 비용 규칙이 허용한다. 그 뒤 선택한 슬롯의 RowId를 조회하고 각 행의 끝 위치는 기존 물리 행 색인에서 이진 탐색한다. 따라서 비용에는 첨부 이름·선택 목록 외에 TC 색인 크기, 요청한 TC의 슬롯 수, 선택한 행 수와 행별 위치 탐색 비용이 들어간다. 원문 전체를 다시 읽거나 따로 해석하지 않으며 프롬프트에 복제하지 않는다.

### 12.3 제안의 미확정 표시

표시의 꼴은 `⟦미확정: <이유>⟧`이며 괄호는 U+27E6·U+27E7이다. `UNKNOWN_MARKER_PREFIX = "⟦미확정"`, `UNKNOWN_MARKER_SEPARATOR = ":"`, `UNKNOWN_MARKER_SUFFIX = "⟧"`의 한 정의를 문맥과 읽기가 함께 쓴다.

| 표면 | 의미 |
|---|---|
| `Proposal::unknown_markers() -> &[UnknownMarker]` | 제안을 만들 때 한 번 읽어 보관한 전체 표시. 대상 원문의 순서다. |
| `UnknownMarker { change_index, line, span, reason }` | 0부터 시작하는 변경 구간 인덱스, 1부터 시작하는 대상 물리 행 번호, 대상 원문 전체의 UTF-8 바이트 `Span`, `UnknownReason`. |
| `UnknownReason::Text(Span)` | 콜론 바로 뒤에서 닫는 괄호 바로 앞까지의 대상 원문 범위. 공백·인용·빈 이유를 그대로 보존한다. |
| `UnknownReason::Malformed` | 콜론이나 같은 물리 행의 닫는 괄호가 없어 꼴이 깨진 표시. 반영을 막는 표시다. |
| `Proposal::unknown_reason(&UnknownMarker) -> Option<&str>` | 같은 제안의 `unknown_markers()`에서 얻은 표시를 넘긴다. 올바른 이유 span이면 대상 원문을 빌려 반환한다. 깨진 표시에는 `None`이다. |

각 변경 구간의 **대상 쪽 물리 행 원문**에서 `⟦미확정`이 나오는 모든 자리를 읽는다. 바로 뒤가 `:`이고 같은 물리 행에 뒤따르는 `⟧`가 있으면 가장 가까운 닫는 괄호까지를 그 표시로 읽는다. 이유는 콜론과 닫는 괄호 사이 원문 그대로다. 그 조건을 만족하지 않으면 `Malformed`다. 잘 형성된 표시의 `span`은 prefix부터 닫는 괄호까지이고, 깨진 표시의 `span`은 확인된 prefix만 가리킨다. 중첩된 prefix도 각각 발견하며 한 물리 행에 여러 표시가 있을 수 있다. 끝 줄바꿈 없는 마지막 행도 읽는다.

CSV 인용이나 Params 문법은 해석하지 않는다. 셀 전체, Params 값 하나, 인용된 셀 모두 같은 원문 규칙이다. 대상 원문, 기준 원문, `DocumentDiff`와 변경 구간은 바꾸지 않고 표시 목록만 따로 보관한다. 표시 읽기는 수집 때 제안을 만들면서 한 번 하고 대상 원문 크기에 비례한다. 이유는 원문 span으로 보관하므로 중첩 표시가 이유 문자열을 거듭 복사하지 않는다. 파일별 수집 한도는 기존 1 MiB다.

삭제되는 기준 쪽 행, BOM 구간, 바뀌지 않아 제안에 없는 행은 읽지 않는다. `[미확정]`, `TBD`, 빈 칸은 이 표시가 아니다. 이 규칙은 Studio의 반영 제한 약속이며 hilbench가 그 문자열을 어떻게 해석하는지는 정의하지 않는다.

### 12.4 반영의 거절과 T033의 변경

T033의 함수 시그니처 `Proposal::apply(&mut Editor, &[usize]) -> Result<EditOutcome, ApplyError>`는 유지한다. 반환 오류의 표면은 다음처럼 바뀐다.

| 전(T033) | 후(T062) |
|---|---|
| `ApplyError::{Stale { base, current }, Diff(DiffApplyError)}` | 기존 두 갈래와 `Unconfirmed { changes: Vec<usize> }` |
| 현재 revision이면 선택한 구간을 문서 비교 엔진으로 전달 | 현재 revision이어도 선택에 미확정 표시가 든 구간이 있으면 반영 전체 거절 |
| 미확정 표시를 구분하는 표면 없음 | `unknown_markers()`와 `unknown_reason()`으로 원문 위치와 이유 제공 |

검사 순서는 revision의 낡음, 선택한 구간의 표시, `Editor::apply_diff`의 기존 검사다. 낡으면 `Stale`이 먼저다. 현재 제안에서 표시가 든 선택이 있으면 `Unconfirmed.changes`에 **선택된 구간 가운데 표시가 든 모든 구간 인덱스**를 오름차순으로 중복 없이 담는다. 이 거절은 기준 바이트·선택 인덱스에 대한 문서 비교 엔진 검사보다 먼저이므로 두 문제가 함께 있으면 표시 거절이 먼저 보인다.

거절은 문서 원문·행 ID·ID 발급 상태·revision·undo·redo를 모두 그대로 둔다. 표시가 없는 다른 구간도 함께 선택했다면 그 구간 역시 반영하지 않는다. 같은 제안에서 표시 없는 구간만 다시 고르면 기존 검사를 거쳐 반영할 수 있다. 한 구간에 표시가 든 행과 정상 행이 섞이면 그 구간 전체가 거절된다. 구간 내부를 나눠 고르는 기능은 없다(접점 1 8.2).

화면의 슬롯 단위 수락은 호출자가 구간 인덱스를 모으는 기능이다. 선택한 슬롯에 표시가 든 구간이 있으면 그 반영 호출 전체가 거절된다. 표시가 든 구간을 제외해 다시 고르는 것은 화면의 책임이다. T062에는 제안의 표시를 값으로 채워 적용하는 표면이 없다. 사용자는 나머지 구간을 반영한 뒤 문서에서 직접 고치거나 다음 턴에 다시 요청한다.

제안의 반영은 **`Proposal::apply`로만 한다.** `proposal.diff()`를 `Editor::apply_diff`에 직접 넘기면 T062의 거절을 건너뛰므로 호출자 계약을 어긴다. `hbs_doc`은 이 도메인 표시를 모르며 원문 비교·편집 계약을 유지한다.

### 12.5 호출자가 가정하면 안 되는 것과 시험

- 에이전트가 문맥의 한국어 약속을 지키고 미확정 표시를 쓰며, 범위 안만 고치고 장비 단계를 붙이지 않는다. 모두 **연동 미검증**이다.
- 표시가 없으면 모든 값이 확정되었다. 표시 없이 지어낸 값은 가려낼 수 없고, 이 검출은 값의 진실성 검사나 hilbench 검사 결과가 아니다.
- 범위 밖은 바뀌지 않았다. 수집과 비교는 파일 전체를 다루며 범위 밖 변경을 제거하지 않는다.
- 범위의 물리 행 번호가 턴 뒤에도 같은 행을 가리킨다. 에이전트가 사본의 행을 추가·삭제·수정할 수 있다.
- `proposal.diff()`를 `Editor::apply_diff`로 직접 반영해도 된다. 제안의 낡음과 표시 거절을 건너뛰므로 금지한다.
- 에이전트가 대화 메시지로만 "모른다"고 한 것도 표시로 나온다. 대화 메시지를 분석하지 않고 제안의 대상 행만 읽는다.
- 기존 문서에 있던 모든 미확정 표시가 이번 제안에 보인다. 바뀌지 않은 행과 삭제되는 기준 쪽은 검출 대상이 아니다.
- 문맥이 64 KiB 이하면 에이전트가 반드시 처리한다. 에이전트 수용량과 메시지 이해·준수는 검증하지 않았다.

순수 프롬프트·범위·한도 시험과 표시·거절 시험은 프로세스를 쓰지 않는다. 가짜 대화 시험은 `tests/conversation.rs`의 기존 감독과 peer 대본으로 받은 두 text 블록, 첨부 사본, 표시가 든 제안의 거절과 나머지 반영을 함께 확인한다. 이 시험은 실제 에이전트나 장비를 띄우지 않는다.

## 13. 에이전트 실행 줄 (T097 추가 제안)

앞 절의 ACP·대화 조율 계약은 그대로다. `hbs_agent::launch_line`은 별도 표면이며
에이전트 이름별 분기와 ST-7의 고정 값·출처를 이 모듈에만 둔다. ACP client와
conversation은 실행 파일 이름·agentInfo·에이전트 이름으로 분기하지 않는다.
외부 크레이트나 catalog 의존을 더하지 않고 Evidence의 contract 문자열로 HC를 연결한다.

`Agent::ALL`은 Claude/Codex/Copilot이다. `resolve(Inputs<E>)`는 호출자가 판정한
Claude 경로, CodexPaths(node, entry, cli), Local AppData의 Result를 받고
Result<Line, Unavailable<E>>를 준다. 설정이나 파일을 읽거나 실행 파일을 찾지 않는다.
Line은 executable/args/environment/meta/isolation_options/details다. 원래 입력 오류는
Unavailable::Input으로 보존한다. CLI 정체·판·실행 가능성을 이름에서 추정하지 않는다.

| 선택 | argv·고정 값 | 근거 |
|---|---|---|
| Claude | 설정 2의 네이티브 어댑터 하나, args/env 덮어쓰기 없음. `_meta`는 `{"claudeCode":{"options":{"strictMcpConfig":true}}}` 하나 | HC-241, HC-242. T003 §1 관측 및 claude-agent-acp 0.107.2 소스. CLI 선택은 소스 근거이며 실행 미검증 |
| Codex | 설정 3 실행, args=[설정 4]. CODEX_PATH=설정 9, CODEX_HOME=전용 폴더의 두 환경 쌍만. meta 없음 | HC-243. T003 §1 및 codex-acp 2.6.0 배포 소스, ADR 0015 |
| Copilot | 실행 줄 미정으로 Unavailable::Undetermined, 요청 없음 | HC-244. 설치 형태 미관측 |

Evidence에는 contract, version, source가 있다. Claude CLI 규칙은 LaunchDetails.cli_rule로
준다: 어댑터가 CLAUDE_CODE_EXECUTABLE, 없으면 같은 폴더의 claude.exe를 고른다.
Studio는 그 변수를 읽거나 덮어쓰지 않고 해당 CLI를 찾거나 확인하지 않는다.
Codex CLI를 실제 띄우는 것은 어댑터이며 app-server 등을 Studio argv에 더하지 않는다.
CODEX_PATH/HOME 전달의 어댑터 동작과 CLI 판 호환은 실행으로 확인하지 않았다.

`Line::check_home(create)`는 백그라운드에서 호출한다. false는 기존 폴더를 검사하되
없으면 만들지 않고, true는 `local_app_data/hbstudio/codex-home`을 없으면 만든다.
이 이름은 T097의 Studio 위치 정책이며 사용자 설정이 아니다. 기존 DirectoryGuard로
부모/루트 경로·reparse 검사를 공유하고 생성 중 부모를 고정한다. 기존 파일·링크·IO
실패는 WorkspaceError다. 안의 내용은 열거하거나 읽지 않으며 정리 소유권도 없다.
진행 중 검사/생성이 끝난 뒤에는 잠금을 유지하지 않으므로 외부 교체까지 보장하지 않는다.
다른 경로로 대신하지 않는다. Claude에는 이 파일 IO가 없다.

격리 옵션에는 항상 "연동 미검증"을 붙인다. LaunchDetails.verification()도 같다.
LoginContext는 agent_name, dedicated_home, separate_login을 제공하며 인증 상태가
아닌 표시 자료다. 별도 로그인은 벤더 CLI의 책임이며 ACP authenticate·login 실행을
추가하지 않는다. 실제 인증 필요는 기존 ACP -32000 열기 오류에서만 연결한다.
실제 에이전트의 동작·MCP 상속 차단을 가짜 대역 시험으로 검증했다고 주장하지 않는다.

## 14. 대화 표시용 사건 해석 (T109 제안)

`acp::DisplayEvent::decode(Arc<Event>)`는 기존 Event를 바꾸지 않고 `event`와
`content: DisplayContent`를 함께 준다. 호출자는 수신 백그라운드에서 한 번 준비한다.
원래 Message의 공백·숫자 표기·확장 필드·불투명 객체는 그대로다. 기존 Event::Update의
분류와 수명, 권한 정책·취소·전송의 계약은 바뀌지 않는다. JSON 필드 해석은
`acp::wire`와 그 하위 모듈뿐이다.

| DisplayContent | 읽는 값과 부재 |
|---|---|
| Chunk(MessageChunk) | user/agent/thought를 Speaker로 구분. 선택적 message_id와 ContentBlock. text 블록의 text는 필수 문자열. 나머지 블록은 Other { kind, raw }로 보존 |
| ToolCall(ToolCall) | id 필수, is_update 구분. 처음 호출의 title 필수, 갱신의 title은 선택. kind/status/content/locations는 제공된 경우만 Some. 기본 종류·상태를 채우지 않음 |
| Plan(Vec<PlanEntry>) | entries 필수 배열. 각 항목의 content/priority/status는 필수 문자열이며 알려지지 않은 값도 그대로 |
| Usage(Usage) | used/size는 필수 u64. cost는 선택. Cost.amount는 정확한 JSON 숫자 토큰, currency는 필수 문자열. 금액을 부동소수점으로 반올림하지 않음 |
| Notice(Notice) | severity와 비어 있지 않은 title 필수. description은 선택·nullable. Info/Warning/Error/Unknown(String). 심각도를 턴 실패나 권한으로 해석하지 않음 |
| Raw(UpdateKind) | 미지 갈래와 해석하지 않는 알려진 갈래를 Known/Unknown으로 구분 |
| Malformed(Invalid) | 읽는 필수 필드의 누락, 잘못된 타입·값, 중복 키. field에 객체·배열 인덱스를 포함한 경로. 사건·원문은 버리지 않음 |
| Event | 업데이트 이외의 기존 typed Event. Permission·Transport 등의 기존 타입을 읽음 |

ToolKind는 Read/Edit/Delete/Move/Search/Execute/Think/Fetch/SwitchMode/Other/Unknown,
ToolStatus는 Pending/InProgress/Completed/Failed/Unknown이다. ToolContent는
Content(ContentBlock), Diff { path, old_text, new_text }, Terminal { id },
Unknown { kind, raw }다. diff의 필수 oldText가 null이면 OldText::NewFile이고,
빈 문자열을 포함한 문자열이면 OldText::Text다. ToolLocation은 필수 path와 선택적 line이다.
갱신의 생략·nullable 필드는 None이며 앞 값의 유지·합치기는 모델의 책임이다.
빈 content/locations 배열은 Some(empty)로서 이전 목록을 명시적으로 바꾼다.
nullable 부재와 생략의 원문 차이는 Message에 남는다.

available_commands_update/current_mode_update/config_option_update/session_info_update/
compaction_update/compaction_summary_chunk는 이번 범위에서 Raw(Known)으로 둔다.
그 내부 필드를 검증하거나 내용을 추정하지 않는다. Other 콘텐츠의 내부도 불투명하다.
읽는 객체에는 기존 object_fields 규칙을 적용한다. escape를 푼 중복 키는
DuplicateKey이고, 읽지 않는 객체의 중복 키는 원문으로 남는다.

근거: 조율 폴더 ACP v1 발췌 4.1·4.2·5·5.1. 추가 필드 꼴은
[prompt-turn의 사용량·notice](https://agentclientprotocol.com/protocol/v1/prompt-turn),
[agent-plan](https://agentclientprotocol.com/protocol/v1/agent-plan),
[v1 schema의 ToolCallUpdate·ToolCallLocation](https://agentclientprotocol.com/protocol/v1/schema)을
2026-11-18에 확인했다. notice 수신 능력을 새로 광고하지 않으며, 보내온 사건은 보존한다.
해석은 에이전트가 쓴 글의 진실성이나 도구 실행을 검증하지 않는다.

`acp::ReplayDecoder`는 프로세스 없는 소비자 대본의 공개 입력 길이다. initialization,
session, turn 응답과 event의 JSON을 기존 Message::parse 및 같은 wire 해석기로 읽는다.
업데이트의 세션 검사·갈래 분류는 실제 Events와 같은 update_event를 쓴다.
권한 토큰은 대본별 단조 증가다. 이 디코더는 정책 실행기나 전송 대역이 아니며,
권한의 쓰기 결과·취소·닫기 장면은 모델의 ScriptBackend가 명시적으로 모의한다.
제품 설치본의 정책은 기존 Client/Events뿐이다. 계약 시험은 `tests/display.rs`다.
