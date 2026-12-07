# 접점 28 (뷰 몫): 원문 뷰 (`hbs_view_source`)

계약 28의 뷰 몫의 설명 문서다. 키트 몫(장식, 완성 메뉴, 진단 동작)은 `hbs_ui.md`의 "계약 28 추가"이고, 이 문서는 그것과 문서 서비스(`hbs_workspace.md`, 계약 45와 27)를 잇는 원문 뷰다. 1부는 행 c1(꾸러미 S2-CGc1)이 썼고, 행 c2(꾸러미 S2-CGc2)가 2부(장식, 진단 띠, 완성, 빠른 수정, 개요 패널)의 표면을 더했다(9절). 구현, fixture, 시험은 `crates/hbs_view_source/`에 있다.

- 크레이트: `hbs_view_source`. UI 계층의 뷰 크레이트다(S2-CG 계획 G-8. `tools/policy/layers.json`: `hbs_ui`, `@model`, `@pure_data`). 아무것도 등록하지 않고, 셸의 것도 다른 뷰도 부르지 않는다. 다른 뷰와는 `hbs_workspace`의 모델 엔티티로만 닿는다(`interfaces.md` 4.4). 일반 의존은 `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`이고, 기능 `fixtures`만 `hbs_plan`을 켠다. 2부가 쓰는 의존도 행 c1이 선언했다(계획 9절): 행 c2는 매니페스트와 lock을 고치지 않았다. 2부의 fixture는 `hbs_plan`(계약 25의 완성 표)과, 기능 `fixtures`가 그것으로 켜는 `hbs_script`와 `hbs_catalog`의 fixture를 읽는다(9.11). 시험에서만 `gpui`의 `test-support`, `hbs_ui`와 `hbs_workspace`와 `hbs_plan`의 `fixtures`, `hbs_testkit`을 쓴다.
- 하는 일: 문서 서비스(`Documents`)의 문서 하나를 키트의 문서 편집기(`DocumentEditor`, `hbs_ui.md` 46과 28)에 잇는다. 글을 위젯의 원본으로 주고, 위젯의 편집 요청을 서비스의 편집으로 바꾸고, 밖에서 온 변경을 위젯에 알리고, 찾기를 배경 실행기에서 하고, 바꾸기를 편집으로 만들고, 위젯의 거부를 알림으로 낸다. 2부부터: 분석의 토큰과 진단을 장식으로, 완성과 빠른 수정을 메뉴로 잇고, 개요 패널을 낸다.
- 하지 않는 일: 글, 판, 이력, 파일을 갖지 않는다(서비스의 것). 저장하거나 닫지 않는다(조립이 서비스로 한다, 계약 49). 해석하지 않는다(PF-1. 2부의 분석은 작업공간의 것이다). 알림을 그리지 않는다(조립의 메시지 항목, 계약 49).
- 상태: 행 c1이 표면, 값과 글, fixture, 시험 틀을 썼다. 꾸러미 S2-G2가 `SourceView`의 본문(3절)과 사례 목록의 시험(8절)을 썼다. 행 c2가 2부의 표면, 표와 띠의 글(진짜), 개요 패널의 자리, 시나리오 fixture, 시험 틀의 넓힘을 썼다(9절). 꾸러미 S2-G9가 2부의 본문(9.4~9.8)과 그 사례 목록의 시험(9.11)을 썼고, 1부에 남았던 단계 표지 셋과 개요 패널의 표지를 지웠다. 이 크레이트에는 단계 표지가 없다(7절, 9.12). S2-G9가 정한 읽기는 9.14에 있다. 2단계 끝의 손질 S2-GD가 쓸 수 없는 문맥 프로필의 이유를 원인대로 나누었다(9.15).
- 표기. **[출발점]**은 계획이 "[ours]"로 적은 값이거나 이 계약이 정한 값이다: 설계, `ux.md`, 참고서가 정하지 않았다. Zed의 사실이 아니고 소유자 화면 확인표 1차에 오른다(`ux.md` 12절). "참고서 §N"은 `zed-reference.md`의 절이다. "계획"은 꾸러미 S2-CG의 `plan.md`이고 "결정"은 그 `decisions.md`다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 뷰 크레이트의 모양: 뷰 타입과 평범한 메서드, `frame()` 기록, 보이는 글의 상수. 등록하지 않음 | 계획 G-8, 설계 11장 |
| 표면과 1부의 동작(글의 주인, 밖에서 온 변경, 옵션, 찾기, 거부, 줄 옮기기, 드러내기) | 계획 5.3절의 1~7, 결정 1절(OD-9, OD-10, OD-11, OD-37) |
| 위젯은 글을 갖지 않는다. 요청과 원본, 세대, 밖에서 온 원본, 주인의 편집 | `hbs_ui.md` 46.4, 46.9, 46.13 |
| 서비스의 편집, 이력, 사건, 다시 들어가지 않음 | `hbs_workspace.md` 3.3~3.5, 3.11, 5절의 9, 27.3 |
| 들여쓰기 2칸 | 설계 6.2절("도구는 2칸을 쓴다"), `ux.md` 4.8 "들여쓰기 폭", OD-11 |
| 주석 글머리 `#` | 설계 6.2절 |
| 줄바꿈이 없는 글의 LF | `ux.md` 4.2절, 4.1절의 표, 10절, OD-10. Zed는 Windows에서 CRLF다(참고서 §8.11) |
| 찾기: 배경에서, 스칼라 단위, 대소문자, 상한, 모두 바꾸기 한 걸음 | `ux.md` 4.4절, `hbs_ui.md` 46.11, `quality-rules.md` WU-7, PF-3, 참고서 §8.7 |
| 거부와 실패는 숨지 않는다 | `quality-rules.md` ER-4, 계획 5.3의 5, 7.4의 7 |
| 드러내기, 테스트로 가기 | 계획 5.3의 7과 12, `hbs_workspace.md` 27.6, `ux.md` 4.8 "테스트로 가기" |
| 단계 표지와 그것을 보는 시험의 자리 | 계획 G-1, 결정 9절 |
| 원문 뷰의 문구는 메시지이고 글자 그대로는 계약 문서가 싣는다 | `ux.md` 3절 |
| fixture, 시험 틀, 사례 목록, 뒤의 꾸러미가 단언하지 않는 것 | 계획 5.4, 5.5, 8.1, 8.2, 10.2절, G-3, G-15, G-16 |

## 2. 공개 표면 (행 c1)

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. 엔티티와 엔티티를 쥔 타입에는 파생이 없다(`SourceServices`는 `Clone`만). `EditorAction`, `EditorError`, `EditorFrame`, `LineBreak`, `Selection`, `UiAppearance`는 `hbs_ui`의 것이고, `Documents`, `Navigator`, `DocumentId`, `NavTarget`은 `hbs_workspace`, `Revision`, `TextDocument`는 `hbs_text`의 것이다.

```rust
pub const SOURCE_INDENT_DEFAULT: u8 = 2;                       // 설계 6.2: 도구는 2칸을 쓴다
pub const SOURCE_COMMENT_PREFIX: &str = "#";                   // .hbt(설계 6.2)와 TOML
pub const SOURCE_DEFAULT_LINE_BREAK: LineBreak = LineBreak::Lf; // ux.md 4.2, OD-10
pub const NOTICE_TARGET_GONE: &str;                            // 4절
pub const ERROR_UNKNOWN_DOCUMENT: &str;                        // 4절

pub struct SourceServices { /* 비공개: Documents, Navigator, 행 c2부터 Option<Analysis> */ }   // Clone
impl SourceServices {
    pub fn new(documents: Entity<Documents>, navigator: Entity<Navigator>) -> Self;
    // 행 c2: pub fn with_analysis(self, analysis: Entity<Analysis>) -> Self;  (9.2)
}

#[non_exhaustive] pub enum SourceViewError { UnknownDocument, Editor(EditorError) }   // + Copy. 글은 text_in(언어)(S7-LANG4). 행 c1의 단계 표지 갈래는 S2-G9가 지웠다
#[non_exhaustive] pub enum SourceNotice { Rejected(EditorError), RenderFailed(SharedString), TargetGone }
                                                               // 글은 text(언어)(S7-LANG4). 행 c2: CompletionUnavailable, FixRefused, FixStale(9.2).
                                                               // 행 c1의 단계 표지 갈래는 S2-G9가 지웠다.
                                                               // 5단계: Breakpoint(hbs_workspace::BreakpointError)(아래 2절 끝의 「뒤에 바뀜」).
                                                               // FX-UI1b: EditRefused, NoCompletions(「꾸러미 FX-UI1b (물결 2)」)
pub enum SourceViewEvent { Notice(SourceNotice) }
pub struct AuthorLine(pub Option<LineId>);   // 구조 편집을 청한 줄(「원문의 문맥 메뉴」). LineId는 hbs_text의 것

pub struct SourceViewFrame { /* 비공개 */ }
impl SourceViewFrame {
    pub fn document(&self) -> DocumentId;
    pub fn revision(&self) -> Option<Revision>;   pub fn text(&self) -> Option<&Arc<TextDocument>>;
    pub fn generation(&self) -> u64;               pub fn selection(&self) -> Selection;
    pub fn editor(&self) -> &EditorFrame;
    // 행 c2: strip, analysis, freshness, pending_reveal (9.2, 9.8의 4)
}

pub struct SourceView { /* 비공개 */ }   // Render, Focusable, EventEmitter<SourceViewEvent>, EventEmitter<AuthorLine>
impl SourceView {
    pub fn new(services: SourceServices, id: DocumentId, appearance: Entity<UiAppearance>, tab_index: isize,
        window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn document(&self) -> DocumentId;
    pub fn perform(&mut self, action: EditorAction, window: &mut Window, cx: &mut Context<Self>) -> Result<(), SourceViewError>;
    pub fn reveal(&mut self, target: &NavTarget, window: &mut Window, cx: &mut Context<Self>) -> Result<(), SourceViewError>;
    pub fn frame(&self, cx: &App) -> SourceViewFrame;
    // 5단계(아래 「뒤에 바뀜」). BreakpointError, BreakpointRow는 hbs_workspace의 것
    pub fn toggle_current_breakpoint(&mut self, cx: &mut Context<Self>) -> Result<(), BreakpointError>;
    pub fn breakpoint_rows(&self) -> Arc<[BreakpointRow]>;
    // FX-UI1(아래 「뒤에 바뀜」)
    pub fn share_selection(&mut self, cx: &mut Context<Self>);
    // FX-REPLAY(「꾸러미 FX-UI1b (물결 2)」의 「계획 재생의 자리」). LocalizedText는 hbs_schema::language의 것
    pub fn set_plan_position(&mut self, line: Option<LineId>, words: Option<LocalizedText>, cx: &mut Context<Self>);
    pub fn plan_position(&self) -> (Option<LineId>, Option<SharedString>);
}
```

- **넓힘의 자리**(계획 G-14). `SourceServices`는 비공개 필드와 생성자를, `SourceViewFrame`은 비공개 필드와 접근자를 갖고(기록은 뷰만 만든다), 알림과 오류의 두 열거는 `#[non_exhaustive]`다. 그래서 행 c2가 서비스, 기록, 갈래를 더해도 쓰는 쪽(조립)의 코드가 깨지지 않는다. 조립은 알림과 오류의 갈래를 짜 맞추지 않고 `Display`의 글을 쓴다(4절). `SourceViewEvent`는 갈래가 하나이고 `#[non_exhaustive]`가 아니다: 2부도 사건을 더하지 않는다(계획 5.3), 그리고 조립이 그 갈래를 남김없이 받는다.
- 행 c2가 더한 표면은 계획 5.3절의 "row c2" 묶음과 그 둘레다: `SourceServices::with_analysis`, 표 넷과 그 함수, 진단 띠와 그 글, `OutlineView`와 그 문구, 알림 갈래 셋, 기록의 2부. 9.2절이 그 자리다.
- 파일 종류를 묻는 함수는 없다. 1부의 옵션은 모든 문서에 같다(3.1의 3).
- 뒤에 바뀜: 뷰는 `SourceViewEvent` 말고 사건 `AuthorLine`도 낸다(`EventEmitter<AuthorLine>`). `SourceViewEvent`는 여전히 갈래 하나이고, 구조 편집을 청한 줄은 이 따로 된 사건으로 간다. 조립이 그 줄로 구조 편집 대화 상자를 연다(「원문의 문맥 메뉴」, main `4863b65`).
- 뒤에 바뀜: 5단계가 중단점의 표면을 더했다(main `30399e8`).
  - `toggle_current_breakpoint`는 캐럿의 줄에서 중단점을 켜고 끈다. 뷰가 쥔 판으로 `Documents::toggle_breakpoint`를 부른다. 쥔 글이 없으면 `BreakpointError::UnknownDocument`, 캐럿이 줄 바꿈으로 끝나는 글의 끝 행에 있으면 `BreakpointError::NoLine`이다. 조립이 셸의 `shell.debug.breakpoint`(`f9`)를 받으면 활성 탭의 원문 보기에 부른다.
  - `breakpoint_rows`는 gutter가 마지막으로 그린 중단점의 행이다(`Documents::shown_breakpoints`의 답).
  - `SourceNotice::Breakpoint(e)`는 gutter를 눌러 청한 켜고 끄기(위젯의 `EditorEvent::ToggleBreakpoint`)를 문서 서비스가 거절했거나, 위젯이 gutter의 표시를 받지 않았다(`BreakpointError::NoLine`)는 알림이다. 글은 `중단점 · 쓸 수 없음({이유})`(`Breakpoint · …`)이다.
  - 시험: `tests/surface/mod.rs`의 `gutter_and_caret_share_document_breakpoints_without_dirtying_the_saved_input`.
- 뒤에 바뀜: `share_selection`은 공유 선택이 다른 문서를 가리키거나 비었을 때 캐럿의 줄을 공유 선택으로 만든다(FR-UXA-4). 조립이 그 뷰의 탭이 보이게 될 때 부른다. 공유 선택이 이미 이 문서에 있으면 그대로 둔다. 쥔 글이 없거나 캐럿이 줄 바꿈으로 끝나는 글의 끝 행에 있으면 아무것도 하지 않는다(main `f49d9bc`).

## 3. 1부의 동작 (꾸러미 S2-G2가 썼다)

### 3.1 글의 주인과 원본

1. **뷰는 글을 갖지 않는다.** 위젯의 원본(`EditorSource`)은 문서 스냅샷의 `Arc<TextDocument>`를 감싼 얇은 값이다. 줄은 `hbs_text`의 물리 줄 그대로다(`hbs_ui.md` 46.4: 첫 줄의 `start`는 BOM 뒤, `text`에는 BOM도 줄바꿈도 없음, `ending`은 `""`, `"\n"`, `"\r\n"`). `line_at`은 줄 표 위의 이분 탐색이고 글을 훑지 않는다. 원본을 만드는 일은 `Arc`의 복제이고 글을 복사하지 않는다.
2. **만들 때.** 뷰는 서비스가 쥔 그 문서의 지금 스냅샷을 원본으로 위젯을 만든다. 서비스가 그 문서를 갖지 않으면(닫혔거나 열린 적이 없다) 빈 원본으로 만든다. 그 뷰의 편집은 모두 거부되고(호스트가 `None`), `perform`과 `reveal`은 `Err(UnknownDocument)`이며, 기록의 `revision()`과 `text()`는 `None`이다. 생성자는 실패하지 않는다(계획 0절, `hbs_ui.md` 46.1).
3. **옵션.** 뷰는 위젯에 `EditorOptions::new(SOURCE_INDENT_DEFAULT, Some(SOURCE_COMMENT_PREFIX), SOURCE_DEFAULT_LINE_BREAK)`를 준다. 1부에는 분석이 없고 뷰는 해석하지 않으므로(PF-1) 파일의 들여쓰기 단위를 모른다. 그래서 1부의 사례는 모두 2칸 파일이다. 2부에서 뷰는 그 문서의 첫 분석이 오면, 그리고 단위가 바뀔 때마다 `set_options`로 그 단위를 준다(`ux.md` 4.8 "들여쓰기 폭", 설계 6.2: 처음 들여쓴 줄이 정한다). TOML 파일은 언제나 2칸이다 [출발점, OD-11]. 주석 글머리는 `.hbt`와 TOML이 같다. 위젯은 파일 종류를 모른다(`hbs_ui.md` 46.13).
4. `Focusable`은 위젯의 포커스 핸들을 준다. 뷰를 포커스하면 위젯의 글에 포커스가 간다.

### 3.2 편집의 길

1. **`EditorHost::edit(request)`** → `Documents::edit(id, base, patches, merge)`. `base`는 위젯이 쥔 원본의 판, `patches`는 요청의 편집 그대로(범위와 글), `merge`는 요청의 `continues`가 참일 때, 그때만 `WithPrevious`다(`hbs_ui.md` 46.7, `hbs_workspace.md` 5절의 3). 서비스가 받으면 새 스냅샷의 원본을 같은 호출에서 돌려준다. 서비스가 거부하면(`EditFailure`의 어느 갈래든) `None`이다: 위젯은 원본, 선택, 스크롤을 그대로 두고 `Rejected(Refused)`를 보내며, 뷰는 그것을 알림으로 낸다(3.5). 서비스의 거부 갈래는 알림에 실리지 않는다.
2. **`EditorHost::history(step)`** → `Documents::undo` 또는 `redo`. 답의 `changed`는 새 스냅샷의 `last_change.span.new`다. `NothingToUndo`, `NothingToRedo`와 그 밖의 실패는 `None`이다: 위젯은 아무것도 바꾸지 않고 아무것도 보내지 않는다(`hbs_ui.md` 46.7).
3. **줄 옮기기.** 1부에서 `MoveLines` 요청은 그 바이트 편집으로 적용한다(`line_move`를 쓰지 않는다). 2부에서는(OD-9 a) `line_move`가 있는 요청을 `Documents::move_lines`로 보내 옮긴 줄이 `LineId`를 지킨다. 바이트는 어느 길이든 같고, 1부가 단언하는 것은 바이트뿐이다(계획 G-16).
4. **다시 들어가지 않는다.** 위젯은 `SourceView` 엔티티가 갱신되는 동안 호스트를 부른다(`perform`, 뷰 안에서 보내는 키). gpui는 갱신 중인 엔티티를 다시 읽거나 갱신하면 panic하므로(`hbs_workspace.md` 5절의 9), 호스트의 상태(위젯이 쥔 판과 글, 호스트가 낸 판)는 호스트와 뷰가 함께 쥐는 공유 칸에 있고 `SourceView` 엔티티에 있지 않다. 호스트는 `Documents`만 갱신하고 `SourceView`도 위젯도 읽거나 갱신하지 않는다.
5. **먼저 보인다.** 친 글자는 호스트가 같은 호출에서 돌려준 원본으로 다음 그림에 그려진다. 배경의 어떤 결과보다 먼저다(`ux.md` 4절, R3).

### 3.3 밖에서 온 변경

1. 뷰는 `Documents`의 사건을 구독한다(`cx.observe`가 아니다, OD-15).
2. **위젯이 쥔 판까지의 `Changed`.** 한 문서의 판은 바뀔 때마다 오른다(`hbs_text`의 `Revision`). 그래서 판이 위젯이 쥔 판과 같거나 그보다 앞인 `Changed`는 위젯이 이미 쥔 판(호스트가 낸 판)이거나 이미 지나간 판이다: 한 갱신 안에 호스트의 요청이 둘일 수 있다(여러 줄 선택 위에서 시작한 조합의 지우기와 확정, `hbs_ui.md` 46.10). 뷰는 아무것도 하지 않는다. 호스트는 자기가 낸 판을 따로 기억하지 않는다: 판의 차례가 그 일을 한다(꾸러미 S2-G2의 읽기, 결정 15절).
3. **위젯이 쥔 판보다 뒤의 판의 `Changed`**: 호스트가 내지 않은 판이다(폼 편집, 다시 읽기, 다른 곳에서 받아들인 제안). `snapshot.last_change.before`가 위젯이 쥔 판이면 `set_source(새 원본, Replaced { old: span.old, new: span.new })`다. 위젯이 선택과 스크롤을 옮긴다(`hbs_ui.md` 46.9). 두 갈래는 `Reset`이다:
   - 원인이 `Reload`이고 `span.old`가 쥔 글 전체(`0..길이`)인 변경: 다른 글로 읽는다. 캐럿은 글의 처음으로 간다(계획 5.3의 2).
   - `before`가 위젯이 쥔 판이 아닌 변경(그 사이의 판을 받지 못했다): `span`은 `before`의 글에 대한 쌍이라 쥔 글에 맞지 않는다.
4. 위젯이 `Replaced`의 쌍을 거부하면(`Input(InvalidRange)`) 뷰는 같은 원본을 `Reset`으로 준다(`hbs_ui.md` 46.9: "그때 주인은 Reset을 준다").
5. **`Closed { id }`.** 뷰는 마지막 글을 그대로 보이고 그 뒤의 편집을 모두 거부한다. `perform`과 `reveal`은 `Err(UnknownDocument)`다. 조립은 탭과 뷰를 먼저 없애고 문서를 닫으므로(계약 49) 보통은 오지 않는다.
6. 저장의 사건(`Saved`, `SaveFailed`), `Reloaded`, `ReloadFailed`, 다른 문서의 사건에는 뷰가 아무것도 하지 않는다. 저장 안 됨과 저장 중의 표시는 조립의 몫이다(계약 49).

### 3.4 찾기와 바꾸기

1. **찾기.** `FindRequested(request)`가 오면 뷰는 그 요청의 세대에 위젯이 쥐었던 글에서 배경 실행기로 찾고(1 ms를 넘을 수 있다, PF-3) 전경에서 `set_find_matches(&request, matches)`로 답한다. 늦은 답은 위젯이 무시한다(`Ok(false)`, `hbs_ui.md` 46.11). 뷰는 답을 고치거나 거르지 않는다. 그래서 답이 오기 전의 막대는 `찾는 중`이다(위젯의 규칙).
   - 읽기(S2-G2). 요청을 받은 때 위젯이 이미 다른 원본을 쥐었으면(위젯의 세대가 요청의 세대가 아니면) 뷰는 그 요청에 답하지 않는다. 그 세대의 글을 뷰가 쥐지 않고, 위젯은 원본을 받을 때마다 지금 세대로 다시 묻는다(46.11).
2. **맞추는 규칙** [출발점, 계획 5.3의 4].
   - 글자 그대로다. 정규식, 낱말 단위, 선택 안에서만 찾기는 없다(`ux.md` 4.4, 4.1).
   - 유니코드 스칼라 단위다(WU-7). 일치 범위는 그 글의 바이트 범위이고 스칼라 경계 위에 있다.
   - 대소문자를 가리지 않을 때(`case_sensitive`가 거짓) 스칼라마다 소문자 하나로 바꾸어 견준다. 소문자가 스칼라 하나인 글자는 그 소문자로, 소문자가 스칼라 둘 이상인 글자(`İ` U+0130의 소문자는 `i̇` 둘이다)는 그 글자 자신으로 견준다. 그래서 검색어와 일치는 스칼라 수가 같다. 가릴 때는 스칼라를 그대로 견준다.
   - 왼쪽에서부터 찾고 일치는 겹치지 않는다. 다음 찾기는 앞 일치의 끝에서 시작한다(`aaa`에서 `aa`는 `0..2` 하나).
   - BOM은 찾지 않는다. 찾기는 첫 줄의 `start`(BOM 뒤)부터다. BOM은 캐럿의 자리가 아니다(`hbs_ui.md` 46.5).
   - 검색어에는 줄바꿈이 없다(키트의 한 줄 입력이 거부한다). 그래서 일치는 CRLF를 쪼개지 않는다.
   - 일치가 `FIND_MATCHES_MAX`(10 000)개를 넘으면 앞의 `FIND_MATCHES_MAX`개를 `complete: false`로 보낸다(`hbs_ui.md` 46.11). 아니면 `complete: true`다.
3. **바꾸기.** `ReplaceRequested(request)`는 그 요청의 세대(`request.find.generation`)의 편집 하나가 된다.
   - `Active(range)`: `edit(generation, [range → replacement], Replace, None)`.
   - `All`: 그 세대의 글에서 위 규칙으로 찾은 일치 **모두**를 바꾸는 편집 하나: `edit(generation, edits, ReplaceAll, None)`. `FIND_MATCHES_MAX`에 묶이지 않는다. 그 상한은 막대가 받는 답 하나의 것이다. 되돌리기 한 번이다(`ux.md` 4.4). 일치는 배경에서 찾고 편집은 전경에서 한다.
   - 그 사이 글이 바뀌어 위젯이 `Err(Stale)`로 거부하면 아무것도 바뀌지 않고, 뷰는 `Notice(Rejected(Stale))`를 낸다. 호출이 돌려받은 `Err`는 `Rejected`로 다시 오지 않기 때문이다(`hbs_ui.md` 46.13). 서비스가 거부한 편집(`Ok(false)`)은 위젯이 `Rejected(Refused)`로 보내므로 뷰가 따로 내지 않는다.
   - 읽기(S2-G2). `All`을 받은 때 위젯의 세대가 이미 그 요청의 것이 아니면 일치를 찾을 글을 뷰가 쥐지 않는다. 뷰는 편집을 만들지 않고 같은 알림 `Notice(Rejected(Stale))`를 낸다: 위젯이 그 세대의 편집에 주는 답이다.

### 3.5 알림

1. 위젯의 `Rejected(e)`는 `SourceViewEvent::Notice(SourceNotice::Rejected(e))`, `RenderFailed(글)`은 `Notice(RenderFailed(글))`이다. 받은 차례로, 하나도 거르지 않는다(ER-4).
2. 뷰 자신의 호출이 위젯에서 돌려받은 `Err`(3.4의 3)도 `Notice(Rejected(e))`다.
3. 위젯의 `CompletionRequested`는 완성의 길이다(9.5). 분석 서비스가 없는 뷰에서 `typed: false`(완성을 보이는 키)는 알림 `CompletionUnavailable(NoAnalysis)`이고, `typed: true`에는 아무것도 내지 않는다: 글자로 띄운 완성은 쓸 수 없으면 조용하다(`ux.md` 4.8). `QuickFixRequested`, `MenuAccepted`, `MenuDismissed`는 분석 서비스가 있는 뷰에만 온다(9.5, 9.6): 분석 서비스가 없는 뷰는 표시도 메뉴도 주지 않는다. 1부의 단계 표지 `Notice(NotInThisStage)`는 S2-G9가 지웠다.
4. 뷰는 알림을 그리지 않는다. 조립이 메시지 항목에 보인다(계획 7.4의 7). 글은 4절이다.

### 3.6 `perform`

1. 키 표의 동작을 키 없이 위젯에 시킨다(`DocumentEditor::perform`, 규칙은 키와 같다). 위젯의 `Err(e)`는 `Err(Editor(e))`다. 주인이 요청을 거부하면 위젯이 `Rejected(Refused)`를 보내고 호출은 `Ok(())`다(`hbs_ui.md` 46.9).
2. 문서가 서비스에 없으면 `Err(UnknownDocument)`이고 위젯에 아무것도 시키지 않는다.
3. `ShowCompletions`는 다른 동작처럼 위젯에 시키고, 위젯이 보내는 `CompletionRequested { typed: false }`에 뷰가 답한다(9.5). 분석 서비스가 없는 뷰에서 그 답은 알림 `CompletionUnavailable(NoAnalysis)`이고 호출은 `Ok(())`다. 분석 서비스가 없는 뷰는 표시를 주지 않으므로 `NextDiagnostic`과 `PreviousDiagnostic`은 아무 일도 없고 `ShowQuickFixes`는 `Err(Editor(NoFixUnderCaret))`다(`hbs_ui.md` 28.7). 분석 서비스가 있는 뷰는 표시를 주므로 그 셋은 키트의 규칙대로 표시 사이를 옮기고 빠른 수정을 묻는다(9.6). 1부의 단계 표지 `Err(NotInThisStage)`는 S2-G9가 지웠다.
4. 조립의 편집기 명령(`편집기: 찾기`, `편집기: 바꾸기`)이 이 함수를 부른다(계약 49).

### 3.7 `reveal`

1. 캐럿(또는 선택)을 놓고(`set_selection`) 그 자리를 드러낸다(`DocumentEditor::reveal`, 여백은 `hbs_ui.md` 46.12). 포커스는 옮기지 않는다: 탭을 활성으로 하고 뷰에 포커스를 주는 것은 셸과 조립이다(계약 48, 49).
2. `Start`: 글의 첫 자리(첫 줄의 `start`, 빈 글은 0)에 캐럿.
3. `Line(id)`: 위젯이 쥔 글에서 그 id의 줄의 첫 비지 않은 칸에 캐럿. 첫 비지 않은 칸은 줄의 머리 공백(빈칸 U+0020과 탭 문자, `hbs_ui.md` 46.5) 뒤다. 줄이 머리 공백뿐이면 그 내용의 끝이다.
4. `Range { range, revision }`: `revision`이 `None`이거나 위젯이 쥔 판이면 그 범위를 앞 방향으로 고른다(닻은 시작, 캐럿은 끝. 찾기의 활성 일치와 같다, `hbs_ui.md` 46.11). 두 끝이 캐럿의 자리(`hbs_ui.md` 46.5)가 아니거나 끝이 시작보다 앞이면 없는 범위다. `revision`이 다른 판이면 1부의 뷰는 그 판의 글을 갖지 않아 위치를 옮길 수 없으므로 없는 범위로 다룬다(`hbs_workspace.md` 27.6의 4: "옮길 수 있으면 그 줄을 드러내고 아니면 알린다").
5. **없는 줄이나 범위**: `Notice(TargetGone)`. 캐럿과 스크롤은 그대로이고 호출은 `Ok(())`다.
6. `Test(key)`: 분석이 필요하다. 규칙은 9.8의 1이다(계획 5.3의 12: 하나의 기다리는 드러내기, 지금 분석에 대해서만 `TargetGone`). 분석 서비스가 없는 뷰는 `Start`를 드러내고 `TargetGone`을 낸다. 문서는 언제나 열린다(조립, 계약 49). 1부의 `Start`와 단계 표지 `Notice(NotInThisStage)`(계획 5.3의 7)는 S2-G9가 9.8의 1로 바꾸었다.
7. **오류.** 문서가 서비스에 없으면 `Err(UnknownDocument)`다. 위젯의 `Err`(조합 중의 `Input(Composing)` 같은 것)는 `Err(Editor(e))`이고 아무것도 바뀌지 않는다. 뷰는 조합을 대신 확정하지 않는다.

### 3.8 그리기, 비용, 기록

1. `render`는 위젯 하나를 그린다. 뷰는 `render` 안에서 해석, 정렬, 문서 크기에 비례하는 일을 하지 않는다(PF-1).
2. 1 ms를 넘을 수 있는 일(찾기, 모두 바꾸기의 일치)은 배경 실행기로 간다(PF-3). 편집은 서비스의 편집처럼 전경에서 동기다(`hbs_workspace.md` 3.12). 늦은 배경 결과는 위젯이 세대로 거부하거나(찾기) 뷰가 버린다(G-10).
3. `frame(cx)`는 마지막 그림의 기록이다. 화면을 읽은 것이 아니다(`hbs_ui.md` 46.1). 위젯의 기록의 복제(그린 줄 수에 비례)와 쥔 글의 `Arc`다.

| `SourceViewFrame` | 기록 |
|---|---|
| `document()` | 뷰를 만든 문서 |
| `revision()`, `text()` | 위젯이 쥔 원본의 판과 글. 뷰가 문서의 글을 보이지 않으면(3.1의 2) 둘 다 `None` |
| `generation()` | 위젯의 원본 세대(`DocumentEditor::generation`). 문서의 판이 아니다 |
| `selection()` | 위젯의 선택(`text()`의 바이트 위치) |
| `editor()` | 위젯의 마지막 그림의 기록(`DocumentEditor::frame`, `hbs_ui.md` 46.12와 28) |

## 4. 알림과 오류의 글

`SourceNotice::text(언어)`와 `SourceViewError::text_in(언어)`의 글이다(아래는 한국어 판. 언어 없는 한국어 `Display`는 S7-LANG4가 지웠다). 보이는 곳(조립의 메시지 항목, 계약 49)은 이 글을 창의 언어로 아이콘과 함께 보이고 갈래를 짜 맞추지 않는다. 모두 메시지이고 상태 라벨이 아니다(`ux.md` 3절: 2단계 원문 뷰의 문구는 메시지이고 글자 그대로는 계약 문서가 싣는다).

| 값 | 글 | 뜻 |
|---|---|---|
| `SourceNotice::Rejected(e)` | 같은 언어의 `e.message_in`(키트의 글, `hbs_ui.md` 46.3, 28.8) | 위젯이 입력을 거부했거나 주인(서비스)이 요청을 거부했다 |
| `SourceNotice::RenderFailed(글)` | 받은 글 그대로 | 위젯이 글을 그리지 못했다 |
| `SourceNotice::TargetGone`, `NOTICE_TARGET_GONE` | `가려는 자리가 글에 없음` | 드러내기가 가리킨 줄이나 범위가 뷰가 보이는 글에 없다(3.7의 5). [출발점] |
| `SourceViewError::UnknownDocument`, `ERROR_UNKNOWN_DOCUMENT` | `문서가 열려 있지 않음` | 서비스가 뷰의 문서를 갖지 않는다(3.1의 2, 3.3의 5). [출발점] |
| `SourceViewError::Editor(e)` | 같은 언어의 `e.message_in` | 위젯이 호출을 거부했다 |

- `[출발점]`의 두 글은 계획, 결정, `ux.md`가 정하지 않아 행 c1이 정했다(11절의 요청 1). 바꾸는 일은 상수, fixture의 사본, 이 표를 함께 고치는 계약 변경이다.
- 알림은 줄 하나의 글이다. 키트의 글(`Rejected`, `RenderFailed`)은 키트가 준 그대로다.

## 5. 호출자의 의무

- 앱의 키 바인딩을 모두 문맥과 함께 등록하고 키트의 보호(`install_text_input_keymap`)를 마지막에 한 번 설치한 뒤에 뷰를 만든다(`hbs_ui.md` 46.13).
- 뷰는 `Documents`의 `Opened { id }`나 `Created { id }` 뒤에 그 id로 만든다. `SourceServices`에는 그 문서를 연 `Documents`를 준다. 한 문서에 뷰 하나(탭 하나)는 조립의 규칙이다(계약 49).
- 문서를 닫기 전에 그 뷰를 없앤다(계약 49의 탭 닫기). 저장, 닫기, 다시 읽기, 덮어쓰기는 조립이 서비스로 한다.
- `SourceViewEvent::Notice`를 구독해 보이고, `perform`과 `reveal`의 `Err`를 보인다(4절의 글). 알림은 뷰가 보이지 않는다(ER-4).
- 뷰는 전경에서 부른다. 뷰를 갱신하는 동안 같은 뷰를 다시 갱신하지 않는다(gpui가 panic한다).
- `frame`은 시험과 조립의 기록이다. 그것으로 위젯을 고치지 않는다.

## 6. 호출자가 가정하면 안 되는 것

- 뷰가 저장하거나 닫는다. 뷰가 알림을 보인다. 개요가 탭을 따른다(2부: 공유 선택을 따른다).
- `perform`의 `Ok`가 글이 바뀌었다는 뜻이다(주인의 거부는 `Rejected`로 알린다). `reveal`의 `Ok`가 그 자리에 갔다는 뜻이다(`TargetGone`은 알림이다).
- 서비스가 거부한 편집의 갈래(`EditFailure`)가 알림에 실린다.
- 1부의 들여쓰기 폭이 그 파일의 단위다. 뷰가 파일 종류를 안다.
- 모두 바꾸기가 막대의 상한(`FIND_MATCHES_MAX`)까지만 바꾼다.
- 기록이 화면의 그림이다. `generation()`이 문서의 판이다. 다른 곳의 변경이 사건 전에 기록에 보인다.
- 알림과 오류의 갈래가 지금 것뿐이다(`#[non_exhaustive]`). 글이 판마다 같다(키트의 글은 키트의 것이다).

## 7. 이 단계의 자리

행 c1의 자리는 계획 G-1의 단계 표지(`NotInThisStage`, 글 `이 단계에 없음`)다.

| 표면 | 행 c1의 본문 | S2-G2 | S2-G9 |
|---|---|---|---|
| 상수 다섯, `SourceServices::new`, `SourceView::document`, 두 열거의 `Display`, `SourceViewFrame`의 접근자 | 동작한다 | - | - |
| `SourceView::new` | 받은 것을 쥐고 `tab_index`로 포커스 핸들을 만든다. 위젯을 만들지 않고 단계 표지의 글을 그린다 | 3.1~3.5 | 2부 |
| `perform`, `reveal` | `Err(NotInThisStage)`, 아무것도 바꾸지 않는다 | 3.6, 3.7 | `ShowCompletions`(계획 5.3의 9), `Test`(5.3의 12) |
| `frame` | 문서, 글 없음(`None`), 세대 0, 0의 캐럿, 빈 위젯 기록 | 3.8 | 2부의 기록 |
| `Focusable` | 뷰의 핸들 | 위젯의 핸들 | - |
| 알림 | 내지 않는다 | 3.5 | 2부 |
| `SourceViewError::NotInThisStage`, `SourceNotice::NotInThisStage` | 위의 자리 | 1부의 자리 셋에 남는다(3.5의 3, 3.6의 3, 3.7의 6) | 지웠다 |
| 2부의 표면(9.2) | 행 c2: 9.12의 표 | - | 9.12 |

- 단계 표지를 보는 시험은 그 표지를 지우는 꾸러미의 시험 폴더에만 있다(결정 9절): 행 c1의 것은 `tests/part1/`에 있었고 S2-G2가 새 동작의 시험으로 다시 썼다. S2-G2 뒤에 남는 1부의 자리 셋과 개요 패널의 자리를 보는 시험은 행 c2가 `tests/part2/`에 두었고 S2-G9가 새 동작의 시험으로 다시 썼다(9.14). S2-G9 뒤에 이 크레이트에는 단계 표지가 없다. fixture(`src/fixtures/**`), fixture 시험(`tests/fixture/**`), 표면 시험(`tests/surface/**`), 시험 틀(`tests/support/**`)은 표지도 그 글도 부르지 않고 단계 끝까지 참인 것만 단언한다(계획 G-16). 이 절은 이 단계의 자리를 적은 기록이고 S2-G9 뒤의 문서 정리가 고친다.

## 8. fixture, 시험 대상, 시험 틀, 사례 목록

**fixture**(`src/fixtures/`, 기능 `fixtures` 뒤. 이름은 `tests/`와 `src/fixtures/` 안에서만 부른다, `tools/README.md` "Fixture paths"). 행 c1이 `part1.rs`를 썼고 물결 꾸러미는 고치지 않는다(계획 8.1). 행 c2가 `scenario.rs`와 `widget.rs`를 더했다(9.11).

| 값(`fixtures::part1`) | 담은 것 | 시험(`tests/fixture/`) |
|---|---|---|
| `expected_part1_values()` | 상수 다섯의 손으로 쓴 사본 | 사본 시험: 제품 상수와 같다 |
| `part1_quotes()` | 옵션 셋을 말하는 문장과 그 문서, 제목: 설계 6.2절의 "도구는 2칸을 쓴다."와 `#`의 주석, `ux.md` 4.8의 2칸 둘, `ux.md` 4.2의 LF | 근거 시험: 문장이 그 문서(`include_str!`)의 그 제목 아래에 있고 사본의 값을 말한다. 옵션마다 문장이 적어도 하나 |
| `expected_message_rows()` | 4절의 표에서 상수를 이름 붙인 두 줄의 상수 이름과 글 | 근거 시험: 이 문서(`include_str!`)의 4절 표에 그 상수의 줄이 있고 글이 같다 |

**시험 대상**(`tests/hbs_view_source.rs`의 모듈. 통합 시험 대상은 이것 하나다. 기능 `fixtures` 없이는 `compile_error!`로 멈춘다).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `support` | 시험 틀(아래, 2부의 것은 9.11)과 그 시험(`support/tests.rs`) | 행 c1, 행 c2. 물결 꾸러미는 고치지 않는다 |
| `surface` | 동작하는 것: 옵션 셋을 키트가 받음, 알림과 오류의 글, 표면의 trait, 뷰마다 자기 문서를 알림, 뷰의 포커스. `surface/part2.rs`: 9.12의 "동작한다"(표, 표시와 메뉴의 행, 띠와 그 글, 개요의 행, 2부의 알림, 분석 서비스 없는 뷰의 기록, `with_analysis`) | 행 c1, 행 c2 |
| `fixture` | 사본 시험과 근거 시험(위 표). `fixture/part2.rs`: 표 넷의 사본과 근거, 9.9의 글, 시나리오 fixture의 성질(9.11) | 행 c1, 행 c2 |
| `part1` | 아래 사례 목록(`bytes`, `editing`, `outside`, `find`, `notices`, `reveal`). 행 c1이 둔 단계 표지 시험은 S2-G2가 새 동작의 시험으로 다시 썼다 | S2-G2 |
| `part2` | 행 c2: 남은 단계 표지 넷을 보는 시험(S2-G9가 지웠다). S2-G9: 2부의 사례 목록(9.11, 9.14의 표) | 행 c2, S2-G9 |

**시험 틀**(`tests/support/mod.rs`). 공개 표면만 쓴다. 창은 gpui 시험 플랫폼의 것이고 실제 창, 실제 클립보드, OS 입력이 없다. 파일은 `hbs_testkit::scratch_dir`로 이 worktree의 `target\testkit\` 아래에만 쓴다(TS-12).

- `Scratch`: 새 스크래치 폴더. `write(조각들, 바이트)`는 폴더를 만들며 파일을 쓰고 절대 경로를 준다. `finish`는 통과한 시험의 끝에서 폴더를 지운다. `read_file(경로)`.
- `Harness<V>`: 창 하나와 부품 하나. 만들 때 키트의 보호를 설치하고(앱 바인딩은 없다), 키트의 `focus_scope` 안에 부품을 두고, 창을 활성으로 하고 그린다. 포커스는 없다. `draw`(일을 돌리고 그리고 다시 돌린다), `park`(전경과 배경의 일만 돌린다), `press(키)`(키 하나를 플랫폼처럼 보내고 **배경 일을 돌리지 않고 그리지 않는다**: 배경 결과 전의 모습을 본다), `keys(키들)`, `type_text(글)`(한 글자씩, 그 뒤 일을 돌리고 그린다), `read`, `update`, `focus`, `is_focused`, `focus_part`, `part_focused`, `set_clipboard`, `clipboard`(줄바꿈을 그대로 나른다), `resize`, `record`(엔티티의 사건 기록기 `Recorder<E>`).
- `SourceHarness`: 스크래치 폴더의 `FILE_NAMES`(한글 폴더, 빈칸이 든 파일 이름, `hbs_workspace.md` 7절) 자리에 바이트를 쓰고, 새 `Documents`로 열어 `Opened`를 기다리고, 그 문서의 `SourceView`(탭 순서 0)를 창에 둔다. `ui`(그 창의 `Harness<SourceView>`), `documents`, `navigator`, `id`, `path`, `frame`, `snapshot`, `documents(닫힘)`(서비스를 밖에서 부름), `edit_outside(패치)`(지금 판에 새 걸음), `save`(저장하고 `Saved`를 기다려 파일의 바이트를 준다. 다른 답이면 panic), `file_bytes`, `finish`.

**사례 목록**(S2-G2가 `tests/part1/`에 시험으로 썼다. 계획 G-15: 바이트는 S2-G2가 손으로 썼다). 처음 바이트는 `hbs_workspace`의 문서 fixture(`DOC_LF`, `DOC_CRLF_BOM`, `DOC_MIXED_NO_FINAL_NEWLINE`, `DOC_ODDITIES`)나 손으로 쓴 바이트다. 사례마다: 처음 바이트를 쓰고(`SourceHarness::open`), 키를 보내고, 저장하고(`save`), 파일의 바이트를 손으로 쓴 바이트와 견준다.

- **바이트**(계획 1.2 물결 1, ACC-2.10): 여러 줄 선택, `tab`, `shift-tab`, 잘라내기, 복사, CRLF가 든 여러 줄 클립보드와 LF가 든 것의 붙여넣기, 주석 켜고 끄기, 줄 옮기기(바이트만), 복제, 되돌리기, 다시 하기. 각각을 LF, CRLF, 섞인 줄바꿈, BOM, 끝 줄바꿈 없음, 한글 위에서. 줄 머리의 탭, 전각 공백과 둥근 따옴표, 병합 충돌 표식, 깨진 줄, 주석 줄. 한글과 빈칸이 든 경로(틀의 경로). 모든 `.hbt` 사례는 2칸 들여쓰기다(3.1의 3).
- **편집의 길**: 이어 친 글자가 되돌리기 한 번(`continues` → `WithPrevious`), 서비스가 거부한 편집(밖에서 고쳐 판이 바뀌기 전에 보낸 요청처럼 만들 수 있는 것)이 `Notice(Rejected(Refused))`이고 글과 선택이 그대로, 되돌릴 것이 없을 때 아무 일도 없음.
- **밖에서 온 변경**: `edit_outside`가 위젯에 `Replaced`로 가서 선택의 끝이 `hbs_ui.md` 46.9대로 옮겨 가거나 남음(기록의 `selection()`), 기록의 `revision()`과 `text()`가 서비스의 것, 친 글자가 배경 결과보다 먼저 위젯의 글에 있음(`press` 뒤의 `text()`, R3), `Closed` 뒤의 `UnknownDocument`와 거부. 다시 읽기의 두 갈래(3.3의 3)는 `Documents::reload`의 본문(꾸러미 S2-G3) 뒤에 쓸 수 있다.
- **찾기**: 글, 검색어, 대소문자 옵션, 기대 범위(한글, `İ`, 기본 다국어 평면 밖의 글자, BOM이 있는 글, 겹칠 수 있는 검색어). 답 전의 `찾는 중`(`press` 뒤의 `editor().find_status`), 답 뒤의 개수. `FIND_MATCHES_MAX`보다 많은 일치의 `complete: false`와 하한의 개수. 지난 세대의 답이 아무것도 바꾸지 않음. 하나 바꾸기와 모두 바꾸기가 각각 되돌리기 한 번이고 기대 바이트를 줌, `FIND_MATCHES_MAX`보다 많은 일치의 모두 바꾸기.
- **알림과 `perform`**: 위젯의 `Rejected`와 `RenderFailed`가 같은 차례의 알림, `perform`의 `Err(Editor(e))`(U+0000이 든 선택의 `Copy`는 `Err(Editor(ClipboardNul))`), 문서가 없을 때의 `Err(UnknownDocument)`.
- **드러내기**: `Start`, `Line`(머리 공백 뒤, 머리 공백뿐인 줄), `Range`(앞 방향 선택), 없는 줄과 범위(캐럿 자리가 아닌 끝, 뒤집힌 범위, 다른 판)의 `TargetGone`과 그대로인 캐럿.
- **S2-G2가 쓰지 못한 사례.** 위젯의 `RenderFailed`가 알림이 됨: 시험 플랫폼에서 위젯의 그리기를 실패시킬 길이 없다. 다시 읽기의 두 갈래(위 "밖에서 온 변경"): `Documents::reload`의 본문이 이 꾸러미의 base에 없다. 위젯이 `Replaced`의 쌍을 거부하는 갈래(3.3의 4): 진짜 서비스는 맞지 않는 쌍을 내지 않는다.

**측정 예**(`examples/measure/`, 꾸러미 S2-GM, 계획 10.2와 OD-25). 매니페스트의 `[[example]]` 항목(`name = "measure"`, `test = true`)은 행 c1이 썼다. 그래서 S2-GM은 매니페스트를 고치지 않는다. 행 c1의 `main.rs`는 빈 자리다. 예는 창 없이 돌고, 그 창 없는 시험이 `quality-rules.md` 1장의 보고 필드가 모두 찍히는지 본다(계획 10.2).

S2-G2의 시험이 단언하지 않는 것(계획 G-16, 10.2): 장식이 없음, 단계 표지의 알림과 오류(`NotInThisStage`), 옮긴 줄의 id, 2칸 파일이 아닌 들여쓰기 폭, 키트가 S2-G1 전에 답하는 언어 동작 셋.

## 9. 2부 (행 c2가 넓혔다)

이 절은 행 c2(꾸러미 S2-CGc2)의 몫이다. 계약 27 행 b의 분석 표면(`hbs_workspace.md` 27.29~27.37)과 계약 28의 키트 몫(`hbs_ui.md` 28) 위에 선다. 본문은 꾸러미 S2-G9가 썼다(9.12, 9.14). 1부의 표면과 동작은 바뀌지 않는다(계획 G-14): 분석 서비스 없이 지은 뷰는 1부의 뷰다(9.2의 넷째 점).

### 9.1 근거

| 이 절의 내용 | 온 곳 |
|---|---|
| 2부의 표면(분석 서비스, 표 넷, 개요 패널, 알림 갈래, 기록의 2부)과 동작(장식과 진단 띠, 완성, 빠른 수정, 개요, 테스트로 가기, 캐럿 줄) | 계획 5.3절의 "row c2"와 8~13, 결정 1절(OD-4, OD-7, OD-11, OD-32), 2절(OD-35, OD-39, OD-40) |
| 분석의 값, 사건, 신선도, 완성의 목록과 항목의 팩, 수정의 상태 | `hbs_workspace.md` 27.29, 27.31~27.35 |
| 장식, 표시, 메뉴, 메시지 띠, 진단 동작, 줄 옮기기의 행, 옵션 | `hbs_ui.md` 28.1~28.10 |
| 토큰 부류와 그 색의 대응 | `ux.md` 9절 "구문 색", `hbs_script.md` 26.1의 권하는 대응, `hbs_workspace.md` 27.32의 2 |
| 진단의 낱말, 팩의 낱말, `찾는 중`, `쓸 수 없음(이유)`, `낡음`, `저장된 내용 기준`, `제공 안 됨`, `이 버전이 모르는 값` | `ux.md` 3절, 결정 2절(OD-40), 3절, 13절, ADR 0028 |
| 빠른 수정이 있는 진단 종류 | `hbs_script.md` 24절 |
| 진단 띠, 완성, 빠른 수정, 낡은 표시의 규칙 | `ux.md` 4.8절 |
| 포커스가 없는 편집기의 완성 요청 | 결정 17절의 (c) |
| 이미 지나간 판의 `Changed`(판의 차례) | 결정 15절 |
| 시나리오, 표의 둘째 사본, 시험 틀의 넓힘, 조합 도우미 | 계획 1.2 물결 3, 5.4, 8.1, 8.2, 결정 13절, 15절 |
| 넘어온 것 | 결정 13절("To S2-CGc2"), 15절, 17절 |

### 9.2 표면 (행 c2)

2절의 표면에 더한 것이다. 파생 trait은 2절의 규칙과 같다. `Analysis`, `AnalysisError`, `AnalysisKey`, `CheckLayer`, `CompletionItem`, `DocumentAnalysis`, `DocumentId`, `Finding`, `FixState`, `Freshness`, `ItemPack`, `LayerReason`, `OutlineEntry`, `OutlineKind`, `PackNote`, `TestKey`, `TokenClass`는 `hbs_workspace`의 것, `Severity`는 `hbs_schema`, `FixRefusal`은 `hbs_script`, `PackState`는 `hbs_catalog`, `Mark`, `MarkStyle`, `MenuItem`, `TokenKind`, `TreeFrame`은 `hbs_ui`, `LineId`는 `hbs_text`의 것이다.

```rust
impl SourceServices { pub fn with_analysis(self, analysis: Entity<Analysis>) -> Self; }       // 진짜

// 표(tables.rs, 9.3). 모두 진짜이고 순수하다
pub const SEVERITY_LABELS: [(Severity, StatusWord); 4];   // ux.md 3의 선언된 짝(S7-LANG2)
pub const QUICK_FIX_TITLES: [(&str /* 진단 종류의 철자 */, UiPhrase /* 두 언어의 제목 */); 7];
pub fn quick_fix_title_in(lang: UiLanguage, kind: &str) -> &str;
pub const HELP_NOT_GIVEN: &str;                                          // "제공 안 됨"
pub fn token_kind(class: &TokenClass) -> Option<TokenKind>;
pub fn mark_style(severity: Severity) -> MarkStyle;
pub fn severity_label_in(lang: UiLanguage, severity: Severity) -> &'static str;
pub fn offers_fix(finding: &Finding) -> bool;
pub fn finding_mark_in(lang: UiLanguage, finding: &Finding) -> Mark;
pub fn completion_menu_item_in(lang: UiLanguage, item: &CompletionItem) -> MenuItem;
pub fn quick_fix_menu_item_in(lang: UiLanguage, kind: &str) -> MenuItem;

// 진단 띠와 그 글(strip.rs, 9.4, 9.9). 모두 진짜이고 순수하다
pub const STRIP_PENDING, NO_ANALYSIS, UNKNOWN_VALUE, ITEM_PACK_UNKNOWN, SAVED_BYTES: &str;
pub const LAYER_NAMES: [(CheckLayer, UiPhrase); 3];       // Text / 텍스트, ...
pub enum StripKind { Pending, Count(Severity), Unavailable(CheckLayer), Stale(CheckLayer), Pack, VerifiedPack,
    UnsavedInputs }   // + Copy. VerifiedPack: 계약 변경 S3-CS 수정 회차
pub struct StripItem { pub kind: StripKind, pub text: SharedString }
pub fn strip_items_in(lang: UiLanguage, analysis: Option<&DocumentAnalysis>, freshness: [Freshness; 3], unsaved: &[Arc<Path>]) -> Vec<StripItem>;
pub fn layer_name_in(lang: UiLanguage, layer: CheckLayer) -> &'static str;  pub fn layer_reason_text_in(lang: UiLanguage, reason: &LayerReason) -> String;
pub fn count_text_in(lang: UiLanguage, severity: Severity, count: usize) -> String;
pub fn unavailable_text_in(lang: UiLanguage, layer: CheckLayer, reason: &LayerReason) -> String;  pub fn stale_text_in(lang: UiLanguage, layer: CheckLayer) -> String;
pub fn pack_state_word_in(lang: UiLanguage, state: PackState) -> Option<&'static str>;  pub fn pack_note_text_in(lang: UiLanguage, note: &PackNote) -> Option<String>;
pub fn item_note_in(lang: UiLanguage, pack: &ItemPack) -> Option<String>;  pub fn unsaved_inputs_text_in(lang: UiLanguage, paths: &[Arc<Path>]) -> Option<String>;

// 알림(notice.rs, 9.9). SourceNotice에 갈래 셋
// SourceNotice::CompletionUnavailable(CompletionUnavailable), FixRefused(FixRefusal), FixStale
#[non_exhaustive] pub enum CompletionUnavailable { NoAnalysis, Refused(AnalysisError) }   // 이유는 reason_in(언어)(S7-LANG4)

// 기록의 2부(view.rs, 9.8의 표). SourceViewFrame에 접근자 넷
impl SourceViewFrame {
    pub fn strip(&self) -> &[StripItem];  pub fn analysis(&self) -> Option<&AnalysisKey>;
    pub fn freshness(&self) -> Option<[Freshness; 3]>;  pub fn pending_reveal(&self) -> Option<&TestKey>;
}

// 개요 패널(outline.rs, 9.7)
pub const OUTLINE_TITLE, OUTLINE_EMPTY, OUTLINE_NO_DOCUMENT, OUTLINE_PENDING, OUTLINE_STALE, OUTLINE_NO_ANALYSIS: &str;
#[non_exhaustive] pub enum OutlineState { NoAnalysis, NoDocument, Pending, Empty, Rows }   // + Copy, Hash. 행 c2의 단계 표지 갈래는 S2-G9가 지웠다
pub struct OutlineRow { pub entry: usize, pub depth: u32, pub label: SharedString, pub kind: OutlineKind, pub line: LineId }
pub fn outline_rows_in(lang: UiLanguage, outline: &[OutlineEntry]) -> Vec<OutlineRow>;     // 진짜
pub struct OutlineFrame { pub state: OutlineState, pub document: Option<DocumentId>, pub message: Option<SharedString>,
    pub stale: bool, pub rows: Arc<[OutlineRow]>, pub caret_row: Option<usize>, pub tree: Option<TreeFrame> }
pub enum OutlineEvent { Refused(hbs_ui::tree::TreeError) }  // 키트의 거절 값. 조립이 알림의 글을 두 언어로 짓는다(UXR-L2, 리뷰 I9)
pub struct OutlineView { /* 비공개 */ }                                  // Render, Focusable, EventEmitter<OutlineEvent>
impl OutlineView {
    pub fn new(services: SourceServices, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn frame(&self, cx: &App) -> OutlineFrame;
}
```

- **넓힘의 자리.** 알림, 오류, `CompletionUnavailable`, `OutlineState`는 `#[non_exhaustive]`다. 조립은 알림의 글을 창의 언어로 쓰고(`text`) 갈래를 짜 맞추지 않는다(4절). `SourceViewFrame`은 비공개 필드와 접근자이고, `SourceViewEvent`와 `OutlineEvent`는 넓히지 않는다(조립이 남김없이 받는다).
- **분석 서비스 없는 뷰.** `SourceServices::new`만으로 지은 뷰는 1부의 뷰다: 장식, 진단 띠, 개요가 없고 기록의 2부는 비었다(`strip()`이 비었고 나머지 셋이 `None`). 완성을 보이는 동작(`ShowCompletions`, 그 키, 조립의 명령)은 알림 `CompletionUnavailable(NoAnalysis)`이고 글자로 띄운 완성은 조용하다(9.5). 그런 서비스로 지은 개요 패널은 `OutlineState::NoAnalysis`와 `OUTLINE_NO_ANALYSIS`를 보인다. 조립은 분석 서비스가 있을 때 언제나 그것을 준다(`hbstudio.md` 49.23).
- **`with_analysis`**는 같은 작업공간의 분석 서비스를 더한 서비스를 돌려준다(두 번 부르면 뒤의 것). 뷰와 패널은 그 서비스의 사건을 구독한다(`cx.observe`가 아니다, OD-15).
- **시험의 이음매.** `hbs_view_source::fixtures::widget::editor_of(&SourceView) -> Entity<DocumentEditor>`는 뷰의 위젯을 시험 틀에 준다. 입력기의 걸음(`mark`, `commit`, `unmark`)은 위젯의 입력 처리기를 부르는데, 뷰는 위젯을 내주지 않고(계획 G-8) gpui의 시험 플랫폼에는 공개된 입력기 입구가 없다(결정 15절). 기능 `fixtures` 뒤에 있고 시험만 이름 부를 수 있다(`tools/README.md` "Fixture paths"). 제품 코드는 위젯에 닿지 않는다.

### 9.3 표: 토큰 부류, 표시, 낱말, 수정의 제목

**토큰 부류 → 색의 종류**(`token_kind`). `None`은 `editor.foreground`다(토큰 범위 밖의 글과 같다). `.hbt`의 대응은 `hbs_script.md` 26.1이 권하는 것 그대로다.

| 부류 | 종류 |
|---|---|
| `Script(Keyword)` | `Keyword` |
| `Script(Role)`, `Script(Argument)`, `Script(Name)` | `Name` |
| `Script(Member)` | `Command` |
| `Script(Number)`, `Script(Unit)`, `Script(Word)` | `Literal` |
| `Script(Text)`, `Script(Title)` | `Text` |
| `Script(Comment)` | `Comment` |
| `Script(Type)`, `Script(Reference)`, `Script(Operator)`, `Script(Broken)` | `None` |
| 이 판이 모르는 `Script` 부류(계약 22의 열거는 `#[non_exhaustive]`) | `None`: 색은 아무것도 주장하지 않는다 |
| `Toml(TableKey)` | `Keyword`(`ux.md` 9의 "표 머리") |
| `Toml(Key)` | `Name` |
| `Toml(Text)` | `Text` |
| `Toml(Integer)`, `Toml(Bool)`, `Toml(Other)` | `Literal` |

- 여섯 종류가 모두 어느 부류의 색이다. TOML에는 주석의 부류가 없다(나무가 주석의 범위를 주지 않는다, B-3 (a)).
- 읽기 [출발점]: `Unit`은 "단위 붙은 수"의 단위라 `Literal`이다. `Word`는 값 자리의 맨 낱말이라 값으로 넘긴 역할이나 핸들도 `Literal`이다(부류가 그 둘을 가르지 않는다. 철자에서 추측하지 않는다). `TableKey`는 표 머리만이 아니라 점으로 이은 키와 줄 안 표의 키도 든다(`hbs_workspace.md` 27.32의 2). `Other`(실수, 날짜)는 값이다.

**심각도 → 표시의 모양과 낱말**(`mark_style`, `SEVERITY_LABELS`, `severity_label`). 모양은 같은 이름의 상태 토큰이고(`ux.md` 9), 낱말은 `ux.md` 3의 축 "진단"과 고정 문구 `풀리지 않음`이다(OD-40). 판정 축의 `오류`는 쓰지 않는다.

| 심각도 | 모양 | 낱말 |
|---|---|---|
| `Error` | `Error` | `문제` |
| `Warning` | `Warning` | `경고` |
| `Unresolved` | `Unresolved` | `풀리지 않음` |
| `Hint` | `Hint` | `힌트` |

- 풀리지 않은 줄은 계획을 거부한다. 원문과 Command, Problems는 같은 물음표 아이콘과 심각도 색을 쓴다. 편집기 진단 띠에는 계획이 낸 원문을 표시하며 심각도 낱말은 아이콘의 툴팁에서 읽는다.
- `SEVERITY_LABELS`의 차례가 띠의 수의 차례다(9.4).

**빠른 수정의 제목**(`QUICK_FIX_TITLES`, `quick_fix_title`). 수정이 있는 종류는 일곱이다: `hbs_script.md` 24절의 스크립트 수정 여섯과, 계획의 진단 `unconverted-line`의 다시 변환 하나(꾸러미 CSVD-G. 패치는 `hbs_plan::scenario_csv::reconvert`). 제목은 [출발점]이다(OD-32 (a)). 행이 없는 종류는 그 종류의 철자로 보인다(FB-2).

| 종류 | 제목 |
|---|---|
| `tab-in-indent` | `줄 머리의 탭을 모두 공백으로 바꾸기` |
| `tab-in-line` | `줄 안의 탭을 공백으로 바꾸기` |
| `space-not-ascii` | `특수 공백을 ASCII 공백으로 바꾸기` |
| `quote-not-ascii` | `따옴표를 ASCII 따옴표로 바꾸기` |
| `unit-not-ascii` | `단위를 ASCII 글자로 쓰기` |
| `window-not-attached` | `창을 한 단계 들여 쓰기` |
| `unconverted-line` | `이 줄 다시 변환` (꾸러미 CSVD-G, 아래 「CSV 초안의 화면」) |

**표시와 메뉴의 행.**

- `finding_mark(finding)`: 진단의 범위, 심각도의 모양과 낱말, 진단의 메시지 그대로(줄바꿈이 들 수 있다. 키트가 줄마다 보인다), `has_fix = offers_fix(finding)`. 진단의 데이터가 그 발견을 찾은 DUT 프로필을 이름 지으면(`DiagnosticData::Profile`) 메시지 뒤에 그 프로필을 이름 짓는 줄 하나가 더 있다: `DUT 프로필 {이름}` / `DUT profile {name}`(꾸러미 FX-GEN-W2, FX-DOC1 요청 6b. 시험: `tests/part2/fx_gen_w2.rs`).
- `offers_fix(finding)`: `FixState::Fix(_)`와 `FixState::Refused(_)`에 참이다. 거절된 수정도 위젯이 `QuickFixRequested`를 내게 해서 뷰가 그 거절을 알림으로 보인다(5.3의 10, ER-4). `NoFix`와 `NoFixFunction`에는 거짓이다: 위젯이 `Rejected(NoFixUnderCaret)`로 거절한다(`hbs_ui.md` 28.7).
- `completion_menu_item(item)`: 이름표는 `label`, 둘째 글은 없다(계약 25의 후보에 그 글이 없다), 도움말은 `help`이고 없으면 `HELP_NOT_GIVEN`(`제공 안 됨`, `ux.md` 4.8), 메모는 `item_note(&item.pack)`이다.
- `item_note(pack)`: `NoPack`은 없음, `Pack(팩, 상태)`는 상태가 `Product`면 없음(확인된 제품 팩은 허용이 필요 없고 `ux.md` 3절이 완성 항목에 낱말을 붙이지 않는다, 계약 변경 S3-CS), 그 밖에 상태에 낱말이 있으면 `{팩}: {낱말}`(9.9), `NotNamed`는 `ITEM_PACK_UNKNOWN`(`팩: 알 수 없음`). 팩을 모르는 항목을 허용된 것으로 보이지 않는다(`hbs_workspace.md` 27.33의 5, 결정 27절의 4).
- `quick_fix_menu_item(kind)`: 이름표는 `quick_fix_title(kind)`이고 나머지는 없다.

### 9.4 장식과 진단 띠 (계획 5.3의 8)

1. **분석의 사건.** 뷰는 분석 서비스의 사건을 구독한다. 자기 문서의 `Updated { analysis }`에 그 분석을 쥐고 장식과 띠를 새로 짓는다. `Stale { id }`에 `now(id)`를 다시 묻고 띠를 곧바로 고친다(장식은 다시 짓지 않는다: 위젯이 편집 뒤의 표시를 스스로 낡게 그린다, `hbs_ui.md` 28.5). `UnsavedInputs { id, paths }`에 띠를 고친다. 다른 문서의 사건과 `Completions`(9.5)는 여기서 쓰지 않는다. 뷰를 만들 때 `snapshot(id)`, `now(id)`, `unsaved_inputs(id)`를 한 번 묻는다.
2. **장식을 짓는다.** 배경 실행기에서, 분석한 판의 글로(PF-3): 토큰마다 `token_kind`가 `Some`인 것의 `TokenSpan`, 발견마다 `finding_mark`. 표시는 시작의 오름차순으로 놓고 시작이 같으면 발견의 차례를 지킨다(`Decorations::new`의 규칙, `hbs_ui.md` 28.2. 발견은 층마다 차례이고 전체로 정렬되지 않았다, `hbs_workspace.md` 27.29). 뷰는 표시의 번호에서 발견으로 가는 표를 쥔다(9.6). `stale`은 텍스트 층의 신선도가 `Stale`일 때 참이다. 그다음 전경에서, 위젯이 그 판의 글을 아직 쥐고 있으면(위젯의 세대가 지을 때의 것) `set_decorations`이고, 아니면 버린다. `Decorations::new`나 `set_decorations`의 `Err`는 알림 `Rejected(e)`다. `Ok(false)`(늦은 세대)는 아무것도 아니다.
3. **들여쓰기 단위.** 첫 분석이 오면, 그리고 `indent_unit`이 바뀔 때마다 `set_options`로 그 단위를 준다(설계 6.2: 처음 들여쓴 줄이 정한다, OD-11). 단위가 `None`이면(TOML, 들여쓴 줄이 없는 파일) `SOURCE_INDENT_DEFAULT`다. 키트가 그 단위를 거절하면(`EditorOptions::new`의 `Err`) 알림 `Rejected(e)`이고 옵션은 그대로다.
4. **진단 띠.** 위젯 아래쪽 메시지 띠의 위에(배치는 S2-G9의 [출발점]: 뷰의 맨 위 줄, 9.14의 읽기 1) `strip_items(쥔 분석, freshness(&key, &now), unsaved_inputs)`의 항목을 키트의 `StatusLabel`로 아이콘과 글과 함께 보인다(색만이 신호가 아니다, `ux.md` 3). 항목과 차례:
   1. 발행된 분석이 없으면 `Pending` 하나(`찾는 중`). 빈 띠나 "문제 없음"이 아니다.
   2. `SEVERITY_LABELS`의 차례로 심각도마다의 수(`{낱말} {수}`, 돈 층들의 발견). 0이 아닌 수는 언제나, 0은 세 층이 모두 돌았을 때만 보인다: 0이 돌지 않은 층을 대신 말하지 않는다(`ux.md` 3, 4.8).
   3. `CHECK_LAYERS`의 차례로 층마다: 돌지 않았으면 `{층}: 쓸 수 없음({이유})`, 그다음 신선도가 `Stale`이면 `{층}: 낡음`.
   4. 낱말이 있는 팩의 표시마다 `{팩}: {낱말}`(분석의 차례).
   5. `unsaved_inputs`가 비지 않았으면 `저장된 내용 기준: {파일 이름}, …` 하나.
   - `now`를 물을 수 없으면(서비스가 그 문서를 쥐지 않음) 세 층을 모두 `Stale`로 준다: 분석을 지금 것으로 보이지 않는다.
   - 이 뷰가 모르는 이유는 `이 버전이 모르는 값 {Debug}`다(FB-2). 뷰는 단계 표지의 이유(`LayerReason::NotInThisStage`)를 이름 부르지 않는다(계획 10.2): S2-G11이 그 갈래를 지워도 이 크레이트는 그대로다.
   - 아이콘은 띠를 처음 그리는 꾸러미(S2-G9)가 키트의 아이콘에서 고르고 이 문서에 적는다(`ux.md` 3 "라벨의 아이콘"). 수의 아이콘은 그 심각도의 모양의 것이다(`hbs_ui.md` 28.4). S2-G9가 고른 것은 9.14의 읽기 2다.
5. **`render` 안의 일.** 띠의 항목은 사건에서 짓고 `render`는 쥔 항목을 그린다. 해석, 정렬, 문서 크기에 비례하는 일은 `render`에 없다(PF-1).

### 9.5 완성 (계획 5.3의 9)

1. 위젯의 `CompletionRequested { generation, offset, typed }`:
   - 분석 서비스가 없으면: `typed`이면 아무것도 없고, 아니면 알림 `CompletionUnavailable(NoAnalysis)`.
   - `typed`이고 위젯에 포커스가 없으면 답하지 않는다(결정 17절의 (c): 포커스를 잃거나 옮겨 확정된 조합도 묻는다. 포커스 없는 편집기에 메뉴가 뜨지 않게 한다). 명시적 요청(`typed: false`)은 포커스와 상관없이 묻는다(조립의 명령이 부르고, 그때는 팔레트가 포커스를 쥘 수 있다). 메뉴가 되는지는 답이 올 때의 포커스가 정한다(2, S2-RF-G).
   - 그 밖에는 `Analysis::complete(id, 위젯이 쥔 판, offset)`. `Err(e)`이면 `typed`일 때 아무것도 없고, 아닐 때 알림 `CompletionUnavailable(Refused(e))`다. `Ok(요청)`이면 그 요청과 위젯의 세대를 기억한다. 새 요청이 앞의 것을 바꾼다.
2. 분석 서비스의 `Completions(목록)`: 기억한 요청의 답이고, 목록의 `revision`이 위젯이 쥔 판이고, `registry`가 지금 레지스트리 세대(`now(id)`의 것)이고, 위젯의 세대가 그대로이고, 위젯에 포커스가 있을 때만 쓴다. 아니면 버린다(늦은 목록, 낡은 목록, 포커스가 떠난 뒤 온 목록). 포커스의 조건은 결정 17절의 (c)이고 요청의 종류와 상관없다(S2-RF-G, 9.16의 2): 버린 목록은 메뉴도 알림도 아니고, 기억한 요청은 잊는다(포커스가 돌아와도 그 목록은 오지 않는다).
   - 항목이 있으면 `set_menu(세대, Some(EditorMenu { purpose: Completion, anchor: 목록의 offset, items: completion_menu_item마다, left_out }))`. `Err`는 알림 `Rejected(e)`다.
   - 항목이 없으면 메뉴를 띄우지 않고 알리지 않는다 [출발점]: 쓸 수 없는 것이 아니라 고를 것이 없는 것이다.
3. `MenuAccepted { purpose: Completion, index }`: 그 항목의 패치 모두를 편집 하나(`DocumentEditor::edit`, `EditKind::Program`)로 낸다. 되돌리기 한 걸음이다(`uses` 줄을 넣는 패치도 함께, `ux.md` 4.8). 캐럿은 넣은 글 뒤다. 패치는 목록의 판의 범위이고, 그 판이 위젯이 쥔 판이 아니면(그 사이에 바뀜) 위젯이 `Stale`로 거절하고 그 `Err`는 알림 `Rejected(Stale)`다.
4. 메뉴의 키, 닫힘, 친 글자는 키트의 것이다(`hbs_ui.md` 28.6). 뷰는 항목을 거르거나 다시 정렬하지 않는다(계약 25의 차례 그대로).

### 9.6 빠른 수정 (계획 5.3의 10)

1. 위젯의 `QuickFixRequested { generation, mark }`: 그 표시의 발견(9.4의 2의 표)을 찾는다.
   - 쥔 분석의 텍스트 층이 `Stale`이면 알림 `FixStale`이고 메뉴가 없다: 수정은 그 분석의 판에 속한다(`ux.md` 4.8).
   - `FixState::Fix(패치)`이면 `set_menu(세대, Some(EditorMenu { purpose: QuickFix, anchor: 표시의 시작, items: [quick_fix_menu_item(종류)], left_out: 0 }))`.
   - `FixState::Refused(r)`이면 알림 `FixRefused(r)`이고 메뉴가 없다.
   - 다른 상태는 위젯이 묻지 않는다(`offers_fix`가 거짓). 오면 아무것도 없다.
2. `MenuAccepted { purpose: QuickFix, index: 0 }`: 그 패치를 편집 하나(`EditKind::Program`)로 낸다. 그 사이에 텍스트 층이 낡았으면 아무것도 내지 않고 `FixStale`이다.
3. 다음 진단과 이전 진단은 키트의 동작이다(`hbs_ui.md` 28.7). 뷰는 표시를 줄 뿐이다.

### 9.7 개요 패널 (계획 5.3의 11, OD-7)

1. **무엇을 따르나.** 공유 선택(`Navigator::selection`, `SelectionChanged`)이 이름 짓는 문서의 분석이다. 탭을 따르지 않는다. 그 문서의 `Updated`와 `Stale`도 따른다.
2. **상태와 줄.** 분석 서비스가 없으면 `NoAnalysis`(`OUTLINE_NO_ANALYSIS`). 선택이 없으면 `NoDocument`(`OUTLINE_NO_DOCUMENT`). 그 문서의 발행된 분석이 없거나 그 문서의 첫 개요를 배경에서 짓는 중이면 `Pending`(`OUTLINE_PENDING`, `찾는 중`). 개요가 비었으면(종류에 개요가 없거나 항목이 없다) `Empty`(`OUTLINE_EMPTY`). 그 밖에는 `Rows`이고 줄이 없다. 텍스트 층이 `Stale`이면 `stale`이고 `OUTLINE_STALE`(`낡음`)을 아이콘과 함께 단다(줄은 그대로).
3. **행.** `outline_rows(&분석.outline)`: 항목마다 하나, 그 차례. 이름표는 제목(테스트, 제목 있는 step, 그룹의 이름, 표의 키 경로)이고, 없으면 계약 22의 철자로 그 줄의 키워드(`setup`, `teardown`, 제목 없는 `step`)다. 표의 키 경로가 없는 항목은 계약 27에 없어서 `이 버전이 모르는 값 Table`이다. 깊이는 `OutlineEntry::depth`다.
4. **나무.** 키트의 `Tree`에 행의 원천(`TreeSource`, `hbs_ui.md` 46.18)으로 준다: 가상화하고 높이가 고정이다. 행의 id는 항목의 번호와 분석의 판으로 짓고 글로 짓지 않는다. 원천(행, 행의 id, 부모의 표)과 줄의 표는 분석이 올 때 배경 실행기에서 짓는다: 항목 수는 문서 크기를 따라 자라고 상한이 없다(S2-RF-G, 9.16의 3). 끝난 것만 전경에서 트리에 주고, 뒤에 시작한 짓기가 있으면 앞의 짓기는 끝나도 버린다. 짓는 동안 패널은 보이던 개요를 그대로 보인다(그 분석의 텍스트 층이 낡았으면 `낡음`). 선택이 다른 문서로 옮기거나 그 문서가 닫히면 보이던 개요를 곧 버린다(다른 문서의 줄을 이 문서의 것으로 보이지 않는다). 앞 원천은 배경 실행기에서 놓는다: 트리는 제 손잡이만 놓고, 행과 표의 마지막 손잡이는 패널의 것이다(`hbs_ui.md` 46.18의 "앞 원천의 메모리"). `render`에서 짓지 않는다. 키트가 원천을 거절하거나 그리지 못하면 `OutlineEvent::Refused(키트의 글)`이다.
5. **활성.** `enter`나 두 번 누름(키트의 `Activated`)이 그 항목의 줄로 `Navigator::go_to(NavRequest { path: 그 문서의 경로, target: Line(줄) })`를 부른다. 패널은 아무것도 열지 않는다. 조립이 탭을 활성으로 하고 뷰에 드러내게 한다(`hbstudio.md` 49.4).
6. **캐럿의 행.** 공유 선택의 캐럿(`SelectionSnapshot::range`의 시작, 그 판이 분석의 판일 때)을 품는 마지막 항목(`range.start`가 캐럿 이하인 마지막 것)을 항목의 범위 위의 이분 탐색으로 찾아 `caret_row`로 표시한다. 선택이 바뀔 때만 찾는다(줄 표를 항목마다 훑지 않는다). 판이 다르면 `LineId`로 그 항목을 찾고, 없으면 표시하지 않는다.
7. 패널은 등록하지 않는다. 조립이 왼쪽 영역에 `OUTLINE_TITLE`로 등록한다(`hbstudio.md` 49.22).

### 9.8 테스트로 가기, 캐럿의 줄, 줄 옮기기, 기록 (계획 5.3의 12, 13, 6)

1. **`reveal(Test(key))`**(1부의 3.7의 6을 바꾼다). 쥔 분석이 있고 그 텍스트 층이 `Current`이면 `test == Some(key)`인 첫 항목의 줄을 `Line(id)`처럼 드러내고, 없으면 `TargetGone`이다. 지금 분석이 없으면(아직 없음, 낡음) 기다리는 드러내기 하나를 쥐고(`pending_reveal`) 알림을 내지 않는다. 그 문서의 다음 지금 분석이 오면 그것으로 푼다. 새 드러내기(어느 목표든)가 기다리는 것을 바꾼다(`Start`, `Line`, `Range`는 곧바로 하고 기다림을 지운다). `TargetGone`은 지금 분석에 대해서만 낸다. "아직 분석하지 않음"을 사라짐으로 알리지 않는다. 분석 서비스가 없으면 `Test`는 `Start`를 드러내고 `TargetGone`이다(풀 분석이 오지 않는다).
2. **캐럿의 줄.** 뷰를 만들 때 `Navigator::new_tag`로 제 태그를 받는다. 위젯의 `SelectionChanged`가 캐럿을 다른 줄(`LineId`)로 옮기면 `Navigator::select(SelectionSnapshot { document, line, range: Some(캐럿..캐럿), revision: 위젯이 쥔 판, by: 제 태그 })`다. 같은 줄 안의 칸 이동에는 부르지 않는다. 분석 서비스와 상관없다.
3. **줄 옮기기**(OD-9 (a)). `line_move`가 있는 요청은 `Documents::move_lines(id, base, 행, by)`로 보낸다. 옮긴 줄이 `LineId`를 지킨다. 바이트는 1부의 길과 같다(3.2의 3). 서비스의 거부는 1부처럼 `None`이다.
4. **기록의 2부**(`SourceViewFrame`).

| 접근자 | 기록 |
|---|---|
| `strip()` | 마지막으로 그린 띠의 항목, 그 차례(9.4의 4). 분석 서비스가 없으면 비었다 |
| `analysis()` | 위젯에 장식을 준 분석의 키. 아직 없거나 분석 서비스가 없으면 `None` |
| `freshness()` | 그 키의 층마다의 신선도(띠가 보이는 것). `analysis()`가 `None`이면 `None` |
| `pending_reveal()` | 기다리는 테스트 목표. 없으면 `None` |

### 9.9 2부의 글

알림의 `text(언어)`와 함수의 글이다(아래는 한국어 판). 모두 메시지이고 상태 라벨이 아니다(`ux.md` 3: 2단계 원문 뷰와 개요의 문구는 메시지이고 글자 그대로는 계약 문서가 싣는다). 그 안의 상태 낱말(`찾는 중`, `쓸 수 없음`, `낡음`, 진단과 팩의 낱말)은 `ux.md` 3의 것이다. [출발점]은 행 c2가 정했다(9.13의 묻는 것 1).

| 값 | 글 | 온 곳 |
|---|---|---|
| `STRIP_PENDING` | `찾는 중` | `ux.md` 3 |
| `NO_ANALYSIS` | `분석이 이어지지 않음` | [출발점] |
| `UNKNOWN_VALUE` | `이 버전이 모르는 값` | `ux.md` 3(뒤에 빈칸 하나와 값의 철자, 쌍점 없음) |
| `ITEM_PACK_UNKNOWN` | `팩: 알 수 없음` | [출발점]. `알 수 없음`은 `ux.md` 3 |
| `SAVED_BYTES` | `저장된 내용 기준` | `ux.md` 3. 뒤에 `: {파일 이름}, …` |
| `HELP_NOT_GIVEN` | `제공 안 됨` | `ux.md` 3, 4.8 |
| `LAYER_NAMES[Text]` | `텍스트` | `ux.md` 4.8의 층 이름 [출발점] |
| `LAYER_NAMES[Registry]` | `레지스트리` | 같다 |
| `LAYER_NAMES[Bench]` | `DUT 프로필과 벤치` | 같다 |
| `LayerReason::NotThisKind` | `이 파일 종류에는 없음` | [출발점] |
| `LayerReason::NotToml` | `TOML로 읽지 못함` | [출발점] |
| `LayerReason::RegistryLoading` | `레지스트리를 읽는 중` | [출발점] |
| `LayerReason::ProjectFile(_)` | `프로젝트 파일에 문제가 있음 · {원인}` | [출발점]. `{원인}`은 그 이유가 싣는 `ProjectFileFault`의 글이다(꾸러미 FX-GEN-W, FX-UI1b의 요청 2): 프로젝트 폴더를 찾지 못한 까닭(`연 폴더의 경로가 절대 경로가 아님`, `연 폴더의 경로에 .. 조각이 있음`, 또는 `{경로}: {시스템의 글}`), 또는 `hbstudio.toml`의 읽기 오류의 글, `{경로}: {시스템의 글}`, `{경로}: {TOML 거절의 글}`, 첫 오류 발견의 `{파일 이름}:{줄}: {메시지}`(더 있으면 ` 외 {수}건`). 근거 시험은 첫 ` · ` 뒤를 `{원인}`으로 읽는다. 짧은 글이 맞는 자리(명령 패널, 다이어그램, 단계 보기, 실행 패널)는 `layer_reason_text_in`의 원인 없는 글이다 |
| `LayerReason::NoDutProfile` | `DUT 프로필을 고르지 않음` | [출발점] |
| `LayerReason::DutProfileNotLoaded(Chain(_))` | `DUT 프로필을 읽지 못함 · {원인}` | [출발점]. 사슬을 읽지 못했다. `{원인}`은 사슬 오류의 글(파일 경로와 운영체제 원문)이다(FR-UXA-44, 꾸러미 FX-UI1b). 근거 시험은 첫 ` · ` 뒤를 `{원인}`으로 읽는다 |
| `LayerReason::DutProfileNotLoaded(Findings(_))` | `DUT 프로필을 읽지 못함` | [출발점]. 층이나 그 풀이에 오류가 있다. 오류 발견이 있으면 뒤에 ` · {파일 이름}:{줄}: {첫 오류의 메시지}`가, 오류가 더 있으면 그 뒤에 ` 외 {수}건`이 붙는다(FR-UXA-44). 표의 값은 이름 지을 오류가 없는 `Findings([])`다 |
| `LayerReason::DutProfileNotLoaded(Procedures(_))` | `DUT 절차 파일을 읽지 못함 · {원인}` | [출발점](꾸러미 S2-GD, 9.15). 프로필이 이름 지은 절차 파일을 쓸 수 없다(`hbs_workspace.md` 27.40의 읽기 4). 사슬의 오류와 다른 글이다. `{원인}`은 읽기 오류의 글이거나 `{경로}: {n}바이트에서 올바르지 않은 UTF-8`이다(FR-UXA-44) |
| `LayerReason::DutProfileNotLoaded(Procedures(NotUnicode))` | `DUT 절차 파일을 읽지 못함 · {원인}` | 꾸러미 FX-GEN-W(판단 D-22). 경로가 유니코드가 아니고 `import` 줄이 있는 절차 파일이다(`hbs_workspace.md` 27.40.1의 2). `{원인}`은 `{경로}: 들여올 파일을 읽지 못함: 경로가 유니코드가 아님`이다. `duts` 줄이 이름 지은 프로필을 쓸 수 없는 것은 층의 이유가 아니다(판단 D-21, 꾸러미 FX-GEN-W가 `LayerReason::ProfileNotLoaded`를 지웠다): 벤치 층이 돌고 계획이 그 이름에 경고를 세운다 |
| `LayerReason::PathNotUnicode` | `들여올 파일을 읽지 못함: 경로가 유니코드가 아님` | [출발점](꾸러미 S2-RF-G, 9.16). 경로가 유니코드가 아닌 문서의 import를 읽을 수 없어 레지스트리 층과 벤치 층이 돌지 않는다(`hbs_workspace.md` 27.42의 2) |
| 모르는 `LayerReason` | `이 버전이 모르는 값 {Debug}` | FB-2 |
| `DutProfileNotLoaded`의 모르는 `ProfileProblem` | `이 버전이 모르는 값 {Debug}`. `Debug`는 그 `LayerReason`의 것 | FB-2(9.15) |
| `count_text` | `{낱말} {수}` | 9.3의 낱말 |
| `unavailable_text` | `{층}: 쓸 수 없음({이유})` | `ux.md` 3 |
| `stale_text` | `{층}: 낡음` | `ux.md` 3 |
| `pack_note_text` | `{팩}: {낱말}`. 낱말은 `제품 자리(확인됨)`(`Product`, 계약 변경 S3-CS), `제품 자리(미검증)`, `허용 안 됨`, `허용 뒤 바뀜`, `개발 중`. `Enabled`에는 없음. 진단 띠의 항목이다(`Product`는 `StripKind::VerifiedPack`, 다른 상태는 `StripKind::Pack`). 완성 항목의 `item_note`는 `Product`와 `Enabled`에 낱말을 붙이지 않는다 | `ux.md` 3 |
| `OUTLINE_TITLE` | `개요` | `ux.md` 1, 계획 5.3 |
| `OUTLINE_EMPTY` | `개요 없음` | 계획 5.3 |
| `OUTLINE_NO_DOCUMENT` | `열린 문서 없음` | 계획 5.3 |
| `OUTLINE_PENDING` | `찾는 중` | 계획 5.3, `ux.md` 3 |
| `OUTLINE_STALE` | `낡음` | `ux.md` 3 |
| `OUTLINE_NO_ANALYSIS` | `쓸 수 없음(분석이 이어지지 않음)` | [출발점] |
| `CompletionUnavailable(NoAnalysis)` | `완성: 쓸 수 없음(분석이 이어지지 않음)` | `ux.md` 1의 꼴 `{항목}: 쓸 수 없음({이유})` |
| `CompletionUnavailable(Refused(Unavailable(r)))` | `완성: 쓸 수 없음({r의 이유})` | 같다 |
| `CompletionUnavailable(Refused(StaleBase))` | `완성: 쓸 수 없음(글이 바뀜)` | [출발점] |
| `CompletionUnavailable(Refused(UnknownDocument))` | `완성: 쓸 수 없음(문서가 열려 있지 않음)` | [출발점] |
| 모르는 `AnalysisError` | `완성: 쓸 수 없음(이 버전이 모르는 값 {Debug})` | FB-2 |
| `FixRefused(NotOfThisDocument)` | `빠른 수정: 쓸 수 없음(이 문서의 진단이 아님)` | [출발점] |
| `FixRefused(NoFix)` | `빠른 수정: 쓸 수 없음(수정 없음)` | [출발점]. `NoFix`는 알림이 되지 않는다(9.6) |
| `FixStale` | `빠른 수정: 쓸 수 없음(분석이 낡음)` | [출발점] |
| `NoCompletions` | `완성: 후보 없음` | 꾸러미 FX-UI1b(FR-UXA-52). 명시적 요청에만 |
| `CompletionUnavailable(Ambiguous(e))` | `완성: 쓸 수 없음({e의 글})` | 꾸러미 FX-UI1b(FR-UXA-28). 글은 `hbs_workspace::reach_error_text_in` |
| `no_layer_text_in` | `검사: 쓸 수 없음(이 파일 종류에는 없음)` | 꾸러미 FX-UI1b(FR-UXA-30) |

### 9.10 보장, 호출자의 의무, 가정하면 안 되는 것 (2부)

**보장.**

- 친 글자는 분석보다 먼저 위젯에 있다(3.2의 5). 장식, 띠, 개요는 배경의 분석 뒤에 따라온다.
- 장식은 그 분석의 판의 글로 지었고, 위젯이 그 글을 쥔 동안에만 준다. 늦은 분석, 늦은 완성 목록, 낡은 목록, 포커스가 떠난 뒤 온 완성 목록은 버린다(G-10, I3). 포커스 없는 위젯에 완성 메뉴가 뜨지 않는다.
- 없는 것은 없다고 보인다: 분석 전은 `찾는 중`, 돌지 않은 층은 `쓸 수 없음(이유)`, 낡은 층은 `낡음`, 돌지 않은 층을 대신하는 0은 없다, 팩을 모르는 완성 항목은 `팩: 알 수 없음`, 도움말이 없는 항목은 `제공 안 됨`, 모르는 값은 `이 버전이 모르는 값`과 그 철자다.
- 허용되지 않은 팩의 선언은 그 상태와 함께 보인다(띠의 팩 표시, 완성 항목의 메모). 허용된 것으로 보이지 않는다(OD-39).
- 수정은 그 분석의 판에만 적용한다. 거절된 수정은 알림이다(ER-4).
- 완성 항목의 패치는 한 걸음이다. 뷰는 항목을 거르거나 다시 정렬하지 않는다.
- `render` 안에 해석, 정렬, 문서 크기에 비례하는 일이 없다. 1 ms를 넘을 수 있는 일(장식을 짓기, 개요의 원천을 짓고 앞 원천을 놓기)은 배경 실행기에서 한다.

**호출자의 의무**(5절에 더한다).

- 분석 서비스가 있으면 `with_analysis`로 같은 작업공간의 것을 준다. 원문 뷰와 개요 패널에 같은 서비스를 준다.
- 개요 패널을 등록하고(조립), 그 `OutlineEvent::Refused`를 알림으로 보인다. 패널의 `go_to`를 1부의 `Requested`처럼 처리한다(문서를 열거나 탭을 활성으로 하고 `reveal`).
- 완성을 보이는 명령은 활성 탭의 뷰에 `perform(ShowCompletions)`를 부른다(조립, 49.21).

**가정하면 안 되는 것.**

- 띠의 수가 모든 층의 수다(돈 층의 발견만 센다). 수가 보이지 않으면 문제가 없다.
- `pending_reveal()`이 `None`이면 그 테스트에 닿았다(`TargetGone`일 수 있다, 알림을 본다).
- 개요가 탭을 따른다(공유 선택을 따른다). 개요의 행 id에 뜻이 있다.
- 표의 [출발점] 글과 제목이 판마다 같다(계약 변경으로 바뀐다). 진단의 메시지가 판마다 같다(N 차선의 글이다).
- 색이 무엇을 주장한다. `Name`의 색이 범위 밖의 글과 다르다(같은 값이다, `ux.md` 9).
- `fixtures::widget::editor_of`가 제품의 길이다(시험의 이음매다).

### 9.11 fixture, 시험 틀, 사례 목록 (2부)

**fixture**(행 c2가 썼고 물결 꾸러미는 고치지 않는다).

| 값 | 담은 것 | 시험(`tests/fixture/part2.rs`) |
|---|---|---|
| `fixtures::scenario::scenario_project_files()` | 시나리오의 프로젝트 폴더: `tests/boot.hbt`(`hbs_script::fixtures::TEXT_BOOT`), `commands/power.hbt`(`TEXT_POWER`, `boot.hbt`의 `import`), `tests/complete.hbt`(`COMPLETE_INITIAL`). `hbstudio.toml`은 없다: 프로젝트 파일은 `NotFound`이고 레지스트리는 제품 자리의 것이다 | 주인의 바이트와 같음 |
| `scenario_product_files()` | 제품 자리: std 팩의 매니페스트와 타입 파일 여섯(`hbs_catalog::fixtures`의 `TEXT_STD_*`), 팩 id의 폴더 `std` 아래 | 매니페스트가 그 파일을 모두 나열함 |
| `scenario_cases()` | 사례 둘(아래)과 그 걸음. 기대값은 손으로 썼고, 완성의 이름표는 계약 25의 표(`hbs_plan::fixtures::completion_cases()`)에서 이름으로 가져온다(OD-3, 베끼지 않는다) | 걸음마다의 기대가 계약 22의 병합된 함수(`parse`, `outline`, `quick_fix`, `TextBuffer::move_lines`)가 그 글에 주는 것과 같음. 완성의 걸음이 계약 25의 그 경우와 같음 |
| `BOOT_FINAL`, `COMPLETE_FINAL`, `COMPLETE_INITIAL`, `BOOT_PATH`, `COMPLETE_PATH` | 사례의 처음과 끝의 바이트, 경로 | 위와 같다 |
| `expected_token_table()`, `expected_mark_table()`, `expected_severity_labels()`, `expected_quick_fix_titles()` | 표 넷의 둘째 사본(9.3) | 사본 시험. 근거 시험: 부류의 목록과 권하는 대응이 `hbs_script.md` 26.1의 것, 낱말이 `ux.md` 3의 축 "진단"과 고정 문구 `풀리지 않음`이고 판정 축의 낱말이 아님, 수정의 종류가 `hbs_script.md` 24절의 표 |
| `fixtures::widget::editor_of` | 시험의 이음매(9.2) | 시험 틀의 시험 |

- 9.9의 표는 근거 시험(`every_text_of_part_2_is_stated_in_the_contract_table`)이 읽는다.
- 사례 `boot`의 걸음: 분석 전에 `Marker in RAM`으로 드러내기(28줄에 닿는다) → 정착 → 텍스트 층의 발견 없음 → 개요의 행 다섯(`setup` 7줄, `teardown` 12줄, `Boot banner and current` 17줄, `Start the target` 깊이 1의 21줄, `Marker in RAM` 28줄)과 셋째 행의 활성 → 14줄 `  ign.open`을 아래로 옮기기(id를 지킨다) → 정착, 발견 없음 → 15줄 끝에 `within 1 s`와 그 아래 줄을 붙여넣기 → 정착, 16줄의 `window-not-attached`(경고) → 그 빠른 수정(창과 그 줄이 한 단계 깊어진다) → 정착 전의 낡은 표시 → 정착, 발견 없음 → 저장(`BOOT_FINAL`).
- 사례 `completion`: 정착 → 줄 머리에 `ma`를 한 글자씩 → 메뉴의 이름표가 계약 25의 경우 `roles_without_a_profile`의 것 → 첫 항목을 받음(`main`) → 저장(`COMPLETE_FINAL`).
- 읽기: 계획 1.2 물결 3의 "type `main.` character by character"는 계약 25의 표에 프로필 없는 경우가 없다(그 경우 `verbs_after_a_role`은 `EcuA`). 2단계의 완성은 S2-G11 전에는 프로필 없이 묻는다(`hbs_workspace.md` 27.33의 7). 그래서 시나리오는 프로필 없는 경우의 자리에서 친다. 6.9절의 텍스트 층 오류는 치는 대신 붙여넣는다: 한 글자씩 치면 이름 글자마다 완성 메뉴가 뜨고, 메뉴가 뜬 동안의 `enter`는 줄바꿈이 아니라 항목을 받는다(`ux.md` 4.8). "고친 줄의 표시가 사라짐"은 빠른 수정 뒤의 정착이 본다. 계획의 "`uses` 줄이 없는 역할을 고르면 두 줄이 한 걸음"은 이 시나리오에 없다(9.13의 묻는 것 2).

**시험 틀**(`tests/support/`, 행 c1이 썼고 행 c2가 넓혔다. 물결 꾸러미는 고치지 않는다).

- 입력기의 걸음: `Harness::mark(대상, 범위, 글, 고른 범위)`, `commit(대상, 범위, 글)`, `unmark(대상)`. 키트 시험 틀의 꼴이고 범위는 UTF-16이다. 그리지 않고 일을 돌리지 않는다. `SourceHarness::widget()`이 대상(뷰의 위젯)을 준다(결정 15절).
- `support::scenario`: `ScenarioHarness::new(cx, 접두어)`는 스크래치 폴더에 시나리오의 프로젝트 폴더(`project`)와 제품 자리(`packs`)를 쓰고, 서비스 여섯(`ScenarioServices`: `Documents`, `Project`(`ScanLimits::PRODUCT`), `WorkspaceContext`, `Navigator`, `Registries`(그 제품 자리), `Analysis`)을 조립의 차례로 짓고, 왼쪽에 개요 패널(탭 순서 1)이 있는 창을 열고, 프로젝트 폴더를 연다. `open(상대 경로, 목표)`는 조립처럼 연다: 문서 서비스에 묻고, 그 요청의 `Opened`의 갱신 안에서 원문 뷰(탭 순서 0, 서비스는 `source_services()`: 분석 서비스와 함께)를 짓고 목표를 드러낸다. 배경의 어떤 일(분석도)보다 먼저다. 그때 뷰가 쥔 것이 `frame_at_open()`, 드러내기의 답이 `reveal_at_open()`이다. 그 밖에: `view`, `frame`, `notices`(뷰의 첫 순간부터의 알림), `outline`, `outline_frame`, `focus_view`, `focus_outline`, `snapshot`, `analysis`, `registry`, `save`, `file_bytes`, `path`, `root`, `finish`. 창은 `ui`(`Harness<ScenarioRoot>`)로 다룬다(`press`, `keys`, `type_text`, `draw`, `park`, 클립보드).

**사례 목록**(S2-G9가 `tests/part2/`에 시험으로 쓴다. 계획 G-15). 분석의 값은 진짜 서비스가 낸 것(시나리오)이거나 `hbs_workspace::fixtures::analysis_example()`의 손으로 지은 것이다. 손으로 지은 분석을 뷰에 주려면 시험이 분석 엔티티의 갱신에서 그 사건(`Updated`, `UnsavedInputs`)을 낸다: 키와 개요의 줄 id는 연 문서의 것으로 바꾼다(그 문서의 판과 줄 id는 그 문서의 것이다, `hbs_workspace.md` 27.36).

- **시나리오**(`scenario_cases()`의 두 사례, 걸음마다): 9.11의 위.
- **띠**: `analysis_example()`의 변형마다 그 띠(`done`의 수 넷, `unavailable`의 다섯 이유와 0이 없음, `pack_note`의 `std: 제품 자리(미검증)`, `with_inputs`와 저장 안 된 입력의 이름), 분석 전의 `찾는 중`, 글자를 친 뒤의 `텍스트: 낡음`, 레지스트리 세대만 바뀐 `Stale`(텍스트 층은 `Current`로 남고 표시가 낡지 않음).
- **장식**: 토큰의 종류(표 9.3), 표시의 모양과 낱말, 겹치는 시작의 차례, 늦은 세대의 장식을 버림, 들여쓰기 단위 4의 파일(첫 분석 뒤의 `tab`이 네 칸), TOML 파일의 2칸.
- **완성**: 명시적 요청(분석 서비스 없음: `NoAnalysis`. 레지스트리를 짓는 중: `Refused(Unavailable(RegistryLoading))`), 글자로 띄운 요청은 조용함, 포커스 없는 위젯의 글자 요청에 답하지 않음(결정 17절), 늦은 목록과 다른 판의 목록을 버림, 빈 목록, 메모(`팩: 알 수 없음`, 팩 상태), 받은 항목이 한 걸음.
- **빠른 수정**: 메뉴의 제목, 받은 수정이 한 걸음이고 기대 바이트, 텍스트 층이 낡았을 때 `FixStale`과 바뀌지 않은 글, `Refused`의 `FixRefused`(만들 수단이 없으면 그렇다고 적는다).
- **개요**: 상태마다(`NoAnalysis`, `NoDocument`, `Pending`, `Empty`, `Rows`, 낡음), 행과 `enter`의 `go_to`, 캐럿의 행, 선택이 다른 문서로 옮겨 감.
- **테스트로 가기**: 분석 전의 기다림, 도착 뒤의 줄, 지금 분석에서 없는 키의 `TargetGone`, 새 드러내기가 기다림을 바꿈.
- **캐럿의 줄**: 줄이 바뀔 때만 `select`, 제 태그.
- **줄 옮기기**: 옮긴 줄의 id(OD-9 (a)).
- **넘어온 사례**(결정 15절): 다시 읽기의 두 갈래(3.3의 3), 여러 줄 선택 위에서 시작한 조합(입력기 도우미), 조합 중의 `reveal`(`Err(Editor(Input(Composing)))`).

### 9.12 이 단계의 자리와 S2-G9의 몫

행 c2의 자리는 계획 G-1의 단계 표지였다. 단계 표지를 보는 시험은 그 표지를 지우는 꾸러미의 시험 폴더에만 있다(결정 9절): 행 c2가 `tests/part2/`에 두었고 S2-G9가 새 동작의 시험으로 다시 썼다. S2-G9 뒤에 이 크레이트에는 단계 표지가 없다.

| 표면 | 행 c2의 본문 | S2-G9 |
|---|---|---|
| `with_analysis`, 표 넷과 그 함수, 띠와 그 글, `outline_rows`, 개요의 문구, 알림 셋의 `Display`, 기록의 접근자 넷 | 동작한다 | 썼다(기록의 접근자 넷이 2부의 값을 준다) |
| 분석 서비스와 함께 지은 `SourceView` | 서비스를 쥐고 1부처럼 한다: 장식, 띠, 완성, 빠른 수정이 없고 기록의 2부가 비었다 | 9.4~9.8 |
| `perform(ShowCompletions)`, 위젯의 `CompletionRequested { typed: false }`, `reveal(Test)` | 1부의 단계 표지(3.5의 3, 3.6의 3, 3.7의 6) | 9.5, 9.8의 1. `SourceViewError::NotInThisStage`와 `SourceNotice::NotInThisStage`를 지웠다 |
| `OutlineView::new`, `render`, `frame` | 받은 것을 쥐고 단계 표지의 글을 그리고, 기록은 `NotInThisStage`(문서와 행 없음) | 9.7. `OutlineState::NotInThisStage`를 지웠다 |
| `Focusable for OutlineView` | 제 핸들 | 나무의 핸들(썼다) |

- S2-G9가 고친 것은 `src/*.rs`, `tests/part2/**`와 이 문서의 단계 문장과 읽기다(결정 17절). `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/hbs_view_source.rs`는 고치지 않는다(계획 10.2).
- S2-G9의 시험이 단언하지 않는 것(계획 10.2): 레지스트리 층과 벤치 층의 상태(S2-G11이 바꾼다. 시나리오는 텍스트 층만 본다). `LayerReason::NotInThisStage`를 이름 부르지 않는다.
- 이 절은 이 단계의 자리를 적은 기록이고 S2-G9 뒤의 문서 정리가 고친다.

### 9.13 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것 (행 c2)

**계획의 글자와 다른 곳.**

1. **표 넷 밖의 진짜 함수.** `severity_label`, `quick_fix_title`, `offers_fix`, `finding_mark`, `completion_menu_item`, `quick_fix_menu_item`, `strip_items`와 띠의 글 함수, `outline_rows`. 계획은 표 넷만 진짜로 적었다. 보이는 글과 띠의 차례를 물결 꾸러미가 지어내지 않게 계약에 고정하고 표로 시험했다(계약 49 행 c1의 문구 함수와 같은 까닭, `hbstudio.md` 49.19의 6).
2. **`SourceNotice::FixStale`.** 계획 5.3의 10은 "텍스트 층이 낡으면 알림"이라고만 적었다. 그 알림의 갈래다.
3. **`CompletionUnavailable { NoAnalysis, Refused(AnalysisError) }`.** 계획의 `CompletionUnavailable(이유)`의 이유다. 분석 서비스가 없는 뷰와, 이유 밖의 거절(`StaleBase`, `UnknownDocument`)도 알려야 한다.
4. **`OutlineState::NoAnalysis`와 `OUTLINE_NO_ANALYSIS`, `OUTLINE_STALE`, `OutlineFrame`, `OutlineRow`, `OutlineEvent`.** 계획은 문구 넷과 `frame`만 적었다. 분석 서비스 없이 지은 패널과 키트 나무의 거절을 보일 자리가 필요하다.
5. **기록의 2부**는 `strip()`, `analysis()`, `freshness()`, `pending_reveal()`이다(계획: "layers, counts by severity, freshness per layer, pending reveal, notes"). 층, 수, 표시는 띠의 항목에 든다.
6. **`QUICK_FIX_TITLES`의 열쇠는 철자다**(계획과 같다). `Finding`은 수정 하나다(`hbs_workspace.md` 27.38의 6): 메뉴의 행은 하나다.
7. **`has_fix`는 `Refused`에도 참이다**(`offers_fix`). 계획 5.3의 10의 `FixRefused`가 나오려면 위젯이 그 표시에 묻게 해야 한다.
8. **시험의 이음매** `fixtures::widget::editor_of`(9.2). 결정 15절의 조합 도우미가 공개 표면만으로는 위젯에 닿지 않는다.
9. **시나리오의 걸음**(9.11의 읽기): 프로필 없는 완성의 자리, 붙여넣은 오류, `uses` 줄의 걸음이 없음.
10. **N 차선 파일의 목록.** 계획 8.2절의 `include_bytes!` 목록(`EXAMPLE_PROJECT_FILES`, `STD_PACK_FILES`) 대신, 시나리오의 파일은 그 주인 크레이트의 fixture 글(`hbs_script::fixtures`, `hbs_catalog::fixtures`)에서 받는다. 옮겨 둔 std 팩의 경로를 글로 쓰지 않는 규칙(`fixtures/README.md` 덧붙임 1)과 행 b의 결정(`hbs_workspace.md` 27.38의 12)을 따른 것이다. 이 크레이트와 `hbstudio`는 `hbs_files`에 의존하지 않아 `product_place()`, `example_project()`를 부를 수 없다. 그래서 시나리오의 프로젝트는 예제 프로젝트의 폴더가 아니라 그 테스트 파일 둘이다(`hbstudio.toml`과 프로젝트 팩이 없다). 텍스트 층과 프로필 없는 완성에는 그것으로 족하다.

**읽기**(주도 세션이 받아들이거나 고친다).

1. 0인 수는 세 층이 모두 돌았을 때만 보인다(9.4의 4의 2). 계획은 "돈 층에만 0"이라고 했다. 수는 층마다가 아니라 심각도마다라서, 한 층이라도 돌지 않으면 0이 그 층을 대신 말할 수 있다.
2. 빈 완성 목록은 메뉴도 알림도 없다(9.5의 2).
3. 명시적 완성 요청은 포커스와 상관없이 답하고, 글자로 띄운 요청은 포커스가 있을 때만 답한다(9.5의 1, 결정 17절).
4. 분석 서비스가 없는 뷰의 `Test` 드러내기는 `Start`와 `TargetGone`이다(9.8의 1).
5. `now`를 물을 수 없으면 세 층이 낡음이다(9.4의 4).
6. 표의 읽기(9.3): `Unit`, `Word`, `TableKey`, `Other`.

**주도 세션에 묻는 것.**

1. **[출발점]의 글과 값**을 `ux.md`에 적을지와 소유자 화면 확인표 1차에 올릴지: 9.9의 [출발점] 글, `QUICK_FIX_TITLES`, `Unresolved`의 모양(오류), 층 이름 셋, `팩: 알 수 없음`, 띠의 배치와 아이콘(S2-G9가 고른다).
2. **`uses` 줄을 함께 넣는 완성**(계획 1.2 물결 3의 "choose a role whose `uses` line is missing: one history step inserts both"). 그런 후보는 DUT 프로필의 역할에서만 나오고(계약 25의 `a_role_without_uses`는 `EcuA`), 2단계의 완성은 S2-G11 전에는 프로필 없이 묻는다(`hbs_workspace.md` 27.33의 7). 그 프로필 파일의 바이트(`hbs_bench::fixtures`)는 이 크레이트와 `hbstudio`의 의존에 없다. 그래서 이 걸음은 시나리오에 없고 S2-G9와 S2-G10이 시험할 수 없다. S2-G11 뒤의 계약 행(시나리오에 프로필이 있는 사례 하나, 프로필의 바이트를 주는 의존)이나 S2-G11의 사례로 옮기는 것을 묻는다.
3. **`hbs_view_explorer/tests/support`의 `allow(dead_code)`**(결정 23절의 3): 이 꾸러미의 범위에 그 크레이트가 없어 고치지 않았다. 단계 끝 손질 S2-GD가 지웠다(9.15).

### 9.14 2부의 본문과 읽기 (꾸러미 S2-G9)

꾸러미 S2-G9가 2부의 본문을 썼다. 표면, 표, 글, fixture, 시험 틀은 행 c2의 것 그대로다. 아래 읽기는 계약, `ux.md`, 참고서가 정하지 않아 S2-G9가 정한 것이다. [출발점]은 소유자 화면 확인표 1차에 오른다(`ux.md` 12절).

**구현.**

- `src/view.rs`: 원문 뷰의 2부. 분석 서비스의 사건(9.4의 1), 띠(9.4의 4), 장식(9.4의 2), 들여쓰기 단위(9.4의 3), 완성(9.5), 빠른 수정(9.6), 테스트로 가기(9.8의 1), 캐럿의 줄(9.8의 2), 기록의 2부(9.8의 4). `perform(ShowCompletions)`와 `reveal(Test)`의 표지를 지웠다.
- `src/language.rs`(새): 뷰가 쥐는 2부의 상태와 순수한 걸음(장식 짓기, 띠의 아이콘, 캐럿의 줄, 테스트의 줄, 패치의 편집). gpui를 부르지 않는다.
- `src/outline.rs`: 개요 패널의 본문(9.7). `OutlineState::NotInThisStage`를 지웠다.
- `src/host.rs`: `line_move`가 있는 요청을 `Documents::move_lines`로 보낸다(9.8의 3).
- `src/notice.rs`: `SourceViewError::NotInThisStage`, `SourceNotice::NotInThisStage`와 그 글을 지웠다. `src/services.rs`: 공유 선택과 분석 서비스의 크레이트 안 접근자.

**시험**(`tests/part2/`, 9.11의 사례 목록).

| 사례 | 모듈 |
|---|---|
| 시나리오 두 사례의 걸음마다 | `scenario` |
| 띠: 변형마다의 띠, 분석 전의 `찾는 중`, 글자를 친 뒤의 `낡음`, 레지스트리 세대만 다른 분석 | `strip` |
| 장식: 토큰의 종류, 표시의 모양과 낱말, 겹치는 시작의 차례, 늦은 세대의 장식, 4칸 파일, TOML의 2칸, 키트가 거절한 장식과 단위 | `decorations` |
| 완성: 명시적 요청(분석 서비스 없음, 레지스트리를 짓는 중), 글자로 띄운 요청, 포커스 없는 위젯, 새 요청, 다른 판의 목록, 빈 목록, 메모 | `completion` |
| 빠른 수정: 메뉴의 제목과 한 걸음과 바이트, `FixStale`, `FixRefused` | `quick_fix` |
| 개요: 상태마다, 행, 캐럿의 행, 낡음, 다른 문서로 옮긴 선택, 닫힌 문서. 행과 `enter`의 `go_to`는 `scenario` | `outline` |
| 테스트로 가기: 기다림과 도착, 지금 분석에서 없는 키, 기다림을 바꾸는 새 드러내기, 분석 서비스 없는 뷰 | `reveal` |
| 캐럿의 줄, 줄 옮기기의 id | `caret` |
| 넘어온 사례: 다시 읽기의 두 갈래, 여러 줄 선택 위에서 시작한 조합, 조합 중의 `reveal` | `carried` |

손으로 지은 분석(`analysis_example()`)은 연 문서(같은 글)의 판과 줄 id로 옮기고, 키의 입력 세대와 문맥 세대는 지금(`now`)의 것으로, 레지스트리 세대는 결합한 변형이면 지금의 것으로 둔다(결합하지 않은 두 변형은 `None`이고 그래서 그 두 층이 `낡음`이다). 분석 엔티티의 갱신에서 그 사건을 낸다(`given`).

**읽기.**

1. **띠의 자리** [출발점]. 키트의 메시지 띠는 위젯 안의 맨 아래 줄이다(`hbs_ui.md` 28.4). 뷰는 위젯 안에 그리지 않으므로 "메시지 띠의 위"(`ux.md` 4.8)에 뷰가 그릴 수 있는 자리는 위젯의 위다. 그래서 띠는 뷰의 맨 위 줄이다: 바탕 `toolbar.background`, 아래쪽에 1 DIP의 `border` 선, 항목은 키트의 `StatusLabel`이고 폭이 모자라면 다음 줄로 넘긴다. 분석 서비스가 없는 뷰는 띠가 없고 그리는 요소가 1부와 같다.
2. **띠의 아이콘과 색조** [출발점](키트의 아이콘 스물에서). `찾는 중`은 `Refresh`와 `Info`. 수는 그 심각도의 모양의 아이콘(`Error`, `Warning`, `Info`)과 그 모양의 색조(`Error`, `Warning`, `Hint`). 0인 수는 같은 아이콘에 색조 `Hint`다(0은 통과가 아니다). 돌지 않은 층은 `Info`와 `Info`, `{층}: 낡음`은 `Refresh`와 `Hint`(키트의 `낡음`과 같다), 팩의 표시(`StripKind::Pack`: 허용이 필요하거나 확인되지 않은 상태)는 `Warning`과 `Warning`(메뉴 항목의 메모와 같다), 확인된 제품 팩(`StripKind::VerifiedPack`, `제품 자리(확인됨)`)은 `Info`와 `Info`(계약 변경 S3-CS 수정 회차, 꾸러미 S3-C 결정 20절의 C2: 확인된 상태는 경고 모양이 아니다. 성공의 모양도 아니다: 확인된 팩은 통과한 시험이 아니다, 정직성 규칙 8. 화면 확인표 2차에 오른다), `저장된 내용 기준`은 `File`과 `Info`(상태 표시줄의 `저장 안 됨`과 같다).
3. **분석을 쥐는 때.** `Updated`의 분석은 그 판이 위젯이 쥔 판일 때만 쥔다. 아니면 늦은 분석이라 버린다(G-10). 쥔 분석이 띠, 들여쓰기 단위, 테스트 목표의 기준이다. 장식은 그 분석으로 배경에서 짓고, 위젯이 지을 때의 세대를 아직 쥐면 준다. 짓기마다 번호가 있어서, 뒤에 시작한 짓기가 있으면 앞의 짓기는 끝나도 버린다. `analysis()`는 위젯에 장식을 준 분석의 키이고, `freshness()`는 그 키를 마지막으로 물은 `now`와 견준 것이다(그래서 장식을 짓는 동안에는 `analysis()`가 앞 분석일 수 있다). 뷰를 만들 때 서비스가 이미 발행한 분석은 만드는 갱신이 끝난 뒤에 쥔다: 그 분석이 내는 알림이 뷰를 만든 쪽의 구독에 닿는다.
4. **들여쓰기 단위.** 단위가 앞의 것과 다를 때만 준다(첫 분석에는 언제나). 키트가 거절한 단위(0, `EDITOR_INDENT_MAX`보다 큰 것, `u8`에 들지 않는 것)는 그 단위마다 한 번 `Rejected(Options)`이고 옵션은 그대로다.
5. **완성.** 위젯에 포커스가 없을 때 글자로 띄운 요청은 `Analysis::complete`를 부르지 않는다. 쓸 목록에 항목이 없으면, 보이던 완성 메뉴(앞 글의 항목)를 닫는다(`set_menu(세대, None)`, 사건 없음) [출발점]. 뷰가 글을 보이지 않을 때(3.1의 2)의 명시적 요청은 `CompletionUnavailable(Refused(UnknownDocument))`다. `MenuAccepted`는 뷰가 그 세대에 준 메뉴에만 답한다.
6. **빠른 수정.** 메뉴의 자리는 그 진단의 범위의 시작이다(표시의 시작). 받은 수정의 `FixStale`(9.6의 2)은 키트가 글이 바뀌면 빠른 수정 메뉴를 닫으므로 실제로는 오지 않는다.
7. **테스트로 가기.** 기다리는 드러내기는 뷰가 다음에 쥐는 지금 분석이 푼다. 그때 위젯이 조합 중이라 거절하면(`Input(Composing)`) 기다림이 남고 그다음 지금 분석이 다시 푼다. 그 밖의 거절은 알림 `Rejected(e)`이고 기다림을 지운다. `TargetGone`인 드러내기(없는 줄이나 범위)도 새 드러내기라서 기다림을 지운다. `reveal`이 위젯에서 `Err`를 받으면 아무것도 바뀌지 않으므로 기다림도 그대로다.
8. **캐럿의 줄.** 처음 캐럿의 줄(첫 줄)을 이미 알린 줄로 친다: 첫 줄 안의 이동은 알리지 않는다. 줄바꿈으로 끝나는 글의 끝 줄에는 `hbs_text`의 줄이 없으므로(`hbs_ui.md` 46.5) 그곳의 캐럿은 알리지 않는다.
9. **개요.**
   - 행은 모두 잎이다(펼침이 없고 `enter`가 `Activated`다). 행의 id는 `{분석의 판의 Debug}/{항목 번호}`이고 원천은 분석이 올 때 한 번 짓는다(부모의 표도. S2-RF-G가 그 짓기를 배경으로 옮겼다, 9.16의 3).
   - 캐럿의 행은 트리에서 고른 행으로 보인다(`Tree::select`. 키트의 트리에 다른 표시가 없다) [출발점]. 그 `select`가 거절되면 `Refused(키트의 글)`이다.
   - 트리는 `Rows`일 때만 그리고, 다른 상태는 그 줄을 `text.muted`로 그린다. `OUTLINE_NO_ANALYSIS`는 상태 라벨 `쓸 수 없음`이라 `StatusLabel`(`Info`, `Info`)이다. `낡음`은 `StatusLabel`(`Refresh`, `Hint`)이고 `Empty`에도 붙는다 [출발점].
   - 공유 선택이 이름 짓는 문서를 문서 서비스가 쥐지 않으면(닫혔다) `NoDocument`다. 그 문서의 `Closed`에 쥔 분석을 버린다.
   - 선택이 다른 문서로 옮기면 그 문서의 발행된 분석(`Analysis::snapshot`)을 쥐고, 그 뒤로는 그 문서의 `Updated`의 분석을 쥔다. 그래서 손으로 지은 분석의 사건도 따른다.
   - 깊이가 `u16`을 넘는 항목은 `u16::MAX`로 주고, 트리가 그 행을 걸린 행으로 보인다(`hbs_ui.md` 46.18).
10. **줄 옮기기.** `move_lines`의 거절은 편집의 거절처럼 위젯의 거절(`None`)이다.

**시험하지 못한 것.**

- 완성 목록의 레지스트리 세대 검사(9.5의 2): 같은 판에서 레지스트리 세대만 바뀐 목록을 차례를 정해 만들 수단이 시험 틀에 없다(레지스트리 짓기와 완성이 둘 다 배경 실행기에서 돈다).
- 앞 요청의 목록을 버리는 것: 두 목록이 한 정착 안에 오고 뒤의 목록이 메뉴를 바꾸므로 끝 상태로 가를 수 없다. 시험은 새 요청이 앞의 것을 바꾸는 것을 본다.
- 다른 판의 목록의 뷰 쪽 검사: 키트의 `set_menu`가 늦은 세대를 `Ok(false)`로 거절하므로 뷰의 검사만 없앤 변이는 보이지 않는다. 시험은 둘이 함께 없을 때(지금 세대로 메뉴를 줌)를 잡는다.
- 받은 빠른 수정의 `FixStale`(읽기 6), `OutlineEvent::Refused`(이 패널의 원천은 걸린 행을 만들지 않는다), 위젯의 `set_decorations`와 `set_menu`의 `Err`(뷰가 주는 값은 키트가 받는다). `Decorations::new`의 거절과 키트가 거절한 들여쓰기 단위는 시험했다.

**주도 세션에 묻는 것.**

1. 읽기 1의 띠의 자리(뷰의 맨 위)와 읽기 2, 9의 아이콘과 색조를 소유자 화면 확인표 1차에 올릴지. `ux.md` 4.8의 "메시지 띠의 위"를 "위젯의 위"로 적을지.
2. 읽기 5의 빈 목록에 앞 메뉴를 닫는 것과 읽기 9의 캐럿의 행을 트리의 선택으로 보이는 것을 받아들일지.

### 9.15 단계 끝 손질 (꾸러미 S2-GD)

2단계 끝의 G 차선 손질이 고친 것이다(꾸러미 S2-CG 결정 23절의 3, 29절의 5, 32절 뒤 문단). 표면, fixture, 시험 틀은 그대로다.

1. **쓸 수 없는 문맥 프로필은 원인대로 읽힌다.** S2-G11이 쓸 수 없는 절차 파일에 자기 이유 `ProfileProblem::Procedures`를 주었지만(`hbs_workspace.md` 27.40의 읽기 4) 띠는 `DutProfileNotLoaded(_)`를 모두 `DUT 프로필을 읽지 못함`으로 보여, 사슬의 오류와 절차 파일의 오류가 같은 글이었다. 이제 `layer_reason_text`는 `Chain`과 `Findings`를 `DUT 프로필을 읽지 못함`으로, `Procedures`를 그 갈래(`Input`, `NotText`)와 상관없이 `DUT 절차 파일을 읽지 못함`으로 보인다(9.9의 표). 띠의 `unavailable_text`와 완성의 거절(`CompletionUnavailable(Refused(Unavailable(r)))`)이 같은 함수를 쓴다.
2. **낱말.** 상태 라벨은 `쓸 수 없음(이유)` 하나이고(`ux.md` 3) 이유는 메시지다. 새 글에 고정 어휘의 낱말은 없다. `DUT 절차 파일`은 설계 2장과 6장의 이름이다. 새 글은 [출발점]이고 9.13의 묻는 것 1의 다른 [출발점] 글과 함께 소유자 화면 확인표 1차에 오른다.
3. **모르는 `ProfileProblem`.** `ProfileProblem`은 `#[non_exhaustive]`다. 이 판이 모르는 갈래를 가장 가까운 글(`DUT 프로필을 읽지 못함`)로 보이지 않는다(FB-2). 모르는 `LayerReason`과 같은 꼴 `이 버전이 모르는 값 {Debug}`이고, `Debug`는 그 `LayerReason`의 것이라 어느 이유 안의 값인지 보인다. 시험하지 않는다: 다른 크레이트의 `#[non_exhaustive]` 열거의 모르는 갈래는 시험이 지을 수 없다.
4. **`ProfileNotLoaded { name, .. }`**의 글은 그대로다. 그 글은 원인을 말하지 않고, 목록의 프로필은 절차 파일을 읽지 않으므로 그 `problem`이 `Procedures`가 되지 않는다(`hbs_workspace.md` 27.40의 읽기 4). (꾸러미 FX-GEN-W가 그 이유를 지웠다: 목록의 프로필을 쓸 수 없어도 벤치 층이 돈다, 판단 D-21, 9.9의 표.)
5. **시험.** `tests/surface/part2.rs`의 `a_profile_that_cannot_be_used_reads_by_its_cause`: 원인 다섯(사슬, 층의 오류, 절차 파일의 읽기, 경로 규칙, UTF-8이 아닌 바이트)의 이유, 띠의 글, 완성의 거절의 글. `tests/fixture/part2.rs`의 근거 시험이 9.9의 새 세 행을 읽는다.
6. **탐색의 시험 틀.** `hbs_view_explorer/tests/support`의 `keys`에 붙은 `allow(dead_code)`를 지웠다(9.13의 묻는 것 3). S2-G5의 거르기 시험(`tests/explorer/filter.rs`)이 그 함수를 쓴다.

### 9.16 단계 전체 검토의 수정 (꾸러미 S2-RF-G)

2단계 단계 전체 검토(S2-R)의 G 차선 결함 가운데 이 크레이트에 닿는 것을 고쳤다(주도 세션의 판정: S2-R 결정). 표면, fixture, 시험 틀은 그대로다.

1. **유니코드가 아닌 경로의 이유**(검토의 honesty-2). 계약 27이 `LayerReason::PathNotUnicode`를 더했다(`hbs_workspace.md` 27.42의 2): 경로가 유니코드가 아니고 `import` 줄이 있는 문서는 import를 읽을 수 없어 레지스트리 층과 벤치 층이 돌지 않는다. `layer_reason_text`는 그 이유를 `들여올 파일을 읽지 못함: 경로가 유니코드가 아님`으로 보이고(9.9의 표) 띠는 두 층에 `쓸 수 없음(그 이유)`를 보인다. 새 글은 [출발점]이고 9.13의 묻는 것 1의 다른 [출발점] 글과 함께 소유자 화면 확인표 1차에 오른다. 명령줄의 같은 거절(`hbs_cli.md` 8.2의 `경로가 유니코드가 아니다`)과 같은 뜻의 메시지다. 시험: `tests/surface/part2.rs`(띠의 글), `tests/fixture/part2.rs`(9.9의 새 행).
2. **포커스가 떠난 뒤 온 완성 목록**(검토의 ui-2, 계약의 문제 18). 9.5의 1은 요청 때만 포커스를 보았고 2에는 포커스 조건이 없었다. 목록은 언제나 배경에서 지어져 사건으로 오므로, 글자를 친 뒤 목록이 오기 전에 포커스가 옮겨지면(`ctrl-p`, 탐색이나 개요를 누름) 키트의 blur는 아직 없는 메뉴를 닫을 수 없고, 늦게 온 목록이 포커스 없는 편집기에 메뉴로 섰다(키는 다른 곳으로 가고 메뉴는 다음 선택 변경까지 남았다). 이제 목록을 쓰는 조건에 "위젯에 포커스가 있다"를 더했다(9.5의 2). 결정 17절의 (c)("포커스가 있을 때만 답한다")를 요청 때와 답할 때 모두로 읽었다. 명시적 요청도 같다: 요청 때는 팔레트가 포커스를 쥐므로 보지 않지만, 팔레트가 닫히고 포커스가 편집기로 돌아온 뒤 오는 목록은 메뉴가 된다. 다른 영역에서 팔레트로 돌린 `편집기: 완성 보이기`는 포커스가 그 영역으로 돌아가므로 메뉴가 서지 않는다(계약의 문제 18의 둘째 경우). 키트 수준 가드(결정 17절의 후보)는 두지 않았다: 키트를 바꾸지 않고 주인의 조건 하나로 닫힌다. 표면은 그대로다. 시험: `tests/part2/completion.rs`의 `a_list_that_comes_after_the_focus_left_gets_no_menu`(글자를 친 뒤 목록이 오기 전에 포커스를 개요로 옮기면 메뉴가 없다. 명시적 요청도 같다. 돌아와 친 글자에는 메뉴가 있다). 조건을 지운 변이가 잡혔다.
3. **개요의 원천을 배경에서**(검토의 ui-3, 계약의 문제 13). 9.7의 4는 원천이 "작다"고 적었지만 항목 수는 문서 크기를 따라 자라고 상한이 없다(`DOCUMENT_MAX_BYTES` 안에서 수만 개). 패널은 분석의 `Updated`마다 전경에서 항목마다 제목을 복제하고 id를 `format!`하고 부모의 표와 줄의 표를 지었으며, 앞 원천을 전경에서 놓았다. 셸이 시작할 때 모든 패널을 지으므로 보이지 않는 패널도 그랬다. 이제 그 일(`outline_rows`, id, 부모의 표, 줄의 표)은 배경 실행기에서 하고 끝난 것만 전경에서 트리에 준다(9.7의 4). 탐색 화면의 원천과 같은 꼴이다(`hbs_view_explorer`의 짓기 번호와 놓기). 원천의 부분은 `Arc`로 나눠 쥐어 트리의 사본은 손잡이만 놓고, 패널이 쥔 앞 원천(분석과 표 포함)은 배경에서 놓는다. 짓기에는 번호가 있어 뒤에 시작한 짓기가 있으면 앞의 짓기는 끝나도 버리고, 선택이 다른 문서로 옮기거나 문서가 닫히면 번호를 올려 짓는 중인 것도 버린다. 그래서 첫 개요를 짓는 동안은 `찾는 중`이고(9.7의 2), 새 분석의 개요를 짓는 동안은 보이던 개요다(낡았으면 `낡음`). 패널이 보일 때만 짓는 길은 택하지 않았다: 보일 때에도 전경의 일이 항목 수에 비례하기 때문이다. 표면은 그대로다. 시험: `tests/part2/outline.rs`의 `a_new_outline_is_made_off_the_foreground_and_the_one_it_replaces_is_released`(새 분석을 낸 뒤 실행기가 돌기 전에는 기록의 행과 트리가 그린 행이 앞의 것이다. 한 걸음씩 돌려 새 행이 들어선 걸음에서 앞 행은 아직 돌지 않은 놓기가 쥐고, 다 돈 뒤에는 시험만 쥔다), `of_two_outlines_published_before_the_executor_runs_only_the_last_is_shown`(실행기가 돌기 전에 낸 두 분석에서 앞의 개요는 한 번도 보이지 않는다). 전경에서 짓는 변이, 앞 원천을 전경에서 놓는 변이, 짓기 번호의 검사를 지운 변이가 각각 잡혔다.

## 10. Zed의 본보기와 차이, 출처

- **본보기.** Zed의 에디터와 찾기 막대다. Zed의 에디터 크레이트는 GPL이라 열지 않았고 근거는 참고서 §8과 `hbs_ui.md` 46.14다. 뷰의 몫에 닿는 것만 적는다.
- **따르는 것.** 대소문자를 가리지 않는 것이 기본(참고서 §8.7 `search.case_sensitive` false. 옵션은 키트의 것). 들여쓰기는 빈칸(참고서 §8.3 `hard_tabs` false, 설계 6.2). 줄 주석(참고서 §8.4). 있는 줄바꿈을 그대로 둠(참고서 §8.11 `line_ending` `detect`).
- **다르게 하는 것**(`ux.md` 4.1의 표). 줄바꿈이 하나도 없는 글에 넣는 줄바꿈은 LF다. Zed는 Windows에서 CRLF다(참고서 §8.11). 정규식, 낱말 단위, 선택 안 찾기가 없다(참고서 §8.7).
- **우리가 정한 것** [출발점]. 대소문자를 가리지 않는 맞춤의 스칼라 규칙, BOM을 찾지 않음, 모두 바꾸기가 막대의 상한에 묶이지 않음, 드러내기의 첫 비지 않은 칸과 앞 방향의 범위, 다른 판의 범위를 없는 범위로 다룸, 4절의 두 글. Zed에서 모두 바꾸기가 되돌리기 한 번인지는 확인하지 못했다(참고서 §8.7).
- **출처.** 참고서 §8.3, §8.4, §8.7, §8.11. `ux.md` 3절, 4절, 4.1, 4.2, 4.4, 4.7, 4.8, 10절. 설계 6.2절, 10장, 11장.

## 11. 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 c1이 정했다).

1. `SourceNotice::RenderFailed(SharedString)`을 더했다. 계획 5.3의 5는 위젯의 `RenderFailed`를 알림으로 다시 내라고 하는데 계획의 표면에 그 갈래가 없었다.
2. 계획의 `SourceNotice::TargetNotInThisStage`는 `SourceNotice::NotInThisStage`다. `Test` 대상의 드러내기(계획 5.3의 7)와 함께, 1부에서 완성을 보이는 키(`CompletionRequested { typed: false }`)도 이 표지를 낸다(3.5의 3). 그러지 않으면 S2-G1 뒤의 `ctrl-space`가 1부에서 아무것도 보이지 않는다(G-1). S2-G9가 이 표지를 지웠다(3.5의 3, 9.14).
3. 계획의 `CompletionUnavailable(이유)`와 `FixRefused(값)`은 행 c1에 없다. 그 값의 타입(계약 27 행 b의 완성 이유, 계약 22의 `FixRefusal`)이 이 꾸러미의 base에 없다. 두 열거를 `#[non_exhaustive]`로 두어 행 c2가 더한다.
4. 두 열거에 `Display`와 문구 상수 둘(`NOTICE_TARGET_GONE`, `ERROR_UNKNOWN_DOCUMENT`)을 두었다. 계획 G-8("보이는 글의 상수")과 부록 G4.3의 "one-line texts as constants"를 따른 것이다. 조립이 갈래를 짜 맞추지 않으므로 행 c2가 갈래를 더해도 조립의 코드가 깨지지 않는다(G-14). 셸의 `ShellNotice`가 글을 싣는 것과 같은 꼴이다(`hbs_shell.md` 48.8).
5. `SourceViewFrame`의 1부 기록: `document`, `revision`, `text`, `generation`, `selection`, `editor`. 계획은 "the editor's frame plus (part 2)"만 적었다. 1부의 사례(밖에서 온 변경의 캐럿, 배경 결과 전의 글)가 위젯의 선택과 글을 보아야 하는데 뷰는 위젯을 내주지 않는다(계획 G-8).
6. 읽기: 다시 읽기의 `Reset`은 "원인 `Reload`이고 `span.old`가 쥔 글 전체"로 읽었다(3.3의 3). 쥔 판이 `before`가 아닌 변경도 `Reset`이다. `Replaced`를 위젯이 거부하면 `Reset`이다(46.9). 서비스의 거부는 그 갈래 없이 `Rejected(Refused)`다. 다른 판의 `Range`는 `TargetGone`이다. 드러내기는 포커스를 옮기지 않는다. 1부의 `ShowCompletions`는 `perform`에서 `Err(NotInThisStage)`였다(S2-G9가 그 갈래를 지웠다). 찾기는 BOM 뒤부터이고, 모두 바꾸기는 막대의 상한에 묶이지 않으며, 바꾸기의 `Err(Stale)`은 알림이다.

**주도 세션에 묻는 것.**

1. **문구 둘.** `가려는 자리가 글에 없음`(`TargetGone`)와 `문서가 열려 있지 않음`(`UnknownDocument`)는 계획, 결정, `ux.md`에 없어 행 c1이 정한 [출발점]이다. `ux.md` 3절의 메시지 목록에 더할지와 소유자 화면 확인표 1차에 올릴지.
2. **`ux.md`에 적을 차이.** 10절의 "우리가 정한 것"(찾기의 맞춤 규칙과 모두 바꾸기의 범위)을 `ux.md` 4.4에 적는 일.

## 12. 3부의 공유 선택과 진단 띠

`SourceViewFrame::followed_line() -> Option<LineId>`는 원문이 실제로 따라가서 보인 마지막 외부 선택의 줄이다. 처음과 b2 골격에는 `None`이다. S3-G5a가 원문 뷰와 49.31의 본문을 잇는다. 호출자는 이 뷰의 문서, 분석, `Navigator`를 같은 작업공간에서 준다. 선택을 만들어 보내는 각 뷰는 그 탐색기가 발급한 서로 다른 표지를 갖는다(계약 27).

- 같은 문서의 `SelectionChanged`에 남의 표지가 있으면 현재 스냅샷에서 그 `LineId`를 찾아 캐럿을 줄 처음에 두고 줄을 드러낸다. 낡은 리비전의 바이트 범위는 쓰지 않는다. 그때 키보드 포커스는 선택을 보낸 영역에 둔다. 캐럿을 옮긴 결과를 같은 선택으로 다시 발행하지 않는다.
- 자기 표지, 다른 문서, 현재 문서에 없는 줄, 조합 중이면 외부 선택으로 캐럿·그리기 기록을 바꾸지 않는다. 키트의 조합 상태를 읽고 원래의 조합 글과 범위를 보존한다. 사용자가 쓰던 줄을 외부 선택으로 적지 않는다. 완료된 선택에 화면 좌표나 줄 번호를 저장하지 않는다.
- 분석 스냅샷에 위치와 함께 온 발견은 그 문서의 진단으로 그리고, 사용한 팩의 메모는 9.4의 팩 원천과 상태 그대로 그린다. `PlaceNotRead(User)`이면 `팩 자리 user: 쓸 수 없음(읽지 않음)`이다. 3부의 작업공간은 사용자 자리를 읽지 않는다. 분석에 오지 않은 전역 문제에 문서 위치를 붙이거나 그 문서의 진단 개수에 더하지 않는다. 읽어서 확인하는 범위가 바뀌면 받은 사실에만 아래 글을 쓴다. 링크의 대상·종류를 짐작하지 않는다.

| 레지스트리가 밝힌 사실 | 진단 띠와 문제 패널의 글 |
|---|---|
| 자리 안 항목이 링크 | `팩 자리 <자리>: <folder>: 쓸 수 없음(링크는 따라가지 않음)` |
| 자리 자체가 링크 | `팩 자리 <자리>: 쓸 수 없음(링크는 따라가지 않음)` |
| 팩 안 파일 경로가 링크 | `<경로>: 쓸 수 없음(링크는 따라가지 않음)` |
| 사용자 자리의 고정되지 않은 항목 | `팩 자리 <자리>: <folder>: 쓸 수 없음(프로젝트가 고정하지 않은 팩)` |
| 고정되지 않은 항목이 상한을 넘음 | `팩 자리 <자리>: 프로젝트가 고정하지 않은 항목이 <limit>개보다 많다. 하나씩 적지 않았다` |
| 판이 불명이라 고정에 맞는지 알 수 없음 | `팩 자리 <자리>: <folders>: 판을 읽지 못해 고정 <id>에 맞는지 모른다. 어느 판도 쓰지 않는다` |
| 고정과 맞는 사용자 판이 여럿 | `팩 <id>: 고정에 맞는 사용자 자리의 판이 둘 이상이다(<versions>). 어느 쪽도 쓰지 않는다` |

자리 안 이름들과 판들은 입력의 차례대로 쉼표와 한 칸으로 잇는다. CLI 20.9의 뜻을 따르며 UI에는 실행 파일 접두어가 없다(S3-CS, 결정 20).

`tests/highlight/`의 사례는 처음의 기록, 같은 줄의 서로 다른 표지, 자기 선택의 무시, 다른 문서, 편집 뒤 남은 줄 id, 조합 도중 선택, 캐럿·포커스·기록을 구분한다. 조립 49.31에서는 원문 캐럿 → 카드와 다이어그램, 카드 선택 → 원문 복귀, 탐색 또는 다른 하위 보기에서 완성을 불러 원문 메뉴 열기를 함께 본다. 손 거절 fixture `fixtures::refused::wrong_document_fix()`는 S2-CG 31.4의 조립 시험에 공급한다. 근거는 EDT-8·EDT-10, UX 2.1.2·4.8·10, 설계 10장, 참고서 14.3·24·25, S2-CG 29·31·34절과 OD-27이다. 실제 창의 선택 띠와 한글 조합 모양은 소유자 확인표 2차의 대상이다.

S3-G5a는 외부 선택을 받으면 그 문서의 현재 줄 id를 찾아 들여쓰기 앞의 첫 바이트에 캐럿을 둔다. 이미 보고한 줄을 함께 기록해 원문에서 같은 선택을 다시 발행하지 않는다. 조합 중에는 위치와 기록을 유지한다. 확인은 키트의 조합 값, 현재 캐럿, 실제 탐색 사건 수, 두 뷰의 포커스 기록을 쓴다.

조립이 탭의 저장 요청을 받으면 원문 보기의 `commit_composition`이 46.10의 편집기 확정을 거친 뒤 문서 바이트를 저장한다. IME가 보호하는 단축키와 외부 줄 선택은 조합을 유지한다. 탭 사이의 포커스 이동은 편집기의 포커스 이탈 경로에서 확정한다.

## 시나리오 구조 편집 (ADR 0037 B)

선택한 문서·판·원문 줄에서 ux 5.1절의 작성 흐름을 연다. 단계 카드의 작성 단추와 원문 줄 메뉴, 팔레트는 같은 작성 조작을 사용한다. 초점 이동·확정·취소는 키보드로 할 수 있다. 원문 밖의 시나리오 상태를 따로 저장하지 않는다.

### 원문의 문맥 메뉴 (꾸러미 FX-AUTH, 판정 97, FR-UXA-53)

ux 5.1의 "원문의 줄 메뉴"는 문맥 메뉴다. 위젯이 오른쪽 단추, `shift-f10`, 메뉴 키로 묻고(`LineMenuRequest`, `hbs_ui.md` 28.18) 뷰가 답한다. 전에는 오른쪽 단추가 메뉴 없이 구조 편집을 바로 열었다.

- **항목.** 차례대로 위젯의 클립보드 항목 넷(`DocumentEditor::clipboard_items`: 잘라내기, 복사, 붙여넣기, 모두 선택)과 구조 편집(`CONTEXT_EDIT_STRUCTURE`, `Edit structure` / `구조 편집`)이다. 문서 종류가 테스트 파일이 아니면 구조 편집은 숨기지 않고 `쓸 수 없음(테스트 파일이 아님)`(`CONTEXT_NOT_A_TEST_FILE`)으로 꺼진다. 글은 창의 언어다.
- **받기.** 클립보드 항목은 그 키와 같은 일을 한다(`perform`, 거절은 `Rejected` 알림). 구조 편집은 메뉴를 연 자리의 줄로 `AuthorLine`을 보낸다. 조립이 그 줄로 구조 편집 대화 상자를 연다(전과 같은 사건).
- **닫기.** `escape`와 28.6의 닫힘이 메뉴를 닫고 포커스는 원문에 남는다. 문맥 메뉴가 완성이나 빠른 수정 메뉴를 바꾸면 그 메뉴의 상태도 버린다.
- 시험은 `hbstudio`의 `fx_auth::context_menu`다(두 언어, 오른쪽 단추, 두 키, `escape`와 포커스, 복사와 잘라내기, 테스트 파일이 아닌 문서).

## 7단계 · 한국어를 고르던 기본을 지움 (S7-LANG4, ACC-7.5)

뷰의 글은 그리는 창의 언어로 짓는다. 한국어를 고르던 언어 없는 함수(`strip_items`, `layer_name`, `layer_reason_text`, `count_text`, `unavailable_text`, `stale_text`, `pack_state_word`, `pack_note_text`, `item_note`, `unsaved_inputs_text`, `severity_label`, `quick_fix_title`, `finding_mark`, `completion_menu_item`, `quick_fix_menu_item`, `outline_rows`)와 `SourceViewError`, `SourceNotice`, `CompletionUnavailable`의 한국어 `Display`(그래서 `SourceViewError`의 `std::error::Error`도)를 지웠다. 공개 표면은 `_in(UiLanguage, …)` 짝이고, 9절과 9.9절의 표와 문구는 그 한국어 판이다. 이 단계 앞의 기록(된 일의 표, 묻는 것)은 그때의 이름을 그대로 둔다. `layer_reason_text_in(UiLanguage, reason)`은 `hbs_workspace::layer_reason_text_in`을 창의 언어로 부른다. 개요 패널의 트리 거절(`OutlineEvent::Refused`)도 그 창의 언어로 짓는다.

## 꾸러미 FX-UI1b (물결 2)

시험은 `tests/part2/fx_ui1b.rs`, `tests/surface/part2.rs`, `tests/part2/strip.rs`, `tests/part2/completion.rs`, `tests/part1/{editing,notices,outside}.rs`, `hbstudio`의 `fx_ui1b::views`다.

- **진단 띠의 0**(FR-UXA-30). 이 파일 종류에 없는 층(`NotThisKind`)은 띠에서 빠진다. 적용되는 층이 모두 돌았으면 수가 0이어도 수를 보인다. 어느 층도 적용되지 않는 파일은 `검사: 쓸 수 없음(이 파일 종류에는 없음)` 항목 하나다(전에는 세 층의 같은 이유가 나란히 섰다).
- **층 이유의 원인**(FR-UXA-44). 9.9의 표. 프로필의 이유는 ` · {원인}`을 단다: `layer_reason_text_in(언어, 이유)`는 `hbs_workspace::layer_reason_with_cause_in`을 부른다(`hbs_workspace.md`의 FX-UI1b 절).
- **명시적 완성의 신호**(FR-UXA-28, FR-UXA-52). 명시적 요청(`ShowCompletions`, Ctrl+Space)에 항목이 없으면, 목록에 이유(`problem`)가 있을 때 `CompletionUnavailable(Ambiguous(이유))`, 없을 때 `NoCompletions`를 알린다. 친 글자의 요청은 전처럼 말이 없다(`ux.md` 4.8).
- **다른 문맥의 목록**(GEN-X-06). 완성 목록은 문서 판, 레지스트리, 위젯 세대와 함께 문맥 세대(`CompletionList.context`)가 지금 것일 때만 보인다. 보인 메뉴에서 고를 때도 문맥 세대를 다시 보고, 바뀌었으면 메뉴를 닫고 아무것도 넣지 않는다.
- **완성 항목의 프로필**(GEN-R-7). `$dut.` 값과 `dut.` 절차의 메뉴 행은 보조 글(`detail`)에 그 값이 온 프로필의 파일 이름(`CompletionList.profile`)을 단다. 고른 프로필이 테스트의 `duts`에 없어도 어느 프로필의 값인지 보인다. 목록 프로필의 값을 내놓는 것은 FX-GEN의 몫이다(판단 D-19).
- **편집 거절의 까닭**(FR-UXA-34). 문서 서비스가 편집을 거절하면 알림은 그 까닭(`EditRefused(EditFailure)`)이다. 전에는 안전 잠금만 까닭을 달고 나머지는 `Rejected(Refused)`였다.
- **중단점의 메모**(FR-UXA-24, FR-UXA-25). 진단 띠 끝의 중단점 메모는 경고 아이콘의 `StatusLabel`이고, 창의 언어가 바뀌면 다시 짓는다.
  - **gutter와 중단점 목록의 한 답**(꾸러미 FX-BRK). gutter의 표식과 메모는 `Documents::shown_breakpoints`가 잡은 일의 답(`hbs_workspace::BreakpointRow::shown`)에서 짓는다. 실행·디버그 패널의 중단점 목록이 같은 답을 그리므로 두 곳은 같은 상태다(`hbs_view_run.md`의 FX-BRK 절). 표식과 메모는 전과 같다. 시험은 `hbstudio`의 `fx_brk`다.
  - 중단점에 확인 대기 사유가 있으면 현재 언어의 위치와 사유를 함께 표시한다. 예를 들어 둘째 줄은 영어 `line 2 · Breakpoint awaiting confirmation`, 한국어 `2줄 · 중단점 확인 대기`다.
  - **계획 재생의 자리**(꾸러미 FX-REPLAY, 판정 96 물결 3; FR-GAP-4, FR-UXB-2, FR-ALL-09). `set_plan_position(line: Option<LineId>, words: Option<LocalizedText>, cx)`는 조립이 주는 계획 재생의 이 문서 안 자리다. `line`이 있으면 gutter는 실행 중 위치와 같은 표식(`GutterMark::Position`)을 그 줄에 그린다: 실행 중 위치(`Documents::live_step`)가 없을 때의 표식이다(실행이 시작되면 재생은 끝난다). 띠의 중단점 메모 뒤에 `words`를 상태 라벨로 보인다: `계획 · n줄`(Info). 낡은 재생은 `line` 없이 `계획 · 낡음`(Refresh, Hint 색조)만 받는다: 낡은 자리를 지금 자리처럼 그리지 않는다. 둘 다 없으면 이 문서에 재생의 자리가 없다. 글은 `refresh_debug_gutter`에서 창의 언어로 짓고 그리기에서 짓지 않는다. 줄의 행 번호는 그 일의 배경 작업이 찾는다. `plan_position()`은 받은 줄과 보이는 글이다. 시험은 `hbstudio`의 `fx_replay`다.
- **변환 보기의 거절 줄**(FR-UXA-57). `TestFormatView`는 거절 행을 누르면(트리의 `Activated`) `TestFormatEvent::GoToLine(줄)`을 낸다. 조립은 원문 보기로 바꾸고 캐럿을 그 줄로 옮긴다. `tree()`(기능 `fixtures`)는 시험이 행을 누르는 자리다.

## 변환한 CSV 표 (UIX-B)

원문 줄 목록과 변환 표는 같은 포커스 핸들을 사용한다. 변환 완료, 열린 보기로 복귀, 언어 변경으로 표를 다시 만들어도 셸의 키와 현재 보기의 행 이동·활성이 이어진다.

변환된 CSV의 고정 머리와 가상 행은 TC#, Sequence, Command, Params, WindowTime, Description 및 근거가 있는 .hbt 줄 번호를 보여 준다. TC#/Sequence가 바뀔 때 배경 띠가 바뀐다. 선택한 행의 Details는 원래 CSV 레코드와 해당 소스 줄을 보인다. 거부 표에서는 줄·사유·설명·원문을 보이며 Enter나 두 번 누르기로 원본 줄을 요청한다. 창 없는 조립 시험은 TestFormatView::csv_frame에서 그린 행과 셀을 읽는다.

CSV 표는 ADR 0053 결정 8의 읽기 전용 변환 보기다. 편집은 원문에서 한다. 상세에는 CSV 행 번호, TC#/Sequence, 대응하는 .hbt 줄과 원문을 보인다. within 행은 창 선언과 그 안의 문장을 함께 가리킨다.

CSV 표의 첫 열은 머리글을 포함한 CSV 원문 행 번호(#)이며 WindowTime은 ms다. 띠에 파일 이름과 행·슬롯 수를 보인다. 조립은 `TestFormatView::bind_csv_export`로 File 메뉴와 같은 내보내기 명령을 연결한다. 고른 행의 상세는 TC와 Sequence, CSV 원문과 해당 .hbt 줄을 보인다. 변환 표의 최소 폭은 55.5rem이고, 거부 표의 최소 폭은 55rem이다. 거부 표는 줄 번호(3rem), 이유(12rem), 세부(18rem), 원문(남는 폭) 순이다. 원문에는 최소 22rem이 남는다. 더 좁은 창에서는 머리의 안내가 다음 줄로 넘어가 표의 행을 볼 수 있다. 셀의 툴팁과 선택한 행 아래 설명에서 전문을 확인한다. Enter나 두 번 누르기로 원문으로 이동한다.

## 소유자 리뷰의 표시 (ADR 0054)

조립은 프로젝트 경로 뷰를 `SourceView::editor_toolbar(path, cx)`에 넘기고 그 결과를 문서 탭의 편집기 도구 줄에 둔다. 이 줄은 경로와 원문 캐럿의 범위만 보인다. 진단 수, 검사 상태, 팩 상태, 중단점 알림은 상태 표시줄의 문서 묶음에 있다(꾸러미 UXR-RUN2, 아래 그 절. 전에는 이 줄에 진단 수와 팩 상태가 함께 있었다). 진단의 종류와 확인된 팩의 전체 글은 툴팁에 있다.

## 소유자 리뷰 회차의 표시

개요 행은 편집기 캐럿을 따른다. 파일의 소스 위치를 알 때 줄 번호를 보인다. 꺾쇠 또는 좌우 키로 구역을 접고 펼치며 Enter는 그 줄로 이동한다.

도구 줄은 공유 선택이 가리키는 현재 문서의 최상위 범위를 표시한다. 진단 수(꾸러미 UXR-RUN2부터 상태 표시줄의 문서 묶음)에서 오류와 경고는 검사를 적용한 문서에서 0도 보이며 풀리지 않음과 힌트는 양수일 때 보인다. 풀리지 않음은 물음표 아이콘을 쓴다. CSV의 원문 열은 줄 번호나 줄 범위를 표시한다.

도구 줄에는 현재 범위가 들어갈 자리를 둔다(꾸러미 UXR-RUN2 전에는 진단 수와 함께였다). 긴 문서 경로와 범위 이름은 각자의 칸 안에서 줄이고 전체 이름을 툴팁에 보인다.

원문 진단 줄과 문서 묶음의 풀리지 않음은 같은 심각도 아이콘을 쓴다. 팩은 팩 아이콘으로 구분하고 설치 상태 전문은 툴팁에도 둔다. 변환된 CSV의 상세 코드에서는 대응하는 원문 줄들의 공통 들여쓰기만 덜어낸다.

CSV 표는 확대하면 가로 막대로 모든 열에 닿는다. Params에는 양의 너비를 두고, 거부 표에서 가장 넓은 열은 원문(Source text)이다. 원문 칸은 앞 공백과 탭을 덜어 왼쪽을 맞춘다. 그 칸의 툴팁과 선택 행의 아래 코드에는 들여쓰기를 포함한 원문을 그대로 둔다. 세부 열은 변환기가 낸 번역 또는 원래 사유 글을 그대로 쓴다. 문서 묶음의 항목 사이에는 상태 표시줄의 항목 간격을 쓴다. 문서 묶음은 좁아지면 팩 이름을 먼저 줄인다. 도구 줄의 폴더와 파일 마디에는 앞 글자와 말줄임표, 그 뒤에는 현재 범위를 위한 자리가 남고, 팩의 설치 상태는 끝까지 보인다.

CSV 코드 칸은 내용 글꼴의 줄 높이로 밑줄·꼬리·악센트를 보인다. 변환 표를 준비할 때 현재 글꼴로 Params 값을 재어 가장 긴 값과 양쪽 여백이 들어갈 표 너비를 정한다. 진단 아이콘과 수, 진단 항목 사이는 상태 표시줄의 간격이다(꾸러미 UXR-RUN2 전에는 도구 줄에서 경로와 진단 수가 한 줄에 들어가지 않으면 진단 수가 경로 아래에 놓였다).

## 변환기의 값으로 그리는 CSV 표 (꾸러미 FU3-PLAN)

- `.hbt`를 CSV로 보는 표는 변환기의 행(`hbs_workspace::scenario_file::Format::csv_table`, 곧 `hbs_plan::scenario_csv`의 `CsvTable`)으로 짓는다. 뷰는 그 표를 `hbs_workspace::scenario_file`이 다시 내보낸 `CsvTable`, `CsvRow`로 이름 지어 받는다(`csv_grid::Grid::converted(&CsvTable, …)`, 꾸러미 FU3-KIT K2. 앞에는 타입을 추론으로만 쓰고 뷰의 `Converted`로 옮겨 담았다). 행마다 CSV 원문의 줄(`#`), 레코드(Details의 `CSV n행`), 인용을 풀기 전의 여섯 셀, 그 행의 슬롯 줄과 자기 줄(`.hbt` 열과 Details의 원문)이 변환기의 값이다. 뷰는 CSV 글을 다시 읽거나 인용을 풀지 않고, 원문을 변환기의 차례로 다시 걸어 줄을 짝짓지 않는다. 슬롯 띠와 슬롯 수는 셀의 TC#·Sequence로 정한다.
- 거부 표의 이유 낱말은 변환기의 한 표(`Reason::label`), 세부는 그 언어의 세부(`Refusal::detail_in`)다. 뷰에 이유 낱말의 표가 없다. 팩이 CSV 꼴을 선언하지 않은 줄은 `대응 없음` / `No mapping`이고 세부에 `역할.동작`이 있다(`ux.md` 3절 `변환할 수 없음`).
- 거부 화면의 안내 문장(`모든 줄을 변환할 수 있을 때만 CSV 파일을 만든다`)은 띠의 오른쪽 끝에 선다(견본 6판 `csvRefusals`). 변환 화면의 행·슬롯 수는 제목 뒤에 그대로 붙는다.
- 시험: `src/csv_grid.rs`의 `the_cells_are_the_converter_s_and_not_the_record_read_back`, `tests/part2/csv_grid.rs`의 `the_grid_draws_the_converter_s_rows_and_their_source_lines`, `a_refusal_row_shows_the_converter_s_reason_and_detail`, `the_painted_csv_view_is_the_converter_s_table_and_refusals`, `the_refusal_note_stands_at_the_right_end_of_the_strip`.
- **Details의 막대(꾸러미 BB3-FIX-UI, BB3-UI F1).** 고른 행의 Details는 보기 높이의 35 %까지이고, 그보다 높으면 Details가 세로로 넘기며 키트의 막대가 Details 위에 보인다(`ux.md` 4절, J57). 고른 행이 없거나 거부 표면 막대도 없다. `TestFormatView::details_scrollbar()`(기능 `fixtures`)가 마지막 paint의 막대다. 시험: `tests/part2/csv_grid.rs`의 `csv_details_taller_than_their_place_show_the_kit_bar`.

## 도구 줄의 자리 (꾸러미 FU3-PLAN)

꾸러미 UXR-RUN2가 진단 수, 검사 상태, 팩 항목, 중단점 알림을 상태 표시줄의 문서 묶음으로 옮겼다(아래 「꾸러미 UXR-RUN2」). 이 절의 경로·범위 규칙은 그대로이고, 진단 수와 팩 항목에 관한 줄(두 줄 배치, J86)은 그 전의 배치의 기록이다. 팩 이름이 먼저 줄고 설치 상태가 온전한 규칙과 아이콘이 줄지 않는 규칙(R2)은 문서 묶음에서 그대로다.

- 경로와 범위는 자기 너비를 갖는다. 진단 수와 함께인 무리는 남는 자리로 늘어나고 그 자리는 범위와 진단 수 사이에 남는다. 경로는 무리 너비의 일정 비율로 묶이지 않는다. 자리가 남는 동안 경로, 범위, 팩 이름은 줄지 않는다(UIX 소유자 확인 R1).
- 자리가 모자라면 팩 이름과 층 항목의 글이 먼저 앞 글자와 말줄임표까지 줄고(그 항목들이 경로 무리보다 훨씬 빨리 준다. 온전한 글은 툴팁에 있다), 그다음 경로와 범위가 줄며, 팩의 설치 상태는 끝까지 보인다.
- 진단 수는 경로와 범위의 오른쪽, 같은 줄에 남고 경로와 범위가 최소 너비까지 준다. 최소 너비는 범위가 있으면 5.1 rem(경로의 두 이름 첫 글자와 말줄임표, 구분자, 범위의 첫 글자), 범위 없이 경로만이면 3.6 rem이다.
- 최소 너비의 경로·범위와 진단 수가 팩 항목 옆 한 줄에 들지 않으면 진단 수가 경로 아래 줄의 오른쪽으로 내려간다(판정 J86). 범위가 있든 없든 같은 규칙이다. 꾸러미 FU3-FIX-B 앞에는 범위가 있으면 내려가지 않아, +4 영어 CSV 도구 줄에서 팩의 아이콘과 이름이 경고 수 위에 그려졌다.
  - 두 줄은 도구 줄 높이(2 rem) 안에 든다: 범위는 쌓은 줄 상자(1.25 em, 1.09 rem)이고 진단 수의 줄은 아이콘 높이(0.85 rem)다.
  - 진단 수 무리는 줄지 않는다. 경로와 진단 수의 무리는 진단 수보다도, 최소 경로보다도 좁아지지 않는다. 그래서 진단 수와 팩 항목은 겹치지 않고, 진단 수의 아이콘과 숫자는 잘리지 않는다.
  - 남은 한계: 도구 줄이 최소 경로·범위와 팩 항목의 최소 너비(팩 이름의 첫 글자와 말줄임표, 설치 상태 전체)의 합보다 좁으면 줄의 앞부터 가려진다. 경로가 먼저 가려지고(진단 수는 아래 줄 오른쪽에 있다), 그보다 좁으면 진단 수의 왼쪽도 가려진다. 팩의 설치 상태는 끝까지 보인다. +4 영어에서 그 너비는 404 DIP다.
- 아이콘만인 항목(확인된 팩)은 줄지 않고, 글이 있는 항목의 아이콘도 글에 자리를 내주지 않는다(R2).
- 시험(꾸러미 UXR-RUN2가 새 배치로 다시 썼다): `tests/part2/strip.rs`의 `the_toolbar_cuts_no_path_scope_or_pack_name_while_it_has_room`, `a_zoomed_group_keeps_the_size_of_the_verified_pack_icon`, `the_toolbar_is_the_path_and_scope_and_the_facts_are_the_groups`(범위 있음, 미검증 팩, +4·기본·최소 크기, 두 언어).

## CSV 초안의 표면 (꾸러미 CSVD, ADR 0056)

꾸러미 CSVD는 이 뷰를 바꾸지 않는다. 엄격한 변환의 보기와 토글, CSV 표, 거부 표는 그대로다. 초안의 화면(가져오기의 초안 갈래, 빠른 수정 「이 줄 다시 변환」 / "Convert this line again", 탭의 `초안(변환 안 된 줄 <n>)` / `Draft (<n> unconverted lines)`, 카드와 문제 패널의 자리 줄)은 꾸러미 CSVD-G가 다음 표면으로 짓는다.

- 초안: `hbs_plan::scenario_csv::draft`(글, 바뀐 행 수, 이유마다의 자리 수).
- 다시 변환: `hbs_plan::scenario_csv::reconvert`(패치, 또는 `NotUnconverted`·`Hold`·`Refused`).
- 자리의 수와 자리: `hbs_plan::scenario_csv::unconverted_lines(&Script)`, 계획의 진단 `unconverted-line`([hbs_plan.md](hbs_plan.md) 4.12절).
- 낱말: `hbs_plan::scenario_csv::unconverted_label`과 `ux.md` 3절. 원문 뷰의 토큰은 `hbs_script`의 토큰 부류 그대로다(`unconverted`와 이유는 키워드, 원문은 글, [hbs_script.md](hbs_script.md) 31절).

## CSV 초안의 화면 (꾸러미 CSVD-G, ADR 0056)

- **빠른 수정 「이 줄 다시 변환」 / "Convert this line again".** `hbs_plan`의 `unconverted-line`이 행의 자리 줄에 있으면 그 발견의 수정은 `FixState::ConvertAgain(줄)`이다([hbs_workspace.md](hbs_workspace.md)의 「꾸러미 CSVD-G」). `offers_fix`가 그것에도 참이고 `QUICK_FIX_TITLES`에 그 종류의 행이 있다(일곱째: `hbs_script.md` 24절의 여섯 뒤, 이 수정은 스크립트가 아니라 작업공간의 것이다). 메뉴의 행을 받으면 뷰가 `Analysis::reconvert`로 그 줄을 그 순간의 대응표로 다시 본다(배경 실행기). 풀리면 그 패치를 그 답이 읽은 판에 되돌리기 한 걸음으로 쓴다(`Documents::edit`, `EditMerge::NewStep`). 못 풀면 글을 그대로 두고 알림 `SourceNotice::ConvertAgain(ConvertAgainFailure)`를 낸다. 메뉴를 보인 뒤 텍스트 층이 낡았으면 지금처럼 `FixStale`이다. `hold` 줄에는 수정이 없다.
- **팔레트의 길.** `SourceView::convert_line_again(cx) -> Result<(), SourceViewError>`는 캐럿의 줄에 같은 일을 한다(조립의 `편집기: 이 줄 다시 변환`). 캐럿이 자리 줄이 아니면 알림이다. 뷰의 문서가 닫혔으면 `UnknownDocument`.
- **알림의 글.** `이 줄 다시 변환: <까닭>` / `Convert this line again: <reason>`. `ConvertAgainFailure`는 `Refused(ReconvertRefusal)`(슬롯의 행마다 `<줄> · 변환할 수 없음(<이유>: <세부>) · <원문>`, 또는 `쓸 수 없음(hold 줄은 사람이 지울 때까지 남음)`, `쓸 수 없음(변환 안 된 줄이 아님)`), `NoAnalysis`와 `Analysis(AnalysisError)`(완성의 거절과 같은 이유의 `쓸 수 없음(…)`), `Edit(EditFailure)`(그새 바뀐 문서 같은 것, `쓸 수 없음(…)`)다. `text_in(lang)`이 그 글이다.
- 시험: `hbstudio`의 `csvd_g::a_draft_is_marked_shown_refused_to_run_and_converted_again`(팔레트와 빠른 수정, 거부의 글과 그대로인 글, 고친 대응표로 그 슬롯만 바뀜, 되돌리기 한 걸음), `tests/fixture/part2.rs`의 `the_fix_titles_equal_their_copy_and_cover_the_kinds_with_a_fix`.

## 꾸러미 UXR-VIS: 치수

- 간격과 높이는 키트의 이름 붙은 단계이고(`hbs_ui.md`의 「꾸러미 UXR-VIS」), 크레이트의 단위 시험 `dimension_literals`가 리터럴이 없음을 본다. 남은 치수는 이름 붙은 상수(폭, 목록·대화상자 높이, 표지의 모양)이고 그 시험의 예외 목록에 이유와 함께 있다.
- CSV 표의 코드 칸과 그 폭을 재는 글은 본문 크기다(리뷰 L1). CSV 상세의 슬롯은 구역 머리 끝의 힌트 자리(`section_with_hint`)다. 원문 편집기는 내용 크기 그대로다.

## UXR-L2 · 거부 표의 원문 열 (꾸러미 UXR-L2, 용어집 7.3)

- **열 이름.** CSV 거부 표의 넷째 열(거부된 줄의 사용자 글 그대로)은 `원문` / `Source text`다(앞에는 영어가 `Original`). 용어집 7.3절이 문서의 글에 `Original`을 쓰지 않는다.

## 꾸러미 UXR-TEST: `test` 줄의 실행 표지 (계약 변경 UXR-C2, ADR 0071의 결정 2, `ux.md` 4.8 「실행 표지」)

- 장식을 지을 때(배경) 분석의 개요에서 깊이 0의 `test` 항목마다 지금 글의 행과 그 테스트의 `TestKey`를 모으고(`Decorated::runs`), 장식을 준 같은 세대에 위젯의 `DocumentEditor::set_run_marks`로 행을 준다. 위젯은 글에서 표지를 찾지 않는다. `.hbt`가 아닌 문서에는 표지가 없다.
- 표지를 누르면(위젯의 `RunMarkerPressed`, 왼쪽 단추) 그 테스트의 `RunMarkerAction { test, action: MarkerAction::Run }`을 낸다. 오른쪽 단추는 그 줄의 처음에 메뉴 `실행`·`디버그`·`결과로 가기`를 연다(편집기의 문맥 메뉴 틀, `MenuPurpose::Context`). 보기는 아무것도 시작하지 않는다: 조립이 직행 시작으로 돈다.
- 꺼진 이유는 조립이 준 판단이다(`MarkerJudgment { start, results }`, 두 언어). 뒤에 바뀜(꾸러미 UXR-W3K, 끝의 절): 판단은 조립이 `set_marker_judgments(MarkerJudgments)`로 주는 값이다(전에는 `set_marker_judge(MarkerJudge)`의 클로저). 직행 시작의 이유로 실행·디버그가, `기록 없음`으로 결과로 가기가 꺼진다. 꺼진 항목은 골라도 사건이 없다.
- 표면: `marker_rows(cx)`, `marker_test(row)`, `marker_menu_labels(test, cx)`, `choose_marker_item(test, index, cx)`, `press_marker(row, menu, cx)`.
- 표지의 툴팁(동작의 이름과 꺼진 이유)은 꾸러미 UXR-RUN2가 위젯의 gutter에 자리를 만들어 그린다(아래 그 절).

## 꾸러미 UXR-RUN2: 도구 줄의 사실을 상태 표시줄의 문서 묶음으로, 표지의 툴팁 (계약 변경 UXR-C2, ADR 0071의 결정 7, `ux.md` 1 「문서 묶음」, 4.8)

- **도구 줄.** `editor_toolbar`의 줄은 경로와 캐럿의 범위뿐이고 한 줄이다(보기 고르기와 [실행]은 셸의 도구 줄이 둔다). 진단 수, 검사 상태, 팩 항목, 중단점 알림을 그리지 않는다. 도구 줄에 붙이지 않은 뷰(`editor_toolbar`를 부르지 않은 뷰)가 자기 위에 그리는 줄도 범위뿐이다.
- **문서 묶음의 사실.** `SourceView::status_facts(cx) -> AnyView`가 상태 표시줄의 문서 묶음에서 진단 수 뒤에 서는 사실의 뷰다. 뷰마다 하나를 짓고(약한 참조로 뷰를 따른다) 조립이 셸의 `set_document_facts`에 준다(`hbs_shell.md`, `hbstudio.md`의 「꾸러미 UXR-RUN2」). 차례: 검사 상태(띠의 수가 아닌 항목: `찾는 중`, 돌지 않은 층의 이유, 낡은 층, 저장된 바이트로 읽은 파일), 팩 항목, 중단점 알림(`StatusLabel`), 계획 재생의 자리(`계획 · n줄` 또는 `낡음`). 글과 아이콘은 도구 줄이 보이던 그대로이고 없앤 사실은 없다. 진단 수는 셸의 진단 칸이 그린다(조립이 띠의 수 항목에서 짓는 지금의 길): 이 뷰는 수를 그리지 않는다.
  - 좁으면 팩 이름과 층의 글이 먼저 줄고(앞 글자와 말줄임표, 전체는 툴팁), 팩의 설치 상태와 아이콘은 온전하다. 묶음은 그 최소 너비 아래로 줄지 않는다(셸의 칸도 같다): 그보다 좁으면 상태 표시줄이 가로로 넘긴다.
  - 계획 재생의 자리는 `ux.md` 1절의 넷에 없는 다섯째다. 도구 줄에 남기면 「경로, 보기 고르기, 실행만」을 어기므로 문서 묶음으로 옮겼다(보고의 「계약과 다른 점」).
  - 띠(`frame().strip()`)와 그 항목의 차례·글은 바뀌지 않았다.
- **표지의 툴팁.** 뷰를 만들 때 위젯에 `set_run_mark_tooltip`으로 `marker_tooltip(row, cx)`를 준다: 표지가 있는 줄에서 `실행` / `Run`, 직행 시작이 꺼졌으면 `실행 · 쓸 수 없음({이유})` / `Run · Unavailable ({reason})`(조립의 판단의 이유. UXR-W3K부터 값 `MarkerJudgments`). 위젯은 포인터가 표지에 올 때 한 번 묻고 그 자리에 툴팁을 둔다(`hbs_ui.md`의 「꾸러미 UXR-RUN2」).
- 시험: `tests/part2/strip.rs`의 세 시험(위 「도구 줄의 자리」), `tests/part2/fx_ui1b.rs`의 `the_breakpoints_note_is_a_label_in_the_windows_language`(시험의 창이 뷰 아래에 문서 묶음을 그린다), 조립의 `uxr_run::run2::the_toolbars_facts_stand_in_the_status_bars_document_group`, `fx_ui1b::chrome`의 두 시험.

## 꾸러미 UXR-NAV: 자리로 가기와 찾기의 규칙 (계약 변경 UXR-C2, `ux.md` 4.9)

- `reveal(NavTarget::Position { line, column, expect })`: 그 줄(과 칸)에 캐럿을 놓는다. 글에 없는 줄·칸은 알림 `TargetGone`(`가려는 자리가 글에 없음`)이고 캐럿은 움직이지 않는다. `expect`가 있고 그 줄의 글이 다르면 그 줄로 가고 알림 `SourceNotice::LineChanged`(`찾은 뒤에 바뀐 줄` / `Line changed since the search`)를 낸다.
- 찾기 막대의 맞추기 규칙은 `hbs_workspace::literal_matches`로 옮겼다(프로젝트 찾기와 한 규칙). 이 크레이트의 `find.rs`는 없다. 동작은 그대로다.
- 들여쓰기 안내선은 키트가 그린다(`hbs_ui.md`의 「꾸러미 UXR-NAV」). 원문 뷰는 들여쓰기 폭을 지금처럼 위젯의 옵션으로 준다.

## 꾸러미 UXR-WORK: 캐럿과 스크롤의 자리 (ADR 0071의 결정 5, `ux.md` 2.1.1 「캐럿과 스크롤의 복원」)

- `ViewPlace { line, column, top_line }`: 캐럿의 줄과 칸(1부터, 칸은 유니코드 scalar)과 보이는 곳의 첫 줄.
- `SourceView::place(cx) -> Option<ViewPlace>`: 지금의 자리. 글이 없는 보기는 `None`이다. 조립이 UI 상태에 쓴다.
- `SourceView::restore_place(place, window, cx) -> Result<bool, SourceViewError>`: 캐럿을 그 자리에 놓고 그 첫 줄을 처음에 보인다(`Ok(true)`). 캐럿의 자리나 첫 줄이 지금 글에 없으면 문서의 처음에 놓고 첫 줄을 처음에 보이며 `Ok(false)`다: 다른 자리를 짓지 않고 알림도 없다(`TargetGone`이 아니다). 포커스는 움직이지 않는다. 기다리던 테스트 드러내기는 버린다. 서비스가 모르는 문서는 `UnknownDocument`다.
- 시험: 조립의 `tests/uxr_work`(다시 띄운 앱의 같은 자리, 짧아진 파일의 처음).

## 꾸러미 UXR-FIN: 선언된 이름에서 고르기, 표지 툴팁의 새로 고침

- **빠른 수정 `선언된 이름에서 고르기…` / `Choose from declared names…`**(`CHOOSE_DECLARED`, `ux.md` 4.9 「빠른 수정」). `FixState::ChooseDeclared(range)`인 지적은 수정을 보이고(`offers_fix`), 빠른 수정의 메뉴는 이 항목 하나다. 고르면 글이 그 분석의 판일 때 사건 `ChooseDeclaredName { revision, range }`를 낸다(낡았으면 수정의 낡음 알림). 호스트가 후보를 사람에게 보이고, 고른 이름으로 `replace_declared_name(revision, range, name, window, cx)`를 부른다: 글이 그 판이면 그 바이트만 이름으로 바꾸는 편집 하나(되돌리기 한 걸음), 아니면 낡음 알림이고 아무것도 고치지 않는다.
- **`refresh_marker_tooltip(cx)`.** 실행 표지의 열린 툴팁의 글을 다시 묻는다(검토 UXR-RUN2 F2). 호스트가 표지의 판단이 읽는 것(실행 패널, 작업공간의 고름)이 바뀔 때 부른다. 뒤에 바뀜(꾸러미 UXR-W3K): 없어졌다. 판단이 바뀐 값으로 오면 `set_marker_judgments`가 열린 툴팁을 다시 묻는다.

## 꾸러미 UXR-W3K: 표지의 판단은 값이다, 기록 걷기의 자리 (UXR-FIN2의 요청 3, 계약 변경 UXR-C4)

- **표지의 판단(재진입 패닉).** 앞의 `MarkerJudge`(조립의 클로저 `Fn(&TestKey, &App) -> MarkerJudgment`)와 `set_marker_judge`, `refresh_marker_tooltip`은 없다. 툴팁의 글과 메뉴의 항목을 물을 때 그 클로저가 실행 패널, 작업공간 문맥, 탐색의 표지, 프로젝트를 읽었고, 그 모델이 고쳐지는 동안 물으면 재진입 패닉이 난다. 또 `refresh_marker_tooltip`은 원문 뷰를 고치는 중에 위젯을 고쳤고 위젯은 툴팁의 글을 그 원문 뷰에서 읽었다(포인터가 표지 위에 있으면 패닉).
- **값.**

```rust
pub struct MarkerJudgments {
    pub start: Option<[SharedString; 2]>,      // 문서의 어느 테스트든 직행 시작이 꺼진 까닭(영어, 한국어)
    pub no_record: [SharedString; 2],          // 기록이 없는 테스트의 `결과로 가기`가 꺼진 낱말(`기록 없음`)
    pub recorded: Arc<HashSet<TestKey>>,       // 탐색의 표지가 기록을 지닌 테스트
}
impl MarkerJudgments { pub fn of(&self, test: &TestKey) -> MarkerJudgment; }
impl SourceView { pub fn set_marker_judgments(&mut self, judgments: MarkerJudgments, cx: &mut Context<Self>); }
```

- 조립이 그 판단이 읽는 것이 바뀔 때마다, 그리고 원문 뷰를 만들 때 그리기 밖에서 준다(`hbstudio.md`의 「꾸러미 UXR-W3K」). 같은 값이면 아무것도 바뀌지 않는다. 다른 값이면 열린 표지 툴팁의 글을 이 갱신이 끝난 뒤에(`App::defer`) 다시 묻는다(위젯이 이 뷰에서 글을 읽기 때문이다). 판단이 아직 없으면 지금처럼 모든 항목을 청할 수 있고 조립이 시작 전에 다시 판단한다.
- **기록 걷기의 자리.** `set_plan_position(line, words)`는 계획 재생의 자리와 열린 기록 걷기의 자리를 같은 칸에 받는다(`ux.md` 7.2: 계획 재생의 `계획 · {n}줄`과 같은 자리이고 둘이 함께 서지 않는다). 걷기의 글은 `기록 · {n}줄`, 옮겨진 줄이면 `기록 · {n}줄 · 옮겨짐`이고 gutter는 실행 중 위치와 같은 표식을 그 줄에 그린다. 상태 표시줄의 문서 묶음이 그 글을 보인다. 뷰의 표면은 바뀌지 않았다: 무엇을 주는지는 조립이 정한다.
- 시험: 조립의 `tests/uxr_w3k`(실행 패널과 작업공간 문맥이 고쳐지는 동안 표지의 툴팁을 묻고, DUT 프로필을 고르면 다음 판단을 말한다. 걷기의 걸음마다 `plan_position`이 `기록 · {n}줄`이다).

## 꾸러미 UXR-W3M: 꺼 둔 중단점의 표식과 문맥 메뉴 (계약 변경 UXR-C4, `ux.md` 7.2)

- **gutter.** 꺼 둔 중단점(`BreakpointTarget::Off`)의 줄은 빈 표식이다(`GutterMark::Unresolved`, `○`). 켜진 것의 채운 표식(`●`)과 모양이 다르고, 그 낱말 `중단점 꺼 둠`은 상태 표시줄 문서 묶음의 중단점 알림(`{n}줄 · 중단점 꺼 둠`)과 목록에 있다. 키트(`hbs_ui`)의 표식은 바꾸지 않았다: 꺼 둔 것만의 표식은 키트의 몫이다(보고의 「리드에게 요청」).
- **문맥 메뉴.** 원문의 문맥 메뉴(오른쪽 단추, `Shift-F10`, 메뉴 키)는 그 줄에 중단점이 있을 때 클립보드 항목 넷 뒤, 구조 항목 앞에 `중단점 끄기` / `Disable breakpoint`(켜진 것), `중단점 켜기` / `Enable breakpoint`(꺼 둔 것)를 하나 더한다(`CONTEXT_BREAKPOINT_OFF`, `CONTEXT_BREAKPOINT_ON`). 고르면 `Documents::set_breakpoint_enabled`로 그 자리에서 켜고 끈다. 중단점이 없는 줄에는 그 항목이 없다. 키트의 gutter는 오른쪽 단추를 따로 받지 않아서, 표식의 문맥 메뉴는 그 줄에서 여는 이 메뉴다.
- 시험: `hbstudio`의 `tests/fx_brk/w3m.rs`(`breakpoints_stay_through_a_closed_tab_and_a_restart`: 메뉴로 끄고 켜기, 중단점 없는 줄에 항목 없음, gutter의 빈 표식).

## 꾸러미 UXR-T1: 중단점 표식의 모양, 메뉴, 툴팁 (`ux.md` 7.2)

- **모양.** 꺼 둔 중단점의 줄은 `GutterMark::Off`(`○`)다(전에는 위치 잃음과 같은 `Unresolved`). 상태 낱말(`BreakpointTarget::reason_in`)이 있는 표식은 그 낱말이 툴팁이다(`DocumentEditor::set_mark_words`, 표식과 같은 세대에 준다).
- **gutter의 메뉴.** 위젯의 `GutterMenuRequest`에 그 줄의 중단점만의 메뉴를 연다: `중단점 끄기`(켜진 것) 또는 `중단점 켜기`(꺼 둔 것) 하나. 고르면 캐럿이 어디 있든 그 줄의 중단점을 `Documents::set_breakpoint_enabled`로 바꾼다. 표식은 있으나 중단점이 없는 줄(옮겨진 중단점이 멈출 자리)은 원문의 문맥 메뉴이고 그 항목이 없다. 위 「꾸러미 UXR-W3M」의 원문 문맥 메뉴의 항목은 그대로다.
- 시험: `hbstudio`의 `tests/fx_brk/w3m.rs`의 `the_gutter_marks_menu_turns_its_lines_breakpoint_off_and_on`.
