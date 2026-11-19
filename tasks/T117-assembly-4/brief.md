# T117 조립 4차: AI 대화 패널을 실행 파일에 등록하고 창 닫기에 대화 닫기를 잇는다 (`hbstudio`)
- task: T117-assembly-4 | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T117-assembly-4 | base: main@7d7214abfbf7567f4ec5c3df61f9b4e0704f0c4c | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 매니저(09:1x): 같은 때 T118(dev-a)이 `hbs_view_conversation`을 바꾸지만 main 7d7214a의 생성 함수와 키 등록 함수의 꼴은 바꾸지 않는다. 이 작업은 그 꼴에 맞춘다. 리뷰 중인 T115(새 `hbs_view_run`)는 등록하지 않는다(조립 5차). 먼저 병합되는 쪽에 따라 `Cargo.toml`·`Cargo.lock` 충돌이 나면 매니저가 rebase만 하는 회차를 보낸다.

기준은 main 7d7214a(T113·T114 병합)다. 이 초안은 그 코드로 대조했다(`reviewer.md` 2절).
- **표면**: 이 작업이 쓰는 것은 모두 공개되어 있고 코드로 확인했다(문제 2).
  - 생성하는 쪽: `hbs_view_conversation::{create, install_keymap}`, `Workspace::conversation`·`conversation_with_backend`, `LaunchService::new`
  - 닫기 쪽: `ConversationService::close`·`snapshot().stage`·`snapshot().close`, `conversation::close_summary`
  - 시험 쪽: 공개 `ConversationBackend`·`Updates::change`·`Updates::closed`, `agent::CloseReport`·`Step`의 공개 필드·갈래
  - 대화 서비스와 실행 줄 서비스는 만들 때 파일·프로세스 일이 없다. 실행 줄 서비스의 상태 계산은 백그라운드의 파일 관찰뿐이다.
- **의존**: `hbstudio`의 일반 의존에 `hbs_view_conversation` 한 줄. 지금 뷰 줄들과 같은 경로 의존 꼴이다. dev 의존은 지금 것(gpui `test-support`, `futures` `executor`)으로 된다. 새 외부 패키지는 없다.
- **경로 밖 시험**: `hbstudio`에 기대는 다른 패키지의 시험은 없다. 경로 안의 기존 조립·닫기 시험이 이 작업이 바꾸는 동작(등록, 닫기)을 단정한다. 그 단정을 그대로 두게 했다(결정 6).
- **겹침**
  - T115(dev-b, 새 `hbs_view_run`, members·lock): 이 작업은 실행 패널을 등록하지 않는다. lock에서 T115는 새 패키지 블록을, 이 작업은 `hbstudio` 항목의 의존 목록을 바꾼다. 나중에 병합되는 쪽이 rebase로 맞춘다.
  - T116(dev-a, `hbs_project`의 결과·실행 조작): 겹치지 않는다.
  - AI-1c-2(초안 중, `hbs_view_conversation`): 이 작업은 그 패키지를 고치지 않는다. main 7d7214a의 `create`·`install_keymap` 꼴을 쓴다. AI-1c-2가 그 꼴을 바꾸면 나중에 병합되는 쪽이 맞춘다.

## 문제

1. **대화 패널이 있지만 앱에 없다**
   - T113의 `hbs_view_conversation`은 대화를 고르고 열고 보내고 닫는 화면이다. 실행 파일에 등록되지 않았다.
   - 조립이 할 일은 패널 README와 접점 2 문서 17.1·17.2·17.7절에 있다.
     - 창의 Workspace·지식 공급·설정·대화 서비스·실행 줄 서비스를 만들고 보관한다.
     - 지식 통로 실행 파일의 경로를 명시적 값으로 준다.
     - 키를 정한 차례로 등록한다.
     - 창 닫기를 대화 닫기에 잇는다.
   - `ux.md` 1·2절: AI 대화의 자리는 "보조" 영역이다. 8.1절: "창을 닫으면 대화가 끝난다."
2. **지금 표면**(main 7d7214a와 대조했다)
   - **조립**(`crates\hbstudio\src`)
     - `main.rs`의 `initialize(cx, locations, workspace, supply, connection, quit)`: 설정 Reload 뒤 지식 공급과 연결 서비스를 factory로 만든다. 시험은 같은 꼴로 `KnowledgeSupply::with_backend`를 넣는다.
     - `assembly.rs`의 `initialize_workspace`가 키를 등록하고 `Studio`(global)에 서비스를 보관한다. `registry`가 패널·메뉴·상태 항목을 등록한다.
     - 셸은 `Shell::new`에서 등록된 패널의 factory를 모두 부른다. 숨은 패널도 시작 때 만들어진다.
     - 지금 등록: 왼쪽 탐색, 가운데 원문·슬롯·다이어그램, 오른쪽 명령 설명, 아래 검사, 상태 항목 settings·knowledge·connection, 메뉴 "폴더 열기…"·"파일 열기…"·"종료". 보조 영역에는 패널이 없다.
   - **닫기**(`close.rs`의 `CloseGuard`)
     - 창의 닫기 요청과 메뉴 "종료"가 함께 쓴다.
     - 미저장·저장 중 문서와 원문·슬롯의 확정 전 입력이 없으면 `request`가 바로 true(동기 닫기)다.
     - 있으면 확인 대화, 저장, "닫기 전 저장 결과" 대화를 거친 뒤 `remove_window`다.
   - **대화 쪽**
     - `Workspace::conversation(&supply, &locations, cx)`: 같은 Workspace에 늘 같은 `Entity<ConversationService>`, 다른 Workspace의 공급자면 `Err(SupplyMismatch)`다. 시험용은 `conversation_with_backend`(17.6절)다.
     - `LaunchService::new(settings, &locations, cx)`: 설정 서비스와 함께 보관한다(17.7절). 만들 때 파일 IO가 없다.
     - `create(workspace, conversation, launch, knowledge_executable, appearance, window, cx)`, `install_keymap(cx)`(문맥 `HbsConversation`, Shift+Alt+A·X)
       - 생성자와 render는 키를 등록하지 않고 서비스를 만들지 않는다.
       - 생성자는 관찰만 걸고 IO·프로세스가 없다.
     - `ConversationService::close(cx)`: Opening·Open·Unusable에서만 Ok다. 그 밖(Closing 포함)은 NotOpen 거절이다.
     - `snapshot().stage`: Closed / Unavailable / Opening / Open / Unusable / Closing / Ended / OpenFailed
     - `snapshot().close`: Ended 뒤의 원래 `CloseReport`(회수·준비 되돌리기·작업공간·스냅샷의 Step과 두 경로)
     - `close_summary(&CloseReport)`: 사람 문구. 제거를 확인하지 못한 경로를 따로 적는다.
     - 닫기는 timeout이 없다. 초기화가 응답하지 않으면 닫기도 기다린다(17.2절).
   - **지식 통로 실행 파일**
     - `hbs_knowledge_mcp` 패키지의 실행 파일(`src\main.rs`)이다.
     - 접점 문서 `hbs_knowledge_mcp.md` 1절: "실행 파일의 실제 위치는 조립자가 정한다. 환경 변수·설정·PATH 검색·대체 위치는 없다."
     - 경로 검사(절대 `.exe` 일반 파일)는 열기 때 `hbs_agent`가 한다.
3. **시험의 자리**
   - 기존 조립 시험(`assembly_tests.rs`, `assembly_panel_tests.rs`, `tests.rs`)과 닫기 시험(`close\tests.rs`, `close\slot_tests.rs`), 설정 창 시험은 `initialize`를 지나 실제 등록과 닫기를 단정한다.
   - 메뉴의 첫 항목(`ctrl-alt-m home enter`), 영역의 활성 패널, 버튼 선택자를 쓴다.

## 목표

1. 앱의 보조 영역에 "AI 대화"가 있고, 사용자가 그 패널로 대화를 고르고 열고 닫을 수 있다.
2. 창을 닫으면 열린 대화가 정해진 순서로 닫히고, 정리하지 못한 것이 있으면 사용자에게 보인다.
3. 기존 등록·닫기·시작 동작이 그대로다.

## 매니저 결정

1. **나눔**
   - 이 작업은 `crates\hbstudio`의 조립과 그 시험·README다.
   - 뷰·셸·키트·모델은 바꾸지 않는다. 모자라면 멈추고 보고한다.
   - 실행 패널(T115) 등록, 상태 표시줄의 에이전트 항목, 변경 제안 검토는 다른 작업이다.
2. **서비스 만들기**(시작 차례)
   - 지금처럼 설정 Reload 뒤 지식 공급과 연결 서비스를 만든다. 그다음 같은 Workspace·지식 공급·`SettingsLocations`로 대화 서비스를, 같은 설정 서비스와 `SettingsLocations`로 실행 줄 서비스를 만든다.
   - 대화 서비스는 Workspace가 소유한다(17.1절). 실행 줄 서비스는 `Studio`가 보관한다. 패널이 숨어도 산다.
   - `conversation`의 `Err`는 원인 문구와 함께 시작 실패로 둔다. 테스트 밖에서 unwrap·expect하지 않는다. 같은 Workspace의 공급자이므로 정상 조립에서는 나지 않는다.
   - **주입**: 시험이 프로세스 없는 대화 backend를 넣을 수 있게 지식 공급·연결 서비스와 같은 꼴의 주입 자리를 둔다. 제품은 `conversation`, 시험은 `conversation_with_backend`다. 꼴은 네가 정한다.
   - 시작은 대화를 열지 않고, 에이전트·지식 통로·hilbench를 띄우지 않고, 대화 폴더나 Codex 전용 폴더를 만들지 않는다(PF-5).
3. **지식 통로 실행 파일의 자리**
   - 실행 중인 `hbstudio` 실행 파일과 **같은 폴더의 `hbs_knowledge_mcp.exe`** 하나다.
     - 실행 파일 위치는 OS가 알려 주는 현재 실행 파일 경로(`std::env::current_exe`)의 부모로 얻는다.
     - 이름은 고정 상수다.
   - PATH 검색, 환경 변수, 새 설정, 다른 폴더(예: `target\debug`)로의 대체가 없다(`AGENTS.md` 3절, `hbs_knowledge_mcp.md` 1절).
   - 시작 때 한 번 얻어 패널에 넘긴다. 현재 실행 파일 위치를 얻지 못하면 다른 자리로 대체하지 않고 원인 문구와 함께 시작 실패로 둔다.
   - 시작 때 그 파일이 있는지 보지 않는다(파일 IO 없음). 없으면 열기 때 `hbs_agent`의 원래 실패가 패널에 보인다.
   - 배치: 워크스페이스를 빌드하면(`cargo build`, `cargo build --release`) 두 실행 파일이 같은 폴더에 생긴다. `-p hbstudio`만 빌드하면 지식 통로가 생기지 않는다. 이 사실을 README에 적는다.
4. **등록**
   - 패널: id `conversation`, 제목 "AI 대화", 영역 보조(`Region::Auxiliary`), 생성은 `hbs_view_conversation::create`다. 넘기는 것: 그 창의 Workspace·대화 서비스·실행 줄 서비스·결정 3의 경로·모양 객체.
   - 키: `hbs_view_conversation::install_keymap`을 다른 앱·뷰 키와 함께, `hbs_ui::install_text_input_keymap`보다 먼저 부른다.
   - 새 메뉴, 새 상태 항목, 새 앱 키는 없다. 그래서 메뉴의 차례와 수, 상태 항목, 다른 영역의 패널과 탭이 그대로다.
   - 시험 보관 칸(`Views`)에 패널을 더하는 것은 된다.
5. **창 닫기 순서**(창의 닫기 요청과 메뉴 "종료"에 같다)
   - **문서가 먼저다.** 지금의 확인·저장·저장 결과 단계를 그대로 거친다.
     - 사용자가 취소하면 대화를 건드리지 않는다. 닫기 요청을 보내지 않는다.
     - 대화를 닫는 일은 되돌릴 수 없으므로, 창을 닫기로 정해진 뒤에만 한다.
   - **창을 닫기로 정해진 때**(지금 `request`가 true를 돌리거나 `remove_window`를 부르는 자리)
     - 대화 단계가 Closed·Unavailable·Ended·OpenFailed면 지금처럼 바로 닫는다. 대화가 열리지 않은 앱의 닫기는 지금과 같다(동기 닫기 포함).
     - Opening·Open·Unusable이면 `close(cx)`를 한 번 부른다. Closing이면(패널의 닫기를 이미 누름) 다시 부르지 않는다.
     - 그다음 서비스를 관찰해 Ended를 기다린다. 창은 그동안 열려 있다.
   - **Ended 뒤**
     - `snapshot().close`의 보고에 다음 가운데 하나라도 있으면 `close_summary`를 보이는 결과 대화(지금의 "닫기 전 저장 결과"와 같은 꼴, 확인 단추 하나)를 띄우고, 확인 뒤 창을 닫는다.
       - 실패한 단계
       - 회수 미확인
       - 제거를 확인하지 못한 작업공간·스냅샷 경로
     - 모두 완료면 바로 닫는다. 보고가 없으면 "닫기 결과 제공 안 됨(정리 완료 아님)"으로 보인다.
   - **기다리는 동안**
     - timeout·자동 재시도·강제 종료가 없다(17.2절).
     - 그동안 다시 닫기를 요청하면(X나 "종료") 대화 하나를 띄운다: 대화를 닫는 중이고 정리 결과를 아직 모른다.
       - 단추 "기다리기"(기본, 취소와 같음)
       - 단추 "기다리지 않고 닫기"
     - 기다리지 않고 닫으면 정리 결과 대화 없이 창을 닫는다. 어떤 문구도 정리가 끝났다고 쓰지 않는다.
   - 대화가 열려 있다는 이유만으로 새 확인 대화를 띄우지 않는다(8.1절: 창을 닫으면 대화가 끝난다). 패널을 숨기거나 영역을 닫는 것은 대화 닫기가 아니다.
   - 설정 창은 지금처럼 주 창이 닫힌 뒤 함께 닫힌다.
6. **기존 시험**
   - 기존 조립·닫기·설정 창·영역 시험의 단정은 바꾸지 않는다.
   - 시험 도우미에 결정 2의 주입 인자를 더하는 것과, 시험 보관 칸을 더하는 것은 된다.
   - 찾는 방법을 바꿔야 했다면(예: 선택자가 겹침) 보고서에 이유와 함께 적는다.
7. **비용**: 시작과 닫기의 포그라운드에 파일·프로세스 일이 없다. 닫기를 기다리는 동안 타이머·폴링이 없다(관찰만, PF-4).
8. **담당과 리뷰.** 담당은 dev-b(UI)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다(창 닫기 순서의 새 동작, 정리 결과의 정직성). 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(실제 에이전트·창·입력 금지, 새 설정·환경 변수·대체 경로 금지), 4절 규칙 4, 8절, 9절
- `docs\spec\ux.md` 1절(배치), 2절(패널 표), 8·8.1절(AI 패널, "창을 닫으면 대화가 끝난다")
- `docs\architecture\quality-rules.md` PF-1·PF-4·PF-5, FB-4·FB-5, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 17.1·17.2·17.6·17.7·17.8절, 13.1절(Workspace와 지식 공급)
- `docs\interfaces\hbs_knowledge_mcp.md` 1절(실행 형식과 위치), `docs\interfaces\hbs_agent.md`의 열기 실패(지식 통로 실행 파일 검사)
- `docs\adr\` 0012(격리 옵션과 MCP 상속)
- `crates\hbs_view_conversation\README.md`, `src\lib.rs`
- `crates\hbstudio\src\main.rs`, `assembly.rs`, `close.rs`, 기존 시험들, `README.md`
- 조율 폴더 `notes\drafts\assembly-3-brief.md`(T108), `tasks\T113-conversation-panel\`의 r1 보고서("조립·후속")와 r2 리뷰

## 제약

### 수정 가능 경로
- crates/hbstudio/**
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbstudio/Cargo.toml (일반 의존에 hbs_view_conversation 한 줄)
- Cargo.lock (hbstudio 항목의 의존 목록만. 새 패키지와 새 외부 패키지는 없다)

### 접점
- 쓰는 접점
  - 모델 계층(접점 2: Workspace, 지식 공급, 대화 서비스 17절, 실행 줄 서비스 17.7절, 닫기 보고의 사람 문구 17.8절)
  - 위젯 키트(접점 3: 모양 객체, 키 등록 의무)
  - 셸(접점 4: 보조 영역과 등록)
  - 대화 뷰의 생성 함수와 키 등록
  - 지식 통로(접점 11: 실행 형식과 위치는 조립이 정함)
- 제안할 접점: 없다

### 승인된 의존성 변경
- `hbstudio`의 일반 의존에 `hbs_view_conversation`(경로 의존, 지금 뷰 줄들과 같은 꼴). gate가 실행 파일에서 뷰로의 의존을 허용한다.
- dev 의존은 바꾸지 않는다.
  - 지금의 gpui `test-support`와 `futures`(`executor`)로 된다.
  - `hbs_project`의 공유 fixture(`fixtures\conversation.rs`, `conversation_display.rs`)를 `#[path]`로 넣어도 같은 의존이다. 그 fixture는 `futures`와 gpui만 쓴다.
- 대조한 것(main): `hbstudio`의 일반 의존에 이미 `gpui_platform`, `hbs_project`, `hbs_shell`, `hbs_ui`와 뷰 아홉이 있다. `hbs_view_conversation`은 이미 워크스페이스 members에 있다.
- 바꾸지 않는 것: 워크스페이스 `Cargo.toml`, 다른 패키지의 매니페스트. `hbstudio`가 `hbs_knowledge_mcp`·`hbs_agent`에 의존하지 않는다(경로만 정한다).

### 범위 밖
- 실행 패널(T115) 등록과 실행 조작 서비스 만들기, 결과 단계 화면(M6-2b)
- 상태 표시줄의 에이전트 상태, 마지막 에이전트·모델의 자동 저장(ST-1)
- 변경 제안 검토·반영, 여러 첨부, 도구 상세(AI-1c-2와 뒤)
- 뷰·셸·키트·모델의 변경, 새 설정, 새 메뉴, 새 앱 키
- 지식 통로 실행 파일을 설치·복사하는 배포 절차

### 그 밖의 제약
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭·IME 사건과 가짜 대화 상자 응답은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다(`AGENTS.md` 3절). 실행 파일을 띄우지 않는다.
- **프로세스**: 시험에서 실제 에이전트(Claude·Codex·Copilot), 지식 통로 실행 파일, hilbench, 대역 실행 파일을 띄우지 않는다.
  - 대화는 공개 `ScriptBackend`나 공개 `ConversationBackend`를 구현한 시험용 backend로 연다.
  - 닫기 보고(실패·회수 미확인·완료)는 그 backend가 `Updates::closed`로 준다.
- **사용자 정보**: 시험은 실제 Roaming·Local AppData를 쓰지 않는다. 지금처럼 `target\` 아래 자기 폴더를 쓰고 지운다(TS-12).
- **시각**: sleep을 쓰지 않는다. gpui 시험 실행기의 진행과 backend의 명시적 응답으로 차례를 만든다(TS-1).
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 조립의 모양(함수 나눔, 닫기 단계의 꼴, 주입의 꼴, 시험 보관 칸)과 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**
   - 변경은 `crates/hbstudio/**`와 lock의 `hbstudio` 항목뿐이다. 매니페스트의 변경은 승인된 의존 한 줄뿐이다.
   - 뷰·셸·키트·모델이 그대로다.
2. **등록**(결정 4)
   - 보조 영역에 "AI 대화"가 등록되어 그려진다.
   - 그 패널이 Workspace의 대화 서비스(`conversation`이 돌려주는 것과 같은 엔터티)와 `Studio`가 보관한 실행 줄 서비스를 쓴다(시험으로 확인).
   - 메뉴의 항목과 차례, 상태 항목, 다른 영역의 패널이 지금과 같다.
3. **지식 통로 경로**(결정 3)
   - 패널에 넘긴 경로가 현재 실행 파일 폴더의 `hbs_knowledge_mcp.exe`다(시험으로 확인).
   - 시작이 그 파일을 읽거나 확인하지 않는다.
   - 코드에 PATH 검색·환경 변수·다른 자리로의 대체가 없다(리뷰어가 읽어 확인).
4. **시작**(결정 2, PF-5)
   - 설정이 없거나 에이전트 경로가 없는 상태에서도 창이 뜨고 패널이 그려진다.
   - 시작 때 대화 열기 요청이 0회이고, 지식 조회가 늘지 않는다(기존 단정).
   - 대화 폴더(`<Local AppData>\hbstudio\conversations`)와 Codex 전용 폴더가 생기지 않는다.
5. **창 닫기**(결정 5). 주입한 backend로 확인한다.
   - **열린 대화 없음**: 지금과 같다(기존 닫기 시험 통과, 동기 닫기 유지).
   - **열린 대화, 미저장 없음**
     - 닫기 요청에 backend가 받는 닫기 명령이 정확히 한 번이다.
     - Ended 전에는 창이 남는다.
     - 보고가 모두 완료면 결과 대화 없이 닫힌다.
     - 실패·회수 미확인·제거 미확인 경로가 있으면 `close_summary`의 글이 든 결과 대화가 뜨고, 확인 뒤 닫힌다.
   - **미저장 문서와 열린 대화**
     - 문서 확인 대화가 먼저 뜬다.
     - "취소"면 대화가 Open 그대로이고 닫기 명령이 0회다.
     - "저장하지 않고 닫기"면 그다음 대화 닫기 단계로 간다. "저장하고 닫기"면 저장이 끝난 뒤 간다.
   - **이미 Closing**(패널의 닫기를 누른 뒤): 창 닫기가 닫기 명령을 다시 보내지 않고 Ended를 기다린다.
   - **기다리는 중 다시 요청**
     - 두 단추의 대화가 뜬다.
     - "기다리기"면 창과 대기가 남는다.
     - "기다리지 않고 닫기"면 결과 대화 없이 창이 닫힌다. 정리 완료라는 글이 없다.
   - 메뉴 "종료"도 창의 닫기 요청과 같다. 보조 영역을 닫아도 대화 단계가 바뀌지 않는다.
6. **키**(결정 4)
   - 대화 뷰의 키가 `install_text_input_keymap`보다 먼저 등록된다.
   - 대화 패널 안에서 Shift+Alt+A가 대기 중 권한 하나에 한 번 닿는다. 주입 backend의 권한 장면으로 확인한다.
   - 새 앱 바인딩이 없다.
7. **기존 시험**(결정 6): 문제 3의 시험이 단정의 뜻 그대로 통과한다. 찾는 방법을 바꾼 것은 보고서에 적는다.
8. **사용자 확인 필요 점검표**(README, 10분)
   - **준비**
     - 이 작업이 병합된 main에서 워크스페이스를 빌드한 `target\debug`(또는 `release`)의 `hbstudio.exe`를 쓴다.
     - 같은 폴더에 `hbs_knowledge_mcp.exe`가 있는지 본다.
   - **3분 — 배치**
     - 보조 영역(오른쪽 아래)에 "AI 대화" 탭이 있다.
     - 좁은 창과 높은 DPI에서 머리·입력·단추가 잘리지 않는다.
     - `Ctrl+Alt+→`·`Ctrl+Alt+←`로 보조 영역에 가고, 그 안에서 Tab이 돈다.
   - **2분 — 고르기**
     - 에이전트 경로를 설정하지 않은 상태에서 세 에이전트 단추가 사용 불가 이유와 함께 비활성이다.
     - 설정한 에이전트는 확인 카드까지 가고, MCP 상속 문장과 "연동 미검증"이 보인다.
     - 카드에서 취소하면 아무것도 띄우지 않는다.
   - **5분 — 닫기**
     - 미저장 문서를 둔 채 X를 누른다. 문서 확인이 먼저다. 취소하면 패널의 대화 상태가 그대로다.
     - 실제 대화의 열기와 닫기는 선택이다. 사용자가 원할 때만, 확인 카드의 MCP 상속 문장을 읽은 뒤 한다. 띄운 에이전트는 사용자의 기존 설정과 그 안의 MCP 서버를 물려받는다.
       - 연 경우: 대화를 연 채 X를 누르면 대화가 닫힌 뒤 창이 닫힌다.
       - 정리하지 못한 것이 있으면 결과 대화에 단계와 남은 경로가 보인다.
9. **보고서에 적을 것**
   - 등록 표(영역·제목·생성 함수)
   - 시작 차례와 주입의 꼴
   - 지식 통로 경로를 얻는 규칙과 실패 때의 문구
   - 닫기 단계의 상태 그림(문서 단계 → 대화 닫기 → 결과 대화 → 닫음, 기다리는 중의 재요청)과 각 대화 상자의 글
   - 바꾼 시험과 이유, 시험의 수와 시간, gate의 시간
   - gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 대화 서비스 해제, backend Drop, 앱 종료를 정리 완료로 쓰지 않는다. "필요 없음"을 삭제의 증거로 쓰지 않는다(17.2·17.6절).
- 닫기 명령을 보낸 것을 대화가 끝난 것으로 쓰지 않는다. 끝은 Ended 관찰이다.
- 격리 옵션 전달이나 확인 카드를 격리·MCP 상속 차단의 증거로 쓰지 않는다(ADR 0012). 실제 에이전트와 지식 통로의 동작은 연동 미검증이다.
- 지식 통로 실행 파일이 옆에 있다고 열기가 될 것이라 쓰지 않는다. 경로 검사는 열기 때다.
- 주입 backend의 동작을 실제 에이전트의 동작처럼 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T117-assembly-4\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T117-assembly-4\brief.md`
- 창의 마지막 줄: `REPORT T117 r1 <커밋> gate=PASS|FAIL`
