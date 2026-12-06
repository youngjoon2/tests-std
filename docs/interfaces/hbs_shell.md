# 셸·패널 등록 — 접점 4

T055에서 병합한 표면이다. T로 시작하는 번호는 피벗 전의 작업 번호다. 이 표면을 만든 순서를 가리키는 이름으로만 남겼고, 그때의 기록은 git 이력(`pre-pivot` 태그까지의 커밋 제목)에 있다. 일반 의존은 `gpui`, `hbs_ui`와 `serde`(`derive`), `serde_json`이다. 뒤의 둘은 판 1 배치 상태의 글(48.11)을 짓고 읽는 `layout_text.rs`에만 쓴다. 파일 접근이나 환경 변수,
설정 파싱을 하지 않는다. 패널 내용은 불투명한 `AnyView`이며 셸은 그 의미를 모른다.

셸은 등록한 쪽(조립)의 명령 id 둘을 글자로 안다. `ctrl-shift-r`(`OpenReview`)이 돌리는 `hbstudio.panel.review`와 `TEST_FORMAT_KEY`(`SwitchTestFormat`)가 돌리는 `hbstudio.test.switch-format`이다(`shell.rs`의 비공개 상수 `REVIEW_COMMAND`, `SWITCH_FORMAT_COMMAND`). 팔레트 줄의 키 글을 찾는 `shell_palette.rs`의 `bound_hint`도 그 둘을 쓴다. 다른 셸 키가 돌리는 명령의 id는 셸의 공개 상수다(`SETTINGS_OPEN`, `FILE_FINDER`, `RUN_START`, `RUN_STOP`, `RUN_RERUN`, `PROBLEMS_SHOW`, `DEBUG_COMMANDS`). 이 둘은 공개 상수가 없어서 조립이 같은 글자를 자기 상수로 따로 쓴다(`hbstudio`의 `assembly_assist.rs`의 `REVIEW`, `assembly_test_file.rs`의 `SWITCH`). 뒤에 바뀜: 셸은 그 id를 더는 갖지 않는다. 두 키는 등록한 쪽이 `Command::bound_to(CommandKey::OpenReview)`, `Command::bound_to(CommandKey::SwitchTestFormat)`로 묶은 명령을 돌리고, 팔레트 줄의 키도 그 묶음으로 찾는다(끝의 「꾸러미 FU-GB: 등록한 쪽이 명령을 묶는 셸 키」, 꾸러미 FU-GB, main `af19d08`).

계약 46이 이 접점을 넓힌다: 가운데 띠의 문서 탭, 저장 안 된 탭을 닫을 때의 확인, 명령 팔레트와
명령 등록, 고정 키 일곱. 그 표면과 규칙은 끝의 "계약 46 추가" 절에 있다. 문서 탭도 불투명한
보기를 담고, 셸은 문서의 종류도 경로도 모른다.

계약 48이 2단계에 다시 넓힌다: 찾기의 겹침 층(파일 찾기), 저장 안 된 탭이 있는 창을 닫을 때의 확인,
등록한 쪽의 물음, 검색 칸의 알림, 이미 활성인 탭을 다시 누를 때의 포커스, 고정 키 둘, 배치 상태의 글.
그 표면과 규칙은 끝의 "계약 48 추가" 절에 있다. 셸은 여전히 파일도 폴더도 모른다.

계약 55가 3단계에 다시 넓힌다: 문서 탭의 하위 보기와 그 전환 띠, 등록한 쪽의 대화 상자를 띄우는 여섯째
겹침 층, 조립이 등록 패널을 보이고 활성으로 하는 메서드, 고정 키 넷, 기록에 그린 치수. 그 표면과 규칙은
끝의 "계약 55 추가" 절에 있다. 셸은 하위 보기가 원문인지, 대화 상자가 실행 설정 화면인지 모른다.

## 표면과 조립 순서

| 표면 | 역할 |
|---|---|
| `Registry`, `Panel`, `StatusItem` | 생성 전 등록. 패널·상태 항목의 중복 ID와 빈 이름은 오류 |
| `Registry::add_menu` | 문구와 콜백 등록. 사용할 수 있는 항목만 등록 |
| `PreparedLayout::prepare` / `for_app` | 저장된 값의 검증과 화면 안의 창 배치 준비 |
| `PreparedLayout::window_options` | 투명 native 제목 표시줄, 초기 위치·크기·최대화와 최소 크기 |
| `Shell::new` | 등록물과 모양 객체, 준비한 상태로 창 내용 생성 |
| `Shell::state`, `LayoutChanged` | 현재 값의 복사와 바뀜 알림 |
| `Shell::set_open`, `set_preferred` | 영역 열림과 선호 크기 변경. 잘못된 크기는 오류 |
| `Shell::set_title` | 선택적 두 이름을 표시. 둘 다 없으면 빈 제목 자리 |
| `Shell::layout`, `frame` | 계산한 배치와 실제 paint 경계·토큰·활성 패널 관측. 그린 테마(48.20의 4), 그린 치수와 하위 보기(55.7, 55.4) |
| `install_keymap`, `KEYMAP`, `RESERVED_KEYS` | 고정 키 등록과 예약 목록. 키는 열여덟 개다(계약 4의 셋에 계약 46이 일곱, 계약 48이 둘, 계약 55가 넷, 「4단계 안전 제어」가 `ctrl-shift-f12`(`MakeSafe`), 6단계가 `ctrl-shift-r`(`OpenReview`)을 더함). 손 사본과 견주는 시험은 `tests/fixture/mod.rs`의 `the_keymap_equals_its_hand_written_copy`다. 디버거와 형식 보기의 키 일곱은 이 표가 아니라 `install_debug_keymap`이 묶는다(`TEST_FORMAT_KEY`, `DEBUG_COMMANDS`, 「5단계 디버거 키」). 예약은 수식 없는 키 전체다(55.3) |
| `Registry::add_command`, `Command`, `CommandContext`, `Availability`, `OneLine` | 계약 46. 명령 팔레트의 명령 등록. 빈 ID(`EmptyName`), 한 줄이 아니거나 빈 제목(`InvalidTitle`), 이미 있는 ID(셸의 명령 넷 포함, `DuplicateId`)는 오류. 쓸 수 없는 이유와 명령의 설명은 검사한 한 줄 글(`OneLine`)이다 |
| `TabId`, `DocumentTab`, `TabInfo`, `TabEvent`, `TabError` | 계약 46. 문서 탭의 값과 사건 |
| `Shell::open_tab`, `activate_tab`, `set_tab_title`, `set_tab_dirty`, `request_close_tab`, `discard_tab` | 계약 46. 문서 탭을 열고, 활성으로 하고, 제목과 저장 안 됨을 바꾸고, 닫기를 요청하고, 묻지 않고 닫기 |
| `Shell::tabs`, `active_tab`, `overlay`, `palette`, `confirmation` | 계약 46. 열린 문서 탭, 활성 문서 탭, 겹침 층의 내용과 그 부품 |
| `Shell::toggle_palette`, `run_command`, `ShellOverlay`, `ShellError` | 계약 46. 명령 팔레트를 열고 닫기, 명령을 id로 실행 |
| `SHELL_COMMANDS`, `COMMAND_TAB_*`, `PALETTE_*`, `UNAVAILABLE_*`, `UNSAVED_CONFIRM_*`, `unsaved_confirm_message_in` | 계약 46. 셸의 명령 넷과 고정 문구 |
| `Shell::open_finder`, `set_finder_items`, `finder`, `FinderId`, `FinderItem`, `FinderSpec`, `FinderEvent`, `FILE_FINDER`, `FINDER_*` | 계약 48. 등록한 쪽이 준 항목을 셸이 거르고 순위를 매기고 자르는 찾기(48.4, 48.5) |
| `Shell::request_close_window`, `report_saved`, `report_save_failed`, `WindowEvent`, `CloseCancel`, `CLOSE_WINDOW_*`, `close_window_message_in` | 계약 48. 창을 닫을 때의 확인과 걸린 닫기(48.6) |
| `Shell::open_prompt`, `PromptEvent`, `ShellNotice`, `SETTINGS_OPEN` | 계약 48. 등록한 쪽의 물음(48.7), 알림(48.8), 설정의 키(48.10) |
| `layout_to_text`, `layout_from_text`, `LayoutTextError`, `LAYOUT_TEXT_EXCERPT_MAX` | 계약 48. 판 1 배치 상태의 글(48.11) |
| `SubviewId`, `Subview`, `DocumentTab::with_subviews`, `Shell::set_subview`, `subview`, `SubviewFrame`, `TabEvent::SubviewChanged` | 계약 55. 문서 탭의 하위 보기와 그 전환(55.4) |
| `DialogId`, `Shell::open_dialog`, `close_dialog`, `ShellOverlay::Dialog` | 계약 55. 등록한 쪽의 대화 상자를 띄우는 여섯째 층(55.5) |
| `Shell::activate_panel` | 계약 55. 조립이 등록 패널을 보이고 활성으로 한다(55.6) |
| `RUN_START`, `RUN_STOP`, `RUN_RERUN`, `PROBLEMS_SHOW` | 계약 55. 네 키가 돌리는 등록한 쪽의 명령 id(55.3) |
| `CommandKey`, `Command::bound_to`, `RegistrationError::DuplicateKey` | 꾸러미 FU-GB. 셸의 키(`ctrl-shift-r`, `TEST_FORMAT_KEY`)가 돌리는 명령을 등록한 쪽이 묶는다. 셸은 그 명령의 id를 모른다. 한 키에 둘째로 묶은 명령은 등록 오류다 |

조립부는 먼저 `Registry::default()`를 만들고 필요한 내용을 등록한다. 새 패널을
추가하는 코드는 새 `hbs_view_<이름>` 모듈과 다음 등록 한 줄이다. 아래 `create`의
형식은 `fn(&mut Window, &mut App) -> Entity<패널타입>`이다.

```rust
registry.add_panel(Panel::new("primary", "기본", Region::Center, hbs_view_primary::create))?;
```

패널은 `Render`를 구현한 entity다. 공통으로 쓸 모양이나 공유 상태는 생성 콜백의
캡처로 준다. 셸 entity나 다른 등록 패널을 찾는 통로는 제공하지 않는다.
문서 탭을 열고 닫고 그 상태를 알리는 것과 명령을 등록하는 것도 조립부의 일이다(계약 46).
뷰 크레이트는 셸을 이름으로 부를 수 없으므로(`tools/policy/layers.json`), 뷰는 조립부가 부를
평범한 메서드를 내놓고 셸에 닿는 호출은 모두 조립부가 한다.
등록은 창 생성 전에 끝낸다. 이후 다른 영역으로 옮기는 API는 없다.
패널 내부의 키보드 부품은 키트의 포커스 계약을 따른다.

`UiAppearance`는 조립부가 값으로 생성해서 준다. `install_keymap(cx)`을 앱에서 한 번
호출하고, `PreparedLayout`의 옵션으로 창을 연 뒤 동일한 준비 값을 `Shell::new`에 준다.
최초 상태의 필수 창 정보가 준비되지 않았으면 창을 열기 전에 오류를 처리한다.
모양을 바꾸면 셸과 키트가 관찰하여 즉시 갱신한다. 배치 계산은 크기·상태·모양이
바뀔 때에만 하고 render에서는 준비된 값으로 구성한다.

상태 표시줄의 항목은 `StatusItem::new(id, create)`로 등록한다. 행 전체는 수평 스크롤되고
키보드 포커스가 들어간 항목이 보이도록 스크롤한다. 내용은 아이콘·문구를 제공하는
키트 부품으로 구성한다. 이미 포커스가 있는 항목도 창 크기나 글꼴 변경 뒤 다시 드러낸다.
좁은 창에서 한 항목 자체가 창보다 크다면 그 안의 상세 탐색은
그 내용의 책임이다. 상태 행은 작은 장식 영역이므로 등록 상한을 16개로 정했다.
초과는 `RegistrationError::StatusCapacity`이며 잘라서 성공 처리하지 않는다.
많은 항목을 다루는 내용은 패널의 가상 목록을 사용한다. 패널 수와 메뉴 수에는 이 상한을
적용하지 않는다. 탭과 메뉴는 키트의 페이지·가상 목록을 사용한다.

## 다섯 영역과 치수

`Region::ALL`의 고정 순서는 Left, Center, Right, Bottom, Auxiliary다.
우측과 보조는 같은 열이며 보조는 우측 아래에 있다. 하단은 중앙 열 아래에 있다.
중앙의 자리는 중앙을 닫아도 빈 바탕으로 남는다. 좌우 영역을 이동시키거나 중앙 최소
폭을 없애지 않는다. 어느 영역이든 등록물이 없으면 `패널 없음`을 표시한다.

| 치수 | rem |
|---|---:|
| 제목 높이 | 2.15 |
| 상태 표시줄 높이 | 1.75 |
| 탭 높이 | 2 |
| 분할 표적 폭 | 0.5 |
| 좌·우 선호 폭 | 14 / 18 |
| 하단·보조 선호 높이 | 12 / 12 |
| 좌·우 최소 폭 | 10 / 12 |
| 중앙 최소 폭·높이 | 20 / 10 |
| 하단·우측 위·보조 최소 높이 | 7 |
| 창 버튼 폭 | 2.9 |

1rem은 UI 글꼴 크기다. 테두리와 분할선은 키트의 1 DIP다. 치수는 T009·T055와
이번 조합에서 정한 값이며 다른 앱의 실제 치수라고 주장하지 않는다.
초기 창은 1280×800 DIP, native 최소는 400×320 DIP다.

축소 순서:

1. 좌우 최소 폭 이상 여분을 같은 비율로 줄인다. 선호 폭은 바꾸지 않는다.
2. 두 최소 폭도 들어가지 않으면 우측 열(우측과 보조)을 임시로 숨긴다.
3. 그래도 부족하면 좌측을 숨긴다.
4. 높이가 중앙 10rem + 하단 7rem + 분할선 1 DIP보다 작으면 하단을 숨긴다.
   우측 위와 보조가 함께 열려 있을 때 7rem + 7rem + 1 DIP보다 작으면 보조를 숨긴다.
5. 중앙 최소 폭 또는 제목·상태 줄을 뺀 중앙 최소 높이도 확보할 수 없으면
   내용 대신 `창이 너무 작음`을 보인다. 제목·상태 줄은 남는다.
   따라서 UI24에서 400×320 DIP 창은 이 상태다.

`Visibility`는 `Open`, `Closed`, `SpaceLimited`를 구분한다. 공간이 생기면 임시로
숨긴 영역이 되돌아오고 선호 rem 크기를 다시 쓴다. 닫은 영역은 자동으로 열지 않는다.
보조만 열려 있으면 우측 열 전체 높이를 쓴다. 열 폭은 기억된 우측 선호 폭을 공유한다.

키트 분할 막대는 선호 크기의 좌표계로 조작한다. 충분한 공간에서는 포인터의 DIP
차이를 rem으로 바꾼 만큼 선호 크기가 바뀐다. 압축된 상태에서는 선호 크기를 바꾸고
같은 축소 공식을 적용하므로 실제 화면의 변화가 포인터 delta와 같지 않을 수 있다.
드래그 중인 막대의 좌표계를 새 배치로 계속 교체해 끌기를 취소하지 않는다.
창 크기·모양·열림이 바뀌면 막대의 범위를 다시 준비한다.

가운데에는 문서와 등록 패널의 탭이 있다. 다른 영역에는 선택한 패널 하나와 그 머리 줄이 있다. 머리의 더 보기에서 패널 닫기를 고르면 그 영역이 닫히고 상태 표시줄의 해당 아이콘은 패널을 다시 연다. 같은 영역의 다른 아이콘은 열린 패널을 바로 바꾼다. 선택한 패널은 ID로 상태 값에 들어간다. 등록 순서는 표시 순서이며 저장 키가 아니다.

상태 표시줄 맨 앞의 안전 동작은 너비가 줄어도 남는다. 왼쪽 패널 아이콘 뒤에 검사 결과가 있는 오류·경고 수가 나오고, 등록된 상태 항목과 문서 커서의 줄·열, 벤치 상태, DUT·벤치·대상 고르기, 아래·오른쪽·보조 패널 아이콘이 이어진다. 진단 수를 누르면 문제 패널이 열린다. 패널 아이콘은 이름과 등록된 키를 툴팁으로 보인다. 열도록 고른 영역이 공간 부족으로 가려지면 아이콘의 선택 강조를 풀고 곁과 툴팁에 `공간 부족` / `Limited space`를 표시한다. DUT·벤치·대상과 진단은 평평한 보조 크기 항목이며 포커스와 키보드·포인터 동작을 제공한다.

## 제목·메뉴·포커스

메뉴, 제목 끌기 영역, native Min/Max/Close 영역은 형제다. 끌기 판정을 부모 전체에
붙이지 않는다. 창 버튼의 포인터 동작은 native 판정에 맡기며 별도 클릭 동작을
중복 등록하지 않는다. OS의 창 조작 키는 그대로다. 제목 막대는 창 활성 상태에 관계없이 `title_bar.background`를 쓰며 폴더와 파일 사이에 긴 줄표를 둔다.

제목 표시줄에는 등록된 메뉴 일곱을 차례대로 놓는다. 메뉴 이름을 누르면 키트 `Menu`가 그 묶음의 항목을 연다. 열린 상태에서 옆 메뉴 이름에 포인터를 올리면 해당 묶음으로 바뀐다. 최근 폴더와 결과 내보내기는 하위 목록을 연다. 메뉴 행의 키와 거부 이유는 명령의 등록에서 읽고, 실행 콜백은 셸 갱신 뒤에 호출한다. 제품의 메뉴 이름과 명령 배치는 [조립 계약](hbstudio.md)에 있다.

| 고정 키 | 동작 |
|---|---|
| Ctrl+Alt+Right / Ctrl+Alt+Left | 다음 / 이전 보이는 영역 |
| Ctrl+Alt+M | 앱 메뉴 열기·닫기 |
| Ctrl+Shift+P / F1 | 명령 팔레트 열기. 떠 있으면 닫기(계약 46) |
| Ctrl+S | 활성 문서 탭의 저장 요청(계약 46) |
| Ctrl+W / Ctrl+F4 | 활성 문서 탭의 닫기 요청(계약 46) |
| Ctrl+PageDown / Ctrl+PageUp | 가운데 띠의 다음 / 이전 항목. 끝에서 멈춤(계약 46) |
| Ctrl+P | 등록한 쪽의 명령 `파일: 파일 찾기`. 파일 찾기가 떠 있으면 닫기(계약 48, 48.5) |
| Ctrl+, | 등록한 쪽의 명령 `설정: 설정 열기`(계약 48, 48.10) |
| F4 | 등록한 쪽의 명령 `RUN_START`: 실행 시작(계약 55, 55.3) |
| Shift+F5 | 등록한 쪽의 명령 `RUN_STOP`: 정지(계약 55) |
| Ctrl+Shift+F5 | 등록한 쪽의 명령 `RUN_RERUN`: 마지막 실행 다시(계약 55) |
| Ctrl+Shift+M | 등록한 쪽의 명령 `PROBLEMS_SHOW`: 문제 패널 보이기(계약 55) |
| Tab / Shift+Tab | 현재 영역 안의 순환(키트 `FocusRegion`). 예외: 문서 편집기의 글에 포커스가 있으면 들여쓰기와 내어쓰기다 |
| 수식 없는 F5 / F6 / F9 / F10 / F11 | 예약, 셸 동작 없음. 예약은 수식 없는 그 키 전체다(계약 55) |

- 계약 48의 두 키는 참고서 §9.9의 `file_finder::Toggle`(`Ctrl+P`)과 §3.2의 키 표(`Ctrl+,`)다.
  `ux.md` 7.1절의 키 표에 같은 줄이 있다. 층이 떠 있는 동안의 두 키는 48.3에 있다.
- 계약 55의 네 키는 참고서 §2.11의 키 표(`F4`, `Shift+F5`, `Ctrl+Shift+F5`)와 §19.5의 줄(`Ctrl+Shift+M`)이다.
  `ux.md` 7.1절의 키 표에 같은 줄이 있다. 넷 모두 등록한 쪽의 명령을 돌리고, 그 명령이 없거나 쓸 수 없거나
  층이 떠 있으면 아무 일도 하지 않는다(55.3).
- 계약 46의 일곱 키는 참고서(`zed-reference.md`) §9.9와 §10.7의 Windows 기본 키 줄이다.
  `ux.md` 7.1절의 키 표에 같은 줄이 있다. 탭의 키는 포커스가 어느 영역에 있든 가운데 띠에 동작한다
  (46.5). 팔레트나 닫기 확인이 떠 있는 동안에는 탭 키, 영역 키, 메뉴 키가 동작하지 않는다(46.6).
- Tab의 예외: 문서 편집기(`hbs_ui.md` 46.6)의 글에 포커스가 있으면 Tab과 Shift+Tab은 들여쓰기와
  내어쓰기이고 포커스를 옮기지 않는다. Zed의 키가 그렇다(참고서 §8.12의 `editor::Tab`,
  `editor::Backtab`). 편집기에서 나가는 키는 영역 키이고, 문서를 바꾸는 키는 Ctrl+PageDown과
  Ctrl+PageUp이다.

영역 순서는 제목→좌측→중앙→우측→보조→하단→상태 표시줄이다. 보이지 않는 영역은
건너뛴다. 영역 자체로 진입하면 테두리로 포커스를 보이고 Tab으로 자식에 들어간다.
숨거나 닫히는 영역에 포커스가 있었다면 보이는 중앙으로, 중앙도 없으면 상태 표시줄로
옮긴다. 처음 열 때에도 같은 기준으로 보이는 곳에 포커스를 둔다.
분할 막대는 인접 영역의 포커스 범위 안에 포함한다.
떠 있는 메뉴는 자체 Tab·Escape 처리를 유지한다. 영역 이동 키는 열린 메뉴를 닫은 뒤
다음 영역으로 이동한다. 키 설정 파일은 없다.

키맵 호출자는 모든 바인딩에 문맥을 두고 `install_keymap` 등 앱·뷰 등록을 마친 뒤 마지막에 `hbs_ui::install_text_input_keymap`을 호출한다. 보호 뒤의 등록·문맥 없는 등록은 금지다(T058 v2 결정 10, 접점 3의 IME 계약).

## 창 배치 상태 값 — 판 1 (판 2는 아래 「꾸러미 UXR-WORK」)

`LayoutState`는 다음 값이다. 직렬화 형식이나 파일 위치를 결정하지 않는다.

| 필드 | 형식·의미 |
|---|---|
| `version` | `u32`, 현재 2(꾸러미 UXR-WORK. 판 2는 `places`를 더했다) |
| `normal_bounds` | `Rect { x, y, width, height }`, 각각 유한한 `f32`, DIP |
| `maximized` | `bool`, 최대화. 위 사각형은 되돌릴 위치·크기 |
| `regions` | 고정 순서의 `[RegionState; 5]` |
| 각 `open` | 사용자가 고른 열림. 임시 숨김은 들어가지 않음 |
| 각 `preferred` | 좌·우 `WidthRem(f32)`, 중앙 `Flexible`, 하단·보조 `HeightRem(f32)` |
| 각 `active_panel` | `Option<String>` ID. 초기 입력의 `None`은 첫 등록물을 고르고 그 ID를 내줌. 등록물이 없으면 `None`과 빈 상태 |

키보드 포커스·스크롤·임시 숨김은 이 값에 들어가지 않는다. 문서 탭도 들어가지 않는다(계약 46):
판은 1 그대로이고, 가운데 영역의 `active_panel`은 문서 탭이 활성인 동안에도 마지막에 활성이던
등록 패널의 ID를 가리킨다. 그래서 저장된 값이 다음 시작에 없는 탭을 가리키는 일이 없고, 그 값으로
시작하면 지금처럼 그 패널이 보인다. 열린 탭의 저장과 복원은 2단계의 배치 저장 계약이 정한다. 알림은 열림·선호 크기·탭·
창 위치·크기·최대화가 바뀔 때 `LayoutChanged { state }`로 준다. 모양 변경만으로 선호
크기를 덮거나 상태 저장 알림을 만들지 않는다. 영속화는 이 알림을 받는 쪽의 책임이다.

다시 열 때 `PreparedLayout::prepare(Some(value), displays)` 또는 `for_app`을 호출하고
그 값의 옵션과 상태로 창을 만든다. 같은 화면과 등록물이 있으면 내준 값으로 다시
내준 값이 같다. 현재 열려 있는 다른 창을 강제로 이동시키는 API는 제공하지 않는다.

모르는 판, 유한하지 않은 수, native 최소보다 작은 창, 영역과 맞지 않는 크기 종류,
최소보다 작거나 65,536rem보다 큰 선호 크기, 공백인 활성 ID는 `RejectedState { original, reason }`으로
돌려주고 기본 배치를 준비한다. 셸의 중앙에도 복원 오류와 기본 배치 사용을 표시한다.
표시는 가운데의 등록 패널(환영, 팩 관리자)을 가리지 않는다: 문서 탭이 활성이 아니면 오류의 줄이
가운데 본문의 맨 위에 서고 그 아래에 활성 등록 패널이 그려진다. 그래서 그 실행 내내 등록 패널을
쓸 수 있다(판정 96의 D-15, FR-UXA-15).
호출자는 `PreparedLayout::rejected` 또는 `Shell::rejected_state`로 원래 값을 얻어
파일 덮어쓰기를 막을 수 있다. 실패한 입력을 버린 것으로 다루지 않는다.
선호 크기의 상한은 `f32` 계산에서 0.5rem 조작과 인접 최소 크기의 정밀도를
보장하기 위한 수치 계약이며 사용자 설정이 아니다.

저장 배치의 활성 패널 ID가 지금 그 영역에 없으면 등록 차례의 첫 패널을 선택하고 그 ID를 배치 상태에 반영한다. 그 영역에 등록물이 하나도 없으면 `패널 없음`으로 표시한다.

창 사각형이 어느 현재 화면에도 완전히 들어가지 않으면 첫 번째 사용 가능한 화면의
크기에 맞춰 줄이고 가운데로 이동한다. `placement_adjusted`는 요청 사각형과 적용
사각형을 함께 알려준다. 좌표는 음수일 수도 있다. native 최소를 담을 화면이 없으면
`NoUsableDisplay` 오류이며 화면 밖의 창을 열지 않는다. GPUI가 알려준 display bounds를
사용하며 실제 창의 스냅·작업 표시줄과 최대화 여백은 사용자 확인 대상이다.

### 옛 자리에 등록된 패널 (꾸러미 FX-AI, 판정 96 물결 3, FR-UXB-24)

등록하는 쪽이 패널의 영역을 바꾸면, 앞 판이 저장한 배치는 그 패널을 옛 영역의 활성 패널로
가리킬 수 있다. 저장한 영역에서 그 패널을 계속 찾도록 등록에 옛 영역을 적는다.

- `Panel::formerly_in(region)`은 이 패널을 앞 판이 `region`에 등록했다고 적는다.
- `Shell::new`는 패널마다 자리를 한 번 정한다. 시작하는 배치 상태(`PreparedLayout::state`)가
  그 패널을 옛 영역의 `active_panel`로 가리키고 제 영역의 `active_panel`로는 가리키지 않으면,
  패널은 그 실행 동안 옛 영역에 놓인다. 저장된 배치가 보이던 대로 연다. 숨은 이주는 없다.
- 그 밖에는 제 영역에 놓인다: 처음 띄울 때(저장된 배치 없음), 거부된 배치(기본 배치),
  다른 패널을 가리키는 배치, 옛 영역이 아닌 영역에서 가리키는 배치. 마지막 경우 그 영역은 그곳에 등록된 첫 패널을 보인다.
- 한 영역 안의 차례는 등록 차례다. 자리를 정한 뒤에 패널을 옮기는 API는 여전히 없다.
  배치 상태 값과 그 글의 형식(48.11)은 그대로다.
- 시험: `src/shell_tests.rs`의 `a_panel_opens_where_the_saved_layout_shows_it_in_its_former_region`.
  조립의 쓰임은 `hbstudio.md`의 "대화와 검토의 자리, step 범위와 열지 않은 파일의 첨부"에 있다.
- **여러 번 옮긴 패널(꾸러미 FX-UI3).** `formerly_in`은 여러 번 부를 수 있다: 패널이 거쳐 온 옛 영역을 저마다 적는다(검토는 오른쪽 영역, 보조 영역, 이제 가운데다). 저장된 배치가 제 영역의 `active_panel`로 그 패널을 가리키면 제 영역이다. 아니면 옛 영역 가운데 적은 차례로 처음 그 패널을 가리키는 영역이다. 같은 영역을 두 번 적어도 한 번이다. 가운데 영역의 등록 패널도 같은 규칙이다(가운데의 `active_panel`). 시험: `src/shell_tests.rs`의 `a_panel_moved_twice_opens_in_the_former_region_the_saved_layout_shows`.

## 접점 4.4의 보장과 대조

| 4.4의 줄 | 이 표면 |
|---|---|
| 고정 영역 다섯 | `Region`, 배치 계산, 이동 API 없음 |
| 조립부 등록·패널 사이 공유 상태 | `Registry`, 불투명 생성 콜백, 다른 패널 조회 API 없음 |
| 새 모듈과 등록 한 줄 | 위 예제, 창 없는 두 가짜 패널 fixture |
| 고정 키맵·예약 키 | 한 `KEYMAP`(열여덟 줄. 계약 55의 열여섯에 「4단계 안전 제어」의 `ctrl-shift-f12`와 6단계의 `ctrl-shift-r`), 예약 목록과 키 사건 시험. 손으로 쓴 사본과 `ux.md` 7.1절, 참고서 표와의 대조(계약 46, 48, 55) |
| 창 배치는 UI 상태 | 판이 있는 값과 알림. 파일 접근은 외부 책임 |
| 특정 내용 타입을 모름 | 일반 부품과 불투명 view만 사용. 문서 탭도 등록한 쪽이 고른 ID, 제목, 저장 안 됨 여부, 불투명한 보기뿐이다(계약 46) |

호출자가 가정하면 안 되는 것: 셸이 상태 파일을 저장한다, 패널끼리 셸을 통해 서로
부를 수 있다, 등록 뒤 영역을 옮길 수 있다, 예약 키를 사용할 수 있다, 창 없는 시험의
그림이 실제 Windows 표시와 동일하다. 실제 조작·외관은 소유자 화면 확인표로 확인한다.
계약 46의 것은 46.11에 있다: 셸이 문서를 저장한다, `SaveRequested`가 저장됐다는 뜻이다, 저장
뒤에 탭이 저절로 닫힌다, `TabId`가 경로다, 셸이 열린 탭을 복원한다, 탭은 언제까지나 보기 하나를
담는다, 밖에서 명령 키를 등록할 수 있다, 쓸 수 있는지 묻는 검사가 셸을 읽어도 된다. 계약 48의
것은 48.14에, 계약 55의 것은 55.8에 있다.

## 계약 46 추가: 문서 탭, 닫기 확인, 명령 팔레트

계약 46은 이 접점을 넓힌다. 1단계의 가운데 띠에 문서 탭이 들어오고, 저장 안 된 탭을 닫을 때
셸이 확인을 띄우고, 명령 팔레트가 생긴다. 쓰는 키트 부품은 `hbs_ui.md`의 계약 46 절에 있다
(고르기 목록 46.16, 모달과 겹침 층 46.19, 탭 막대의 넓힘 46.20).

- 앞 절들의 표면과 보장은 그대로다. 이 계약이 고쳐 쓴 문장은 표면 표, 고정 키 표와 Tab 줄의
  예외, 메뉴 콜백의 문장, 배치 상태 값의 문장, 등록 통로의 문장, 4.4 대조표의 두 줄, "가정하면 안
  되는 것"이다. 바뀐 기존 시험은 키맵의 줄 수를 단언하는 것 하나다(3에서 10으로). 계약 4의
  `RegistrationError`에는 갈래 `InvalidTitle` 하나가 더해진다. 명령 제목에만 쓰고, 패널·상태 항목·
  메뉴의 등록은 그대로다.
- 근거: 꾸러미 S1-CG의 G 차선 계약 계획(3.6절)과 주도 세션의 결정(2026-11-20), `ux.md` 2.1.1,
  2.1.2, 3, 7.1, 12절, 참고서(`zed-reference.md`) §9, §10, [ADR 0025](../adr/0025-stage-1-screen-decisions.md),
  `interfaces.md` 4.4절.
- 표기. **[출발점]**은 `ux.md`가 출발 값으로 받은 규칙이다. Zed의 문서가 말하지 않아 우리가 정했고
  Zed의 사실이 아니다. 바꾸는 일은 `ux.md`, 이 문서, fixture 사례를 함께 고치는 계약 변경이다.
  "참고서 §N"은 `zed-reference.md`의 절이다.
- 상태: 꾸러미 S1-G2가 본문을 채웠고 main에 병합되었다. 이 절의 표면은 모두 동작한다. 구현의
  자리와 시험은 46.1에 있다.

### 46.1 구현과 시험

| 무엇 | 소스(`crates/hbs_shell/src/`) | 동작의 시험(`tests/hbs_shell.rs`의 모듈) |
|---|---|---|
| 가운데 띠, 겹침 층과 그 그리기, 일곱 새 키를 받는 곳 | `shell.rs` | `tabs`, `palette` |
| 문서 탭의 메서드와 접근자, 활성 이력과 포커스(46.4), 층을 열고 닫기와 그때의 포커스(46.6), 닫기 확인(46.7) | `shell_tabs.rs`(`shell`의 자식 모듈) | `tabs` |
| 명령 팔레트의 목록(46.8), 쓸 수 있는지 묻기, 미룬 실행, 셸의 명령 넷과 탭 키의 동작(46.5) | `shell_palette.rs`(`shell`의 자식 모듈). 공개 표면으로 볼 수 없는 목록 규칙(꺼진 줄끼리의 차례, 설명, 키 힌트, 일치 범위)은 이 파일의 소스 안 시험이 손으로 쓴 행으로 본다. fixture는 쓰지 않는다 | `palette` |
| 값 타입, 명령 등록, 키맵 | `command.rs`, `document_tab.rs`, `registry.rs`, `keymap.rs` | `surface`, `fixture` |

- 공개 표면은 계약 그대로다. 오류 열거에는 46.2가 적은 갈래만 있다.
- 계약 4의 표면과 그 시험은 그대로 통과한다. S1-G2는 기존 시험(소스 안의 셸 시험과 `fixture`,
  `surface`, `support`)을 고치지 않았다.

### 46.2 표면

```rust
// keymap
pub enum ShellAction { NextRegion, PreviousRegion, OpenMenu, TogglePalette, SaveTab, CloseTab, NextTab, PreviousTab }   // + Copy
pub const KEYMAP: [(&str, ShellAction); 10];             // 고정 키 표의 열 줄. RESERVED_KEYS는 그대로

// commands
pub struct CommandContext { pub active_tab: Option<TabId> }        // 명령을 보이거나 돌릴 때 셸이 아는 것
pub struct OneLine(/* 비공개: SharedString */);                     // + Hash. 비지 않고 공백뿐이 아니고 줄바꿈이 없는 글
impl OneLine { pub fn new(text: impl Into<SharedString>) -> Option<OneLine>; pub fn as_str(&self) -> &str; }
pub enum Availability { Available, Unavailable(OneLine) }          // `쓸 수 없음(이유)`로 보인다
pub struct Command { /* 비공개: id, 제목, 설명, 실행, 쓸 수 있는지의 검사 */ }
impl Command {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>,
        run: impl Fn(&CommandContext, &mut Window, &mut App) + 'static) -> Command;
    pub fn description(self, text: OneLine) -> Command;             // 팔레트 줄의 설명
    pub fn available_when(self, check: impl Fn(&CommandContext, &App) -> Availability + 'static) -> Command;
}
pub enum RegistrationError { EmptyName, DuplicateId(SharedString), StatusCapacity, InvalidTitle }   // InvalidTitle이 새 갈래
impl Registry { pub fn add_command(&mut self, command: Command) -> Result<(), RegistrationError>; }   // EmptyName, InvalidTitle, DuplicateId
pub const COMMAND_TAB_SAVE: &str = "shell.tab.save";   pub const COMMAND_TAB_CLOSE: &str = "shell.tab.close";
pub const COMMAND_TAB_NEXT: &str = "shell.tab.next";   pub const COMMAND_TAB_PREVIOUS: &str = "shell.tab.previous";
pub const SHELL_COMMANDS: [(&str, UiPhrase, &str); 4];  // (id, 두 언어의 제목, 키 힌트), 팔레트의 차례
pub const UNAVAILABLE_NO_DOCUMENT_TAB: &str = "열린 문서 탭 없음";
pub const UNAVAILABLE_NO_OTHER_TAB: &str = "옮겨 갈 탭 없음";
pub const PALETTE_PLACEHOLDER: &str = "명령 실행";
pub const PALETTE_EMPTY: &str = "일치하는 명령 없음";
pub enum ShellError { OverlayOpen, UnknownCommand(SharedString), Unavailable { id: SharedString, reason: OneLine } }   // 글은 text_in(언어)(S7-LANG4)

// document tabs
pub struct TabId(SharedString);                                      // + Hash
impl TabId { pub fn new(text: impl Into<SharedString>) -> Option<TabId>; pub fn as_str(&self) -> &str; }
pub struct DocumentTab { /* 비공개: id, 제목, 툴팁, 저장 안 됨, 보기, 포커스 */ }
impl DocumentTab {
    pub fn new<V: Render + Focusable>(id: TabId, title: impl Into<SharedString>, view: Entity<V>, cx: &App) -> DocumentTab;
    pub fn tooltip(self, text: impl Into<SharedString>) -> DocumentTab;   // 툴팁 첫 줄. 검사는 open_tab이 한다(InvalidTitle)
    pub fn dirty(self, dirty: bool) -> DocumentTab;
}
pub struct TabInfo { pub id: TabId, pub title: SharedString, pub dirty: bool }
pub enum TabError { UnknownTab(TabId), DuplicateId(TabId), InvalidTitle, OverlayOpen }   // 글은 text_in(언어)(S7-LANG4)
pub enum TabEvent { Opened { id: TabId }, Activated { id: TabId }, SaveRequested { id: TabId, then_close: bool }, Closed { id: TabId } }
pub const UNSAVED_CONFIRM_TITLE: UiPhrase;          // "Unsaved changes" / "저장 안 된 변경"
pub const UNSAVED_CONFIRM_DETAIL: UiPhrase;
pub const UNSAVED_CONFIRM_CHOICES: [UiPhrase; 3];   // Save, Discard, Cancel / 저장, 저장 안 함, 취소
pub fn unsaved_confirm_message_in(language: UiLanguage, title: &str) -> String;
pub const UNSAVED_CONFIRM_CANCEL: usize = 2;                         // 뜰 때의 포커스이자 escape의 답

// shell
pub enum ShellOverlay { Palette, UnsavedConfirm { tab: TabId } }
impl EventEmitter<TabEvent> for Shell {}
impl Shell {
    pub fn tabs(&self) -> Arc<[TabInfo]>; pub fn active_tab(&self) -> Option<TabId>; pub fn overlay(&self) -> Option<ShellOverlay>;
    pub fn palette(&self) -> Option<Entity<Picker>>; pub fn confirmation(&self) -> Option<Entity<Modal>>;
    pub fn open_tab(&mut self, tab: DocumentTab, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn activate_tab(&mut self, id: &TabId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn set_tab_title(&mut self, id: &TabId, title: SharedString, tooltip: Option<SharedString>, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn set_tab_dirty(&mut self, id: &TabId, dirty: bool, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn request_close_tab(&mut self, id: &TabId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn discard_tab(&mut self, id: &TabId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn toggle_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn run_command(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
}
// ShellFrame에 더한 필드: pub tabs: Arc<[TabInfo]>, pub active_tab: Option<TabId>, pub overlay: Option<Rect>
// S2-RF-G(48.20의 4): pub theme: Option<Theme>  (render가 그린 테마. 첫 render 전은 None)
```

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. 닫힘을 담는 `Command`와 보기를 담는
`DocumentTab`은 그렇지 않다.

### 46.3 문서 탭과 가운데 띠

- **셸이 아는 문서 탭.** 등록한 쪽이 고른 ID(`TabId`, 불투명한 글이고 경로가 아니다), 제목, 툴팁의
  첫 줄(선택), 등록한 쪽이 정하는 저장 안 됨 여부, 포커스를 받을 수 있는 불투명한 보기다. 셸은 경로,
  문서의 id, 판을 모르고 저장하지 않는다. 저장과 닫기는 셸이 알리는 요청이다(`TabEvent`).
- `TabId::new`는 비었거나 공백뿐인 글이면 `None`이다. `DocumentTab::new(id, title, view, cx)`는 저장
  안 됨이 아니고 자기 툴팁이 없는 탭을 만든다. 탭은 보기를 붙들고, 그 포커스 handle을 만들 때 받아
  둔다. `tooltip`과 `dirty`가 그 값을 바꾼다.
- **가운데 띠는 하나다**(`ux.md` 2.1.1). 등록된 가운데 패널이 등록 순서로 먼저 오고(계약 4 그대로:
  고정이고, 닫을 수 없고, 저장 안 됨이 없다) 그 뒤에 문서 탭이 연 순서로 온다. 새 탭은 끝에 붙는다
  [출발점](새 탭의 자리는 참고서 §9.6이 확인하지 못했다). 탭 수의 상한은 없다(참고서 §9.2
  `max_tabs` null). 긴 띠는 키트의 탭 막대처럼 쪽으로 넘긴다(`hbs_ui.md` 46.20).
- **띠의 항목**(꾸러미 S1-C 결정 18절, S1-G2의 설계 결정 1). 셸은 가운데 띠를 첫 프레임 전부터 키트의
  `TabBar::set_items`로 채운다. 가운데 고정 패널은 제목에 맞춘 폭을 쓰고
  문서 탭은 제목과 필요한 저장 안 된 표시·닫기 표시 자리에 맞춘다(`hbs_ui.md` 46.20).
  가운데 밖의 영역은 활성 패널 하나를 그리고 머리에 그 이름과 닫기 동작을 둔다.
- 문서 탭은 모두 닫을 수 있다. 저장 안 된 탭에는 키트의 저장 안 된 표시가 붙는다. 표시, 닫기 표시,
  툴팁은 `hbs_ui.md` 46.20의 것이다.
- `open_tab(tab)`: 띠 끝에 붙이고, 활성으로 하고, 그 보기에 포커스를 두고, `Opened`와 `Activated`를
  차례로 보낸다. 이미 열린 ID는 `DuplicateId`이고, 그때는 호출자가 그 탭을 스스로 활성으로 한다.
  비었거나 공백뿐이거나 줄바꿈(CR, LF)이 든 제목은 `InvalidTitle`이다. 명령 제목과 같은 규칙이다
  (주도 세션의 답. 이 갈래가 `EmptyTitle`을 대신한다). 검사의 차례는 `InvalidTitle`(제목과 툴팁의
  첫 줄)이 먼저이고 `DuplicateId`가 뒤다. `add_command`의 차례와 같다. 오류이면 아무것도 바뀌지
  않는다(결정 12절, S1-G2의 읽기 5).
- **툴팁의 첫 줄**(주도 세션의 답 6절 f). 탭이 툴팁의 첫 줄을 가지면(`DocumentTab::tooltip`,
  `set_tab_title`의 `Some`) 그 줄도 제목과 같은 한 줄 규칙을 따르고 같은 오류 `InvalidTitle`로
  거절된다: 비었거나, 공백뿐이거나, 줄바꿈(CR, LF)이 들었다. `DocumentTab::tooltip`은 만드는 함수라
  검사하지 않고, 검사는 `open_tab`과 `set_tab_title`이 한다. 툴팁의 첫 줄이 없으면(`None`) 툴팁은
  제목으로 시작한다(`hbs_ui.md` 46.20). `InvalidTitle`의 글은 제목과 툴팁 첫 줄을 함께 말한다.
- `activate_tab(id)`: 활성으로 하고, 그 보기에 포커스를 두고, `Activated`를 보낸다. 이미 활성인
  탭에도 `Activated`를 보낸다(읽기 6).
  `set_tab_title(id, title, tooltip)`: 제목과 툴팁의 첫 줄을 바꾼다(제목과 주어진 툴팁 첫 줄의
  규칙은 `open_tab`과 같다, `InvalidTitle`). 검사의 차례는 `UnknownTab`이 먼저이고 `InvalidTitle`이
  뒤다(읽기 5).
  `set_tab_dirty(id, dirty)`: 저장 안 됨 여부를 바꾼다. 열려 있지 않은 ID는 모두 `UnknownTab`이다.
- 열린 탭의 목록은 바뀔 때(열기, 닫기, 제목, 저장 안 됨) 준비하고 공유 조각 하나로 내준다
  (`tabs()`, `ShellFrame::tabs`). render의 기록은 그 handle을 복제할 뿐이라 열린 탭 수에 비례해
  할당하지 않는다(`quality-rules.md` PF-1). `tabs()`에는 문서 탭만 띠의 차례로 든다. 등록 패널은 들지
  않고 `ShellFrame::active_panels`가 보인다. `active_tab()`은 활성 문서 탭이고, 등록 패널이 활성이거나
  아무것도 없으면 `None`이다.
- **가운데의 본문**(읽기 4와 15). 문서 탭이 활성인 동안 `ShellFrame::active_panels`의 가운데 칸은
  `None`이다. 그 프레임에 그린 등록 패널이 없기 때문이다. 배치 상태의 `active_panel`은 마지막에 활성이던
  등록 패널을 그대로 가리킨다(배치 상태 값의 절). 가운데에서는 활성 문서 탭의 보기가 복원 오류의 글보다
  앞선다: 배치 상태가 거절되었어도 문서 탭이 활성이면 그 보기가 보인다. 그래야 46.4의 "그 보기에
  포커스"가 선다. 문서 탭이 활성이 아니면 오류의 글이 본문의 맨 위에 보이고, 그 아래에 활성 등록
  패널이 그려진다(판정 96의 D-15: 배치 복원 오류는 알리되 가운데의 등록 패널은 그 실행에서 쓸 수 있다).
- **닫기.** `request_close_tab(id)`: 46.7. `discard_tab(id)`: 묻지 않고 닫는다. 저장 안 된 탭도 닫는다.
  이름이 하는 일을 말한다. 활성 탭이 닫히면 바로 전에 활성이던 탭이나 패널이 활성이 된다(참고서 §9.2
  `tabs.activate_on_close` `history`). 남은 것이 없으면 가운데는 `패널 없음`이다. 닫기는 언제나
  `Closed` 하나로 끝난다. 사건의 차례는 `Closed`가 먼저이고, 그 뒤에 새로 활성이 된 문서 탭의
  `Activated`가 온다. 새로 활성이 된 것이 등록 패널이면 `Activated`는 없다(읽기 3).
- **활성 이력**(꾸러미 S1-C 결정 18절, S1-G2의 설계 결정 2). "바로 전에 활성이던 것"은 셸의 활성
  이력이 정한다. 이력은 가운데에서 활성이 된 항목(문서 탭과 등록 패널)의 차례다. 처음에는 시작할 때
  활성인 등록 패널이 있다. 다시 활성이 된 항목은 끝으로 옮겨지므로 중복이 없고, 끝이 가장 최근이다.
  닫힌 문서 탭은 이력에서 빠지고, 활성 탭이 닫히면 이력의 끝이 활성이 된다. 이력은 항목을 활성으로
  할 때와 탭이 닫힐 때만 고치고, render에서 셈하지 않는다.
- **하위 보기.** 1·2단계의 탭은 보기 하나를 담는다. 문서의 하위 보기(원문 / 단계 / 다이어그램,
  `ux.md` 2.1)와 그 전환 컨트롤은 계약 55가 셸에 둔다(55.4): `DocumentTab::with_subviews`로 만든 탭이
  하위 보기를 담고, 셸이 그 탭 본문 맨 위의 띠로 바꾼다. 뷰는 서로도 셸도 부를 수 없으므로 전환은 셸에
  있다. `DocumentTab::new`로 만든 탭은 지금처럼 보기 하나다.
- 셸은 1단계에 탭에 `저장 중`을 보이지 않는다.

### 46.4 포커스

| 활성 항목이 바뀐 길 | 그 뒤의 포커스 |
|---|---|
| 띠의 탭을 누름(`TabSelectCause::Pointer`) | 문서 탭이면 그 보기. 등록 패널이면 지금처럼 띠 |
| 띠에서 `left`, `right`, `home`, `end`(`Keyboard`) | 띠에 남는다. 그래서 다음 키가 이어진다 |
| 넘김 컨트롤(`Paging`) | 그 넘김 컨트롤에 남는다 |
| `open_tab`, `activate_tab`, Ctrl+PageDown, Ctrl+PageUp, 닫힌 뒤에 활성이 된 항목 | 문서 탭이면 그 보기. 등록 패널이면 가운데 영역(패널은 셸에 포커스 handle을 주지 않는다) |

- 더 이상 그리지 않는 보기에 포커스를 남기지 않는다(키트 `restore_hidden_focus`).
- 표의 "그 보기"와 "가운데 영역"은 가운데가 보일 때다. 가운데가 숨었으면 포커스는 상태 표시줄로 간다.
  앞 절 "제목·메뉴·포커스"의 규칙과 같고, 층이 닫힐 때도 같다(46.6, 결정 12절, S1-G2의 읽기 8).
- **이미 활성인 탭을 다시 누름**(결정 12절, 답 1). 1단계에서는 포커스가 그 보기로 가지 않고 키트가 둔
  띠에 남는다. 키트는 선택이 바뀔 때만 `TabSelected`를 보내고(계약 3) 셸은 이 누르기를 알 수 없다.
  2단계부터는 다시 누름이 표의 첫 줄(누름)이다: 문서 탭이면 그 보기로 포커스가 간다(계약 28과 48,
  48.9). 소유자 화면 확인표에 있다.
- 셸의 `TabSelected` 처리기는 선택의 까닭(`cause`, `hbs_ui.md` 46.20)을 읽는다. 까닭이 포커스를
  가르는 것은 문서 탭뿐이다. 등록 패널은 어느 까닭에서도 띠가 둔 곳(띠, 또는 `Paging`의 넘김
  컨트롤)에 포커스가 남는다.

### 46.5 탭 키

- 탭 키는 포커스가 어느 영역에 있든 가운데 띠에 동작한다(`ux.md` 2.1.1). Zed에서 저장은 문맥
  `Workspace`에, 지금 탭 닫기는 `Pane`과 `Workspace`에, 다음 탭과 이전 탭은 `Pane`에 묶여 있다
  (참고서 §9.9). hbstudio에는 pane이 하나다.
- `Ctrl+S`(명령 `shell.tab.save`): 문서 탭이 활성이면 `SaveRequested { id, then_close: false }`를
  보낸다. 아니면 아무 일도 없다. 셸은 이때 저장 안 됨 여부를 보지 않는다.
- `Ctrl+W`, `Ctrl+F4`(명령 `shell.tab.close`): 문서 탭이 활성이면 그 탭의 `request_close_tab`이다.
  아니면 아무 일도 없다. 등록 패널은 닫을 수 없다.
- `Ctrl+PageDown`, `Ctrl+PageUp`(명령 `shell.tab.next`, `shell.tab.previous`): 띠에서 활성 항목의
  다음과 이전 항목을 활성으로 한다. 끝에서 멈춘다 [출발점](띠의 화살표 키와 같다. Zed가 끝에서
  도는지는 참고서에 없다). 이 두 키가 있어서, Tab이 편집기 안에 머물러도 키보드로 문서를 바꿀 수
  있다.

### 46.6 겹침 층

- 팔레트와 닫기 확인은 셸이 창 내용 위의 겹침 층(키트 `overlay_layer`, `hbs_ui.md` 46.19)에 띄운다.
  한 번에 하나다: `overlay()`가 `Palette`나 `UnsavedConfirm { tab }`이다. 계약 48이 셋을 더한다(찾기, 창
  닫기 확인, 등록한 쪽의 물음. 48.3). 계약 55가 여섯째(등록한 쪽의 대화 상자, 55.5)를 더한다. 층은 뿌리 수준의 키 묶음을
  막지 않으므로 어떤 모달도 "안전 상태로"의 키를 삼키지 못한다(`ux.md` 2.2절).
  `ShellFrame::overlay`는 층을 그린 경계다.
- 층이 떠 있는 동안 탭 키, 영역 키, 메뉴 키는 아무 일도 하지 않는다.
- 저장 안 된 탭의 `request_close_tab`은 `TabError::OverlayOpen`이다. 확인은 한 번에 하나다. 저장 안
  된 편집이 없는 탭은 물을 것이 없으므로 닫힌다.
- `open_tab`, `activate_tab`, `discard_tab`, `set_tab_title`, `set_tab_dirty`는 그대로 동작한다. 저장이나
  열기는 언제든 끝날 수 있기 때문이다. 다만 포커스를 층에서 빼앗지 않는다. 확인이 묻는 탭이 닫히면
  확인도 닫힌다.
- **층이 닫힐 때의 포커스**(주도 세션의 답). 층이 닫히면(팔레트를 닫음, 명령을 고름, 확인의 답,
  확인이 묻던 탭이 닫힘) 셸은 층이 열릴 때 활성이던 가운데 항목을 기억한 것과 지금의 활성 항목을
  견준다. 같으면 포커스는 층이 열리기 전에 있던 곳으로 돌아간다. 층이 떠 있는 동안 활성 항목이
  바뀌었으면(그 사이의 `open_tab`, `activate_tab`, 활성 탭의 닫힘) 포커스는 지금의 활성 항목으로
  간다: 문서 탭이면 그 보기, 등록 패널이면 가운데 영역(46.4). 46.7과 46.8이 "있던 곳으로"라고 적는
  것은 모두 이 규칙이다. 층이 열릴 때 포커스가 아무 데도 없었으면 활성 항목이 바뀐 때와 같다. 활성
  항목이 없으면 가운데 영역으로, 가운데가 숨었으면 상태 표시줄로 간다(결정 12절, S1-G2의 읽기 8).
- **층과 앱 메뉴**(읽기 9). 층을 열면 셸은 앱 메뉴를 닫는다. 메뉴의 떠 있는 목록이 어느 층보다 위에
  그려지기 때문이다.
- **1단계의 한계**(결정 12절, "남은 것" 5). 층이 떠 있는 동안 포커스가 있던 영역이 숨으면, 층이 닫힐 때
  포커스가 그 숨은 영역의 handle로 돌아갈 수 있다.
- **바깥 누르기.** 층은 상자 밖의 누르기를 키트 `overlay_layer`의 `on_outside_press`로 알린다
  (`hbs_ui.md` 46.19, 결정 B4). 팔레트는 그 알림에 닫힌다. 닫기 확인은 아무것도 하지 않는다(46.7).
  어느 쪽이든 누르기는 층 아래에 닿지 않는다.

### 46.7 닫기 확인

1. 닫기는 `Ctrl+W`, `Ctrl+F4`, 탭의 닫기 표시, `request_close_tab`, 팔레트의 `탭: 닫기`로 요청한다.
2. 저장 안 된 편집이 없는 탭은 바로 닫히고 셸이 `Closed`를 보낸다.
3. 저장 안 된 탭은 닫히지 않고, 셸이 겹침 층에 키트의 `Modal`을 띄운다(`confirmation()`).

   | 자리 | 문구 | 상수 |
   |---|---|---|
   | 제목 | `저장 안 된 변경` | `UNSAVED_CONFIRM_TITLE` |
   | 글 | `'{title}'의 변경 내용을 저장할까요?`. `{title}`은 그 탭의 제목이다 | `unsaved_confirm_message` |
   | 덧붙임 | `저장하지 않으면 변경 내용이 사라진다.` | `UNSAVED_CONFIRM_DETAIL` |
   | 답(이 차례) | `저장` / `저장 안 함` / `취소` | `UNSAVED_CONFIRM_CHOICES` |

4. 뜰 때의 포커스는 `취소`에 있고 `Escape`도 `취소`를 고른다(`UNSAVED_CONFIRM_CANCEL`). 아무것도
   바꾸지 않는 답이기 때문이다. 답 사이의 키와 바깥 누르기는 키트 모달의 것이다: `Tab`, `Shift+Tab`,
   `left`, `right`가 답 사이를 옮기고 끝 답과 첫 답 사이에서 돌고 상자를 떠나지 않고, `Enter`와
   `Space`가 고르고, 상자 밖을 눌러도 아무것도 고르지 않는다(셸은 층의 바깥 누르기 알림에 아무것도
   하지 않는다, 46.6).
5. `저장`: 확인이 닫히고, 포커스가 돌아가고(46.6의 "층이 닫힐 때의 포커스"), 셸이
   `SaveRequested { id, then_close: true }`를 보낸다. 탭은 열려 있다. 등록한 쪽이 저장한다(46.10).
6. `저장 안 함`: 탭을 닫고 `Closed`를 보낸다. `취소`: 아무 일도 없다.
7. 활성이 아닌 탭의 닫기를 요청해도 그 탭을 활성으로 만들지 않는다. 글이 그 탭의 제목을 든다.
8. 글이 드는 제목은 확인이 뜰 때의 제목이다. 확인이 떠 있는 동안 `set_tab_title`이 그 탭의 제목을
   바꿔도 떠 있는 확인의 글은 그대로다. 키트의 `Modal`에는 뜬 뒤에 내용을 바꾸는 메서드가 없다
   (`hbs_ui.md` 46.19. 꾸러미 S1-C 결정 18절, S1-G2의 "남은 것" 3).

- 그래서 요청한 저장이 탭을 스스로 닫는 일이 없고, 새 편집이 도중에 사라지지 않는다. 저장 안 된
  탭은 `저장 안 함`이라는 답이나 등록한 쪽이 부른 `discard_tab` 없이는 사라지지 않는다.
- 저장이 도는 동안 온 닫기 요청은 보통의 닫기 요청이다. 등록한 쪽이 달리 알릴 때까지 탭은 저장
  안 됨이므로 확인이 뜨고, `저장`은 등록한 쪽에 다시 요청한다. 그 문서 서비스가 `저장 중`이라고
  답하고(`InProgress`, `hbs_workspace.md` 3.7절 8번), 기다리던 "저장 뒤 닫기" 하나는 그대로 남는다.
- 확인은 앱이 그린다. Zed의 기본은 시스템 대화상자다(참고서 §9.4 `use_system_prompts`). 시스템
  대화상자는 창의 키 처리를 막는데, 어떤 모달도 "안전 상태로"의 키를 삼키지 못해야 한다
  (`ux.md` 2.2절).
- 문구, 답의 차례, 기본 답, 활성이 아닌 탭을 활성으로 만들지 않는 것은 [출발점]이다. Zed의 확인
  창에서 이것들은 확인하지 못했다(참고서 §9.4). 소유자 화면 확인표에 있다(`ux.md` 12절).

### 46.8 명령 팔레트

- **열기와 닫기.** `toggle_palette`(`Ctrl+Shift+P`, `F1`. 참고서 §10.7의 `command_palette::Toggle`,
  문맥 `Workspace`)는 겹침 층에 키트의 `Picker`를 띄운다. 자리 문구는 `명령 실행`(`PALETTE_PLACEHOLDER`),
  맞는 명령이 없을 때의 문구는 `일치하는 명령 없음`(`PALETTE_EMPTY`)이고, 포커스는 검색 칸에 간다.
  `Escape`가 닫는다(참고서 §10.7 `menu::Cancel`). 여는 두 키와 바깥 누르기(키트 층의 알림, 46.6)도
  닫는다 [출발점](참고서 §10.4: 확인하지 못함). 닫히면 포커스는 46.6의 "층이 닫힐 때의 포커스"대로
  간다. 닫기 확인이 떠 있으면 `toggle_palette`는 `ShellError::OverlayOpen`이다.
- **목록** [출발점]. 검색어가 비었으면 등록된 명령이 등록 순서로 오고 그 뒤에 셸의 명령 넷이 온다.
  검색어가 있으면 제목에 연속해서 맞는 명령들을 같은 등록 순서로 보인다. 연속 일치가 하나도 없으면
  글자가 순서대로 맞는 명령들을 등록 순서로 보인다(ADR 0054). 키트의 `match_label`이 찾은 범위를
  줄에 표시한다(`hbs_ui.md` 46.16). 목록이 바뀔 때마다 쓸 수 있는
  첫 항목이 활성이다.
- **줄**(`ux.md` 2.1.2). 제목(일치 범위 표시), 설명, 키 힌트, 꺼진 항목의 이유. 설명은 명령에
  `Command::description`으로 준 것이고 고르기 목록 줄의 `detail`로 보인다. 설명이 없는 명령의 줄에는
  설명이 없다. 셸의 명령 넷에는 설명이 없다(주도 세션의 답).
- **셸의 명령**(`SHELL_COMMANDS`).

  | id | 제목 | 키 힌트 | 쓸 수 없을 때 |
  |---|---|---|---|
  | `shell.tab.save` | `탭: 저장` | `Ctrl+S` | 활성 문서 탭이 없으면 `쓸 수 없음(열린 문서 탭 없음)` |
  | `shell.tab.close` | `탭: 닫기` | `Ctrl+W` | 활성 문서 탭이 없으면 `쓸 수 없음(열린 문서 탭 없음)` |
  | `shell.tab.next` | `탭: 다음 탭` | `Ctrl+PageDown` | 띠의 항목이 둘보다 적거나 활성 항목이 없으면(48.13) `쓸 수 없음(옮겨 갈 탭 없음)` |
  | `shell.tab.previous` | `탭: 이전 탭` | `Ctrl+PageUp` | 띠의 항목이 둘보다 적거나 활성 항목이 없으면(48.13) `쓸 수 없음(옮겨 갈 탭 없음)` |

  이유는 `UNAVAILABLE_NO_DOCUMENT_TAB`과 `UNAVAILABLE_NO_OTHER_TAB`이다. 명령을 고른 결과는 같은
  키를 누른 것과 같다(46.5).
- **등록한 명령.** `Registry::add_command`로 창을 만들기 전에 등록한다. 이 차례로 보고 첫 결함을
  거절한다: 비었거나 공백뿐인 ID는 `EmptyName`, 비었거나 공백뿐이거나 줄바꿈(CR, LF)이 든 제목은
  `InvalidTitle`(주도 세션의 답), 이미 등록된 ID와 셸의 명령 넷의 ID는 `DuplicateId`다. 그래서 키트
  고르기 목록이 한 줄이 아닌 제목 때문에 목록 전체를 거절하는 일(`hbs_ui.md` 46.16의 `Multiline`)이
  없다. 제목은 `이름공간: 동작` 꼴의 한국어다(참고서 §10.3, `ux.md` 0절). 등록한 명령에는 키 힌트가
  없다. 키는 계약 변경으로만 더한다.
- **한 줄 글**(`OneLine`, 계획 G-7). 쓸 수 없는 이유와 명령의 설명은 검사한 값이다: `OneLine::new`는
  비었거나 공백뿐이거나 줄바꿈이 든 글이면 `None`이다. 그래서 이유가 빈 꺼진 항목
  (`MissingDisabledReason`)과 줄바꿈이 든 이유·설명(`Multiline`)이 고르기 목록에 가지 않는다.
  두 언어의 짝은 `OneLine::bilingual(&'static str, &'static str)`이고, 실행 때 짓는 짝은
  `OneLine::bilingual_shared(SharedString, SharedString)`이다(꾸러미 FX-SAFE3 수정 회차 1. 저장소의 글이
  든 팔레트 벤치 줄의 이유, `hbstudio.md` 「연결 없이 안전 상태로」). 둘 다 두 쪽을 같은 검사로 보고,
  `text_in(언어)`가 그 언어의 쪽을 준다. 같음과 해시는 전처럼 한국어 쪽으로 본다.
- **쓸 수 있는지** [요구](`ux.md` 2.1.2의 "실제로 동작하는 것만"). 검사(`available_when`)는
  `CommandContext`와 앱 상태를 받는다. 검사는 **동기**다: 셸의 갱신 안에서 돌므로 셸을 읽거나 갱신하지
  않고, 셸에서 필요한 것은 `CommandContext`로 받는다. 셸은 팔레트를 열 때 모든 검사에 묻고, 고른
  명령의 검사에 실행 바로 전에 다시 묻는다. `Unavailable(reason)`이면 목록에서 빼지 않고
  `쓸 수 없음(reason)`과 함께 꺼 두고 실행하지 않는다(`ux.md` 3절, `quality-rules.md` FB-3). 이유는
  `OneLine`이다. 검사가 없는 명령은 언제나 쓸 수 있다. `쓸 수 없음(reason)`의 꼴은 셸이 만들고 키트의
  고르기 목록은 받은 이유를 그대로 보인다(`hbs_ui.md` 46.16).
- **묻는 때**(결정 12절, S1-G2의 읽기 10). 셸은 팔레트를 열 때 모든 검사에 한 번 묻는다. 글자를 칠
  때는 그 답으로 거르기만 하고 다시 묻지 않는다. 고른 명령은 실행 바로 전에 다시 묻는다. 그때
  `Unavailable`이 오면 "목록을 새로 만든다"는 모든 검사에 다시 묻고 지금의 검색어로 목록을 다시 짓는
  것이다.
- **실행.** 쓸 수 있는 항목에서 `Enter`(또는 그 줄을 누름): 팔레트가 닫히고, 포커스가 돌아가고(46.6),
  셸의 갱신이 끝난 뒤에 `run`이 그때의 `CommandContext`로 불린다. 실행은 **미룸**이므로 명령이 셸의
  어느 메서드를 불러도 된다(예: 탭 열기). 실행 바로 전의 물음에 `Unavailable`이 오면 아무것도 돌지
  않고, 팔레트는 목록을 새로 만들어 열린 채로 있다. `run_command(id)`는 팔레트 없이 같은 일을 한다.
  모르는 ID는 `UnknownCommand(id)`, 쓸 수 없는 명령은 `Unavailable { id, reason }`이고 곧바로
  돌려준다. `run_command`는 층을 보지 않는다: 오류는 이 둘뿐이다(읽기 12).
- **셸의 명령 넷도 미뤄서 돈다**(읽기 11). 동작은 같은 키와 같다(46.5). 그래서 실행되는 때에 층이 떠
  있으면 아무 일도 하지 않는다(46.6).
- **검색 칸의 거절과 그리기 실패**(결정 12절, 답 3). 검색 칸의 `Rejected`(줄바꿈이 든 붙여넣기 같은
  것)와 `RenderFailed`는 1단계에서 셸이 받기만 하고 어디에도 보이지 않았다. 1단계에는 사람에게 보이는
  앱이 없다. 계약 48부터 셸은 둘을 `ShellNotice`로 알리고(48.8), 보일 자리(상태 표시줄)는 2단계의
  조립이 둔다.
- **키.** 목록의 키, 조합 중의 키, `Tab`은 키트 고르기 목록의 것이다(`hbs_ui.md` 46.16, `ux.md`
  2.1.2): 위와 아래 화살표, `PageDown`, `PageUp`, `Enter`, `Escape`. `Home`과 `End`는 검색 칸의
  캐럿 키다. `Tab`과 `Shift+Tab`은 소비되고 아무 일도 하지 않는다. 검색 칸에서 한글을 조합하는 동안
  팔레트의 키는 동작하지 않는다.
- 1단계에는 이력 순위, 별칭, 키 묶음을 바꾸는 단추가 없다(46.12).

### 46.9 메뉴 콜백

`Registry::add_menu`의 콜백은 명령의 실행처럼 **미뤄서** 돈다: 셸이 항목의 고름을 받은 갱신이 끝난
뒤에 불린다. 그래서 메뉴 항목이 셸의 메서드를 불러도 된다(2단계의 열기와 저장 항목). 계약 4에서는
셸의 갱신 안에서 불려서, 셸을 부르는 콜백은 gpui가 panic했다. 표면과 메뉴의 키는 그대로이고 기존
메뉴 시험이 그대로 통과한다.

### 46.10 등록하는 쪽의 의무

탭이 `저장 안 됨`(`ux.md` 3절)인지 알리는 것과 저장하는 것은 탭을 등록한 쪽의 일이다. 등록하는
쪽은 2단계의 조립(실행 파일 `hbstudio`)이고, 셸에 닿는 호출은 모두 조립이 한다. 뷰는 셸을 부를 수
없다.

- **연다.** `DocumentTab::new`로 탭을 만들고(처음 저장 안 됨은 `dirty`, 툴팁의 첫 줄은 `tooltip`.
  제목과 툴팁의 첫 줄은 한 줄로 준다, 46.3) `open_tab`으로 연다. `TabId`와 자기가 만든 보기의
  대응은 등록한 쪽이 갖는다.
- **알린다.** 문서의 저장 안 됨 여부가 바뀔 때마다 `set_tab_dirty`를, 제목이 바뀌면 `set_tab_title`을
  부른다. 셸은 저장 안 됨을 스스로 정하지 않는다. 표시는 등록한 쪽이 알린 값 그대로다.
- **저장한다.** `SaveRequested { id, then_close }`를 받으면 그 문서를 저장한다. 결과가 오면 문서에서
  저장 안 됨을 다시 알린다(`set_tab_dirty(id, 문서의 값)`). `then_close`이고 저장이 성공했으면
  `request_close_tab(id)`를 다시 부른다. 깨끗한 탭은 닫히고, 파일을 쓰는 사이에 다시 고친 탭은 확인이
  다시 뜬다. 저장이 실패하면 탭을 그대로 둔다. 탭은 `저장 안 됨`으로 남는다(`quality-rules.md`
  ER-7).
- **닫는다.** `Closed { id }`를 받으면 그 문서를 닫는다. 파일을 쓰는 중이어도 그렇다. 묻지 않고 버릴
  때만 `discard_tab`을 부른다.
- **낱말이 늘 보이는 자리를 둔다.** 탭 띠의 저장 안 된 표시는 `ux.md` 3절 규칙(상태 라벨은 아이콘 +
  문구)의 이름 붙은 예외다. 예외: 탭 띠에서 `저장 안 됨`은 표시만 늘 보이고 낱말은 그 탭의 툴팁에
  있다. 그 대신 낱말은 활성 문서의 상태 표시줄 항목에 늘 보인다. 이 항목은 [요구]이고 앱이 처음
  뜨는 2단계의 조립에 들어간다. 그 항목은 등록한 쪽의 상태 표시줄 항목(`StatusItem`)이고 활성
  문서의 `저장 안 됨`과 `저장 중`을 보인다. 셸은 그 항목을 만들지 않는다. 1단계에는 띄울 앱이
  없으므로(설계 12장) 이 예외가 사용자에게 보이는 동안에는 언제나 그 항목이 함께 있다.
- **명령을 등록한다.** 있는 기능의 명령만 등록한다. 제목은 한 줄로, 이유와 설명은 `OneLine`으로
  준다(46.8). 편집기에 닿는 명령도 조립이 등록하고, 그
  `run`은 `CommandContext::active_tab`으로 활성 탭을 알아 그 보기의 메서드를 부른다. 뷰는 명령을
  등록하지 않고 명령의 타입은 셸 밖으로 나가지 않는다.
- **키.** 앞 절의 의무 그대로다: `install_keymap`을 부른 뒤 마지막에 `install_text_input_keymap`을
  부른다. Tab이 편집기 안에 머무르므로 편집기를 담은 보기에서 나가는 길은 영역 키다.

### 46.11 보장과 가정하면 안 되는 것

**보장:** 셸은 문서의 종류를 모른다(`interfaces.md` 4.4절). 저장 안 된 탭은 `저장 안 함`이라는 답이나
등록한 쪽이 부른 `discard_tab` 없이는 사라지지 않는다. 닫기는 언제나 `Closed` 하나로 끝난다. 키맵은
상수 표 하나다. 계약 4의 영역, 패널, 배치 동작은 그대로다. 명령의 실행과 메뉴 콜백은 셸이 갱신되는
동안 돌지 않는다. 열린 탭의 목록은 바뀔 때 준비하고 render에서 만들지 않는다.

**호출자가 가정하면 안 되는 것:** 셸이 문서를 저장한다. `SaveRequested`가 저장되었다는 뜻이다.
`then_close` 뒤에 탭이 저절로 닫힌다(등록한 쪽이 다시 요청한다, 46.7). `TabId`가 경로다. 셸이 열린
탭을 다음 시작에 복원한다(복원은 조립이 한다, 계약 49). 탭은 언제까지나 보기 하나를 담는다(46.3).
밖에서 명령의 키를 등록할 수 있다(키는 계약 변경으로만 더한다). 쓸 수 있는지의 검사가 셸을 읽어도
된다. 떠 있는 닫기 확인의 글이 그 뒤에 바뀐 탭의 제목을 따라간다(46.7의 8). 1단계에서는 이미 활성인
탭을 누르면 포커스가 그 보기로 간다는 것도 가정하면 안 되었다(46.4. 2단계는 48.9). 창을 닫을 때의
확인은 계약 48이 셸에 둔다(48.6).

### 46.12 Zed의 본보기와 차이

**문서 탭.** 본보기는 참고서 §9(탭과 pane)다. 따르는 것: 연 항목마다 탭 하나이고 상한이 없다(§9.2).
닫기 표시는 제목의 오른쪽에 있고 활성 문서에서 또는 문서 탭에 포인터를 올렸을 때 보인다(§9.2). 활성 탭을 닫으면 바로 전에 활성이던
것이 활성이 된다(§9.2). 자동 저장이 없고 저장을 묻는 확인이 있다(§9.4). 키 `ctrl-s`, `ctrl-w`,
`ctrl-f4`, `ctrl-pagedown`, `ctrl-pageup`(§9.9). 탭 막대의 색(§9.8).

다른 점(`ux.md` 2.1.1):

| Zed(참고서) | hbstudio |
|---|---|
| pane 분할과 pane을 다루는 키(§9.7) | 없다 |
| 닫을 때의 확인은 기본으로 시스템 대화상자다(§9.4) | 앱이 그린다(46.7) |
| 앱을 닫을 때 묻지 않고 저장 안 된 버퍼를 다시 시작할 때 복원한다(§9.4) | 저장 안 된 글을 재시작 너머로 두지 않는다. 저장 안 된 탭이 있는 창을 닫을 때는 묻는다(2단계의 조립 계약) |
| preview 탭(§9.5) | 없다 |
| 탭 전환기(`ctrl-tab`), 번호로 고르기(`alt-1`~`alt-9`, `alt-0`), 위치 이력의 앞뒤(§9.3) | 탭 전환기는 있다(꾸러미 UXR-FIN2, 아래 「꾸러미 UXR-FIN2」). 위치 이력은 조립이 한다(꾸러미 UXR-NAV). 번호로 고르기는 없다 |
| 탭 순서 바꾸기, 고정, 닫은 탭 다시 열기(§9.6) | 닫은 탭 다시 열기는 조립이 한다(꾸러미 UXR-WORK). 순서 바꾸기와 고정은 없다 |
| 여러 탭을 한꺼번에 닫는 동작들(§9.2) | 다른 탭 닫기 하나만 있다(꾸러미 UXR-FIN2). 그 밖은 없다 |
| 다른 이름으로 저장(`ctrl-shift-s`), 모두 저장(`ctrl-k s`), 정리하지 않고 저장(`ctrl-k ctrl-shift-s`)(§9.4, §9.9) | 가져오지 않는다(계약 48이 정했다, 48.12) |
| 창 닫기(`ctrl-shift-w`), 끝내기(`ctrl-q`)(§9.2, §9.9) | 키를 가져오지 않는다(48.12). 창 닫기는 팔레트의 명령, 끝내기는 앱 메뉴의 `종료`다(조립) |
| 파일 찾기의 둘째 키 `ctrl-e`(§9.9) | 가져오지 않는다(48.12) |
| 탭의 메뉴, 탭 막대의 이력·새 문서·분할·확대 단추(§9.2, §9.3, §9.7) | 없다 |
| 디스크에서 지워진 파일의 탭 제목에 취소선(§9.2) | 표시하지 않는다. 파일을 감시하지 않는다 |
| 가운데 pane이 비면 환영 쪽(§9.2) | `패널 없음`. 환영 쪽은 4단계에 생긴다 |
| 다음과 이전 탭은 문맥 `Pane`, 저장은 `Workspace`, 닫기는 둘 다(§9.9) | 탭 키는 포커스가 어느 영역에 있든 가운데 띠에 동작하고, 다음과 이전 탭은 끝에서 멈춘다 |

- 1단계에 없지만 차이가 아닌 것: 파일 열기와 새 문서(Zed의 `ctrl-o`, `ctrl-k ctrl-o`, `ctrl-n`. 2단계의
  조립), 열린 탭의 복원(2단계).
- Zed의 동작을 확인하지 못해 우리가 정한 것 [출발점]: 저장 안 된 표시와 닫기 확인의 모양(§9.4), 새
  탭이 들어가는 자리(§9.6), 긴 띠의 쪽 넘김(§9.8, 키트의 것).

**명령 팔레트.** 본보기는 참고서 §10이다. 따르는 것: 여는 키 `ctrl-shift-p`와 `f1`(§10.7). 글자를 치면
걸러지고 `enter`로 실행하고 `escape`로 닫는다(§10.2, §10.7). 위와 아래 화살표로 옮긴다(§10.7).
제목이 `이름공간: 동작` 꼴이다(§10.3). 줄에 그 명령의 키가 보인다(§10.3).

다른 점(`ux.md` 2.1.2):

| Zed(참고서) | hbstudio |
|---|---|
| 명령을 쓴 이력으로 순위를 매긴다(`command_palette.use_command_history`, §10.2) | 이력 순위가 없다. 순서는 46.8의 규칙이다 |
| 별칭(`command_aliases`, §10.2) | 없다 |
| 키 묶음을 바꾸고 더하는 단추(§10.3) | 없다. 키맵 편집기가 없다 |
| 닫은 목록을 다시 여는 동작(`ctrl-k ctrl-p`, §10.4) | 없다 |
| 목록 동작에 묶인 `ctrl-n`, `ctrl-p`, `ctrl-c`, `ctrl-enter`, `alt-enter`, `ctrl-alt-enter`, `shift-alt-enter`, `shift-pageup`, `shift-pagedown`, `shift-backspace`, 그리고 문맥 없는 `home`과 `end`(§10.7) | 팔레트의 목록 동작으로 쓰지 않는다. `home`과 `end`는 검색 칸의 캐럿 키이고, `ctrl-p`는 2단계의 파일 찾기다 |
| 지금 쓸 수 없는 동작이 팔레트에서 숨는 예가 있다(§10.5) | 숨기지 않는다. 이유와 함께 꺼 둔다 |

- Zed의 동작을 확인하지 못해 우리가 정한 것 [출발점]: 맞추기 규칙과 순서, 검색어가 비었을 때의
  목록, 목록이 바뀔 때의 활성 항목, 끝에서 멈추기, `Tab`, `PageUp`과 `PageDown`, 여는 키와 바깥
  누르기로 닫기, 뜨는 자리(§10.2, §10.4, §10.6).

### 46.13 이 단계에 없는 것과 그것을 넓히는 계약

2단계의 몫은 계약 48(셸)과 49(조립)가 나누었다. 아래 목록의 셸 몫은 "계약 48 추가" 절에 있다.

- 파일 열기와 새 문서, 파일 찾기(`Ctrl+P`), 열린 탭의 저장과 복원, 저장 안 된 탭이 있는 창을 닫을 때의
  확인, 활성 문서의 `저장 안 됨`과 `저장 중`을 보이는 상태 표시줄 항목, 팔레트 검색 칸의 거절과 그리기
  실패를 보이는 자리(상태 표시줄, 46.8): 2단계 물결 2의 조립 계약. 셸의 몫(찾기, 창 닫기 확인, 알림,
  배치의 글)은 계약 48이다.
- 이미 활성인 탭을 다시 누를 때 그 보기로 포커스를 주는 것: 키트가 바뀌지 않은 포인터 선택에도
  `TabSelected`를 내게 하는 계약 변경이 2단계의 조립과 함께 한다(46.4).
- 다른 이름으로 저장, 모두 저장, 정리하지 않고 저장, 창 닫기와 끝내기의 키: 2단계의 조립 계약.
- 문서의 하위 보기와 그 전환 컨트롤: 3단계의 계약 55(55.4).
- 환영 쪽: 4단계.
- 셸의 고정 키에 `F4`, `Ctrl+Shift+F5`, "안전 상태로"의 키를 더하는 것: 그 화면을 만드는 단계의
  계약 변경(`ux.md` 7.1). `F4`, `Shift+F5`, `Ctrl+Shift+F5`(와 `Ctrl+Shift+M`)는 3단계의 계약 55가 더했다(55.3).
  "안전 상태로"의 키는 4단계의 몫이다.
- 1단계의 한계로 받아들인 것(결정 12절, "남은 것" 4와 5). 복원된 상태가 없는 패널 ID를 가리켜 가운데에
  활성 항목이 없으면, `탭: 다음 탭`과 `탭: 이전 탭`은 띠의 항목 수만 보므로 쓸 수 있음으로 보이지만
  아무 일도 하지 않았다. 이것은 꾸러미 S2-G4가 고쳤다(48.13). 층이 떠 있는 동안 포커스가 있던 영역이
  숨는 경우는 46.6에 있다.

### 46.14 fixture와 시험 대상

**기능 `fixtures`.** `crates/hbs_shell/src/fixtures/`의 손으로 만든 시험 값이다. 기본 기능이 아니고
키트의 fixture를 부르지 않는다. 이 값을 이름으로 부를 수 있는 곳은 크레이트의 `tests\` 아래와
`src\fixtures\` 안뿐이다(gate가 본다, `tools/README.md`의 "Fixture paths"). 기대값은 이 문서와
`ux.md`의 규칙에서 손으로 썼고 시험 대상 코드가 만든 것이 아니다.

| 값 | 담은 것 |
|---|---|
| `expected_keymap()` | `KEYMAP`의 줄을 근거(`Evidence`)와 함께(계약 48부터 열두 줄, 48.15. 계약 55의 열여섯 줄은 `expected_keymap_stage3()`, 55.10). 근거는 참고서 §9.9나 §10.7 표의 동작과 문맥(`Evidence::Zed { section, action, context }`), 또는 계약 4의 세 키(`Evidence::Ours`) |
| `expected_strings()` | 팔레트의 두 문구, 셸의 명령 넷(id, 제목, 키 힌트), 두 이유(`ShellStrings`) |
| `expected_unsaved_confirm(title)` | 닫기 확인을 평범한 부분으로: 제목, 글, 덧붙임, 답 셋, 처음 답과 취소 답의 번호(`UnsavedConfirm`). `Shell::confirmation()`의 `ModalSpec`과 견준다 |
| `palette_cases()` | 등록할 명령(id, 제목)과 쓸 수 없는 것의 이유, 설명이 있는 명령과 그 설명(`described`), 등록 패널 수, 열 문서 탭 수(마지막이 활성), 검색어, 기대하는 목록(id와 꺼진 항목의 이유)의 차례(`PaletteCase`). 빈 검색어, 활성 문서 탭이 있을 때와 없을 때, 쓸 수 없는 등록 명령, 설명이 있는 명령, 등급마다, 첫 일치의 자리를 바이트로 세면 차례가 바뀌는 때(결정 B3), 대소문자, 빈칸이 든 검색어, 맞는 것이 없을 때 |

**통합 시험 대상.** `tests/hbs_shell.rs` 하나다. 기능 없이 빌드하면 `compile_error!`로 멈추므로
`--all-features`로 돌린다. 모듈은 `mod.rs`가 있는 폴더다.

| 모듈 | 내용 | 쓰는 쪽 |
|---|---|---|
| `support` | 공개 표면만 쓰는 창 없는 시험 수단 `ShellHarness`(그리기, 키, 포커스, 크기, 글꼴, 테마, 사건 기록), 포커스를 받는 시험 보기 `TestView`, 셸이 생기기 전에 등록한 콜백이 셸을 부르게 하는 `ShellSlot`과 셸의 메서드를 부르는 명령 `shell_command`, 명세 문서의 표 읽기와 그 시험 | 계약 46 |
| `surface` | 동작하는 함수마다 시험 하나: 키맵 등록, 값 타입(`OneLine` 포함), 오류 문구(제목과 툴팁 첫 줄을 함께 말하는 `TabError::InvalidTitle` 포함), 명령 등록(`InvalidTitle` 포함), 아무것도 열지 않은 셸, 미루는 메뉴 콜백 | 계약 46 |
| `fixture` | fixture의 성질마다 시험 하나, 키 표의 두 시험(손 사본과의 대조, 참고서 §9.9·§10.7과 `ux.md` 7.1절의 근거 확인), 고정 문구와 `ux.md` 2.1.1·2.1.2절의 대조 | 계약 46 |
| `tabs` | 문서 탭과 닫기 확인의 동작 시험: 열기와 활성, 제목과 저장 안 됨, 누르기와 키의 포커스, 넘김 컨트롤, 닫기와 그 뒤의 활성 항목, 닫기 표시, 확인의 세 답, 층이 떠 있는 동안의 키, 탭의 키, 등록 패널과 함께, 배치 상태 판 1, 한 줄 규칙 | 꾸러미 S1-G2 |
| `palette` | 명령 팔레트의 동작 시험: 열고 닫기와 그 뒤의 포커스, 거르기와 실행, 셸을 부르는 명령, 쓸 수 없는 명령, 검사가 받는 활성 탭, 한글 조합, 층의 키, 셸의 명령 넷, 키 표의 줄마다의 동작, `palette_cases()`의 차례 | 꾸러미 S1-G2 |

수단은 창을 열지 않고 OS 입력을 합성하지 않는다. 소스 안의 기존 시험은 그대로이고 fixture를 쓰지
않는다. S1-G2가 더한 소스 안의 시험(`shell_palette.rs`의 목록 규칙, 46.1)도 fixture를 쓰지 않는다.
창 없는 시험의 그림은 실제 Windows의 그림이 아니다. 눈으로 볼 것(닫기 확인의 모양과 낱말,
팔레트가 뜨는 자리, 저장 안 된 표시와 긴 띠의 쪽 넘김, 가운데 띠의 제목과 문서 표시에 맞춘 탭 폭,
키보드로 문서를 바꾸기)은 소유자 화면 확인표에 있다(`ux.md` 12절).

### 46.15 계획의 글자보다 더 정한 것과 주도 세션의 답

주도 세션이 2026-11-20에 행 2의 요청 넷에 답했고(꾸러미 S1-CG의 결정 5절), 행 3 보완과 행 3
마무리의 요청에도 답했다(6절, 7절). 구현 꾸러미 S1-G2의 요청에는 12절이 답했다. 답은 위의 절들에
들어 있다.

**이 문서가 계약 꾸러미의 코드에 맞춰 적은 것.**

1. 고정 문구의 상수 이름과 꼴: `SHELL_COMMANDS`(id, 제목, 키 힌트의 묶음 넷), `PALETTE_PLACEHOLDER`,
   `PALETTE_EMPTY`, `UNAVAILABLE_NO_DOCUMENT_TAB`, `UNAVAILABLE_NO_OTHER_TAB`, `UNSAVED_CONFIRM_TITLE`,
   `UNSAVED_CONFIRM_DETAIL`, `UNSAVED_CONFIRM_CHOICES`, `UNSAVED_CONFIRM_CANCEL`,
   `unsaved_confirm_message`. 계획은 문구와 "제품 상수와 손 사본"만 정했다.
2. `add_command`는 셸의 명령 넷의 ID도 `DuplicateId`로 거절한다. `run_command(id)`가 명령 하나를
   고르려면 ID가 겹치지 않아야 한다.
3. "비었음"에 공백뿐인 글이 든다: `TabId::new`, `add_command`의 ID와 제목, 탭의 제목, `OneLine`.
   계약 4의 등록과 같다.
4. `tabs()`와 `ShellFrame::tabs`에는 문서 탭만 들고 등록 패널은 들지 않는다. 문서 탭은 모두 닫을 수
   있다.
5. 일곱 새 키는 문맥 `Shell`에 묶인다(`install_keymap`). 그 동작을 받는 곳은 S1-G2가 `shell.rs`에
   더했다(46.1).
6. 셸의 `TabSelected` 처리기는 까닭을 구조 분해로 읽는다. 46.4의 표에서 까닭이 포커스를 가르는 것은
   문서 탭뿐이다.
7. 오류의 `Display` 문구.

**정하지 않았던 셋과 그 답.**

1. 한 줄이 아닌 제목과 이유: `add_command`는 비었거나 공백뿐이거나 줄바꿈이 든 제목을
   `RegistrationError::InvalidTitle`로 거절한다. `Unavailable`의 이유는 생성자가 그런 글을 거절하는
   값 타입이다(46.8). 탭의 제목도 같은 규칙이고 `TabError::InvalidTitle`이 `EmptyTitle`을 대신한다
   (46.3).
2. 층이 닫힐 때의 포커스: 층이 열릴 때의 활성 가운데 항목이 그대로이면 있던 곳으로, 아니면 활성
   항목으로(46.6).
3. 팔레트 줄의 설명: `Command`에 선택적인 한 줄 설명이 생기고 줄이 그것을 보인다(46.8).

행 2의 요청 4(시험 지원의 `ShellSlot`, `shell_command`)는 받아들여졌다.

**이 문서가 답에서 읽어 낸 것.**

1. 이유의 값 타입은 하나로 두고 설명에도 쓴다: `OneLine`. 이름은 답에 없어 이 문서가 정했다. 설명도
   한 줄이어야 고르기 목록이 받으므로 같은 검사를 쓴다. 빈 설명은 `None`으로 준다.
2. `add_command`의 검사 차례: ID(`EmptyName`), 제목(`InvalidTitle`), 겹치는 ID(`DuplicateId`).
3. `ShellError::Unavailable`의 이유도 `OneLine`이다(검사가 돌려준 값 그대로).
4. 팔레트는 바깥 누르기의 알림에 닫히고 닫기 확인은 아무것도 하지 않는다. 알림은 어느 마우스 단추든
   온다(`hbs_ui.md` 46.19).

1, 3, 4는 행 3 보완이 확인을 청한 읽기 열하나에 들고, 주도 세션이 적힌 대로 받아들였다(결정 6절,
요청 1). 2(검사의 차례)는 결정 7절이 받아들였다.

**정하지 않았던 것과 그 답.** 탭 툴팁의 첫 줄은 제목과 같은 한 줄 규칙을 따르고 같은 오류
`TabError::InvalidTitle`로 거절된다(결정 6절, 요청 2의 f. 46.3 "툴팁의 첫 줄"). 이 문서가 그 답에서
정한 것: 검사하는 곳은 `open_tab`과 `set_tab_title`이고 만드는 함수 `DocumentTab::tooltip`은 검사하지
않는다(만드는 함수는 실패하지 않는다). 그래서 `InvalidTitle`의 글이 제목과 툴팁 첫 줄을 함께 말한다.
결정 7절이 이 읽기를 받아들였다. 키트의 `TabItem::tooltip`은 어떤 글이든 받는 채로 두고, 한 줄 규칙은
셸의 것이다(`hbs_ui.md` 46.20).

**S1-G2의 읽기와 답**(결정 12절).

- 계약이 정하지 않아 S1-G2가 읽은 열(보고의 설계 결정 3, 4, 5, 6, 8, 9, 10, 11, 12, 15)이 받아들여졌다.
  자리: 3, 4, 5, 6, 15는 46.3, 8과 9는 46.6(8은 46.4에도), 10, 11, 12는 46.8.
- 답 1: 이미 활성인 탭을 다시 누르면 1단계에서는 포커스가 그 보기로 가지 않는다(46.4, 46.13).
- 답 3: 팔레트 검색 칸의 거절과 그리기 실패를 보일 자리는 2단계의 조립이 둔다(46.8, 46.13).
- "남은 것" 4와 5는 1단계의 한계로 받아들여졌다(46.6, 46.13). 6은 2단계의 소유자 화면 확인표에 간다.

**S1-G2의 구현에서 확인된 것**(꾸러미 S1-C 결정 18절). 주도 세션이 단계 끝 문서 정리에서 구현된
그대로 확인했다: "남은 것" 3(떠 있는 닫기 확인의 글은 뜰 때의 제목이다, 46.7의 8), 설계 결정 1(가운데
띠는 처음부터 `set_items`로 채운다, 46.3 "띠의 항목"), 설계 결정 2(중복 없는 활성 이력, 46.3 "활성
이력").

## 계약 48 추가: 찾기, 창 닫기, 물음, 알림, 두 키, 배치의 글

계약 48은 2단계에 이 접점을 다시 넓힌다(설계 12장 물결 2의 "셸 쪽"). 46.13이 2단계로 넘긴 것
가운데 셸의 몫이다: 등록한 쪽이 준 항목을 셸이 거르고 순위를 매기고 자르는 찾기의 겹침 층(파일
찾기가 그 쓰임이다), 저장 안 된 탭이 있는 창을 닫을 때의 확인, 등록한 쪽의 물음을 같은 층에
띄우기, 검색 칸이 거절하거나 그리지 못한 것의 알림, 이미 활성인 문서 탭을 다시 누를 때의 포커스,
고정 키 둘(`Ctrl+P`, `Ctrl+,`), 판 1 배치 상태의 글.

- **나누어 맡는 것.** 셸은 묻고, 거르고, 고른 것과 답을 사건으로 알린다. 파일 목록, 저장, 창을 실제로
  닫는 것, 설정 창, 열린 탭과 최근 폴더의 저장과 복원은 조립(`hbstudio`, 계약 49)과 작업공간(계약
  27)의 것이다. 셸은 파일도 폴더도 문서도 모른다(`interfaces.md` 4.4).
- **근거.** 꾸러미 S2-CG의 계획(6.1~6.4절, 8.1절, 9절의 확인할 것 8과 9, 10.1~10.2절, 11절의 OD-2,
  OD-18, OD-21, OD-22, OD-27, 7.4절의 등록하는 쪽의 의무)과 결정(2026-11-21: 1절, 2절의 OD-2, 6절),
  `ux.md` 2.1.1("가운데 띠와 배치 상태", "열린 탭의 저장과 복원", "창을 닫을 때"), 2.1.2("파일
  찾기"), 3절, 7.1절, 11절, 참고서 §3.2, §9.4, §9.9, §16, §17,
  [ADR 0028](../adr/0028-stage-2-contract-decisions.md).
- **표기.** 46절과 같다. **[출발점]**은 참고서가 확인하지 못했거나 계획과 `ux.md`가 정하지 않아 이
  계약이 정한 값이고 소유자 화면 확인표 1차에 오른다(`ux.md` 12절).
- **상태.** 꾸러미 S2-CGa 행 2가 표면, 값 타입, 두 키, 팔레트의 알림, 다시 누름, 창 닫기의 글, 배치의
  글, 걸린 닫기 밖의 두 알림, 두 탐침을 썼다. 찾기, 창 닫기, 물음의 본문은 꾸러미 S2-G4가 썼고 단계
  표지(`ShellError::NotInThisStage`)를 지웠다(48.16). 이 절의 표면은 모두 동작한다.
- **앞 절에서 고친 문장.** 머리 문단, 표면 표, 고정 키 표와 그 아래 첫 줄, 4.4 대조표의 키 줄, 그 아래
  "가정하면 안 되는 것", 46.4의 다시 누름, 46.6의 층 목록, 46.8의 검색 칸 알림, 46.11의 가정, 46.12의 표
  세 줄, 46.13의 머리, 46.14의 키 줄. 바뀐 기존 시험은 48.1에 있다.

### 48.1 구현과 시험

| 무엇 | 소스(`crates/hbs_shell/src/`) | 시험(`tests/hbs_shell.rs`의 모듈, 또는 소스 안) |
|---|---|---|
| 찾기의 값 | `finder.rs` | `surface/contract48.rs`, `finder` |
| 창 닫기의 값, 글, 사건 | `window_close.rs` | `surface/contract48.rs`, `fixture/contract48.rs`, `window` |
| 물음과 알림의 사건 | `prompt.rs`, `notice.rs` | `surface/contract48.rs`, `prompt` |
| 배치의 글 | `layout_text.rs` | `surface/contract48.rs`, `fixture/contract48.rs` |
| 두 키, 명령 id, 오류 | `keymap.rs`, `command.rs`, `document_tab.rs`(오류의 글) | `fixture`, `fixture/contract48.rs`, `surface/contract48.rs`, `palette` |
| 찾기, 창 닫기, 물음의 메서드 | `shell_finder.rs`, `shell_window.rs`, `shell_prompt.rs`(`shell`의 자식 모듈) | `finder`, `window`, `prompt`, `surface/contract48.rs`(걸린 닫기 밖의 두 알림), 소스 안 `shell_finder.rs`(찾기의 줄: 차례, 일치 범위, 마지막 줄 둘의 글. 백그라운드: 한 번에 하나, 가장 새 검색어 하나, 지난 목록의 결과를 버림, picker가 바뀐 뒤 끝난 실행이 다음 목록을 막지 않음) |
| 다음·이전 탭의 쓸 수 있음(48.13) | `shell_palette.rs` | 소스 안 `shell_palette.rs`의 두 시험 |
| 두 키를 받는 곳, 겹침 층 | `shell.rs` | `surface/contract48.rs` |
| 키가 등록한 쪽의 명령을 돌리는 곳, 팔레트 검색 칸의 알림 | `shell_palette.rs` | `surface/contract48.rs` |
| 다시 누름 | `shell_tabs.rs`(1단계의 처리 그대로) | 소스 안 `shell_tests.rs`의 두 시험 |

- **바뀐 기존 시험.** 계획 G-13은 "키맵의 열 줄을 단언하는 시험 하나"(열두 줄로)를 적었다. 같은 수를
  단언하거나 모든 동작을 갈래로 보는 시험이 더 있어 행 2가 함께 고쳤다: `fixture`의
  `the_keys_are_distinct_and_none_is_reserved`(10 → 12),
  `every_key_with_zed_evidence_is_that_row_of_reference_9_9_or_10_7`(Zed 근거의 줄 수 7 → 8,
  `Ctrl+P`), `every_key_is_a_row_of_ux_7_1_with_its_source`(근거의 새 갈래 `ZedKeyTable`도
  `참고서 §3.2`를 본다), `palette`의 `every_row_of_the_key_table_does_its_action`(10 → 12, 두 동작의
  갈래), 소스 안 `tests.rs`의 `fixed_keymap_cannot_bind_reserved_keys`(10 → 12). 그 밖의 기존 시험은
  고치지 않았고 모두 통과한다. `surface`의 시험
  `install_keymap_binds_each_of_the_ten_keys_once_in_the_shell_context`는 `KEYMAP.len()`을 보므로 그대로
  통과하고 이름만 1단계의 것이다.

### 48.2 표면

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다.

```rust
// keymap (keymap.rs)
pub enum ShellAction { /* 46.2의 여덟 */ ToggleFileFinder, OpenSettings }        // + Copy
pub const KEYMAP: [(&str, ShellAction); 12];   // 끝에 ("ctrl-p", ToggleFileFinder), ("ctrl-,", OpenSettings)

// 등록한 쪽의 명령 id
pub const FILE_FINDER: &str = "shell.finder.file";      // Ctrl+P가 돌리는 명령이자 파일 찾기의 FinderId (finder.rs)
pub const SETTINGS_OPEN: &str = "shell.settings.open";  // Ctrl+,가 돌리는 명령 (command.rs)

// 찾기 (finder.rs)
pub const FINDER_RESULTS_MAX: usize = 200;          // 검색어 하나에 picker가 받는 맞은 줄. [출발점], ux.md 2.1.2
pub const FINDER_FOREGROUND_MAX: usize = 2_000;     // 이보다 많은 항목은 백그라운드에서 거른다. [출발점], ux.md 2.1.2
pub const FINDER_MORE: UiPhrase;                    // "More" / "더 있음": 고를 수 없는 마지막 줄의 제목
pub fn finder_more_reason(language: UiLanguage, more: usize) -> String; // "{more} more" / "외 {more}개"
pub struct FinderId(/* 비공개: SharedString */);    // + Hash, Display
impl FinderId { pub fn new(text: impl Into<SharedString>) -> Option<FinderId>; pub fn as_str(&self) -> &str; }
pub struct FinderItem { pub id: SharedString, pub label: OneLine, pub detail: Option<OneLine> }
pub struct FinderSpec { pub id: FinderId, pub placeholder: OneLine, pub empty: OneLine,
    pub items: Arc<[FinderItem]>, pub pending: bool, pub incomplete: Option<OneLine> }
pub enum FinderEvent { Confirmed { finder: FinderId, item: SharedString }, Dismissed { finder: FinderId } }

// 창 닫기 (window_close.rs)
pub const CLOSE_WINDOW_TITLE: UiPhrase;             // "Unsaved changes" / "저장 안 된 변경"
pub const CLOSE_WINDOW_CHOICES: [UiPhrase; 3];      // Save all, Discard, Cancel / 모두 저장, 저장 안 함, 취소
pub fn close_window_message_in(titles: &[&str], language: UiLanguage) -> String;
pub const CLOSE_WINDOW_CANCEL: usize = 2;           // 뜰 때의 포커스이자 escape의 답
pub const CLOSE_WINDOW_NAMES_MAX: usize = 8;        // 글이 드는 제목. [출발점], ux.md 2.1.1
pub enum WindowEvent { CloseRequested, CloseConfirmed, CloseCancelled { reason: CloseCancel } }
pub enum CloseCancel { Answered, SaveFailed { tab: TabId }, Edited { tab: TabId } }

// 물음과 알림 (prompt.rs, notice.rs)
pub enum PromptEvent { Answered { id: SharedString, choice: usize } }
pub enum ShellNotice { QueryRejected(hbs_ui::InputError), RenderFailed(SharedString) }  // 거절은 키트의 오류 그대로: 받는 쪽이 창의 언어로 쓴다

// 배치의 글 (layout_text.rs)
pub const LAYOUT_TEXT_EXCERPT_MAX: usize = 32;      // [출발점]
pub enum LayoutTextError { Malformed { excerpt: SharedString }, Version { found: SharedString } }   // 글은 text_in(언어)(S7-LANG4)
pub fn layout_to_text(state: &LayoutState) -> String;
pub fn layout_from_text(text: &str) -> Result<LayoutState, LayoutTextError>;

// shell
pub enum ShellOverlay { Palette, UnsavedConfirm { tab: TabId },
    Finder { id: FinderId }, CloseWindowConfirm, Prompt { id: SharedString } }       // 뒤의 셋이 새 갈래
pub enum ShellError { OverlayOpen, UnknownCommand(SharedString), Unavailable { id: SharedString, reason: OneLine },
    ClosePending, FinderNotShown(FinderId) }                                         // 뒤의 둘이 새 갈래
impl EventEmitter<FinderEvent> for Shell {}  impl EventEmitter<WindowEvent> for Shell {}
impl EventEmitter<PromptEvent> for Shell {}  impl EventEmitter<ShellNotice> for Shell {}
impl Shell {
    pub fn open_finder(&mut self, spec: FinderSpec, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn set_finder_items(&mut self, id: &FinderId, items: Arc<[FinderItem]>, pending: bool,
        incomplete: Option<OneLine>, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn finder(&self) -> Option<Entity<Picker>>;
    pub fn open_prompt(&mut self, id: impl Into<SharedString>, spec: ModalSpec, window: &mut Window,
        cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn request_close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn report_saved(&mut self, id: &TabId, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn report_save_failed(&mut self, id: &TabId, cx: &mut Context<Self>) -> Result<(), TabError>;
}
// Shell::confirmation()은 물음 층 셋의 Modal을 준다(48.3). ShellFrame::overlay는 다섯 층 모두의 경계다.
```

- `TabError::OverlayOpen`과 `ShellError::OverlayOpen`의 글은 어느 층이든 말한다(`겹침 층이 떠
  있음`, `다른 겹침 층이 떠 있음`). 1단계의 글은 팔레트와 닫기 확인만 말했다.

### 48.3 겹침 층 (46.6을 넓힘)

- **한 번에 하나다.** `overlay()`는 다섯 가운데 하나다: `Palette`, `UnsavedConfirm { tab }`,
  `Finder { id }`, `CloseWindowConfirm`, `Prompt { id }`. 계약 55가 여섯째 `Dialog { id }`를 더한다(55.5). 46.6의 규칙은 다섯에 모두 같다: 뿌리 수준의
  키를 막지 않는다(`ux.md` 2.2), 떠 있는 동안 탭 키, 영역 키, 메뉴 키는 아무 일도 하지 않는다, 층이
  닫힐 때의 포커스, 층을 열면 앱 메뉴를 닫는다, `ShellFrame::overlay`는 그린 경계다.
- **두 종류.** 고르기 층(팔레트, 찾기)과 물음 층(저장 안 된 변경 확인, 창 닫기 확인, 등록한 쪽의
  물음)이다. 상자 밖을 누르면 고르기 층은 닫히고(찾기는 `Dismissed`) 물음 층은 아무것도 하지 않는다.
  어느 쪽이든 누르기는 층 아래에 닿지 않는다(46.6, 46.7의 4).
- **여는 키는 자기 층만 다룬다** [출발점]. `Ctrl+Shift+P`와 `F1`은 팔레트가 떠 있으면 닫는다. 다른
  층이 떠 있으면 `toggle_palette`는 `OverlayOpen`이고 키는 아무 일도 하지 않는다(1단계에는 팔레트가
  아닌 층이 닫기 확인뿐이었다). `Ctrl+P`는 48.5, `Ctrl+,`는 48.10이다.
- **여는 메서드.** `open_finder`와 `open_prompt`는 다른 층이 떠 있으면 `OverlayOpen`이고 아무것도
  바꾸지 않는다. `request_close_window`는 48.6의 2다.
- **접근자.** `palette()`는 팔레트의 picker, `finder()`는 찾기의 picker, `confirmation()`은 물음 층
  셋 가운데 떠 있는 것의 키트 `Modal`이다. 어느 물음인지는 `overlay()`가 말한다.
- 저장 안 된 탭의 `request_close_tab`은 어느 층이 떠 있어도 `TabError::OverlayOpen`이다(46.6).
- `open_tab`, `activate_tab`, `discard_tab`, `set_tab_title`, `set_tab_dirty`, `report_saved`,
  `report_save_failed`, `set_finder_items`는 층이 떠 있어도 동작한다. 포커스를 층에서 빼앗지 않는다.

### 48.4 찾기

1. **열기.** `open_finder(spec)`: 겹침 층에 키트 `Picker`를 띄운다(자리 문구 `spec.placeholder`, 맞는
   것이 없을 때의 문구 `spec.empty`). 포커스는 검색 칸에 간다. 셸은 항목의 공유 조각을 쥐고 복사하지
   않는다. 떠 있는 찾기는 `overlay()`가 `Finder { id }`로 말한다.
2. **목록을 모를 때.** `pending`이면 검색어와 상관없이 picker에 아무 줄도 주지 않는다. 목록은
   `찾는 중`(`PICKER_SEARCHING`)이고 맞는 것이 없다는 문구도 마지막 줄도 없다(`ux.md` 2.1.2 "모르는
   것을 없음으로 보이지 않는다"). 지난 목록의 줄을 보이던 찾기가 다시 `pending`이 될 때는 48.19의 S2-G4
   읽기 1과 48.20의 1이다.
3. **맞추기와 순위** [출발점](OD-22, `ux.md` 2.1.2 "순위"). 검색어가 비었으면 등록한 쪽의 차례
   그대로다. 검색어가 있으면 키트 `match_label`의 등급 넷(46.8, `hbs_ui.md` 46.16)을 `label`에 쓴다.
   `label`이 맞지 않는 항목은 `detail`에 맞춰 보고, 그런 항목은 `label`이 맞은 모든 항목의 뒤에 온다.
   두 묶음 안의 차례는 등급, 첫 일치가 시작하는 자리(맞은 글의 Unicode scalar로 센다, 결정 B3),
   `label`의 길이(scalar 수), 등록한 쪽의 차례다. 어디에도 맞지 않는 항목은 목록에 없다. 일치 범위는
   `label`이 맞은 줄에만 표시한다(키트의 줄은 제목의 범위만 그린다).
4. **줄.** 항목 하나가 줄 하나다: picker 항목의 id는 `FinderItem::id`, 제목은 `label`, 설명은
   `detail`이다. 키 힌트와 꺼 둔 이유는 없다. 활성 항목은 받은 목록마다 쓸 수 있는 첫 항목이다.
5. **상한.** picker는 검색어 하나에 맞은 줄을 `FINDER_RESULTS_MAX`개까지 받는다. 빈 검색어도 같다.
   더 맞으면 그 뒤에 고를 수 없는 줄 하나가 있다: 제목 `더 있음`(`FINDER_MORE`), 이유 `외 {n}개`(n은
   줄이 되지 못한 맞은 항목의 수) [출발점]. 키트의 꺼 둔 줄은 비지 않은 이유가 있어야 하므로(46.16의
   `MissingDisabledReason`) 그 이유가 수다.
6. **잘린 목록.** `incomplete`가 있으면 마지막에 고를 수 없는 줄 하나가 있다: 제목 `더 있음`, 이유는
   `incomplete`의 글 [출발점]. 검색어와 상관없이 있고 맞은 항목이 없어도 있다. 그래서 잘린 목록에서
   "맞는 것 없음"이라고 말하지 않는다. 두 줄이 다 있으면 상한의 줄이 먼저다.
7. **비용**(`quality-rules.md` PF-1, PF-3). 항목이 `FINDER_FOREGROUND_MAX`개 이하이면 검색어 처리기에서
   거르고, 순위를 매기고, 자르고, 줄을 만든다. 넘으면 그 일을 백그라운드 executor에서 한다. 한 번에
   하나만 돌고, 도는 동안 온 검색어는 가장 새 것 하나만 기다리다가 그다음에 돈다. 결과는 그 검색어와
   함께 picker의 `set_items`에 간다. 지금 검색어의 결과가 오기 전까지 목록은 `찾는 중`이고, 지난
   검색어의 결과는 picker가 늦은 답으로 버린다(46.16). render에서 거르거나 정렬하지 않는다. 목록은
   가상 목록이다.
8. **목록 바꾸기.** `set_finder_items(id, items, pending, incomplete)`: 떠 있는 찾기가 `id`이면 그
   목록, `pending`, `incomplete`를 바꾸고 지금 검색어를 새 목록으로 다시 답한다(2~7). `id`인 찾기가
   떠 있지 않으면 `FinderNotShown(id)`이고 아무것도 바꾸지 않는다. 등록한 쪽은 그것을 "사용자가 이미
   닫았다"로 읽고 목록을 버린다.
9. **고르기.** `enter`나 쓸 수 있는 줄의 누르기: 찾기가 닫히고, 포커스가 46.6의 규칙대로 돌아가고,
   그 뒤에 `Confirmed { finder, item }`이 온다(셸의 갱신이 끝난 뒤라 등록한 쪽이 셸을 불러도 된다,
   계획 G-6). 글자를 치는 것만으로는 아무것도 고르지 않는다.
10. **닫기.** `escape`, 바깥 누르기, 그 찾기를 닫는 키(48.5): 찾기가 닫히고, 포커스가 돌아가고,
    `Dismissed { finder }`가 온다.
11. **키.** 목록의 키, 조합 중의 키, `Tab`은 키트 고르기 목록의 것이다(46.16, `ux.md` 2.1.2).
12. **알림.** 검색 칸의 `Rejected`와 `RenderFailed`는 `ShellNotice`다(48.8).

### 48.5 파일 찾기의 키 `Ctrl+P`

- 층이 없으면 `Ctrl+P`는 등록한 쪽의 명령 `FILE_FINDER`를 `run_command`처럼 돌린다(미뤄서, 46.8).
  조립이 이 id로 명령 `파일: 파일 찾기`를 등록하고, 그 실행이 폴더의 파일 목록과 id `FILE_FINDER`로
  `open_finder`를 부른다(계획 7.4의 14). 열린 폴더가 없으면 그 명령은 `쓸 수 없음(열린 폴더 없음)`이다
  (조립의 검사, `ux.md` 2.1.2).
- 그 명령이 등록되지 않았거나 지금 쓸 수 없으면 아무것도 돌지 않고 키는 아무 일도 하지 않는다
  [출발점]. 문서 탭이 없을 때의 탭 키(46.5)와 같다. 이유는 팔레트의 그 줄이 보인다.
- 찾기 `FILE_FINDER`가 떠 있으면 `Ctrl+P`가 그것을 닫는다(`Dismissed`). 다른 층이 떠 있으면 아무 일도
  하지 않는다(48.3).
- 둘째 키 `ctrl-e`는 없다(48.12). 참고서 §16.5는 찾기가 떠 있을 때의 `ctrl-p`를 확인하지 못했다.

### 48.6 창 닫기

1. **요청의 길.** 창의 닫기 단추와 시스템의 닫기는 gpui의 should-close 콜백으로 셸에 온다. 셸은
   `Shell::new`에서 그 콜백을 등록하고, 콜백은 언제나 "지금은 닫지 않음"으로 답하고 아래의 흐름을
   돈다(48.17의 확인할 것 8). 창을 닫는 것은 등록한 쪽이다(`CloseConfirmed` 뒤, 계약 49).
   `request_close_window`(팔레트의 `창: 닫기`, 앱 메뉴의 `종료`)도 같은 흐름이다.
2. **요청을 받을 때.**
   - 걸린 닫기(아래 5)가 있으면 `ClosePending`이다. 콜백의 길에서는 아무 일도 없다.
   - 저장 안 된 탭이 없으면 `CloseRequested`, 이어서 `CloseConfirmed`다. 층이 떠 있어도 그렇다
     [출발점]: 46.6에서 깨끗한 탭이 층이 떠 있어도 닫히는 것과 같다.
   - 저장 안 된 탭이 있고 층이 떠 있으면 `OverlayOpen`이다. 콜백의 길에서는 아무 일도 없다
     [출발점]: 46.6에서 저장 안 된 탭의 `request_close_tab`이 그런 것과 같다.
   - 저장 안 된 탭이 있고 층이 없으면 `CloseRequested`를 보내고 창 닫기 확인을 띄운다. 탭마다 묻지
     않는다(OD-21).
3. **확인.** 키트 `Modal`이다(`ux.md` 2.1.1 "창을 닫을 때").

   | 자리 | 문구 | 상수 |
   |---|---|---|
   | 제목 | `저장 안 된 변경` | `CLOSE_WINDOW_TITLE` |
   | 글 | 저장 안 된 탭의 제목을 띠의 차례로 따옴표에 넣어 `, `로 잇는다. 여덟 개까지 들고 나머지는 ` 외 {n}개`다. 끝은 `의 변경 내용을 저장할까요?`다. 예: `'가.hbt', '나.hbt'의 변경 내용을 저장할까요?`. 열한 개면 여덟 제목 뒤에 ` 외 3개의 변경 내용을 저장할까요?` | `close_window_message`, `CLOSE_WINDOW_NAMES_MAX` |
   | 덧붙임 | 없다 | |
   | 답(이 차례) | `모두 저장` / `저장 안 함` / `취소` | `CLOSE_WINDOW_CHOICES` |

   뜰 때의 포커스와 `escape`는 `취소`다(`CLOSE_WINDOW_CANCEL`). 답 사이의 키와 바깥 누르기는 46.7의
   4와 같다. 글이 드는 제목은 확인이 뜰 때의 것이다(46.7의 8과 같다). 제목은 받은 그대로 든다.
   `close_window_message`에 제목이 없으면 목록 자리가 빈 글이다. 셸은 저장 안 된 탭이 있을 때만 묻는다.
4. **답.**
   - `취소`(`escape`): 확인이 닫히고, 포커스가 돌아가고, `CloseCancelled { reason: Answered }`.
   - `저장 안 함`: 확인이 닫히고 `CloseConfirmed`. 셸은 탭을 닫지 않는다(창과 함께 사라진다). 문서를
     닫는 것은 등록한 쪽이다.
   - `모두 저장`: 확인이 닫히고, 셸은 답한 때 저장 안 된 탭의 묶음을 기억하고, 띠의 차례로 탭마다
     `SaveRequested { id, then_close: false }`를 보내고, 닫기를 건다. 답한 때 저장 안 된 탭이 없으면
     (확인이 떠 있는 동안 저장되었다) 곧바로 `CloseConfirmed`다.
5. **걸린 닫기.** 확정은 묶음의 모든 탭에 `report_saved`가 왔고 묶음의 어느 탭도 저장 안 됨이 아닐
   때뿐이다. 그 밖에는 다음 가운데 먼저 온 것으로 끝난다.
   - 묶음의 탭에 `report_save_failed`: `CloseCancelled { reason: SaveFailed { tab } }`.
   - 묶음의 탭에 `report_saved`가 왔는데 그 탭이 그때 저장 안 됨이다(쓰는 사이에 고쳤다):
     `CloseCancelled { reason: Edited { tab } }`.
   - 어느 탭이든 저장 안 됨이 된다(`set_tab_dirty`로 바뀌거나 저장 안 됨으로 열린 탭):
     `CloseCancelled { reason: Edited { tab } }`.
   - 묶음의 탭이 알림 없이 저장 안 됨이 아니게 되면(다시 읽기, 저장한 글로 되돌리기) 아무것도
     확정하지 않는다. **쓰이지 않은 저장 뒤에 `CloseConfirmed`가 오는 일은 없다.**
   - 묶음의 탭이 닫히면(`discard_tab`, 저장 안 된 변경 확인의 `저장 안 함`, 깨끗해진 탭의 닫기)
     묶음에서 빠지고, 남은 탭으로 위 규칙을 본다 [출발점]. 닫힌 탭에 대한 나중 알림은 `UnknownTab`이다.
   - 걸린 닫기 동안의 둘째 요청은 `ClosePending`이고 둘째 확인은 뜨지 않는다. 걸린 닫기는 층이
     아니다: 탭 키와 팔레트가 동작한다.
   - 걸린 닫기 밖의 알림, 묶음 밖의 탭에 대한 알림은 아무것도 바꾸지 않는다(`Ok`). 열려 있지 않은
     탭은 `UnknownTab`이다.
   - 걸린 닫기는 언제나 끝난다: 등록한 쪽은 받은 `SaveRequested`마다 두 알림 가운데 하나를 한다(6).
     끝나면 창을 다시 닫을 수 있고, 그 요청은 다시 묻는다.
6. **등록한 쪽의 의무**(계획 7.4의 4와 6, `ux.md` 2.1.1).
   - `Saved`이면 `report_saved`. `Saved`가 아닌 모든 결과(어떤 `SaveFailed`든, `ChangedOnDisk`도,
     `save`가 돌려준 `Err`인 `InProgress`도)는 **묻기 전에** `report_save_failed`다. 그래서 디스크에서
     바뀐 파일의 물음은 걸린 닫기가 끝난 뒤에 뜨고, 그 물음의 어느 답도 창을 닫지 않는다. 두 알림은
     걸린 닫기가 없을 때 불러도 된다.
   - `CloseConfirmed` 뒤에 창을 닫는다. 그 전의 차례(쓰는 중인 저장과 설정 쓰기를 기다림, 그 사이에
     저장 안 된 편집이 생겼으면 닫지 않음, UI 상태를 쓰고 답을 기다림)는 조립의 일이다.
7. 4단계는 실장비가 연결된 창의 물음(`ux.md` 1절의 "안전 상태로 만들고 닫기 / 취소")을 이 흐름에
   더한다. 그 자리는 2의 "요청을 받을 때"다. 2단계는 그것을 정하지 않는다.

### 48.7 등록한 쪽의 물음

- `open_prompt(id, spec)`: 등록한 쪽이 검사한 `ModalSpec`(`hbs_ui.md` 46.19)으로 키트 `Modal`을 겹침
  층에 띄우고 포커스를 그 처음 답에 둔다. 다른 층이 떠 있으면 `OverlayOpen`이다. 떠 있는 물음은
  `overlay()`가 `Prompt { id }`로 말한다.
- 답을 고르면(`enter`, `space`, 누르기, 그리고 `escape`는 그 spec의 취소 답) 물음이 닫히고, 포커스가
  46.6의 규칙대로 돌아가고, 그 뒤에 `PromptEvent::Answered { id, choice }`가 온다. `choice`는 답의
  번호다. 바깥 누르기는 아무것도 하지 않는다.
- 있는 이유: 등록한 쪽의 물음도 한 번에 하나의 층 규칙을 지키고 뿌리 수준의 키를 막지 않는다(46.6).
  2단계의 쓰임은 디스크에서 바뀐 파일의 물음이다(조립, 계약 49). 셸은 물음의 뜻을 모른다.
- 물음이 떠 있는 동안 창이 닫히면(48.6의 2: 저장 안 된 탭이 없을 때) 답은 오지 않는다.

### 48.8 알림

- `ShellNotice::QueryRejected(글)`: 팔레트나 찾기의 검색 칸이 입력을 거절했다(줄바꿈이 든 붙여넣기
  같은 것). 글은 키트 `InputError`의 글이다. 검색 칸의 값은 그대로다.
- `ShellNotice::RenderFailed(글)`: 팔레트나 찾기의 검색 칸이 글을 그리지 못했다. 글은 키트가 준
  그대로다.
- 셸은 알림을 그리지 않는다. 보이는 것은 등록한 쪽이다(조립의 메시지 항목, 계약 49). 행 2가 팔레트의
  둘을, S2-G4가 찾기의 둘을 이었다.

### 48.9 이미 활성인 탭을 다시 누름

- 키트는 고른 탭을 포인터로 다시 누르면 `TabSelected { cause: Pointer, changed: false }`를 보낸다
  (`hbs_ui.md` 28.11, 본문은 S2-G1). 셸은 그것을 누름으로 읽는다(46.4 표의 첫 줄): 문서 탭이면 그 탭을
  다시 활성으로 하고(`Activated`를 다시 보낸다. `activate_tab`이 활성인 탭에도 보내는 것과 같다,
  46.3) 포커스를 그 보기로 옮긴다. 등록 패널이면 포커스가 띠가 둔 곳에 남는다. 층이 떠 있으면
  포커스를 옮기지 않는다.
- 셸의 처리는 1단계의 `center_selected` 그대로이고 `changed`를 보지 않는다. 소스 안의 시험 둘이 띠의
  사건을 직접 보내 확인한다(`shell_tests.rs`). 그래서 이 절은 키트가 그 사건을 보내기 시작하는
  때(S2-G1)와 상관없이 선다.

### 48.10 설정의 키 `Ctrl+,`

- 층이 없으면 등록한 쪽의 명령 `SETTINGS_OPEN`(`설정: 설정 열기`, 조립이 등록하고 설정 창을 연다)을
  `run_command`처럼 돌린다. 등록되지 않았거나 쓸 수 없으면 아무 일도 없다(48.5와 같다). 층이 떠 있으면
  아무 일도 없다.
- 근거는 참고서 §3.2의 키 표(`ctrl-,`, 설정 창)와 `ux.md` 7.1, 11절이다. 셸은 키를 갖고 화면은
  갖지 않는다. 설정 창 안의 키(§3.2의 "창 안" 줄)는 셸의 것이 아니다.

### 48.11 배치의 글

판 1의 `LayoutState`(이 문서의 "창 배치 상태 값" 절)에 글의 꼴을 준다. 등록한 쪽은 필드를 모른 채 그
글을 저장한다(UI 상태 파일, 계약 27). `LayoutState`는 판 1이고 문서 탭을 담지 않는다(OD-18).

1. **쓰기.** `layout_to_text(state)`는 JSON 한 줄이다. 멤버는 이 차례다: `version`, `normal_bounds`
   (`x`, `y`, `width`, `height`), `maximized`, `regions`(`left`, `center`, `right`, `bottom`,
   `auxiliary`. 각각 `open`, `preferred`, `active_panel`). `preferred`는 `"flexible"`,
   `{"width_rem":n}`, `{"height_rem":n}`이다. 수는 다시 읽으면 같은 `f32`가 되는 가장 짧은 글이고
   정수에도 소수점이 붙는다(`1440.0`). `active_panel`은 글이나 `null`이다. ASCII가 아닌 글은 그대로
   쓴다. 유한하지 않은 수는 `null`로 쓰이고 그 글은 읽히지 않는다(`Malformed`). 셸의 상태는 언제나
   유한하다. 손으로 쓴 예가 fixture `layout_text_v2()`이다(판 2, 꾸러미 UXR-WORK).
2. **읽기.** `layout_from_text(text)`는 먼저 `version`만 읽는다. 글은 JSON 객체 하나여야 하고
   `version`이 꼭 한 번 있어야 한다. 그 값이 수 `1`이 아니면 `Version { found }`이다(`found`는 그 값의
   JSON 글: `2`, `"1"`, `1.0`, `null`). 그다음 글 전체를 판 1의 구조로 읽는다. 모든 멤버가 있어야
   하고(`active_panel`도. 없으면 `null`로 쓴다), 모르는 멤버와 두 번 쓴 멤버는 어느 깊이에서든
   거절하고, 멤버의 차례와 공백(CR, LF 포함)은 상관없고, 수는 정수로 써도 된다. 그 밖은 모두
   `Malformed { excerpt }`다.
3. **발췌.** `excerpt`는 읽기가 멈춘 자리가 있는 줄의 글 가운데 그 자리에서 끝나는 것이다.
   `LAYOUT_TEXT_EXCERPT_MAX`개 scalar까지이고 CR이 없다. 자리는 JSON 읽기가 알린 줄과 열(바이트)이고,
   문자의 가운데이면 그 문자의 끝으로 간다. 모르는 멤버와 두 번 쓴 멤버에서는 발췌가 그 멤버의 이름을
   담는다.
4. **두 실패, 두 타입.** 읽히지 않은 글은 `LayoutTextError`이고 `LayoutState`가 없다. 읽힌 값은 여기서
   검사하지 않고 여전히 `PreparedLayout::prepare`를 지난다. 맞지 않는 값은 지금처럼
   `RejectedState { original, reason }`이다.
5. **실패한 입력을 버린 것으로 다루지 않는다.** 두 경우 모두 등록한 쪽은 넘긴 글을 그대로 갖고, 다음
   저장에서도 그 글을 쓴다(`ux.md` 2.1.1 "열린 탭의 저장과 복원", 계획 4.3의 36 `layout_rejected`).
6. 판을 올리는 것은 계약 변경이다. 글의 `version`은 `STATE_VERSION`이다.

### 48.12 가져오지 않는 Zed의 키

계약 48이 셸의 고정 키에 더하는 것은 `Ctrl+P`와 `Ctrl+,` 둘이다(OD-27). 아래 Zed의 키는 2단계에도
가져오지 않는다. 차이는 `ux.md` 2.1.1에 있다. 그 가운데 2단계에 있는 기능은 키 없이 팔레트의 명령이나
앱 메뉴의 항목이다(조립, 계약 49).

| 동작(참고서 §9.9) | 키 | hbstudio |
|---|---|---|
| `workspace::SaveAs` | `ctrl-shift-s` | 동작이 없다. 새 문서는 경로를 먼저 고른다 |
| `workspace::SaveAll` | `ctrl-k s` | 동작이 없다. `모두 저장`은 창 닫기 확인의 답이다 |
| `workspace::SaveWithoutFormat` | `ctrl-k ctrl-shift-s` | 동작이 없다. 저장은 글을 고치지 않는다 |
| `workspace::CloseWindow` | `ctrl-shift-w` | 팔레트의 `창: 닫기` |
| `zed::Quit` | `ctrl-q` | 앱 메뉴의 `종료` |
| `file_finder::Toggle`의 둘째 키 | `ctrl-e` | `Ctrl+P` 하나 |
| `workspace::OpenFiles`, `workspace::Open` | `ctrl-o`, `ctrl-k ctrl-o` | 팔레트의 `프로젝트: 폴더 열기`, 앱 메뉴의 `폴더 열기` |
| `workspace::NewFile` | `ctrl-n` | 팔레트의 `파일: 새 문서`, 앱 메뉴의 `새 문서` |

근거의 시험(`fixture/contract48.rs`)이 표의 키마다 참고서 §9.9에 그 동작의 줄이 있고 셸의 키 사본에
없음을 본다.

### 48.13 1단계의 한계

- 46.13의 첫째 한계(복원된 상태가 없는 패널 ID를 가리켜 가운데에 활성 항목이 없을 때 `탭: 다음 탭`과
  `탭: 이전 탭`이 쓸 수 있음으로 보이지만 아무 일도 하지 않음)는 S2-G4가 지금의 표면 안에서 고쳤다:
  두 명령은 띠의 항목이 둘 이상이고 가운데에 활성 항목이 있을 때만 쓸 수 있고, 아니면
  `쓸 수 없음(옮겨 갈 탭 없음)`이다(계획 6.3의 13). 시험은 `shell_palette.rs`의 소스 안 시험이다.
  `palette_cases()`의 사례는 복원 상태를 쓰지 않으므로 바뀌지 않는다.
- 둘째 한계(층이 떠 있는 동안 포커스가 있던 영역이 숨는 경우, 46.6)는 그대로다.

### 48.14 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 셸은 파일, 폴더, 문서를 모른다. 찾기의 항목은 등록한 쪽이 준 id와 한 줄 글 둘이다.
- 겹침 층은 한 번에 하나이고 뿌리 수준의 키를 막지 않는다.
- 찾기는 모르는 것을 없음으로 보이지 않는다: `pending` 동안 `찾는 중`, 잘린 목록에는 `더 있음`의 줄,
  상한을 넘은 결과에는 `더 있음`과 그 수.
- 찾기의 picker가 검색어 하나에 받는 줄은 맞은 줄 `FINDER_RESULTS_MAX`개와 마지막 줄 둘까지다. 한
  프레임에 만드는 줄은 보이는 영역에 비례한다. 많은 목록은 백그라운드에서 거르고, 늦은 결과는 지금
  것으로 보이지 않는다.
- 저장 안 된 탭은 창 닫기에서 `저장 안 함`이라는 답 없이는 사라지지 않는다. 쓰이지 않은 저장 뒤에
  `CloseConfirmed`가 오지 않는다. 걸린 닫기는 등록한 쪽이 알림의 의무를 지키는 한 언제나 끝난다.
- `Confirmed`, `Dismissed`, `Answered`는 층이 닫히고 포커스가 돌아간 뒤에 온다.
- 배치의 글은 유한한 판 1의 값을 잃지 않는다: `layout_from_text(&layout_to_text(&s)) == Ok(s)`.
- 키맵은 상수 표 하나다(열두 줄. 계약 55 뒤 열여섯 줄, 55.3). 뒤에 바뀜: 열여덟 줄이다. `ctrl-shift-f12`(`MakeSafe`, main `a216431`)와 `ctrl-shift-r`(`OpenReview`, main `4863b65`)이 더해졌다.

**호출자(조립)의 의무.**

- `FILE_FINDER`와 `SETTINGS_OPEN`의 id로 명령을 등록한다. 파일 찾기의 명령은 `open_finder`로 답하고,
  폴더를 훑는 동안은 `pending`, 훑기가 잘렸으면 `incomplete`를 주고, 목록이 오거나 바뀌면
  `set_finder_items`를 부른다. 항목의 id는 고른 뒤 무엇을 열지 알 수 있게 겹치지 않게 준다. 셸은 id를
  견주지 않는다.
- 48.6의 6: 받은 `SaveRequested`마다 `report_saved`나 `report_save_failed` 하나, 그리고 묻기 전에.
  `CloseConfirmed` 뒤에 창을 닫는다.
- `ShellNotice`를 보일 자리를 둔다.
- 배치의 글이 읽히지 않거나 그 값이 거절되면 그 글을 버리지 않는다(48.11의 5).
- 46.10과 앞 절의 키 의무는 그대로다.

**호출자가 가정하면 안 되는 것:** 셸이 파일을 열거나 어느 항목이 파일인지 안다. 셸이 저장한다. 셸이
창을 닫는다. `CloseRequested` 뒤에 언제나 `CloseConfirmed`가 온다. 저장 안 됨이 아니게 된 탭은
저장되었다. 찾기의 목록이 항목 전부를 보인다(상한과 잘림). `Ctrl+P`가 등록한 쪽의 명령 없이 무엇을
연다. `layout_from_text`가 준 값을 그대로 쓸 수 있다(`prepare`가 본다). 물음은 언제나 답을 보낸다(창이
먼저 닫힐 수 있다). `set_finder_items`가 닫힌 찾기를 다시 연다.

### 48.15 fixture, 시험 대상, 사례 목록

**fixture**(`src/fixtures/`, 46.14의 규칙 그대로. 행 2가 썼고 물결 꾸러미는 고치지 않는다).

| 값 | 담은 것 | 읽는 쪽 |
|---|---|---|
| `expected_keymap()`(`keys.rs`) | `KEYMAP`의 열두 줄(계약 55 뒤에는 처음 열두 줄, 2단계의 키)과 근거. 새 줄: `Ctrl+P`는 `Evidence::Zed`(§9.9, `file_finder::Toggle`, `Workspace`), `Ctrl+,`는 `Evidence::ZedKeyTable { section: "3.2", heading, does: "설정 창", source }`(키, 동작, 출처 칸의 표. 동작 이름과 문맥이 없다) | `hbs_shell` |
| `expected_close_window()`(`close_window.rs`) | 창 닫기 확인의 제목, 답 셋, 처음 답과 취소 답의 번호, 글이 드는 제목 수, 제목 하나, 여덟, 열하나의 글(`CloseWindow`) | `hbs_shell`, 조립 |
| `layout_text_v2()`(`layout_text.rs`) | 손으로 쓴 판 2의 글(꾸러미 UXR-WORK가 판 1에서 고쳐 `places` 둘을 더함)과 그 `LayoutState`(`LayoutText`). 모든 영역이 기본값과 다르고 음수 좌표, 소수, 닫힌 영역, 없는 활성 패널, 한글 id를 담는다. 글은 옆의 자료 파일 `layout_text_v2.json`이다(한 줄, 끝에 줄바꿈 없음): `version`이 `tools/policy/wire-keys.txt`의 이름이라 `hbs_wire` 밖의 Rust 글자 리터럴은 그것을 JSON 키로 담을 수 없고, 자료 파일은 그 검사 밖이다 | `hbs_shell`, 조립의 재시작 시험 |
| `expected_contract48_strings()`(`contract48.rs`) | 두 명령 id, `더 있음`, 찾기의 두 상한, 발췌의 상한(`Contract48Strings`) | `hbs_shell` |

**시험 대상.**

| 모듈 | 내용 | 쓰는 쪽 |
|---|---|---|
| `fixture/contract48.rs` | fixture의 성질(새 키 줄, 창 닫기의 글, 배치의 글이 그 상태를 말함, 상태가 맞고 기본값과 다름), 사본 시험(창 닫기의 상수, 명령 id, 상한), 근거 시험(참고서 §3.2의 키 표, 가져오지 않는 키와 §9.9, `ux.md` 2.1.1 "창을 닫을 때", 2.1.2 "파일 찾기", 7.1의 "열두 줄". 7.1의 줄 수는 계약 55부터 `fixture/contract55.rs`가 본다, 55.10) | 행 2 |
| `surface/contract48.rs` | 동작하는 것: `close_window_message`, 배치의 글(fixture와의 왕복, 다른 차례와 공백과 정수, 모르는 멤버와 두 번 쓴 멤버, 빠진 멤버와 모양, 판, 발췌, 읽힌 값의 거절, 유한하지 않은 수), 값 타입, 새 오류의 글, 두 키, 팔레트의 알림, 걸린 닫기 밖의 두 알림, 확인할 것 8과 9의 탐침. `version` 멤버를 담은 시험 글은 같은 이유로 자료 파일이다(`surface/layout_text/`의 `reordered.json`, `other_versions.jsonl`) | 행 2 |
| 소스 안 `shell_tests.rs` | 다시 누름 둘(48.9) | 행 2 |
| `finder`, `window`, `prompt` | 아래 사례 목록(S2-G4가 행 2의 단계 표지 시험을 이것으로 다시 썼다) | S2-G4 |

**사례 목록.** S2-G4가 시험으로 썼다(계획 G-15: 바이트는 S2-G4가 쓴다). 모듈 `finder`, `window`,
`prompt`, 그리고 `src/*.rs`의 소스 안 시험(`shell_finder.rs`, `shell_palette.rs`).

- 찾기: 항목, 검색어, 기대하는 차례와 활성 항목(48.4의 3: 등급, `detail`에만 맞은 항목은 뒤, 첫
  일치의 자리를 scalar로 세면 바이트와 차례가 바뀌는 때, 길이, 등록한 쪽의 차례), 빈 검색어(등록한
  쪽의 차례), 대소문자, 맞는 것 없음(`spec.empty`), `FINDER_RESULTS_MAX`보다 많이 맞음(맞은 줄 200개와
  `더 있음`, 이유 `외 {n}개`. 빈 검색어도), `incomplete`(맞은 것이 없어도 마지막 줄), 두 마지막 줄이
  함께, `FINDER_FOREGROUND_MAX`보다 많은 항목에서 백그라운드가 끝나기 전에 친 두 검색어(지금 검색어의
  결과만 보이고 그 전에는 `찾는 중`), `pending`이면 검색어를 쳐도 `찾는 중`이고 맞는 것 없음의 문구가
  없음, 그 뒤 `set_finder_items`로 목록, 떠 있지 않은 찾기의 `set_finder_items`(`FinderNotShown`), 다른
  층이 떠 있을 때의 `open_finder`(`OverlayOpen`), `enter`와 누르기의 고르기(닫힘, 포커스가 돌아감, 그
  뒤 `Confirmed`와 항목 id), `escape`, 바깥 누르기, `Ctrl+P`의 닫기(`Dismissed`), 찾기가 떠 있을 때의
  `Ctrl+Shift+P`(`OverlayOpen`, 아무 일 없음), 팔레트가 떠 있을 때의 `Ctrl+P`(아무 일 없음), 떠 있는
  동안의 탭·영역·메뉴 키, 검색 칸의 거절(`ShellNotice::QueryRejected`), 50 000개 항목에서 한 프레임에
  만드는 줄이 보이는 영역에 비례함.
- 창 닫기: 저장 안 된 탭 없음(콜백의 길: `simulate_close()`가 거짓이고 `CloseRequested`,
  `CloseConfirmed`. `request_close_window`도 같음), 저장 안 된 탭이 있으면 확인(제목, fixture의 글 셋,
  포커스는 `취소`), `취소`와 `escape`(`Answered`), `저장 안 함`(`CloseConfirmed`, 탭은 열린 채),
  `모두 저장`(띠의 차례로 `SaveRequested { then_close: false }`), 묶음의 모든 탭에 `report_saved`가 온
  뒤에만 확정, `report_save_failed`(`SaveFailed`), 아직 저장 안 됨인 탭의 `report_saved`(`Edited`),
  깨끗한 탭이 저장 안 됨이 됨(`Edited`), 알림 없이 깨끗해진 탭은 아무것도 확정하지 않음, 묶음의 탭이
  닫힘, 답한 때 저장 안 된 탭이 없음(곧바로 확정), 걸린 닫기 동안의 둘째 요청(`ClosePending`, 확인
  없음), 확인이 떠 있을 때의 둘째 요청(`OverlayOpen`), 끝난 닫기 뒤의 요청은 다시 물음, 저장 안 된
  탭과 다른 층(`OverlayOpen`, 사건 없음), 저장 안 된 탭 없이 다른 층(확정), 걸린 닫기 밖과 묶음 밖의
  알림(아무 일 없음).
- 물음: 답마다 `Answered { id, choice }`(닫힘과 포커스 뒤), `escape`는 취소 답, 바깥 누르기는 아무 일
  없음, 다른 층이 떠 있을 때(`OverlayOpen`), 물음이 떠 있을 때의 팔레트 키와 `Ctrl+P`(아무 일 없음).
- 다음 탭과 이전 탭의 쓸 수 있음(48.13, 소스 안).
- 배치의 글: 행 2의 `surface/contract48.rs`가 이미 쓴다(읽히지 않는 글, 두 번 쓴 멤버, 모르는 판,
  읽혔지만 맞지 않는 값). S2-G4가 더 쓸 것은 없다.

### 48.16 이 단계의 자리와 S2-G4의 몫

행 2의 자리는 계획 G-1의 단계 표지(`ShellError::NotInThisStage`, 글 `이 단계에 없음`)였다. S2-G4가 본문을
쓰고 그 갈래를 지웠다. 그 갈래를 보던 시험은 `finder`, `window`, `prompt`에만 있었고 S2-G4가 새 동작의
시험으로 다시 썼다. 아래 표는 두 몫의 기록이다.

| 표면 | 행 2의 본문 | S2-G4 |
|---|---|---|
| 값 타입, 상수, `close_window_message`, `FinderId::new` | 동작한다 | - |
| `layout_to_text`, `layout_from_text` | 동작한다(48.11) | - |
| 두 키(`Ctrl+P`, `Ctrl+,`) | 층이 없을 때 명령을 돌리고, 층이 있으면 아무 일도 하지 않는다 | `Ctrl+P`가 찾기 `FILE_FINDER`를 닫음(48.5) |
| 팔레트의 `ShellNotice` | 동작한다 | 찾기의 `ShellNotice` |
| 다시 누름 | 동작한다(1단계의 처리) | - |
| `report_saved`, `report_save_failed` | id를 본다(`UnknownTab`). 걸린 닫기가 없으므로 아무것도 바꾸지 않는다 | 걸린 닫기(48.6의 5) |
| `open_finder`, `set_finder_items`, `open_prompt`, `request_close_window` | `Err(NotInThisStage)`. 아무것도 바꾸지 않는다 | 48.4, 48.6, 48.7 |
| `finder()` | 언제나 `None` | 떠 있는 찾기의 picker |
| `confirmation()` | 저장 안 된 변경 확인만(1단계 그대로) | 물음 층 셋(48.3) |
| should-close 콜백 | 등록하지 않는다 | `Shell::new`에서 등록(48.6의 1) |
| `toggle_palette`, 바깥 누르기, `overlay()` | 1단계 그대로(새 층이 아직 없다) | 새 층마다 48.3 |
| 다음·이전 탭의 쓸 수 있음 | 1단계 그대로 | 48.13 |

### 48.17 확인할 것 8과 9 (꾸러미 S2-CGa 행 2의 탐침)

**확인할 것 8: gpui의 should-close 콜백이 "아니오"로 답하고 창은 뒤에 앱이 닫을 수 있는가. 답:
그렇다.** 시험은 `surface/contract48.rs`의
`probe_check_8_the_should_close_callback_answers_no_and_the_app_closes_the_window_later`다.

- `Window::on_window_should_close`로 등록한 콜백이 거짓을 돌려주면 시험 플랫폼의 닫기
  (`VisualTestContext::simulate_close`)가 거짓이고 창은 남는다. 콜백 안에서 entity를 고치고 사건을
  보낼 수 있고, 구독자는 그 사건을 받는다. 둘째 닫기도 같은 콜백에 다시 묻는다. 뒤에 앱이
  `Window::remove_window`를 부르면 창이 닫히고 콜백에는 묻지 않는다.
- Windows 쪽은 소스로 읽었다(고정 커밋의 `crates/gpui_windows/src/events.rs`, Apache-2.0):
  `WM_CLOSE`가 그 콜백에 묻고, 거짓이면 메시지를 처리한 것으로 답해 창이 남는다. 셸의 닫기 단추
  자리(`WindowControlArea::Close`)도 `WM_CLOSE`를 보낸다. gpui는 콜백을 앱의 갱신 밖에서 부르고, 앱에
  닿지 못하면 "닫음"으로 답한다(`crates/gpui/src/window.rs`의 `on_window_should_close`). 실제 창의
  동작은 소유자 화면 확인표에 오른다.

**확인할 것 9: serde_json으로 `deny_unknown_fields`를 단 파생 구조에 읽으면 두 번 쓴 멤버와 모르는
멤버를 거절하는가. 답: 그렇다.** 시험 `probe_check_9_a_repeated_member_is_refused_at_every_level`과
`probe_check_9_an_unknown_member_is_refused_at_every_level`이 손으로 쓴 글(fixture의 글에 멤버 하나를
더함)로 맨 위, 영역 안, `preferred` 안, `version`의 두 번 씀과 맨 위, `regions` 안, 영역 안,
`normal_bounds` 안의 모르는 멤버를 모두 `Malformed`로 보고, 발췌가 그 멤버의 이름을 담는 것을 본다.

- 파생 구조는 같은 멤버를 두 번 만나면 거절한다. 판을 먼저 읽는 구조(모르는 멤버를 건너뜀)도
  `version`을 두 번 쓰면 거절한다. `preferred`의 갈래는 멤버 하나인 객체만 받는다.
- 하나 더: 파생은 빠진 `Option` 멤버를 `None`으로 읽는다. 그래서 `active_panel`은 `deserialize_with`로
  꼭 쓰게 했다(48.11의 2. 시험 `a_missing_member_or_a_wrong_shape_is_malformed`).
- 그래서 셸은 `hbs_wire`, `hbs_rpc` 옆에 겹침을 거절하는 셋째 읽기를 두지 않는다(계획 9절).

### 48.18 Zed의 본보기와 차이

**파일 찾기.** 본보기는 참고서 §16이다. 따르는 것: `ctrl-p`가 연다(§16.1의 `file_finder::Toggle`,
문맥 `Workspace`). 이름이나 경로의 일부를 치면 좁혀진다(§16.2). picker다(§16.1, §10.6). 고른 파일을
preview로 열지 않는다(§16.5).

다르게 하는 것(`ux.md` 2.1.1, 2.1.2):

| Zed(참고서) | hbstudio |
|---|---|
| 둘째 키 `ctrl-e`(§16.6) | 없다 |
| `file_finder::OpenWithoutDismiss`, 분할로 여는 키, 파일 아이콘(§16.5) | 없다 |
| git이 무시하는 파일과 `file_scan_exclusions`의 규칙(§16.4) | 목록에 드는 것은 탐색의 규칙이고 조립이 준다(`ux.md` 2.1.3) |
| 파일 찾기의 이력(§16.3) | 없다. 빈 검색어는 폴더 목록의 차례다 |

Zed의 동작을 확인하지 못해 우리가 정한 것 [출발점]: 맞추기 규칙과 순위, 빈 검색어의 차례, 결과의
상한과 `더 있음`의 줄, 여는 키와 바깥 누르기로 닫기, 고른 뒤의 포커스(§16.2, §16.3, §16.5).

**창을 닫을 때.** 본보기는 참고서 §9.4와 §17.1이다. Zed는 앱을 닫을 때 기본으로 묻지 않고 저장 안 된
버퍼를 다시 시작할 때 복원하며(`session.restore_unsaved_buffers`), 확인은 시스템 대화상자다
(`use_system_prompts`). hbstudio는 저장 안 된 탭이 있는 창을 닫을 때 한 번 묻고, 앱이 그린다
(`ux.md` 2.1.1, 2.2). 확인의 글, 답의 차례, 기본 답, 여덟 개까지의 제목은 [출발점]이다.

**설정의 키.** 참고서 §3.2의 `ctrl-,`(설정 창)를 따른다. 설정 파일을 여는 `ctrl-alt-,`(§3.2)는 셸의
키가 아니다. `설정: 설정 파일 열기`는 키 없는 팔레트 명령이다(조립).

### 48.19 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 2가 정했다).

1. `FinderItem`의 `label`은 `OneLine`, `detail`은 `Option<OneLine>`이다(계획: 둘 다 `SharedString`,
   "detail may be empty"). 키트 고르기 목록은 줄바꿈이 든 항목 하나로 묶음 전체를 거절하므로(46.16),
   팔레트의 이유와 설명처럼 만들 때 검사한 한 줄 글로 받는다(계획 G-7). 빈 `detail`은 `None`이다.
2. `ShellError`에 `ClosePending`과 `FinderNotShown(FinderId)`를 더했다. 걸린 닫기 동안의 둘째 요청과
   떠 있지 않은 찾기의 목록 바꾸기를 알릴 갈래가 계획에 없었다.
3. `LayoutTextError`에 `NotInThisStage`가 없다. 계획 6.4가 행 2에서 손으로 쓴 글과의 왕복과 확인할 것
   9를 시험하라 했으므로 배치의 글은 행 2가 본문까지 썼다. 쓰지 않는 단계 표지를 두지 않았다(AGENTS 10).
4. `SETTINGS_OPEN`은 계획의 id(`shell.settings.open`)에 붙인 상수 이름이다. `FINDER_MORE`와
   `LAYOUT_TEXT_EXCERPT_MAX`도 이 계약이 이름 붙인 상수다.
5. `FinderId::new`(빈 글이면 `None`)와 `Display`. `TabId`와 같다.
6. `confirmation()`이 물음 층 셋의 `Modal`을 준다(48.3). 새 접근자를 더하지 않고 1단계의 것을
   넓혔다.
7. 행 2가 본문까지 쓴 것: 두 키, 팔레트의 알림, 걸린 닫기 밖의 두 알림(48.16). 키 표 시험과 끝까지
   참인 시험을 행 2가 쓸 수 있게 하려고.
8. 키 근거의 새 갈래 `Evidence::ZedKeyTable`(계획 6.4의 "근거의 읽기를 그 표로 넓힌다").
9. 바뀐 기존 시험이 G-13이 적은 하나보다 넷 많다(48.1).
10. `OverlayOpen`의 두 글을 어느 층이든 말하게 고쳤다(48.2 끝).

**읽기**(주도 세션이 받아들이거나 고친다).

1. 창 닫기 요청과 다른 층(48.6의 2): 저장 안 된 탭이 없으면 층이 떠 있어도 확정, 있으면
   `OverlayOpen`. 46.6의 `request_close_tab`에서 읽었다.
2. `Ctrl+P`와 `Ctrl+,`의 명령이 없거나 쓸 수 없으면 키는 아무 일도 하지 않는다(48.5). 이유를 알림으로
   보이는 길도 있으나 46.5의 탭 키를 따랐다.
3. 여는 키는 자기 층만 다룬다(48.3): 다른 층이 떠 있을 때 `toggle_palette`는 `OverlayOpen`.
4. `report_saved`가 왔는데 그 탭이 아직 저장 안 됨이면 `Edited`로 끝난다(48.6의 5). 이것이 없으면
   쓰는 사이에 고친 탭에서 걸린 닫기가 끝나지 않는다.
5. 묶음의 탭이 닫히면 묶음에서 빠진다(48.6의 5).
6. 찾기의 마지막 줄 둘의 꼴: 제목 `더 있음`과 이유 `외 {n}개` 또는 `incomplete`의 글(48.4의 5, 6).
7. 창 닫기 확인의 글의 꼴과 덧붙임이 없음(48.6의 3). `ux.md` 2.1.1은 "제목을 띠의 순서로 든다"만 적었다.
8. 다시 누름은 `Activated`를 다시 보낸다(48.9).
9. 물음이 떠 있는 동안 창이 닫히면 답이 오지 않는다(48.7).

**S2-G4의 읽기**(계약이 고를 자리를 남긴 곳. 주도 세션이 받아들이거나 고친다).

1. 목록이 다시 `pending`이 되면(`set_finder_items`의 `pending`) 지난 목록의 줄을 보이던 picker는 같은
   검색어를 가진 새 picker로 바뀐다. 셸의 갱신이 끝난 뒤이고, 포커스가 옛 검색 칸에 있었으면 새 칸으로
   간다. 키트의 고르기 목록은 새 검색어로만 `찾는 중`으로 돌아가기 때문이다(`hbs_ui.md` 46.16). 그래서
   `finder()`가 주는 entity가 바뀐다. 검색 칸이 조합 중이면 바꾸지 않는다: 조합이 확정되어 검색어가
   바뀌면 목록은 `찾는 중`이 된다. 조합이 검색어를 바꾸지 않고 끝나면(취소, 조합한 음절을 지움) 그때
   바꾼다(48.20의 1, 꾸러미 S2-RF-G).
2. `pending`이 아닌 새 목록은 지금 검색어를 다시 답한다(48.4의 8). 그 답이 백그라운드에서 오는 동안
   목록은 지난 목록의 같은 검색어의 줄을 보인다(검색어는 바뀌지 않았다). 지난 목록으로 돌던 결과는
   버린다.
3. 백그라운드의 규칙(48.4의 7)은 빈 검색어에도 같다: 항목이 `FINDER_FOREGROUND_MAX`개를 넘으면 찾기는
   `찾는 중`으로 열리고 첫 결과가 오면 목록이 된다.
4. 창 닫기 확인이 떠 있는 동안 저장 안 된 탭이 모두 없어진 뒤에 온 닫기 요청(시스템의 닫기 같은 것)은
   48.6의 2대로 `CloseRequested`, `CloseConfirmed`이고, 떠 있던 창 닫기 확인은 답 없이 닫힌다(포커스는
   46.6대로). 그 확인의 답이 같은 닫기를 한 번 더 끝내지 않게 하려고.
5. 걸린 닫기의 묶음에서 탭이 모두 닫혀 남은 탭이 없으면 확정이다. 남은 탭으로 48.6의 5를 보면 빈 묶음은
   모두 쓰였다. 그 탭을 닫은 것은 사용자의 `저장 안 함`이나 등록한 쪽의 `discard_tab`이다.
6. "저장 안 됨이 된다"(48.6의 5)는 바뀜이다: 이미 저장 안 됨인 탭의 `set_tab_dirty(true)`는 걸린 닫기를
   끝내지 않는다. 쓰는 사이에 고친 탭은 그 탭의 `report_saved`가 왔을 때 저장 안 됨이므로 `Edited`로
   끝난다. 같은 까닭으로, 등록한 쪽이 쓰인 탭의 저장 안 됨을 지우기(`set_tab_dirty(false)`) 전에
   `report_saved`를 부르면 그 닫기는 `Edited`로 끝난다.

**주도 세션에 묻는 것.**

1. **`ux.md`에 적을 것**(문서 꾸러미): 48.4의 5와 6의 마지막 줄의 꼴과 그 [출발점], 48.6의 3의 글의
   꼴, 48.3의 "여는 키는 자기 층만 다룬다", 48.5의 "명령을 쓸 수 없으면 키는 아무 일도 하지 않는다",
   48.6의 2의 다른 층과의 규칙을 2.1.1과 2.1.2에. 48.18의 `ctrl-alt-,`를 2.1.1이나 11절의 차이 표에.
   소유자 화면 확인표 1차(12절)에: 찾기의 모양과 두 마지막 줄, 창 닫기 확인의 모양과 글, 실제 창의
   닫기 단추와 시스템 닫기(48.17).
2. **`interfaces.md` 4.4**: 고정 키 열두 줄, 찾기, 창 닫기의 보장(계획 12의 4).
3. **배치의 글과 `wire-keys.txt`.** 판의 멤버 이름 `version`(계획 6.3의 11)은 `tools/policy/wire-keys.txt`의
   이름이다. 그래서 `hbs_shell`의 Rust 글자 리터럴은 `"version":`을 담을 수 없다. 제품 코드는 파생
   구조라 리터럴이 없고, fixture와 시험의 글은 자료 파일로 두었다(48.15). 정책을 그대로 둘지,
   `hbs_rpc`처럼 `except hbs_shell`을 더할지는 주도 세션이 정한다. 꾸러미 S2-CGb 행 a의 UI 상태 파일도
   `version` 멤버를 가지므로(계획 4.3의 35) 같은 일을 만난다.

### 48.20 단계 전체 검토의 수정 (꾸러미 S2-RF-G)

2단계 단계 전체 검토(S2-R)의 ui-5, tests-2와 계약의 문제 17을 고쳤다(주도 세션의 판정: S2-R 결정). 1~3은 표면, fixture, 시험 틀을 바꾸지 않았다. 4는 tests-1과 계약의 문제 16의 몫으로 `ShellFrame`에 필드 하나를 더했다.

1. **조합이 검색어를 바꾸지 않고 끝날 때.** 지난 목록의 줄을 보이던 찾기의 목록이 다시 `pending`이 되면
   picker를 바꾼다(48.19의 S2-G4 읽기 1). 검색 칸이 조합 중이면 바꾸지 않는다: 새 칸은 `value()`만 받으므로
   조합이 사라진다. 전에는 "확정이 검색어를 바꾸고 그때 `찾는 중`이 된다"에 기대어 그냥 돌아갔다. 그래서
   조합이 검색어를 바꾸지 않고 끝나면(IME의 취소, 조합한 음절을 지움) `QueryChanged`가 오지 않아, 새 목록이
   올 때까지 지난 목록의 줄이 `찾는 중` 없이 고를 수 있는 줄로 남았다(48.4의 2, AGENTS 2절의 4와 6). 이제
   조합 중이면 셸이 그 검색 칸을 지켜보고(gpui의 `observe`), 조합이 끝나는 때 picker 바꾸기를 다시 해 본다.
   확정이 검색어를 바꿨으면 키트의 picker가 이미 `찾는 중`이므로 바꾸지 않고, 그사이 새 목록이 왔으면 아무
   일도 없다. 지켜보기는 조합이 끝나거나 picker가 바뀌거나 찾기가 닫히면 끝난다(유휴 폴링이 아니다: 칸이 바뀔
   때만 부른다).
2. **시험**(`tests/finder`). `a_pending_list_waits_for_the_composition_and_says_searching_when_it_ends_unchanged`:
   조합 중에 `pending`이 된 목록에서 picker와 그 조합과 검색어가 그대로이고(검토의 tests-2: `|| composing`을
   지우면 실패), 조합을 취소하면 같은 검색어의 새 picker가 `찾는 중`이고 포커스가 거기 있고, 다음 목록이 그
   검색어로 답한다(ui-5: 지켜보기를 지우면 실패). `a_composition_committed_while_the_list_is_pending_says_searching_in_the_same_picker`:
   검색어를 바꾸는 확정은 같은 picker에서 `찾는 중`이다.
3. **`ux.md`.** `ux.md` 2.1.2의 "조합이 확정되어 검색어가 바뀌면 그때 `찾는 중`이 된다"에 "검색어를 바꾸지
   않고 끝나도 그때 `찾는 중`이 된다"를 더하는 일은 이 꾸러미의 범위 밖이라 주도 세션에 넘긴다.
4. **그린 테마의 기록**(검토의 tests-1, 계약의 문제 16). 테마 모드가 창에 닿는지 볼 곳이 없었다: 셸의 기록
   (`Layout`, `ShellFrame`)에도 키트의 기록에도 모드가 없고, 조립은 모양 엔티티를 내보이지 않는다. 그래서
   조립의 모드 대응을 바꾸거나 지워도 아무 시험도 실패하지 않았다. 가장 작은 계약 변경으로 `ShellFrame`에
   `pub theme: Option<Theme>`(`Theme`은 `hbs_ui::theme`의 것)를 더했다: render가 그린 테마, 곧 모양 엔티티의
   모드를 창의 모양(`WindowAppearance`)에 맞춰 푼 것이다. 첫 render 전에는 `None`이다(그리지 않은 것을 기본값으로
   보이지 않는다). 기록이고 화면을 읽은 것이 아니다. 모드(`ThemeMode`)가 아니라 푼 테마를 싣는 것은 창이 실제로
   그린 색이 그 테마의 것이기 때문이다. `System`은 창의 모양에 따라 `Light`나 `Dark`가 된다. 설정 창은 셸이
   없으므로 그 뷰의 기록이 같은 필드를 싣는다(`hbs_view_settings.md` 49.17). 조립의 시험은 `hbstudio.md`
   49.30의 4다.
5. **시험**(`src/shell_tests.rs`). `the_frame_records_the_theme_the_render_drew_with`: 시험 플랫폼의 밝은 창에서
   기본 모드는 `Light`이고, 모드를 `Dark`, `Light`, `Dark`로 바꿀 때마다 다음 render의 기록이 그 테마이며 창의
   바탕(`Token::Background`)이 그 테마의 색으로 칠해졌다. 기록하지 않는 변이(`None`)가 잡혔다.

## 계약 55 추가: 하위 보기, 대화 상자 층, 고정 키 넷, 패널 보이기, 그린 치수

계약 55는 3단계에 이 접점을 다시 넓힌다(계약 4, 46, 48을 넓힌다. [ADR 0032](../adr/0032-stage-3-contract-decisions.md)
B). 3단계 G 차선의 화면이 셸에 바라는 것이다: 문서 탭의 하위 보기(원문 / 단계 / 다이어그램)와 그 전환
띠, 실행 설정 화면이 뜰 층(등록한 쪽의 대화 상자), 조립이 등록 패널을 보이고 활성으로 하는 메서드,
고정 키 넷(`F4`, `Shift+F5`, `Ctrl+Shift+F5`, `Ctrl+Shift+M`), render가 그린 치수의 기록.

- **나누어 맡는 것.** 셸은 하위 보기, 대화 상자, 패널을 등록한 쪽이 고른 id와 이름과 불투명한 보기로만
  안다(G 계획 G-23). 하위 보기가 원문인지, 대화 상자가 실행 설정 화면인지, 패널이 문제 패널인지, 실행
  세션이 있는지 모른다. 네 키는 등록한 쪽의 명령을 돌린다(G-24). 그 명령의 등록, 제목, 쓸 수 있는지의
  검사, 화면은 조립(계약 49의 3부와 4부, 행 b2와 d2)과 그 뷰의 것이다.
- **근거.** 꾸러미 S3-CG의 G 차선 계약 계획(4.2절, 5.1절, 7.1절의 행 a0, 10절의 OD-2, OD-11~OD-15, OD-29)과
  그 부록 V(`part-views.md` 1.1절, 2.6절의 V-3, V-4, V-6, 4.1절, 4.11절), 꾸러미 S3-C의 판정(1절, 5절의 2,
  8절의 2), 설계 10장("모달이 실행 설정 화면이다", 실행·디버그 패널의 키), 16장 3.9절의 #15~#18, `ux.md`
  2.1, 2.2, 7.1, 10, 12절, 참고서 §2.11, §13.6, §13.7, §19.1, §19.2, §19.5, §20.1, §20.4, §20.6, §24, §25.
- **표기.** 46절과 같다. **[출발점]**은 참고서가 확인하지 못했거나 계획과 `ux.md`가 정하지 않아 이
  계약이 정한 값이고 소유자 화면 확인표 2차에 오른다(부록 V 4.11절, 55.13).
- **상태.** 꾸러미 S3-CGa 행 a0이 표면, 값 타입, 고정 키 넷과 그 디스패치, 명령 id, fixture, 탐침 셋을
  썼다. 하위 보기, 대화 상자, 패널 보이기, 그린 치수의 기록은 꾸러미 S3-GS가 본문을 썼고 단계 표지 둘을
  지웠다(55.9). 이 절의 표면은 모두 동작한다.
- **앞 절에서 고친 문장.** 머리 문단, 표면 표의 세 줄과 새 네 줄, 고정 키 표와 그 아래 글, 4.4 대조표의
  키 줄과 그 아래 "가정하면 안 되는 것", 46.3의 하위 보기, 46.6의 층 목록, 46.13의 하위 보기와 키, 46.14의
  키 줄, 48.3의 층 목록, 48.14의 키맵, 48.15의 키 줄과 `fixture/contract48.rs` 줄. 바뀐 기존 시험은 55.1에
  있다.

### 55.1 구현과 시험

| 무엇 | 소스(`crates/hbs_shell/src/`) | 시험(`tests/hbs_shell.rs`의 모듈, 또는 소스 안) |
|---|---|---|
| 네 키와 그 동작, 예약 키 | `keymap.rs`, `shell.rs`(키를 받는 곳), `shell_palette.rs`의 `command_key`(48.5와 같은 길) | `fixture`, `fixture/contract55.rs`, `surface/contract55.rs`, `keys3`, `palette`, 소스 안 `tests.rs` |
| 명령 id, 오류의 갈래와 글 | `command.rs`, `document_tab.rs` | `fixture/contract55.rs`, `surface/contract55.rs` |
| 하위 보기의 값, 하위 보기를 단 탭 | `subview.rs`, `document_tab.rs`, `shell_tabs.rs`(`open_tab`) | `surface/contract55.rs`, `subviews` |
| 하위 보기 고르기와 읽기, 전환 띠 | `shell_subview.rs`(`shell`의 자식 모듈), `shell.rs`(가운데의 본문) | `subviews`, `surface/contract55.rs`(하위 보기 없는 탭) |
| 대화 상자의 값과 메서드 | `dialog.rs`, `shell_dialog.rs`, `shell.rs`(층의 그리기와 바깥 누르기) | `surface/contract55.rs`, `dialog`, `keys3` |
| 패널 보이기 | `shell_panel.rs` | `panels` |
| 기록의 새 필드 | `shell.rs`(`ShellFrame`, render와 그 탐침) | `subviews`(`subview`), 소스 안 `shell_tests.rs`의 `the_frame_records_the_dimensions_the_render_drew_with`(`metrics`) |
| 탐침 V-3, V-4 | - | `surface/contract55.rs` |

- **바뀐 기존 시험**(G 계획 G-13, W-3. 지시서의 "기존 줄의 모양 바뀜"):
  - 소스 안 `tests.rs`의 `fixed_keymap_cannot_bind_reserved_keys`: 키의 끝 마디가 아니라 키 전체를 예약과
    견주고, 줄 수 12 → 16(V-6).
  - `fixture`의 시험 넷이 `expected_keymap_stage3()`을 본다: `the_keymap_equals_its_hand_written_copy`,
    `every_key_with_zed_evidence_is_that_row_of_reference_9_9_10_7_or_19_5`(이름이 바뀌었다. Zed 근거의 줄 수
    8 → 9, `Ctrl+Shift+M`), `every_key_is_a_row_of_ux_7_1_with_its_source`(근거의 새 갈래 `ZedDebuggerTable`도
    `참고서 §2.11`을 본다), `the_keys_are_distinct_and_none_is_reserved`(12 → 16).
  - `fixture/contract48.rs`의 `ux_7_1_counts_twelve_shell_keys`를 지웠다. `ux.md` 7.1절의 글이 "열여섯
    줄"로 바뀌어서 같은 시험을 `fixture/contract55.rs`의 `ux_7_1_counts_sixteen_shell_keys`가 한다.
  - `palette`의 `every_row_of_the_key_table_does_its_action`(12 → 16, 새 네 동작의 갈래): 지시서의 목록에
    없지만 `ShellAction`을 빠짐없이 짜 맞추므로 새 갈래가 컴파일을 깬다. 계약 48 때와 같은 꼴로 고쳤다
    (48.1). 등록한 명령이 없을 때 네 키는 받히고 아무 일도 없다.
  - 조립의 `crates/hbstudio/src/assembly_tabs.rs`(`TabEvent`를 빠짐없이 짜 맞추는 곳): `SubviewChanged`의
    갈래. 조립은 행 b2 전에는 하위 보기를 단 탭을 열지 않으므로 아무것도 하지 않는다.
  - 그 밖의 기존 시험은 고치지 않았고 모두 통과한다. `surface`의
    `install_keymap_binds_each_of_the_ten_keys_once_in_the_shell_context`는 `KEYMAP`을 다 보므로 네 키도
    문맥 `Shell`에 하나씩 묶였는지 본다(gpui 동작의 이름이 `ShellAction`의 갈래 이름과 같다).

### 55.2 표면

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다.

```rust
// keymap (keymap.rs)
pub enum ShellAction { /* 48.2의 열 */ RunStart, RunStop, RunRerun, ShowProblems }   // + Copy
pub const KEYMAP: [(&str, ShellAction); 16];    // 끝에 ("f4", RunStart), ("shift-f5", RunStop),
                                                // ("ctrl-shift-f5", RunRerun), ("ctrl-shift-m", ShowProblems)
pub const RESERVED_KEYS: [&str; 5] = ["f5", "f6", "f9", "f10", "f11"];   // 그대로. 수식 없는 키 전체

// 등록한 쪽의 명령 id (command.rs)
pub const RUN_START: &str = "shell.run.start";          // F4
pub const RUN_STOP: &str = "shell.run.stop";            // Shift+F5
pub const RUN_RERUN: &str = "shell.run.rerun";          // Ctrl+Shift+F5
pub const PROBLEMS_SHOW: &str = "shell.problems.show";  // Ctrl+Shift+M

// 하위 보기 (subview.rs, document_tab.rs, shell_subview.rs)
pub struct SubviewId(/* 비공개: SharedString */);       // + Hash, Display
impl SubviewId { pub fn new(text: impl Into<SharedString>) -> Option<SubviewId>; pub fn as_str(&self) -> &str; }
pub struct Subview { /* 비공개: id, 단추의 글, 보기, 포커스 */ }   // Clone, Eq가 아니다
impl Subview {
    pub fn new<V: Render + Focusable>(id: SubviewId, label: OneLine, view: Entity<V>, cx: &App) -> Subview;
}
impl DocumentTab {
    pub fn with_subviews(id: TabId, title: impl Into<SharedString>, first: Subview,
        rest: impl IntoIterator<Item = Subview>) -> DocumentTab;
}
pub struct SubviewFrame { pub tab: TabId, pub subview: SubviewId, pub body: Option<Rect>, pub strip: Option<Rect> }   // Clone, Debug, PartialEq
// TabEvent에 새 갈래: SubviewChanged { id: TabId, subview: SubviewId }
// TabError에 새 갈래: UnknownSubview { tab: TabId, subview: SubviewId }, DuplicateSubview(SubviewId)
impl Shell {
    pub fn set_subview(&mut self, tab: &TabId, subview: &SubviewId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;
    pub fn subview(&self, tab: &TabId) -> Option<SubviewId>;
}

// 등록한 쪽의 대화 상자 (dialog.rs, shell_dialog.rs)
pub struct DialogId(/* 비공개: SharedString */);        // + Hash, Display
impl DialogId { pub fn new(text: impl Into<SharedString>) -> Option<DialogId>; pub fn as_str(&self) -> &str; }
// ShellOverlay에 새 갈래: Dialog { id: DialogId }
// ShellError에 새 갈래: DialogNotShown(DialogId), UnknownPanel(SharedString)
impl Shell {
    pub fn open_dialog<V: Render + Focusable>(&mut self, id: DialogId, view: Entity<V>, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn close_dialog(&mut self, id: &DialogId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
}

// 패널 보이기 (shell_panel.rs)
impl Shell {
    pub fn activate_panel(&mut self, id: &str, focus: bool, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
}

// 기록 (shell.rs): ShellFrame이 PartialEq를 얻고 필드 둘을 더한다
//   pub metrics: Option<UiMetrics>        // render가 그린 치수(hbs_ui::metrics). 첫 render 전은 None (55.7)
//   pub subview: Option<SubviewFrame>     // 활성 문서 탭의 활성 하위 보기와 그 경계 (55.4)
```

- 새 오류의 글은 어느 것이든 그 id를 든다: `떠 있지 않은 대화 상자: {id}`, `등록되지 않은 패널: {id}`,
  `탭 {tab}에 없는 하위 보기: {subview}`, `겹치는 하위 보기 id: {id}`.
- `Subview`와 `DocumentTab`은 보기를 담으므로 `Clone`, `PartialEq`가 아니다(46.2와 같다).

### 55.3 고정 키 넷과 예약 키

| 키 | `ShellAction` | 돌리는 명령 | 근거(참고서의 표와 줄) |
|---|---|---|---|
| `f4` | `RunStart` | `RUN_START`(`shell.run.start`): 실행 시작(실행 설정 화면) | §2.11의 키 표: `debugger::Start`, 문맥 "항상", 키맵 35행. §20.6에도 같은 묶음이 있다(문맥 없음, [키맵] 35행) |
| `shift-f5` | `RunStop` | `RUN_STOP`(`shell.run.stop`): 정지 | §2.11의 키 표: `debugger::Stop`, 문맥 "세션 중에만", 키맵 1174행 |
| `ctrl-shift-f5` | `RunRerun` | `RUN_RERUN`(`shell.run.rerun`): 마지막 실행 다시 | §2.11의 키 표: `debugger::RerunSession`, 문맥 "세션 중", 키맵 1175행 |
| `ctrl-shift-m` | `ShowProblems` | `PROBLEMS_SHOW`(`shell.problems.show`): 문제 패널 보이기 | §19.5: `diagnostics::Deploy`, 문맥 `Workspace`, 키맵 698행 [키맵]. §13.6과 §13.7은 문서 사이트에서 같은 키를 읽었다([W]) |

1. **키는 명령을 돌린다**(G-24). 층이 없으면 등록한 쪽의 그 id의 명령을 `run_command`처럼 돌린다(미뤄서,
   46.8). 그 명령이 등록되지 않았거나 지금 쓸 수 없으면 아무것도 돌지 않고 키는 아무 일도 하지 않는다.
   이유는 팔레트의 그 줄이 보인다(48.5와 같다). 어느 층이든 떠 있으면(여섯째 층 포함) 아무 일도 하지
   않는다. 키는 받힌다(번지지 않는다). 받는 길은 `Ctrl+,`(48.10)와 같은 `command_key`다.
2. **문맥.** 네 키는 다른 키처럼 문맥 `Shell`에 묶인다(`install_keymap`). 그래서 포커스가 문서 탭의 보기에
   있든, 등록 패널이나 키트의 입력 칸에 있든 셸의 뿌리에 닿는다(V-3). 키트의 입력 보호는 한글을 조합하는
   동안에만 앱의 키를 막는다(46.10의 키 의무 그대로).
3. **셸은 세션을 모른다.** Zed에서 `shift-f5`와 `ctrl-shift-f5`는 디버그 세션 중에만 동작하는 묶음이다
   (§2.11). 셸은 세션을 모르므로 언제나 명령을 돌리고, 지금 쓸 수 있는지는 그 명령의 검사가 정한다.
4. **예약 키**(OD-13 (a)). `RESERVED_KEYS`는 그대로 수식 없는 `f5`, `f6`, `f9`, `f10`, `f11`이다. 예약은 키
   전체로 견준다: `shift-f5`와 `ctrl-shift-f5`는 예약이 아니라 고정 키다. 예약 키에는 셸의 동작이 없고 묶음이
   없다: 네 명령이 등록되어 있어도 예약 키는 아무것도 돌리지 않고 번진다. 그 키들의 뜻(계속, 일시 정지,
   중단점, Step Over, Step In)은 그 화면을 만드는 단계의 계약 변경이 더한다.
5. **세션 밖의 `F5`, `F6`, `F11`**(OD-29 (a)). 아무 일도 하지 않는다. Zed와 다르다(55.12).
6. **근거의 읽기**(지시서의 추측 금지 1).
   - §2.11의 키 표는 "Windows 기본 키" 표가 아니고 칸이 키, 동작, 문맥(언제 동작하는가), 줄이다. 키 칸은
     `F4`, `Shift-F5`처럼 참고서의 표기이고 code span이 아니다. 참고서 §1.1이 그 표를 키 표로 적고 `ux.md` 12절
     "키" 행이 "참고서의 표는 참고서 §1.1이 적은 키 표다"라 하므로 근거가 된다. fixture는 근거의 새 갈래
     `Evidence::ZedDebuggerTable { section, action, context, line }`로 적는다. 근거 시험은 키 칸을 대소문자와
     `+`·`-`를 가리지 않고 견주고(`ux.md` 7.1의 견줌과 같다), 동작 칸의 첫 code span, 문맥 칸과 줄 칸의 글을
     그대로 본다.
   - `F4`도 §2.11로 둔다. 세 키가 한 표에 있고 `ux.md` 7.1절 머리가 키 배치의 근거로 §2.11을 적는다. §20.6의
     같은 줄은 문맥 칸이 code span이 아닌 "없음"이라 `Evidence::Zed`의 읽기(문맥은 code span 하나)에 맞지
     않는다.
   - `Ctrl+Shift+M`은 §19.5의 줄로 둔다(`Evidence::Zed`). 고정 커밋의 키맵에서 읽은 [키맵] 줄이고 문맥
     `Workspace`가 있다. §13.7의 줄은 문서 사이트의 [W]이고 문맥을 확인하지 못했다. 부록 V 1.1절의 1은 §13.6을
     적었다: §13.6의 글이 같은 키를 적지만 표가 아니다. `ux.md` 12절이 §19.5를 참고서의 표에 넣었다(행 a0).
   - §25의 OD-13 줄은 `shift-f5`와 `ctrl-shift-f5`의 문맥을 `Workspace && debugger_session`이라 적는다. 표가
     아니므로 근거 시험은 §2.11 표의 칸을 본다.
   - `ux.md` 7.1절의 네 줄의 근거 칸은 `참고서 §2.11`과 `참고서 §19.5`를 담는다. `F4`, `Shift-F5`,
     `Ctrl-Shift-F5`의 칸에 있던 "설계 10장"은 그대로 둔다(설계 10장이 같은 키를 적는다).

### 55.4 하위 보기

1. **만들기.** `Subview::new(id, label, view, cx)`는 하위 보기 하나다. `label`은 전환 띠의 단추 글이고
   만들 때 검사한 한 줄 글(`OneLine`)이다. 보기를 붙들고 그 포커스 handle을 받아 둔다. `DocumentTab::with_subviews(id,
   title, first, rest)`는 하위 보기를 단 탭이다. 하위 보기는 서명대로 하나 이상이고, `first`와 `rest`의 차례가
   띠의 단추 차례다. `tooltip`과 `dirty`는 그대로 쓴다. 만드는 함수는 실패하지 않고 아무것도 부르지 않는다.
2. **열기.** `open_tab`의 검사 차례는 `InvalidTitle`, `DuplicateId`, 그다음 `DuplicateSubview(id)`(같은 탭의 두
   하위 보기가 같은 id. 차례에서 처음 겹친 것)다. 오류면 아무것도 바뀌지 않는다. 열면 첫 하위 보기가 활성이고
   46.3대로 그 보기에 포커스가 간다. 사건은 `Opened`, `Activated`다. 처음 활성인 하위 보기는 바뀜이 아니므로
   `SubviewChanged`는 없다 [출발점].
3. **그리기** \[출발점](OD-12 (a)). 하위 보기를 단 탭이 활성이면 탭 본문 맨 위에 전환 띠가 있고 하위 보기마다
   글 단추(키트 `Button`) 하나가 차례대로 있다. 활성 하위 보기의 단추가 고른 모양이다. 상태 라벨이 아니라
   단추다. 띠 아래에 활성 하위 보기 하나만 그린다. 하위 보기가 하나인 탭도 단추 하나의 띠를 그린다. 띠의
   높이, 단추의 모양과 간격은 키트의 것이다.
4. **바꾸기.** 띠의 단추를 누르거나, 키보드로 단추에 가서(`Tab`) `enter`나 `space`로 고르거나, `set_subview(tab,
   subview)`를 부르면: 그 하위 보기만 그리고, 포커스를 그 하위 보기의 보기로 옮기고, 그 뒤에
   `SubviewChanged { id, subview }`가 온다. 이미 활성인 하위 보기를 고르면 포커스만 그 보기로 옮기고 사건은
   없다 [출발점]. 하위 보기를 바꾸는 고정 키는 없다(OD-12 (a)). 팔레트의 명령(`보기: 원문`, `보기: 단계`,
   `보기: 다이어그램`)은 등록한 쪽이 두고 `set_subview`를 부른다(행 b2).
5. **`set_subview`의 오류.** 이 차례로 본다: 열려 있지 않은 탭은 `UnknownTab`, 그 탭에 없는 id는(하위 보기가
   없는 탭의 어느 id든) `UnknownSubview { tab, subview }`, 층이 떠 있으면 `OverlayOpen`이다. 오류면 아무것도
   바뀌지 않는다. 층이 떠 있을 때 거절하는 까닭: 셸은 층에서 포커스를 빼앗지 않고(46.6), `SubviewChanged`는
   포커스가 옮겨진 뒤에 온다(4). 그래서 둘을 함께 지키는 길은 거절이다 [출발점]. 층은 아래의 누르기를 막으므로
   띠의 단추도 그동안 눌리지 않는다.
6. **활성이 아닌 탭.** `set_subview`는 그 탭을 먼저 `activate_tab`처럼 활성으로 하고(`Activated`), 그다음 그
   하위 보기를 보이고 포커스를 옮기고 `SubviewChanged`를 보낸다. 그 하위 보기가 이미 그 탭의 활성 하위 보기이면
   `Activated`만 온다 [출발점].
7. **숨은 하위 보기.** 보이지 않는 하위 보기의 entity는 탭이 닫힐 때까지 셸이 붙든다. 그리지 않으므로 paint되지
   않는다. 다시 보이면 그 entity의 상태(필드, 키트 입력의 글, `ScrollHandle`이 쥔 스크롤 자리)가 그대로다
   (V-4). 더 이상 그리지 않는 보기에 포커스를 남기지 않는다(키트 `restore_hidden_focus`, 46.4).
8. **탭과 상관없음.** 탭의 제목, 툴팁, 저장 안 됨, 닫기와 그 확인, 가운데 띠의 활성 이력은 하위 보기와
   상관없다. `tabs()`와 `TabInfo`는 하위 보기를 싣지 않는다. 탭이 닫히면 모든 하위 보기를 놓는다. 다른 탭에
   갔다가 돌아오면 그 탭의 활성 하위 보기가 그대로 보인다.
9. **읽기.** `subview(tab)`은 열린 탭의 활성 하위 보기다. 하위 보기가 없는 탭과 열려 있지 않은 탭은
   `None`이다. `ShellFrame::subview`는 활성 문서 탭이 하위 보기를 가지면 `SubviewFrame { tab, subview, body,
   strip }`이다: 그린 하위 보기, 그 보기를 그린 경계, 전환 띠를 그린 경계. 활성 문서 탭이 하위 보기가 없거나,
   등록 패널이 활성이거나, 아무것도 없거나, 첫 render 전이면 `None`이다.
10. **하위 보기가 없는 탭은 1·2단계 그대로다.** 띠가 없다. TOML 탭은 하위 보기 하나다(OD-12 (a)): 등록한 쪽은
    그 탭을 하위 보기 없이 연다(`DocumentTab::new`).
11. 셸은 하위 보기의 뜻을 모른다(G-23). 어느 것이 원문이고 처음에 무엇을 보일지는 등록한 쪽이 차례로
    정한다.

### 55.5 등록한 쪽의 대화 상자 (여섯째 층, 46.6과 48.3을 넓힘)

1. **열기.** `open_dialog(id, view)`: 다른 층이 떠 있으면 `OverlayOpen`이고 아무것도 바뀌지 않는다. 아니면
   앱 메뉴를 닫고(46.6), 겹침 층에 키트 `overlay_layer`(`hbs_ui.md` 46.19)를 그리고 그 상자에 등록한 쪽의
   보기를 그대로 넣고, 포커스를 그 보기에 둔다. `overlay()`는 `Dialog { id }`, `ShellFrame::overlay`는 층을
   그린 경계다. 상자의 자리는 키트의 것(층의 위 가운데)이고 상자의 크기는 보기가 정한다: 셸은 팔레트처럼
   폭을 주지 않는다 [출발점].
2. **떠 있는 동안**(OD-11 (a)). 한 번에 하나의 층 규칙(46.6, 48.3)을 그대로 지킨다. 뿌리 수준의 키 묶음을
   막지 않는다: 포커스가 대화 상자 안에 있어도 앱의 뿌리에 묶은 키가 닿는다(V-3, `ux.md` 2.2: 어떤 모달도
   "안전 상태로"의 키를 삼키지 못한다). 탭 키, 영역 키, 메뉴 키, 계약 48의 두 키, 55.3의 네 키는 아무 일도
   하지 않는다. 팔레트의 키는 `toggle_palette`가 `OverlayOpen`이라 아무 일도 하지 않는다(48.3의 "여는 키는
   자기 층만 다룬다"). 바깥 누르기는 아무것도 하지 않고 아래에 닿지 않는다(물음 층과 같다) [출발점]. 셸은
   `escape`를 받지 않는다: 대화 상자 안의 키는 등록한 쪽의 보기의 것이다 [출발점].
3. **닫기.** 셸은 대화 상자를 스스로 닫지 않는다. 닫는 것은 `close_dialog(id)`뿐이다. `id`인 대화 상자가
   떠 있지 않으면(다른 층이 떠 있거나 아무것도 없거나 다른 id의 대화 상자) `DialogNotShown(id)`이고 아무것도
   바뀌지 않는다. 닫히면 포커스는 46.6의 "층이 닫힐 때의 포커스"대로 간다. 닫힘의 사건은 없다(닫은 쪽이
   안다).
4. **다른 메서드.** 떠 있는 동안 `open_tab`, `activate_tab`, `discard_tab`, `set_tab_title`, `set_tab_dirty`,
   `set_subview`는 48.3처럼 동작하고 포커스를 층에서 빼앗지 않는다. 다른 층을 여는 메서드(`toggle_palette`,
   `open_finder`, `open_prompt`, `open_dialog`)는 `OverlayOpen`이다. 저장 안 된 탭의 `request_close_tab`은
   `TabError::OverlayOpen`이다(46.6). 창 닫기는 48.6의 2 그대로다: 저장 안 된 탭이 없으면 확정되고 대화 상자는
   창과 함께 사라진다. 있으면 `OverlayOpen`이다.
5. 셸은 대화 상자의 뜻을 모른다(G-23). 첫 쓰임은 실행 설정 화면이다(설계 10장, 계약 58과 조립 4부).

### 55.6 등록 패널 보이기

1. **`activate_panel(id, focus)`**(OD-15 (a)). 검사 차례: 어느 등록 패널의 id도 아니면
   `UnknownPanel(id)`, 층이 떠 있으면 `OverlayOpen`이다. 오류면 아무것도 바뀌지 않는다.
2. **보이기.** 그 패널의 영역이 닫혀 있으면 연다(`set_open(region, true)`와 같다). 그 패널을 그 영역의 활성
   패널로 하고 그 영역의 띠도 그 패널을 고른다. 가운데 영역의 패널이면 가운데 띠의 그 패널 항목이 활성이
   된다: 문서 탭이 활성이었어도 그렇고, 활성 이력의 끝으로 간다(46.3). 배치 상태(열림, `active_panel`)가
   바뀌었으면 `LayoutChanged`를 하나 보낸다 [출발점].
3. **포커스.** `focus`면 포커스를 그 패널의 영역으로 옮긴다. 등록 패널은 셸에 포커스 handle을 주지 않으므로
   영역이다(46.4의 "등록 패널이면 가운데 영역"과 같다). 그 영역이 공간이 모자라 숨어 있으면(`SpaceLimited`)
   영역은 열린 채 숨고 포커스는 옮기지 않는다 [출발점]. `focus`가 아니면 포커스는 그대로다.
4. 이미 열린 영역의 이미 활성인 패널이면 바뀌는 것도 사건도 없고, `focus`면 포커스만 옮긴다.
5. **부르는 쪽.** 조립뿐이다(계약 4, `interfaces.md` 4.4). 뷰는 셸을 부를 수 없다. 패널끼리 서로를 지목하는
   통로가 아니다. 쓰임은 `Ctrl+Shift+M`의 명령(문제 패널, 행 b2)과 실행을 시작할 때의 실행 패널(조립 4부)이다.
   등록하지 않은 패널을 만들지 않는다.

### 55.7 그린 치수의 기록

- `ShellFrame::metrics`는 render가 그린 `UiMetrics`(`hbs_ui`의 `metrics`: UI 글꼴과 내용 글꼴의 크기, 그로부터
  rem과 치수)다. 모양 엔티티의 글꼴이 바뀌면 다음 render의 기록이 그 값이다. 첫 render 전은 `None`이다.
  그린 테마의 기록(48.20의 4)과 같은 방식이고, 기록이지 화면을 읽은 것이 아니다.
- 있는 이유: 설정 창의 글꼴 크기가 창에 닿는지 볼 곳이 없었다(꾸러미 S2-CG의 결정 34절의 3). 조립의 시험은
  행 b2와 꾸러미 S3-G5a의 몫이다.

### 55.8 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 셸은 하위 보기, 대화 상자, 패널의 뜻을 모르고 세션을 모른다.
- 키맵은 상수 표 하나다(열여섯 줄). 예약 키는 수식 없는 다섯이고 키 전체로 견준다. 뒤에 바뀜: 키맵은 열여덟 줄이다. `ctrl-shift-f12`(`MakeSafe`, main `a216431`)와 `ctrl-shift-r`(`OpenReview`, main `4863b65`)이 더해졌다.
- 네 키는 그 명령이 없거나 쓸 수 없거나 층이 떠 있으면 아무것도 하지 않는다. 명령의 실행은 셸의 갱신 밖이다.
- 겹침 층은 여섯째를 더해도 한 번에 하나이고 뿌리 수준의 키를 막지 않는다. 셸은 대화 상자를 스스로 닫지
  않는다.
- 보이지 않는 하위 보기의 entity를 탭이 닫힐 때까지 놓지 않는다. 그리지 않는 보기에 포커스를 남기지 않는다.
- `SubviewChanged`는 하위 보기가 바뀌고 포커스가 그 하위 보기로 옮겨진 뒤에 온다(55.4의 4~6).
- 기록의 새 필드는 그린 것만 적는다: 그리기 전과 그린 것이 없을 때는 `None`이다.

**호출자(조립)의 의무.**

- 네 키의 명령을 그 id(`RUN_START`, `RUN_STOP`, `RUN_RERUN`, `PROBLEMS_SHOW`)로 등록하고, 지금 쓸 수 없으면
  이유와 함께 `Unavailable`로 답한다(46.8).
- 한 탭의 하위 보기 id를 겹치지 않게 준다. 하위 보기의 상태는 그 entity에 둔다(V-4). TOML 탭은 하위 보기 없이
  연다.
- 띄운 대화 상자는 등록한 쪽이 `close_dialog`로 닫는다. 대화 상자 안의 `escape`와 단추는 등록한 쪽의 보기가
  받는다.
- `activate_panel`은 조립만 부른다.
- 46.10과 48.14의 의무는 그대로다(`install_keymap` 뒤 마지막에 `install_text_input_keymap`).

**호출자가 가정하면 안 되는 것:** 셸이 하위 보기나 대화 상자의 뜻을 안다. 키가 부를 명령이 언제나 있다. 셸이
세션의 유무로 키를 가른다. 대화 상자가 스스로 닫힌다(바깥 누르기, `escape`). `activate_panel`이 등록하지 않은
패널을 만든다. `SubviewChanged`가 포커스가 옮겨진 뒤가 아닌 때 온다. 보이지 않는 하위 보기가 그려진다.
그리지 않는 동안 gpui의 element 상태(entity 밖의 상태)가 지켜진다(V-4는 entity의 상태만 보았다).

### 55.9 이 단계의 자리와 S3-GS의 몫

행 a0의 자리는 단계 표지 `ShellError::NotInThisStage`와 `TabError::NotInThisStage`(글 `이 단계에 없음`)였다(G
계획 4.2, 부록 V 1.1절의 "골격"). 꾸러미 S3-GS가 본문을 쓰고 두 갈래를 지웠다. 아래 표는 두 몫의 기록이다.

| 표면 | 행 a0의 본문 | S3-GS |
|---|---|---|
| 네 키와 그 동작, 명령 id, 예약 키 | 동작한다(55.3) | - |
| `SubviewId`, `DialogId`, `Subview::new`, `DocumentTab::with_subviews`, `SubviewFrame`, 새 오류의 글 | 동작한다 | - |
| 하위 보기를 단 탭의 `open_tab` | `InvalidTitle`과 `DuplicateId`를 본 뒤 단계 표지. 아무것도 바뀌지 않고 사건이 없다 | 55.4의 2(`DuplicateSubview`의 검사 포함) |
| `set_subview` | 단계 표지. 아무것도 바뀌지 않는다 | 55.4 |
| `subview` | 언제나 `None`(하위 보기를 단 탭이 열리지 않는다) | 55.4의 9 |
| `open_dialog`, `close_dialog` | 단계 표지. 층을 띄우지 않는다 | 55.5 |
| `activate_panel` | 단계 표지. 영역을 열지 않는다 | 55.6 |
| `ShellFrame::metrics` | 기록하지 않는다(언제나 `None`) | 55.7 |
| `ShellFrame::subview` | 언제나 `None` | 55.4의 9 |
| `overlay()`, `toggle_palette`, 바깥 누르기, 층이 닫힐 때의 포커스 | 2단계 그대로(여섯째 층이 아직 없다) | 55.5 |

- **표지를 이름으로 부르던 곳**(행 a0): 소스 `src/command.rs`와 `src/document_tab.rs`(갈래와 글),
  `src/shell_tabs.rs`(`open_tab`), `src/shell_subview.rs`, `src/shell_dialog.rs`, `src/shell_panel.rs`, 그리고
  시험 `tests/subviews/mod.rs`, `tests/dialog/mod.rs`, `tests/panels/mod.rs`. S3-GS가 모두 고쳤다: 크레이트의 어느
  `.rs` 파일에도(주석 포함) 표지가 없다. 이 문서는 행 a0의 기록으로 이 절에서만 표지를 적는다.
- **S3-GS의 시험 폴더.** `tests/subviews`, `tests/dialog`, `tests/keys3`, `tests/panels`가 `tests/hbs_shell.rs`에
  이어져 있다. 행 a0의 표지 시험 셋(앞의 셋)을 S3-GS가 55.10의 사례로 다시 썼고, `keys3`에 대화 상자에 기대는
  키의 사례를 썼다(대화 상자 없는 네 키의 시험은 `surface/contract55.rs`에 있다).
- 소스 `src/subview.rs`의 `Subview`에 있던 `#[expect(dead_code)]`(행 a0에서는 하위 보기의 id와 단추 글을 읽는
  본문이 없었다)는 S3-GS가 그 필드를 읽게 되어 지웠다.

### 55.10 fixture, 시험 대상, 사례 목록

**fixture**(`src/fixtures/`, 46.14의 규칙 그대로. 행 a0이 썼고 물결 꾸러미는 고치지 않는다).

| 값 | 담은 것 | 읽는 쪽 |
|---|---|---|
| `expected_keymap_stage3()`(`contract55.rs`) | `KEYMAP`의 열여섯 줄과 근거: `expected_keymap()`의 열두 줄 그대로, 그 뒤 손으로 쓴 네 줄. `F4`, `Shift+F5`, `Ctrl+Shift+F5`는 `Evidence::ZedDebuggerTable { section: "2.11", action, context, line }`, `Ctrl+Shift+M`은 `Evidence::Zed { section: "19.5", action: "diagnostics::Deploy", context: "Workspace" }` | `hbs_shell`, S3-GS, S3-G5a, S3-G5b |
| `expected_contract55_strings()`(`contract55.rs`) | 네 명령 id(`Contract55Strings`) | `hbs_shell` |

**시험 대상.**

| 모듈 | 내용 | 쓰는 쪽 |
|---|---|---|
| `fixture/contract55.rs` | fixture의 성질(2단계 열두 줄 그대로, 끝의 네 줄, 새 동작마다 키 하나), 사본 시험(명령 id), 근거 시험(§2.11의 키 표, 참고서와 `ux.md`의 표의 칸, 새 키의 표가 `ux.md` 12절의 참고서의 표임, `ux.md` 7.1의 "열여섯 줄", 예약의 글, 가져오지 않는 키의 표에 셸의 키가 없음), 명령 id가 `shell.`의 이름이고 겹치지 않음 | 행 a0 |
| `surface/contract55.rs` | 동작하는 것: 값 타입과 새 오류의 글, 하위 보기 없는 탭의 `subview`와 기록, 네 키(명령이 한 번 돎, 쓸 수 없음, 명령 없음, 팔레트가 떠 있음), 예약 키, 탐침 V-3과 V-4 | 행 a0 |
| `subviews`, `dialog`, `panels` | 아래 사례 목록(S3-GS가 행 a0의 표지 시험을 이것으로 다시 썼다) | S3-GS |
| `keys3` | 아래 사례 목록의 키 | S3-GS |
| 소스 안 `shell_tests.rs` | 그린 치수(`the_frame_records_the_dimensions_the_render_drew_with`) | S3-GS |

**사례 목록.** S3-GS가 시험으로 썼다(G-15: 한 크레이트 안에서 닫히는 사례는 물결이 쓴다). 시험의 이름은 이 목록
뒤의 "S3-GS의 시험"에 있다.

- 키(`keys3`): 대화 상자가 떠 있을 때 네 키가 아무 일도 하지 않음, 명령의 검사가 쓸 수 있음으로 바뀐 뒤의 키가
  돎, 대화 상자 안의 키트 입력 칸에 포커스가 있을 때 앱의 뿌리 수준 키 묶음이 닿음.
- 하위 보기(`subviews`): 하위 보기 셋으로 연 탭(첫 하위 보기가 그려지고 `frame().subview`가 그것과 그 경계,
  포커스가 그 보기에, 사건은 `Opened`, `Activated`), 단추를 포인터로 누름과 키보드로 고름(그것만 그려지고,
  포커스가 가고, 그 뒤 `SubviewChanged`), `set_subview`, 숨은 하위 보기로 돌아오면 그 상태가 그대로(스크롤, 입력의
  글), 활성 하위 보기를 다시 고름(포커스만, 사건 없음), 활성이 아닌 탭의 `set_subview`(`Activated` 뒤
  `SubviewChanged`, 이미 활성인 하위 보기이면 `Activated`만), 층이 떠 있을 때의 `set_subview`(`OverlayOpen`, 아무것도
  바뀌지 않음), 오류와 그 차례(`UnknownTab`, 없는 id와 하위 보기 없는 탭의 `UnknownSubview`, `OverlayOpen`, 겹친
  id로 열기의 `DuplicateSubview`와 `open_tab`의 검사 차례), 하위 보기가 하나인 탭, 하위 보기가
  없는 탭의 1·2단계 시험, 제목·저장 안 됨·닫기 확인이 하위 보기와 상관없음, 닫으면 하위 보기를 놓음(약한
  handle이 죽음), 다른 탭에 갔다 돌아옴, 등록 패널이 활성일 때 `frame().subview`가 `None`.
- 대화 상자(`dialog`): 열기(`overlay()`가 `Dialog { id }`, 보기가 키트 상자 안에, 포커스가 보기에), 떠 있는 동안
  뿌리 수준 키 묶음이 닿음, 탭·영역·메뉴 키와 계약 48·55의 키가 아무 일도 하지 않음, 팔레트 키와 다른 층을
  여는 메서드의 `OverlayOpen`, 바깥 누르기가 아무것도 하지 않고 아래에 닿지 않음, `escape`를 셸이 받지 않음,
  다른 층이 떠 있을 때의 `open_dialog`(`OverlayOpen`), `close_dialog` 뒤의 포커스(있던 곳, 떠 있는 동안 활성
  항목이 바뀌었으면 그 항목), 떠 있지 않은 id와 다른 id의 `close_dialog`(`DialogNotShown`, 그대로 떠 있음),
  창 닫기와의 관계(48.6의 2), 셸이 스스로 닫지 않음.
- 패널(`panels`): 닫힌 영역의 패널을 `activate_panel(id, true)`(영역이 열리고, 활성이 되고, 포커스가 그 영역에,
  `LayoutChanged` 하나), 열린 영역의 다른 패널, 이미 활성인 패널(바뀜 없음, 포커스만), `focus`가 아님(포커스
  그대로), 문서 탭이 활성일 때 가운데의 패널(그 패널 항목이 활성, 이력), 공간이 모자란 영역(열림, 포커스
  그대로), 모르는 id(`UnknownPanel`), 층이 떠 있을 때(`OverlayOpen`), 검사 차례.
- 그린 치수(`ShellFrame::metrics`): 첫 render 뒤 기본 치수, 글꼴을 바꾸면 다음 기록이 그 크기와 rem, 그리기
  전은 `None`.

**S3-GS의 시험.**

- `keys3`: `the_four_keys_do_nothing_under_a_dialog_though_their_commands_can_run`,
  `a_key_runs_its_command_once_after_its_check_turns_available`,
  `the_apps_root_keys_reach_from_a_kit_input_in_a_dialog`,
  `the_unmodified_reserved_keys_run_nothing_beside_a_dialog_or_a_subview`.
- `subviews`: `a_tab_of_three_subviews_opens_with_the_first_drawn_alone_and_focused`,
  `a_button_of_the_strip_pressed_shows_its_subview_alone_and_focuses_it`,
  `the_keyboard_goes_to_a_button_and_enter_or_space_chooses_it`,
  `set_subview_shows_the_subview_moves_focus_then_says_so`,
  `a_hidden_subview_keeps_its_text_and_its_scroll_offset`,
  `choosing_the_shown_subview_again_moves_focus_only`,
  `set_subview_on_a_tab_that_is_not_active_activates_it_first`,
  `while_a_layer_is_shown_set_subview_is_overlay_open_and_changes_nothing`,
  `the_refusals_of_set_subview_come_in_their_order_and_change_nothing`,
  `open_tab_checks_the_title_then_the_tab_id_then_the_subview_ids`,
  `a_tab_of_one_subview_draws_a_strip_of_one_button`,
  `the_title_the_dirty_flag_and_the_close_confirmation_leave_the_subview_alone`,
  `a_closed_tab_lets_go_of_every_subview`, `another_tab_and_back_shows_the_same_subview`,
  `no_subview_is_recorded_while_a_registered_panel_is_active`,
  `set_subview_while_the_center_is_closed_focuses_no_hidden_view`,
  `no_subview_is_recorded_while_the_center_is_not_drawn`. 하위 보기가 없는 탭의 1·2단계 시험(`tabs`,
  `palette`, `finder`, `window`, `prompt`, `surface`)은 고치지 않은 채 통과한다.
- `dialog`: `open_dialog_shows_the_view_in_the_kits_box_with_focus_in_it`,
  `the_shells_keys_do_nothing_under_a_dialog_and_the_apps_root_key_reaches`,
  `the_methods_that_open_a_layer_are_overlay_open_under_a_dialog`,
  `a_press_outside_the_dialog_does_nothing_and_reaches_nothing_beneath`,
  `the_shell_takes_no_escape_and_never_closes_the_dialog_itself`,
  `open_dialog_while_another_layer_is_shown_is_overlay_open`,
  `close_dialog_gives_focus_back_where_it_was_or_to_the_entry_active_now`,
  `close_dialog_of_a_dialog_not_shown_is_dialog_not_shown`, `closing_the_window_under_a_dialog_follows_48_6`.
- `panels`: `a_panel_of_a_closed_region_opens_it_becomes_active_and_takes_focus`,
  `another_panel_of_an_open_region_becomes_active_and_its_strip_follows`,
  `the_active_panel_again_changes_nothing_and_moves_focus_only`,
  `without_focus_the_panel_shows_and_focus_stays`,
  `a_center_panel_over_a_document_tab_becomes_the_entry_and_the_end_of_the_history`,
  `a_region_without_room_opens_hidden_and_focus_stays`,
  `an_unknown_id_and_a_shown_layer_are_refused_in_that_order`.
- 소스 안 `shell_tests.rs`: `the_frame_records_the_dimensions_the_render_drew_with`.

### 55.11 확인할 것 V-3, V-4, V-6 (꾸러미 S3-CGa 행 a0의 탐침)

**V-3: 등록한 쪽의 보기가 키트 `overlay_layer`의 상자에 서고, 포커스가 그 안에 있어도 뿌리 수준 키 묶음이
닿는가. 답: 그렇다.** 시험은 `surface/contract55.rs`의
`probe_v3_a_registrants_view_stands_in_the_kits_overlay_box_and_root_keys_reach_it`다.

- 셸의 뿌리와 같은 꼴의 뿌리(키 문맥과 동작을 가진 포커스 범위, 그 아래의 내용, 마지막 자식인 키트의 겹침
  층)에 등록한 쪽의 보기(포커스를 가진 상자와 그 안의 키트 한 줄 입력)를 넣었다. 보기를 그린 경계가 키트 상자
  (`overlay-box`)의 경계 안이었다.
- 뿌리의 문맥에 네 키(`f4`, `shift-f5`, `ctrl-shift-f5`, `ctrl-shift-m`)를 묶고 키트의 입력 보호를 그 뒤에
  등록했다(46.10의 의무). 포커스가 보기의 상자에 있을 때와 그 안의 입력 칸에 있을 때 모두, 키마다 뿌리의 동작이
  한 번 돌고 키는 받혔고 포커스는 그대로였다. 입력 칸은 그 뒤에도 글을 받았다.
- 보지 않은 것: 한글을 조합하는 동안. 그때는 키트의 입력 보호가 앱의 키를 막는다(T058 v2 결정 10, 46.10).
  4단계의 "안전 상태로" 키가 그 보호를 어떻게 지나는지는 그 계약의 물음이다.

**V-4: 문서 탭 하나의 하위 보기 셋에서 보이지 않는 하위 보기가 상태를 지키고, 바꿀 때 포커스가 옮겨지고,
그린 하나가 기록에 적히는가. 답: 그렇다.** 시험은 `surface/contract55.rs`의
`probe_v4_hidden_subviews_keep_their_state_focus_moves_and_the_record_names_the_drawn_one`이다.

- 하위 보기 셋(저마다 포커스와 키 문맥, 키트 한 줄 입력, `ScrollHandle`로 스크롤하는 목록)을 붙들고 활성 하나만
  그리는 탭 보기를 썼다. 처음에는 첫째만 paint되었고 기록(paint 탐침)이 첫째를 적었다.
- 첫째의 입력에 글을 치고 목록을 200 DIP 내린 뒤 둘째로 바꾸었다(활성을 바꾸고 둘째에 포커스): 첫째는 다시
  paint되지 않았고, 둘째가 그려졌고, 기록이 둘째를 적었고, 포커스가 둘째에 있었고, 키가 둘째에 갔다. 셋째를
  거쳐 첫째로 돌아오자 입력의 글과 스크롤 자리가 그대로였고 키가 첫째에 갔다.
- 그래서 하위 보기의 상태는 그 entity(와 entity가 쥔 handle)에 두면 지켜진다. 그리지 않은 element의 상태(gpui가
  element id로 두는 상태)는 이 탐침이 보지 않았다(55.8의 가정하면 안 되는 것).

**V-6: `Shift-F5`와 `Ctrl-Shift-F5`가 예약 `f5`와 부딪치지 않게 고정 키 시험의 읽기를 바꾼 뒤 1·2단계의 키
시험이 그대로 서는가. 답: 그렇다.** 소스 안 `fixed_keymap_cannot_bind_reserved_keys`가 키 전체를 견주고(55.1),
`fixture`의 `the_keys_are_distinct_and_none_is_reserved`는 원래 키 전체를 견주었다. 1·2단계의 키 시험(소스 안
`reserved_keys_menu_and_empty_state_are_real_events`, `surface`의 키맵 등록 시험, `palette`의 키 표 시험, `tabs`의
탭 키 시험, 키트와 조립의 `ux.md` 7.1 대조 시험)은 55.1이 적은 줄 말고는 고치지 않은 채 통과한다. 새 시험
`surface/contract55.rs`의 `the_unmodified_reserved_keys_run_none_of_the_new_commands`와 `fixture/contract55.rs`의
`ux_7_1_reserves_the_unmodified_keys_of_reserved_keys_and_no_key_of_the_map`이 예약을 키 사건과 `ux.md`로 본다.

### 55.12 Zed의 본보기와 차이

**키.** 본보기는 참고서 §2.11, §19, §20이다. 따르는 것: 키 배치(`f4` 시작, `shift-f5` 정지, `ctrl-shift-f5`
다시, `ctrl-shift-m` 프로젝트 진단).

| Zed(참고서) | hbstudio |
|---|---|
| `shift-f5`와 `ctrl-shift-f5`는 세션 중에만 동작한다(§2.11) | 셸은 언제나 등록한 쪽의 명령을 돌리고, 쓸 수 있는지는 그 명령이 정한다 |
| `f4`는 새 세션 대화상자(new process modal)를 연다(§20.4) | 등록한 쪽의 명령이 실행 설정 화면을 등록한 쪽의 대화 상자로 연다(설계 10장) |
| `ctrl-shift-m`은 프로젝트 진단 보기(multibuffer)를 연다(§19.2) | 등록한 쪽의 명령이 아래 패널 `문제`를 보인다(`activate_panel`, 행 b1·b2) |
| 세션 밖의 `f5`는 마지막 세션 다시 실행, `f6`은 다음 영역 포커스, `f11`은 전체 화면이다(§2.11) | 아무 일도 하지 않는다(OD-29 (a)). 마지막 실행 다시는 `Ctrl+Shift+F5`, 다음 영역은 `Ctrl+Alt+Right`다 |
| `ctrl-shift-d`가 디버그 패널의 포커스를 켜고 끈다(§20.1) | 셸의 키가 아니다. 실행 패널을 여는 키는 이 계약에 없다 |

**하위 보기.** 본보기는 참고서 §24다. Zed는 같은 파일의 다른 보기를 미리보기를 여는 동작으로 연다(그냥, 나눈
pane에, 편집기와 맞춰 움직이는 것. Markdown에서는 같은 `ctrl-shift-v`로 미리보기와 원문을 오간다, §24.2). 한 탭
안에서 보기를 바꾸는 컨트롤은 확인하지 못했다(§24.4). hbstudio는 한 탭 안의 전환 띠다 \[출발점](OD-12 (a)).
하위 보기를 바꾸는 고정 키는 없다.

**대화 상자.** 본보기는 참고서 §20.4의 new process modal이다. 그 자리와 크기, 확정과 취소와 닫는 키는 확인하지
못했다. hbstudio의 자리는 키트 겹침 층의 상자, 크기는 등록한 쪽 보기의 크기, 닫는 것은 등록한 쪽이다
[출발점].

**패널 보이기.** Zed의 `debug_panel::ToggleFocus`(§20.1)와 `diagnostics::Deploy`(§19.2)는 동작이고 키가 있다.
hbstudio의 `activate_panel`은 키가 아니라 조립이 명령에서 부르는 메서드다(OD-15 (a)).

### 55.13 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**스케치와 다르게 정한 것**(부록 V 1.1절의 표면 스케치. 지시서의 "표면").

1. 하위 보기를 단 탭은 `DocumentTab::subview(self, id, label, view, cx)`의 사슬이 아니라
   `Subview::new(id, label, view, cx)`와 `DocumentTab::with_subviews(id, title, first, rest)`로 만든다. 까닭:
   스케치의 꼴에서는 `DocumentTab::new`가 받은 보기가 하위 보기를 단 탭에서 무엇인지(첫 하위 보기인지, 그리지
   않는 보기인지) 정할 수 없다. 첫 하위 보기를 서명으로 받으면 하위 보기는 하나 이상이고 버려지는 보기가
   없다.
2. 단추의 글 `label`은 `OneLine`이다. 비거나 여러 줄인 글은 단추에 그릴 수 없고, `FinderItem::label`(48.19의
   1)처럼 만들 때 검사한 값으로 받으면 오류 갈래가 필요 없다.
3. 스케치에 없는 오류 갈래 넷: `TabError::UnknownSubview { tab, subview }`, `TabError::DuplicateSubview(SubviewId)`,
   `ShellError::DialogNotShown(DialogId)`, `ShellError::UnknownPanel(SharedString)`. S3-GS가 표면을 넓히지 않게
   이 행이 둔다(48.19의 2와 같다).
4. 명령 id는 `shell.run.start`, `shell.run.stop`, `shell.run.rerun`, `shell.problems.show`이고 상수 이름은
   스케치의 가칭 그대로다. `FILE_FINDER`와 `SETTINGS_OPEN`의 꼴(`shell.<무엇>.<동작>`)을 따랐다. 명령의 제목과
   화면 글은 등록한 쪽(행 b2, d2)의 것이다.
5. `SubviewFrame { tab, subview, body, strip }`: 스케치의 "활성 하위 보기와 그 그린 경계"에 탭과 전환 띠의
   경계를 더했다. S3-GS의 시험이 띠의 단추를 누를 자리를 기록에서 얻는다.
6. `ShellFrame`이 `PartialEq`를 얻었다. 시험이 "기록을 바꾸지 않는다"를 기록 전체로 본다(행 a0의 표지 시험,
   S3-GS의 거절 시험).
7. 근거의 새 갈래 `Evidence::ZedDebuggerTable`(55.3의 6). fixture는 `expected_keymap_stage3()` 하나를 새 파일
   `contract55.rs`에 두고 2단계의 `expected_keymap()`에 네 줄을 손으로 잇는다. 2단계 열두 줄의 사본과 그 성질
   시험(`fixture/contract48.rs`)을 고치지 않으려고. 명령 id의 손 사본 `expected_contract55_strings()`도 같은 파일에
   있다.
8. `ux_7_1_counts_twelve_shell_keys`를 지우고 `fixture/contract55.rs`의 `ux_7_1_counts_sixteen_shell_keys`로 옮겼다.
   `palette`의 키 표 시험은 컴파일 때문에 함께 고쳤다(55.1).

**이 계약이 정한 [출발점]**(소유자 화면 확인표 2차, 부록 V 4.11절): 전환 띠의 자리와 단추의 모양(55.4의 3),
하위 보기 하나인 탭의 띠, 바꿀 때 포커스(55.4의 4), 활성 하위 보기를 다시 고르면 사건이 없음, 연 때
`SubviewChanged`가 없음, 대화 상자의 자리와 크기(55.5의 1), 대화 상자의 바깥 누르기와 `escape`(55.5의 2),
층이 떠 있을 때의 `set_subview` 거절과 활성이 아닌 탭의
`set_subview`(55.4의 5, 6), `activate_panel`의 `LayoutChanged` 하나와 공간이 모자란 영역의 포커스(55.6의 2, 3).

**읽기**(주도 세션이 받아들이거나 고친다).

1. 층이 떠 있을 때 `set_subview`는 `OverlayOpen`이다(55.4의 5). 46.6(층에서 포커스를 빼앗지 않는다)과 부록 V
   1.1절의 "`SubviewChanged`가 포커스가 옮겨진 뒤가 아닌 때 온다"를 가정하면 안 된다는 글을 함께 지키는 읽기다.
   `TabError::OverlayOpen`의 쓰임이 저장 안 된 탭의 닫기 요청에서 하나 늘었다.
2. 활성이 아닌 탭의 `set_subview`는 그 탭을 활성으로 한다(55.4의 6). 같은 글을 지키려면 포커스가 그 하위 보기로
   가야 하고, 그러려면 그 탭이 보여야 한다.
3. `activate_panel`의 검사 차례는 `UnknownPanel`이 먼저다(55.6의 1). `open_tab`이 입력의 검사를 상태의 검사보다
   먼저 하는 것을 따랐다.
4. 대화 상자가 떠 있는 동안 네 키는 아무 일도 하지 않는다(G-24의 "다른 층이 떠 있으면"). 실행 설정 화면 안에서
   `F4`를 다시 눌러도 시작은 그 화면의 단추로만 된다.

**S3-GS의 읽기**(계약이 고를 자리를 남긴 곳. 주도 세션이 받아들이거나 고친다).

1. `DuplicateSubview`가 드는 id(55.4의 2의 "차례에서 처음 겹친 것"): 띠의 차례에서 앞의 하위 보기와 id가 같은
   첫 하위 보기의 id다. `[a, b, b, a]`이면 `b`다.
2. 기록의 `subview`는 가운데를 그린 render에만 있다(55.8의 "그린 것만 적는다"): 창이 너무 작거나 가운데가 닫혀
   가운데를 그리지 않으면 `None`이고, 탭이 보이는 하위 보기(`subview()`)는 그대로다. `body`와 `strip`은 그
   render의 paint가 적는다.
3. 가운데가 숨은 동안의 `set_subview`: 하위 보기가 바뀌고, 포커스는 46.4대로 상태 표시줄로 가고, 그 뒤에
   `SubviewChanged`가 온다. 55.4의 4의 "그 하위 보기의 보기로"는 가운데가 보일 때다(46.4의 표 아래 글).
4. 전환 띠의 꼴 [출발점](55.4의 3): 높이는 키트의 `tab_height`(2 rem), 단추 사이는 키트의 `space`, 양끝은
   `padding`, 바탕은 `toolbar.background`다. 단추는 띠의 차례로 탭 정지점이고 가운데 띠와 하위 보기 사이에
   있다: 하위 보기에서 `Shift+Tab`이 마지막 단추로 간다.
5. 띠의 단추를 그린 뒤에 그 탭이 닫히거나 층이 떠서 `set_subview`가 거절하면 그 누름은 아무 일도 하지 않는다.
   알릴 것이 없다. 층은 아래의 누름을 막으므로 보통은 닿지 않는다.
6. `activate_panel`로 가운데의 패널이 활성이 되어 그리지 않게 된 문서 탭에 포커스가 있었고 `focus`가 거짓이면,
   포커스는 그 탭에 남지 않고 가운데 영역으로 간다(46.4의 "더 이상 그리지 않는 보기에 포커스를 남기지 않는다",
   키트 `restore_hidden_focus`). 55.6의 3의 "포커스는 그대로다"를 그려지는 곳에 있는 포커스로 읽었다.
7. 배치 상태의 `active_panel`인 가운데의 패널을 문서 탭이 활성일 때 `activate_panel`하면 그 패널 항목이 활성이
   되고 이력의 끝으로 가지만 배치 상태는 바뀌지 않으므로 `LayoutChanged`가 없다(55.6의 2의 "바뀌었으면").
8. 다른 영역의 `activate_panel`에서 그 영역의 띠는 사건 없이 고른다(키트 `TabBar::set_selected`). 그래서
   `LayoutChanged`는 `activate_panel`의 것 하나다.
9. 대화 상자의 층은 등록한 쪽의 보기에서 아무것도 듣지 않는다(구독이 없다). 대화 상자 안의 `enter`, `space`,
   `escape`는 셸이 받지 않고 번진다(55.5의 2).
10. 그린 치수의 기록은 render가 읽은 모양의 `UiMetrics` 그대로이고 그 render의 창 rem(`window.rem_size()`)과
    같다(55.7).

**주도 세션에 묻는 것**은 꾸러미 S3-CGa의 보고에 있다(13.7·12.6절의 이름표 차이, `ux.md` 2.1.1의 하위 보기
문장, 설계 10장의 "참고서의 표", `interfaces.md` 4.4의 키 줄). S3-GS가 묻는 것은 꾸러미 S3-GS의 보고에 있다.

## 4단계 안전 제어 (46·48 확장)

- 셸은 `MakeSafe`를 Ctrl+Shift+F12에 바인딩한다. 주 창과 설정 창 두 문맥이 같은 앱 동작을 쓴다. 편집 키, 수식 없는 디버거 키, Windows 시스템 단축키와 겹치지 않게 골랐다. 등록자는 앱에 동작 처리기 하나를 단다. 모달의 가용성 검사와 별개로 호출한다.
- **전용 키**(FR-UXA-1). `DEDICATED_KEYS`(`ctrl-s`, `ctrl-shift-f12`)는 어떤 글자 칸도 삼키지 않는 키다. 실행 파일은 키트의 입력 보호를 `hbs_ui::install_text_input_keymap_passing(cx, &DEDICATED_KEYS)`로 설치한다. 그래서 한글을 조합하는 동안에도 안전 상태로가 돌고(`ux.md` 2.2, 7.1), Ctrl+S는 원문 보기의 조합을 먼저 확정하고 저장한다(49.5). 그 밖의 셸 키는 조합 중에 막힌다(46.10).
- `Shell::set_connected_bench(Option<u64>, window, cx)`는 호스트에서 받은 세션 세대를 받는다. 연결 중에 상태 표시줄 왼쪽의 고정 단추가 같은 동작을 실행한다. 나머지 항목을 가로로 움직여도 이 단추는 보인다.
- **연결 없이 그리는 안전 단추**(꾸러미 FX-SAFE2, FX-SAFE의 목표 2). `Shell::set_safety_offered(bool, window, cx)`는 연결된 세대가 없어도(`set_connected_bench(None)`) 그 고정 단추를 그릴지다. 등록자는 연결 없이 누르기가 안전 상태로 보낼 것이 있거나 그것을 알 수 없을 때 참을 준다(조립: Station의 마지막 통전 기록부 읽기에 채널이 있음, 또는 그 읽기가 실패함. 실패면 `set_safety_unavailable`의 이유로 꺼진 채 그린다. 꾸러미 FX-SAFE3, `hbstudio.md` 「연결 없이 안전 상태로」). 설정 창의 같은 단추는 등록자가 이 규칙(연결된 세대 또는 offered)으로 그린다. 연결된 세대가 있으면 이 값과 상관없이 그린다. 같은 단추다: 모양과 이유는 `set_safety_unavailable`의 것이고 누르면 `MakeSafe`다. 연결이 아니다: 창 닫기는 벤치 물음 없이 문서 저장 절차로 간다. 단추를 더 그리지 않게 되면 그 단추에 있던 포커스는 상태 표시줄 영역으로 간다(46.4). 처음 부르기 전에는 거짓이다. 시험: `src/shell_tests.rs`의 `the_safety_button_offered_without_a_connection_is_drawn_and_asks`.
- 연결된 세대에서 창 닫기를 요청하면 저장 여부보다 먼저 `안전 상태로 만들고 닫기`와 `취소`를 묻는다. 기본과 Escape는 취소다. 열린 다른 모달이 있으면 닫기를 거절한다. 수락 때만 `BenchCloseRequest`를 발행한다. 요청의 세대는 `session()`으로 읽는다.
- 등록자는 호스트 응답을 받아 모든 채널이 안전하고 세션이 닫혔을 때 같은 요청과 Ok(())를 `finish_bench_close`로 돌려준다. 그때부터 48.6의 문서 저장 확인이 이어진다. 확인 실패는 원인이 있는 Err(OneLine)으로 보낸다. 연결과 창이 유지되고 다음 닫기는 다시 묻는다. 같은 세대에서 재시도한 이전 답이나 다른 세대의 답은 Ok(false)다. 세대가 바뀌면 이전 물음과 걸린 닫기도 취소한다.
- DUT·벤치 선택은 48.4의 FinderItem으로 선언된 항목을 제공한다. 식별자는 목록이 선언한 값이고 표시는 label과 detail이다. 실행 중 선택 가용성은 등록자가 검사한다.

창 닫기의 첫 물음에서 안전과 닫기를 요청한다. 채널이 모두 확인되고 세션이 닫히면 저장 물음으로 간다. 엔진 통로가 사라지거나 닫기에서 확인하지 못한 채널이 있으면 같은 창 닫기 요청에 대해 둘째 물음을 띄운다. 장비·접속점·채널 이름과 마지막 끝 상태, 세션 종료 이유를 보인다. 취소가 초기 선택이자 Escape의 답이다. 명시적으로 닫기를 고르면 문서 저장 절차로 간다. 둘째 물음의 본문은 `마지막 채널 상태를 확인하고 창을 닫을까요?`다. 선택지는 `이 상태로 창 닫기`와 `취소`다. 앞 벤치에서 확인하지 못한 관찰은 새 엔진이나 다른 벤치를 열어도 남는다. 엔진 세대와 벤치 연결 번호로 구분해 채널 끝 상태를 보이고, 과거의 확인에는 `낡음`을 붙인다. 둘째 물음의 수락은 창 닫기만 진행한다.

### 선택 단추의 되살림 (꾸러미 FX-AUTH, 판정 97, FR-UXA-50)

- `Shell::set_context_restored([dut, bench, target], cx)`는 상태 표시줄의 DUT·벤치·대상 단추 가운데 어느 것의 선택이 시작에서 되살린 것인지 받는다(`hbs_workspace.md` 27.8.1의 `Restored`). 그 단추는 `set_context_choices`로 받은 글 뒤에 ` · Restored` / ` · 되살림`(`CONTEXT_RESTORED`, 창의 언어)을 붙여 그린다. 상태 낱말이 아니라 화면 라벨이다. 처음 부르기 전에는 모두 거짓이다. 되살림 표시는 화면 글에 남고, 실행 중 등 고르기를 막는 이유는 단추 툴팁에 보인다.
- `ShellFrame::context_restored`는 받은 셋이고, `ShellFrame::context_shown`은 세 단추가 그린 글(되살림을 붙인 글)이다. 글을 받기 전에는 `None`이다. `context_choices`는 전처럼 받은 글 그대로다.

### 5단계 디버거 키

손 키 표의 판 2에서 디버거 명령의 팔레트 이름에 `디버그: `를 붙인다. 키와 명령 id는 같은 동작을 가리킨다. 상태 표시줄 오른쪽의 DUT·벤치·대상 선택기는 실행 중, 낡은 관찰, 처리 중인 벤치 요청 가운데 적용되는 이유를 현재 선택 옆에 표시한다.

조립이 디버거 키를 설치하면 F5 계속, F6 일시 정지, F9 중단점 전환, F10 Step Over, F11 Step In, Shift-F11 Step Out이 등록한 명령을 부른다. 겹침 층이 열렸거나 해당 명령의 대상이 없으면 실행하지 않는다. F9는 원문 편집기의 실제 줄에 묶인다. 끝난 기록의 탐색은 그 기록의 커서만 움직인다. Shift-F5·Ctrl-Shift-F5의 기존 실행 명령은 유지한다. [손 키 표](../../fixtures/s5/ui/debug.keys)

명령 문맥은 활성 문서 탭과 하위 보기를 담는다. 마지막으로 초점을 받은 내용 영역이 등록 패널을 보이고 있으면 그 패널 id도 담는다. 결과 패널을 보고 걷는 키는 고른 기록에, 그 밖의 실행 디버그 키는 현재 엔진 관찰의 세대에 묶인다.

Ctrl+Shift+R은 Shell 문맥에서 등록된 hbstudio.panel.review 명령을 실행한다. 뒤에 바뀜: Ctrl+Shift+R과 `TEST_FORMAT_KEY`는 id가 아니라 `CommandKey::OpenReview`, `CommandKey::SwitchTestFormat`에 묶인 등록 명령을 실행한다(조립은 `hbstudio.panel.review`와 `hbstudio.test.switch-format`을 묶는다. 「꾸러미 FU-GB: 등록한 쪽이 명령을 묶는 셸 키」, main `af19d08`).

TEST_FORMAT_KEY는 ux 7.1절의 형식 보기 키다. LayoutTextError::text_in과 StateError::text_in은 실패 위치, 판 또는 영역이 있는 배치 오류를 선택한 언어로 돌려준다.

## 7단계 · 한국어를 고르던 기본을 지움 (S7-LANG4, ACC-7.5)

셸의 글은 부르는 쪽이 창의 언어를 준다. 한국어를 고르던 `Region::label()`, `unsaved_confirm_message(title)`, `close_window_message(titles)`와 `ShellError`, `TabError`, `LayoutTextError`의 한국어 `Display`(그래서 `std::error::Error`도)를 지웠다. 남는 것은 `Region::label_in(언어)`, `unsaved_confirm_message_in(언어, title)`, `close_window_message_in(titles, 언어)`, 각 오류의 `text_in(언어)`다. 이 문서의 표가 적은 글은 한국어 판이고 영어 판은 코드의 짝이다. 셸 안에서 그 오류의 글을 쓰던 자리는 모두 불변식이 깨질 때의 `panic!`이었고 `Debug`로 적는다.

## 꾸러미 FX-UI1b (물결 2)

시험은 `tests/fx_ui1b/mod.rs`와 `src/shell_tests.rs`의 `tab_goes_through_the_status_bar_in_its_drawn_order`다.

- **팔레트 줄의 키**(FR-UXA-27, FR-ALL-22, FR-UXB-29). 줄은 명령의 키를 `key_label`의 글로 보인다. 등록자가 `Command::key(keystroke)`로 준 키가 먼저이고, 없으면 셸이 묶은 키(설정 열기, 파일 찾기, 실행 시작·정지·마지막 실행 다시, 문제 보기, 검토의 변경 열기, 테스트 형식 전환, 디버그 여섯, 탭 넷)다. 디버그 명령은 지금 포커스의 문맥으로 묶인 키다(전과 같다). 꺼진 줄에도 키가 보인다. 뒤에 바뀜: 검토의 변경 열기와 테스트 형식 전환의 키는 그 명령이 묶인 `CommandKey`로 찾는다(꾸러미 FU-GB, main `af19d08`).
- **앱 메뉴의 쓸 수 없는 항목**(FR-UXA-18). `Registry::add_command_menu(english, korean, command, callback)`은 명령을 단 메뉴 항목이다. 메뉴를 열 때와 탭이 바뀌거나 닫힐 때 셸은 그 명령의 가용성을 다시 묻고, 쓸 수 없으면 항목을 끄고 이름 오른쪽 키 자리에 보조 글로 `쓸 수 없음({이유})`(`Unavailable ({reason})`)를 보인다. 키는 꺼진 항목을 건너뛴다. `Shell::menu()`는 메뉴 부품이다. 셸 자신의 `저장` 항목도 같다.
- **상태 표시줄의 Tab 차례**(FR-UXA-35). 그린 차례대로 안전 동작, 왼쪽 패널 아이콘, 오류·경고 수, 등록 항목, 줄·열, 벤치 상태, DUT·벤치·대상 고르기, 아래·오른쪽·보조 패널 아이콘이 선다. Tab은 이 가운데 포커스를 받는 항목을 왼쪽에서 오른쪽으로 지난다.
- **벤치 상태의 라벨**(FR-UXA-24, FR-UXB-10의 셸 몫). 벤치 상태 글은 `StatusLabel`이다. 아이콘과 색조는 `set_bench_status_style(BenchStatusStyle { icon, tone })`로 조립이 준다(기본은 `Info`). 글은 전처럼 `set_bench_status`다.
- **안전 단추의 이유**(FX-UI2 요청 4, FR-UXB-5의 남은 몫). `set_safety_unavailable(Option<SharedString>)`: 안전 요청을 보낼 수 없으면 [안전 상태로]를 꺼진 모양과 이유(`Button::unavailable`)로 그린다. 누르면 전처럼 명령이 돌아 FX-UI2의 알림이 뜬다.
- **창 제목**(FR-UXA-40). `APP_NAME = "hbstudio"`. `window_title()`은 제목이 없으면 `hbstudio`, 있으면 `{제목} — hbstudio`이고, 셸은 그 글을 OS 창 제목에도 준다. 앱이 그린 제목줄도 제목이 없으면 `hbstudio`다.

## AI 조작과 셸 (계약 59, ADR 0045)

셸의 표면은 바뀌지 않는다. AI 조작은 조립이 사람의 명령과 같은 길로 한다(`hbstudio.md`의 「AI 조작의 조립」).

- 인자 없는 명령의 조작은 `Shell::run_command(id)`다(46.8: 미룬 실행, 실행 바로 전의 다시 묻기, `UnknownCommand`와 `Unavailable { id, reason }`). 이유는 등록한 쪽의 `available_when`이 준 `OneLine`이고, 조작은 그 두 언어를 그대로 돌려준다.
- 셸의 명령 넷(탭 저장·닫기·다음·이전)과 겹침 층은 조작이 쓰지 않는다: `save_document`는 조립이 그 문서의 저장을 직접 부르고(46.10의 저장), 탭을 옮기는 조작은 없다. 조작 카드는 대화 패널의 기록 안에 그려지는 행이고 셸의 겹침 층이 아니다. 그래서 층이 떠 있는 동안에도 카드는 층과 다투지 않고, 어떤 카드도 "안전 상태로"의 키를 삼키지 못한다(46.6 그대로).
- 무장 대화상자, AI 벤치 실행의 벤치 실행 확인(`hbs_view_bench.md`의 「AI 조작: 벤치 실행 확인」), 닫기 확인 같은 셸의 대화 상자 층(55.5)에 AI 도구가 답하는 길은 없다. 조작이 그 창을 띄울 수는 있어도 답은 사람의 키와 누름뿐이다. 층은 한 번에 하나이므로 다른 층이 떠 있으면 조립은 그 창을 띄우지 못하고, 그 조작은 사람의 명령처럼 그 이유로 쓸 수 없다.

## 꾸러미 FU-GB: 등록한 쪽이 명령을 묶는 셸 키

셸은 등록한 쪽의 명령 id를 글자로 갖지 않는다(`docs/architecture/overview.md`: 셸은 특정 패널이나 도메인 타입을 모른다). 전에는 `ctrl-shift-r`과 `TEST_FORMAT_KEY`가 조립의 id `hbstudio.panel.review`, `hbstudio.test.switch-format`을 돌렸다(머리의 글). 이제 그 둘은 등록한 쪽이 묶은 명령을 돌린다. 키와 그 묶음(`KEYMAP`, `install_debug_keymap`)은 셸의 것이고, 명령과 그 id는 등록한 쪽의 것이다. 키, 팔레트, 사람이 보는 글의 바이트는 그대로다.

```rust
pub enum CommandKey { OpenReview, SwitchTestFormat }        // + Clone, Copy, Debug, PartialEq, Eq, Hash
impl Command {
    pub fn bound_to(self, key: CommandKey) -> Command;       // 만들 때 아무것도 부르지 않는다
}
pub enum RegistrationError { /* 전과 같음 */ DuplicateKey(SharedString) }
```

- **키.** `OpenReview`는 `KEYMAP`의 `ctrl-shift-r`(`ShellAction::OpenReview`), `SwitchTestFormat`은 `install_debug_keymap`이 묶는 `TEST_FORMAT_KEY`다. 그 키는 묶인 등록 명령을 `run_command`처럼 돌린다(46.8: 미룬 실행, 실행 바로 전의 가용성. 48.5, 48.10의 키와 같다). 겹침 층이 떠 있거나 그 명령을 쓸 수 없으면 아무것도 하지 않는다. 묶인 명령이 없으면 그 키는 아무것도 하지 않는다(등록되지 않은 id의 키와 같다).
- **팔레트 줄의 키.** 묶인 명령의 줄은 그 키를, 팔레트를 연 자리에서 묶인 대로 보인다(FX-UI1b의 「팔레트 줄의 키」). `Command::key`로 준 키가 있으면 그것이 먼저다. 셸이 id를 정한 키(`SETTINGS_OPEN`, `FILE_FINDER`, `RUN_START`, `RUN_STOP`, `RUN_RERUN`, `PROBLEMS_SHOW`, `DEBUG_COMMANDS`)는 전처럼 id로 찾는다.
- **등록.** `Registry::add_command`은 전의 검사(`EmptyName`, `InvalidTitle`, `DuplicateId`) 뒤에, 이미 등록한 명령이 묶인 키에 또 묶인 명령을 `DuplicateKey(그 명령의 id)`로 거절한다. 한 키는 명령 하나를 돌린다. 글은 `shell key already bound to another command: {id}` / `셸 키가 이미 다른 명령에 묶임: {id}`(`text_in`)이고 `Display`는 영어 판이다.
- **조립.** 조립은 `hbstudio.panel.review`(`검토: 변경 열기`)를 `CommandKey::OpenReview`에, `hbstudio.test.switch-format`(`테스트 형식 전환`)을 `CommandKey::SwitchTestFormat`에 묶는다(`hbstudio.md`의 「꾸러미 FU-GB」).
- **시험.** `tests/fu_gb/mod.rs`(아무 id의 명령이 묶인 키로 한 번 돌고 옛 id의 묶지 않은 명령은 돌지 않음, 쓸 수 없을 때와 팔레트가 떠 있을 때 아무것도 하지 않음, 묶인 명령이 없으면 아무것도 하지 않음, 팔레트 줄의 키, 둘째 묶음의 거절과 그 글). `src/shell_palette.rs`의 `a_command_bound_to_a_shell_key_shows_that_key`(묶음이 id보다 먼저, 키가 묶이지 않은 문맥에서는 없음). `tests/surface/mod.rs`의 `every_error_has_its_own_message`에 `DuplicateKey`를 더했다. 뒤에 바뀜(꾸러미 KEY-G1, main `ac3e79c`): `tests/fu_gb/`와 `a_command_bound_to_a_shell_key_shows_that_key`는 지워졌고, 명령의 키와 화면이 보이는 키의 시험은 `tests/key_c/mod.rs`다(이 문서의 KEY-C 절).
- **확인 방법.** `crates/hbs_shell/src`에 `hbstudio.`로 시작하는 글자가 없다: 그 폴더를 `hbstudio\.`로 찾으면 맞는 줄이 없다(꾸러미 FU-GB 보고).

상태 표시줄은 UI 14 기준 양끝 여백 6 DIP와 패널 전환 단추의 좌우 여백 7 DIP를 쓴다. 아래·오른쪽 패널 전환 단추는 같은 무리에 있고 사이에 구분선이 없다. 벤치 상태는 `StatusLabel::status_bar()`의 아이콘과 보조 단계 글로 표시한다.

## 소유자 리뷰의 패널 머리와 편집기 도구 줄

- **패널 머리(J11).** 셸은 한 줄에 흐린 보조 단계 제목(영어는 대문자), 본문 단계 부제, 오른쪽 도구와 더 보기(…)를 그린다. UI 14일 때 머리 왼쪽 10 DIP, 오른쪽 6 DIP, 제목과 부제 사이 6 DIP이며 확대 비율을 따른다. 더 보기 단추는 패널 오른끝에 남고, 폭이 부족하면 제목·부제가 먼저 줄어든다. 그래도 도구 묶음이 길면 그 묶음만 가로로 스크롤한다. 처음 넘치거나 넘치는 폭이 달라지면 뒤의 상태를 먼저 보여 주며 앞의 동작으로 스크롤할 수 있다. 조립은 `Panel::header(make)`로 본문을 만든 직후 같은 창에서 머리 내용을 만든다. `PanelHeader::default().subtitle(view).tools(view)`의 두 인자는 각각 `Into<gpui::AnyView>`다. 소유 뷰가 자기 모델의 변경을 따라 다시 그리므로 셸이 다른 패널의 상태를 조회할 필요가 없다. 가운데 등록 패널은 머리를 등록하면 탭 띠 아래에 이를 표시한다.
- **더 보기(J10·J11).** `PanelHeader::more(move |cx: &gpui::App| -> Vec<PanelMenuItem> { … })`는 메뉴를 열 때마다 현재 상태에 맞는 행을 준비한다. `PanelMenuItem::new(entry, move |child, window, cx| { … })`는 키트의 `MenuEntry`와 실행 동작을 묶는다. 하위 항목을 고르면 `child`에 해당 번호가 온다. `Panel::header_menu(group)`를 등록한 패널에는 같은 창 메뉴의 해당 묶음이 이어진다. `Panel::header_menu_commands(group, ids)`는 같은 창 메뉴의 명령 중 지정한 ID만 지정 순서로 보여 주고 원래 가용성과 실행 경로를 사용한다. 벤치는 설정·파일 선택·벤치 쪽·사전 점검·연결 닫기·무장 유지·무인 허가·통전 기록부 다시 읽기의 여덟 명령을 이 방법으로 제공한다. 셸이 끝에 ‘패널 닫기’(Close panel)를 붙인다. 이를 누르면 메뉴가 속한 영역이 닫힌다. 키보드로도 같은 메뉴를 열고 항목을 실행할 수 있다.
- **문서 도구 줄(J14).** 조립은 `DocumentTab::editor_toolbar(content, run_command)`에 문서의 `AnyView`로 바꿀 수 있는 콘텐츠와 실행 명령을 넘긴다. 실행이 없는 DUT·벤치 폼에는 `None`을 넘겨 실행 단추 없이 같은 줄의 경로와 보기 고르기를 쓴다. 왼쪽 빵부스러기·진단 수·팩 상태와 신선도는 문서 쪽 소유다. 팩은 진단 수 무리와 한 항목 간격을 두고 `Pack` 아이콘을 쓴다. 길이가 부족하면 팩 이름부터 줄인다. 폴더·파일 마디의 앞 글자와 말줄임표, 현재 범위와 미검증 등 고정 상태 낱말이 한 줄에 남는다. 셸은 같은 줄 오른쪽에 하위 보기 고르기와 ▷를 배치한다. 문서 안에서 하위 보기를 바꿔도 콘텐츠가 유지된다. `.hbt` 탭의 ▷는 F4와 같은 `RUN_START`이며 팔레트와 같은 가용성 검사를 거친다. 꺼진 이유는 단추의 툴팁으로 읽는다.
- **처음 켤 때와 복원(J26).** 저장 배치가 없을 때 조립의 처음 선택은 왼쪽 Project, 오른쪽 Command, 아래 Run and debug다. UI 설정이 14일 때 좌우 선호 폭은 각각 270·290px, 아래 선호 높이는 250px다. 저장 배치에서는 기존 열림·닫힘과 선호 크기, 유효한 활성 패널을 사용한다. 없어졌거나 그 영역에 올 수 없는 패널 ID는 그 영역의 첫 등록으로 바꾼다.

### 화면 확대와 View 메뉴 (ADR 0054)

`ZOOM_IN`, `ZOOM_OUT`, `RESET_ZOOM`은 View 메뉴와 명령 팔레트에 등록되는 셸 명령 ID다. 주 단축키는 각각 `Ctrl+=`, `Ctrl+-`, `Ctrl+0`이고 `Ctrl+Shift+=`도 확대한다. 셸의 기존 명령 검사와 미룬 실행을 거친다. 설정 창에서도 같은 키로 두 창의 크기를 함께 바꾼다. 설정 모델이 두 글꼴을 함께 1px씩 바꾸거나 두 설정을 함께 초기화한다. 수정할 수 없는 파일과 잘못된 모양 설정, 어느 한 글꼴의 범위를 넘는 변경은 꺼진 행의 오른쪽 이유 칸에 나타난다.

View 메뉴에는 문서·패널 보기와 진단 이동 다음에 확대·축소·원래 크기가 온다. 다섯 영역 열기·닫기는 계속 명령 팔레트에서 실행할 수 있다. Help 메뉴는 키보드 단축키와 프로그램 정보를 제공한다.

## 꾸러미 BB3-FIX-UI: 상태 표시줄의 막대 (BB3-UI F1)

- 상태 표시줄의 항목이 줄보다 넓어 가로로 넘기면 키트의 가로 막대가 항목의 줄 위(아래 끝)에 보인다(`ux.md` 4절, J57). 줄이 들면 그리지 않는다. 포커스가 든 항목이 보이게 넘기는 규칙과 왼쪽의 고정 [안전 상태로]는 그대로다. 패널 머리 도구의 막대(`registry.rs`)와 같은 부품이다. 시험: `src/shell_tests.rs`의 `region_keys_recover_hidden_focus_and_reveal_status_items`(넘긴 줄에서 막대의 내용 폭이 보이는 폭보다 넓고 자리가 0보다 크며 트랙이 줄 안에 있다).

## 계약 변경 KEY-C: 유효 표의 등록, 동작 id, 명령 키, 대기 표시 (ADR 0064, 0065)

셸의 「키맵은 고정이다」(접점 4.4)가 바뀐다: 셸의 상수 표는 **기본 표의 선언**이고, 등록되는 것은 조립이 준 유효 표다([hbs_keymap.md](hbs_keymap.md) 9절). 셸은 여전히 등록한 쪽의 명령 id를 글자로 갖지 않는다: 명령 키의 id는 유효 표에서 온다. 셸은 `hbs_keymap`(순수)에 의존할 수 있다(`tools/policy/layers.json`).

- **상태.** 계약(KEY-C). 구현은 KEY-G1. **구현됨(KEY-G1).** 이름: 명령 키의 gpui 동작은 `RunCommand { id }`(셸이 그 id에 키의 동작을 따로 정한 것은 그 동작: 탭 넷, `shell.finder.file`, 확대 셋), 선언은 `action_decls()`와 `default_decls(open_review, switch_test_format)`(`ctrl-shift-r`과 `TEST_FORMAT_KEY`가 돌릴 등록한 쪽의 id를 받는다), 묶음 짓기는 `key_binding(id, keys, predicate, cx)`, 문맥 술어는 `context_predicate`, 등록된 표는 `Shell::set_key_table(KeyTable { table, catalog, titles }, cx)`(보이는 키를 그때 한 번 계산), 대기 표시는 `KeyWait`(`Shell::key_wait`)다. 패널 아이콘의 키는 `Panel::dock_icon(icon, key_of)`의 동작 id로 보인다.

1. **셸의 동작 id**(`hbs_keymap.md` 12.1절). 명령이 아닌 셸 동작: `NextRegion` → `shell.region.next`, `PreviousRegion` → `shell.region.previous`, `OpenMenu` → `shell.menu.toggle`, `TogglePalette` → `shell.palette.toggle`, `MakeSafe` → `shell.safety.make_safe`(잠긴 묶음, 정책 `키 없음`). 명령을 돌리는 동작(`SaveTab`, `CloseTab`, `NextTab`, `PreviousTab`, `ToggleFileFinder`, `OpenSettings`, `RunStart`, `RunStop`, `RunRerun`, `ShowProblems`, 디버그 여섯, 확대 셋)의 id는 그 명령의 id다(`shell.tab.save`, `shell.finder.file`, `shell.run.start`, `shell.debug.continue`, `shell.zoom.in` 같은 것). `OpenReview`와 `SwitchTestFormat`의 키는 등록한 쪽의 명령(`hbstudio.panel.review`, `hbstudio.test.switch-format`)의 묶음이 된다.
2. **기본 표의 선언.** `KEYMAP`(잠긴 `ctrl-shift-f12`는 기본 표가 아니라 잠긴 묶음이다), `ZOOM_KEYS`, `TEST_FORMAT_KEY`, `DEBUG_COMMANDS`는 셸의 기본 묶음의 선언으로 남는다. 셸은 이 선언을 `hbs_keymap`의 선언(`ActionDecl`은 명령이 아닌 다섯, `DefaultDecl`은 모든 셸 키)으로 내는 함수를 둔다. 손 사본, `ux.md` 7.1, 참고서와 견주는 지금의 시험은 기본 표의 시험으로 그대로다.
3. **묶음을 짓기.** 셸은 셸의 id와 **모든 명령 id**의 gpui 묶음을 짓는 함수를 둔다(id, 키 글자, gpui 문맥 술어 → `Option<KeyBinding>`). 명령 id의 묶음은 데이터가 있는 셸의 gpui 동작 하나(`RunCommand { id }` 같은 것)이고, 그 처리는 지금의 명령 키(`command_key`)다: 미룬 실행, 실행 바로 전의 가용성, 겹침 층이 떠 있으면 아무 일도 없음, 등록되지 않은 id나 쓸 수 없는 명령이면 아무 일도 없음(46.8, 48.5, 55.3). 셸이 그 id에 키의 동작을 따로 정한 것은 그 동작이다: `shell.finder.file`(떠 있으면 닫음), `shell.palette.toggle`(떠 있으면 닫음). `shell.run.rerun`의 키도 이 길이고, 대상이 벤치이면 실행 패널이 벤치 다시 실행 확인을 연다([hbs_view_run.md](hbs_view_run.md)의 「계약 변경 KEY-C」, 판정 J133). 잠긴 동작은 앱 전체의 처리기로 간다(지금 그대로, 「4단계 안전 제어」).
4. **명령 키의 일반화.** `CommandKey`, `Command::bound_to`, `Command::key`, `RegistrationError::DuplicateKey`를 없앤다(꾸러미 FU-GB의 표면). 아무 명령이든 유효 표의 묶음이 돌린다. 한 키에 둘째 명령을 묶는 것은 등록 오류가 아니라 유효 표의 충돌(`hbs_keymap.md` 10절)이다.
5. **보이는 키.** 조립이 `Shell::set_key_table(Arc<EffectiveTable>, …)`로 등록된 표(적용에 성공한 유효 표)를 준다(이름은 KEY-G1이 정한다). 적용이 거절된 표는 주지 않는다. 팔레트 줄, 메뉴의 오른쪽 칸, 패널 아이콘의 툴팁, 안전 단추의 키 글은 그 표의 보이는 키(9.3절: 그 동작을 실제로 돌리는 키, 사용자 것이 먼저, `shows_key_of`)를 `key_label`로 보인다. 셸은 상수 표를 직접 읽지 않는다. 키가 없어진 동작의 칸은 빈다.
6. **대기 표시.** 상태 표시줄의 항목 하나다. 셸은 창의 대기 키를 gpui에서 읽고(`Context::observe_pending_input`, `Window::pending_input_keystrokes`) `hbs_keymap::continuations`로 아직 맞을 수 있는 묶음을 구한다. 글은 `다음 키 대기: {키}`, 툴팁은 줄마다 `{키} · {동작의 제목} · {문맥}`과, 접두부 자체에 묶음이 있으면 `대기 1초 뒤 {동작의 제목}`이다. 다음 키가 어느 묶음도 잇지 않으면 다음 키 입력까지 `묶인 동작 없음: {키}`다. 남은 시간을 세지 않고 다시 그리는 타이머가 없다. 숨기는 설정이 없다(`ux.md` 3절의 「키의 낱말」, 7.1절).
7. **예약 키와 전용 키.** `DEDICATED_KEYS`는 없어진다: 조합 중에도 도는 키는 유효 표에서 온다(`hbs_keymap.md` 9.6절). `RESERVED_KEYS`의 수식 없는 F5, F6, F9, F10, F11은 디버그 동작의 기본 키다. 사람은 그 묶음을 없애거나 다른 기능 키를 더할 수 있다.
8. **4.4의 보장**(`interfaces.md`)에서 「고정 키맵·예약 키」의 줄은 「기본 표의 선언과 유효 표의 등록」이 된다. 셸이 특정 패널이나 도메인 타입을 모른다는 것은 그대로다.
9. **시험**(KEY-G1): 사용자 파일이 없을 때 등록된 묶음이 지금의 묶음과 새 chord와 같다. `bind` 행의 키가 그 명령을 팔레트와 같은 길로 한 번 돌리고, 쓸 수 없을 때와 층이 떠 있을 때 아무 일도 없다. `unbind`한 기본 키는 돌지 않고 팔레트·메뉴의 칸이 빈다. 대기 표시(gpui의 `simulate_keystrokes`와 `advance_clock`, sleep 없음). 표시용 키 글자가 묶음과 따로 남지 않는다(`Command::key`가 없다).

## 꾸러미 CSVD-G: 탭의 표시

- `pub fn set_tab_mark(&mut self, id: &TabId, mark: Option<SharedString>, cx) -> Result<(), TabError>`는 문서 탭의 제목 뒤 표시를 정하거나(`<제목> · <표시>`) 없앤다(`None`). 등록자가 준다(조립: CSV 초안의 `초안(변환 안 된 줄 <n>)`). 제목, 툴팁 첫 줄, `tabs()`와 `TabInfo`는 제목 그대로다. 열리지 않은 id는 `UnknownTab`, 비었거나 공백뿐이거나 줄바꿈이 든 표시는 `InvalidTitle`이고 아무것도 바꾸지 않는다.
- `pub fn tab_mark(&self, id: &TabId) -> Option<SharedString>`는 그 표시다.
- 시험: `hbstudio`의 `csvd_g::a_draft_is_marked_shown_refused_to_run_and_converted_again`(수가 따라감, 언어가 바뀌면 다시 지음, 마지막 자리가 없어지면 사라짐).

## 꾸러미 UXR-VIS: 머리, 상태 표시줄, 창 단추

원천은 조율 가지 `packages/UXR/A-layout.md`의 L2, L3, L11, L17, L19, L20이다.

- **높이.** 제목 표시줄은 키트의 `Height::Wide`(UI 14에서 32 DIP), 상태 표시줄은 `Height::Control`(24), 메뉴 막대의 머리는 버튼 높이다(`layout.rs`의 `TITLE`, `STATUS`).
- **패널 머리(L2, L11, L20).** 제목은 영역의 시작선(`UiMetrics::start_line`)에 서고, 부제는 Tight 뒤다. 제목은 보조 크기의 굵은 대문자이되 글 색(`text`)이고 부제는 흐린 색이라, 대문자가 없는 한국어에서도 제목이 부제보다 약하지 않다. 도구 칸은 가로로 스크롤하지 않는다: `PanelHeader::tools`의 뷰는 키트의 `header_tools()`로 들지 않는 컨트롤을 통째로 숨기고, 소유자가 그 동작을 더 보기에 둔다. `HeaderTools`의 스크롤 손잡이와 막대는 없어졌다.
- **편집기 도구 줄(L2).** 하위 보기 띠의 왼쪽 안쪽 여백은 시작선이라 경로가 탭 글 아래에 선다. 높이는 `header_height`.
- **상태 표시줄(L11, L19).** 이웃 항목은 Hair로 붙고, 아래 패널 무리와 오른쪽(오른쪽 패널이 없으면 보조) 패널 무리 사이에 무리 구분선과 틈을 둔다. DUT·벤치·대상 고르기는 `Button::shrink_label()`로 이름을 먼저 줄이고(전체 이름은 툴팁) 그래도 넘칠 때만 줄이 스크롤한다. 「안전 상태로」는 그대로 첫 자리, 스크롤 밖이다.
- **창 단추(L17).** 폭 40 DIP(UI 14), 그림은 작은 아이콘 단계다. 닫기는 포인터가 올라가면 `error` 색 바탕과 대비 색 그림이다. 선택자 `shell-window-control-{0..2}`. 시험: `src/shell_tests.rs`의 `the_close_button_shows_the_pointer_in_the_error_colour`.
- **리터럴 검사.** `lib.rs`의 단위 시험 `dimension_literals`가 셸의 소스에 키트의 `source_check`를 돌린다. 예외는 창 단추 폭과 상태 표시줄 스크롤의 반올림 허용치다.
- 시험: `src/shell_tests.rs`의 `panel_headers_and_status_switches_keep_their_mock_spacing_at_each_zoom`(제목 12, 부제 4, 무리 사이 11), `zoomed_toolbar_keeps_the_status_and_more_inside_its_own_dock`(UI 18에서 동작이 숨은 둘째 줄로 가고 상태는 머리 시작에 남음, 숨은 동작은 눌리지 않음).

## 꾸러미 UXR-RUN: F5의 동작, 키의 길, 꺼진 명령의 키 알림 (계약 변경 UXR-C2)

- **F5의 동작.** `DEBUG_START_OR_CONTINUE`(`hbstudio.debug.start_or_continue`)는 명령이 아닌 동작이다(`hbs_keymap.md` 12.1). `action_decls`가 `Shell` 문맥, 정책 `확인이 뒤따름`으로 선언하고, `default_decls`는 `DEBUG_COMMANDS` 첫 줄의 키 `f5`를 이 동작에 묶는다(`디버그: 계속`은 자기 키가 없고 F5를 보인다). 제목은 `디버그 시작 또는 계속` / `Start or continue debugging`(`SHELL_ACTION_TITLES`).
- **키의 길.** `Registry::add_key_route(id, route)`: 명령이 아닌 키 동작 `id`의 키가 눌린 때, 셸은 `route(그때의 문맥, cx)`가 고른 등록한 쪽의 명령을 명령의 길로 돌린다(그 직전의 가용성, 겹침 층이 떠 있으면 아무 일도 없음). 그 동작은 팔레트와 메뉴에 줄이 없다. 빈 id는 `EmptyName`, 같은 id의 두 번째 길이나 명령의 id는 `DuplicateId`다. 길이 없는 동작 id는 등록되지 않은 명령처럼 아무 일도 하지 않는다.
- **꺼진 명령의 키.** 명령의 키(`RunCommand`)가 지금 쓸 수 없는 명령에 닿으면 명령을 돌리지 않고 `ShellNotice::KeyRefused { titles, error }`를 낸다(`ux.md` 2.1.2절 「쓸 수 없는 명령의 키는 이유를 알린다」): 명령의 두 언어 제목과 이유를 실은 거부다. 조립이 `{명령의 제목}: 쓸 수 없음({이유})`로 알린다. 등록되지 않은 명령의 키는 그대로 아무 일도 하지 않는다. 탭 키(`SaveTab` 같은 셸의 동작)는 이 꾸러미에서 바꾸지 않았다.
- **더 보기의 명령**(수정 회차 1). `PanelHeader::more_commands(&[(제목, id)])`: 패널의 더 보기가 자기 항목 뒤에 등록된 명령을 든다. 메뉴가 열릴 때 셸이 팔레트와 같은 판단으로 묻고, 쓸 수 없으면 `쓸 수 없음(이유)`로 꺼진다(메뉴는 셸이 고치는 동안 지어지므로 등록한 쪽은 셸에 물을 수 없다). 고르면 명령의 길로 돌고, 거부는 키의 거부와 같은 알림이다.
- **읽기.** `Shell::command_context()`는 명령의 가용성을 묻는 그때의 문맥이고, `Shell::command_refusal(id, lang, cx)`는 팔레트의 그 줄과 같은 이유(쓸 수 있으면 `None`)다. 조립이 키 알림의 다음 동작과 실행 패널 머리의 시작 입구의 꺼진 이유에 쓴다.

## 꾸러미 UXR-TEST: 팔레트의 두 언어와 차례 (계약 변경 UXR-C2, ADR 0071의 결정 6, `ux.md` 2.1.2)

- `PaletteRow::other_title`: 두 제목을 가진 명령(`Command::titles`, 셸의 넷)은 창 언어가 아닌 제목도 맞춰 본다. 명령의 등급은 두 제목의 등급 가운데 좋은 쪽이다.
- 차례: 등급(머리, 낱말 머리, 부분, 흩어짐), 그 등급을 준 제목이 창 언어의 것인 줄 먼저, 첫 일치가 시작하는 자리(스칼라 수), 등록 순서. 연속해서 맞는 줄이 있으면 흩어져 맞는 줄은 빠진다(그대로). 전에는 연속해서 맞는 줄을 등록 순서로 보였다.
- 창 언어의 제목이 맞으면 그 제목에 일치를 표시한다. 다른 언어의 제목에만 맞은 줄은 `{창 언어의 제목} · {다른 제목}`을 이름으로 보이고 일치는 다른 제목 쪽에 표시한다. 키트의 고르기 항목(`PickerItem`)에 보조 글의 일치 자리가 없어 이름 한 줄에 잇는다(보조 글의 꼴은 소유자 확인).
- 시험: `shell_palette.rs`의 `a_query_finds_a_command_by_either_languages_title_in_the_contracts_order`, `contiguous_matches_are_ordered_by_grade_and_scattered_matches_fill_an_empty_search`, `fixtures/palette.rs`의 고친 사례, `tests/fixture`의 독립 계산.

## 꾸러미 UXR-RUN2: 상태 표시줄의 문서 묶음 (계약 변경 UXR-C2, ADR 0071의 결정 7, `ux.md` 1 「문서 묶음」)

- 상태 표시줄의 칸 차례에 `Slot::DocumentFacts`가 진단 수 넷 뒤, 가변 빈칸 앞에 선다: 진단 수와 함께 한 무리(`ux.md` 1절: 진단 수가 그 묶음의 첫 칸, 그 뒤 가변 빈칸 앞에 검사 상태, 팩 상태, 중단점 알림).
- `Shell::set_document_facts(Option<AnyView>, cx)`: 조립이 활성 문서의 사실 뷰(`hbs_view_source.md`의 「꾸러미 UXR-RUN2」의 `status_facts`)를 준다. 셸은 놓기만 하고, 문서 탭이 활성일 때만 그린다. 같은 뷰를 다시 주면 아무것도 바뀌지 않는다. 칸은 줄어들 수 있으나 그 내용의 최소 너비(이름의 첫 글자와 말줄임표, 상태 낱말과 아이콘의 온전한 너비) 아래로 줄지 않는다: 더 좁으면 상태 표시줄이 가로로 넘긴다(지금처럼).
- 시험: `shell_tests.rs`의 `the_document_facts_stand_after_the_counts_before_the_gap`.

## 꾸러미 UXR-NAV: 찾기의 자리 (계약 변경 UXR-C2, `ux.md` 2.1.2 「`이름:줄`」, 4.9 「줄로 가기」)

- `Shell::open_finder_with(spec, query: FinderQuery, window, cx)`. `open_finder`는 `FinderQuery::Names`다.
  - `Names`: 지금까지의 찾기(48.4).
  - `NamesAt`: 검색어가 `이름:줄`이나 `이름:줄:칸`(끝의 `:` 뒤가 1 이상의 십진수, ASCII 숫자만, `u32`에 듦)이면 앞부분만으로 거르고 줄과 칸을 고른 항목과 함께 낸다. 그 밖이면 검색어 전체가 이름이다(`split_position`). 조립의 파일 찾기가 쓴다.
  - `Lines(Arc<[u32]>)`: 줄로 가기. 줄마다의 스칼라 수를 받는다. 검색어가 `{줄}`이나 `{줄}:{칸}`이고(`line_query`) 글에 그 자리가 있으면(`position_in`: 그 줄이 있고 칸이 줄의 스칼라 수 + 1 이하) 고를 수 있는 한 줄(`{n}줄, {c}칸` / `Ln {n}, Col {c}`, 칸이 없으면 `{n}줄`), 아니면 고를 수 없는 한 줄(검색어, 이유 `가려는 자리가 글에 없음` / `Navigation target missing from the document`). 빈 검색어는 줄이 없다(빈 문구). 가까운 자리로 깎지 않는다. 사양의 항목은 읽지 않는다.
- 사건 `FinderEvent::ConfirmedAt { finder, item, at: FinderPosition { line, column } }`: 자리가 있는 고르기. 자리가 없으면 지금처럼 `Confirmed`다.
- 시험: `tests/finder/mod.rs`의 「package UXR-NAV」 세 시험.

## 꾸러미 UXR-WORK: 패널 옮기기, 영역 최대화, 배치 상태 판 2 (ADR 0071의 결정 5, `ux.md` 1 「패널 옮기기와 영역 최대화」)

ADR 0071 「결과」의 「안고 가는 것」의 배치 상태의 꼴이 이 절이다. 위 「창 배치 상태 값 — 판 1」과 48.11의 글은 판 2로 읽는다: 판 2는 판 1에 `places` 하나를 더한 것이고, 그 밖의 멤버와 규칙은 그대로다.

- **판 2.** `STATE_VERSION`은 2다. `LayoutState::places: Vec<PanelPlace>`(`PanelPlace { panel: String, region: Region }`)는 사람이 자기 등록 영역 밖으로 옮긴 패널마다 하나다. 자리가 없는 패널은 자기 영역에 있다. `validate`는 빈 id, 두 번 든 패널, 왼쪽·오른쪽·아래(`Region::MOVABLE`) 밖의 영역을 `StateError::PanelPlace(id)`로 거절한다(`패널 {id}의 자리 오류` / `Invalid place of panel {id}`). 거절된 값은 지금처럼 `RejectedState`이고 창은 기본 배치다.
- **판 2의 글.** `layout_to_text`는 `regions` 뒤에 `places`를 늘 쓴다(옮긴 패널이 없으면 `[]`): 자리마다 `{"panel":…,"region":…}`이고 영역은 `left`, `center`, `right`, `bottom`, `auxiliary` 가운데 하나다. `layout_from_text`는 `version`이 수 `2`가 아니면 `Version { found }`다: **판 1의 글도 다른 판**이고 옮겨 읽지 않는다. 판 1의 글은 UI 상태 파일 판 1 안에만 있었고, 그 파일은 작업공간이 통째로 받지 않는다(`hbs_workspace.md`의 「꾸러미 UXR-WORK」). 손으로 쓴 예는 fixture `layout_text_v2()`(자료 파일 `layout_text_v2.json`)다.
- **자리 고르기.** `Shell::new`는 등록 영역이 왼쪽·오른쪽·아래인 패널을 `places`가 가리키는 영역에 둔다. 그 밖은 지금처럼 자기 영역이나 옛 자리(`Panel::formerly_in`)다. 셸은 시작할 때 이번 실행에 없는 패널의 자리를 버린다(`ux.md` 1: 자리가 없는 패널은 처음 자리).
- **옮기기.** `Shell::move_panel(id, to, window, cx) -> Result<(), ShellError>`. 패널은 `to`의 마지막 패널로 서고 보이며, 떠난 영역은 그 패널 전에 보이던 패널(없으면 첫 패널)을 보이거나 남은 패널이 없으면 닫힌다. 포커스가 그 패널의 보기 안에 있었으면 그대로 있고, 떠난 영역 자체에 있었으면 새 영역으로 간다. 상태 표시줄의 칸은 새로 지어지고 그 패널의 아이콘은 새 영역의 무리에 선다. `LayoutChanged` 하나가 난다. 최대화가 풀린다. 거절(아무것도 바뀌지 않음): 없는 id `UnknownPanel`, 겹침 층 `OverlayOpen`, 가운데·보조의 패널이나 옮길 수 없는 영역 `PanelNotMovable(id)`(`옮길 수 없는 패널: {id}`), 이미 있는 영역 `Unavailable { id: 그 옮기기 명령의 id, reason: 이미 이 영역에 있음 }`. `Shell::panel_region(id)`는 패널이 지금 있는 영역이다.
- **더 보기.** 옮길 수 있는 패널의 더 보기는 자기 항목, 메뉴 묶음 뒤, `패널 닫기` 앞에 `왼쪽으로 옮기기` / `Move to the left`, `오른쪽으로 옮기기` / `Move to the right`, `아래로 옮기기` / `Move to the bottom`을 든다. 패널이 있는 영역의 항목은 `쓸 수 없음(이미 이 영역에 있음)`으로 꺼진다. 더 보기의 사건은 이제 패널의 자리가 아니라 id로 패널을 찾는다.
- **영역 최대화.** 셸은 최대화한 영역 하나를 갖는다(`Shell::maximized_area()`). 배치 상태에 들지 않고 `LayoutChanged`도 없다: 다시 띄운 창은 보통 배치다. 최대화한 영역은 제목 표시줄과 상태 표시줄 사이 전부를 차지하고 다른 영역과 분할선은 그려지지 않는다. 그 영역들의 `Visibility`는 새 값 `BehindMaximized`다(공간 부족이 아니다: 상태 표시줄의 칸에 `공간 부족`이 붙지 않는다). 최대화한 영역의 머리(가운데는 띠의 끝)에 켜진 모양의 단추(`shell-maximized-button`, 제목은 그 명령의 제목)가 있어 누르면 되돌린다. 다른 영역의 패널을 보이는 `activate_panel`, 상태 표시줄의 그 패널 아이콘(최대화 뒤에 가려진 패널은 닫히지 않고 보인다), 최대화한 영역을 닫는 `set_open`, `move_panel`이 최대화를 푼다.
- **포커스가 있는 영역.** 셸은 마지막으로 포커스를 받은 영역을 따로 기억한다. 포커스가 제목 표시줄이나 상태 표시줄로 가면 비고, 겹침 층은 그대로 둔다. 최대화와 옮기기는 이것으로 판단한다.
- **명령.** `WORKBENCH_COMMANDS`(`AREA_MAXIMIZE` `hbstudio.area.maximize`, `PANEL_MOVE_LEFT`·`PANEL_MOVE_RIGHT`·`PANEL_MOVE_BOTTOM` `hbstudio.panel.move_*`, 제목은 `hbs_keymap.md` 12.5절)는 셸의 명령 넷(`SHELL_COMMANDS`)과 달리 등록한 쪽이 등록한다: 셸이 그 명령들을 자기 줄로 더하면 팔레트의 사례(fixture `palette_cases`)가 바뀐다. 가용성은 `workbench_availability(id, &CommandContext) -> Option<Availability>`(다른 id는 `None`), 실행은 `Shell::run_workbench_command(id, window, cx)`(그때 다시 묻고, 쓸 수 없으면 `Unavailable`, 모르는 id는 `UnknownCommand`)다. 이유: 옮길 패널이 없으면 `옮길 패널에 포커스 없음`, 같은 영역이면 `이미 이 영역에 있음`, 최대화한 영역이 없고 포커스가 있는 영역도 없으면 `최대화할 영역에 포커스 없음`(`UNAVAILABLE_NO_PANEL_FOCUS`, `UNAVAILABLE_SAME_REGION`, `UNAVAILABLE_NO_AREA_FOCUS`).
- **`CommandContext`의 새 필드.** `focused_area`(포커스가 있는 영역, 그려진 동안), `movable_panel`(포커스가 있는 옮길 수 있는 패널과 그 영역), `maximized_area`. `Default`가 셋 다 `None`이다.
- **fixture 접근.** `Shell::status_focus_for_test()`(기능 `fixtures`): 상태 표시줄 자체의 포커스.
- **「안전 상태로」.** 자리는 바뀌지 않는다: 상태 표시줄의 첫 칸이고 어느 배치, 최대화에서도 그려지며 그 키는 뿌리의 묶음이다.
- 시험: `tests/work/mod.rs`(옮기기와 다시 띄운 셸, 마지막 패널이 떠난 영역, 거절 다섯, 포커스의 패널을 옮기는 명령과 이유, 더 보기의 옮기기, 최대화와 상태 표시줄·「안전 상태로」·잠긴 키, 최대화 뒤의 아이콘, 자리의 검사와 판 1의 글), `tests/fixture/contract48.rs`·`tests/surface/contract48.rs`의 판 2 글, `tests/tabs/mod.rs`의 판 2.

## 꾸러미 UXR-FIN: 상태 표시줄의 줄·열 항목

- **`EDITOR_GO_TO_LINE`**(`hbstudio.editor.go_to_line`). 상태 표시줄의 줄·열 항목(`{줄}줄, {칸}칸` / `Ln {line}, Col {column}`)은 상태 표시줄 단추이고, 누르면 등록자의 이 명령을 그 키처럼 돌린다(`ux.md` 4.9 「줄로 가기」). 툴팁은 `줄로 가기` / `Go to line`이다. 디버그 선택자 `shell-status-caret`.

## 꾸러미 UXR-FIN2: 탭 전환기와 다른 탭 닫기 (ADR 0071의 결정 5, `ux.md` 2.1.1 「탭 전환기와 탭 묶음 동작」)

- **명령.** `TAB_COMMANDS`(`COMMAND_TAB_SWITCHER` `shell.tab.switcher` `탭: 탭 전환기`, `COMMAND_TAB_SWITCHER_BACK` `shell.tab.switcher_back` `탭: 탭 전환기(거꾸로)`, `COMMAND_TAB_CLOSE_OTHERS` `shell.tab.close_others` `탭: 다른 탭 닫기`)는 작업대 명령처럼 등록한 쪽이 등록한다(셸의 명령 넷 `SHELL_COMMANDS`와 팔레트 사례는 그대로). 가용성은 `tab_availability(id, &CommandContext) -> Option<Availability>`(다른 id는 `None`): 전환기 둘은 가운데 띠의 항목이 둘보다 적으면 `옮겨 갈 탭 없음`, 다른 탭 닫기는 활성 문서 탭이 없거나 다른 문서 탭이 없으면 `닫을 다른 탭 없음`(`UNAVAILABLE_NO_TAB_TO_CLOSE`). 실행은 `Shell::run_tab_command(id, window, cx) -> Result<(), ShellError>`(그때 다시 묻고 쓸 수 없으면 `Unavailable`, 겹침 층이 떠 있으면 `OverlayOpen`, 모르는 id는 `UnknownCommand`).
- **`CommandContext`의 새 필드.** `strip_entries`(가운데 띠의 항목 수: 등록 가운데 패널과 문서 탭), `document_tabs`(열린 문서 탭 수). `Default`는 둘 다 0이다.
- **탭 전환기.** 겹침 층의 키트 고르기 목록이다(`ShellOverlay::TabSwitcher`, `Shell::tab_switcher() -> Option<Entity<Picker>>`). 줄은 띠의 항목을 최근에 활성이던 차례로(활성이던 적이 없는 항목은 그 뒤에 띠의 차례로) 든다: 글은 띠의 글(문서 탭은 제목과 표지), 저장 안 된 탭은 오른쪽에 `저장 안 됨`(`hbs_ui::tabs::TAB_DIRTY_TOOLTIP`). 처음 활성 행은 바로 전에 활성이던 항목(거꾸로는 가장 오래된 항목)이다. 검색 칸의 자리 문구는 `탭 전환기` / `Tab switcher`, 일치가 없으면 `일치하는 탭 없음` / `No matching tabs`이고 글자로 거른다(`match_label`, 차례는 그대로). 떠 있는 동안 두 명령의 키(`Ctrl+Tab`, `Ctrl+Shift+Tab`)는 활성 행을 다음·이전으로 옮기고 끝에서 돈다(`command_key`가 먼저 본다). 위·아래, `Enter`, 누르기, `Escape`, 바깥 누르기는 고르기 목록의 것이다. 고른 항목은 층이 닫힌 뒤 활성이 되고 포커스를 받는다. 그동안 가운데는 바뀌지 않는다. `Ctrl`을 누른 채 연 전환기는 `Ctrl`을 뗄 때(뿌리의 `on_modifiers_changed`) 활성 행을 고른다. 팔레트로 연 전환기는 떼기로 고르지 않는다. 창 없는 시험이 `ModifiersChangedEvent`로 본다(`tests/switcher`).
- **다른 탭 닫기.** 활성 문서 탭 밖의 문서 탭 전부. 저장 안 된 탭이 없으면 곧 닫는다. 있으면 창 닫기의 확인과 같은 글과 답(`CLOSE_WINDOW_TITLE`, `close_window_message_in`(저장 안 된 탭의 제목), `CLOSE_WINDOW_CHOICES`, 처음 포커스와 `Escape`는 `취소`)을 한 번 묻는다(`ShellOverlay::CloseOthersConfirm`, `confirmation()`이 그 확인을 준다). `취소`는 아무것도 바꾸지 않는다. `저장 안 함`은 그 탭들을 닫는다. `모두 저장`은 저장된 탭을 곧 닫고 저장 안 된 탭마다 `SaveRequested { then_close: false }`를 낸다: `report_saved`가 오고 그 탭이 깨끗하면 이 고침 뒤에 닫히고, `report_save_failed`가 오거나 그 사이에 다시 고쳐져 더러우면 열린 채 남는다(다시 묻지 않는다). 창은 닫히지 않는다.
- **재진입(목표 1).** `Shell::command_refusals(id, cx) -> Option<[SharedString; 2]>`: `command_refusal`을 두 언어로, 한 번의 판단에서. 조립이 실행 패널 머리의 판단을 그릴 때가 아니라 바뀔 때 짓는 데 쓴다. 포커스가 영역에 들어와 `CommandContext`(포커스가 있는 패널, 영역)가 바뀌면 셸이 알린다(`cx.notify`).
- **줄로 가기의 줄.** 찾기 줄의 영어는 `ux.md` 13.3의 꼴이다: `Line {n}, column {c}`, `Line {n}`(한국어 `{n}줄, {c}칸`, `{n}줄` 그대로). 상태 표시줄의 `Ln, Col`은 그대로다.
- 시험: `tests/switcher/mod.rs`(가용성, 최근 차례와 두 키와 돌기와 `Ctrl` 떼기, 거꾸로와 위·아래와 `Enter`와 저장 안 된 표시, 팔레트로 연 전환기, 거절과 이유, 다른 탭 닫기의 세 답과 보고), `tests/palette`의 맥락에 새 필드. 조립의 `tests/uxr_fin2`(키와 Help 키 목록, 모두 저장이 디스크에 쓴 뒤 닫음).
