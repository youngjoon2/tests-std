# AIC-C 구현 계획

- 근거: ADR 0045(A의 판단 1~9, 주도 세션이 확인한 B의 10~12, 판정 D의 21~24), 계약 59(`docs/interfaces/hbs_control_mcp.md`)와 각 크레이트 문서의 「AI 조작」 절, 손 기준 `fixtures/s10/control/`(`*.operate` 열여덟, `ticket.json`, `agent-start.transcript`, `agent-started.run.jsonl`).
- 계약 꾸러미 AIC-C가 넣은 것: 새 크레이트 `hbs_control_mcp`(골격), `hbs_wire::operate`(표 서른다섯과 상수·철자는 진짜, 코덱은 골격), `hbs_record::started_by`(진짜), `hbs_agent`의 `open_with_control`(골격), `hbs_assist::operate`(골격. 공개 타입과 필드는 이 판이 전부). 본문이 필요한 자리는 `NotInThisStage`다. 아래 꾸러미가 모두 지운다.
- 꾸러미는 일곱이다. 같은 물결의 두 꾸러미는 `path`가 겹치지 않는다. 물결이 다르면 같은 파일을 차례로 고칠 수 있다(「겹침의 차례」). 뒤 물결이 앞 물결의 범위 밖 시험을 깨지 않게, 앞 물결이 쓰는 공개 표면(필드, 갈래)은 계약 꾸러미가 지금 다 정했다(「앞 물결이 기대는 표면」).
- 모든 꾸러미에 같은 것: 실장비, 실제 AI 에이전트, GUI 띄우기, 화면 도구를 쓰지 않는다. 시험의 에이전트는 testkit의 재생 상대이고 엔진은 재생 상대나 시뮬레이터다. `%LOCALAPPDATA%\hbstudio` 아래에 쓰지 않는다(시험은 `target\` 아래의 scratch 폴더). TCP는 쓰지 않는다(통로는 이름 있는 파이프다).

## 물결과 차례

| 물결 | N 차선 | G 차선 | 기대는 것 |
|---|---|---|---|
| 1 | AIC-W (wire 코덱) | AIC-S (설정 11) | AIC-C 병합 |
| 2 | AIC-M (조작 서버와 파이프) | AIC-V (카드 뷰와 낱말) | W(M만) |
| 3 | 없음 | AIC-R (시작한 쪽) 다음 AIC-A (대화의 통로, 카드 모델, 새 파일의 제안) | W, M(A만). R과 A는 G 차선 둘이고 차례대로 돈다(판정 AIC-C의 요청 7) |
| 4 | 없음 | AIC-P (조립: 같은 길) | A, R, S, V, M |
| 뒤 | | 별도 검토: M, R, P(프로토콜과 무장 길). 문서 꾸러미(설명서의 「AI 도우미」 장) | P |

R이 G 차선인 까닭: `StartRequest`를 구조체 식으로 짓는 곳이 `hbs_runs/src/control.rs`와 `hbs_station/tests/session/mod.rs`(gpui 크레이트)에 있고, `RunChoices`를 짓는 곳이 `hbs_view_run/src/launch.rs`에 있다. 멤버를 더하는 꾸러미가 그곳을 함께 고친다.

## 앞 물결이 기대는 표면 (뒤 물결이 바꾸지 않는다)

| 표면 | 정한 곳 | 쓰는 꾸러미(물결) | 뒤에 고치는 꾸러미 | 규칙 |
|---|---|---|---|---|
| `hbs_assist::operate::OperateSnapshot`의 공개 필드 다섯(`channel`, `cards`, `dropped`, `without_approval`, `allowed`), `OperationCard`, `CardState`의 갈래 여덟, `CardWait`의 넷, `OperateEvent`의 셋, `OperateError` | 골격(AIC-C) | V(2)의 시험이 구조체 식으로 짓는다 | A(3) | A는 필드와 갈래를 더하거나 빼지 않는다. 더해야 하면 막고 보고한다 |
| `hbs_wire::operate::Operation`의 갈래와 인자 타입, `OPERATIONS`, `OutcomeKind` | 골격(AIC-C) | W(1), M(2), A(3), P(4) | 없음 | 표를 바꾸는 것은 계약 변경 꾸러미뿐이다 |
| `Header::started_by`, `control::Start::requested_by`, `StartRequest`, `RunChoices::started_by`, `RunView`·`RunEntry`·`RunResults`의 `started_by` | R(3) | P(4) | 없음 | R이 그것을 구조체 식으로 짓는 자리를 모두 고친다(R의 범위) |
| 모델의 새 메서드(`card_resumes`, `revoke_allowed`, `propose_new_file`) | 골격(AIC-C) | V(2)는 부르지 않는다(사건만 낸다), P(4)가 부른다 | A(3)가 본문 | 서명을 바꾸지 않는다 |

## 겹침의 차례

| 파일 | 고치는 꾸러미(물결) |
|---|---|
| `crates/hbs_wire/tests/hbs_wire.rs`(시험 뿌리) | W(1), R(3) |
| `docs/interfaces/hbs_wire.md` | W(1), R(3) |
| `docs/interfaces/hbs_control_mcp.md` | W(1), M(2), A(3), P(4). 셋째부터는 그 꾸러미가 쓴 자리의 「시험」 줄과 상태 줄만 |
| `docs/spec/ux.md` | S(1)의 11절, V(2)의 3절 |
| `crates/hbs_view_settings/src/**` | S(1) |
| `crates/hbs_view_results/src/**` | R(3)의 시작한 쪽과 내보내기 판단의 나눔 |
| `crates/hbs_view_run/src/**` | R(3)의 `RunChoices` 식(`launch.rs`), P(4)의 가용성 나눔과 조작의 시작 |
| `docs/interfaces/hbstudio.md` | P(4)만 |

## 가용성 판단의 자리 (판정 J7)

조작은 사람의 명령과 같은 판단 함수를 지난다(계약 59의 3절). 아래는 동작마다 그 판단이 지금(base `5b70561`) 있는 크레이트와 표면, 나눠야 하는지, 나누는 꾸러미다. "조립"은 `crates/hbstudio/src/assembly_register.rs`의 `availability`와 그 갈래(`wave2_availability`, `list_availability`, `new_project_availability`), `assembly_stage5.rs`의 `availability`, `assembly_selection.rs`의 `choice_reason`이다. 인자의 검사(계약 59의 4.4절의 경로 규칙, 프로젝트에 없는 파일)는 판단 뒤에 조립(P)이 한다.

| 동작 | 사람의 명령 | 판단이 지금 있는 자리 | 나눔 | 꾸러미 |
|---|---|---|---|---|
| `get_state` | 상태 표시줄·탭·패널의 스냅샷 | 없음(늘 쓸 수 있음) | 없음 | P |
| `list_tests` | 탐색의 테스트 행 | 조립의 `ProjectState` 갈래(`NoFolder`, `Failed`: `COMMAND_RESCAN`, `FILE_FINDER`와 같은 판단), `hbs_workspace` | 조립 안의 `match`를 조립의 함수로 | P |
| `get_diagnostics` | `hbstudio.problems.check_project` | 조립의 `list_availability` → `hbs_workspace::ProjectCheck::refusal`(모델 함수), 글은 `hbs_view_problems::PROJECT_NO_FOLDER`·`project_refusal_reason_in`(공개) | 글 짓기를 조립의 함수로 | P |
| `get_plan` | 단계 보기 | 조립(`models.analysis()` 없음 → `no_packs`), `hbs_workspace`의 문서와 선택 | 조립의 함수로 | P |
| `get_run` | 실행 패널 | 없음 | 없음 | P |
| `list_records` | 결과 패널의 이력 | `hbs_runs::Runs::read_history`의 `RunError`(모델) | 없음 | P |
| `get_record` | 결과 보기 | `hbs_runs::Runs::open_record`의 `RunError`(모델) | 없음 | P |
| `list_packs` | `hbstudio.packs` | 조립 `stage5::availability`(`models.registries()`) | 조립의 함수로 | P |
| `list_profiles` | `COMMAND_PICK_DUT`의 목록 | 조립의 `ProjectState` 갈래 | 조립의 함수로 | P |
| `list_benches` | `COMMAND_PICK_BENCH`의 목록 | 조립 `wave2_availability`의 `ProjectState` 갈래 | 조립의 함수로 | P |
| `open_folder` | `COMMAND_OPEN_FOLDER` | 조립(늘 쓸 수 있음). 최근 폴더는 `hbs_workspace`의 UI 상태(`parts.recent`) | 4.4의 (c)를 조립이 더함 | P |
| `new_project` | `hbstudio.project.new_project` | 조립의 `new_project_availability`(이미 함수). 칸을 채워 여는 표면은 없음 | 마법사에 칸을 채워 여는 공개 표면을 `hbs_view_dut`에 더함 | P |
| `open_example` | 환영 쪽의 예제 | 조립의 `Assembly::welcome_busy`, `hbs_workspace::create_welcome_example`의 거부 | 조립의 함수로 | P |
| `open_document` | 탐색의 열기 | `hbs_workspace::Documents::open`의 `OpenError`(모델) | 없음 | P |
| `new_test` | `COMMAND_NEW_TEST` | 조립(경로 창 뒤의 쓰기), `hbs_workspace`의 새 파일 쓰기 거부 | 조립의 함수로 | P |
| `save_document` | `shell.tab.save` | `hbs_shell`의 탭 명령, `hbs_workspace::Documents`의 `saving` | 없음 | P |
| `import_test` | `hbstudio.test.import` | 조립(경로 창, `PathPurpose::Import`), 변환의 거부(`hbs_files`/`hbs_workspace`) | 조립의 함수로. 쓰지 않고 `propose_new_file` | P(조립), A(검토의 새 파일) |
| `export_test` | `hbstudio.test.export` | 조립 `availability`의 첫 갈래: 활성 탭의 종류(`TabViews::Script \| Csv`) | 인자 `source`로 같은 판단(프로젝트의 `.hbt`)을 하는 조립의 함수로 | P |
| `export_record` | `hbstudio.results.export_*` | `hbs_view_results::ResultsView::action_reason`(뷰 메서드, 고른 기록에 묶임) | 기록 하나를 받는 함수로 나눔(`action_reason`이 그것을 부름) | R |
| `set_setting` | 설정 창의 항목 | `hbs_view_settings::prepare::parse_text`(크레이트 안 함수), `hbs_workspace`의 쓰기 거부 | `parse_text`를 공개 함수로 | S |
| `choose_dut` | `COMMAND_PICK_DUT` | 조립 `availability`의 `PICK_DUT` 갈래(`fixed.running`, `ProjectState`) | 조립의 함수로 | P |
| `choose_bench` | `COMMAND_PICK_BENCH` | 조립의 `choice_reason`(이미 함수)과 `ProjectState` | 없음 | P |
| `choose_target` | `COMMAND_PICK_TARGET` | 조립의 `choice_reason` | 없음 | P |
| `start_simulation` | `shell.run.start` | 조립의 `COMMANDS_STAGE4` 갈래: `hbs_station::Station::can_attempt_launch`(모델)와 `hbs_view_run::RunPanel`의 `frame().start`(뷰의 상태, 비공개 `RunPanel::available`) | `RunPanel`의 시작 판단을 공개 함수로 | P |
| `debug_control` | 디버그 키 넷 | 조립 `stage5::availability`의 `walker`: `hbs_runs::RunView::debug_action`(모델), `hbs_view_run`의 `ReplayFrame::action`(공개) | 조립의 함수로(기록 걷기는 조작이 아니다) | P |
| `set_breakpoint` | F9, 중단점 목록 | 조립 `stage5::availability`(원문 탭), `hbs_view_run::BreakpointList::reason`(뷰 엔티티), `hbs_workspace::BreakpointError` | 인자(파일, 줄)로 `hbs_workspace`의 중단점 표면을 부르는 조립의 함수로 | P |
| `replay_plan` | 디버그 키의 계획 재생 | 조립 `stage5::availability`의 `Walker::NewReplay` | 조립의 함수로 | P |
| `bench_discover` | `COMMAND_BENCH_DISCOVER` | `hbs_view_bench::BenchAction::unavailable(&BenchSnapshot)`(공개 함수), 조립 `discovery_finder`(레지스트리 준비) | 레지스트리 판단을 조립의 함수로 | P |
| `bench_connect` | `COMMAND_BENCH_CONNECT` | `BenchAction::unavailable` | 없음 | P |
| `bench_preflight` | `COMMAND_BENCH_PREFLIGHT` | `BenchAction::unavailable` | 없음 | P |
| `start_bench_run` | `shell.run.start`(대상 벤치) | `start_simulation`과 같음, 무장 상태는 `BenchSnapshot` | `start_simulation`과 같음 | P |
| `bench_close` | `COMMAND_BENCH_CLOSE` | `BenchAction::unavailable` | 없음 | P |
| `stop_run` | `shell.run.stop` | 조립의 `COMMANDS_STAGE4` 갈래: `RunPanel`의 `frame().stop` | `RunPanel`의 정지 판단을 공개 함수로 | P |
| `pause_run` | F6 | 조립 `stage5::availability`의 `walker`(Run → `RunView::debug_action(Pause)`) | 조립의 함수로 | P |
| `make_safe` | "안전 상태로" | `BenchAction::MakeSafe.unavailable` → `hbs_station::BenchSnapshot::make_safe_unavailable`(모델) | 없음 | P |

판단을 나누는 크레이트와 그 꾸러미의 path: `hbs_view_settings`(S), `hbs_view_results`(R), `hbs_view_run`·`hbstudio`(P). 새 표면을 더하는 크레이트: `hbs_view_dut`·`hbs_view_bench`(P), `hbs_view_review`(A).

## AIC-W · `hbs_wire::operate`의 코덱 (N)

- **내용.** 골격 코덱을 쓴다: `Ticket::{encode, decode}`, `decode_channel_line`, `encode_outcome`, `encode_request`, `operation_of_tool_call`, `tool_list`, `tool_result`, 서버가 짓는 `channel_closed`. 동작마다의 결과(`facts`)를 짓는 타입 있는 입력과 짓기(계약 59의 3절 "결과" 칸, 7절의 꼴: 두 언어의 짝, 낱말의 철자, `null`과 `unavailable`·`unknown`, 쪽). 멤버 차례, 겹친 키와 모르는 멤버의 거부, 줄 한도.
- **범위(path).** `crates/hbs_wire/src/operate.rs`, `crates/hbs_wire/src/operate/**`, `crates/hbs_wire/tests/hbs_wire.rs`, `crates/hbs_wire/tests/operate/**`, `docs/interfaces/hbs_wire.md`, `docs/interfaces/hbs_control_mcp.md`. `crate hbs_control_mcp`, `crate hbs_assist`(쓰는 쪽이 깨지지 않는지).
- **수용 기준.**
  1. `fixtures/s10/control/*.operate`의 `p>` 줄마다 `decode_channel_line`이 읽고(인사, 요청, 철회. 인사 전의 요청과 판 2의 인사도), 읽은 값을 `encode_request`로 쓰면 그 줄과 바이트로 같다. `p<` 줄의 결과와 오류는 `encode_outcome`과 오류 짓기로 같은 바이트가 된다: `performed`, `unavailable`, `refused`의 다섯 `by`(`person`, `turn_cancelled`, `no_turn`, `busy`, `conversation_closed`), `could_not_perform`, `withdrawn`, `-32030`, `-32031`, `-32032`.
  2. `tool_list()`가 `look.operate`의 `tools/list` 답의 `result`와 바이트로 같다(도구 서른다섯). `tool_result(outcome)`은 결과의 바이트를 그대로 글로 싣고 `isError`가 `performed`가 아닐 때만 참이다(손 기준의 `a<` 줄). 서버의 `channel_closed` 결과가 `channel-closed.operate`의 `a<` 줄과 같다.
  3. `operation_of_tool_call`이 손 기준의 `tools/call`과 서른다섯 동작마다(손으로 쓴 사례 표) 타입 있는 `Operation`을 낸다. 모르는 이름(`arm_bench`, `install_pack`)은 `UnknownTool`, 꼴이 틀린 인자(`unavailable.operate`의 `"file":3`), 모르는 멤버, 빈 글은 거부한다.
  4. `Ticket::decode(ticket.json)`이 읽히고 `encode`가 같은 바이트다(끝의 LF 포함). 다른 판, 모르는 멤버, 대문자·짧은 hex, 접두가 다른 파이프 이름, 겹친 키는 원인과 함께 거부된다.
  5. 결과 짓기: 손 기준 `look.operate`의 `get_state`, `import-proposal.operate`의 `import_test`, `new-project.operate`의 `new_project`, 두 벤치 대화록의 `arming` 사실을 타입 있는 입력으로 지으면 그 바이트다. 모르는 값을 0·`false`·빈 글로 쓰는 입력은 타입이 받지 않는다(시험이 이름 붙인 변이로 본다). `bench_discover`의 사실에 주소를 싣는 입력이 없다.
  6. 한 줄이 `CHANNEL_LINE_BYTES`를 넘는 결과는 쪽을 줄이고 `truncated`가 참이다. 넘는 줄은 쓰지 않는다.
  7. 핵심 gate PASS. `hbs_wire`의 `NotInThisStage`가 없다.

## AIC-S · 설정 11 (G)

- **내용.** `hbs_workspace`: `SettingKey::AgentOperationsWithoutApproval`, `SETTING_KEYS` 열, `SettingValue::Flag(bool)`, 참·거짓만 받는 읽기, `SettingsSnapshot::agent_operations_without_approval()`(빈 값·잘못된 값·파일 오류는 거짓), 쓰기. `hbs_view_settings`: 범주 "에이전트"의 마지막 항목, 토글, 켜짐의 낱말, 잘못된 값의 줄. 설정 창의 입력 검사(`prepare::parse_text`)를 조작이 부를 공개 함수로 나눈다(J7: `set_setting`의 판단. 모양 설정 넷만 받는 입력 타입). `quality-rules.md` 2장의 번호 칸 `11(계약 59)`를 `11`로 고친다. 근거 시험(`SETTING_KEYS`와 표, `ux.md` 11절)을 열로 고친다.
- **범위(path).** `crates/hbs_workspace/src/**`, `crates/hbs_workspace/tests/**`, `crates/hbs_view_settings/src/**`, `crates/hbs_view_settings/tests/**`, `docs/interfaces/hbs_workspace.md`, `docs/interfaces/hbs_view_settings.md`, `docs/architecture/quality-rules.md`, `docs/spec/ux.md`(11절만). `crate hbstudio`(설정 수를 세는 조립 시험이 깨지면 멈추고 보고: 그 파일은 P의 범위다).
- **수용 기준.**
  1. `settings.toml`의 `agent_operations_without_approval = true`를 읽으면 켜짐, `false`와 키 없음은 꺼짐이다. 글 `"true"`, 정수는 원문과 이유(`값의 종류가 맞지 않음`)가 든 잘못된 값이고 꺼짐으로 친다. 깨진 파일, 읽지 못한 파일, 폴더를 모름도 꺼짐이다.
  2. 설정 창의 토글이 그 키만 쓴다: 쓰기 앞뒤 파일의 다른 바이트가 그대로다(주석, 차례, 모르는 키). `기본값으로`가 키를 지운다.
  3. 설정 창에 항목이 열이고 설정 11은 "에이전트"의 마지막이다. 켜진 동안 `승인 없이 진행`이 아이콘과 함께 보인다. 잘못된 값의 줄이 보인다. 설명 글이 ux 11절의 글이다(AI 벤치 실행마다의 확인이 그대로라고 말한다).
  4. 나눈 입력 검사가 설정 창의 칸과 같은 이유를 준다(같은 입력에 같은 `FieldRefusal`). 설정 11과 경로 다섯은 그 함수가 받지 않는다.
  5. `quality-rules.md` 2장의 표와 `SETTING_KEYS`의 근거 시험이 열 행(1은 없앰)으로 통과한다.
  6. 핵심 gate PASS.

## AIC-M · 조작 서버와 파이프 (N)

- **내용.** `hbs_control_mcp`의 본문: 인자(`--ticket <절대 경로>`), 표 읽기, 서버(파이프에 붙기, 인사, MCP 악수, 악수 실패 뒤의 `-32010`, `tools/list`, `tools/call`을 `operate.request`로 하나씩, 결과의 글, `notifications/cancelled`를 `operate.withdraw`로 옮기고 그 요청에 답하지 않음, 늦은 답을 버림, 통로가 닫힌 뒤의 `channel_closed`, stdin 끝에서 끝남), 앱 쪽 끝 `host::Channel`(이 사용자만의 보안 서술자, `PIPE_REJECT_REMOTE_CLIENTS`, `FILE_FLAG_FIRST_PIPE_INSTANCE`, 인스턴스 하나, 임의 이름과 비밀, 첫 메시지의 거부 차례(`-32032`, `-32030`, `-32031`)와 거부 시 닫기, 배경 스레드의 읽기, `next_event`, `reply`, `close`). `windows` 기능(Win32_System_Pipes, Win32_Security, Win32_Security_Authorization, Win32_Storage_FileSystem, Win32_System_IO, Win32_Foundation, Win32_System_Threading. 주도 세션이 받았다: 판정 AIC-C의 요청 5).
- **범위(path).** `crates/hbs_control_mcp/**`, `docs/interfaces/hbs_control_mcp.md`. `protected crates/hbs_control_mcp/Cargo.toml`, `protected Cargo.lock`. `crate hbs_assist`.
- **수용 기준.**
  1. 한도 있는 감독기 아래 실제 `hbs_control_mcp.exe`를 띄우고, 시험이 `host::Channel`로 앱 쪽 끝을 맡고 stdin으로 에이전트 몫을 하면, 서버가 보는 손 기준(계약 59의 9절 표에서 "M"인 파일: `look`, `allowed-simulation`, `refused`, `unavailable`, `bench-arming`, `bench-armed`, `without-approval`, `kind-allowed`, `turn-cancel`, `withdrawn`, `channel-closed`, `new-project`, `import-proposal`, `ticket-refused`, `ticket-unavailable`)의 `a<`·`p>` 줄이 바이트로 같게 나온다(시험이 `p<`와 `a>` 줄을 준다).
  2. 비밀이 틀린 인사에 앱 쪽 끝이 `-32030`을 답하고 파이프를 닫으며 `ChannelEnd::TicketRefused`다. 인사 전의 요청은 `-32032`, 비밀이 맞는 판 2의 인사는 `-32031`과 `data.supported`이고 둘 다 파이프를 닫는다(`hello-required`, `protocol-unsupported`. 시험이 손님 몫을 한다). 둘째 클라이언트는 붙지 못한다. 서버의 악수는 `-32021 channel_unavailable`(`ticket_refused`)이다.
  3. 표를 읽지 못하면 악수가 `-32020 ticket_unavailable`이고 그 뒤 요청은 `-32010 initialize_incomplete`다(`ticket-unavailable`). 파이프가 닫힌 뒤의 `tools/call`은 `channel_closed`이고 서버는 다시 붙지 않는다(`channel-closed`). stdin이 끝나면 서버가 0으로 끝난다.
  4. 진행 중인 `tools/call`에 `notifications/cancelled`가 오면 `operate.withdraw`가 가고 그 MCP 요청에는 답하지 않는다. 늦게 온 앱의 답은 버린다(`withdrawn`).
  5. 조작이 한 번에 하나다: 앞 `tools/call`의 답 전에 온 둘째 `tools/call`은 앞 답 뒤에 간다(서버가 줄을 세운다).
  6. 다른 사용자의 접근을 막는 보안 서술자가 붙는다(시험이 파이프의 DACL을 읽어 이 사용자 SID 하나만 허용임을 본다). 원격 거부 깃발이 선다.
  7. gate의 `reach`와 `api` 규칙 `control-mcp`가 통과한다(프로세스 띄우기, 네트워크 없음). 핵심 gate PASS. 이 크레이트에 `NotInThisStage`가 없다.

## AIC-V · 조작 카드의 뷰와 낱말 (G)

- **내용.** `hbs_view_conversation`: 카드(자리, 줄, 상태와 승인의 낱말과 아이콘, 답 단추 셋, 키, 끝난 카드가 남음, 빠진 수), 머리 아래 줄(`AI 조작 · 쓸 수 없음(이유)`, `승인 없이 진행(설정 11)`, 늘 허용 목록의 줄과 [거두기]), 카드의 복사, 동작의 제목 표(`hbs_assist.md`의 「카드의 글」). 모델 스냅샷(`hbs_assist::operate::OperateSnapshot`)은 손으로 지어 준다(공개 필드 다섯은 계약 꾸러미가 정했다). `ConversationAction`에 답 셋과 거두기의 갈래를 더한다(조립이 모델에 잇는 것은 P). `hbs_schema::language::StatusWord`에 "AI 조작의 낱말" 표의 짝(상태 축, 승인 축)을 더하고 `ux.md` 3절의 그 표를 위 두 표로 옮긴다(같은 변경).
- **범위(path).** `crates/hbs_view_conversation/src/**`, `crates/hbs_view_conversation/tests/**`, `crates/hbs_schema/src/language*`, `crates/hbs_schema/src/language/**`, `crates/hbs_schema/tests/**`, `docs/interfaces/hbs_view_conversation.md`, `docs/interfaces/hbs_schema.md`, `docs/spec/ux.md`(3절만). `crate hbstudio`.
- **수용 기준.**
  1. 손 기준 `*.operate`의 `! card` 줄마다(상태 열하나와 승인 셋, 거부의 다섯 이유, 수행하지 못함과 쓸 수 없음의 이유) 카드가 그 낱말과 아이콘을 두 언어로 그린다(창 없는 `frame()` 기록). 상태와 승인이 `<상태> · <승인>`으로 한 줄이다.
  2. `허용 기다림`인 카드에만 답 단추 셋이 있고, 누르면 `ConversationAction`의 그 갈래가 나온다. 기다림 넷의 카드에는 단추가 없다. 카드에 포커스가 있을 때 `Shift+Alt+A`와 `Shift+Alt+X`가 허용과 거부다. 권한 카드와 조작 카드가 함께 있으면 키는 포커스의 카드에 간다.
  3. 끝난 카드가 기록에 남고, 카드 수가 많아도 보이는 행만 짓는다(가상화). `dropped`가 0이 아니면 그 수의 줄이 있다.
  4. 머리 아래 줄이 통로의 상태와 설정 11대로 보인다. `allowed`의 동작마다 늘 허용 줄과 [거두기]가 허용한 차례로 있고, 누르면 거두기의 갈래가 나온다(`kind-allowed.operate`의 차례).
  5. `hbs_schema`의 낱말 시험이 옮긴 `ux.md` 3절 표와 `StatusWord`의 차례로 통과한다.
  6. 핵심 gate PASS.

## AIC-R · 시작한 쪽 (G)

- **내용.** `hbs_record`: `Header::started_by: Option<StartedByRecord>`, 접기(판 1~3의 머리에 있으면 `Misplaced`). `hbs_wire`: 머리 멤버의 읽기·쓰기(`source` 앞), `control::Start::requested_by: Option<Known<StartedBy>>`(디버그 시작의 안쪽도). `hbs_engine_client`: `StartRequest`의 멤버. `hbs_cli`: 엔진 모드가 받은 `requested_by`를 머리에 적음, 명령줄은 적지 않음. `hbs_runs`: `RunChoices::started_by: Option<StartedBy>`(기본 `None`), 시작에 실음, `RunView`·`RunEntry`·`RunResults`의 `started_by`. `hbs_view_results`: 결과와 이력의 `시작 · AI 에이전트 · …` 행, 내보내기 판단을 기록 하나를 받는 함수로 나눔(J7: `export_record`). 새 필드를 구조체 식으로 짓는 자리를 모두 고친다: `Header`는 `hbs_cli`의 `src/output.rs`·`src/run.rs`·`tests/fx_start/mod.rs`, `hbs_record`의 `src/fixtures/*`·`tests/builders/mod.rs`, `hbs_wire`의 `src/line_read.rs`·`tests/generated/mod.rs`. `control::Start`는 `hbs_cli`의 `src/engine_control.rs`와 시험, `hbs_wire`의 `tests/control`. `StartRequest`는 `hbs_runs/src/control.rs`, `hbs_station/tests/session/mod.rs`. `RunChoices`는 `hbs_runs/src/{control,lib}.rs`, `hbs_view_run/src/launch.rs`. `RunView`·`RunEntry`·`RunResults`는 `hbs_runs`의 `src`(`fixtures` 포함)·`tests`, `hbs_view_results/tests/results/**`.
- **범위(path).** `crates/hbs_record/src/**`, `crates/hbs_record/tests/**`, `crates/hbs_wire/src/control.rs`, `crates/hbs_wire/src/control/**`, `crates/hbs_wire/src/bodies/control.rs`, `crates/hbs_wire/src/line_read.rs`, `crates/hbs_wire/src/line_read/**`, `crates/hbs_wire/src/line_write.rs`, `crates/hbs_wire/src/line_write/**`, `crates/hbs_wire/src/mask.rs`, `crates/hbs_wire/tests/**`, `crates/hbs_engine_client/src/**`, `crates/hbs_engine_client/tests/**`, `crates/hbs_cli/src/**`, `crates/hbs_cli/tests/**`, `crates/hbs_runs/src/**`, `crates/hbs_runs/tests/**`, `crates/hbs_station/tests/session/**`, `crates/hbs_view_run/src/launch.rs`, `crates/hbs_view_results/src/**`, `crates/hbs_view_results/tests/**`, `docs/interfaces/hbs_record.md`, `docs/interfaces/hbs_wire.md`, `docs/interfaces/hbs_engine_client.md`, `docs/interfaces/hbs_cli.md`, `docs/interfaces/hbs_runs.md`, `docs/interfaces/hbs_view_results.md`. `crate hbstudio`.
- **리드의 결정이 필요한 것.** `crates/hbs_record/src/fixtures/**`와 `crates/hbs_runs/src/fixtures/**`는 fixture 모듈이다(`fixtures/README.md` 규칙 3: 구현 꾸러미에게 읽기 전용). 새 선택 필드를 더하면 그 구조체 식이 깨지므로 R의 범위에 들어야 한다. 고치는 것은 새 필드를 `None`으로 더하는 것뿐이고 값은 바꾸지 않는다. 주도 세션이 이 예외를 받거나, 그 두 폴더만 고치는 계약 변경을 R 앞에 둔다.
- **수용 기준.**
  1. `fixtures/s10/control/agent-start.transcript`의 시작 줄을 엔진이 받아 쓴 기록의 머리가 `agent-started.run.jsonl`의 머리와 가린 필드 밖에서 같다(`started_by` 하나가 더해진 곳 포함). 멤버 없는 시작의 기록 머리에는 멤버가 없다.
  2. `agent-started.run.jsonl`이 접히고 그 판정·종료 코드가 원천 기록(`fixtures/s9/operator/answered.run.jsonl`)과 같다. 판 1~3의 머리에 멤버가 있으면 `Misplaced { n: 0 }`, 모르는 철자는 원문(`Unrecognized`).
  3. `RunChoices::started_by`가 `None`이면 시작 줄이 지금 손 대화록(3·4·5·9단계)과 바이트로 같다(그 시험이 그대로 통과한다). `Some(Agent)`이면 시작 줄이 `agent-start.transcript`와 같다.
  4. 명령줄 `hbs run`의 기록 머리에는 멤버가 없다(기준 기록의 바이트 그대로).
  5. 결과 보기와 이력이 멤버가 있으면 `시작 · AI 에이전트 · Claude · 허용됨`(두 언어)을, 없으면 그 행을 그리지 않는다. 내보내기의 바이트는 그대로다.
  6. 나눈 내보내기 판단이 결과 보기의 단추와 같은 이유를 준다(고른 기록 없음, 기록 미완). 기록 하나를 주면 고른 기록과 상관없이 그 기록의 이유다.
  7. 핵심 gate PASS.

## AIC-A · 대화의 통로, 카드 모델, 새 파일의 제안 (G)

- **내용.** `hbs_agent`: `open_with_control`(둘째 서버, 표의 핸들 기준 쓰기와 회수 뒤 지우기, `ControlFailure`). `hbs_assist`: `peer`가 대화마다 `host::Channel`을 열고 지님, `operate`의 본문(카드, 번호, 턴 묶음, 한 번에 하나, `Check`·`card_available`·승인·`Perform`, 기다림 넷과 `card_resumes`, 설정 11, 늘 허용과 `revoke_allowed`, 턴 취소와 대화의 끝과 `OperateEvent::Ended`, 철회, `finish_operation`의 답, 카드 한도와 `dropped`), 새 파일의 제안(`propose_new_file`: 검토의 새 파일 행, 빈 기준과의 비교와 표시, 수락의 새 쓰기 알림, 거절). `hbs_view_review`: 새 파일 제안의 행(`새 파일 <경로>`와 제안한 카드)과 그 수락·거절. `NotInThisStage`를 지운다. 공개 필드와 갈래는 골격 그대로다(「앞 물결이 기대는 표면」).
- **범위(path).** `crates/hbs_agent/src/**`, `crates/hbs_agent/tests/**`, `crates/hbs_assist/src/**`, `crates/hbs_assist/tests/**`, `crates/hbs_view_review/src/**`, `crates/hbs_view_review/tests/**`, `docs/interfaces/hbs_agent.md`, `docs/interfaces/hbs_assist.md`, `docs/interfaces/hbs_view_review.md`, `docs/interfaces/hbs_control_mcp.md`(A가 쓴 자리의 「시험」과 상태 줄). `protected crates/hbs_assist/Cargo.toml`(시험의 dev 의존이 필요할 때만). `crate hbstudio`. `hbs_view_review.md`는 지금 BB-DOC가 고친다: A는 그 병합 뒤에 돈다.
- **수용 기준.**
  1. `open_with_control`이 재생 ACP 상대에게 보낸 `session/new`의 `mcpServers`가 지식 서버 다음에 `hbstudio-operate`, 그 실행 파일, `["--ticket", <표 경로>]`, 빈 `env`다(상대의 일지). 표 파일은 대화 폴더의 `control\ticket.json`이고 바이트가 준 것과 같다. 회수를 확인한 닫기 뒤 표가 없고, 회수하지 못하면 남는다.
  2. 실행 파일이 없거나 `.exe`가 아니면 `ControlFailure::Executable`이고 에이전트를 띄우지 않는다. 표를 쓰지 못하면 `ControlFailure::Ticket`이다.
  3. 모델 시험(통로는 시험이 맡은 파이프 손님): 앱 쪽 끝과 모델이 보는 손 기준(계약 59의 9절 표에서 "A"인 파일 모두. `busy`, `protocol-unsupported`, `hello-required` 포함)의 `p>` 줄을 주면 `! card` 줄의 상태·승인 차례와 `p<` 줄의 결과가 나온다. 조립 몫(`Check`의 가용성, `Perform`의 수행, 사람의 창의 답)은 시험이 `card_available`, `card_waits`, `card_resumes`, `finish_operation`으로 맡는다.
  4. 진행 중인 턴이 없을 때 `no_turn`, 앞 카드가 끝나지 않았을 때 `busy`, 턴 취소 뒤 `turn_cancelled`(가용성 확인 중, 허용 기다림, 기다림 넷의 카드와 그 턴의 다음 요청), 대화의 끝에 `conversation_closed`이고, 조립이 잡은 카드가 끝나면 `OperateEvent::Ended`가 나온다. 설정 11이 켜지면 승인을 받는 카드가 `Performing(WithoutApproval)`이고, 늘 허용은 그 동작만 그 대화에서만이며 `revoke_allowed` 뒤 다음 카드는 `AwaitingApproval`이다. 조회와 안전 쪽은 설정과 상관없이 `None`이다.
  5. 사람의 [거부]와 철회는 `Perform`을 내지 않는다(조립이 아무것도 하지 않음을 사건으로 본다). 수행 중이거나 기다리는 카드의 철회는 카드를 끝내지 않는다.
  6. 새 파일의 제안: `import-proposal.operate`의 차례에서 검토에 새 파일 행이 생기고 파일은 없다. 수락하면 새 쓰기 알림이 나오고, 그새 파일이 생겼으면 수락이 `파일이 이미 있음`으로 거부된다. 거절하면 아무것도 없다. 전원 넣는 줄이 든 제안은 표시되고 "모두 수락"에서 빠진다.
  7. 핵심 gate PASS. 두 크레이트에 `NotInThisStage`가 없다.

## AIC-P · 조립: 같은 길 (G)

- **내용.** `hbstudio`: `ConversationPlaces`에 조작 서버의 자리, 대화를 `open_with_control`로 엶(서버가 없으면 지식 서버만), `OperateEvent::Check`·`Perform`·`Ended`를 받아 동작 표 서른다섯을 사람의 명령과 같은 판단 함수와 같은 모델의 일로 함(「가용성 판단의 자리」의 나눔), 경로와 내용의 규칙(계약 59의 4.4절: 대화 폴더 뿌리의 최종 경로 견줌, 프로젝트 경로, 최근 폴더, 덮지 않는 내보내기, 가져오기의 제안과 수락 뒤의 새 쓰기), 결과의 사실(`hbs_wire::operate`의 짓기), 사람의 창(무장 대화상자, 벤치 실행 확인, 실행 전 확인, 새 프로젝트 마법사)과 `card_waits`·`card_resumes`, 조작의 시작에 `RunChoices::started_by = Some(Agent)`, 설정 11을 모델에 줌, 늘 허용의 거두기를 모델에 잇기. `hbs_view_run`: 실행 패널의 시작·정지 판단을 공개 함수로 나눔, 시작을 인자로 여는 표면. `hbs_view_bench`: 벤치 실행 확인 보기(`hbs_view_bench.md`의 「AI 조작: 벤치 실행 확인」). `hbs_view_dut`: 새 프로젝트 마법사를 1단계 칸 셋을 채워 여는 표면.
- **범위(path).** `crates/hbstudio/src/**`, `crates/hbstudio/tests/**`, `crates/hbs_view_run/src/**`, `crates/hbs_view_run/tests/**`, `crates/hbs_view_bench/src/**`, `crates/hbs_view_bench/tests/**`, `crates/hbs_view_dut/src/**`, `crates/hbs_view_dut/tests/**`, `docs/interfaces/hbstudio.md`, `docs/interfaces/hbs_view_run.md`, `docs/interfaces/hbs_view_bench.md`, `docs/interfaces/hbs_view_dut.md`, `docs/interfaces/hbs_control_mcp.md`(P가 쓴 자리의 「시험」과 상태 줄). `protected crates/hbstudio/Cargo.toml`(시험의 dev 의존이 필요할 때만).
- **수용 기준.** 창 없는 앱 시험. 에이전트는 재생 ACP 상대, 조작 서버는 시험이 띄우는 실제 `hbs_control_mcp.exe`, 엔진은 재생 상대다.
  1. ACC-7.9: `look.operate`, `unavailable.operate`의 차례: 조회의 사실이 화면의 스냅샷과 같고(`get_state`의 손 바이트), 쓸 수 없는 조작은 카드가 기다리지 않고 그 명령의 이유 그대로다(실행 패널의 `다른 실행이 진행 중임`).
  2. ACC-7.10: `allowed-simulation.operate`(사람의 [허용] 뒤 엔진이 받은 시작 줄이 `agent-start.transcript`의 줄과 같음), `refused.operate`(파일의 바이트가 그대로), `kind-allowed.operate`, `withdrawn.operate`, `channel-closed.operate`.
  3. ACC-7.11: `bench-arming.operate`: [허용] 뒤 무장 대화상자가 뜨고, 사람의 [무장] 전에는 엔진에 시작이 가지 않으며, 무장 뒤에 시작한다. 사람이 취소하면 `수행하지 못함(무장 확인 취소)`이고 시작이 가지 않는다. `bench-armed.operate`: 설정 11이 켜진 무장된 세션에서도 벤치 실행 확인이 뜨고 [시작] 전에는 시작이 가지 않으며, [취소]는 `수행하지 못함(벤치 실행 확인 취소)`다. 무장 대화상자, 벤치 실행 확인, 검토의 수락, 실행 전 확인의 답, 팩 설치와 허용, 허가, 무장 유지, 정지 유지, 기록 삭제, 수동 동사, 두 번째 정지에 닿는 조작이 서른다섯 가운데 없다(표를 훑는 시험).
  4. ACC-7.12: `without-approval.operate`: 설정 11이 켜지면 카드가 기다리지 않고 시작 줄의 `approval`이 `without_approval`이다. 수락한 전원 넣는 줄이 있으면 설정 11이 켜져도 실행 전 확인이 뜬다.
  5. ACC-7.13: `turn-cancel.operate`의 차례와, 사람이 같은 때 실행을 시작하면 허용된 조작이 실행 바로 전의 다시 묻기에서 `쓸 수 없음(다른 실행이 진행 중임)`이다. 벤치 실행 확인을 기다리는 동안 턴이 취소되면 그 창이 닫히고 시작이 가지 않는다.
  6. ACC-7.15: `unavailable.operate`의 대화 폴더 경로와 최근 폴더가 아닌 폴더의 거부, `import-proposal.operate`(파일을 쓰지 않음, 수락 전의 실행은 `프로젝트에 없는 파일`, 수락 뒤 새 파일), 프로젝트 밖의 프로젝트 경로(절대, `..`), 대화 폴더로 가는 연결점(시험이 scratch 폴더 안에 만든다), 이미 있는 내보내기 대상의 `대상이 이미 있음`.
  7. ACC-7.16: `new-project.operate`: 마법사가 1단계로 열리고 세 칸만 채워지며, 닫으면 `수행하지 못함(마법사를 닫음)`, 사람이 만들면 `수행함`과 `project`·`profile`. `bench_discover`가 찾은 수만 돌려준다.
  8. 「가용성 판단의 자리」에서 나눈 판단마다, 명령과 조작이 같은 상태에서 같은 이유를 준다(동작마다 한 사례). 바꿈과 조회 가운데 적어도 `open_folder`, `open_document`, `save_document`, `choose_dut`, `list_records`, `get_run`이 화면을 사람의 명령과 같게 바꾸거나 같은 사실을 준다.
  9. 핵심 gate PASS, 전체 gate PASS(`-StageEnd`는 주도 세션). 트리에 `NotInThisStage`가 없다.

## 별도 검토와 소유자 확인

- 별도 검토(ADR 0026): AIC-M(새 프로토콜과 파이프의 보안), AIC-R(기록과 제어 프로토콜), AIC-P(실행과 무장의 길, 벤치 실행 확인, 경로 규칙). 나머지는 단계 전체 검토가 본다.
- 소유자 확인 필요(owner-checks): 실제 Claude·Codex·Copilot으로 둘째 MCP 서버가 뜨는지, 도구 호출 전의 권한 요청과 그때 권한 카드와 조작 카드가 둘 다 뜨는지(판정 AIC-C의 요청 4), 취소, 긴 호출의 시간 한도, 에이전트가 ACP 권한 밖에 쓰지 않는지(계약 59의 12절). 카드, 늘 허용 목록, 벤치 실행 확인, 설정 11 항목의 모양(화면 확인표).
- 문서 꾸러미(설명서 `docs/manual/README.md`의 「AI 도우미」 장)는 P 뒤다.
