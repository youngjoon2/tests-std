# 접점 9: 에이전트 백엔드 — ACP v1 제안

T032가 제안하는 부분은 `hbs_agent::acp`의 연결·세션·프롬프트·권한·취소·소유 트리 종료다. 실제 에이전트 연동은 **연동 미검증**이다. 가짜 에이전트 시험 통과가 Claude·Codex·Copilot 연동 완료를 뜻하지 않는다.

## 범위와 등록부 대조

`architecture/interfaces.md` 4.9의 각 줄을 다음처럼 나눈다.

| 등록부 | 이번 표면 / 남은 작업 |
|---|---|
| L131 별도 작업공간 | 호출자가 준 절대 경로를 프로세스 CWD와 `session/new.cwd`에 사용한다. 복사본 생성·관찰은 T033이다. 이 모듈은 파일 IO를 하지 않는다 |
| L132 revision에 묶인 변경 제안·선택 반영 | T033과 호출자 책임. ACP의 턴 완료를 편집 완료로 해석하지 않는다 |
| L133 미확정값 전달 | 에이전트 메시지는 원문 보존. 미확정 구역·변경 제안 계약은 T033이다 |
| L134 권한 정책 | 아래 고정 거절 규칙과 호출자의 일회 선택. 자체 도구의 동작을 차단한다는 보장은 없다 |
| L135 조회 전용 지식 통로 | 후속 작업. `mcpServers=[]`, `hbs_hilbench` 의존·실행 표면 없음. 빈 목록은 사용자 MCP 상속 차단 수단이 아니다 |
| L136 알 수 없는 알림 보존 | `UnknownNotification`, `UpdateKind::Unknown`, 전체 `Message` |
| L137 토큰·로그인 | 취급하지 않는다. `-32000`을 인증 필요로 구분해 원문과 전달한다. `authenticate`는 보내지 않는다 |
| L138 에이전트 트리 종료 | 항상 `hbs_rpc::Termination::OwnedTree`. `close().await` 성공 또는 오류의 `cleanup=Some(Ok(exit))`가 프로세스·IO 회수 완료다 |
| L139 에이전트별 차이 | 실행 파일·argv는 호출자가 준다. 이름·`agentInfo`·실행 파일 이름에 따른 분기가 없다 |

화면, 기록 저장, 설정 2~4 해석, 실행 줄 조립, 작업공간 복사·변경 제안, 조회 통로, 세션 저장·불러오기·이어서 하기, 모드·설정 변경, 인증, ACP v2는 이번 범위가 아니다. 이미지·오디오·내장 자원 프롬프트도 지원하지 않는다.

## 공개 표면

| 표면 | 계약 |
|---|---|
| `Launch { executable, args, workspace }` | 호출자가 해석한 실행 파일·인자·작업공간. PATH 탐색·기본 경로·환경 덮어쓰기 없음 |
| `Client::launch(Launch).await` | `(Client, Events)`. 환경은 부모 상속, 덮어쓰기 쌍은 0개다. `.exe`·절대 경로·CWD 검증과 숨은 콘솔 실행은 접점 10에 맡긴다 |
| `initialize(&mut self)` | 최초 한 번 큐에 넣고 독립적인 응답 future를 준다. v1, 빈 클라이언트 능력, 코드 상수 `hbstudio/0.1.0`. 성공은 `Initialization` |
| `new_session(&mut self)` | 초기화 성공 뒤 한 번. `cwd`와 빈 `mcpServers`. `SessionInfo { id, response }` |
| `prompt(&mut self, &[Box<RawValue>])` | 열린 세션, 진행 중 턴 없음 조건. `text`(필수 `text`)와 `resource_link`(필수 `uri`, `name`)만 받는다. 그 밖은 전송 전에 오류. `TurnResult { stop_reason, response }` |
| `decide(token, Decision::Select(id))` | 그 요청의 `allow_once` / `reject_once`만 선택. 항상·미지 종류·없는 ID는 로컬 오류이며 요청은 미결정 상태로 남는다 |
| `decide(token, Decision::Reject)` | `reject_once`를 고른다. 없으면 턴 취소. 반환 future는 `DecisionResult`와 실제 쓰기 결과를 준다 |
| `cancel(&mut self)` | 진행 중 턴에 한 번만 알림을 큐에 넣고 미결정 권한 요청 모두에 `cancelled`. `Cancellation`의 알림 쓰기 결과와 권한별 쓰기 결과를 확인해야 한다 |
| `close(self).await` | 세션 소유권을 소비하고 소유 Job 전체 종료·회수를 기다린다. `session/close`는 보내지 않는다. 다른 PID를 인자로 받지 않는다 |
| `session()`, `pid()`, `end_reason()` | 열린 세션 사본, 자기 PID, 아직 소유 중인 전송의 종료 원인. 회수 뒤 원인은 해당 오류의 `kind` / `cleanup`에 남는다 |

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
| 송신 session/new / 수신 결과 | 하나의 절대 cwd, MCP 빈 목록, 필수 문자열 sessionId | 발췌 3·3.1·3.2, [session-setup](https://agentclientprotocol.com/protocol/v1/session-setup) |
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
| 위치 중 하나라도 상대 경로 또는 작업공간 밖 | 같은 거절 |
| 그 밖의 유효한 요청 | `AwaitingDecision`. 호출자의 일회 허용/거절 |
| 정책·호출자가 거절하지만 reject_once 없음 | cancel 알림 + 모든 미결정 요청 cancelled. `NoRejectOption`에 **거절할 선택지가 없어 턴을 취소함**이 구조적으로 남음 |
| allow_always / reject_always / 미지 선택지 선택 | `OptionNotSelectable`, 전송 없음. 다른 유효한 선택을 기다림 |
| 같은 토큰 재사용·턴 완료 뒤 결정 | `PermissionNotPending`, 전송 없음 |
| 이미 취소한 턴에 새 권한 요청 | cancelled 한 번, `TurnCancelled` 사건 |
| 잘못된 권한 필드·겹친 키·다른 sessionId | 원문과 `InvalidMessage`, -32602 쓰기 결과. 잘못된 옵션을 골라 진행하지 않음 |
| 활성 턴 없는 권한 요청 | `InactiveRequest`, 권한 답 없음 |

경로 판단은 파일 IO 없는 보수적 **문자열 구성요소 검사**다. 절대 경로를 요구하고 `..`를 계산한 뒤 루트의 구성요소 접두사와 비교한다. 드라이브와 verbatim-disk 표기는 맞추지만 파일명 대소문자를 추정해 합치지 않는다. ADS·device namespace·끝 점/공백처럼 모호한 경로는 거절한다. 원문 경로는 사건에 그대로 있다. 존재·symlink·junction·시점별 실제 대상은 검사하지 않는다. 권한 요청의 위치가 실제 대상과 같다는 보장도 없다. 이는 샌드박스 또는 실제 경로 사용 시점의 보안 검증이 아니다([security](https://agentclientprotocol.com/protocol/v1/security), 발췌 3.1·7.2).

ST-3 메모리 한도: 미결정 권한은 8개. 초과 요청은 고정 거절로 처리하며 reject_once가 없으면 취소한다. cancel 한 번과 8개(초과 요청을 포함하는 경우 9개)의 답을 넣을 공간을 접점 10의 16칸 송신 큐 안에 둔다. 큐가 다른 이유로 차면 개별 쓰기 오류를 그대로 전달한다. 동시에 기억하는 역방향 요청/미완료 쓰기는 16개이며 한도를 넘으면 `RequestLimit`, stdin 닫기와 이후 송신 거부다. 메시지별 256 KiB와 사건 큐 16개는 접점 10의 한도다. 결정 토큰은 단조 증가하며 소진 시 같은 명시적 제한으로 종료한다. 완료한 요청 ID는 보관하지 않는다. 상대가 이전 답이 쓰인 뒤 같은 wire ID를 재사용하면 새 토큰을 발급한다. 진행 중인 ID 중복은 `DuplicateRequest`이며 추가 답을 보내지 않는다.

## 오류와 원문 보존

`Error.kind`는 원래 `Transport` 오류, `NoResponse`, `Rejected { operation, authentication_required }`, `VersionMismatch`, 필드 경로와 종류가 있는 `Invalid`, `InvalidPrompt`, `WorkspaceNotUnicode`, `WrongPhase`, `TurnInProgress`, `AlreadyCancelled`, `PermissionNotPending`, `OptionNotSelectable`을 구분한다. 상대 응답 오류에는 전체 `message`, 정리를 수행한 경우에는 `cleanup`이 붙는다. 원래 실패와 정리 실패를 덮어쓰지 않는다.

모르는 업데이트·정지 사유·알림·필드·`_meta`·rawInput 내부와 숫자 표기를 보존한다. 키를 읽는 객체마다 `hbs_rpc::object_fields`를 쓰며, escape를 푼 같은 키가 겹치면 `InvalidKind::DuplicateKey`다. 검사 객체는 result, update의 params/update, 권한 params/toolCall/location/option과 프롬프트 블록이다. 키를 읽지 않는 capabilities/agentInfo/authMethods/모드/콘텐츠/rawInput/rawOutput/`_meta` 내부는 다시 해석하지 않는다. 전송 메시지·error 객체의 중복 처리는 접점 10이 맡는다. 비 UTF-8·JSON 손상과 큐 초과도 접점 10 사건이며 해당 원문 발췌를 없애지 않는다.

## 호출자가 가정하면 안 되는 것

- 권한 거절이 에이전트의 실제 행동을 막는다. T003은 권한 요청 없이 편집·셸 실행하는 경우도 관측했다.
- fs·terminal 능력을 알리지 않으면 자체 파일·셸 도구를 쓰지 못한다.
- 작업 폴더가 샌드박스다. cwd는 문맥과 범위 선언이다.
- `mcpServers=[]`면 사용자 설정의 다른 MCP 서버도 사용하지 않는다.
- stopReason이나 tool_call 상태가 파일 변경·편집 완료·TC 성공을 증명한다.
- 응답이 반드시 온다. 타임아웃은 없고 권한 거절·취소도 원격 응답을 보장하지 않는다.
- agentInfo가 신원 증명이다.
- `Events` 종료나 Client Drop이 모든 자손의 종료 완료 증명이다. 명시적 회수 결과를 확인해야 한다.

따르지 않는 SHOULD: v1 초기화의 클라이언트 능력별 지원 여부 명시는 결정 1에 따라 빈 객체로 나타낸다(생략은 미지원). 경로를 사용 시점에 resolve하라는 3.1 권고는 이 모듈이 파일·터미널을 실행하지 않으므로 수행하지 않는다. 취소 때 비완료 도구 호출을 화면에서 cancelled로 표시하는 4.3 권고와, title/path 전체 표시 및 보이지 않는 문자 표시 등 5.1·7.2 UI 권고는 화면 계층에 남긴다. 알 수 없는 알림을 무시한다는 7.1 권고는 의미 해석·응답을 하지 않는 것으로 적용하되 접점 4.9에 따라 원문 사건은 보존한다. 선택적 `$/cancel_request`는 지원하지 않으며 미지 알림으로 전달한다.

## 시험 대역과 다른 작업의 재사용

`crates/hbs_agent/tests/acp_support/peer.rs`는 손으로 쓴 메시지 대본을 실행하는 **가짜 에이전트**다. 제품 라이브러리에 링크되지 않는다. 별도 bin/example/feature/build script가 없고 Cargo integration test 실행 파일 자신을 `--exact peer::entry --nocapture --quiet`로 실행한다. 대역의 CWD에만 `acp-fixture-plan.json`을 둔다. 모든 생성 파일은 worktree의 `target/acp-tests/` 안에 있다. 실제 T003 기록을 가져오지 않았다.

계획의 `initialize`, `new`는 각각 raw result 문자열, `initialize_error`, `new_error`는 선택적 raw error 문자열이다. `turns`는 각 프롬프트의 단계 배열이다. 단계는 다음 중 하나다.

| 단계 | 의미 |
|---|---|
| `{"send":"<raw JSON line>"}` | 알림 또는 역방향 요청 출력 |
| `{"receive":N}` | 정확히 N개의 클라이언트 메시지를 읽는 결정적 장벽 |
| `{"result":"<raw result>"}` / `{"error":"<raw error>"}` | 현재 prompt ID에 답 |
| `{"exit":7}` | 응답 없이 지정 코드로 종료 |
| `{"descendant":true}` | 같은 시험 exe의 가짜 자손을 띄우고 준비 완료 후 `_fixture/descendant`로 PID 전달 |

수신 원문은 대역만 `received.jsonl`에 쓴다. 제품은 기록을 쓰지 않는다. libtest의 시작 문구는 전송의 `InvalidJson` 사건으로 남으며 제품에서 숨기지 않는다. T033·화면 작업은 동일 peer 모듈을 자기 integration test에 포함하고 위 대본과 자기 target 하위 CWD를 사용하면 된다. 사용 예·장벽·Drop 정리는 `tests/acp_support/mod.rs`; 모든 규격 기대값과 출처는 `tests/acp.rs`, 해석 손상 시험은 `src/acp/tests.rs`에 있다. 실제 입력 합성, 화면 캡처, 창 열거, 실제 AI 실행은 하지 않는다.
