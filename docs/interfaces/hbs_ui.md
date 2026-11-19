# 위젯 키트·테마 — 접점 3

T054에서 병합한 표면이다. T로 시작하는 번호는 피벗 전의 작업 번호다. 이 표면을 만든 순서를 가리키는 이름으로만 남겼고, 그때의 기록은 git 이력(`pre-pivot` 태그까지의 커밋 제목)에 있다. 일반 의존은 고정된 `gpui` 하나이며 다른 워크스페이스 패키지를
참조하지 않는다. 파일·네트워크·환경 변수 접근이 없다. 아래 예제는
`crates/hbs_ui/examples/gallery.rs`에 컴파일되는 조합으로 제공한다.

## 표면과 조합

| 표면 | 역할 |
|---|---|
| `UiAppearance` | 창별 모드, OS 밝기, 두 글꼴 크기. `new` 또는 `defaults`로 만든 entity |
| `UiStyle` | 한 번의 그리기에 쓰는 `Theme`와 `UiMetrics`의 값 묶음 |
| `ThemeMode`, `Theme`, `Token`, `OptionalToken` | system/light/dark, One 한 쌍, 빠짐없는 색 값과 없는 값의 구분 |
| `FontSize`, `UiMetrics`, `FONT_FAMILY` | 범위가 검증된 크기와 rem 치수·글꼴 |
| `Icon` | 원본 SVG 20개. 색은 `Token`을 받아 칠함 |
| `Button` | 문구 버튼, 아이콘 버튼, 선택·비활성, 포인터·키보드 콜백 |
| `StatusLabel`, `StatusTone` | 공백 아닌 문구와 아이콘을 필수로 받는 상태 표시 |
| `TruncatedLabel`, `Tooltip` | 제한된 너비의 이름과 원문 전체 툴팁 |
| `focus_handle`, `focus_scope`, `restore_hidden_focus` | 순번, Tab 이동, 숨기는 부분의 포커스 복귀 |
| `VirtualList`, `ListSelection`, `ListIndexError` | 고정 높이 가상 목록, 선택 사건, 범위 오류 |
| `Splitter`, `SplitAxis`, `SplitExtent`, `SplitChanged` | 두 부분의 비율 조절, 유효한 rem 크기, 변경 사건 |
| `TabBar`, `TabSelected`, `TabIndexError` | 탭 선택, 넘김, 범위 오류 |
| `Menu`, `MenuEntry`, `MenuSelected` | 버튼과 떠 있는 가상 목록, 항목 선택 사건 |

창마다 `cx.new(|cx| UiAppearance::defaults(window, cx))`로 모양 객체를 만든다.
`set_mode`와 `set_fonts`는 즉시 알리고 앱 창의 그리기를 갱신한다. 열려 있는 툴팁과
상태가 있는 부품도 객체를 관찰한다. OS 밝기는 `observe_window_appearance`를 통해
알림을 받는다. 타이머로 확인하지 않는다. `System`은 현재 OS 밝기를 해석하고,
`Light`와 `Dark`는 OS 밝기와 무관하다. 설정 파일의 파싱·저장은 호출자의 책임이다.

영역 조합의 핵심은 다음과 같다. 각 entity를 만드는 일은 최초 생성 또는 데이터 변경
시점에 한다. `render`에서는 값 묶음을 한 번 읽어 배경과 치수에 사용한다.

```rust
let style = appearance.read(cx).snapshot();
focus_scope("root", &root_focus, style)
    .size_full().flex().flex_col()
    .bg(style.theme.color(Token::Background))
    .child(tabs.clone())
    .child(div().flex().flex_1().min_h_0()
        .child(div().w(px(style.metrics.rem_pixels(first_rem)))
            .child(list.clone()))
        .child(splitter.clone())
        .child(div().flex_1().min_w_0()
            .bg(style.theme.color(Token::PanelBackground))))
```

이 코드의 전체 구성·구독·수명은 `gallery.rs`가 보여 준다. 셸은 영역의 위치와 열린
상태, 선택 이후의 내용, 창의 수명과 크기를 맡는다. 키트가 고정된 영역 배치나 저장
정책을 만들지 않는다. 견본 자료는 가짜 이름과 개수만 사용한다.

## 치수와 글자

`FontSize::new(i32)`는 12~24 정수만 받고 그 밖은 요청값을 담은 `FontSizeError`다.
필드는 비공개이며 보정하지 않는다. 기본은 `UI_DEFAULT=16`, `CONTENT_DEFAULT=15`다.
`UiMetrics`도 비공개 필드만 가지며 두 `FontSize`로 만든다. 1rem은 UI 글꼴 px다.

| 치수 | rem 또는 DIP | 기본 16px |
|---|---:|---:|
| 버튼·탭·목록 행 높이 | 2rem | 32 DIP |
| 아이콘 | 1rem | 16 DIP |
| 좌우 여백 | 0.5rem | 8 DIP |
| 간격·반경 | 0.25rem | 4 DIP |
| 분할 표적 폭·키보드 한 걸음 | 0.5rem | 8 DIP |
| 탭의 최대 폭 | 10rem | 160 DIP |
| 메뉴 폭 | 16rem | 256 DIP |
| 툴팁 최대 폭 | 24rem | 384 DIP |
| 테두리·분할선 | **1 DIP 고정** | 1 DIP |

이 치수는 T009의 결과와 이번 설계에서 정한 값이다. 다른 앱의 실제 치수라고
주장하지 않는다. 내용 글꼴은 목록의 내용에, UI 글꼴은 버튼과 탭 등에서 쓴다.
내용 줄의 줄 높이는 내용 글꼴 px로 명시한다. UI12/내용24에서도 고정 행 24 DIP에
줄 상자가 들어간다. 실제 글리프의 모양과 가독성은 사용자 확인이 필요하다.

글꼴 상수는 `metrics::FONT_FAMILY = "Malgun Gothic"` 한 곳이다.
**글꼴을 정하기 전의 임시 값**이며 글꼴을 번들하지 않는다. OS의 글꼴 대체 선택을 보장하지 않는다.

## 토큰 목록과 요소 대응

`Token::ALL`은 아래 105개 색 토큰을 모두 열거한다. 각각 `.name()`은 표의 이름을,
`Theme::color`는 그 테마의 색을 준다. 색 값은 `ux.md` 9절과 같으며 시험이 그 문서의
독립된 표를 읽어 모든 토큰을 대조한다. 색 리터럴은 `theme.rs`에만 있다.

| 이름 또는 묶음 | 요소 |
|---|---|
| `background`, `surface.background`, `panel.background` | 바탕과 영역 |
| `elevated_surface.background` | 메뉴·툴팁 |
| `title_bar.background`, `title_bar.inactive_background`, `status_bar.background` | 바깥 장식에 제공하는 값 |
| `toolbar.background`, `tab_bar.background`, `tab.active_background`, `tab.inactive_background` | 도구 막대와 탭 |
| `editor.background`, `editor.foreground`, `editor.gutter.background`, `editor.subheader.background`, `editor.active_line.background`, `editor.highlighted_line.background`, `editor.line_number`, `editor.active_line_number`, `editor.hover_line_number` | 내용과 행 표시 |
| `element.background/hover/active/selected/disabled` | 문구 버튼 |
| `ghost_element.background/hover/active/selected/disabled` | 아이콘 버튼·목록 행 |
| `border`, `border.variant/focused/selected/transparent/disabled` | 경계·분할·포커스 |
| `text`, `text.muted/placeholder/disabled/accent` | 글자 |
| `icon`, `icon.muted/disabled/placeholder/accent` | 아이콘 |
| `link_text.hover`, `drop_target.background` | 링크와 놓을 곳에 제공하는 값 |
| `scrollbar.thumb.background/hover_background/border`, `scrollbar.track.background/border` | 스크롤 표시에 제공하는 값 |
| `search.match_background`, `search.active_match_background` | 강조에 제공하는 값 |
| `error`, `warning`, `success`, `info`, `hint`, `predictive`, `unreachable`, `conflict`, `created`, `modified`, `deleted`, `renamed`, `hidden`, `ignored` 및 각각 `.background`, `.border` | 문구·아이콘과 함께 쓰는 상태 계열 |
| `version_control.added/modified/deleted/word_added/word_deleted` | 차이 표시에 제공하는 값 |
| `players[0].cursor/background/selection` | 선택과 커서에 제공하는 값 |

`OptionalToken`은 null 또는 한쪽에 없는 값을 별도 enum으로 둔다.
`panel.focused_border`, `pane.focused_border`는 양쪽 모두 null이다.
`version_control.conflict_marker.ours/theirs`는 Dark에만 있다.
`editor.indent_guide`, `editor.indent_guide_active`, `pane_group.border`,
`debugger.accent`, `editor.debugger_active_line.background`는 양쪽 모두 없다.
`Theme::optional_color`는 없는 경우 `None`이다. 다른 색을 대신 고르지 않는다.

투명 테두리는 처음부터 존재해 포커스 전환에 크기가 흔들리지 않는다.
`StatusLabel::new`는 `Icon`과 공백 아닌 문구를 함께 받아야 성공한다. 같은 색을 쓰는
상태라도 두 신호를 유지해야 한다. `StatusTone`은 Error/Warning/Success/Info/Hint다.

## 아이콘 출처

upstream Lucide **0.577.0**, ISC와 Feather 유래 MIT다. 원본 SVG 바이트는
`crates/hbs_ui/assets/lucide/`에 있다. 파일 목록은 `menu`, `minus`, `square`, `x`,
`panel-left`, `panel-right`, `panel-bottom`, `circle-alert`, `triangle-alert`,
`circle-check`, `info`, `chevron-left`, `chevron-right`, `folder`, `folder-open`,
`file`, `search`, `refresh-cw`, `link`, `chevron-down`의 `.svg` 20개다.
`Icon::draw(theme, token, metrics)`는 SVG를 수정하지 않고 토큰으로 칠한다.
원출처 URL·SHA-256·고지 전문 위치는 `crates/hbs_ui/NOTICE.md`에 있다.

## 포커스·키보드·떠 있는 부품

창 내용은 `focus_scope`로 한 번 감싼다. `focus_handle(index,cx)`의 순번은 호출자가
창 전체에서 정한다. 비활성 버튼도 포커스 순서에 남지만 활성화되지 않는다.
툴팁은 포인터를 올렸을 때 보인다.
숨길 하위 트리의 handle과 복귀할 handle을 `restore_hidden_focus`에 전달한다.
이 함수는 현재 포커스가 그 하위 트리에 있을 때만 옮긴다.

| 부품 | 포인터 | 키보드 |
|---|---|---|
| 버튼·아이콘 버튼 | 왼쪽 클릭 | Enter·Space. 반복 keydown은 한 번만 처리 |
| 창 내용 | — | Tab·Shift+Tab으로 보이는 순번 이동 |
| 목록 | 행 클릭·휠 | Up·Down·Home·End, 선택한 행을 노출 |
| 분할 | 표적 끌기 | 좌우형 Left·Right, 상하형 Up·Down; Home·End는 양 끝 최소 크기 |
| 탭 | 탭 클릭·좌우 넘김 버튼 | Left·Right·Home·End로 선택 |
| 메뉴 | 버튼, 항목 클릭, 바깥 클릭 | Enter·Space 열기/선택, Up·Down·Home·End, Escape 닫기 |

Ctrl·Alt·플랫폼 키 등이 붙은 조합은 위젯 단축키로 소비하지 않는다.
포커스는 `border.focused`로 보인다. 메뉴는 `deferred`·`anchored` 층과 `occlude`를
사용한다. Escape·바깥 클릭·버튼 재클릭·항목 선택으로 닫으면 버튼으로 복귀한다.
항목을 바꾸는 `set_entries`도 닫는다. 비활성 메뉴 항목은 이유를 문구에 붙이고
방향키 선택에서는 건너뛴다. 표시 자체를 지우지 않는다.
열린 메뉴 안에서는 Tab·Shift+Tab도 활성 항목을 앞뒤로 옮긴다.

탭은 넘김 시 새 페이지의 첫 탭도 선택한다. 탭마다 handle을 만들지 않고 한 handle이
선택 탭을 대표한다. 넘김 버튼이 없어지면 그 포커스는 막대로 돌아간다. 이번 표면은
탭 닫기를 제공하지 않는다. `set_tabs`로 목록을 교체할 때 선택·포커스를 정리한다.

이름은 원문을 보관하고 제한된 폭에서 말줄임한다. 원문 전체는 툴팁으로 제공한다.
한글 완성형과 분해형 L/V/T 묶음, 흔한 결합 부호·variation selector·ZWJ는 말줄임
경계에서 쪼개지 않는다. 전체 Unicode grapheme 규약을 구현했다고 주장하지 않는다.
줄바꿈이 든 이름은 첫 줄과 말줄임표로 보이고 툴팁에는 원문이 남는다.

## 목록과 크기의 계약

`VirtualList::new`는 항목 개수와 값싼 행 생성 콜백을 받는다. 항목 데이터를 보관하지
않고 `uniform_list`가 요청하는 범위만 만든다. 대표 행 측정 때문에 작은 상수만큼
더 만들 수 있다. 부모는 유한한 높이를 주어야 한다. 콜백 안에 IO·정렬·전체 순회를
두지 않는다. `ListFrame`은 마지막 프레임의 생성 수, 실제 paint 경계, 빈 상태를 준다.
관측 자료 자체도 보이는 행 수만 보관한다.

`select(index)`는 범위 밖이면 `ListIndexError`다. `set_count`로 사라진 선택은
`None`이 되고 `clear_selection`도 `None`으로 만든다. 선택 해제는 호출자가 시작하는
변경이며 `ListSelection`은 존재하는 행을 새로 선택한 경우에만 발행한다. 항목 순서를
바꿀 때 선택 정리는 호출자의 책임이다. 빈 목록은 전달받은 빈 상태 문구를 표시한다.
글꼴 크기가 바뀌어도 선택한 행을 새 행 높이에 맞춰 다시 노출한다.

메뉴 데이터·활성 인덱스와 탭 이름은 교체 시점에 준비한다. 메뉴는 최대 8개 행을
볼 수 있는 높이의 `uniform_list`이며 창이 작으면 창 안에 들어가는 높이로 줄인다.
탭은 부모 폭에 맞는 페이지만 만든다.
전체 항목 수에 비례하는 생성·정렬·할당을 그리기 안에서 하지 않는다.

`SplitExtent::new(total_rem,first_rem,min_first_rem,min_second_rem)`의 total은
분할 표적 폭을 제외한 두 영역의 합이다. NaN·무한대·음수·최소값 위반은 오류다.
포인터가 범위를 벗어나면 끌기 위치만 최소·최대에서 멈춘다. 사건의 두 rem 크기를
영역에 적용하는 것은 호출자다. 크기 변경 시 새 extent를 주며, 같은 값을 다시 주면
진행 중 끌기를 취소하지 않는다. 공간이 부족할 때 영역을 숨길 정책은 셸의 몫이다.

## 접점 4.3 보장과 대조

| 해당 줄 | 이 표면 |
|---|---|
| 텍스트 편집·IME | U1b의 몫. 이번 부품은 글자를 입력받지 않음 |
| 키보드 조작·보이는 포커스 | 위 표와 GPUI 사건·그리기 시험 |
| 보이는 항목 수에 비례하는 목록 | 가상 목록·메뉴, 폭으로 제한한 탭 페이지 |
| 색·치수 토큰, 상태 문구·아이콘 | `Token`, `UiMetrics`, `StatusLabel` |
| 원시 입력·텍스트·플랫폼 API 집중 | 키트 내부에 위젯의 처리를 둠 |
| 다른 패키지와 무관한 일반 부품 | 일반 의존 gpui 하나 |

호출자가 가정하면 안 되는 것: 색만으로 상태를 구분할 수 있다, 키트가 설정 파일을
읽는다, 목록이 모든 항목을 만든다, 글꼴 이름이 확정이다, 창 없는 시험 플랫폼이
Windows의 실제 픽셀과 같게 그린다. OS 밝기 변경의 실제 알림, 글리프·아이콘 선명도,
툴팁 위치는 견본을 통한 사용자 확인이 필요하다.

백엔드가 글리프를 그리지 못하면 원인은 GPUI 백그라운드 작업에서 표준 오류에
기록한다. 그리기 경로에서 IO를 하지 않으며, 그 문구가 화면에 성공적으로 보였다고
간주하지 않는다.

## T055 추가: 영역 안의 포커스 순환

`FocusRegion::new(order, cx)`는 부모가 정한 영역의 포커스 경계를 만든다.
`order`는 형제 영역 사이에서 고유한 순번이다. 각 영역 내부의 순번은 서로 독립적이다.
`focus_handle()`은 영역 자체로 이동하거나 `restore_hidden_focus`에 전달할 handle이다.
`element(id, style, content)`는 기존 부품으로 만든 내용을 감싸는 요소를 돌려준다.
영역 자체와 자식의 포커스는 `border.focused` 테두리로 드러난다.

```rust
let region = FocusRegion::new(0, cx); // 생성 시점에 한 번
// render 시점:
region.element("contents", appearance.read(cx).snapshot(), content)
    .size_full()
```

기존 창 단위 `focus_scope`의 표면과 동작은 그대로다. 그 안에 이 영역을 둔다.
Tab/Shift+Tab은 해당 영역의 현재 프레임에 있는 자식 사이에서 순환한다.
자식들을 별도 tab group으로 묶고 앞뒤 경계 handle을 두므로, 자식 순번의 크기와
무관하게 경계를 넘지 않는다. 경계 handle은 같은 키 사건 안에서 건너뛰며 보이는
포커스 자리가 되지 않는다. 빈 영역은 영역 자체에 머문다. 동적으로 그려지거나
사라지는 부품과 탭 넘김 버튼은 GPUI가 그 프레임에 등록한 순서를 따른다.
부모가 자식 handle 목록을 모으거나 복제할 필요가 없다.

자식이 소비한 키 사건은 영역에 오지 않는다. 따라서 열린 메뉴의 Tab·Shift+Tab·Escape와
닫을 때의 복귀는 기존 메뉴 계약대로다. Ctrl/Alt/플랫폼/Fn 조합 Tab은 소비하지 않는다.
영역 사이를 옮기는 키나 영역을 숨길 때의 목적지는 부모가 정한다. 부모가 하위 트리를
숨기기 전에 `restore_hidden_focus`를 호출하는 기존 계약도 그대로다.

## T058 추가: 한 줄 입력창

여러 줄 입력과 공유하는 내부 포커스 이전 경로와 추가 키 보호는 아래 T110 절을 참조한다. 이 절의 한 줄 입력 계약은 그대로다.

| 표면 | 계약 |
|---|---|
| `install_text_input_keymap(cx) -> Result<(), String>` | 앱 바인딩 등록을 끝낸 뒤 한 번 호출. 등록 실패는 초기화 오류 |
| `TEXT_INPUT_CONTEXT`, `TEXT_INPUT_COMPOSING_CONTEXT` | `HbsTextInput`, `HbsTextInput && composing`. 키트가 input의 현재 상태에 맞춰 설정 |
| `TextInput::new(appearance, role, tab_index, window, cx)` | 빈 입력 entity. `InputTextStyle::{Ui, Content}`로 글자 역할 지정. 부모가 유한한 폭을 제공 |
| `value()`, `composition()`, `selection_utf16()` | 확정 값의 `&str`, 조합 부분의 `Option<&str>`, 선택의 UTF-16 범위 |
| `set_value(text, window, cx)` | 호출자 교체. 조합 중은 `Composing`, CR/LF 포함은 `Multiline` 오류. 비활성 입력의 초기값 설정은 허용 |
| `set_placeholder(text, window, cx)` | 줄바꿈 없는 자리표시 글자 설정. 오류 시 원래 표시 유지 |
| `set_disabled(disabled, window, cx)` | 비활성화 전에 기존 조합을 로컬 확정. 이후 사용자 입력·선택·편집·확정·취소를 받지 않음 |
| `Focusable::focus_handle` | 기존 키트 부품처럼 포커스 handle 제공 |
| `frame() -> &InputFrame` | 마지막 그리기에 제출한 외곽·내용·커서·조합 경계, 가로 넘김, 크기·자리표시·비활성·포커스 상태. OS 화면 조회가 아님 |

별도 읽기 전용 상태와 undo는 이번 접점에 없다. Enter/Escape는 호출자의 행 편집
정책을 실행하지 않고 사건만 보낸다. 코드에서 값을 읽을 때 조합 표시를 합치지 않는다.

| `TextInputEvent` | 의미 |
|---|---|
| `Changed(SharedString)` | 확정 값이 실제 바뀐 경우만. 조합 중 표시 갱신은 포함하지 않음 |
| `Confirmed(SharedString)` | 비조합 상태의 Enter. 값 저장·뷰 닫기는 호출자가 결정 |
| `Cancelled` | 비조합 상태의 Escape. 값을 자동으로 되돌리지 않음 |
| `Rejected(InputError)` | 잘못된 범위·surrogate 분리·UTF-8 경계·줄바꿈·비활성·조합 중 금지 편집·기존 조합과 다른 범위를 거절 |
| `RenderFailed(SharedString)` | 글자 그리기 실패 원인. 그리기 경로에서 IO로 기록하지 않음 |

Result를 돌려주는 설정 함수도 거절 사건을 보낸다. 호출자는 구독으로 오류를
표시하거나 Result로 처리하고, 같은 오류를 두 번 표시하지 않도록 정한다.
컴파일되는 조합은 `examples/gallery.rs`, 창 없는 제품 fixture는 `src/text_input_tests.rs`다.

### 값·조합·범위

UTF-8 표시 문자열 위에 조합 범위와 그 자리에 있던 원문을 보존한다. `value()`는
조합이 바꾼 원문을 유지한다. native replace 또는 unmark/포커스 이탈에서 조합이
확정돼야 값 변경 사건이 생긴다. 빈 COMPSTR는 표시 조합을 없애 일반 편집이 다시
가능하게 한다. 조합 중 다른 범위에 새 조합을 요청하면 `CompositionRange`로
거절한다. 기존 조합 문자열을 암묵적으로 값으로 승격시키지 않는다.

입력 handler의 모든 범위(선택, 조합, 읽기·교체, 후보 경계)는 UTF-16 코드 단위다.
조합의 선택 범위는 새 조합 문자열에 상대적이다. 내부 문자열·배치 인덱스는 UTF-8
바이트이며 변환과 검증은 `input_buffer.rs` 한 곳에 있다. 범위 역전·값 밖·surrogate
중간·문자 경계 오류는 상태를 바꾸지 않고 거절한다. 마지막 경계가 갱신되기 전에는
후보 경계를 `None`으로 답하며 임의의 0 좌표를 제공하지 않는다.

반복 unmark/로컬 확정은 삽입하지 않아 한 번만 반영된다. 같은 명시 범위를 같은
값으로 다시 replace해도 중복 삽입하지 않는다. 범위 없는 replace는 새 입력일 수
있으므로 문자열 일치로 중복을 제거하지 않는다. 따라서 정상 “한한” 입력이 남는다.

CR 또는 LF가 포함된 값·조합·붙여넣기 전체를 `Multiline`으로 거절한다. 문구는
“줄바꿈은 넣을 수 없음”이며 공백 치환·첫 줄만 삽입·기존 값 삭제를 하지 않는다.

### 키와 호출자의 등록 의무 (v2 결정 10)

**셸·실행 파일·앞으로의 뷰는 모든 앱 키 바인딩에 명시적인 문맥을 둔다. 모든
바인딩 등록을 마친 뒤 마지막에 `install_text_input_keymap`을 호출한다.** 뷰 생성자나
render 안에서 바인딩을 추가하지 않는다. 초기화 이후 추가 등록은 계약 위반이다.
여러 번 호출해도 초기화는 한 번뿐이며, 재호출로 늦은 등록을 수선하지 않는다.

키트는 그 시점의 바인딩과 연속 키의 각 접두부를 조합 문맥의 `NoAction`으로
보호한다. 완전한 연속 키도 함께 막아 첫 키가 대기열로 들어가지 않게 한다.
기존 바인딩을 삭제·복원하지 않는다. 등록 중 문맥 없는 바인딩을 발견하면
보호 등록 자체를 시작하지 않고 초기화 오류를 돌려준다.

조합 중 Enter·Escape·방향키·Backspace 등을 입력창 편집이나 확정·취소로
소비하지 않는다. 앱 바인딩은 이미 문맥으로 막혀 있고 native 경로는 열어 둔다.
`stop_propagation`을 IME 처리로 쓰지 않는다. 향후 자동완성 action도 위 등록
순서와 문맥 의무를 따른다. 부모의 원시 keydown 리스너에서 조합 키를 처리하는
우회 경로를 만들면 안 된다. 원시 입력 처리는 키트 안에 둔다는 기존 접점 4.3과 같다.

등록 의무를 어기면 보호가 깨질 수 있다. 문맥 없는 바인딩은 가장 깊은 문맥과 같은
우선순위이고, 같은 깊이에서는 나중 등록이 이긴다. 뒤에 등록된 전역 또는 입력
문맥 바인딩이 실제 action을 호출하는 진단 시험을 두었다. 임의의 전역 바인딩까지
입력창 혼자 보호한다고 약속하지 않는다. 이것은 native 완료 한계와 별개의 계약이다.

비조합 편집: Left/Right/Home/End, Shift 선택, Backspace/Delete, Ctrl+A/C/X/V.
커서·선택·삭제 단위는 Unicode scalar다. 완성형 한글 음절과 BMP 밖 문자를
쪼개지 않는다. 전체 grapheme 규약(분해형·결합 문자 묶음) 구현은 아니다.
클릭·Shift 클릭·왼쪽 버튼을 누른 이동으로 선택할 수 있다. 조합 중 Ctrl+V는
native로 넘기며 앱 clipboard를 읽지 않는다. 플랫폼이 paste callback을 직접 보내면
조합을 유지하고 `Composing`으로 거절한다(CR/LF는 먼저 `Multiline`으로 거절).

### 포커스 이전과 native 완료 한계

창의 기존 `focus_scope` 또는 `FocusRegion`을 사용한다. 조합 중 Tab/Shift+Tab은
현재 입력 handler와 포커스를 한 paint 동안 유지하고 `accepts_text_input=false`를
노출한다. 그 paint에서 예약한 다음 프레임 callback이 남은 조합을 로컬 확정한 뒤
기존 영역 순환을 실행한다. 다른 입력창 클릭도 같은 경로를 사용하고, GPUI의
기본 즉시 mouse focus는 `prevent_default`로 막는다. 창별로 현재 입력의 약한
참조만 보관하고, 파괴 시 정리한다. 입력창끼리 상대 목록을 만들지 않는다.

그 사이 native RESULTSTR가 오면 이전 입력창에 반영한다. 오지 않아도 남은 조합을
한 번 확정한다. 미완료 이전 요청 동안 다른 목적지가 요청되면 마지막 목적지를
쓰고 프레임 예약은 중복하지 않는다. native 완료 요청의 성공 응답은 없다.
외부의 직접 포커스 변경·창 비활성화는 blur/activation에서 로컬 확정한다.

**알려진 한계(결정 6):** 조합 중 창이 비활성화돼 로컬 확정한 다음 native의 늦은
RESULTSTR가 도착하면 “한한”처럼 중복될 수 있다. 로컬 unmark는 native 종료
통지가 아니며, 공개 handler에는 조합 세션/완료 응답이 없다. 위 프레임 이동도
시험에서 전달한 두 순서의 보장이지 모든 실제 IME 순서의 인증은 아니다.
같은 문자열을 지우는 필터는 정상 연속 입력을 훼손하므로 두지 않는다. 사용자
점검에서 “한” 조합 중 다른 창으로 이동·복귀한 뒤 “글”을 입력하고 메모장과
비교한다. 반례 자체를 정상 기대값으로 고정하는 시험은 없다.

### 그리기와 비용

두 글자 역할 모두 T054의 임시 `FONT_FAMILY`와 검증된 12~24 크기를 쓴다.
입력의 줄 상자는 선택한 크기의 1.5배, 좌우 여백 0.5배, 위아래 0.25배다.
테두리·커서 폭·조합 밑줄은 1 DIP. 전체 높이는 글자 크기의 2배 + 테두리 2 DIP다.
이 비율은 이 입력창의 설계값이며 다른 앱의 실측값이 아니다.

글자 `text`, 자리표시 `text.placeholder`, 비활성 `text.disabled`/
`element.disabled`/`border.disabled`, 포커스 `border.focused`, 조합 밑줄
`text.accent`, 커서·선택 `players[0].cursor/selection` 토큰을 쓴다.
포커스가 있는 비활성 입력도 포커스 테두리는 보인다.

입력/조합/모양이 바뀔 때만 글자를 배치하고 `ShapedLine`을 보관한다. render는
보관된 레이아웃을 사용한다. 단순 선택 이동·유휴 그리기는 재배치하지 않는다.
폭을 넘는 값은 한 줄에서 가로로 넘기고 현재 커서를 노출한다. 조합 전체가 폭 안에
들어가면 조합 전체도 노출하며, 조합 자체가 폭보다 길면 커서 쪽을 노출한다.
후보 경계는 현재 내용 원점·가로 넘김을 반영하고 내용 영역 안으로 제한한다.
빈 선택의 native 경계는 폭 0, 그리는 커서는 폭 1 DIP이며 위치·높이는 같다.

### gpui 근거와 확인 범위

다음은 `https://github.com/zed-industries/zed`의 고정 커밋
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0 소스다.
T004 G1~G11을 제품의 사용 지점에 대응시켰다.

| 근거 | 확인한 사실과 이 부품의 대응 |
|---|---|
| G1 `gpui_windows/src/events.rs:729–773` | RESULTSTR replace 뒤 COMPSTR mark. 두 handler로 값/조합 구분 |
| G2 같은 파일 `:88–164,658–662` | Windows END의 unmark 없음. 빈 COMPSTR에서 표식을 정리 |
| G3 `gpui/src/window.rs:2621`, `gpui_windows/src/window.rs:715` | focus/handler 교체 자체가 native 완료가 아님 |
| G4 `gpui_windows/src/events.rs:694–721,1392` | OS focus의 accepts true→false에서 CPS_COMPLETE 요청. 이전 handler를 유지 |
| G5 `gpui/src/window.rs:2008–2042,5648` | next-frame은 draw 전에 실행, 현재 focus handler만 설치. paint에서 예약 |
| G6 `gpui_windows/src/platform.rs:605,1205`, `events.rs:426–450` | 앱 처리 완료는 native 전달도 막음. 조합 키에는 stop_propagation 없음 |
| G7 `gpui_windows/src/events.rs:1572`, `keyboard.rs:148` | 한/영·한자 처리는 별도 앱 매핑 없이 native에 맡김. 실제 동작은 사용자 확인 |
| G8 `gpui_windows/src/events.rs:645–691`, `window.rs:1066`, `gpui/src/window.rs:6943` | 후보 경계·좌표 invalidation. 최신 paint 뒤 필요할 때만 invalidate |
| G9 `gpui_windows/src/events.rs:798–844`, `gpui/src/window.rs:2181,3772` | 비활성화 callback 자체는 native 완료 요청이 아님. 위 한계 유지 |
| G10 `gpui/src/elements/div.rs:2824` | track_focus mouse 기본 동작. 이전 완료 전 즉시 이동 억제 |
| G11 `gpui/src/platform.rs:2332–2395` | 입력 handler 범위는 UTF-16. buffer의 한 변환 경로 사용 |
| K1 `gpui/src/window.rs:6272,6355,6434,6507` | 바인딩 action이 keydown보다 먼저. composing 문맥으로 먼저 차단 |
| K2 `gpui/src/keymap.rs:148,215` | NoAction과 문맥·등록 순서의 우선순위. v2 호출자 의무의 근거 |

위 경로 앞에는 모두 `crates/`를 붙인다. 소스의 사실과 시험 플랫폼의 callback
순서를 실제 Windows 입력기 관찰 결과로 혼동하지 않는다.

앞의 T054 “접점 4.3 보장과 대조” 표가 U1b로 남긴 첫 줄은 이 입력창과 v2의
공동 키맵 계약으로 구현한다. 한글 조합 단계·값 사건·UTF-16·키 보호·네 포커스
이전 순서·영역 순환·클립보드·크기·가로 넘김·후보 경계는 창 없는 시험 대상이다.
실제 IME, 후보 창 위치, 한/영·한자, 글리프, 창 복귀 중복 여부는 사용자 점검이다.

호출자가 가정하면 안 되는 것: 값 변경 사건에 조합 중 글자가 들어간다, 붙여넣은
줄바꿈이 공백으로 바뀐다, Enter/Escape가 문서를 저장·복원한다, 보호 뒤 바인딩을
더해도 안전하다, 시험 플랫폼과 실제 입력기의 순서가 같다, native 완료가 확인됐다,
글꼴 fallback의 한글 face가 확정됐다.

## T068 추가: 콤보박스와 후보 목록

`combobox` 모듈은 한 줄 입력창과 떠 있는 후보 목록을 묶는다. 후보를 만드는 일은
호출자의 책임이다. 키트는 주어진 순서대로 표시하고, 입력값의 변화와 고른 후보를
알린다. 입력의 편집·조합은 기존 `TextInput` 하나가 맡는다.

### 표면과 사용하는 순서

| 표면 | 계약 |
|---|---|
| `ComboBox::new(appearance, role, tab_index, window, cx)` | `InputTextStyle`을 받는 빈 콤보박스 entity. 부모가 유한한 폭을 제공 |
| `input() -> Entity<TextInput>` | 내부 입력창. 값·자리표시·비활성 설정은 기존 입력창의 표면 사용 |
| `Focusable::focus_handle` | 내부 입력창의 handle. 목록을 열어도 바뀌지 않음 |
| `set_candidates(value, candidates, cx) -> Result<bool, ComboBoxCandidateError>` | 후보가 답하는 확정 값과 후보 묶음을 전달. 현재 값과 맞아 받으면 `Ok(true)`, 늦은 값이면 `Ok(false)` |
| `is_open()`, `active_index()` | 목록의 열림과 키보드 강조 번호. 열림 자체는 강조나 선택이 아님 |
| `open(cx)`, `close(cx)` | 목록을 열거나 닫음. 입력값을 바꾸거나 후보를 고르지 않음 |
| `frame() -> ComboBoxFrame` | 마지막 그리기의 내부 관측 자료. 실제 화면을 읽은 결과가 아님 |

`ComboBoxCandidate::new(id, label)`은 식별과 표시 글자를 받아 나머지를 비워 둔다.
필드는 다음과 같이 공개한다. 식별의 의미와 유일성은 호출자가 정하며 선택 사건은
후보 묶음 안의 번호와 그 식별을 함께 돌려준다.

| `ComboBoxCandidate` 필드 | 의미 |
|---|---|
| `id: SharedString` | 호출자의 식별 |
| `label: SharedString` | 보이는 글자 |
| `detail: Option<SharedString>` | 선택적인 한 줄 보조 글자 |
| `matches: Vec<Range<usize>>` | `label` 안에서 강조할 UTF-8 바이트 범위. 양 끝은 Unicode scalar 경계 |
| `disabled_reason: Option<SharedString>` | 비활성 이유. 있으면 표시하되 키보드 강조와 고르기에서 제외 |

권장 사용 순서는 다음과 같다.

1. 앱의 바인딩을 모두 등록하고 `install_text_input_keymap`을 호출한 뒤
   콤보박스를 만들고 `ComboBoxEvent`를 구독한다. T058의 초기화 순서를 그대로 지킨다.
2. 초기 확정 값 또는 `Changed(value)`에 해당하는 후보를 호출자가 준비한다.
   준비에 시간이 걸리더라도 시작할 때 받은 `value`를 보관한다.
3. 준비한 후보와 그 `value`를 `set_candidates`에 함께 준다. 거절 오류는 호출자가
   표시한다. `Ok(false)`는 현재 입력의 결과로 채택되지 않았다는 뜻이다.
4. `Selected { index, id }`를 받으면 호출자가 넣을 값을 정하고
   `input().update(...)`에서 기존 `TextInput::set_value`로 넣는다. 키트는 후보의
   표시 글자나 식별을 입력값으로 자동 대입하지 않는다.

호출자의 `set_value`도 확정 값 변경이다. 따라서 후보 선택으로 닫힌 뒤 호출자가
다른 값을 넣으면 새 값의 후보 목록이 다시 열릴 수 있다. 그 뒤에도 닫힌 상태가
필요한 호출자는 값 변경 사건을 처리한 후 `close`로 그 정책을 적용한다.
입력창을 `set_disabled`로 비활성화하면 목록도 닫힌다.

| `ComboBoxEvent` | 의미 |
|---|---|
| `Changed(SharedString)` | 확정 값이 바뀜. 조합 표시 변화는 포함하지 않음 |
| `Confirmed(SharedString)` | 강조된 후보 없이 Enter를 눌러 입력한 값을 그대로 확정 |
| `Cancelled` | 목록이 닫힌 상태에서 Escape를 누름 |
| `Selected { index, id }` | 존재하고 활성인 후보를 명시적으로 고름. 목록은 닫힘 |
| `OpenChanged(bool)` | 목록의 열림 상태가 바뀜 |
| `Rejected(InputError)` | 내부 입력창이 거절한 입력의 원인 |
| `RenderFailed(SharedString)` | 내부 입력창의 글자 그리기 실패 원인 |

### 키·포커스·조합

목록을 열어도 키보드 포커스는 입력창에 남는다. 강조는 목록 안의 표시 상태이며
별도의 포커스 자리가 아니다. 처음 열었을 때 강조는 없다. 후보가 하나뿐이거나
입력값과 같은 글자의 후보가 있어도 저절로 고르지 않는다.

| 키 또는 조작 | 동작 |
|---|---|
| 닫힌 상태의 Down | 목록을 엶. 첫 후보를 자동 강조하지 않음 |
| 열린 상태의 Up·Down | 비활성 후보를 건너뛰며 강조 이동. 양 끝에서 멈추고 되감지 않음 |
| 열린 상태의 PageUp·PageDown | 보이는 행 수만큼 강조 이동. 이동한 행을 노출 |
| Enter, 강조 없음 | 후보에 없는 값도 포함해 입력값 그대로 `Confirmed` |
| Enter, 강조 있음 | 강조된 후보의 `Selected`, 목록 닫힘 |
| Escape, 열림 | 목록만 닫음. `Cancelled`를 내지 않음 |
| Escape, 닫힘 | `Cancelled` |
| Tab·Shift+Tab | 목록을 닫고 기존 `FocusRegion` 또는 `focus_scope`의 순환을 따름. 후보를 고르지 않음 |
| Left·Right·Home·End·Backspace 등 | 기존 입력창의 편집 동작 |
| 후보 hover | 그 행의 hover 모양만 바뀜. 키보드 강조는 유지 |
| 활성 후보 클릭 | 클릭한 후보의 `Selected`, 목록 닫힘 |
| 비활성 후보 클릭 | 아무 후보도 고르지 않음 |
| 바깥 클릭·포커스 이탈·비활성화 | 목록 닫힘 |

입력창이 조합 중이거나 포커스 이전 완료를 기다리는 동안 콤보박스의 키 리스너는
반응하지 않는다. Enter·Escape는 입력창이 이미 이 조건을 지키며, 나머지 키는
콤보박스 내부 리스너가 같은 상태를 확인한다. 조합 중 Tab은 T058의
`after_composition`을 거쳐 이전하고, 이전 후 목록은 닫혀 있다. 조합을 확정한 뒤
다음 방향키부터 다시 목록을 조작할 수 있다.

콤보박스용 앱 바인딩은 등록하지 않는다. Enter·Escape는 입력창의 사건으로 받고,
후보 이동은 키트 안의 리스너로 받는다. T058의 `NoAction` 보호 목록과 등록 순서를
바꾸지 않는다. 조합 키에 `stop_propagation`을 적용해 native 처리를 대신하지 않는다.
시험 플랫폼의 handler와 키 사건으로 확인한 순서를 실제 Windows 입력기의 동작과
같다고 간주하지 않는다. 실제 한글 조합과 후보 창은 사용자 확인 대상이다.

### 늦은 후보와 범위 오류

확정 값이 바뀌면 이전 값의 후보와 강조를 현재 값에 사용하지 않는다. 현재 값에
맞는 후보가 아직 없으면 열린 목록은 **찾는 중**, 맞는 후보 묶음이 비어 있으면
**후보 없음**을 표시한다. 두 상태는 다르며 모두 입력값 그대로 확정할 수 있다.

예를 들어 값 A에 대한 후보가 준비되는 사이 입력이 B가 되었다면, A와 함께 도착한
후보는 B의 후보로 보이지 않는다. B에 대한 후보가 도착하면 바로 표시한다. 키트는
검색·필터·정렬을 하지 않고, 같은 값에 대해 호출자가 새 후보를 주면 그 순서와
내용을 사용한다. 값 비교는 문자열 동일성이다. 요청 세대 번호나 서로 다른 요청의
완료 순서를 추정하지 않으므로, 같은 값의 여러 요청 사이 순서는 호출자의 몫이다.

한 번 받은 후보는 그때의 확정 값 상태에 묶인다. A의 후보를 받은 뒤 입력이
A→B→A로 바뀌어도 예전 A 후보가 되살아나지 않는다. 새 A 상태에 대해 다시 후보를
공급할 때까지 **찾는 중**이다. 다만 새 공급의 값 인자가 현재 문자열 A와 같으면
받으므로, 서로 다른 비동기 요청의 A 응답을 구별하는 책임은 여전히 호출자에게 있다.

호출자는 같은 update 안에서 입력값을 바꾸고 그 최종 값의 후보를 바로 공급할 수
있다. 그 안에서 값이 여러 번 바뀌었더라도 최종 상태에 받은 후보는 뒤늦게 전달되는
앞선 `Changed` 사건 때문에 무효화되지 않는다. 후보 묶음을 교체하면 이전에 그렸던
행의 클릭은 새 묶음의 같은 번호를 선택하지 않는다. 이전 묶음에서 누른 뒤 새
묶음에서 마우스를 놓은 경우도 후보를 고르지 않는다.

일치 범위는 `label`의 UTF-8 바이트 위치를 사용하지만 임의 바이트에서 글자를
나누지 못한다. 범위 역전, 글자 밖의 위치, scalar 중간, 정렬되지 않거나 겹친 범위는
원인을 담은 `ComboBoxCandidateError`다. 오류는 후보 번호와 원인을 구분할 수 있게
제공하며 잘라 맞추지 않는다. 후보 묶음 전체를 먼저 검증하므로 오류가 나면 이전
후보와 강조가 그대로 남는다. 이 범위는 입력 handler가 사용하는 UTF-16 범위와
별개다.

오류의 `index`는 후보 번호이고 `kind: ComboBoxCandidateErrorKind`는
`Multiline`, `MissingDisabledReason`, `ReversedRange`, `OutsideLabel`,
`CharacterBoundary`, `RangeOrder` 중 하나다. 호출자는 `kind`로 분기하고
`Display` 또는 `kind.message()`로 원인을 표시한다. 오류 문구를 비교해 종류를
판별할 필요가 없다. 표시 글자·보조 글자·비활성 이유의 줄바꿈은 `Multiline`,
비활성 이유가 공백뿐이면 `MissingDisabledReason`으로 거절한다.

### 그리기·비용·접점 보장

목록은 입력창 아래의 떠 있는 층에 그리고, 아래 공간이 모자라면 위로 옮긴다.
나중에 그린 형제보다 위에 있으며 목록을 통해 아래 요소를 클릭하지 못한다.
폭은 입력창 폭과 키트 메뉴 폭 중 큰 값이다. 창 높이에 맞춰 실제 viewport를 줄이며
후보 자체를 잘라 버리지 않는다.

행 높이는 **3.5rem**, 목록 내용 높이의 상한은 **21rem**으로 최대 여섯 행이다.
좌우 여백은 **0.5rem**, 위아래 여백은 **0.25rem**, 테두리는 **1 DIP**다.
이 값들은 이 부품의 코드 상수로 정한 설계값이며 다른 앱의 실측값이 아니다.
글꼴 크기 12·16·24에서 행·여백·목록 높이가 함께 비례한다.

배경은 `elevated_surface.background`, 경계는 `border`, 키보드 강조와 hover는
기존 `ghost_element` 계열, 글자는 `text`·`text.muted`·`text.disabled`를 쓴다.
일치 범위는 색에 더해 글자 모양으로 구분한다. 보조 글자와 비활성 이유도 행 안에
표시한다. 강조 행을 바꾸거나 글꼴 크기를 바꾸면 그 행이 보이도록 넘긴다.

후보 검증과 이동용 인덱스 준비는 후보를 공급할 때 한다. render에서 후보 전체를
순회·정렬·복제하지 않는다. `uniform_list`가 요청하는 범위와 대표 행 측정에 필요한
작은 상수만큼만 행을 만든다. 후보가 5만 개여도 프레임의 행 생성·관측 자료 크기는
보이는 범위에 비례한다. 전체 후보 보관과 교체 시 검증 비용은 후보 수에 비례한다.

| `interfaces.md` 4.3의 보장 | 이 부품의 대응 |
|---|---|
| 하나의 텍스트 편집·IME 처리 | 기존 `TextInput` 사용, 조합과 이전 대기 중 후보 키 억제 |
| 키보드 조작과 보이는 포커스 | 입력창 포커스 유지, 명시적 후보 강조와 키 표 |
| 보이는 항목 수에 비례하는 목록 | 가상 행과 프레임의 행 생성·배치 관측 |
| 색·치수 토큰, 색만으로 구분하지 않음 | 기존 테마 토큰, rem 치수, 일치 범위의 글자 모양 |
| 입력 처리의 키트 집중 | 입력 사건과 키트 내부 리스너, 앱 바인딩 추가 없음 |
| 다른 패키지와 무관한 일반 부품 | 후보 내용·식별·필터·정렬·선택 후 값은 호출자가 결정 |

호출자가 가정하면 안 되는 것: 키트가 후보를 거르거나 정렬한다, 목록을 열면 첫
후보가 골라진다, 후보를 고르면 입력값이 바뀐다, 조합 중 글자가 `Changed`에 들어가
그 글자로 후보를 찾을 수 있다, 앱 바인딩으로 콤보박스의 키를 바꿀 수 있다,
같은 값의 여러 요청 사이에서 가장 최근 요청을 키트가 알아낸다.

일반 낱말을 거르는 컴파일 가능한 조합은 기존 `examples/gallery.rs`에 있다.
실제 한글 입력기·hover·클릭·위쪽 배치·긴 목록 넘김·두 테마·12/16/24 크기는
견본의 사용자 점검 대상이다. 창 없는 시험은 내부 사건과 그리기 기록을 확인한다.

## T071 추가: 스크롤 막대

`scrollbar` 모듈은 기존 스크롤에 붙이는 포인터 조작 수단이다. 내용 위에 겹쳐
그리며 배치 폭을 차지하지 않는다. 넘치는 내용이 있으면 늘 보이고, 내용이 보이는
크기 안에 들거나 보이는 크기가 0이면 그리지 않는다. 애니메이션·자동 숨김·타이머는 없다.

### 표면과 조합

| 표면 | 계약 |
|---|---|
| `ScrollAxis::{Vertical, Horizontal}` | 이동 축 |
| `ScrollSource::from(ScrollHandle)` | 일반 영역의 기존 handle을 공유 |
| `ScrollSource::from(UniformListScrollHandle)` | 고정 높이 목록의 공개 `base_handle`을 공유 |
| `Scrollbar::new(axis, source)` | 한 축의 지속 상태. 생성·교체 시점에 한 번 만들고 보관 |
| `Scrollbar::element(style)` | 그 프레임의 모양으로 그릴 절대 위치 요소. 스크롤하는 내용 밖의 같은 `relative` 부모에, 스크롤 영역 **뒤**의 자식으로 추가 |
| `Scrollbar::frame()` | 마지막 paint에 제출한 `Option<ScrollbarFrame>`. 트랙·손잡이·누르는 경계, 내용/보이는 크기·양의 오프셋, 실제 색·토큰·선 폭·끌기 여부 |
| `Scrollbar::clear()` | 소유 영역을 빈 상태 등으로 교체해 그리지 않을 때 끌기와 이전 그리기 기록을 정리 |
| `VirtualList::set_scrollbar(enabled, cx)` | 기존 목록에 세로 막대 켜기/끄기. 기본은 꺼짐, 기존 생성 서명·행 폭·선택·포커스 순서 유지 |
| `VirtualList::scrollbar_frame()` | 목록 막대의 마지막 그리기 기록. 꺼짐·빈 목록·넘치지 않음이면 `None` |

목록 생성 뒤 `list.update(cx, |list, cx| list.set_scrollbar(true, cx));`로 켠다.
`cx.new` 안에서는 만든 값에 `list.set_scrollbar(true, cx);`를 호출한다.
막대를 켠 목록에는 기존 Up/Down/Home/End에 PageUp/PageDown 이동도 제공한다.
한 페이지는 현재 보이는 높이를 행 높이로 나눈 정수 행 수(최소 한 행)이며 선택한
행을 기존 `scroll_to_item`으로 노출한다. 막대를 끈 목록의 키 동작은 바꾸지 않는다.

일반 영역에서는 handle과 막대를 생성 시점에 보관한다. 매 프레임 새 handle이나
새 막대를 만들지 않는다. `style`은 기존 `UiAppearance`의 스냅샷이다.

```rust
// 생성 시점
let scroll = gpui::ScrollHandle::new();
let vertical = Scrollbar::new(ScrollAxis::Vertical, scroll.clone());
let horizontal = Scrollbar::new(ScrollAxis::Horizontal, scroll.clone());
// render: 부모는 유한한 크기를 주고, 사용하지 않는 축의 막대는 생략한다.
div().relative().size_full()
    .child(div().id("area").size_full().overflow_scroll()
        .track_scroll(&scroll).child(content))
    .child(vertical.element(style))
    .child(horizontal.element(style))
```

막대 요소는 반드시 소유 영역 다음에 둔다. GPUI는 영역의 prepaint에서 현재 크기와
최대 오프셋을 갱신하고 `scroll_to_item`을 적용한다. 그 뒤 막대 prepaint가 같은
프레임의 `bounds`, `max_offset`, `offset`을 읽는다. 전체 크기는 보이는 크기 +
최대 오프셋이다. 이 순서로 휠·키·선택·항목 수·글꼴 크기 변경의 다음 프레임에
손잡이가 일치한다. 일반 영역에서 직접 `set_offset`한 호출자는 기존처럼 그리기를
갱신해야 한다. 소유 영역과 같은 부모의 clipping 안에 두며, 막대 자체를 스크롤
내용의 자식으로 넣지 않는다. 두 축의 모서리가 겹치면 나중에 그린 축이 입력을 받는다.

출처를 묶는 경계는 `ScrollSource`다. 현재 두 출처는 같은 `ScrollHandle`을 쓰므로
이 handle만 보관한다. 가변 높이 목록을 추가할 때 이 내부에 해당 어댑터를 더하고
크기 읽기·오프셋 쓰기를 분기할 수 있다. 지금은 `ListState` 구현이나 전체 높이
추정·순회가 없다. 그 목록의 첫 배치·너비 변경 O(N) 문제도 여기서 해결했다고
주장하지 않는다(T007 r1/r2).

### 조작·치수·그리기

| 조작 | 동작 |
|---|---|
| 손잡이 누르고 끌기 | 포인터 1 DIP당 `(전체−보이는 크기)/(트랙−손잡이)` DIP 이동. 트랙 밖에서도 왼쪽 버튼을 놓을 때까지 계속하고 양 끝에서 멈춤 |
| 트랙의 손잡이 바깥 누르기 | 그 방향으로 보이는 크기 한 페이지 즉시 이동. 누르고 있어도 반복하지 않음 |
| 내용 또는 막대 위 휠 | 기존 목록/영역의 휠 처리가 같은 handle을 이동 |
| 키보드 | 소유 목록/영역의 키가 담당. 막대는 focus handle·Tab 자리·키 리스너 없음 |
| 항목이 사라짐·빈 영역 | 손잡이 없음. 진행 중 끌기를 정리 |

손잡이 길이는 `트랙 × 보이는 크기 / 전체 크기`, 최소 **2rem**, 최대 트랙 길이다.
위치는 `오프셋/(전체−보이는 크기) × (트랙−손잡이)`다. 오프셋은 소유 handle
하나에만 있고 막대는 끌기의 직전 포인터 좌표만 보관한다. 극히 작은 영역에서
최소 길이가 트랙 전체를 채우면 끌 여유가 없어 포인터 이동은 하지 않으며 기존
키와 휠을 쓴다. 손잡이·트랙 계산은 항목 수와 무관한 상수 시간이다.

누르는 폭 **0.5rem**, 보이는 두께 **0.375rem**, 최소 길이 **2rem**, 선 **1 DIP**다.
부모 폭 자체가 표적보다 작으면 폭을 부모 안으로 제한한다. 1rem은 UI 글꼴 크기이며
이 수치는 T071 결정 5와 ST-3에 따른 자체 설계값이다. 실제 높은 DPI 픽셀 모양은
사용자 확인 대상이다. 기본 손잡이 바탕은 반투명이라 내용이 비친다.

| 그리는 부분 | 토큰 |
|---|---|
| 손잡이 바탕 | `scrollbar.thumb.background` |
| 손잡이 hover·끄는 중 | `scrollbar.thumb.hover_background` |
| 손잡이 테두리 | `scrollbar.thumb.border` |
| 트랙 바탕·테두리 | `scrollbar.track.background`, `scrollbar.track.border` |

끄는 동안 hover 토큰 사용, 겹쳐 그림, 항상 보임, 트랙 한 번 누르기는 우리가 정한
동작이다. 다른 앱과 같다고 주장하지 않는다. `ScrollbarFrame`은 같은 paint에
제출한 값이며 실제 화면이나 다른 창을 조회한 자료가 아니다.

### 접점 4.3 보장과 확인 범위

| 보장 | 이 부품의 대응 |
|---|---|
| 키보드 조작과 보이는 포커스 | 막대는 키로 옮길 수 있는 기존 스크롤의 보조 포인터 수단. 소유 영역이 키와 포커스 표시를 제공하며 끌기가 이를 바꾸지 않음 |
| 보이는 항목 수에 비례하는 목록 | 막대 계산 O(1), 끌기는 오프셋만 변경. 행 생성은 기존 가상 목록의 보이는 범위 |
| 토큰·치수 | 기존 다섯 토큰, rem 상수와 1 DIP 선. 새로운 상태 의미를 색만으로 표시하지 않음 |
| 원시 입력 집중·일반 부품 | 포인터 처리는 키트 안, 일반 의존 gpui 하나. 텍스트·IME에는 관여하지 않음 |

일반 영역 호출자는 키보드 이동과 포커스 표시를 갖춰야 한다. `gallery.rs`의 일반
영역 견본이 방향키·PageUp/PageDown·Home/End와 두 축의 막대를 함께 보여 준다.
`src/scrollbar_tests.rs`는 한 사건 뒤 한 프레임의 기하, 끌기·휠·트랙·포커스 순환,
두 테마·12/16/24 글꼴·빈 영역과 5만 행 생성 상한을 검증하는 재사용 가능한 fixture다.

호출자가 가정하면 안 되는 것: 막대가 포커스를 받는다, 자기 오프셋을 따로 쥔다,
트랙을 누르고 있으면 반복한다, 손잡이가 잠시 뒤 숨는다, 일반 영역의 키 이동을
막대가 설치한다, 항목 수만으로 가변 높이 목록의 전체 높이를 안다, 시험 플랫폼의
프레임 CPU 시간이 실제 Windows 창의 프레임 시간과 같다. 실제 끊김·색·잡기 쉬움·
높은 DPI는 견본의 사용자 확인이 필요하다.

## T110 추가: 대화용 여러 줄 입력

`TextArea`는 대화 입력에 쓰는 별도 entity다. 기존 `TextInput`과 `TextInputEvent`의
표면·줄바꿈 거절·편집 키 24개는 그대로이며, 콤보박스도 기존 한 줄 입력을 쓴다.
대화의 전송, 대기열, 취소 요청과 입력 비우기는 호출자가 결정한다. 이 부품은
그 동작을 요청하는 사건과 현재 확정 값을 제공한다.

### 표면과 사건

| 표면 | 계약 |
|---|---|
| `TextArea::new(appearance, role, tab_index, window, cx)` | 빈 여러 줄 입력. `InputTextStyle::{Ui, Content}` 사용. 부모는 유한한 폭을 제공 |
| `value() -> &str` | 조합을 제외한 확정 값. 줄바꿈은 LF |
| `composition() -> Option<&str>` | 값과 분리된 현재 조합 문자열 |
| `selection_utf16()` | 표시 문자열에서의 UTF-16 선택 범위 |
| `set_value(text, window, cx) -> Result<(), InputError>` | 전체 교체. CRLF·CR 정규화와 크기 검증 뒤 반영. 조합 중은 `Composing`. 비활성 상태의 호출자 교체는 허용 |
| `set_placeholder(text, window, cx) -> Result<(), InputError>` | 한 줄 자리표시 글자. CR/LF는 `Multiline`, 64KiB 초과는 `TooLarge`. 거절 시 이전 표시 유지 |
| `set_disabled(disabled, window, cx)`, `is_disabled()` | 전환 전 남은 조합 로컬 확정. 비활성 동안 사용자 편집·선택·보내기·취소 거절 |
| `Focusable::focus_handle` | 기존 키트 포커스 순환에 넣을 handle |
| `frame() -> &TextAreaFrame` | 마지막 그리기에 제출한 내부 관측 자료. 실제 화면이나 OS 창을 읽지 않음 |
| `TEXT_AREA_MAX_BYTES` | 정규화한 UTF-8 값과 조합 표시의 상한, 65,536바이트 |

| `TextAreaEvent` | 의미 |
|---|---|
| `Changed(SharedString)` | 확정 값이 실제 바뀜. 조합 표시만 바뀌면 발생하지 않음 |
| `Submitted(SharedString)` | 비조합 Enter의 보내기 요청. 값을 비우거나 전송하지 않음 |
| `Cancelled` | 비조합 Escape의 취소 요청. 값을 복구하거나 지우지 않음 |
| `Rejected(InputError)` | 잘못된 범위, surrogate 분리, UTF-8 경계, 비활성, 조합 중 금지 편집, 조합 범위 불일치, 크기 상한 등의 원인 |
| `RenderFailed(SharedString)` | 글자 그리기 실패 원인 |

설정 함수도 거절 사건을 낸다. 호출자는 Result와 구독 가운데 오류 표시 경로를
정해 같은 실패를 두 번 표시하지 않는다. Enter/Escape를 누른 채 생기는 반복
keydown은 보내기/취소 사건을 반복하지 않는다. 빈 값의 보내기 허용 여부는 호출자가
판단한다. 별도의 읽기 전용 상태, undo, 자동완성, 서식과 UIA 지원은 이 표면에 없다.

### 값·크기·UTF-16

모든 들어오는 값의 CRLF는 LF 하나로, 홀로 있는 CR도 LF 하나로 바꾼다.
`set_value`, 붙여넣기와 native 교체/조합에 같은 규칙을 적용하며, 탭과 다른 제어
문자를 포함한 나머지 글자는 바꾸지 않는다. 대화 글은 테스트 문서가 아니므로 파일의
원문 바이트 보존(I1, WU-7)과 다른 계약이다. 화면에서 감싼 줄은 값에 LF를 넣지 않는다.

**[출발점] 64KiB 상한**은 긴 대화 초안도 편집하면서 전체 문자열과 조합 표시,
줄 배치의 비용을 제한하기 위한 Studio 자체 설계값이다(ST-3). 외부 에이전트의
토큰·전송 한도라는 뜻은 아니다. 정규화한 뒤 교체 범위를 반영한 전체 UTF-8
크기로 검사한다. 확정 값과 조합 표시가 모두 이 한도 안에 있어야 한다.
넘는 입력은 `InputError::TooLarge { limit: 65_536 }`와 거절 사건으로 전체 거절한다.
일부분만 넣거나 선택/기존 값/조합을 먼저 지우지 않는다. 새 설정·환경 변수·상한
조정 API는 두지 않는다. 기존 한 줄 입력은 새 오류를 사용하지 않는다.

조합 모델과 UTF-16↔UTF-8 변환은 한 줄 입력과 `input_buffer.rs`를 공유한다.
선택·조합·교체·후보 경계의 공개 handler 범위는 UTF-16 코드 단위다. 범위 오류는
상태를 바꾸지 않고 거절한다. 조합의 선택 범위는 들어온 조합 문자열에 상대적이며
줄바꿈 정규화 뒤의 위치로 함께 옮긴다. 둘째 줄 이후와 BMP 밖 문자도 같은 경로를 쓴다.
커서·선택·삭제는 Unicode scalar 단위다. 완성형 한글과 surrogate 쌍을 쪼개지 않지만
전체 grapheme 묶음 편집을 제공한다고 주장하지 않는다.

조합 중 Ctrl+V는 native에 넘긴다. 플랫폼이 paste callback을 직접 보내면
`Composing`으로 거절하고 조합을 그대로 둔다. native replace/unmark 또는 포커스
이탈에서 확정된 후에만 `Changed`가 발생한다. 빈 조합과 반복 unmark의 처리,
정상 반복 입력을 문자열 일치로 제거하지 않는 규칙은 T058과 같다.

### 키와 보호 문맥

다음 표는 활성·비조합 상태의 동작이다.

| 키 또는 조작 | 동작 |
|---|---|
| Enter | 현재 확정 값의 `Submitted` 한 번. 값 유지 |
| Shift+Enter | 현재 선택을 LF 하나로 교체하거나 커서에 LF 삽입 |
| Escape | `Cancelled` 한 번. 값 유지 |
| Left·Right | Unicode scalar 앞뒤 이동. Shift가 없고 선택이 있으면 해당 선택 끝으로 이동 |
| Up·Down | 감싼 **시각 줄** 사이 이동. 연속 세로 이동에서 목표 x를 유지하고 짧은 줄에서는 가까운 문자 경계를 선택 |
| Home·End | 현재 시각 줄의 시작·끝 |
| Ctrl+Home·Ctrl+End | 전체 값의 시작·끝 |
| Shift + 이동 키 | 기존 anchor에서 선택 확장. Ctrl+Shift+Home·End 포함 |
| Backspace·Delete | 선택 또는 앞뒤 scalar 삭제. 논리 줄 경계에서는 LF 삭제 |
| Ctrl+A/C/X/V | 전체 선택/복사/잘라내기/붙여넣기 |
| 클릭·Shift 클릭·왼쪽 끌기 | 감싼 줄과 스크롤을 반영한 커서 배치/선택 확장 |
| Tab·Shift+Tab | 탭 문자를 넣지 않고 기존 `focus_scope`/`FocusRegion`의 순환으로 이동 |
| Ctrl+Enter, PageUp·PageDown 등 쓰지 않는 키 | 앱 바인딩에 전달 |

조합 또는 포커스 이전 대기 중에는 Enter·Shift+Enter·Escape·방향키·Backspace를
입력 부품이 소비하지 않는다. Enter/Shift+Enter는 native 조합 확정 경로로만 가며
보내기 사건과 줄바꿈을 만들지 않는다. `stop_propagation`을 IME 처리로 쓰지 않는다.

새 부품은 `HbsTextInput HbsTextArea` 문맥을 함께 갖고, 조합/이전 대기 중에는
`composing`도 갖는다. 따라서 기존 `HbsTextInput && composing` 앱 키 보호가 적용된다.
`install_text_input_keymap`이 기존 등록을 끝낸 뒤 추가로 보호하는 키는
`shift-enter`, `ctrl-home`, `ctrl-end`, `ctrl-shift-home`, `ctrl-shift-end`이며,
이 다섯 키의 `NoAction`은 **`HbsTextArea` 문맥에만** 있다. 한 줄 입력의 문맥에
새 바인딩을 넣지 않는다. 실행 파일이 부를 새 설치 함수도 없다.

T058의 모든 앱 바인딩에 문맥을 두고 키트 보호를 마지막에 설치하는 의무,
문맥 없는 등록의 원자적 거절, 재호출의 불변성은 그대로다. 비조합 상태에서는
셸 키가 기존 action으로 잡히고, 조합 중에는 막힌다. 보호 이후 추가 바인딩이나
부모의 원시 keydown 우회까지 막아 주는 계약은 아니다.

### 높이·감기·스크롤과 관측

최소 높이는 **4 시각 줄**이다(`ux.md` 8.1, `zed-reference.md` 4.1).
**[출발점] 최대 12 시각 줄**까지 늘고 그 뒤 세로로 넘긴다. 이는 작성 공간과
대화 기록 공간을 함께 남기기 위한 이 키트의 설계값이며 Zed의 최대 높이 실측값이
아니다. 최소·최대는 고정 코드 상수이고 호출자 설정은 두지 않는다.

폭을 넘는 논리 줄은 내용 폭에서 Unicode scalar 경계로 감싼다. 공백 없는 긴
글도 감싸며 단어 경계의 우선 처리나 하이픈 삽입은 하지 않는다. 가로 스크롤은 없다. 줄 높이는 선택한
글자 크기의 1.5배이고, 입력·이동·붙여넣기 뒤에는 커서가 보이도록 세로 위치를
맞춘다. 조합 전체가 내용 높이에 들어가면 함께 노출하고, 그보다 길면 커서 쪽을
보인다. 휠과 T071의 세로 `Scrollbar`가 같은 스크롤 handle을 사용한다.
막대는 Tab 자리를 만들지 않고 키보드 포커스를 옮기지 않는다.

커서·선택·조합 밑줄과 native 후보 경계는 감싼 줄과 세로 오프셋을 반영한다.
후보 경계는 내용 영역 안으로 제한한다. 여러 시각 줄에 걸친 범위의
`bounds_for_range`는 첫 번째 시각 줄의 경계 하나를 반환하며,
`selection_bounds_for_range`는 보이는 각 시각 줄의 경계를 반환한다. 마지막 유효 paint 이전에는
`bounds_for_range`가 `None`이며 임의의 0 좌표를 주지 않는다.
자리표시, 포커스, 비활성, 커서·선택·조합의 색은 T058과 같은 테마 토큰을 쓴다.

| `TextAreaFrame` 필드 | 관측 내용 |
|---|---|
| `bounds`, `viewport` | 외곽과 내용 영역 |
| `visual_lines`, `visible_lines` | 전체 시각 줄 수와 보이는 줄의 0-based 반열린 범위 |
| `painted_lines` | 그 프레임에 그린 줄 수. 보이는 범위 밖의 줄을 그리지 않음 |
| `scroll` | 양수 세로 넘김 거리 |
| `caret` | 그린 커서 경계 |
| `selection`, `composition` | 보이는 각 시각 줄의 선택·조합 경계 |
| `font_size`, `placeholder`, `disabled`, `focused` | 적용 글자 크기와 그리기 상태 |

### 포커스 이전·비용·확인 범위

한 줄/여러 줄 입력을 창별 현재 입력의 공통 약한 참조에 등록한다. 조합 중
Tab·Shift+Tab·다른 입력 클릭은 이전 handler를 한 paint 유지하고 native 확정
결과를 받을 기회를 준 뒤 다음 프레임에 남은 조합을 로컬 확정한다. 두 종류 사이를
옮겨도 값 확정은 한 번이다. 같은 여러 줄 입력의 다른 줄 클릭도 이 경로를 쓴다.
비활성 전환은 조합을 로컬 확정한 뒤 사용자 편집을 막는다.

**알려진 한계:** T058 결정 6의 창 비활성화 뒤 늦은 RESULTSTR 중복 가능성은
여러 줄에도 남는다. 공개 handler에는 native 조합 세션 식별·완료 응답이 없으며,
문자열 일치로 지우면 정상 반복 입력을 훼손한다. 시험 플랫폼의 callback 순서를
실제 Microsoft 한국어 입력기의 순서나 native 완료 인증으로 간주하지 않는다.

문자 배치는 논리 줄 단위로 보관한다. 값·조합 표시·모양·폭이 바뀌면 필요한 줄을
다시 배치하며, 변하지 않은 논리 줄은 재사용한다. 같은 내용의 논리 줄은 빈 줄을
포함해 배치를 공유하고 사라진 내용의 캐시는 버린다. 조합 밑줄·선택·커서는 별도 기하로
그린다. render는 보관한 배치를 쓰고 유휴·단순 커서 이동으로 글자를 다시 배치하지
않는다. paint는 보이는 줄만 사용하고 관측 경계도 보이는 줄 수에 비례한다.
64KiB 값에서 한 글자 처리와 그리기의 TestPlatform 관측 시간은 T110 작업 기록에
있다. 이것으로 실제 Windows의 R2/R6 충족을 단정하지 않는다.

사용 예는 `examples/gallery.rs`의 UI/내용 글꼴 입력 두 개다. 확정 값·조합은
분리하고 줄바꿈은 `\n`/`\r`로 보인다. 보내기/취소 횟수와 마지막 사건 값을 남겨
조합 중 Enter와 다음 Enter를 비교할 수 있다. 긴 값은 라벨의 툴팁으로 볼 수 있고,
견본 넣기/비우기/비활성 버튼은 호출자 설정의 예다. 파일이나 실제 대화로 전송하지 않는다.

창 없는 재사용 fixture는 `src/text_area_tests.rs`, 순수 조합·범위·크기 시험은
`src/input_buffer.rs`에 있다. 갤러리의 추가 시험은 사건 기록과 숨겨진 포커스 복귀를
검증하며 기존 한 줄/콤보박스 시험은 그대로다. 실제 한글 조합, 한자 후보 위치,
150% DPI의 글리프·감기, 휠/막대의 체감, 창 비활성화 후 복귀는 **사용자 확인 필요**다.
UIA나 화면 낭독기 지원은 이 작업의 확인 범위에 없다.
