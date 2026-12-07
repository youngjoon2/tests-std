# 위젯 키트·테마 — 접점 3

T054에서 병합한 표면이다. T로 시작하는 번호는 피벗 전의 작업 번호다. 이 표면을 만든 순서를 가리키는 이름으로만 남겼고, 그때의 기록은 git 이력(`pre-pivot` 태그까지의 커밋 제목)에 있다. 일반 의존은 고정된 `gpui` 하나이며 다른 워크스페이스 패키지를
참조하지 않는다. 파일·네트워크·환경 변수 접근이 없다. 아래 예제는
`crates/hbs_ui/examples/gallery/main.rs`의 쪽 `기본`에 컴파일되는 조합으로 제공한다.
계약 46이 이 접점을 넓힌다(문서 편집기, 고르기 목록, 표, 트리, 모달, 탭 막대의 넓힘). 그 절은
문서 끝의 "계약 46 추가"에 있다. 계약 28의 키트 몫(장식, 완성 메뉴, 진단 동작, 탭의 다시 누름)이
다시 넓힌다. 그 절은 그 뒤의 "계약 28 추가"에 있다.

## 표면과 조합

| 표면 | 역할 |
|---|---|
| `UiAppearance` | 창별 언어, 모드, OS 밝기, 두 글꼴 크기. `new` 또는 `defaults`로 만든 entity. 언어는 처음에 `UiLanguage::default()`(`English`)이고 `set_language`로 바꾼다 |
| `UiStyle` | 한 번의 그리기에 쓰는 창의 언어(`language`), `Theme`, `UiMetrics`의 값 묶음 |
| `UiLanguage`, `UiPhrase`, `ui_format!` | 창의 표시 언어(`English`, `Korean`)와 그 함수 `label`, `select`, `labels`, 두 언어의 고정 문구, 언어로 형식 문자열을 고르는 매크로(「7단계 · 두 언어의 고정 문구와 그린 글 (S7-LANG2)」) |
| `ThemeMode`, `Theme`, `Token`, `OptionalToken` | system/light/dark, One 한 쌍, 빠짐없는 색 값과 없는 값의 구분 |
| `FontSize`, `UiMetrics`, `FONT_FAMILY` | 범위가 검증된 크기와 rem 치수·글꼴 |
| `Icon` | 원본 SVG 28개. 색은 `Token`을 받아 칠함 |
| `Button` | 문구 버튼, 아이콘 버튼, 선택·비활성, 포인터·키보드 콜백 |
| `Toggle`, `toggle_selector` | 켜짐·꺼짐 두 상태의 토글과 그 이름, 비활성, 포인터·키보드 콜백. 꾸러미 AIC-TGL(문서 끝의 「꾸러미 AIC-TGL: 토글」). 트리의 행도 같은 스위치를 그린다(46.18) |
| `StatusLabel`, `StatusTone` | 공백 아닌 문구와 아이콘을 필수로 받는 상태 표시 |
| `TruncatedLabel`, `Tooltip` | 제한된 너비의 이름과 원문 전체 툴팁 |
| `focus_handle`, `focus_scope`, `restore_hidden_focus` | 순번, Tab 이동, 숨기는 부분의 포커스 복귀 |
| `VirtualList`, `ListSelection`, `ListIndexError` | 고정 높이 가상 목록, 선택 사건, 범위 오류 |
| `lane::{Axis, Scale, LaneStart, LaneShape, LeadHatch, lane_track, length_chip}` | 구간 여럿을 한 가로축에 놓는 축의 규칙과 레인 그리기(꾸러미 FX-LANE, "레인" 절) |
| `Splitter`, `SplitAxis`, `SplitExtent`, `SplitChanged` | 두 부분의 비율 조절, 유효한 rem 크기, 변경 사건 |
| `TabBar`, `TabSelected`, `TabIndexError` | 탭 선택, 넘김, 범위 오류. 계약 46이 `TabItem`, `TabSelectCause`, `TabCloseRequested`, `TabStripFrame`, `TabItemError`로 넓힌다(46.20). 계약 28이 `TabSelected::changed`를 더한다(28.11) |
| `Menu`, `MenuEntry`, `MenuSelected` | 버튼과 떠 있는 가상 목록, 항목 선택 사건 |
| `editor::DocumentEditor`와 그 값 타입 | 계약 46. 글을 갖지 않는 문서 편집기와 찾기·바꾸기 막대(46.3~46.15). 계약 28이 장식(`Decorations`), 메뉴(`EditorMenu`), 진단 동작, 옵션 바꾸기, 줄 옮기기의 행을 더한다(28) |
| `picker::Picker`, `picker::match_label` | 계약 46. 검색 칸 아래의 가상 목록과 키트의 제목 맞추기(46.16) |
| `table::Table`, `table::TableColumns` | 계약 46. 머리 행이 고정된 가상 표(46.17) |
| `tree::Tree`, `tree::TreeRow`, `tree::TreeSource` | 계약 46. 호출자가 준 원천의 보이는 행을 묻는 가상 트리(46.18. 원천은 꾸러미 S2-CGa2) |
| `modal::Modal`, `modal::ModalSpec`, `modal::overlay_layer` | 계약 46. 답이 셋까지인 상자와 그것을 띄우는 겹침 층(46.19) |
| `fixtures`(기능 `fixtures`) | 계약 46. 손으로 만든 시험 값. 크레이트의 `tests\`에서만 부른다(46.21) |

창마다 `cx.new(|cx| UiAppearance::defaults(window, cx))`로 모양 객체를 만든다.
`set_mode`, `set_fonts`, `set_language`는 즉시 알리고 앱 창의 그리기를 갱신한다(`set_language`는 같은 언어면
아무것도 하지 않는다). 열려 있는 툴팁과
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

이 코드의 전체 구성·구독·수명은 `examples/gallery/main.rs`의 쪽 `기본`이 보여 준다. 셸은 영역의 위치와 열린
상태, 선택 이후의 내용, 창의 수명과 크기를 맡는다. 키트가 고정된 영역 배치나 저장
정책을 만들지 않는다. 견본 자료는 가짜 이름과 개수만 사용한다.

## 치수와 글자

`FontSize::new(i32)`는 12~24 정수만 받고 그 밖은 요청값을 담은 `FontSizeError`다.
필드는 비공개이며 보정하지 않는다. 기본은 `UI_DEFAULT=14`, `CONTENT_DEFAULT=15`다.
`UiMetrics`도 비공개 필드만 가지며 두 `FontSize`로 만든다. 1rem은 UI 글꼴 px다. `title_size`는 1rem, `ui_font_size`(본문)는 0.875rem, `secondary_size`는 0.78rem이다. 내용 글꼴 크기는 별도로 고른다.

치수는 꾸러미 UXR-VIS의 이름 붙은 단계다(아래 「꾸러미 UXR-VIS: 시각 체계」). 단계는 UI 14의 값을 UI 크기에 비례시켜 정수 DIP로 반올림한다.

| 치수 | 단계 | 기본 14px |
|---|---|---:|
| 버튼, 입력란, 나뉜 고르기의 무리, 트리·메뉴·팔레트 행, 상태 표시줄 | `Height::Control` | 24 DIP |
| 탭, 패널 머리, 편집기 도구 줄, 구역 머리, 목록·표·슬롯 행 | `Height::Bar` | 28 DIP |
| 제목 표시줄, 구역의 키·값 행, 레인 행, 대화상자 머리, 팔레트 찾기 줄 | `Height::Wide` | 32 DIP |
| 상태 표시줄의 항목 | `Height::Compact` | 20 DIP |
| 아이콘 단추와 제목 옆의 아이콘 / 글 옆의 아이콘 | `IconSize::Regular` / `Small` | 14 / 12 DIP |
| 간격 다섯(`Space`) | Hair, Tight, Gap, Inset, Wide | 2, 4, 8, 12, 16 DIP |
| 영역의 시작선(`start_line`) | `Space::Inset` | 12 DIP |
| 글 단추의 좌우 안쪽 여백(`button_padding`, 견본 `.b`) | 0.75rem | 10.5 DIP |
| 키 칸 폭(`KeyWidth`) | Short, Narrow, Wide | 64, 88, 128 DIP |
| 분할 표적 폭 / 키보드 한 걸음 | `Space::Gap` / 0.5rem | 8 / 7 DIP |
| 탭의 최대 폭 | 10rem | 140 DIP |
| 메뉴 폭 | 16rem | 224 DIP |
| 툴팁 최대 폭 | 24rem | 336 DIP |
| 테두리·분할선 | **1 DIP 고정** | 1 DIP |

이 치수는 T009의 결과와 이번 설계에서 정한 값이다. 다른 앱의 실제 치수라고
주장하지 않는다. 모서리 반경은 치수에 없다: 키트가 그리는 상자의 모서리는 토글의 스위치 말고 모두
각지다(ADR 0046, 아래 「꾸러미 UI-CORNER: 각진 모서리」). 스위치의 바탕과 손잡이는 모서리가 조금 둥글고,
그 두 반경(0.25rem, 0.125rem)은 치수가 아니라 `toggle.rs`의 비공개 상수다(ADR 0050, 아래 「꾸러미
TGL-SOFT: 조금 둥근 토글 스위치」). 목록·트리·표의 이름은 UI 본문(0.875rem), 메모·개수·키·줄 위치와 열 머리는 보조(0.78rem), 본문의 독립 제목은 1rem을 쓴다. 패널 머리의 대문자 종류 이름은 보조, 뒤의 대상 이름은 본문이다(ADR 0054, J11·J20). 설정 8의 내용 글꼴은 편집기·코드 칸·비교 줄·다이어그램 사슬·CSV 원문과 값·값 칸에 쓴다. `TruncatedLabel`은 본문이 기본이며 `secondary()`와 `code()`로 역할을 고른다. `with_tooltip(raw)`는 표시문이 짧을 때에도 소유자가 준 원문 전부를 툴팁으로 제공한다.

`UiStyle::panel_inset()`은 필터를 영역의 시작선에서 감싼다(좌우 `start_line`, 위아래 `Space::Gap`). 트리의 첫 구역은 패널 머리의 아래 선을 함께 쓰고, 보통 행의 이름과 메모 사이는 기본 11 DIP다. `TableHeaderStyle::Data` 표의 머리와 몸에는 같은 열 구분선이 이어지며 `with_right_aligned_header(0)`은 머리 글의 오른쪽 끝을 첫 수치 열과 맞춘다.

`UiStyle::panel_line()`은 패널 본문 줄을 영역의 시작선에 둔다. `section_row`의 이름 열은 `KeyWidth::Wide`(128 DIP)이며 `section_row_with_label_width(label, value, KeyWidth::Narrow)`처럼 키 칸 폭 셋 가운데 하나를 고른다. 두 방식 모두 좁은 창에서는 가용 폭의 45% 이내로 줄인다. `code_box`는 코드 글꼴을 본문 크기와 1.4배 줄 높이로 그린다(꾸러미 UXR-VIS, 리뷰 L1). `TreeSource::row_style`의 `section`은 기본 이름 스타일에서 구역 띠, 대문자 보조 머리와 그 뒤 아이콘, 오른쪽 개수를 그린다. 설명 행과 아이콘 열의 표시 방식은 46.18에 있다. `TreeDetailStyle::Count`와 `Accent`는 부가 값을 오른쪽에 놓고 `Accent`에는 강조색을 쓴다. `TreeDetailStyle::Status { icon, tone }`은 오른쪽에 상태 아이콘과 한 줄 판정 칩을 놓고, 좁아지면 글을 줄여도 툴팁에 원문을 보존한다. `row_tooltip`은 줄 원문을, `row_icon_color`는 아이콘의 의미에 맞는 토큰을 받는다. 기본 구현은 일반 행이다. `ComboBox`의 오른쪽 펼침 꺾쇠를 누르면 목록이 열리거나 닫히며 입력 칸은 꺾쇠 전에서 끝난다.

`metrics::FONT_FAMILY`는 IBM Plex Sans KR이고, `metrics::CODE_FONT_FAMILY`는 D2Coding이다. `install_fonts`가 앱에 등록하는 세 파일과 배포판·라이선스는 [키트 고지](../../crates/hbs_ui/NOTICE.md)에 있다.

단계 레일의 블록 머리처럼 굵은 UI 본문이 필요한 곳은 `TruncatedLabel::new(...).font_weight(gpui::FontWeight::SEMIBOLD)`를 쓴다. 원문과 말줄임표의 폭을 재고 그릴 때 같은 굵기를 쓴다.

`Table`의 셀은 각 셀에서 고른 글꼴 크기의 1em을 줄 높이로 쓴다. CSV 원문처럼 내용 글꼴 크기를 따로 지정한 셀도 해당 크기의 줄 높이로 가로 말줄임을 그린다.

`TruncatedLabel::heading()`은 짧은 구역 이름을 보조 단계, semibold, 흐린 색으로 그리고 조형된 글자 묶음 사이에 0.06em을 둔다. 표시 폭과 말줄임 계산에도 이 간격이 들어간다. 완성형·분해형 한글과 결합 기호는 묶음 안의 원래 글리프 위치를 지킨다. `UiStyle::section_with_hint(heading, hint)`는 제공한 힌트를 구역 머리 오른쪽에 흐린 보조 글로 둔다. 힌트가 없는 구역은 `section(heading)`으로 연다.

`TreeDetailStyle::Leading { width_at_14 }`는 행의 보조 글을 아이콘 뒤, 본문 앞에 고정 폭 열로 놓는다. 폭은 UI 14의 DIP로 주며 확대 비율을 따른다. 보조 글은 흐린 보조 단계, 이름은 남은 폭의 본문 단계다. 양쪽 모두 긴 글의 끝을 줄이고 원천이 준 `row_tooltip`이 있으면 그 전문을 보인다. 행 수와 가상화 방식은 그대로다.

`TreeSource::visual_depth(index, depth)`는 행의 들여쓰기만 바꾼다. 기본값은 원래 깊이이며, 구역 머리 아래 첫 파일을 왼쪽에 맞추는 소스는 `depth.saturating_sub(1)`을 돌려준다. 행 검증, 부모 키 탐색, 복사와 프레임의 깊이는 원래 트리 자료를 따른다. 구역 띠는 1.85rem, 일반 행과 `Description` 행은 1.6rem이며, 첫 행 뒤의 구역 띠 앞에는 UI 14 기준 6 DIP를 둔다. 첫 행의 `row_style(0).section`을 선언한 트리는 구역 높이를 가상화하는 `gpui::list`를 쓴다. 처음에 일반 행이 있는 구역 트리는 `TreeSource::has_sections()`를 선언한다. 일반 트리는 `uniform_list`를 쓴다.

## 토큰 목록과 요소 대응

`Token::ALL`은 아래 111개 색 토큰을 모두 열거한다. 각각 `.name()`은 표의 이름을,
`Theme::color`는 그 테마의 색을 준다. 색 값은 `ux.md` 9절과 같으며 시험이 그 문서의
독립된 표를 읽어 모든 토큰을 대조한다. 그 표가 옮긴 참고서 §2.2의 표도 같은 방식으로
읽어 모든 토큰을 대조한다(꾸러미 S2-CGa2). 색 리터럴은 `theme.rs`에만 있다. 구문 색
여섯(`syntax.*`)은 계약 28이 더했다(28.4).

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
| `syntax.keyword/variable/function/number/string/comment` | 문서 편집기의 토큰 색(28.4) |

`OptionalToken`은 null 또는 한쪽에 없는 값을 별도 enum으로 둔다.
`panel.focused_border`, `pane.focused_border`는 양쪽 모두 null이다.
`version_control.conflict_marker.ours/theirs`는 Dark에만 있다.
`editor.indent_guide`, `editor.indent_guide_active`, `pane_group.border`,
`debugger.accent`, `editor.debugger_active_line.background`는 양쪽 모두 없다.
`Theme::optional_color`는 없는 경우 `None`이다. 다른 색을 대신 고르지 않는다.

투명 테두리는 처음부터 존재해 포커스 전환에 크기가 흔들리지 않는다.
`StatusLabel::new`는 `Icon`과 공백 아닌 문구를 함께 받아야 성공한다. 같은 색을 쓰는
상태라도 두 신호를 유지해야 한다. `StatusTone`은 Error/Warning/Success/Info/Hint다.
기본 상태 값은 아이콘과 본문 크기의 맨 글이다. 긴 문구는 아이콘 다음의 남은 폭에 맞춰 다음 줄로 이어지고,
공백 없는 긴 값도 폭 안에서 감긴다. `.status_bar()`는 한 줄 보조 단계의 맨 글이고, `.chip()`은 머리에 배지가 필요한 곳에 패널 바탕을 그대로 보이는 테두리 칩이다. 아이콘·글·테두리만 상태 색조를 쓴다. `.with_context(id, name, full_text)`로 이름·경로·자리를 앞에 달면 앞 글이 먼저 줄어들고 상태 아이콘과 낱말은 온전히 남는다. 툴팁은 전체 글을 보인다.

## 아이콘 출처

upstream Lucide **0.577.0**, ISC와 Feather 유래 MIT다. 원본 SVG 바이트는
`crates/hbs_ui/assets/lucide/`에 있다. 파일 목록은 `menu`, `minus`, `square`, `x`,
`panel-left`, `panel-right`, `panel-bottom`, `circle-alert`, `triangle-alert`,
`circle-check`, `info`, `chevron-left`, `chevron-right`, `folder`, `folder-open`,
`file`, `search`, `refresh-cw`, `link`, `chevron-down`에 패널과 더 보기의 `list-tree`, `circuit-board`, `terminal`, `play`, `list-checks`, `activity`, `message-square`, `ellipsis`를 더한 `.svg` 28개다.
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
| 토글(AIC-TGL) | 왼쪽 클릭 | Enter·Space로 다른 상태를 청함. 반복 keydown은 한 번만 처리 |
| 창 내용 | — | Tab·Shift+Tab으로 보이는 순번 이동. 예외: 문서 편집기의 글에 포커스가 있으면 들여쓰기와 내어쓰기다(46.6) |
| 목록 | 행 클릭·휠 | Up·Down·Home·End, 선택한 행을 노출 |
| 분할 | 표적 끌기 | 좌우형 Left·Right, 상하형 Up·Down; Home·End는 양 끝 최소 크기 |
| 탭 | 탭 클릭·좌우 넘김 버튼 | Left·Right·Home·End로 선택 |
| 메뉴 | 버튼, 항목 클릭, 바깥 클릭 | Enter·Space 열기/선택, Up·Down·Home·End, Escape 닫기 |

위 표의 부품은 Ctrl·Alt·플랫폼 키 등이 붙은 조합을 위젯 단축키로 소비하지 않는다.
예외는 계약 46의 문서 편집기와 그 찾기 막대다: 자기 두 키 표(46.6)의 키를 조합 키까지
소비하고, 표에 없는 조합은 소비하지 않는다. 포커스는 `border.focused`로 보인다. 메뉴는 `deferred`·`anchored` 층과 `occlude`를
사용한다. Escape·바깥 클릭·버튼 재클릭·항목 선택으로 닫으면 버튼으로 복귀한다.
항목을 바꾸는 `set_entries`도 닫는다. 비활성 메뉴 항목은 이유를 문구에 붙이고
방향키 선택에서는 건너뛴다. 표시 자체를 지우지 않는다.
열린 메뉴 안에서는 Tab·Shift+Tab도 활성 항목을 앞뒤로 옮긴다.

탭은 넘김 시 새 페이지의 첫 탭도 선택한다. 탭마다 handle을 만들지 않고 한 handle이
선택 탭을 대표한다. 넘김 버튼이 없어지면 그 포커스는 막대로 돌아간다. 넘김으로 바뀐
선택에서 포커스는 그 넘김 버튼에 남는다(계약 46, 46.20). 이것은 계약 46이 계약 3의 동작을
일부러 바꾼 것이다(주도 세션의 결정 B1). 계약 3에서는 포커스가 막대로 갔다. 키트는 탭을
닫지 않는다. 계약 46이 닫기 표시와 닫기 요청 사건(`TabCloseRequested`)을 더하지만 항목을
지우는 것은 호스트이고,
탭을 닫는 키는 키트에 없다. `set_tabs`로 목록을 교체할 때 선택·포커스를 정리한다.

이름은 원문을 보관하고 제한된 폭에서 말줄임한다. 원문 전체는 툴팁으로 제공한다.
한글 완성형과 분해형 L/V/T 묶음, 흔한 결합 부호·variation selector·ZWJ는 말줄임
경계에서 쪼개지 않는다. 전체 Unicode grapheme 규약을 구현했다고 주장하지 않는다.
줄바꿈이 든 이름은 첫 줄과 말줄임표로 보이고 툴팁에는 원문이 남는다.

## 목록과 크기의 계약

`VirtualList::new`는 항목 개수와 값싼 행 생성 콜백을 받는다. 항목 데이터를 보관하지
않고 `uniform_list`가 요청하는 범위만 만든다. 대표 행 측정 때문에 작은 상수만큼
더 만들 수 있다. 부모는 유한한 높이를 주어야 한다. 콜백 안에 IO·정렬·전체 순회를
두지 않는다. `ListFrame`은 마지막 프레임의 생성 수, 실제 paint 경계, 빈 상태를 준다.
관측 자료 자체도 보이는 행 수만 보관한다. `with_compact_rows()`를 쓰는 다이어그램의
투영 사슬은 UI 크기 14에서 행 높이가 25 DIP이며 UI 확대율을 따른다. 내용 글꼴이 크면
내용 한 줄과 아래 구분선 1 DIP가 들어갈 높이까지 늘어난다. 세로 막대를 켠 목록의
Page Up과 Page Down은 실제 행 높이로 한 화면의 행 수를 계산한다.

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

## 레인 (`lane`, 꾸러미 FX-LANE)

구간 여럿을 한 가로축에 놓는 부품이다. 단계 카드의 창 레인과 다이어그램의 타임라인이 쓴다
(FR-UXA-14). 키트는 단위도 낱말도 모른다. 길이는 주인 단위의 정수이고, 길이의 글(칩)과 축의 글은
주인이 쓴다. 키트의 글은 축척의 이름 둘뿐이다.

```rust
pub const TRACK: u16 = 10_000;                  // 자리의 단위: 트랙의 왼끝 0, 오른끝 TRACK
pub const LEAD_SHARE: u16 = 1_500;              // 앞자리의 몫
pub const PROPORTIONAL_RATIO: u64 = 50;
pub enum Scale { Proportional, Logarithmic }    // + label(UiLanguage): 비례 축 / 로그 축
pub struct Axis { /* 비공개 */ }                  // Copy, Eq, Hash
impl Axis {
    pub fn new(lengths: impl IntoIterator<Item = u64>, lead: bool) -> Self;
    pub fn span(&self) -> u64; pub fn shortest(&self) -> u64; pub fn scale(&self) -> Scale;
    pub fn has_lead(&self) -> bool; pub fn origin(&self) -> u16;
    pub fn place(&self, length: u64) -> u16;
    pub fn shape(&self, start: LaneStart, end: u64) -> LaneShape;
}
pub enum LaneStart { Lead, At(u64) }
pub struct LaneShape { pub origin: u16, pub start: u16, pub end: u16, pub lead: bool }
pub fn lane_track(key: SharedString, shape: LaneShape, style: UiStyle) -> Div;
pub enum LeadHatch { Axis, Window }
impl LeadHatch {
    pub fn paint(self, bounds: Bounds<Pixels>, style: UiStyle, window: &mut Window);
}
pub fn length_chip(words: SharedString, style: UiStyle) -> Div;
```

- **축의 규칙.**
  - 견주는 길이들 가운데 가장 긴 것이 축의 끝(`span`)이고, 0이 아닌 가장 짧은 것이 `shortest`다.
  - `span`이 `shortest`의 50배 이하면 비례 축이다: 자리 = 길이 / `span`.
  - 그보다 크면 로그 축이다: 자리 = ln(1 + 길이 / `shortest`) / ln(1 + `span` / `shortest`). 0은 원점에
    남고 길이의 차례가 지켜진다. 그래서 두 구간은 시간에서 겹칠 때만 트랙에서 겹친다. 1 ms와 10 s는
    트랙의 0.0753과 1이다(비례 축이면 1 ms가 0.0001이라 보이지 않는다).
  - 0이 아닌 길이가 없으면 `span`은 0이고 모든 길이가 원점에 선다. 길이를 지어내지 않는다.
  - 앞자리가 있는 축(`lead`)은 원점이 `LEAD_SHARE`(트랙의 0.15)이고, 길이는 그 뒤의 몫에 놓인다.
    앞자리는 아무도 길이를 모르는 부분이라 비례하지 않는다(예: 동작을 보낸 때부터 응답까지).
  - 자리는 `TRACK` 단위의 정수로 반올림한다. `span`을 넘는 길이는 끝에 선다.
- **모양.** `shape(Lead, end)`는 0에서 시작해 앞자리를 지나 `end`의 자리에서 끝난다(`lead`). `shape(At(d),
  end)`는 `d`의 자리가 시작 표식이고, 원점에서 시작 표식까지는 세지 않는 부분이다. 끝이 시작보다
  앞이면 시작에 선다.
- **그리기.** `lane_track`은 부모를 채우는 트랙에 축선, 앞자리(대각선 빗금), 시작 앞의 세지 않는
  부분(점선), 시작 표식, 구간 막대를 그 몫에 놓는다. 자리를 계산하지 않는다. 부분마다 디버그 선택자
  `lane-<부분>:<key>`(`lead`, `before`, `start`, `bar`)가 있다. 높이는 키트 행(`row_height`)이다.
  눈금 머리는 `LeadHatch::Axis.paint`에 기존 원점까지의 머리 높이 전체를 넘긴다.
  개별 창은 `LeadHatch::Window.paint`에 지령부터 응답까지의 폭을 넘긴다. `lane_track`은 이 빗금을
  기준 UI 14에서 높이 11 DIP로 가운데에 놓는다. 두 빗금은 확대와 창 배율을 따르며 축 원점은 주인이 준 값을 보존한다.
  `length_chip`은 주인의 글을 테두리 상자에 넣고 `text:<글>` 선택자를 단다.
- **주인의 의무.** 축과 모양은 행을 준비할 때(백그라운드) 만들어 스냅샷에 둔다. 견주는 레인은 한
  축에서 만든다. 견주는 행마다 트랙의 너비를 같게 둔다. 길이를 모르는 것에는 모양을 만들지 않는다.
- 시험: `src/lane/tests.rs`(축의 규칙의 손 값, 그린 부분의 자리, 축척의 이름).

## 접점 4.3 보장과 대조

| 해당 줄 | 이 표면 |
|---|---|
| 텍스트 편집·IME | 이 표의 부품은 글자를 입력받지 않음. 글자 입력과 IME는 뒤의 절이 더함: 한 줄 입력창(T058), 콤보박스(T068), 대화용 여러 줄 입력(T110), 문서 편집기(계약 46, 46.10) |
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
Tab/Shift+Tab은 해당 영역의 현재 프레임에 있는 자식 사이에서 순환한다. 예외: 문서
편집기의 글에 포커스가 있으면 편집기가 Tab/Shift+Tab을 들여쓰기와 내어쓰기로 소비하므로 영역에
오지 않는다(계약 46, `ux.md` 7.1). 그 편집기에서 나가는 키는 부모가 준다.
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
| `install_text_input_keymap(cx) -> Result<(), String>` | 앱 바인딩 등록을 끝낸 뒤 한 번 호출. 등록 실패는 초기화 오류. `install_text_input_keymap_passing(cx, &[])`과 같다 |
| `install_text_input_keymap_passing(cx, passing: &[&'static str]) -> Result<(), String>` | 같은 설치에서 `passing`의 온전한 키(한 키, gpui의 철자)는 조합 문맥에서도 보호하지 않는다: 그 키의 앱 바인딩이 조합 중에도 돈다. 어떤 칸도 삼키지 못하는 앱의 전용 키(`ux.md` 2.2의 "안전 상태로")를 위한 것이다. 바인딩이 없는 키, 한 키가 아닌 키는 오류이고 아무것도 설치하지 않는다(FR-UXA-1) |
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
컴파일되는 조합은 `examples/gallery/main.rs`의 쪽 `기본`, 창 없는 제품 fixture는 `src/text_input_tests.rs`다.

### 값·조합·범위

UTF-8 표시 문자열 위에 조합 범위와 그 자리에 있던 원문을 보존한다. `value()`는
조합이 바꾼 원문을 유지한다. native replace 또는 unmark/포커스 이탈에서 조합이
확정돼야 값 변경 사건이 생긴다. 빈 COMPSTR는 표시 조합을 없애 일반 편집이 다시
가능하게 한다. 조합 중 다른 범위에 새 조합을 요청하면 `CompositionRange`로
거절한다. 기존 조합 문자열을 암묵적으로 값으로 승격시키지 않는다.

입력 handler의 모든 범위(선택, 조합, 읽기·교체, 후보 경계)는 UTF-16 코드 단위다.
조합의 선택 범위는 새 조합 문자열에 상대적이다. 내부 문자열·배치 인덱스는 UTF-8
바이트이며 변환과 검증은 `input_buffer.rs` 한 곳에 있다. 그 한 곳을 쓰는 것은 한 줄 입력,
여러 줄 입력(T110), 문서 편집기(계약 46, 46.10) 셋이다. 범위 역전·값 밖·surrogate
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
기존 영역 순환을 실행한다. 문서 편집기와 고르기 목록은 같은 경로를 쓰되 영역 순환 대신 아무
일도 하지 않는다: 조합만 확정되고 포커스는 그대로다(계약 46, 46.10, 46.16). 다른 입력창 클릭도 같은 경로를 사용하고, GPUI의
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

앞의 T054 “접점 4.3 보장과 대조” 표의 첫 줄(텍스트 편집·IME)은 이 입력창과 v2의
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
`kind.message_in(lang)`(창 언어의 짝, 꾸러미 UXR-L2. 전에는 영어 한 벌의
`message()`)로 원인을 표시한다. `Display`는 영어 반쪽이다. 오류 문구를 비교해 종류를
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

일반 낱말을 거르는 컴파일 가능한 조합은 `examples/gallery/main.rs`의 쪽 `기본`에 있다.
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
| `ScrollSource::from(gpui::ListState)` | 높이가 다른 행 목록의 뷰포트·범위·오프셋을 쓰고 끌기 동안의 범위는 GPUI가 고정한다 |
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

출처를 묶는 경계는 `ScrollSource`다. 일반 영역과 고정 높이 목록은 같은 `ScrollHandle`을 쓰고,
구역이 있는 트리의 가변 높이 목록은 `ListState`를 쓴다. 막대는 GPUI가 측정한 뷰포트·최대 오프셋과
현재 위치를 읽고 같은 원천의 위치를 바꾼다. 일반 행 높이로 초기 추정한 다음 실제로 보이는 행을
재어 바로잡는다. 구역 트리에서 행 수나 줌이 바뀔 때 GPUI의 높이 인덱스를 초기화하는 비용은
행 수에 비례한다. 원천의 행 내용은 보이는 범위에 대해서만 물어본다.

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

일반 영역 호출자는 키보드 이동과 포커스 표시를 갖춰야 한다. `examples/gallery/main.rs`의
쪽 `기본`의 일반 영역 견본이 방향키·PageUp/PageDown·Home/End와 두 축의 막대를 함께 보여 준다.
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
그 동작을 요청하는 사건과 현재 확정 값을 제공한다. 대화 작성면은 응답을 기다리는 동안에도 현재 테마의
`EditorBackground`를 쓴다. 비활성일 때 글과 테는 각각 `TextDisabled`와 `BorderDisabled`로 표시한다.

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
셸 키가 기존 action으로 잡히고, 조합 중에는 막힌다. 예외는 설치가 받은 통과 키
(`install_text_input_keymap_passing`)뿐이다: 그 키는 조합 중에도 앱의 action이 돌고, 조합은
그 action이 확정하거나 그대로 둔다(FR-UXA-1). 보호 이후 추가 바인딩이나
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

사용 예는 `examples/gallery/main.rs`의 쪽 `기본`에 있는 UI/내용 글꼴 입력 두 개다. 확정 값·조합은
분리하고 줄바꿈은 `\n`/`\r`로 보인다. 보내기/취소 횟수와 마지막 사건 값을 남겨
조합 중 Enter와 다음 Enter를 비교할 수 있다. 긴 값은 라벨의 툴팁으로 볼 수 있고,
견본 넣기/비우기/비활성 버튼은 호출자 설정의 예다. 파일이나 실제 대화로 전송하지 않는다.

창 없는 재사용 fixture는 `src/text_area_tests.rs`, 순수 조합·범위·크기 시험은
`src/input_buffer.rs`에 있다. 갤러리의 추가 시험은 사건 기록과 숨겨진 포커스 복귀를
검증하며 기존 한 줄/콤보박스 시험은 그대로다. 실제 한글 조합, 한자 후보 위치,
150% DPI의 글리프·감기, 휠/막대의 체감, 창 비활성화 후 복귀는 **사용자 확인 필요**다.
UIA나 화면 낭독기 지원은 이 작업의 확인 범위에 없다.

## 계약 46 추가: 문서 편집기와 키트 부품

계약 46은 이 접점을 넓힌다. 1단계 편집기 최소 기능 가운데 위젯의 몫(`ux.md` 4절)과,
셸의 문서 탭과 명령 팔레트(`hbs_shell.md`)가 쓰는 부품이다.

| 모듈 | 더하는 것 | 본문을 채운 꾸러미 |
|---|---|---|
| `editor` | `DocumentEditor`: 글을 갖지 않는 문서 편집기와 그 찾기·바꾸기 막대 | S1-G1a |
| `picker` | `Picker`: 검색 칸 아래의 가상 목록. `match_label`: 키트의 제목 맞추기 | S1-G1b |
| `table` | `Table`: 머리 행이 고정된 가상 표 | S1-G1b |
| `tree` | `Tree`: 호출자가 준 원천(`TreeSource`)의 보이는 행을 묻는 가상 트리 | S1-G1b. 원천은 S2-CGa2(46.18) |
| `modal` | `Modal`: 답이 셋까지인 상자. `overlay_layer`: 그것을 띄우는 겹침 층 | S1-G1b |
| `tabs` | `TabBar`의 넓힘: 항목의 툴팁, 저장 안 된 표시, 닫기 표시와 닫기 요청, 선택의 까닭, 포커스를 가져가지 않는 선택, 그리기 기록 | S1-G1b |
| `fixtures` | 기능 `fixtures` 뒤의 손으로 만든 시험 값(46.21) | 계약 46 |

- 앞 절들의 표면과 보장은 그대로다. 이 계약이 고쳐 쓴 문장은 표면 표, 키보드 표의 창 내용
  줄, 조합 키를 소비하지 않는다는 문장, 탭 닫기의 문장, 영역 순환의 Tab, 변환과 검증의 한 곳을
  쓰는 부품, 견본의 경로다. 일반 의존은 여전히 `gpui` 하나이고 파일·네트워크·환경 변수를
  만지지 않는다.
- 근거: 꾸러미 S1-CG의 G 차선 계약 계획과 주도 세션의 결정(2026-11-20), `ux.md` 2.1.1,
  2.1.2, 3, 4~4.6, 7.1, 9, 12절, 참고서(`zed-reference.md`) §8, §9, §10, §11,
  [ADR 0025](../adr/0025-stage-1-screen-decisions.md). 계획이 열린 점으로 둔 것은 그 결정이 답했다.
- 표기. **[출발점]**은 `ux.md`가 출발 값으로 받은 규칙이다. Zed의 문서가 말하지 않아 우리가
  정했고 Zed의 사실이 아니다. 바꾸는 일은 `ux.md`, 이 문서, fixture 사례를 함께 고치는 계약
  변경 꾸러미가 한다(`ux.md` 4절). "참고서 §N"은 `zed-reference.md`의 절이다. "우리가
  정함"은 Zed의 묶음이나 설정에서 오지 않은 것이다.
- 상태: 꾸러미 S1-G1a(편집기)와 S1-G1b(고르기 목록, 표, 트리, 모달, 탭 막대의 넓힘)가 본문을
  채웠고 main에 병합되었다. 이 절의 표면은 모두 동작한다. 구현의 자리와 시험은 46.2절에 있다.

### 46.1 공통 규칙

- **엔티티 생성자는 실패하지 않는다.** gpui는 닫힘이 돌려준 값으로 엔티티를 만든다. 그래서
  검사가 필요한 내용은 실패할 수 있는 생성자를 가진 값 타입(`EditorOptions::new`,
  `TableColumns::new`, `ModalSpec::new`)이 검사하고, 엔티티의 생성자는 검사된 값을 받는다
  (`SplitExtent`와 `Splitter`의 선례). 생성자는 한가한 부품을 만든다.
- **호출자의 닫힘과 갱신 중인 엔티티.** gpui는 갱신 중인 엔티티를 읽거나 갱신하면 panic한다.
  이 절의 부품이 받는 닫힘은 모두 **동기**다: 부품의 갱신이나 그리기 안에서 돈다. 그 부품
  엔티티를 읽거나 갱신하지 않고, 필요한 것은 인자로 받는다. `EditorHost`의 두 함수와 표의 칸
  콜백이 그렇다. 겹침 층의 `on_outside_press`는 엔티티가 아닌 층의 사건 처리에서 돌므로 호스트를
  갱신해도 된다(46.19). 갱신이 끝난 뒤에 도는 **미룸** 닫힘은 셸의 명령에 있다(`hbs_shell.md`).
- **단위.** 편집기의 위치(offset)는 글 전체의 UTF-8 바이트 위치이고 줄 번호는 물리 줄의
  0부터 센 번호다. UTF-16 단위는 `EntityInputHandler`의 메서드에만 나온다. 캐럿·선택·지우기는
  Unicode scalar 단위다. 앞 절의 입력과 같고, 전체 grapheme 규약을 구현했다고 주장하지
  않는다. 고르기 목록의 일치 범위는 제목 안의 UTF-8 바이트 범위다.
- **그리기 기록.** 새 부품마다 `frame()`이 있다. 마지막 paint가 제출한 경계, 표시, 행 수의
  기록이다. 화면이나 OS 창을 읽은 결과가 아니다. 창 없는 시험 플랫폼은 모든 글리프에 같은
  폭을 주므로, 시험의 기대값은 이 문서의 규칙과 `UiMetrics`로 계산한 것이고 실제 Windows의
  그림이 아니다. 눈으로 볼 것은 소유자 화면 확인표에 있다(`ux.md` 12절).
- **문구.** 사용자에게 보이는 고정 문구는 제품의 `pub const`이고 fixture가 손으로 한 번 더
  적는다. 시험이 둘을 견준다. 상태 낱말은 `ux.md` 3절의 것만 쓴다. 찾기 막대와 고르기 목록의
  문구는 메시지이고 상태 라벨이 아니다(`ux.md` 3절). 이 절에서 상태 낱말은 탭의 `저장 안 됨`
  하나다. 쓸 수 없는 단추의 이유는 `쓸 수 없음(이유)` 꼴이다.
- **키 표.** `EDITOR_KEYMAP`, `FIND_BAR_KEYMAP`, `PICKER_KEYMAP`은 제품 상수 하나씩이다.
  fixture가 줄마다 근거(참고서 "Windows 기본 키" 표의 동작과 문맥, 또는 우리가 정함)와 함께
  손으로 다시 적는다. 시험 둘이 지킨다: 제품 상수와 사본이 같은가, Zed를 근거로 댄 줄이
  참고서 §8.12나 §10.7의 표에 그 키·동작·문맥으로 있는가(참고서를 `include_str!`로 읽는다).
  이 절의 키 표는 그 사본과 같다. 키를 바꾸는 것은 이 문서, 상수, 사본을 함께 고치는 계약
  변경이다.
- **오류 갈래.** 각 부품의 오류 열거에는 이 문서가 적은 갈래만 있다.

### 46.2 구현과 시험

| 부품 | 소스(`crates/hbs_ui/`) | 본문을 채운 꾸러미 | 동작의 시험 |
|---|---|---|---|
| 편집기 | `src/editor/`의 `mod.rs`(표면, 위젯 상태, 동작, 찾기, 원본 바꾸기, 주인의 편집), `text.rs`(줄, 캐럿 자리, 글자, 낱말), `rules.rs`(46.7의 편집 규칙), `layout.rs`(줄의 표시 글), `element.rs`(그리기, gutter, 그리기 기록, 찾기 막대, 포인터), `input.rs`(입력 handler). 입력 핵에 더한 것은 `input_buffer.rs`(46.10)와 `input_keymap.rs`(46.6) | S1-G1a | `tests/editor/`(`cases`, `frame`, `keys`, `ime`, `find`), 견본 `examples/gallery/editor.rs`의 시험 |
| 고르기 목록 | `src/picker.rs` | S1-G1b | `tests/picker/` |
| 표 | `src/table.rs`. 목록 키의 계산(`list_key_target`, `page_rows`)은 트리와 함께 쓴다 | S1-G1b | `tests/table/` |
| 트리 | `src/tree.rs` | S1-G1b. 행의 원천으로 바꾼 것은 S2-CGa2(46.18) | `tests/tree/`, 탐침 `tests/surface/contract28.rs`(28.13) |
| 모달과 겹침 층 | `src/modal.rs` | S1-G1b | `tests/modal/` |
| 탭 막대의 넓힘 | `src/tabs.rs`. 툴팁의 글은 소스 안의 시험 모듈 `tooltip_tests`가 본다 | S1-G1b | `tests/tabs/` |
| fixture | `src/fixtures/`(46.21, 근거 타입 `fixtures::Evidence` 하나) | 계약 46 | `tests/fixture/` |

- 표면의 함수는 모두 동작한다. `tests/surface/`가 함수마다 시험 하나를 둔다(46.21).
- 계약 3의 표면과 시험은 그대로다. 계약 3의 부품에서 일부러 바꾼 동작은 탭 막대의 넘김 뒤의
  포커스 하나다(46.20, 결정 B1).
- 소스의 gpui 출처 줄은 `crates/hbs_ui/NOTICE.md`에 있다.

### 46.3 문서 편집기: 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. 닫힘, 엔티티, trait 객체를
가진 타입에는 파생이 없다. `InputError`, `TextInput`, `UiAppearance`, `Token`은 이 크레이트의
앞 절의 것이다.

```rust
pub const EDITOR_CONTEXT: &str = "HbsEditor";          // TEXT_INPUT_CONTEXT 옆에 붙는 키 문맥
pub const EDITOR_GUTTER_MIN_DIGITS: usize = 4;         // 참고서 §8.9 gutter.min_line_number_digits
pub const EDITOR_SCROLL_MARGIN_ROWS: usize = 3;        // 참고서 §8.10 vertical_scroll_margin
pub const EDITOR_HSCROLL_MARGIN_COLUMNS: usize = 5;    // 참고서 §8.10 horizontal_scroll_margin의 값
pub const EDITOR_TAB_COLUMNS: usize = 4;               // 참고서 §8.3 tab_size. 탭 문자를 그리는 폭이고 들여쓰기 폭이 아니다
pub const EDITOR_INDENT_MAX: u8 = 8;                   // 받는 들여쓰기 폭의 상한(ST-3)
pub const FIND_MATCHES_MAX: usize = 10_000;            // 답 하나가 싣는 일치 범위의 상한. 우리가 정함
// 고정 문구 열넷(46.11의 표)과
pub fn find_count_text(language: UiLanguage, active: usize, total: usize, complete: bool) -> String;

pub struct SourceLine<'a> { pub start: usize, pub text: &'a str, pub ending: &'a str }   // + Copy
pub trait EditorSource {
    fn len(&self) -> usize;                            // 글 전체의 바이트. BOM 포함
    fn is_empty(&self) -> bool { self.len() == 0 }     // 주어진 함수
    fn line_count(&self) -> usize;                     // 물리 줄의 수. 빈 글은 0
    fn line(&self, index: usize) -> Option<SourceLine<'_>>;
    fn line_at(&self, offset: usize) -> Option<usize>; // 46.5. 글을 훑지 않는다
}
pub struct Selection { pub anchor: usize, pub head: usize }                    // + Copy. head가 캐럿
impl Selection { pub fn caret(at: usize) -> Selection; pub fn range(&self) -> Range<usize>; pub fn is_empty(&self) -> bool; }
pub struct TextEdit { pub range: Range<usize>, pub text: SharedString }
pub enum EditKind { Typing, Composition, Delete, LineBreak, Paste, Cut, Indent, Outdent, ToggleComment,
    MoveLines, DuplicateLines, Replace, ReplaceAll, Program }                    // + Copy
pub struct EditRequest { pub edits: Vec<TextEdit>, pub kind: EditKind, pub continues: bool,
    pub selection_after: Selection }
pub enum HistoryStep { Undo, Redo }                                              // + Copy
pub struct HistoryReply { pub source: Rc<dyn EditorSource>, pub changed: Range<usize> }
pub trait EditorHost {
    fn edit(&self, request: &EditRequest, window: &mut Window, cx: &mut App) -> Option<Rc<dyn EditorSource>>;
    fn history(&self, step: HistoryStep, window: &mut Window, cx: &mut App) -> Option<HistoryReply>;
}
pub enum LineBreak { Lf, CrLf }                                                  // + Copy
pub struct EditorOptions { /* 비공개: 들여쓰기 폭, 주석 글머리, 줄바꿈 */ }
impl EditorOptions {
    pub fn new(indent_width: u8, comment_prefix: Option<SharedString>, line_break: LineBreak)
        -> Result<EditorOptions, EditorError>;
    pub fn indent_width(&self) -> u8; pub fn comment_prefix(&self) -> Option<&str>; pub fn line_break(&self) -> LineBreak;
}
pub enum SourceChange { Reset, Replaced { old: Range<usize>, new: Range<usize> } }
pub enum Motion { Left, Right, Up, Down, PreviousWordStart, NextWordEnd, LineStart, LineEnd,
    PageUp, PageDown, DocumentStart, DocumentEnd }                               // + Copy
pub enum EditorAction { Move(Motion), Select(Motion), SelectAll, DeleteBackward, DeleteForward,
    DeleteToPreviousWordStart, DeleteToNextWordEnd, InsertLineBreak, Tab, Backtab, Indent, Outdent,
    ToggleComment, MoveLinesUp, MoveLinesDown, DuplicateLinesUp, DuplicateLinesDown, Cut, Copy, Paste,
    Undo, Redo, OpenFind, OpenReplace, ToggleReplace, FindNext, FindPrevious, ToggleFindCase,
    ReplaceActive, ReplaceAll, FocusText, CloseFind }                            // + Copy
pub enum FindField { Query, Replacement }                                        // + Copy
pub const EDITOR_KEYMAP: [(&str, EditorAction); 56];                            // 46.6의 표 1
pub const FIND_BAR_KEYMAP: [(&str, Option<FindField>, EditorAction); 12];       // 46.6의 표 2. None = 두 칸 모두

pub struct FindRequest { pub generation: u64, pub query: SharedString, pub case_sensitive: bool }
pub struct FindMatches { pub ranges: Vec<Range<usize>>, pub complete: bool }    // complete == false: 더 있을 수 있다
pub enum ReplaceScope { Active(Range<usize>), All }
pub struct ReplaceRequest { pub find: FindRequest, pub replacement: SharedString, pub scope: ReplaceScope }
pub enum FindStatus { Hidden, EmptyQuery, Searching, NoMatch,
    Matches { active: usize, total: usize, complete: bool } }                   // + Copy, Default = Hidden
pub enum EditorError { Input(InputError), Overlap, InvalidMatch { index: usize }, PositionOutOfRange,
    Stale, Options, NoCommentPrefix, Refused, SourceChanged, TooManyMatches, ClipboardNul }   // + Copy. 글은 message_in(언어)(S7-LANG4)
pub enum EditorEvent { SelectionChanged(Selection), FindRequested(FindRequest), FindClosed,
    ReplaceRequested(ReplaceRequest), Rejected(EditorError), RenderFailed(SharedString) }

pub struct EditorRowFrame { pub row: usize, pub bounds: Bounds<Pixels>, pub number: usize,
    pub number_token: Token, pub active: bool }
pub struct EditorMatchFrame { pub range: Range<usize>, pub bounds: Bounds<Pixels>, pub active: bool }
pub struct EditorFrame {                                                         // + Default
    pub bounds: Option<Bounds<Pixels>>, pub gutter: Option<Bounds<Pixels>>, pub text: Option<Bounds<Pixels>>,
    pub find_bar: Option<Bounds<Pixels>>, pub find_status: FindStatus,
    pub total_rows: usize, pub constructed: usize, pub rows: Vec<EditorRowFrame>,
    pub scroll: Point<Pixels>, pub content_width: Pixels, pub row_height: Pixels, pub font_size: Pixels,
    pub caret: Option<Bounds<Pixels>>, pub selection: Vec<Bounds<Pixels>>, pub composition: Vec<Bounds<Pixels>>,
    pub matches: Vec<EditorMatchFrame>, pub focused: bool }

pub struct DocumentEditor { /* 비공개 */ }   // EventEmitter<EditorEvent>, Focusable, EntityInputHandler, Render
impl DocumentEditor {
    pub fn new(appearance: Entity<UiAppearance>, options: EditorOptions, source: Rc<dyn EditorSource>,
        host: Rc<dyn EditorHost>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn source(&self) -> Rc<dyn EditorSource>;
    pub fn generation(&self) -> u64;
    pub fn selection(&self) -> Selection;
    pub fn composition(&self) -> Option<&str>;
    pub fn find_inputs(&self) -> [Entity<TextInput>; 2];                         // 검색 칸, 바꾸기 칸
    pub fn frame(&self) -> &EditorFrame;
    pub fn caret_bounds(&self, offset: usize) -> Option<Bounds<Pixels>>;         // 마지막 paint에서. 그리지 않은 줄은 None
    pub fn set_source(&mut self, source: Rc<dyn EditorSource>, change: SourceChange,
        window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;
    pub fn set_selection(&mut self, selection: Selection, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;
    pub fn reveal(&mut self, range: Range<usize>, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;
    pub fn perform(&mut self, action: EditorAction, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;
    pub fn edit(&mut self, generation: u64, edits: Vec<TextEdit>, kind: EditKind, selection_after: Option<Selection>,
        window: &mut Window, cx: &mut Context<Self>) -> Result<bool, EditorError>;    // Ok(false) = 주인이 거부했다
    pub fn commit_composition(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;
    pub fn set_find_matches(&mut self, request: &FindRequest, matches: FindMatches,
        cx: &mut Context<Self>) -> Result<bool, EditorError>;
}
```

- `DocumentEditor::new`은 한가한 편집기를 만든다: 세대 0, 캐럿은 글의 첫 위치(`line(0).start`,
  빈 글은 0), 조합 없음, 찾기 막대 숨김. 찾기의 두 칸은 키트의 `TextInput`이고 편집기와 같은
  `tab_index`를 받는다.
- `EditorOptions::new`: 들여쓰기 폭은 `1..=EDITOR_INDENT_MAX`다. 주석 글머리는 비어 있지
  않고 공백 문자와 제어 문자가 없어야 한다. 주석 규칙(46.7)이 줄의 머리 공백 뒤에서 글머리를
  찾고 뒤의 빈칸 하나를 스스로 더하기 때문이다. 어기면 `EditorError::Options`다. 줄바꿈은
  줄바꿈이 하나도 없는 글에 넣을 값이다(46.7).
- `find_count_text(active, total, complete)`는 `{active + 1}/{total}`이고, `complete`가
  거짓이면 뒤에 `FIND_LOWER_BOUND_SUFFIX`(` 이상`)가 붙는다.
- **오류의 갈래**(주도 세션의 결정 A1.8, A1.9).
  - `InvalidMatch { index }`: 찾기 답의 `index`번째 범위가 비었거나(`Range::is_empty`, 뒤집힌
    범위도 든다), 글 밖에 있거나, 스칼라 경계 위에 있지 않다.
  - `Overlap`: 찾기 답이나 주인의 편집에서 범위가 겹치거나 차례대로 있지 않다. 끝이 시작보다
    앞인 주인의 편집 범위도 이것이다.
  - `PositionOutOfRange`: 그 밖의 위치 인자(`set_selection`의 두 끝, `reveal`의 두 끝, 주인
    `edit`의 범위의 끝과 `selection_after`)가 46.5의 캐럿 자리가 아니다: 글 밖, 스칼라 경계가
    아닌 곳, BOM의 앞이나 안, CRLF의 두 바이트 사이.
  - `Input(InvalidRange)`: 키트 입력 핵의 범위 오류이고, 편집기에서는 두 끝이 자리이지만 범위로
    맞지 않는 바이트 범위 인자에도 쓴다: `set_source`의 맞지 않는 `Replaced` 쌍(46.9), 끝이
    시작보다 앞인 `reveal`의 범위(46.9, 주도 세션의 답 6절 b). 이 문서가 고른 갈래이고 새 갈래가
    아니다. `reveal`은 두 끝을 먼저 보므로 두 끝이 자리가 아니면 `PositionOutOfRange`가 먼저다
    (결정 7절의 읽기 1).
  - `Refused`: 주인이 요청을 거부했다. `Rejected(Refused)` 사건에만 나온다. 호출은 거부를
    오류가 아니라 값으로 알린다(46.9).
- **`Err`와 `Rejected`.** `Err`를 돌려주는 호출은 아무것도 보내지 않고, 아무것도 바꾸지 않고,
  `Rejected`도 보내지 않는다. 오류는 돌려받은 값에 있다. `Rejected`는 돌려받을 곳이 없는
  입력(키, 입력기, 포인터, 붙여넣기)의 거부와 주인의 거부다. 한 줄 입력(T058)은 `Err`와 함께
  `Rejected`도 보내는데, 문서 편집기는 그러지 않는다. 계획 2.2절의 "거부된 입력"을 따른 것이고
  주도 세션이 받아들였다(답 6절, 요청 1의 1).
- **`Err` 뒤의 위젯은 그대로다**(답 6절 e). 캐럿, 선택, 스크롤, 조합, 찾기 막대, 세대뿐 아니라
  친 글자의 묶음(`continues`, 46.7)도 그렇다. 그래서 `Err`로 끝난 호출 바로 뒤에 친 글자는 그
  앞에 친 글자의 묶음을 잇는다. `Err`를 돌려줄 수 있는 호출 모두가 그렇다: `edit`,
  `set_selection`, `set_source`, `reveal`, `set_find_matches`, `perform`(결정 7절의 읽기 3). 주인이 거부한 요청은 이것과 다르다: 그 요청은 보냈으므로 묶음을
  끊는다(46.7).

### 46.4 문서 편집기: 글의 주인과 편집의 길

- **글을 갖지 않는 제어 부품이다.** 위젯은 읽기 전용 원본(`Rc<dyn EditorSource>`)을 받아
  그리고, 글을 바꾸는 일은 모두 글의 주인에게 요청한다. 위젯이 갖는 것은 캐럿, 선택, 스크롤
  위치, 조합 중인 문자열, 찾기 막대의 상태다. 글, 줄 id, 이력, 판, 파일은 주인의 것이다.
  2단계에서는 원문 뷰(`hbs_view_source`)가 작업공간의 문서(계약 45)와 이 위젯을 잇는다.
- **원본.** `EditorSource`는 `hbs_text`의 줄을 그대로 비춘다. 줄은 LF나 CRLF로 끝나는 물리
  줄이고 홀로 있는 CR은 내용이다. 첫 줄의 `start`는 BOM 뒤이고 `text`에는 BOM도 줄바꿈도
  없다. `ending`은 `""`, `"\n"`, `"\r\n"`이고 `""`는 마지막 줄에만 있다. 빈 글에는 줄이 없고,
  줄바꿈으로 끝나는 글에는 빈 마지막 줄이 없다. `line_at`은 글을 훑지 않는다. 원본은 바뀌지
  않는 값이고 위젯은 그 `Rc` 하나와 보기 상태만 쥔다.
- **편집.** 키, 입력기, 붙여넣기가 글을 바꾸면 위젯은 `EditorHost::edit(&request)`를 부른다.
  요청은 위젯이 쥔 원본 위의 바이트 바꾸기들(차례대로이고 겹치지 않고 스칼라 경계 위다)과,
  바꾼 뒤의 글에서 위젯이 가질 선택(`selection_after`)이다. 주인은 그것을 바꾸지 않고 적용해
  다음 원본을 같은 호출 안에서 돌려준다. `None`은 거부다: 위젯은 원본, 선택, 스크롤을 그대로
  두고 `Rejected(Refused)`를 보낸다.
- **되돌리기와 다시 하기**도 같은 길이다: `EditorHost::history(step)`. 답(`HistoryReply`)은
  다음 원본과 새 글에서 바뀐 범위다. 이력은 주인의 것이다.
- **동기 호출.** `EditorHost`의 두 함수는 위젯의 갱신 안에서 돈다. 위젯 엔티티를 읽거나
  갱신하지 않는다. 필요한 것은 요청에 다 있다. 이 길이라서 키부터 주인의 답까지 위젯이 아직
  없는 글의 선택을 쥐는 사이가 없고, 거부는 돌려받는 값이고, 다음 그림은 주인이 돌려준 원본으로
  그려진다. 그래서 친 글자는 백그라운드 재해석보다 먼저 보인다(`ux.md` 4절).
- **세대.** `generation()`은 위젯이 받은 원본의 수다. 생성할 때 0이고, 편집의 답,
  되돌리기·다시 하기의 답, `set_source`마다 하나 오른다. 문서의 판이 아니다. 찾기의 요청과 답,
  주인의 편집(`edit`)은 계산한 세대를 대고, 지난 세대의 것은 거부된다.
- **밖에서 온 변경**(폼 편집, 받아들인 제안, 뒤 단계의 것)은 `set_source`로 온다(46.9). 주인은
  언제나 새 원본을 줄 수 있고, 위젯은 주인이 바꾼 글을 계속 보이지 않는다.
- **알림**은 gpui 사건 `EditorEvent`다. 답이 필요 없는 것들이다: 선택이 바뀜
  (`SelectionChanged`), 찾기와 바꾸기의 요청, 막대가 닫힘, 거부(`Rejected`), 글자 그리기 실패
  (`RenderFailed`. 그리기 경로에서 IO로 기록하지 않는다). 조합 중인 문자열의 표시는 선택의
  변경이 아니다.

### 46.5 문서 편집기: 줄과 위치

- 위젯은 `line_count()`개의 줄을 보이고, 글이 비었거나 마지막 줄에 줄바꿈이 있으면 **끝 줄**
  하나를 더 보인다. 끝 줄은 줄처럼 번호가 붙고 캐럿만 놓인다.
- `line_at(offset)`: 그 위치가 내용, 줄바꿈, BOM 가운데 하나에 드는 줄의 번호다.
  `offset == len()`이면 마지막 줄에 줄바꿈이 없을 때 그 줄, 있으면 `line_count()`(끝 줄)다.
  `len()`보다 크면 `None`이다.
- **캐럿의 자리.** `line(0).start`(빈 글은 0)부터 `len()`까지이고, 스칼라 경계 위이고, CRLF의
  두 바이트 사이가 아니다. 그래서 BOM은 선택하거나 지울 수 없다(`quality-rules.md` WU-7).
  홀로 있는 CR은 내용이고 내용으로 그린다(46.12).
- **닿은 줄.** 선택의 시작이 있는 줄부터 끝이 있는 줄까지다. 선택이 비어 있지 않고 어떤 줄의
  내용 시작에서 끝나면 그 마지막 줄은 닿은 줄이 아니다. 선택이 비었으면 캐럿의 줄이다. 끝 줄은
  닿은 줄이 되지 않는다.
- **빈 줄**(결정 A1.7). 내용이 없거나 빈칸(U+0020)과 탭 문자만 있는 줄이다. 주석 켜고 끄기와
  들여쓰기가 빈 줄을 건너뛴다. 내어쓰기는 건너뛰지 않는다(46.7).
- **글자의 부류**(낱말 규칙): 공백(`char::is_whitespace`), 낱말 글자(`char::is_alphanumeric`
  또는 `_`), 그 밖. 줄바꿈은 공백으로 친다. Zed는 낱말 글자를 언어에서 정하는데(참고서 §8.2)
  위젯은 언어를 모른다.

### 46.6 문서 편집기: 키

**표 1: 글에 포커스가 있을 때** (`EDITOR_KEYMAP`, 56줄). 찾기 칸에 포커스가 있으면 이 표의
줄은 하나도 동작하지 않는다. 키는 참고서의 표기이고 키 하나로 된 묶음만 있다(차례로 누르는
키가 없다). 근거는 참고서 §8.12의 동작과 문맥이다. 문맥은 따로 적지 않으면 `Editor`다.

| 키 | 동작 | 근거 |
|---|---|---|
| `left` `right` `up` `down` | `Move(Left)`, `Move(Right)`, `Move(Up)`, `Move(Down)` | `editor::MoveLeft`, `MoveRight`, `MoveUp`, `MoveDown` |
| `ctrl-left` `ctrl-right` | `Move(PreviousWordStart)`, `Move(NextWordEnd)` | `editor::MoveToPreviousWordStart`, `MoveToNextWordEnd` |
| `home` `end` | `Move(LineStart)`, `Move(LineEnd)` | `editor::MoveToBeginningOfLine`, `MoveToEndOfLine`(인자의 뜻은 46.7) |
| `pageup` `pagedown` | `Move(PageUp)`, `Move(PageDown)` | `editor::MovePageUp`, `MovePageDown` |
| `ctrl-home` `ctrl-end` | `Move(DocumentStart)`, `Move(DocumentEnd)` | `editor::MoveToBeginning`, `MoveToEnd` |
| `shift-left` `shift-right` `shift-up` `shift-down` `ctrl-shift-left` `ctrl-shift-right` `shift-home` `shift-end` `shift-pageup` `shift-pagedown` `ctrl-shift-home` `ctrl-shift-end` | 위 열두 키의 같은 이동의 `Select(..)` | `editor::SelectLeft`, `SelectRight`, `SelectUp`, `SelectDown`, `SelectToPreviousWordStart`, `SelectToNextWordEnd`, `SelectToBeginningOfLine`, `SelectToEndOfLine`, `SelectPageUp`, `SelectPageDown`, `SelectToBeginning`, `SelectToEnd` |
| `ctrl-a` | `SelectAll` | `editor::SelectAll` |
| `backspace` `shift-backspace` | `DeleteBackward` | `editor::Backspace` |
| `delete` | `DeleteForward` | `editor::Delete` |
| `ctrl-backspace` `ctrl-delete` | `DeleteToPreviousWordStart`, `DeleteToNextWordEnd` | 같은 이름의 `editor::` 동작 |
| `enter` `shift-enter` | `InsertLineBreak` | `editor::Newline`, 문맥 `Editor && mode == full` |
| `tab` `shift-tab` | `Tab`, `Backtab` | `editor::Tab`, `editor::Backtab` |
| `ctrl-]` `ctrl-[` | `Indent`, `Outdent` | `editor::Indent`, `editor::Outdent` |
| `ctrl-/` | `ToggleComment` | `editor::ToggleComments` |
| `alt-up` `alt-down` | `MoveLinesUp`, `MoveLinesDown` | `editor::MoveLineUp`, `MoveLineDown` |
| `shift-alt-up` `shift-alt-down` | `DuplicateLinesUp`, `DuplicateLinesDown` | `editor::DuplicateLineUp`, `DuplicateLineDown` |
| `ctrl-x` `shift-delete` | `Cut` | `editor::Cut` |
| `ctrl-c` `ctrl-insert` | `Copy` | `editor::Copy` |
| `ctrl-v` `shift-insert` | `Paste` | `editor::Paste` |
| `ctrl-z` | `Undo` | `editor::Undo` |
| `ctrl-y` `ctrl-shift-z` | `Redo` | `editor::Redo` |
| `ctrl-f` | `OpenFind` | `buffer_search::Deploy`, 문맥 `Editor && mode == full` |
| `ctrl-h` | `OpenReplace` | `buffer_search::DeployReplace`, 문맥 `Editor && mode == full` |
| `f3` `shift-f3` | `FindNext`, `FindPrevious` | `search::SelectNextMatch`, `SelectPreviousMatch`, 문맥 `Pane` |
| `alt-c` | `ToggleFindCase` | `search::ToggleCaseSensitive`, 문맥 `Pane` |
| `escape` | `CloseFind` | 우리가 정함. Zed는 `Editor`의 `escape`를 `editor::Cancel`에 묶고 그것이 무엇을 취소하는지는 확인하지 못했다(참고서 §8.2) |

- `f3`, `shift-f3`, `alt-c`, `escape`는 찾기 막대가 보일 때만 동작한다. 막대가 없으면 위젯은
  이 넷을 처리하지도 소비하지도 않는다.
- 이 표의 줄은 `RESERVED_KEYS`, F4, 셸의 고정 키(`hbs_shell.md`), `ux.md` 8.1절의 권한과
  수락·거절의 키를 쓰지 않는다.

**표 2: 찾기 칸에 포커스가 있을 때** (`FIND_BAR_KEYMAP`, 12줄). Zed의 문맥은 따로 적지 않으면
`BufferSearchBar`다.

| 키 | 칸 | 동작 | 근거 |
|---|---|---|---|
| `enter` | 검색 칸 | `FindNext` | `search::SelectNextMatch` |
| `enter` | 바꾸기 칸 | `ReplaceActive` | `search::ReplaceNext`, 문맥 `BufferSearchBar && in_replace > Editor`. 그 속성이 참인 때는 확인하지 못했고 "바꾸기 칸에 포커스가 있을 때"로 읽은 것은 우리다(참고서 §8.7) |
| `ctrl-enter` | 바꾸기 칸 | `ReplaceAll` | `search::ReplaceAll`, 같은 문맥 |
| `shift-enter` | 두 칸 | `FindPrevious` | `search::SelectPreviousMatch` |
| `f3` `shift-f3` | 두 칸 | `FindNext`, `FindPrevious` | `search::SelectNextMatch`, `SelectPreviousMatch`, 문맥 `Pane` |
| `alt-c` | 두 칸 | `ToggleFindCase` | `search::ToggleCaseSensitive`, 문맥 `Pane` |
| `ctrl-f` | 두 칸 | `OpenFind`(포커스가 검색 칸으로) | `search::FocusSearch` |
| `ctrl-h` | 두 칸 | `ToggleReplace` | `search::ToggleReplace` |
| `tab` | 두 칸 | `FocusText` | `buffer_search::FocusEditor` |
| `shift-tab` | 두 칸 | `FocusText` | 우리가 정함(`ux.md` 4.4) |
| `escape` | 두 칸 | `CloseFind` | `buffer_search::Dismiss` |

- 찾기 칸은 키트의 `TextInput`이고, `TextInput`은 Shift가 있든 없든 `enter`를 소비한다. 그래서
  막대는 이 표의 키를 막대 요소의 capture 단계 리스너에서 칸보다 먼저 받는다. 칸이 조합 중이거나
  포커스 이전을 기다리는 동안 그 리스너는 아무것도 하지 않는다. 그래서 막대의 키가 검색 칸의
  조합을 끊지 않는다.
- 표에 없는 키는 칸의 키(캐럿, 클립보드)이고 그다음은 앱의 것이다. 검색 칸의 `ctrl-z`는
  문서를 되돌리지 않는다.
- 막대의 단추(이전, 다음, 대소문자, 바꾸기, 모두 바꾸기, 닫기)는 포인터로 누르는 것이고 Tab으로
  서는 자리가 아니다. 단추마다 이 표에 키가 있어서 키보드만으로 막대를 다 쓸 수 있다. 키트의
  스크롤 막대와 같은 규칙이다.

**Tab은 편집기 안에 머문다**(`ux.md` 4.2, 7.1). 글에 포커스가 있으면 `tab`과 `shift-tab`은
들여쓰기와 내어쓰기이고 포커스를 옮기지 않는다. 영역의 순환(`FocusRegion`, `focus_scope`)은 이
키를 받지 않는다. 편집기에서 나가는 키는 부모가 준다(46.13). 여러 줄 입력(`TextArea`)의 Tab은
그대로 영역 안의 순환이다.

**키 보호와 문맥.** (계약 변경 KEY-C로 바뀜: 편집기의 키는 등록된 묶음이고 보호는 그 묶음에서
짓는다. 이 절 끝의 「계약 변경 KEY-C: 키트의 키」 3.) 글 요소는 키 문맥 `HbsTextInput HbsEditor`를 갖고, 조합 중이거나 포커스
이전을 기다리는 동안에는 `composing`도 갖는다. 그래서 한 줄 입력의 키 보호(T058, `NoAction`)가
편집기에도 걸리고, `install_text_input_keymap`은 표 1의 나머지 줄에 `HbsEditor` 문맥의
`NoAction`을 더한다. 글에 포커스가 있는 동안 앱 바인딩은 편집기의 키를 가져가지 못한다. 새 설치
함수는 없고 호출자의 의무(모든 앱 바인딩에 문맥, 보호는 마지막에 한 번)는 그대로다. 위젯은
표의 키를 자기 키 리스너로 처리한다. 표에 없는 키는 소비하지 않으므로 앱 바인딩에 닿는다.

**찾기 칸과 앱 바인딩: 호출자의 의무**(결정 10절, 요청 3. 계약 변경 KEY-C로 바뀜: 찾기 칸은
`HbsFindBar`와 제 이름의 문맥을 갖고 막대의 키는 그 문맥의 묶음이다. 「계약 변경 KEY-C: 키트의 키」 3.) 찾기 칸은 키트의 `TextInput`이고
`HbsEditor` 문맥을 갖지 않는다. 가졌다면 칸의 `ctrl-z` 같은 표 2 밖의 키도 앱에 닿지 못했을 것이다
(표 2 아래 둘째 항목). 그래서 찾기 칸에서 앱 바인딩을 막는 것은 한 줄 입력의 보호(T058)다. 그 보호
키에 들지 않는 표 2의 키(`ctrl-f`, `ctrl-h`, `f3`, `shift-f3`, `alt-c`, `ctrl-enter`, `shift-enter`)에
앱이 바인딩을 두면, 찾기 칸에 포커스가 있는 동안 그 바인딩이 막대보다 먼저 돈다. gpui는 키 바인딩을 키 리스너보다
먼저 보내기 때문이다. 이것을 아는 것은 호출자의 의무다(46.13). 1단계에는 그런 바인딩이 없다: 셸의
고정 키(`hbs_shell.md`)는 이 일곱과 겹치지 않는다.

### 46.7 문서 편집기: 편집 규칙

편집 규칙의 원문은 `ux.md` 4.2절([요구])과 4.3절([출발점])이다. 아래는 같은 규칙을 위젯의
요청으로 적은 것이고, 계획이 정하지 않았던 곳은 주도 세션의 답(2026-11-20, 결정 5절의
A1.1~A1.13과 6절의 a, d, e)으로 채웠다. 그 답도 [출발점]이다. 규칙마다
`fixtures::cases::editor_cases()`에 바이트 사례가 있다(46.21). "요청"의 칸은 `EditKind`다.

| 동작 | 규칙 | 요청 |
|---|---|---|
| 친 글자, 조합의 확정 | 선택을 바꿔 넣는다. 닫는 짝을 넣지 않고 감싸지 않는다(`ux.md` 4절). 줄바꿈(CR, LF)이 든 글은 `Rejected(Input(Multiline))`이다. 줄바꿈은 `InsertLineBreak`와 `Paste`로만 들어온다 | `Typing`, `Composition` |
| 글의 줄바꿈 | 넣는 자리가 있는 줄의 줄바꿈. 그 줄에 없으면 윗줄의 것. 그것도 없으면 `EditorOptions::line_break`. 끝 줄에서는 마지막 줄의 것이다 | |
| `InsertLineBreak` | 선택을 글의 줄바꿈과, 선택의 시작이 있는 줄의 머리 공백(빈칸과 탭) 가운데 선택의 시작보다 앞에 있는 것으로 바꾼다. 구문을 보고 들여쓰기를 정하지 않는다 | `LineBreak` |
| `Paste` | 선택을 클립보드의 글로 바꾼다. 글 안의 `"\r\n"`과 `"\n"`은 넣는 자리의 줄바꿈이 된다. 홀로 있는 `"\r"`과 그 밖의 글자는 그대로다. 들여쓰기를 다시 맞추지 않는다 | `Paste` |
| `Cut`, `Copy` | 선택한 글을 줄바꿈까지 그대로 gpui 클립보드에 쓴다(`Cut`은 그것을 지운다). 선택이 비었으면 아무 일도 없고 클립보드를 쓰지 않는다. U+0000이 든 선택은 `Rejected(ClipboardNul)`이고 아무것도 자르거나 쓰지 않는다: Windows 클립보드는 그 글자를 나르지 못해(gpui가 빈칸을 쓴다) 바뀐 글이 돌아오기 때문이다 | `Cut` |
| `DeleteBackward`, `DeleteForward` | 선택이 있으면 선택을, 없으면 스칼라 하나를 지운다. 줄의 경계에서는 줄바꿈 전체를 지운다. 글의 처음(BOM 뒤)과 끝에서는 아무 일도 없다 [출발점] | `Delete` |
| `Move(PreviousWordStart)`, `Move(NextWordEnd)` | 이전 낱말의 처음으로: 왼쪽의 공백을 건너뛰고, 한 부류의 글자가 이어진 덩어리 하나를 지나 그 처음에 선다. 다음 낱말의 끝으로: 오른쪽의 공백을 건너뛰고, 덩어리 하나를 지나 그 끝에 선다 [출발점]. 두 동작의 이름과 공백·문장 부호에서 멈춘다는 것은 참고서 §8.2. 선택이 있으면 선택의 머리에서 옮기고 캐럿 하나로 접힌다(결정 10절, S1-G1a의 읽기 4) | |
| `DeleteToPreviousWordStart`, `DeleteToNextWordEnd` | 선택이 있으면 `DeleteBackward`처럼 그 선택을 지운다(결정 10절, S1-G1a의 읽기 4). 빈 선택이면 캐럿부터 같은 이름의 이동이 닿을 자리까지 지운다. 예외 둘: 그 방향으로 캐럿 옆에 공백이 둘 이상 이어져 있으면 그 공백들만 지운다(참고서 §8.2). 줄바꿈을 넘지 않는다: 캐럿이 줄의 처음(뒤로)이나 끝(앞으로)에 있지 않으면 지우기는 그 줄의 경계에서 멈춘다. 이어진 공백이 줄바꿈까지 닿아도 그렇다. 줄의 처음이나 끝에서는 줄바꿈만 지운다(A1.11) [출발점] | `Delete` |
| `Tab`(빈 선택) | 캐럿부터 다음 들여쓰기 칸까지 빈칸을 넣는다. 칸은 줄의 내용 시작부터 스칼라로 세어(탭 문자도 하나로 센다) 들여쓰기 폭의 배수인 자리다. 탭 문자를 넣지 않는다(참고서 §8.3 `hard_tabs` false, 설계 6.2절). 친 글자다: 요청 하나이고, 친 빈칸처럼 `continues`의 묶음을 잇는다(A1.1). 넣기와 들여쓰기의 갈림은 [출발점] | `Typing` |
| `Tab`(선택 있음) | `Indent`와 같다 | `Indent` |
| `Indent` | 닿은 줄 가운데 빈 줄(46.5)이 아닌 줄마다 내용 시작에 들여쓰기 폭만큼 빈칸을 넣는다. 요청 하나 [출발점] | `Indent` |
| `Backtab`, `Outdent` | 닿은 줄마다 머리의 빈칸을 들여쓰기 폭까지, 또는 머리의 탭 문자 하나를 지운다. 빈 줄도 건너뛰지 않는다: 빈칸뿐인 줄은 그 빈칸을 잃는다. 머리 공백이 없는 줄은 그대로다. 요청 하나. 두 동작은 같은 일을 한다 [출발점] | `Outdent` |
| `ToggleComment` | 주석 글머리가 있어야 한다. 없으면 `Rejected(NoCommentPrefix)`. 닿은 줄 가운데 빈 줄(46.5)은 보지 않고 바꾸지 않는다. 나머지 줄이 모두 머리 공백 뒤에서 글머리로 시작하면 줄마다 글머리와 그 뒤의 빈칸 하나(있을 때)를 지운다. 아니면 그 줄들의 머리 공백 폭 가운데 가장 작은 자리에 글머리와 빈칸 하나를 줄마다 넣는다. 요청 하나. 빈 선택이면 캐럿의 줄이 대상이다(참고서 §8.4). 편집 뒤의 선택은 표 아래의 "편집 뒤의 선택". 나머지는 [출발점] | `ToggleComment` |
| `MoveLinesUp`, `MoveLinesDown` | 닿은 줄들의 내용이 윗줄이나 아랫줄의 내용과 자리를 바꾼다. 글 안의 줄바꿈들의 차례는 바뀌지 않는다. 그래서 줄바꿈 없이 끝나는 마지막 줄은 그대로 줄바꿈 없이 끝난다. 요청은 편집 하나다: 옮기는 줄들과 이웃 줄을 덮는 가장 작은 바이트 범위, 곧 위쪽 줄의 내용 시작부터 아래쪽 줄의 내용 끝까지를 바꾼다(A1.2). 첫 줄에서 위로, 마지막 줄에서 아래로는 아무 일도 없다. 끝 줄은 닿은 줄이 아니므로 캐럿이 끝 줄에 있으면 아무 일도 없다. 선택은 줄과 함께 옮겨 간다(표 아래의 "줄 옮기기의 선택") [출발점] | `MoveLines` |
| `DuplicateLinesUp`, `DuplicateLinesDown` | 닿은 줄들의 사본을 줄바꿈까지 그대로 그 위나 아래에 넣는다. 닿은 마지막 줄에 줄바꿈이 없으면 두 덩어리 사이에 글의 줄바꿈을 넣고 결과의 마지막 줄은 줄바꿈 없이 끝난다. 선택은 동작의 방향 쪽 사본에 놓인다 [출발점] | `DuplicateLines` |
| `Move(Left)`, `Move(Right)`(선택 있음) | 선택의 시작(`left`)이나 끝(`right`)으로 접히고 더 가지 않는다(A1.4) [출발점] | |
| `Move(Up, Down, PageUp, PageDown)` | 이어지는 이동에서 가로 위치를 지킨다(여러 줄 입력과 같다). 첫 줄의 `up`은 그 줄의 0열(내용 시작)로, 마지막 줄의 `down`은 그 줄의 끝으로 간다. 끝 줄이 있으면 마지막 줄은 끝 줄이다. 한 쪽은 보이는 영역에 통째로 보이는 줄 수이고 적어도 한 줄이다(A1.5, 키트의 목록 규칙). 첫 줄의 `pageup`과 마지막 줄의 `pagedown`도 `up`, `down`과 같다. 다른 줄에서 한 쪽이 첫 줄이나 마지막 줄을 넘으면 그 줄에서 멈추고 가로 위치를 지킨다. 첫 줄에서 `up`으로 0열에 간 뒤의 `down`도 지켜 둔 가로 위치로 간다. 선택이 있으면 선택의 머리에서 옮기고 캐럿 하나로 접힌다(결정 10절, S1-G1a의 읽기 4와 5) [출발점] | |
| `Move(LineStart)` | 줄의 내용 시작(0열). 들여쓰기의 끝에 먼저 서지 않는다 [출발점]. Zed의 묶음에 붙은 인자 `stop_at_indent`의 뜻은 확인하지 못했고(참고서 §8.12), 인자의 이름에서 뜻을 읽지 않는다 | |
| `SelectAll` | 글 전체(BOM 뒤부터 끝까지)를 앞 방향으로 고른다: 닻은 처음, 머리는 끝(A1.3) [출발점] | |
| `Undo`, `Redo` | `EditorHost::history`. 답이 오면 캐럿은 `changed.end`에 접혀 놓이고 드러난다. 주인이 준 `changed.end`가 새 글의 캐럿 자리(46.5)가 아니면 그 앞의 가장 가까운 자리로 당긴다(결정 10절, S1-G1a의 읽기 2. 주인의 계약 위반에 대한 방어다). 편집하기 전의 선택을 되살리지 않는다. `None`(되돌릴 것이 없음 또는 거부)이면 위젯은 그대로이고 아무것도 보내지 않는다 | |
| `edit`(주인) | 46.9 | `Replace`, `ReplaceAll`, `Program` 등 주인이 고른 것 |

- **바꿀 것이 없으면 요청이 없다**(A1.6). 편집이 하나도 생기지 않는 동작(첫 줄의
  `MoveLinesUp`, 머리 공백이 없는 줄의 `Outdent`, 빈 줄만 닿은 `Indent`와 `ToggleComment` 같은 것)은
  주인을 부르지 않는다. 요청의 `edits`는 비지 않는다.
- **편집 뒤의 선택.** 선택의 끝이 바뀐 글 안에 있었으면 그 동작의 규칙을 따른다. 바뀐 글의
  앞에 있었으면 그대로이고 뒤에 있었으면 밀린다. `Indent`에서 닿은 줄의 내용 시작에 정확히 있던
  끝은 그 자리에 남는다. `ToggleComment`와 `Outdent`에서 편집 지점과 같은 자리의 끝은, 선택의
  시작이면 넣은 글의 앞에 남고 선택의 끝이면 넣은 글의 뒤로 간다(A1.10). 시작과 끝은 범위의
  것이고 닻과 캐럿의 것이 아니다. 지우는 편집(`Outdent`, 주석 지우기)에서는 지운 범위의 안이나
  양 끝에 있던 끝이 지운 범위의 시작에 놓인다. 빈 선택(캐럿 하나)이 `ToggleComment`의 넣는
  자리에 있으면 캐럿은 넣은 글의 뒤로, 그 줄의 내용과 함께 간다(답 6절 a). A1.10의 시작과 끝의
  규칙은 비지 않은 선택의 것이다.
- **새로 생긴 CRLF**(결정 10절, S1-G1a의 읽기 3). 편집 때문에 새 글에서 CR과 LF가 이어지면(붙여 넣은
  홀로 있는 CR 뒤에 LF가 오거나, 그 사이의 글자를 지움) 그 두 바이트 사이는 캐럿의 자리가 아니다
  (46.5). 그 사이에 떨어질 선택의 끝은 CR 앞에 놓인다.
- **줄 옮기기의 선택**(답 6절 d). 닿은 줄의 안에 있던 선택의 끝은 그 줄과 함께 옮겨 가고 줄 안의
  자리를 지킨다. 선택이 닿지 않은 줄의 내용 시작에서 끝나면 그 줄은 옮기는 덩어리에 들지 않고,
  그 끝은 덩어리를 따라간다: 옮긴 뒤에 덩어리 바로 다음에 오는 줄의 내용 시작에 놓인다. 그 자리가
  편집 범위 밖이어도 그렇다(위로 옮길 때). 그래서 선택은 옮긴 줄에 대해 모양을 지킨다. 닻과 머리의
  방향도 그대로다.
- **`continues`(되돌리기의 묶음)** [출발점]. 요청의 `continues`가 참인 때: `Typing`(빈 선택의
  `Tab`을 포함한다, A1.1)이나 `Composition` 요청이 바로 앞의 그런 요청이 넣은 글의 끝에 이어
  넣을 때, 또는 스칼라 하나를 지우는 `Delete` 요청이 같은 방향의 그런 요청에 이어질 때다. 그
  사이에 캐럿 이동, 다른 요청,
  줄바꿈, `set_source`, 포커스 잃음이 없어야 한다. 여러 줄의 선택 위에서 시작한 조합의 확정은
  그 선택을 지운 위젯의 `Delete` 요청에 이어진다(46.10). 거부된 요청도 묶음을 끊는다. `Err`로
  끝난 호출(주인의 `edit`, `set_selection`, `set_source` 같은 것)은 끊지 않는다: 아무것도 바꾸지
  않았으므로 바로 뒤에 친 글자는 묶음을 잇는다(46.3, 답 6절 e). 시계로 끊지 않는다. 묶는 일
  자체는 주인이 한다(계약 45의 `EditMerge`).
  "스칼라 하나"는 글자 그대로 센다(꾸러미 S1-C 결정 18절, S1-G1a의 설계 결정). `DeleteBackward`나
  `DeleteForward`가 줄의 경계에서 CRLF를 지우는 요청은 스칼라 둘이므로 앞의 묶음을 잇지 않고, 뒤의
  지우기가 이을 묶음도 열지 않는다. LF 하나나 홀로 있는 CR을 지우는 요청은 스칼라 하나다.

### 46.8 문서 편집기: 마우스

- 누르면 캐럿을 놓는다. Shift를 누른 채 누르면 선택을 넓힌다(키트의 입력 규칙. Zed의 동작은
  확인하지 못했다, 참고서 §8.2). 끌면 선택한다. 두 번 누르면 포인터 아래의 한 부류의 글자
  덩어리(낱말 글자, 공백, 그 밖의 글자 가운데 하나)를 선택한다(참고서 §8.2). 그 선택은 앞
  방향이다: 닻은 덩어리의 처음, 머리는 끝이다(A1.3). 덩어리의 부류는 포인터 자리 뒤의 글자의
  것이고, 줄의 끝에서는 그 앞 글자의 것이다(결정 10절, S1-G1a의 읽기 9).
- gutter를 누르면 그 줄에서 보이는 글의 왼쪽 끝 열에 캐럿을 놓는다(같은 읽기 9).
- 휠과 키트의 `Scrollbar`가 두 축을 넘긴다. 보이는 영역의 가장자리 근처를 눌러도 스크롤하지
  않는다(참고서 §8.2 `autoscroll_on_clicks` false). 끌다가 보이는 영역을 벗어나면 마우스가
  움직였다는 사건이 올 때만 스크롤한다. 타이머가 없다(PF-4).
- 포인터가 가리키는 위치는 46.12의 표시 글의 대응으로 계산한다.
- 1단계에 없는 것: 세 번 누르기, 선택을 끌어서 옮기기, alt-누르기(여러 커서는 `ux.md` 4절이
  뺐다).

### 46.9 문서 편집기: 밖에서 온 글과 주인의 편집

- `set_source(source, Reset)`: 다른 글이다. 캐럿은 글의 첫 위치로, 스크롤은 위와 왼쪽 끝으로
  간다. 세대가 오른다.
- `set_source(source, Replaced { old, new })`: 같은 글을 다른 곳에서 고친 것이다. `old`는 위젯이
  쥔 원본의 범위이고 `new`는 그 자리에 들어간 새 원본의 범위다. 선택의 끝이 `old`의 앞이면
  그대로, 뒤면 길이의 차만큼 밀리고, 안이면 `new.end`로 간다. 스크롤 위치는 지킨다. 세대가
  오른다. 맞지 않는 쌍(범위가 그 글 밖이거나 스칼라 경계가 아님, 두 길이가 새 글의 길이와 맞지
  않음, `old.start`와 `new.start`가 다름)은 `Input(InvalidRange)`로 거부하고 위젯은 이전 원본을
  지킨다. 그때 주인은 `Reset`을 준다.
  - 읽기(결정 10절, S1-G1a의 읽기 1). 쌍은 앞부분이 그대로라는 뜻이므로 `old.start == new.start`여야
    맞는다. "안"은 닫힌 구간이다: `old.start`나 `old.end`에 있는 끝도 `new.end`로 간다. 옮긴 끝이 새
    글의 캐럿 자리(46.5)가 아니면(CRLF의 두 바이트 사이 같은 곳) 그 앞의 가장 가까운 자리로 당긴다.
- 세대가 오를 때마다 찾기 막대의 일치는 곧바로 버려진다(46.11).
- 조합 중에는 `edit`, `set_selection`, `perform`이 `Err(Input(Composing))`이고 아무것도 바꾸지
  않는다. 이어 가야 하는 주인은 먼저 `commit_composition`을 부른다. `set_source`, `reveal`,
  `set_find_matches`는 조합 중에도 받는다(조합과의 관계는 46.10).
- `edit(generation, edits, kind, selection_after)`: 주인이 위젯을 거쳐 글을 바꾸는 길이다
  (바꾸기, 뒤 단계의 완성). `generation`은 그 편집을 계산한 세대다. 맞으면 키의 요청과 같이
  `EditorHost::edit`를 거친다. `selection_after`가 `None`이면 캐럿은 바꾼 뒤의 글에서 마지막
  편집의 끝에 접힌다.
  - 검사의 차례. 조합 중이면 `Input(Composing)`, 세대가 지금의 것이 아니면 `Stale`, 범위의 끝이
    46.5의 자리가 아니면 `PositionOutOfRange`, 범위가 겹치거나 차례대로 있지 않거나 끝이 시작보다
    앞이면 `Overlap`, `selection_after`가 바꾼 뒤의 글에서 46.5의 자리가 아니면
    `PositionOutOfRange`다. 지난 세대의 위치는 지금 글에서 검사하지 않는다. 오류이면 아무것도
    보내지 않는다.
  - **돌려받는 값**(A1.8). `Ok(true)`: 주인이 편집을 적용했다. `Ok(false)`: 주인이 거부했다.
    그때 글과 선택은 그대로이고, 위젯은 키의 요청처럼 `Rejected(Refused)`를 보낸다. 거부는 오류가
    아니라 값이다. `edits`가 비었으면 보낼 것이 없으므로 아무것도 보내지 않고 `Ok(true)`다(A1.6).
- `set_selection`은 선택을 바꾸고, `reveal`은 범위가 보이도록 넘긴다(46.12의 여백). 두 끝은
  46.5의 캐럿의 자리여야 하고, 아니면 `Err(PositionOutOfRange)`이고 아무것도 바꾸지 않는다(A1.9).
- `reveal`의 범위(답 6절 b). 두 끝을 먼저 본다(`PositionOutOfRange`). 두 끝이 자리이고 끝이
  시작보다 앞이면(뒤집힌 범위) `Err(Input(InvalidRange))`이고 아무것도 넘기지 않는다. 빈 범위
  (`start == end`)는 그 캐럿 자리를 드러낸다. 갈래는 이 문서가 골랐다: 그 오류의 글이 뒤집힌 범위를
  말하고, `set_source`의 맞지 않는 바이트 쌍과 같은 갈래이기 때문이다. `PositionOutOfRange`는
  자리의 오류이고 뒤집힌 범위의 두 끝은 자리일 수 있다. `Overlap`의 글은 편집 범위를 말한다.
- `perform(action)`은 키 표의 동작을 키 없이 한다. 규칙은 키와 같다. 주인이 그 요청을 거부하면
  키처럼 `Rejected(Refused)`를 보내고 호출은 `Ok(())`다. `commit_composition`도 그렇다(46.10).
  둘은 입력의 길이므로 거부를 `Rejected`로만 알리고, 거부를 값으로 알리는 것은 주인의 코드가
  부르는 `edit`뿐이다(답 6절, 요청 1의 2).
  키가 `Rejected`로 알리는 그 밖의 거부(`NoCommentPrefix`, `ClipboardNul` 같은 것)를 `perform`은
  `Err`로 돌려준다(46.3의 "`Err`와 `Rejected`").
  찾기 막대가 없으면 `perform`의 `FindNext`, `FindPrevious`, `ToggleFindCase`, `CloseFind`,
  `ToggleReplace`는 키처럼 아무 일도 하지 않고 `Ok(())`다(결정 10절, S1-G1a의 읽기 7).

### 46.10 문서 편집기: IME와 하나의 입력 핵

조합의 규칙은 앞 절 T058의 "값·조합·범위"와 `ux.md` 4절이 먼저다. 아래는 문서 편집기에서 그
규칙이 닿지 않는 곳의 규칙이다. `ux.md` 4.5절의 [출발점]이고, Zed의 문서에는 IME 조합의 설명이
없다(참고서 §8.11). 실제 입력기에서 어떻게 되는지는 소유자 화면 확인표에 있다.

- 조합 중인 문자열은 위젯의 표시 상태다. 원본에 없고, 요청도 `SelectionChanged`도 만들지
  않는다.
- **범위의 기준.** `EntityInputHandler`의 범위는 UTF-16 코드 단위이고, **선택의 머리(캐럿)가
  있는 줄의 내용 시작부터** 그 줄의 글에 조합 중인 문자열을 얹은 것 위에서 센다. 키트의
  `InputBuffer`가 변환하고 검증한다. 줄을 벗어나거나 뒤집혔거나 서로게이트 쌍을 쪼개는 범위는
  `Rejected(Input(..))`이고 아무것도 바꾸지 않는다. 보고하는 선택은 선택 가운데 그 줄 안의
  부분이다. 두 입력은 값 전체의 처음부터 세는데, 문서는 그러기에 너무 크다.
- **한 줄 안의 선택 위에서 시작한 조합**은 키트의 규칙대로다: 조합 중인 문자열이 선택한 글의
  자리에 보이고 원본은 건드리지 않는다. 확정은 선택한 범위를 바꾸는 `Composition` 요청 하나다.
  조합이 빈 채로 끝나면(빈 조합 문자열이나 빈 확정) 선택한 글을 지우는 `Delete` 요청 하나다.
- **여러 줄에 걸친 선택 위에서 시작한 조합**은 먼저 그 선택을 주인에게 지우게 하고(`Delete`
  요청 하나) 캐럿에서 조합한다. 뒤따르는 확정은 `continues`가 참이라 지우기와 한 단계로
  묶인다. 지우기가 거부되면 조합은 시작되지 않고, 조합 중으로 보이는 것도 없고,
  `Rejected(Refused)`를 보낸다.
- 조합 중의 `replace_text_in_range(None, text)`는 확정이다: `Composition` 요청 하나. 선택을
  바꾸지 않은 조합을 빈 글로 끝내면 요청이 없다. 조합이 없으면 친 글자다: `Typing` 요청 하나
  (글과 선택이 모두 비었으면 아무것도 없다).
- **거부된 확정**은 조합을 끝낸다. 조합 중인 문자열을 버리고, 아무것도 넣지 않고,
  `Rejected(Refused)`를 보낸다. 위젯은 입력기의 다음 메시지를 받을 준비가 되어 있고, 주인이
  바꾸지 않는 원본 위에서 조합 중으로 남지 않는다.
- `unmark_text`, 포커스 잃음, 창의 비활성화, `commit_composition`은 조합 중인 문자열을 한 번
  확정한다. 되풀이해도 더 들어가지 않는다. 한 줄 입력의 알려진 한계(T058 결정 6: 비활성화 뒤
  늦게 온 결과가 음절을 되풀이할 수 있다)는 그대로이고 그 결과를 기대값으로 굳히는 시험은 없다.
- 조합 중에는 두 키 표의 키를 위젯이 처리하지 않고, 앱 바인딩은 `composing` 문맥으로 막힌다.
  위젯은 조합 키를 처리하려고 `stop_propagation`을 부르지 않는다. 조합 중의 붙여넣기는 거부된다
  (`Input(Composing)`).
- **조합 중의 `tab`과 `shift-tab`**: 위젯은 그 키를 키트의 포커스 이전 경로(`after_composition`:
  handler를 한 paint 동안 받지 않는 채로 두어 입력기에 끝내기를 청하고, 그 뒤 남은 조합을
  로컬 확정한다)에 "더 하는 일 없음"이라는 동작과 함께 넘기고 키를 소비한다. 그래서 조합이
  확정되고, 포커스는 편집기에 남고, 들여쓰기는 하지 않는다. 다음 `tab`이 들여쓴다. 앞
  `FocusRegion`이 같은 키에 쓰는 경로이고 그 동작만 "포커스 옮기기"가 아니다. 편집기가 키를 먼저
  받으므로 포커스는 편집기를 떠나지 않는다.
- 후보 경계(`bounds_for_range`)는 마지막 paint에서 답한다: 그 전에는 `None`, 그 뒤에는 글
  영역 안이다.
- **밖에서 온 글과 조합.** `Reset`, 그리고 `old`가 조합의 자리에 닿거나 겹치는 `Replaced`는
  조합 중인 문자열을 버리고 `Rejected(SourceChanged)`를 보낸다. 조합의 자리보다 통째로 앞이나
  뒤에 있는 `Replaced`에서는 옮겨진 자리에서 조합이 이어진다. 조합 중인 문자열은 표시이고,
  Windows의 입력기는 다음 메시지에 문자열 전체를 다시 보낸다.
- 편집기와 찾기 칸 사이, 다른 입력과의 사이에서 조합을 넘기는 일은 키트의 창별 경로 하나를
  쓴다(앞 절 "포커스 이전과 native 완료 한계").

**하나의 입력 핵**(`interfaces.md` 4.3). 편집기는 `TextInput`, `TextArea` 다음의 셋째
사용자다.

| 입력 핵의 부분 | 편집기 |
|---|---|
| `input_buffer.rs`: UTF-16과 UTF-8의 변환, 범위 검증, 조합의 겹침 표시 | 같은 `InputBuffer`에 선택의 머리가 있는 줄의 글 하나를 실어 쓴다. 모든 handler 범위와 조합 문자열이 그것을 거친다. S1-G1a는 이 파일에 더하기만 했다: `load_row`(줄의 글을 홀로 있는 CR까지 그대로 싣는다), `target_bytes`(범위의 바이트 목표), `mark_original`, `anchor`. 있는 함수는 그대로이고 두 입력의 시험은 고치지 않은 채 통과한다 |
| `InputError` | `EditorError::Input(InputError)`로 감싼다. 편집기는 범위나 조합의 오류를 따로 두지 않는다 |
| `input_focus.rs`: 창별 조합 이전(`after_composition`) | 두 입력처럼 등록한다. 다른 입력 클릭과 영역의 `tab`이 같은 길을 간다 |
| `input_keymap.rs`: `NoAction` 보호와 조합 문맥 | 46.6 |
| 값 | 나누지 않는다. 두 입력은 자기 값을 갖지만 편집기는 글을 갖지 않는다(46.4). buffer는 조회나 조합 동안 한 줄을 쥘 뿐이고 확정된 글의 원천이 아니다 |
| 줄바꿈 | 나누지 않는다. `TextArea`는 CRLF와 홀로 있는 CR을 LF로 바꾸지만 편집기는 원본의 바이트를 모두 지킨다(I1, WU-7). handler로 온 글에 CR이나 LF가 있으면 `TextInput`처럼 `Input(Multiline)`로 거부한다 |

### 46.11 문서 편집기: 찾기와 바꾸기

- **몫.** 막대, 그 키, 일치의 표시, 활성 일치, 바꾸기의 요청은 위젯의 몫이다. 글에서 찾는 일
  (1 ms를 넘을 수 있다)과 바꾸는 편집을 만드는 일은 주인의 몫이다. 일치는 문자 단위다(WU-7).
  위젯은 범위가 문자를 쪼개지 않는지만 본다.
- **막대.** 위젯의 경계 안에서 글 위에 그린다. 바꿀 때는 두 줄이다. 두 칸은 키트의 `TextInput`
  이다(`find_inputs()`). 막대의 자리와 배치는 우리가 정함이다. Zed의 것은 확인하지 못했다
  (참고서 §8.7).
- **열기.** 글에서 `OpenFind`는 막대를 보이고 검색 칸에 포커스를 둔다. 검색어는 선택이 비어
  있지 않고 한 줄 안에 있으면 그 선택으로, 아니면 캐럿 자리의 낱말 글자 덩어리로 채우고, 둘 다
  없으면 있던 검색어를 둔다. Zed에서 온 것은 새 검색어를 커서 아래 낱말로 채운다는 것뿐이다
  (`seed_search_query_from_cursor` `always`, 참고서 §8.7). 찾기 칸에서의 `OpenFind`는 검색 칸에
  포커스만 둔다.
- **바꾸기 줄과 포커스** [출발점]. `OpenReplace`는 바꾸기 줄과 함께 막대를 보인다. 검색어는
  `OpenFind`와 같은 규칙으로 채운다(A1.12). 막대가 숨어 있었으면 포커스는 검색 칸으로, 이미
  보였으면 바꾸기 칸으로 간다. `ToggleReplace`는 바꾸기
  줄을 켜고 끈다. 켜면 바꾸기 칸, 끄면 검색 칸으로 포커스가 간다. `FocusText`는 포커스를 글로
  돌리고 막대는 보이는 채로 둔다. 그래서 바꾸기 줄이 이미 보일 때 검색 칸에서 바꾸기 칸으로 가는
  길은 `ctrl-h` 두 번이다.
- **찾는 것.** 글자 그대로다. 옵션을 켜지 않으면 대소문자를 가리지 않는다(참고서 §8.7
  `search.case_sensitive` false). 정규식, 낱말 단위, 선택 안에서만 찾기, 검색 이력은 없다.
- **요청.** 막대가 보이고 검색어가 비어 있지 않으면, 검색어나 대소문자 옵션이나 세대가 바뀔
  때마다 위젯은 일치를 곧바로 버리고, 상태를 `Searching`으로 하고, `FindRequested`를 보낸다.
  그래서 이전 글의 표시와 개수가 지금 것으로 보이는 일이 없다(`overview.md` I3).
- **답.** 주인은 `set_find_matches(&request, matches)`로 답한다. 요청이 지금의 것(같은 세대,
  검색어, 옵션)이면 `Ok(true)`, 늦은 것이면 무시하고 `Ok(false)`다(콤보박스의 `set_candidates`와
  같은 모양). 범위는 차례대로이고, 겹치지 않고, 비지 않고, 글 안에 있고, 스칼라 경계 위여야
  한다. 아니면 답 전체를 거부하고 아무것도 바꾸지 않는다(상태도 그대로다). 검사의 차례(A1.9):
  `FIND_MATCHES_MAX`보다 많으면 `TooManyMatches`다. 그때 주인은 앞의 것들을 `complete: false`로
  보낸다. 그다음 범위를 차례로 보아, 비었거나(뒤집힌 범위도 든다) 글 밖에 있거나 스칼라 경계 위에
  있지 않은 첫 범위는 `InvalidMatch { index }`, 앞 범위의 끝보다 앞에서 시작하는 첫 범위는
  `Overlap`이다. 늦은 답은 검사하지 않고 무시한다(`Ok(false)`). 그 범위는 위젯이 이제 쥐지 않은
  글의 것이기 때문이다. 답의 검사는 범위의 수에 비례하고, 그래서 상한이 있다.
- **두 번째 답**(답 6절 c). 이미 답한 요청에 온 답은 늦은 답처럼 다룬다: 검사하지 않고, 아무것도
  바꾸지 않고, `Ok(false)`다. 답한 요청은 `Ok(true)`를 돌려준 답이 있는 지금의 요청이다. 그 답이
  `complete: false`였어도 그렇다. 그래서 한 요청의 답은 나눠 보낼 수 없다. `Err`로 거부된 답은
  아무것도 바꾸지 않았으므로(46.3) 요청은 아직 답을 기다리고, 그 뒤의 답은 첫 답으로 검사한다.
- **상태.** 범위가 없고 `complete`이면 `NoMatch`. 범위가 없고 `complete`가 아니면 아직
  `Searching`이다(아는 것이 없다). 범위가 있으면 `Matches`이고, `complete`가 아니면 개수는
  하한으로 보인다. 막대가 보이고 검색어가 비었으면 `EmptyQuery`이고, 그때 막대는 개수도 상태
  낱말도 보이지 않는다(A1.13). 검색어를 지우면 일치는 곧바로 버려지고 요청은 없다. 막대가
  없으면 `Hidden`이다. 모르는 것을 없음으로 보이지 않는다.
- **활성 일치.** 일치가 도착하면 선택의 시작이나 그 뒤에서 시작하는 첫 일치가 활성이고, 그런
  것이 없으면 첫 일치다 [출발점]. 도착만으로 선택은 바뀌지 않는다. `FindNext`와 `FindPrevious`는
  활성 일치를 끝에서 처음으로(이전은 처음에서 끝으로) 돌며 옮기고(참고서 §8.7 `search_wrap`
  true), 그것을 앞 방향으로 선택하고(닻은 일치의 처음, 머리는 끝, A1.3), 드러낸다. 일치는 `search.match_background`, 활성 일치는 `search.active_match_background`로
  칠한다(`ux.md` 9절).
- **바꾸기.** `ReplaceActive`와 `바꾸기` 단추는 `ReplaceRequested { scope: Active(range) }`를,
  `ReplaceAll`과 `모두 바꾸기` 단추는 `scope: All`을 보낸다. 상태가 `Matches`가 아니면 둘 다
  거부되고 아무것도 보내지 않는다. 주인은 `edit(request.find.generation, .., EditKind::Replace`
  또는 `ReplaceAll, None)`으로 편집한다. 그 사이에 낡은 요청은 거기서 `Stale`로 거부된다. 모두
  바꾸기는 요청 하나이고 되돌리기 한 번이다 [출발점].
- **닫기.** `CloseFind`와 닫기 단추는 막대를 숨기고, 일치를 버리고, 포커스를 글로 돌리고,
  `FindClosed`를 보낸다. 바꾸기 줄도 접는다. 그래서 다음 `OpenFind`는 바꾸기 줄 없이 막대를 연다
  (결정 10절, S1-G1a의 읽기 6).
- **단추**(결정 10절, S1-G1a의 읽기 8). 이전과 다음 단추는 끄지 않는다. 그 둘에 쓸 이유 문구가 없고,
  일치가 없으면 눌러도 아무 일도 없다. 이전, 다음, 닫기 단추는 키트의 아이콘(`Icon::Prev`,
  `Icon::Next`, `Icon::Close`)을 보인다. 키트의 아이콘 20개에 대소문자에 맞는 것이 없으므로
  대소문자 단추는 고정 문구 `대소문자 구분`(`FIND_CASE_TOOLTIP`)을 글로 보인다.

모든 상수는 `UiPhrase`(영어와 한국어의 짝)이고, 막대는 창의 언어(`UiStyle::language`)로 고른다.
언어가 바뀌면 열린 막대의 글, 두 칸의 자리 문구, 열린 툴팁이 곧바로 바뀐다(S7-LANG2, UI-14).

| 상수 | 영어 | 한국어 | 쓰는 곳 |
|---|---|---|---|
| `FIND_QUERY_PLACEHOLDER` | `Find` | `찾기` | 검색 칸의 자리 문구 |
| `FIND_REPLACEMENT_PLACEHOLDER` | `Replace` | `바꾸기` | 바꾸기 칸의 자리 문구 |
| `FIND_SEARCHING` | `Searching` | `찾는 중` | 상태 `Searching` |
| `FIND_NO_MATCH` | `No matches` | `일치 없음` | 상태 `NoMatch` |
| (`find_count_text`) | `{n}/{total}`, `{n}/{total} or more` | `{n}/{total}`, `{n}/{total} 이상` | 상태 `Matches`. `n`은 `active + 1` |
| `FIND_LOWER_BOUND_SUFFIX` | ` or more` | ` 이상`(앞에 빈칸) | 하한인 개수의 뒤 |
| `FIND_PREVIOUS_TOOLTIP`, `FIND_NEXT_TOOLTIP`, `FIND_CASE_TOOLTIP`, `FIND_CLOSE_TOOLTIP` | `Previous match`, `Next match`, `Match case`, `Close` | `이전 일치`, `다음 일치`, `대소문자 구분`, `닫기` | 단추의 툴팁 |
| `REPLACE_BUTTON`, `REPLACE_ALL_BUTTON` | `Replace`, `Replace all` | `바꾸기`, `모두 바꾸기` | 단추 |
| `FIND_UNAVAILABLE_NO_QUERY` | `Unavailable (no search text)` | `쓸 수 없음(검색어 없음)` | 상태 `EmptyQuery`에서 꺼진 바꾸기 단추 |
| `FIND_UNAVAILABLE_SEARCHING` | `Unavailable (searching)` | `쓸 수 없음(찾는 중)` | 상태 `Searching`에서 |
| `FIND_UNAVAILABLE_NO_MATCH` | `Unavailable (no matches)` | `쓸 수 없음(일치 없음)` | 상태 `NoMatch`에서 |

`쓸 수 없음(이유)`의 틀은 `ux.md` 3절의 선언된 짝이다. 키트는 `hbs_schema`를 모르므로 짝과 같은지는
조립의 시험이 본다(`hbstudio` `tests\lang`).

할 수 없는 단추는 숨기지 않고 이유와 함께 꺼 둔다(FB-3, `ux.md` 3절).

### 46.12 문서 편집기: 그리기와 기록

- **줄과 비용.** 줄을 감지 않는다(참고서 §8.10 `soft_wrap` `none`). 줄 하나가 행 하나다. 행의
  높이는 고정이고 내용 글꼴 크기의 1.5배다(여러 줄 입력과 같다). 보이는 줄만 배치하고 그린다
  (PF-2). 배치는 원본, 조합, 모양, 보이는 영역이 바뀔 때 하고 `render` 안에서 하지 않는다(PF-1).
  한 프레임의 일은 보이는 줄 수에 비례하고 글의 크기에 비례하지 않는다.
- **줄의 표시 글** [출발점](`ux.md` 4.6). 줄은 원본의 위치와 표시 자리 사이의 대응을 가진 표시
  글로 그린다. 캐럿, 선택, 일치, 후보 경계, 포인터가 가리키는 자리가 모두 그 대응을 거친다.
  - 탭 문자는 다음 탭 자리까지의 공백이다. 탭 자리는 그 줄의 글 영역의 시작부터 내용 글꼴의 빈칸
    폭 `EDITOR_TAB_COLUMNS`개마다 있다.
  - 그 밖의 C0 제어 문자와 U+007F(홀로 있는 CR과 U+0000을 포함한다)는 유니코드의 제어 그림
    문자(U+2400에 그 코드를 더한 글자, U+007F는 U+2421)로 `text.muted` 색으로 그린다. 그래서
    보이지 않았을 글자가 제 자리를 갖고, 캐럿이 그 앞과 뒤 어디에 있는지 보인다.
  - 그 밖의 공백(U+00A0, U+3000 같은 것)은 글꼴이 그리는 대로다. 표시는 계약 28의 진단이 한다.
- **세로.** 마지막 줄을 보이는 영역의 맨 위까지 올릴 수 있다(참고서 §8.10
  `scroll_beyond_last_line` `one_page`). 키보드로 옮기면 글이 허락하는 한 캐럿과 위아래 가장자리
  사이에 `EDITOR_SCROLL_MARGIN_ROWS`줄을 남긴다(참고서 §8.10).
- **가로** [출발점]. 위젯은 모든 줄을 배치해 보지 않고는 가장 넓은 줄을 모른다. 내용의 폭은 마지막
  `Reset`이나 모양 변경 뒤로 배치한 줄 가운데 가장 넓은 오른쪽 끝에 가로 여백을 더한 것이다. 더
  넓은 줄을 배치하면 늘고 그 사이에 줄지 않는다(`EditorFrame::content_width`). 캐럿을 드러낼 때
  글이 허락하는 한 캐럿과 좌우 가장자리 사이에 빈칸 `EDITOR_HSCROLL_MARGIN_COLUMNS`개의 폭을
  남긴다. 그래서 가로 스크롤바는 글 전체에서가 아니라 지금까지 배치한 가장 넓은 줄을 보인다.
- **아주 많은 줄.** 위치는 gpui와 키트의 `Scrollbar`처럼 `f32` 픽셀이다. 내용의 높이가 2^24
  픽셀(내용 글꼴 24에서 약 46만 줄)보다 작은 동안 줄의 위치는 정확하고, 그 위에서는 `f32`의
  눈금으로 반올림된다. 아주 긴 줄은 1단계에서 통째로 배치한다. 한도는 2단계의 측정이 정한다.
- **gutter와 토큰.** 줄 번호 자리는 최소 56 DIP이고 `EDITOR_GUTTER_MIN_DIGITS`글자와 오른쪽 14 DIP를 확보한다. 줄 수나 글꼴이 커지면 숫자 폭을 따라 넓어지며, 중단점과 멈춘 위치 표식도 숫자를 가리지 않는다(참고서 §8.9).
  지금 줄은 gutter와 글에서 모두 강조한다(참고서 §8.9 `current_line_highlight` `all`). 토큰
  (`ux.md` 9절): 바탕 `editor.background`, 글 `editor.foreground`, gutter
  `editor.gutter.background`, 지금 줄 `editor.active_line.background`와
  `editor.active_line_number`, 포인터 아래 줄의 번호 `editor.hover_line_number`, 그 밖의 번호
  `editor.line_number`, 캐럿과 선택 `players[0].cursor`와 `players[0].selection`, 조합의 밑줄
  `text.accent`, 찾기 막대 `toolbar.background`, 일치는 46.11. 포인터 아래 줄의 번호 토큰은 포인터가
  그 줄의 gutter에 있든 글에 있든 쓴다. 그 줄이 지금 줄이면 지금 줄의 토큰이 이긴다(결정 10절,
  S1-G1a의 읽기 9).
- 모양(글꼴, 테마)이 바뀌면 캐럿을 드러낸다. 키트의 목록, 여러 줄 입력과 같다(같은 읽기 9).
- 캐럿은 깜빡이지 않는다(`ux.md` 1절, PF-4). 스크롤 막대는 키트의 것이고 내용이 넘치면 언제나
  보인다.

| `EditorFrame` 필드 | 기록 |
|---|---|
| `bounds`, `gutter`, `text`, `find_bar` | 위젯, gutter, 글의 보이는 영역, 찾기 막대의 경계. 막대가 없으면 `find_bar`는 `None` |
| `find_status` | 그 프레임의 찾기 상태 |
| `total_rows`, `constructed` | 끝 줄을 포함한 전체 줄 수, 그 프레임에 그린 줄 수(그 프레임을 위해 새로 배치한 줄과 지난 프레임에서 지킨 줄을 함께 센다. 결정 10절, 요청 4). 그린 줄은 보이는 줄에 작은 상수를 더한 것을 넘지 않는다 |
| `rows` | 그린 줄마다 줄 번호, 경계, gutter의 번호, 번호의 토큰, 지금 줄인지 |
| `scroll`, `content_width`, `row_height`, `font_size` | 넘긴 거리, 46.12의 내용 폭, 행 높이, 적용한 내용 글꼴 크기 |
| `caret`, `selection`, `composition` | 그 프레임의 캐럿, 보이는 줄마다의 선택과 조합 밑줄의 경계. 모두 글의 보이는 영역 안이다. 캐럿과 선택은 키트의 입력처럼 글에 포커스가 없어도 기록한다. 칠하는 것은 포커스가 있을 때뿐이고 그것은 `focused`가 말한다(꾸러미 S1-C 결정 18절, S1-G1a의 설계 결정) |
| `matches` | 그 프레임에 그린 일치만. 일치 전부가 아니다 |
| `focused` | 글에 포커스가 있었는지. 참인 프레임에서만 캐럿과 선택을 칠한다 |

### 46.13 문서 편집기: 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 위젯은 스스로 글을 바꾸지 않는다. 모든 변경은 주인에게 보낸 요청이거나 주인이 준 원본이다.
- 요청의 범위는 올바르고, 차례대로이고, 겹치지 않고, 스칼라 경계 위다. BOM과 CRLF의 두 바이트는
  쪼개지지 않는다.
- 조합 중인 문자열은 확정되기 전에 요청에 들어가지 않는다.
- UTF-16 변환은 모두 키트의 하나의 입력 핵을 거친다.
- 한 프레임의 일은 보이는 줄에 비례하고 글의 크기에 비례하지 않는다.
- 거부된 요청은 원본, 선택, 스크롤을 그대로 두고 `Rejected(Refused)`를 보낸다.
- 이전 원본의 일치 표시와 개수는 지금 것으로 보이지 않는다. 답이 오기 전은 `찾는 중`이고
  `일치 없음`이 아니다.

**호출자의 의무.**

- 앱의 키 바인딩을 모두 문맥과 함께 등록하고, 키트의 보호(`install_text_input_keymap`)를
  마지막에 한 번 설치한 뒤 편집기를 만든다(T058).
- 찾기 막대의 키 가운데 한 줄 입력의 보호 키 밖에 있는 일곱에 앱 바인딩을 두면, 찾기 칸에 포커스가
  있는 동안 그 바인딩이 막대보다 먼저 돈다(46.6의 "찾기 칸과 앱 바인딩").
- 편집기에서 포커스를 내보내는 키를 준다. `tab`이 내보내지 않기 때문이다. 셸에서는 영역 키가
  그 일을 하고, 견본은 자기 키를 묶는다(46.21).
- `FindRequested`에 답한다. 찾는 일은 1 ms를 넘을 수 있으므로 백그라운드에서 하고 결과를
  `set_find_matches`로 준다. `ReplaceRequested`는 `edit`로 이룬다.
- `Rejected`의 오류를 보인다. 거부된 편집은 그 밖에는 조용하다. 자기 호출이 돌려준 `Err`는
  `Rejected`로 다시 오지 않으므로 호출한 쪽이 다룬다(46.3).
- `EditorHost` 안에서 편집기 엔티티를 읽거나 갱신하지 않는다(46.1).
- 줄바꿈이 하나도 없는 글에 넣을 줄바꿈을 `EditorOptions`로 준다. 그 값은 2단계의 원문 뷰
  계약이 정한다(`ux.md` 10절). 들여쓰기 폭과 주석 글머리도 주인이 준다. 위젯은 파일 종류를
  모른다.

**호출자가 가정하면 안 되는 것:** 위젯이 찾거나, 저장하거나, 이력을 기억하거나, 파일 종류를
안다. 주인이 원본을 돌려주기 전에 요청이 적용됐다. `tab`이 위젯을 떠난다. 조합 중에 `edit`나
`set_selection`이 동작한다. `generation`이 문서의 판과 같다. 위치가 다른 원본에서도 유효하다.
가로 스크롤바가 글 전체에서 가장 넓은 줄을 보인다. 아주 긴 줄이 싸다. 창 없는 그림이 실제
Windows의 그림과 같다. 임시 글꼴(`FONT_FAMILY`)이 고정 폭이거나 모든 제어 그림 문자의 글리프를
가졌다.

### 46.14 문서 편집기: Zed의 본보기와 차이

본보기는 Zed의 에디터다. Zed의 에디터 크레이트는 GPL이라 열지 않았고 근거는 참고서 §8과 §11이다.
차이의 원문은 `ux.md` 4.1절이다. 아래는 이 위젯에 닿는 것을 모은 것이다.

- **따르는 것.** 표 1의 56줄 가운데 55줄과 표 2의 12줄 가운데 11줄이 참고서 §8.12의 묶음이다.
  동작: 이전 낱말의 처음과 다음 낱말의 끝으로 가는 낱말 이동, 두 번 누르기의 낱말 선택, 가장자리
  근처를 눌러도 넘기지 않음(§8.2). 들여쓰기는 빈칸(§8.3). 지금 줄이나 선택에 붙는 줄 주석(§8.4).
  줄 옮기기와 복제(§8.5). 클립보드(§8.6). 옵션이 꺼진 찾기 막대, 끝에서 도는 다음 일치, 커서에서
  검색어 채우기(§8.7). 되돌리기와 다시 하기(§8.8). 네 자리 이상의 줄 번호와 gutter·글 양쪽의
  지금 줄 강조(§8.9). 줄 감기 없음, 세로 여백 3, 마지막 줄 뒤로 한 쪽 넘기기, 가로 여백 5(§8.10).
  탭 크기 4(§8.3). 있는 줄바꿈을 그대로 둠(§8.11).
- **하지 않거나 다르게 하는 것**(`ux.md` 4.1의 표). 캐럿이 깜빡이지 않는다. 선택한 글과 같은
  글을 강조하지 않는다. 선택 안의 공백을 그리지 않는 대신 제어 문자를 그림 문자로 그린다.
  들여쓰기 안내선이 없다(One 테마에 그 토큰이 없다). 글자를 쳐도 포인터를 숨기지 않는다. 선택을
  끌어서 옮기지 못한다. 닫는 짝을 넣거나 선택을 감싸지 않는다. 주석 줄에서 줄을 바꿔도 주석을
  잇지 않는다. 새 줄의 들여쓰기는 구문이 아니라 지금 줄의 머리 공백에서 온다. 붙여 넣은 글의
  들여쓰기를 맞추지 않는다. 정규식·낱말 단위·선택 안 찾기와 검색 이력이 없다. 일치를 스크롤바에
  표시하지 않는다. 스크롤바는 `auto`가 아니라 넘치면 언제나 보인다. gutter에는 줄 번호만 있다
  (접기, 책갈피, 실행, git 표시가 없다). 커서 위치 단추가 없다(상태 표시줄 항목은 등록하는 쪽의
  몫이다). 블록 주석이 없다.
- minimap, sticky scroll, 상대 줄 번호는 Zed에서도 기본으로 꺼져 있다(참고서 §8.9, §8.10).
  hbstudio에는 없다. 줄 감기도 Zed의 기본처럼 없다. Zed의 문서는 그 값에서도 너무 긴 줄은
  감는다고 적는데 그 길이는 확인하지 못했다.
- **가져오지 않는 Zed의 키.** 참고서 §8.12의 표에 있고 표 1, 표 2에 없는 묶음이다. 목록은
  `ux.md` 4.1절의 "가져오지 않는 Zed의 키" 표다: 낱말 안 조각의 이동·선택·지우기(`ctrl-alt-left`와
  `ctrl-alt-right`는 셸의 영역 키다), `ctrl-up`·`ctrl-down`, 줄 선택과 구문 마디·둘러싼 괄호·선택
  이력의 키, 여러 커서의 키, 주석의 둘째 키(`ctrl-k ctrl-c`)와 블록 주석, 줄 지우기·잇기·위아래 새
  줄, 줄 번호 켜고 끄기·한 쪽 스크롤·soft wrap·문서 정리, 그리고 찾기 막대의 낱말 단위·정규식·선택
  안·모든 일치 선택·검색 이력·`text_finder::Toggle`·바꾸기의 둘째 키·모두 접기·검색 칸의 줄바꿈.
  새 줄의 키는 문맥 `Editor && mode == full`의 묶음만 따른다.
- **우리가 정한 것.** 키 두 줄(글에서 막대를 닫는 `escape`, 찾기 칸의 `shift-tab`). 편집 규칙
  (`ux.md` 4.3), IME 규칙(4.5), 탭 문자와 제어 문자의 그리기(4.6), 찾기 막대의 배치와 포커스(4.4).
  모두 [출발점]이고 소유자 화면 확인표 1차에 있다.

### 46.15 문서 편집기: 이 단계에 없는 것

| 없는 것 | 넓히는 곳 |
|---|---|
| 바이트 범위 위의 장식(토큰 색 여섯 가지, 줄 안 진단과 빠른 수정, 이상한 공백의 표시), 완성 목록의 자리(`caret_bounds`가 그것을 위해 있다), outline, 읽기 전용 모드 | 계약 28(2단계). 찾기의 표시를 위젯 안의 범위 장식 경로 하나로 그리므로 이것들은 더하기다. 장식, 진단, 완성 목록은 이 문서의 28절이다. 이상한 공백은 주인이 진단의 표시로 준다(46.12). outline은 원문 뷰(`hbs_view_source.md`)의 것이다. 읽기 전용 모드는 2단계에 없다(S2-CG 계획의 OD-29) |
| 문서 서비스와 잇는 어댑터(`DocumentSnapshot`을 `EditorSource`로, `Documents`를 부르는 `EditorHost`), 백그라운드에서 찾기 | `hbs_view_source`(2단계 물결 1). 문서 서비스는 계약 45 |
| 패널 사이에 나누는 선택. 되돌리기 뒤에 편집 전의 선택을 되살리기 | 계약 27의 공유 선택 |
| gutter의 표시(중단점) | 5단계 |
| 줄바꿈이 없는 글의 기본 줄바꿈, 아주 긴 줄의 한도 | 2단계의 원문 뷰 계약, 2단계의 측정 |
| 세 번 누르기, 선택 끌어 옮기기 | 정해진 계약이 없다. 여러 커서는 `ux.md` 4절이 뺐다 |

### 46.16 고르기 목록 (`picker`)

```rust
pub const PICKER_MAX_ROWS: usize = 12;                 // 목록이 넘기기 전까지 보이는 행. 우리가 정함
pub const PICKER_SEARCHING: UiPhrase;                 // "Searching" / "찾는 중"
pub struct PickerItem { pub id: SharedString, pub label: SharedString, pub detail: Option<SharedString>,
    pub hint: Option<SharedString>, pub matches: Vec<Range<usize>>, pub disabled_reason: Option<SharedString> }
impl PickerItem { pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> PickerItem; }
pub enum PickerItemFault { Multiline, MissingDisabledReason, ReversedRange, OutsideLabel, CharacterBoundary, RangeOrder }   // + Copy
pub enum PickerError { Item { index: usize, fault: PickerItemFault } }                       // + Copy. 글은 text_in(언어)(S7-LANG4)
pub enum PickerAction { Next, Previous, PageDown, PageUp, Confirm, Dismiss }                 // + Copy
pub const PICKER_KEYMAP: [(&str, PickerAction); 6];
pub enum PickerEvent { QueryChanged(SharedString), Confirmed { index: usize, id: SharedString }, Dismissed,
    Rejected(InputError), RenderFailed(SharedString) }
pub enum PickerContent { Searching, Empty, Items }                                           // + Copy
pub struct PickerRowFrame { pub index: usize, pub bounds: Bounds<Pixels>, pub active: bool, pub disabled: bool }
pub struct PickerFrame { pub content: PickerContent, pub constructed: usize, pub rows: Vec<PickerRowFrame>,
    pub bounds: Option<Bounds<Pixels>>, pub viewport: Option<Bounds<Pixels>> }
pub struct Picker { /* 비공개 */ }   // EventEmitter<PickerEvent>, Focusable, Render
impl Picker {
    pub fn new(appearance: Entity<UiAppearance>, placeholder: impl Into<SharedString>, empty_label: impl Into<SharedString>,
        tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn input(&self) -> Entity<TextInput>;
    pub fn active_index(&self) -> Option<usize>;
    pub fn set_tab_passes(&mut self, passes: bool);
    pub fn frame(&self) -> PickerFrame;
    pub fn set_items(&mut self, query: &str, items: Vec<PickerItem>, cx: &mut Context<Self>) -> Result<bool, PickerError>;
}
pub enum MatchRank { Prefix, WordStart, Substring, Scattered }                               // + Copy, Ord. 앞이 낫다
pub struct LabelMatch { pub ranges: Vec<Range<usize>>, pub rank: MatchRank }
pub fn match_label(query: &str, label: &str) -> Option<LabelMatch>;
```

- **모양.** 검색 칸(키트의 `TextInput`) 아래의 가상 목록이다. 포커스는 검색 칸에 머물고
  (`Focusable`은 칸의 handle이다), 목록의 활성 행은 표시이지 포커스의 자리가 아니다(콤보박스와
  같다). 목록은 `PICKER_MAX_ROWS`행까지 보이고 그 뒤로 넘긴다. 행은 고정 높이이고 보이는 행만
  만든다. 행의 높이는 키트 목록의 행 높이(`UiMetrics::row_height`, 2rem)이고 여백은 "치수와
  글자" 절의 좌우 여백과 간격(`padding`, `space`)이다(주도 세션의 답, 표와 트리도 같다).
- **항목.** `set_items(query, items)`: `query`가 칸의 지금 확정 값과 같으면 받고(`Ok(true)`),
  아니면 늦은 답으로 보고 무시한다(`Ok(false)`). 지금 값의 항목이 오기 전까지 목록은
  `찾는 중`(`PickerContent::Searching`)이고, 받은 빈 묶음은 호출자의 `empty_label`
  (`PickerContent::Empty`)이다. 고르기 목록은 거르지도 정렬하지도 않는다. 묶음은 먼저 전부
  검사하고, 결함이 있으면 그 번호와 원인(`PickerError::Item`)으로 묶음 전체를 거절한다. 결함은
  콤보박스와 같다: 글자의 줄바꿈(`Multiline`), 이유가 비었거나 공백뿐인 꺼 둔 항목
  (`MissingDisabledReason`), 일치 범위의 뒤집힘·제목 밖·문자 경계·겹침이나 차례(`ReversedRange`,
  `OutsideLabel`, `CharacterBoundary`, `RangeOrder`). 줄바꿈은 제목, 설명, 힌트, 이유 넷에서 모두
  본다(결정 9절의 읽기 1. 콤보박스의 셋에 힌트가 더해진다). 묶음의 검사는 늦은 답인지 보기보다
  먼저다: 결함이 있는 늦은 묶음은 `Ok(false)`가 아니라 `Err`다(읽기 2).
- **꺼진 칸과 꺼 둔 항목.** 검색 칸이 꺼져 있으면(`input()`의 `TextInput::set_disabled`) 고르기 목록은 아무 키도 받지
  않고 행을 눌러도 고르지 않는다. 콤보박스와 같다. 그때 `tab`은 고르기 목록이 받지 않으므로 영역의
  순환으로 간다(읽기 3). 꺼 둔 항목의 이유는 준 글 그대로 보인다. `쓸 수 없음(이유)`의 꼴로 만드는
  것은 부르는 쪽이다(읽기 4. 셸의 팔레트가 그렇게 만든다, `hbs_shell.md` 46.8). 키트가 한 번 더
  감싸지 않는다.
- **활성 항목** [출발점]. 받은 묶음마다 쓸 수 있는 첫 항목이 활성이다. 그래서 `enter`는 가장 잘
  맞는 항목을 고른다(참고서 §10.2: 몇 글자를 치면 걸러지고 Enter로 실행한다). 목록이 바뀔 때 Zed가
  선택을 어디에 두는지는 확인하지 못했다(참고서 §10.6). 처음에 강조가 없는 콤보박스와 다르다.
  글자를 치는 것만으로는 아무것도 고르지 않는다.
- **줄.** 제목(일치 범위는 색과 굵기로 표시), 설명(`detail`), 오른쪽 끝의 힌트(`hint`. 팔레트에서는
  키. 자리는 우리가 정함이고 참고서 §10.3에 없다), 꺼 둔 항목의 이유. 쓸 수 있는 행을 누르면 그
  항목을 고른다(`Confirmed`). 꺼 둔 항목은 활성이 될 수도 고를 수도 없다.
- **사건.** `QueryChanged(value)`: 칸의 확정 값이 바뀌었다. 호출자는 그 값의 항목을 `set_items`로
  준다. `Confirmed { index, id }`: `enter`나 누르기로 쓸 수 있는 항목을 골랐다. 고르기 목록은
  스스로 아무것도 닫지 않는다. `Dismissed`: `escape`. `Rejected`, `RenderFailed`: 칸의 것.

**키** (`PICKER_KEYMAP`). 칸에 포커스가 있고 조합 중이 아닐 때 받는다. 그 밖의 키는 칸의 것이다.
근거는 참고서 §10.7의 동작과 문맥이다.

| 키 | 동작 | 근거 |
|---|---|---|
| `down` | `Next`: 쓸 수 있는 다음 항목. 끝에서 멈춘다 | `menu::SelectNext`, 문맥 `Picker > Editor` |
| `up` | `Previous`: 쓸 수 있는 이전 항목. 끝에서 멈춘다 | `menu::SelectPrevious`, 문맥 `Picker > Editor` |
| `pagedown` `pageup` | `PageDown`, `PageUp`: 보이는 행 수만큼(콤보박스와 목록과 같다) | 우리가 정함 |
| `enter` | `Confirm`: 활성 항목의 `Confirmed`. 활성 항목이 없으면 아무것도 없다 | `menu::Confirm`, 문맥 없음 |
| `escape` | `Dismiss`: `Dismissed` | `menu::Cancel`, 문맥 `Picker > Editor` |

- 끝에서 도는지는 Zed에서 확인하지 못했다(참고서 §10.6). 멈추는 것은 [출발점]이다.
- `pageup`과 `pagedown`은 Zed에서 문맥 없는 묶음으로 처음과 끝 항목으로 가는데, 검색 칸에서 어느
  묶음이 도는지는 확인하지 못했다(참고서 §10.6). 그래서 우리가 정한 줄이다.
- `home`과 `end`는 칸의 캐럿 키다.
- `tab`과 `shift-tab`은 소비되고 아무 일도 하지 않는다 [출발점]. 고르기 목록은 겹침 층에 뜨고
  포커스는 칸에 머문다. `set_tab_passes(true)`인 고르기 목록은 두 키를 받지 않고 둘러싼 포커스
  차례(영역이나 범위)로 보낸다: 대화 상자의 Tab 차례의 한 자리인 목록이다(구조 편집, FR-UXA-6).
  조합 중의 `tab`은 어느 쪽이든 아래 줄대로 확정만 한다. Zed에서 검색 칸의 `tab`은 `picker::ConfirmCompletion`이고 팔레트에서 그것이
  하는 일은 확인하지 못했다.
- 조합 중에는 고르기 목록의 키가 하나도 동작하지 않는다. 조합 중의 `tab`은 키트의 포커스 이전
  경로에 "더 하는 일 없음"과 함께 넘기고 소비한다: 조합이 확정되고 포커스는 그대로다(편집기와 같다,
  `ux.md` 4.5).

**`match_label`** [출발점](`ux.md` 2.1.2의 "맞추기"). 글자는 Unicode scalar로 견주고, 각각을
`char::to_lowercase`의 첫 scalar로 바꾼 뒤 견준다. 범위는 원래 제목의 UTF-8 바이트 범위다.

| 등급 | 맞는 때 | 범위 |
|---|---|---|
| `Prefix` | 제목이 검색어로 시작한다 | 하나 |
| `WordStart` | 검색어가 빈칸이나 `:` 바로 뒤에서 시작하는 이어진 부분이다. 그런 자리 가운데 첫 것 | 하나 |
| `Substring` | 검색어가 그 밖의 자리에 이어진 부분으로 있다. 첫 자리 | 하나 |
| `Scattered` | 검색어의 글자가 차례대로 나온다. 글자마다 앞 글자 뒤의 가장 이른 자리에 맞춘다 | 이웃한 글자의 범위는 합친다 |

- 어느 등급에도 들지 않으면 `None`이다. 빈 검색어는 범위 없이 `Prefix`로 맞는다.
- 등급은 위 표의 차례로 정한다: 이어진 부분이 여럿이면 `WordStart`인 자리가 하나라도 있을 때
  `WordStart`다.
- `LabelMatch::ranges`는 차례대로이고, 겹치지도 붙지도 않고, 문자 경계 위다. 그대로
  `PickerItem::matches`로 쓸 수 있다.
- **순서의 규칙**(이 함수를 쓰는 호출자가 따른다). 검색어가 있으면 등급, 첫 범위가 시작하는
  자리, 제목의 길이(scalar 수), 호출자 자신의 차례로 견준다. 첫 범위가 시작하는 자리는 바이트가
  아니라 제목의 Unicode scalar로 센다(결정 B3): 범위가 바이트 범위이므로 그 앞의 scalar 수다. 검색어가 비었으면 호출자는 자기 차례를 지키고
  맞추기를 부르지 않는다. 손으로 쓴 사례는 `fixtures::picker::match_cases()`와 `order_cases()`다.

**보장:** 프레임마다 만드는 행은 보이는 영역에 비례한다(5만 항목에서도). 글자를 치는 것만으로
항목을 고르지 않는다. 늦은 항목을 지금 것으로 보이지 않는다. **호출자의 의무:** 자리 문구는 한
줄로 준다(결정 B2: `Picker::new`는 자리 문구 인자를 그대로 둔다. 칸이 거절한 자리 문구는 보이지
않고, 그 거절은 구독할 수 있기 전에 `Rejected`로 나간다).
`QueryChanged`마다 그 값의 항목을 준다. 겹침 층에 띄우고 닫고 포커스를 돌려주는 일은 호출자가
한다. **호출자가 가정하면 안 되는 것:** 고르기 목록이 거르거나 순위를 매긴다. `Confirmed`가 무엇을
닫는다(닫는 것은 호출자다). `tab`이 고르기 목록을 떠난다. 맞추기가 2단계의 카탈로그 검색이다(그
검색은 순수 크레이트에 있고 도메인 자료를 찾는다).

**Zed의 본보기와 차이.** 본보기는 팔레트가 쓰는 picker다(참고서 §10.6, §10.7). 파일 찾기와 다른
picker의 절은 참고서에 아직 없다(`ux.md` 12절). 키 표에서 Zed를 따르는 것은 `down`, `up`, `enter`,
`escape`다. 팔레트의 목록 동작으로 쓰지 않는 묶음은 `ux.md` 2.1.2절의 목록이다: `ctrl-n`, `ctrl-p`,
`ctrl-c`, `ctrl-enter`, `alt-enter`, `ctrl-alt-enter`, `shift-alt-enter`, `shift-pageup`,
`shift-pagedown`, `shift-backspace`, 그리고 문맥 없는 `home`과 `end`(위 표의 `pageup`, `pagedown`,
`tab`, `home`, `end`의 줄). 맞추기 규칙, 활성 항목, `tab`, 쪽 이동은 우리가 정한 [출발점]이다.
팔레트의 나머지 규칙(목록, 순서, 닫기, 실행)은 `hbs_shell.md`에 있다.

**이 단계에 없는 것:** 이력 순위, 별칭(팔레트, 참고서 §10.2). 파일 찾기(2단계 물결 2의 조립).
카탈로그 검색(2단계, 순수 크레이트). 팔레트 밖의 고르기 목록(그 화면의 참고서 절과 함께, `ux.md`
12절).

### 46.17 표 (`table`)

```rust
pub enum ColumnWidth { Rem(f32), Flex }                                         // Clone, Debug, PartialEq만
pub struct TableColumn { pub id: SharedString, pub title: SharedString, pub width: ColumnWidth }   // Clone, Debug, PartialEq만
pub struct TableColumns { /* 비공개: 검사한 열 */ }                              // Clone, Debug, PartialEq만
impl TableColumns { pub fn new(columns: Vec<TableColumn>) -> Result<TableColumns, TableError>; pub fn as_slice(&self) -> &[TableColumn]; }
pub enum TableError { NoColumns, EmptyTitle { index: usize }, DuplicateColumn { index: usize }, Width { index: usize },
    RowOutOfRange { row: usize, count: usize } }                                // + Copy. 글은 message_in(언어)(S7-LANG4)
pub enum TableEvent { Selected { row: usize }, Activated { row: usize } }
pub struct TableFrame { pub constructed_rows: usize, pub header: Option<Bounds<Pixels>>, pub columns: Vec<Bounds<Pixels>>,
    pub rows: Vec<(usize, Bounds<Pixels>)>, pub selected: Option<usize>, pub viewport: Option<Bounds<Pixels>>, pub empty: bool }   // + Default
pub struct Table { /* 비공개 */ }   // EventEmitter<TableEvent>, Focusable, Render
impl Table {
    pub fn new(columns: TableColumns, row_count: usize, empty_label: impl Into<SharedString>, appearance: Entity<UiAppearance>,
        tab_index: isize, cell: impl Fn(usize, usize, UiStyle, &mut Window, &mut App) -> AnyElement + 'static,
        cx: &mut Context<Self>) -> Self;
    pub fn row_count(&self) -> usize; pub fn selected(&self) -> Option<usize>; pub fn frame(&self) -> TableFrame;
    pub fn with_row_background(self, background: impl Fn(usize) -> Token + 'static) -> Self;
    pub fn set_row_count(&mut self, count: usize, cx: &mut Context<Self>) -> Result<(), TableError>;
    pub fn select(&mut self, row: usize, cx: &mut Context<Self>) -> Result<(), TableError>;
}
```

- **열.** 검사한 값이다(46.1). `TableColumns::new`는 차례대로 보고 첫 결함을 거절한다: 열이 없음
  (`NoColumns`), 그다음 열마다 비었거나 공백뿐인 제목(`EmptyTitle`), 앞 열과 같은 식별
  (`DuplicateColumn`), 양의 유한한 수가 아닌 rem 너비(`Width`). 너비는 rem 값이거나, 고정 열이
  남긴 폭을 나누어 갖는 `Flex`다.
- **행.** 고정 높이의 가상 행이고 키트의 `VirtualList`처럼 만든다: 호출자의 자료를 복제하지 않고,
  칸 콜백 `cell(row, column, style, ..)`은 보이는 행에만 부른다. 콜백은 표의 그리기 안에서 도는
  동기 닫힘이고(46.1) 싸야 한다. 머리 행은 고정이다. 칸의 내용은 콜백이 만든 요소이고 긴 글은
  호출자가 키트의 `TruncatedLabel`로 넣는다. 머리 행의 제목은 키트가 말줄임한다.
- **행 바탕.** `with_row_background`는 가상 목록이 그리는 행 번호로 바탕 토큰을 고른다. 키트가 칸 사이와 여백까지 행 전체를 칠한다. 기본 토큰은 `GhostBackground`다. 포인터 아래 행은 `GhostHover`, 선택 행은 포인터 위치와 관계없이 `UiStyle::selected_row_color()` 바탕(어두움 `#2c3a52`, 밝음 `#dfe3fa`)과 1 DIP `BorderFocused` 안쪽 테를 그린다. 목록·트리·표 전체의 포커스 테는 키보드로 포커스를 옮겼을 때만 보인다. CSV 보기는 슬롯에 따라 `EditorBackground`와 `PanelBackground`를 번갈아 준다.
- **행의 치수.** 행의 높이는 키트 목록의 행 높이(`UiMetrics::row_height`)이고 칸의 여백은
  `padding`과 `space`다(46.16과 같다, 주도 세션의 답).
- **선택.** 선택 하나. 키는 목록과 같다(`up`, `down`, `home`, `end`, `pageup`, `pagedown`).
  `enter`는 `Activated { row }`를 보낸다. `select(row)`는 범위 밖이면 `RowOutOfRange`다.
  `set_row_count`로 사라진 선택은 `None`이 된다. 빈 표는 호출자의 `empty_label`을 보인다.
- **선택의 사건**(결정 9절의 읽기 5). `select`는 선택이 바뀔 때 `Selected`를 보낸다. 키트 목록의
  `select`와 같다. `set_row_count`로 사라진 선택에는 사건이 없다. `set_row_count`는 언제나 `Ok(())`다
  (서명은 그대로다).
- **스크롤 막대**(J56·J57). `Table::with_min_width_rem(width)`는 머리와 본문에 같은 최소 폭을 UI rem으로 준다. 고정 열의 합에 가변 열이 필요로 하는 폭을 더해 정한다. 좁은 창에서는 머리와 본문이 함께 가로로 움직인다. 세로 스크롤은 머리를 고정하고 보이는 행만 만든다. 각 방향의 내용이 넘칠 때만 키트의 `Scrollbar`가 보인다. `pageup`과 `pagedown`은 언제나 받는다.
- 일반 스크롤 영역은 뷰가 보관하는 `ScrollHandle`을 내용의 `track_scroll`과 `Scrollbar::new(ScrollAxis::Vertical, handle.clone())`에 함께 준다. 같은 상대 위치 부모에서 스크롤 요소 바로 뒤에 `bar.element(style)`을 그린다. 가로는 `ScrollAxis::Horizontal`이다. 스크롤 방향과 직각인 쪽에서는 뷰포트와 막대 부모가 실제로 겹치는 가장자리에 막대가 붙는다.
- **포인터**(주도 세션의 답) [출발점]. 행을 누르면 그 행을 고른다(`Selected`). 두 번 누르면 그
  행을 활성으로 한다(`Activated`. `enter`와 같다). 휠은 키트 목록처럼 가상 행을 넘긴다.
- 기록(`frame()`)은 만든 행 수, 머리 행과 열의 경계, 그린 행, 선택한 행, 보이는 영역, 빈 상태다.
  선택은 색을 읽지 않고도 시험이 본다. 머리 행 아래의 선은 본문 위의 선이라서 머리 행의 경계는
  정확히 한 행 높이다(읽기 7).
- **1단계에 없는 것:** 정렬, 열 너비 바꾸기, 가로 스크롤, 칸 편집. 이 부품은 뒤 단계의 문제
  목록과 프로필 표를 위한 것이고, 테스트의 "표 보기"가 아니다(첫 릴리스에서 뺐다, 설계 13장,
  `ux.md` 5절).

### 46.18 트리 (`tree`)

꾸러미 S2-CGa2가 이 절의 묶음 표면(`set_rows`: 보이는 행 전부를 한 번에 받아 전경에서 검사)을
**행의 원천**으로 바꾸었다(S2-CG 결정 8절, OD-46 (b)). 5만 행 묶음 하나를 받는 `set_rows`가 22~27 ms였다
(28.13). 키, 포인터, 선택, 빈 트리, 읽기의 동작은 1단계 그대로다. 같은 일을 하는 묶음의 길은 남기지
않았다.

```rust
pub struct TreeRow { pub id: SharedString, pub depth: u16, pub label: SharedString, pub detail: Option<SharedString>,
    pub icon: Option<Icon>, pub expanded: Option<bool> }                        // expanded: None = 잎
pub enum TreeLabelStyle { Default, Code(Arc<[editor::TokenSpan]>), Description, Muted, MutedPrefix { bytes: usize } }
pub enum TreeRowHeight { Tree, Slot }                                           // + Copy, Default(Tree)
pub trait TreeSource {                                                          // 주인이 구현한다
    fn len(&self) -> usize;                                                     // 보이는 행의 수
    fn is_empty(&self) -> bool { self.len() == 0 }                              // 주어진 함수
    fn row(&self, index: usize) -> Option<TreeRow>;                             // 끝 너머는 None
    fn row_height(&self) -> TreeRowHeight { TreeRowHeight::Tree }              // 주어진 함수. 일반 행의 높이(꾸러미 FU3-KIT)
    fn row_label_style(&self, _index: usize) -> TreeLabelStyle { TreeLabelStyle::Default }
    fn reserve_icon_space(&self, _index: usize) -> bool { false }
    fn row_tooltip(&self, _index: usize) -> Option<SharedString> { None }
    fn position(&self, id: &str) -> Option<usize>;                              // 그 식별의 행
    fn parent(&self, index: usize) -> Option<usize>;                            // 한 단계 얕은 가장 가까운 앞 행. 깊이 0은 None
    fn toggle(&self, _index: usize) -> Option<bool> { None }                    // 주어진 함수. 행의 토글(꾸러미 AIC-TGL, 아래)
}
pub enum TreeError { DuplicateId { index: usize }, DepthJump { index: usize }, EmptyLabel { index: usize },
    MissingRow { index: usize }, WrongParent { index: usize }, UnknownId }      // + Copy. 글은 message_in(언어)(S7-LANG4)
pub enum TreeEvent { Selected { id: SharedString }, ToggleRequested { id: SharedString, expand: bool }, Activated { id: SharedString } }
pub struct TreeRowFrame { pub index: usize, pub label: Option<SharedString>, pub detail: Option<SharedString>, pub icon: Option<Icon>, pub bounds: Bounds<Pixels>, pub depth: u16, pub expanded: Option<bool>, pub selected: bool,
    pub fault: Option<TreeError> }
pub struct TreeFrame { pub source_revision: u64, pub constructed: usize, pub rows: Vec<TreeRowFrame>, pub viewport: Option<Bounds<Pixels>>, pub empty: bool }   // + Default
pub struct Tree { /* 비공개 */ }   // EventEmitter<TreeEvent>, Focusable, Render
impl Tree {
    pub fn new(empty_label: impl Into<SharedString>, appearance: Entity<UiAppearance>, tab_index: isize, cx: &mut Context<Self>) -> Self;
    pub fn selected(&self) -> Option<SharedString>; pub fn clear_selection(&mut self, cx: &mut Context<Self>);
    pub fn source_revision(&self) -> u64; pub fn frame(&self) -> TreeFrame;
    pub fn set_source(&mut self, source: Rc<dyn TreeSource>, cx: &mut Context<Self>);
    pub fn select(&mut self, id: &str, cx: &mut Context<Self>) -> Result<(), TreeError>;
}
```

- **원천.** 주인이 **보이는** 행을 차례대로 깊이와 함께 갖고, 트리에는 그 행의 원천
  (`Rc<dyn TreeSource>`)을 준다. 편집기의 `EditorSource`와 같은 모양이다(46.3). 부품은 계층도 펼침
  상태도 갖지 않는다. 원천은 바뀌지 않는 값이다: 트리에 준 뒤로 살아 있는 동안 같은 답을 준다.
  행을 바꾸려면 새 원천을 `set_source`로 준다. 트리는 그리는 동안과 키와 누르기를 다루는 동안 전경에서
  원천에 묻는다.

**이름, 보조 열과 아이콘 자리**

| 뷰에서 그릴 행 | 원천이 주는 값 |
|---|---|
| 보통 이름과 결과의 근거 행 | `row_label_style(index)`의 기본값은 `Default`다. `Muted`는 이름 전체를 본문 크기의 흐린 글로 그린다. 결과 근거의 앞말과 실제 값을 한 행에 그릴 때는 `MutedPrefix { bytes }`를 쓴다. `bytes`는 현 언어의 이름에서 흐린 앞말이 끝나는 UTF-8 바이트 경계다. 뒤따르는 실제 값은 본문색으로 이어진다. |
| 단계 Rows의 명령 요약과 줄 위치 | 이름에 `Code(spans)`를 주면 내용 글꼴과 내용 글자 크기로 그리며, 다음 행이 있으면 아래쪽 전체 폭에 `BorderVariant` 구분선 1 DIP를 그린다. 뷰가 준비한 `Arc<[editor::TokenSpan]>`의 각 범위는 해당 `TreeRow.label` 안에 차례대로 놓인 겹치지 않는 UTF-8 바이트 범위이며, 토큰 종류가 구문 색을 정한다. `row.detail`에 현 언어의 줄 위치를 주고 `row_style(index).detail`에 `TreeDetailStyle::Trailing`을 주면 줄 위치가 오른쪽의 흐린 보조 열에 놓인다. |
| 역할·시뮬레이션 모델의 설명, 벤치 장치 목록의 출처 | `Description`은 뷰가 준 대소문자를 유지하고 작은 흐린 글로 그린다. `section: true`인 설명도 일반 행 높이를 쓰고 구역 띠와 6 DIP 위 여백을 생략한다. 탐색기는 제목과 설명을 현 언어의 한 문자열로 준다. 벤치 출처는 구역 행에 `icon: Some(Icon::Info)`와 `row_tooltip(index)`을 주어 이름 뒤 정보 아이콘에서 출처 전문을 읽게 한다. |
| Problems의 진단 층 | 구역 행과 일반 행 모두 `reserve_icon_space(index)`에 `true`를 주면 이름 앞에 아이콘 자리를 둔다. `row.icon`이 있으면 그 자리에 표시하고 없으면 빈칸으로 두어 같은 깊이에서 이름의 시작점이 맞는다. |

내용 글꼴의 줄 상자(`LABEL_LINE_HEIGHT`, 1.4 em)가 일반 행 높이를 넘으면 코드 행은 그 줄 상자에 맞춰 높아진다(꾸러미 FU3-KIT 앞에는 내용 글꼴 크기 1 em이었다). 모두 코드인 목록은 일정 높이 목록을 쓴다. 구역 없이 코드 행과 일반 행을 섞는 원천은 `has_variable_row_heights()`에서 `true`를 돌려주어 서로 다른 행 높이로 가상화한다. 기본값은 `has_sections()`와 같다.

- **원천에 묻는 것.** 트리는 그리는 행과, 키나 누르기가 닿는 행만 묻는다.
  - 그리기: 한 프레임에 만드는 행마다 `row`, `position`, `parent`를 한 번씩 묻고, 만드는 범위마다 그
    범위 첫 행의 앞 행을 `row`와 `parent`로 한 번 더 묻는다(첫 행의 깊이와 부모를 보려고). 앞 행보다
    얕아지는 행은 그 단계마다 `parent`를 하나 더 묻는다. 만드는 행은 보이는 행과 목록의 재사용 행이다
    (gpui `uniform_list`는 행 높이를 재려고 프레임마다 첫 행을 한 번 만든다). 그래서 한 프레임에 묻는
    행의 수는 원천의 행 수와 상관없다(28.13의 측정: 5만 행에서 22행).
  - 키와 누르기: 그 행과 앞 행, 그 행의 부모. `left`는 원천의 `parent`로 부모에 가고 행을 거슬러 읽지
    않는다.
  - `set_source`: 선택이 있으면 그 식별의 `position`과, 그 행과 앞 행과 그 부모. 구역 유무는 `has_sections`로 묻고 기본 구현은 빈 목록을 제외하고 첫 행의 스타일만 묻는다. 선택이 없으면 행 내용은 아무
    것도 묻지 않는다. 행을 검사하지도 옮겨 담지도 않는다.
- **행.** 가상 행이고 보이는 행만 만든다. 일반 행과 설명 행의 높이는 1.6rem, 구역 띠는 1.85rem이며 일반 행의
  좌우 여백은 `padding`과 `space`다. 첫 행 뒤의 구역 띠 앞에는 UI 14 기준 6 DIP 빈 곳을 둔다. 깊이마다 1rem 들여
  쓴다. 펼칠 수 있는 행에는 모양으로 상태를 보이는 갈매기 표시가 있다.
- **검사: 언제, 어디서.** 트리는 묻는 행을 **물을 때마다** 검사한다: 그릴 때 그 프레임에 만드는 행,
  키나 누르기가 닿는 행, `select`와 `set_source`가 찾는 행. 원천 전체를 미리 검사하지 않는다(그러면
  행 수에 비례한다). 한 행의 검사는 차례대로 보고 첫 결함 하나다.
  1. `MissingRow { index }`: `len()`보다 앞의 번호인데 `row`가 `None`이다. 앞 행이 없으면 그 행의
     깊이와 부모를 확인할 수 없으므로 그 행도 앞 행의 번호로 `MissingRow`다.
  2. `DepthJump { index }`: 첫 행이 0보다 깊거나, 앞 행보다 두 단계 이상 깊다(1단계와 같다).
  3. `WrongParent { index }`: `parent`의 답이 깊이가 정하는 부모가 아니다. 깊이가 정하는 부모는 앞
     행보다 한 단계 깊으면 앞 행이고, 아니면 앞 행에서 원천의 `parent`를 그 행의 깊이까지 거슬러 오른
     행(그 행의 앞 형제)의 부모다. 깊이 0의 행은 부모가 없다. 오르는 길에 원천의 답이 앞 행이 아니거나
     없으면 그것도 `WrongParent`다.
  4. `DuplicateId { index }`: `position(행의 식별)`이 이 행이 아니다. 다른 행과 식별이 같거나(그
     식별은 다른 행을 가리킨다) 원천의 답이 다르다.
  5. `EmptyLabel { index }`: 이름이 비었거나 공백뿐이다(1단계와 같다).
- **걸린 행.** 검사에 걸린 행은 **숨기지도 고쳐 그리지도 않는다**(AGENTS 2절). 원천이 준 그 자리에,
  원천이 준 깊이, 갈매기 표시, 아이콘, 이름(비었어도 그대로)으로 그리고, 이름 뒤에 결함의 글
  (창의 언어의 `TreeError::message_in`, S7-LANG4)을 `Icon::Error`와 `error` 토큰으로 붙인다. 색만이 신호가 아니다. 행이
  없는 자리(`MissingRow`)는 깊이 0의 잎으로 그리고 결함의 글만 있다. `frame().rows`의 그 행에
  `fault`가 있다.
  - 걸린 행은 **누구에게도 이름으로 알리지 않는다**: 그 행의 식별은 그 행을 가리키지 않을 수 있다.
    목록의 키와 누르기로 선택은 그 행에 갈 수 있고(보이는 행을 키보드에서 건너뛰지 않는다) 그 행이
    선택으로 그려지지만, `Selected`를 보내지 않고 `selected()`는 `None`이다. 그 행에서 `right`,
    `left`, `enter`, `space`는 소비되고 아무 일도 없다. 갈매기 표시를 눌러도, 두 번 눌러도 사건이
    없다. `select(그 식별)`은 그 행의 결함을 `Err`로 돌려주고 아무것도 바꾸지 않는다. 새 원천이 오면
    걸린 행 위의 선택은 따라갈 식별이 없으므로 `None`이 된다(사건 없음).
  - 앞 행이 걸렸으면 다음 행도 그 앞 행을 바탕으로 확인하므로 함께 걸릴 수 있다(앞 행이 없을 때의
    `MissingRow`, 깊이가 어긋난 앞 행 뒤의 `WrongParent`).
  - 트리는 결함을 사건으로 알리지 않는다. 결함은 원천의 잘못이고, 그 행과 기록에 보인다.
- **원천 바꾸기와 세대.** `set_source`는 원천을 바꾸고 다음 그리기부터 그 원천을 그린다. 트리는 받은
  원천의 수를 안에서 세대로 센다(공개하지 않는다). 앞 원천으로 그린 행을 누른 것(원천이 바뀐 뒤 아직
  그리지 않은 프레임의 누르기)은 아무 일도 하지 않는다: 그 번호의 행이 이제 다른 행일 수 있다. 사건은
  번호가 아니라 식별을 싣는다. 그래서 주인은 늦은 사건을 자기의 지금 상태에서 식별로 다룬다.
- **선택.** 키보드 선택 하나이고 원천 너머로 **식별로** 남는다: 새 원천에서 그 식별의 행이 검사를
  지나면 그 행으로 옮기고 보이게 하고, 아니면 `None`이다(사건 없음). `select(id)`는 원천에 그 식별의
  행이 없으면(또는 `position`의 행이 그 식별이 아니면) `UnknownId`, 그 행이 걸린 행이면 그 결함이다.
  빈 원천(행 0개)이면 호출자의 `empty_label`을 보인다.
- **펼침.** 펼침 상태는 주인의 것이다. 트리는 `ToggleRequested { id, expand }`로 요청만 하고 스스로
  펼치지 않는다. 주인은 그 식별의 펼침을 바꾸고 보이는 행을 새로 만들어 새 원천을 준다. 그 사이에
  트리는 지금 원천을 그린다.
- **키.** 목록의 키(`up`, `down`, `home`, `end`, `pageup`, `pagedown`). `right`: 접힌 행이면
  `ToggleRequested { expand: true }`, 펼친 행이면 첫 자식으로 간다. `left`: 펼친 행이면
  `ToggleRequested { expand: false }`, 아니면 부모로 간다. `enter`와 `space`: 펼칠 수 있는 행이면
  `ToggleRequested`, 잎이면 `Activated`.
- **포인터.** 누르면 고른다. 갈매기 표시를 누르면 펼침을 요청한다. 두 번 누르면 `Activated`다.
- **읽기**(결정 9절의 읽기 5, 6, 9).
  - `select`는 선택이 바뀔 때 `Selected`를 보낸다. 새 원천으로 사라진 선택에는 사건이 없다.
  - 갈매기 표시를 누르면 펼침만 요청하고 선택하지 않는다(탭의 닫기 표시와 같다).
  - 선택이 있을 때 다음 키는 아무 일도 하지 않지만 소비된다: 자식이 없는 펼친 행의 `right`, 부모가
    없는 깊이 0 행의 `left`, 잎의 `right`. 선택이 없으면 `right`, `left`, `enter`, `space`를 소비하지
    않는다.
  - 두 번 누르기는 펼칠 수 있는 행에서도 `Activated`다.
  - 트리에는 늘 세로 스크롤 막대가 있다(키트의 `Scrollbar`, 꾸러미 FX-UI1b, FR-UXA-23). `pageup`과 `pagedown`은 언제나 받는다(46.17과 같다).
- 부품은 사건만 알린다. 누르기나 `space`가 무엇을 여는지(Zed의 프로젝트 패널은 한 번 누르기와
  `space`에 미리보기를 연다, 참고서 §9.5)는 탐색 화면이 자기 참고서 절과 함께 정한다.
- 기록(`frame()`)은 만든 행 수, 그린 행마다 번호·깊이·펼침·선택·결함, 보이는 영역, 빈 상태다. 걸린
  행의 깊이와 펼침은 원천이 준 값이고, 행이 없는 자리는 깊이 0과 `None`이다.
- **FX-RES · 여러 행 표시(판정 97 4).** 주인이 허용하면(`allow_marks`) 선택 하나 곁에 여러 행을 표시할 수
  있다. Zed의 프로젝트 패널이 Shift와 위아래 화살표로 항목을 더 표시하는 것과 같다(참고서 15.2절).

  ```rust
  pub struct TreeMarked;                                   // + Copy. EventEmitter<TreeMarked> for Tree
  impl Tree {
      pub fn allow_marks(&mut self, cx: &mut Context<Self>);
      pub fn marked(&self) -> Vec<SharedString>;            // 표시한 행의 식별, 행 차례
      pub fn clear_marks(&mut self, cx: &mut Context<Self>);
  }
  // TreeRowFrame::marked: bool (표시를 허용하지 않은 트리에서는 늘 false)
  ```

  - Ctrl과 누르기, 고른 행의 Ctrl+Space: 한 행을 표시하거나 푼다. 다음 범위가 그 행에서 시작한다.
  - Shift와 누르기, Shift와 목록의 키: 범위의 시작부터 그 행까지만 표시한다. 시작은 남는다.
  - Ctrl과 목록의 키: 선택만 옮기고 표시는 그대로다.
  - 이 셋은 고르기가 아니다: `Selected`를 보내지 않는다(선택은 그 행으로 옮겨 그린다). 그냥 누르기와 목록의
    키, `select`는 지금처럼 고르고 표시를 지운다. 범위는 그 고른 행에서 시작한다.
  - 표시가 바뀔 때마다 `TreeMarked` 하나다. `TreeEvent`에 갈래를 더하지 않았다: 모든 갈래를 맞추는 주인이
    있다.
  - 걸린 행은 표시하지 않는다(식별이 없다). 새 원천에서 표시는 식별을 따라간다: 그 식별의 행이 없거나 걸리면
    풀린다(`TreeMarked`). 범위를 표시하는 키와 누르기는 그 범위의 행을, 새 원천은 표시한 행을 묻는다:
    원천의 행 수가 아니라 표시의 수에 비례한다.
  - 표시한 행은 고른 행과 같은 배경(`UiStyle::selected_row_color()`)과 1 DIP 선택 테로 그린다. 허용하지 않은 트리는 1단계 그대로다
    (Ctrl·Shift와 함께 온 키는 받지 않는다).
  - 시험: `tests/tree/fx_res.rs`.
- **AIC-TGL · 행의 토글.** 원천이 행마다 토글의 상태를 줄 수 있다(`TreeSource::toggle`). 무장 대화상자의
  장비별 승인처럼 행을 활성화하면 무엇이 켜지고 꺼지는 행이 그것을 모양으로 보이게 한다.
  - `Some(on)`이면 트리가 그 행의 이름 뒤, 보조 글 앞에 키트 토글의 스위치(아래 「꾸러미 AIC-TGL: 토글」)를
    그 상태로 그린다. `None`이면 그리지 않는다. 이 함수를 주지 않은 원천의 답은 `None`이다: 지금의 원천과
    그 그림은 그대로다.
  - 스위치를 누르면 그 행의 `Activated { id }`다(두 번 누르기와 같다). 트리에 포커스를 주고, 고르지 않는다
    (갈매기 표시의 누르기와 같다). 고른 잎의 `enter`와 `space`는 지금처럼 `Activated`다. 상태를 바꾸는 것은
    주인이다: 활성화에 그 상태를 뒤집고 새 원천을 준다.
  - 토글은 잎의 것이다. 펼칠 수 있는 행에서는 `enter`와 `space`가 지금처럼 펼침을 요청한다.
  - 걸린 행에는 스위치가 없다(식별을 알리지 않는다). 그리는 행마다 `toggle`을 한 번 묻는다: 다른 답과 같이
    싸야 한다.
  - 기록. `TreeRowFrame`은 그대로다. 스위치의 바탕에 선택자 `toggle_selector(on, 행의 이름)`
    (`toggle:on:{이름}`, `toggle:off:{이름}`), 누르는 자리에 `tree-toggle-{index}`, 손잡이에
    `tree-toggle-knob-{index}`가 있다.
  - 시험: `tests/tree/switches.rs`.

**보장.**

- 한 프레임에 원천에 묻는 행은 그 프레임에 만드는 행과 범위마다 하나다. `set_source`는 행을 묻지
  않거나(선택 없음) 둘까지 묻는다. 키 하나는 몇 행을 묻는다. 어느 것도 원천의 행 수에 비례하지 않는다.
- 검사에 걸린 행은 그 자리에 원천이 준 대로 결함의 글과 함께 보이고, 사건과 `selected()`에 그 행의
  식별이 나오지 않는다.
- 사건의 식별은 검사를 지난 행의 것이다. 선택은 식별로 원천 너머로 남는다.

**호출자의 의무.**

- 원천을 바뀌지 않는 값으로 준다. 답은 싸고 행을 훑지 않는다(`position`과 `parent`는 미리 만든 표의
  찾기). 트리가 전경에서 부른다.
- `parent`는 한 단계 얕은 가장 가까운 앞 행이다. `position`은 식별마다 한 행이다. 식별은 행마다
  다르다. 어기면 그 행은 걸린 행으로 보인다.
- 많은 행(탐색 화면의 5만 행)은 행과 두 표를 백그라운드 executor에서 만들고, 끝난 원천만 전경에서
  `set_source`로 준다(PF-3, 계획 7.2절 5). 더 늦게 끝난 앞 세대의 원천은 버린다.
- **앞 원천의 메모리.** 트리는 `set_source`에서 앞 원천의 `Rc`를 놓을 뿐이다. 그것이 마지막 손잡이면 그
  원천의 행은 그 자리(전경)에서 풀린다. 5만 행에서 그것만으로 2.5~4.9 ms였다(28.13, test 프로필). 그래서 많은
  행의 주인은 행을 `Arc`로 나눠 쥐고, 원천을 바꿀 때 앞 행의 손잡이를 백그라운드에서 놓는다.
- 펼침 요청에는 새 원천으로 답한다(또는 답하지 않는다). 트리는 스스로 펼치지 않는다.

**호출자가 가정하면 안 되는 것:** 트리가 원천 전체를 검사한다(묻는 행만 본다. 그리지 않은 행의 결함은
그 행을 그릴 때 보인다). 걸린 행이 사건을 보낸다. 선택이 걸린 행에 있을 때 `selected()`가 무엇을
돌려준다. 트리가 원천을 복사해 쥔다(받은 `Rc`를 쥔다). 트리가 앞 원천의 메모리를 백그라운드에서
푼다. `ToggleRequested` 뒤에 행이 스스로 펼쳐진다. 사건의 행 번호(사건에는 식별만 있다).

**사례 목록**(이 꾸러미의 시험: `tests/tree`, `tests/fixture/kit.rs`, `tests/surface/kit.rs`,
`tests/surface/contract28.rs`의 탐침).

- 원천: 5만 행에서 한 프레임에 묻는 행이 만든 행과 범위의 앞 행뿐이고 그 번호가 그리는 자리 둘레에만
  있음(처음, 가운데, 끝). 선택 없는 `set_source`는 아무것도 묻지 않고 앞 원천도 읽지 않음. 선택 있는
  `set_source`는 행 둘, `position` 둘, `parent` 둘까지. `left`가 5만 행 떨어진 부모로 가며 그 사이의
  행을 묻지 않음.
- 기록: 깊이·펼침·선택·결함 없음, 행의 높이와 이음.
- 걸린 행: 고정 fixture의 걸린 원천 아홉(첫 행이 깊음, 두 단계 깊음, 앞 행의 식별, 빈 이름, 공백뿐인
  이름, 주지 않는 끝 행, 가장 가까운 앞 행이 아닌 부모, 깊이 0 행의 부모, 한 단계 얕아진 뒤 맞는
  깊이지만 가장 가깝지 않은 부모)마다 그 행만 그 결함으로 제자리에 그려짐. 가운데가 빈 원천에서 빈
  자리와 그 다음 행. 걸린 행으로 가는 키와 누르기에 사건이 없고 `selected()`가 `None`, 그 행의 키
  넷과 갈매기 표시와 두 번 누르기에 사건 없음, `select`가 그 결함, 새 원천에서 그 선택이 사라짐. 식별이
  다른 행을 가리키는 행은 그 식별로 불리지 않음.
- 원천 바꾸기: 선택이 식별로 옮겨 감과 사라짐(사건 없음), 앞 원천으로 그린 행의 누르기는 아무 일도
  없음.
- 1단계의 동작: 목록의 키, `right`와 `left`, `enter`와 `space`, 누르기·갈매기 표시·두 번 누르기,
  알 수 없는 식별, 빈 트리와 빈 원천, 글꼴을 따르는 행.
- 견본(`examples/gallery/tree.rs`): 쪽이 자기 원천(`PageRows`)을 만들고 펼침 요청마다 새 원천을 준다.

### 46.19 모달과 겹침 층 (`modal`)

```rust
pub const MODAL_CHOICES_MAX: usize = 3;
pub struct ModalSpec { /* 비공개: 제목, 글, 덧붙임, 답, 처음 답, 취소 답 */ }
impl ModalSpec {
    pub fn new(title: SharedString, message: SharedString, detail: Option<SharedString>, choices: Vec<SharedString>,
        initial: usize, cancel: usize) -> Result<ModalSpec, ModalError>;
    pub fn title(&self) -> &str; pub fn message(&self) -> &str; pub fn detail(&self) -> Option<&str>;
    pub fn choices(&self) -> &[SharedString]; pub fn initial(&self) -> usize; pub fn cancel(&self) -> usize;
}
pub enum ModalError { NoChoices, TooManyChoices, EmptyText, IndexOutOfRange }   // + Copy. 글은 text_in·detail_in(언어)(S7-LANG4)
pub struct ModalChosen { pub index: usize }
pub struct ModalFrame { pub bounds: Option<Bounds<Pixels>>, pub choices: Vec<Bounds<Pixels>>, pub focused: Option<usize> }   // + Default
pub struct Modal { /* 비공개 */ }   // EventEmitter<ModalChosen>, Focusable, Render
impl Modal {
    pub fn new(spec: ModalSpec, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn spec(&self) -> &ModalSpec; pub fn frame(&self) -> ModalFrame;
}
pub fn overlay_layer(style: UiStyle, content: impl IntoElement,
    on_outside_press: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static) -> impl IntoElement;
```

- **내용.** 제목, 글, 선택적인 덧붙임 한 줄, 답 하나에서 셋. 검사한 값이다(46.1). `ModalSpec::new`는
  이 차례로 보고 첫 결함을 거절한다: 답이 없음(`NoChoices`), 답이 셋보다 많음(`TooManyChoices`),
  비었거나 공백뿐인 제목·글·덧붙임·답(`EmptyText`), 답의 번호가 아닌 `initial`이나 `cancel`
  (`IndexOutOfRange`). 1단계의 내용은 글뿐이다.
- **키와 포인터** [출발점](`ux.md` 2.1.1의 닫기 확인). `initial`은 상자가 뜰 때 포커스가 있는 답이고
  `cancel`은 `escape`가 고르는 답이다. `tab`, `shift-tab`, `left`, `right`는 답 사이를 옮기고 상자를
  떠나지 않는다. `tab`과 `right`는 끝 답에서 첫 답으로, `shift-tab`과 `left`는 첫 답에서 끝 답으로
  돈다(주도 세션의 답). `enter`와 `space`는 포커스가 있는 답을 고른다(`ModalChosen { index }`).
  답을 누르면 그 답을 고른다(결정 9절의 읽기 8). 상자 밖을 누르면 아무것도 고르지 않는다.
  참고서 §9.4는 확인 창이 있다는 것만 적는다.
- **상자의 폭**(읽기 8). 24rem이다(키트 툴팁의 최대 폭. 우리가 정함). 창이 좁으면 층이 줄인다.
- **겹침 층.** `overlay_layer(style, content, on_outside_press)`는 호스트가 `relative` 뿌리의 마지막
  자식으로 두는 창 크기의 층이다. 그 아래 내용의 포인터 사건을 모두 받으므로(occlusion) 상자 밖
  누르기가 아래에 닿지 않는다. 상자 밖의 누르기는 어느 단추든 한 번마다 `on_outside_press`를 한 번
  부른다(결정 B4. gpui의 `on_mouse_down_out`이고 키트의 메뉴가 닫히는 길과 같다). 상자 안의
  누르기는 부르지 않는다. 그 누르기가 무엇을 뜻하는지는 호스트가 정한다(닫기 확인은 아무것도 하지
  않는 닫힘을 주고 팔레트는 닫는다, `hbs_shell.md` 46.6). 이 닫힘은 층의 사건 처리 안에서 도는
  동기 닫힘이다: 부품의 갱신 안이 아니므로 호스트 엔티티를 갱신해도 된다(`cx.listener`). 내용은 위
  가운데의 상자 하나에 들어간다. 기본 UI 14에서 대화상자는 층의 위에서 60px 아래, 팔레트·찾기는 70px 아래이며 뒤를 검정 28%로 덮는다. 상자의 바탕은
  `elevated_surface.background`, 1 DIP `border` 선(자리는 우리가 정함). 층은 호스트의 평범한
  자식이므로, 포커스가 그 안에 있어도 호스트의 뿌리 수준 키 묶음에 닿는다. 어떤 모달도 "안전
  상태로"의 키를 삼키지 못한다는 `ux.md` 2.2절의 요구가 이것으로 선다.
- **호스트의 의무.** 층을 보이고 숨기고, 상자에 포커스를 두고, `ModalChosen`에 답하고, 숨긴 뒤
  포커스를 있던 곳으로 돌린다(`restore_hidden_focus`). 모달은 스스로 닫히지 않는다.
- **Zed와 다른 점.** Zed의 기본 확인은 시스템 대화상자다(참고서 §9.4 `use_system_prompts`).
  hbstudio는 앱이 그린다. 시스템 대화상자는 창의 키 처리를 막기 때문이다(`ux.md` 2.1.1, 2.2).
  답의 문구, 차례, 기본 답은 호출자가 정한다. 닫기 확인의 것은 `hbs_shell.md`에 있다.
- **이 단계에 없는 것:** 글이 아닌 내용(4단계 무장 대화상자의 목록 같은 것). 그 단계의 계약이
  더한다.
- 기록(`frame()`)은 상자의 경계, 답마다의 경계, 포커스가 있는 답의 번호다. 답의 경계는 테두리
  상자다(결정 9절의 읽기 7). `focused`는 상자가 포커스를 가진 동안만 `Some`이다(읽기 8).

### 46.20 탭 막대의 넓힘 (`tabs`)

```rust
pub struct TabItem { pub label: SharedString, pub tooltip: Option<SharedString>, pub dirty: bool, pub closable: bool }
impl TabItem { pub fn new(label: impl Into<SharedString>) -> TabItem; }          // 저장 안 됨 아님, 닫을 수 없음, 툴팁 없음
pub enum TabSelectCause { Pointer, Keyboard, Paging, Program }                   // + Copy
pub struct TabSelected { pub index: usize, pub cause: TabSelectCause }           // + Copy. cause가 새 필드. 계약 28이 changed를 더한다(28.11)
pub struct TabCloseRequested { pub index: usize }
pub struct TabFrame { pub index: usize, pub bounds: Bounds<Pixels>, pub selected: bool,
    pub dirty_mark: Option<Bounds<Pixels>>, pub close_mark: Option<Bounds<Pixels>> }      // Some = 그 프레임에 그림
pub struct TabStripFrame { pub tabs: Vec<TabFrame>, pub dirty_before: bool, pub dirty_after: bool }   // + Default
pub enum TabItemError { EmptyLabel { index: usize } }                           // + Copy. 글은 message_in(언어)(S7-LANG4)
pub const TAB_DIRTY_TOOLTIP: UiPhrase;                // "Unsaved" / "저장 안 됨" (ux.md 3)
pub const TAB_CLOSE_TOOLTIP: UiPhrase;                // "Close" / "닫기"
pub const TAB_PREVIOUS_TOOLTIP: UiPhrase;             // "Previous tab" / "이전 탭"
pub const TAB_NEXT_TOOLTIP: UiPhrase;                 // "Next tab" / "다음 탭"
pub const TAB_EMPTY: UiPhrase;                        // "No tabs" / "탭 없음"
impl EventEmitter<TabCloseRequested> for TabBar {}
impl TabBar {
    pub fn items(&self) -> &[TabItem];
    pub fn frame(&self) -> TabStripFrame;
    pub fn set_selected(&mut self, index: usize, cx: &mut Context<Self>) -> Result<(), TabIndexError>;
    pub fn set_items(&mut self, items: Vec<TabItem>, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabItemError>;
}
```

- **계약 3과의 관계.** `TabBar::new`와 `set_tabs`는 서명이 그대로다. 그 이름들은 저장 안 됨도 닫을
  수도 없는 항목이 되고 지금처럼 그려진다. 선택, 넘김, 키, 포커스는 아래 표의 `Paging` 줄 말고는
  계약 3과 같다. 그 줄은 계약 3의 동작을 일부러 바꾼다(주도 세션의 결정 B1). `TabSelected`에는
  필드 `cause`가 새로 있다. 그 값을 만드는 호출자는 까닭을 준다.
- **선택의 까닭.** 호스트는 선택이 왜 바뀌었는지 알아야 한다. 포인터로 누른 것만 내용으로
  포커스를 옮겨야 하기 때문이다.

  | 까닭 | 언제 | 포커스 |
  |---|---|---|
  | `Pointer` | 탭을 누름 | 막대 |
  | `Keyboard` | 막대에서 `left`, `right`, `home`, `end` | 막대 |
  | `Paging` | 넘김 컨트롤을 누르거나 그 키 | 그 넘김 컨트롤에 남는다. 그래서 `enter`가 이어서 넘긴다. 계약 3에서는 막대로 갔고, 이 계약이 그 동작을 바꾼다(결정 B1) |
  | `Program` | `select` | 막대(계약 3과 같다) |

  `set_selected(index)`는 포커스를 가져가지 않고 사건도 없이 선택을 바꾼다. 호스트가 스스로
  활성으로 만든 것에 막대를 맞출 때 쓴다. 범위 밖이면 `TabIndexError`다.
- **항목과 두 표시** (`set_items`). 항목은 툴팁, 저장 안 됨, 닫을 수 있음을 가질 수 있다. 비었거나
  공백뿐인 이름이 있으면 묶음 전체를 거절한다(`EmptyLabel`). 선택과 포커스는 `set_tabs`의 규칙을
  따른다. 탭에는 자리가 둘 있고 언제나 잡혀 있다. 그래서 표시가 나타나고 사라져도 탭의 폭이 바뀌지
  않는다.
  - 저장 안 된 점은 일반 고정폭 탭에서 제목 앞에, 셸의 가운데 `TabBar::document_strip`에서 제목 뒤와 닫기 표시 사이에 놓는다.
    키트가 `icon` 토큰으로 그리는 채운 동그라미다. 저장 안 된 항목은 선택이나 포인터 위치에 관계없이 점을 보인다.
  - 제목의 오른쪽: 닫기 표시(참고서 §9.2 `tabs.close_position` `right`). 닫을 수 있는 탭 위에 포인터가
    있을 때 보인다(참고서 §9.2). 셸의 가운데 띠에서는 활성 문서 탭에도 보인다. 누르면 `TabCloseRequested { index }`를
    보내고 선택하지 않는다. 막대는 스스로 아무것도 지우지 않는다.
- **툴팁은 탭마다 하나다.** 첫 줄은 `TabItem::tooltip`이고, 없으면 이름 전체다. 저장 안 된 항목에는
  `저장 안 됨` 줄이 더 붙는다. 포인터가 닫기 표시 위에 있으면 툴팁은 `닫기`다. 그런 탭의 이름은 자기
  툴팁을 따로 보이지 않는다. `TabItem::tooltip`은 어떤 글이든 받는다. 툴팁 첫 줄의 한 줄 규칙은
  문서 제목과 툴팁을 주는 셸의 것이다(`hbs_shell.md` 46.3. 결정 7절: 키트는 바꾸지 않는다).
- **다른 쪽의 저장 안 된 탭.** 저장 안 된 항목이 보이는 쪽의 앞이나 뒤에 있으면 그쪽의 넘김 컨트롤이
  같은 표시를 달고 그 툴팁에 같은 줄이 붙는다(`dirty_before`, `dirty_after`). 이것은 항목이나 쪽이 바뀔
  때 준비한 저장 안 된 번호로 정하고, 프레임마다 항목 전부를 훑지 않는다.
- **상태 라벨 규칙의 예외**(`ux.md` 3절, ADR 0025). 예외: 탭 띠에서 `저장 안 됨`은 표시만 늘 보이고
  낱말은 그 탭의 툴팁에 있다. 그 대신 낱말은 활성 문서의 상태 표시줄 항목에 늘 보인다. 이 항목은
  [요구]이고 앱이 처음 뜨는 2단계의 조립에 들어간다. 키트의 툴팁은 포인터를 올렸을 때만 보이므로
  (앞 절) 그 항목이 낱말이 늘 보이는 자리다. 이 예외는 탭 막대에만 있다. 그 밖의 상태 표시는 앞 절의
  `StatusLabel`처럼 아이콘과 문구를 함께 갖는다.
- **닫기 키는 키트에 없다.** 탭을 닫는 키를 주는 것은 호스트의 의무다. 셸은 `ctrl-w`와 `ctrl-f4`를
  묶고(`hbs_shell.md`), 견본의 탭 쪽은 자기 키 리스너로 `Ctrl+W`를 받는다(46.21).
- 계약 3에서 그대로이고 이제 문서에도 해당하는 것: 넘김 컨트롤은 그것이 보이는 쪽의 첫 탭을
  선택한다. 다른 쪽을 보는 일이 다른 문서를 활성으로 만드는 것이 맞는지는 소유자 화면 확인표에 있다
  (`ux.md` 2.1.1, 12절).
- 기록(`frame()`)은 그린 탭만 담는다: 탭마다 번호, 경계, 선택, 그 프레임에 그린 두 표시의 경계.
  그래서 시험은 색에 기대지 않고 표시를 본다. 탭의 경계는 1 DIP 테두리를 포함한 테두리 상자다
  (결정 9절의 읽기 7).
- **Zed의 본보기와 차이.** 본보기는 참고서 §9의 탭 막대다. 닫기 표시의 자리와 보이는 때(§9.2)와 탭
  막대의 색(§9.8, `ux.md` 9절)을 따른다. 저장 안 된 표시의 모양(§9.4: 확인하지 못함)과 긴 띠의 쪽 넘김
  (§9.8: 확인하지 못함)은 우리가 정했다. 탭의 메뉴, 탭 막대의 이력·새 문서·분할·확대 단추, 끌어서 순서
  바꾸기, 고정, preview 탭의 기울임꼴, 지워진 파일의 취소선은 없다(`ux.md` 2.1.1). 문서 탭의 키와 그
  차이(가져오지 않는 다른 이름으로 저장 `ctrl-shift-s`, 모두 저장 `ctrl-k s`, 정리하지 않고 저장
  `ctrl-k ctrl-shift-s`, 창 닫기 `ctrl-shift-w`, 끝내기 `ctrl-q`, 파일 찾기의 둘째 키 `ctrl-e` 같은 것)는
  셸의 것이고 `hbs_shell.md`와 `ux.md` 2.1.1절에 있다.

### 46.21 fixture, 시험 대상, 견본

**기능 `fixtures`.** `crates/hbs_ui/src/fixtures/`의 손으로 만든 시험 값이다. 기본 기능이 아니고
보통의 의존이 켜지 않는다. 이 값을 이름으로 부를 수 있는 곳은 크레이트의 `tests\` 아래와
`src\fixtures\` 안뿐이다(gate가 본다, `tools/README.md`의 "Fixture paths"). 제품 코드, 소스 안의
시험 모듈, 견본은 부르지 않는다. 기대값은 모두 이 문서와 `ux.md`의 규칙에서 손으로 썼고 시험 대상
코드가 만든 것이 아니다.

| 모듈 | 담은 것 |
|---|---|
| `fixtures::text` | `PlainText`: `(내용, 줄바꿈)` 쌍과 BOM 여부로 만드는 `EditorSource`. `hbs_text`의 줄 규칙을 어기는 쌍이면 만들 때 panic한다. `split_lines`: fixture의 줄 나누기(LF와 CRLF가 줄바꿈, 홀로 있는 CR은 내용, BOM은 따로). `RecordingHost`: `PlainText` 위의 `EditorHost`. 부른 것을 모두 기록하고(`HostCall`), 요청을 바이트 바꾸기로 적용하고, 되돌리기를 위해 이전 글을 지키고, `continues`를 따르고, `refuse_next` 뒤의 한 번을 거부한다. `valid_offset`, `changed_range`, `BOM` |
| `fixtures` | `Evidence`: 세 키 표(`keys`의 둘, `picker`의 하나)가 함께 쓰는 근거 타입 하나(결정 C1). `Zed { action, context }`(`context: None`은 참고서 표의 `없음` 칸) 또는 `Ours` |
| `fixtures::cases` | `editor_cases()`: 46.7~46.11의 규칙을 바이트로 적은 사례(`EditorCase`와 `Step`, 되풀이 방법은 모듈 문서). 주인의 호출(`SetSource`, `SetSelection`, `Answer`, `OwnerEdit`)은 단계마다 기대하는 돌려받는 값을 적는다. 묶음: 이동과 선택, 친 글자(`Err`로 끝난 호출 뒤의 묶음 포함), 빈 선택의 `tab`, 줄바꿈, 지우기, 낱말 지우기, 들여쓰기와 내어쓰기, 주석(넣는 자리의 캐럿 포함), 줄 옮기기(닿지 않은 줄의 시작에서 끝나는 선택 포함), 줄 복제, 클립보드, 되돌리기, IME, 포인터(두 번 누르기 포함), 밖에서 온 글(맞지 않는 `Replaced` 쌍 포함), 주인의 편집(거부, 낡은 세대, 위치 오류), 찾기(두 번째 답 포함). `utf16_reject_cases()`: 한 줄 입력과 편집기가 같은 `InputError`로 거부하고 아무것도 바꾸지 않을 UTF-16 범위 |
| `fixtures::keys` | `expected_editor_keymap()`, `expected_find_bar_keymap()`: 46.6의 두 표를 줄마다 근거와 함께. `expected_editor_strings()`: 46.11의 문구 |
| `fixtures::picker` | `expected_picker_keymap()`: 46.16의 키 표를 근거와 함께. `match_cases()`, `order_cases()`: 맞추기와 순서의 사례(라틴 문자, 한글, 대소문자, 빈칸이 든 검색어, 맞지 않음, 빈 검색어, 바이트로 세면 차례가 바뀌는 사례) |
| `fixtures::rows` | `tree_rows_valid()`, `table_columns_valid()`, `table_columns_invalid()`, `modal_specs_invalid()`: 올바른 묶음과, 규칙 하나씩을 어기고 기대 오류를 단 묶음. `RowSource`(꾸러미 S2-CGa2): 손으로 쓴 행 위의 `TreeSource`. `position`은 그 식별의 첫 행, `parent`는 한 단계 얕은 가장 가까운 앞 행을 `new`에서 한 번 만든 표로 답하고, 물은 행의 번호와 `position`·`parent`의 횟수를 기록한다. `with_len`(주지 않는 끝 행)과 `with_parent`(한 행의 부모를 달리 답함)로 의무를 어기는 원천을 만든다. `tree_sources_invalid()`: 한 행이 규칙 하나를 어긴 원천과 그 행과 결함(46.18의 다섯 갈래 모두). `tab_items()`: 저장 안 된 탭과 닫을 수 있는 탭이 여러 쪽에 걸친 열두 탭. `expected_kit_strings()`: 탭 막대와 고르기 목록의 문구 |

**통합 시험 대상.** 크레이트의 통합 시험 대상은 `tests/hbs_ui.rs` 하나다. 기능 없이 빌드하면
`compile_error!`로 멈추므로 `--all-features`로 돌린다. 모듈은 `mod.rs`가 있는 폴더다.

| 모듈 | 내용 | 쓰는 쪽 |
|---|---|---|
| `support` | 공개 표면만 쓰는 창 없는 시험 수단 `Harness`(그리기, 키, IME 호출, 누르기·두 번 누르기·끌기·휠, 클립보드, 크기, 글꼴, 테마, 비활성화, 포커스, 사건 기록, 바깥 동작 수, 명세 문서의 표 읽기)와 그 시험 | 계약 46 |
| `surface` | 동작하는 함수마다 시험 하나(`surface/editor.rs`, `surface/kit.rs`) | 계약 46 |
| `fixture` | fixture의 성질마다 시험 하나와 키 표의 두 시험(`fixture/editor.rs`, `fixture/kit.rs`) | 계약 46 |
| `editor` | 편집기의 동작 시험: `cases`(`editor_cases()`의 사례마다 되풀이), `frame`(그리기 기록), `keys`(두 키 표와 키 보호), `ime`(하나의 입력 핵과 조합), `find`(사례 밖의 찾기 답) | S1-G1a |
| `picker`, `table`, `tree`, `modal`, `tabs` | 부품마다의 동작 시험 | S1-G1b |

수단은 공개 표면만 쓰므로 2단계의 뷰 크레이트가 같은 모양을 옮겨 쓸 수 있다. 창을 열지 않고, 실제
클립보드를 읽지 않고, OS 입력을 합성하지 않는다. 소스 안의 기존 시험 모듈은 그대로이고 fixture를
쓰지 않는다.

**견본.** `crates/hbs_ui/examples/gallery/`의 폴더 예제다. `main.rs` 위의 쪽 막대(키트의 `TabBar`)가
한 번에 한 쪽을 고른다. 쪽 `기본`은 계약 3의 견본 그대로이고, 나머지 여섯 쪽은 항목 파일 하나씩이다:
`문서 편집기`(`editor.rs`), `고르기 목록`(`picker.rs`), `표`(`table.rs`), `트리`(`tree.rs`),
`확인 창`(`modal.rs`), `탭`(`tabs.rs`). 뒤에 바뀜: 그 뒤에 계약 28의 쪽 둘(28.14)과 꾸러미 FU-GA의
`토글`(`toggle.rs`, main `2dbda47`, 「꾸러미 AIC-TGL: 토글」)이 있어 항목 파일은 아홉이다(`main.rs`의 `ENTRIES`).
`main.rs`는 그 아홉 `build`를 모두 부른다.

- 항목 파일의 접점은 고정이다: `pub(crate) const TITLE: &str`와
  `pub(crate) fn build(appearance: Entity<UiAppearance>, tab_base: isize, window: &mut Window, cx: &mut App) -> AnyView`.
  `main.rs`가 견본을 만들 때 여섯 `build`를 모두 부르고, 항목마다 `tab_base`에서 시작하는 순번 100개를
  준다. 항목 파일의 본문은 S1-G1a(`editor.rs`)와 S1-G1b(나머지 다섯)가 채웠다.
- 모든 쪽을 글꼴 12, 16, 24와 두 테마에서 그리는 시험은 `main.rs`에 있다. 항목의 사건 시험은 그 항목
  파일의 `#[cfg(test)]` 모듈에 둔다. 견본은 fixture를 부르지 않고 자기 글과 이름을 갖는다. 이름과
  개수는 모두 지어낸 것이다.
- 견본의 키 `ctrl-alt-p`(문맥 `GalleryPage`)는 쪽 안 어디에서든 포커스를 쪽 막대로 돌린다. `tab`이
  편집기 안에 머물므로 편집기를 쓰는 쪽은 나가는 키를 준다(46.13). 이 키는 견본의 것이고 키트, 셸,
  `ux.md`의 키 표에 없다.
- 견본의 `탭` 쪽에서는 `Ctrl+W`가 선택한 항목을, 그것이 닫을 수 있는 항목이면 지운다(결정 9절,
  요청 3). 쪽의 키 리스너이고
  바인딩이 아니다: `main.rs`가 `install_text_input_keymap`을 부른 뒤에 항목을 만들므로 그때 바인딩을
  더하면 호출자의 의무(T058)를 어긴다. 탭 막대는 조합 키를 소비하지 않으므로 키가 쪽에 닿는다. 이
  키도 견본의 것이고 키트, 셸, `ux.md`의 키 표에 없다.
- 견본은 빌드되고 창 없는 시험이 돈다. 여는 것은 소유자뿐이다(소유자 화면 확인표).

### 46.22 접점 4.3 보장과 대조

| `interfaces.md` 4.3의 보장 | 계약 46의 대응 |
|---|---|
| 하나의 텍스트 편집 핵과 IME | 편집기는 같은 `InputBuffer`, 조합 이전, 키 보호를 쓴다(46.10). 고르기 목록과 찾기 막대는 키트의 `TextInput`이다. 조합 중에는 부품의 키가 반응하지 않는다 |
| 키보드 조작과 보이는 포커스 | 키 표(46.6, 46.16), 표·트리·모달의 키, 찾기 막대의 단추마다 키, Tab의 예외와 나가는 키의 의무 |
| 보이는 항목 수에 비례하는 목록 | 편집기의 보이는 줄, 고르기 목록·표·트리의 가상 행, 기록의 만든 수. 탭의 저장 안 된 번호는 바뀔 때 준비한다 |
| 색·치수 토큰, 색만으로 구분하지 않음 | `ux.md` 9절의 토큰. 일치 범위의 굵기, 선택과 표시의 기록. 탭의 저장 안 된 표시는 이름 붙은 예외다(46.20) |
| 입력 처리의 키트 집중 | 원시 키와 IME 처리는 부품 안에 있다. 앱 바인딩을 더하지 않는다 |
| 다른 패키지와 무관한 일반 부품 | 편집기는 `hbs_text`의 타입을 모르고 `EditorSource`와 `EditorHost`로 받는다. 부품은 도메인(테스트, 역할, 명령, 문서, 파일)을 모른다 |

### 46.23 계획의 글자보다 더 정한 것과 주도 세션의 답

주도 세션이 2026-11-20에 계약 꾸러미의 요청에 세 번 답했다: 꾸러미 S1-CG의 결정 5절(행 0~2의
요청 A1~A4, B1~B5, C1, 46.23), 6절(행 3 보완의 요청 1과 2), 7절(행 3 마무리). 구현 꾸러미의
요청에는 9절(S1-G1b)과 10절(S1-G1a)이 답했다. 답이 정한 규칙은 위의 절들에 들어 있고, 모두
[출발점]이다.

**이 문서가 계약 꾸러미의 코드에 맞춰 적은 것: 넷 모두 받아들여졌다.**

1. 탭 막대의 넘김 컨트롤로 바뀐 선택에서 포커스가 그 컨트롤에 남는다(46.20, 결정 B1). 이것은
   계약 3의 동작을 바꾼다. 계약 3에서는 막대로 갔다. 계획의 셸 절(포커스 표)이 같은 것을 적는다.
2. `EditorOptions::new`는 공백이나 제어 문자가 든 주석 글머리도 거절한다(46.3).
3. 이름과 제목의 "비었음"에 공백뿐인 글이 든다(표의 제목, 트리의 이름, 모달의 글, 탭의 이름).
4. 계획에 없던 표면: `EditorSource::is_empty`(주어진 함수), `find_count_text`,
   `FIND_LOWER_BOUND_SUFFIX`, `PICKER_SEARCHING`.

**정하지 않았던 여섯과 그 답.**

1. 찾기의 답과 위치 인자의 오류 갈래: 답의 나쁜 범위는 `InvalidMatch { index }`, 차례·겹침은
   `Overlap`, 개수는 `TooManyMatches`다. 그 밖의 위치 인자는 `PositionOutOfRange`다(46.3, 46.9,
   46.11. 결정 A1.9).
2. 주인이 거부한 주인의 `edit`: 글과 선택은 그대로이고, 위젯은 `Rejected(Refused)`를 보내고,
   `edit`는 거부를 오류가 아니라 값 `Ok(false)`로 돌려준다(46.9. 결정 A1.8).
3. 고르기 목록·표·트리의 행 높이와 여백: 키트 목록의 행 높이와 "치수와 글자" 절의 간격이다
   (46.16~46.18).
4. 표의 포인터: 누르면 고르고, 두 번 누르거나 `enter`가 활성으로 하고, 휠은 키트 목록처럼
   넘긴다(46.17).
5. 모달의 `tab`과 화살표는 끝 답에서 첫 답으로, 첫 답에서 끝 답으로 돈다(46.19).
6. 빈 선택의 `Tab`은 `Typing` 요청이고 친 글자의 묶음을 잇는다(46.7. 결정 A1.1).

**그 밖에 답이 정한 것과 그 자리.** 줄 옮기기의 편집 하나(A1.2, 46.7), 두 번 누르기·다음과 이전
일치·모두 고르기의 앞 방향 선택(A1.3, 46.7, 46.8, 46.11), 선택이 있을 때의 `left`와 `right`(A1.4),
첫 줄의 `up`·마지막 줄의 `down`·한 쪽의 줄 수(A1.5), 바꿀 것이 없으면 요청이 없음(A1.6), 빈 줄(A1.7,
46.5), 편집 지점의 선택 끝(A1.10), 줄을 넘지 않는 낱말 지우기(A1.11), `ctrl-h`의 검색어 채우기
(A1.12), 빈 검색어의 상태(A1.13), 고르기 목록의 자리 문구 인자(B2, 46.16), 순서의 scalar 셈(B3,
46.16), 겹침 층의 바깥 누르기 알림(B4, 46.19), NOTICE의 `src/modal.rs` 줄(B5), 근거 타입 하나(C1,
46.21).

**이 문서가 답에서 읽어 낸 것: 일곱 모두 받아들여졌다.** 행 3 보완이 확인을 청한 읽기 열하나에
들고, 주도 세션이 적힌 대로 받아들였다(결정 6절, 요청 1).

1. `Err`를 돌려주는 호출은 아무것도 바꾸지 않고 `Rejected`도 보내지 않는다. `Rejected`는 거부된
   입력의 것이다(46.3). 한 줄 입력과 다르다.
2. 주인의 거부를 값으로 알리는 것은 주인의 코드가 부르는 `edit`뿐이다(`Ok(false)`와
   `Rejected(Refused)`). `perform`과 `commit_composition`은 입력의 길이라 `Result<(), _>`이고,
   주인이 거부하면 `Rejected(Refused)`로만 알린다(46.9).
3. `PositionOutOfRange`는 46.5의 캐럿 자리를 어긴 위치 전부(BOM의 앞이나 안, CRLF의 두 바이트
   사이 포함)다. 찾기 답의 뒤집힌 범위는 `Range::is_empty`이므로 `InvalidMatch`다. 끝이 시작보다
   앞인 주인 편집의 범위는 차례가 어긋난 것으로 보아 `Overlap`이다. `set_source`의 맞지 않는 쌍은
   계획대로 `Input(InvalidRange)`다.
4. 늦은 찾기 답은 검사하지 않고 `Ok(false)`다. 그 범위는 위젯이 이제 쥐지 않은 글의 것이다.
5. 편집이 없는 `edit`(빈 `edits`)는 아무것도 보내지 않고 `Ok(true)`다(A1.6).
6. A1.5의 "마지막 줄"은 끝 줄이 있으면 끝 줄이다. 끝 줄은 닿은 줄이 아니므로 캐럿이 끝 줄에
   있으면 줄 옮기기는 아무 일도 하지 않는다.
7. 겹침 층의 바깥 누르기는 어느 마우스 단추든 알린다. 키트 메뉴의 바깥 누르기와 같다.

같은 열하나에 든 나머지 읽기도 받아들여졌고 이 문서의 자리에 그대로 있다: 간격 토큰과 행 높이
(46.16~46.18, `UiMetrics::padding`, `space`, `row_height`), 겹침 층의 `on_outside_press`의 모양
(46.19), 사례의 `Step` 모양(46.21, 모듈 문서), 내어쓰기가 빈칸뿐인 줄도 깎는 것(46.7). 셸의 이유
값 타입 `OneLine`은 `hbs_shell.md` 46.15에 있다.

**정하지 않았던 여섯과 그 답**(결정 6절, 요청 2). 문서 편집기의 다섯은 아래와 같고, 여섯째(탭 툴팁의
첫 줄)는 셸의 것이다(`hbs_shell.md` 46.3).

1. 빈 선택(캐럿 하나)이 `ToggleComment`의 넣는 자리에 있으면 캐럿은 넣은 글의 뒤로, 그 줄의 내용과
   함께 간다. A1.10은 비지 않은 선택의 것이다(46.7 "편집 뒤의 선택", 사례 넷).
2. `reveal`의 뒤집힌 범위는 오류이고 아무것도 넘기지 않는다. 빈 범위는 그 캐럿 자리를 드러낸다.
   갈래는 이 문서가 골랐다: `Input(InvalidRange)`. 두 끝을 먼저 본다(46.3, 46.9). 사례가 없다:
   `reveal`은 바이트가 아니라 스크롤을 바꾸고, 사례의 `Step`에 그 호출이 없다.
3. 이미 답한 요청에 온 두 번째 답은 늦은 답처럼 `Ok(false)`이고 아무것도 바꾸지 않는다(46.11,
   사례 넷).
4. 줄 옮기기에서 닿지 않은 줄의 내용 시작에서 끝나는 선택의 끝은 덩어리를 따라간다: 옮긴 뒤 덩어리
   바로 다음 줄의 시작에 놓인다. 선택은 옮긴 줄에 대해 모양을 지킨다(46.7 "줄 옮기기의 선택",
   사례 다섯).
5. `Err`로 끝난 호출 뒤의 위젯은 그대로이고 친 글자의 묶음도 그렇다. 그 뒤에 친 글자는 묶음을
   잇는다(46.3, 46.7, 사례 셋).

**이 문서가 행 3의 답에서 읽어 낸 것: 셋 모두 받아들여졌다**(결정 7절의 읽기 1~3. 결정 7절의 읽기
5는 46.7의 내어쓰기 문장을 그대로 둔다).

1. 답 b의 갈래 `Input(InvalidRange)`와 검사의 차례(두 끝의 `PositionOutOfRange`가 먼저). 그 오류의
   글("입력 범위가 뒤집혔거나 값 밖에 있음")이 뒤집힌 범위를 말하고, `set_source`의 맞지 않는
   바이트 쌍이 이미 이 갈래다. `PositionOutOfRange`의 글은 자리를 말하고 `Overlap`의 글은 편집
   범위를 말한다.
2. 답 c의 "이미 답한 요청"은 `Ok(true)`를 돌려준 답이 있는 요청으로 읽었다. 그 답이
   `complete: false`였어도 그렇다. 그래서 한 요청의 답을 나눠 보낼 수 없다. `Err`로 거부된 답은
   받은 답이 아니다(답 e, 46.3). 사례 둘이 이 읽기를 적는다.
3. 답 e의 "`Err`로 끝난 호출"에는 주인의 `edit`, `set_selection`, `set_source`, `reveal`,
   `set_find_matches`, `perform`이 모두 든다. 사례는 `edit`(위치 오류와 낡은 세대)와
   `set_selection`이다. 거부된 `set_source` 뒤의 사례는 없다: 사례의 주인은 거부된 뒤에도 새 글을
   쥐므로(`fixtures::cases`의 `Step::SetSource`) 친 글자의 요청이 위젯의 글과 주인의 글에서
   다르게 읽힌다.

**사례로 적지 않은 것.** 한 쪽 이동(`pageup`, `pagedown`)은 보이는 줄 수가 창과 글꼴에 기대므로
바이트 사례가 아니라 S1-G1a의 그리기 기록 시험이 본다. A2의 조합 사례(입력 사이의 조합 넘김,
후보 경계, 바깥 동작 수, 두 입력에 대한 `utf16_reject_cases`의 표 시험, `TooManyMatches`와 늦은 답의
`Ok(false)`)도 S1-G1a의 `tests/editor`가 본다.

**S1-G1a의 요청과 답**(결정 10절).

1. 계약의 시험 하나와 사례 하나는 결함이었고 S1-G1a의 수정 회차가 고쳤다: `tests/surface/editor.rs`의
   `a_new_editor_is_idle_at_generation_zero_with_the_caret_at_the_first_offset`은 그리지 않은 편집기에서
   빈 기록과 `caret_bounds(0) == None`을 보고, 그린 편집기에서는 46.12의 기록을 본다. 사례 "paste: LF
   in the clipboard into a CRLF row"의 선택은 `c(8)`이다. "첫 paint 전에는 후보 경계가 없다"는 계속
   시험된다(`tests/editor/ime.rs`).
2. 계약이 정하지 않아 S1-G1a가 읽은 열이 받아들여졌다. 자리: 1은 46.9, 2는 46.7의 `Undo`와 `Redo`,
   3은 46.7의 "새로 생긴 CRLF", 4와 5는 46.7의 이동과 낱말 지우기의 줄, 6과 8은 46.11, 7은 46.9의
   `perform`, 9는 46.8과 46.12, 10은 46.6의 "찾기 칸과 앱 바인딩"(호출자의 의무).
3. `EditorFrame::constructed`는 그 프레임에 그린 줄 수다(46.12).
4. S1-G1a의 설계 결정 둘은 주도 세션이 단계 끝 문서 정리에서 구현된 그대로 확인했다(꾸러미 S1-C
   결정 18절): CRLF를 지우는 요청은 스칼라 둘이라 묶음에 들지도 잇지도 않는다(46.7의 `continues`),
   캐럿과 선택은 포커스가 없어도 기록하고 포커스가 있을 때만 칠한다(46.12의 기록 표).

**S1-G1b의 읽기와 답**(결정 9절). 계약이 정하지 않아 S1-G1b가 읽은 아홉이 받아들여졌다. 자리: 1~4는
46.16, 5는 46.17과 46.18, 6은 46.18, 7은 46.17, 46.19, 46.20의 기록, 8은 46.19, 9는 46.17과 46.18.
창이 있어야 볼 수 있는 것(보고의 10)은 2단계의 소유자 화면 확인표에 간다. 견본의 `Ctrl+W`는
46.21에 있다.

## 계약 28 추가 (키트 몫): 장식, 완성 메뉴, 진단 동작

계약 28은 이 접점을 다시 넓힌다. 2단계 편집기 최소 기능의 "언어 도움"(`ux.md` 4.8) 가운데 위젯의
몫이고, 46.15의 첫 줄이 이 계약으로 넘긴 것이다: 바이트 범위 위의 장식(토큰 색 여섯 가지와 진단
표시), 완성과 빠른 수정의 메뉴와 그 키, 진단 사이의 이동, 옵션 바꾸기, 줄 옮기기 요청의 행, 탭
막대에서 이미 고른 탭을 다시 누름.

- **나누어 맡는 것.** 위젯은 언어도 심각도도 모른다. 언어의 토큰 부류를 종류(`TokenKind`)로,
  진단의 심각도를 모양(`MarkStyle`)과 낱말로 바꾸는 표, 완성 목록과 수정의 내용, 문서 서비스와
  잇는 일은 원문 뷰(`hbs_view_source.md`, 계약 28의 뷰 몫)의 것이다. 목록의 차례와 내용은 계약
  25의 완성 함수가 정한다(`ux.md` 4.8). 위젯은 받은 것을 그 세대에 그리고, 키와 포인터를 사건으로
  알린다.
- **근거.** 꾸러미 S2-CG의 계획(5.1, 5.2, 5.4, 5.5절, 9절의 확인할 것 4와 7, 11절의 OD-4, OD-5,
  OD-6, OD-8, OD-9, OD-36, OD-46)과 결정(2026-11-21: 1절, 5절, 6절), `ux.md` 3절(신선도, 진단,
  `허용 안 됨`), 4.8절, 7.1절, 9절("구문 색", "토큰 대응"), 참고서 §12(완성)와 §13(편집기 안의
  진단), [ADR 0028](../adr/0028-stage-2-contract-decisions.md).
- **표기.** 46절과 같다. **[출발점]**은 참고서가 확인하지 못해 우리가 정한 값이고 소유자 화면
  확인표 1차에 오른다(`ux.md` 4.8, 12절). "참고서 §N"은 `zed-reference.md`의 절이다.
- **상태.** 꾸러미 S2-CGa 행 1이 표면, 값 타입, `Decorations::new`, 두 키 표, 줄 옮기기의 행,
  `TabSelected::changed`, 고정 문구, 두 탐침을 썼다. 계약 변경 꾸러미 S2-CGa2(S2-CG 결정 8절)가
  테마의 구문 색 토큰 여섯(28.4)과 확인할 것 7의 답인 트리의 행 원천(46.18, 28.13)을 더했다.
  그리기, 키, 메뉴, 이동, 옵션, 다시 누름의 본문은 꾸러미 S2-G1이 썼다. 계약 변경 꾸러미
  S2-G1b(S2-CG 결정 12절)가 확정한 조합의 완성 묻기(28.6)를 더하고, 계약이 정하지 않아 S2-G1이
  정한 것을 28.3~28.6에 적었다. 28.16은 지웠고 번호는 비워 둔다. 꾸러미의 기록이 28.17을
  가리키기 때문이다.

### 28.1 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. 모두 `hbs_ui::editor`에 있다
(`TabSelected`만 `hbs_ui::tabs`).

```rust
// 장식 (src/editor/decorations.rs)
pub const DECORATION_SPANS_MAX: usize = 1 << 20;        // 토큰 범위, 표시, 표시의 줄 조각 각각의 상한. 우리가 정함
pub const DECORATION_PENDING_EDITS_MAX: usize = 256;    // 두 set_decorations 사이에 기억하는 편집. ux.md 4.8
pub const MARK_MESSAGE_LINES_MAX: usize = 4;            // 메시지 띠가 보이는 메시지 줄. ux.md 4.8
pub enum TokenKind { Keyword, Name, Command, Literal, Text, Comment }            // + Copy, Hash. ALL: 여섯
pub struct TokenSpan { pub range: Range<usize>, pub kind: TokenKind }
pub enum MarkStyle { Error, Warning, Unresolved, Info, Hint }                    // + Copy, Hash. ALL: 다섯
pub struct Mark { pub range: Range<usize>, pub style: MarkStyle, pub label: SharedString,
    pub message: SharedString, pub has_fix: bool }
pub struct MarkSegment { pub mark: usize, pub range: Range<usize> }              // 표시 하나의 한 줄 조각
pub struct Decorations { /* 비공개: 토큰 범위, 표시, 줄 조각과 그 줄의 시작, 낡음 */ } // Send + Sync, 복제가 싸다
impl Decorations {
    pub fn new(text: &str, tokens: Vec<TokenSpan>, marks: Vec<Mark>, stale: bool) -> Result<Decorations, EditorError>;
    pub fn tokens(&self) -> &[TokenSpan]; pub fn marks(&self) -> &[Mark];
    pub fn segments(&self) -> &[MarkSegment]; pub fn stale(&self) -> bool;
}

// 메뉴와 키 (src/editor/completion.rs)
pub const MENU_ITEMS_MAX: usize = 200;                  // ux.md 4.8
pub const MENU_LEFT_OUT: UiPhrase;                      // "More" / "더 있음"
pub const MARK_STALE_LABEL: UiPhrase;                   // "Stale" / "낡음" (ux.md 3)
pub fn mark_more_lines_text(language: UiLanguage, more: usize) -> String; // "{more} more lines" / "외 {more}줄"
pub struct MenuItem { pub label: SharedString, pub detail: Option<SharedString>,
    pub help: Option<SharedString>, pub note: Option<SharedString> }
pub enum MenuPurpose { Completion, QuickFix }                                    // + Copy
pub struct EditorMenu { pub purpose: MenuPurpose, pub anchor: usize, pub items: Arc<[MenuItem]>, pub left_out: usize }
pub enum MenuAction { Next, Previous, First, Last, Accept, Dismiss }             // + Copy
pub const COMPLETION_KEYMAP: [(&str, MenuAction); 7];   // 28.6의 표 1
pub const LANGUAGE_KEYMAP: [(&str, EditorAction); 4];   // 28.6의 표 2

// 편집기 (src/editor/mod.rs)에 더한 것
pub struct LineMove { pub rows: Range<u32>, pub by: i32 }                        // 28.10
// EditRequest에 `pub line_move: Option<LineMove>`. MoveLines 요청에만 Some
// EditorAction에 ShowCompletions, ShowQuickFixes, NextDiagnostic, PreviousDiagnostic
// EditorError에 InvalidSpan { index }, InvalidMark { index }, TooManySpans, TooManyItems, EmptyMenu,
//     MenuAnchor, NoFixUnderCaret
// EditorEvent에
//     CompletionRequested { generation: u64, offset: usize, typed: bool },
//     QuickFixRequested { generation: u64, mark: usize },
//     MenuAccepted { generation: u64, purpose: MenuPurpose, index: usize },
//     MenuDismissed
pub struct EditorMarkFrame { pub mark: usize, pub range: Range<usize>, pub bounds: Bounds<Pixels>,
    pub style: MarkStyle, pub stale: bool }
pub struct DecorationsFrame { pub present: bool, pub stale: bool, pub visited: usize }   // + Copy, Default
pub struct EditorMenuRowFrame { pub index: usize, pub bounds: Bounds<Pixels>, pub note: bool }
pub struct EditorMenuFrame { pub purpose: MenuPurpose, pub bounds: Bounds<Pixels>, pub rows: Vec<EditorMenuRowFrame>,
    pub active: Option<usize>, pub help: Option<Bounds<Pixels>>, pub left_out: usize }
pub struct MarkMessageFrame { pub bounds: Bounds<Pixels>, pub mark: usize, pub label: SharedString,
    pub lines_shown: usize, pub lines_total: usize, pub stale: bool }
// EditorFrame에 tokens: Vec<(Range<usize>, Token)>, marks: Vec<EditorMarkFrame>, decorations: DecorationsFrame,
//     menu: Option<EditorMenuFrame>, mark_message: Option<MarkMessageFrame>
impl DocumentEditor {
    pub fn set_options(&mut self, options: EditorOptions, cx: &mut Context<Self>);
    pub fn set_decorations(&mut self, generation: u64, decorations: Decorations, cx: &mut Context<Self>) -> Result<bool, EditorError>;
    pub fn set_menu(&mut self, generation: u64, menu: Option<EditorMenu>, window: &mut Window, cx: &mut Context<Self>) -> Result<bool, EditorError>;
    pub fn menu(&self) -> Option<&EditorMenu>;
}

// 탭 막대 (src/tabs.rs)
pub struct TabSelected { pub index: usize, pub cause: TabSelectCause, pub changed: bool }   // + Copy. changed가 새 필드
```

### 28.2 장식은 주인의 것이다

- 위젯은 지금 세대에 받은 장식만 그린다. 글에서 색이나 표시를 스스로 만들지 않는다(`ux.md` 4.8).
  `set_decorations(generation, decorations)`는 세대만 본다: 지금 세대가 아니면 `Ok(false)`이고
  아무것도 바꾸지 않는다(찾기의 늦은 답과 같은 규칙, 46.11). 지금 세대면 받은 것으로 바꾸고
  `Ok(true)`다. 범위의 검사는 위젯이 하지 않는다. 주인이 `Decorations::new`로 이미 했다.
- **`Decorations::new(text, tokens, marks, stale)`**는 순수 함수다. gpui를 부르지 않으므로 주인은
  백그라운드 executor에서 장식을 만든 그 글(`text`)로 부른다. 값은 `Send + Sync`이고 복제가 싸다
  (배열을 나눠 쓴다). 검사의 차례:
  1. 토큰 범위나 표시가 `DECORATION_SPANS_MAX`개보다 많으면 `TooManySpans`. 범위를 보기 전이다.
  2. 토큰 범위를 차례로 보아, 비었거나(뒤집힌 범위도 든다) 글 밖에 있거나 스칼라 경계 위에 있지
     않거나 앞 범위의 끝보다 앞에서 시작하는 첫 범위는 `InvalidSpan { index }`. 앞 범위의 끝에서
     시작하는 범위(맞닿음)는 받는다.
  3. 표시를 차례로 보아, 뒤집혔거나 글 밖에 있거나 스칼라 경계 위에 있지 않거나 앞 표시의
     시작보다 앞에서 시작하는 첫 표시는 `InvalidMark { index }`. 표시는 비어도 되고(한 자리의
     표시), 겹치고 품어도 된다. 시작이 같은 표시도 받는다.
  4. 모든 표시의 줄 조각이 모두 `DECORATION_SPANS_MAX`개보다 많으면 `TooManySpans`.
- **줄 조각.** `new`는 표시마다 그것이 바이트를 가진 줄마다 조각 하나(`MarkSegment`)를 만든다.
  조각은 표시의 번호를 지키고, 그 줄의 줄바꿈까지 이어지는 표시면 줄바꿈의 바이트를 담는다. 줄의
  시작에서 끝나는 표시는 그 줄에 조각이 없다. 빈 표시는 그 자리의 줄에 빈 조각 하나다. 줄은
  `hbs_text`의 규칙이다: LF 뒤에서 줄이 끝나고(그래서 CRLF는 줄을 끝내고 홀로 있는 CR은 내용이다),
  빈 글이나 줄바꿈으로 끝나는 글에는 빈 끝 줄이 있다(46.5). 조각은 시작의 차례로, 시작이 같으면
  표시의 번호 차례로 놓인다. 그래서 그리는 쪽은 그리는 첫 줄의 첫 조각을 위치로 찾는다(28.3).
- `tokens()`와 `marks()`는 받은 차례 그대로다. `stale()`은 주인이 준 낡음이다.

### 28.3 비용

- 한 프레임은 그리는 줄의 토큰 범위와 표시 조각만 본다. 찾기 일치의 규칙과 같다(46.12의
  `partition_point`): 토큰 범위는 차례대로 있고 겹치지 않으므로 받은 그대로, 표시는 줄 조각이
  있으므로 시작 위치로 자른다. 위에서 시작해 보이는 영역보다 긴 표시도 그리는 줄마다 조각 하나만
  본다(PF-2).
- `frame().decorations.visited`가 그 프레임에서 본 범위와 조각의 수를 기록한다. 시험은 50 000개의
  범위에서 그것이 그린 줄 수의 상수 배 안에 있는지 본다(28.14).
- `set_decorations`와 그리기에서는 글의 크기에 비례하는 일을 하지 않는다. 배열을 다시 만들지
  않는다.
- **편집 뒤에 찾는 길**(S2-G1). 프레임은 그리는 줄의 바이트 범위를 기억한 편집(28.5)을 거슬러
  장식을 만든 글의 좌표로 바꾼다. 결과는 편집이 닿지 않은 조각들이다. 조각마다 토큰 범위와 표시
  조각을 위치로 찾고, 찾은 것을 다시 앞으로 옮긴다. 그래서 그리는 영역 안의 큰 지우기가 지운
  범위의 장식은 보지 않는다. 앞으로 옮기는 일은 장식 하나마다 기억한 편집의 수
  (`DECORATION_PENDING_EDITS_MAX` 이하)에 비례한다.
- **조각의 줄 시작.** 표시는 겹치고 품을 수 있어서 "시작 < 위치"만으로는 같은 줄에서 더 앞에
  시작한 조각을 놓친다. 그래서 `Decorations::new`가 조각마다 그 줄의 시작을 비공개로 담고(28.1),
  그리는 쪽은 그것으로 그리는 첫 줄의 첫 조각을 찾는다. 메모리는 조각의 수에 비례한다. 글 전체의
  줄표가 아니다.
- **`render` 안의 일.** 메시지 띠(28.4)는 레이아웃에 들어가야 하므로 `render`가 캐럿 아래의 표시를
  찾는다. 그 일은 캐럿 둘레 줄의 조각 수와 기억한 편집의 수에 비례하고, 메시지를 줄로 나누는 일은
  메시지의 길이에 비례한다. 문서의 크기에 비례하는 일은 없다.

### 28.4 그리기, 메시지 띠, 낡은 표시

- **토큰.** 토큰 범위는 글을 그 종류의 색으로 칠한다. 범위 밖의 글은 `editor.foreground`다. 종류와
  색의 짝은 `ux.md` 9절의 "구문 색"이다: `Keyword`는 One 테마 `syntax`의 `keyword`, `Name`은
  `variable`, `Command`는 `function`, `Literal`은 `number`, `Text`는 `string`, `Comment`는
  `comment`다. 키트의 토큰으로는 `Keyword` → `Token::SyntaxKeyword`(`syntax.keyword`),
  `Name` → `Token::SyntaxVariable`(`syntax.variable`), `Command` → `Token::SyntaxFunction`
  (`syntax.function`), `Literal` → `Token::SyntaxNumber`(`syntax.number`), `Text` →
  `Token::SyntaxString`(`syntax.string`), `Comment` → `Token::SyntaxComment`(`syntax.comment`)다.
  값은 `ux.md` 9절의 토큰 값 표에 있고 "토큰 목록과 요소 대응"의 시험이 본다(꾸러미 S2-CGa2).
  `syntax.variable`은 두 테마에서 `editor.foreground`와 값이 같아서 `Name`은 범위 밖의 글과 같은
  색으로 보인다(참고서 §2.2). 제어 그림 문자(46.12)는 토큰 범위 안에서도 `text.muted`다.
  `frame().tokens`는 그린 줄에 닿는 토큰 범위와 칠한 토큰이다. 범위는 줄로 자르지 않고 28.5로 옮긴
  그대로 적는다.
- **표시.** 표시는 그 범위에 밑줄이다. 밑줄의 색은 모양과 같은 이름의 상태 토큰(`error`, `warning`,
  `info`, `hint`)이고 `Unresolved`는 `error` 색이다(`ux.md` 9절의 토큰 대응). 밑줄은 곧은 선이고 두께 2 DIP이며 행의 맨 아래에
  긋는다 [출발점]. 줄바꿈까지 이어지는 조각은 줄 끝에 빈칸 하나의 폭을 더하고, 빈 표시는 그 자리에
  빈칸 하나 폭의 밑줄이다 [출발점]. `frame().marks`는 칠한 밑줄마다 하나다. 그래서 밑줄이 보이는
  영역과 겹치지 않는 조각(보이는 영역의 아래 가장자리에 잘린 줄 같은 것)은 밑줄도 기록도 없다.
- **메시지 띠.** 색은 유일한 신호가 아니다(`ux.md` 3절). 캐럿 아래의 첫 표시(28.7의 "아래")는
  위젯 아래쪽 띠에 심각도 아이콘과 주인이 준 진단 원문을 이 차례로 표시한다. `label`은 아이콘에
  포인터를 올리면 툴팁으로 읽는다. 메시지에 줄바꿈이 있으면 줄마다 보이고 `MARK_MESSAGE_LINES_MAX`줄까지다. 더
  있으면 마지막으로 보인 줄 뒤에 `외 {n}줄`(`mark_more_lines_text`)이 붙고 `mark_message`가 두
  수(`lines_shown`, `lines_total`)를 기록한다. 그 표시 없이 메시지를 자르지 않는다. 띠보다 긴 한
  줄은 키트의 줄임 규칙(`TruncatedLabel`, 전체는 툴팁)을 따른다. 메시지 전체는 주인의 값이다.
  캐럿 아래에 표시가 없으면 띠가 없다(`mark_message: None`). 띠는 위젯 경계 안의 맨 아래 줄이고 그
  동안 글의 보이는 영역이 그만큼 줄어든다. 띠의 배치와 크기는 [출발점]이다: 바탕은
  `toolbar.background`이고 글과의 사이에 1 DIP의 `border` 선이 있다. 첫 줄은 `낡음`(낡았을 때),
  심각도 아이콘, 메시지의 첫 줄 차례이고, 메시지의 나머지 줄이 그 아래에 하나씩 놓인다.
- **빈 `label`**. 빈 라벨을 받으면 툴팁을 생략하고 아이콘과 진단 원문을 표시한다. `mark_message.label`은 주인이 준 값을 보존한다.
- **아이콘**. `Error`, `Warning`, `Unresolved`, `Hint`는 도구 줄·상태 표시줄·Problems와 같은
  `DiagnosticKind`의 아이콘과 색을 쓴다. 풀리지 않음은 붉은 물음표 원(`Icon::Unresolved`)이다.
  진단 외의 `Info` 표시는 `Icon::Info`와 `info` 색을 쓴다. 낡음은 `Icon::Refresh`,
  메뉴 항목의 `note`는 `Icon::Warning`이다.
- **낡은 표시**(OD-5). 장식이 낡았으면(주인이 `stale`로 주었거나, 28.5의 편집 뒤) 밑줄은
  `text.muted`이고, 메시지 띠는 진단 아이콘 앞에 `낡음`(`MARK_STALE_LABEL`)을 그 아이콘과 함께 단다. 그
  `낡음`은 키트의 `StatusLabel`이고 색조는 `Hint`다 [출발점]. 낡은 메시지를 지금의 진단으로 읽지
  않게 하고, 색만이 신호가 되지 않게 한다. `frame().decorations.stale`, 각 `EditorMarkFrame::stale`,
  `MarkMessageFrame::stale`이 기록한다. 토큰 색은 무엇도 주장하지 않으므로 받은 그대로 그린다.
- **보이는 영역이 0인 프레임**(S2-CG 결정 5절의 둘째). 기록은 그 프레임에 그린 것만 담는다.
  보이는 영역의 높이나 폭이 0이면 그린 줄이 없다: `rows`, `caret`, `selection`, `composition`,
  `matches`, `tokens`, `marks`가 비고 `constructed`는 0이고 `menu`와 `mark_message`는 `None`이다.
  경계(`bounds`, `gutter`, `text`, `find_bar`)와 `find_status`, `decorations`는 그 프레임의 값이다.
  그런 프레임 뒤에 `caret_bounds`는 `None`이다(그린 자리가 없다).

### 28.5 편집 뒤의 장식: 옮기는 것은 위젯이다

- 위젯은 받은 배열을 그대로 쥐고, 마지막 `set_decorations` 뒤의 편집마다 그 범위를 기억한다. 자기
  편집(받아들여진 요청, 되돌리기와 다시 하기의 답)과 `set_source(Replaced { old, new })`가 모두
  그렇다. 그릴 때 그리는 줄의 범위와 조각만 기억한 편집을 거쳐 옮긴다. 편집이 닿은 범위는 닿지
  않은 부분으로 줄이거나 그리지 않는다. 표시는 낡은 것으로 그린다. 키마다 배열을 다시 만들지
  않는다. 주인은 아무것도 옮기지 않는다(OD-5).
- 기억한 편집이 `DECORATION_PENDING_EDITS_MAX`개를 넘거나 `set_source(Reset)`이 오면 장식을
  버린다: `decorations.present`가 거짓이고, 주인의 다음 `set_decorations`까지 글은 색도 표시도 없이
  그려진다. 그동안 주인의 띠는 `낡음`이다(`hbs_view_source.md`). 정확히 상한만큼의 편집은 남는다.
- **기억의 단위는 요청 하나다**(S2-G1). 편집 하나는 바뀐 바이트의 시작, 옛 끝, 새 끝이다.
  - 호스트가 받아들인 요청은 바이트 편집이 여럿이어도(여러 줄 들여쓰기, 모두 바꾸기) 첫 편집의
    시작부터 끝 편집의 끝까지 덮는 범위 하나로 기억한다. 그 사이의 바이트도 닿은 것으로 그린다.
    상한을 바이트 편집의 수로 세면 모두 바꾸기 한 번에 장식이 버려지고, 편집마다 따로 쥐면 범위
    하나를 옮기는 일이 요청 하나의 편집 수에 비례하기 때문이다.
  - 되돌리기와 다시 하기는 답의 `HistoryReply::changed`(새 글의 바뀐 범위)와 두 글의 길이로 옛
    범위를 구한다. 바뀐 범위 밖의 글은 같기 때문이다. 범위가 뒤집혔거나 새 글 밖이거나 두 길이와
    맞지 않으면 옛 범위를 구할 수 없으므로 장식을 버린다(위와 같이 `present` 거짓).
  - `set_source(Replaced { old, new })`는 그 짝을 그대로 기억한다.
- **닿은 범위.** 범위가 편집과 겹치면 편집 앞의 바이트와 뒤의 바이트만 남는다. 범위 안의 삽입은
  범위를 닿지 않은 두 조각으로 나눈다. 자리(빈 표시)는 편집 범위의 안에 있거나 그 끝점에 있으면
  닿은 것이고 그리지 않는다. 그 자리에 넣는 삽입도 그렇다. 빈 범위를 편집의 어느 쪽으로 보낼지는
  근거가 없어서, 낡은 자리를 지금의 진단처럼 보이지 않게 그리지 않는 쪽을 택했다(S2-G1).
- 이 규칙은 [출발점]이다(`ux.md` 4.8 "낡은 표시").

### 28.6 메뉴와 키

**메뉴.**

- `set_menu(generation, Some(menu))`는 캐럿 자리 `menu.anchor`에 붙은 목록을 보인다. 검사의 차례:
  지금 세대가 아니면 검사하지 않고 `Ok(false)`, 항목이 `MENU_ITEMS_MAX`개보다 많으면
  `TooManyItems`, 항목이 없으면 `EmptyMenu`, `anchor`가 46.5의 캐럿 자리가 아니면 `MenuAnchor`.
  받으면 있던 메뉴를 바꾸고 `Ok(true)`다. 조합 중에도 받는다. `set_menu(generation, None)`은
  메뉴를 닫고 사건을 보내지 않는다. `menu()`는 보이는 메뉴를 받은 그대로 돌려준다: `anchor`도
  받은 그대로이고, 친 글자로 옮긴 자리(아래 "닫힘")는 그리기에만 쓴다(S2-G1).
- **자리.** 목록은 `anchor`의 줄 아래, 자리가 없으면 그 줄 위에 놓이고 언제나 창 안이다(창의
  가장자리로 민다). 편집기의 경계에 잘리지 않는다. 그 길은 28.13의 탐침이 확인했다:
  `deferred(anchored().attach(캐럿 경계, BottomLeft).snap_to_window())`. `render`는 이번 프레임의
  캐럿 경계를 모르므로 앞 프레임의 것에 붙이고, 이번 프레임이 그 경계를 옮겼으면 한 번 더 그린다.
- **앵커의 줄이 그려지지 않을 때**(S2-G1). 바퀴로 넘긴 동안처럼 `anchor`의 줄이 그려지지 않으면
  메뉴는 그리지 않고(`menu: None`) 닫지도 않는다. 그동안에도 표 1의 키는 메뉴로 간다. 그 줄이 다시
  그려지면 메뉴도 그려진다.
- **목록.** 가상 목록이다. 첫 항목이 활성으로 시작한다. 항목의 `detail`은 그 줄의 둘째 글이다.
  `note`가 있는 항목은 그 줄에 경고 아이콘과 그 글을 단다(예: `허용 안 됨`, `ux.md` 3절). 활성
  항목에 `help`가 있으면 그 글이 목록 옆에 보인다(설계 10장의 "완성 메뉴와 옆 도움말"). 오른쪽,
  자리가 없으면 왼쪽이고 언제나 창 안이다 [출발점]. `help`가 없으면 옆에 아무것도 없다. 팩이
  도움말을 적지 않았다는 것(`제공 안 됨`, `ux.md` 4.8)은 주인이 글로 준다. `left_out > 0`이면
  목록 끝에 고를 수 없는 줄 `더 있음`(`MENU_LEFT_OUT`, `text.muted`)이 있다. `uniform_list`라서
  그리는 줄만 만든다.
- **목록의 모양** [출발점](S2-G1. 소유자 화면 확인표에 오른다).
  - 보이는 줄은 8줄이고 더 많으면 목록이 스크롤한다. 활성 항목은 보이는 곳에 둔다. 줄 높이는 키트의
    행 높이, 폭은 키트의 메뉴 폭(16rem. 창이 더 좁으면 창 안의 폭)이다.
  - 줄의 차례: `label`(줄임과 툴팁), `detail`(`text.muted`, 메뉴 폭의 1/3까지), `note`
    (`Icon::Warning`과 그 글, `warning` 토큰).
  - 활성 줄은 키트의 `Menu`처럼 바탕이 `ghost_element.selected`, 테두리가 `border.focused`다.
  - 도움말은 목록 옆의 상자이고 폭은 메뉴 폭이며 글의 높이만큼 늘어난다.
- **키.** 메뉴가 보이는 동안 표 1의 키는 `EDITOR_KEYMAP`보다 먼저 메뉴로 간다. 그 밖의 키는 메뉴가
  없을 때처럼 동작한다. 글자를 치는 것만으로 항목을 고르지 않는다(`ux.md` 4.8). `Next`와
  `Previous`는 활성 항목을 옮기고 끝에서 돈다(키트의 `Menu`와 같다. 참고서 §12.4는 확인하지 못함)
  [출발점]. `First`와 `Last`는 처음과 끝 항목이다. `Accept`는 `MenuAccepted { generation,
  purpose, index }`를 보내고 메뉴를 닫는다. 글은 바뀌지 않았다: 주인이 `edit`로 편집한다(요청
  하나이므로 `uses` 줄과 넣는 글이 한 걸음이다). `Dismiss`는 메뉴를 닫고 `MenuDismissed`를 보낸다.
  조합 중이거나 포커스 이전을 기다리는 동안 메뉴의 키는 동작하지 않는다(46.10, `ux.md` 4).
- **포인터.** 항목을 누르면 그 항목이 활성이 되고, 두 번 누르면 `Accept`와 같다 [출발점]. 메뉴를
  누르는 것은 아래의 글에 닿지 않고 포커스를 옮기지 않는다(28.13). 메뉴 밖을 누르면 그 누르기가
  하는 일을 하고 메뉴는 닫힌다.
- **닫힘.** 친 글자가 아닌 선택의 변화(이동, 누르기, `set_selection`, 다음·이전 진단), 다른
  종류의 편집(지우기, 붙여넣기, 줄바꿈, 주인의 `edit`, 되돌리기), `set_source`, 포커스 잃음,
  `Dismiss`가 메뉴를 닫고 `MenuDismissed`를 보낸다(`ux.md` 4.8). 받아들여진 친 글자(`Typing`,
  `Composition` 요청)는 완성 메뉴를 닫지 않는다: `anchor`는 46.9의 선택 끝처럼 그 편집을 따라
  옮기고, 편집이 `anchor`를 덮으면 닫는다. 주인은 새 세대의 목록으로 `set_menu`를 다시 부르거나
  닫는다. 빠른 수정 메뉴는 친 글자에도 닫힌다(그 수정은 앞 판의 것이다) [출발점].

**언제 위젯이 묻는가**(OD-8).

- `CompletionRequested { typed: true }`: 위젯이 보낸 받아들여진 `Typing` 또는 `Composition` 요청이
  편집 하나로 스칼라 하나를 넣었고 그것이 낱말 글자(46.5: `char::is_alphanumeric` 또는 `_`)나 `.`,
  `=`, `$`일 때. `generation`은 그 편집 뒤의 세대이고 `offset`은 캐럿이다. 사건은 그 편집의
  `SelectionChanged` 뒤에 온다. 빈 선택의 `Tab`(빈칸)은 아니다. 주인의 `edit`은 종류가 같아도 묻지
  않는다. 위젯은 언어를 모르므로 이 집합은 키트의 것이고, 답할지는 주인이 정한다 [출발점].
- **조합의 확정**(S2-G1b, S2-CG 결정 12절). 확정(46.10)이 보내는 `Composition` 요청은 `Typing`과
  같은 규칙으로 묻는다. 한글은 입력기로 조합해 치므로, 이름 글자를 조합해 친 글도 저절로 묻는다.
  확정이 어느 길로 오든(입력기의 결과, `unmark_text`, 46.10의 그 밖의 길) 같다. 한 줄 안의 선택 위에서
  시작한 조합의 확정은 선택을 바꾸는 편집 하나라서 묻는다. 여러 줄의 선택 위에서 시작한 조합은 앞의
  지우기(`Delete`)는 묻지 않고 뒤따르는 확정이 묻는다. 빈 확정(`Delete`), 두 스칼라 이상의 확정,
  트리거 집합 밖의 글자, 거부된 확정은 묻지 않는다.
- `CompletionRequested { typed: false }`: `ShowCompletions`(표 2의 키, `perform`).
- 조합 중인 문자열은 묻지 않는다: 조합의 단계는 요청도 `SelectionChanged`도 만들지 않는다(46.10).
  입력기가 소비한 키는 메뉴에도 키 표에도 닿지 않는다(46.10, `ux.md` 4).
- **사건의 세대**(S2-G1). `CompletionRequested`와 `QuickFixRequested`의 `generation`은 보낼 때의
  위젯 세대이고 주인은 그 값을 `set_menu`에 그대로 쓴다. `QuickFixRequested::mark`는 위젯이 쥔
  장식(마지막으로 받은 장식)의 `marks()` 번호다. `MenuAccepted::generation`은 그 메뉴를 보인
  `set_menu`의 세대다. 친 글자로 위젯의 세대가 앞으로 갔으면 그 세대로 부른 `edit`은 `Stale`로
  거절된다. 그래서 앞 판의 목록이 지금 글에 잘못 들어가지 않는다.

**표 1: 메뉴가 보일 때** (`COMPLETION_KEYMAP`, 7줄). 키는 모두 `EDITOR_KEYMAP`에도 있다. 그래서 키
보호(46.6)가 그대로 지키고, 메뉴가 없으면 그 표대로 동작한다.

| 키 | 동작 | 근거(참고서 §12.6의 줄. 출처 칸의 표시) |
|---|---|---|
| `up` | `Previous` | `editor::ContextMenuPrevious`, 문맥 `Editor && (showing_code_actions \|\| showing_completions)` [키맵] |
| `down` | `Next` | `editor::ContextMenuNext`, 같은 문맥 [키맵] |
| `pageup` | `First` | `editor::ContextMenuFirst`, 같은 문맥 [키맵] |
| `pagedown` | `Last` | `editor::ContextMenuLast`, 같은 문맥 [키맵] |
| `enter` | `Accept` | `editor::ConfirmCompletion`, 문맥 `Editor && showing_completions` [키맵]. 빠른 수정 메뉴의 `enter`는 §13.7의 `editor::ConfirmCodeAction`(문맥 `Editor && showing_code_actions`)과 같다 |
| `tab` | `Accept` | "제안 받기(그 글은 동작 이름을 적지 않는다)", 문맥 확인하지 못함 [사이트 표기]. 키맵의 `tab` 줄은 `editor::ComposeCompletion`이고 그 일은 확인하지 못했다(§12.5) |
| `escape` | `Dismiss` | 우리가 정함. §12.6의 "완성 메뉴 닫기"와 §13.5의 메뉴 닫기는 키를 확인하지 못했다(결정 6절) |

**표 2: 글에 포커스가 있을 때, 메뉴와 상관없이** (`LANGUAGE_KEYMAP`, 4줄). `EDITOR_KEYMAP`과
`FIND_BAR_KEYMAP`과 셸의 고정 키(`ux.md` 7.1)에 없는 키다. `install_text_input_keymap`이 이 키에도
`HbsEditor` 문맥의 `NoAction`을 더한다(46.6. 계약 변경 KEY-C 3 뒤에는 등록된 편집기 묶음마다의 `NoAction`이다). 그래서 글에 포커스가 있는 동안 앱 바인딩이 가져가지
못한다.

| 키 | 동작 | 근거 |
|---|---|---|
| `ctrl-space` | `ShowCompletions` | §12.6 `editor::ShowCompletions`, 문맥 확인하지 못함 [OS 없음] |
| `ctrl-.` | `ShowQuickFixes` | §13.7 `editor::ToggleCodeActions`, 문맥 확인하지 못함 [OS 없음] |
| `f8` | `NextDiagnostic` | 우리가 정함. §13.7의 `editor::GoToDiagnostic`은 키를 확인하지 못했다(결정 6절) |
| `shift-f8` | `PreviousDiagnostic` | 우리가 정함. §13.7의 `editor::GoToPreviousDiagnostic`도 같다 |

- 근거의 시험 둘이 두 표를 지킨다(46.1의 키 표와 같은 규칙): 제품 상수와 손으로 쓴 사본이 같은가,
  Zed를 근거로 댄 줄이 참고서 §12.6이나 §13.7의 표에 그 키, 동작, 문맥, 출처 표시로 있는가. 우리가
  정한 줄은 그 동작의 참고서 줄이 키를 "확인하지 못함"으로 적었는지 본다. 키를 바꾸는 것은 이 문서,
  상수, 사본을 함께 고치는 계약 변경이다.
- [OS 없음]과 [사이트 표기]의 키가 Windows 키맵의 키와 같은지는 확인하지 못했다(참고서 §12.1).
  소유자 화면 확인표에 오른다.

### 28.7 진단 동작

- **"캐럿 아래".** 표시의 범위가 캐럿을 품는다: `range.start <= caret <= range.end`(닫힌 구간,
  46.9의 "안"과 같다). 빈 표시는 그 자리에 캐럿이 있을 때 아래에 있다. 여럿이면 번호가 가장 작은
  것이 첫 표시다.
- `NextDiagnostic`은 캐럿을 캐럿보다 뒤에서 시작하는 첫 표시의 시작으로, 없으면 첫 표시의 시작으로
  옮긴다(끝에서 돈다). `PreviousDiagnostic`은 캐럿보다 앞에서 시작하는 마지막 표시의 시작으로, 없으면
  마지막 표시의 시작으로 옮긴다. 시작이 같은 표시는 한 자리다. 표시가 없으면(또는 장식이 없으면)
  아무 일도 없다. 옮긴 캐럿은 드러나고 선택은 접힌다. 표시의 시작이 캐럿 자리가 아니면 그 앞의
  가장 가까운 자리로 당긴다(46.7의 `Undo`와 같은 방어). 28.5로 옮긴 위치를 쓴다.
- `ShowQuickFixes`는 캐럿 아래에서 `has_fix`가 참인 첫 표시로 `QuickFixRequested { generation, mark
  }`를 보낸다(`mark`는 `Decorations::marks`의 번호). 그런 표시가 없으면 키로는
  `Rejected(NoFixUnderCaret)`, `perform`으로는 `Err(NoFixUnderCaret)`다(46.9의 "키가 `Rejected`로
  알리는 그 밖의 거부를 `perform`은 `Err`로 돌려준다").
- `ShowCompletions`는 `CompletionRequested { generation, offset: 캐럿, typed: false }`를 보낸다.
- 네 동작은 표 2의 키와 `perform`으로 한다. 팔레트의 명령(`편집기: 완성 보이기` 같은 것)은 조립이
  `perform`으로 잇는다(`ux.md` 4.8).

### 28.8 거부와 오류의 갈래

| 갈래 | 어디서 | 뜻 |
|---|---|---|
| `InvalidSpan { index }` | `Decorations::new` | 28.2의 2 |
| `InvalidMark { index }` | `Decorations::new` | 28.2의 3 |
| `TooManySpans` | `Decorations::new` | 28.2의 1과 4 |
| `TooManyItems`, `EmptyMenu`, `MenuAnchor` | `set_menu` | 28.6 |
| `NoFixUnderCaret` | `ShowQuickFixes` | 28.7 |

46.3의 "`Err`와 `Rejected`"는 그대로다: `Err`를 돌려주는 호출(`set_decorations`, `set_menu`,
`perform`)은 아무것도 바꾸지 않고 `Rejected`를 보내지 않는다. 늦은 세대의 `set_decorations`와
`set_menu`는 오류가 아니라 `Ok(false)`다.

### 28.9 옵션

- `set_options(options)`는 `new`에 준 옵션(들여쓰기 폭, 주석 글머리, 줄바꿈이 없는 글의 줄바꿈)을
  다음 동작부터 바꾼다. 글을 바꾸지 않고, 캐럿, 스크롤, 조합, 친 글자의 묶음(`continues`)을
  지킨다. 사건이 없다. 원문 뷰는 첫 분석이 오면 그 문서의 들여쓰기 단위로 부른다(`ux.md` 4.8
  "들여쓰기 폭").

### 28.10 줄 옮기기의 행

- `MoveLines` 요청은 바이트 편집과 함께 `line_move: Some(LineMove { rows, by })`를 싣는다. `rows`는
  편집하기 전의 닿은 줄(46.5)이고 `by`는 위로 `-1`, 아래로 `+1`이다. 이웃 줄은 반대로 한 줄 간다.
  다른 요청은 모두 `None`이다(OD-9 a).
- 주인은 이것으로 줄의 식별을 지키는 호출(계약 13의 줄 옮기기, `Documents::move_lines`)을 할 수
  있다. 바꿔 넣을 글에서 줄을 읽어 내지 않아도 된다. 같은 줄이 둘 있으면 그 글로는 어느 줄이
  옮겼는지 모른다(AGENTS 2.1). 주인은 이 필드를 무시하고 바이트 편집을 적용해도 된다. 바이트는
  같다.
- 줄 번호가 `u32`에 들지 않는 글(40억 줄 넘음)에서 줄 옮기기는 요청을 만들지 않는다.
- 꾸러미 S2-CGa 행 1이 본문을 썼다: 요청에 다른 값을 실으면 계약 46의 줄 옮기기 사례(`editor_cases()`)가
  그 요청과 맞지 않기 때문이다(28.17의 읽기 2).

### 28.11 탭 막대: 이미 고른 탭을 다시 누름

- 고른 탭을 포인터로 다시 누르면 `TabSelected { cause: Pointer, changed: false }`를 보낸다
  (S1-CG 결정 12절의 1). 셸은 그것으로 그 문서의 뷰에 포커스를 준다(`hbs_shell.md`, 계약 48).
- 그 밖의 사건은 모두 선택이 바뀐 것이고 `changed: true`다. 키보드, 넘김, `select`는 지금처럼 바뀔
  때만 보낸다. 다시 누름의 본문은 꾸러미 S2-G1이 썼다.
- 이 필드 때문에 고친 1단계의 자리는 계획 G-13이 적은 여섯이다(셸의 두 구조 분해, 키트 시험의
  구조 리터럴 넷).

### 28.12 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 위젯은 장식과 메뉴를 스스로 만들지 않고, 받은 세대에만 그린다. 앞 세대의 표시는 낡은 것으로
  그리거나 그리지 않고, 지금의 진단으로 보이지 않는다(`overview.md` I3).
- 한 프레임의 장식 일은 그리는 줄에 비례한다(`visited`). 메뉴는 가상 목록이다.
- 색만으로 구분하지 않는다: 표시는 띠의 아이콘과 낱말, 낡음은 `낡음`, 메뉴의 `note`는 아이콘과 글.
- 메뉴는 포커스를 가져가지 않는다. 키는 글에 포커스가 있을 때만 메뉴로 간다.
- `MoveLines` 요청에만 `line_move`가 있다.

**호출자의 의무.**

- `Decorations::new`를 그 장식을 만든 글로, 백그라운드에서 부른다. 그 장식은 그 글을 가진 세대에
  준다. 세대가 지났으면 다시 만든다(`Ok(false)`).
- 심각도와 모양, 낱말(`ux.md` 3절의 진단 축과 `풀리지 않음`)을 짝짓는 것, 토큰 부류와 종류를
  짝짓는 것은 주인의 표다.
- `CompletionRequested`에 그 세대의 목록이나 닫기로 답하고, `MenuAccepted`는 `edit`로 이룬다.
  `QuickFixRequested`도 같다. 늦은 목록은 버린다.
- 46.13의 의무(앱 바인딩을 모두 문맥과 함께 등록하고 키트의 보호를 마지막에 한 번 설치함)는
  그대로다. 표 2의 넷은 그 보호에 들어 있다.

**호출자가 가정하면 안 되는 것:** 위젯이 메뉴 항목을 거르거나 정렬한다. 표시의 `message`나
`label`을 뜻으로 검사한다. 장식이 `Reset`이나 상한보다 많은 편집 뒤에도 남는다. `MenuAccepted`가
글을 바꿨다. `CompletionRequested`가 오면 언제나 답해야 한다(답하지 않으면 메뉴가 없다). 위젯이
낡음을 판정한다(주인이 `stale`로 주거나 위젯의 편집 뒤일 뿐이다). `TokenKind`가 언어의 부류다.

### 28.13 확인할 것 4와 7 (꾸러미 S2-CGa 행 1의 탐침)

**확인할 것 4: 완성 메뉴를 편집기 요소 안에 둘 수 있는가. 답: 그렇다.** 시험
`tests/surface/contract28.rs`의 `probe_*` 넷이 편집기 뿌리와 같이 자식을 자르는(`overflow_hidden`)
상자 안에 편집기를 두고, 그 상자의 자식으로 `deferred(anchored().attach(캐럿, BottomLeft))` 안의
`uniform_list`를 캐럿 자리(`caret_bounds`)에 붙였다. 키트의 `Menu`가 떠 있는 목록에 쓰는 길이다.

- 목록은 캐럿 줄 바로 아래에 놓이고, 자르는 상자 밖으로 이어지며, 창의 content mask 아래에서
  그려진다(`deferred`는 부모의 자르기를 따르지 않는다).
- 아래에 자리가 없으면 캐럿 줄 바로 위로 간다(`attach`의 뒤집기). 창의 오른쪽 끝에서는 창 안으로
  밀린다(`snap_to_window`).
- 200개 항목에서 프레임마다 만드는 항목은 보이는 줄과 목록의 재기용 줄뿐이다.
- 글 위에 놓인 항목을 누르면 그 항목이 받고(`occlude`), 아래 글의 캐럿은 움직이지 않으며, 포커스는
  편집기 글에 남는다.

그래서 메뉴가 쓰는 키트 파일은 `src/editor/completion.rs`, `src/editor/element.rs`,
`src/editor/mod.rs`이고, gpui의 `deferred`, `anchored`, `uniform_list`, `canvas`와 키트의
`StatusLabel`, `Icon`, `UiMetrics`를 읽기만 한다. `src/editor/**` 밖에서 바꿔야 하는 파일은 없다
(`modal.rs`, `list.rs`, `scrollbar.rs`, `lib.rs` 그대로). 메시지 띠와 아이콘(28.4)도 같다. 꾸러미
S2-G1이 본문을 쓰며 같은 폴더에 `held.rs`(쥔 장식과 기억한 편집), `menu_view.rs`(메뉴),
`strip.rs`(메시지 띠)를 더했다. `src/` 가운데 `src/editor/**` 밖에서 고친 파일은
`tabs.rs`(28.11)뿐이다.

**확인할 것 7: 트리에 50 000행.** 행 1의 탐침은 탐색 화면 모양의 행 50 000개(폴더 50개, 그 아래 폴더
9개씩, 그 아래 파일 110개씩, 경로 모양의 식별)로 묶음 표면의 `set_rows` 한 번(모든 행의 검사와 바꾼
행의 버림 포함)을 7번 재었고, test 프로필에서 22.4~27.3 ms였다(꾸러미 S2-CGa의 보고, 행 1). 주도
세션이 그것으로 OD-46을 (b)로 정했다(S2-CG 결정 8절). 그래서 꾸러미 S2-CGa2가 트리를 행의 원천으로
바꾸었고(46.18), 같은 행으로 같은 방식의 탐침을 다시 썼다:
`probe_tree_source_of_50_000_rows_asks_for_the_painted_rows_and_reports_the_time_of_a_new_source`.
시험은 시간을 판정하지 않는다. 묻는 행의 수, 선택이 식별로 남음을 본다.

- 원천 둘(같은 행, 따로 만든 것)을 번갈아 7번 준다. 가운데 행을 고른 채라 `set_source`마다 그 식별을
  따라간다. 주인이 앞 원천의 손잡이를 쥐고 있어 호출 안에서 풀리는 행은 없다. 그 뒤 프레임 하나가
  묻는 행을 센다. 이어서 시험이 손잡이를 놓아 트리가 앞 원천의 마지막 손잡이를 쥔 채 새 원천을 7번
  준다(호출 안에서 앞 원천의 5만 행이 풀린다).
- 시간은 호출 하나만(`set_source` 앞뒤, 갱신 안에서) 잰다. 행 1처럼 갱신 전체(`harness.update`)를
  재면, gpui 시험 플랫폼은 알린 갱신이 끝날 때 창을 그리므로 그 프레임도 든다. 행 1의 22.4~27.3 ms에도
  그 프레임이 들어 있었다(이 꾸러미가 찾은 것. 아래 표의 둘째 줄이 그 프레임의 몫이다).

시험 하나만 `--test-threads 1`로 두 번 돌렸다. 빌드는 test 프로필(`opt-level` 0)이고, 이 worktree의
다른 빌드는 없었으며 다른 worktree의 빌드는 통제하지 않았다. 값은 1회째 / 2회째다.

| 잰 것 | 최소 | 중앙 | 최대 |
|---|---|---|---|
| `set_source` 호출 하나, 주인이 앞 원천을 쥠 | 6 / 6 µs | 6 / 6 µs | 7 / 7 µs |
| 같은 것을 갱신 전체로(호출과 그 뒤에 그리는 프레임 하나) | 3.42 / 3.45 ms | 3.47 / 3.49 ms | 3.53 / 3.55 ms |
| `set_source` 호출 하나, 트리가 앞 원천의 마지막 손잡이를 쥠(5만 행을 풂) | 2.54 / 2.58 ms | 2.79 / 2.81 ms | 4.63 / 4.90 ms |

- 프레임 하나가 원천에 물은 행: 22(만든 행 21, 그린 행 19). 원천의 행 수와 상관없다.
- 시험 플랫폼의 값이고 Windows 창이나 최적화 빌드의 값이 아니다. 같은 시험이
  `.\tools\cargo.ps1 test -p hbs_ui --all-features --test hbs_ui '--' probe_tree --nocapture`로 잰다.
- 그래서 원천을 바꾸는 전경의 일은 행 수와 상관없고, 남는 것은 앞 원천의 메모리를 어디서 푸는가다.
  그것은 주인의 의무로 두었다(46.18의 "앞 원천의 메모리").

### 28.14 fixture, 시험 대상, 사례 목록, 견본

**fixture**(`src/fixtures/completion.rs`, 행 1이 썼다. 46.21의 규칙 그대로).

| 값 | 담은 것 |
|---|---|
| `expected_completion_keymap()` | 표 1을 줄마다 근거(`SiteEvidence`: 참고서의 표, 동작, 문맥, 출처 표시, 또는 우리가 정함과 그 동작의 참고서 줄)와 함께 |
| `expected_language_keymap()` | 표 2를 같은 꼴로 |
| `expected_contract28_strings()` | `더 있음`, `낡음`, `외 {n}줄`의 예, 상한 넷 |

**시험 대상**(`tests/hbs_ui.rs`의 모듈).

| 모듈 | 내용 | 쓰는 쪽 |
|---|---|---|
| `surface/contract28.rs` | 동작하는 것: 값 타입, `Decorations::new`(검사마다, 줄 조각, 차례, 상한, `Send`), 줄 옮기기의 행, 표 2의 키 보호, 28.13의 탐침 | 계약 28 |
| `fixture/contract28.rs` | 두 키 표의 사본 시험과 근거 시험, 문구와 상한의 사본 시험, `낡음`이 `ux.md` 3절의 신선도 낱말인가, 메뉴 키는 모두 편집기 표의 키, 표 2의 키는 편집기·찾기 막대·셸 표에 없음 | 계약 28 |
| `decorations`, `completion` | 동작 시험(아래 사례 목록) | S2-G1. `completion`의 확정한 조합 사례는 S2-G1b |
| `tabs` | 다시 누름의 시험 | S2-G1 |
| `editor/ime.rs` | 1단계의 조합 시험. 그 가운데 확정의 사건을 보는 시험 하나가 `SelectionChanged` 뒤의 `CompletionRequested { typed: true }`까지 본다(28.6) | S2-G1b |

**사례 목록.** S2-G1과 S2-G1b가 시험으로 썼다(계획 G-15: 바이트는 그 꾸러미가 썼다).

- 장식: 보이는 영역 위의 토큰 범위와 표시(`frame().tokens`의 토큰, `marks`의 모양), 품은 표시와
  겹친 표시, 보이는 영역 위에서 시작해 그것보다 긴 표시, 여러 줄의 표시, 빈 표시, 50 000개의
  범위에서 `visited`가 그린 줄의 상수 배 안, 늦은 세대의 `set_decorations`(`Ok(false)`, 그대로),
  삽입이 범위의 앞, 안, 뒤에 있을 때의 옮김, `Replaced` 뒤의 옮김, `Reset` 뒤와 편집 상한을 넘은
  뒤의 버림(`present` 거짓, 색 없음), 주어진 낡음과 편집 뒤의 낡음(밑줄 토큰, 띠의 `낡음`),
  메시지 띠(캐럿 아래의 첫 표시, `label`, 줄이 `MARK_MESSAGE_LINES_MAX`보다 많은 메시지와 `외
  {n}줄`, 캐럿 아래에 표시가 없으면 띠 없음), 보이는 영역이 0인 프레임(28.4).
- 옵션: `set_options` 뒤에 들여쓰기 폭과 주석 글머리가 바뀌고 캐럿, 스크롤, 조합, 친 글자의
  묶음이 그대로다.
- 메뉴: 키의 차례와 기대하는 활성 번호와 사건(`Next`와 `Previous`의 돎, `First`, `Last`,
  `Accept`의 `MenuAccepted`와 닫힘, `Dismiss`의 `MenuDismissed`), 메뉴가 없을 때 같은 키가 편집기
  표대로 동작함, 조합 중에 메뉴 키가 동작하지 않음, 창 가장자리의 자리(아래, 위, 오른쪽 끝),
  `left_out`의 `더 있음` 줄(고를 수 없음), `TooManyItems`, `EmptyMenu`, `MenuAnchor`, 늦은 세대,
  `note`의 아이콘, `help`가 있을 때와 없을 때, 친 글자의 `CompletionRequested { typed: true }`(트리거
  집합의 글자마다와 그 밖의 글자, 두 글자, `Tab`, 주인의 `Typing`과 `Composition`), 확정한 조합의
  `CompletionRequested { typed: true }`(조합 중의 단계는 묻지 않음, 입력기의 결과와 `unmark_text`의
  확정, 트리거 집합 밖의 글자, 두 스칼라, 한 줄 안과 여러 줄의 선택 위, 빈 확정, 거부된 확정),
  `ShowCompletions`의 `typed: false`, 28.6의 닫힘마다 `MenuDismissed`, 친 글자에 남는 완성 메뉴와
  닫히는 빠른 수정 메뉴, 항목 누르기와 두 번 누르기.
- 진단 동작: 다음과 이전과 끝에서 돎, 시작이 같은 표시, 표시 없음, `ShowQuickFixes`의 첫 수정
  가능한 표시와 `NoFixUnderCaret`(키는 `Rejected`, `perform`은 `Err`).
- 탭 막대: 고른 탭의 다시 누름이 `changed: false`, 다른 탭의 누름과 키와 넘김과 `select`는
  `changed: true`.

**견본.** 계약 28의 쪽 둘이 46.21의 여섯 뒤에 있다: `장식`(`examples/gallery/decorations.rs`.
네 모양의 표시를 단 색칠한 글과 낡음 켜고 끄기)과 `완성 메뉴`(`completion.rs`. 지어낸 항목의
메뉴). 행 0이 자리를 만들었고 S2-G1이 본문을 썼다. `main.rs`의 시험이 모든 쪽을 글꼴 셋과 두
테마에서 그린다. 뒤에 바뀜(꾸러미 FU-GA, main `2dbda47`): 그 뒤에 아홉째 쪽 `토글`(`toggle.rs`)이 있다. 키트의
`Toggle`(「꾸러미 AIC-TGL: 토글」) 넷을 그린다: 켤 수 있는 꺼짐과 켜짐, 꺼진(쓸 수 없는) 토글을 두 상태로 하나씩.
곁에 꺼 둔 이유의 줄과 마지막으로 받은 청의 줄이 있고, 상태는 쪽이 지닌다. 두 테마는 다른 쪽처럼 툴바의
`light`와 `dark`다. 쪽의 시험은 그 파일의 `the_toggles_draw_the_states_the_page_keeps_in_both_themes`와
`an_enabled_toggle_asks_the_page_and_a_disabled_one_asks_nothing`이다.

### 28.15 Zed의 본보기와 차이

- **따르는 것.** 메뉴 안의 이동과 받기의 키(참고서 §12.6의 [키맵] 다섯 줄), `tab`으로 받기(§12.5의
  글), 완성과 코드 동작을 부르는 키(§12.6, §13.7. [OS 없음]), 밑줄로 보이는 진단(§13.2), 옆의
  설명(§12.4), 진단 사이를 오가는 동작(§13.3).
- **다르게 하는 것.** 캐럿 아래 진단의 메시지는 포인터 툴팁이 아니라 위젯 아래의 띠에 글로
  보인다(키보드로 닿고 색만이 신호가 아니다. OD-6. Zed는 포인터의 툴팁과 키의 떠 있는 창,
  §13.3). 메뉴의 `pageup`과 `pagedown`은 Zed의 키맵처럼 처음과 끝 항목으로 간다. 줄 끝의 진단
  글(§13.4, Zed에서도 기본으로 꺼짐)과 스크롤바의 진단 표시(§13.2)는 없다. 코드 동작은 진단의
  빠른 수정만이다(§13.5의 리팩터링과 작업은 없다). 편집 예측(§12.2, §12.5)은 없다.
- **우리가 정한 것.** 키 셋(`escape`, `f8`, `shift-f8`), 트리거 집합, 메뉴의 돎, 띠의 배치,
  아이콘, 낡은 표시, 편집 뒤의 옮김과 버림, 빠른 수정 메뉴가 친 글자에 닫힘. 모두 [출발점]이고
  `ux.md` 4.8과 소유자 화면 확인표 1차에 있다. 그 차이는 `ux.md` 4.1이 적는다(28.17의 요청 3).

### 28.17 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 1이 정했다).

1. `MenuAction`의 `PageDown`, `PageUp`은 `Last`, `First`다. 참고서 §12.6이 `pageup`과 `pagedown`을
   `editor::ContextMenuFirst`, `editor::ContextMenuLast`에 묶는다. 한 쪽 넘김을 근거로 댈 줄이 없다.
2. 표시의 오류를 토큰 범위와 나누었다: `InvalidMark { index }`. 계획은 `InvalidSpan { index }` 하나라
   번호가 어느 목록의 것인지 알 수 없었다.
3. 줄 조각의 수도 `DECORATION_SPANS_MAX`로 묶는다(`TooManySpans`). 표시마다 문서의 모든 줄에 걸칠
   수 있어 조각의 수는 표시의 수로 묶이지 않는다.
4. 오류 갈래 둘을 더했다: `EmptyMenu`(항목 없는 메뉴), `NoFixUnderCaret`(계획의 "이유와 함께
   `Rejected`"의 이유).
5. `LANGUAGE_KEYMAP`: 네 동작의 키를 둘 상수가 계획에 없었다. `EDITOR_KEYMAP`(56줄)에 더하면 계약
   46의 사본 시험과 46.6의 표가 바뀌므로 표를 따로 두었다.
6. `Decorations`의 접근자 넷(`tokens`, `marks`, `segments`, `stale`)과 `MarkSegment`: 계약 시험이
   줄 조각을 보려면 필요하다. `TokenKind::ALL`, `MarkStyle::ALL`.
7. 프레임 타입의 모양: `EditorMarkFrame::bounds`, `MarkMessageFrame::mark`, `EditorMenuFrame::purpose`,
   `EditorMenuRowFrame`(번호, 경계, `note`).
8. 고정 문구 셋(`MENU_LEFT_OUT`, `MARK_STALE_LABEL`, `mark_more_lines_text`)을 상수로 두고 사본
   시험에 넣었다.

**읽기**(주도 세션이 받아들이거나 고친다).

1. 트리거 집합의 "이름 글자"를 키트의 낱말 글자(46.5)로 읽었다. 위젯은 언어를 모른다.
2. 줄 옮기기의 행은 행 1이 본문까지 썼다. 계약 46의 `editor_cases()`는 요청 전체를 견주는데 wave
   꾸러미는 fixture를 고칠 수 없어서, 행이 `None`인 자리로 두면 S2-G1이 그 사례를 깨지 않고는
   채울 수 없었다. 그래서 fixture의 줄 옮기기 사례 열여섯 가운데 요청이 있는 열둘에 행을 적었다
   (`mv`). 계획 G-13은 그 사례 줄을 적지 않았다.
3. 견본 `examples/gallery/editor.rs`의 사건 `match`에 새 사건 넷의 갈래를 더했다. 그 쪽은 메뉴와
   장식이 없다. 계획 G-13이 적지 않은 자리다.
4. 보이는 영역이 0인 프레임의 기록(결정 5절의 둘째)은 28.4의 문장으로 정했다.

**주도 세션에 묻는 것.**

1. **구문 색의 값.** `ux.md` 9절의 값 표에 여섯 `syntax` 값이 없고 참고서 §2.2에도 없다(`ux.md`
   10). `theme.rs`의 시험이 그 표의 모든 행과 `Token`의 수를 견주므로 키트의 토큰 여섯과 표의 행은
   같은 커밋에 들어와야 한다. 행 1은 `ux.md`를 고칠 수 없어 `Token`을 넓히지 않았다. 값(참고서
   §2.2에 먼저)과, `ux.md` 9절과 `theme.rs`를 한 커밋에서 고칠 꾸러미가 필요하다. 그 전에는
   S2-G1이 토큰 색을 칠할 수 없다. **답**(S2-CG 결정 8절): 꾸러미 S2-CGa2가 그 한 커밋을 했다.
   토큰 여섯과 그 짝은 28.4에 있다.
2. **아이콘과 낱말의 기록.** 28.4의 아이콘(낡음 `Icon::Refresh`, `Hint` `Icon::Info`)을 `ux.md`
   3절에 적는 일.
3. **`ux.md`의 차이 표.** 28.15의 다르게 하는 것과 28.6의 [출발점]을 `ux.md` 4.1과 4.8에 적는 일.

### 28.18 문맥 메뉴 (꾸러미 FX-AUTH, 판정 97, FR-UXA-53)

28.6의 메뉴를 그대로 써서 원문의 문맥 메뉴를 연다. 위젯은 무엇을 담을지 모른다: 항목과 그 일은
주인(`hbs_view_source.md` 「원문의 문맥 메뉴」)의 것이다. 위젯이 더한 것은 여는 길, 고를 수 없는 항목,
클립보드 항목 넷이다(`src/editor/context_menu.rs`).

```rust
pub const CONTEXT_MENU_KEYMAP: [(&str, EditorAction); 2];   // shift-f10, menu → OpenContextMenu
pub const CONTEXT_CUT: UiPhrase;          // "Cut" / "잘라내기"
pub const CONTEXT_COPY: UiPhrase;         // "Copy" / "복사"
pub const CONTEXT_PASTE: UiPhrase;        // "Paste" / "붙여넣기"
pub const CONTEXT_SELECT_ALL: UiPhrase;   // "Select all" / "모두 선택"
pub const CONTEXT_NO_SELECTION: UiPhrase;       // "No selection" / "선택 없음"
pub const CONTEXT_NO_CLIPBOARD_TEXT: UiPhrase;  // "No text on the clipboard" / "클립보드에 글 없음"
pub const CONTEXT_CLIPBOARD_ACTIONS: [EditorAction; 4];   // Cut, Copy, Paste, SelectAll
pub struct ContextItem { pub label: SharedString, pub detail: Option<SharedString>,
    pub unavailable: Option<SharedString> }
// EditorAction에 OpenContextMenu. MenuPurpose에 Context.
// LineMenuRequest(오른쪽 단추의 사건, 필드는 그대로)를 키로도 보낸다. EditorMenuRowFrame에 `pub available: bool`.
impl DocumentEditor {
    pub fn clipboard_items(&self, cx: &App) -> Vec<ContextItem>;
    pub fn show_context_menu(&mut self, generation: u64, anchor: usize, items: Vec<ContextItem>,
        cx: &mut Context<Self>) -> Result<bool, EditorError>;
}
```

- **여는 길.** 글 위의 오른쪽 단추와, 글에 포커스가 있을 때의 `shift-f10`과 메뉴 키(gpui가 Windows의
  `VK_APPS`를 `menu`로 부른다)가 `LineMenuRequest { generation, offset }`을 보낸다. 두 키는
  `CONTEXT_MENU_KEYMAP`이고 편집기·찾기 막대·셸의 어느 표에도 없는 키다. 키로 연 요청의 `offset`은
  캐럿이고 캐럿을 드러낸다. 오른쪽 단추는 누른 자리가 비지 않은 선택 안이면 선택을 두고(그 잘라내기와
  복사를 고를 수 있다), 아니면 캐럿을 그 자리로 옮긴 뒤 글에 포커스를 주고 그 자리로 묻는다.
  참고서 §8은 문맥 메뉴(`editor::OpenContextMenu`)의 묶음을 싣지 않았다(1382행). 두 키는 판정
  97의 것이다. 이 글이나 다른 칸이 조합하는 동안에는 아무 일도 없다.
- **보이기.** `show_context_menu`는 `set_menu`(28.6)와 같은 검사(세대, `TooManyItems`, `EmptyMenu`,
  `MenuAnchor`)를 하고 목적 `Context`의 메뉴를 보인다. 메뉴는 포커스를 가져가지 않으므로 `escape`로
  닫히면 포커스는 원문에 그대로 있다. 목록, 자리, 닫힘은 28.6 그대로다.
- **고를 수 없는 항목.** `unavailable: Some(이유)`인 항목은 숨기지 않는다. 줄은 `text.disabled`이고
  `note` 자리에 `Icon::Info`와 `쓸 수 없음(이유)`(`Unavailable (reason)`)를 `text.muted`로 단다.
  처음 활성 항목은 고를 수 있는 첫 항목이고 `Next`, `Previous`, `First`, `Last`는 고를 수 없는 항목을
  건너뛴다. 고를 수 있는 항목이 없으면 활성 항목이 그대로이고 `frame().menu.active`는 `None`이다.
  고를 수 없는 항목의 `Accept`와 누르기는 아무 일도 하지 않고 메뉴는 남는다.
  `EditorMenuRowFrame::available`이 그것을 기록한다.
- **누르기.** 문맥 메뉴에서는 고를 수 있는 항목을 한 번 누르면 받는다(28.6의 두 번 누르기는
  완성 메뉴의 것이다) [출발점].
- **클립보드 항목.** `clipboard_items`는 창의 언어로 잘라내기, 복사, 붙여넣기, 모두 선택을 이
  차례로 준다. `detail`은 그 동작의 키(`Ctrl+X`)다: 계약 변경 KEY-C 3(KEY-G3) 뒤에는 조립이 등록된
  표에서 준 글자(`set_shown_editor_keys`)이고, 받지 못했으면 없다. 빈 선택의 잘라내기와
  복사는 `선택 없음`(46.7: 아무 일도 하지 않는다), 클립보드에 글이 없을 때의 붙여넣기는
  `클립보드에 글 없음`으로 고를 수 없다. 받은 항목은 주인이 `perform(CONTEXT_CLIPBOARD_ACTIONS[i])`로
  한다. 키와 같은 일이고 되돌리기 한 걸음이다. 클립보드에 글이 있는지는 키트가 아는 값이다: 창이
  다시 활성이 된 뒤 처음 물을 때 한 번 읽는다(아래 「꾸러미 BB3-FIX-UI」의 클립보드의 앎).

## 4단계 모달 내용 (46.19 확장)

`Modal::with_content(Entity<V>)`는 등록자가 이미 준비한 뷰를 설명과 답 사이에 그린다. 처음 포커스와 Escape의 답은 여전히 ModalSpec이 정한다. 벤치 연결 확인에서 내용 뷰는 배선과 채널 상태를 표시하고 확인 단추는 모달에 있다. 장비별 승인을 입력하는 무장·허가 폼은 셸의 open_dialog로 열며 폼이 확인과 취소를 소유한다. 처음 초점은 취소다.

## 5단계 · 디버그 gutter와 모니터 띠

중단점·옮겨짐·위치 잃음·현재 위치는 각각 ●·◈·○·▶ 모양과 테마 토큰을 갖는다. 약한 대비에서도 모양을 구분한다. 띠는 최대 4096개 표본의 공유 스냅샷이다. 값 없음은 끊김으로 표시하고 양쪽을 잇지 않는다. 비유한 실수는 오류다.

뒤에 바뀜(꾸러미 UXR-T1): 위치 잃음 `Unresolved`의 모양은 `?`이고 `○`는 꺼 둔 중단점 `Off`의 모양이다(끝의 절). 여백 표시는 일곱이다.

뒤에 바뀜: 여백 표시 `GutterMark`는 여섯이다. `Pending`(`…`)과 `Unavailable`(`×`)이 더 있고, 둘의 토큰은 `Unresolved`와 같은 `Token::Hint`다. 원문 뷰(`hbs_view_source`의 `src/gutter.rs`)와 실행 패널(`hbs_view_run`의 `src/breakpoints.rs`)이 작업 공간의 `BreakpointTarget::Pending`을 `Pending`에, `BreakpointTarget::Cleanup`과 `BreakpointTarget::Unavailable`을 `Unavailable`에 놓는다. 여섯 모양이 서로 다른 것은 `src/debug_display.rs`의 단위 시험이 본다(main `26af609`).

### 표시한 글의 프레임 기록

TextFrame은 뷰가 그리는 상태 글을 받아 같은 문자열을 표시 요소와 paint 기록에 쓴다. 뷰가 새 프레임을 만들면 기록도 새로 시작하며, 칠할 면적이 있는 요소만 기록한다. 대화의 사용량과 검토의 선택한 조각 메모를 머리 없는 창에서 대조한다.

Picker::activate_index는 현재 목록 안의 활성 가능한 행을 강조한다. 번역 뒤에도 같은 항목이 남으면 부모가 그 위치를 보존한다.

## 7단계 · 두 언어의 고정 문구와 그린 글 (S7-LANG2)

키트가 그리는 고정 문구는 모두 영어와 한국어의 짝이고, 창의 언어(`UiStyle::language`)로 고른다. 언어가 바뀌면 열린 부품(찾기 막대, 자리 문구, 열린 툴팁, 콤보 상자와 고르기 목록의 상태 줄)이 다시 열지 않아도 바뀐다(UI-14, ACC-7.5).

```rust
pub enum UiLanguage { English, Korean }  // #[default] English. + Copy, Default, Eq
impl UiLanguage {
    pub const fn labels(self) -> fn(&'static str, &'static str) -> &'static str; // 그 언어의 반을 고르는 함수
    pub fn select<T>(self, english: T, korean: T) -> T;                         // 두 값에서 그 언어의 것
    pub const fn label(self, english: &'static str, korean: &'static str) -> &'static str; // 빈 낱말은 assert! 실패
}
pub struct UiStyle { pub language: UiLanguage, pub theme: Theme, pub metrics: UiMetrics }  // Clone, Copy, Debug뿐
impl UiAppearance {
    pub fn set_language(&mut self, language: UiLanguage, cx: &mut Context<Self>); // 같은 언어면 아무것도 하지 않는다
}
// #[macro_export]: 언어로 두 형식 문자열 가운데 하나를 고르고 format!에 인자를 그대로 준다
macro_rules! ui_format { ($language:expr, $en:literal, $ko:literal $(, $arg:expr)* $(,)?) => { … } }
pub struct UiPhrase { pub english: &'static str, pub korean: &'static str }  // + Copy, Eq, Hash
impl UiPhrase {
    pub const fn new(english: &'static str, korean: &'static str) -> Self; // 빈 낱말은 컴파일 오류
    pub const fn text(self, language: UiLanguage) -> &'static str;
}
pub fn text_selector(text: &str) -> String;                       // "text:{text}"
pub fn painted_text(text: impl Into<SharedString>) -> gpui::Div;  // 글과 그 선택자를 단 요소
impl Tooltip {
    pub fn localized(english: impl Into<SharedString>, korean: impl Into<SharedString>,
                     appearance: Entity<UiAppearance>, cx: &mut Context<Self>) -> Self;
    pub fn text_in(&self, language: UiLanguage) -> &str;
}
pub const COMBOBOX_SEARCHING: UiPhrase;      // "Searching" / "찾는 중"
pub const COMBOBOX_NO_CANDIDATES: UiPhrase;  // "No candidates" / "후보 없음"
pub const MENU_EMPTY: UiPhrase;              // "No items" / "항목 없음"
```

- **창의 언어.** `UiLanguage`는 창의 표시 언어이고 `UiAppearance`가 쥔다. 그리기는 `UiStyle::language`로 읽는다. 문구는 사용자 값을 끼우기 전에 고른다: 파일 이름이나 장비의 응답이 라벨과 맞아떨어질 수 없다(`src/appearance.rs`의 문서 주석). `ui_format!`은 두 형식 문자열을 컴파일 때 검사하고, 끼우는 인자는 원래 바이트 그대로다.
- **그린 글의 선택자.** 키트가 그리는 고정 문구, 툴팁의 글, 글 단추(아이콘만 있는 단추는 빼고), 비어 있는 입력 칸의 자리 문구, 고르기 목록의 행과 이유는 `text_selector(글)`을 디버그 선택자로 단다. 창 없는 시험은 `debug_bounds`로 그 글이 마지막 프레임에 그려졌는지 읽는다. 상태 표(`StatusLabel`)는 지금처럼 `status:{아이콘}:{글}`이다. 탭은 `tab:{라벨}`, 탭의 닫기 표시는 `tab-close:{라벨}`을 단다.
- **오류 글.** 키트의 오류(`InputError`, `EditorError`, `ModalError`, `TabItemError`, `PickerError`, 표와 트리의 오류)는 `message_in(언어)`(또는 `text_in`)로 두 언어를 준다. 받는 쪽은 오류를 그대로 받아 창의 언어로 쓴다. 한국어를 고르던 이들의 `Display`(그래서 `std::error::Error`도)와 `debug_display::manual_outcome(word)`를 지웠다(S7-LANG4): 기본 언어는 없고 부르는 쪽이 `manual_outcome_in(언어, word)`처럼 창의 언어를 준다. 트리의 걸린 행이 그리는 결함의 글도 창의 언어다. 견본 창(`examples/gallery`)은 제품 화면이 아니고 자기 글이 한국어라 `PAGE_LANGUAGE`(한국어)를 이름 붙여 준다.
- `InputError::unavailable_reason_in(lang)`은 설정 입력칸이 꺼진 이유를 준다. 영어 입력 한도 등 고정 이유는 소문자로 시작하고 `UTF-16` 약어는 그대로 쓴다.
- **고정 어휘.** 키트는 `hbs_schema`를 모른다. 키트의 낱말 가운데 `ux.md` 3절에 든 것(`낡음`, `저장 안 됨`, `쓸 수 없음(이유)`의 틀)이 선언된 짝과 같은지는 `hbstudio`의 시험이 본다.

## 꾸러미 FX-UI1b (물결 2): 키트 몫

판정 96과 99의 작성 화면 지적 가운데 키트가 맡은 것이다. 시험은 `tests/tree/fx_ui1b.rs`, `tests/decorations/mod.rs`, `tests/editor/frame.rs`, 각 모듈의 단위 시험이다.

- **트리 행의 폭**(FR-UXA-22). 보조 글이 있으면 이름 칸이 먼저 폭을 갖는다: 이름은 줄지 않고 행 폭의 60%(`LABEL_SHARE`)까지 쓰고, 보조 글은 남은 폭에서 끝을 줄이며 툴팁에 전문을 둔다. 보조 글이 없으면 이름이 남은 폭을 다 쓴다. 선택자는 `tree-label-{index}`, `tree-detail-{index}`다. `row_text(row)`는 행의 글 `{이름} · {보조 글}`이다.
- **트리의 스크롤 막대**(FR-UXA-23). 위 46.18의 줄. 막대는 목록의 것과 같은 `Scrollbar`다.
- **고른 행의 복사**(FR-UXB-13의 키트 몫). 트리에서 `ctrl-c`는 고른 행의 `row_text`를 클립보드에 쓴다. 목록은 주인이 `set_copy_text(|index| …)`로 행의 글을 주면 `ctrl-c`가 그 글을 쓴다. 주지 않은 목록은 `ctrl-c`를 받지 않는다. 결과·대화·팩 상세의 행이 무엇을 복사하는지는 그 뷰의 몫이다(FX-UI2b).
- **쓸 수 없는 단추**(FR-UXA-18). `Button::unavailable(Option<SharedString>)`: `Some(이유)`면 단추를 꺼진 모양으로 그리고 툴팁을 `{라벨} · {이유}`로 한다. 누르기와 Enter는 여전히 주인을 부른다: 이유를 알리는 것은 주인이다(`ux.md` 3의 "이유와 함께 꺼 둔다"와 알림). 선택자 `{id}-unavailable:{이유}`. `disabled(true)`는 그대로 누르기를 받지 않는다. `StatusTone`은 `PartialEq`, `Eq`다.
- **키의 글**(FR-UXA-27). `key_label(keystroke) -> String`: gpui의 키 글(`ctrl-shift-f5`)을 사람의 글(`Ctrl+Shift+F5`)로 바꾼다. 수식 키와 키는 첫 글자를 대문자로(`PageDown`, `Enter`), 기능 키는 모두 대문자로(`F5`) 쓰고 `+`로 잇는다. 키 여럿의 묶음은 빈칸을 지킨다. 글을 검사하지 않는다: gpui가 모르는 키는 받은 그대로다.
- **메뉴와 고르기 목록.** `MenuEntry::disabled_in(english, korean)`은 두 언어의 이유로 끈 항목이다. `MenuEntry::is_enabled()`, `Menu::entries()`, `Picker::items()`는 시험과 조립이 읽는 자리다.
- **gutter 표시의 이동**(FR-UXA-31). 편집기가 글을 받으면(`take_source`) 중단점과 멈춘 자리의 표시를 편집만큼 옮긴다: 편집 위의 줄은 그대로, 편집 아래의 줄은 줄 수의 차이만큼 옮기고, 편집이 시작한 줄은 표시를 지키며, 편집이 지운 줄 안의 표시는 버린다. 옮김을 알 수 없는 받기(차이 없음)는 표시를 지운다. 다음 배경 계산이 정확한 표시를 다시 준다.
- **메시지 띠**(FR-UXA-32). 캐럿 아래 진단이 둘 이상이면 띠는 첫 진단을 보이고 그 아래 행 `editor-mark-others`에 `외 진단 {n}건`(`{n} more diagnostics here`)을 보인다. 그 행의 툴팁에 나머지 진단의 글이 있다. 네 줄(`MARK_MESSAGE_LINES_MAX`)을 넘는 메시지의 `외 {n}줄`에는 툴팁으로 전문이 있다. `MarkMessageFrame.others`가 나머지 수다.
- **편집기 거절의 글**(FR-UXA-34). `EditorError::Stale`은 `글이 그사이 바뀌어 아무것도 바꾸지 않음`(`The text changed before this was done; nothing changed`), `Refused`는 `문서가 이 편집을 받지 않음`(`The document did not take the edit`)다. 거절의 까닭은 받는 쪽이 붙인다(`hbs_view_source.md`의 FX-UI1b 절).

## 꾸러미 AIC-TGL: 토글

키트의 계약 변경이다(판정 「AIC-S」의 요청 3). 켜짐·꺼짐 두 상태의 토글 부품을 더한다. 설정 창의 설정 11과
벤치 뷰의 두 표시(무장 대화상자의 장비별 승인, 허가 대화상자의 워치독 예외)가 이것을 쓴다. 그 전에는 키트의
`Button`에 `☑`/`☐`를 붙였다(`hbs_view_settings.md`, `hbs_view_bench.md`). 앞 절들의 부품은 더하기만 했다:
지금 부품의 서명과 동작은 그대로이고, 트리의 원천에 주어진 함수 하나(`TreeSource::toggle`, 46.18)를
더했다.

```rust
pub struct Toggle { /* 비공개 */ }          // RenderOnce
impl Toggle {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool,
               focus: &FocusHandle, appearance: Entity<UiAppearance>) -> Self;
    pub fn disabled(self, disabled: bool) -> Self;
    pub fn on_toggle(self, callback: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self;  // 청한 상태
}
pub fn toggle_selector(on: bool, label: &str) -> String;   // "toggle:on:{label}" / "toggle:off:{label}"
```

- **상태의 주인.** 상태는 주인의 것이다. 토글은 받은 `on`을 그리고, 누르기·`Enter`·`Space`에 다른 상태(`!on`)를
  인자로 콜백을 부른다. 스스로 바꾸지 않는다. 주인은 그 상태를 쓰거나(설정 11) 뒤집고(워치독 예외) 다시
  그린다.
- **이름.** 이름(`label`)은 필수이고 두 상태에서 같다: 무엇의 상태인지다. 상태는 이름에 표시 문자로 붙이지
  않는다. 이름은 끝을 줄여 그리고 툴팁에 전문이 있다(`Button`과 같다).
- **모양** [출발점]. Zed의 설정 화면에도 토글이 있지만 모양은 공개 자료에 없다(`zed-reference.md` 2.9의 (다),
  3.2의 컨트롤 종류). 그래서 이 모양은 우리가 정했고 소유자 화면 확인표에 오른다.
  - 스위치, 그 오른쪽에 이름. 높이는 단추와 같은 2rem, 좌우 여백 `padding`, 사이 `space`. 바깥 상자(포인터가
    위에 있을 때와 포커스의 상자)의 모서리는 각지다(ADR 0046, 아래 「꾸러미 UI-CORNER: 각진 모서리」).
  - 스위치: 2rem × 1rem의 바탕(테두리 1 DIP, 안 여백 `space`) 안에 반 rem의 네모 손잡이. 바탕의 네 모서리
    반경은 0.25rem, 손잡이의 것은 0.125rem이다(ADR 0050, 아래 「꾸러미 TGL-SOFT: 조금 둥근 토글 스위치」). 새
    치수는 없다: 크기는 `button_height`, `icon_size`, `space`, `line`에서 짓고, 두 반경은 `toggle.rs`의 비공개
    상수(rem)를 `rem_pixels`로 바꾼 것이다.
  - **색만이 신호가 아니다.** 꺼짐은 손잡이가 바탕의 앞끝에 있고 속이 빈 네모(테두리만)다. 켜짐은 손잡이가
    뒤끝에 있고 속이 찬 네모다. 자리와 채움의 두 모양이 상태를 말하고, 글은 이름이다(`ux.md` 3의 "색은 유일한
    신호가 아니다").
  - 토큰(`ux.md` 9의 대응: 선택된 체크는 `border.selected`와 `text.accent`, 컨트롤은 `element.*`). 꺼짐:
    바탕 `element.background`, 테두리 `border`, 손잡이 `text.muted`. 켜짐: `element.selected`,
    `border.selected`, `text.accent`. 꺼진 토글: `element.disabled`, `border.disabled`, `text.disabled`(모양은
    그 상태 그대로). 이름은 `text`(꺼진 토글은 `text.disabled`). 바깥은 `ghost_element`의 바탕·hover·active이고,
    포커스는 `border.focused`다(처음부터 투명 테두리). 새 테마 값은 없다.
  - 움직임(애니메이션)은 없다.
- **포커스와 키.** 호출자의 handle(`focus_handle(순번, cx)`)로 Tab 차례에 든다. 꺼진 토글도 차례에 남는다
  (버튼과 같다). `Enter`와 `Space`(수식 키 없이, 반복 keydown은 한 번)가 다른 상태를 청하고 그 키를 소비한다.
  Ctrl·Alt·플랫폼·Fn·Shift가 붙은 키는 소비하지 않는다. 누르면 그 handle로 포커스가 간다.
- **꺼진 토글.** `disabled(true)`면 꺼진 모양이고 누르기와 키가 아무도 부르지 않는다. 왜 꺼졌는지는 곁의 줄이
  말한다: 주인의 몫이다(`ux.md` 3: 이유와 함께 꺼 둔다). `Button::unavailable`처럼 누르기를 주인에게 넘기는
  갈래는 없다.
- **모르는 상태.** 토글에는 두 상태뿐이다. 값을 모르는 주인은 토글을 그리지 않는다(켜짐도 꺼짐도 짐작하지
  않는다, 예: 설정 창의 `Hidden`).
- **기록.** 토글은 `RenderOnce`라 `frame()`이 없다. 그린 것은 선택자로 읽는다: 바깥에 `text:{이름}`(46.21의
  그린 글), 스위치의 바탕에 `toggle_selector(on, 이름)`, 손잡이에 `{id}-knob`, 이름에 `{id}-label`.
- **트리의 행.** 같은 스위치를 트리의 행이 그린다(46.18의 「AIC-TGL · 행의 토글」). 그 행에서 포커스와 키는
  트리의 것이고(행 하나가 Tab 자리 하나), 스위치의 누르기는 그 행의 `Activated`다.
- 근거: `ux.md` 3(색만이 신호가 아니다), 9(토큰 대응), 11(설정 11은 토글), 12(소유자 확인), 참고서 2.9와 3.2.
- 시험: `tests/toggle/mod.rs`(두 상태의 손잡이 자리와 채움과 선택자, 조금 둥근 바탕과 손잡이, 네 상태와 UI 글자
  12·16·24에서 바탕 0.25rem과 손잡이 0.125rem의 반경, Tab과 키와 누르기가 다른 상태를 청함,
  수식 키는 흘려보냄, 꺼진 토글은 Tab 자리를 지키고 아무도 부르지 않으며 모양과 꺼진 토큰을 지킴),
  `tests/tree/switches.rs`(행의 스위치, 누르기와 `Enter`의 `Activated`, 토글과 같은 반경).
- 소스: `src/toggle.rs`. gpui 원시 기능의 쓰임은 `src/button.rs`와 같다(출처 줄은 소스 머리).

## 꾸러미 UI-CORNER: 각진 모서리

키트의 모양 변경이다(소유자 지시 2026-11-28, [ADR 0046](../adr/0046-square-corners.md), `ux.md` 9절의 「간격과
모양」 [요구]). 부품의 서명과 동작, 크기, 간격, 테두리, 색은 그대로다. 지운 표면은 `UiMetrics::radius` 하나다.
뒤에 바뀜(꾸러미 TGL-SOFT, [ADR 0050](../adr/0050-rounded-toggle-switch.md)): 토글의 스위치(바탕과 손잡이)는
모서리가 조금 둥글다. 아래 「꾸러미 TGL-SOFT: 조금 둥근 토글 스위치」가 그 예외이고, 이 절의 나머지는 그대로다.

- **규칙.** 키트가 그리는 상자의 모서리는 토글의 스위치 말고 모두 각지다. 모서리는 키트 한 곳에서 정한다:
  `UiMetrics`에 반경이 없고, 스위치 말고 어떤 부품도 상자의 모서리를 둥글게 그리지 않는다. 뷰와 조립은 키트의
  부품을 쓰고, 스스로 그리는 상자(조립의 상태 표시줄 항목의 포커스 테두리 같은 것)도 둥글게 하지 않는다.
- **각지게 된 상자.** 단추(`Button`: 글, 아이콘만, 고름, 쓸 수 없음, 포커스, 포인터가 위에 있음), 상태 라벨(`StatusLabel`),
  토글의 바깥 상자와 바탕과 손잡이(트리 행의 스위치도 같은 것이다. 바탕과 손잡이는 뒤에 조금 둥글게 바뀌었다:
  꾸러미 TGL-SOFT), 툴팁, 메뉴의 목록, 콤보 상자의 목록, 모달의
  상자(`overlay_layer`)와 답, 탭의 닫기 표시, 편집기의 메뉴와 옆 도움말, 편집기 찾기 막대의 단추, 레인의 구간
  막대(`lane_track`)와 길이 칩(`length_chip`). 그 밖의 부품(입력란, 여러 줄 입력, 고르기 목록, 표, 트리, 목록,
  스크롤 막대, 분할, 포커스 영역의 테두리)은 전부터 각졌다.
- **둥근 채 남은 것.** 상자가 아니다(ADR 0046의 결정 2).

  | 무엇 | 까닭 |
  |---|---|
  | 탭 띠의 저장 안 된 표시(`tabs.rs`의 `dirty_dot`, 채운 동그라미) | 뜻이 모양에 든 점 표시다(`ux.md` 2.1.1, 3). 키트가 그리는 상자가 아닌 둥근 모양은 이것 하나다. 모서리가 둥근 상자는 토글의 스위치뿐이다(아래 「꾸러미 TGL-SOFT: 조금 둥근 토글 스위치」) |
  | 편집기 여백의 표시(`GutterMark::glyph`의 `●`, `○`, `◈`, `▶` 같은 것) | 글자다. 상자를 그리지 않는다 |
  | 아이콘(`Icon::draw`, Lucide 0.577.0) | 원본 SVG를 고치지 않고 칠한다(「아이콘 출처」). 둥근 획 끝과 그림 안의 둥근 모서리는 그림의 것이다 |

- **시험.** `tests/corners/mod.rs`: 부품마다 그 상자를 그리는 상태(포인터가 위에 있음, 포커스, 열림, 고름)에서
  그 상자의 사각형(quad)이 그려졌고, 그 프레임의 사각형은 둘 말고 모서리가 0이다. 하나는 저장 안 된 표시의
  모양(한 `padding` 너비, `icon` 토큰, 모서리마다 변의 반)이고, 그것은 둥근 채다. 다른 하나는 토글 스위치의
  바탕과 손잡이다(뒤에 바뀜, 아래 「꾸러미 TGL-SOFT: 조금 둥근 토글 스위치」). `tests/toggle/mod.rs`는 처음에
  두 상태에서 바탕과 손잡이가 각진 것을 보았고, 이제 조금 둥근 것을 본다. 조립의 시험
  (`crates/hbstudio/tests/ui_corner/mod.rs`)이 주 창 전체와 설정 창에서 같은 것을 본다.

## 꾸러미 TGL-SOFT: 조금 둥근 토글 스위치

키트의 모양 변경이다(소유자의 답 2026-11-29, [ADR 0050](../adr/0050-rounded-toggle-switch.md), `ux.md` 9절의
「간격과 모양」 [요구]). 위 「꾸러미 UI-CORNER: 각진 모서리」의 예외 하나를 정한다. 부품의 서명과 동작, 선택자,
크기, 간격, 테두리, 색은 그대로이고, 공개 표면의 바뀜은 없다.

- **규칙.** 토글의 스위치(`toggle.rs`의 `switch`. `Toggle`과 트리 행의 스위치, 46.18)는 바탕과 손잡이의
  모서리가 조금 둥글다. 바탕의 네 모서리는 0.25rem, 손잡이의 네 모서리는 0.125rem이다. rem은 UI 글꼴 크기라서
  UI 글꼴 12, 16, 24에서 바탕은 3, 4, 6 DIP이고 손잡이는 1.5, 2, 3 DIP다. 네 상태(꺼짐, 켜짐, 꺼진 토글의 꺼짐과
  켜짐)에서 같다. 상태는 「꾸러미 AIC-TGL: 토글」대로 손잡이의 자리와 채움으로 보인다.
- **각진 채인 것.** 토글 한 줄의 바깥 상자(포인터가 위에 있을 때의 바탕과 포커스 테두리), 트리 행의 상자(고름과
  표시의 바탕), 그 밖의 모든 상자(위 「꾸러미 UI-CORNER: 각진 모서리」).
- **한 곳.** 두 반경은 `toggle.rs`의 비공개 상수 `TRACK_RADIUS_REM`, `KNOB_RADIUS_REM`이고, 그것을 쓰는 것은
  `switch` 하나다. `UiMetrics`에는 반경이 없는 채다. 다른 부품, 뷰, 조립은 그 값에 닿지 않는다.
- **gpui가 그리는 것.** 고정한 gpui의 `Style::paint`는 상자의 반경을 짧은 변의 반으로 깎을 뿐이고 테두리 폭과
  견주지 않는다. 두 반경은 그 아래다(바탕은 높이 1rem의 반 0.5rem, 손잡이는 변 0.5rem의 반 0.25rem). 그래서
  사각형에는 준 반경이 그대로 실린다. 창 없는 시험(배율 2)이 본 값: UI 글꼴 16에서 바탕은 64×32 장치 픽셀에
  모서리 8, 손잡이는 16×16에 모서리 4. 바탕은 채움 하나와 테두리 띠 넷, 테두리만인 손잡이는 테두리 띠 넷으로
  그려지고, 모두 그 부분의 자리와 반경을 갖는다.
- **시험.**
  - `tests/toggle/mod.rs`: `the_switch_is_slightly_rounded_in_every_state_at_each_ui_font`(네 상태 × UI 글꼴 12,
    16, 24에서 바탕 위의 사각형마다 네 모서리가 0.25rem, 손잡이 위의 사각형마다 0.125rem이고, 손잡이의 자리와
    채움이 그대로다), `the_state_is_the_knobs_place_and_fill_and_the_name_stays`(AIC-TGL의 관찰 그대로이고 모서리
    관찰만 각짐에서 조금 둥긂으로 바뀌었다). 판정은 같은 파일의 `Switch`다: 선택자로 읽은 바탕과 손잡이의 자리에
    놓인(변마다 장치 픽셀 1 안) 사각형이 그 부분의 반경을 가졌는지 본다.
  - `tests/tree/switches.rs`: `a_rows_switch_has_the_toggles_rounded_corners`(켜진 행과 꺼진 행의 스위치가 UI
    글꼴 16과 12에서 같은 반경).
  - `tests/corners/mod.rs`: 둥근 사각형은 저장 안 된 표시와, 그 프레임이 그린 스위치의 부분(`Switch`)뿐이다.
    반경이 작다는 것만으로는 통과하지 않는다. 토글 한 줄의 포인터 상자와 포커스 상자는 각지다.
  - 조립의 `crates/hbstudio/tests/ui_corner/mod.rs`: 설정 창(범주 에이전트)의 둥근 사각형은 설정 11 토글의
    바탕과 손잡이뿐이고, 각각 그 반경이다.
- 실물의 모양(두 테마에서 꺼짐과 켜짐이 구분되는지, 각진 화면 안에서 어색하지 않은지)은 소유자 확인이다.
- 소스: `src/toggle.rs`.

## UIX 공통 부품 (ADR 0053)

뷰는 창의 `Entity<UiAppearance>`를 읽어 같은 `UiStyle`로 그린다. `UiAppearance::set_depth`는 열린 창을 다시 그린다. `ButtonDepth`의 네 값은 `Flat`, `Bevel`, `SoftShadow`(기본), `Gradient`다.

| 그릴 것 | API와 사용법 |
|---|---|
| 글 단추 | `Button::new(id, label, focus, appearance)`. 이름 전체의 너비를 쓰고 눌렀을 때 소유자의 동작을 호출한다. |
| 아이콘 단추 | `.icon_only(Icon)`. 레이블은 툴팁에 남긴다. `.unavailable(Some(reason))`은 이유를 툴팁에 보이고 기존 거부 동작을 보존한다. |
| 주 동작 | 마지막 확정 동작 하나에 `.kind(ButtonKind::Primary)`를 쓴다. |
| 나뉜 고르기 | `style.segment_group().children(buttons)`. 각 단추에 `.kind(ButtonKind::Segment).selected(is_current)`와 원래의 포커스·동작을 준다. |
| 떠 있는 면 | `style.floating(div())`. 메뉴, 펼친 목록, 툴팁, 모달은 현재 입체감과 테마의 테두리·그림자를 쓴다. |
| 정보 구역 | `style.section(heading).child(style.section_row(label, value))`. 머리와 행 사이는 한 줄로 나눈다. 각 값 행의 위쪽에 선이 있고 마지막 행 아래는 구역 바깥선 하나다. 값에는 텍스트나 조작 부품을 넣는다. 원문은 `style.code_box(text)`에 넣는다. |
| 글자 세 단계 | `style.metrics.title_size()`, `.body_size()`, `.secondary_size()`는 각각 UI 기준 크기의 1배, 0.875배, 0.78배에 해당하는 px 값이다. 구역 머리와 본문은 같은 크기이고 머리는 SemiBold다. |
| 줄임 | 줄 폭이 제한된 이름은 `TruncatedLabel::new(id, full_text, appearance)`를 쓴다. 줄인 이름에도 전체 글이 툴팁으로 남는다. |
| 동작 행 | `hbs_ui::action_row`는 행의 키보드 실행, 포인터 강조, 포커스 테두리와 툴팁을 처리한다. 환영 쪽의 시작·최근 폴더 행이 사용한다. |
| 가운데 탭 띠 | `TabBar::document_strip`은 제목과 문서 표시에 맞춰 폭을 정한다. 활성 문서와 포인터 아래의 문서는 닫기 표시를 보이고 저장 안 된 점은 유지한다. 기본 `TabBar`는 고정폭 규칙을 쓴다. |

앱과 키트 견본 창은 시작할 때 `install_fonts(cx)`로 IBM Plex Sans KR Regular·SemiBold와 D2Coding Regular를 등록한다. 편집기의 글리프 측정과 그리기는 같은 D2Coding을 쓴다. 등록에 실패하면 `FontInstallError::message_in(language)`가 고른 언어로 실패를 설명하고 네이티브 글꼴 시스템이 준 진단을 덧붙인다.

`Table::with_focus`는 뷰가 소유한 포커스 핸들로 표를 만든다. 비동기 변환 뒤 줄 목록을 표로 바꾸는 경우에도 같은 핸들로 셸의 메뉴·팔레트와 표의 행 키를 이어 받을 수 있다.

## 소유자 리뷰의 상태 표시와 동작 아이콘

진단의 `icons::DiagnosticKind::{Error, Warning, Unresolved, Hint}`는 편집기·상태 표시줄·문제 층이 함께 쓰는 `icon()`과 `color()`를 정한다. 오류와 경고는 수가 알려지면 0도 보인다. 풀리지 않음과 힌트는 1개 이상일 때 보인다(`shows_zero()`). `Icon::StepInto`와 `StepOut`은 막대가 있는 화살표이고 이전·다음 실패는 단순 화살표다.

좁은 패널 머리의 고르기는 `Menu::with_fitted_trigger()`로 닫힌 단추의 폭을 표시 이름에 맞춘다. 열린 목록은 항목에 필요한 너비를 쓴다. Project의 Tests·Folders처럼 여러 단추가 부제 옆에 놓이면 `Button::compact_padding()`으로 양쪽 안 여백을 줄이고 조작 높이를 유지한다.

`Button::flush_start()`는 왼쪽 안쪽 여백을 없애 버튼의 첫 글자를 이웃 칸의 테에 맞춘다. 오른쪽 여백과 누를 수 있는 높이, 포커스와 툴팁은 그대로다.

패널 머리의 단추는 `Button::new(id, "Pause  F6", focus, appearance).icon_only(Icon::Pause)`로 만든다. 꺼진 이유는 `.disabled_reason(Some(reason))`으로 넘기면 실행을 막고 툴팁에 이름·키와 이유가 뜬다. 패널에는 그 이유가 생긴 상태를 남긴다. 진단 수처럼 화면 글을 줄일 때는 `.status_item().icon(icon).icon_color(token).tooltip_label(full_label)`를 쓴다. 상태 표시줄의 패널 전환은 `.icon_only(icon).status_item().selected(selected)`다.

Lucide 0.577.0의 탐색 아이콘은 `Test`, `Group`, `Device`, `Role`, `Bench`이며 안전 동작은 `Shield`다. 기록·디버그 동작에는 `UpArrow`, `DownArrow`, `GoToStart`, `StepBack`, `Run`, `StepOver`, `StepForward`, `GoToEnd`, `Pause`, `Square`, `Rerun`을 쓸 수 있다. `StatusLabel`은 키·값 줄에서 본문 크기의 맨 글, 상태 표시줄에서 보조 크기의 맨 글을 그린다. 테두리 칩은 `.chip()`으로 지정한다. 칩은 패널 바탕에 상태 글과 같은 색으로 1 DIP 테를 그린다. 경고 테는 One Dark `#DEC184`, One Light `#A48819`다. `UiMetrics::status_item_gap()`은 상태 표시줄에서 이웃한 두 항목의 내용 사이 거리다. 편집기 도구 줄에서 진단 수와 팩 상태를 이만큼 떨어뜨리고, 팩에는 `Icon::Pack`과 상태 색조를 쓴다. `status_group_gap()`은 구분선을 포함하는 무리 사이 거리다.


### 설정 창에 쓰는 입력과 틀

`TextInput::with_leading_icon`은 입력 영역의 왼쪽에 아이콘 자리를 남긴다. `inline_number()`는 두 단추 사이의 수치를 가운데 정렬하고 포커스가 오면 테를 그린다. 숫자 직접 입력, 선택, 한글 조합과 잘못된 원문 표시는 일반 입력 칸과 같은 경로를 쓴다. `DialogFrame::standalone()`은 독립 창의 가용 공간을 채운다. 머리의 닫기와 바닥의 상태·동작은 공통 틀이 그리고, 독립 창이 Esc·Ctrl+W와 본문 스크롤을 맡는다.

## 메뉴·대화

- `MenuEntry::disabled_in(english, korean)`은 두 언어의 이유를 보관한다. `label_in(language)`는 이름, `reason_in(language)`는 이유다. 메뉴와 고르기 목록은 오른쪽 보조 글 칸에 꺼진 이유를 보이고, 쓸 수 있는 행에는 그 자리에 키를 보인다. 구분선은 행 사이에 위아래 여백을 두며 키로 고르지 않는다. 포인터로 펼치면 올려둔 행, 화살표로 옮기면 활성 행을 표시한다.
- 팔레트와 파일 찾기는 `modal::picker_layer`를 쓴다. 기본 UI 14에서 찾기 줄은 33.6px, 행은 25px, 상자 폭은 최대 620px이며 창이 좁아지면 줄어든다. 찾기 줄의 돋보기 옆에서 원래의 IME 텍스트 입력을 사용한다.
- 폼을 제공하는 뷰는 `hbs_ui::modal::DialogFrame::new(style, title, body, on_cancel)`을 그린다. `title`은 현재 언어의 제목, `body`는 폼과 그 스크롤 영역이다. `on_cancel: Fn(&mut Window, &mut App) + 'static`에 취소 동작을 준다. 머리 오른쪽의 × Esc와 자식이 처리하지 않은 Escape가 이 동작을 한 번 부른다. `.status(text)`는 바닥 왼쪽의 흐린 보조 글, 반복 가능한 `.left(element)`와 `.right(element)`는 왼쪽·오른쪽 순서대로 놓이는 동작이다. 이전은 왼쪽, 취소와 주 동작은 오른쪽에 둔다. 뷰가 단추의 가용성과 저장·취소를 결정하고, 셸의 `overlay_layer`가 뒤를 가리는 막과 위치를 정한다.

편집기 줄 번호 칸은 최소 56 DIP이며 숫자는 오른쪽에 맞춘다. 줄 번호 오른쪽과 코드 사이에는 14 DIP가 있다. 큰 줄 번호나 중단점·실행 위치 표시가 있으면 필요한 만큼 칸을 넓힌다.

## 꾸러미 FU3-UI: 트리 행의 표지와 구역 머리의 (i), 펼침 칸 없는 목록

소유자 확인(조율 가지 `packages/UIX/owner-check.md` 3절)의 경미한 차이를 확정 견본 6판(`ui-mock.html`)의 `.row .chev`, `.row .ico`, `.lsec`에 맞춘다.

- **`UiMetrics::row_icon_size()`**: 0.85 rem(UI 14에서 약 12 DIP). 견본의 `.row .ico`다. 트리 행의 펼침표와 행 아이콘은 이 크기로 그리고, 행의 1 rem 칸(`icon_size`) 가운데에 놓는다. 칸은 그대로라 이름의 자리가 바뀌지 않는다. 시험 선택자는 펼침표 `tree-chevron-glyph-{index}`, 행 아이콘 `tree-icon-{index}`다.
- **펼침표의 색**: `icon.muted`(견본의 `.row .chev`, `.lsec`의 흐린 색). 행 아이콘의 색은 그대로 `row_icon_color`가 고른다.
- **`UiMetrics::section_info_size()`, `section_info_gap()`**: 구역 머리 뒤의 (i)는 0.8 rem이고 머리 글에서 6 DIP(UI 14 기준, 비례) 떨어진다. 견본의 `.lsec .info .ico`와 `.lsec`의 gap이다. 앞에는 10 DIP의 표지가 행의 간격(0.25 rem)만큼 떨어졌다.
- **`TreeSource::reserve_chevron_space(index) -> bool`**: 기본 `true`. 펼칠 일이 없는 잎만의 목록(결과 이력 같은 것)은 `false`를 주어 행이 펼침 칸 없이 행의 안쪽 여백에서 시작한다(견본의 이력 행, UIX의 G7②). 펼칠 수 있는 행과 걸린 행은 답과 상관없이 칸을 둔다.
- 시험: `src/tree.rs`의 `row_glyphs_are_the_mocks_size_in_their_slot`(UI 12·14·18에서 표지의 크기와 칸 가운데), `the_section_mark_stands_apart_from_its_heading`((i)의 크기와 간격), `a_flat_list_without_chevron_slots_starts_its_labels_at_the_padding`.
- 그리는 방식의 정합: 탐색의 폴더 보기 뿌리 행(`hbs_view_explorer`)도 같은 크기와 색으로 그린다(`hbs_view_explorer.md`의 「꾸러미 FU3-UI」).

## 꾸러미 FU3-KIT: 잘린 라벨의 줄 상자, 쌓은 두 줄, 슬롯 행 높이

원천은 FU3-PLAN 보고의 요청 3·4(UIX 소유자 확인 R3와 3절의 Rows 행 높이)다.

- **줄 상자(K3).** `TruncatedLabel`(그리고 같은 요소를 쓰는 탭 이름과 토글 이름)의 줄 상자는 그 글꼴 크기의 `metrics::LABEL_LINE_HEIGHT`(1.4 em)다. 확정 견본의 줄 높이(`.mock`의 `line-height:1.4`)이고 `code_box`의 줄 높이와 같다. 라벨은 그 상자로 가리므로, 상자가 두 글꼴(IBM Plex Sans KR, D2Coding)의 글리프 먹(É와 한글의 위, g·j·p·y의 꼬리)을 담는다. 앞에는 1 em 상자와 자기 내용 가림이라 꼬리와 윗끝이 1 px쯤 잘렸다(UI 14의 본문 12.25 px에 글리프 먹 0.95 em 위·0.23 em 아래). 말줄임, 툴팁, 너비 재기는 그대로다.
  - 줄 상자가 커진 만큼 글의 높이로 높이가 정해지는 상자는 커진다. 행이나 칸의 높이가 정해진 곳(트리·표·목록의 행, 도구 줄)은 가운데 맞춤이라 글리프의 자리가 같다(반 픽셀 반올림으로 1 px 움직일 수 있다).
  - 코드 행이 내용 글꼴로 높아지는 규칙도 이 줄 상자를 쓴다(위 46.18).
- **쌓은 두 줄(K3).** `TruncatedLabel::stacked()`는 견본이 한 행에 두 라벨을 쌓은 곳(Timeline 역할의 이름과 그 아래 장치 낱말, 견본의 `.tl-lane .rn`, `line-height:1.25`)의 줄 상자 `metrics::STACKED_LABEL_LINE_HEIGHT`(1.25 em)를 쓴다. 이 상자도 두 글꼴의 먹을 담는다. `VirtualList::with_lane_rows()`는 그 두 줄의 행, 견본의 `.tl-lane`(`UiMetrics::lane_row_height`, 2.4 rem)이다.
- **슬롯 행 높이(K4).** `TreeSource::row_height() -> TreeRowHeight`는 트리의 일반 행 높이다. 기본 `Tree`는 견본의 `.row`(`tree_row_height`, 1.6 rem)이고, `Slot`은 견본의 `.srow2`(`UiMetrics::slot_row_height`, 1.9 rem, UI 14에서 26.6 DIP. 소유자 확인의 「견본 26.5」)다. 트리 하나에 하나이고 행마다 다르지 않다. 일정 높이 목록과 재는 목록, 한 쪽의 행 수, 글꼴이 바뀐 뒤의 추정이 같은 높이를 쓴다. 구역 띠(1.85 rem)는 그대로다. 단계 보기의 Rows만 `Slot`을 준다(`hbs_view_steps.md`). 다른 트리는 기본이라 행 높이가 그대로다.
- 시험: `src/label_text.rs`의 `a_truncated_label_keeps_the_ink_of_its_glyphs_inside_its_box`(네이티브 글꼴 시스템에서 본문·보조·코드·구역 머리·말줄임·쌓은 두 줄의 글리프마다 래스터 먹이 라벨의 상자와 그 칸 안인지를 UI 14·18·12에서 본다. 고치기 전에는 UI 14 본문의 g가 상자 0..25 아래 26까지 나가 실패했다), `src/tree.rs`의 `ordinary_rows_are_the_height_their_source_declares`(`Tree`와 `Slot`, 일정 높이 목록과 재는 목록, UI 14·18·12에서 그린 행의 높이), `a_measured_tree_counts_its_undrawn_rows_at_their_declared_height`(재는 목록이 아직 그리지 않은 행의 추정이 원천의 높이다: 행이 올 때와 글꼴이 바뀐 뒤, 300행의 스크롤 막대 내용 높이. 꾸러미 FU3-FIX-B, 독립 리뷰 C-F15), `src/metrics.rs`의 치수 시험(`slot_row_height`, `lane_row_height`), `tests/surface/kit.rs`의 `every_icon_draws_its_own_bundled_file_and_the_notice_counts_them`(K5: 아이콘마다 그리는 바이트가 그 이름의 묶인 Lucide 파일이고, 묶인 폴더에 아무 아이콘도 그리지 않는 파일이 없고, 키트 고지가 그 수를 센다. 꾸러미 BB3-FIX-UI가 고지 문장을 보던 시험을 제품의 사실을 보는 시험으로 바꿨다. 묶인 글꼴의 이름은 `src/fonts.rs`의 시험이 네이티브 글꼴 시스템에서 본다).
- **라벨 크기의 코드 글꼴(꾸러미 FU3-FIX-B, 판정 J80 2).** `TruncatedLabel::code_label()`은 코드 글꼴을 견본의 라벨 크기 `--lbl`(본문 크기, 0.875 rem)로 그린다. `code()`는 내용 글꼴 크기다. 패널의 라벨 사이에 선 코드 이름에 쓴다: 단계 보기 Timeline의 역할 이름(견본 `.tl-lane .rn`). 시험: `hbs_view_steps`의 `the_device_word_under_the_last_role_keeps_its_descenders`.

## 꾸러미 BB3-FIX-UI: 떠 있는 목록의 막대, 메뉴 폭의 재사용, 클립보드의 앎, 키 없는 구역 줄

원천은 세 번째 블랙박스 검토(BB3-UI)의 F1, F5, F9, F11, F12다.

- **떠 있는 목록의 막대(F1, `ux.md` 4절, J57).** 고르기 목록(46.16), 콤보박스의 후보 창(T068), 문서 편집기의 메뉴(28.6)는 보이는 행보다 행이 많으면 넘기고, 그때 키트의 세로 `Scrollbar`가 그 목록 위에 보인다. 행이 다 들거나 목록이 닫히거나 항목 없이 문구만 보이면 그리지 않는다(`Scrollbar::clear`). 막대의 누르는 경계는 목록의 오른쪽 끝 0.5 rem이고 행의 나머지 자리는 그대로 행을 누른다.
  - 기록: `Picker::scrollbar_frame()`, `ComboBox::scrollbar_frame()`, `DocumentEditor::menu_scrollbar_frame()`. 마지막 paint의 `Option<ScrollbarFrame>`이다.
  - 시험: `tests/picker/mod.rs`의 `a_list_longer_than_its_rows_shows_the_kit_bar`, `src/combobox_tests.rs`의 `more_candidates_than_the_rows_show_the_kit_bar`, `tests/completion/mod.rs`의 `a_menu_longer_than_its_rows_shows_the_kit_bar`.
- **메뉴 폭의 재사용(F5, `AGENTS.md` 11절).** `Menu`는 행의 폭을 그 행의 낱말(이름, 오른쪽 칸의 이유나 키, 하위 메뉴 화살표)로 기억한다. 같은 언어와 크기에서 항목을 바꾸면(`refresh_open_entries`, `set_entries`) 낱말이 바뀐 행만 잰다. 그래서 메뉴를 열 때 드는 비용이 항목 수가 아니라 바뀐 항목 수에 묶인다. 언어나 UI 크기가 바뀌면 모두 다시 잰다. 기억은 지금 항목의 행만 둔다.
  - 잰 값: 이유나 키가 있는 200항목(`MENU_ITEMS_MAX`) 메뉴에서 이유 하나를 바꾸면 앞에는 200행(행마다 `shape_line` 둘)을 다시 쟀고 지금은 1행을 잰다.
  - 시험: `src/menu.rs`의 `a_refresh_shapes_only_the_rows_whose_words_changed`.
- **클립보드의 앎(F11).** `clipboard` 모듈이 클립보드에 글이 있는지를 안다. 붙여넣기의 가용성(`DocumentEditor::clipboard_unavailable`, `clipboard_items`)은 클립보드를 읽지 않고 이 앎을 묻는다. gpui의 Windows 플랫폼은 클립보드를 읽을 때 글, 그림, 파일 목록을 모두 복사하고 그림을 디코드한다. 메뉴, 팔레트, 탭 전환이 열릴 때마다 묻는 자리라서 UI 스레드에서 그 일을 하지 않는다.
  - `clipboard::holds_text(cx)`: 아는 값. 모르면(처음, 또는 창이 다시 활성이 된 뒤) 클립보드를 한 번 읽고 그 답을 둔다.
  - `clipboard::write_text(text, cx)`: 키트의 모든 쓰기(편집기·한 줄·여러 줄 입력의 복사와 잘라내기, 목록·트리의 `ctrl-c`, 뷰의 복사)가 이것으로 쓰고, 그 자리에서 앎을 고친다(빈 글이면 글 없음).
  - `clipboard::paste_text(cx)`: 사람이 시킨 붙여넣기의 읽기. 읽은 답을 둔다.
  - `clipboard::forget(cx)`: 앎을 버린다. 문서 편집기가 창이 다시 활성이 될 때 부른다(다른 프로그램이 그사이 썼을 수 있다). `clipboard::install(cx)`는 편집기를 만들 때 앎의 자리를 둔다.
  - 한계: 앱의 창이 활성인 채로 활성이 되지 않은 프로그램이 클립보드를 쓰면, 다음 활성이나 다음 붙여넣기 때까지 가용성은 전에 안 값이다. 붙여넣기 키와 명령은 늘 그때의 클립보드를 읽는다.
  - 시험: `src/clipboard.rs`의 `the_kit_reads_the_clipboard_once_until_it_forgets`, `hbstudio`의 `tests/fx_auth/context_menu.rs`의 `clipboard_availability_matches_in_edit_menu_and_palette`.
- **키 없는 구역 줄(F9).** `UiStyle::section_line(value)`는 `section_row`와 같은 틀(높이, 여백, 위 선, 크기)의 줄이고 키 칸 없이 값이 줄을 가로지른다. 다른 곳에서 지은 한 구절이라 제 키가 없는 사실(결과 보기의 시작한 쪽)에 쓴다(`hbs_view_results.md`).

## 계약 변경 KEY-C: 키트의 키 (ADR 0064, 0065)

사람이 키를 바꿀 수 있게 되어(키 파일과 유효 표, [hbs_keymap.md](hbs_keymap.md)) 키트의 두 계약이 바뀐다: 보호는 한 번이 아니라 다시 만든다(T058, 46.6, 46.13), 편집기·찾기 막대·완성의 키는 상수 표가 아니라 유효 표에서 온다(46.6, 28.6, 28.18). 키트는 여전히 다른 `hbs_*`를 모른다: `hbs_keymap`의 타입이 아니라 gpui의 묶음과 키 글자를 받는다.

- **상태.** 계약(KEY-C). 구현은 KEY-G1(1, 2)과 KEY-G3(3). **KEY-G1이 구현했다**(1, 2): `replace_key_bindings(cx, app, passing) -> Result<(), KeymapReplaceError>`. 오류의 갈래는 `NoContext { keys }`(문맥 없는 묶음), `PassingNotUnderstood { key, detail }`(gpui가 읽지 못한 넘기는 키), `PassingWithoutBinding { key }`(넘기는 키가 앱 묶음의 키 하나가 아님), `Protection { keys, detail }`(보호 묶음을 짓지 못함)이고 `text_in(lang)`은 짝이다(꾸러미 UXR-L2. 전에는 영어 한 벌의 `text()`). 창과 설정 앞의 시작 오류는 영어 반쪽을(`ux.md` 13.2), 실행 중 키 파일 적용의 거절은 창 언어의 반쪽을 쓴다. `detail`은 gpui의 글 그대로다. 같은 키가 두 문맥으로 넘어와도(잠긴 묶음의 두 창) 한 번만 뺀다. `install_text_input_keymap_passing`은 없어졌고 `install_text_input_keymap`은 시험과 갤러리의 줄임으로 남는다(그때까지 `bind_keys`로 묶은 `NoAction`이 아닌 묶음을 넘기는 키 없이 다시 보호한다). **KEY-G3이 구현했다**(3): 아래 3의 「KEY-G3의 구현」. 보호의 차례(1)도 그때 바뀌었다.

1. **보호를 다시 만들기.** `Installed` 전역의 「한 번뿐」을 없애고, 앱의 키를 통째로 바꾸는 함수 하나를 둔다.
   ```rust
   pub fn replace_key_bindings(cx: &mut App, app: Vec<KeyBinding>, passing: &[SharedString]) -> Result<(), KeymapReplaceError>;
   ```
   - 먼저 검사한다. 걸리면 아무것도 바꾸지 않고 `Err`다: 문맥 없는 묶음, `passing`의 키가 한 키가 아니거나 그 키의 앱 묶음이 없음, 보호의 묶음을 짓지 못함. 오류의 갈래와 글은 KEY-G1이 정하고 이 절에 적는다(지금의 `Result<(), String>`의 글을 잇는다).
   - 그다음 한 번의 호출 안에서: 모든 묶음을 지우고(`clear_key_bindings`), 세 무리를 이 차례로 등록한다(KEY-G3이 정함).
     1. 부품의 보호: `EDIT_KEYS`(`HbsTextInput`)와 `AREA_EDIT_KEYS`(`HbsTextArea`)의 `NoAction`, 그리고 `app` 가운데 편집기 동작(`RunEditorAction`)의 묶음마다 같은 키·같은 문맥의 `NoAction`. `app`보다 **앞에** 등록하므로 같은 깊이에서는 앱 묶음이 이긴다: 문맥이 `HbsTextInput`과 같은 요소에 있는 편집기와 찾기 막대의 묶음이 칸의 제 키보다 먼저 돈다. 편집기가 제 묶음의 키를 받지 않을 때(막대가 없을 때의 찾기 키) 얕은 문맥의 앱 묶음이 그 자리에서 돌지 않는 것은 KEY-G3 전의 편집기 표 `NoAction`과 같다.
     2. `app`, 준 차례로.
     3. 조합 보호: 모든 앱 묶음의 키와 각 접두부를 `HbsTextInput && composing`의 `NoAction`으로(`passing`의 온전한 키는 빼고). `app`보다 **뒤에** 등록하므로 조합 중에는 편집기의 묶음을 포함해 모든 묶음보다 앞선다(T058 결정 10).
   - 한 번의 주 스레드 차례라서 어느 창의 키 처리도 중간 상태를 보지 않는다. `Err`면 앞의 묶음이 그대로 돈다.
   - 「초기화 이후 추가 등록은 계약 위반」(T058의 「키와 호출자의 등록 의무」)은 이렇게 바뀐다: **앱의 키 묶음은 조립의 적용 함수 하나가 이 함수로만 바꾼다.** 뷰의 생성자와 render에서 묶지 않는다는 의무, 모든 묶음에 문맥을 두는 의무, 문맥 없는 묶음의 거절은 그대로다. `install_text_input_keymap`과 `install_text_input_keymap_passing`은 이 함수로 바뀐다(남길지는 KEY-G1이 정한다).
2. **조합 중에도 도는 키.** `passing`은 조립이 유효 표에서 준다: `passes_composition`인 동작(잠긴 안전 상태로, 탭 저장)의 키 하나짜리 묶음의 키다(`hbs_keymap.md` 9.6절). 전용 키는 키 글자가 아니라 동작의 성질이다. 키트는 그 글자만 안다.
   - **보호는 모두 보인다**(판정 J133의 2). 키트는 `passing`에 없는 앱 묶음의 키와 그 접두부마다 `NoAction`을 짓고, 그 묶음은 `cx.key_bindings()`에 다른 묶음과 같이 보인다. 키트는 어떤 키에도 예외를 따로 두지 않는다(잠긴 키도 `passing`에 있을 때만 지난다). 조립의 사후 확인([hbstudio.md](hbstudio.md)의 KEY-C 절 2의 4)이 이 보호까지 읽어, 잠긴 키를 가리는 `NoAction`이 하나라도 있으면 그 적용을 거절한다. 그래서 `passing`의 계산이 잘못되어도 조합 중 글 칸에서 안전 키가 가려진 채로 돌지 않는다.
3. **편집기·찾기 막대·완성의 키**(KEY-G3, J126의 2).
   - 상수 표 `EDITOR_KEYMAP`, `FIND_BAR_KEYMAP`, `COMPLETION_KEYMAP`, `LANGUAGE_KEYMAP`, `CONTEXT_MENU_KEYMAP`은 **기본 표의 선언**으로 남는다. 손 사본과 참고서 대조의 근거 시험(46.6, 28.6, 28.18)은 기본 표의 시험으로 그대로 돈다. 위젯은 그 표를 직접 훑지 않고, 유효 표에서 온 gpui 묶음의 동작을 처리한다.
   - **동작 id.** `EditorAction`과 `MenuAction`의 갈래마다 하나다(`hbs_keymap.md` 12.1절의 표: `editor.move.left`, `editor.find.next`, `editor.menu.accept` 같은 것). 키트는 id와 동작을 잇는 함수와, 동작을 gpui 묶음으로 짓는 함수(id, 키 글자, gpui 문맥 술어를 받아 `Option<KeyBinding>`)를 낸다. 이름은 KEY-G3이 정하고 이 절에 적는다.
   - **문맥.** 글 요소는 지금처럼 `HbsTextInput HbsEditor`이고, 메뉴가 보이는 동안 `menu`를 더한다(`EditorMenu` = `HbsEditor && menu`). 찾기 막대의 요소는 `HbsFindBar`, 두 칸은 `HbsFindQuery`, `HbsFindReplacement`를 갖는다(`hbs_keymap.md` 4절).
   - **지킬 것(지금과 같다).** 조합 중이거나 포커스 이전을 기다리는 동안 편집기·찾기 막대·메뉴의 동작은 돌지 않는다. `Editor` 문맥의 `editor.find.next`, `editor.find.previous`, `editor.find.toggle_case`, `editor.find.close`는 막대가 보일 때만 돌고 아니면 처리하지 않고 다음으로 보낸다(gpui의 `propagate`). 메뉴가 보이면 `EditorMenu`의 묶음이 `Editor`의 묶음보다 먼저다(깊은 문맥). 찾기 막대의 묶음은 칸의 글 칸 보호보다 먼저 돈다(지금은 capture 단계 리스너다. 길은 `hbs_keymap.md` 16절의 3). 글자를 치는 것만으로 메뉴 항목을 고르지 않는다.
   - **사람이 바꾼 키.** 사용자가 편집기의 기본 묶음을 없애면 그 키는 편집기가 처리하지 않는다. 예: `tab`의 묶음을 없애면 글에서 Tab은 들여쓰기가 아니고 영역 안의 순환으로 간다. 사용자 묶음은 8절의 규칙(첫 키, 부품의 키)을 지난 것뿐이라서 수식 없는 방향 키나 Enter를 새로 묶지 못한다.
   - **KEY-G3의 구현**(`src/editor/key_actions.rs`, `src/input_keymap.rs`, `src/editor/mod.rs`).
     - **gpui 동작 하나.** 모든 편집기 동작은 `editor::RunEditorAction { action: EditorKey }`(이름공간 `hbs_editor`, JSON 없음) 한 타입이다. 글 요소의 `on_action`(`Editor`, `EditorMenu`)과 찾기 막대 요소의 `on_action`(세 찾기 문맥)이 받는다. 위젯은 키를 상수 표로 훑지 않는다: 글의 원시 키 리스너에 남은 것은 조합 중이거나 포커스 이전을 기다리는 동안의 `tab`·`shift-tab`(이전을 거쳐 확정하고 머문다, 46.10)뿐이고, 찾기 막대의 capture 리스너는 없어졌다.
     - **짓기.** `editor::editor_key_binding(id, keys, predicate, cx) -> Option<KeyBinding>`: `EDITOR_ACTIONS`의 id이고 `predicate`가 그 동작이 선언한 문맥의 gpui 술어일 때 어떤 키든 `RunEditorAction`의 묶음이다. 모르는 id, 선언하지 않은 문맥의 술어, gpui가 읽지 못하는 키는 `None`이다. `editor_action_id(EditorKey)`가 반대쪽 길이다. `editor_default_bindings(cx)`는 `editor_default_rows()`(12.3의 편집기 줄 82)를 그 문맥으로 지은 것이다. `ToggleComment` 동작과 `TOGGLE_COMMENT_ID`는 없어졌다(chord도 다른 기본 묶음과 같다).
     - **문맥.** 글 요소는 `HbsTextInput HbsEditor`에 메뉴가 보이는 동안 `menu`, 조합 중에 `composing`을 더한다. 찾기 막대의 두 칸은 칸 자신의 요소(`TextInput`의 요소, `HbsTextInput`과 같은 자리)에 `HbsFindBar`와 제 이름(`HbsFindQuery`, `HbsFindReplacement`)을 함께 갖는다(키트 안의 `TextInput::with_key_contexts`). 막대 요소에 따로 두지 않는다: `FindBar`는 「두 칸 가운데 하나」이고, 칸의 요소에 있어야 같은 깊이의 보호(1의 차례)보다 앞선다. 이것이 `hbs_keymap.md` 16절 3의 답이다.
     - **같은 요소의 두 문맥.** `EditorMenu`는 `Editor`와, `FindQuery`·`FindReplacement`는 `FindBar`와 같은 요소의 같은 깊이다. gpui는 같은 깊이를 등록 차례로 가르므로 "깊은 문맥이 이긴다"(메뉴가 글보다 먼저)는 등록 차례가 지킨다. 조립의 적용 함수가 그 차례를 정한다([hbstudio.md](hbstudio.md)의 KEY-C 절 2의 1).
     - **놓아 보내기.** 위젯이 받지 않는 동작은 다음 묶음과 원시 키 리스너로 그대로 간다(`propagate`): 조합 중이거나 이전을 기다릴 때, 메뉴가 없을 때의 메뉴 동작, 막대가 없을 때의 `Editor` 문맥 찾기 넷, 포커스가 찾기 칸에 없거나 칸이 조합 중일 때의 찾기 동작.
     - **보이는 키.** 문맥 메뉴의 클립보드 항목(28.18)이 보이는 키는 키트의 상수 표가 아니라 조립이 등록된 표에서 준 글자다: `editor::set_shown_editor_keys(cx, (id, 글자)…)`. 조립은 표를 등록할 때마다 부르고, 받지 못한 동작의 칸은 빈다(키트의 시험과 갤러리에서는 비어 있다).
     - **줄임.** `install_text_input_keymap`은 그때까지 묶인 묶음에 편집기의 기본 묶음(`editor_default_bindings`, 아직 같은 것이 없는 것만)을 더해 `replace_key_bindings`에 준다. 키트·뷰의 시험과 갤러리가 지금처럼 편집기 키를 쓴다. 앱은 이 줄임을 쓰지 않는다.
     - **시험.** `tests/editor/rebind.rs`: 새 키가 그 동작을 하고 없앤 기본 키는 편집기에서 아무것도 하지 않는다(같은 동작의 다른 기본 키는 돈다), 찾기 칸의 새 키와 없앤 `enter`, 메뉴의 새 받기 키와 없앤 `enter`(그때는 글의 줄 바꾸기), 조합 중에는 새 키도 돌지 않는다. 표 1·2·완성의 줄마다의 시험(`tests/editor/keys.rs`, `tests/completion`)은 줄임이 등록한 기본 묶음으로 그대로 돈다. `keys_outside_the_tables_reach_the_application_and_table_keys_do_not`의 앱 키 `ctrl-k`는 `ctrl-j`로 바꿨다: `ctrl-k`는 기본 chord `ctrl-k ctrl-c`의 첫 키라서 이제 편집기의 키다.
4. **46.13과 28.12의 호출자의 의무** 가운데 "키트의 보호를 마지막에 한 번 설치한 뒤 편집기를 만든다"는 1로 바뀐다.
5. **시험**(KEY-G1, KEY-G3): 바꾸기 뒤 보호가 새 표의 chord 접두부를 막는다(조합 중의 `ctrl-k`가 대기로 가지 않음), `Err`면 앞의 묶음이 그대로 돈다, `passing`의 키가 조합 중에 돈다, `passing`에 없는 키의 `NoAction`이 `cx.key_bindings()`에 보인다(사후 확인이 읽는 것), 편집기의 키를 사용자 키로 바꾸면 새 키가 돌고 옛 키는 돌지 않는다, 조합 중에는 편집기의 사용자 키도 돌지 않는다.

## 꾸러미 KEY-G2: 글 칸이 쥔 키의 공개

`EDIT_KEYS`(24)와 `AREA_EDIT_KEYS`(5)를 공개 상수로 내보낸다(`hbs_ui::{EDIT_KEYS, AREA_EDIT_KEYS}`). 값과 보호는 그대로다. 키 편집기가 `Shell`에 묶인 그 키의 행에 `글 칸 안에서는 그 칸의 키가 앞선다`를 보인다(`hbs_keymap.md` 10절: "그 정보 줄은 KEY-G2가 키트의 목록으로 보인다").

## 꾸러미 UXR-VIS: 시각 체계, 화면 문법, 선택과 포커스

원천은 조율 가지 `packages/UXR/A-layout.md`(리뷰 A)의 L1~L6, L9~L11, L14~L23, L25, L26이다.

- **단계(L3, L6, L15, 리뷰 A 3절).** `metrics::Height`(Compact 20, Control 24, Bar 28, Wide 32), `IconSize`(Small 12, Regular 14), `Space`(Hair 2, Tight 4, Gap 8, Inset 12, Wide 16), `KeyWidth`(Short 64, Narrow 88, Wide 128)는 UI 14의 DIP이고 4 DIP 격자(Hair는 반 칸)다. `UiMetrics::height`, `icon`, `spacing`(`gap`은 `Pixels`), `key_width`가 창의 UI 크기에 비례시켜 정수 DIP로 반올림한다. `Height::at(rem)` 같은 `at`은 같은 값을 rem에서 낸다(셸의 배치 계산). 기존 역할 함수(`button_height`, `tab_height`, `tree_row_height`, `row_height`, `slot_row_height`, `lane_row_height`, `picker_row_height`, `space`, `padding`, `icon_size`, `row_icon_size`)는 모두 단계 하나를 가리키고, 새 역할 `header_height`, `section_row_height`, `title_bar_height`, `status_bar_height`, `status_item_height`, `tree_indent`(Wide), `chevron_slot`(Gap), `row_icon_slot`(Small), `start_line`(Inset)이 더해졌다. `segment_height`는 무리(버튼 높이)의 안쪽이다. 단계에서 벗어난 값은 견본이 rem으로 준 `button_padding`(0.75 rem) 하나다. 시험: `src/metrics.rs`의 `heights_are_four_whole_steps_at_least_four_dip_apart`, `icons_are_two_whole_steps`, `spacing_is_five_steps_of_one_grid`.
- **뷰와 셸의 리터럴 검사.** `source_check::check_crate(dir, allowed)`는 크레이트의 시험이 아닌 소스에서 `scaled_px(..)`, `rem_pixels(..)`의 인자가 예외 목록의 상수 이름이 아닌 곳, 0이 아닌 수나 목록에 없는 상수 이름의 `px(..)`, gpui의 번호 붙은 스타일(`.p_2()` 같은 것)을 찾고, 쓰이지 않는 예외도 찾는다. 뷰 열여섯, 셸, 조립이 각자의 단위 시험 `dimension_literals`에서 자기 `src`에 돌린다. 시험: `src/source_check.rs`의 `literal_dimensions_are_found_and_names_pass`.
- **시작선(L2, L25).** 패널 머리의 제목, 패널 탭의 첫 글, 빈 상태, 상태 줄, `panel_line`, `panel_inset`은 영역의 시작선(`start_line`)에 선다. 구역은 `section_stack()`(좌우 `section_margin` = Tight, 사이 Gap) 안에 두면 머리 글·키·코드가 `section_text_inset()`(시작선 − 바깥 틈 − 테) 안쪽, 곧 시작선에 선다. 트리 행은 깊이 0에서 펼침표 칸(`chevron_slot`) 뒤의 아이콘이나 글이 시작선에 서고, 펼침 칸을 두지 않는 목록은 글이 시작선에서 시작한다. 깊이마다 `tree_indent`(16 DIP)를 더한다(L23). 트리의 키보드 포커스 테는 행 위에 겹쳐 그려 자리를 먹지 않는다.
- **글 크기(L1).** `TruncatedLabel::code()`(옛 `code_label()`을 합쳤다), 트리의 코드 라벨, `code_box`, 입력란은 본문 크기다. `InputTextStyle`은 `Ui` 하나다(옛 `Content`는 없다). 내용 크기는 문서 편집기와 큰 면(다이어그램 사슬, 변경 비교 줄)만 스스로 쓴다. `VirtualList::with_compact_rows()`는 Control 단계이고 내용 글꼴 한 줄이 더 높으면 그만큼이다.
- **입력란(L6).** 테가 있는 입력란은 버튼 높이(Control)이고 글은 테 안 Gap에서 시작한다. 팔레트 찾기 줄은 그대로 글이 정한다.
- **빈 상태(L4).** `UiStyle::empty_state(words)`: 흐린 본문 글, 아이콘 없음, 위쪽 시작선(좌우 `start_line`, 위아래 Gap). 다음 동작이 있으면 소유자가 단추 하나를 `.child(..)`로 붙인다. 트리, 목록, 표의 빈 글도 이 꼴이다. 선택자 `empty-state:{글}`.
- **상태 줄(L9, L10).** `UiStyle::status_line()`: 시작선, 위아래 Tight, 최소 Compact, 보조 크기 흐린 글. 한 자리의 줄은 이것을 쌓는다. 선택자 `status-line`.
- **구역(L5, L21).** `section`, `section_with_hint`, `section_with_info(heading, info)`(머리 글 뒤 `section_info_gap`에 (i)를 세로 가운데로), `info_mark(id, words, appearance)`, `section_header(heading, hint)`. 가상 목록 안의 구역은 행마다 `section_list_row(content, first, last)`로 감싸 옆선, 첫 행의 윗선, 마지막 행의 아랫선을 그린다.
- **패널 머리의 도구(L11).** `UiStyle::header_tools()`는 Control 높이의 감기는 줄이고 넘친 줄을 숨긴다: 들지 않는 컨트롤은 통째로 머리를 떠난다. 소유자는 보이는 상태를 먼저, 동작을 뒤에 두고 모든 동작을 패널의 더 보기에도 둔다.
- **단추(L26, L11).** 글 단추의 좌우 안쪽 여백은 `button_padding`, 나뉜 고르기의 한 칸은 Gap, 상태 항목은 Tight다. `Button::shrink_label()`은 좁은 줄에서 단추의 글을 말줄임으로 줄이게 하고 전체 글은 툴팁에 남긴다.
- **쉬는 상태(L16).** `StatusTone::Neutral`은 흐린 글 색이다. 강조색은 고른 것과 포커스의 몫이다(ADR 0052 결정 5).
- **선택과 포커스(L14).** 트리, 목록, 표의 고른 행은 선택 바탕을 늘 그리고, 포커스 선(`border.focused`)은 포커스를 가진 그 부품에서만 그린다. 시험: `src/tree.rs`의 `only_the_focused_tree_draws_the_focus_line_of_its_selection`.
- **들여쓰기 안내선(L23).** 깊이 d인 행은 조상의 펼침표 아래에 선 d개(`tree-guide-{행}-{단}`, `border.variant`, 1 DIP)를 긋는다. 구역 띠에는 없다. 시험: `deep_rows_draw_one_guide_per_ancestor`.
- **스크롤 막대(L22).** 잡는 폭 Inset(12), 막대 Gap(8)이고 막대는 잡는 폭의 가운데라 가장자리에서 2 DIP 떨어진다.
- **탭 묶음의 경계(L18).** 닫을 수 없는 고정 탭 뒤의 첫 문서 탭은 시작에 `border` 색 1 DIP 선(`tab-group-boundary`)을 긋는다. 시험: `tests/tabs/mod.rs`의 `a_line_parts_the_fixed_tabs_from_the_documents`.
- 시험(그 밖): `src/surface.rs`의 `panel_parts_start_on_the_start_line_at_every_size`, `a_field_and_its_button_share_a_height_and_chrome_code_is_body_size`, `a_section_in_a_list_closes_its_sides_and_its_ends`.

## 꾸러미 UXR-L2: 열기 창의 글, 키트 글의 문체와 짝

- **열기 창(ADR 0070 B.5, `ux.md` 13.2).** 모듈 `path_window`가 앱의 모든 시스템 열기 창을 짓는다: `open_one(lang, PathChoice) -> gpui::PathPromptOptions`(하나만 고른다)와 `PathChoice::{File, Folder}`. `prompt`는 창 언어의 확인 단추 글 `파일 선택` / `Select file`, `폴더 선택` / `Select folder`(`PathChoice::words`)이고 비지 않는다. 앱의 제품 코드는 `PathPromptOptions`를 따로 짓지 않는다(시험: `hbs_cli`의 `tests/language_sources/`의 `every_open_window_is_made_by_the_kit`, `src/path_window.rs`의 `each_choice_gives_its_short_words_in_the_window_language`).
- **거절의 글.** 키트의 거절 글(편집기, 입력, 확인 창, 고르기 목록, 표, 탭, 트리)의 한국어는 명사형이다(`ux.md` 13.3. 전에는 `…없습니다`, `…않았습니다` 같은 합쇼체). 콤보 상자의 원인은 `ComboBoxCandidateErrorKind::message_in(lang)`, 키 바꾸기의 거절은 `KeymapReplaceError::text_in(lang)`이고 둘 다 짝이다. `Display`는 영어 반쪽이다.
- 표의 `RowOutOfRange`는 `Row {row} is outside the row count {count}` / `행 번호 {row}: 행 {count}개의 밖에 있음`(1에서 `1 rows`가 되지 않는다), `TabIndexError`의 `Display`는 `tab index {} is outside the tab count {}`다.

## 꾸러미 UXR-TEST: 트리 행의 상태·단추·문맥 메뉴, 문맥 메뉴, 실행 표지 (계약 변경 UXR-C2, ADR 0071의 결정 2·6)

- **트리 행 끝의 상태.** `TreeSource::row_status(index) -> Option<TreeRowStatus>`(아이콘, 색 토큰, 글, 툴팁). 행의 맨 끝에 서고 잘리지 않는다(이름이 줄어든다). 기본은 없음.
- **트리 행의 단추.** `TreeSource::row_buttons(index) -> bool`이 참인 행은 포인터가 올라갔거나 고른 행일 때 `Tree::set_row_buttons(Vec<TreeRowButton>)`가 준 아이콘 단추를 끝에 그린다. 쓸 수 없는 단추는 흐리게 그리고 툴팁이 이유다. 누르면 `TreeRowButtonPressed { id, button }`(쓸 수 있을 때만).
- **트리 행의 문맥 메뉴.** `Tree::allow_menu` 뒤에 오른쪽 단추(그 행을 고른다), `Shift+F10`, 메뉴 키가 `TreeMenuRequested { id }`를 낸다. 주인이 `Tree::open_menu(entries)`로 답하면 누른 자리(키면 그 행 아래)에 키트 메뉴가 뜨고, 고른 항목은 `TreeMenuChosen { id, index }`다. 꺼진 항목은 이유와 함께 서고 고를 수 없다. 메뉴가 닫히면 포커스는 트리로 돌아간다. 그린 것의 기록은 `Tree::row_extras()`(`TreeRowExtras`), `menu_open`, `menu_entries`. 셋 다 따로 된 사건이라 `TreeEvent`를 다 맞추는 주인은 바뀌지 않는다.
- **메뉴의 문맥 꼴.** `Menu::context(appearance, owner_focus)`는 단추 없는 메뉴다. `Menu::open_at(point, entries)`가 그 자리 아래에 연다. 항목, 키, 바깥 누르기, `MenuSelected`는 키트 메뉴 그대로다.
- **실행 표지.** `DocumentEditor::set_run_marks(generation, rows)`: 주인이 준 `test` 줄의 행에 gutter의 제 칸(첫 칸, 중단점 칸 앞)에 표지 `▷`(U+25B7, `success` 토큰)를 그린다. 글을 고치면 중단점처럼 옮겨지고, 표지가 있으면 gutter가 한 칸 넓어진다. 표지 칸을 누르면 `RunMarkerPressed { generation, row, menu: false }`, 오른쪽 단추는 `menu: true`(글의 문맥 메뉴가 아니다). `press_run_marker`가 같은 사건을 낸다. 툴팁 자리는 꾸러미 UXR-RUN2가 더했다(아래 그 절).
- **목록 행의 문맥 메뉴.** `VirtualList::allow_menu`, `ListMenuRequested { index }`, `VirtualList::open_menu(entries)`, `ListMenuChosen { index, entry }`, `VirtualList::menu(cx)`: 트리와 같은 규칙이다(오른쪽 단추는 그 행을 고르고, `Shift+F10`과 메뉴 키는 고른 행).
- 시험: `tests/tree/uxr_test.rs`.

## 꾸러미 UXR-RUN2: 실행 표지의 툴팁, 이름부터 줄이는 트리 행 (`ux.md` 4.8 「실행 표지」, 7 결과 패널)

- **실행 표지의 툴팁.** `DocumentEditor::set_run_mark_tooltip(RunMarkTooltip)`(`Rc<dyn Fn(row, &App) -> Option<SharedString>>`): 주인이 표지의 툴팁 글을 준다. 포인터가 표지에 오면(마지막 paint의 표지 칸과 행) 위젯이 그 행의 글을 한 번 묻고, 표지 자리 위에 그 글을 툴팁으로 지닌 자리(`editor-run-marker-tip`)를 둔다. 포인터가 같은 표지에 머무는 동안 다시 묻지 않고, 표지를 떠나거나 주인의 답이 `None`이면 자리가 없다. 자리는 누르기를 받지 않는다(표지의 누르기는 그대로 위젯의 것). `hovered_run_mark()`가 지금의 (행, 글)이다. 위젯은 표지가 무엇을 하는지 모른다.
- **이름부터 줄이는 트리 행.** `TreeLabelStyle::ShrinkingNames(Arc<[Range<usize>]>)`: 행의 글에서 준 바이트 범위들이 이름이다. 행이 좁으면 이름들이 먼저 앞 글자와 말줄임표까지 줄고(최소 너비 `NAME_LEAST_WIDTH_AT_14` 24 DIP를 크기에 맞춰), 그 사이의 글(고정 낱말, 시각, 상태 낱말)은 온전한 너비를 지킨다. 이름마다의 툴팁은 행의 툴팁(없으면 행의 글)이다. 범위가 차례대로가 아니거나 글자 경계가 아니거나 글 밖이면 글 하나로 그린다. 기록(`TreeRowFrame`)의 글은 그대로 행의 글이다.
- 시험: `tests/editor/frame.rs`의 `a_run_markers_tooltip_is_the_owners_words_over_the_marker`, `tests/tree/uxr_run2.rs`의 `a_rows_names_give_their_room_and_its_fixed_words_keep_theirs`, 결과 보기의 `a_narrow_history_row_shortens_its_names_first`(`hbs_view_results.md`).

## 꾸러미 UXR-NAV: 들여쓰기 안내선, 찾은 범위의 행 (계약 변경 UXR-C2, `ux.md` 4.6, 9, 4.9)

### 46.31 들여쓰기 안내선

- 토큰 둘: `Token::EditorIndentGuide`(`editor.indent_guide`, `border.variant`의 값), `Token::EditorIndentGuideActive`(`editor.indent_guide_active`, `border`의 값). One 테마에 없어 `ux.md` 9의 값 표가 그 값을 적는다. 참고서 표와 견주는 시험은 이 둘을 빼고 두 값이 그 토큰들의 값임을 본다(`NOT_IN_ONE`).
- 편집기(`editor/guides.rs`): 줄의 들여쓰기는 머리의 빈칸과 탭의 칸 수다(탭은 `EDITOR_TAB_COLUMNS`의 다음 칸). 들여쓰기 폭(옵션의 `indent_width`)의 배수 가운데 줄의 들여쓰기보다 작은 칸마다 1 DIP 세로선이다. 빈 줄(공백뿐 포함)은 위와 아래의 글 있는 줄 가운데 얕은 쪽을 따른다(각 방향 `GUIDE_SCAN_ROWS` 200줄까지 찾고, 없으면 0). 캐럿 줄의 들여쓰기 바로 안쪽 단계의 선은 캐럿 줄 둘레의 그보다 깊은 줄들(같은 한도까지)에서 활성 토큰이다. 보이는 줄만 읽는다(PF-2). 글, 선택, 맞춤, 캐럿보다 먼저 그리고 누를 수 없다.
- 프레임 기록 `EditorFrame::guides: Vec<EditorGuideFrame { row, column, bounds, active }>`(그린 줄만).
- 시험: `editor::guides`의 단위 시험, `tests/editor/frame.rs`의 `indent_guides_follow_the_indent_and_the_caret_block`, `theme`의 두 값 표 시험.

### 찾은 범위의 행

- `TreeLabelStyle::Matched(Arc<[Range<usize>]>)`: 내용 글꼴로 그리고 주어진 바이트 범위를 `text.accent`로 칠한다(「찾기」 패널의 줄 행). 범위는 차례대로, 겹치지 않고, 글자 경계다.

## 꾸러미 UXR-WORK: 문서 편집기의 첫 줄, 패널 안의 열 (ADR 0071의 결정 5, `ux.md` 1, 2.1.1)

- `DocumentEditor::scroll_to_row(row, cx) -> Result<(), EditorError>`: 다음 그림에서 `row`(0부터)가 보이는 곳의 첫 행이 되게 넘긴다(글이 넘어가는 데까지). 글에 없는 행은 `PositionOutOfRange`이고 아무것도 넘기지 않는다. 캐럿은 그대로다. 그 뒤의 드러내기나 캐럿 이동이 이것을 바꾼다. 되살린 문서의 스크롤에 쓴다.
- `DocumentEditor::top_row() -> usize`: 보이는 곳의 첫 행(0부터). 기다리는 `scroll_to_row`가 있으면 그 행이고, 아니면 마지막 그림이 처음 그린 행이며, 첫 그림 전에는 0이다.
- `split::column_extent(width, min) -> SplitExtent`, `split::column_width_of(first_rem) -> u32`, `split::COLUMN_WIDTH_MAX`(65536): 패널 안의 열 뒤의 분할선(결과의 이력 열, 실행 패널의 요약 열). 폭은 기본 UI 크기의 DIP 정수이고, 분할선은 그 폭에서 `COLUMN_WIDTH_MAX`까지 끈다(`min` 아래로는 가지 않는다). 패널은 자리가 모자라면 열을 더 좁게 놓는다. 분할선은 지금의 `Splitter`(끌기와 방향 키)다.
- 시험: 조립의 `tests/uxr_work`(열을 키로 옮긴 뒤 다시 띄움, 캐럿과 첫 줄의 왕복).

## 꾸러미 UXR-FIN: 실행 표지 툴팁의 새로 고침

- **`DocumentEditor::refresh_run_mark_tooltip(cx)`.** 포인터가 실행 표지 위에 있으면 그 행의 글을 주인에게 다시 묻고, 글이 바뀌었으면 바꾸고 다시 그린다. 포인터가 표지 위에 없으면 묻지 않는다. 열린 툴팁은 편집기의 지금 글을 따른다: 툴팁 뷰가 편집기를 지켜보다 글이 바뀌면 새 글을 보인다(검토 UXR-RUN2 F2: 처음 한 번만 물어 옛 판단을 보이던 것).
- **견본.** `examples/gallery/table.rs`의 크기 칸은 `{n}바이트`다(`{n} B`가 아니다).
- **시험.** `tests/editor/frame.rs`의 `a_run_markers_tooltip_follows_the_owners_refreshed_words`.

## 꾸러미 UXR-FIN2: 목록의 오른쪽 단추 시험

- 시험 없던 갈래(계약 정리 UXR-C3의 6): `src/list.rs`의 `the_right_button_selects_the_row_and_asks_for_its_menu`(메뉴를 허락한 `VirtualList`에서 오른쪽 단추가 행을 고르고 그 행의 메뉴를 청함, 꺼진 항목은 고를 수 없고 `Enter`가 행과 함께 고름을 보냄, `Shift+F10`이 고른 행의 메뉴를 청함). 동작은 그대로다.

## 꾸러미 UXR-T1: 중단점 표식의 모양, 메뉴, 툴팁 (`ux.md` 7.2)

```rust
// debug_display: GutterMark에 Off(꺼 둔 중단점)
// editor
pub struct GutterMenuRequest { pub generation: u64, pub row: usize }   // DocumentEditor의 사건
impl DocumentEditor {
    pub fn set_mark_words(&mut self, generation: u64, words: Arc<BTreeMap<usize, SharedString>>, cx) -> bool;
    pub fn hovered_mark_words(&self) -> Option<(usize, SharedString)>;
}
// table: pub fn list_key_target(key, selected, count, page) -> Option<usize>(전에는 키트 안의 것)
// UiStyle::paint_selected_row_outline(전에는 키트 안의 것)
```

- **모양.** `GutterMark::Off`는 `○`, `Unresolved`(위치 잃음)는 `?`다. 토큰은 둘 다 `Token::Hint`다. 일곱 모양이 서로 다르다(`src/debug_display.rs`의 단위 시험).
- **메뉴.** gutter 누르기를 켠 편집기에서 중단점 표식이 있는 줄의 gutter(실행 표지의 칸은 빼고)를 오른쪽 단추로 누르면 `GutterMenuRequest`를 낸다. 글의 메뉴 요청은 내지 않고 캐럿을 옮기지 않는다. 글이 포커스를 가져 메뉴의 키가 듣는다. 조합 중에는 아무 일도 없다. 표식이 없는 줄은 지금처럼 글의 메뉴다. 주인은 `show_context_menu`로 답한다.
- **툴팁.** 주인이 준 줄의 글이 그 줄의 표식 위(gutter의 폭, 실행 표지의 칸은 빼고)의 툴팁이다. 글은 표식처럼 편집을 따라 옮겨진다. 글이 없는 줄에는 툴팁이 없고, 자리는 누르기를 받지 않는다. 열린 툴팁은 글이 바뀌면 따라 바뀐다.
- 시험: `tests/editor/frame.rs`의 `a_breakpoint_mark_has_its_menu_and_its_words`.
