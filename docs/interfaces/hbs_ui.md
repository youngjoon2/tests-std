# 위젯 키트·테마 — 접점 3 제안

T054의 첫 제안이다. 일반 의존은 고정된 `gpui` 하나이며 다른 워크스페이스 패키지를
참조하지 않는다. 파일·네트워크·환경 변수 접근이 없다. 아래 예제는
`crates/hbs_ui/examples/gallery.rs`에 컴파일되는 조합으로 제공한다.

## 표면과 조합

| 표면 | 역할 |
|---|---|
| `UiAppearance` | 창별 모드, OS 밝기, 두 글꼴 크기. `new` 또는 `defaults`로 만든 entity |
| `UiStyle` | 한 번의 그리기에 쓰는 `Theme`와 `UiMetrics`의 값 묶음 |
| `ThemeMode`, `Theme`, `Token`, `OptionalToken` | system/light/dark, One 한 쌍, 빠짐없는 색 값과 없는 값의 구분 |
| `FontSize`, `UiMetrics`, `FONT_FAMILY` | 범위가 검증된 크기와 rem 치수·글꼴 |
| `Icon` | 원본 SVG 13개. 색은 `Token`을 받아 칠함 |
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
**S2 결정 전의 임시 값**이며 글꼴을 번들하지 않는다. OS의 글꼴 대체 선택을 보장하지 않는다.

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
`circle-check`, `info`, `chevron-left`, `chevron-right`의 `.svg` 13개다.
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

| 해당 줄 | 이 제안 |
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
