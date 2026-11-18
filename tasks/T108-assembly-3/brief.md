# T108 조립 3차: 명령 설명·검사 패널 등록, 설정 창의 키, 닫기 확인에 슬롯 입력 (`hbstudio`)
- task: T108-assembly-3 | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T108-assembly-3 | base: main@5562b1b8c19177fc0a29dc1a58292e905a034089 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체

기준 main에는 T104(검사 패널 1차, 새 `hbs_view_problems`), T105(슬롯 편집 1부), T106(설정 창 2차)이 있다. 셋 다 main 5562b1b에 병합되어 있다.

이 초안은 main 5562b1b의 코드로 다시 대조했다(`reviewer.md` 2절).
- **표면**: 기대는 표면을 병합된 코드로 확인했다(문제 3): T106의 `hbs_view_settings::install_keymap`, T104의 사유 문구, T105의 `SlotPanel::uncommitted_documents`
- **의존**: 새 일반 의존 둘. dev 의존은 지금 그대로이고, 시험이 쓰면 순수 계층과 `futures`를 더할 수 있다(승인된 의존성 변경). 견본은 없다.
- **경로 밖 시험**: 이 작업은 뷰·셸·키트·모델을 바꾸지 않아 경로 밖 시험에 영향이 없다. 경로 안의 T073·T103·T106 시험이 새 패널과 새 키 때문에 흔들릴 자리는 문제 2에 적었다.
- **겹침**: 진행 중인 T107(C1 연결 모델, dev-a)은 `hbs_project`만 고친다. 이 작업과 경로가 겹치지 않는다. 실행 서비스를 여는 일은 T107이 정하므로 이 작업은 열지 않는다(결정 3).

나눔: 실행 파일의 조립만 한다(overview 4장). 화면을 그리는 코드는 뷰와 키트에 있다. 뷰가 모자라면 고치지 말고 멈추고 보고한다.

## 문제

1. **앞 작업들이 실행 파일에 잇는 일을 이 작업에 넘겼다**
   - T100: 명령 설명 패널(`hbs_view_command`)을 등록하고 지식 공급을 넘기는 일, 대역의 `classified`·`next-offset`·`next-part`로 하는 실제 점검
   - T104: 검사 패널(`hbs_view_problems`)을 아래 영역에 등록하는 일, 앱과 대역으로 하는 점검
   - T105: 슬롯 뷰의 확정하지 않은 입력을 `CloseGuard`가 묻게 잇는 일(T105 결정 9). 그 전에는 슬롯 카드의 확정하지 않은 입력이 닫기 대화에 들지 않는다.
   - T106: 설정 창 안의 키(`Escape`, `Ctrl+W`, `Ctrl+F`)를 등록하는 함수를 실행 파일이 부르는 일. 그 전에는 실행 파일의 설정 창에서 새 키가 듣지 않는다.
2. **경로 안의 기존 시험이 새 패널 때문에 흔들릴 수 있다**(main `crates\hbstudio\src\`)
   - `assembly_tests.rs`의 `assert_registered_panel_paint`
     - 가운데 탭 막대를 키트 탭 막대의 고정 그리기 이름 `tab-bar`로 찾아 누른다. 그다음 `home`·`right`·`end`로 원문·슬롯·다이어그램을 고른다.
     - 셸은 아래 영역에 패널이 하나라도 있으면 그 영역의 탭 막대도 그린다(`hbs_shell` shell.rs의 region: Center와 Bottom은 패널이 하나여도 막대를 보인다). 오른쪽 영역은 패널이 둘 이상일 때만 그린다.
     - 그래서 검사 패널을 등록하면 `tab-bar`가 둘이 된다. 그 이름이 어느 막대를 가리킬지 보장되지 않는다.
   - `assembly_tests.rs`의 같은 함수가 왼쪽 영역에서 탐색 패널의 바탕 사각형을 단정한다. 오른쪽 영역이 열려도 왼쪽 사각형이 그대로인지 확인한다.
   - `tests.rs`의 메뉴 시험: `ctrl-alt-m home enter`로 첫 메뉴 "폴더 열기…"를 고른다.
   - `close\tests.rs`(T073): 확정하지 않은 원문 입력에서 대화에 `DRAFT` 상수의 글과 문서 이름이 있고 "저장하고 닫기"가 없다. 시험은 상수를 쓰므로 글을 바꿔도 깨지지 않는다. 뜻은 그대로여야 한다.
   - 설정 창 시험(T103이 쓰고 T106이 컨트롤 찾기를 고친 것)
     - 단정: 열기·앞으로 가져오기마다 Reload, 포커스와 Tab 진입, 창 안의 `Ctrl+,` 무반응, 닫을 때 입력 버림, 창 닫기와 주 창 닫기
     - T106 뒤의 찾기: `settings_keyboard_edits_update_both_windows_through_one_service`는 Tab 다섯(검색 칸, 범주 셋, 테마 메뉴)과 Enter로 메뉴를 열고 `down enter`로 고른다. `closing_settings_discards_unconfirmed_path_input`은 Tab 셋과 Enter로 연동 범주를 고르고 Tab 둘로 첫 경로 칸에 간다.
     - 이 시험들은 지금 설정 뷰의 키 없이 돈다. 이 작업이 `HbsSettings`의 `escape`·`ctrl-w`·`ctrl-f`를 등록해도 Tab·Enter·`down`·입력은 그대로여야 한다. 시험이 `Escape`를 누르면 창이 닫힐 수 있으니, 시험을 고칠 때 주의한다.
3. **지금 표면**(main 5562b1b와 대조했다)
   - **실행 파일**(`hbstudio\src\assembly.rs`)
     - `initialize_workspace`가 키 등록 함수들을 부르고 마지막에 `hbs_ui::install_text_input_keymap`을 부른다. 그 뒤에는 어떤 앱·뷰 바인딩도 등록하지 않는다.
     - `registry(workspace, settings, knowledge, appearance, close)`가 패널·상태 항목·메뉴를 등록한다.
     - 원문 패널의 생성 콜백이 `close.set_source(view)`를 부른다. 시험 빌드는 `Studio.views`에 각 뷰를 보관한다.
     - `Studio._knowledge`가 지식 공급(`Entity<KnowledgeSupply>`)을 보관한다.
   - **닫기 확인**(`hbstudio\src\close.rs`): `CloseGuard`는 `set_source`로 원문 뷰를 받는다. `drafts()`가 `SourceView::uncommitted_documents()`만 묻는다. 확정 전 입력이 있으면 "저장하고 닫기" 없이 취소·"저장하지 않고 닫기"와 안내(`DRAFT`)를 보인다.
   - **명령 설명**(main, T100): `hbs_view_command::create(workspace, supply, appearance, window, cx) -> Entity<CommandPanel>`. 키 바인딩이 없다. README의 등록 예는 `Panel::new("command", "명령 설명", Region::Right, ..)`다.
   - **검사**(T104, main): `hbs_view_problems::create(workspace, appearance, window, cx) -> Entity<ProblemsPanel>`
     - 키 바인딩이 없다. 문서 주석의 등록 예는 `Panel::new("problems", "검사", Region::Bottom, ..)`다.
     - hilbench 검사 목록은 `Project::run()`이 열려 있을 때만 그 `RunService::inspections(cx)`를 쓴다. 없으면 사유 "사용 불가(실행 서비스가 열리지 않음)"와 상태 "결과 없음 · 연동 미검증"이다(presentation.rs, 그 시험). Studio 검사 목록은 문서의 파생 모델에서 와서 실행 서비스와 상관없다.
   - **슬롯**(T105, main): `SlotPanel::uncommitted_documents() -> Vec<Entity<OpenDocument>>`(`panel\editing.rs`)
     - 다음 문서를 한 번씩 알린다.
       - 확정하지 않은 입력(조합 포함)
       - 미리보기가 계산 중·준비됨·낡음·제출됨인 문서
       - receipt를 기다리는 제출
     - 보이는 문서를 바꿔도 제출된 문서는 receipt까지 남는다.
     - 문서 주석: "Composition must connect this query to CloseGuard".
     - `create`의 서명은 그대로다.
   - **설정 창 키**(T106, main): `hbs_view_settings::install_keymap(cx)`(lib.rs에서 다시 내보냄)
     - 바인딩은 문맥 `HbsSettings`의 셋이다: `escape`(DismissSettings), `ctrl-w`(CloseSettings), `ctrl-f`(SearchSettings).
     - 문서 주석: "Register before `hbs_ui::install_text_input_keymap`, once at app startup".
     - 설정 접점 문서: "실행 파일에서 이 함수를 부르는 연결은 조립 3차의 범위다". 키 표는 "설정 뷰의 짜임과 조작 (T106)" 절이다.
     - 실행 파일에는 이름이 같은 `settings_window::install_keymap`(셸 문맥의 `Ctrl+,`로 창 열기)이 따로 있다. 둘 다 부른다.
     - 창 닫기는 패널의 `window.remove_window()`이고, 실행 파일의 `on_window_closed`가 핸들을 지운다.
   - **실행 서비스와 연결**(접점 2 문서 9.3·10.6·19.1절, 결정 기록 55)
     - hilbench 검사는 `RunModel`의 연결된 세션이 있어야 보낸다. 연결은 사용자의 명시적 연결(`connect`)이고, 상태 폴더가 준비되어 있어야 한다.
     - 결정 기록 55가 상태 폴더(Local AppData 아래 `hbstudio\run-state`)와 명시적 연결을 정했다.
     - 실행 서비스를 여는 일, 연결, 지식 잇기는 T107(C1 연결 모델, `hbs_project`)이 만든다. 실행 파일에 잇는 것은 그 뒤의 C2다.

## 목표

1. 명령 설명 패널이 오른쪽에, 검사 패널이 아래에 등록되어 보인다.
2. 설정 창 안에서 `Escape`·`Ctrl+W`·`Ctrl+F`가 실행 파일에서도 듣는다.
3. 슬롯 카드의 확정하지 않은 입력과 반영하지 않은 미리보기가 닫기 확인에 든다.
4. 앞 작업들이 넘긴 대역 점검을 사용자 점검표 하나로 모은다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbstudio`의 조립과 그 시험, 매니페스트 두 줄
   - 뷰(`hbs_view_*`), 셸, 키트, 모델(`hbs_project`)은 바꾸지 않는다. 모자라면 멈추고 보고한다.
2. **명령 설명 패널**
   - 오른쪽 영역(`Region::Right`)에 "명령 설명"으로 등록한다(`ux.md` 패널 표: 명령 설명은 우측).
   - 생성 함수에 그 창의 `Workspace`, `Studio`가 가진 지식 공급, 그 창의 모양 객체를 넘긴다. 새 지식 공급을 만들지 않는다.
3. **검사 패널**
   - 아래 영역(`Region::Bottom`)에 "검사"로 등록한다(`ux.md` 패널 표: 검사는 하단).
   - **이 작업은 실행 서비스를 열지 않는다.** 그래서 hilbench 검사 목록은 패널의 문구 그대로 "사용 불가(실행 서비스가 열리지 않음)"이고, Studio 검사 목록은 동작한다.
   - 이유
     - 실행 서비스 열기, 연결, 검사 서비스에 지식 잇기(`set_knowledge`)는 T107의 연결 모델이 한다. 실행 파일에 잇는 것은 C2다(결정 기록 55).
     - 이 작업이 따로 열면 그 모델과 겹친다. `open_run`은 프로젝트당 하나라 상태 폴더를 둘이 다르게 줄 수 없다.
   - 보고서에 그 사실을 적는다.
4. **설정 창의 키**
   - `hbs_view_settings::install_keymap(cx)`를 다른 키 등록 함수들과 함께 부른다. `install_text_input_keymap`보다 먼저다.
   - 실행 파일의 `settings_window::install_keymap`(`Ctrl+,`)은 그대로 둔다.
   - 설정 창 안의 `Ctrl+,`는 지금처럼 무반응이다.
5. **닫기 확인에 슬롯 입력**
   - 슬롯 패널의 생성 콜백이 그 뷰를 `CloseGuard`에 넘긴다(원문 뷰와 같은 꼴).
   - `CloseGuard`는 원문 뷰와 슬롯 뷰의 조회를 함께 묻는다.
     - 같은 문서는 한 줄이다.
     - 확정 전 입력이 하나라도 있으면 지금처럼 "저장하고 닫기"가 없고 안내가 있다.
     - "저장하지 않고 닫기"는 아무것도 쓰지 않는다.
   - 안내 글(`DRAFT`)과 줄 표시("확정 전 입력")가 두 뷰를 함께 덮도록 고칠지는 네가 정한다. 지금 글은 "편집 중인 줄을…"이라 슬롯의 칸·미리보기를 말하지 않는다. 고정 어휘(`ux.md` 3절)를 지킨다.
   - 슬롯 패널이 아직 만들어지지 않았으면 물을 것이 없다.
6. **경로 안의 기존 시험을 지킨다**(문제 2)
   - 단정의 뜻은 그대로다.
   - 고쳐도 되는 것은 대상을 찾는 방법뿐이다(예: 가운데 탭 막대를 셸의 영역 사각형으로 찾기). 무엇을 왜 바꿨는지 보고서에 적는다.
   - 메뉴의 첫 항목은 그대로 "폴더 열기…"다. 이 작업은 메뉴를 더하지 않는다.
7. **비용과 시작**
   - 시작이 hilbench를 기다리지 않는다(PF-5).
   - 새 패널은 시작에 IO를 하지 않는다. 지식 공급의 조회는 지금처럼 프로젝트가 생길 때 한 번이다.
8. **담당과 리뷰.** 담당은 dev-b(UI)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 3절(창·입력·화면 읽기 금지, 실제 에이전트·hilbench 금지), 4절 규칙 2·4, 8절, 9절
- `docs\architecture\overview.md` 4장(실행 파일은 조립만), 5장
- `docs\spec\ux.md` 3절(고정 어휘), 패널 표(명령 설명·검사의 자리)
- `docs\architecture\quality-rules.md` 2장(설정은 아홉뿐), ST-6, FB-4, PF-5, TS-12
- `docs\interfaces\hbs_project.md` 9.3절(상태 폴더), 10.6절(실행 서비스), 13.1절(지식 공급의 조립 순서), 19.1절(검사 서비스의 조립 순서)
- `docs\interfaces\hbs_ui.md`(T058 키 등록 의무), 접점 4(셸) 문서의 영역과 탭 막대
- `crates\hbs_view_command\README.md`, `crates\hbs_view_problems\README.md`, `hbs_view_slot`의 `uncommitted_documents` 문서 주석
- `docs\interfaces\hbs_project_settings.md`의 키 등록 함수 문장과 "설정 뷰의 짜임과 조작 (T106)" 절
- `crates\hbstudio\src\assembly.rs`, `close.rs`, `assembly_tests.rs`, `tests.rs`, `close\tests.rs`
- 조율 폴더 `tasks\T100-command-panel\report-r4.md`, `tasks\T104-problems-panel\`의 마지막 보고서, `tasks\T105-slot-edit\`·`tasks\T106-settings-window-2\`의 마지막 보고서, `tasks\T103-assembly-2\report-r2.md`(사용자 점검표)
- `crates\hbs_hilbench_double\README.md`의 "지정과 호출"과 시나리오 표

## 제약

### 수정 가능 경로
- crates/hbstudio/**
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbstudio/Cargo.toml (일반 의존에 hbs_view_command, hbs_view_problems. 시험이 쓰면 dev 의존에 순수 계층의 경로 의존)
- Cargo.lock (hbstudio 항목의 의존 목록만. 새 패키지와 새 외부 패키지는 없다)

### 접점
- 쓰는 접점
  - 모델 계층(접점 2: `Workspace`, 명령 지식 공급, 문서)
  - 위젯 키트(접점 3: 모양 객체, 키 등록 의무)
  - 셸(접점 4: 영역과 등록)
  - 명령 설명·검사·슬롯·설정 뷰의 생성 함수와 공개 조회
- 제안할 접점: 없다

### 승인된 의존성 변경
- `hbstudio`의 일반 의존에 `hbs_view_command`, `hbs_view_problems`(경로 의존, 지금 줄들과 같은 꼴). gate가 실행 파일에서 뷰로의 의존을 허용한다.
- `hbstudio`의 dev 의존: 지금의 gpui `test-support` 그대로다. 다음은 시험이 쓰면 더해도 된다. 보고서에 무엇을 왜 더했는지 적는다.
  - 순수 계층(`hbs_doc`, `hbs_catalog`, `hbs_plan`)의 경로 의존
  - `futures`(=0.3.34, 기본 기능 없이 `std`·`async-await`·`executor`): `dependencies.md` futures 행이 UI 패키지의 시험·견본 dev 의존을 허용한다(결정 기록 54). `hbs_project`의 소비자 fixture가 oneshot·BoxFuture를 쓸 때다.
- 대조한 것(main)
  - `hbstudio`의 일반 의존에는 이미 `gpui_platform`, `hbs_project`, `hbs_shell`, `hbs_ui`와 뷰 다섯이 있다.
  - T103의 시험은 dev 의존 없이 `KnowledgeSupply::with_backend`와 `hbs_project`의 가짜 자료로 지식을 주입했다.
  - 이 작업은 견본 실행 파일을 두지 않는다.
- 바꾸지 않는 것
  - 워크스페이스 `Cargo.toml`(T104가 `hbs_view_problems`를 이미 더했다)
  - 다른 패키지의 매니페스트
  - 새 외부 패키지는 없다.

### 범위 밖
- 실행 서비스 열기, 검사 서비스에 지식 잇기, hilbench 연결 화면(T107 연결 모델과 C2, 결정 3)
- 뷰·셸·키트·모델의 변경
- 새 설정, 새 메뉴, 새 앱 키
- 지우기 미리보기의 raw 줄 표시와 슬롯 구조 명령(M2-C2)

### 그 밖의 제약
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭·IME 사건은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다(`AGENTS.md` 3절). 실행 파일을 띄우지 않는다.
- **프로세스**: 시험에서 hilbench, 대역 실행 파일, 실제 에이전트를 띄우지 않는다. 지식은 `KnowledgeSupply::with_backend`로 주입한다.
- **사용자 정보**: 시험은 실제 사용자 폴더(Roaming·Local AppData)를 쓰지 않는다. 지금처럼 `target\` 아래 자기 폴더를 쓰고 지운다(TS-12).
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 조립의 모양(함수 나눔, 시험 보관 칸)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 `crates/hbstudio/**`와 lock의 `hbstudio` 항목뿐이다. 매니페스트의 변경은 승인된 의존뿐이다. 뷰·셸·키트·모델이 그대로다.
2. **명령 설명**(결정 2)
   - 오른쪽 영역에 "명령 설명"이 등록되어 그려진다.
   - 그 패널이 `Studio`의 지식 공급과 같은 엔터티를 쓴다(시험으로 확인).
   - 주입한 지식이 불러와지면, 고른 행의 명령 정보가 그 지식의 것이다.
3. **검사**(결정 3)
   - 아래 영역에 "검사"가 등록되어 그려진다.
   - 열린 CSV의 Studio 검사 목록이 나온다.
   - hilbench 검사 목록은 패널의 사유 문구 "사용 불가(실행 서비스가 열리지 않음)"와 "결과 없음 · 연동 미검증"이다. PASS나 빈 결과처럼 보이지 않는다.
   - 실행 서비스가 열리지 않는다(`Project::run()`이 None).
4. **설정 창의 키**(결정 4)
   - 설정 창에서 확정하지 않은 입력이 없을 때 `Escape`와 `Ctrl+W`는 창을 닫는다. 주 창은 남고 `Studio.settings_window`가 빈다.
   - `Ctrl+F`가 검색 칸으로 간다.
   - 창 안의 `Ctrl+,`는 무반응이다.
   - 키 등록 순서: 설정 뷰의 바인딩이 `install_text_input_keymap`보다 먼저다(조합 중에는 듣지 않는다).
5. **닫기 확인**(결정 5)
   - 슬롯 카드에 확정하지 않은 입력이 있으면 창의 닫기 요청과 메뉴 "종료"에 대화가 뜬다. 문서 이름이 있고, "저장하고 닫기"가 없고, 안내가 있다.
   - 반영하지 않은 미리보기(계산 중·준비됨)에도 같다.
   - "취소"면 창과 입력이 남는다. "저장하지 않고 닫기"면 닫히고 파일이 그대로다.
   - 같은 문서에 원문 입력과 슬롯 입력이 함께 있으면 한 줄이다.
   - T073의 닫기 시험이 뜻을 바꾸지 않고 통과한다.
6. **기존 시험**(결정 6): 문제 2의 시험이 모두 단정의 뜻 그대로 통과한다. 찾는 방법을 바꾼 것은 보고서에 적는다.
7. **시작**: 설정 1이 없는 자리를 가리켜도 창이 뜨고, 새 패널이 그려진다(PF-5).
8. **사용자 확인 필요 점검표**(15분)
   - 준비
     - 이 작업이 병합된 main의 실행 파일
     - 빈 시험 폴더에 대역 `target\debug\hbs_hilbench_double.exe`를 세 이름으로 복사한다: `hbs_hilbench_double-classified.exe`, `hbs_hilbench_double-next-offset.exe`, `hbs_hilbench_double-next-part.exe`(대역 README "지정과 호출")
     - 대역의 `fixtures\classified.csv`를 그 폴더로 복사한다.
   - **4분 — 명령 설명과 대역(T100이 넘긴 것)**
     - 설정 1에 `-classified` 사본을 넣고 시험 폴더를 연다. 상태줄의 지식이 불러옴·대역 classified·연동 미검증인지 본다.
     - `classified.csv`의 행을 고르면 오른쪽 "명령 설명"에 그 명령의 정보와 대역·연동 미검증이 보인다.
     - 설정 1을 `-next-offset` 사본으로 바꾸고 상태줄의 새 대역 이름을 확인한다(필요하면 지식의 다시 불러오기). 카드가 "부분"이고 `next_offset` 원문이 보이며 이어 읽기 단추가 없다.
     - `-next-part`도 같다.
   - **3분 — 검사(T104가 넘긴 것)**
     - 아래 "검사"에서 Studio 검사 목록이 그 CSV의 진단을 보인다. 한 행을 깨뜨리면 목록이 새 revision으로 바뀐다.
     - hilbench 검사 목록은 "사용 불가(실행 서비스가 열리지 않음)"이다. 대역으로 하는 hilbench 검사는 연결 화면이 생긴 뒤의 점검이다.
   - **3분 — 닫기 확인**
     - 슬롯 카드의 칸에 글을 넣고 확정하지 않은 채 X를 누른다. "저장하고 닫기"가 없는 대화와 안내를 본다. 취소하면 입력이 남는다.
     - 미리보기를 띄운 채 메뉴 "종료"도 같다. "저장하지 않고 닫기" 뒤 파일이 그대로다.
   - **2분 — 설정 창의 키**: `Ctrl+,`로 열고 `Ctrl+F`, 경로 칸에 입력 중 `Escape`(입력만 취소), 다시 `Escape`(창 닫힘), `Ctrl+W`
   - **3분 — 배치·DPI**: 좁은 창과 높은 DPI에서 오른쪽·아래 영역의 글자, 탭, 툴팁, 셸의 영역 이동(`Ctrl+Alt+→`·`Ctrl+Alt+←`)과 영역 안의 Tab 순환
9. 보고서에 적을 것: 등록 표(영역·제목·생성 함수), 닫기 안내 글을 바꿨다면 그 글과 근거, 바꾼 시험과 이유, 실행 서비스를 열지 않은 사실과 그 결과로 보이는 문구, 시험의 수와 시간, gate의 시간. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 대역의 응답을 실제 hilbench의 동작처럼 쓰지 않는다. 대역 표시가 없다고 실제 hilbench라고 쓰지 않는다.
- hilbench 검사가 "사용 불가"인 것을 검사 통과나 문제 없음으로 쓰지 않는다.
- 시험 플랫폼의 입력·그리기가 실제 Windows와 같다고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T108-assembly-3\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T108-assembly-3\brief.md`
- 창의 마지막 줄: `REPORT T108 r1 <커밋> gate=PASS|FAIL`
