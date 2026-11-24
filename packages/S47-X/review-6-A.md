# S47-X 검토 (6단계, 렌즈 A AI 경계)
- reviewed_commit: 6d48d88de32ced0732d5c2db74c4c1759ead17cb | base: ed4d3360181a265e3e1293c4e2dab4e354cfe306 | verdict: 수정 필요

## 수행한 검증

- 읽은 글: `AGENTS.md`(worktree와 main이 같음), `brief.md`, `scope.txt`, `review-brief-6.md`, `plan-6.md`, `report-6.md`, `report.md`의 6단계 진행 행, 판정 64·74·82~85절, 설계 9장, 16장 6.1~6.3(UC-6.1~6.7), `requirements.md`의 AST-1~9와 ACC-6.x, `quality-rules.md` 2장의 에이전트 경로 행, `zed-reference.md` 4.2절, 계약 `hbs_knowledge_mcp.md`, `hbs_agent.md`, `hbs_assist.md`, `hbs_view_conversation.md`, `hbs_view_review.md`, `hbstudio.md`의 6단계 절, `hbs_runs.md`의 6단계 절, ACP 공개 명세의 tool-calls 쪽("Requesting Permission" 절).
- 읽은 코드(기준에서 보고 커밋까지의 차이, worktree는 읽기만 했다):
  - `hbs_knowledge_mcp` 전부(`main.rs`, `snapshot.rs`, `server.rs`, `calculate.rs`)와 시험 전부.
  - `hbs_wire/src/knowledge.rs`, `knowledge/mcp.rs`, `knowledge/project.rs`, `knowledge/static_input.rs`, `static_input/profile.rs`, `static_input/device.rs`의 앞부분.
  - `hbs_agent`: `lib.rs`, `launch_line.rs`, `workspace.rs`, `conversation.rs`, `filesystem.rs`, `filesystem/places.rs`, `filesystem/snapshot.rs`, `filesystem/windows.rs`의 시험과 `create_snapshot`, `acp/mod.rs`, `acp/events.rs`, `acp/policy.rs`, `acp/wire.rs`, `acp/display.rs`의 `ToolCall`, 시험(`acp/tests.rs`, `tests/copies.rs`, `tests/session/mod.rs`), 기준의 `legacy/crates/hbs_agent`에서 지운 시험 목록.
  - `hbs_assist`: `lib.rs`, `peer.rs`, `session.rs`, `display.rs`의 권한 표시, `bench_attachment.rs`, `hbs_files` 사용처.
  - `hbstudio`: `assembly_assist.rs`, `assembly_assist_review.rs`, `inputs.rs`, `assembly_quit.rs`·`assembly_window.rs`·`assembly_commands.rs`·`assembly_register.rs`의 차이, `tests/stage6/mod.rs`.
  - `hbs_view_conversation/src/lib.rs`의 띄우기 확인 그림, 두 뷰의 `Cargo.toml`.
  - `tools/policy/layers.json`의 차이와 `knowledge` 규칙, `hbs_files/src/lib.rs`의 뿌리 표면(새 `knowledge-files-digest` 목록과 하나씩 대조했다. 지금 표면에서 빠진 항목은 없다), `hbs_rpc/src/lib.rs`의 공개 표면, `hbs_rpc/src/process.rs`의 `.cmd`·`.bat`·`.exe` 검사, `hbs_testkit`의 peer 인수 기록.
  - 손 기준: `fixtures/s6/acp/*`, `fixtures/s6/knowledge/*`, `fixtures/s6/scenario/review.script`.
- cargo와 gate는 돌리지 않았다(검토 지시). 결함은 코드를 읽어 실패 방식을 따라간 것이다. 렌즈 A의 차이에서 private 값(실제 경로, 주소, 사용자 이름)은 찾지 못했다.

## 수용 기준 대조

| 기준·항목 | 근거 | 판단 |
|---|---|---|
| 지식 서버: 악수 전 거부 | `server.rs`의 `Phase`, `tools_require_initialization_...`의 첫 응답 -32010 | 있음 |
| 지식 서버: 스냅샷을 못 읽으면 악수에서 원인 | `malformed_snapshot_refuses_the_handshake_and_keeps_the_cause` | 있음 |
| 지식 서버: 쪽 조회, 64개, 같은 머리 | `Snapshot::page`, `a_page_cannot_drop_an_entry_...`, stdio 자식 시험 | 있음 |
| 지식 서버: 고정 스냅샷 | `main.rs`가 시작 때 한 번 읽음 | 코드는 있음. 시험이 그 성질을 보지 않음(F8) |
| 지식 서버: 실행 도구 거부, 도구는 셋뿐 | `mcp::tool_call`의 -32601, 도구 이름 목록 단언, 실제 stdio 자식 | 있음 |
| 지식 서버: 프로세스·네트워크·쓰기 없음 | 코드에 없음. `knowledge` API 규칙 | 코드는 있음. 규칙의 빈 곳(계약의 문제 1) |
| 지식 서버: `hbs_files`에서 `digest`만 | `calculate.rs`, `knowledge-files-digest` 목록이 지금 뿌리 표면을 다 덮음 | 있음 |
| ACC-6.2 스냅샷 | 구조상 자리가 없음(`Entry`, `StaticInput`, `deny_unknown_fields`), `only_public_role_facts_...`(정적 입력까지 인코딩) | 있음 |
| ACC-6.2 벤치 사본 | `BenchAttachment`, `explicit_bench_attachment_maps_only_...` | 있음 |
| ACC-6.2 DUT 프로필 사본 | `submit_chat`이 원문 전체를 사본으로 씀 | 없음(F3) |
| ACC-6.2 대화·로그 | 프롬프트는 사용자 글뿐, AI 크레이트와 조립에 디스크 기록 없음 | 있음 |
| ACC-6.3 ACP: `execute` 거부 | `policy::denial`, 감독한 대화록의 거절 응답 | 요청 안에 `kind`가 있을 때만(F1) |
| ACC-6.3 ACP: 클라이언트 능력 없음(`fs`, `terminal`) | `initialize_params`와 손 대화록의 같음 | 있음. 상대의 클라이언트 메서드 요청 거부는 시험 없음(F4) |
| ACC-6.3 앱: 수락 뒤 엔진 동작 0 | `a_scripted_copy_passes_review_...`의 station 세대 0, `runs.last` 없음, 실행 설정 확인 단계 | 있음 |
| ACC-6.3 계층 | `hbs_assist`·`hbs_agent`·`hbs_knowledge_mcp`의 의존 허용 목록 | 있음. 두 AI 뷰는 규칙 없음(계약의 문제 2) |
| 에이전트는 사본만, 원본은 사람이 수락한 편집으로만 | `Workspace` 쓰기 자리, 조립 시험의 원본 바이트 단언 | 있음 |
| 자리(Local AppData), 사본과 스냅샷 분리 | `conversation_places`, `SessionPlaces`, `OwnedSnapshot::create`의 신원 대조, 자리 시험 | 있음 |
| 정리, 교체된 디렉터리, 다른 세션 | `closing_one_session_keeps_another_...`(SessionPlaces), 행복 경로 정리 | 사본 디렉터리의 안전 성질에 시험 없음(F2). 남는 대화 폴더의 한계가 계약에 없음(F6) |
| 권한: 한 번 허용, 항상 허용 없음 | `Client::decide`, `Assist::observe_turn`, `only_the_current_turn_...` | 모델 몫은 있음. 백엔드 몫은 시험 없음(F4) |
| 권한: 취소 뒤 늦은 응답 | `events.rs`의 `cancelled` 갈래, `InactivePermission` | 시험 없음(F4) |
| 띄우기 확인: 확인의 재사용 불가 | `LaunchTicket`, `a_replaced_dismissed_or_consumed_launch_ticket_...` | 있음 |
| 띄우기 확인: 본 것과 실제로 띄운 것이 같음 | `Assist::accept_launch`가 본 `Line`을 돌려줌, `peer.rs`가 `Launch`로 옮김 | 옮기는 몫에 시험 없음(F7) |
| `.cmd`·`.bat`·PATH 탐색 없음 | `hbs_rpc::LaunchSpec`의 검사, 지식 실행 파일의 `.exe` 검사 | Codex CLI 경로는 검사 없음(F5) |

## 결함

F1 [주요] `crates/hbs_agent/src/acp/wire.rs`의 `permission`, `acp/policy.rs`의 `denial`, `crates/hbs_assist/src/session.rs`의 `observe_turn`. 설계 9장과 16장 6.2 "셸 실행 요청은 기본 거부이고 `execute`는 계속 거부한다", UC-6.7, 계약 42 "`execute`와 작업 디렉터리 바깥의 경로는 거부한다", ACC-6.3.
   실패 방식: ACP v1의 `session/request_permission`에서 `toolCall`은 `ToolCallUpdate`이고 `toolCallId`만 필수다. 명세의 예는 `"toolCall":{"toolCallId":"call_001"}`만 보내고, `kind`와 `locations`는 앞선 `session/update`의 `tool_call`에서 온다. 정책은 권한 요청 안의 `params.toolCall.kind`와 `locations`만 읽는다. 상대가 `{"sessionUpdate":"tool_call","toolCallId":"call_001","kind":"execute","locations":[{"path":"C:\\EXAMPLE\\outside.hbt"}]}`를 보낸 뒤 `{"toolCall":{"toolCallId":"call_001"},"options":[allow_once, reject_once]}`로 권한을 물으면, `denial`은 `None`이고 사건은 `AwaitingDecision`이다. `observe_turn`이 권한 카드를 만들고(제목 자리는 `toolCallId`), "한 번 허용"이 켜져 있어 Shift+Alt+A가 `selected allow_once`를 보낸다. 기대는 같은 도구 호출이 앞서 `execute`나 작업 디렉터리 밖 위치로 알려졌으면 요청에 그 필드가 없어도 거절 응답이 자동으로 나가는 것이다. 손 기준의 모든 권한 요청(`turn-v1.jsonl`, `supervised-turn.script`, `permission-model.json`, `no-reject-model.json`)이 `kind`를 요청 안에 싣기 때문에 지금 시험은 이 경우를 보지 않는다. 사람이 그 카드에서 허용하면 에이전트의 셸 실행이 열린다(대화에서 `hbs.exe`로 가는 길). 안전 쪽 무게는 주도 세션이 판정한다.

F2 [주요] `crates/hbs_agent/src/filesystem.rs`(`check_directory`, `open_entry`, `read_result`의 재분석 지점 거부, `owned_with_guard`의 표지 대조, `delete_contents`의 재분석 지점 갈래), `conversation.rs`의 `process_reaped`. AGENTS 12절 "시험은 동작이 깨지면 실패해야 한다", 계약 42 "프로세스 회수를 확인한 뒤에만 소유 표시한 편집 디렉터리와 생성한 스냅샷을 지운다", 렌즈 A의 "정리, 교체된 디렉터리".
   실패 방식: 계약 42 커밋(0005516e)이 옛 사본 코드를 그대로 옮기면서 그 코드를 보던 시험을 지웠다(`filesystem/attack_tests.rs`, `filesystem/tests.rs`, `filesystem/resync_tests.rs`, `resync_probe_tests.rs`, `tests/workspace_safety.rs`, `tests/workspace_contract.rs`, `tests/workspace_resync.rs`). 지금 `hbs_agent`의 시험은 13개이고 재분석 지점, 하드 링크, 복사한 표지를 만드는 시험이 없다. 다음 변이는 모든 시험을 지난다. (가) `check_directory`가 재분석 지점을 받아들임: 에이전트가 `edits`를 옮기고 같은 이름의 junction을 프로젝트 폴더로 만들면 `Workspace::cleanup`의 `delete_contents`가 경로로 `read_dir`해서 프로젝트 파일을 지운다(데이터 손실). (나) `read_result`가 링크를 받아들임: 에이전트가 `edits/example.hbt`를 바깥 파일을 가리키는 심볼릭 링크로 바꾸면 그 파일의 바이트가 제안으로 검토 패널에 나온다. (다) `owned_with_guard`가 표지 바이트를 대조하지 않음: 표지가 없거나 다른 곳에서 복사한 디렉터리도 `Workspace::cleanup`이 지운다(`closing_one_session_keeps_another_...`는 `SessionPlaces`만 보고 `Workspace::cleanup`을 부르지 않는다). (라) `process_reaped`가 늘 참: 에이전트가 살아 있는 동안 사본과 스냅샷을 지운다. 기대는 이 넷이 각각 시험을 실패시키는 것이다. `report-6.md`의 "사본과 ACP의 별도 크레이트 시험 58개는 통과했다"는 범위 안 어느 커밋의 트리에도 없다(커밋별 `hbs_agent` 시험 수 3, 3, 11, 13, 13).

F3 [주요] `crates/hbstudio/src/assembly_assist.rs`의 `submit_chat`(벤치가 아닌 첨부는 `base.text.clone()`), `Target::choice`의 `redacted`. 계약 42 "프로그램 파일·배선·신원·주소의 원본은 첨부하지 않는다", 렌즈 A의 ACC-6.2 "가린 표지(주소, 시리얼, 경로, 신원)가 스냅샷·대화·사본·로그 어디에도 없다".
   실패 방식: `[role.probe.target]`에 `address = "192.0.2.42"`, `serial = "EXAMPLE0001"`, `host = "example-host.invalid"`를 두고 `sim = "example-private.sim.toml"`, `[identify] check = [...]`, `[image] app = "../build/example/app.elf"`가 있는 DUT 프로필을 열어 붙이면, 사본 `edits/<이름>.dut.toml`에 이 바이트가 그대로 들어가 에이전트가 읽는다. 같은 표지를 `only_public_role_facts_leave_the_profile_...`는 스냅샷에서 비공개로 다루어 없음을 단언한다. 첨부 칩의 가림 표시(`redacted`)는 벤치 장비에만 켜지므로 화면도 DUT 프로필의 신원·경로·대상 설정이 그대로 간다는 것을 보이지 않는다. 기대는 사본에 그 표지가 없거나, 계약이 DUT 프로필 사본을 예외로 이름 붙이고 칩이 그 사실을 보이는 것이다(어느 쪽인지는 계약의 문제 3). DUT 프로필 첨부의 사본 바이트를 보는 시험은 없다.

F4 [주요] `crates/hbs_agent/src/acp/events.rs`(취소 뒤 권한, 턴 밖 권한, 지원하지 않는 상대 요청), `acp/wire.rs`의 `result`(인증 필요), `acp/mod.rs`의 `Client::decide`, `crates/hbs_assist/src/peer.rs`의 `failed`. `plan-6.md` 계약 42 행 "손 ACP 대화록에 인증, 한 차례 허용·거절, 실행 거부, 취소 응답·늦은 응답·EOF를 포함한다", UC-6.1 확인 방법 "인증 필요 … 창 없이 시험한다", 렌즈 A의 "취소 뒤 늦은 응답".
   실패 방식: 손 기준(`fixtures/s6/acp/*`, `scenario/review.script`)에 인증 필요(-32000), `session/cancel` 뒤에 도착한 권한, 턴이 끝난 뒤의 권한, 상대의 클라이언트 메서드 요청(예: `terminal/create`), 턴 중 EOF가 없다. 다음 변이는 모든 시험을 지난다. (가) `events.rs`의 `if cancelled` 갈래를 없앰: 취소 뒤 온 권한이 `AwaitingDecision`이 되고, 모델은 `Cancelling`이라 카드를 만들지 않아 상대가 답을 기다린다. (나) `wire::result`의 `authentication_required`가 늘 거짓: `peer.rs`가 "vendor CLI login required"를 내지 않고 일반 실패만 보인다. (다) `Client::decide`가 `AllowAlways`를 받아들임: 백엔드 몫의 "항상 허용 없음"이 사라지고 모델의 꺼 둠만 남는다. (라) `Method not found` 대신 성공으로 답함: 상대의 `terminal/create`가 거부되지 않는다. 기대는 계획이 말한 경우마다 그 동작을 단언하는 시험이 있는 것이다.

F5 [경미] `crates/hbs_agent/src/launch_line.rs`의 Codex 갈래, `crates/hbs_workspace/src/settings.rs`의 `path_use`. `quality-rules.md` 2장 설정 9 "파일 경로(네이티브 exe)", 설계 16장 6.2 "`.cmd`와 `.bat`는 실행하지 않는다".
   실패 방식: `codex_cli_path`가 있는 파일 `C:\EXAMPLE\codex.cmd`이면 Codex는 "쓸 수 없음"이 아니고, 실행 줄이 `CODEX_PATH=C:\EXAMPLE\codex.cmd`를 어댑터에 넘긴다(확인 창에는 격리 옵션 줄로 보인다). 그 CLI를 띄우는 것은 벤더 어댑터다. 기대는 직접 띄우는 실행 파일과 같이 `.exe`가 아닌 CLI 경로에서 Codex가 "쓸 수 없음(이유)"인 것이다.

F6 [경미] `docs/interfaces/hbs_agent.md` "수명과 보관". 판정 82절의 3 "대화 폴더를 언제 지우는지는 계약에 적는다(쓰지 않는 사본을 남기면 이름 붙인 한계로)".
   실패 방식: 앱이 비정상으로 끝나거나 회수가 확인되지 않으면(`ProcessNotReaped`) `Local AppData\hbstudio\conversations\session-*`에 붙인 사용자 파일의 사본과 스냅샷이 남는다. 다음 시작은 그 폴더를 지우지도 알리지도 않는다. 계약은 "삭제가 실패하면 … 표시한다"만 적고 이 남는 사본을 이름 붙은 한계로 적지 않는다. 기대는 계약에 그 한계가 있는 것이다.

F7 [경미] `crates/hbs_assist/src/peer.rs`의 `serve`(`Line`에서 `acp::Launch`로 옮김), `crates/hbstudio/tests/stage6/mod.rs`. 렌즈 A의 "띄우기 확인(본 프로그램·인수가 실제로 띄운 것과 같음)", `report-6.md`의 "확인 뒤 실행 줄을 다시 조립하는 변이를 잡는다".
   실패 방식: `serve`가 `args: vec![]`나 `environment: vec![]`로 `Launch`를 지어도(Copilot의 `--acp`, Codex의 `CODEX_HOME`·`CODEX_PATH`가 빠짐) `a_replaced_dismissed_or_consumed_launch_ticket_...`(모델 안의 `Arc::ptr_eq`)와 조립 시험이 지난다. 각본 상대는 받은 인수를 기록부에 적지만 조립 시험은 기록부에서 `session/prompt`, `selected`, `hbs_knowledge_mcp.exe`의 포함만 본다. 기대는 실제로 띄운 프로그램의 인수와 환경이 확인 창이 보인 줄과 다르면 시험이 실패하는 것이다.

F8 [경미] `crates/hbs_knowledge_mcp/tests/queries/stdio.rs`의 `child_serves_the_immutable_page_...`, `crates/hbs_agent/src/acp/tests.rs`의 `hand_turn_retains_speaker_content_and_rejects_execute_even_with_a_permission_card`. AGENTS 9절 "새 시험마다 그것이 잡을 변이 하나".
   실패 방식: 앞의 시험은 서버가 시작한 뒤 스냅샷 파일을 바꾸지 않으므로, 도구 호출마다 파일을 다시 읽는 변이를 잡지 못한다("immutable"은 단언되지 않는다). 뒤의 시험의 `body["outcome"]["optionId"] == "reject"`는 손 기준 여섯째 줄을 그대로 읽은 값이라 어떤 코드도 그 바이트를 만들지 않는다. 이름의 "권한 카드"도 시험에 나오지 않는다. 기대는 이름이 말한 동작을 시험이 단언하는 것이다.

## 계약의 문제

1. **`knowledge` API 규칙의 빈 곳(정책, 주도 세션 몫).** 규칙이 `hbs_rpc::LaunchSpec`, `run`, `connect`, `connect_device`만 막는다. 4단계(9670b527)가 더한 `hbs_rpc::connect_device_capturing_stderr`(프로세스를 띄운다)와 `hbs_rpc::end_recorded`(기록한 프로세스를 끝낸다)는 목록에 없다. 6단계가 `hbs_knowledge_mcp`를 작업공간에 돌려놓아 이 규칙이 처음으로 실제 크레이트에 걸린다. 지금 코드는 둘 다 쓰지 않는다.
2. **두 AI 뷰의 엔진 경로(정책).** `hbs_view_conversation`과 `hbs_view_review`의 허용 의존은 `@model`이고, 거기에 `hbs_runs`, `hbs_station`(둘 다 `hbs_engine_client`에 닿는다)이 들어 있다. ACC-6.3의 "계층 검사"는 `hbs_assist`·`hbs_agent`·지식 서버에는 서지만, 대화 뷰가 `hbs_runs`에 의존해 실행을 시작하는 변경은 gate를 지난다. 지금 두 뷰의 `Cargo.toml`은 `hbs_assist`와 `hbs_ui`만 쓴다.
3. **DUT 프로필 사본의 범위(F3).** 계약 42의 "신원·주소의 원본은 첨부하지 않는다"가 벤치 장비만 뜻하는지, DUT 프로필의 `[identify]`, `[image]`, `flash_regions`, `[role.*.target]`, `sim`까지 덮는지 계약이 말하지 않는다. 설계 9장은 DUT 프로필을 제안 대상으로 두고 바꿀 수 있는 키를 허용 목록으로 막지만, 에이전트가 읽는 범위는 정하지 않는다.
4. **스냅샷 파일의 공유 모드.** `OwnedSnapshot`은 스냅샷 파일을 `FILE_SHARE_READ | FILE_SHARE_WRITE`로 쥔다. 그래서 지식 서버가 읽기 전에 에이전트가 그 파일을 고쳐 쓸 수 있다. 영향은 에이전트 자신이 받는 지식에 그친다. 계약 41의 "고정"이 서버 수명 동안 바뀌지 않는다는 뜻뿐인지 적으면 좋다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 시험이 통과하는지, gate가 별칭 import를 실제로 거부하는지는 보고서의 말에 기댄다.
- F1의 근거는 ACP 공개 명세의 예와 필드 정의다. Claude·Codex·Copilot의 실제 어댑터가 권한 요청에 `kind`를 싣는지는 실제 에이전트가 있어야 알 수 있다(소유자 확인 필요).
- `filesystem/windows.rs`의 NT 호출(부모 핸들 기준 생성·열기·삭제)이 Windows에서 실제로 재분석 지점을 따르지 않는지는 실행해 보지 않았다. F2는 시험이 없다는 지적이다.
- 권한을 묻지 않고 스스로 실행하는 에이전트 모드(예: Codex workspace-write)는 설계대로 자동 시험 밖이다.
- 대화·검토 뷰의 글과 두 언어, render의 일, 가상화는 렌즈 D의 몫이라 보지 않았다. 검토 조각의 바이트와 계획 비교는 렌즈 C의 몫이다.

REVIEW S47-X 6d48d88de32ced0732d5c2db74c4c1759ead17cb verdict=수정 필요
