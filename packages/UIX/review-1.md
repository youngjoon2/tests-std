# UIX 검토 (몫 1: 키트, 셸, 조립, 설정)
- reviewed_commit: 82a541f18705ed173c94da54e8363be642b70226 | base: f67aa0aead6c9d4fb0580c4e31044b77849cfe40 | verdict: 수정 필요

(파일은 쓰지 않았다. `review.md`는 여러 검토 몫이 함께 쓰는 자리라 덮어쓰지 않으려고, 지시대로 본문 전체를 이 메시지에 넣는다.)

## 수행한 검증
- 읽은 것:
  - worktree의 `AGENTS.md`(Rev 20), UIX `brief.md`(추가 1~6), UIX-B `brief.md`의 「맡는 것」 표, `scope.txt`, UIX `report.md`
  - ADR 0046, 0050, 0051, 0052, 0053
  - 확정 견본 `ui-mock.html`, `button-depth.html`의 HTML·CSS 원본. 토큰, 그림자 값, 배수, MENUS, 상태 표시줄, 설정, 환영을 보았다.
- 몫 1의 diff(`f67aa0a...82a541f1`)를 끝까지 읽었다: `hbs_ui`, `hbs_shell`, `hbstudio`(장면 창 `examples/uix` 포함), `hbs_view_settings`, `hbs_view_welcome`, 워크스페이스 설정 파일과 그 시험, `hbs_station`. `hbs_runs`와 `hbs_assist`는 이 범위에서 바뀐 것이 없다.
- 직접 대조한 것:
  - `theme.rs`의 조작 색 알파가 두 견본의 rgba 값과 같다(`--sh-a`, `--hl`, `--hl-strong`, `--grad-top`, `--float-shadow`).
  - `hbs_shell/src/keymap.rs`는 바뀌지 않았다. Ctrl+Shift+F12와 F1~F11 등 키 표가 그대로다.
  - 메뉴 팝업과 머리 메뉴의 키 처리기는 Ctrl/Alt가 붙은 키를 통과시킨다. 그래서 메뉴가 열려 있어도 Ctrl+Shift+F12가 닿는다.
  - 안전 단추는 상태 표시줄에서 스크롤 행 앞에 고정되어 있다.
- 글꼴:
  - 커밋된 TTF 셋의 sha256과 바이트 수를 직접 계산했다. NOTICE와 보고의 값과 같다.
  - OFL 본문 둘의 머리(IBM, NAVER 저작권)를 확인했다.
  - D2Coding 출처를 웹으로 확인했다. `github.com/naver/d2codingfont`가 지금 `naver/d2-coding-font`로 이어지는 NAVER 조직의 같은 저장소이고, 최신 배포가 Ver 1.4.0이다.
- 장면 창이 ADR 0051 조건을 지키는지 코드로 확인했다:
  - 찍는 것: gpui `render_to_image`로 자기 창의 프레임만 그린다.
  - 입력과 활성화: 데스크톱 입력 합성 API와 창 목록·화면 읽기 API가 크레이트 전체에 없다. `BackgroundScene`일 때 `focus=false`이고 `activate_window`를 건너뛴다.
  - 앱의 자리: 설정, 배치, 최근 폴더, 사용자 팩, 신뢰·통전 루트를 모두 `target\uix\sessions\<id>\<장면>` 아래로 쥔다. 프로젝트는 fixture 사본이고, 이전 작업 폴더는 지우지 않고 보관한다.
  - 대화 장면은 모델에 직접 넣는다. 조립의 `accept_launch` 경로를 타지 않으므로 에이전트를 띄우지 않는다. 디버그·모니터 장면은 엔진 없이 fixture를 게시한다.
  - 장면 하나가 끝나면 프로세스가 `quit`한다. `capture.ps1`은 ASCII다.
- cargo와 gate는 돌리지 않았다(지시대로). 찍은 PNG는 보지 않았다.

## 수용 기준 대조
| 기준(몫 1 부분) | 판단 |
|---|---|
| 1. UC-1·2·13·14와 공통 모양, D·T | 구현되었다. 다만 견본과 다른 점 가운데 보고에 없는 것이 있다(F8, F9, F10). 그림은 확인하지 못했다. |
| 2. 메뉴 일곱·항목·키·꺼진 이유 = 팔레트 | 제목 표시줄 메뉴는 열 때 팔레트 행으로 다시 짓고 시험이 대조한다. 벤치 패널 머리 메뉴는 낡은 상태를 보인다(F1). 행마다 어떤 명령을 부르는지는 고정되지 않았다(F5). |
| 2. 영역마다 패널 하나·상태 표시줄 아이콘 | 맞다. 시험이 있다(`each_status_icon_selects_its_panel_and_repeating_it_closes_the_region` 등). |
| 2. 나뉜 고르기의 고른 칸 | 맞다(설정 입체감 칸의 사각형 색 시험, subview 띠). |
| 2. 단추와 떠 있는 면의 층·그림자 | 떠 있는 면만 시험이 본다. 단추는 보지 않는다(F3). Bevel에서 포커스 표시가 사라진다(F2). |
| 3. 잘림 없음 | 탭과 메뉴 머리는 시험이 있다. 펼친 메뉴의 항목은 시험이 없다(F4). |
| 4. 실은 글꼴과 기록 | 출처, 판, sha256, 바이트 수, 크기 변화, 라이선스 자리가 모두 있다. 시험이 글꼴 이름을 고정하지 못한다(F16). |
| 5. 명령·키·낱말·안전 제어 그대로 | 키 표와 안전 제어는 그대로다. 기본값이 바뀌면서 시험 셋의 판별력이 사라졌고(F6), 바뀐 시험의 까닭이 보고에 적혀 있지 않다(F17). |
| 6. 명령 하나로 다시 찍기 | `crates\hbstudio\examples\uix\capture.ps1`이 있고 113.6 s가 적혀 있다. ADR 0051 조건을 지킨다. |
| 설정 `button_depth`, 기본값 | 키 이름, 네 값, 비었을 때 `soft_shadow`, 곧 적용, 모양 범주에 있음, AI 조작으로는 못 바꿈, 테마 `dark`, UI 14가 모두 맞다. 잘못된 값은 원문, 이유, 「기본값으로 그리는 중」으로 보인다. |
| 정직성·상태 낱말 | 상태 표시줄의 진단 수는 검사가 끝난 값만, 캐럿 위치는 그 텍스트에서만 보인다. 새 이유 낱말은 기존 낱말(`시뮬레이션 전에 벤치 연결을 닫아야 함` 등)이다. 공간 부족은 F13. |
| render 안의 일 | 메뉴 폭과 탭 폭의 글자 재기는 결과를 캐시한다. 키 목록은 가상화되어 있다. render 안의 IO는 없다. |

## 결함
F1 [주요] `crates/hbs_shell/src/shell_status.rs`의 `watch_header_menus`(벤치 패널 머리의 「더 보기」 메뉴). ADR 0052 결정 1(팔레트와 같은 꺼짐 이유), 수용 기준 2, 정직성 규칙.
   실패 방식: 머리 메뉴는 제목 표시줄 메뉴의 항목이 바뀔 때만 따라 바뀐다. 제목 표시줄 메뉴의 항목은 다음 때에만 다시 검사된다.
   - 셸 시작
   - 탭 활성과 닫기
   - 최근 폴더 변화
   - 제목 표시줄 메뉴 자신이 열릴 때(`MenuOpened`)

   머리 메뉴가 열릴 때 내는 `MenuOpened`는 아무도 구독하지 않는다. 그래서 시작 뒤 벤치를 연결하거나 무장하거나 기록부를 다시 읽는 등 벤치 명령의 가부가 바뀌고, 탭이나 제목 표시줄 메뉴를 건드리지 않은 채 벤치 패널의 더 보기를 열면 문제가 드러난다. 「연결」, 「연결 닫기」, 「무장…」, 「안전 상태로」가 마지막 동기화 때의 켜짐·꺼짐과 「쓸 수 없음(이유)」로 보인다. 꺼진 채 남은 항목은 그 메뉴에서 고를 수도 없다.
   기대: 열 때마다 팔레트의 지금 가부와 이유가 보여야 한다. 이 메뉴를 여는 시험은 없다.

F2 [주요] `crates/hbs_ui/src/surface.rs:96`(Bevel 가지의 `border_0()`)과 `crates/hbs_ui/src/button.rs:135`(`focus_visible`은 테두리 색만 바꿈). `ux.md` 9절 토큰 표의 「키보드 포커스 `border.focused`」.
   실패 방식: `button_depth = "bevel"`이면 키트 `Button` 넷(글, 아이콘, 주 동작, 나뉜 고르기)의 테두리 폭이 0이다. hover와 active 정련도 다시 `border_0`을 쓴다. 그래서 상태 표시줄의 패널 아이콘과 DUT·Bench·Target 고르기, 설정 창의 테마·입체감 칸, 패널 머리의 닫기 같은 단추에 키보드 포커스가 서도 포커스 표시가 그려지지 않는다.
   기대: 네 입체감 모두에서 포커스된 단추에 `border.focused`가 보여야 한다. 시험이 없다.

F3 [주요] `surface.rs`의 시험 `chosen_segment_and_popup_follow_all_four_depths_in_both_themes`. 수용 기준 2(단추의 층과 그림자), `AGENTS.md` 12절.
   실패 방식: 이 시험은 떠 있는 면의 그림자 개수와, 고른 칸이 안 고른 칸과 바탕이나 그림자 가운데 하나라도 다른지만 본다. `control()`이 글 단추, 주 동작 단추, 아이콘 단추에서 `depth`를 무시하게 바꿔도 이 시험과 다른 모든 시험이 통과한다. 예를 들면 모든 depth를 Flat처럼 그리거나, SoftShadow의 윗변 빛과 아래 그림자를 빼거나, Bevel의 inset 쌍을 빼는 변이다. 단추 모양이 네 입체감을 따르는지 보는 시험이 없다.

F4 [주요] `crates/hbs_ui/src/menu.rs:219`의 `popup_width`(새 글 폭 계산). 수용 기준 3(주 창의 메뉴 글이 잘리지 않음).
   실패 방식: `popup_width`가 늘 최소값 19.3 rem을 내게 바꿔도 실패하는 시험이 없다. 그러면 기본 UI 14에서 「Save — Unavailable (No open document tab)」과 Ctrl+S가 한 줄인 항목, 그 한국어 판, 「Close connection — Unavailable (…)」 같은 항목이 줄임(…)으로 그려진다. `the_seven_menus_fit_and_help_opens_in_the_current_window`는 머리 일곱의 글만 본다. 펼친 항목이 다 그려지는지는 두 언어 모두 보지 않는다.

F5 [주요] `crates/hbstudio/src/fixtures/part1.rs`의 `expected_menu`, `tests/fixture/mod.rs`의 `menu_groups_and_their_rows_match_the_confirmed_design`, `tests/start/commands.rs`. 수용 기준 2.
   실패 방식: 손으로 쓴 fixture는 전에 (이름, 명령 id) 쌍이었는데 지금은 한국어 이름만 있다. 키와 이유의 대조도 그 행이 가리키는 명령의 팔레트 행과 하므로, 행의 명령이 틀려도 함께 맞는다. 예를 들어 Debug의 Step In과 Step Out의 대상(`DEBUG_COMMANDS[4]`, `[5]`)을 바꾸거나 Pause를 Continue로 바꾸면, 메뉴는 「Step In」 옆에 Shift+F11을 보이고 Step Out을 실행한다. 그래도 실패하는 시험이 없다. 대상을 직접 확인하는 것은 File의 셋, Edit의 Find, Run의 Exports 다섯 자리뿐이다.

F6 [주요] `crates/hbstudio/tests/start/settings.rs`의 시험 셋. `AGENTS.md` 12절, 수용 기준 5.
   실패 방식: 기본값이 바뀌면서 각 시험이 이름 붙인 변이를 더는 잡지 못한다.
   - `the_settings_theme_mode_reaches_both_windows_and_an_invalid_one_draws_the_default`: 파일이 `dark`(새 기본값)로 시작하고, 잘못된 값 바로 앞에도 Dark로 둔다. 주석이 잡는다고 적은 두 변이가 통과한다. 하나는 주 창이나 설정 창을 설정의 모드 대신 기본 모드로 만드는 것이고, 다른 하나는 잘못된 값에서 앞 값을 그대로 두는 것이다.
   - `the_settings_font_sizes_reach_the_window_and_invalid_ones_draw_the_default`: 잘못된 99 앞에 UI 14를 둔다. 14가 새 기본값이어서, UI 크기가 앞 값을 그대로 둬도 통과한다.
   - `button_depth_reaches_both_windows_and_invalid_raw_is_preserved`: 잘못된 `'EXAMPLE'` 앞이 SoftShadow(기본값)여서, 앞 값을 그대로 둬도 통과한다.

   보고는 이 바뀜과 판별력이 사라진 것을 적지 않았다.

F7 [주요] `crates/hbs_ui/assets/panels/*.svg`와 `crates/hbs_ui/src/icons.rs:183`. `ux.md` 9절 「아이콘」 [요구] 「아이콘은 upstream Lucide에서 가져온다」, ADR 0046 결정 2.
   실패 방식: 상태 표시줄과 패널의 아이콘 여덟(Outline, Bench, Command, Run, Results, Monitor, Conversation, More)이 Lucide 원본이 아니라 견본에서 옮긴 경로(stroke 1.7)다. 고정 바이트 시험은 `expected.len() == Icon::ALL.len()`에서 `== 20`으로 바뀌었다. 그래서 새 여덟의 바이트는 무엇으로 바뀌어도 통과한다. 보고의 「계약과 다른 점」에는 이 일이 없다(키트 NOTICE에만 있다).

F8 [경미] 크기 비율과 상태 표시줄 모양이 견본과 다르다(ADR 0053 결정 1, 추가 1의 1 「크기 비율(글자 크기에 곱한 배수)」).
   실패 방식: 견본과 키트가 배수를 거는 자리가 다르다.
   - 견본: `--ui`(= UI 글꼴 크기 14)에 글은 0.875배(`--lbl`), 행과 머리는 1.6, 1.65, 1.9, 2.3배다.
   - 키트: 글은 1.0배(`body_size` = UI 크기)로 두고, 행에는 견본의 배수를 그대로 곱한다(`tree_row_height` 1.6 rem, 메뉴 행, 구역 머리 1.9, 구역 행 2.3).

   그래서 UI 14에서 트리와 메뉴 행은 견본과 같은 22~23 px인데 글은 12.25 px가 아니라 14 px다. 글에 비해 행이 약 12% 좁다.
   상태 표시줄도 다르다. DUT·Bench·Target 고르기와 진단 수가 키트의 글 단추(바탕, 테두리, 은은한 그림자, 본문 크기)로 그려진다. 견본의 `.sbtn`은 바탕과 테두리가 없는 보조 크기의 흐린 글이다. 보고는 두 차이를 견본과 다른 점으로 적지 않았다.

F9 [경미] 입체감의 세부가 `button-depth.html`과 다르다. 보고에 없다.
   - Flat과 Bevel의 주 동작 단추가 파랑으로 채워진다. 견본은 요소 바탕에 포커스 테두리(Flat), 또는 베벨(Bevel)이다.
   - SoftShadow 주 동작 단추의 윗변 빛이 테마의 `highlight`다. One Light에서 흰색 0.85로, 견본의 흰색 0.18보다 훨씬 밝다.
   - Gradient 주 동작 단추의 윗색이 `gradient`(One Light 0.70)와 섞인다. 견본의 0.16보다 위쪽이 바래 보인다.
   - Flat에서 고른 칸이 hover 색이다. 견본은 `el-sel`이다.
   - 나뉜 고르기 홈의 inset 그림자가 sh-a×0.8이 아니다.
   - 눌렀을 때 1 px 내려앉지 않는다.
   - `section_row`가 마지막 행에도 아래 선을 그려 구역의 바깥 테두리와 겹선이 된다.

F10 [경미] 메뉴 막대가 `ui-mock.html`과 다르다. 보고에 없다.
   - 항목 묶음 사이에 구분선이 없다. `MenuEntry`에 구분선이 없다.
   - 메뉴를 펼친 채 다른 머리에 포인터를 올려도 그 메뉴로 바뀌지 않는다. 견본은 「펼친 채 옆 이름에 마우스를 올리면 바뀝니다」다.

F11 [경미] `crates/hbs_view_welcome/src/lib.rs`.
   - 시작 행(포인터 바탕, 포커스 테두리, Enter·Space, 툴팁)을 뷰가 직접 짓는다. 지시 판단 5는 「뷰와 조립은 키트의 부품을 쓴다」다.
   - 차례가 견본대로 예제 열기, 새 프로젝트, 벤치 설정, 폴더 열기로 바뀌었다. 그런데 `hbs_view_welcome.md` 38.4와 38.4.1은 여전히 「새 프로젝트가 세 동작 뒤에 선다」, 「앞의 셋의 차례와 자리는 그대로」라고 적는다. 코드와 계약 문서가 다르다.

F12 [경미] `crates/hbs_view_settings/src/view.rs`(글꼴 크기 항목).
   실패 방식: 그린 차례는 −, 칸, +, 「기본값으로」다. 그런데 Tab 차례는 칸(tab), −(tab+1), +(tab+2), 「기본값으로」(tab+4)다. 그래서 Tab이 칸에서 왼쪽의 −로 갔다가 다시 오른쪽으로 간다.

F13 [경미] `crates/hbs_shell/src/shell_status.rs:88-94`. 정직성 규칙 7.
   실패 방식: 열린 영역이 공간 부족(`SpaceLimited`)이라 그려지지 않을 때, 그 영역의 활성 패널 아이콘은 고름(강조)으로 그려진다. 「공간 부족」은 툴팁에만 있다. 전에는 상태 표시줄 단추의 글로 보였다. 열었는데 보이지 않는 까닭이 화면에 바로 보이지 않는다.

F14 [경미] `crates/hbs_shell/src/shell_palette.rs:412`의 공개 함수 `Shell::open_menu_group`. `AGENTS.md` 10절.
   실패 방식: 조립과 시험을 포함해 아무 곳도 이 함수를 부르지 않는다(쓰지 않는 코드). 또 `crates/hbs_view_settings/src/view.rs:600`에 시험 밖의 `unreachable!`이 있다.

F15 [경미] `crates/hbstudio/Cargo.toml`의 dev 의존. `docs/architecture/dependencies.md` 1장.
   실패 방식: 장면 창이 쓰는 의존 둘이 의존 문서와 승인 기록에 없다. 보고는 이것을 「허용된 기존 Windows API」라고 적는다.
   - windows 행의 hbstudio에는 `Win32_Graphics_Dwm`과 `Win32_Foundation`만 있다. 장면 창은 `Win32_UI_WindowsAndMessaging`(`SetWindowPos`, `GetSystemMetrics`)도 쓴다.
   - gpui_platform 행은 hbstudio를 일반 의존으로만 적는다. 장면 창은 `test-support` dev 의존을 쓴다.

F16 [경미] `crates/hbs_ui/src/fonts.rs`의 시험 `ui_and_editor_runs_shape_both_alphabets_in_the_embedded_family`. 수용 기준 4(시험이 그린 글의 글꼴 이름을 본다).
   실패 방식: 이 시험은 `font(FONT_FAMILY)`가 FONT_FAMILY 자신으로 풀리는지만 본다. `FONT_FAMILY`나 `CODE_FONT_FAMILY`를 시스템에 깔린 다른 이름(예: "Malgun Gothic", "Consolas")으로 바꿔도 통과한다. 두 상수의 값이나 앱이 그린 글의 글꼴을 고정하는 시험이 없다.

F17 [경미] 보고의 「새 시험과 바뀐 시험이 잡는 변이」. 수용 기준 5(「바뀐 시험은 무엇을 왜 바꿨는지 적는다」).
   실패 방식: 표에는 잡는 변이만 있고, 무엇을 왜 바꿨는지는 없다. 판별력이 줄어든 바뀜이 그대로 지나간다. F5, F6, F7 말고도 다음 둘이 있다.
   - `restored_closed_center_starts_with_visible_focus`: `assert_eq!(f.state(), saved)`가 「가운데가 닫힘」 하나만 보는 것으로 줄었다.
   - `fx_ui1b/chrome.rs`: 「저장 말고 모든 항목이 켜짐」을 보던 단언이 「설정이 켜짐」 하나로 줄었다.

## 계약의 문제
- 「UI 글꼴 크기 14」가 견본의 `--ui`(글은 그 0.875배)를 뜻하는지, 본문 글 크기를 뜻하는지 ADR 0053과 견본에 정해져 있지 않다. F8의 근원이다.
- 지시 판단 4는 `naver/d2codingfont`라고 적는다. 그 저장소는 지금 `naver/d2-coding-font`로 이름이 바뀌었고, 같은 NAVER 저장소로 이어진다(확인함). 보고와 NOTICE의 URL이 그쪽이다. 출처 자체는 문제가 없다.
- `dependencies.md` 5장은 「고지문(두 글꼴의 OFL 1.1 본문 포함)은 설치본에 포함한다」고 적는다. 그런데 설치본을 꾸리는 `ops\build-app.ps1`에는 고지문을 넣는 단계가 없다. 이 꾸러미 전부터 Lucide와 One의 고지문도 같은 상태이고, `ops`는 범위 밖이다. OFL 1.1의 배포 조건과 닿으므로 주도 세션이 판단할 일이다.
- 장면 창의 `placement.rs`는 자기 창을 가상 화면 오른쪽 밖으로 옮긴다(`SetWindowPos`, `SWP_NOACTIVATE`). 그 자리를 정하려고 화면 크기(`GetSystemMetrics`)를 읽는다. 활성화도, 입력도, 화면 내용이나 창 목록 읽기도 아니다. 다만 ADR 0051의 조건 목록에 없는 동작이라 허용 여부는 주도 세션의 확인이 필요하다.
- 대화 패널이 견본대로 보조 영역에서 오른쪽 영역(명령 패널과 같은 자리)으로 옮겨졌다. 옛 배치를 보조 영역에서 여는 길은 남아 있다. 설계 문서(FR-UXB-24, 「자리는 보조 영역」)와 맞추는 일은 문서 몫이다.
- 메뉴에서 꺼진 항목의 이유를 견본은 오른쪽 키 칸에 두고, 구현은 계약(FR-UXA-18)대로 이름 뒤에 붙인다. 계약이 이기는 경우라 결함으로 두지 않았다.

## 확인하지 못한 것
- 찍은 그림(`target\uix\shots`, `target\uix\manual`)과 실물의 모양: 정렬, 네 입체감, 두 테마, 두 언어. 읽지 않았다.
- 핵심 gate와 시험의 통과. cargo를 돌리지 않았다.
- 창 없는 시험 대부분은 가짜 글자 폭 위에서 돈다. 그래서 실제 글리프 폭에서 잘리지 않는지는 글꼴 시험 하나 말고는 확인하지 못했다.
- 벤치 설정 마법사(장면 `uc09-setup`)의 첫 단계가 열릴 때 탐색이나 포트 열거를 하지 않는지. 코드 추적은 탐색이 명령으로만 시작된다는 데까지 했고, 마법사 안은 따라가지 않았다.
- IBM Plex Sans KR 원본(`IBM/plex` 커밋 ba3013d)의 파일 해시를 온라인 원본과 대조하지 않았다.
- 문서 몫(`ux.md`, 계약 문서, 설명서 등)은 다른 검토자의 몫이다. F11의 계약 문서 불일치만 함께 적었다.

REVIEW UIX-1 82a541f18705ed173c94da54e8363be642b70226 verdict=수정 필요
