# 접점 49: 탐색 (`hbs_view_explorer`)

계약 49(첫 실행 가능한 앱)의 세 크레이트 가운데 탐색 화면의 설명 문서다. 나머지 둘은 `hbs_view_settings.md`와 `hbstudio.md`에 있다. 구현과 시험은 `crates/hbs_view_explorer/`에 있다.

- 크레이트: `hbs_view_explorer`. UI 계층의 뷰다(설계 11장, `tools/policy/layers.json`의 `sets.views`). 일반 의존은 `gpui`, `hbs_ui`, `hbs_workspace`다. 시험에서만 `gpui`의 `test-support`, `hbs_ui`와 `hbs_workspace`의 `fixtures`, `hbs_testkit`을 쓴다. 자기 `fixtures` 기능은 없다(49.12). 새 외부 크레이트는 없다.
- 하는 일: 연 폴더를 트리로 보인다. 테스트 파일은 펼쳐 그 테스트를 보이고, 테스트의 `tags`로 거른다. 행을 활성으로 하면 작업공간의 `Navigator`에 "위치로 가기"를 요청한다.
- 하지 않는 일: 아무것도 열지 않는다(문서를 여는 것은 조립이다). 등록하지 않고, 셸의 항목과 다른 뷰를 부르지 않는다(계획 G-8). 폴더를 훑거나 파일을 읽지 않는다(`hbs_workspace::Project`의 일이다). 파일을 조작하지 않는다(49.11).
- 상태: 구현되었다. 꾸러미 S2-CGc1(계약 49의 행 c1)이 표면, 값 타입, 행 원천, 문구, 시험 틀을 썼고, 꾸러미 S2-G5가 `visible_rows`와 뷰의 본문을 쓰고 단계 표지(`ExplorerError::NotInThisStage`)를 지웠다(49.9). 이 크레이트에 `NotInThisStage`가 없다. 테스트 파일의 행, 거르기, 저장 안 된 파일의 메모는 `hbs_workspace` 행 a2(꾸러미 S2-CGb2)의 테스트 색인과 저장 안 된 항목을 읽는다. S2-G5가 계약의 글이 고르지 않은 자리에서 고른 읽기는 49.14절이다.

## 49.1 근거와 구현의 자리

| 이 문서의 내용 | 온 곳 |
|---|---|
| 탐색의 행, 상태, 누르기, 거르기, 하지 않는 것 | `ux.md` 2.1절의 대응표와 트리 규칙, 2.1.3절, 3절 |
| 표면의 꼴, 행의 규칙, 비용, 사례 목록 | 꾸러미 S2-CG의 계획 7.1절, 7.2절, 0절의 G-1~G-16, 8절, 10.1~10.2절 |
| 키트 트리가 행 원천을 받는다. 행과 두 표는 배경에서 만들고 앞 원천은 배경에서 놓는다 | S2-CG 결정 8절(OD-46 (b)), 10절의 요청 1(계획 7.2의 5를 바꾼다), `hbs_ui.md` 46.18 |
| 단계 표지를 보는 시험의 자리 | S2-CG 결정 9절 |
| 하지 않는 것(파일 조작, 미리 보기, 자동 새로 고침, 활성 파일 드러내기), 나열하지 않는 것 | 계획 OD-23(결정 1절이 받아들였다), `ux.md` 2.1.3, 참고서 §15 |
| 테스트 목록은 저장된 바이트에서 만든다 | 계획 OD-30, `ux.md` 2.1.3, `architecture/overview.md` I9 |
| 태그 이름은 대소문자를 가리고 빈칸을 품지 않는다 | 설계 6.2절(이름의 규칙), 6.7절 |
| 폴더 훑기, 스냅샷, 상태, 이동 | `hbs_workspace.md` 27.4절, 27.6절 |
| 모르는 것은 값이다. 없는 것은 없다고 보인다 | `AGENTS.md` 2절, `quality-rules.md` FB-2, FB-5, ER-2, ER-6 |
| 1 ms를 넘는 일은 배경으로, render 안에서 계산하지 않는다 | `quality-rules.md` PF-1, PF-3, `AGENTS.md` 11절 |

| 무엇 | 소스(`crates/hbs_view_explorer/src/`) | 시험(`tests/hbs_view_explorer.rs`의 모듈) |
|---|---|---|
| 문구와 메모 함수 | `strings.rs` | `surface/strings.rs` |
| 행, 펼침 집합, 태그 거르기, `visible_rows` | `rows.rs` | `surface/values.rs`, `explorer`(S2-G5) |
| 행 원천 | `source.rs` | `surface/source.rs` |
| 뷰, 서비스, 사건, 기록 | `view.rs` | `surface/view.rs`, `explorer`(S2-G5) |
| 시험 틀 | | `support`(그 시험은 `support/tests.rs`) |

이 문서에서 "계획"은 S2-CG의 계획이고 "결정"은 그 `decisions.md`다. **[출발점]**은 계획, `ux.md`, 참고서가 글자를 정하지 않아 이 계약이 정한 값이다(계획 G-12). 49.13절에 모았다.

## 49.2 표면

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Icon`은 `hbs_ui::icons::Icon`, `TreeRow`, `TreeSource`, `TreeFrame`은 `hbs_ui::tree`의 것이다.

```rust
// 문구(49.4). 모두 &str
pub const EXPLORER_TITLE, EXPLORER_NO_FOLDER, EXPLORER_SCANNING, EXPLORER_TRUNCATED, EXPLORER_FILTER_PLACEHOLDER,
    EXPLORER_TAGS_UNKNOWN, EXPLORER_SAVED_BYTES, EXPLORER_UNSAVED, EXPLORER_UNAVAILABLE, EXPLORER_UNREADABLE,
    EXPLORER_TOO_DEEP, EXPLORER_NOT_UTF8, EXPLORER_TOO_LARGE, EXPLORER_NOT_ABSOLUTE, EXPLORER_UNKNOWN_VALUE,
    EXPLORER_LINK, EXPLORER_NO_ROWS, EXPLORER_NOTE_SEPARATOR;
pub fn failure_note(lang: hbs_ui::UiLanguage, failure: &IoFailure) -> SharedString;
pub fn issue_note(lang: hbs_ui::UiLanguage, issue: &EntryIssue) -> SharedString;
pub fn open_error_note(lang: hbs_ui::UiLanguage, error: &OpenError) -> SharedString;

// 행(49.3~49.5)
pub enum ExplorerRowKind { Folder { expanded: bool }, File { expanded: Option<bool> }, Link, Test, Issue }   // + Copy
pub struct ExplorerRow { pub entry: Option<u32>, pub test: Option<u32>, pub depth: u16, pub label: SharedString,
    pub kind: ExplorerRowKind, pub note: Option<SharedString>, pub detail_style: hbs_ui::tree::TreeDetailStyle, pub icon: Option<Icon> }
pub struct ExpandedSet { /* 비공개 */ }                        // + Default
impl ExpandedSet { pub fn new() -> Self; pub fn contains(&self, path: &Path) -> bool; pub fn insert(&mut self, path: Arc<Path>) -> bool;
    pub fn remove(&mut self, path: &Path) -> bool; pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool; }
pub struct TagFilter { /* 비공개 */ }                          // + Default
impl TagFilter { pub fn new(text: &str) -> Self; pub fn names(&self) -> &[Arc<str>]; pub fn is_empty(&self) -> bool; }
pub fn visible_rows(lang: hbs_ui::UiLanguage, snapshot: &ProjectSnapshot, expanded: &ExpandedSet, filter: &TagFilter) -> Vec<ExplorerRow>;

// 행 원천(49.6)
pub struct ExplorerSource { /* 비공개: Arc 하나 */ }             // Clone, Debug, Send, Sync. impl TreeSource
impl ExplorerSource { pub fn new(generation: Option<u64>, rows: Arc<[ExplorerRow]>) -> Self;
    pub fn generation(&self) -> Option<u64>; pub fn rows(&self) -> &Arc<[ExplorerRow]>; pub fn explorer_row(&self, id: &str) -> Option<&ExplorerRow>; }

// 뷰(49.7, 49.8)
pub struct ExplorerServices { pub project: Entity<Project>, pub navigator: Entity<Navigator> }   // Clone
pub enum ExplorerState { NoFolder, Scanning, Ready, Failed }   // + Copy
impl ExplorerState { pub fn of(state: &ProjectState) -> Self; }
pub struct ExplorerFrame { pub state: ExplorerState, pub message: Option<SharedString>, pub filter: SharedString,
    pub generation: Option<u64>, pub rows: Arc<[ExplorerRow]>, pub builds: u64, pub dropped: u64, pub tree: Option<TreeFrame> }
pub enum ExplorerEvent { OpenFolderRequested, FilterRejected(InputError), RenderFailed(SharedString) }
pub struct ExplorerView { /* 비공개 */ }                        // EventEmitter<ExplorerEvent>, Focusable, Render
impl ExplorerView {
    pub fn new(services: ExplorerServices, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn set_tag_filter(&mut self, tags: &str, cx: &mut Context<Self>);
    pub fn set_project_state(&mut self, state: Arc<ProjectState>, cx: &mut Context<Self>);
    pub fn frame(&self, cx: &App) -> ExplorerFrame;
    pub fn filter_focus_handle(&self, cx: &App) -> FocusHandle;
}
pub fn create_explorer(services: ExplorerServices, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut App) -> Entity<ExplorerView>;
```

- `ExplorerView::new`은 실패하지 않는다(계획 G-7). 거르기 칸은 `tab_index`를, 트리는 `tab_index + 1`을 받는다(넘치면 같은 번호다). 호출자는 `isize::MAX`보다 작은 번호를 준다. 칸의 자리 문구는 한 줄인 `EXPLORER_FILTER_PLACEHOLDER`이고, 칸이 그것을 거절하면 키트의 고르기 목록처럼 `FilterRejected`로 낸다(그때는 구독한 쪽이 아직 없다).
- `create_explorer`는 그 뷰를 새 엔티티로 만든다. 조립의 패널 공장이 부르는 것이다(계획 G-8).
- `Focusable`의 손잡이는 트리의 것이다: 탐색에 준 포커스는 행에 간다. `filter_focus_handle`은 거르기 칸의 것이다.
- **글의 언어.** 메모 함수 셋(`failure_note`, `issue_note`, `open_error_note`)과 `visible_rows`는 첫 인자로 글의 언어(`hbs_ui::UiLanguage`)를 받는다. 뷰는 창의 언어(`UiStyle::language`)를 주고, 언어가 바뀌면 거르기 칸의 자리 문구와 트리의 빈 글을 바꾸고 행을 다시 짓는다. 아래 49.3~49.4절의 인자 없는 꼴과 49.4의 글은 한국어 판이다(main `fe3a27d`).

## 49.3 행

`visible_rows(snapshot, expanded, filter)`가 트리의 보이는 행을 차례대로 준다. 순수 함수이고, 뷰는 배경 실행기에서 부른다(49.6). 아래는 거르기가 빈 때이고, 거르기는 49.5절이다. 행 a2가 더하는 `hbs_workspace`의 표면을 쓴다: `ProjectSnapshot::kind(entry)`(파일 종류, `hbs_files::FileKind`를 넘겨준 것), `ProjectSnapshot::index(entry)`(`FileIndex`: `NotATest`, `NotIndexed`, `Tests(테스트들)`, `Unreadable(OpenError)`), `ProjectSnapshot::unsaved()`(저장 안 된 편집이 있는 열린 문서의 항목), `TestEntry { key, title, tags }`, `Tags { Known(이름들), Unknown }`(계획 4.2, 4.3의 11, 12, 14). 이 이름은 행 a2가 정하는 대로 읽는다.

1. **잘림.** 스냅샷의 `scan()`이 `Truncated`이면 첫 행이 `Issue` 행이다: 깊이 0, 이름 `EXPLORER_TRUNCATED`, 메모 없음, 아이콘 `Warning`. 잘린 목록을 폴더 전체로 보이지 않는다(`ux.md` 2.1.3).
2. **항목.** 그다음 항목을 스냅샷의 차례(`hbs_workspace.md` 27.4의 6)대로 보인다. 항목은 그 위의 모든 폴더가 펼쳐져 있을 때 보인다. 펼침은 `expanded`가 항목의 상대 경로(`ProjectEntry::path`)를 가졌는지다. 행의 `entry`는 항목의 번호, `depth`는 항목의 깊이, 이름은 경로의 마지막 조각이다(유니코드가 아닌 조각은 U+FFFD를 넣어 읽은 글).
   - 폴더: `Folder { expanded }`. 빈 폴더와 문제가 있는 폴더도 펼칠 수 있다(펼쳐도 그 아래에 행이 없다). 문제(`EntryIssue`)가 있으면 메모 `issue_note(문제)`.
   - 링크: `Link`, 메모 `EXPLORER_LINK`. 펼치지 않는다. 따라가지 않으므로 그 안은 모른다.
   - 파일: `File { expanded }`. 종류가 테스트이고 색인이 테스트를 하나 이상 가진 `Tests`이면 `expanded`는 `Some(펼침)`이고, 아니면 `None`(잎)이다.
     - 테스트 파일의 메모는 차례대로: 그 항목이 `unsaved()`에 있으면 `EXPLORER_UNSAVED`, 그다음 색인이 `NotIndexed`이면 `EXPLORER_SCANNING`, `Unreadable(e)`이면 `open_error_note(e)`. 둘이면 `EXPLORER_NOTE_SEPARATOR`로 잇는다. 테스트 파일이 아닌 파일에는 메모가 없다(계획 7.2의 2는 테스트 파일에만 `저장 안 됨`을 단다).
3. **테스트.** 펼친 테스트 파일 바로 뒤에 그 색인의 테스트마다 `Test` 행이 하나씩 색인의 차례대로 온다: `entry`는 그 파일, `test`는 색인 안의 번호, 깊이는 파일보다 하나 깊고, 이름은 쓴 그대로의 제목이다. 메모는 차례대로: 태그가 `Known`이고 비지 않았으면 그 이름들을 쓴 차례대로 빈칸 하나로 이은 것, `Unknown`이면 `EXPLORER_TAGS_UNKNOWN`, 그다음 파일이 `unsaved()`에 있으면 `EXPLORER_SAVED_BYTES`(색인은 디스크의 바이트이지 탭의 글이 아니다, OD-30).
4. **아이콘** [출발점]. 49.4절의 표다.
5. 행 하나는 `(entry, test)` 하나다. 같은 짝의 행이 둘이면 그것은 `visible_rows`의 결함이고 트리가 걸린 행으로 보인다(49.6).

뷰가 스냅샷 없이 보이는 행은 49.7절에 있다(뿌리를 나열하지 못한 `Failed`).

## 49.4 문구, 메모, 아이콘

사용자가 보는 글은 모두 아래의 상수이거나 그 상수로 지은 글이다. 시험이 상수마다 손으로 쓴 사본과 견주고(사본 시험), 이 표와 `ux.md`의 그 절과 견준다(근거 시험, 계획 G-3). 근거가 `[출발점]`인 줄은 이 계약이 정한 것이다(49.13).

### 49.4.1 문구의 표

| 상수 | 글 | 쓰는 곳 | 근거 |
|---|---|---|---|
| `EXPLORER_TITLE` | `탐색` | 패널 제목. 조립이 왼쪽 영역에 등록한다 | `ux.md` 2.1.3 |
| `EXPLORER_NO_FOLDER` | `열린 폴더 없음` | 상태 줄: 연 폴더가 없다 | `ux.md` 2.1.3 |
| `EXPLORER_SCANNING` | `찾는 중` | 상태 줄: 훑는 중. 아직 목록을 만들지 않은 테스트 파일의 메모 | `ux.md` 2.1.3, 3 |
| `EXPLORER_TRUNCATED` | `항목이 너무 많아 일부만 보임` | 잘린 스냅샷의 첫 행 | 계획 7.2의 2(`ux.md` 2.1.3은 뜻을 적는다) |
| `EXPLORER_FILTER_PLACEHOLDER` | `태그로 거르기` | 거르기 칸의 자리 문구 | `ux.md` 2.1.3 |
| `EXPLORER_TAGS_UNKNOWN` | `태그를 읽지 못함` | 태그를 모르는 테스트 행의 메모 | `ux.md` 2.1.3, 3 |
| `EXPLORER_SAVED_BYTES` | `저장된 내용 기준` | 저장 안 된 테스트 파일의 테스트 행의 메모 | `ux.md` 2.1.3, 3 |
| `EXPLORER_UNSAVED` | `저장 안 됨` | 저장 안 된 편집이 있는 테스트 파일의 메모 | `ux.md` 2.1.3, 3(문서 축) |
| `EXPLORER_UNAVAILABLE` | `쓸 수 없음` | `쓸 수 없음(이유)`의 낱말 | `ux.md` 2.1.3, 3(가용성 축) |
| `EXPLORER_UNREADABLE` | `읽지 못함` | 이유: 나열하지 못한 폴더와 뿌리, 읽지 못한 테스트 파일 | `ux.md` 2.1.3("읽지 못한 폴더"), 4.7("파일을 읽지 못함") |
| `EXPLORER_TOO_DEEP` | `깊이 한도를 넘음` | 이유: 깊이 한도에서 들어가지 않은 폴더 | [출발점] 낱말의 꼴(`ux.md` 2.1.3: "깊이 한도를 넘은 폴더") |
| `EXPLORER_NOT_UTF8` | `UTF-8이 아님` | 이유: UTF-8이 아닌 테스트 파일 | `ux.md` 4.7 |
| `EXPLORER_TOO_LARGE` | `한도를 넘음` | 이유: 여는 크기 한도를 넘는 테스트 파일 | `ux.md` 4.7 |
| `EXPLORER_NOT_ABSOLUTE` | `절대 경로가 아님` | 이유: `OpenError::NotAbsolute` | [출발점] |
| `EXPLORER_UNKNOWN_VALUE` | `이 버전이 모르는 값` | 이유: 이 판이 모르는 오류의 갈래 | `ux.md` 3 |
| `EXPLORER_LINK` | `링크` | 링크 행의 메모 | [출발점] 문구(`ux.md` 2.1.3: "링크는 링크라는 것을 아이콘과 문구로 보인다") |
| `EXPLORER_NO_ROWS` | `보일 항목 없음` | 트리의 빈 이름표: 나열한 항목이 없는 폴더, 아무것도 남기지 않는 거르기 | [출발점] |
| `EXPLORER_NOTE_SEPARATOR` | ` · ` | 한 행의 메모 둘 사이 | [출발점](셸이 한 줄에 두 사실을 잇는 꼴) |

- 이 문구는 메시지이고 `저장 안 됨`과 `쓸 수 없음` 말고는 상태 라벨이 아니다(`ux.md` 3).
- 행 c1의 단계 표지 `ExplorerError::NotInThisStage`(글 `이 단계에 없음`)는 S2-G5가 지웠다.

### 49.4.2 메모 함수

`hbs_workspace`의 실패 값에는 `Display`가 없다(`hbs_workspace.md` 27.2). 그 글은 이 크레이트가 짓는다. 셋 다 동작한다(49.9). 줄 길이의 줄은 계약 27 행 a2의 갈래이고 그 원인 낱말은 S2-CG 결정 21절의 5다(S2-G5가 더했다).

| 함수와 값 | 글 |
|---|---|
| `failure_note(f)` | `쓸 수 없음(읽지 못함: {시스템의 글})`. `{시스템의 글}`은 `hbs_workspace::document_words::system_text_in`의 글이다: `운영체제 원문: {f.message의 앞뒤 공백을 지운 글}`(꾸러미 UXR-L3), 시스템의 코드가 없으면 `시스템의 글 없음`(판정 J85). `message`의 앞뒤 공백을 지운 글이 비었으면 `쓸 수 없음(읽지 못함)` |
| `issue_note(Unreadable(f))` | `failure_note(f)` |
| `issue_note(TooDeep { limit })` | `쓸 수 없음(깊이 한도를 넘음: {limit})` |
| `open_error_note(Io(f))` | `failure_note(f)` |
| `open_error_note(InvalidUtf8 { .. })` | `쓸 수 없음(UTF-8이 아님)` |
| `open_error_note(TooLarge { bytes, limit })` | `쓸 수 없음(한도를 넘음: {bytes}바이트, 한도 {limit}바이트)` |
| `open_error_note(LineTooLong { line, bytes, limit })` | `쓸 수 없음(줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트)` |
| `open_error_note(NotAbsolute)` | `쓸 수 없음(절대 경로가 아님)` |
| `open_error_note(이 판이 모르는 갈래)` | `쓸 수 없음(이 버전이 모르는 값 {그 값의 Debug 글})`(FB-2, `ux.md` 3의 한 꼴: 빈칸 하나, 쌍점 없음. S2-CG 결정 13절) |
| `open_error_note(Buffer(e))` | 이 판이 모르는 갈래의 줄과 같다: `쓸 수 없음(이 버전이 모르는 값 Buffer(..))`(49.14의 읽기 2) |

- 시스템의 글(`IoFailure::message`)은 원인으로 보이고 뜻을 읽지 않는다(`hbs_workspace.md` 2절, ER-2, WU-10).
- 꼴 `이유: 자세히`의 `: `와 `바이트`, `한도`의 낱말은 [출발점]이다. `줄이 너무 긺`과 `줄`은 결정 21절의 5다. 이 글은 49.4.1의 상수가 아니라 메모 함수가 짓는 글이다(49.14의 읽기 3).
- 이 판이 모르는 갈래의 줄은 시험하지 않는다: `OpenError`는 `#[non_exhaustive]`이고, 지금 판의 갈래 가운데 그 줄로 가는 `Buffer`는 `hbs_text::EditError`를 싣는데 이 크레이트의 시험은 `hbs_text`에 의존하지 않아 그 값을 지을 수 없다.

### 49.4.3 아이콘 [출발점]

`ux.md` 3절은 라벨의 아이콘 모양을 처음 쓰는 화면이 고르라고 적는다. 탐색은 키트의 아이콘(Lucide)에서 이렇게 고른다.

| 행 | 아이콘 |
|---|---|
| 문제가 없는 접힌 폴더 | `Folder` |
| 문제가 없는 펼친 폴더 | `FolderOpen` |
| 문제(`EntryIssue`)가 있는 폴더 | `Warning` |
| 색인이 `Unreadable`이 아닌 파일 | `File` |
| 색인이 `Unreadable`인 테스트 파일 | `Warning` |
| 링크 | `Link` |
| 테스트 | 없음 |
| `Issue` 행(잘림, 실패한 뿌리) | `Warning` |

색만이 신호가 아니다: 모든 상태는 메모의 글로도 보인다.

## 49.5 태그로 거르기

1. **칸과 이름.** 거르기 칸(키트의 `TextInput`, 자리 문구 `EXPLORER_FILTER_PLACEHOLDER`)의 글을 `TagFilter::new`가 빈칸(유니코드의 공백 문자 모두, 전각 빈칸 포함)에서 나눈다. 이름은 쓴 차례대로 쓴 그대로 남는다(태그 이름은 대소문자를 가린다, 설계 6.2). 태그 이름에는 빈칸이 없으므로 이름이 잘리지 않는다. 공백뿐인 글은 빈 거르기다. 같은 이름을 두 번 쓰면 두 번 있다(맞추기의 결과는 같다).
2. **맞음.** 거르기가 비지 않았으면, 테스트는 태그가 `Known`이고 거르기의 이름 **모두**를 그 태그 가운데 하나와 글자 그대로 같게 가질 때 맞는다 [출발점](`ux.md` 2.1.3).
3. **보이는 것.** 거르는 동안 트리는 남는 행과 그 위 폴더만 보인다.
   - 테스트 파일(종류가 테스트이고 색인이 `Tests`): 맞는 테스트와 태그가 `Unknown`인 테스트가 남는다. 태그를 모르는 테스트는 맞음도 안 맞음도 아니고 숨지 않는다. 남는 테스트가 있으면 그 파일이 펼친 채(`File { expanded: Some(true) }`) 남고 그 테스트만 뒤에 온다. 없으면 그 파일은 보이지 않는다.
   - 아직 목록을 만들지 않았거나(`NotIndexed`) 읽지 못한(`Unreadable`) 테스트 파일은 잎으로 메모와 함께 남는다(`ux.md` 2.1.3: 모르는 것은 숨기지 않는다).
   - 문제가 있는 폴더와 링크는 남는다: 그 안의 테스트를 모른다 [출발점](49.13의 읽기 3).
   - 그 밖의 파일과, 남는 행이 없는 폴더는 보이지 않는다. 잘림의 첫 행은 남는다.
   - 남는 행의 위 폴더는 모두 펼친 채(`Folder { expanded: true }`) 보인다. `expanded`는 거르는 동안 쓰지 않는다.
4. **거르는 동안의 펼침** [출발점]. 거르는 동안 펼침 요청(`ToggleRequested`)은 아무것도 바꾸지 않는다: 거르기가 보이는 행을 정한다. `expanded`는 거르기 전의 것으로 남고 거르기를 비우면 다시 쓰인다. 남는 행이 없으면 트리는 `EXPLORER_NO_ROWS`를 보인다.
5. 칸의 값이 바뀔 때마다(`TextInputEvent::Changed`) 뷰가 `set_tag_filter`를 부르고 행을 다시 만든다(49.6). 조합 중인 글은 값이 아니다(키트 T058). `Confirmed`과 `Cancelled`는 아무것도 하지 않는다 [출발점]. 칸이 거절한 입력과 그리지 못한 글은 `ExplorerEvent::FilterRejected`와 `RenderFailed`로 낸다(49.7).

## 49.6 행 원천과 비용

S2-CG 결정 8절(OD-46 (b))과 10절의 요청 1이 계획 7.2의 5를 바꾼 대로다. 키트 트리는 묶음을 받지 않고 행 원천(`TreeSource`)에 보이는 행만 묻는다(`hbs_ui.md` 46.18).

1. **원천.** `ExplorerSource::new(generation, rows)`가 한 번의 지나감으로 행마다의 트리 식별, 식별의 표, 부모의 표를 만든다. 원천의 모든 답은 그 표의 찾기다: 행을 훑지 않는다. 원천은 값이다(바뀌지 않는다). 복제는 `Arc` 하나다.
2. **식별.** 행의 트리 식별은 스냅샷의 세대, 항목 번호, 테스트 번호로 짓고 경로의 글로 짓지 않는다. 그래서 두 항목의 식별이 겹치지 않고(유니코드가 아닌 두 이름이 같은 글로 보여도), 묶음이 `DuplicateId`로 걸리지 않는다. 항목이 없는 행(`Issue`)은 그 행의 번호로 짓는다. 식별의 철자는 계약이 아니다. 같은 `(entry, test)`의 행이 둘이면 식별은 앞의 것을 가리키고 키트가 뒤의 것을 걸린 행으로 보인다(숨지 않는다).
3. **부모.** 부모는 깊이가 하나 얕은 가장 가까운 앞 행이다(키트의 규칙). 깊이가 두 단계 이상 뛰는 행(`visible_rows`의 결함)에도 가장 가까운 얕은 행을 답하고 키트가 그 행을 `DepthJump`로 보인다.
4. **`TreeRow`로.** `row(i)`는 식별, 깊이, 이름, `detail` = 메모, 아이콘, 그리고 `expanded` = 폴더는 `Some(펼침)`, 파일은 그 `expanded`, 링크와 테스트와 `Issue`는 `None`이다.
5. **만들기.** 뷰가 보이는 스냅샷(같은 `Arc`인지로 견준다), 펼침, 거르기 가운데 하나가 바뀔 때마다 배경 실행기에서 `visible_rows`와 `ExplorerSource::new`를 부르는 만들기를 하나 시작하고 `builds`를 하나 올린다. 만들기는 그 셋의 값을 쥐고 돈다. 끝난 만들기는 전경에서, 그 셋이 아직 그 값일 때만 원천을 트리에 준다(`Tree::set_source`). 아니면 그 결과를 버리고 `dropped`를 하나 올린다. 도는 만들기는 멈추지 않는다(gpui는 도는 닫힘을 멈추지 못한다). 새 바뀜은 새 만들기를 시작한다. 그래서 늦게 끝난 앞 만들기가 지금 행을 덮지 않는다(I3).
   - 스냅샷이 없는 상태(`NoFolder`, 처음 훑는 `Scanning`, `Failed`)에는 만들기가 없다: 뷰가 행 없음이나 행 하나(49.7)를 전경에서 놓는다. `builds`는 오르지 않는다.
   - 같은 세대의 새 스냅샷(행 a2의 `unsaved()`가 바뀐 것)도 새 `Arc`이므로 다시 만든다. 식별은 같으므로 선택이 남는다.
6. **앞 원천의 메모리.** 원천을 바꿀 때 뷰는 쥐고 있던 앞 원천의 복제를 배경 실행기에서 놓는다. 트리가 놓는 `Rc`는 그 원천의 마지막 손잡이가 아니므로 5만 행이 전경에서 풀리지 않는다(`hbs_ui.md` 46.18의 "앞 원천의 메모리").
7. **render 안에서 하지 않는다.** 그리기는 행을 만들지도, 견주지도, 정렬하지도, 읽지도 않는다. 프레임마다 `builds`가 오르지 않는다(PF-1, PF-3).
8. **선택.** 키트는 선택을 식별로 원천 너머로 옮긴다. 식별에 세대가 들어가므로 다시 훑으면(새 세대) 선택이 사라진다(사건 없음). 펼침과 거르기와 저장 안 됨이 바뀌어도 그 행이 보이면 선택이 남는다.

## 49.7 상태, 기록, 사건

1. **상태 줄과 행.** 뷰는 받은 마지막 `ProjectState`를 보인다(`ExplorerState::of`).

   | 상태 | `message` | 행 | `generation` | 트리 |
   |---|---|---|---|---|
   | `NoFolder` | `EXPLORER_NO_FOLDER` | 없음 | `None` | 그리지 않는다 |
   | `Scanning`, `previous` 없음 | `EXPLORER_SCANNING` | 없음 | `None` | 그리지 않는다 |
   | `Scanning`, `previous` 있음 | `EXPLORER_SCANNING` | `previous`의 행 | 그 세대 | 그린다 |
   | `Ready(s)` | `None` | `s`의 행 | `s`의 세대 | 그린다. 행이 없으면 `EXPLORER_NO_ROWS` |
   | `Failed { root, failure }` | `None` | `Issue` 행 하나: 이름은 뿌리의 마지막 조각(없으면 뿌리 전체), 메모 `failure_note(failure)`, 아이콘 `Warning` | `None` | 그린다 |

   "폴더 없음"이나 "일치 없음"을 훑는 동안 보이지 않는다(FB-5, `ux.md` 2.1.3). 실패한 뿌리의 행에서 거르기는 쓰지 않는다.
2. **바뀜을 아는 길.** 뷰는 `Project`의 `ProjectEvent::Changed`를 구독하고 그 상태로 `set_project_state`를 부른다. 만들 때는 `Project::state()`를 읽는다. `InputsChanged`는 탐색과 상관없다. `cx.observe`를 쓰지 않는다(OD-15).
3. **배치** [출발점]. 위에 거르기 칸, 그 아래에 상태 줄(있을 때), 그 아래에 남은 자리를 채우는 트리. 실제 모양은 소유자 화면 확인표 1이 본다.
4. **기록(`frame`).** 뷰가 지금 쥔 것과 트리가 마지막으로 그린 것이다. 화면을 읽은 것이 아니다.
   - `state`, `message`, `filter`(준 글 그대로), `generation`, `rows`(트리의 지금 원천의 행), `builds`, `dropped`(49.6의 5).
   - `tree`: 뷰의 마지막 그리기가 트리를 그렸으면 키트 트리의 `frame()`, 아니면 `None`.
5. **사건.** `ExplorerEvent`는 둘이다: 거르기 칸이 입력을 거절함(`FilterRejected`, 키트의 `InputError` 값. 조립이 알림의 글을 두 언어로 지어 언어 전환을 따른다, UXR-L2 리뷰 I9), 칸이 글을 그리지 못함(`RenderFailed`, 키트의 글). 조립이 받아 알림으로 보인다(계약 49 `hbstudio.md`의 알림 기록). 그 밖은 사건이 아니다: 활성은 `Navigator`에 가고, 상태는 기록에 있다.

## 49.8 누르기, 키, 활성

1. **키트 트리의 규칙**(`ux.md` 2.1, `hbs_ui.md` 46.18) [출발점]: 누르면 고르고, 갈매기 표시를 누르면 펼침만 요청하고, 두 번 누르면 활성으로 한다. 키는 목록의 키, `right`, `left`, `enter`, `space`다. `enter`와 `space`는 펼칠 수 있는 행이면 펼침을 요청하고 잎이면 활성으로 한다.
2. **펼침 요청**(`ToggleRequested { id, expand }`). 거르기가 비었으면 그 행의 항목 경로를 `expanded`에 넣거나 빼고 행을 다시 만든다(49.6의 5). 거르는 동안은 아무것도 바꾸지 않는다(49.5의 4). 테스트와 링크와 `Issue` 행에는 요청이 오지 않는다(잎이다).
3. **활성**(`Activated { id }`). 뷰는 지금 원천의 `explorer_row(id)`로 행을 찾는다. 지금 원천이 모르는 식별(앞 원천으로 그린 행의 늦은 사건)은 아무것도 하지 않는다. 경로는 스냅샷의 `root()`에 항목의 상대 경로를 이은 절대 경로다.
   - 폴더: 펼침을 바꾼다(2와 같다).
   - 파일: `Navigator::go_to(NavRequest { path, target: NavTarget::Start })`.
   - 테스트: `go_to(NavRequest { path: 그 파일, target: NavTarget::Test(그 테스트의 key) })`. 테스트를 찾아가는 것은 원천 뷰의 일이다(`hbs_workspace.md` 27.6의 4).
   - 링크: `go_to(NavRequest { path, target: Start })` [출발점]. 링크를 문서로 여는 것은 문서 서비스의 일이고(`hbs_workspace.md` 27.4의 5), 폴더를 가리키는 링크는 열기가 실패해 조립이 알린다.
   - `Issue` 행: 아무것도 하지 않는다.
   - 탐색은 스스로 아무것도 열지 않는다. 이미 열린 파일의 탭을 활성으로 하는 것은 조립이다(`ux.md` 2.1.3).
4. **테스트 파일과 `enter`.** 테스트를 가진 테스트 파일은 펼칠 수 있는 행이므로 `enter`와 `space`는 그것을 펼치고 열지 않는다. 그 파일은 두 번 누르기나 그 테스트 행의 `enter`로 연다(49.13의 읽기 5).
5. **고름**(`Selected`). 아무것도 하지 않는다. 탐색은 공유 선택을 놓지 않고(문서의 줄이 없다) `SelectionChanged`를 듣지 않는다(활성 파일 드러내기가 없다, OD-23). 그래서 `Navigator::new_tag`도 받지 않는다.
6. **거르기 칸의 키**는 키트 `TextInput`의 것이다. 앱의 키 바인딩을 모두 등록한 뒤 `install_text_input_keymap`을 부르는 것은 조립의 의무다(키트 T058).

## 49.9 이 단계의 자리와 S2-G5의 몫

행 c1의 자리는 계획 G-1의 단계 표지 `ExplorerError::NotInThisStage`였다. S2-G5가 본문을 쓰고 그 갈래와 열거를 지웠다. 단계 표지를 보던 시험은 없었고(결정 9절: 그 시험은 `tests/explorer/`에만 둔다), `tests/explorer/`는 새 동작의 시험이다(49.12).

| 표면 | 행 c1의 본문 | S2-G5 |
|---|---|---|
| 문구, `failure_note`, `issue_note`, `open_error_note` | 동작한다 | - |
| `ExpandedSet`, `TagFilter` | 동작한다 | - |
| `ExplorerSource`와 그 `TreeSource` | 동작한다 | - |
| `ExplorerState::of`, `ExplorerServices`, `ExplorerFrame`, `ExplorerEvent` | 동작한다 | - |
| `visible_rows` | 표지: `Issue` 행 하나, 이름은 `이 단계에 없음` | 동작한다: 49.3~49.5 |
| `ExplorerView::new`, `create_explorer` | 동작한다: 칸과 트리를 가진 한가한 뷰, 프로젝트의 지금 상태 | 동작한다: 구독(49.7의 2), 칸과 트리의 사건 |
| `set_tag_filter`, `set_project_state` | 값을 쥔다(기록의 `filter`, `state`). 행은 만들지 않는다 | 동작한다: 49.6의 만들기 |
| `frame` | 동작한다: 쥔 값. `message`는 `None`, 행은 없음, `tree`는 `None` | 동작한다: 49.7의 4 |
| `Focusable`, `filter_focus_handle` | 동작한다 | - |
| `render` | 표지: `이 단계에 없음`의 글 하나 | 동작한다: 49.7의 3 |
| `ExplorerError` | 단계 표지 `NotInThisStage` 하나 | 지웠다(열거째) |

- 행 a2(S2-CGb2)가 들이는 이름(`FileKind`, `FileIndex`, `TestEntry`, `Tags`, `ProjectSnapshot::kind`, `index`, `unsaved`)은 이 행에서 부를 수 없다. 그래서 `ExplorerRowKind::File`은 파일 종류를 싣지 않고(계획 7.2의 스케치는 `File(FileKind)`), 종류는 `entry`로 스냅샷에 묻는다(49.13의 다른 곳 1).
- S2-G5가 고친 것은 `src/*.rs`, `tests/explorer/**`(계획 10.2), 그리고 이 문서의 단계 줄과 읽기(49.14, S2-C 결정 17절을 G 차선에도)다. `tests/hbs_view_explorer.rs`, `tests/support/**`, `tests/surface/**`는 고치지 않았다.

## 49.10 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 행은 스냅샷의 차례이고 잘린 목록은 첫 행이 그렇다고 말한다. 읽지 못한 폴더, 깊이 한도의 폴더, 링크, 읽지 못한 테스트 파일, 태그를 모르는 테스트는 그 상태의 글과 함께 남는다. 지우거나 거르지 않는다(AGENTS 2.2, 2.6).
- 훑는 동안은 `찾는 중`이고 "폴더 없음"이나 "보일 항목 없음"이 아니다.
- 저장 안 된 테스트 파일의 테스트 행은 디스크의 바이트에서 만든 것이라고 말한다.
- 행과 원천의 표는 배경 실행기에서 만들고 render 안에서 만들지 않는다. 늦은 만들기는 지금 행을 덮지 않는다. 앞 원천은 배경에서 풀린다. 트리는 보이는 행만 묻는다.
- 트리 식별은 경로의 글로 짓지 않으므로 겹치지 않는다.
- 탐색은 아무것도 열지 않고 `Navigator::go_to`만 부른다. 프로세스를 띄우지 않고, 파일을 읽지 않고, 환경 변수를 읽지 않는다.

**호출자(조립)의 의무.**

- `create_explorer`에 작업공간의 `Project`와 `Navigator`를 준다. 패널 `EXPLORER_TITLE`을 왼쪽에 등록한다(계약 49 `hbstudio.md`).
- `ExplorerEvent`를 구독해 하나마다 알림으로 보인다(ER-4: 알림은 기록만 되지 않는다).
- `NavigatorEvent::Requested`를 받아 문서를 열거나 그 탭을 활성으로 하고 드러낸다.
- 앱의 키 바인딩을 모두 등록한 뒤 `install_text_input_keymap`을 부른다.
- `set_project_state`를 부르지 않는다(뷰가 스스로 구독한다). `tab_index`는 `isize::MAX`보다 작다.

**호출자가 가정하면 안 되는 것.**

- `set_project_state`나 `set_tag_filter` 뒤에 행이 곧바로 있다(배경의 만들기 뒤다. 시험은 `run_until_parked`로 기다린다).
- 트리 식별의 철자에 뜻이 있다. 식별을 짓거나 읽어도 된다.
- 빈 트리가 빈 폴더다(`state`, `message`, 스냅샷의 `scan`을 본다).
- 테스트 행이 저장 안 된 편집을 따른다(저장된 바이트다).
- 탐색이 스스로 새로 고친다(파일 감시가 없다. `프로젝트: 새로 고침` 뒤에 보인다). 펼침이 다음 시작에 남는다.
- 탐색이 문서를 연다. `set_tag_filter`가 칸의 글을 바꾼다.

## 49.11 Zed의 본보기와 차이

본보기는 Zed의 프로젝트 패널의 트리다(설계 10장, `ux.md` 2.1, 참고서 §15). 설계가 적은 차이는 테스트의 `tags`로 거르는 것이다. 이 계약이 적는 차이(계획 OD-23, 결정 6절):

- 파일 조작(새로 만들기, 이름 바꾸기, 지우기, 잘라내기, 복사, 붙여넣기, 끌기, 되돌리기)이 없다. Zed에는 있다(참고서 §15.4).
- 한 번 누르기와 `space`는 미리 보기를 열지 않는다. 미리 보기 탭이 없다(참고서 §15.2와 다르다). 누르기는 고르기만 한다.
- git과 진단의 표시, 활성 파일을 드러내는 동작(`auto_reveal_entries`), 붙는 조상 폴더(`sticky_scroll`), 폴더 사슬 접기(`auto_fold_dirs`)가 없다.
- 스스로 새로 고치지 않는다(참고서 §15.3이 확인하지 못한 동작을 하지 않는다).
- 점으로 시작하는 폴더와 `target`, `runs` 폴더를 나열하지 않는다(`hbs_workspace.md` 27.4의 4). Zed는 점 파일도 보인다.
- 차례는 계약 27의 차례다: 폴더, 링크, 파일, 그리고 소문자로 견준 이름(자연 정렬이 아니다).
- `ctrl-left`와 `ctrl-right`(모든 폴더 접기와 펴기)가 없다.
- 이 차이를 `ux.md`에 적는 것은 문서 꾸러미 S2-D2다(결정 6절).

## 49.12 fixture, 시험 대상, 사례 목록

**fixture.** 이 크레이트에는 계약 fixture가 없다(계획 8.1). 기대는 계약 27의 fixture(`hbs_workspace::fixtures`의 `PROJECT_FILES`, `PROJECT_EMPTY_FOLDERS`, `PROJECT_ROOT`, `snapshot_small()`) 위의 사례 목록이다. 그래서 `fixtures` 기능도 없다. 문구의 손으로 쓴 사본은 `tests/surface/strings.rs`에 있다(물결 꾸러미가 고치지 못하는 자리).

**시험 대상**(`tests/hbs_view_explorer.rs`의 모듈).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `support` | 창 없는 시험 틀: 탐색 뷰 하나를 연 창(`ExplorerHarness`: 진짜 `Documents`, `Project`, `Navigator` 위. 그리기, 키 하나와 입력기로 가는 키들, 포커스, 기록, 상태와 거르기의 설정, 프로젝트의 `open_folder`), 키트 트리만 연 창(`TreeHarness`), 아무 엔티티의 사건 기록기, 스크래치 폴더와 `PROJECT_FILES`를 쓰는 `write_project`, 디스크 없이 `ProjectSnapshot::new`로 짓는 `wide_snapshot`(5만 항목까지), 문서의 절과 표를 읽는 도우미. 그 시험은 `support/tests.rs` | 행 c1. 물결 꾸러미는 고치지 않는다 |
| `surface` | 동작하는 것(49.9): 문구의 사본 시험과 근거 시험(`strings.rs`), 메모 함수, `ExpandedSet`과 `TagFilter`(`values.rs`), 행 원천(`source.rs`, 키트 트리에 준 원천이 걸린 행 없이 그려짐을 포함), 뷰의 생성자와 두 설정자와 기록과 포커스(`view.rs`) | 행 c1 |
| `explorer` | 행 c1: 빈 모듈. S2-G5: 아래 사례 목록과 단계 표지를 보는 시험 | S2-G5 |

**사례 목록**(계획 7.2의 6. S2-G5가 `tests/explorer/`에 시험으로 쓴다, 계획 G-15). 테스트 색인이 있는 스냅샷은 `support`의 도우미로 `PROJECT_FILES`를 스크래치에 쓰고 진짜 `Project`로 훑어 얻는다.

- **행**(`visible_rows`): `PROJECT_FILES`의 행을 펼침 셋(아무것도 없음, `tests`, `tests`와 `tests/전원 시험`과 그 테스트 파일)과 거르기 둘(`smoke`, `smoke power`)과 맞는 것이 없는 거르기 하나에서, 손으로 쓴 행과 견준다. 차례, 깊이, 이름, 종류, 메모, 아이콘. 펼친 테스트 파일의 테스트 행(제목, 태그 메모), `id`와 `tags`가 없는 테스트.
- **상태마다**: `NoFolder`, 처음 `Scanning`, `previous`가 있는 `Scanning`, `Ready`, `Failed`의 기록(49.7의 표). 빈 폴더(`EXPLORER_NO_ROWS`).
- **모르는 것과 문제**: 잘린 스냅샷의 첫 행. 읽지 못한 폴더와 깊이 한도의 폴더(남음, 메모, 거르는 동안에도 남음). 링크. `NotIndexed`와 `Unreadable`(`OpenError`의 갈래마다) 테스트 파일(거르는 동안에도 남음). 태그를 모르는 테스트(거르는 동안 남음, 맞음으로 세지 않음). 저장 안 된 테스트 파일과 그 테스트 행.
- **활성**: 기록하는 `Navigator` 위에서 파일(`Start`), 테스트(`Test(key)`: `id`가 있는 것은 `Id`, 없는 것은 `Title`), 폴더(펼침이 바뀜), 링크(`Start`), `Issue` 행(사건 없음). 테스트 파일의 `enter`는 펼침이다. 늦은 사건(앞 원천의 식별)은 아무것도 하지 않는다.
- **거르기 칸**: 칸에 입력기로 친 글이 기록의 `filter`와 행이 됨. 붙여 넣은 줄바꿈이 `FilterRejected`. 거르는 동안의 펼침 요청은 아무것도 바꾸지 않음.
- **비용**: `ProjectSnapshot::new`로 짓는 5만 항목의 스냅샷(디스크 없음, `support`의 넓은 스냅샷). 바뀜마다 만들기 하나이고 그리기마다는 없음(여러 번 그려도 `builds`가 그대로), 파킹 전에 거르기를 두 번 바꾸면 늦은 만들기가 버려지고(`dropped`) 행은 마지막 거르기의 것, 트리의 기록이 만든 행 수가 보이는 행 둘레뿐.
- **선택**: 펼침이 바뀌어도 선택이 남음, 새 세대에서 사라짐.

## 49.13 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 c1이 정했다).

1. **`File(FileKind)` 대신 `File { expanded: Option<bool> }`.** `FileKind`는 `hbs_files`의 것이고 `hbs_workspace` 행 a2가 넘겨준다. 행 c1은 행 a2보다 앞이라 그 이름이 없다(계획 3.2와 10.1의 차례). 또 계획의 스케치에는 테스트 파일의 펼침이 들 자리가 없었다. 행은 종류 대신 펼칠 수 있는지와 펼침을 싣고, 종류는 `entry`로 스냅샷에 묻는다. 탐색은 종류마다 다른 아이콘이 없으므로 보이는 것은 같다.
2. **`visible_rows`는 단계 표지다.** 계획은 "real"이라 적었다. 그러나 그 규칙의 반(테스트 행, 거르기, 저장 안 됨, 색인의 메모)이 행 a2의 색인을 읽는다. 행 a의 것만으로 쓴 본문은 행 a2 뒤에 결과가 바뀌어(테스트 파일이 펼칠 수 있게 된다) 그 시험이 계획 G-16을 어긴다. 그래서 규칙은 이 문서가 다 적고 본문과 표 시험은 S2-G5가 쓴다.
3. **`ExplorerRow`에 `icon`을, `entry`를 `Option<u32>`로.** 항목이 아닌 행(잘림, 실패한 뿌리)이 있다. 아이콘은 49.4.3의 표이고 시험이 견줄 수 있게 행에 싣는다.
4. **`ExplorerSource`를 공개했다.** 결정 10절의 요청 1(행과 두 표를 배경에서 짓고 원천으로 준다)의 몫이고, 식별의 규칙(경로의 글이 아님)과 두 표를 이 행이 시험한다.
5. **`ExplorerEvent`(`FilterRejected`, `RenderFailed`)를 더했다.** 계획에 탐색의 사건이 없었다. 거르기 칸의 거절은 보여야 한다(ER-4). 셸이 팔레트 칸의 거절을 `ShellNotice::QueryRejected`로 내는 것과 같은 꼴이다.
6. **`set_project_state`를 더했다.** 사례 목록은 디스크 없이 `ProjectSnapshot::new`로 지은 5만 항목을 뷰에 보이라고 한다. `Project`는 훑은 것만 내므로 뷰가 상태를 받는 길이 공개되어야 한다. 뷰의 구독도 같은 길을 쓴다.
7. **`create_explorer`, `Focusable`, `filter_focus_handle`, `ExplorerState`, `ExplorerFrame`의 칸**(`message`, `generation`, `builds`, `dropped`, `tree`). 계획 G-8의 `create…`와, "기록은 상태와 행과 만든 수"를 칸으로 적은 것이다. `dropped`는 "늦은 만들기를 버림"을 시험이 보게 한다.
8. **실패한 뿌리는 `Issue` 행이다**(49.7의 표). 계획은 "`쓸 수 없음(이유)` with the root"만 적었다.

**읽기**(주도 세션이 받아들이거나 고친다).

1. 문구 넷은 [출발점]이다: `EXPLORER_NO_ROWS`(`보일 항목 없음`), `EXPLORER_NOT_ABSOLUTE`, `EXPLORER_LINK`의 꼴, `EXPLORER_NOTE_SEPARATOR`. 메모의 꼴 `쓸 수 없음(이유: 자세히)`와 크기의 글도 그렇다(49.4.2). 아이콘의 표(49.4.3)도 그렇다.
2. 아직 색인하지 않은 테스트 파일(`NotIndexed`)의 메모는 `찾는 중`이다(`ux.md` 3의 "답이 아직 오지 않았다").
3. 거르는 동안 문제가 있는 폴더와 링크는 남는다: 그 안의 테스트를 모르기 때문이다(`ux.md` 2.1.3의 "모르는 것은 숨기지 않는다"를 폴더에 넓혔다). 계획은 테스트 파일과 테스트만 적었다.
4. 거르는 동안 펼침 요청은 아무것도 바꾸지 않는다(49.5의 4). 그래서 거르는 동안 `left`는 부모로 가지 않는다(키트는 펼친 행의 `left`를 펼침 요청으로 쓴다).
5. 테스트를 가진 테스트 파일은 키트의 규칙으로 `enter`가 펼친다(49.8의 4). 키보드로 그 파일을 처음 자리로 여는 길은 없고 테스트 행으로 연다.
6. 링크의 활성은 그 경로의 `Start`다(49.8의 3).
7. 테스트가 없는 테스트 파일(`Tests([])`)은 잎이다.
8. 거르기의 이름은 유니코드의 공백 문자 모두에서 나눈다(전각 빈칸 포함). 태그 이름에 공백이 없으므로 `ux.md` 2.1.3의 "빈칸"과 결과가 같다.
9. 상태 줄과 트리의 배치(49.7의 3)와, `NoFolder`와 처음 `Scanning`에서 트리를 그리지 않는 것.

**주도 세션에 묻는 것.**

1. 행 a2(S2-CGb2)가 탐색이 읽을 이름을 넘겨주는지: `ProjectSnapshot::kind`가 돌려주는 `FileKind`를 `hbs_workspace`에서 부를 수 있어야 한다(뷰는 `hbs_files`에 의존할 수 없다, `layers.json`). 계획 4.2의 "FileKind = re-export of hbs_files::FileKind"가 그것이다.
2. 위 읽기 1~9.

## 49.14 S2-G5의 읽기

꾸러미 S2-G5가 본문을 쓰며 계약의 글이 고르지 않은 자리에서 고른 것이다. 주도 세션이 받아들이거나 고친다.

1. **거르는 동안 문제가 있는 폴더는 접힌 채다**(`Folder { expanded: false }`). 49.5의 3은 그 폴더가 남는다고만 적는다. 그 안의 것은 하나도 보이지 않으므로 펼친 모양으로 그리지 않는다. 링크는 잎이다. 남는 행의 위 폴더는 49.5의 3대로 펼친 채다.
2. **`OpenError::Buffer`의 메모는 이 판이 모르는 갈래의 꼴이다.** 결정 21절의 5는 `Buffer(EditError::Exhausted)`를 `버퍼에 남은 번호가 없음`으로 적는다. 그러나 이 크레이트는 `hbs_text`에 의존하지 않고(49 머리의 일반 의존, 매니페스트는 이 꾸러미의 범위 밖이다) `hbs_workspace`는 `EditError`를 넘겨주지 않는다. 그래서 `Exhausted`를 다른 거절과 가를 수 없고, `Buffer`의 모든 값이 `쓸 수 없음(이 버전이 모르는 값 {OpenError의 Debug 글})`이다(값은 숨지 않는다). 색인은 여는 규칙으로 읽으므로 `Buffer`를 주지 않는다(`hbs_workspace.md` 27.19: 다시 읽기만 그 갈래로 답한다). 그래서 탐색의 행에는 이 메모가 나오지 않는다. 글을 결정대로 하려면 `hbs_view_explorer`의 매니페스트에 `hbs_text`(`layers.json`의 `@pure_data`가 허락한다)를 더하거나 `hbs_workspace`가 `EditError`를 넘겨주어야 한다.
3. **줄 길이의 낱말은 49.4.1의 상수가 아니다.** 49.4.1의 표는 상수 열여덟 개이고 `tests/surface/strings.rs`가 그 수를 센다. `줄이 너무 긺`과 `줄`은 `바이트`, `한도`처럼 메모 함수가 짓는 글의 낱말이고 49.4.2의 표가 싣는다.
4. **"거르기가 바뀜"은 거르기의 이름이 바뀐 것이다**(`TagFilter`의 값). 같은 이름을 주는 다른 글(`smoke` 뒤의 `smoke `)은 기록의 `filter`만 바꾸고 만들기를 시작하지 않는다.
5. **낡은 만들기의 견줌.** 끝난 만들기는 보이는 스냅샷이 같은 `Arc`이고 펼침과 거르기가 같은 값일 때 원천을 준다(49.6의 5의 "그 셋이 아직 그 값일 때"). 그래서 거르기가 `A`에서 `B`로 갔다가 `A`로 돌아오면 첫 만들기도 준다(같은 행이다). `B`의 만들기만 버린다.
6. **사건의 행은 트리의 지금 원천을 지은 스냅샷에서 읽는다.** 펼침 요청의 경로와 활성의 경로와 테스트의 이름은 트리가 그린 원천의 스냅샷에서 찾는다. 새 스냅샷의 만들기가 아직 도는 동안의 사건이 새 스냅샷의 같은 번호의 다른 항목을 가리키지 않는다.
7. **전경에서 풀지 않는 것.** 앞 원천(49.6의 6)과 함께, 버린 만들기의 원천, 끝난 만들기가 쥔 스냅샷과 펼침의 손잡이, 바뀐 프로젝트 상태도 배경 실행기에서 놓는다. 손으로 지은 5만 항목의 스냅샷처럼 그 손잡이가 마지막일 수 있다.
8. **배치의 값** [출발점]. 패널의 바깥 여백은 키트의 `padding`, 칸과 상태 줄과 트리 사이는 `space`, 배경은 `panel.background`, 글은 UI 글꼴 크기, 상태 줄의 글은 `text.muted`다. 소유자 화면 확인표 1이 본다(49.7의 3).
9. **거르는 동안 테스트가 없는 테스트 파일**(`Tests([])`)은 보이지 않는다: 맞는 테스트도 모르는 테스트도 없다. 거르지 않을 때는 49.13의 읽기 7대로 잎이다.

## 꾸러미 FX-UI1b (물결 2)

- **잘린 훑기의 영어**(FR-UXA-26). 영어 글을 조립의 것과 같은 `Too many entries; only some are shown`으로 맞췄다. 한국어는 그대로 `항목이 너무 많아 일부만 보임`다. 시험: `tests/explorer/rows.rs`.

## 프로젝트 탐색기의 선언 목록 (UIX-B)

기본 Tests 보기의 세 구역은 Test scripts, Commands, DUT profiles다. Tests에는 프로젝트 상대 경로와 저장된 테스트 인덱스, Commands에는 최상위 group 선언과 그 파일, DUT profiles에는 프로필 파일이 나온다. 그룹만 선언한 파일은 Commands에 있다. 벤치 파일과 기타 파일은 Folders에서 탐색한다. Folders는 기존 태그 필터와 트리 규약을 쓴다. 두 보기는 동일한 프로젝트 세대와 탐색 요청을 사용한다.

## 선택된 DUT 프로필

조립은 탐색기를 만든 뒤 한 번 `ExplorerView::bind_context(&workspace_context, cx)`를 호출한다. 탐색기는 현재 선택을 즉시 읽고 같은 WorkspaceContext의 선택 변경을 구독한다. DUT profiles에서 프로젝트 상대 경로로 일치하는 프로필에 `선택됨` 표시(`Selected`. 꾸러미 UXR-L3가 `고름`에서 실행 설정의 꼴로 맞췄다)를 붙이고, 프로필을 펼치면 역할과 시뮬레이션 모델 또는 해석 오류를 보여 준다.

세 구역은 처음에 모두 펼쳐 있다. 머리 수는 현재 필터에 해당하는 파일·그룹·프로필 수다. 읽지 못한 폴더와 링크를 Tests에도 표시하고 프로필 해석 실패는 접힌 상태에서도 보인다. 그룹은 저장본의 선언 줄로 연다. 개발용 장면의 expand_entry는 현재 화면에서 보이는 폴더나 파일을 프로젝트 상대 경로로 펼친다.

## 소유자 리뷰의 표시 (ADR 0054)

`ExplorerView::header_tools(cx)`가 Tests/Folders 도구를 패널 머리로 옮긴다. 태그 입력과 거르기는 Folders에서만 적용한다. Tests에서는 테스트에 플라스크, 명령에 그룹, DUT와 역할에 장치 아이콘을 쓰고 구역 머리 오른쪽에 개수를 보인다.

## 소유자 리뷰 회차의 표시

조립에서 ExplorerView::bind_documents(documents, analysis, cx)를 연결한다. 활성 문서와 같은 판의 개요에서 캐럿의 테스트 키를 구해 그 행을 고른다. 이때 탐색 명령을 보내지 않는다. Folders에는 프로젝트 뿌리, 펼친 프로필에는 역할과 시뮬레이션 모델 설명이 있다.

Tests 트리에서 구역의 자식 파일과 하위 테스트의 화면 깊이는 0과 1이다. `TreeSource::visual_depth`가 그리는 깊이만 한 단계 줄인다. Folders의 깊이와 키보드로 부모·자식에게 가는 동작은 실제 부모 관계를 따른다.

Folders의 뿌리는 펼침표와 폴더 아이콘을 가진 행이다. 하위 항목은 뿌리에서 한 단계 들여쓰며 파일의 테스트 수는 오른쪽 끝에 보인다. 캐럿 대상이 트리를 다시 만들어야 보이는 경우 새 행이 생긴 뒤 선택을 적용한다.

프로필을 펼치면 역할 및 시뮬레이션 모델의 뜻을 설명하는 머리를 보인다. 폴더 필터와 빈 안내는 패널의 표준 안쪽 여백을 쓴다.

프로필의 역할과 시뮬레이션 모델 설명 머리는 아이콘 없이 작은 흐린 글로 표시한다.

## 꾸러미 FU3-UI: 폴더 보기 뿌리 행의 표지

폴더 보기의 뿌리 행(프로젝트 이름의 행)은 키트 트리의 행처럼 펼침표를 `icon.muted`로, 펼침표와 폴더 아이콘을 0.85 rem(`UiMetrics::row_icon_size`)으로 1 rem 칸 가운데에 그린다(확정 견본의 `.row .chev`, `.row .ico`, `hbs_ui.md`의 「꾸러미 FU3-UI」). 시험: `tests/explorer/states.rs`의 `the_root_row_of_the_folder_view_draws_the_tree_rows_glyphs`(선택자 `project-root-chevron`, `project-root-icon`).

## P2-C · 묶음 파일과 로컬 층 파일 (계약 변경 P2-C, ADR 0057·0058)

구현은 꾸러미 SUITE-G와 LB-G다.

- `*.suite.toml`은 `실행 묶음` / `Run suites` 무리에 든다. 행은 묶음의 이름과 항목 수다(`nightly · 항목 2`). 읽지 못한 묶음은 지금의 읽지 못한 파일처럼 `Warning`이다.
- `*.bench.local.toml`은 그 벤치 행의 자식으로 `이 PC` / `This PC`이라는 행이다(파일 이름을 따로 무리 짓지 않는다). 공용 층 없이 로컬 층만 있으면 그 행은 `Warning`과 `공용 층 없음` / `No shared layer`이다.
- `hbs_files::kind_of`의 새 종류(`FileKind::Suite`, `FileKind::BenchLocal`)가 행의 아이콘을 고른다: 묶음은 목록, 로컬 층은 벤치의 아이콘과 같다(`ux.md` 3절의 「라벨의 아이콘」에 그 꾸러미가 적는다).

**SUITE-G가 정한 읽기(묶음 파일).**

- **자리.** 테스트 보기(`script_rows`)의 넷째 구역 `실행 묶음` / `Run suites`(`Section::Suites`, DUT 프로필 다음)다. `script_rows`의 펼침 인자는 `[bool; 4]`이고 처음에는 넷 모두 펼쳐 있다. 머리의 수는 묶음 파일 수다. 묶음 행은 깊이 1, `ExplorerRowKind::File { expanded: None }`이고 활성화하면 그 파일을 연다.
- **행.** 스캔이 읽은 묶음(`hbs_workspace::ProjectSnapshot::suite`, `ProjectSuite::Ready`)은 글이 묶음의 이름, 메모가 `항목 <n>` / `<n> entries`, 아이콘이 `Outline`(목록)이다. 읽지 못한 묶음(`ProjectSuite::Unavailable`)은 글이 파일 이름, 메모가 그 까닭(복호의 첫 오류 `<줄>:<칸> · <진단>`, 읽기나 TOML의 거부), 아이콘이 `Warning`이다. 아직 읽지 않았으면 메모 `찾는 중`.
- **폴더 보기.** 묶음 파일의 행은 글이 파일 이름이고 메모와 아이콘은 위와 같다.
- **시험.** `tests/explorer/rows.rs`의 `the_run_suites_are_their_own_section_with_their_entries_count`(두 언어, 읽은 묶음과 읽지 못한 묶음, 폴더 보기).

**LB-G가 정한 읽기(로컬 층 파일).** 묶음 쪽은 SUITE-G의 몫이다.

- **자리.** 폴더 보기(거르기 없음, `visible_rows`)의 일이다. 벤치 파일은 테스트 보기의 무리에 들지 않고, 태그 거르기는 테스트 파일만 남기므로 거기에도 행이 없다.
- **벤치의 자식.** 로컬 층 `<이름>.bench.local.toml`은 같은 폴더의 `<이름>.bench.toml`에 딸린다(그 밖의 벤치에는 딸리지 않는다). 그 벤치 파일의 행은 펼칠 수 있는 파일 행(`ExplorerRowKind::File { expanded: Some(_) }`, 펼침은 테스트 파일처럼 그 경로로 `ExpandedSet`에 든다)이고, 펼치면 바로 아래에 깊이 하나 더한 행 `이 PC` / `This PC`가 있다: 항목은 로컬 층의 것(활성화하면 그 파일을 연다), 아이콘은 벤치 파일의 것과 같은 `File`, 메모 없음. 로컬 층의 항목은 제 자리에 따로 행이 없다. 로컬 층이 없는 벤치 파일은 지금처럼 펼칠 수 없는 파일 행이다.
- **공용 층 없음.** 그 폴더에 그 이름의 벤치 파일이 없는 로컬 층은 제 자리의 행이고, 글은 파일 이름, 메모 `공용 층 없음` / `No shared layer`, 아이콘 `Warning`이다.
- **시험.** `tests/explorer/rows.rs`의 `a_local_layer_is_its_benchs_child_and_alone_it_warns`(접힌 벤치와 펼친 벤치의 손 행 목록, 혼자인 로컬 층, 영어 글).

## 꾸러미 UXR-VIS: 빈 상태와 시작선

- 「열린 폴더 없음」과 「찾는 중」은 키트의 빈 상태(`UiStyle::empty_state`)다. 열린 폴더가 없을 때 그 아래에 [폴더 열기…] 단추가 있고 누르면 `ExplorerEvent::OpenFolderRequested`를 낸다(낱말은 그대로). 거르기 칸은 시작선에서 감싼다.
- 폴더 보기의 뿌리 행은 트리 행과 같은 자리다: 펼침표는 `chevron_slot` 칸 가운데, 폴더 아이콘은 시작선. 시험: `tests/explorer/states.rs`의 `the_root_row_of_the_folder_view_draws_the_tree_rows_glyphs`.

## 꾸러미 UXR-TEST: 테스트 행의 마지막 판정, 행의 동작과 문맥 메뉴 (계약 변경 UXR-C2, ADR 0071의 결정 2·6)

- **마지막 판정.** 탐색은 기록을 읽지 않는다. 조립이 판정을 배경에서 짓고 `ExplorerView::set_test_marks(Option<Arc<TestMarks>>)`로 준다. `TestMarks`는 (프로젝트 뿌리에서의 파일 경로, 테스트 제목)마다의 `TestMark`(아이콘, 색 토큰, 두 언어의 글과 툴팁, 결과로 가기의 기록 폴더), 이름이 없는 테스트의 `otherwise`(`기록 없음`, `찾는 중`, `쓸 수 없음(이유)`), 테스트 파일마다의 가장 새 기록 `files`, `결과로 가기`가 꺼지는 이유 `no_record`(고정 어휘 `기록 없음`)를 싣는다. 행을 지을 때(배경) `ExplorerSource::with_marks`가 테스트 행마다 `TreeRowStatus`(키트 트리의 행 끝 상태)를 만들고, 원천은 그것을 찾아 답한다(render는 짓지 않는다). 표지가 바뀌면 행을 다시 짓는다(`Inputs`에 든다).
- **행의 동작.** `ExplorerView::enable_row_actions`가 켜면(조립이 한 번 부른다) 테스트 행과 테스트 파일 행은 포인터가 올라갔거나 고른 행의 끝에 [실행]과 [디버그] 아이콘 단추(`Icon::Run`, `Icon::StepInto`)를 보이고(`TreeSource::row_buttons`, `Tree::set_row_buttons`), 모든 행에 문맥 메뉴가 있다(`Tree::allow_menu`: 오른쪽 단추, `Shift+F10`, 메뉴 키). 동작은 사건 `ExplorerEvent::RowAction { action: RowAction, target: RowTarget }`이다(`Run`, `Debug`, `GoToResults`). 탐색은 아무것도 시작하지 않는다.
- **꺼진 이유.** 조립이 직행 시작의 판단(범위와 상관없는 이유: 진행 중인 실행, DUT 프로필, 대상)을 준다. 단추와 메뉴 항목을 같은 이유로 끈다(`쓸 수 없음(이유)`). 뒤에 바뀜(꾸러미 UXR-W3K, 끝의 절): 판단은 조립이 `set_start_reason`으로 주는 값이고 탐색은 묻지 않는다(전에는 `set_start_judge(StartJudge)`의 클로저를 행의 동작·메뉴를 쓸 때와 프레임마다 불렀다). `결과로 가기`는 그 행의 표지에 기록이 없으면 `쓸 수 없음(기록 없음)`이다. 꺼진 것은 눌러도 사건을 내지 않는다.
- **문맥 메뉴의 항목**(`ux.md` 2.1.3 [출발점]): 폴더·구역 `펼치기`/`접기`, 파일 `열기`, 테스트 파일 `열기`·`실행`·`디버그`·`결과로 가기`, 테스트 `테스트로 가기`·`실행`·`디버그`·`결과로 가기`, 그룹 `선언으로 가기`, DUT 프로필·링크 `열기`. `열기`·`테스트로 가기`·`선언으로 가기`·`펼치기`는 행의 활성과 같은 길이다(메뉴에만 있는 동작이 없다).
- **고른 행.** `ExplorerView::selected_target(cx) -> Option<RowTarget>`: 고른 행이 테스트 행이나 테스트 파일 행이면 그 파일(뿌리와 이은 경로), 테스트의 `TestKey`와 제목. 조립의 직행 시작이 포커스가 탐색에 있을 때 범위로 쓴다(`ux.md` 7 「직행 시작」의 범위).
- 시험을 위한 표면: `row_id(index)`, `select_row(id)`, `row_extras(cx)`(행 끝의 상태 글과 단추), `row_menu(cx)`, `menu_labels(id, cx)`, `choose_menu_item(id, label, cx)`, `row_action(id, action, cx)`.
- 시험: `crates/hbstudio/tests/uxr_test/mod.rs`(조립을 거친 표지, 행의 동작, 메뉴, `F5`).

## 꾸러미 UXR-RUN2: 판정의 아이콘과 툴팁 (`ux.md` 3 「탐색의 테스트 행의 마지막 판정」)

- 탐색은 그대로 조립이 지은 `TestMark`를 놓는다. 조립이 짓는 것이 바뀌었다(`hbstudio.md`의 「꾸러미 UXR-RUN2」): `낡음`인 판정은 아이콘 `Refresh`, 저장된 바이트와 견주지 못한 판정(`쓸 수 없음(이유)`)은 `Warning`과 경고 토큰이다. 벤치 실행의 판정 툴팁은 벤치 드라이버의 검증 수준을 든다.

## 꾸러미 UXR-NAV: 「찾기」 패널 (계약 변경 UXR-C2, 판정 UXR-C2의 4, `ux.md` 4.9)

### 49.20 「찾기」 패널

이 크레이트가 그린다(설계 11장의 크레이트 표는 그대로다). `hbs_workspace::ProjectSearch`의 결과 하나를 보인다.

- `create_search(SearchServices { search }, appearance, tab_index, window, cx) -> Entity<SearchView>`. 검색 칸이 `tab_index`, [대소문자 구분]·[찾기]·[멈춤]이 다음, 트리가 `tab_index + 4`.
- 머리: 프로젝트 찾기일 때(또는 결과가 없을 때) 검색 칸, [대소문자 구분] 단추(고른 상태), [찾기]. `Enter`와 [찾기]가 돌린다(`find`). 쓰는 곳 찾기의 결과에는 [다시 찾기] 단추가 있다: id `again`. 결과의 머리 줄은 `프로젝트 찾기 · "{검색어}"` / `Project search · "{query}"` 또는 `쓰는 곳 · {이름}` / `References · {name}`, `{n}줄 · 파일 {m}개`, `현재`/`낡음`(낡으면 경고 색)이다. 그 아래 줄: 읽지 못한 파일 수(일치 없음으로 세지 않음), 결합하지 못한 파일 수, 풀리지 않은 이름이 있는 파일 수, `더 있음 · 줄 2000개, 파일 500개까지 보임`, 상한을 넘어 찾지 않은 테스트 파일 수, 잘린 훑기(`항목이 너무 많아 일부만 보임`). 도는 동안 [멈춤].
- 빈 상태(키트의 한 꼴): 아직 찾지 않음 `찾은 것 없음 · 칸에 적고 Enter를 누르거나, 편집기의 이름에서 쓰는 곳을 찾음`, 도는 동안 `찾는 중`, 일치가 없으면 `일치 없음`, 거절 `쓸 수 없음({이유})`(`열린 폴더 없음`, `폴더를 훑는 중`, `폴더를 읽지 못함`, `검색어 없음`, `이 이름에는 쓰는 곳 찾기가 없음`, `DUT 프로필을 고르지 않음`, `알 수 없음 · {이름}`, 층의 이유).
- 행(키트 트리, 가상화, 배경에서 지음): 파일 행(상대 경로, `편집기의 글`/`디스크의 파일` · `{n}줄`, 접고 펼침) 아래 줄 행(앞에 `{n}줄`, 글은 머리 공백을 덜고 찾은 범위를 `TreeLabelStyle::Matched`로 칠함. `SEARCH_LINE_LABEL_MAX` 160 스칼라보다 길면 첫 일치의 40 스칼라 앞부터 자르고 `…`). 줄 행의 활성(`Enter`, 두 번 누르기)은 `SearchViewEvent::Go(SearchTarget { path, line, text })`. 패널은 아무것도 열지 않는다.
- 사건: `Go`, `QueryRejected(InputError)`, `RenderFailed`. 표면: `query_focus`, `set_query`, `find`, `toggle_case`, `stop`, `again`, `activate(id)`, `row_ids`, `frame(cx) -> SearchFrame`.
- 시험: `tests/search/mod.rs`, `search::tests`(줄 행의 자르기).

## 꾸러미 UXR-WORK: 펼침의 저장 (ADR 0071의 결정 5, `ux.md` 2.1.3 「펼침의 저장」)

- `ExplorerView::expansion_rows(limit) -> Vec<String>`: UI 상태가 담는 펼친 행. 폴더 보기의 뿌리가 열려 있으면 `root`, 테스트 보기의 열린 구역마다 `section:{n}`(`n`은 0부터 보기의 차례), 그다음 펼친 폴더와 테스트 파일마다 `path:{상대 경로}`(경로의 차례, `ExpandedSet::sorted`). `limit`개까지이고 나머지는 담지 않는다(되살리면 접힌 채). 유니코드가 아닌 경로는 빠진다. 거르기 칸의 글과 고른 행은 담지 않는다.
- `ExplorerView::restore_expansion(rows, cx)`: `rows`가 말하는 뿌리, 구역, 경로만 펼친 채가 된다. 지금 프로젝트에 없는 경로는 행이 없어 그대로이고, 다른 꼴의 글은 빠진다. 행을 다시 짓는다.
- `ExpandedSet::sorted()`: 펼친 경로를 경로의 차례로.
- 조립이 폴더를 열 때(앞 폴더의 행을 담고 그 폴더의 담긴 행을 되살림)와 UI 상태를 쓸 때 부른다(`hbstudio.md`의 「꾸러미 UXR-WORK」). 시험: 조립의 `tests/uxr_work`.

## 꾸러미 UXR-FIN2: 「찾기」 패널의 글, 고른 행의 알림

- **글**(계약 정리 UXR-C3이 남긴 넷, `ux.md` 4.9 「패널의 글」). 줄 행의 줄 번호 영어는 `Line {n}`(13.3절의 꼴, 전에는 `Ln {n}`), 한국어는 `{n}줄` 그대로. 머리와 파일 행의 일치한 줄의 수는 한국어 `줄 {n}개`(전에는 `{n}줄`: 줄 번호와 같은 꼴이었다), 영어 `Lines: {n}` 그대로. 머리 아래의 `찾지 않은 테스트 파일 {n}개: 상한을 넘음`의 영어는 `Test files not searched: {n}, past the limit`(전에는 `{n} test files not searched…`, 1에서 복수). 빈 상태의 안내는 해요체 `찾은 것 없음 · 칸에 적고 Enter를 누르거나, 편집기의 이름에서 쓰는 곳을 찾으세요`.
- **고른 행.** 트리의 고름(`TreeEvent::Selected`)은 지금처럼 아무것도 열지 않고 보기의 관찰자에게 알린다(`cx.notify`): 포커스가 탐색에 있는 동안 고른 행이 직행 시작의 범위라서, 조립이 실행 패널 머리의 판단을 다시 짓는다(`hbstudio.md`의 「꾸러미 UXR-FIN2」).
- 시험: `hbs_cli`의 `tests/language_sources/grammar.rs`(수 앞의 명사, `1 test files`를 이제 잡는다), 조립의 `tests/uxr_fin2`.

## 꾸러미 UXR-W3K: 행의 판단은 값이다 (UXR-FIN2의 요청 3)

- **재진입 패닉.** 앞의 `StartJudge`(조립의 클로저)와 `set_start_judge`는 없다. 탐색은 그릴 때(프레임마다)와 행의 동작·메뉴를 쓸 때 그 클로저를 불렀고, 그 클로저는 실행 패널(`RunPanel::start_reason`)과 작업공간 문맥을 읽었다. 그 모델이 고쳐지는 동안 탐색이 그려지면 UXR-FIN2가 실행 패널 머리에서 고친 것과 같은 「cannot read … while it is already being updated」 패닉이 난다.
- **값.** 행의 직행 시작이 꺼진 까닭은 조립이 준 값 `StartReason`(`Option<[SharedString; 2]>`, 영어와 한국어)이다. 조립이 그 판단이 읽는 것이 바뀔 때마다 그리기 밖에서 `set_start_reason(reason, cx)`로 다시 준다(`hbstudio.md`의 「꾸러미 UXR-W3K」). 같은 값이면 아무것도 바뀌지 않는다. 탐색은 그릴 때도, 행의 단추·메뉴를 쓸 때도 아무에게 묻지 않는다. 조립은 시작하기 전에 다시 판단한다(지금 그대로).
- `menu_labels(&self, id)`는 읽기다(전에는 판단을 다시 묻느라 `&mut self`와 `cx`를 받았다).
- 시험: 조립의 `tests/uxr_w3k`(실행 패널과 작업공간 문맥이 고쳐지는 동안 연 창에서 탐색이 그려지고, DUT 프로필을 고르면 행의 메뉴가 다음 판단을 말한다).
