# 셸·패널 등록 — 접점 4

T055에서 병합한 표면이다. T로 시작하는 번호는 피벗 전의 작업 번호다. 이 표면을 만든 순서를 가리키는 이름으로만 남겼고, 그때의 기록은 git 이력(`pre-pivot` 태그까지의 커밋 제목)에 있다. 일반 의존은 `gpui`와 `hbs_ui`뿐이다. 파일 접근이나 환경 변수,
설정 파싱을 하지 않는다. 패널 내용은 불투명한 `AnyView`이며 셸은 그 의미를 모른다.

계약 46이 이 접점을 넓힌다: 가운데 띠의 문서 탭, 저장 안 된 탭을 닫을 때의 확인, 명령 팔레트와
명령 등록, 고정 키 일곱. 그 표면과 규칙은 끝의 "계약 46 추가" 절에 있다. 문서 탭도 불투명한
보기를 담고, 셸은 문서의 종류도 경로도 모른다.

계약 48이 2단계에 다시 넓힌다: 찾기의 겹침 층(파일 찾기), 저장 안 된 탭이 있는 창을 닫을 때의 확인,
등록한 쪽의 물음, 검색 칸의 알림, 이미 활성인 탭을 다시 누를 때의 포커스, 고정 키 둘, 배치 상태의 글.
그 표면과 규칙은 끝의 "계약 48 추가" 절에 있다. 셸은 여전히 파일도 폴더도 모른다.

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
| `Shell::layout`, `frame` | 계산한 배치와 실제 paint 경계·토큰·활성 패널 관측. 그린 테마(48.20의 4) |
| `install_keymap`, `KEYMAP`, `RESERVED_KEYS` | 고정 키 등록과 예약 목록. 키는 열두 개다(계약 46이 일곱, 계약 48이 둘을 더함) |
| `Registry::add_command`, `Command`, `CommandContext`, `Availability`, `OneLine` | 계약 46. 명령 팔레트의 명령 등록. 빈 ID(`EmptyName`), 한 줄이 아니거나 빈 제목(`InvalidTitle`), 이미 있는 ID(셸의 명령 넷 포함, `DuplicateId`)는 오류. 쓸 수 없는 이유와 명령의 설명은 검사한 한 줄 글(`OneLine`)이다 |
| `TabId`, `DocumentTab`, `TabInfo`, `TabEvent`, `TabError` | 계약 46. 문서 탭의 값과 사건 |
| `Shell::open_tab`, `activate_tab`, `set_tab_title`, `set_tab_dirty`, `request_close_tab`, `discard_tab` | 계약 46. 문서 탭을 열고, 활성으로 하고, 제목과 저장 안 됨을 바꾸고, 닫기를 요청하고, 묻지 않고 닫기 |
| `Shell::tabs`, `active_tab`, `overlay`, `palette`, `confirmation` | 계약 46. 열린 문서 탭, 활성 문서 탭, 겹침 층의 내용과 그 부품 |
| `Shell::toggle_palette`, `run_command`, `ShellOverlay`, `ShellError` | 계약 46. 명령 팔레트를 열고 닫기, 명령을 id로 실행 |
| `SHELL_COMMANDS`, `COMMAND_TAB_*`, `PALETTE_*`, `UNAVAILABLE_*`, `UNSAVED_CONFIRM_*`, `unsaved_confirm_message` | 계약 46. 셸의 명령 넷과 고정 문구 |
| `Shell::open_finder`, `set_finder_items`, `finder`, `FinderId`, `FinderItem`, `FinderSpec`, `FinderEvent`, `FILE_FINDER`, `FINDER_*` | 계약 48. 등록한 쪽이 준 항목을 셸이 거르고 순위를 매기고 자르는 찾기(48.4, 48.5) |
| `Shell::request_close_window`, `report_saved`, `report_save_failed`, `WindowEvent`, `CloseCancel`, `CLOSE_WINDOW_*`, `close_window_message` | 계약 48. 창을 닫을 때의 확인과 걸린 닫기(48.6) |
| `Shell::open_prompt`, `PromptEvent`, `ShellNotice`, `SETTINGS_OPEN` | 계약 48. 등록한 쪽의 물음(48.7), 알림(48.8), 설정의 키(48.10) |
| `layout_to_text`, `layout_from_text`, `LayoutTextError`, `LAYOUT_TEXT_EXCERPT_MAX` | 계약 48. 판 1 배치 상태의 글(48.11) |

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
| 제목 높이 | 2.25 |
| 상태 표시줄·탭 높이 | 2 |
| 분할 표적 폭 | 0.5 |
| 좌·우 선호 폭 | 14 / 18 |
| 하단·보조 선호 높이 | 12 / 12 |
| 좌·우 최소 폭 | 10 / 12 |
| 중앙 최소 폭·높이 | 20 / 10 |
| 하단·우측 위·보조 최소 높이 | 7 |
| 창 버튼 폭 | 3 |

1rem은 UI 글꼴 크기다. 테두리와 분할선은 키트의 1 DIP다. 치수는 T009·T055와
이번 조합에서 정한 값이며 다른 앱의 실제 치수라고 주장하지 않는다.
초기 창은 1280×800 DIP, native 최소는 400×320 DIP다.

축소 순서:

1. 좌우 최소 폭 이상 여분을 같은 비율로 줄인다. 선호 폭은 바꾸지 않는다.
2. 두 최소 폭도 들어가지 않으면 우측 열(우측과 보조)을 임시로 숨긴다.
3. 그래도 부족하면 좌측을 숨긴다.
4. 높이가 중앙 10 + 하단 7 + 분할 0.5rem보다 작으면 하단을 숨긴다.
   우측 위와 보조가 함께 열려 있을 때 7 + 7 + 0.5rem보다 작으면 보조를 숨긴다.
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

중앙·하단은 패널이 하나여도 탭을 보인다. 다른 영역은 둘 이상일 때 탭을 보인다.
빈 영역은 탭 대신 빈 상태다. 긴 탭 이름과 넘김은 키트 계약 그대로다.
선택한 패널은 ID로 상태 값에 들어간다. 등록 순서는 표시 순서이며 저장 키가 아니다.

## 제목·메뉴·포커스

메뉴, 제목 끌기 영역, native Min/Max/Close 영역은 형제다. 끌기 판정을 부모 전체에
붙이지 않는다. 창 버튼의 포인터 동작은 native 판정에 맡기며 별도 클릭 동작을
중복 등록하지 않는다. OS의 창 조작 키는 그대로다. 활성/비활성에 따라
`title_bar.background` / `title_bar.inactive_background`를 쓴다.

메뉴는 키트 `Menu`다. 현재 조립부에는 동작하는 `종료` 하나만 등록한다.
메뉴 콜백은 미뤄서 돈다(계약 46): 항목을 고른 셸의 갱신이 끝난 뒤에 불리므로 콜백이 셸의
메서드를 불러도 된다. 계약 4에서는 셸의 갱신 안에서 불렸다. 표면은 그대로다.
전체 구성의 제안은 `문서 / 보기 / 도구 / 도움말`이며 각 기능이 생길 때 필요한 항목을
등록한다. 이 제안은 작동하지 않는 메뉴를 현재 표시한다는 뜻이 아니다.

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
| Tab / Shift+Tab | 현재 영역 안의 순환(키트 `FocusRegion`). 예외: 문서 편집기의 글에 포커스가 있으면 들여쓰기와 내어쓰기다 |
| F5 / F6 / F9 / F10 / F11 | 예약, 셸 동작 없음 |

- 계약 48의 두 키는 참고서 §9.9의 `file_finder::Toggle`(`Ctrl+P`)과 §3.2의 키 표(`Ctrl+,`)다.
  `ux.md` 7.1절의 키 표에 같은 줄이 있다. 층이 떠 있는 동안의 두 키는 48.3에 있다.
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

## 창 배치 상태 값 — 판 1

`LayoutState`는 다음 값이다. 직렬화 형식이나 파일 위치를 결정하지 않는다.

| 필드 | 형식·의미 |
|---|---|
| `version` | `u32`, 현재 1 |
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
호출자는 `PreparedLayout::rejected` 또는 `Shell::rejected_state`로 원래 값을 얻어
파일 덮어쓰기를 막을 수 있다. 실패한 입력을 버린 것으로 다루지 않는다.
선호 크기의 상한은 `f32` 계산에서 0.5rem 조작과 인접 최소 크기의 정밀도를
보장하기 위한 수치 계약이며 사용자 설정이 아니다.

존재하지 않는 패널 ID는 형식 오류와 구별한다. ID를 보존하고 해당 영역의 내용을
`패널 없음`으로 표시한다. 임의의 다른 패널을 선택하지 않는다. 그 등록물을 다시
제공하면 원래 선택을 사용할 수 있다.

창 사각형이 어느 현재 화면에도 완전히 들어가지 않으면 첫 번째 사용 가능한 화면의
크기에 맞춰 줄이고 가운데로 이동한다. `placement_adjusted`는 요청 사각형과 적용
사각형을 함께 알려준다. 좌표는 음수일 수도 있다. native 최소를 담을 화면이 없으면
`NoUsableDisplay` 오류이며 화면 밖의 창을 열지 않는다. GPUI가 알려준 display bounds를
사용하며 실제 창의 스냅·작업 표시줄과 최대화 여백은 사용자 확인 대상이다.

## 접점 4.4의 보장과 대조

| 4.4의 줄 | 이 표면 |
|---|---|
| 고정 영역 다섯 | `Region`, 배치 계산, 이동 API 없음 |
| 조립부 등록·패널 사이 공유 상태 | `Registry`, 불투명 생성 콜백, 다른 패널 조회 API 없음 |
| 새 모듈과 등록 한 줄 | 위 예제, 창 없는 두 가짜 패널 fixture |
| 고정 키맵·예약 키 | 한 `KEYMAP`(열두 줄, 계약 48), 예약 목록과 키 사건 시험. 손으로 쓴 사본과 `ux.md` 7.1절, 참고서 표와의 대조(계약 46, 48) |
| 창 배치는 UI 상태 | 판이 있는 값과 알림. 파일 접근은 외부 책임 |
| 특정 내용 타입을 모름 | 일반 부품과 불투명 view만 사용. 문서 탭도 등록한 쪽이 고른 ID, 제목, 저장 안 됨 여부, 불투명한 보기뿐이다(계약 46) |

호출자가 가정하면 안 되는 것: 셸이 상태 파일을 저장한다, 패널끼리 셸을 통해 서로
부를 수 있다, 등록 뒤 영역을 옮길 수 있다, 예약 키를 사용할 수 있다, 창 없는 시험의
그림이 실제 Windows 표시와 동일하다. 실제 조작·외관은 소유자 화면 확인표로 확인한다.
계약 46의 것은 46.11에 있다: 셸이 문서를 저장한다, `SaveRequested`가 저장됐다는 뜻이다, 저장
뒤에 탭이 저절로 닫힌다, `TabId`가 경로다, 셸이 열린 탭을 복원한다, 탭은 언제까지나 보기 하나를
담는다, 밖에서 명령 키를 등록할 수 있다, 쓸 수 있는지 묻는 검사가 셸을 읽어도 된다. 계약 48의
것은 48.14에 있다.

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
pub const SHELL_COMMANDS: [(&str, &str, &str); 4];      // (id, 제목, 키 힌트), 팔레트의 차례
pub const UNAVAILABLE_NO_DOCUMENT_TAB: &str = "열린 문서 탭 없음";
pub const UNAVAILABLE_NO_OTHER_TAB: &str = "옮겨 갈 탭 없음";
pub const PALETTE_PLACEHOLDER: &str = "명령 실행";
pub const PALETTE_EMPTY: &str = "일치하는 명령 없음";
pub enum ShellError { OverlayOpen, UnknownCommand(SharedString), Unavailable { id: SharedString, reason: OneLine } }   // + Display, Error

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
pub enum TabError { UnknownTab(TabId), DuplicateId(TabId), InvalidTitle, OverlayOpen }   // + Display, Error
pub enum TabEvent { Opened { id: TabId }, Activated { id: TabId }, SaveRequested { id: TabId, then_close: bool }, Closed { id: TabId } }
pub const UNSAVED_CONFIRM_TITLE: &str = "저장 안 된 변경";
pub const UNSAVED_CONFIRM_DETAIL: &str = "저장하지 않으면 변경 내용이 사라집니다.";
pub const UNSAVED_CONFIRM_CHOICES: [&str; 3] = ["저장", "저장 안 함", "취소"];
pub const UNSAVED_CONFIRM_CANCEL: usize = 2;                         // 뜰 때의 포커스이자 escape의 답
pub fn unsaved_confirm_message(title: &str) -> String;               // '{title}'의 변경 내용을 저장할까요?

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
  `TabBar::set_items`로 채운다. 등록 패널만 있어도 그렇다. 그래서 등록 패널의 탭에도 두 표시(저장 안 된
  표시와 닫기 표시)의 자리가 잡혀 있고(`hbs_ui.md` 46.20), 문서 탭이 처음 열려도 띠의 모양이 바뀌지
  않는다. 다른 영역의 띠는 계약 4 그대로 이름으로 채운다. 그래서 가운데 띠의 패널 탭은 계약 4의 패널
  탭과 겉모양이 다를 수 있다. 이것은 소유자 화면 확인표에 있다(`ux.md` 12절).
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
  포커스"가 선다. 문서 탭이 활성이 아니면 지금처럼 오류의 글이 보인다.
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
- **하위 보기.** 1단계의 탭은 보기 하나를 담는다. 문서의 하위 보기(원문 / 단계 / 다이어그램,
  `ux.md` 2.1)와 그 전환 컨트롤은 3단계에 정한다. `DocumentTab`은 비공개 필드를 가진 값이라 보기를
  더하는 것은 이 값에 더하는 일이다. 뷰는 서로도 셸도 부를 수 없으므로 전환은 셸이나 조립부에 있게
  된다.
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
  닫기 확인, 등록한 쪽의 물음. 48.3). 층은 뿌리 수준의 키 묶음을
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
   | 덧붙임 | `저장하지 않으면 변경 내용이 사라집니다.` | `UNSAVED_CONFIRM_DETAIL` |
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
  검색어가 있으면 제목이 맞는 명령만, 등급, 첫 일치가 시작하는 자리(제목의 Unicode scalar로 센다,
  결정 B3), 제목의 길이(scalar 수), 검색어가 비었을 때의 차례로 견주어 온다. 맞추기는 키트의
  `match_label`이고 일치 범위를 줄에 표시한다(`hbs_ui.md` 46.16). 목록이 바뀔 때마다 쓸 수 있는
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
닫기 표시는 제목의 오른쪽에 있고 포인터를 올렸을 때 보인다(§9.2). 활성 탭을 닫으면 바로 전에 활성이던
것이 활성이 된다(§9.2). 자동 저장이 없고 저장을 묻는 확인이 있다(§9.4). 키 `ctrl-s`, `ctrl-w`,
`ctrl-f4`, `ctrl-pagedown`, `ctrl-pageup`(§9.9). 탭 막대의 색(§9.8).

다른 점(`ux.md` 2.1.1):

| Zed(참고서) | hbstudio |
|---|---|
| pane 분할과 pane을 다루는 키(§9.7) | 없다 |
| 닫을 때의 확인은 기본으로 시스템 대화상자다(§9.4) | 앱이 그린다(46.7) |
| 앱을 닫을 때 묻지 않고 저장 안 된 버퍼를 다시 시작할 때 복원한다(§9.4) | 저장 안 된 글을 재시작 너머로 두지 않는다. 저장 안 된 탭이 있는 창을 닫을 때는 묻는다(2단계의 조립 계약) |
| preview 탭(§9.5) | 없다 |
| 탭 전환기(`ctrl-tab`), 번호로 고르기(`alt-1`~`alt-9`, `alt-0`), 위치 이력의 앞뒤(§9.3) | 없다 |
| 탭 순서 바꾸기, 고정, 닫은 탭 다시 열기(§9.6) | 없다 |
| 여러 탭을 한꺼번에 닫는 동작들(§9.2) | 없다. 탭은 하나씩 닫는다 |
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
- 문서의 하위 보기와 그 전환 컨트롤: 3단계의 계약.
- 환영 쪽: 4단계.
- 셸의 고정 키에 `F4`, `Ctrl+Shift+F5`, "안전 상태로"의 키를 더하는 것: 그 화면을 만드는 단계의
  계약 변경(`ux.md` 7.1).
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
| `expected_keymap()` | `KEYMAP`의 줄을 근거(`Evidence`)와 함께(계약 48부터 열두 줄, 48.15). 근거는 참고서 §9.9나 §10.7 표의 동작과 문맥(`Evidence::Zed { section, action, context }`), 또는 계약 4의 세 키(`Evidence::Ours`) |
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
팔레트가 뜨는 자리, 저장 안 된 표시와 긴 띠의 쪽 넘김, 가운데 띠의 패널 탭에도 잡힌 두 표시의 자리,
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
pub const FINDER_MORE: &str = "더 있음";             // 고를 수 없는 마지막 줄의 제목
pub struct FinderId(/* 비공개: SharedString */);    // + Hash, Display
impl FinderId { pub fn new(text: impl Into<SharedString>) -> Option<FinderId>; pub fn as_str(&self) -> &str; }
pub struct FinderItem { pub id: SharedString, pub label: OneLine, pub detail: Option<OneLine> }
pub struct FinderSpec { pub id: FinderId, pub placeholder: OneLine, pub empty: OneLine,
    pub items: Arc<[FinderItem]>, pub pending: bool, pub incomplete: Option<OneLine> }
pub enum FinderEvent { Confirmed { finder: FinderId, item: SharedString }, Dismissed { finder: FinderId } }

// 창 닫기 (window_close.rs)
pub const CLOSE_WINDOW_TITLE: &str = "저장 안 된 변경";
pub const CLOSE_WINDOW_CHOICES: [&str; 3] = ["모두 저장", "저장 안 함", "취소"];
pub const CLOSE_WINDOW_CANCEL: usize = 2;           // 뜰 때의 포커스이자 escape의 답
pub const CLOSE_WINDOW_NAMES_MAX: usize = 8;        // 글이 드는 제목. [출발점], ux.md 2.1.1
pub fn close_window_message(titles: &[&str]) -> String;
pub enum WindowEvent { CloseRequested, CloseConfirmed, CloseCancelled { reason: CloseCancel } }
pub enum CloseCancel { Answered, SaveFailed { tab: TabId }, Edited { tab: TabId } }

// 물음과 알림 (prompt.rs, notice.rs)
pub enum PromptEvent { Answered { id: SharedString, choice: usize } }
pub enum ShellNotice { QueryRejected(SharedString), RenderFailed(SharedString) }

// 배치의 글 (layout_text.rs)
pub const LAYOUT_TEXT_EXCERPT_MAX: usize = 32;      // [출발점]
pub enum LayoutTextError { Malformed { excerpt: SharedString }, Version { found: SharedString } }   // + Display, Error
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
  있습니다`, `다른 겹침 층이 떠 있습니다`). 1단계의 글은 팔레트와 닫기 확인만 말했다.

### 48.3 겹침 층 (46.6을 넓힘)

- **한 번에 하나다.** `overlay()`는 다섯 가운데 하나다: `Palette`, `UnsavedConfirm { tab }`,
  `Finder { id }`, `CloseWindowConfirm`, `Prompt { id }`. 46.6의 규칙은 다섯에 모두 같다: 뿌리 수준의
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
   유한하다. 손으로 쓴 예가 fixture `layout_text_v1()`이다.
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
- 키맵은 상수 표 하나다(열두 줄).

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
| `expected_keymap()`(`keys.rs`) | `KEYMAP`의 열두 줄과 근거. 새 줄: `Ctrl+P`는 `Evidence::Zed`(§9.9, `file_finder::Toggle`, `Workspace`), `Ctrl+,`는 `Evidence::ZedKeyTable { section: "3.2", heading, does: "설정 창", source }`(키, 동작, 출처 칸의 표. 동작 이름과 문맥이 없다) | `hbs_shell` |
| `expected_close_window()`(`close_window.rs`) | 창 닫기 확인의 제목, 답 셋, 처음 답과 취소 답의 번호, 글이 드는 제목 수, 제목 하나, 여덟, 열하나의 글(`CloseWindow`) | `hbs_shell`, 조립 |
| `layout_text_v1()`(`layout_text.rs`) | 손으로 쓴 판 1의 글과 그 `LayoutState`(`LayoutText`). 모든 영역이 기본값과 다르고 음수 좌표, 소수, 닫힌 영역, 없는 활성 패널, 한글 id를 담는다. 글은 옆의 자료 파일 `layout_text_v1.json`이다(한 줄, 끝에 줄바꿈 없음): `version`이 `tools/policy/wire-keys.txt`의 이름이라 `hbs_wire` 밖의 Rust 글자 리터럴은 그것을 JSON 키로 담을 수 없고, 자료 파일은 그 검사 밖이다 | `hbs_shell`, 조립의 재시작 시험 |
| `expected_contract48_strings()`(`contract48.rs`) | 두 명령 id, `더 있음`, 찾기의 두 상한, 발췌의 상한(`Contract48Strings`) | `hbs_shell` |

**시험 대상.**

| 모듈 | 내용 | 쓰는 쪽 |
|---|---|---|
| `fixture/contract48.rs` | fixture의 성질(새 키 줄, 창 닫기의 글, 배치의 글이 그 상태를 말함, 상태가 맞고 기본값과 다름), 사본 시험(창 닫기의 상수, 명령 id, 상한), 근거 시험(참고서 §3.2의 키 표, 가져오지 않는 키와 §9.9, `ux.md` 2.1.1 "창을 닫을 때", 2.1.2 "파일 찾기", 7.1의 "열두 줄") | 행 2 |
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
