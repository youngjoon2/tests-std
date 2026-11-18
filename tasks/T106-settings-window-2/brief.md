# T106 설정 창 2차: Zed 설정 창 기준의 짜임·컨트롤·창 안의 키 (`hbs_view_settings`)
- task: T106-settings-window-2 | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T106-settings-window-2 | base: main@c99e3d56d5db274b2c2f9d9492c7a4a30787f65d | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체

기준은 main c99e3d5(T103 조립 2차 병합 뒤)다. 이 초안은 그 main의 코드와 접점 문서로 대조했다(`reviewer.md` 2절).
- **표면**: 기대는 표면을 코드로 확인했다(문제 3).
- **의존**: dev 의존과 견본·시험이 쓰는 크레이트까지 지금 매니페스트로 충분하다.
- **경로 밖 시험**: T103의 `hbstudio` 시험이 지금 설정 패널의 Tab 순서에 기댄다(문제 2). 그 시험 파일만 수정 가능 경로에 넣었다.

dev-b의 T105(`hbs_view_slot`, `hbs_project`의 catalog 읽기, `hbs_project.md`)와 경로가 겹치지 않는다.

나눔: `hbstudio`의 제품 코드는 고치지 않는다. 이 작업이 더하는 키 등록 함수를 실행 파일이 부르는 한 줄은 조립 3차의 일이다.

## 문제

1. **설정 화면이 Zed 설정 창의 짜임이 아니다**
   - 사용자 지시(2026-11-18) "설정창은 zed를 벤치마킹하면돼"와 ADR 0015 결정 5, `ux.md` 11절은 다음을 기준으로 정했다.
     - `Ctrl+,`로 여는 별도 창, `Escape`·`Ctrl+W`로 닫기
     - 왼쪽 범주와 오른쪽 항목, 검색 칸(`Ctrl+F`)
     - 고르기(dropdown), 숫자 칸과 +/- stepper, 글 칸
     - 항목마다 기본값으로, 경고 배너
   - T103이 별도 창에 지금 패널을 그대로 넣었다. 그 패널은 한 줄 목록에 "모양"·"연동" 머리 글이 있고, 테마는 단추 셋, 글꼴은 −1px/+1px 단추, 파일 상태는 머리의 줄이다.
   - 차이표: 조율 폴더 `notes\drafts\docs-settings\README.md` 3.3절
2. **경로 밖의 기존 시험이 지금의 Tab 순서에 기댄다**(main `crates\hbstudio\src\assembly_tests.rs`)
   - `settings_keyboard_edits_update_both_windows_through_one_service`: "reload, system, light"(`tab tab tab enter`)와 "dark, reset theme, UI minus, UI plus"(`tab`×4 `enter`)로 컨트롤을 찾는다.
   - `closing_settings_discards_unconfirmed_path_input`: "eleven buttons, then the first path TextInput"(`tab`×12)
   - `settings_shortcut_reloads_each_open_and_focuses_one_window`
     - 창을 열면 `SettingsPanel::focus_handle`이 포커스이고, Tab 하나로 영역 안의 컨트롤에 들어간다.
     - 설정 창 안의 `ctrl-,`는 무반응이다(Shell 문맥 없음).
   - 설정 창이 `Token::PanelBackground`를 그린다.
   - `settings_close_keeps_main_and_main_close_removes_settings`
     - `window.remove_window()`로 닫으면 `Studio.settings_window`가 비고 주 창은 그대로다.
     - 주 창을 닫으면 설정 창도 닫힌다.
3. **지금 표면**(main c99e3d5와 대조했다)
   - **실행 파일**(`hbstudio\src\settings_window.rs`, `assembly.rs`)
     - `WindowHandle<SettingsPanel>`을 보관한다. 창의 뿌리가 `SettingsPanel`이다.
     - `SettingsPanel::new(service, appearance, "설정", window, cx)`로 만들고 `Focusable::focus_handle`로 포커스를 준다.
     - 열기와 앞으로 가져오기마다 `Reload`를 보낸다.
     - `cx.on_window_closed`가 닫힌 설정 창의 핸들을 지운다. 그래서 패널이 스스로 `window.remove_window()`로 닫아도 실행 파일은 그대로 맞다.
     - `SettingsAppearance`, `SettingsStatus`도 쓴다.
   - **설정 뷰**(`hbs_view_settings`)
     - 공개: `SettingsAppearance::new`, `SettingsPanel::new`, `impl Focusable for SettingsPanel`, `SettingsStatus::new`·`text()`
     - 키 바인딩이 없다(접점 문서 "이 뷰의 키 바인딩은 없으며"). 견본 `examples\settings.rs`(`test = true`)가 있다.
   - **설정 모델**: `SettingsCommand::{Reload, Set(SettingKey, Option<SettingValue>), StepFont(SettingKey, i32)}`
     - 글꼴은 12~24의 정수이고 범위 밖은 모델이 거절한다(접점 문서 "파일 형식").
     - Codex의 세 칸 판정은 `codex_availability()`(T096)다.
   - **키트**: `Menu`(`toggle`·`set_entries`·`MenuSelected`), `ComboBox`, `TextInput`, `Button`, `VirtualList`, `TabBar`, `StatusLabel`, `TruncatedLabel`, `FocusRegion`, `restore_hidden_focus`, 키 등록 의무(T058)
   - **매니페스트**: 일반 의존 gpui·`hbs_ui`·`hbs_project`. dev 의존 gpui `test-support`·`gpui_platform`. 견본 `settings`(`test = true`)

정해진 것(다시 정하지 않는다)
- **설정 모델의 뜻은 그대로다**(ST-6)
  - 바로 반영·바로 저장
  - 깨진 파일과 잘못된 값은 원문과 이유를 보이고, 고치기 전에는 파일을 덮어쓰지 않는다.
  - 모르는 키를 보존한다.
  - 잘못된 모양 설정은 기본값으로 그리되 그 사실을 계속 보인다. 잘못된 경로 설정은 사용 불가(설정 오류)다.
- **설정은 `quality-rules.md` 2장의 아홉뿐이다**(ADR 0015). 화면이 설정을 더하지 않는다.
- **따르지 않는 것**(ADR 0015 결정 5): 사용자·프로젝트 파일 전환, 창 안에서 JSON 열기, 키맵 편집기
- **확정하지 않은 입력은 창을 닫으면 사라진다**(T103 결정 2). 닫기 확인에 넣지 않는다.

## 목표

1. 설정 창이 왼쪽 범주, 오른쪽 항목, 위의 검색 칸과 경고 배너로 짜인다.
2. 테마는 고르기, 글꼴은 숫자 칸과 stepper, 경로는 글 칸이고, 항목마다 기본값으로가 있다.
3. 창 안에서 `Escape`·`Ctrl+W`가 창을 닫고 `Ctrl+F`가 검색 칸으로 간다. 입력과 고르기 중의 `Escape`는 그것을 먼저 취소한다.
4. 실행 파일과의 계약(생성 서명, 뿌리 타입, 포커스, 닫기)이 그대로다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_view_settings`의 짜임·컨트롤·창 안의 키, 그 시험과 견본, 설정 접점 문서의 뷰 문장
   - `hbstudio`: 제품 코드는 바꾸지 않는다. 문제 2의 시험은 컨트롤을 찾는 방법(키 순서 등)만 새 짜임에 맞게 고친다. 각 시험이 단정하는 뜻은 그대로다.
   - **조립 3차**: 실행 파일이 이 작업의 키 등록 함수를 부르는 한 줄. 그 전에는 실행 파일의 설정 창에서 새 키가 듣지 않는다. 견본에서는 듣는다.
   - `hbs_project`(설정 모델), `hbs_ui`(키트), 다른 뷰는 바꾸지 않는다. 키트에 없는 컨트롤이 꼭 필요하면 멈추고 보고한다.
2. **실행 파일과의 계약을 지킨다**
   - `SettingsPanel::new(service, appearance, banner, window, cx)`의 서명과 뜻, 창의 뿌리 타입 `SettingsPanel`을 그대로 둔다.
   - `Focusable::focus_handle`(창에 들어오면 패널 영역, Tab 하나로 안의 컨트롤)과 `SettingsAppearance`·`SettingsStatus`의 서명·뜻도 그대로다.
   - 더하는 것: 공개 키 등록 함수 하나(예: `install_keymap(cx)`). 문맥이 있고 `install_text_input_keymap`보다 먼저 불릴 수 있다. 예약 키와 셸 키를 쓰지 않는다.
3. **짜임**(ADR 0015 결정 5, `ux.md` 11절)
   - **위**: 검색 칸. 그 아래 경고 배너(파일이 깨짐, 잘못된 값, 자리를 모름, 저장 실패). 배너는 지금 머리의 파일·저장 상태를 옮긴 것이고 문구의 뜻은 그대로다.
   - **왼쪽 범주**: "모양", "연동", 그리고 파일 상태(경로, 다시 읽기)와 "이 버전이 모르는 설정"을 보일 자리. 그 자리를 범주로 둘지 다른 곳에 둘지는 네가 제안한다(`ux.md` 11절).
   - **오른쪽**: 고른 범주의 항목. 항목마다 이름, 설명(도움말·적용 시점), 컨트롤, 상태, "기본값으로"가 있다.
   - **검색**
     - 친 글자가 항목 이름이나 설명에 든 항목을 범주와 상관없이 보인다. 지우면 범주 보기로 돌아간다. 맞는 항목이 없으면 그 문구다.
     - 비교 규칙은 네가 정해 적는다. 한글은 그대로 견주고 ASCII 대소문자만 무시하기를 권한다.
     - 모르는 설정을 검색 대상에 넣을지도 적는다.
4. **컨트롤**
   - **테마 모드**: 고르기(dropdown. 키트의 `Menu` 등)다. 고르면 `Set(Theme, ..)`다.
   - **글꼴 크기 둘**
     - 숫자 칸과 −/+ stepper다. stepper는 지금처럼 `StepFont`다. 숫자 칸의 확정은 `Set(.., Font(n))`이다.
     - 12~24 밖이나 숫자가 아닌 입력은 모델의 거절 이유를 그대로 보인다. 화면이 범위에 잘라 맞추지 않는다.
   - **경로 여섯**: 글 칸이다. 지금의 도움말, 경로 상태, Codex 세 칸 판정을 그대로 보인다.
   - **기본값으로**: 항목마다 있다(`Set(key, None)`).
   - **바뀐 항목 표시**: 파일에 값이 있는 항목에 표시할지는 네가 제안한다(Zed의 모양은 미확인, 참고서 3.2절).
   - 파일 고르기 대화상자는 넣지 않는다(ADR 0015 "정하지 않은 것" 3). 보고서에 제안만 적는다.
5. **창 안의 키**(문맥은 네가 정한다. 예: `HbsSettings`)
   - **`Escape`**
     - 글 칸에서 확정하지 않은 입력이 있으면 지금처럼 그 입력을 취소한다.
     - 고르기가 열려 있으면 그것을 닫는다.
     - 그 밖이면 창을 닫는다.
     - 조합 중의 `Escape`·`Enter`는 키트의 규칙 그대로다.
   - **`Ctrl+W`**: 창을 닫는다.
   - **`Ctrl+F`**: 검색 칸으로 간다.
   - 창 닫기는 패널이 `window.remove_window()`를 부르는 것이다. 실행 파일의 `on_window_closed`가 핸들을 지운다(문제 3). 확정하지 않은 입력은 사라진다.
   - 설정 창 안의 `Ctrl+,`는 지금처럼 무반응이다(T103의 시험).
   - Tab 순서는 검색 칸 → 범주 → 항목 차례이고 패널 영역 안에서 돈다.
6. **문구와 상태**: 지금의 문구 표(presentation)의 뜻을 바꾸지 않는다. 옮기거나 짧게 할 때는 고정 어휘(`ux.md` 3절)를 지킨다. 실행해 보지 않은 경로를 "확인됨"처럼 보이지 않는다.
7. **비용**
   - render 안에 IO·해석·정렬이 없다(PF-1). 검색 걸러내기와 문구 준비는 render 밖에서 한다.
   - 모르는 설정은 수천 개일 수 있다(파일 한도 1 MiB). 그 목록은 지금처럼 가상 목록이다. 검색이 그것을 대상으로 하면 1 ms를 넘을 수 있는지 재고, 넘으면 백그라운드에서 한다(PF-3).
8. **견본**: `examples\settings.rs`를 새 짜임으로 고친다. 새 키 등록 함수를 견본이 직접 불러 키도 점검할 수 있게 한다. 실제 사용자 폴더를 쓰지 않는 지금 규칙은 그대로다.
9. **접점 문서**: `docs\interfaces\hbs_project_settings.md`의 뷰 문장(키 바인딩 없음, 짜임, 견본)을 바뀐 사실에 맞게 고친다. 모델 부분은 그대로다.
10. **담당과 리뷰.** 담당은 dev-b(UI)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 3절(창·입력·화면 읽기 금지), 4절 규칙 4, 8절, 9절
- ADR 0009, ADR 0015(결정 5)
- `docs\spec\ux.md` 3절(고정 어휘), 9절(스타일), 11절(설정 화면)
- `docs\spec\zed-reference.md` 3.2절(설정 창과 키), 3.5절(Zed와 다르게 할 것)
- `docs\architecture\quality-rules.md` 2장(ST-1·ST-3·ST-6), PF-1·PF-3, TS-1·TS-12
- `docs\interfaces\hbs_project_settings.md` 전부, `docs\interfaces\hbs_ui.md`(T058 키 등록 의무, 콤보박스·메뉴·목록)
- 조율 폴더 `notes\drafts\docs-settings\README.md` 3.3절(차이표), `tasks\T067-settings\report-r2.md`
- `crates\hbstudio\src\settings_window.rs`, `assembly.rs`, `assembly_tests.rs`의 설정 창 시험

## 제약

### 수정 가능 경로
- crates/hbs_view_settings/**
- crates/hbstudio/src/assembly_tests.rs (설정 창 시험의 컨트롤 찾기만. 결정 1)
- docs/interfaces/hbs_project_settings.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project_settings.md (뷰 문장만. 모델 부분은 그대로)

### 접점
- 쓰는 접점: 설정(설정 접점: 서비스와 명령, 그대로), 위젯 키트(접점 3)
- 제안할 접점: 설정 뷰에 키 등록 함수 하나(더하기). 조립 3차가 부른다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main): 일반 의존 gpui·`hbs_ui`·`hbs_project`, dev 의존 gpui `test-support`·`gpui_platform`(견본의 실제 창)으로 충분하다. 검색 걸러내기에 외부 크레이트를 쓰지 않는다.

### 범위 밖
- `hbstudio`의 제품 코드(키 등록 함수 부르기는 조립 3차)
- 설정 모델(`hbs_project::settings`)과 키트(`hbs_ui`)의 변경
- 새 설정, 파일 고르기 대화상자, 창 안 JSON 열기, 사용자·프로젝트 파일 전환
- 설정 창의 위치·크기 기억(UI 상태, ST-1)

### 그 밖의 제약
- **경로 밖의 기대를 지킨다**: 문제 2의 T103 시험이 단정하는 뜻(열기·앞으로 가져오기마다 Reload, 포커스와 Tab 진입, 두 창이 한 서비스, 닫을 때 입력 버림, `Ctrl+,` 무반응, `PanelBackground`, 창 닫기와 주 창 닫기)이 그대로 통과한다. 고치는 것은 컨트롤을 찾는 방법뿐이고, 무엇을 바꿨는지 보고서에 적는다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·IME 사건은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다(`AGENTS.md` 3절). 실행 파일과 견본을 띄우지 않는다.
- **사용자 정보**: 시험과 견본은 실제 사용자 폴더(Roaming·Local AppData)를 쓰지 않는다(TS-12, T067).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 수정 가능 경로뿐이다. `hbstudio`의 제품 코드, 매니페스트, lock이 그대로다. `hbstudio`의 바뀐 시험은 컨트롤 찾기뿐이고 단정의 뜻이 그대로다(리뷰어가 diff로 확인).
2. **계약**(결정 2): `SettingsPanel::new`의 서명, 창의 뿌리 타입, `Focusable`, `SettingsAppearance`·`SettingsStatus`가 그대로다. 문제 2의 시험이 모두 통과한다.
3. **짜임**(결정 3)
   - 범주를 고르면 오른쪽이 그 항목이다.
   - 검색에 친 글자가 이름·설명에 든 항목만 범주와 상관없이 나온다. 지우면 범주 보기다. 없으면 그 문구다. 한글과 ASCII 대소문자 비교가 적은 규칙대로다.
   - 깨진 파일, 잘못된 값, 자리를 모름, 저장 실패가 배너에 원문·이유와 함께 보인다.
4. **컨트롤**(결정 4)
   - 테마를 고르면 바로 반영·저장된다.
   - 글꼴 숫자 칸에 18을 확정하면 18이다. 30·"abc"는 모델의 거절 이유가 보이고 파일이 그대로다. stepper는 지금처럼 한 걸음이다.
   - 경로 칸의 확정·취소·거절과 상태가 지금과 같다.
   - 항목마다 기본값으로가 된다.
   - 모르는 설정은 보존되고 보인다.
5. **키**(결정 5)
   - 확정하지 않은 입력이 있으면 `Escape`가 그 입력을 취소하고 창은 남는다.
   - 고르기가 열려 있으면 `Escape`가 그것만 닫는다.
   - 그 밖의 `Escape`와 `Ctrl+W`는 창을 닫는다.
   - `Ctrl+F`는 검색 칸으로 간다.
   - 조합 중 `Escape`·`Enter`는 키트의 규칙대로다(시험 플랫폼의 IME 사건).
   - 새 바인딩은 문맥이 있고 `install_text_input_keymap`보다 먼저 등록된다.
6. **비용**: 모르는 설정 수천 개에서 만드는 행이 보이는 범위에 비례한다. 검색 걸러내기가 render 밖이다.
7. **견본**: 새 짜임과 키로 동작한다(`test = true`의 컴파일과 시험).
8. **사용자 확인 필요 점검표**(10분)
   - 견본으로 볼 것: 범주, 검색, 테마 고르기, 글꼴 숫자 칸과 stepper, 경로 칸, 기본값으로, 배너, `Escape`·`Ctrl+W`·`Ctrl+F`, 한글 입력, 높은 DPI
   - 실행 파일에서 볼 것: `Ctrl+,`로 열기·닫기, 테마·글꼴 변경이 주 창에 반영됨. 새 키는 조립 3차 뒤다.
9. 접점 문서(결정 9)가 바뀐 사실에 맞다. 보고서에 짜임과 키 표, 문구 표와 근거, 바꾼 `hbstudio` 시험과 이유, 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- Zed 설정 창의 세부(기본값 되돌리기의 자리, 바뀐 항목 표시, 검색 규칙)를 확인된 사실처럼 쓰지 않는다. 참고서가 미확인으로 적었다.
- 경로 칸의 파일이 있다는 것을 그 프로그램이 맞다거나 실행된다는 뜻으로 쓰지 않는다.
- 시험 플랫폼의 입력·그리기가 실제 Windows와 같다고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T106-settings-window-2\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T106-settings-window-2\brief.md`
- 창의 마지막 줄: `REPORT T106 r1 <커밋> gate=PASS|FAIL`
