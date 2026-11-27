# AI 조작 통로 (계약 59)

AI 에이전트가 실행 중인 앱의 주요 동작을 시키는 길이다. 에이전트가 띄우는 stdio MCP 서버(`hbs_control_mcp.exe`)가 대화마다 앱이 여는 이름 있는 파이프로 앱에 닿고, 앱은 사람이 팔레트·단추·키로 하는 동작과 같은 길로 그 동작을 한다. 근거는 [ADR 0045](../adr/0045-ai-agent-operates-the-app.md)와 설계 [9장](../design/09-ai.md)이다.

- 크레이트: `hbs_control_mcp`(IO 계층, 라이브러리와 실행 파일 하나). 라이브러리에는 서버 몫(`serve`, 표 읽기)과 앱 쪽 끝(`host`, 파이프를 만들고 받는다)이 있다. 앱 쪽 끝을 쓰는 것은 `hbs_assist`뿐이다.
- 메시지의 꼴과 전송 필드 이름은 `hbs_wire::operate`에만 있다(설계 11장 규칙 5).
- 하지 않는 일: 프로세스를 띄우지 않는다. 네트워크를 쓰지 않는다. 엔진, 장비, 모델, UI 크레이트에 닿지 않는다(설계 11장 규칙 8, gate의 `reach`와 `api` 규칙). 승인, 가용성, 가드를 판단하지 않는다: 판단은 모두 앱이 한다. 서버는 MCP와 통로 사이를 옮길 뿐이다.
- 상태: 골격 병합 대상(꾸러미 AIC-C). 표면과 상수는 진짜이고, 본문이 필요한 자리는 `NotInThisStage`다. 구현은 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 꾸러미가 한다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 같은 길, 동작의 등급, 승인과 설정 11, 보이기와 기록, 통로, 차례와 취소, 돌려주는 사실, 그대로인 것, 화면 언어 | ADR 0045의 A(판단 1~9) |
| 모양 설정만 바꿈으로 읽음, 실행 전 확인은 사람만, 무장의 횟수 | ADR 0045의 B(10~12) |
| 서버, 파이프, 표, 턴에 묶임, 승인의 단위, 설정 키, 기록 멤버, 언어, 미검증 | ADR 0045의 C(13~20). 이 꾸러미가 정했다 |
| 에이전트가 MCP 서버를 받는 자리(`session/new`의 `mcpServers`) | 계약 42(`hbs_agent.md`), ADR 0022의 3 |
| 실제 에이전트는 알리고 확인한 뒤에만 띄운다. 격리는 미검증 | ADR 0022의 5 |
| MCP 악수, 프레임 한도, 오류 코드의 꼴 | 계약 41(`hbs_knowledge_mcp.md`)과 같게 했다 |
| 무장은 사람의 동작이고 벤치 세션에 한 번 | 설계 7장, O2, HB-14 |

## 2. 모양

```
에이전트 프로세스 (Claude / Codex / Copilot, ACP)
  └─ hbs_control_mcp.exe --ticket <대화 폴더>\control\ticket.json      stdio MCP (에이전트가 띄운다)
        │  이름 있는 파이프 \\.\pipe\hbstudio-operate-<32 hex>            줄 단위 JSON-RPC 2.0
        ▼
hbstudio.exe: hbs_assist(통로, 조작 카드, 승인) → hbstudio(조립: 같은 명령과 가용성 검사) → 모델(Workspace, Station, Runs) → hbs.exe
```

- 통로는 대화 하나에 하나다. 대화가 열릴 때 앱이 파이프와 표를 만들고, 대화가 끝날 때 닫고 지운다.
- 에이전트는 표 파일을 읽을 수 있으므로 파이프에 직접 붙을 수도 있다. 그래도 같은 승인, 같은 가용성 검사, 같은 가드를 지나므로 더 얻는 것이 없다. 경계는 서버가 아니라 앱이다.
- 앱의 모델 계층(`hbs_assist`)은 엔진에 닿지 않는다(계약 42 그대로). 동작을 하는 것은 조립(`hbstudio`)이고, 조립은 사람의 명령이 부르는 것과 같은 모델 메서드를 부른다.

## 3. 동작 표

같은 길: 표의 "같은 길" 칸은 사람이 그 동작을 하는 명령(팔레트의 id)과 그것이 부르는 모델의 일이다. 조작은 그 명령의 가용성 검사와 **같은 함수**를 지나고, 쓸 수 없으면 그 검사가 사람에게 보이는 이유(`OneLine`의 두 언어)를 그대로 돌려준다. 명령이 활성 탭이나 대화 상자에서 고르는 것(파일, 테스트, 경로)은 조작의 인자가 대신한다. 그래서 가용성 함수 하나가 두 호출자(명령, 조작)를 갖도록 조립이 나눈다. 인자 자체의 문제(프로젝트에 없는 파일, 고를 수 없는 이름)는 같은 꼴의 이유로 돌려준다.

경로: `path`, `file`, `source`, `target`은 열린 프로젝트의 뿌리에서 쓴 경로(`/`로 이은 보통 이름)다. 절대 경로를 받는 칸은 표가 그렇게 적는다(폴더 열기, 예제 열기, 프로젝트 밖의 가져오기·내보내기). 사실(결과)에는 프로젝트 밖의 절대 경로를 싣지 않는다. 에이전트가 준 경로는 받은 글 그대로 되돌린다.

### 3.1 조회 (승인 없음)

| 동작 | 같은 길 | 인자 | 결과(`facts`) | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `get_state` | 상태 표시줄, 문서 탭, 벤치 패널, 실행 패널이 읽는 스냅샷(Workspace, Station, Runs) | 없음 | `project`(`{"name"}` 또는 `null`), `documents`(열린 문서 탭의 차례로 `{"path", "unsaved", "saving", "active"}`), `choices`(`dut`, `bench`, `target`: 고른 이름 `{"name"}`, `{"unavailable": 글}`, 또는 고르지 않음 `null`), `bench`(`{"state": 글, "connected"}`: 벤치 축 낱말), `run`(`{"state": 글}`: 실행 상태 낱말), `approval`(`{"without_approval"}`: 설정 11의 지금 값), `turn`(이 대화의 턴 번호) | 없음 |
| `list_tests` | 탐색의 테스트 행(저장된 바이트 또는 열린 문서) | `file`?(없으면 프로젝트의 테스트 파일 모두) | `files`: `{"path", "basis": "document" \| "saved", "tests": [{"id" \| null, "title", "tags", "line"}], "unreadable"?: 글}`, `truncated` | `열린 폴더 없음`, `프로젝트에 없는 파일 {path}` |
| `get_diagnostics` | 문제 패널(열린 문서 범위와 프로젝트 범위, ADR 0042). `file`이 없으면 프로젝트 검사(`hbstudio.problems.check_project`)를 돌린다 | `file`? | `scope`(`document` \| `project`), `freshness`(`current` \| `stale`), `diagnostics`: `{"path", "line", "column", "severity": "error" \| "warning" \| "hint" \| "unresolved", "kind", "excerpt"}`, `not_run`: 돌지 않은 층의 글, `truncated` | 그 명령의 이유(`열린 폴더 없음`), `문서가 열려 있지 않음` |
| `get_plan` | 단계 보기와 다이어그램의 파생 계획(고른 DUT 프로필) | `file`, `profile`? | `path`, `profile`, `freshness`, `basis`, `plan`(표준 계획 글, 계약 41의 `plan`과 같은 글), `diagnostics` | `DUT 프로필을 고르지 않음`, `문서가 열려 있지 않음` |
| `get_run` | 실행 패널(`RunsSnapshot`) | 없음 | `run`: `null`(실행이 한 번도 없음) 또는 `{"state": 글, "stage": 글, "file", "selection": {"tests", "tags"}, "profile", "engine_run" \| null, "record" \| null, "position" \| null, "person" \| null, "halt" \| null, "verdicts" \| null, "started_by"}`. `position`은 실행 중 위치의 틀(`{"kind", "title", "line"}`, 바깥부터), `person`은 사람의 물음(`{"line": "ask" \| "operator", "text", "left": {"seconds", "clock": "engine"} \| {"unavailable": 글}}`), `halt`는 디버그 멈춤(`{"state": 글, "line"}`), `verdicts`는 접은 기록의 판정별 수(기록이 없으면 `null`) | 없음 |
| `list_records` | 결과 패널의 이력(`Runs::read_history`) | `offset`? | `total`, `offset`, `next_offset` \| `null`, `records`(64개까지): `{"id"(실행 폴더 이름), "started_utc", "target", "exit_code" \| null, "complete" \| null, "started_by", "unreadable"?: 글}` | `열린 폴더 없음` |
| `get_record` | 결과 보기(`open_record`와 접기) | `id`, `offset`? | `id`, `target`, `dut`, `started_utc`, `started_by`, `complete`, `exit_code` \| `null`, `flags`, `tests`(32개까지, `{"title", "id" \| null, "verdict": 낱말, "evidence": [{"line", "value" \| null, "unit" \| null, "origin": 낱말, "interval_ns": [a \| null, b], "clock"}]}`), `end_states`(`{"role", "channel", "state": 낱말}`), `total_tests`, `next_offset` \| `null` | `기록 없음 {id}`, 읽기 오류의 글 |
| `list_packs` | 팩 관리자(레지스트리와 신뢰 기록의 읽기) | 없음 | `packs`: `{"id", "version", "place": "product" \| "user" \| "project", "state": 낱말, "levels": [{"capability", "level": 낱말}]}`, `problems`: 글 | 레지스트리를 읽지 못한 이유 |
| `list_profiles` | 상태 표시줄의 DUT 고르기 목록 | 없음 | `profiles`: `{"name", "path", "extends": [이름]}`, `unreadable`: `{"path", "reason": 글}` | `열린 폴더 없음` |
| `list_benches` | 상태 표시줄의 벤치 고르기 목록 | 없음 | `benches`: `{"name", "path", "devices": [{"name", "type", "driver"}]}`, `unreadable`. 주소, 시리얼, 신원, 배선 표는 싣지 않는다(설계 9장의 가림) | `열린 폴더 없음` |

### 3.2 바꿈 (카드)

| 동작 | 같은 길 | 인자 | 결과 | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `open_folder` | `hbstudio.project.open_folder`(경로 창 대신 인자) | `path`(절대 폴더 경로) | `project`: `{"name"}` | 그 명령의 이유, `폴더 없음 {path}` |
| `open_document` | 탐색의 열기(탭 열기, `Documents::open`) | `path` | `path`, `already_open` | `열린 폴더 없음`, 여는 한도의 거부(`OpenError`의 글: 크기, 줄 길이, UTF-8) |
| `new_test` | `hbstudio.file.new_test`(경로 창 대신 인자) | `path` | `path` | 그 명령의 이유, `파일이 이미 있음 {path}` |
| `save_document` | `shell.tab.save`(그 탭의 `SaveRequested`) | `path` | `path` | `문서가 열려 있지 않음`, `저장 중`(그 쓰기가 끝나지 않음) |
| `import_test` | `hbstudio.test.import`(옛 CSV를 `.hbt`로, ADR 0038) | `source`(CSV, 절대 또는 프로젝트 경로), `target` | `target` | 그 명령의 이유, 변환의 거부 글(`변환할 수 없음`과 그 이유) |
| `export_test` | `hbstudio.test.export` | `source`, `target`(절대 또는 프로젝트 경로) | `target` | 그 명령의 이유 |
| `export_record` | `hbstudio.results.export_junit`, `export_csv`, `export_lines`(경로 창 대신 인자) | `id`, `format`(`junit` \| `csv` \| `lines`), `path` | `path` | 결과 보기의 `action_reason`(`고른 기록 없음`, `기록 미완`), `기록 없음 {id}` |
| `install_pack` | 팩 관리자의 폴더에서 설치(ADR 0039) | `folder`(절대 경로), `place`(`project` \| `user`) | `pack`: `{"id", "version", "state": 낱말}`. 설치한 팩은 `허용 안 됨`이다: 허용은 사람만 한다 | 설치의 거부 글 |
| `set_setting` | 설정 창의 그 항목(즉시 쓰기, `hbs_workspace` 27.7) | `key`(`theme_mode` \| `ui_font_size` \| `content_font_size` \| `language`), `value`(글 또는 정수) | `key`, `value` | 받지 않는 값의 글(`받지 않는 값: {이유}`), `설정 파일 오류` |
| `choose_dut` | `hbstudio.workspace.pick_dut` | `profile`(이름) | `dut`: `{"name"}` | `실행 중`, `프로젝트에 없는 DUT 프로필 {profile}` |
| `choose_bench` | `hbstudio.workspace.pick_bench` | `bench`(이름) | `bench`: `{"name"}` | `실행 중`, 그 명령의 이유 |
| `choose_target` | `hbstudio.workspace.pick_target` | `target`(`simulated` \| `bench`) | `target` | `실행 중`, 그 명령의 이유 |
| `open_example` | 환영 쪽의 "시뮬레이션 벤치에서 예제 열기" | `folder`(절대 경로) | `project`: `{"name"}` | 예제 만들기의 거부 글 |

파일의 내용을 바꾸는 조작은 없다. 내용은 지금처럼 사본의 제안과 변경 검토로 간다(설계 9장). `save_document`는 문서의 지금 바이트(사람의 편집과 수락한 제안)를 쓸 뿐이다.

### 3.3 실행 (카드)

| 동작 | 같은 길 | 인자 | 결과 | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `start_simulation` | `shell.run.start`의 실행 설정 화면이 시작하는 길(`Runs::start_with`, 대상 시뮬레이션). 수락한 검토 줄의 실행 전 확인(AST-9)은 같은 길에 그대로 있고 사람이 답한다 | `file`, `test`?(id 또는 제목), `tag`?, `profile`?(없으면 고른 DUT 프로필), `debug`?(기본 `false`, `true`면 그 문서의 중단점으로 디버그 시작) | `engine_run`, `record`(실행 폴더 이름) \| `null`, `target`(`simulated`), `debug` | 그 명령의 이유(`실행 중`, `열린 폴더 없음`), `저장 안 된 편집 {file}`(AI는 저장된 파일로만 시작한다. `save_document`가 먼저다), `DUT 프로필을 고르지 않음`. 엔진의 시작 거부는 `could_not_perform`(`RunOutcome::message_in`의 글) |
| `debug_control` | 실행·디버그 패널의 F5, F10, F11, Shift-F11(진행 중인 실행의 멈춤, 없으면 패널이 지닌 계획 재생) | `action`(`continue` \| `step_over` \| `step_in` \| `step_out`) | `status`(`requested`) | 계약 54의 조작 표의 이유(`진행 중인 실행 없음`, 멈추지 않음) |
| `set_breakpoint` | F9와 중단점 목록 | `file`, `line`, `on` | `path`, `line`, `state`(중단점 축 낱말, 걸지 못하면 그 이유) | `문서가 열려 있지 않음` |
| `replay_plan` | 테스트 파일의 디버그 키가 여는 계획 재생(설계 8장) | `file`, `profile`? | `path`, `freshness` | `저장 안 된 편집 {file}`, `DUT 프로필을 고르지 않음` |

### 3.4 벤치 (카드)

| 동작 | 같은 길 | 인자 | 결과 | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `bench_connect` | `hbstudio.bench.connect`(고른 벤치 파일) | 없음 | `bench`: `{"name"}`, `state`(벤치 축 낱말) | 그 명령의 이유(`벤치 파일을 고르지 않음`, 신원·팩 허용의 거부) |
| `bench_preflight` | `hbstudio.bench.preflight` | 없음 | `problems`: `{"kind", "subject", "text": 글}`(빈 목록은 문제 없음) | 그 명령의 이유 |
| `start_bench_run` | `start_simulation`과 같은 길, 대상 벤치. 벤치가 무장되지 않았으면 같은 길의 무장 대화상자가 사람에게 뜨고 사람이 답한다(4.3절) | `file`, `test`?, `tag`?, `debug`? | `engine_run`, `record` \| `null`, `target`(`bench`), `debug`, `arming`(`already_armed` \| `armed_by_person`) | 그 명령의 이유(`연결 안 됨`), `저장 안 된 편집 {file}`. 사람이 무장을 취소하면 `could_not_perform`(`무장 확인 취소`) |

### 3.5 안전 쪽 (승인 없음)

| 동작 | 같은 길 | 인자 | 결과 | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `stop_run` | `shell.run.stop`의 첫 정지(정리를 거친다) | 없음 | `status`(`requested`) | `진행 중인 실행 없음`, `정지 요청됨`(첫 정지가 이미 받아들여졌다. 두 번째 정지는 사람만이다) |
| `pause_run` | F6 일시 정지 | 없음 | `status`(`requested`) | 계약 54의 조작 표의 이유 |
| `make_safe` | "안전 상태로"(Ctrl+Shift+F12의 길: 연결의 `bench.safe`, 연결이 없으면 통전 기록부의 복구) | 없음 | `status`(`requested`), `via`(`connection` \| `ledger`) | `safety_request_unavailable_in`의 이유 |

### 3.6 사람만 (도구 없음)

AI 도구가 없다. 표 밖의 이름은 서버가 `unknown_tool`로 거부한다(6.5절).

| 동작 | 근거 |
|---|---|
| 무장 확인의 응답(무장 대화상자의 [무장], 장비별 승인 `hbstudio.bench.approval`) | ADR 0045 판단 2, 설계 7장, HB-14 |
| 변경 검토의 수락(조각, 모두 수락), 수락한 줄의 실행 전 확인 | 판단 2, ADR 0045 B의 11, AST-9 |
| 팩 허용(신뢰), 허가 발급(`hbstudio.bench.permit`) | 판단 2 |
| 모니터의 수동 동사 | 판단 2 |
| 두 번째 정지(정리를 건너뜀) | 판단 2 |
| DUT 프로필의 허용 목록 밖 키, 벤치 배선 표(벤치 설정 마법사 `hbstudio.bench.setup`가 쓰는 것) | 판단 2, 설계 9장 |
| 사람의 줄(`ask`, `operator`)의 답 | 설계 7장("AI 대화나 자동화는 답하지 않는다"), ADR 0043 |
| 에이전트 띄우기의 확인 | ADR 0022의 5 |

### 3.7 주도 세션 판단 필요 (도구 없음, 판단이 날 때까지)

판단이 배정하지 않은 동작이다. 판단이 날 때까지 도구를 두지 않는다. 권장은 「리드에게 남긴 물음」(13절)이다.

| 동작 | 같은 길 | 걸리는 것 |
|---|---|---|
| 에이전트 경로(설정 2~5, 9)와 설정 11의 바꿈 | 설정 창 | 다음에 띄울 에이전트 프로그램, 승인 자체 |
| 무장 유지(`hbstudio.bench.keep`), 정지 유지 | 벤치 패널, 디버그 띠 | 전원이 든 벤치가 기다리는 시간을 늘린다. 설계 8장은 "사람이 정지 유지를 누르면"이라고 적는다 |
| 벤치 탐색(`hbstudio.bench.discover`) | 벤치 패널 | 엔진을 거쳐 통신을 연다. 판단의 등급 목록에 없다 |
| 연결 닫기(`hbstudio.bench.close`) | 벤치 패널 | 사람의 벤치 세션을 끝낸다 |
| 새 프로젝트(`hbstudio.project.new_project`) | 새 프로젝트 마법사 | 마법사가 DUT 프로필의 역할, 안전 위치, 한계를 쓴다(허용 목록 밖 키) |
| 기록 삭제(`hbstudio.results.remove`) | 결과 패널 | 설계 7장: "기록 정리가 크기를 보이고 사람이 고른다" |

그 밖에 이 첫 걸음에 두지 않는 것: 화면만 바꾸는 명령(패널 보기, 하위 보기, 찾기, 기록 걷기의 커서, 탭 옮기기. 같은 사실을 조회가 준다), 문서 정리(`hbstudio.editor.format_document`: 내용을 바꾸므로 제안으로 간다), 대화 자신의 명령(첨부 고르기, 세션 닫기).

## 4. 승인과 설정 11

### 4.1 카드

- 앱은 받은 조작마다 대화에 **조작 카드** 하나를 둔다. 카드에는 번호(대화 안에서 1부터), 동작(두 언어의 제목), 등급, 인자(두 언어의 줄), 상태, 결과가 있다. 조회와 안전 쪽, 쓸 수 없는 조작도 카드로 남는다.
- 카드의 상태는 `ux.md` 3절 「AI 조작의 낱말」의 "AI 조작" 축 낱말이다: `허용 기다림`, `허용됨`, `늘 허용(이 대화)`, `승인 없이 진행`, `거부됨(이유)`, `철회됨`, `무장 확인 기다림`, `실행 전 확인 기다림`, `수행 중`, `수행함`, `수행하지 못함(이유)`, 그리고 가용성 축의 `쓸 수 없음(이유)`.
- 앱은 받은 조작의 가용성을 먼저 본다. 쓸 수 없으면 승인을 묻지 않고 카드를 `쓸 수 없음(이유)`로 끝내고 답한다(`unavailable.operate`).
- 바꿈·실행·벤치 조작은 설정 11이 꺼졌고 그 대화에서 그 동작을 늘 허용하지 않았으면 `허용 기다림`이다. 카드의 답은 셋이다: [허용](`허용됨`), [이 대화에서 늘 허용](`늘 허용(이 대화)`: 그 동작 하나, 그 대화 동안), [거부](`거부됨(사람)`). 사람만 누른다. 키는 `ux.md` 8.1절이다.
- 허용 뒤 수행하기 바로 전에 앱은 가용성을 다시 본다(팔레트가 실행 바로 전에 다시 묻는 것과 같다, `hbs_shell.md` 46.8). 그새 쓸 수 없게 되었으면 `쓸 수 없음(이유)`이다.

### 4.2 설정 11

- `quality-rules.md` 2장의 11 "AI 조작을 승인 없이 진행", `settings.toml`의 뿌리 키 `agent_operations_without_approval`, 값 `true`/`false`, 비었을 때 꺼짐, 즉시 적용(다음에 받는 조작부터).
- 켜지면 바꿈·실행·벤치 조작은 카드를 기다리지 않고 `승인 없이 진행`으로 수행한다. 카드는 기록으로 대화에 남는다.
- 잘못된 값과 읽지 못한 설정 파일은 꺼짐으로 친다. 그 원문과 이유는 설정 창과 상태 표시줄이 보인다(ST-6의 모양 설정과 같은 보이기). 켜짐으로 짐작하지 않는다.
- 설정 11이 바꾸지 않는 것: 무장 확인, 변경 검토의 수락과 실행 전 확인, 3.6절의 "사람만" 동작.

### 4.3 수행 중에 사람이 답하는 창

- **무장.** `start_bench_run`이 받아들여졌는데 벤치가 무장되지 않았으면, 조립은 사람의 [무장]과 같은 길로 무장 대화상자를 띄우고 카드는 `무장 확인 기다림`이다. 사람이 무장하면 실행을 시작한다(결과의 `arming`이 `armed_by_person`). 사람이 취소하면 `수행하지 못함(무장 확인 취소)`이다. 이미 무장된 세션이면 대화상자는 뜨지 않는다(`already_armed`, O2). AI 도구는 무장 대화상자에 답하지 못한다.
- **실행 전 확인.** 수락한 검토의 전원 넣는 줄이나 오른 설정값이 있으면(AST-9) 같은 확인 창이 사람에게 뜨고 카드는 `실행 전 확인 기다림`이다. 취소하면 `수행하지 못함(실행 전 확인 취소)`이다.
- 이 창들은 사람의 창이다. 기다리는 동안 턴이 취소되면 조작은 거부되지만 창은 남는다: 사람이 무장하면 벤치는 무장되고, 실행은 시작하지 않는다. 에이전트의 철회(5절)는 이 기다림을 끝내지 않는다: 수행을 시작한 조작이다.

## 5. 차례, 턴, 취소, 끝

- **한 번에 하나.** 한 대화의 조작은 한 번에 하나다. 앞 조작이 끝나기 전에 온 조작은 `거부됨(앞 조작이 끝나지 않음)`(`busy`)이다. 서버는 MCP의 요청을 하나씩 옮기므로 보통 닿지 않는다.
- **턴에 묶임.** 앱은 진행 중인 턴(보낸 요청에 에이전트의 답이 오기 전)의 조작만 받는다. 턴 밖의 조작은 `거부됨(진행 중인 턴 없음)`(`no_turn`)이다.
- **턴 취소.** 사람이 턴을 취소하면(대화의 정지, 계약 42) 그 턴에서 아직 수행하지 않은 조작(`허용 기다림`, `무장 확인 기다림`, `실행 전 확인 기다림`)은 `거부됨(턴 취소)`(`turn_cancelled`)이고, 그 턴에 뒤이어 온 조작도 같다. 이미 시작한 실행은 그대로 돈다. 사람은 실행 패널에서 정지할 수 있고, AI도 다음 턴에 `stop_run`을 시킬 수 있다.
- **철회.** 에이전트가 MCP로 도구 호출을 취소하면 서버가 `operate.withdraw`를 보낸다. `허용 기다림`인 카드는 `철회됨`이다. 수행을 시작한 조작은 철회되지 않고 끝까지 간다(그 결과는 카드에 남는다).
- **사람과 같은 때.** 사람이 같은 때 조작해도 둘 다 같은 길과 같은 가용성 검사를 지난다. 먼저 수행한 쪽이 상태를 바꾸면 다른 쪽은 그 상태의 이유(`실행 중` 같은 것)를 받는다.
- **대화의 끝.** 대화가 닫히면 앱은 기다리던 조작을 `거부됨(대화 닫힘)`(`conversation_closed`)으로 답하고, 파이프를 닫고, 표를 지운다.

## 6. 통로

### 6.1 띄우기

- 앱(`hbs_assist`, `hbs_agent`)은 대화를 열 때 파이프를 만들고 표를 대화 폴더에 쓴 뒤, ACP `session/new`의 `mcpServers`에 지식 서버(`hbstudio-knowledge`) 다음으로 둘째 서버를 준다: `{"name":"hbstudio-operate","command":"<제품 폴더>\\hbs_control_mcp.exe","args":["--ticket","<표의 절대 경로>"],"env":[]}`.
- 실행 파일의 자리는 지식 서버와 같다: 설치된 엔진(`hbs.exe`) 곁의 `hbs_control_mcp.exe`(`hbstudio.md`의 `ConversationPlaces`). 파일이 없으면 그 대화의 조작은 `쓸 수 없음(조작 서버 없음 {경로})`이고, 대화는 지식 서버만으로 연다. 다른 실행 파일로 대신하지 않는다.
- 서버의 인자는 `--ticket <절대 경로>` 한 쌍뿐이다(`hbs_wire::operate::TICKET_ARG`). 서버는 환경 변수를 읽지 않는다.

### 6.2 표

대화 폴더의 `control\ticket.json`(지식 디렉터리와 편집 사본과 따로, 계약 42의 대화 폴더 아래). 앱이 쓰고 대화가 끝날 때 지운다. UTF-8 JSON 객체 하나, 멤버 차례대로:

| 멤버 | 꼴 | 뜻 |
|---|---|---|
| `ticket_version` | 정수 `1` | 이 판 |
| `pipe` | 글 `\\.\pipe\hbstudio-operate-<소문자 hex 32자>` | 그 대화의 파이프 이름 |
| `secret` | 소문자 hex 64자 | 256비트 임의 값. 대화마다 새로 만든다 |

모르는 판, 모르는 멤버, 겹친 키, 꼴이 틀린 값은 거부한다. 손 기준은 [`fixtures/s10/control/ticket.json`](../../fixtures/s10/control/ticket.json)이다.

### 6.3 파이프

- 앱이 만든다(Win32 `CreateNamedPipeW`): 양방향, 바이트 모드, `FILE_FLAG_FIRST_PIPE_INSTANCE`, `PIPE_REJECT_REMOTE_CLIENTS`, 인스턴스 하나, 이 사용자의 SID만 허용하는 보안 서술자. 이름의 32 hex는 대화마다 새 임의 값이다.
- 서버는 시작하자마자 표를 읽고 파이프에 붙고(읽기·쓰기, 만들지 않음) 인사를 보낸다. 표를 읽지 못하거나 붙지 못하거나 인사가 거부되면 MCP 악수가 그 원인으로 실패한다(6.5절).
- 첫 클라이언트의 인사가 거부되면 앱은 그 파이프를 닫는다. 인스턴스가 하나라서 그 대화의 통로는 거기서 끝난다: 대화에 `AI 조작 · 쓸 수 없음(통로 인증 실패)`가 보인다. 다시 열지 않는다.
- 줄은 UTF-8 JSON-RPC 2.0 메시지 하나이고 LF로 끝난다. 한 줄은 LF를 빼고 262,144바이트까지다(`hbs_wire::operate::CHANNEL_LINE_BYTES`, `hbs_rpc::MAX_LINE_BYTES`와 같은 수). 겹친 키는 형식 오류다.
- 요청 id는 서버가 `"op:1"`부터 하나씩 올려 붙인다. 인사가 `"op:1"`이다.

### 6.4 메시지 (서버 ↔ 앱)

| 메서드 | 방향 | params | 답 |
|---|---|---|---|
| `operate.hello` | 서버 → 앱 요청 | `protocol`(`1`), `secret`, `server`(`{"name", "version"}`) | `{"protocol":1}`. 거부는 오류 답(6.6절) |
| `operate.request` | 서버 → 앱 요청 | `operation`(3절의 동작 이름), `arguments`(객체) | 결과 객체(아래) |
| `operate.withdraw` | 서버 → 앱 알림 | `request`(철회하는 `operate.request`의 id) | 없음 |

결과 객체는 `outcome`으로 갈린다. 멤버 차례는 적힌 대로다.

| `outcome` | 멤버 | 뜻 |
|---|---|---|
| `performed` | `card`, `approval`, `facts` | 수행했다. `facts`는 3절의 결과 |
| `unavailable` | `card`, `reason` | 쓸 수 없다. `reason`은 사람에게 보이는 「쓸 수 없음(이유)」의 이유 짝 |
| `refused` | `card`, `by` | 거부됐다. `by`: `person`, `turn_cancelled`, `no_turn`, `busy`, `conversation_closed` |
| `could_not_perform` | `card`, `approval`, `reason` | 받아들여 수행하려 했으나 이루지 못했다(엔진의 시작 거부, 결과 불명, 무장 확인 취소, 실행 전 확인 취소, 쓰기 실패) |
| `withdrawn` | `card` | 에이전트가 철회했다 |

- `approval`: `none`(조회와 안전 쪽), `asked`(사람이 이 카드에서 [허용]), `kind_allowed`(이 대화에서 그 동작을 늘 허용), `without_approval`(설정 11).
- `reason`은 두 언어의 짝 `{"en": …, "ko": …}`이다(7절).
- 수행의 결과는 그 동작이 화면에서 이룬 첫 사실까지다: 실행의 시작은 엔진이 시작을 받아들였을 때(`started`)이고, 실행이 끝나기를 기다리지 않는다. 그 뒤의 일은 `get_run`이 말한다.

### 6.5 MCP (에이전트 ↔ 서버)

- 악수는 `initialize`, `notifications/initialized` 차례다. 판 협상, 서버 정보, 프레임 한도, 겹친 키, `ping`은 계약 41과 같다. `serverInfo`는 `{"name":"hbs_control_mcp","version":<판>}`, `instructions`는 기준 대화록의 영어 글이다.
- `tools/list`는 3절의 표 차례로 도구를 준다: `name`, `description`(영어 한 문장, 등급과 승인을 말한다), `inputSchema`(JSON Schema 객체, `additionalProperties: false`). 손 기준은 [`fixtures/s10/control/look.operate`](../../fixtures/s10/control/look.operate)의 `tools/list` 답이다. 목록은 그 순간의 가용성을 보지 않는다: 쓸 수 없는 동작도 있고, 부르면 이유를 받는다.
- `tools/call`은 `name`과 `arguments`를 받는다. 서버는 이름과 인자의 꼴만 본다(`hbs_wire::operate::Operation`으로 읽는다). 모르는 이름은 `-32602 unknown_tool`, 꼴이 틀리면 `-32602 invalid_params`이고 앱에 닿지 않는다. 읽히면 `operate.request`를 보내고 그 답을 기다려, `{"content":[{"type":"text","text":"<결과 객체의 JSON>"}],"isError":<performed가 아니면 true>}`로 돌려준다. 그 글은 앱이 보낸 `result`의 바이트 그대로다(다시 쓰지 않는다). 서버가 앱에 보내는 `arguments`는 읽은 `Operation`을 다시 쓴 것이다: 표의 멤버 차례, 없는 선택 멤버는 쓰지 않음, `debug`는 참일 때만.
- 통로가 끝났으면(파이프 EOF, 쓰기 실패) 그 뒤의 `tools/call`은 `isError`인 결과 `{"outcome":"channel_closed","reason":{"en":"The operation channel of this conversation is closed","ko":"이 대화의 조작 통로가 닫힘"}}`이다. 서버는 다시 붙지 않는다. stdin이 끝나면 서버도 끝난다.
- 에이전트가 진행 중인 `tools/call`을 `notifications/cancelled`로 취소하면 서버가 `operate.withdraw`를 보내고, 그 MCP 요청에는 답하지 않는다(MCP의 취소 규칙). 늦게 온 앱의 답은 버린다. 카드가 사람에게 사실을 보인다.

### 6.6 오류 코드

| 코드 | 쪽 | 뜻 |
|---|---|---|
| -32602 | MCP, 통로 | `unknown_tool`, `invalid_params` |
| -32601 | MCP, 통로 | `method_not_found` |
| -32010 | MCP | 초기화 순서 또는 중복 |
| -32011 | MCP, 통로 | 겹친 객체 키 |
| -32013 | MCP, 통로 | 요청 프레임 한도 |
| -32014 | MCP | 최소 응답도 한도 초과 |
| -32020 | MCP | `ticket_unavailable`: 표를 읽지 못함(`data.detail`에 원인) |
| -32021 | MCP | `channel_unavailable`: 파이프에 붙지 못함, 인사 거부(`data.detail`: `ticket_refused`, `protocol_unsupported`, 시스템의 글) |
| -32030 | 통로 | `ticket_refused`: 비밀이 맞지 않음. 앱이 파이프를 닫는다 |
| -32031 | 통로 | `protocol_unsupported`(`data.supported`: `[1]`) |
| -32032 | 통로 | `hello_required`: 인사 전의 요청 |

## 7. 돌려주는 사실의 꼴과 언어

- **언어.** 서버가 쓰는 고정 글(도구 설명, `instructions`, 오류와 결과의 철자)은 영어다. 에이전트에게 쓰는 글이기 때문이다(FX-AI의 사본 첫 줄과 같다). 화면이 보이는 글(「쓸 수 없음(이유)」의 이유, 상태 낱말, 거부 글)은 두 언어의 짝 `{"en": …, "ko": …}`으로 그대로 돌려준다. 화면 언어 하나만 고르지 않는다.
- **낱말.** 상태 낱말은 짝에 그 기록·프로토콜 철자를 더한다: `{"spelling": "passed", "en": "Passed", "ko": "통과"}`. 철자가 없는 낱말(실행 상태 같은 것)은 짝만이다. 이 판이 모르는 철자는 `spelling`에 원문 그대로이고 짝은 「이 버전이 모르는 값 {철자}」다(FB-2).
- **모르는 것.** 모르는 값은 0, `false`, 빈 글, 통과로 채우지 않는다. 표가 `null`을 적은 자리(없음이 뜻인 자리)만 `null`이다. 그 밖의 모르는 값은 `{"unavailable": 글}`(쓸 수 없음) 또는 `{"unknown": 글}`(알 수 없음)이다.
- **시각.** 시각과 길이에는 시계 이름이 붙는다(`clock`: `engine`, `virtual`, `adapter`, `device`). 벽시계 UTC는 기록의 시작 시각(`started_utc`)뿐이다(ux 3절).
- **단계와 원천.** 실행과 기록의 사실에는 단계 낱말(`stage`: `시뮬레이션 실행` / `벤치 실행`)과 역할의 원천이 붙는다. 시뮬레이션 통과를 벤치 통과로 말하지 않는다.
- **가림.** 벤치 파일의 주소, 시리얼, 장비 신원, 배선, 호스트 이름은 어떤 사실에도 싣지 않는다(설계 9장, AST-8과 같은 규칙). 프로젝트 밖의 절대 경로도 싣지 않는다(3절의 경로).
- **크기.** 목록은 쪽으로 준다(`offset`, `next_offset`). 결과 객체 한 줄이 한도(6.3절)를 넘으면 그 쪽을 줄이고 `truncated`가 참이다. 자르고 아무 말 없이 두지 않는다.

## 8. 기록에서 시작한 쪽

- **시작 요청.** AI 조작이 시작하는 실행(`run.start`, 디버그 시작의 안쪽 `start`)만 선택 멤버 `requested_by`를 싣는다: `{"by":"agent","agent":"claude" | "codex" | "copilot","approval":"asked" | "kind_allowed" | "without_approval"}`. 멤버는 시작 몸의 맨 뒤다(`hbs_wire.md`의 「AI 조작: 시작한 쪽」). 사람의 시작은 지금처럼 멤버가 없다: 앞의 손 대화록과 그 바이트가 그대로다.
- **기록 머리.** 엔진은 받은 그대로 기록 머리의 선택 멤버 `started_by`에 적는다. 명령줄 `hbs run`과 `requested_by`가 없는 시작은 멤버를 쓰지 않는다. 판 4의 자라는 규칙이고 `RECORD_VERSION`은 4 그대로다(`hbs_record.md`의 「시작한 쪽」).
- **원천과 뜻.** 그 값은 제어 쪽(앱)이 알린 것이다. 엔진은 확인하지 않는다. 앱과 엔진은 한 설치의 같은 판이므로(`hbstudio.md`의 엔진 자리), 멤버가 없는 기록은 이 앱의 AI 조작이 시작하지 않은 실행이다: 사람의 시작, 명령줄, 이 판 앞의 기록. 이 판 앞에는 AI 조작이 없었다. 그래서 없음은 "모름"이 아니다. 다만 그 가운데 어느 것인지(사람인지 명령줄인지)는 기록이 말하지 않는다.
- **결과 화면.** 결과 보기와 이력은 멤버가 있으면 `시작 · AI 에이전트 · <이름> · <승인 낱말>`을 보인다. 없으면 그 줄이 없다: 사람이라고도 명령줄이라고도 짓지 않는다(`hbs_view_results.md`).
- **조작 결과.** `get_run`, `list_records`, `get_record`의 `started_by`는 멤버가 있으면 같은 값 `{"by":"agent","agent","approval"}`이고, 없으면 `null`(AI 조작이 시작하지 않음)이다. 모르는 철자의 멤버는 `{"unrecognized": <멤버의 원문>}`이다.
- 내보내기(JUnit, CSV, 줄 단위 CSV)의 바이트는 그대로다. 시작한 쪽은 싣지 않는다.
- 실행 중의 AI 조작(정지, 디버그 조작)은 대화의 카드에 남고, 기록에는 엔진이 적는 지금의 줄(정지, 디버그) 그대로다. 그 조작을 누가 시켰는지는 기록에 없다.

## 9. 기준 대화록

`fixtures/s10/control/`의 손 기준이다. 시험 대상 코덱이 뱉은 것을 쓰지 않는다(TS-16).

- **꼴 `hbs-operate 1`.** 1줄은 `hbs-operate 1 <설명>`이다. 그다음 한 줄에 하나:
  - `a> ` + 에이전트가 서버의 stdin에 쓴 MCP 줄, `a< ` + 서버가 stdout에 쓴 MCP 줄,
  - `p> ` + 서버가 파이프에 쓴 줄, `p< ` + 앱이 파이프에 쓴 줄,
  - `! ` + 그 순간 앱 쪽의 사건이나 상태(메시지가 아니다): `! card <번호> <낱말>`(카드의 상태, 한국어 낱말), `! person <동작>`(사람이 누른 것), `! turn <사건>`, `! dialog <창>`, `! setting 11 on`, `! engine <사건>`(조립이 엔진에 보낸 것과 받은 것, 바이트는 [`agent-start.transcript`](../../fixtures/s10/control/agent-start.transcript)).
  - `# `로 시작하는 줄은 설명이다.
- `a`와 `p` 줄의 내용은 그 차례 그대로의 바이트다. 버전과 다이제스트, 실행 id 자리는 `*`이다(엔진 대화록의 가림과 같다).
- 파일:

| 파일 | 담는 경우 |
|---|---|
| `ticket.json` | 표(6.2절) |
| `look.operate` | 인사, 악수, `tools/list`(도구 33개), 조회(`get_state`): 카드 `수행함`, 승인 `none` |
| `allowed-simulation.operate` | 승인된 시뮬레이션 실행: `허용 기다림`, 사람의 [허용], `수행 중`, 엔진의 시작, `수행함`(`approval: asked`) |
| `refused.operate` | 거부된 조작: `save_document`가 `허용 기다림`에서 사람의 [거부]로 `거부됨(사람)` |
| `unavailable.operate` | 「쓸 수 없음(이유)」: 실행 중의 `start_simulation`이 카드 없이 기다리지 않고 `쓸 수 없음(실행 중)`, 그리고 꼴이 틀린 인자가 앱에 닿지 않는 `-32602` |
| `bench-arming.operate` | 벤치 실행에서 무장 확인을 사람이 하는 차례: [허용], `무장 확인 기다림`, 사람의 [무장], 시작, `수행함`(`arming: armed_by_person`) |
| `without-approval.operate` | 설정 11이 켜진 진행: 카드가 기다리지 않고 `승인 없이 진행`, 시작(`approval: without_approval`). 같은 대화의 안전 쪽 `stop_run`은 설정과 상관없이 승인이 없음(`none`) |
| `turn-cancel.operate` | 턴 취소: `허용 기다림`인 조작이 `거부됨(턴 취소)`, 같은 턴의 다음 조작도 `turn_cancelled`, 턴 밖의 조작은 `no_turn` |
| `ticket-refused.operate` | 인증: 비밀이 틀린 인사의 `-32030`, 악수의 `-32021`(`ticket_refused`) |
| `agent-start.transcript` | `hbs-transcript 1 control`: AI가 시작한 시뮬레이션 실행의 엔진 대화록(`run.start`의 `requested_by`) |
| `agent-started.run.jsonl` | 머리에 `started_by`가 든 판 4 기록(`fixtures/s9/operator/operator.run.jsonl`의 머리에 멤버 하나를 손으로 더했다) |

- 시험: 이 크레이트의 `tests/control_mcp.rs`가 손 기준의 꼴을 본다: `every_operate_reference_is_json_rpc_in_order`(형식 줄, LF만, 줄 머리 다섯, 줄마다 JSON-RPC 2.0, 답마다 같은 통로의 열린 요청 하나, 남은 요청 없음), `the_tools_listed_are_the_operation_table_in_its_order`(`tools/list`의 이름과 설명이 `OPERATIONS`의 차례와 같고 스키마가 닫힘), `a_tool_results_text_is_the_apps_result_as_sent`(도구 결과의 글이 앱의 `result` 바이트와 같고 `isError`가 `performed`가 아닐 때만), `the_ticket_is_a_version_a_pipe_name_and_a_secret`, `the_agent_started_record_and_start_carry_one_started_by`(기록의 본문이 원천 기록과 같고 머리에 멤버 하나만 더하고, 시작의 마지막 멤버가 같은 값). 서버의 바이트는 구현 꾸러미가 이 대화록으로 시험하고(계획의 꾸러미 M), 앱의 카드와 차례는 조립 꾸러미가(계획의 꾸러미 P) 본다.

## 10. 골격과 크레이트

```rust
// hbs_control_mcp
pub fn parse_server_args(args: impl IntoIterator<Item = OsString>) -> Result<PathBuf, ArgsError>;   // --ticket <절대 경로>
pub fn load_ticket(path: &Path) -> Result<hbs_wire::operate::Ticket, TicketError>;
pub fn serve(ticket: Result<Ticket, TicketError>, input: impl BufRead, output: impl Write,
    diagnostics: impl Write) -> Result<(), ServeError>;
pub mod host {
    pub struct Channel { /* 비공개 */ }                  // 앱 쪽 끝. 대화 하나에 하나
    impl Channel {
        pub fn open() -> Result<(Channel, Ticket), ChannelError>;          // 파이프와 비밀을 만든다
        pub fn next_event(&mut self) -> BoxFuture<'static, Result<ChannelEvent, ChannelError>>;  // 배경 스레드가 읽는다
        pub fn reply(&self, request: &RequestId, outcome: &Outcome) -> Result<(), ChannelError>;
        pub fn close(self) -> Result<(), ChannelError>;
    }
    pub enum ChannelEvent { Connected { server_version: String }, Request { id: RequestId, operation: Operation },
        Withdrawn { id: RequestId }, Ended(ChannelEnd) }
    pub enum ChannelEnd { Closed, TicketRefused, Protocol(String), Io(String) }
    pub enum ChannelError { NotInThisStage, Ended(ChannelEnd), Io(String) }
}
// 본문이 필요한 자리는 NotInThisStage(ArgsError, TicketError, ServeError, ChannelError의 갈래)
```

- `hbs_wire::operate`: 상수(`TICKET_ARG`, `TICKET_VERSION`, `CHANNEL_PROTOCOL`, `CHANNEL_LINE_BYTES`, `PIPE_PREFIX`, `PIPE_HEX_LEN`, `SECRET_HEX_LEN`, `RECORD_PAGE`, `TEST_PAGE`, `TOOL_COUNT`), `Grade`, `OperationSpec`과 `OPERATIONS`(3절의 표: 이름, 등급, 영어 설명, 차례), `spec_named`, `Operation`(동작과 타입 있는 인자: `SimulationStart`, `BenchStart`, `RecordFormat`, `InstallPlace`, `LookSetting`, `SettingInput`, `RunTargetChoice`, `DebugAction`), `Words`, `Approval`, `Refusal`, `Outcome`, `Ticket`, `Hello`, `RequestId`, `ChannelMessage`, `OperateError`, 코덱 함수(`Ticket::encode`·`decode`, `decode_channel_line`, `encode_outcome`, `encode_request`, `operation_of_tool_call`, `tool_list`, `tool_result`: 골격). 표 상수와 `Operation::name`·`grade`는 진짜다. 소스 안 시험이 표와 갈래가 맞는지 보고, 이 크레이트의 시험이 표가 손 기준의 도구 목록과 같은지 본다.
- `hbs_record::started_by`: `StartedBy`, `AgentApproval`과 그 철자(진짜). 머리의 멤버(`Header::started_by`)는 구현 꾸러미 R이 더한다: 지금 더하면 `Header`를 구조체 식으로 짓는 범위 밖 크레이트(`hbs_cli`, `hbs_engine`, `hbs_files`, `hbs_run_store`, `hbs_runs`의 시험)가 깨진다.
- `hbs_agent`: `OPERATE_SERVER_NAME`, `OpenControl`, `Conversation::open_with_control`(골격), `OpenFailure::Control`.
- `hbs_assist::operate`: 카드와 승인의 표면(`hbs_assist.md`의 「AI 조작」).
- 계층: `hbs_control_mcp`는 IO 계층이고 `hbs_rpc`, `hbs_wire`에만 의존한다. `hbs_assist`가 그것에 의존한다. `tools/policy/layers.json`의 `reach` 규칙이 `hbs_control_mcp`에서 엔진·장비·모델·UI 크레이트로 가는 길을 막고, `api` 규칙 `control-mcp`가 프로세스 띄우기(`std::process`, `hbs_rpc`의 띄우기 API)와 `std::net`을 막는다.
- 의존: `serde_json`, `futures`(허용 목록 안). 파이프의 Win32 호출에 드는 `windows` 기능(Win32_System_Pipes, Win32_Security, Win32_Security_Authorization, Win32_Storage_FileSystem, Win32_System_IO, Win32_Foundation, Win32_System_Threading)은 구현 꾸러미 M이 요청한다(`dependencies.md` 2장, 이 꾸러미의 보고의 「리드에게 요청」).

## 11. 보장과 가정하면 안 되는 것

**보장:**
- 조작은 사람의 명령과 같은 가용성 함수와 같은 모델 길을 지난다. 쓸 수 없으면 사람에게 보이는 이유 그대로다.
- 바꿈·실행·벤치 조작은 설정 11이 꺼진 동안 사람의 [허용] 없이 수행하지 않는다.
- 무장 확인, 변경 검토의 수락, 실행 전 확인, 3.6절의 동작에는 도구가 없다. 설정 11은 그것을 바꾸지 않는다.
- 진행 중인 턴 밖의 조작과 취소된 턴의 조작은 수행하지 않는다.
- 모든 조작이 대화에 카드로 남는다. AI가 시작한 실행의 기록 머리에 시작한 쪽이 있다.
- 서버는 프로세스를 띄우지 않고 네트워크를 쓰지 않으며 엔진·장비에 닿지 않는다(gate).

**가정하면 안 되는 것:**
- 서버가 승인이나 가용성을 판단한다. 서버만 통로를 쓴다(에이전트나 물려받은 MCP 서버도 표를 읽고 붙을 수 있다. 같은 검사를 지난다).
- `performed`가 실행의 끝이나 통과다(시작을 받아들였다는 것이다).
- 도구 목록이 지금 쓸 수 있는 동작이다.
- 카드가 없으면 조작이 없었다(대화가 닫힌 뒤에는 카드가 보이지 않는다. 기록의 `started_by`가 남는다).
- `started_by`가 없으면 사람이 시작했다.
- 실제 에이전트가 이 통로를 이렇게 쓴다(12절).

## 12. 미검증

실제 에이전트를 띄우지 않았다(ADR 0022의 5). 아래는 확인하지 않은 것이고, 소유자의 실제 에이전트 점검에 올린다.

- Claude(ACP 어댑터), Codex(ACP), Copilot(`--acp`)이 `session/new`의 stdio MCP 서버 둘을 모두 띄우는지. ACP는 에이전트가 stdio MCP를 지원해야 한다고 적지만 셋 각각은 확인하지 않았다.
- 에이전트가 MCP 도구를 부르기 전에 자기 권한 요청(`session/request_permission`)을 보내는지, 그 종류(`kind`)가 무엇인지. 보내면 계약 42의 권한 카드가 먼저 뜨고, 앱의 조작 카드가 그 뒤에 뜬다(두 번 묻는다). 설정 11은 에이전트의 권한 요청을 끄지 못한다.
- 에이전트가 진행 중인 도구 호출을 `notifications/cancelled`로 취소하는지, 턴 취소(`session/cancel`) 때 그렇게 하는지.
- 오래 걸리는 도구 호출(사람이 카드나 무장 대화상자에 답하기를 기다림)에 에이전트가 시간 한도를 두는지. 두면 그 호출은 에이전트 쪽에서 끝나고, 앱의 카드는 철회(취소가 오면)나 그대로 남는다.
- 에이전트가 서버를 다시 띄우는지(인스턴스가 하나라 둘째 서버는 붙지 못한다).
- Claude의 `strictMcpConfig`(계약 42의 `_meta`)가 둘째 서버를 막지 않는지.

## 13. 리드에게 남긴 물음

1. **무장의 횟수(ADR 0045 B의 12).** AI가 시작하는 벤치 실행마다 무장 대화상자를 사람에게 다시 받을지. 지금 계약은 O2대로 세션에 한 번이고, 이미 무장된 세션에서는 카드(또는 설정 11)가 그 실행의 승인이다. 권장: 지금대로. 설정 11이 켜진 때만 AI의 벤치 실행에 무장 대화상자를 다시 받는 안도 있다.
2. **3.7절의 동작.** 권장: 에이전트 경로와 설정 11의 바꿈, 무장 유지, 정지 유지, 새 프로젝트, 기록 삭제는 사람만. 벤치 탐색은 벤치 등급. 연결 닫기는 벤치 등급.
3. **실행 전 확인(B의 11).** 수락한 검토 줄의 실행 전 확인을 사람만으로 읽었다. 판단 2의 "사람만" 목록에 더할지.
4. **바꿈의 설정(B의 10).** 판단 2의 "설정"을 모양 설정 넷으로 읽었다.
