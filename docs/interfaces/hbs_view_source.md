# 접점 28 (뷰 몫): 원문 뷰 (`hbs_view_source`)

계약 28의 뷰 몫의 설명 문서다. 키트 몫(장식, 완성 메뉴, 진단 동작)은 `hbs_ui.md`의 "계약 28 추가"이고, 이 문서는 그것과 문서 서비스(`hbs_workspace.md`, 계약 45와 27)를 잇는 원문 뷰다. 이 판은 행 c1(꾸러미 S2-CGc1)이 쓴 1부다. 행 c2(꾸러미 S2-CGc2)가 2부(장식, 진단 띠, 완성, 빠른 수정, 개요 패널)를 더한다. 구현, fixture, 시험은 `crates/hbs_view_source/`에 있다.

- 크레이트: `hbs_view_source`. UI 계층의 뷰 크레이트다(S2-CG 계획 G-8. `tools/policy/layers.json`: `hbs_ui`, `@model`, `@pure_data`). 아무것도 등록하지 않고, 셸의 것도 다른 뷰도 부르지 않는다. 다른 뷰와는 `hbs_workspace`의 모델 엔티티로만 닿는다(`interfaces.md` 4.4). 일반 의존은 `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`이고, 기능 `fixtures`만 `hbs_plan`을 켠다. 2부가 쓰는 의존도 행 c1이 선언했다(계획 9절): 행 c2는 매니페스트와 lock을 고치지 않는다. 시험에서만 `gpui`의 `test-support`, `hbs_ui`와 `hbs_workspace`와 `hbs_plan`의 `fixtures`, `hbs_testkit`을 쓴다.
- 하는 일: 문서 서비스(`Documents`)의 문서 하나를 키트의 문서 편집기(`DocumentEditor`, `hbs_ui.md` 46과 28)에 잇는다. 글을 위젯의 원본으로 주고, 위젯의 편집 요청을 서비스의 편집으로 바꾸고, 밖에서 온 변경을 위젯에 알리고, 찾기를 배경 실행기에서 하고, 바꾸기를 편집으로 만들고, 위젯의 거부를 알림으로 낸다. 2부부터: 분석의 토큰과 진단을 장식으로, 완성과 빠른 수정을 메뉴로 잇고, 개요 패널을 낸다.
- 하지 않는 일: 글, 판, 이력, 파일을 갖지 않는다(서비스의 것). 저장하거나 닫지 않는다(조립이 서비스로 한다, 계약 49). 해석하지 않는다(PF-1. 2부의 분석은 작업공간의 것이다). 알림을 그리지 않는다(조립의 메시지 항목, 계약 49).
- 상태: 행 c1이 표면, 값과 글, fixture, 시험 틀을 썼다. 꾸러미 S2-G2가 `SourceView`의 본문(3절)과 사례 목록의 시험(8절)을 썼다. 1부에 남은 단계 표지 셋은 7절에 있다.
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

pub struct SourceServices { /* 비공개: Documents, Navigator */ }   // Clone
impl SourceServices {
    pub fn new(documents: Entity<Documents>, navigator: Entity<Navigator>) -> Self;
    // 행 c2: pub fn with_analysis(self, analysis: Entity<Analysis>) -> Self;
}

#[non_exhaustive] pub enum SourceViewError { UnknownDocument, Editor(EditorError), NotInThisStage }   // + Copy, Display, Error
#[non_exhaustive] pub enum SourceNotice { Rejected(EditorError), RenderFailed(SharedString), TargetGone,
    NotInThisStage }                                           // + Display. 행 c2: CompletionUnavailable, FixRefused
pub enum SourceViewEvent { Notice(SourceNotice) }

pub struct SourceViewFrame { /* 비공개 */ }
impl SourceViewFrame {
    pub fn document(&self) -> DocumentId;
    pub fn revision(&self) -> Option<Revision>;   pub fn text(&self) -> Option<&Arc<TextDocument>>;
    pub fn generation(&self) -> u64;               pub fn selection(&self) -> Selection;
    pub fn editor(&self) -> &EditorFrame;
    // 행 c2: 층, 심각도마다의 수, 층마다의 신선도, 기다리는 드러내기, 팩의 표시
}

pub struct SourceView { /* 비공개 */ }   // Render, Focusable, EventEmitter<SourceViewEvent>
impl SourceView {
    pub fn new(services: SourceServices, id: DocumentId, appearance: Entity<UiAppearance>, tab_index: isize,
        window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn document(&self) -> DocumentId;
    pub fn perform(&mut self, action: EditorAction, window: &mut Window, cx: &mut Context<Self>) -> Result<(), SourceViewError>;
    pub fn reveal(&mut self, target: &NavTarget, window: &mut Window, cx: &mut Context<Self>) -> Result<(), SourceViewError>;
    pub fn frame(&self, cx: &App) -> SourceViewFrame;
}
```

- **넓힘의 자리**(계획 G-14). `SourceServices`는 비공개 필드와 생성자를, `SourceViewFrame`은 비공개 필드와 접근자를 갖고(기록은 뷰만 만든다), 알림과 오류의 두 열거는 `#[non_exhaustive]`다. 그래서 행 c2가 서비스, 기록, 갈래를 더해도 쓰는 쪽(조립)의 코드가 깨지지 않는다. 조립은 알림과 오류의 갈래를 짜 맞추지 않고 `Display`의 글을 쓴다(4절). `SourceViewEvent`는 갈래가 하나이고 `#[non_exhaustive]`가 아니다: 2부도 사건을 더하지 않는다(계획 5.3), 그리고 조립이 그 갈래를 남김없이 받는다.
- 행 c2가 더하는 표면은 계획 5.3절의 "row c2" 묶음이다: `SourceServices::with_analysis`, `token_kind`, `mark_style`, `SEVERITY_LABELS`, `QUICK_FIX_TITLES`, `OutlineView`와 그 문구, 알림 갈래 둘, 기록의 2부. 이 문서의 9절이 그 자리다.
- 파일 종류를 묻는 함수는 없다. 1부의 옵션은 모든 문서에 같다(3.1의 3).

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
2. **호스트가 낸 판의 `Changed`.** 위젯은 그 원본을 이미 쥐었다. 아무것도 하지 않는다. 호스트는 자기가 낸 판을 그 판의 `Changed`가 올 때까지 기억한다: 한 갱신 안에 요청이 둘일 수 있기 때문이다(여러 줄 선택 위에서 시작한 조합의 지우기와 확정, `hbs_ui.md` 46.10).
3. **호스트가 내지 않은 판의 `Changed`**(폼 편집, 다시 읽기, 다른 곳에서 받아들인 제안). `snapshot.last_change.before`가 위젯이 쥔 판이면 `set_source(새 원본, Replaced { old: span.old, new: span.new })`다. 위젯이 선택과 스크롤을 옮긴다(`hbs_ui.md` 46.9). 두 갈래는 `Reset`이다:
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
3. 1부에서 위젯의 `CompletionRequested { typed: false }`(완성을 보이는 키)는 `Notice(NotInThisStage)`다. 단계 표지가 보이고 키가 조용히 사라지지 않는다(계획 G-1). `typed: true`에는 아무것도 내지 않는다: 2부에서도 글자로 띄운 완성은 쓸 수 없으면 조용하다(`ux.md` 4.8). `QuickFixRequested`, `MenuAccepted`, `MenuDismissed`는 1부에서 오지 않는다. 1부는 표시도 메뉴도 주지 않는다.
4. 뷰는 알림을 그리지 않는다. 조립이 메시지 항목에 보인다(계획 7.4의 7). 글은 4절이다.

### 3.6 `perform`

1. 키 표의 동작을 키 없이 위젯에 시킨다(`DocumentEditor::perform`, 규칙은 키와 같다). 위젯의 `Err(e)`는 `Err(Editor(e))`다. 주인이 요청을 거부하면 위젯이 `Rejected(Refused)`를 보내고 호출은 `Ok(())`다(`hbs_ui.md` 46.9).
2. 문서가 서비스에 없으면 `Err(UnknownDocument)`이고 위젯에 아무것도 시키지 않는다.
3. 1부에서 `ShowCompletions`는 `Err(NotInThisStage)`이고 위젯에 시키지 않는다(단계 표지, S2-G9가 지운다). 다른 언어 동작 셋은 위젯의 규칙대로다. 1부는 표시를 주지 않으므로 `NextDiagnostic`과 `PreviousDiagnostic`은 아무 일도 없고 `ShowQuickFixes`는 `Err(Editor(NoFixUnderCaret))`다(`hbs_ui.md` 28.7). 꾸러미 S2-G1의 병합 전에는 그 셋이 키트의 단계 표지(`Editor(NotInThisStage)`)이고, 1부의 시험은 그 셋을 단언하지 않는다.
4. 조립의 편집기 명령(`편집기: 찾기`, `편집기: 바꾸기`)이 이 함수를 부른다(계약 49).

### 3.7 `reveal`

1. 캐럿(또는 선택)을 놓고(`set_selection`) 그 자리를 드러낸다(`DocumentEditor::reveal`, 여백은 `hbs_ui.md` 46.12). 포커스는 옮기지 않는다: 탭을 활성으로 하고 뷰에 포커스를 주는 것은 셸과 조립이다(계약 48, 49).
2. `Start`: 글의 첫 자리(첫 줄의 `start`, 빈 글은 0)에 캐럿.
3. `Line(id)`: 위젯이 쥔 글에서 그 id의 줄의 첫 비지 않은 칸에 캐럿. 첫 비지 않은 칸은 줄의 머리 공백(빈칸 U+0020과 탭 문자, `hbs_ui.md` 46.5) 뒤다. 줄이 머리 공백뿐이면 그 내용의 끝이다.
4. `Range { range, revision }`: `revision`이 `None`이거나 위젯이 쥔 판이면 그 범위를 앞 방향으로 고른다(닻은 시작, 캐럿은 끝. 찾기의 활성 일치와 같다, `hbs_ui.md` 46.11). 두 끝이 캐럿의 자리(`hbs_ui.md` 46.5)가 아니거나 끝이 시작보다 앞이면 없는 범위다. `revision`이 다른 판이면 1부의 뷰는 그 판의 글을 갖지 않아 위치를 옮길 수 없으므로 없는 범위로 다룬다(`hbs_workspace.md` 27.6의 4: "옮길 수 있으면 그 줄을 드러내고 아니면 알린다").
5. **없는 줄이나 범위**: `Notice(TargetGone)`. 캐럿과 스크롤은 그대로이고 호출은 `Ok(())`다.
6. `Test(key)`: 분석이 필요하다. 1부는 `Start`를 드러내고 `Notice(NotInThisStage)`를 낸다(계획 5.3의 7. 보이는 단계 표지, G-1). 꾸러미 S2-G9가 계획 5.3의 12(하나의 기다리는 드러내기, 지금 분석에 대해서만 `TargetGone`)로 바꾼다. 문서는 언제나 열린다(조립, 계약 49).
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

`Display`의 글이다. 보이는 곳(조립의 메시지 항목, 계약 49)은 이 글을 아이콘과 함께 보이고 갈래를 짜 맞추지 않는다. 모두 메시지이고 상태 라벨이 아니다(`ux.md` 3절: 2단계 원문 뷰의 문구는 메시지이고 글자 그대로는 계약 문서가 싣는다).

| 값 | 글 | 뜻 |
|---|---|---|
| `SourceNotice::Rejected(e)` | `e`의 `Display`(키트의 글, `hbs_ui.md` 46.3, 28.8) | 위젯이 입력을 거부했거나 주인(서비스)이 요청을 거부했다 |
| `SourceNotice::RenderFailed(글)` | 받은 글 그대로 | 위젯이 글을 그리지 못했다 |
| `SourceNotice::TargetGone`, `NOTICE_TARGET_GONE` | `가려는 자리가 글에 없습니다` | 드러내기가 가리킨 줄이나 범위가 뷰가 보이는 글에 없다(3.7의 5). [출발점] |
| `SourceViewError::UnknownDocument`, `ERROR_UNKNOWN_DOCUMENT` | `문서가 열려 있지 않습니다` | 서비스가 뷰의 문서를 갖지 않는다(3.1의 2, 3.3의 5). [출발점] |
| `SourceViewError::Editor(e)` | `e`의 `Display` | 위젯이 호출을 거부했다 |
| `SourceNotice::NotInThisStage`, `SourceViewError::NotInThisStage` | 단계 표지의 글(7절) | 이 단계에 본문이 없다 |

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
- 단계 표지가 무엇을 답한다(7절). 그 답에 기대지 않는다.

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
| `SourceViewError::NotInThisStage`, `SourceNotice::NotInThisStage` | 위의 자리 | 1부의 자리 셋에 남는다(3.5의 3, 3.6의 3, 3.7의 6) | 지운다 |

- 단계 표지를 보는 시험은 그 표지를 지우는 꾸러미의 시험 폴더에만 있다(결정 9절): 행 c1의 것은 `tests/part1/`에 있었고 S2-G2가 새 동작의 시험으로 다시 썼다. S2-G2 뒤에 남는 1부의 자리를 보는 시험은 행 c2가 `tests/part2/`에 둔다(S2-G9가 다시 쓴다). fixture(`src/fixtures/**`), fixture 시험(`tests/fixture/**`), 표면 시험(`tests/surface/**`), 시험 틀(`tests/support/**`)은 표지도 그 글도 부르지 않고 단계 끝까지 참인 것만 단언한다(계획 G-16). 이 절은 이 단계의 자리를 적은 기록이고 S2-G9 뒤의 문서 정리가 고친다.

## 8. fixture, 시험 대상, 시험 틀, 사례 목록

**fixture**(`src/fixtures/`, 기능 `fixtures` 뒤. 이름은 `tests/`와 `src/fixtures/` 안에서만 부른다, `tools/README.md` "Fixture paths"). 행 c1이 썼고 물결 꾸러미는 고치지 않는다(계획 8.1). 행 c2가 `scenario.rs`를 더한다.

| 값(`fixtures::part1`) | 담은 것 | 시험(`tests/fixture/`) |
|---|---|---|
| `expected_part1_values()` | 상수 다섯의 손으로 쓴 사본 | 사본 시험: 제품 상수와 같다 |
| `part1_quotes()` | 옵션 셋을 말하는 문장과 그 문서, 제목: 설계 6.2절의 "도구는 2칸을 쓴다."와 `#`의 주석, `ux.md` 4.8의 2칸 둘, `ux.md` 4.2의 LF | 근거 시험: 문장이 그 문서(`include_str!`)의 그 제목 아래에 있고 사본의 값을 말한다. 옵션마다 문장이 적어도 하나 |
| `expected_message_rows()` | 4절의 표에서 상수를 이름 붙인 두 줄의 상수 이름과 글 | 근거 시험: 이 문서(`include_str!`)의 4절 표에 그 상수의 줄이 있고 글이 같다 |

**시험 대상**(`tests/hbs_view_source.rs`의 모듈. 통합 시험 대상은 이것 하나다. 기능 `fixtures` 없이는 `compile_error!`로 멈춘다).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `support` | 시험 틀(아래)과 그 시험(`support/tests.rs`) | 행 c1. 물결 꾸러미는 고치지 않는다 |
| `surface` | 동작하는 것: 옵션 셋을 키트가 받음, 알림과 오류의 글, 표면의 trait, 뷰마다 자기 문서를 알림, 뷰의 포커스 | 행 c1 |
| `fixture` | 사본 시험과 근거 시험(위 표) | 행 c1 |
| `part1` | 아래 사례 목록(`bytes`, `editing`, `outside`, `find`, `notices`, `reveal`). 행 c1이 둔 단계 표지 시험은 S2-G2가 새 동작의 시험으로 다시 썼다 | S2-G2 |
| `part2` | 2부 | 행 c2, S2-G9 |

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

## 9. 2부 (행 c2가 넓힌다)

행 c2가 이 절에 2부의 표면과 동작(계획 5.3의 8~13: 장식과 진단 띠, 완성, 빠른 수정, 개요 패널, 테스트로 가기, 캐럿 줄의 공유 선택)과 그 사례 목록을 적는다. 1부의 표면과 동작은 바뀌지 않는다(계획 G-14).

## 10. Zed의 본보기와 차이, 출처

- **본보기.** Zed의 에디터와 찾기 막대다. Zed의 에디터 크레이트는 GPL이라 열지 않았고 근거는 참고서 §8과 `hbs_ui.md` 46.14다. 뷰의 몫에 닿는 것만 적는다.
- **따르는 것.** 대소문자를 가리지 않는 것이 기본(참고서 §8.7 `search.case_sensitive` false. 옵션은 키트의 것). 들여쓰기는 빈칸(참고서 §8.3 `hard_tabs` false, 설계 6.2). 줄 주석(참고서 §8.4). 있는 줄바꿈을 그대로 둠(참고서 §8.11 `line_ending` `detect`).
- **다르게 하는 것**(`ux.md` 4.1의 표). 줄바꿈이 하나도 없는 글에 넣는 줄바꿈은 LF다. Zed는 Windows에서 CRLF다(참고서 §8.11). 정규식, 낱말 단위, 선택 안 찾기가 없다(참고서 §8.7).
- **우리가 정한 것** [출발점]. 대소문자를 가리지 않는 맞춤의 스칼라 규칙, BOM을 찾지 않음, 모두 바꾸기가 막대의 상한에 묶이지 않음, 드러내기의 첫 비지 않은 칸과 앞 방향의 범위, 다른 판의 범위를 없는 범위로 다룸, 4절의 두 글. Zed에서 모두 바꾸기가 되돌리기 한 번인지는 확인하지 못했다(참고서 §8.7).
- **출처.** 참고서 §8.3, §8.4, §8.7, §8.11. `ux.md` 3절, 4절, 4.1, 4.2, 4.4, 4.7, 4.8, 10절. 설계 6.2절, 10장, 11장.

## 11. 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 c1이 정했다).

1. `SourceNotice::RenderFailed(SharedString)`을 더했다. 계획 5.3의 5는 위젯의 `RenderFailed`를 알림으로 다시 내라고 하는데 계획의 표면에 그 갈래가 없었다.
2. 계획의 `SourceNotice::TargetNotInThisStage`는 `SourceNotice::NotInThisStage`다. `Test` 대상의 드러내기(계획 5.3의 7)와 함께, 1부에서 완성을 보이는 키(`CompletionRequested { typed: false }`)도 이 표지를 낸다(3.5의 3). 그러지 않으면 S2-G1 뒤의 `ctrl-space`가 1부에서 아무것도 보이지 않는다(G-1).
3. 계획의 `CompletionUnavailable(이유)`와 `FixRefused(값)`은 행 c1에 없다. 그 값의 타입(계약 27 행 b의 완성 이유, 계약 22의 `FixRefusal`)이 이 꾸러미의 base에 없다. 두 열거를 `#[non_exhaustive]`로 두어 행 c2가 더한다.
4. 두 열거에 `Display`와 문구 상수 둘(`NOTICE_TARGET_GONE`, `ERROR_UNKNOWN_DOCUMENT`)을 두었다. 계획 G-8("보이는 글의 상수")과 부록 G4.3의 "one-line texts as constants"를 따른 것이다. 조립이 갈래를 짜 맞추지 않으므로 행 c2가 갈래를 더해도 조립의 코드가 깨지지 않는다(G-14). 셸의 `ShellNotice`가 글을 싣는 것과 같은 꼴이다(`hbs_shell.md` 48.8).
5. `SourceViewFrame`의 1부 기록: `document`, `revision`, `text`, `generation`, `selection`, `editor`. 계획은 "the editor's frame plus (part 2)"만 적었다. 1부의 사례(밖에서 온 변경의 캐럿, 배경 결과 전의 글)가 위젯의 선택과 글을 보아야 하는데 뷰는 위젯을 내주지 않는다(계획 G-8).
6. 읽기: 다시 읽기의 `Reset`은 "원인 `Reload`이고 `span.old`가 쥔 글 전체"로 읽었다(3.3의 3). 쥔 판이 `before`가 아닌 변경도 `Reset`이다. `Replaced`를 위젯이 거부하면 `Reset`이다(46.9). 서비스의 거부는 그 갈래 없이 `Rejected(Refused)`다. 다른 판의 `Range`는 `TargetGone`이다. 드러내기는 포커스를 옮기지 않는다. 1부의 `ShowCompletions`는 `perform`에서 `Err(NotInThisStage)`다(S2-G9가 지우는 `SourceViewError::NotInThisStage`의 자리). 찾기는 BOM 뒤부터이고, 모두 바꾸기는 막대의 상한에 묶이지 않으며, 바꾸기의 `Err(Stale)`은 알림이다.

**주도 세션에 묻는 것.**

1. **문구 둘.** `가려는 자리가 글에 없습니다`(`TargetGone`)와 `문서가 열려 있지 않습니다`(`UnknownDocument`)는 계획, 결정, `ux.md`에 없어 행 c1이 정한 [출발점]이다. `ux.md` 3절의 메시지 목록에 더할지와 소유자 화면 확인표 1차에 올릴지.
2. **`ux.md`에 적을 차이.** 10절의 "우리가 정한 것"(찾기의 맞춤 규칙과 모두 바꾸기의 범위)을 `ux.md` 4.4에 적는 일.
