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

## T058 조사: 입력창의 키 전달 계약 — 미완료

T058 r1은 입력창의 공개 표면을 아직 제안하지 않는다. `interfaces.md` 4.3의
첫 줄(텍스트 편집·IME)은 여전히 미완료다. 조합 중 편집 키를 입력기에 넘기는 것과
그 키에 연결된 다른 앱 동작을 막는 것을 함께 보장할 공개 API 구성이 필요하다.
`crates/hbs_ui/src/input_routing_tests.rs`는 이 문제의 창 없는 재현이다.
실제 입력기를 실행하거나 Windows의 실제 사건 순서를 관찰한 시험이 아니다.

### 확인한 경로와 제약

고정 gpui 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`에서 다음을 확인했다.
경로는 모두 `https://github.com/zed-industries/zed` 기준이며 Apache-2.0이다.

| 근거 | 확인한 사실 |
|---|---|
| `crates/gpui/src/window.rs:6355`, `:6434`, `:6507` | keystroke interceptor → 키 바인딩의 action → keydown 리스너 순서. 조합 중이라는 이유만으로 바인딩을 건너뛰지 않음 |
| `crates/gpui/src/window.rs:6272` | `prefer_character_input`이 참이고 handler가 입력을 받을 때만 `CharacterInput` 우선순위. 조합 여부를 이 함수에서 검사하지 않음 |
| `crates/gpui_windows/src/events.rs:1645` | `process_key`는 문자 결과가 없거나 제어 문자이면 `prefer_character_input=false`를 돌려줌 |
| `crates/gpui_windows/src/events.rs:426`, `crates/gpui_windows/src/platform.rs:1205`, `:605` | `propagate=false`는 키 처리가 끝났다는 뜻. 이 경우 native TranslateMessage/DispatchMessage 경로도 건너뜀 |
| `crates/gpui/src/app.rs:2716`, `:2767` | interceptor에서 `stop_propagation`은 action을 막지만 위 native 전달도 막음. `prevent_default`는 그 전달을 분리하는 API가 아님 |
| `crates/gpui/src/keymap.rs:148`, `:215` | `NoAction`은 우선순위가 낮은 바인딩을 억제함. 문맥 없는 바인딩은 가장 깊은 문맥과 같은 깊이이고, 같은 깊이에서는 나중 등록이 이김 |

T004 방식처럼 조합 중 keydown에서 반환하면 입력창 자체의 편집은 막히지만,
그보다 먼저 실행되는 다른 action을 막지는 못한다. 리스너나 interceptor에서
전파를 중단하면 native 전달이 막힌다. `NoAction`은 **앞서 등록된 부모 문맥의
단축키**에는 동작하나, 나중 등록된 전역 단축키까지 입력창 단독으로 막지는 못한다.

따라서 이 조사로 공개 API를 통한 모든 설계가 불가능하다고 결론내리지 않는다.
호출자의 키맵 문맥·등록 순서를 포함하는 공동 계약이 필요할 수 있다. 예를 들어
관련 바인딩이 조합 문맥을 명시적으로 제외하도록 하는 방법은 입력창뿐 아니라
바인딩을 등록하는 쪽의 계약으로 정해야 한다. 승인 없이 그 의무를 호출자에게
추가하거나 앱 전체 키맵을 지우고 다시 등록하지 않는다. 지시서의 매니저 결정 1에
따라 이 지점에서 구현을 중단하고 보고한다. gpui 변경·직접 플랫폼 호출은 없다.

### 별도로 남는 native 완료 한계

T058 매니저 결정 6의 기존 한계도 해결되지 않았다. 조합 중 창 비활성화로 로컬
확정한 뒤 native RESULTSTR가 늦게 오면 같은 음절이 중복될 수 있다. 로컬 unmark는
native 조합 종료를 보증하지 않으며, 공개 handler에 완료 결과/조합 세션 식별 통지가
없다(T004 G4·G9). 같은 문자열을 지우는 방식은 정상적인 연속 입력을 손상시킨다.
이 잘못된 결과를 기대값으로 고정하는 시험은 추가하지 않았다. 제품 입력창이
구현되면 사용자 점검에서 “한” 조합 중 다른 창으로 이동·복귀 후 “글”을 입력하여
중복 여부를 메모장과 비교해야 한다. 현재 견본에는 제품 입력창이 추가되지 않았다.
