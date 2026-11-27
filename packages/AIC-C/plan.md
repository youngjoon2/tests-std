# AIC-C 구현 계획

- 근거: ADR 0045, 계약 59(`docs/interfaces/hbs_control_mcp.md`)와 각 크레이트 문서의 「AI 조작」 절, 손 기준 `fixtures/s10/control/`.
- 계약 꾸러미 AIC-C가 넣은 것: 새 크레이트 `hbs_control_mcp`(골격), `hbs_wire::operate`(표는 진짜, 코덱은 골격), `hbs_record::started_by`(진짜), `hbs_agent`의 `open_with_control`(골격), `hbs_assist::operate`(골격). 본문이 필요한 자리는 `NotInThisStage`다. 아래 꾸러미가 모두 지운다.
- 꾸러미는 일곱이다. 같은 물결의 두 꾸러미는 `path`가 겹치지 않는다. 물결이 다르면 같은 파일을 차례로 고칠 수 있다(아래 「겹침의 차례」).
- 모든 꾸러미에 같은 것: 실장비, 실제 AI 에이전트, GUI 띄우기, 화면 도구를 쓰지 않는다. 시험의 에이전트는 testkit의 재생 상대이고 엔진은 재생 상대나 시뮬레이터다. `%LOCALAPPDATA%\hbstudio` 아래에 쓰지 않는다(시험은 `target\` 아래의 scratch 폴더). TCP는 쓰지 않는다(통로는 이름 있는 파이프다).

## 물결과 차례

| 물결 | N 차선 | G 차선 | 기대는 것 |
|---|---|---|---|
| 1 | AIC-W (wire 코덱) | AIC-S (설정 11) | AIC-C 병합 |
| 2 | AIC-M (조작 서버와 파이프) | AIC-V (카드 뷰와 낱말) | W(M만) |
| 3 | 없음 | AIC-R (시작한 쪽), AIC-A (대화의 통로와 카드 모델) | W, M(A만). R과 A는 둘 다 G 차선이다. G 차선 둘을 함께 돌리지 않으면 R 다음 A |
| 4 | 없음 | AIC-P (조립: 같은 길) | A, R, S, V, M |
| 뒤 | | 별도 검토: M, R, P(프로토콜과 무장 길), 문서 꾸러미(설명서의 「AI 도우미」 장) | P |

R이 G 차선인 까닭: `control::Start`를 구조체 식으로 짓는 곳이 `hbs_runs/src/control.rs`와 `hbs_station/tests/session`(gpui 크레이트)에 있고, `RunChoices`를 짓는 곳이 `hbs_view_run`에 있다. 멤버를 더하는 꾸러미가 그곳을 함께 고쳐야 한다.

## 겹침의 차례

| 파일 | 고치는 꾸러미(물결) |
|---|---|
| `crates/hbs_wire/tests/hbs_wire.rs`(시험 뿌리) | W(1), R(3) |
| `docs/interfaces/hbs_wire.md` | W(1), R(3) |
| `docs/interfaces/hbs_control_mcp.md` | W(1), M(2), A(3)의 읽기 절만, P(4)의 읽기 절만 |
| `docs/spec/ux.md` | S(1)의 11절, V(2)의 3절 |
| `crates/hbs_view_run/src/**` | R(3)의 `RunChoices` 식, P(4)의 조작의 시작 |
| `docs/interfaces/hbstudio.md` | P(4)만 |

## AIC-W · `hbs_wire::operate`의 코덱 (N)

- **내용.** 골격 코덱을 쓴다: `Ticket::{encode, decode}`, `decode_channel_line`, `encode_outcome`, `encode_request`, `operation_of_tool_call`, `tool_list`, `tool_result`. 동작마다의 결과(`facts`)를 짓는 타입 있는 입력과 짓기(계약 59의 3절 "결과" 칸, 7절의 꼴: 두 언어의 짝, 낱말의 철자, `null`과 `unavailable`·`unknown`, 쪽). 멤버 차례, 겹친 키와 모르는 멤버의 거부, 줄 한도.
- **범위(path).** `crates/hbs_wire/src/operate.rs`, `crates/hbs_wire/src/operate/**`, `crates/hbs_wire/tests/hbs_wire.rs`, `crates/hbs_wire/tests/operate/**`, `docs/interfaces/hbs_wire.md`, `docs/interfaces/hbs_control_mcp.md`. `crate hbs_control_mcp`, `crate hbs_assist`(쓰는 쪽이 깨지지 않는지).
- **수용 기준.**
  1. `fixtures/s10/control/*.operate`의 `p>` 줄마다 `decode_channel_line`이 읽고, 읽은 값을 `encode_request`로 쓰면 그 줄과 바이트로 같다. `p<` 줄의 결과는 `encode_outcome`으로 같은 바이트가 된다(손 기준의 모든 갈래: `performed`, `unavailable`, `refused`의 다섯 `by` 가운데 기준에 있는 셋, 오류 답).
  2. `tool_list()`가 `look.operate`의 `tools/list` 답의 `result`와 바이트로 같다. `tool_result(outcome)`은 결과의 바이트를 그대로 글로 싣고 `isError`가 `performed`가 아닐 때만 참이다(손 기준의 `a<` 줄과 같다).
  3. `operation_of_tool_call`이 손 기준의 `tools/call` 서른셋 동작마다(손으로 쓴 사례 표) 타입 있는 `Operation`을 낸다. 모르는 이름은 `UnknownTool`, 꼴이 틀린 인자(`unavailable.operate`의 `"file":3`), 모르는 멤버, 빈 글은 거부한다.
  4. `Ticket::decode(ticket.json)`이 읽히고 `encode`가 같은 바이트다. 다른 판, 모르는 멤버, 대문자·짧은 hex, 접두가 다른 파이프 이름, 겹친 키는 원인과 함께 거부된다.
  5. 결과 짓기: 손 기준 `look.operate`의 `get_state` 사실을 타입 있는 입력으로 지으면 그 바이트다. 모르는 값을 0·`false`·빈 글로 쓰는 입력은 타입이 받지 않는다(시험이 이름 붙인 변이로 본다).
  6. 한 줄이 `CHANNEL_LINE_BYTES`를 넘는 결과는 쪽을 줄이고 `truncated`가 참이다. 넘는 줄은 쓰지 않는다.
  7. 핵심 gate PASS. `hbs_wire`의 `NotInThisStage`가 없다.

## AIC-S · 설정 11 (G)

- **내용.** `hbs_workspace`: `SettingKey::AgentOperationsWithoutApproval`, `SETTING_KEYS` 열, `SettingValue::Flag(bool)`, 참·거짓만 받는 읽기, `SettingsSnapshot::agent_operations_without_approval()`(빈 값·잘못된 값·파일 오류는 거짓), 쓰기. `hbs_view_settings`: 범주 "에이전트"의 마지막 항목, 토글, 켜짐의 낱말, 잘못된 값의 줄. `quality-rules.md` 2장의 번호 칸 `11(계약 59)`를 `11`로 고친다. 근거 시험(`SETTING_KEYS`와 표, `ux.md` 11절)을 열로 고친다.
- **범위(path).** `crates/hbs_workspace/src/**`, `crates/hbs_workspace/tests/**`, `crates/hbs_view_settings/src/**`, `crates/hbs_view_settings/tests/**`, `docs/interfaces/hbs_workspace.md`, `docs/interfaces/hbs_view_settings.md`, `docs/architecture/quality-rules.md`, `docs/spec/ux.md`(11절만). `crate hbstudio`(설정 수를 세는 조립 시험이 깨지면 멈추고 보고: 그 파일은 P의 범위다).
- **수용 기준.**
  1. `settings.toml`의 `agent_operations_without_approval = true`를 읽으면 켜짐, `false`와 키 없음은 꺼짐이다. 글 `"true"`, 정수는 원문과 이유(`값의 종류가 맞지 않음`)가 든 잘못된 값이고 꺼짐으로 친다. 깨진 파일, 읽지 못한 파일, 폴더를 모름도 꺼짐이다.
  2. 설정 창의 토글이 그 키만 쓴다: 쓰기 앞뒤 파일의 다른 바이트가 그대로다(주석, 차례, 모르는 키). `기본값으로`가 키를 지운다.
  3. 설정 창에 항목이 열이고 설정 11은 "에이전트"의 마지막이다. 켜진 동안 `승인 없이 진행`이 아이콘과 함께 보인다. 잘못된 값의 줄이 보인다.
  4. `quality-rules.md` 2장의 표와 `SETTING_KEYS`의 근거 시험이 열 행(1은 없앰)으로 통과한다.
  5. 핵심 gate PASS.

## AIC-M · 조작 서버와 파이프 (N)

- **내용.** `hbs_control_mcp`의 본문: 인자(`--ticket <절대 경로>`), 표 읽기, 서버(파이프에 붙기, 인사, MCP 악수, `tools/list`, `tools/call`을 `operate.request`로 하나씩, 결과의 글, 취소를 `operate.withdraw`로, 통로가 닫힌 뒤의 `channel_closed`, stdin 끝에서 끝남), 앱 쪽 끝 `host::Channel`(이 사용자만의 보안 서술자, `PIPE_REJECT_REMOTE_CLIENTS`, `FILE_FLAG_FIRST_PIPE_INSTANCE`, 인스턴스 하나, 임의 이름과 비밀, 인사의 비밀 대조와 거부 시 닫기, 배경 스레드의 읽기, `next_event`, `reply`, `close`). `windows` 기능 요청(`dependencies.md` 2장: Win32_System_Pipes, Win32_Security, Win32_Security_Authorization, Win32_Storage_FileSystem, Win32_System_IO, Win32_Foundation, Win32_System_Threading. 주도 세션이 정한다).
- **범위(path).** `crates/hbs_control_mcp/**`, `docs/interfaces/hbs_control_mcp.md`. `protected crates/hbs_control_mcp/Cargo.toml`, `protected Cargo.lock`. `crate hbs_assist`.
- **수용 기준.**
  1. 한도 있는 감독기 아래 실제 `hbs_control_mcp.exe`를 띄우고, 시험이 `host::Channel`로 앱 쪽 끝을 맡고 stdin으로 에이전트 몫을 하면, 손 기준 `*.operate` 여덟의 `a<`·`p>` 줄이 바이트로 같게 나온다(시험이 `p<`와 `a>` 줄을 준다).
  2. 비밀이 틀린 인사에 앱 쪽 끝이 `-32030`을 답하고 파이프를 닫으며 `ChannelEnd::TicketRefused`다. 둘째 클라이언트는 붙지 못한다. 서버의 악수는 `-32021 channel_unavailable`(`ticket_refused`)이다(`ticket-refused.operate`).
  3. 표를 읽지 못하면 악수가 `-32020 ticket_unavailable`과 원인이다. 파이프가 닫힌 뒤의 `tools/call`은 `channel_closed`이고 서버는 다시 붙지 않는다. stdin이 끝나면 서버가 0으로 끝난다.
  4. 진행 중인 `tools/call`에 `notifications/cancelled`가 오면 `operate.withdraw`가 가고 그 MCP 요청에는 답하지 않는다.
  5. 조작이 한 번에 하나다: 앞 `tools/call`의 답 전에 온 둘째 `tools/call`은 앞 답 뒤에 간다(서버가 줄을 세운다).
  6. 다른 사용자의 접근을 막는 보안 서술자가 붙는다(시험이 파이프의 DACL을 읽어 이 사용자 SID 하나만 허용임을 본다). 원격 거부 깃발이 선다.
  7. gate의 `reach`와 `api` 규칙 `control-mcp`가 통과한다(프로세스 띄우기, 네트워크 없음). 핵심 gate PASS. 이 크레이트에 `NotInThisStage`가 없다.

## AIC-V · 조작 카드의 뷰와 낱말 (G)

- **내용.** `hbs_view_conversation`: 카드(자리, 줄, 상태의 낱말과 아이콘, 답 단추 셋, 키, 끝난 카드가 남음), 머리 아래 줄(`AI 조작 · 쓸 수 없음(이유)`, `승인 없이 진행(설정 11)`), 카드의 복사. 모델 스냅샷(`hbs_assist::operate::OperateSnapshot`)은 손으로 지어 준다(필드가 공개다). `hbs_schema::language::StatusWord`에 "AI 조작의 낱말" 표의 짝을 더하고 `ux.md` 3절의 그 표를 위 두 표로 옮긴다(같은 변경).
- **범위(path).** `crates/hbs_view_conversation/src/**`, `crates/hbs_view_conversation/tests/**`, `crates/hbs_schema/src/language*`, `crates/hbs_schema/src/language/**`, `crates/hbs_schema/tests/**`, `docs/interfaces/hbs_view_conversation.md`, `docs/interfaces/hbs_schema.md`, `docs/spec/ux.md`(3절만). `crate hbstudio`.
- **수용 기준.**
  1. 손 기준 `*.operate`의 `! card` 줄의 상태마다(허용 기다림, 허용됨, 늘 허용, 승인 없이 진행, 무장 확인 기다림, 실행 전 확인 기다림, 수행 중, 수행함, 수행하지 못함, 쓸 수 없음, 거부됨의 다섯 이유, 철회됨) 카드가 그 낱말과 아이콘을 두 언어로 그린다(창 없는 `frame()` 기록).
  2. `허용 기다림`인 카드에만 답 단추 셋이 있고, 누르면 `ConversationAction`의 그 갈래가 나온다. 카드에 포커스가 있을 때 `Shift+Alt+A`와 `Shift+Alt+X`가 허용과 거부다. 권한 카드와 조작 카드가 함께 있으면 키는 포커스의 카드에 간다.
  3. 끝난 카드가 기록에 남고, 카드 수가 많아도 보이는 행만 짓는다(가상화).
  4. 머리 아래 줄이 통로의 상태와 설정 11대로 보인다.
  5. `hbs_schema`의 낱말 시험이 옮긴 `ux.md` 3절 표와 `StatusWord`의 차례로 통과한다.
  6. 핵심 gate PASS.

## AIC-R · 시작한 쪽 (G)

- **내용.** `hbs_record`: `Header::started_by: Option<StartedByRecord>`, 접기(판 1~3의 머리에 있으면 `Misplaced`). `hbs_wire`: 머리 멤버의 읽기·쓰기(`source` 앞), `control::Start::requested_by: Option<Known<StartedBy>>`(디버그 시작의 안쪽도). `hbs_engine_client`: `StartRequest`의 멤버. `hbs_cli`: 엔진 모드가 받은 `requested_by`를 머리에 적음, 명령줄은 적지 않음. `hbs_runs`: `RunChoices::started_by: Option<StartedBy>`(기본 `None`), 시작에 실음, `RunView`·`RunEntry`·`RunResults`의 `started_by`. `hbs_view_results`: 결과와 이력의 `시작 · AI 에이전트 · …` 행. `Header`·`Start`·`RunChoices`를 구조체 식으로 짓는 곳을 모두 고친다.
- **범위(path).** `crates/hbs_record/src/**`, `crates/hbs_record/tests/**`, `crates/hbs_wire/src/control.rs`, `crates/hbs_wire/src/control/**`, `crates/hbs_wire/src/bodies/control.rs`, `crates/hbs_wire/src/line_read.rs`, `crates/hbs_wire/src/line_read/**`, `crates/hbs_wire/src/line_write.rs`, `crates/hbs_wire/src/line_write/**`, `crates/hbs_wire/src/mask.rs`, `crates/hbs_wire/tests/**`, `crates/hbs_engine_client/src/**`, `crates/hbs_engine_client/tests/**`, `crates/hbs_cli/src/**`, `crates/hbs_cli/tests/**`, `crates/hbs_runs/src/**`, `crates/hbs_runs/tests/**`, `crates/hbs_station/tests/session/**`, `crates/hbs_view_run/src/launch.rs`, `crates/hbs_view_results/src/**`, `crates/hbs_view_results/tests/**`, `docs/interfaces/hbs_record.md`, `docs/interfaces/hbs_wire.md`, `docs/interfaces/hbs_engine_client.md`, `docs/interfaces/hbs_cli.md`, `docs/interfaces/hbs_runs.md`, `docs/interfaces/hbs_view_results.md`. `crate hbstudio`.
- **수용 기준.**
  1. `fixtures/s10/control/agent-start.transcript`의 시작 줄을 엔진이 받아 쓴 기록의 머리가 `agent-started.run.jsonl`의 머리와 가린 필드 밖에서 같다(`started_by` 하나가 더해진 곳 포함). 멤버 없는 시작의 기록 머리에는 멤버가 없다.
  2. `agent-started.run.jsonl`이 접히고 그 판정·종료 코드가 원천 기록(`fixtures/s9/operator/answered.run.jsonl`)과 같다. 판 1~3의 머리에 멤버가 있으면 `Misplaced { n: 0 }`, 모르는 철자는 원문(`Unrecognized`).
  3. `RunChoices::started_by`가 `None`이면 시작 줄이 지금 손 대화록(3·4·5·9단계)과 바이트로 같다(그 시험이 그대로 통과한다). `Some(Agent)`이면 시작 줄이 `agent-start.transcript`와 같다.
  4. 명령줄 `hbs run`의 기록 머리에는 멤버가 없다(기준 기록의 바이트 그대로).
  5. 결과 보기와 이력이 멤버가 있으면 `시작 · AI 에이전트 · Claude · 허용됨`(두 언어)을, 없으면 그 행을 그리지 않는다. 내보내기의 바이트는 그대로다.
  6. 핵심 gate PASS.

## AIC-A · 대화의 통로와 카드 모델 (G)

- **내용.** `hbs_agent`: `open_with_control`(둘째 서버, 표의 핸들 기준 쓰기와 회수 뒤 지우기, `ControlFailure`). `hbs_assist`: `peer`가 대화마다 `host::Channel`을 열고 지님, `operate`의 본문(카드, 번호, 턴 묶음, 한 번에 하나, `Check`·`card_available`·승인·`Perform`, 설정 11, 늘 허용, 턴 취소와 대화의 끝, 철회, `finish_operation`의 답, 카드 한도), `NotInThisStage`를 지움.
- **범위(path).** `crates/hbs_agent/src/**`, `crates/hbs_agent/tests/**`, `crates/hbs_assist/src/**`, `crates/hbs_assist/tests/**`, `docs/interfaces/hbs_agent.md`, `docs/interfaces/hbs_assist.md`. `protected crates/hbs_assist/Cargo.toml`(시험의 dev 의존이 필요할 때만). `crate hbstudio`.
- **수용 기준.**
  1. `open_with_control`이 재생 ACP 상대에게 보낸 `session/new`의 `mcpServers`가 지식 서버 다음에 `hbstudio-operate`, 그 실행 파일, `["--ticket", <표 경로>]`, 빈 `env`다(상대의 일지). 표 파일은 대화 폴더의 `control\ticket.json`이고 바이트가 준 것과 같다. 회수를 확인한 닫기 뒤 표가 없고, 회수하지 못하면 남는다.
  2. 실행 파일이 없거나 `.exe`가 아니면 `ControlFailure::Executable`이고 에이전트를 띄우지 않는다. 표를 쓰지 못하면 `ControlFailure::Ticket`이다.
  3. 모델 시험(통로는 시험이 맡은 파이프 손님): 손 기준 `*.operate`의 `p>` 줄을 주면 `! card` 줄의 상태 차례와 `p<` 줄의 결과가 나온다. 조립 몫(`Check`의 가용성, `Perform`의 수행)은 시험이 `card_available`, `card_waits`, `finish_operation`으로 맡는다.
  4. 진행 중인 턴이 없을 때 `no_turn`, 앞 카드가 끝나지 않았을 때 `busy`, 턴 취소 뒤 `turn_cancelled`(기다리던 카드와 그 턴의 다음 요청), 대화의 끝에 `conversation_closed`다. 설정 11이 켜지면 승인을 받는 카드가 `Performing(WithoutApproval)`이고, 늘 허용은 그 동작만 그 대화에서만이다. 조회와 안전 쪽은 설정과 상관없이 `None`이다.
  5. 사람의 [거부]와 철회는 `Perform`을 내지 않는다(조립이 아무것도 하지 않음을 사건으로 본다).
  6. 핵심 gate PASS. 두 크레이트에 `NotInThisStage`가 없다.

## AIC-P · 조립: 같은 길 (G)

- **내용.** `hbstudio`: `ConversationPlaces`에 조작 서버의 자리, 대화를 `open_with_control`로 엶(서버가 없으면 지식 서버만), `OperateEvent::Check`와 `Perform`을 받아 동작 표 서른셋을 사람의 명령과 같은 가용성 함수와 같은 모델의 일로 함(필요하면 지금 `available_when` 닫힘과 뷰 안의 판단을 한 함수로 나눔), 결과의 사실(`hbs_wire::operate`의 짓기), 무장 대화상자와 실행 전 확인의 기다림(`card_waits`), 조작의 시작에 `RunChoices::started_by = Some(Agent)`, 설정 11을 모델에 줌. `hbs_view_run`: 실행 패널의 시작을 인자로 여는 표면(조작의 시작이 대화 상자 대신 쓴다). 주도 세션 판단 필요로 남긴 동작(계약 59의 3.7절)은 판단에 따라 더하거나 빼고, 판단 전에는 도구가 없다.
- **범위(path).** `crates/hbstudio/src/**`, `crates/hbstudio/tests/**`, `crates/hbs_view_run/src/**`, `crates/hbs_view_run/tests/**`, `docs/interfaces/hbstudio.md`, `docs/interfaces/hbs_view_run.md`, `docs/interfaces/hbs_control_mcp.md`(읽기 절만). `protected crates/hbstudio/Cargo.toml`(시험의 dev 의존이 필요할 때만).
- **수용 기준.** 창 없는 앱 시험. 에이전트는 재생 ACP 상대, 조작 서버는 시험이 띄우는 실제 `hbs_control_mcp.exe`, 엔진은 재생 상대다.
  1. ACC-7.9: `look.operate`, `unavailable.operate`의 차례: 조회의 사실이 화면의 스냅샷과 같고(`get_state`의 손 바이트), 쓸 수 없는 조작은 카드가 기다리지 않고 그 명령의 이유 그대로다(실행 패널의 `다른 실행이 진행 중임`).
  2. ACC-7.10: `allowed-simulation.operate`(사람의 [허용] 뒤 엔진이 받은 시작 줄이 `agent-start.transcript`의 줄과 같음), `refused.operate`(파일의 바이트가 그대로).
  3. ACC-7.11: `bench-arming.operate`: [허용] 뒤 무장 대화상자가 뜨고, 사람의 [무장] 전에는 엔진에 시작이 가지 않으며, 무장 뒤에 시작한다. 사람이 취소하면 `수행하지 못함(무장 확인 취소)`이고 시작이 가지 않는다. 무장 대화상자, 검토의 수락, 실행 전 확인의 답, 팩 허용, 허가, 수동 동사, 두 번째 정지에 닿는 조작이 서른셋 가운데 없다(표를 훑는 시험).
  4. ACC-7.12: `without-approval.operate`: 설정 11이 켜지면 카드가 기다리지 않고 시작 줄의 `approval`이 `without_approval`이다. 수락한 전원 넣는 줄이 있으면 설정 11이 켜져도 실행 전 확인이 뜬다.
  5. ACC-7.13: `turn-cancel.operate`의 차례와, 사람이 같은 때 실행을 시작하면 허용된 조작이 실행 바로 전의 다시 묻기에서 `쓸 수 없음(다른 실행이 진행 중임)`이다.
  6. 동작 표의 바꿈 열셋과 조회 열 가운데 적어도 `open_folder`, `open_document`, `save_document`, `choose_dut`, `list_records`, `get_run`이 화면을 사람의 명령과 같게 바꾸거나 같은 사실을 준다(동작마다 한 사례).
  7. 핵심 gate PASS, 전체 gate PASS(`-StageEnd`는 주도 세션). 트리에 `NotInThisStage`가 없다.

## 별도 검토와 소유자 확인

- 별도 검토(ADR 0026): AIC-M(새 프로토콜과 파이프의 보안), AIC-R(기록과 제어 프로토콜), AIC-P(실행과 무장의 길). 나머지는 단계 전체 검토가 본다.
- 소유자 확인 필요: 실제 Claude·Codex·Copilot으로 둘째 MCP 서버가 뜨는지, 도구 호출 전의 권한 요청, 취소, 긴 호출의 시간 한도(계약 59의 12절). 카드와 설정 11 항목의 모양(화면 확인표).
- 문서 꾸러미(설명서 `docs/manual/README.md`의 「AI 도우미」 장)는 P 뒤다.
