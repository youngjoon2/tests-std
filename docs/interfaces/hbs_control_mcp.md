# AI 조작 통로 (계약 59)

AI 에이전트가 실행 중인 앱의 주요 동작을 시키는 길이다. 에이전트가 띄우는 stdio MCP 서버(`hbs_control_mcp.exe`)가 대화마다 앱이 여는 이름 있는 파이프로 앱에 닿고, 앱은 사람이 팔레트·단추·키로 하는 동작과 같은 길로 그 동작을 한다. 근거는 [ADR 0045](../adr/0045-ai-agent-operates-the-app.md)와 설계 [9장](../design/09-ai.md)이다.

- 크레이트: `hbs_control_mcp`(IO 계층, 라이브러리와 실행 파일 하나). 라이브러리에는 서버 몫(`serve`, 표 읽기)과 앱 쪽 끝(`host`, 파이프를 만들고 받는다)이 있다. 앱 쪽 끝을 쓰는 것은 `hbs_assist`뿐이다.
- 메시지의 꼴과 전송 필드 이름은 `hbs_wire::operate`에만 있다(설계 11장 규칙 5).
- 하지 않는 일: 프로세스를 띄우지 않는다. 네트워크를 쓰지 않는다. 엔진, 장비, 모델, UI 크레이트에 닿지 않는다(설계 11장 규칙 8, gate의 `reach`와 `api` 규칙). 승인, 가용성, 가드를 판단하지 않는다: 판단은 모두 앱이 한다. 서버는 MCP와 통로 사이를 옮길 뿐이다.
- 상태: 계약 꾸러미 AIC-C(수정 회차 1)가 표면, 상수, 손 기준을 넣었고 구현 꾸러미가 본문을 채운다(`D:\hbstudio-wt\coord\packages\AIC-C\plan.md`). `hbs_wire::operate`의 코덱과 사실 짓기는 AIC-W가 채웠다(10절). 그 수정 회차 1이 주도 세션의 판정(W1~W4)대로 `get_run`의 `verdicts`, 3절의 읽기, 7절의 「크기」, 6.5절의 MCP 줄 한도와 요청 id를 적고 지었다. `hbs_control_mcp`의 본문(인자와 표 읽기, 서버, 앱 쪽 끝 `host::Channel`)은 AIC-M이 채웠다(9절의 「시험(구현 꾸러미 AIC-M)」). 두 크레이트에 `NotInThisStage`가 없다. AIC-M이 골격과 다르게 지은 세 자리는 주도 세션이 받았고(판정 AIC-M의 요청 1·2) 10절이 그것을 적는다: `serve`의 `input`은 `Send + 'static`이다, `ChannelError`에 `Unwritable`이 있다, 표의 임의 값은 `windows`의 기능 Win32_Security_Cryptography(`BCryptGenRandom`)로 짓는다. 대화의 통로와 카드 모델(`hbs_assist::operate`), 둘째 서버의 띄우기(`hbs_agent`의 `Conversation::open_with_control`), 새 파일의 제안(`Assist::propose_new_file`과 검토의 새 파일 행, 4.4절의 (b))은 AIC-A가 채웠다(9절의 「시험(구현 꾸러미 AIC-A)」). 세 크레이트(`hbs_agent`, `hbs_assist`, `hbs_view_review`)에 `NotInThisStage`가 없다. 조립의 같은 길(`import_test`가 변환해 제안을 넘기는 것 포함)은 꾸러미 AIC-P가 채웠다(`hbstudio.md`의 「AI 조작의 조립」, 9절의 「시험(구현 꾸러미 AIC-P)」). 조립이 계층상 닿지 않는 사실 짓기와 시작한 쪽 타입은 `hbs_assist::operate`가 다시 내보낸다(10절, AIC-P 회차 2의 P1·P2). 계약 변경 꾸러미 AIC-F가 화면이 지닌 같은 값으로 `list_tests`, `get_diagnostics`, `get_plan`, `export_record`, `replay_plan`, `get_run`의 `halt`, `get_state`의 `documents_outside`, `get_run`의 판정 철자를 지었다(공개 표면을 넓히기만 했다: `hbs_workspace`의 `ProjectSnapshot::test_line`, `hbs_runs`의 `Runs::read_record`(부르는 곳이 없어 꾸러미 BB3-FIX-OP가 지웠다: 조립은 기록을 배경 실행기의 `RunResults::read_from`으로 읽는다), 사실 타입의 `StateFacts::documents_outside`, `Halt::line`의 `null`, `TestEntry::tags`의 `{"unknown"}`). 그 수정 회차 1이 주도 세션의 판정(G1~G8)대로 3절의 결과 칸을 바꿨다: `list_profiles`의 `extends`(사슬 읽기), `list_benches`의 `devices`(이름과 드라이버, `type` 뺌), `list_packs`의 `levels` 뺌, `bench_preflight`의 `problems`(패널의 경고 행), `set_breakpoint`의 `stops_at`, `get_record`의 증거(결과 보기의 행 글). `set_breakpoint`와 `replay_plan`은 F9와 디버그 키의 판단을 그 문서에 적용한다. 수정 회차 2(판정 H1~H4)가 `get_record`(결과 보기의 증거 행 글 `hbs_view_results::tests_evidence_in`과 끝 상태 낱말, CSV 내보내기의 테스트 id `RunResults::test_id`)와 `list_packs`(팩 관리자의 상태 낱말과 문제 글)를 지었다. 서른다섯 동작 모두 사실을 짓는다. 문서 꾸러미 AIC-DOC가 사용 설명서(`docs/manual/README.md`의 「AI에게 앱 조작 시키기」)와 `ux.md`의 글(3절 「AI 조작의 이유 글」, 8.1절의 조작 카드와 새 파일의 제안)을 맞췄다. 계약 변경 꾸러미 AIC-CLOSE가 앱 쪽 끝에 채널을 가져가지 않는 닫기(`host::Closer`)와 기다리지 않는 답(`Channel::reply_without_waiting`)을 더했다(10절): 대화의 닫기가 서버를 기다리지 않는다(5절).

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 같은 길, 동작의 등급, 승인과 설정 11, 보이기와 기록, 통로, 차례와 취소, 돌려주는 사실, 그대로인 것, 화면 언어 | ADR 0045의 A(판단 1~9) |
| 모양 설정만 바꿈으로 읽음, 실행 전 확인은 사람만, AI 벤치 실행마다 사람의 확인 | ADR 0045의 B(10~12). 주도 세션이 확인했다(판정 AIC-C의 요청 1·3) |
| 사람만과 벤치 등급의 나머지와 새 프로젝트의 마법사, 사람이 수락했거나 쓴 내용으로만 실행, 늘 허용 목록, 덮지 않는 내보내기 | ADR 0045의 D(21~24). 주도 세션의 판정(AIC-C 수정 회차 1의 J1~J7) |
| 서버, 파이프, 표, 턴에 묶임, 승인의 단위, 설정 키, 기록 멤버, 언어, 미검증 | ADR 0045의 C(13~20). 이 꾸러미가 정했다 |
| 에이전트가 MCP 서버를 받는 자리(`session/new`의 `mcpServers`) | 계약 42(`hbs_agent.md`), ADR 0022의 3 |
| 실제 에이전트는 알리고 확인한 뒤에만 띄운다. 격리는 미검증 | ADR 0022의 5 |
| MCP 악수, 프레임 한도, 오류 코드의 꼴 | 계약 41(`hbs_knowledge_mcp.md`)과 같게 했다 |
| 무장은 사람의 동작이고, 사람이 시작하는 실행에는 벤치 세션에 한 번 | 설계 7장, O2, HB-14. AI가 시작하는 벤치 실행은 실행마다 사람이 확인한다(B의 12) |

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

같은 길: 표의 "같은 길" 칸은 사람이 그 동작을 하는 명령(팔레트의 id)과 그것이 부르는 모델의 일이다. 조작은 그 명령의 가용성 검사와 **같은 함수**를 지나고, 쓸 수 없으면 그 검사가 사람에게 보이는 이유(`OneLine`의 두 언어)를 그대로 돌려준다. 명령이 활성 탭이나 대화 상자에서 고르는 것(파일, 테스트, 경로)은 조작의 인자가 대신한다. 그래서 가용성 함수 하나가 두 호출자(명령, 조작)를 갖도록 조립이 나눈다. 동작마다 그 판단이 지금 어느 크레이트의 어느 표면에 있는지는 계획(`plan.md`의 「가용성 판단의 자리」)이 적는다. 가용성을 먼저 보고, 그다음 인자를 본다: 인자 자체의 문제(프로젝트에 없는 파일, 고를 수 없는 이름, 4.4절의 경로)는 같은 꼴의 이유(`unavailable`)로 돌려준다.

경로: `path`, `file`, `source`, `target`은 프로젝트 경로(열린 프로젝트의 뿌리에서 `/`로 이은 보통 이름)다. 절대 경로를 받는 칸은 표가 그렇게 적는다. 모든 경로 인자는 4.4절의 규칙을 지난다. 앱이 지은 사실(결과)에 프로젝트 밖의 절대 경로를 싣지 않는다. 상대 경로와 거부 이유의 `{path}`는 받은 글 그대로다. 성공 사실의 경로는 7절의 「글의 자리」를 따른다: 받은 인자로 고른 파일은 받은 인자 그대로다(절대 경로를 받는 칸의 절대 경로도, 프로젝트 안이든 밖이든: 내보내기의 `target`·`path`. 리뷰 BB3-FN F3, 꾸러미 BB3-FIX-OP).

열린 프로젝트(판정 J84): 이 계약의 프로젝트는 앱이 연 폴더다(`PathRules.project`, 프로젝트 경로의 뿌리). 연 폴더보다 위에서 찾은 프로젝트 파일(`hbstudio.toml`)과 그 옆의 실행 기록 자리(`.hbstudio\runs`)는 프로젝트 밖이다. 그 자리는 역할 이름으로 말한다(7절).

### 3.1 조회 (승인 없음)

| 동작 | 같은 길 | 인자 | 결과(`facts`) | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `get_state` | 상태 표시줄, 문서 탭, 벤치 패널, 실행 패널이 읽는 스냅샷(Workspace, Station, Runs) | 없음 | `project`(`{"name"}` 또는 `null`), `documents`(프로젝트 파일의 열린 문서 탭의 차례로 `{"path", "unsaved", "saving", "active"}`), `documents_outside`(프로젝트 밖 파일의 열린 문서 탭의 수. 그 경로는 싣지 않는다: 판정 AIC-P 회차 3의 요청 4, 꾸러미 AIC-F), `choices`(`dut`, `bench`, `target`: 고른 이름 `{"name"}`, `{"unavailable": 글}`, 또는 고르지 않음 `null`), `bench`(`{"state": 글, "connected"}`: 벤치 축 낱말), `run`(`{"state": 글}`: 실행 상태 낱말), `approval`(`{"without_approval"}`: 설정 11의 지금 값), `turn`(이 대화의 턴 번호) | 없음 |
| `list_tests` | 탐색의 테스트 행(저장된 바이트 또는 열린 문서) | `file`?(없으면 프로젝트의 테스트 파일 모두) | `files`: `{"path", "basis": "document" \| "saved", "tests": [{"id" \| null, "title", "tags", "line"}], "unreadable"?: 글}`, `truncated`. 읽지 못한 파일은 `"tests":[]`와 `unreadable`이다(`tests`는 늘 있다). 탐색의 행은 테스트 색인(저장된 바이트)의 것이라 이 판의 `basis`는 늘 `saved`다(편집 중인 문서도 탐색처럼 저장된 내용 기준). `line`은 그 테스트의 `test` 줄의 1부터 센 줄(색인이 읽은 바이트의 것, `ProjectSnapshot::test_line`), `id`는 첫 `id` 줄의 이름이고 제목으로 이름 붙은 테스트는 `null`이다. 태그를 알 수 없는 테스트(탐색의 `태그를 읽지 못함`)의 `tags`는 `{"unknown": 글}`이다(7절). 아직 색인하지 않은 파일은 `unreadable`이 탐색의 `찾는 중`이다(꾸러미 AIC-F) | `열린 폴더 없음`, `프로젝트에 없는 파일 {path}` |
| `get_diagnostics` | 문제 패널(열린 문서 범위와 프로젝트 범위, ADR 0042). `file`이 없으면 프로젝트 검사(`hbstudio.problems.check_project`)를 돌린다 | `file`? | `scope`(`document` \| `project`), `freshness`(`current` \| `stale`), `diagnostics`: `{"path", "line", "column", "severity": "error" \| "warning" \| "hint" \| "unresolved", "kind", "excerpt"}`(`line`과 `column`은 1부터, 문제 패널이 보이는 대로), `not_run`: 돌지 않은 층마다 그 글의 목록(모든 층이 돌았으면 빈 목록), `truncated` | 그 명령의 이유(`열린 폴더 없음`), `문서가 열려 있지 않음` |
| `get_plan` | 단계 보기와 다이어그램의 파생 계획(고른 DUT 프로필) | `file`, `profile`? | `path`, `profile`, `freshness`, `basis`, `plan`(표준 계획 글, 계약 41의 `plan`과 같은 글), `diagnostics`. 계획은 열린 문서의 지금 판의 분석이 작업공간의 DUT 프로필로 지은 것(`DocumentAnalysis::plan`)이고 `basis`는 `document`다. 계획이 없으면(층이 돌지 않음) 문제 패널의 그 층 줄로 `could_not_perform`이다(꾸러미 AIC-F) | `DUT 프로필을 고르지 않음`, `문서가 열려 있지 않음`, `고른 DUT 프로필이 작업공간의 것이 아님`(`profile`이 작업공간의 것이 아님: 다른 프로필의 계획은 화면에 없다) |
| `get_run` | 실행 패널(`RunsSnapshot`) | 없음 | `run`: `null`(실행이 한 번도 없음) 또는 `{"state": 글, "stage": 글, "file", "selection": {"tests", "tags"}, "profile", "engine_run" \| null, "record" \| null, "position" \| null, "person" \| null, "halt" \| null, "verdicts" \| null, "started_by"}`. `position`은 실행 중 위치의 틀(`{"kind", "title", "line"}`, 바깥부터), `person`은 사람의 물음(`{"line": "ask" \| "operator", "text", "left": {"seconds", "clock": "engine"} \| {"unavailable": 글}}`), `halt`는 실행 패널 디버그 띠의 멈춤(`{"state": 글, "line"}`: 일시 정지, 중단점, 실패 또는 오류에서 멈춤. 엔진이 줄 없이 알린 멈춤의 `line`은 `null`, 이 판이 모르는 상태는 띠처럼 `이 버전이 모르는 값 {철자}`. 꾸러미 AIC-F), `verdicts`는 접은 기록의 판정별 수 `[{"verdict": 낱말, "count": n}]`이다: 단위는 결과 패널의 판정별 수(`hbs_runs::verdict_counts_in`, 이유가 다른 판정은 다른 낱말), 낱말의 `spelling`은 그 판정의 판정 축 철자(`VerdictCount::kind`의 `hbs_schema::VerdictKind` 철자: `pass`, `inconclusive` 같은 것. 이유는 짝의 글에만 있다: 판정 AIC-P의 C2, 꾸러미 AIC-F), 차례는 판정 축의 차례, 수가 0인 판정은 쓰지 않는다(테스트가 없는 기록은 빈 목록), 기록이 없으면 `null`이다(판정 AIC-W 수정 회차 1의 W1). `left.seconds`는 남은 시간을 내린 정수 초다. 위치가 없으면 `position`은 `null`이고 틀이 없는 위치(`[]`)는 쓰지 않는다. `selection`의 두 목록은 실행이 받은 그대로다(둘 다 비면 모든 테스트) | 없음 |
| `list_records` | 결과 패널의 이력(`Runs::read_history`) | `offset`? | `total`, `offset`, `next_offset` \| `null`, `records`(64개까지): `{"id"(실행 폴더 이름), "started_utc", "target", "exit_code" \| null, "complete" \| null, "started_by", "unreadable"?: 글}`. 읽지 못한 기록에서 모르는 `started_utc`, `target`, `started_by`는 7절의 `{"unavailable": 글}` 또는 `{"unknown": 글}`이다(`started_by`의 `null`은 "AI 조작이 시작하지 않음"이라 모름에 쓰지 않는다) | `열린 폴더 없음` |
| `get_record` | 결과 보기(`open_record`와 접기) | `id`, `offset`? | `id`, `target`, `dut`, `started_utc`, `started_by`, `complete`, `exit_code` \| `null`, `flags`(머리의 `flags` 철자 목록), `tests`(32개까지, `{"title", "id" \| null, "verdict": 낱말, "evidence": [글]}`. `id`는 기록의 입력 사본에서 CSV 내보내기가 읽는 테스트 id, `evidence`는 결과 보기가 그 테스트의 판정 줄마다 보이는 증거 행의 글(두 언어의 짝, `ask` 줄은 사람의 답의 행): 꾸러미 AIC-F 수정 회차 1의 G1), `end_states`(`{"role", "channel", "state": 낱말}`), `total_tests`, `next_offset` \| `null` | `기록 없음 {id}`, 읽기 오류의 글 |
| `list_packs` | 팩 관리자(레지스트리와 신뢰 기록의 읽기) | 없음 | `packs`: 팩 관리자의 행(팩과 자리마다)의 `{"id", "version", "place": "product" \| "user" \| "project", "state": 낱말}`, `problems`: 읽을 수 없는 팩 자리는 역할(제품·사용자·프로젝트)과 시스템 원인으로 적는다. 나머지는 7절의 가림을 적용한 문제마다의 글의 목록(문제가 없으면 빈 목록). 능력별 검증 수준은 팩마다가 아니라 사람이 누른 「폴더 검사」의 보고에만 있어 싣지 않는다(꾸러미 AIC-F 수정 회차 1의 G4) | 레지스트리를 읽지 못한 이유 |
| `list_profiles` | 상태 표시줄의 DUT 고르기 목록 | 없음 | `profiles`: `{"name", "path", "extends": [이름]}`, `unreadable`: `{"path", "reason": 글}`. `extends`는 엔진과 실행 설정이 읽는 사슬(`hbs_workspace::read_profile_chain`)의 부모 프로필 이름, 가까운 것부터. 사슬을 읽지 못한 프로필은 `unreadable`이고 `reason`은 그 읽기의 글이다(꾸러미 AIC-F 수정 회차 1의 G2) | `열린 폴더 없음` |
| `list_benches` | 상태 표시줄의 벤치 고르기 목록 | 없음 | `benches`: `{"name", "path", "devices": [{"name", "driver"}]}`, `unreadable`(`list_profiles`와 같은 `{"path", "reason": 글}`의 목록). `devices`는 저장된 벤치 파일의 장비 이름과 드라이버 id(`hbs_workspace::saved_bench_devices`, 파일의 차례). 벤치 파일에는 장비 타입이 없어 싣지 않는다(꾸러미 AIC-F 수정 회차 1의 G3). 주소, 시리얼, 신원, 배선 표는 싣지 않는다(설계 9장의 가림) | `열린 폴더 없음` |

### 3.2 바꿈 (카드)

| 동작 | 같은 길 | 인자 | 결과 | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `open_folder` | `hbstudio.project.open_folder`(경로 창 대신 인자). 받는 폴더는 사람이 이 앱에서 연 적이 있는 폴더(`hbstudio.project.open_recent`의 최근 폴더 목록)뿐이다(4.4절의 (c)) | `path`(절대 폴더 경로) | `project`: `{"name"}` | 그 명령의 이유, `최근 폴더가 아님 {path}`, `폴더 없음 {path}` |
| `new_project` | `hbstudio.project.new_project`의 새 프로젝트 마법사(`hbs_view_dut`). 조작은 1·2단계의 칸(폴더, 프로젝트 이름, DUT 프로필 이름)을 채워 마법사를 1단계로 열 뿐이다. 3·4단계(역할, 장비 타입, 안전 위치, 한계)와 [만들기]는 사람이 한다. 카드는 사람이 만들거나 닫을 때까지 `마법사 기다림`이다(4.3절) | `folder`(절대 폴더 경로: 프로젝트를 만들 부모), `project`(프로젝트 이름), `profile`(DUT 프로필 이름) | `project`: `{"name"}`, `profile`: 사람이 만든 그대로의 이름(사람이 칸을 고쳤으면 고친 것) | 그 명령의 이유(`벤치 연결 또는 실행 중`). 칸의 꼴과 자리는 사람이 [다음]을 누를 때 마법사가 본다: 조작은 칸을 채울 뿐 검사하지 않는다. 사람이 닫으면 `could_not_perform`(`마법사를 닫음`) |
| `open_example` | 환영 쪽의 "시뮬레이션 벤치에서 예제 열기"(`hbs_workspace::create_welcome_example`: 준 폴더 아래 새 폴더에 제품의 예제 바이트를 쓴다. 있는 폴더에는 쓰지 않는다) | `folder`(절대 폴더 경로: 예제 폴더를 만들 부모) | `project`: `{"name"}` | 그 명령의 이유, 예제 만들기의 거부 글 |
| `open_document` | 탐색의 열기(탭 열기, `Documents::open`) | `path` | `path`, `already_open` | `열린 폴더 없음`, `프로젝트에 없는 파일 {path}`(그 파일이 없고 그 문서가 열려 있지 않음), 여는 한도의 거부(`OpenError`의 글: 크기, 줄 길이, UTF-8) |
| `new_test` | `hbstudio.file.new_test`(경로 창 대신 인자. 내용은 앱의 틀이다) | `path` | `path` | 그 명령의 이유, `파일이 이미 있음 {path}`, `경로를 확인하지 못함 {path}: 경로에 상위 폴더가 없음`(그 폴더가 없음: 4.4절) |
| `save_document` | `shell.tab.save`(그 탭의 `SaveRequested`) | `path` | `path` | `문서가 열려 있지 않음`, `저장 중`(그 쓰기가 끝나지 않음) |
| `import_test` | `hbstudio.test.import`(옛 CSV를 `.hbt`로, ADR 0038)의 변환. 파일을 쓰지 않는다: 변환한 `.hbt`를 `target`의 새 파일 제안으로 변경 검토에 넣는다(4.4절의 (b)). 수락은 사람이 한다 | `source`(CSV: 프로젝트 경로나 절대 경로), `target`(프로젝트 경로, 아직 없는 파일) | `target`, `review`(`proposed`) | 그 명령의 이유, 원본이 이름으로 테스트 파일이 아니면 변환의 파일 오류 글, 원본이 없으면 `프로젝트에 없는 파일 {source}`(절대 경로는 그 읽기가 낼 운영체제의 "없음"의 글), `파일이 이미 있음 {target}`. 여기까지는 승인을 묻기 전이다. 변환의 거부 글(`변환할 수 없음`과 그 이유)은 수행에서 `could_not_perform`이다 |
| `export_test` | `hbstudio.test.export`의 변환과 쓰기. 덮어쓰지 않는다 | `source`(프로젝트의 `.hbt`), `target`(프로젝트 경로나 절대 경로) | `target`(받은 인자 그대로) | 그 명령의 이유, 원본이 없으면 `프로젝트에 없는 파일 {source}`(그 문서가 열려 있지 않을 때), 대상이 이름으로 CSV 파일이 아니면 그 쓰기의 파일 오류 글(소문자가 아닌 `.CSV`, 다른 형식). 확인 때 대상이 이미 있으면 승인을 묻지 않고 `대상이 이미 있음 {target}`이다. 그 뒤 생긴 파일이면 쓰지 않고 `could_not_perform`(쓰기의 거부 글) |
| `export_record` | `hbstudio.results.export_junit`, `export_csv`, `export_lines`(경로 창 대신 인자, `Runs::export_record`의 덮지 않는 쓰기) | `id`, `format`(`junit` \| `csv` \| `lines`), `path`(프로젝트 경로나 절대 경로) | `path`(받은 인자 그대로) | 그 기록의 내보내기 판단(결과 보기의 `action_reason`과 같은 함수 `export_reason`을 기록 하나에 부른 것: 결과 보기의 내보내기가 진행 중이면 `기록을 내보내는 중`. `기록 미완`은 이유가 아니다: 끝나지 않은 기록도 내보낸다. 판정 AIC-R의 요청 R1, `hbs_view_results.md`의 「내보내기 판단의 나눔」), `기록 없음 {id}`. 확인 때 대상이 이미 있으면 승인을 묻지 않고 `대상이 이미 있음 {path}`이다. 그 뒤 생긴 파일이면 쓰지 않고 `could_not_perform`(`대상이 이미 있음 {path}`) |
| `set_setting` | 설정 창의 그 항목(즉시 쓰기, `hbs_workspace` 27.7) | `key`(`theme_mode` \| `ui_font_size` \| `content_font_size` \| `language`), `value`(글 또는 정수) | `key`, `value` | 받지 않는 값의 글(`받지 않는 값: {이유}`), `설정 파일 오류` |
| `choose_dut` | `hbstudio.workspace.pick_dut` | `profile`(이름) | `dut`: `{"name"}` | `실행 중`, `프로젝트에 없는 DUT 프로필 {profile}` |
| `choose_bench` | `hbstudio.workspace.pick_bench` | `bench`(이름) | `bench`: `{"name"}` | `실행 중`, 그 명령의 이유 |
| `choose_target` | `hbstudio.workspace.pick_target` | `target`(`simulated` \| `bench`) | `target` | `실행 중`, 그 명령의 이유 |

- 파일의 내용을 바꾸는 조작은 없다. 내용은 지금처럼 사본의 제안과 변경 검토로 간다(설계 9장). `save_document`는 문서의 지금 바이트(사람의 편집과 수락한 제안)를 쓸 뿐이다. `import_test`는 쓰지 않고 제안한다.
- 팩 설치(폴더나 zip에서 설치, ADR 0060)는 도구가 없다: 사람만이다(3.6절, 4.4절의 (d)).
- 내보내기(`export_test`, `export_record`)는 어떤 인자로도 덮어쓰지 않는다. `replace` 같은 인자는 없다. 사람의 길은 OS 저장 창의 덮어쓰기 확인과 `Runs::export_record`의 `replace`를 지나지만, 그 물음은 사람만 답한다(ADR 0045 D의 24).

### 3.3 실행 (카드)

| 동작 | 같은 길 | 인자 | 결과 | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `start_simulation` | `shell.run.start`의 실행 설정 화면이 시작하는 길(`Runs::start_with`, 대상 시뮬레이션). 수락한 검토 줄의 실행 전 확인(AST-9)은 같은 길에 그대로 있고 사람이 답한다 | `file`, `test`?(id 또는 제목), `tag`?, `profile`?(없으면 고른 DUT 프로필), `debug`?(기본 `false`, `true`면 그 문서의 중단점으로 디버그 시작) | `engine_run`, `record`(실행 폴더 이름) \| `null`, `target`(`simulated`), `debug` | 그 명령의 이유(실행 패널의 `다른 실행이 진행 중임`, 엔진을 쓸 수 없는 이유, `열린 폴더 없음`), `프로젝트에 없는 파일 {file}`, `저장 안 된 편집 {file}`(AI는 저장된 파일로만 시작한다. `save_document`가 먼저다), `DUT 프로필을 고르지 않음`. 엔진의 시작 거부는 `could_not_perform`(`RunOutcome::message_in`의 글) |
| `debug_control` | 실행·디버그 패널의 F5, F10, F11, Shift-F11(진행 중인 실행의 멈춤, 없으면 패널이 지닌 계획 재생) | `action`(`continue` \| `step_over` \| `step_in` \| `step_out`) | `status`(`requested`) | 계약 54의 조작 표의 이유(`진행 중인 실행 없음`, `현재 디버그 위치에서 쓸 수 없음`) |
| `set_breakpoint` | F9와 중단점 목록. 그 파일의 문서를 활성 탭으로 친 F9의 판단(꾸러미 AIC-F 수정 회차 1의 G8) | `file`, `line`, `on` | `path`, `line`, `stops_at`: 중단점 목록이 보이는 그 중단점에서 실행이 멈출 줄(제 줄이면 그 줄, 옮겨졌으면 옮겨진 줄), 지웠으면 `null`. `on`이 `true`이고 사람이 꺼 둔 중단점이 그 줄에 있으면 그 자리에서 켠다(꾸러미 UXR-W3M, 아래 「계약 변경 UXR-C4」). 걸 수 없는 줄(계획에 없는 줄, 정리 줄 같은 것)은 `{"unavailable": 그 낱말}`, 엔진의 확인을 기다리는 동안은 `{"unknown": "중단점 확인 대기"}`(7절. G6) | F9의 이유(`원문 테스트 탭 없음`), `문서가 열려 있지 않음` |
| `replay_plan` | 테스트 파일의 디버그 키가 여는 계획 재생(설계 8장). 그 파일의 열린 문서가 활성 탭을 대신하고, 그 탭을 활성으로 친 디버그 키(계속)의 판단을 지난다(꾸러미 AIC-F 수정 회차 1의 G8) | `file`, `profile`? | `path`, `freshness`(실행 패널이 재생을 받은 뒤 재생 띠의 것) | `저장 안 된 편집 {file}`, `DUT 프로필을 고르지 않음`, `문서가 열려 있지 않음`, `고른 DUT 프로필이 작업공간의 것이 아님`. 재생이 열리지 않으면 `could_not_perform`(디버그 키의 알림과 같은 글) |

### 3.4 벤치 (카드)

| 동작 | 같은 길 | 인자 | 결과 | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `bench_discover` | `hbstudio.bench.discover`(탐색의 찾기 창이 고르는 드라이버·전송 대신 인자). 찾은 것(주소, 신원)은 그 명령이 사람에게 보이는 자리에 보이고 결과에 싣지 않는다(7절의 가림) | `driver`, `transport`(레지스트리의 이름) | `driver`, `transport`, `found`(찾은 것의 수) | 그 명령의 이유(`레지스트리 준비 중`, `BenchAction::Discover`의 이유), `레지스트리에 없는 전송 {driver} · {transport}`. 탐색의 실패는 `could_not_perform`(그 글) |
| `bench_connect` | `hbstudio.bench.connect`(고른 벤치 파일) | 없음 | `bench`: `{"name"}`, `state`(벤치 축 낱말) | 그 명령의 이유(`벤치 파일을 고르지 않음`, 신원·팩 허용의 거부) |
| `bench_preflight` | `hbstudio.bench.preflight` | 없음 | `problems`: `{"kind", "subject", "text": 글}`(빈 목록은 문제 없음). 벤치 패널이 그 사전 점검의 관찰에서 보이는 행(`hbs_view_bench::observed_rows`) 가운데 아이콘이 경고나 오류인 행이다. `kind`는 행의 갈래(`connection` \| `device` \| `channel`), `subject`는 그 행이 가리키는 이름(통로는 `장비 · 끝점 · 통로`), `text`는 행의 세부 글(꾸러미 AIC-F 수정 회차 1의 G5) | 그 명령의 이유 |
| `start_bench_run` | `start_simulation`과 같은 길, 대상 벤치. 실행마다 사람의 확인을 받는다(4.3절): 벤치가 무장되지 않았으면 같은 길의 무장 대화상자, 이미 무장된 세션이면 벤치 실행 확인. 설정 11과 늘 허용은 그것을 건너뛰지 않는다 | `file`, `test`?, `tag`?, `debug`? | `engine_run`, `record` \| `null`, `target`(`bench`), `debug`, `arming`(`armed_by_person`: 사람이 그 실행의 무장 대화상자에서 무장했다 \| `confirmed_by_person`: 무장된 세션에서 사람이 그 실행을 확인했다) | 그 명령의 이유(`연결 안 됨`), `프로젝트에 없는 파일 {file}`, `저장 안 된 편집 {file}`. 사람이 취소하면 `could_not_perform`(`무장 확인 취소`, `벤치 실행 확인 취소`) |
| `bench_close` | `hbstudio.bench.close`(`BenchRequest::Close`) | 없음 | `state`(벤치 축 낱말) | 그 명령의 이유(`BenchAction::Close`의 이유) |

### 3.5 안전 쪽 (승인 없음)

| 동작 | 같은 길 | 인자 | 결과 | 쓸 수 없는 이유(예) |
|---|---|---|---|---|
| `stop_run` | `shell.run.stop`의 첫 정지(정리를 거친다) | 없음 | `status`(`requested`) | `진행 중인 실행 없음`, `정지 요청됨`(첫 정지가 이미 받아들여졌다. 두 번째 정지는 사람만이다) |
| `pause_run` | F6 일시 정지 | 없음 | `status`(`requested`) | 계약 54의 조작 표의 이유 |
| `make_safe` | "안전 상태로"(Ctrl+Shift+F12의 길: 연결의 `bench.safe`, 연결이 없으면 통전 기록부의 복구) | 없음 | `status`(`requested`), `via`(`connection` \| `ledger`) | `safety_request_unavailable_in`의 이유 |

### 3.6 사람만 (도구 없음)

AI 도구가 없다. 표 밖의 이름은 서버가 `unknown_tool`로 거부한다(6.5절). 조작이 이 창들을 띄울 수는 있어도(무장, 벤치 실행 확인, 실행 전 확인, 마법사) 답과 누름은 사람만 한다.

| 동작 | 근거 |
|---|---|
| 무장 확인의 응답(무장 대화상자의 [무장], 장비별 승인 `hbstudio.bench.approval`) | ADR 0045 판단 2, 설계 7장, HB-14 |
| 벤치 실행 확인의 응답([시작], [취소]) | ADR 0045 B의 12, 4.3절 |
| 변경 검토의 수락(조각, 모두 수락, 새 파일의 제안), 수락한 줄의 실행 전 확인 | 판단 2, ADR 0045 B의 11, AST-9, 4.4절 |
| 팩 설치(폴더나 zip에서 설치), 팩 허용(신뢰), 허가 발급(`hbstudio.bench.permit`) | 판단 2, ADR 0045 D의 22: 에이전트가 지은 폴더의 선언이 시뮬레이션과 벤치 실행에 쓰일 수 있다 |
| 에이전트 경로(설정 2~5, 9)와 설정 11의 바꿈 | ADR 0045 B의 10, D의 21: 다음에 띄울 에이전트 프로그램, 승인 자체 |
| 무장 유지(`hbstudio.bench.keep`), 정지 유지 | D의 21: 전원이 든 벤치가 기다리는 시간을 늘린다. 설계 8장은 "사람이 정지 유지를 누르면"이라고 적는다 |
| 기록 삭제(`hbstudio.results.remove`) | D의 21, 설계 7장: "기록 정리가 크기를 보이고 사람이 고른다" |
| 새 프로젝트 마법사의 3·4단계(역할, 장비 타입, 안전 위치, 한계)와 [만들기] | D의 21, 설계 9장의 허용 목록 밖 키 |
| 모니터의 수동 동사 | 판단 2 |
| 두 번째 정지(정리를 건너뜀) | 판단 2 |
| DUT 프로필의 허용 목록 밖 키, 벤치 배선 표(벤치 설정 마법사 `hbstudio.bench.setup`가 쓰는 것) | 판단 2, 설계 9장 |
| 사람의 줄(`ask`, `operator`)의 답 | 설계 7장("AI 대화나 자동화는 답하지 않는다"), ADR 0043 |
| 에이전트 띄우기의 확인 | ADR 0022의 5 |
| 늘 허용을 거두는 것(4.1절) | ADR 0045 D의 23 |
| 무인 실행 허가를 거두는 것(허가 목록의 [거두기]) | [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 1: 이 PC의 허가를 지운다. 사람의 확인 창 뒤에만 엔진에 간다. 허가의 목록을 여는 것도 도구가 없다(3.7절) |
| 실린 템플릿을 프로젝트 팩 자리에 두는 것, 있는 벤치에 장비를 더하는 것 | ADR 0072의 결정 1. 앞의 것은 팩 설치와 같은 갈래이고(판단 2, ADR 0045 D의 22) 뒤의 것은 벤치 설정 마법사의 한 갈래다(위 벤치 배선 표의 행) |

### 3.7 첫 걸음에 두지 않는 것 (도구 없음)

화면만 바꾸는 명령(패널 보기, 하위 보기, 찾기, 기록 걷기의 커서, 탭 옮기기. 같은 사실을 조회가 준다), 문서 정리(`hbstudio.editor.format_document`)와 이 줄 다시 변환(`hbstudio.editor.convert_line_again`, 꾸러미 CSVD-G): 내용을 바꾸므로 제안으로 간다. 대화 자신의 명령(첨부 고르기, 세션 닫기). 키 명령 셋(`hbstudio.keymap.open`, `hbstudio.keymap.open_file`, `hbstudio.keymap.reload`, 꾸러미 KEY-G1·G2): AI는 키를 바꾸지 못한다([ADR 0065](../adr/0065-keys-and-bench-safety.md)). 표 밖이라 서버가 `unknown_tool`로 거부한다. 계약 변경 UXR-C4가 더한 명령도 여기에 든다(끝의 「계약 변경 UXR-C4」).

## 4. 승인과 설정 11

### 4.1 카드

- 앱은 받은 조작마다 대화에 **조작 카드** 하나를 둔다. 카드에는 번호(대화 안에서 1부터), 동작(두 언어의 제목), 등급, 인자(두 언어의 줄), 상태, 승인, 결과가 있다. 조회와 안전 쪽, 쓸 수 없는 조작, 곧바로 거부된 조작도 카드로 남는다.
- 카드의 낱말은 `ux.md` 3절 「AI 조작의 낱말」의 두 축이다.
  - **상태("AI 조작" 축).** 카드가 지나는 차례로: `가용성 확인 중`, `허용 기다림`, `수행 중`, `무장 확인 기다림`, `벤치 실행 확인 기다림`, `실행 전 확인 기다림`, `마법사 기다림`. 끝: `수행함`, `수행하지 못함(이유)`, `쓸 수 없음(이유)`(가용성 축), `거부됨(이유)`, `철회됨`. 골격의 `hbs_assist::operate::CardState`가 갈래마다 이 낱말 하나다.
  - **승인("AI 조작 승인" 축).** `허용됨`(`asked`), `늘 허용(이 대화)`(`kind_allowed`), `승인 없이 진행`(`without_approval`). `수행 중`, 네 기다림, `수행함`, `수행하지 못함(이유)`의 카드에 상태 뒤 ` · `로 붙는다(`수행 중 · 허용됨`). 조회와 안전 쪽(`none`)과 그 밖의 상태에는 승인 낱말이 없다. 한 카드의 승인은 정해지면 바뀌지 않는다.
- 앱은 받은 조작의 가용성을 먼저 본다(`가용성 확인 중`). 쓸 수 없으면 승인을 묻지 않고 카드를 `쓸 수 없음(이유)`로 끝내고 답한다(`unavailable.operate`).
- 바꿈·실행·벤치 조작은 설정 11이 꺼졌고 그 대화에서 그 동작을 늘 허용하지 않았으면 `허용 기다림`이다. 카드의 답은 셋이다: \[허용](`허용됨`), [이 대화에서 늘 허용](`늘 허용(이 대화)`: 그 동작 하나, 그 대화 동안), \[거부](`거부됨(사람)`). 사람만 누른다. 키는 `ux.md` 8.1절이다.
- **늘 허용 목록.** 대화 패널은 그 대화의 늘 허용 목록(`OperateSnapshot::allowed`, 허용한 차례)을 늘 보이고, 사람이 하나씩 거둔다(`Assist::revoke_allowed`, [거두기]). 거둔 동작의 다음 조작은 다시 `허용 기다림`이다. 이미 수행 중인 카드는 바뀌지 않는다. 목록은 대화와 함께 잊는다. ux 8.1이 ACP의 "항상" 선택지를 끈 이유("기억된 것을 Studio가 보거나 되돌릴 수 없다")가 여기에는 없다: 이 기억은 앱의 것이고 사람이 보고 되돌린다(`kind-allowed.operate`).
- 허용 뒤 수행하기 바로 전에 앱은 가용성을 다시 본다(팔레트가 실행 바로 전에 다시 묻는 것과 같다, `hbs_shell.md` 46.8). 그새 쓸 수 없게 되었으면 `쓸 수 없음(이유)`이다.

### 4.2 설정 11

- `quality-rules.md` 2장의 11 "AI 조작을 승인 없이 진행", `settings.toml`의 뿌리 키 `agent_operations_without_approval`, 값 `true`/`false`, 비었을 때 꺼짐, 즉시 적용(다음에 받는 조작부터).
- 켜지면 바꿈·실행·벤치 조작은 카드를 기다리지 않고 `승인 없이 진행`으로 수행한다. 카드는 기록으로 대화에 남는다.
- 잘못된 값과 읽지 못한 설정 파일은 꺼짐으로 친다. 그 원문과 이유는 설정 창과 상태 표시줄이 보인다(ST-6의 모양 설정과 같은 보이기). 켜짐으로 짐작하지 않는다.
- 설정 11과 늘 허용이 바꾸지 않는 것: 무장 확인, 벤치 실행 확인, 변경 검토의 수락과 실행 전 확인, 새 프로젝트 마법사의 사람 몫, 3.6절의 "사람만" 동작(`bench-armed.operate`).

### 4.3 수행 중에 사람이 답하는 창

AI가 시작하는 벤치 실행은 실행마다 사람의 확인을 받는다(ADR 0045 B의 12). 사람이 시작하는 실행은 지금처럼 무장이 벤치 세션에 한 번이다(O2).

- **무장(벤치가 무장되지 않음).** `start_bench_run`이 받아들여졌는데 벤치가 무장되지 않았으면, 조립은 사람의 [무장]과 같은 길로 무장 대화상자를 띄우고 카드는 `무장 확인 기다림`이다(`Assist::card_waits(Arming)`). 그 무장 대화상자가 그 실행의 사람 확인이다. 사람이 무장하면 실행을 시작한다(결과의 `arming`이 `armed_by_person`). 사람이 취소하면 `수행하지 못함(무장 확인 취소)`이다(`bench-arming.operate`).
- **벤치 실행 확인(이미 무장된 세션).** 사람이 앞서 무장한 세션이면 조립은 **벤치 실행 확인** 창을 셸의 대화 상자 층(`hbs_shell.md` 55.5)에 띄우고 카드는 `벤치 실행 확인 기다림`이다(`card_waits(BenchRun)`). 창은 그 실행의 벤치와 그 상태 낱말, DUT 프로필, 테스트 파일과 고른 테스트·태그, 디버그 여부, 대화의 에이전트와 카드 번호를 보이고 [시작]과 [취소]를 단다. 처음 포커스와 Escape는 [취소]다(`ux.md` 8.1). 사람이 [시작]을 누르면 실행을 시작한다(`arming`이 `confirmed_by_person`). [취소]는 `수행하지 못함(벤치 실행 확인 취소)`이다(`bench-armed.operate`). 설정 11, 늘 허용, 카드의 [허용]은 이 창을 대신하지 않는다.
- **실행 전 확인.** 수락한 검토의 전원 넣는 줄이나 오른 설정값이 있으면(AST-9) 같은 확인 창이 사람에게 뜨고 카드는 `실행 전 확인 기다림`이다(`card_waits(PreRun)`). 벤치 실행이면 무장이나 벤치 실행 확인 뒤에 뜬다. 취소하면 `수행하지 못함(실행 전 확인 취소)`이다.
- **새 프로젝트 마법사.** `new_project`가 마법사를 열면 카드는 `마법사 기다림`이다(`card_waits(Wizard)`). 사람이 만들면(`Created`) `수행함`이고, 닫으면 `수행하지 못함(마법사를 닫음)`이다(`new-project.operate`).
- **연결 검토(`bench_connect`, 판정 C3).** 벤치 패널의 [연결]이 사람의 연결 검토를 띄우면 카드는 그동안 `수행 중`이다(기다림 갈래를 더하지 않는다). 사람이 검토를 마쳐 연결되면 `수행함`, 취소하면 `수행하지 못함(연결 검토 취소)`, 연결의 실패는 그 이유다.
- **대상은 그 동작의 것(판정 AIC-P 수정 회차의 F3).** AI가 시작하는 실행은 받은 동작의 대상(`start_simulation`은 시뮬레이션, `start_bench_run`은 벤치)으로만 시작한다. 실행 바로 전의 대상이 다르면(그 사이 사람이 바꿈) 시작하지 않고 `쓸 수 없음(대상 · 벤치 실행)` / `쓸 수 없음(대상 · 시뮬레이션 실행)`이다. 벤치 실행은 어느 길로도 그 동작의 무장 대화상자나 벤치 실행 확인 없이 시작하지 않는다.
- 사람이 답하면 조립은 `Assist::card_resumes`로 카드를 다시 `수행 중`으로 두고 이어 간다.
- 이 창들은 사람의 창이다. 기다리는 동안 턴이 취소되거나 대화가 닫히면 카드는 거부되고(5절) 모델은 `OperateEvent::Ended`를 낸다. 조립은 그 카드만을 위한 창(벤치 실행 확인, 실행 전 확인)을 닫고, 사람 자신의 창(무장 대화상자, 마법사)은 남긴다: 사람이 무장하면 벤치는 무장되고 사람이 만들면 프로젝트가 만들어지지만, 그 조작의 실행은 시작하지 않고 답도 없다. 에이전트의 철회(5절)는 이 기다림을 끝내지 않는다: 수행을 시작한 조작이다.

### 4.4 내용과 경로: 사람이 수락했거나 쓴 내용으로만 실행

AI가 시작하는 실행(`start_simulation`, `start_bench_run`, `replay_plan`)은 사람이 수락했거나 사람이 쓴 내용의 파일로만 돈다(11절의 보장, ADR 0045 D의 22, 소유자의 답 3 "AI는 수락된 파일로만 실행을 시킨다"). 실행 입력이 될 수 있는 내용(테스트, 프로젝트 명령, DUT 프로필과 절차, 시뮬레이션 모델, 벤치 파일, 팩의 선언)이 조작으로 들어오는 길을 다음처럼 막는다.

- **(a) 대화 폴더의 경로.** 경로를 받는 모든 조작(`list_tests`, `get_diagnostics`, `get_plan`, `open_folder`, `new_project`, `open_example`, `open_document`, `new_test`, `save_document`, `import_test`, `export_test`, `export_record`, `start_simulation`, `set_breakpoint`, `replay_plan`, `start_bench_run`)의 경로 인자가 대화 폴더들의 뿌리(`hbstudio`의 `ConversationPlaces::conversations`) 안을 가리키면 거부한다: `대화 폴더 안의 경로 {path}` / `Path inside a conversation folder {path}`. 그 대화만이 아니라 뿌리 아래 모두다: 편집 사본(`edits`), 가린 지식(`knowledge`), 조작 표의 자리(`control`), 강제 종료 뒤 남은 대화 폴더. 견주는 법: 프로젝트 경로는 열린 프로젝트의 뿌리에 이은 뒤, 절대 경로는 그대로, OS가 푼 최종 경로(링크, 연결점, 짧은 이름을 푼 것. 아직 없는 대상은 가장 가까운 있는 조상을 푼 것)로 뿌리의 최종 경로와 대소문자 없이 견준다. 풀지 못하면 `경로를 확인하지 못함 {path}: {시스템의 글}` / `Could not check the path {path}: {system text}`다(`unavailable.operate`).
  - 원격 경로(판정 C1): 경로 인자가 다른 호스트의 경로(`\\server\share`의 UNC, `\\?\UNC\`)이거나 장치 경로(`\\.\`, 로컬 드라이브가 아닌 `\\?\`)이면 최종 경로를 풀기 전에 거부한다: `원격 경로를 받지 않음 {path}` / `Remote paths are not accepted {path}`. 사람의 답 전에 바깥 호스트에 붙지 않는다. 경로를 풀지 못한 `경로를 확인하지 못함 {path}: {시스템의 글}`의 `{path}`는 받은 인자이고 `{시스템의 글}`은 OS의 글이다(대화 폴더 뿌리의 경로는 싣지 않는다).
- **(b) 가져오기는 제안이다.** `import_test`는 파일을 쓰지 않는다. 조립이 사람의 가져오기와 같은 변환을 하고, 변환한 `.hbt`를 `target`의 새 파일 제안으로 변경 검토에 넣는다(`Assist::propose_new_file`, `NewFileProposal`). 검토는 그것을 빈 기준과 견준 새 파일로 보이고(계획의 앞뒤 비교와 그 표시는 지금 검토 그대로: 전원 넣는 줄은 모두 새로 는 줄이다), 수락은 사람이 한다. 분석은 지금 검토의 분석이 일어나는 곳(조립의 검토 준비)에서 같은 함수로 한다. 분석이 오기 전과 분석하지 못하면 그 행은 분석 없는 검토 행 그대로이고 수락할 수 없다(위험 없음으로 보이지 않는다). 전원 넣는 줄이나 오른 설정값이 든 제안은 개별 확인이고 "모두 수락"에서 빠진다. 대상이 프로젝트 경로가 아니거나 테스트 파일이 아니거나 검토가 같은 대상을 이미 제안하면 제안이 거부되고(`OperateError::NotProjectPath`, `NotATestFile`, `AlreadyProposed`), 대상 자리에 이미 파일이 있으면 그 행이 `파일이 이미 있음`으로 거부된다. 수락하면 조립이 그 파일을 새로 쓰고(덮지 않음: 그새 생겼으면 `파일이 이미 있음 {path}`로 수락이 거부되고 그 파일의 바이트는 그대로다) 탭으로 연다. 거절하면 아무것도 쓰지 않는다. 행의 글은 `hbs_view_review.md`의 「AI 조작: 새 파일의 제안」, 모델의 표면은 `hbs_assist.md`의 「AI 조작」이다(판정 AIC-A 수정 회차 1의 A2). 수락 전에는 파일이 없으므로 그 경로의 실행은 `프로젝트에 없는 파일 {path}`다(`import-proposal.operate`).
- **(c) 폴더 열기는 최근 폴더만.** `open_folder`는 최근 폴더 목록(`hbs_workspace`의 UI 상태의 최근 폴더, `RECENT_FOLDERS_MAX`개. `hbstudio.project.open_recent`가 보이는 목록)에 있는 폴더만 받는다. 그 밖은 `최근 폴더가 아님 {path}` / `Not a recent folder {path}`다. 견주기는 (a)와 같은 최종 경로다. 목록에 드는 것은 지금 규칙 그대로 앱이 연 폴더다: 사람이 연 폴더, 사람이 마법사로 만든 프로젝트, 앱이 제품 바이트로 만든 예제.
- **(d) 팩 설치는 사람만.** 폴더에서 팩을 설치하는 도구는 없다(3.6절). 허용되지 않은 팩의 선언도 카탈로그와 정적 검사와 시뮬레이션 실행에 쓰이므로(`ux.md` 3절의 「허용되지 않은 팩」), 에이전트가 지은 폴더를 설치하게 하면 검토하지 않은 선언이 실행에 든다.
- **같은 꼴의 다른 길.** 경로나 내용을 받아 실행 입력이 될 수 있는 조작에는 같은 규칙이 걸린다.
  - 프로젝트 경로(`file`, `path`, `source`, `target`에 표가 절대 경로를 허락하지 않은 것)는 열린 프로젝트 안이다: 절대 경로, 드라이브 이름, `\`, `..`·`.`·빈 이름이 든 경로는 `프로젝트 밖의 경로 {path}` / `Path outside the project {path}`다. 절대 경로도 허용하는 칸에 상대 경로를 준 경우를 포함해, OS가 푼 마지막 위치가 열린 프로젝트 뿌리 안이어야 한다. 파일은 연 핸들의 최종 위치를 검사하고 같은 핸들로 읽는다. 없는 대상은 가장 가까운 기존 조상으로 검사한다. 열린 문서는 검사한 최종 위치로 찾는다. 연결 이름으로 연 편집 내용도 문서 진단, 저장, 내보내기에 쓰인다. 새 문서는 형식에 관계없이 확인한 부모에 연결하고, 새 파일은 그 안에 덮어쓰기 없이 게시한다. 대상이 사라진 연결은 경로 확인 실패로 알린다. 실행 입력에는 일반 파일의 핸들이 필요하다. 부모만 확인한 선택은 거부한다. 별도 엔진 프로세스에는 핸들에서 얻은 최종 이름과 입력 다이제스트를 보낸다. 엔진이 읽은 바이트의 다이제스트가 다르면 이유를 알리고 실행을 거부한다. 호스트는 엔진이 시작을 답할 때까지 선택한 대상을 유지한다. 실행 요청의 파일은 작업공간의 이름(검사가 준 이름)이고, 핸들의 최종 이름은 엔진에 넘길 때만 쓴다(`RunChoices::selected_file`). 그래서 `get_run`의 `file`은 시뮬레이션이든 벤치든 프로젝트 경로다(리뷰 FU3 A-F3).
  - **링크가 아닌 재분석 지점과 거부의 까닭(판정 J85).** 경계 판정은 연 핸들이 가리키는 최종 위치가 열린 프로젝트 안인지로 한다(J69). 최종 경로의 조상 폴더에 재분석 지점 속성이 있다는 것만으로는 거부하지 않는다(클라우드 동기화 자리 표시자, 볼륨 마운트 지점). 조상은 폴더 속성을 지니면 그 핸들을 쥔다. 바로잡음(판정 J101): 앞 판은 「그 아래 이름을 붙든다」라고 적었으나, 쥔 조상 폴더의 핸들은 그 폴더의 이름 바꾸기를 막지 않는다(꾸러미 BB3-FIX-OP의 관찰). 지키는 성질은 「확인한 자리에 쓰거나, 아니면 거부한다」이고, 그것은 최종 이름을 다시 묻는 데서 온다: 검사는 핸들을 쥔 뒤 폴더와 파일의 최종 이름을 다시 묻고(다르면 아래의 `확인하는 동안 이름이 바뀜`), 승인한 조작은 수행하기 바로 전에 같은 검사를 다시 지난다(4.1절, [hbs_files.md](hbs_files.md)의 「고른 파일」). 거부하는 경우는 까닭을 두 언어로 말한다: `경로를 확인하지 못함 {path}: {까닭}` / `Could not check the path {path}: {reason}`.
    - 최종 위치가 프로젝트 밖이다: `프로젝트 밖의 경로 {path}`.
    - 확인하는 동안 이름이 바뀌었다(폴더나 파일의 최종 이름을 다시 물었더니 다름): `확인하는 동안 이름이 바뀜` / `The name changed while it was checked`.
    - 그 밖의 사실: 뿌리를 가리킨 경로와 아직 없는 파일의 폴더가 없는 경로(새 파일은 있는 폴더에만 쓴다. 리뷰 BB3-FN F5, 판정 J96의 11)는 `경로에 상위 폴더가 없음` / `The path has no parent folder`, 아직 없는 파일의 이름이 없는 경로는 `경로에 파일 이름이 없음` / `The path has no file name`, 최종 경로의 한 부분이 폴더가 아니면 `경로의 한 부분이 폴더가 아님` / `A part of the path is not a folder`, NUL 글자가 든 경로는 시스템에 묻기 전에 `경로에 NUL 글자가 있음` / `The path holds a NUL character`.
    - 시스템이 거부한 단계는 운영체제의 글이다. Rust `ErrorKind`의 글(`invalid input parameter`, `entity not found`)과 표준 라이브러리나 앱이 지은 영어 글을 시스템의 글로 싣지 않는다: 시스템이 준 오류가 아니면(운영체제의 오류 코드가 없음) 그 자리는 `시스템의 글 없음` / `No system text`다(리뷰 BB3-FN F11, 꾸러미 BB3-FIX-OP). 없는 파일을 고른 선택을 읽으면 그 열기에서 운영체제가 준 "없음"의 코드와 글이다(`hbs_files::HeldPathError`, `HeldPath::reader`).
  - 실행의 `file`은 프로젝트의 저장된 파일이다: 저장 안 된 편집은 `저장 안 된 편집 {file}`, 없으면 `프로젝트에 없는 파일 {file}`. 실행의 다른 입력(DUT 프로필, 벤치 파일, 시뮬레이션 모델)도 그렇다(판정 C4): 저장 안 된 편집이 있으면 시작하지 않고 `쓸 수 없음(저장 안 된 편집 {path})`이다(`{path}`는 프로젝트 경로, 프로젝트 밖이면 파일 이름). AI가 시작하는 실행은 사람 대신 저장하지 않는다. 실행이 읽는 입력 문서 어느 것(가져온 파일, 절차 파일도)에 저장 안 된 편집이 있어도 그렇다: `쓸 수 없음(저장 안 된 편집 {자리})`이고 자리는 아래 「글의 자리」를 따른다(꾸러미 FU3-FIX-A 2회차, 판정 J89의 N1, `hbs_view_run.md`의 「조작의 시작」). 사람이 시작하는 실행은 그대로다(먼저 저장한다, EXE-8). 저장된 바이트는 사람의 편집과 사람이 수락한 제안이다(`save_document`는 그것을 쓸 뿐이다).
  - `open_example`은 제품의 예제 바이트를 새 폴더에만 쓴다. `new_project`의 파일은 사람이 마법사의 [만들기]로 쓴다. `new_test`의 내용은 앱의 틀이다.
  - `choose_dut`, `choose_bench`는 경로가 아니라 프로젝트 목록의 이름만 받는다.
  - `export_test`, `export_record`는 실행 입력을 짓지 않는다. (a)는 걸리고 덮어쓰지 않는다(3.2절).
- **이 보장이 말하지 않는 것.** 에이전트 프로세스가 ACP 권한 밖(작업 디렉터리 밖의 프로젝트 폴더나 최근 폴더)에 직접 쓰지 않는다는 것은 확인되지 않았다: ACP 권한 질의는 OS의 격리가 아니다(계약 42, ADR 0022의 5). 그렇게 쓴 파일은 사람이 쓴 파일과 구별되지 않는다. 이 보장은 조작이 받는 경로와 내용에 대한 것이다(12절, 설계 13장의 위험).

## 5. 차례, 턴, 취소, 끝

- **한 번에 하나.** 한 대화의 조작은 한 번에 하나다. 앞 조작이 끝나기 전에 온 조작은 `거부됨(앞 조작이 끝나지 않음)`(`busy`)이다. 서버는 MCP의 요청을 하나씩 옮기므로 보통 닿지 않는다(표를 읽고 직접 붙은 손님의 경우는 `busy.operate`).
- **턴에 묶임.** 앱은 진행 중인 턴(보낸 요청에 에이전트의 답이 오기 전)의 조작만 받는다. 턴 밖의 조작은 `거부됨(진행 중인 턴 없음)`(`no_turn`)이다.
- **턴 취소.** 사람이 턴을 취소하면(대화의 정지, 계약 42) 그 턴에서 아직 수행하지 않은 조작(`가용성 확인 중`, `허용 기다림`, `무장 확인 기다림`, `벤치 실행 확인 기다림`, `실행 전 확인 기다림`, `마법사 기다림`)은 `거부됨(턴 취소)`(`turn_cancelled`)이고, 그 턴에 뒤이어 온 조작도 같다(곧바로 끝나고 가용성을 보지 않는다). 기다리던 카드는 `OperateEvent::Ended`다(4.3절). 이미 시작한 실행은 그대로 돈다. 사람은 실행 패널에서 정지할 수 있고, AI도 다음 턴에 `stop_run`을 시킬 수 있다.
- **철회.** 에이전트가 MCP로 도구 호출을 취소하면 서버가 `operate.withdraw`를 보낸다. `가용성 확인 중`이나 `허용 기다림`인 카드는 `철회됨`이고 앱은 그 요청에 `withdrawn`을 답한다. 수행을 시작한 조작(`수행 중`과 네 기다림)은 철회되지 않고 끝까지 가며 앱은 그 결과를 답한다(`withdrawn.operate`). 카드가 사람에게 사실을 보인다.
- **취소 없이 끝난 턴**(판정 AIC-A 수정 회차 1의 A3). 턴이 취소 없이 끝나면(에이전트의 답, 턴의 실패) 그 턴의 카드 가운데 수행을 시작하지 않은 것(`가용성 확인 중`, `허용 기다림`)은 `거부됨(진행 중인 턴 없음)`(`no_turn`)으로 끝내고 답한다. 사람의 창을 기다리거나 수행 중인 카드는 끝까지 간다(턴 취소의 규칙과 같다).
- **통로의 끝**(같은 판정). 통로가 끝나면(서버가 끝남, 파이프의 실패) 수행을 시작하지 않은 카드는 가용성 축의 `쓸 수 없음(통로가 닫힘)`으로 끝난다. 답은 보낼 곳이 없고, 사람은 그 뒤 [허용]할 수 없다. 수행 중이거나 사람의 창을 기다리는 카드는 끝까지 가고 답은 버린다. 조립이 잡고 있던 카드를 모델이 끝내면 `OperateEvent::Ended`다.
- **사람과 같은 때.** 사람이 같은 때 조작해도 둘 다 같은 길과 같은 가용성 검사를 지난다. 먼저 수행한 쪽이 상태를 바꾸면 다른 쪽은 그 상태의 이유(`다른 실행이 진행 중임`, 시작이 준비되는 중이면 `실행 시작을 준비하는 중` 같은 것)를 받는다.
- **대화의 끝.** 대화가 닫히면 앱은 끝나지 않은 카드를 `거부됨(대화 닫힘)`(`conversation_closed`)으로 답하고(`OperateEvent::Ended`), 파이프를 닫고, 표를 지운다(`channel-closed.operate`). 닫기는 서버를 기다리지 않는다(꾸러미 AIC-CLOSE, 10절). 그 답은 통로의 마지막 줄이다. 앞의 답이 모두 쓰였고 파이프가 곧바로 받을 때만 간다. 쓰고 있던 답이 서버를 기다리면 그 답은 줄이 온전히 가지 않고 끝나고, 그 뒤의 답과 마지막 답은 가지 않는다. 답이 가지 않은 호출은 서버가 파이프의 끝에서 짓는 `channel_closed`다(6.5절). 카드의 끝은 위의 규칙 그대로다.
  - 바로잡음: 닫을 때 앱이 넘긴 답 가운데 아직 쓰이지 않은 것이 하나라도 있으면, 서버가 그 답을 읽고 있든 읽지 않든 앱은 닫는 이(10절의 `Closer`)로 채널을 닫는다. 쓰던 답은 줄이 온전히 가지 않고 끝나고, 앞의 답 뒤에서 차례를 기다리던 답은 한 바이트도 가지 않으며, 그 뒤의 답과 마지막 답도 가지 않는다. 위의 「쓰고 있던 답이 서버를 기다리면」은 그 가운데 한 경우다. 마지막 답은 넘긴 답이 모두 쓰였을 때만, 파이프가 곧바로 받으면 간다. 이 절의 닫기를 넣은 병합(main `01eb4ec`, 꾸러미 AIC-CLOSE)부터 코드(`hbs_assist`의 `operate::link::close_with`)와 [`hbs_assist.md`](hbs_assist.md)의 「닫기는 서버를 기다리지 않는다」가 그렇다.

## 6. 통로

### 6.1 띄우기

- 앱(`hbs_assist`, `hbs_agent`)은 대화를 열 때 파이프를 만들고 표를 대화 폴더에 쓴 뒤, ACP `session/new`의 `mcpServers`에 지식 서버(`hbstudio-knowledge`) 다음으로 둘째 서버를 준다: `{"name":"hbstudio-operate","command":"<제품 폴더>\\hbs_control_mcp.exe","args":["--ticket","<표의 절대 경로>"],"env":[]}`.
- 실행 파일의 자리는 지식 서버와 같다: 설치된 엔진(`hbs.exe`) 곁의 `hbs_control_mcp.exe`(`hbstudio.md`의 `ConversationPlaces`). 파일이 없으면 그 대화의 조작은 `쓸 수 없음(조작 서버 없음 {경로})`이고, 대화는 지식 서버만으로 연다. 다른 실행 파일로 대신하지 않는다.
- 서버의 인자는 `--ticket <절대 경로>` 한 쌍뿐이다(`hbs_wire::operate::TICKET_ARG`). 서버는 환경 변수를 읽지 않는다.
- **인자가 그 한 쌍이 아니면**(꾸러미 BB3-FIX-FN, 검토 BB3-FN의 F10) 서버는 표를 읽지 않고 파이프에 붙지 않는다. 표준 출력에는 아무것도 쓰지 않고, 표준 오류에 두 줄을 쓴 뒤 종료 코드 1로 끝난다: `Error: <까닭>`과 `Usage: hbs_control_mcp --ticket <absolute path>`. 까닭은 셋이다(`ArgsError`의 글): 인자가 없거나 `--ticket` 뒤에 경로가 없음 `expected --ticket <absolute path>`, 받지 않는 인자(첫 인자가 `--ticket`이 아니거나 쌍 뒤에 더 있음) `unexpected argument <받은 인자>`, 상대 경로 `the ticket path is not absolute: <받은 경로>`. 글은 영어 하나다(서버는 언어 설정을 읽지 않는다). 앞에는 Rust의 `Debug` 꼴(`Error: Missing`, `Error: NotAbsolute("relative.json")`)이었다. 코드가 1이고 머리가 `Error: `인 것은 표준 라이브러리의 몫이다: `main`이 사람의 글을 `Debug`로 지닌 오류를 돌려주고, 이 크레이트는 `std::process`를 이름 짓지 않는다(`tools/policy/layers.json`의 `control-mcp` 규칙, 설계 11장 규칙 8).
- **그 밖의 끝.** MCP 입력의 끝은 0이다. MCP 입력을 읽지 못하거나 출력을 쓰지 못해 멈춘 서버는 표준 오류에 `Error: <시스템의 글>` 한 줄을 쓰고 1로 끝난다(`ServeError`의 글. 앞에는 `Debug` 꼴 `Error: Io("…")`였다). 표를 읽지 못함과 파이프에 붙지 못함은 종료가 아니라 MCP 악수의 실패다(6.5, 6.6절). 시험: `tests/server`의 `the_server_refuses_other_arguments_in_words`(실제 `hbs_control_mcp.exe`, 다섯 꼴의 인자).

### 6.2 표

대화 폴더의 `control\ticket.json`(지식 디렉터리와 편집 사본과 따로, 계약 42의 대화 폴더 아래). 앱이 쓰고 대화가 끝날 때 지운다. UTF-8 JSON 객체 한 줄(흰 칸 없음)과 LF 하나, 멤버 차례대로:

| 멤버 | 꼴 | 뜻 |
|---|---|---|
| `ticket_version` | 정수 `1` | 이 판 |
| `pipe` | 글 `\\.\pipe\hbstudio-operate-<소문자 hex 32자>` | 그 대화의 파이프 이름 |
| `secret` | 소문자 hex 64자 | 256비트 임의 값. 대화마다 새로 만든다 |

모르는 판, 모르는 멤버, 겹친 키, 꼴이 틀린 값은 거부한다. 손 기준은 [`fixtures/s10/control/ticket.json`](../../fixtures/s10/control/ticket.json)이다.

### 6.3 파이프

- 앱이 만든다(Win32 `CreateNamedPipeW`): 양방향, 바이트 모드, `FILE_FLAG_FIRST_PIPE_INSTANCE`, `PIPE_REJECT_REMOTE_CLIENTS`, 인스턴스 하나, 이 사용자의 SID만 허용하는 보안 서술자. 이름의 32 hex는 대화마다 새 임의 값이다.
- 서버는 시작하자마자 표를 읽고 파이프에 붙고(읽기·쓰기, 만들지 않음) 인사를 보낸다. 표를 읽지 못하거나 붙지 못하거나 인사가 거부되면 MCP 악수가 그 원인으로 실패한다(6.5절).
- **첫 메시지의 거부.** 앱은 첫 클라이언트의 첫 메시지를 이 차례로 본다: 인사(`operate.hello`)가 아니면 `-32032 hello_required`, 비밀이 표의 것과 다르면 `-32030 ticket_refused`, 비밀이 맞는데 모르는 판이면 `-32031 protocol_unsupported`(`data.supported`: `[1]`). 셋 모두 앱이 오류를 답하고 그 파이프를 닫는다. 인스턴스가 하나라서 그 대화의 통로는 거기서 끝난다: 대화에 `AI 조작 · 쓸 수 없음(통로 인증 실패)`(-32030) 또는 `AI 조작 · 쓸 수 없음(통로 규약 오류 {이름})`(-32031, -32032의 `message` 철자)가 보인다. 다시 열지 않는다(`ticket-refused.operate`, `protocol-unsupported.operate`, `hello-required.operate`). 이 판의 서버는 늘 판 1로 먼저 인사하므로 뒤의 둘은 다른 손님(다른 판, 표를 읽고 직접 붙은 손님)의 경우다.
- 줄은 UTF-8 JSON-RPC 2.0 메시지 하나이고 LF로 끝난다. 한 줄은 LF를 빼고 262,144바이트까지다(`hbs_wire::operate::CHANNEL_LINE_BYTES`, `hbs_rpc::MAX_LINE_BYTES`와 같은 수). 겹친 키는 형식 오류다.
- 요청 id는 서버가 `"op:1"`부터 하나씩 올려 붙인다. 인사가 `"op:1"`이다.

### 6.4 메시지 (서버 ↔ 앱)

| 메서드 | 방향 | params | 답 |
|---|---|---|---|
| `operate.hello` | 서버 → 앱 요청 | `protocol`(`1`), `secret`, `server`(`{"name", "version"}`) | `{"protocol":1}`. 거부는 오류 답(6.3, 6.6절) |
| `operate.request` | 서버 → 앱 요청 | `operation`(3절의 동작 이름), `arguments`(객체) | 결과 객체(아래) |
| `operate.withdraw` | 서버 → 앱 알림 | `request`(철회하는 `operate.request`의 id. 서버가 그 답을 아직 받지 않은 것) | 없음 |

메서드 철자는 `hbs_wire::operate::METHOD_HELLO`, `METHOD_REQUEST`, `METHOD_WITHDRAW`다. 결과 객체는 `outcome`(`hbs_wire::operate::OutcomeKind`)으로 갈린다. 멤버 차례는 적힌 대로다.

- **이미 답한 요청의 철회**(판정 AIC-M의 검토 계약의 문제 1). 서버는 에이전트의 입력과 파이프를 다른 스레드가 읽으므로, 앱의 답이 파이프에 있는 동안 온 취소로 앱이 방금 답한 요청의 `operate.withdraw`를 보낼 수 있다(손 기준에는 그 차례가 없다: 9절의 형식 시험이 보는 것은 손 기준의 성질이다). 앱(`hbs_assist`)은 이미 답한 요청과 모르는 요청의 철회를 받고 아무것도 하지 않는다: 카드는 그대로이고 둘째 답은 없다. 서버는 늦게 온 답처럼 그 답을 버린다(6.5절).

| `outcome` | 멤버 | 뜻 |
|---|---|---|
| `performed` | `card`, `approval`, `facts` | 수행했다. `facts`는 3절의 결과 |
| `unavailable` | `card`, `reason` | 쓸 수 없다. `reason`은 사람에게 보이는 「쓸 수 없음(이유)」의 이유 짝 |
| `refused` | `card`, `by` | 거부됐다. `by`: `person`, `turn_cancelled`, `no_turn`, `busy`, `conversation_closed` |
| `could_not_perform` | `card`, `approval`, `reason` | 받아들여 수행하려 했으나 이루지 못했다(엔진의 시작 거부, 결과 불명, 무장 확인 취소, 벤치 실행 확인 취소, 실행 전 확인 취소, 마법사를 닫음, 대상이 이미 있음, 쓰기 실패) |
| `withdrawn` | `card` | 에이전트가 철회했다 |

- `approval`: `none`(조회와 안전 쪽), `asked`(사람이 이 카드에서 [허용]), `kind_allowed`(이 대화에서 그 동작을 늘 허용), `without_approval`(설정 11).
- `reason`은 두 언어의 짝 `{"en": …, "ko": …}`이다(7절).
- 수행의 결과는 그 동작이 화면에서 이룬 첫 사실까지다: 실행의 시작은 엔진이 시작을 받아들였을 때(`started`)이고, 실행이 끝나기를 기다리지 않는다. 그 뒤의 일은 `get_run`이 말한다. 새 프로젝트는 마법사의 `Created`까지다.

### 6.5 MCP (에이전트 ↔ 서버)

- 악수는 `initialize`, `notifications/initialized` 차례다. 판 협상, 서버 정보, 프레임 한도, 겹친 키, `ping`은 계약 41과 같다. `serverInfo`는 `{"name":"hbs_control_mcp","version":<판>}`, `instructions`는 기준 대화록의 영어 글이다.
- 악수가 실패하면(`-32020`, `-32021`) 그 뒤의 요청은 계약 41처럼 `-32010 initialize_incomplete`다(`ticket-unavailable.operate`).
- `tools/list`는 3절의 표 차례로 도구 서른다섯을 준다: `name`, `description`(영어 한 문장, 등급과 승인을 말한다), `inputSchema`(JSON Schema 객체, `additionalProperties: false`). 손 기준은 [`fixtures/s10/control/look.operate`](../../fixtures/s10/control/look.operate)의 `tools/list` 답이다. 목록은 그 순간의 가용성을 보지 않는다: 쓸 수 없는 동작도 있고, 부르면 이유를 받는다.
- `tools/call`은 `name`과 `arguments`를 받는다. 서버는 이름과 인자의 꼴만 본다(`hbs_wire::operate::Operation`으로 읽는다). 모르는 이름은 `-32602 unknown_tool`, 꼴이 틀리면 `-32602 invalid_params`이고 앱에 닿지 않는다. 읽히면 `operate.request`를 보내고 그 답을 기다려, `{"content":[{"type":"text","text":"<결과 객체의 JSON>"}],"isError":<performed가 아니면 true>}`로 돌려준다. 그 글은 앱이 보낸 `result`의 바이트 그대로다(다시 쓰지 않는다). 서버가 앱에 보내는 `arguments`는 읽은 `Operation`을 다시 쓴 것이다: 표의 멤버 차례, 없는 선택 멤버는 쓰지 않음, `debug`는 참일 때만.
- **MCP 줄의 한도와 요청 id**(판정 AIC-W 수정 회차 1의 W4). 서버가 에이전트에게 쓰는 줄도 `hbs_rpc::MAX_LINE_BYTES`(`hbs_wire::operate::MCP_LINE_BYTES`, LF 뺌) 안이다. 도구 결과는 앱의 결과 글을 이스케이프해 실으므로 통로 줄이 한도 안이어도 더 길다: 결과 짓기의 쪽 줄임이 그 MCP 답 줄도 한도 안에 들게 한다(7절의 「크기」). MCP 요청 id는 받은 JSON 글의 길이가 `MCP_ID_BYTES`(256바이트) 이하다. 더 긴 id의 `tools/call`은 서버가 앱에 보내기 전에 거부하고 조작은 일어나지 않는다: `-32600 request_id_limit`, `data.detail`은 원인의 영어 글(`The request id is <n> bytes of JSON; the bound is 256 bytes`), 답의 id는 `null`이다(계약 41이 받지 않는 id에 답하는 꼴). 짝은 `hbs_wire::operate::check_mcp_id`와 `ServerFault::RequestIdTooLong`이고 거부는 서버(꾸러미 M)가 한다.
- **한도를 넘는 MCP 답 줄**(판정 AIC-M의 요청 3의 7, 검토 계약의 문제 3). 서버가 에이전트에게 쓸 답 줄이 `MCP_LINE_BYTES`를 넘으면 그 줄 대신 id가 `null`인 `-32014 response_id_limit`를 곧바로 쓴다. 계약 41의 서버(`hbs_knowledge_mcp`)는 먼저 id를 담은 `isError` 결과(`response_frame_limit`)를 쓰고 그것도 넘을 때만 -32014를 쓰지만, 이 판의 서버는 그 단계가 없다: 그 `tools/call`에는 자기 id의 답이 없다. 앱의 결과는 결과 짓기의 쪽 줄임(7절의 「크기」)으로 두 줄의 한도 안에 들므로 이 판의 앱이 보내는 결과로는 닿지 않는 갈래다.
- 통로가 끝났으면(파이프 EOF, 쓰기 실패) 그 뒤의 `tools/call`은 앱에 닿지 않고 서버가 지은 `isError` 결과다: `{"outcome":"channel_closed","reason":{"en":"The operation channel of this conversation is closed","ko":"이 대화의 조작 통로가 닫힘"}}`(`OutcomeKind::ChannelClosed`, `channel-closed.operate`). 앱이 답하기 전에 통로가 끝난 호출(보낸 `operate.request`와 줄을 기다리던 호출)도 같은 결과다: 그 글은 통로가 닫혔다고만 말하고, 앱이 그 조작을 수행했는지는 서버가 모른다(판정 AIC-M의 요청 3의 5). 취소된 호출에는 답하지 않는다. 서버는 다시 붙지 않는다. stdin이 끝나면 서버도 끝난다.
- 에이전트가 진행 중인 `tools/call`을 `notifications/cancelled`(`requestId`)로 취소하면 서버가 그 `operate.request`의 `operate.withdraw`를 보내고, 그 MCP 요청에는 답하지 않는다(MCP의 취소 규칙). 늦게 온 앱의 답은 버린다(`withdrawn.operate`). 이미 답한 요청의 취소와 모르는 id의 취소는 버린다.

### 6.6 오류 코드

| 코드 | 쪽 | 뜻 |
|---|---|---|
| -32602 | MCP, 통로 | `unknown_tool`, `invalid_params` |
| -32601 | MCP, 통로 | `method_not_found` |
| -32600 | MCP | `request_id_limit`: `tools/call`의 id가 JSON으로 256바이트를 넘음(`data.detail`에 원인, 답의 id는 `null`). 앱에 닿지 않는다(6.5절) |
| -32010 | MCP | 초기화 순서 또는 중복(`initialize_incomplete`, `initialize_repeated`, 계약 41과 같다) |
| -32011 | MCP, 통로 | 겹친 객체 키 |
| -32013 | MCP, 통로 | 요청 프레임 한도 |
| -32014 | MCP | 최소 응답도 한도 초과. 이 판의 서버는 답 줄이 `MCP_LINE_BYTES`를 넘으면 곧바로 이것을 id `null`로 쓴다(6.5절) |
| -32020 | MCP | `ticket_unavailable`: 표를 읽지 못함(`data.detail`에 원인) |
| -32021 | MCP | `channel_unavailable`: 파이프에 붙지 못함, 인사 거부(`data.detail`: `ticket_refused`, `protocol_unsupported`, 시스템의 글) |
| -32030 | 통로 | `ticket_refused`: 비밀이 맞지 않음. 앱이 파이프를 닫는다 |
| -32031 | 통로 | `protocol_unsupported`(`data.supported`: `[1]`). 앱이 파이프를 닫는다 |
| -32032 | 통로 | `hello_required`: 인사 전의 요청. 앱이 파이프를 닫는다 |

## 7. 돌려주는 사실의 꼴과 언어

- **언어.** 서버가 쓰는 고정 글(도구 설명, `instructions`, 오류와 결과의 철자)은 영어다. 에이전트에게 쓰는 글이기 때문이다(FX-AI의 사본 첫 줄과 같다). 화면이 보이는 글(「쓸 수 없음(이유)」의 이유, 상태 낱말, 거부 글)은 두 언어의 짝 `{"en": …, "ko": …}`으로 그대로 돌려준다. 화면 언어 하나만 고르지 않는다.
- **낱말.** 상태 낱말은 짝에 그 기록·프로토콜 철자를 더한다: `{"spelling": "passed", "en": "Passed", "ko": "통과"}`. 철자가 없는 낱말(실행 상태 같은 것)은 짝만이다. 이 판이 모르는 철자는 `spelling`에 원문 그대로이고 짝은 「이 버전이 모르는 값 {철자}」다(FB-2).
- 앱이 지은 사실은 프로젝트 안의 파일을 상대 경로로, 외부 자리를 역할 이름으로 표시한다. 프로젝트에서 읽은 제목, 원문 줄, 사용자가 쓴 값은 경로처럼 생긴 글도 원문 그대로 싣는다. 상위 폴더에서 프로젝트 파일을 찾다가 실패한 진단에는 프로젝트 파일이라는 역할과 시스템 원인을 싣는다. 팩 문제의 자리와 시스템 원인은 3.1절을 따른다.
- **글의 자리(판정 J84, 리뷰 FU3 A-F1).** 조작이 짓는 모든 글(성공 사실, `unavailable`과 `could_not_perform`의 이유, 사실 안의 `unreadable`·`not_run`·`reason`, 실행 상태 낱말)이 같은 규칙을 따른다.
  - 프로젝트(3절의 「열린 프로젝트」: 앱이 연 폴더) 아래의 자리는 그 뿌리에서의 상대 경로다(`hbs_workspace::relative_in`: 이름은 대소문자 없이, `\\?\` 접두어는 같은 드라이브로 견주고, `..`가 든 경로는 프로젝트 밖으로 친다).
  - 그 밖의 자리는 역할 이름이다: `실행 기록` / `Run record`(기록 폴더, 그 안의 파일, 입력 사본), `임시 파일` / `Temporary file`(저장이나 내보내기가 남긴 것), `실행 입력` / `Run input`(실행의 시작과 끝이 말하는 입력), `프로젝트 파일` / `Project file`, `프로필 입력` / `Profile input`(층 이유), `DUT 프로필` / `DUT profile`(`list_profiles`), `벤치 입력` / `Bench input`(벤치 점검의 파일), `엔진 프로그램` / `Engine program`(설치의 엔진), `엔진 폴더` / `Engine folder`(엔진을 띄우는 폴더 자신: 띄우기 검증이 싣는 작업 폴더. 설치의 다른 파일과 그 밖의 자리는 그 역할 이름이다. 꾸러미 FU3-FIX-A 2회차, 판정 J89의 N3, J96의 7), `PC 저장소` / `PC store`(이 PC의 저장소: 팩 신뢰 기록, 통전 기록부, 허가. 엔진이 쓴 글이 말한다. 꾸러미 FU3-FIX-E, 판정 J91).
  - 조작이 받은 인자로 고른 파일(연결 이름으로 연 것도)은 받은 인자 그대로다. 핸들의 최종 이름(`\\?\…`, 연결의 대상)은 싣지 않는다.
  - 그대로 두는 것은 운영체제의 글(시스템 원인)뿐이다. 엔진을 쓸 수 없는 까닭의 글은 그 글이 값으로 지닌 자리(엔진의 파일, 띄우기의 오류가 싣는 프로그램과 작업 폴더)를 받아 짓는다. 값으로 지닌 자리는 글 속 철자를 바꿔 끼우지 않는다(판정 J89의 N2, `hbs_station.md`의 `message_with_paths`).
  - **엔진이 쓴 글(판정 J91, 리뷰 FU3 렌즈 A 재검토 R-F1·R-F2).** `hbs.exe`는 제품이다. 그래서 엔진이 짓는 글(시작 거부의 `message`와 두 언어 `words`, 거부 자료의 `detail`, 오류 답의 `message`·`detail`·`reason`, 엔진이 보낸 줄, 전송 고장이 옮긴 바이트)도 앱(호스트)이 지은 글이다(판정 J68). 조작의 글에 실릴 때 위 규칙을 따른다: 열린 프로젝트 안은 상대 경로, 밖은 역할 이름, 고른 파일은 받은 인자(실행 요청의 파일은 작업공간의 이름이므로 그 상대 경로다), 핸들의 최종 이름은 싣지 않는다. 거부의 사실(어떤 입력, 어떤 종류의 실패, 시스템 원인)은 남긴다. 다만 아래 「묻히는 낱말」의 한계가 있다.
    - 엔진의 글은 전송에서 글로만 오고 그 자리를 값으로 싣지 않는다(전송 필드는 그대로다). 그래서 앱은 그 글에서 아래 꼴의 절대 호스트 경로를 찾아 자리로 바꾼다(`hbs_engine_client::engine_words_with_paths`, `hbs_engine_client.md`의 「글 속의 자리」). 값으로 지닌 자리(거부 자료의 `path`, 전송 오류의 경로)는 값으로 짓는다.
      - 찾는 꼴: 그대로 쓴 꼴(`C:\…`, `C:/…`, `\\?\…`, `\\.\…`, `\\server\share\…`)과 따옴표 글의 꼴(값의 `Debug` 꼴이나 JSON 줄의 겹친 역슬래시와 문자 부호). 드라이브 경로는 앞 글자가 ASCII 글자나 숫자가 아닐 때, 공유는 서버 이름이 ASCII 글자나 숫자로 시작할 때 찾는다.
      - 끝: 경로는 Windows 이름이 지닐 수 없는 글자(`"`, `<`, `>`, `|`, `*`, `?`, `:`, 제어 글자), 다른 경로의 시작, 열지 않은 닫는 괄호, 글의 끝 앞에서 끝난다. 끝을 가를 수 없으면(이름 뒤에 쌍점 없이 낱말이 이어짐) 그 낱말까지 자리 하나로 말한다.
      - 찾지 않는 꼴(판정 J94, 리뷰 FU3 렌즈 A 재검토 3회의 E-F1): 앞 글자가 ASCII 글자나 숫자인 드라이브 경로(`x86C:\…`), ASCII 글자나 숫자로 시작하지 않는 서버 이름의 공유, 드라이브 없는 경로(뿌리 상대 `\…`, NT 이름 `\??\…`, 앞이 잘린 꼬리), `Debug` 꼴 이름 안의 짝 없는 대리 부호(`\u{d800}`: 그 앞에서 끝나 뒤가 남는다), 열지 않은 닫는 괄호가 든 폴더 이름(그 괄호 앞에서 끝나 뒤가 남는다), 그대로 쓴 글의 겹친 구분자(드라이브 바로 뒤의 `\\`는 따옴표 글의 꼴로 읽혀 그 뒤가 남는다). 이 꼴은 남는다.
      - 지금 엔진이 그 꼴을 짓지 않는 근거(코드로 확인): 엔진과 그 의존은 경로를 `Path::display()`나 값의 `Debug` 꼴로 쓰고, 그 앞은 글의 시작, 공백, `(`, `"`, `: `다(자리표시자 바로 앞이 글자나 숫자인 글은 없다). 경로는 앱이 보낸 JSON 글(늘 유니코드), `std::path::absolute`(구분자를 하나로 모으고 드라이브를 붙인다), 핸들의 최종 이름(`\\?\C:\…`)에서 오고 NT 이름을 짓지 않는다. 짝 없는 대리 부호는 디스크의 유니코드가 아닌 이름(팩 폴더나 프로젝트 위의 폴더)에서만 올 수 있다. 열지 않은 닫는 괄호와 글자·숫자가 아닌 첫 글자의 서버 이름은 사용자가 지은 폴더와 공유의 이름에서만 온다.
      - 묻히는 낱말(판정 J94, E-F2): 프로젝트 밖의 경로 뒤에 쌍점 없이 실패의 낱말이 이어지면 그 낱말이 역할 이름에 묻힌다. 예: `hbs: <밖의 경로> · profile chain exceeds 8 layers`는 `hbs: 실행 입력`, `<밖의 경로> · Unavailable (input limit): size …`는 `실행 입력: size …`가 된다. 호스트 경로의 조각을 남기지 않는 쪽을 골랐기 때문이다. 이때 그 낱말은 남지 않고, 남는 것은 거부의 종류(`엔진 원문:`·`입력 다이제스트 불일치` 같은 모델의 낱말과 거부 자료), 쌍점 뒤의 글이다. 프로젝트 안의 경로는 상대 경로가 되어 뒤의 낱말이 남는다. 이번에는 고치지 않는다(이어받기 안내 3.4절의 열린 줄).
      - 두 경로 사이의 낱말(리뷰 BB3-FN F12, 판정 J96의 12): 경로 둘이 쌍점 없이 낱말로 이어지면 앞 경로는 다음 경로의 시작까지, 뒤 경로는 글의 끝(이나 다음 끝)까지 자리 하나다. 예: `hbs: <밖의 경로 A> and <밖의 경로 B> are in different projects`에서는 자리 이름 둘(`실행 입력`)만 남고, 사이의 `and`와 뒤의 `are in different projects`(까닭)가 남지 않는다. 앞의 「묻히는 낱말」과 같은 뿌리다(판정 J94의 E-F2). 경로의 조각이 새지 않는 성질은 지켜진다. 이번에도 고치지 않는다.
    - 엔진의 글이 말하는 자리의 역할: 실행의 끝과 시작 거부(`could_not_perform`, `get_run`·`get_state`의 실행 상태 낱말)는 그 실행의 기록 폴더 아래 `실행 기록`, 이 PC의 저장소 아래 `PC 저장소`, 설치의 엔진 `엔진 프로그램`과 그 폴더 `엔진 폴더`, 그 밖 `실행 입력`이다(`hbstudio.md`의 `HostPlaces`). 벤치 요청의 고장과 `bench_preflight`의 문제 행(채널의 세부)은 그 밖이 `벤치 입력`이다. 실행 패널이 조작의 시작에 알리는 실패(제어 통로의 끝, 클라이언트 오류)는 안이 상대 경로, 밖이 `실행 입력`이다(`hbs_view_run.md`). 엔진을 쓸 수 없는 까닭(시작의 오류 답 포함)은 `engine_place`다. 그 글이 싣는 자리는 엔진 파일과 그 작업 폴더뿐이다(코드로 확인, 판정 J96의 7: `EngineUnavailable`의 `Missing`과 `SpawnFailed`, `SpawnFailed`의 오류는 띄우기의 `ClientError::Launch`이고 그 자리는 띄운 프로그램과 작업 폴더다). 그 밖의 자리가 그 글에서 찾아지면 `엔진 폴더`가 아니라 부른 쪽의 역할 이름이다(실행은 `실행 입력`, 벤치 요청은 `벤치 입력`).
    - 사람의 화면에 보이는 글과 기록의 바이트는 바꾸지 않는다: 화면은 엔진의 글을 쓴 그대로 보인다. 바꾸는 것은 조작이 짓는 글뿐이다. 엔진이 쓰는 글과 전송 필드, 기록 판도 그대로다.
    - 앞 판(꾸러미 FU3-FIX-A)의 「시스템의 글(운영체제의 글, 엔진이 쓴 글)은 그대로다」는 이 판정으로 바뀌었다.
  - 실행 패널이 조작의 시작에 알리는 실패(`OperationStep::Failed`)도 그렇다. 화면은 같은 실패를 자리의 경로로 보인다(`hbs_view_run.md`의 「조작의 시작」).
- 쪽의 첫 기록이나 테스트 하나가 줄 한도를 넘으면 그 하나를 단독으로 보내고 `truncated: true`로 표시한다. 긴 글은 문자 경계에서 줄이고 끝에 …를 붙인다. 줄인 목록은 원래 개수를 `<필드>_count`로 알린다. 전체 기록·테스트 수를 유지하며 다음 쪽은 반환한 항목 뒤에서 시작한다.
- **글의 목록.** 3절이 늘 있는 멤버에 "글"을 적은 목록(`get_diagnostics`의 `not_run`, `list_packs`의 `problems`)은 두 언어 짝의 목록이고, 없으면 빈 목록이다.
- **모르는 것.** 모르는 값은 0, `false`, 빈 글, 통과로 채우지 않는다. 표가 `null`을 적은 자리(없음이 뜻인 자리)만 `null`이다. 그 밖의 모르는 값은 `{"unavailable": 글}`(쓸 수 없음) 또는 `{"unknown": 글}`(알 수 없음)이다.
- **시각.** 시각과 길이에는 시계 이름이 붙는다(`clock`: `engine`, `virtual`, `adapter`, `device`). 벽시계 UTC는 기록의 시작 시각(`started_utc`)뿐이다(ux 3절).
- **단계와 원천.** 실행과 기록의 사실에는 단계 낱말(`stage`: `시뮬레이션 실행` / `벤치 실행`)과 역할의 원천이 붙는다. 시뮬레이션 통과를 벤치 통과로 말하지 않는다.
- **가림.** 벤치 파일의 주소, 시리얼, 장비 신원, 배선, 호스트 이름은 어떤 사실에도 싣지 않는다(설계 9장, AST-8과 같은 규칙). 탐색이 찾은 것도 그렇다(`bench_discover`는 수만 돌려준다). 앱이 지은 글에 프로젝트 밖의 절대 경로를 싣지 않는다(3절의 경로). 엔진이 쓴 글도 앱이 지은 글이다(위 「엔진이 쓴 글」, 판정 J91).
- **크기.** 결과는 두 줄에 실린다: 앱의 답 줄(통로, 6.3절의 `CHANNEL_LINE_BYTES`, id는 가장 긴 `op:<n>`으로 잰다)과 서버의 MCP 답 줄(결과 글을 이스케이프해 실은 줄, 6.5절의 `MCP_LINE_BYTES`, id의 몫은 `MCP_ID_BYTES`로 잰다). 둘 가운데 하나라도 한도를 넘으면 목록을 앞에서부터 든 만큼으로 줄이고 그것을 말한다. 자르고 아무 말 없이 두지 않는다(판정 AIC-W 수정 회차 1의 W3, W4).
  - 쪽으로 주는 결과(`offset`·`next_offset`이 있는 `list_records`, `get_record`)는 더 짧은 쪽과 그 `next_offset`(빠진 첫 항목)으로 말한다. 첫 항목 자체를 줄인 단독 쪽에는 `truncated: true`가 붙는다.
  - 쪽이 없는 결과(`list_tests`, `get_diagnostics`)는 `truncated`가 참이다. `list_tests`는 테스트 하나를 한 항목으로, 테스트가 없는 파일과 읽지 못한 파일을 한 항목으로 센다(파일의 차례대로, 자른 자리의 파일은 앞의 테스트만).
  - 줄일 목록이 없는 결과가 넘거나, 항목이 하나도 없는 목록도 넘으면 그 결과를 쓰지 않는다(`hbs_wire::operate::performed`의 `LineTooLong`). 조립은 그 카드를 `수행하지 못함`으로 끝내고 `could_not_perform`으로 답한다. 이유는 `결과가 줄 한도를 넘음 ({n}바이트)` / `The result exceeds the line bound ({n} bytes)`이고 `{n}`은 `LineTooLong`의 바이트 수다(AIC-P 회차 2의 P4). 줄일 목록이 있는 결과는 쪽 줄임이 맞추므로 이 갈래는 줄일 목록이 없는 조회(`get_plan` 같은 것)에서만 난다. 바꿈·실행·벤치·안전 쪽의 사실은 받은 인자(경로, 이름)와 닫힌 철자, 낱말, 수 몇 개라 크기가 인자로 정해진다. 그 인자는 `MCP_LINE_BYTES` 안의 MCP 줄로 왔으므로, 인자 자체가 줄 한도에 가까울 때(답의 글 안에서 두 번 이스케이프되는 역슬래시가 많은 절대 경로)만 이 갈래에 닿고, 그때도 같은 `could_not_perform`이다. `ux.md`의 자리는 3절의 「AI 조작의 이유 글」이다(문서 꾸러미 AIC-DOC가 옮겼다).

## 8. 기록에서 시작한 쪽

- **시작 요청.** AI 조작이 시작하는 실행(`run.start`, 디버그 시작의 안쪽 `start`)만 선택 멤버 `requested_by`를 싣는다: `{"by":"agent","agent":"claude" | "codex" | "copilot","approval":"asked" | "kind_allowed" | "without_approval"}`. 멤버는 시작 몸의 맨 뒤다(`hbs_wire.md`의 「AI 조작: 시작한 쪽」). 사람의 시작은 지금처럼 멤버가 없다: 앞의 손 대화록과 그 바이트가 그대로다.
- **기록 머리.** 엔진은 받은 그대로 기록 머리의 선택 멤버 `started_by`에 적는다. 명령줄 `hbs run`과 `requested_by`가 없는 시작은 멤버를 쓰지 않는다. 판 4의 자라는 규칙이고 `RECORD_VERSION`은 4 그대로다(`hbs_record.md`의 「시작한 쪽」).
- **원천과 뜻.** 그 값은 제어 쪽(앱)이 알린 것이다. 엔진은 확인하지 않는다. 앱과 엔진은 한 설치의 같은 판이므로(`hbstudio.md`의 엔진 자리), 멤버가 없는 기록은 이 앱의 AI 조작이 시작하지 않은 실행이다: 사람의 시작, 명령줄, 이 판 앞의 기록. 이 판 앞에는 AI 조작이 없었다. 그래서 없음은 "모름"이 아니다. 다만 그 가운데 어느 것인지(사람인지 명령줄인지)는 기록이 말하지 않는다.
- **결과 화면.** 결과 보기와 이력은 멤버가 있으면 `시작 · AI 에이전트 · <이름> · <승인 낱말>`을 보인다. 없으면 그 줄이 없다: 사람이라고도 명령줄이라고도 짓지 않는다(`hbs_view_results.md`).
- **조작 결과.** `get_run`, `list_records`, `get_record`의 `started_by`는 멤버가 있으면 같은 값 `{"by":"agent","agent","approval"}`이고, 없으면 `null`(AI 조작이 시작하지 않음)이다. 모르는 철자의 멤버는 `{"unrecognized": <멤버의 원문>}`이다.
- 내보내기(JUnit, CSV, 줄 단위 CSV)의 바이트는 그대로다. 시작한 쪽은 싣지 않는다.
- 실행 중의 AI 조작(정지, 디버그 조작)은 대화의 카드에 남고, 기록에는 엔진이 적는 지금의 줄(정지, 디버그) 그대로다. 그 조작을 누가 시켰는지는 기록에 없다. 벤치 실행 확인의 답(`confirmed_by_person`)도 기록에 없고 카드와 결과에만 있다.

## 9. 기준 대화록

`fixtures/s10/control/`의 손 기준이다. 시험 대상 코덱이 뱉은 것을 쓰지 않는다(TS-16).

- **꼴 `hbs-operate 1`.** 1줄은 `hbs-operate 1 <설명>`이다. 그다음 한 줄에 하나:
  - `a> ` + 에이전트가 서버의 stdin에 쓴 MCP 줄, `a< ` + 서버가 stdout에 쓴 MCP 줄,
  - `p> ` + 서버(또는 다른 손님)가 파이프에 쓴 줄, `p< ` + 앱이 파이프에 쓴 줄,
  - `! ` + 그 순간 앱 쪽의 사건이나 상태(메시지가 아니다): `! card <번호> <상태>[ · <승인>]`(카드의 상태와 승인, 4.1절의 두 축의 한국어 낱말), `! person <동작>`(사람이 누른 것), `! turn <사건>`, `! dialog <창>`, `! wizard <사건>`, `! review <사건>`, `! allowed <동작 또는 none>`(늘 허용 목록), `! setting 11 on`, `! bench <벤치> <낱말>`, `! engine <사건>`(조립이 엔진에 보낸 것과 받은 것, 바이트는 [`agent-start.transcript`](../../fixtures/s10/control/agent-start.transcript)), `! channel <사건>`, `! conversation <줄>`.
  - `# `로 시작하는 줄은 설명이다.
- **카드 줄.** 카드는 지나는 상태를 모두 차례로 적는다: `가용성 확인 중`에서 시작하거나(곧바로 거부된 카드는 그 끝 하나), 끝 상태 하나로 끝난다. 끝 줄 바로 다음의 `p<` 줄이 그 카드의 답이고 같은 결과, 같은 이유(그 한국어), 같은 승인을 말한다. 골격의 `CardState` 갈래와 낱말이 하나씩 맞는다(4.1절).
- `a`와 `p` 줄의 내용은 그 차례 그대로의 바이트다. 버전과 다이제스트, 실행 id 자리와 시스템의 글(`data.detail`)은 `*`이다(엔진 대화록의 가림과 같다).
- 파일과 그것이 보는 쪽(서버: 계획의 꾸러미 M, 앱 쪽 끝과 모델: A, 조립: P):

| 파일 | 담는 경우 | 보는 쪽 |
|---|---|---|
| `ticket.json` | 표(6.2절) | M, A |
| `look.operate` | 인사, 악수, `tools/list`(도구 35개), 조회(`get_state`): `가용성 확인 중`, `수행 중`, `수행함`, 승인 `none` | M, A, P |
| `allowed-simulation.operate` | 승인된 시뮬레이션 실행: `허용 기다림`, 사람의 [허용], `수행 중 · 허용됨`, 엔진의 시작, `수행함 · 허용됨`(`approval: asked`) | M, A, P |
| `refused.operate` | 거부된 조작: `save_document`가 `허용 기다림`에서 사람의 [거부]로 `거부됨(사람)` | M, A, P |
| `unavailable.operate` | 「쓸 수 없음(이유)」: 사람의 실행이 도는 동안의 `start_simulation`이 카드를 두고 승인을 묻지 않고 `쓸 수 없음(다른 실행이 진행 중임)`(실행 패널의 이유). 대화 폴더 안의 경로(`대화 폴더 안의 경로 {path}`), 최근 폴더가 아닌 폴더(`최근 폴더가 아님 {path}`). 꼴이 틀린 인자(`-32602 invalid_params`)와 표 밖의 이름(`arm_bench`, 사람만인 `install_pack`의 `unknown_tool`)은 앱에 닿지 않는다 | M, A, P |
| `bench-arming.operate` | 무장되지 않은 벤치의 벤치 실행: [허용] 뒤 `무장 확인 기다림 · 허용됨`. 사람의 취소로 `수행하지 못함(무장 확인 취소)`, 다음 카드는 사람의 [무장] 뒤 시작(`arming: armed_by_person`) | M, A, P |
| `bench-armed.operate` | 사람이 무장한 세션, 설정 11 켜짐: 카드는 기다리지 않아도 실행마다 `벤치 실행 확인 기다림 · 승인 없이 진행`. 사람의 [시작]으로 시작(`arming: confirmed_by_person`), 다음 카드는 [취소]로 `수행하지 못함(벤치 실행 확인 취소)` | M, A, P |
| `without-approval.operate` | 설정 11이 켜진 진행: 카드가 기다리지 않고 `수행 중 · 승인 없이 진행`, 시작(`approval: without_approval`). 같은 대화의 안전 쪽 `stop_run`은 설정과 상관없이 승인이 없음(`none`) | M, A, P |
| `kind-allowed.operate` | [이 대화에서 늘 허용]: 다음 같은 동작은 기다리지 않음(`늘 허용(이 대화)`), 사람이 목록에서 거두면 그다음은 다시 `허용 기다림` | M, A, P |
| `turn-cancel.operate` | 턴 취소: `허용 기다림`인 조작이 `거부됨(턴 취소)`, 같은 턴의 다음 조작도 `turn_cancelled`, 턴 밖의 조작은 `no_turn` | M, A, P |
| `withdrawn.operate` | 철회: `허용 기다림`인 카드에 `notifications/cancelled`, `operate.withdraw`, `철회됨`과 `withdrawn`. 수행 중인 카드는 끝까지 가고 앱은 답하며, 서버는 두 취소된 요청에 답하지 않는다 | M, A |
| `busy.operate` | 한 번에 하나: 앞 조작이 끝나기 전에 온 둘째 요청이 곧바로 `거부됨(앞 조작이 끝나지 않음)`(`busy`), 앞 조작은 그대로 간다. 요청을 하나씩 옮기지 않는 손님의 경우다 | A |
| `channel-closed.operate` | 대화의 끝: 기다리던 카드가 `거부됨(대화 닫힘)`, 파이프가 닫힌 뒤의 `tools/call`에 서버가 지은 `channel_closed` | M, A, P |
| `new-project.operate` | 새 프로젝트 마법사: `마법사 기다림 · 허용됨`, 사람이 닫으면 `수행하지 못함(마법사를 닫음)`, 사람이 만들면 `수행함`(`project`, `profile`) | M, A, P |
| `import-proposal.operate` | 가져오기는 제안: 변환한 `.hbt`가 변경 검토의 새 파일 제안(`review: proposed`)이고 파일이 없으므로 그 경로의 실행은 `쓸 수 없음(프로젝트에 없는 파일 {path})` | M, A, P |
| `ticket-refused.operate` | 인증: 비밀이 틀린 인사의 `-32030`, 악수의 `-32021`(`ticket_refused`) | M, A |
| `ticket-unavailable.operate` | 표를 읽지 못한 서버: 악수의 `-32020`(`data.detail`은 `*`), 그 뒤 요청의 `-32010 initialize_incomplete`. 파이프 줄이 없다 | M |
| `protocol-unsupported.operate` | 비밀이 맞고 판 2를 말하는 손님: `-32031`과 `data.supported`, 파이프 닫힘 | A |
| `hello-required.operate` | 인사 전에 요청한 손님: `-32032`, 파이프 닫힘 | A |
| `agent-start.transcript` | `hbs-transcript 1 control`: AI가 시작한 시뮬레이션 실행의 엔진 대화록(`run.start`의 `requested_by`) | R, P |
| `agent-started.run.jsonl` | 머리에 `started_by`가 든 판 4 기록(`fixtures/s9/operator/answered.run.jsonl`의 머리에 멤버 하나를 손으로 더했다) | R |

- 시험: 이 크레이트의 `tests/control_mcp.rs`가 손 기준의 꼴을 본다:
  - `every_operate_reference_is_json_rpc_in_order`: 형식 줄, LF만, 줄 머리 다섯, 줄마다 JSON-RPC 2.0, 답마다 같은 통로의 열린 요청 하나, 남은 요청 없음. 에이전트가 취소한 MCP 요청은 답이 없어야 하고, 철회는 앱이 아직 답하지 않은 파이프 요청을 가리킨다.
  - `the_tools_listed_are_the_operation_table_in_its_order`: `tools/list`의 이름과 설명이 `OPERATIONS`의 차례와 같고 스키마가 닫힘.
  - `a_tool_results_text_is_the_apps_result_as_sent`: 도구 결과의 글이 그 호출이 된 파이프 요청의 앱 `result` 바이트와 같고 `isError`가 `performed`가 아닐 때만. 파이프 요청이 되지 않은 호출의 결과는 서버가 지은 `channel_closed`와 그 두 언어의 이유뿐.
  - `every_card_line_reads_one_way_and_says_what_the_app_answers`: `! card` 줄이 두 축의 낱말이고, 카드의 번호와 차례, 승인이 바뀌지 않음, 끝 뒤에 줄이 없음, 끝과 다음 `p<` 답이 같은 결과·이유·승인을 말함.
  - `the_ticket_is_a_version_a_pipe_name_and_a_secret`: 표의 꼴, 인사의 비밀이 표의 것(`ticket-refused` 말고). 인사가 없는 파일은 `ticket-unavailable`과 `hello-required` 둘뿐.
  - `the_agent_started_record_and_start_carry_one_started_by`: 기록의 본문이 원천 기록과 같고 머리에 멤버 하나만 더하고, 시작의 마지막 멤버가 같은 값.
- 시험(구현 꾸러미 AIC-W): `hbs_wire`의 `tests/operate/`가 코덱을 이 대화록으로 본다. 표의 읽기와 쓰기, 모든 `p>` 줄의 읽기와 같은 바이트의 쓰기, 손 값으로 쓴 앱의 답과 모든 `p<` 줄의 서버 쪽 읽기(결과 다섯, 거부의 `by` 다섯, -32030, -32031, -32032), `look.operate`의 도구 목록과 악수, 모든 `tools/call`이 손 기준의 요청이나 오류(`unknown_tool`, `invalid_params`)가 됨, 모든 도구 결과의 글이 앱의 결과 바이트이고 `channel_closed`가 서버의 것임, 수행한 답 열하나의 사실을 손 입력으로 지음, `get_run`의 손 사례(판정 여럿, 하나, 기록 없음, 실행 없음), 줄 한도의 쪽 줄임(통로 줄과 이스케이프 뒤의 MCP 답 줄), 256바이트와 257바이트의 MCP id(`hbs_wire.md`의 「AI 조작」).
- 시험(구현 꾸러미 AIC-M): 이 크레이트의 `tests/control_mcp.rs`의 `server`와 `host`, 소스 안 시험 `host::tests`.
  - `server::the_server_writes_the_references_bytes_to_a_raw_app_end`: 한도 있는 감독기 아래 실제 `hbs_control_mcp.exe`를 띄우고, 시험이 에이전트(stdin, stdout)와 시험이 만든 날 파이프의 앱 몫을 하며 `a>`·`p<` 줄을 준다. 위 표에서 M인 열다섯 파일과 이 크레이트의 손 기준 셋(`tests/data/`: `queue.operate` 앞 호출의 답 전에 온 호출이 차례대로 기다림과 기다리는 호출의 취소, `id-bound.operate` 256바이트와 257바이트의 MCP id, `too-long.operate` MCP 줄이 한도를 넘는 답의 -32014)에서 서버의 `a<`·`p>` 줄이 바이트로 같다(`"*"`는 판과 시스템의 글). 서버는 입력의 끝에서 0으로 끝나고, 그때 파이프에 더 쓴 것이 없고, 앱이 닫은 뒤 같은 이름의 새 인스턴스에 다시 붙지 않는다.
  - `server::the_server_and_the_host_channel_play_the_references`: 같은 열여덟 파일을 `host::Channel`을 앱 쪽 끝으로 돌린다. 사건(요청, 철회)을 코덱으로 쓴 줄이 손 기준의 `p>` 줄이고, `p<` 줄의 답을 `reply`로 주면 에이전트가 손 기준의 `a<` 줄을 받고, `ticket-refused`는 `Ended(TicketRefused)`, 서버의 입력이 끝나면 `Ended(Closed)`다.
  - `server::the_arguments_are_one_ticket_pair`, `server::the_ticket_file_is_read_once_and_strictly`, `server::the_long_result_fits_the_channel_line_and_not_the_mcp_line`.
  - `host::*`: 시험이 파이프의 손님이 되어 손 기준의 `p>` 줄(표의 비밀을 채널의 것으로 바꿈)을 쓰고 앱 쪽 끝의 `p<` 줄을 바이트로 읽는다. 인사와 요청, 답, 철회, 손님의 끝. 첫 메시지의 거부 셋(`ticket-refused`, `hello-required`, `protocol-unsupported`)과 읽지 못한 첫 줄의 -32032(`"id":null`), 거부 뒤 닫힌 파이프와 다시 붙지 못함. 인사 뒤 계약 밖의 줄이 그 줄의 발췌로 `Ended(Protocol)`이고 파이프가 닫힘. 둘째 손님의 `ERROR_PIPE_BUSY`. 파이프의 DACL이 이 사용자 SID를 허용하는 항목 하나이고, 인스턴스 하나, 바이트 파이프, `PIPE_REJECT_REMOTE_CLIENTS`(`GetNamedPipeInfo`가 보인다). `close`가 파이프와 기다리던 future를 끝냄. 코덱이 쓰지 않는 결과의 `Unwritable`.
  - `host::tests`: 다른 프로그램이 먼저 만든 같은 이름의 파이프에 붙지 않음(`FILE_FLAG_FIRST_PIPE_INSTANCE`), 임의 값의 꼴, 비밀의 비교.
- 시험(구현 꾸러미 AIC-A): `hbs_assist`의 소스 안 시험 `operate::tests`와 통합 시험 `tests/operate.rs`, `hbs_agent`의 `tests/session/control.rs`와 소스 안 시험 `conversation::tests`.
  - `operate::tests::the_references_give_their_card_states_and_answers`: 위 표에서 A인 파일 가운데 모델이 보는 열넷(`look`, `allowed-simulation`, `refused`, `unavailable`, `bench-arming`, `bench-armed`, `without-approval`, `kind-allowed`, `turn-cancel`, `withdrawn`, `busy`, `channel-closed`, `new-project`, `import-proposal`)의 `p>` 줄을 통로의 사건으로 모델에 주고, `! person`·`! turn`·`! setting` 줄을 사람의 몫으로, 모델이 옮기지 않는 `! card` 줄의 옮김을 조립의 몫(`card_available`, `card_waits`, `card_resumes`, `finish_operation`, 결과는 다음 `p<` 줄)으로 한다. 카드마다 `! card` 줄의 상태·승인 차례가 같고, 모델이 통로에 넘긴 답이 `p<` 줄과 바이트로 같고 그 차례에 하나씩이며, `Perform`은 수행 중이 된 카드마다 하나다.
  - `operate::tests`의 나머지: 턴 취소(가용성 확인 중·허용 기다림·네 기다림의 카드와 그 턴의 다음 요청, `Ended`, 수행 중인 카드는 그대로, 턴 끝 뒤의 `no_turn`), 대화의 끝(`conversation_closed`, `Ended`, 통로의 끝, 늘 허용을 잊음), 철회(가용성 확인 중·허용 기다림만, 이미 답한 요청의 철회는 아무것도 하지 않음, 거부와 철회는 `Perform`이 없음), 설정 11과 늘 허용(동작 하나, 대화 하나, 거두기), 상태 밖의 호출의 거부, 카드 한도, 앞 통로의 사건 버림.
  - `tests/operate.rs`: 실제 `host::Channel`과 시험이 맡은 파이프 손님. `look`의 인사(채널의 비밀)와 조회 하나가 파이프에서 카드로, 답이 파이프로 손 기준의 바이트로 간다. `ticket-refused`, `protocol-unsupported`, `hello-required`의 첫 메시지가 손 기준의 바이트로 거부되고 파이프가 닫히며 모델의 통로가 `Ended(TicketRefused)`·`Ended(Protocol(<이름>))`다. `busy`의 두 답이 파이프에 그 차례로 간다. 파이프 버퍼보다 긴 답이 아무도 읽지 않는 동안 `finish_operation`과 대화의 닫기로 받아지고, 서버가 읽으면 줄이 온전히 오고 그 뒤에 파이프가 닫힌다(이 마지막 시험은 꾸러미 AIC-CLOSE가 닫기가 그 답을 기다리지 않는 시험으로 바꿨다).
  - 수정 회차 1: `operate::tests`의 턴의 끝과 통로의 끝(A3), 새 파일의 제안(A2: 분석 전·분석의 셋·거부 셋·수명), `hbs_view_review`의 `a_new_file_row_and_its_source_are_in_each_language`, `hbstudio`의 `tests/aic_a`(`import-proposal.operate`의 차례에서 실제 파이프와 실제 분석으로: 새 파일 행과 출처 줄이 그려짐, 분석 전 수락할 수 없음, 전원 넣는 파일은 개별 확인과 "모두 수락"에서 빠짐, 있는 대상의 거부, "모두 수락"의 새 쓰기와 탭, 확인 없는 수락의 거부, 그새 생긴 파일 위의 거부와 그 바이트, 확인한 수락의 쓰기와 다음 실행의 확인 줄, 거절은 쓰지 않음).
  - `hbs_agent`: `session::control::the_operation_server_follows_the_knowledge_server_and_its_ticket_goes_with_the_close`(재생 상대의 일지에서 `session/new`의 서버 둘, 표의 자리와 바이트, 회수한 닫기 뒤 표가 없음), `session::control::a_missing_server_or_an_unwritable_ticket_starts_no_agent`(`ControlFailure::Executable`과 `Ticket`, 에이전트를 띄우지 않음, 있는 파일을 덮지 않음), `conversation::tests::a_ticket_is_removed_only_after_the_agent_was_reaped`(회수하지 못하면 표가 남음).
- 시험(구현 꾸러미 AIC-M2): 이 크레이트의 손 기준은 `tests/data/`의 여섯(`queue`, `id-bound`, `too-long`, `initialize-first`, `initialize-first-closed`, `initialize-first-refused`)이다. 새 시험은 다섯이다: `server::an_initialize_before_the_greetings_answer_waits_for_it`(뒤의 셋으로 `initialize`가 인사의 답보다 먼저 온 세 길), `host::tests::a_reply_after_the_server_has_gone_is_the_channels_end`, `host::a_reply_before_any_guest_is_the_systems_failure`, 그리고 파이프의 끝인 쓰기 실패(109·232·233)가 `Ended(Closed)`임을 보는 둘(`AIC-M2` 보고).
- 시험(꾸러미 AIC-CLOSE, 채널을 가져가지 않는 닫기): 이 크레이트의 `tests/control_mcp.rs`의 `host`와 소스 안 시험 `host::tests`, 그리고 `hbs_assist`의 시험.
  - `host::a_closer_ends_a_reply_the_guest_does_not_read`: 인사 뒤 더 읽지 않는 손님에게 파이프 버퍼보다 긴 답을 쓰는 `reply`가 시작된 것을 손님의 0바이트 읽기(바이트를 가져가지 않음)로 보고, 닫는 이가 닫으면 그 `reply`가 `Ended(Closed)`이고 사건이 `Ended(Closed)`로 끝난다. 손님의 끝은 그동안 열려 있고, 그 뒤 손님은 온전한 줄 없이 파이프의 끝(소유자의 `close` 전)을 읽는다.
  - `host::a_closed_channel_writes_no_reply_and_closes_once`: 닫은 뒤의 `reply`와 `reply_without_waiting`이 줄 없이 `Ended(Closed)`, `Ended` 하나, 두 번 닫기(복사본)와 `close` 뒤의 닫기와 닫은 뒤의 `Drop`에 오류가 없음, 손님 없는 채널의 닫기. 소스 안 시험 `host::tests::a_channel_whose_events_ended_writes_nothing_while_its_pipe_is_open`이 파이프가 아직 열린 동안에도 끝난 채널이 아무것도 쓰지 않음을 본다.
  - 소스 안 시험 `host::tests::a_closer_ends_a_waiting_write_before_it_returns`(꾸러미 LOAD-11): 파이프 버퍼보다 긴 줄의 쓰기가 아무도 알리지 않는 사건을 기다리게 해서, 닫기의 멈춤에 아직 반응하지 않은 쓰는 스레드를 시험 내내 그대로 둔다. 쓰기가 시작된 뒤(손님의 0바이트 읽기) 닫는 이가 닫고, 그다음에야 손님이 파이프의 끝까지 읽는다: LF가 없고, 쓰기는 멈춤으로 끝나며, 사건은 `Ended(Closed)`로 끝난다. 멈춤을 쓰는 스레드에 알리기만 하는 닫기(그 스레드가 돌 때까지 손님이 온전한 줄을 읽음)를 잡는다.
  - `host::an_answer_that_does_not_wait_is_written_only_when_the_pipe_takes_it`: 읽지 않는 손님에게 파이프가 받는 답은 온전히 가고 채널이 이어 가며, 버퍼보다 긴 답은 기다리지 않고 `Ended(Closed)`이고 채널이 닫힌다.
  - `hbs_assist`의 소스 안 시험 `operate::link::tests`(다섯)와 `tests/operate.rs`의 `a_long_answer_the_server_does_not_read_ends_with_the_close`(`hbs_assist.md`의 「AI 조작」).
- 시험(구현 꾸러미 AIC-P): `hbstudio`의 `tests/aic_p`가 창 없는 앱, 대화의 실제 파이프, 시험이 띄운 실제 `hbs_control_mcp.exe`(시험이 에이전트 몫)로 손 기준을 돈다. 엔진은 설치한 것이나 손 대화록의 재생 상대다.
  - `look::the_state_is_what_the_screen_shows`: `look.operate`의 악수, 도구 목록, `get_state`의 답이 손 바이트.
  - `paths::unavailable_operations_say_the_reason_of_their_command_and_of_their_paths`: 대화 폴더 안의 절대 경로와 디렉터리 링크(`symlink_dir`, 연결점 자체는 아님)를 거친 프로젝트 경로, 최근 폴더가 아닌 폴더, `..`, 있는 대상 위의 내보내기, `import-proposal.operate`(제안, 파일 없음, 그 경로의 실행은 `프로젝트에 없는 파일`), 조작이 시작한 실행이 도는 동안의 시작(`다른 실행이 진행 중임`), 첫 정지.
  - `runs::an_allowed_run_starts_on_the_panels_path_and_says_who_started_it`: `allowed-simulation.operate`(사람의 [허용] 전에 엔진에 아무것도 가지 않음, 엔진이 받은 시작 줄이 `agent-start.transcript`의 것, 실행 패널의 `시작 · AI 에이전트 · Claude · 허용됨`).
  - `runs::without_approval_the_run_proceeds_and_the_stop_is_the_first`: `without-approval.operate`.
  - `cards::the_persons_answers_and_revoke_reach_the_model`: `refused.operate`(파일을 쓰지 않음), `kind-allowed.operate`(대화 패널의 답과 [거두기]가 모델의 각 메서드로 감).
  - `cards::a_cancelled_turn_refuses_its_operations`: `turn-cancel.operate`.
  - `cards::a_withdrawn_call_ends_its_waiting_card`: `withdrawn.operate`의 앞 카드(허용 기다림의 철회, 시작 없음, 철회한 호출에 서버의 답 없음). 수행 중인 카드의 철회는 앱이 저장을 먼저 끝내 차례를 정할 수 없어 여기서 돌지 않는다(모델의 `operate::tests`가 본다).
  - `cards::closing_the_conversation_refuses_its_card_and_closes_the_channel`: `channel-closed.operate`(대화 패널의 닫기).
  - 시험이 스스로 쓰는 줄(기준 줄의 번호를 바꾼 것, scratch 경로의 호출)과 재생 대본은 `tests/aic_p`의 손 데이터(`lines.txt`, `*.script`)이고, `the_renumbered_lines_are_the_references`가 번호 밖은 기준 줄과 같음을 본다.
  - `wizard::the_wizard_opens_with_its_first_fields_and_its_close_does_not_perform`: `new-project.operate`(1단계, 칸 셋, 닫으면 `마법사를 닫음`, 사람이 단계를 지나 [만들기]를 누르면 `수행함`과 `project`·`profile`).
  - 회차 3: `bench::an_unarmed_bench_run_waits_for_the_persons_arming`(`bench-arming.operate`: [허용] 뒤 무장 대화상자, 취소는 `무장 확인 취소`와 무장·시작 없음, 사람의 [무장] 뒤에만 시작), `bench::an_armed_bench_run_waits_for_the_persons_confirmation`(`bench-armed.operate`: 설정 11이 켜진 무장된 세션에서도 벤치 실행 확인과 그 행 다섯, [시작] 전 시작 없음, [취소]는 `벤치 실행 확인 취소`, 확인을 기다리는 동안의 턴 취소는 창을 닫고 시작 없음), `runs::a_persons_start_meanwhile_makes_the_allowed_start_unavailable`(허용 뒤 다시 묻기의 `다른 실행이 진행 중임`), `runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval`(수락한 전원 넣는 줄이 있으면 설정 11이 켜져도 `실행 전 확인 기다림`, 사람의 답 없이 시작 없음), `runs`의 `get_run`의 `started_by`(기록 없는 AI 실행, `hbs_runs::StartedByRecord`), `same::the_operations_give_their_commands_reasons`와 `paths`의 실행 중 고름(조작과 명령의 이유가 같음), `same::the_operations_change_the_screen_as_the_commands_do`(`open_document`, `choose_dut`, `open_folder`, `list_records`), `same::a_discovery_answers_only_how_many_it_found`(`bench_discover`의 수만), `look`의 그려진 `수행함` 카드와 `an_invalid_setting_11_is_in_the_status_bar_and_is_off`. 벤치 세션의 재생 대본은 `tests/aic_p/bench-arming.script`, `bench-armed.script`, `discover.script`(손 값)다.
  - 수정 회차(별도 검토 뒤): `bench::a_simulation_operation_never_starts_on_the_bench`(F3, 그 사이 사람이 벤치를 무장하고 대상을 바꾸면 `쓸 수 없음(대상 · 벤치 실행)`과 엔진에 시작 없음), `runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval`(F1, 패널에 그려진 실행 전 확인의 [취소]와 [확인하고 실행]), `bench::an_arming_the_persons_button_refuses_opens_no_dialog`(F4), `bench::an_arming_that_fails_is_not_told_as_a_cancel`(F7), `same::unavailable_arguments_end_before_any_approval`(F6, F12, C4), `same::a_recorded_run_is_listed_with_its_exit_and_completeness`(F2), 조립 소스 안의 `operate::paths::tests::remote_and_device_paths_are_refused_without_resolving`(C1)와 `a_failure_names_the_argument_and_the_systems_text`(F10).
  - 조립의 소스 안 시험: `operate::tests::no_operation_is_a_persons_answer`(표에 사람만의 동작이 없음), `every_path_argument_is_checked_with_its_kind`, `operate::paths::tests`, `operate::look::tests`.
- 시험(계약 변경 꾸러미 AIC-F): `hbstudio`의 `tests/aic_f`가 AIC-P의 창 없는 앱과 실제 서버로 돈다(손 줄 `lines.txt`, 손 재생 대본 `*.script`).
  - `facts::the_tabs_outside_the_project_are_counted_not_named`(`documents_outside`), `the_tests_are_the_explorers_rows_with_their_lines`, `the_diagnostics_are_the_problems_panels_rows`(열린 문서와 프로젝트 검사), `the_plan_is_the_one_the_steps_view_derives`(줄 한도를 넘는 계획의 `결과가 줄 한도를 넘음` 포함), `an_export_is_the_records_and_never_over_a_file`, `a_held_debug_run_gives_its_halt_and_its_verdicts_spelling`(중단점의 `halt`, `debug_control`의 계속, 판정 철자), `a_running_debug_run_is_paused_as_f6_pauses_it`, `a_replay_opens_on_the_panel_with_its_freshness`.
  - `same::without_a_folder_the_operations_give_their_commands_reasons`, `in_the_project_the_operations_give_their_commands_reasons`, `without_packs_the_operations_give_their_commands_reasons`, `a_saved_document_is_saved_on_the_screen`, `an_unreadable_record_is_listed_with_its_reason`.
  - `bench::a_connect_whose_files_cannot_be_read_ends_with_the_notices_words`, `a_cancelled_connection_review_ends_the_connect`, `a_refused_close_ends_with_the_stations_words`(연결된 벤치의 `bench_discover`, `new_project`, `open_example`의 같은 이유 포함), `a_discovery_whose_session_does_not_start_ends_with_the_notices_words`.
  - 수정 회차 2: `views::a_record_is_the_results_views`(H1), `views::the_packs_are_the_pack_managers`(H2).
  - 수정 회차 1: `pickers::the_pickers_files_are_read_as_the_engine_reads_them`(G2, G3), `bench::a_preflights_problems_are_the_panels_warned_rows`(G5), `breakpoints::a_breakpoint_stops_where_the_list_says`(G6), `breakpoints::breakpoints_and_replays_are_judged_as_their_keys`(G8), `hbs_view_bench`의 `rows::tests::the_observed_rows_are_the_trees_rows_with_their_kind_and_subject`.
  - `hbs_wire`의 `operate::facts`(`documents_outside`, 줄 없는 `halt`, 알 수 없는 `tags`), `hbs_workspace`의 `index::files::each_test_of_the_index_has_its_line`과 `index::rebuild`의 줄, `hbs_runs`의 `results::a_record_read_for_its_caller_is_the_opened_one_and_emits_nothing`.
- 서버의 바이트는 구현 꾸러미가 이 대화록으로 시험하고(계획의 꾸러미 M), 앱 쪽 끝과 카드의 차례는 A가, 조립의 같은 길은 P가 본다.

## 10. 골격과 크레이트

```rust
// hbs_control_mcp
pub fn parse_server_args(args: impl IntoIterator<Item = OsString>) -> Result<PathBuf, ArgsError>;   // --ticket <절대 경로>
pub fn load_ticket(path: &Path) -> Result<hbs_wire::operate::Ticket, TicketError>;
pub fn serve(ticket: Result<Ticket, TicketError>, input: impl BufRead + Send + 'static,
    output: impl Write, diagnostics: impl Write) -> Result<(), ServeError>;   // 입력은 따로 읽는 스레드가 읽는다
pub mod host {
    pub struct Channel { /* 비공개 */ }                  // 앱 쪽 끝. 대화 하나에 하나
    impl Channel {
        pub fn open() -> Result<(Channel, Ticket), ChannelError>;          // 파이프와 비밀을 만든다
        pub fn next_event(&mut self) -> BoxFuture<'static, Result<ChannelEvent, ChannelError>>;  // 배경 스레드가 읽는다
        pub fn reply(&self, request: &RequestId, outcome: &Outcome) -> Result<(), ChannelError>;  // 줄이 파이프에 들 때까지
        pub fn reply_without_waiting(&self, request: &RequestId, outcome: &Outcome)
            -> Result<(), ChannelError>;                                   // 기다리지 않는 답. AIC-CLOSE
        pub fn closer(&self) -> Closer;                                     // 채널을 가져가지 않는 닫기. AIC-CLOSE
        pub fn close(self) -> Result<(), ChannelError>;
    }
    #[derive(Clone)] pub struct Closer { /* 비공개 */ }   // Send + Sync. AIC-CLOSE
    impl Closer { pub fn close(&self) -> Result<(), ChannelError>; }   // 기다리지 않는다
    pub enum ChannelEvent { Connected { server_version: String }, Request { id: RequestId, operation: Operation },
        Withdrawn { id: RequestId }, Ended(ChannelEnd) }
    pub enum ChannelEnd { Closed, TicketRefused, Protocol(String), Io(String) }   // Protocol: protocol_unsupported, hello_required
    pub enum ChannelError { Ended(ChannelEnd), Io(String), Unwritable(OperateError) }   // Unwritable: 코덱이 쓰지 않는 결과
}
```

- `hbs_wire::operate`: 상수(`TICKET_ARG`, `TICKET_VERSION`, `CHANNEL_PROTOCOL`, `CHANNEL_LINE_BYTES`, `PIPE_PREFIX`, `PIPE_HEX_LEN`, `SECRET_HEX_LEN`, `RECORD_PAGE`, `TEST_PAGE`, `TOOL_COUNT`(35), `METHOD_HELLO`, `METHOD_REQUEST`, `METHOD_WITHDRAW`), `Grade`, `OperationSpec`과 `OPERATIONS`(3절의 표: 이름, 등급, 영어 설명, 차례), `spec_named`, `Operation`(동작과 타입 있는 인자: `SimulationStart`, `BenchStart`, `RecordFormat`, `LookSetting`, `SettingInput`, `RunTargetChoice`, `DebugAction`), `Words`, `Approval`, `Refusal`, `Outcome`, `OutcomeKind`, `Ticket`, `Hello`, `RequestId`, `ChannelMessage`, `OperateError`, 코덱 함수(`Ticket::encode`·`decode`, `decode_channel_line`, `encode_outcome`, `encode_request`, `operation_of_tool_call`, `tool_list`, `tool_result`). 표 상수와 `Operation::name`·`grade`, `Outcome::kind`, `OutcomeKind::as_str`는 계약 꾸러미가 넣었다. 소스 안 시험이 서른다섯 갈래 모두의 대응(갈래 → 행의 이름과 등급, 손으로 쓴 표와 견줌)을 보고, 이 크레이트의 시험이 표가 손 기준의 도구 목록과 같은지 본다. 코덱은 구현 꾸러미 AIC-W가 채웠고, 서버와 앱이 통로의 줄을 모두 이 모듈로 쓰고 읽도록 짝을 더했다: `encode_channel_message`(인사, 요청, 철회), `encode_hello_reply`, `encode_channel_fault`와 `ChannelFault`(첫 메시지의 거부 셋), `decode_reply_line`과 `ChannelReply`, `decode_outcome`, `initialize`, `channel_closed_result`, `ServerFault`, `tool_call_fault`, `check_mcp_id`, `SERVER_NAME`, `INSTRUCTIONS`, `MCP_LINE_BYTES`, `MCP_ID_BYTES`, 그리고 사실 짓기 `Facts`(서른다섯 동작 모두)와 `performed`(3절의 결과 칸, 7절의 꼴, 두 줄의 한도에 맞춘 쪽 줄임). 표면과 읽기는 `hbs_wire.md`의 「AI 조작」이다.
- `hbs_record::started_by`: `StartedBy`, `AgentName`, `AgentApproval`과 그 철자, 기록 머리의 값 `StartedByRecord`(`Read`, 모르는 철자의 `Unrecognized`). 머리의 멤버 `Header::started_by: Option<StartedByRecord>`는 구현 꾸러미 AIC-R이 더했다(판 4만, 판 1~3의 머리에 있으면 `Misplaced { n: 0 }`). `hbs_wire::control`이 `StartedBy`, `AgentName`, `AgentApproval`을 다시 내보내고, `hbs_assist::operate`가 그것을 조립에 다시 내보낸다(AIC-P 회차 2의 P2). `StartedByRecord`는 `hbs_runs`가 다시 내보낸다(AIC-P 회차 3의 Q2). 조립은 기록을 읽은 실행에는 기록의 값을, 기록이 아직 없는 실행에는 `RunView::started_by`를 `StartedByRecord::Read`로 싣는다.
- `hbs_assist::operate`의 다시 내보내기(AIC-P 회차 2의 P1): `hbs_wire::operate`의 `performed`, `Facts`와 사실의 입력 타입, 사실 짓기의 오류(`FactsError`라는 이름). 조립이 수행한 조작의 답을 짓는다.
- `host::Channel::reply`는 줄을 파이프에 다 쓸 때까지 돌아오지 않는다: 서버가 파이프를 읽지 않으면(에이전트가 서버의 stdout을 읽지 않아 서버가 막힌 때) 한도 없이 기다린다(판정 AIC-M의 검토 계약의 문제 2). 그래서 앱(`hbs_assist`)은 `reply`를 전경(gpui 주 스레드)에서도 실행기의 스레드에서도 부르지 않는다: 통로를 지닌 배경 실행기의 일이 답을 채널의 스레드 하나에 넘기고, 그 스레드가 채널을 지니고 답을 차례대로 쓴다(`hbs_assist.md`의 「AI 조작」). 막힌 `reply`는 앱의 닫기가 끝낸다. 파이프의 끝(에이전트의 프로세스 트리가 끝남)을 기다리지 않는다. 채널을 가져가지 않는 닫기와 기다리지 않는 답은 꾸러미 AIC-CLOSE가 더했다(판정 「AIC-A」의 요청 3의 후속). `open`, `next_event`, `reply`, `close(self)`, `Drop`의 서명과 뜻은 그대로다. `reply`에는 닫는 이가 그 기다림을 끝낸다는 것만 더해졌다.
  - **채널을 가져가지 않는 닫기.** `Channel::closer`가 주는 `Closer`(`Clone`, `Send`, `Sync`)는 소유자가 `reply` 안에 있는 동안에도 다른 스레드에서 채널을 닫는다. 복사본은 모두 같은 채널을 닫는다. `Closer::close`는 기다리지 않는다(쓰기가 기다리며 잡는 잠금을 잡지 않는다). 그때 서버를 기다리던 `reply`는 줄을 온전히 쓰지 않고 곧 `Err(Ended(Closed))`로 돌아온다. 서버가 파이프를 읽든 읽지 않든, 손님의 프로세스나 파이프 끝이 남아 있어도 그렇다. 닫은 뒤의 `reply`와 `reply_without_waiting`은 줄을 쓰지 않고 `Err(Ended(Closed))`다(읽는 스레드가 아직 파이프를 닫지 않았어도 쓰지 않는다). 사건은 그때까지 온 것 뒤의 `Ended(Closed)` 하나로 끝나고 더 오지 않는다. 읽는 스레드는 멈추며 파이프를 닫는다. 그 스레드를 join하는 것은 소유자의 `close`나 `Drop`이다. 이미 닫힌 채널(닫는 이, `close`, `Drop`, 채널 자신의 끝)을 다시 닫아도 처음의 닫기와 같고 오류가 없다: 처음의 끝이 남는다. 채널보다 오래 남은 닫는 이는 아무것도 더 닫지 않는다. 처음의 닫기는 돌아오기 전에 앱 쪽 끝의 파이프 호출을 취소한다(꾸러미 LOAD-11): 서버를 기다리던 쓰기는 그 쓰기의 스레드가 다시 돌기 전에 끝나므로, 닫기가 돌아온 뒤 곧바로 읽는 서버도 그 줄을 온전히 받지 않는다. 쓰기의 호출은 닫기가 잡는 잠금 아래에서 시작하므로 닫기 뒤에 시작하는 쓰기는 없다. 취소된 쓰기와 읽기는 멈춤으로 끝난다(시스템의 실패가 아니다). 읽는 스레드와 기다리는 쓰기에 멈춤을 알리지 못하면(멈춤 사건의 실패나 취소의 실패) `Err(Io(시스템의 글))`이고, 답과 사건은 그래도 닫혀 있다.
  - **기다리지 않는 답.** `Channel::reply_without_waiting`은 `reply`와 같은 답을 서버를 기다리지 않고 쓴다. 파이프가 그 줄을 곧바로 다 받으면 쓰고 채널은 이어 간다. 받지 않으면(서버가 읽지 않아 파이프에 그 줄의 자리가 없음) 줄을 온전히 쓰지 않는다. 일부가 파이프에 있을 수 있어 채널을 `Closer::close`처럼 닫고 `Err(Ended(Closed))`다. 끝난 채널, 코덱이 쓰지 않는 결과, 그 밖의 쓰기 실패는 `reply`와 같다. 줄은 한 번에 하나씩 쓰이므로, 다른 스레드의 `reply`가 서버를 기다리는 동안에는 그것을 기다린다(닫는 이가 그 기다림을 끝낸다). 앱은 닫기 바로 전의 마지막 답(5절의 대화의 끝)에 쓰고, 그때 쓰고 있는 다른 답은 없다.
- `hbs_agent`: `OPERATE_SERVER_NAME`, `OpenControl`, `Conversation::open_with_control`, `OpenFailure::Control(ControlFailure::{Executable, Ticket})`, `SessionPlaces::ticket`(대화 폴더의 `control\ticket.json`), `CloseReport::{ticket_path, ticket}`(`hbs_agent.md`의 「AI 조작」).
- `hbs_assist::operate`: 카드와 승인의 표면(`hbs_assist.md`의 「AI 조작」): `CardState`(상태 축의 갈래 전부), `CardWait`(`Arming`, `BenchRun`, `PreRun`, `Wizard`), `NewFileProposal { card, target, text, source }`(수정 회차 1: 바이트 대신 글), `OperateSnapshot`(공개 필드 전부: `channel`, `cards`, `dropped`, `without_approval`, `allowed`), `OperateEvent`(`Check`, `Perform`, `Ended`), `OperateError`(`UnknownCard`, `NotAwaiting`, `NotAllowed`, 새 파일의 거부 `NotProjectPath`, `NotATestFile`, `AlreadyProposed`), 통로가 모델에 오는 `Link`, 다시 내보내는 `Channel`. `Assist`의 메서드 `attach_operations`, `card_available`, `answer_card`, `card_waits`, `card_resumes`, `finish_operation`, `set_operations_without_approval`, `revoke_allowed`, `propose_new_file`, `assess_new_file`, `accepted_new_file`, `peer::Peer::start_with_control`. 검토의 새 파일: `ReviewSnapshot::new_files`, `NewFileRow`, `AssistEvent::NewFileProposed`, `proposal::assess_new_file`.
- 계층: `hbs_control_mcp`는 IO 계층이고 `hbs_rpc`, `hbs_wire`에만 의존한다(시험은 `hbs_record`도). `hbs_assist`가 그것에 의존한다. `tools/policy/layers.json`의 `reach` 규칙이 `hbs_control_mcp`에서 엔진·장비·에이전트·모델·UI 크레이트로 가는 길을 막고, `api` 규칙 `control-mcp`가 프로세스 띄우기(`std::process`, `hbs_rpc`의 띄우기 API)와 `std::net`을 막는다.
- 의존: `serde_json`, `futures`(허용 목록 안). 파이프의 Win32 호출에 드는 `windows` 기능은 제품 의존 일곱(Win32_Foundation, Win32_Security, Win32_Security_Cryptography, Win32_Storage_FileSystem, Win32_System_IO, Win32_System_Pipes, Win32_System_Threading)이고, Win32_Security_Authorization은 파이프의 DACL을 읽는 시험의 dev 의존이다. Cryptography는 판정 AIC-M의 요청 1(표의 임의 값), Authorization을 dev로 옮긴 것은 AIC-M2(검토 F1)다.
- `host::Channel::reply`의 끝(AIC-M2): 서버의 끝이 사라졌으면(파이프의 끝인 쓰기 실패 109·232·233) `Err(Ended(Closed))`, 그 밖의 쓰기 실패만 `Err(Io(글))`다. 닫는 이가 끝낸 기다림도 `Err(Ended(Closed))`다(AIC-CLOSE).

## 11. 보장과 가정하면 안 되는 것

**보장:**
- 조작은 사람의 명령과 같은 가용성 함수와 같은 모델 길을 지난다. 쓸 수 없으면 사람에게 보이는 이유 그대로다.
- 바꿈·실행·벤치 조작은 설정 11이 꺼진 동안 사람의 [허용](또는 그 대화의 늘 허용) 없이 수행하지 않는다. 늘 허용 목록은 대화에 보이고 사람이 거둔다.
- AI가 시작하는 벤치 실행은 실행마다 사람의 확인(무장 대화상자 또는 벤치 실행 확인) 없이 시작하지 않는다. 설정 11과 늘 허용은 그것을 건너뛰지 않는다.
- AI가 시작하는 실행은 사람이 수락했거나 사람이 쓴 내용의 파일로만 돈다: 대화 폴더 안의 경로를 받지 않고, 가져오기는 검토의 제안이고, 폴더 열기는 최근 폴더만이고, 팩 설치는 사람만이다(4.4절).
- 무장 확인, 벤치 실행 확인, 변경 검토의 수락, 실행 전 확인, 3.6절의 동작에는 도구가 없다. 설정 11은 그것을 바꾸지 않는다.
- AI의 내보내기는 덮어쓰지 않는다.
- 진행 중인 턴 밖의 조작과 취소된 턴의 조작은 수행하지 않는다.
- 모든 조작이 대화에 카드로 남는다. AI가 시작한 실행의 기록 머리에 시작한 쪽이 있다.
- 서버는 프로세스를 띄우지 않고 네트워크를 쓰지 않으며 엔진·장비에 닿지 않는다(gate).

**가정하면 안 되는 것:**
- 서버가 승인이나 가용성을 판단한다. 서버만 통로를 쓴다(에이전트나 물려받은 MCP 서버도 표를 읽고 붙을 수 있다. 같은 검사를 지난다).
- `performed`가 실행의 끝이나 통과다(시작을 받아들였다는 것이다).
- 도구 목록이 지금 쓸 수 있는 동작이다.
- 카드가 없으면 조작이 없었다(대화가 닫힌 뒤에는 카드가 보이지 않는다. 기록의 `started_by`가 남는다).
- `started_by`가 없으면 사람이 시작했다.
- 에이전트가 ACP 권한 밖에 쓰지 않는다(4.4절의 끝, 12절). 프로젝트 폴더의 파일은 사람이 쓴 것이다.
- 실제 에이전트가 이 통로를 이렇게 쓴다(12절).

## 12. 미검증

실제 에이전트를 띄우지 않았다(ADR 0022의 5). 아래는 확인하지 않은 것이고, 소유자의 실제 에이전트 점검에 올린다(소유자 확인 목록).

- Claude(ACP 어댑터), Codex(ACP), Copilot(`--acp`)이 `session/new`의 stdio MCP 서버 둘을 모두 띄우는지. ACP는 에이전트가 stdio MCP를 지원해야 한다고 적지만 셋 각각은 확인하지 않았다.
- 에이전트가 MCP 도구를 부르기 전에 자기 권한 요청(`session/request_permission`)을 보내는지, 그 종류(`kind`)가 무엇인지. 보내면 계약 42의 권한 카드가 먼저 뜨고, 앱의 조작 카드가 그 뒤에 뜬다(두 번 묻는다). 설정 11은 에이전트의 권한 요청을 끄지 못한다(판정 AIC-C의 요청 4: 소유자 확인).
- 에이전트가 진행 중인 도구 호출을 `notifications/cancelled`로 취소하는지, 턴 취소(`session/cancel`) 때 그렇게 하는지.
- 오래 걸리는 도구 호출(사람이 카드, 무장 대화상자, 벤치 실행 확인, 마법사에 답하기를 기다림)에 에이전트가 시간 한도를 두는지. 두면 그 호출은 에이전트 쪽에서 끝나고, 앱의 카드는 철회(취소가 오면)나 그대로 남는다.
- 에이전트가 서버를 다시 띄우는지(인스턴스가 하나라 둘째 서버는 붙지 못한다).
- Claude의 `strictMcpConfig`(계약 42의 `_meta`)가 둘째 서버를 막지 않는지.
- 에이전트 프로세스가 ACP 권한 밖(작업 디렉터리 밖)의 파일에 직접 쓰지 않는지. 쓰면 그 파일은 사람이 쓴 파일과 구별되지 않고, 4.4절의 보장은 그 파일에 미치지 않는다.

## 13. 판정으로 닫은 물음

앞 회차가 남긴 물음 넷은 주도 세션의 판정(AIC-C 수정 회차 1의 J1~J3)으로 닫았다. 남은 물음은 없다.

1. **무장의 횟수(ADR 0045 B의 12).** 권장(세션에 한 번)을 받지 않았다. AI가 시작하는 벤치 실행은 실행마다 사람의 확인을 받는다: 무장되지 않았으면 무장 대화상자, 이미 무장된 세션이면 벤치 실행 확인. 설정 11과 늘 허용은 건너뛰지 않는다. 사람이 시작하는 실행은 O2 그대로다(4.3절).
2. **앞의 3.7절의 동작.** 에이전트 경로와 설정 11의 바꿈, 무장 유지, 정지 유지, 기록 삭제는 사람만(3.6절). 벤치 탐색과 연결 닫기는 벤치 등급(3.4절). 새 프로젝트는 바꿈 등급의 마법사 열기(3.2절).
3. **실행 전 확인(B의 11).** 사람만으로 확인했다.
4. **바꿈의 설정(B의 10).** 모양 설정 넷으로 확인했다.
5. **열린 프로젝트의 뿌리(독립 리뷰 FU3의 판정 J84).** 앱이 연 폴더다. 그 위에서 찾은 프로젝트 파일과 그 옆의 실행 기록은 프로젝트 밖이고 역할 이름으로 말한다(3절, 7절의 「글의 자리」).
6. **링크가 아닌 재분석 지점(판정 J85).** 조상 폴더의 재분석 지점 속성만으로는 거부하지 않는다. 판정은 연 핸들의 최종 위치로 하고, 거부의 까닭은 두 언어로 말한다(4.4절).
7. **엔진이 쓴 글의 지위(판정 J91, 리뷰 FU3 렌즈 A 재검토의 「계약의 문제」).** 엔진(`hbs.exe`)이 쓴 글은 앱(호스트)이 지은 글이다. 조작의 글에 실릴 때 「글의 자리」를 따르고, 그대로 두는 것은 운영체제의 글(시스템 원인)뿐이다(7절의 「엔진이 쓴 글」).

## 계약 변경 UXR-C4: 동작 표는 그대로다 (ADR 0072)

UI/UX 리뷰 물결 3([ADR 0072](../adr/0072-ui-review-wave-3.md))은 AI 조작의 동작을 더하지 않는다. 표는 서른다섯 그대로이고 통로의 메시지, 손 기준(`fixtures/s10/control/`), 승인의 단위(4.1절: 동작 하나)는 바뀌지 않는다. 주도 세션의 판단이다: 등급 단위의 늘 허용을 넓히지 않는다.

- **사람만에 더한 것(3.6절의 두 행).** 무인 실행 허가 거두기, 템플릿을 프로젝트 팩 자리에 두기, 있는 벤치에 장비 더하기.
- **첫 걸음에 두지 않는 것(3.7절)에 드는 새 명령.** 도구가 없고 서버가 `unknown_tool`로 거부한다.
  - 화면만 바꾸는 것: 무인 실행 허가의 목록 열기, 판정 행에서 기록 걷기 열기, 검토의 원문 줄로 가기, 기다리는 카드로 가기, 닫은 대화 열기.
  - 팩의 적합성 시험(`pack.manage`의 `test`): 드라이버와 시뮬레이터 프로세스를 띄우고 PC 저장소의 검증 수준을 바꾼다. 지시가 등급을 정하지 않아 도구 없이 둔다(ADR 0072의 근거). 넣으려면 등급과 승인을 정하는 계약 변경이 먼저다.
  - 중단점을 꺼 둔 채 남기기: 아래 `set_breakpoint`가 걸고 지우는 것만 한다.
- **`set_breakpoint`와 꺼 둔 중단점.** 인자와 결과는 그대로다. `on`이 `true`이면 그 줄에 켜진 중단점이 있게 한다: 없으면 걸고, 사람이 꺼 둔 중단점이 있으면 켠다(중단점 목록의 켜기와 같은 길). `false`이면 그 줄의 중단점을 지운다(꺼 둔 것도). `stops_at`은 지금 그대로다.
- **`debug_control`과 기록 걷기.** 걷는 것은 지금처럼 진행 중인 실행의 멈춤이고, 없으면 패널이 지닌 계획 재생이다. 사람이 열어 둔 기록 걷기는 걷지 않는다(기록 걷기의 커서는 3.7절). 걷기가 열려 있으면 재생이 없으므로(둘은 함께 열려 있지 않다, `ux.md` 7.2절) 그때의 답은 계약 54의 이유다. `replay_plan`은 사람의 `디버그: 계획 재생`과 같은 길이라 열린 기록 걷기를 닫는다.
- **`get_run`의 `halt`.** 그대로 `{"state", "line"}`이다. 멈춘 자리의 이름의 값과 멈춘 까닭은 싣지 않는다: 민감한 값의 표지와 가림(7절)을 조작의 사실에 어떻게 실을지 이 계약이 정하지 않았다. 넣으려면 계약 변경이 먼저다.
- **끊긴 세션과 닫은 대화.** 대화가 끝나면 통로가 닫히는 것은 그대로다(6절). 닫은 대화를 읽기 전용으로 여는 것은 화면의 일이고 통로를 열지 않는다: 닫은 대화에는 파이프도 턴도 없어 조작을 받을 길이 없다.
- **AI가 시작한 실행의 멈춤.** AI가 `start_simulation`·`start_bench_run`의 `debug`로 시작한 실행에서도 화면은 사람에게 이름의 값과 멈춘 까닭을 보인다. 그것은 화면의 것이고 조작의 결과가 아니다.
