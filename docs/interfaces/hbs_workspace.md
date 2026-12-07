# 접점 45와 27: 작업공간 서비스 (`hbs_workspace`)

계약 45(문서 부분)와 계약 27(작업공간 서비스 전체)의 설명 문서다. 1절부터 10절까지가 계약 45이고, 계약 27은 끝의 "계약 27 행 a 추가" 절부터다(행 a2는 27.14절부터, 행 b는 27.28절부터). 구현, fixture, 시험은 `crates/hbs_workspace/`에 있다.

- 크레이트: `hbs_workspace`. 모델 계층이다: gpui를 쓰되 그리지 않는다. 일반 의존은 `gpui`(`gpui_platform` 없이), `hbs_text`, 그리고 계약 27 행 a부터 `hbs_files`, `hbs_schema`, `serde`(기능 `derive`), `serde_json`(27.1), 행 a2부터 `hbs_script`(27.14), 행 b부터 `hbs_catalog`, `hbs_bench`, `hbs_plan`이다(27.28). 시험에서만 `gpui`의 `test-support`, `hbs_text`의 `fixtures`, `hbs_testkit`, 그리고 행 b부터 순수 크레이트와 `hbs_files`의 `fixtures`를 쓴다. 새 외부 크레이트는 없다. `windows` 크레이트는 쓰지 않는다(아는 폴더의 호출은 `hbs_files`의 것이다, S2-CG 계획 OD-43).
- 하는 일: 문서 파일을 열고, `hbs_text::TextBuffer`로 고치고 되돌리고 다시 하고, 저장하고, 닫는다. 문서마다 불변 스냅샷을 주고 바뀐 것을 사건으로 알린다. 파일은 gpui의 배경 실행기에서 읽고 공통 저장 함수로 쓰며, 결과는 전경에서 적용한다. 계약 27이 더하는 것: 새 문서, 덮어쓰기, 다시 읽기, 연 폴더와 그 훑기, 작업공간 상태(DUT 프로필, 벤치, 대상), 공유 선택과 이동, 설정, 시작 사이에 남기는 UI 상태, 그리고 뒤의 행에서 레지스트리 공급과 분석.
- 하지 않는 일: 언어를 해석하지 않는다(해석은 순수 크레이트가 하고 이 크레이트는 배경 실행기에서 부른다, 계약 27 행 b). 묻지 않는다(닫기 확인은 셸과 등록한 쪽의 일이다). 파일을 지켜보지 않고 스스로 다시 읽지 않는다. `hbs_ui`와 `hbs_shell`에 의존하지 않는다.
- 상태: 계약 45는 꾸러미 S1-G3이 본문을 채웠고 main에 병합되었다. 2절의 표면은 모두 동작한다. 구현의 자리와 시험은 9절에 있다. 계약 27은 세 행으로 들어온다(꾸러미 S2-CGb1 = 행 a, S2-CGb2 = 행 a2, S2-CGb3 = 행 b). 행 a의 표면은 27.2절에, 행 a2의 것은 27.15절에 있다. 행 a의 본문은 꾸러미 S2-G3이 썼고(27.11절), 행 a2의 본문은 꾸러미 S2-G3b가 썼다(27.25절). S2-G3b는 계약 변경으로 앱 자리, 앱 폴더 만들기, 설정 쓰기의 둘째 원인을 더했다(27.27절). 행 b의 표면은 27.29절에 있다. 그 두 서비스(레지스트리 공급, 분석)의 본문은 꾸러미 S2-G8(레지스트리 공급, 분석의 텍스트 층과 키와 일정, 빠른 수정, 프로필 없는 완성, 27.39절)과 S2-G11(레지스트리 층과 벤치 층, 파생 계획, 문서 옆의 파일)이 쓴다(27.37절). S2-G8 뒤에 남은 단계 표지 `LayerReason::NotInThisStage`는 S2-G11이 지웠고(27.40), 3단계의 분석과 실행 입력은 27.43~27.46절에서 S3-GW1·S3-GW2가 구현했다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 문서, 판, 파일 IO는 이 크레이트의 몫이다 | 설계 11장 |
| 모델 서비스는 gpui entity이고 불변 `Arc` 스냅샷과 사건을 낸다. 스냅샷은 싸게 복제된다 | `quality-rules.md` RS-1, 설계 11장 |
| IO는 배경 실행기에서, 상태 변경은 전경에서만 한다. 글 편집은 전경에서 동기로 하고 그 비용은 여는 크기 한도가 묶는다 | `quality-rules.md` PF-3, `architecture/overview.md` 5절 |
| 바이트가 원천이고 그대로다. UTF-8이 아니면 명시적 오류다 | `architecture/overview.md` I1, `spec/ux.md` 4.7절 |
| 열기가 실패하는 경우는 셋이다: 읽지 못함, UTF-8이 아님, 한도를 넘음. 구문의 문제는 열기 실패가 아니다. 한도는 2 MiB이고 코드 상수다. 계약 27 행 a2가 넷째를 더했다: 64 KiB보다 긴 줄(27.18) | `quality-rules.md` ER-6, `spec/ux.md` 4.7절, 결정 GD-15, [ADR 0029](../adr/0029-line-length-limit.md)(GD-21) |
| 저장은 바이트 그대로 쓴다. 실패한 저장은 대상의 바이트와 저장 안 됨을 남기고 만든 임시 파일을 지운다. 실패한 걸음의 원인이 보인다. 지우기마저 실패한 경우는 3.7절 5번 | `quality-rules.md` ER-7, `spec/ux.md` 4.7절, 결정 11절 1번 |
| 디스크에서 바뀐 파일은 덮어쓰지 않는다. 없어진 파일은 새로 쓴다. 저장한 파일의 속성과 권한은 새 파일의 것이다 | 결정 GD-14(a와 c), `spec/ux.md` 4.7절 |
| `저장 안 됨`은 바이트를 견준 것이다. 되돌려서 저장된 글에 돌아오면 풀린다 | 결정 GD-13, `spec/ux.md` 3절, 설계 10장 |
| 숨은 자동 저장은 없다 | `architecture/overview.md` I9, `spec/ux.md` 4절 |
| 원문 편집, 폼 편집, 제안의 수락은 같은 문서와 같은 이력을 쓴다 | 요구 EDT-2, `spec/ux.md` 4절 |
| 이어진 입력을 한 걸음으로 묶는다. 되돌리기, 다시 하기, 저장의 시작이 묶음을 끊는다 | 결정 GD-11, `spec/ux.md` 4.2절, `hbs_text.md` 4.7절 |
| 저장됨은 검사가 아니다 | `quality-rules.md` ER-8 |
| 한글과 공백이 든 경로가 열기와 저장에서 동작한다 | `quality-rules.md` WU-4 |
| 다른 프로그램이 잠근 파일은 원인이 보이는 오류다 | `quality-rules.md` WU-10 |
| 문서 fixture의 목록과 그 바이트 성질의 시험 | `quality-rules.md` TS-3, TS-8 |
| 표면, 동작, fixture, 시험 틀 | G 차선 계약 계획(꾸러미 S1-CG의 `plan.md`) 3.7절, 4.1절, 4.3절과 그 결정(`decisions.md` 1절, 4절 5번, 8절, 11절) |
| 수용 기준 ACC-1.7의 문서 부분: 창 없는 열기, 편집, 되돌리기, 저장의 바이트 시험 | 설계 12장, `spec/requirements.md` |

GD-n은 그 계획의 열린 결정 번호다. 주도 세션이 모두 권고대로 받아들였다(그 `decisions.md` 1절). 계획의 글자가 정하지 않아 이 문서가 정한 것은 10절에 모았다.

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Revision`, `ByteRange`, `Patch`, `TextDocument`, `EditError`는 `hbs_text`의 것이다.

```rust
pub struct DocumentId(u64);                                    // + Copy, Hash. 공개 생성자 없음
pub struct OpenRequest(u64);                                   // + Copy, Hash. 공개 생성자 없음
pub const DOCUMENT_MAX_BYTES: u64 = 2 * 1024 * 1024;
pub const LINE_MAX_BYTES: u64 = 64 * 1024;                     // 계약 27 행 a2(27.18)

pub struct IoFailure { pub kind: std::io::ErrorKind, pub os_code: Option<i32>, pub message: String }
#[non_exhaustive] pub enum OpenError { NotAbsolute, Io(IoFailure), InvalidUtf8 { valid_up_to: usize, error_len: Option<usize> },
    TooLarge { bytes: u64, limit: u64 },
    LineTooLong { line: usize, bytes: u64, limit: u64 }, Buffer(EditError) }   // 둘은 계약 27 행 a2(27.18, 27.19)
#[non_exhaustive] pub enum EditFailure { UnknownDocument, StaleBase { base: Revision, current: Revision }, Text(EditError),
    NothingToUndo, NothingToRedo }
pub enum SaveStep { Compare, WriteTemporary, Replace }         // + Copy
#[non_exhaustive] pub enum SaveError { UnknownDocument, InProgress, ChangedOnDisk { disk: DiskVersion },
    Io { step: SaveStep, failure: IoFailure, leftover: Option<Leftover> } }   // 계약 27이 넓혔다(27.2)
#[non_exhaustive] pub enum CloseError { UnknownDocument, Saving }

pub enum EditMerge { NewStep, WithPrevious }                   // + Copy
pub enum ChangeCause { Edit, Undo, Redo, Reload }              // + Copy. Reload는 계약 27
pub struct ChangeSpan { pub old: ByteRange, pub new: ByteRange }                                        // + Copy
pub struct DocumentChange { pub before: Revision, pub after: Revision, pub cause: ChangeCause, pub span: ChangeSpan }   // + Copy

pub struct DocumentSnapshot {                                  // + Send, Sync
    pub id: DocumentId,
    pub path: Arc<Path>,
    pub text: Arc<TextDocument>,
    pub revision: Revision,
    pub dirty: bool,
    pub can_undo: bool, pub can_redo: bool,
    pub last_change: Option<DocumentChange>,
    pub saving: Option<Revision>,
    pub save_error: Option<SaveError>,
}
pub enum DocumentEvent {
    Opened { request: OpenRequest, id: DocumentId },
    OpenFailed { request: OpenRequest, path: Arc<Path>, error: OpenError },
    Changed { id: DocumentId, snapshot: Arc<DocumentSnapshot> },
    Saved { id: DocumentId, revision: Revision },
    SaveFailed { id: DocumentId, revision: Revision, error: SaveError },
    Closed { id: DocumentId },
    // 계약 27(27.3): Created { request, id }, CreateFailed { request, path, failure }, ReloadFailed { id, error }
}
pub struct Documents { /* 비공개 */ }                          // 파생 trait 없음
impl EventEmitter<DocumentEvent> for Documents {}
impl Documents {
    pub fn new(cx: &mut Context<Self>) -> Self;
    pub fn ids(&self) -> Vec<DocumentId>;
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentSnapshot>>;
    pub fn open(&mut self, path: &Path, cx: &mut Context<Self>) -> Result<OpenRequest, OpenError>;
    pub fn edit(&mut self, id: DocumentId, base: Revision, patches: &[Patch], merge: EditMerge, cx: &mut Context<Self>) -> Result<Arc<DocumentSnapshot>, EditFailure>;
    pub fn undo(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<Arc<DocumentSnapshot>, EditFailure>;
    pub fn redo(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<Arc<DocumentSnapshot>, EditFailure>;
    pub fn save(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<Revision, SaveError>;
    pub fn close(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<(), CloseError>;
    // 계약 27(27.3): create, save_with, reload, writes_running. 행 a2(27.17): move_lines
}
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `DocumentId` | `Documents` 하나 안의 열린 문서 하나 | 서비스가 고른다. 한 `Documents`에서 다시 쓰이지 않는다(닫은 뒤에도). 같음과 해시만 있고 순서가 없다 |
| `OpenRequest` | `open` 한 번의 번호 | 한 `Documents`에서 다시 쓰이지 않는다. 같음과 해시만 있다 |
| `DOCUMENT_MAX_BYTES` | 여는 파일의 가장 큰 크기(바이트) | 2 MiB = 2 097 152. 설정이 아니다 |
| `IoFailure` | 실패한 파일 조작에 대해 시스템이 말한 것 | `kind`는 `std::io::Error::kind()`, `os_code`는 `raw_os_error()`, `message`는 그 오류의 글이다. 글은 계약이 아니다. 화면의 원인(`document_words::system_text_in`)은 `os_code`가 있을 때만 운영체제의 표지 뒤의 그 글이고, 없으면 `시스템의 글 없음`이다(판정 J85, 끝의 「꾸러미 BB3-FIX-TAIL」) |
| `OpenError` | 열지 못한 까닭 | 3.1절 |
| `EditFailure` | 편집, 되돌리기, 다시 하기가 아무것도 바꾸지 않은 까닭 | 3.3절, 3.4절 |
| `SaveStep` | 저장이 실패한 걸음 | 3.7절 |
| `SaveError` | 저장이 시작하지 않았거나 대상에 아무것도 쓰지 않은 까닭 | 3.7절 |
| `CloseError` | 닫지 못한 까닭 | 3.8절 |
| `EditMerge` | 편집이 새 이력 걸음인지 가장 새 걸음에 합치는지 | 3.3절 |
| `ChangeCause` | 변경을 낸 것 | 편집, 되돌리기, 다시 하기 |
| `ChangeSpan` | 옛 글을 새 글로 바꾸는 바꾸기 하나 | 3.5절. `old.start == new.start` |
| `DocumentChange` | 판 하나를 낸 변경 | `after`는 그 판이고 `before`는 그 앞 판이다 |
| `DocumentSnapshot` | 판 하나의 문서 | 불변. 3.10절 |
| `DocumentEvent` | 서비스가 알리는 것 | 3.11절 |
| `Documents` | 한 작업공간의 열린 문서들 | gpui entity. 상태는 전경에서만 바뀐다 |

오류 열거에는 `Display`가 없고 그래서 `std::error::Error`도 없다. 사용자가 보는 글은 그것을 보이는 층(2단계의 조립과 원문 뷰)이 가진다. `#[non_exhaustive]`인 열거는 뒤의 계약이 갈래를 더할 수 있다.

계약 45의 공개 표면은 위의 것이 전부이고 모두 동작한다. 계약 27이 더한 것은 27.2절에 있다. 크레이트 안쪽에는 fixture가 부르는 `DocumentId::from_raw`(7절)와 서비스가 쓰는 `OpenRequest::from_raw`가 있다. 둘 다 공개 표면이 아니다.

## 3. 보장

### 3.1 열기

1. 상대 경로는 호출이 바로 `Err(OpenError::NotAbsolute)`로 답한다. 요청은 생기지 않고 사건도 없다.
2. 절대 경로면 호출은 `Ok(요청 번호)`다. 파일은 배경 실행기에서 읽고 해석한다. 그 뒤 전경에서 그 번호의 `Opened`와 `OpenFailed` 가운데 꼭 하나가 뒤따른다.
3. 실행기가 돌기 전에는 열기의 어떤 것도 관찰되지 않는다: 사건도, `ids()`의 새 id도, 스냅샷도 없다.
4. 바이트는 바뀌지 않은 채 `TextDocument`가 된다(`hbs_text.md` 4.1절). BOM, 줄바꿈의 종류, 끝 줄바꿈의 유무, 공백을 고치지 않는다.
5. 내용 때문인 오류는 UTF-8이 아닌 것 하나다: `InvalidUtf8 { valid_up_to, error_len }`. 두 필드는 `hbs_text::TextError::InvalidUtf8`의 것, 곧 `std::str::Utf8Error`의 `valid_up_to()`와 `error_len()`이다.
6. 읽지 못한 파일은 `Io(IoFailure)`다: 없는 파일, 폴더, 다른 프로그램이 잠근 파일, 권한이 없는 파일. 원인은 `kind`와 `os_code`에 있다(WU-10).
7. `DOCUMENT_MAX_BYTES`보다 큰 파일은 `TooLarge { bytes: 파일의 크기, limit: DOCUMENT_MAX_BYTES }`이고 열지 않는다. 크기가 한도와 같은 파일은 연다.
   - 한 파일에 열기 오류가 둘 있으면(한도를 넘고 UTF-8도 아님) 크기를 먼저 보므로 `TooLarge`다(결정 11절 2번). 한도를 넘는 파일은 한 바이트도 해석하지 않는다(ER-6).
   - 크기를 본 뒤의 읽기는 한도보다 한 바이트 더까지만 읽는다. 그래서 크기를 본 뒤에 자란 파일도 `TooLarge`이고 통째로 읽히지 않는다. 그때 `bytes`는 읽은 뒤에 본 파일의 크기와 읽은 바이트 수 가운데 큰 값이다(꾸러미 S1-C 결정 18절, S1-G3의 설계 결정 2).
8. 구문의 문제는 열기 오류가 아니다. 이 크레이트는 언어를 해석하지 않는다. 줄 길이의 한도(`LINE_MAX_BYTES`, `LineTooLong`)는 계약 27 행 a2가 더한 열기 규칙이다(27.18).
9. 새로 연 문서의 첫 스냅샷: 판은 새 `TextBuffer`의 판, `dirty`는 거짓, 되돌리기와 다시 하기가 없고, `last_change`, `saving`, `save_error`는 `None`이다. `path`는 준 경로 그대로다.
10. 한글과 공백이 든 경로에서 동작한다(WU-4).

### 3.2 한 파일에 한 문서

1. 파일 시스템이 같은 경로로 푸는 두 경로는 한 `DocumentId`다. 이미 열린 파일의 요청은 그 id로 `Opened`를 답하고 파일을 다시 읽지 않는다. 그 문서의 스냅샷은 바뀌지 않는다.
2. 견주는 값은 `std::fs::canonicalize`의 결과다. 배경에서 읽는 동안 부른다. 다른 대소문자와 다른 철자(`.`과 `..` 조각)가 여기에 들고 둘 다 시험한다. 이 PC에서 확인한 것은 8.2절에 있다.
3. 하드 링크 둘은 정규 경로가 둘이라 1단계에서는 두 문서다. 둘을 가리려면 Win32의 파일 정체가 필요하고 그것은 `windows` 크레이트와 함께 계약 27이 가져온다. 링크를 만들려면 시험이 가지지 못할 수 있는 권한이 필요해서 1단계에서는 시험하지 않는다.
4. 스냅샷의 `path`는 그 문서를 처음 연 요청의 경로 그대로다. 정규 경로가 아니고, 뒤의 요청의 철자로 바뀌지 않는다.

### 3.3 편집

1. `edit(id, base, patches, merge)`는 패치를 `TextBuffer::apply`처럼 적용한다(`hbs_text.md` 4.2절): 범위는 모두 호출 앞의 스냅샷을 가리키고, 한 호출의 패치 전부가 한 변경이고 이력의 한 걸음이다(합치기는 5번).
2. `base`는 지금 판이어야 한다. 아니면 `StaleBase { base, current }`다. 낡은 글에 맞춘 패치가 틀린 편집이 되지 않고 오류가 된다.
3. 없는 id는 `UnknownDocument`, 버퍼가 거부한 패치는 `Text(EditError)`다(`InvalidRange`, `Overlap`, `Exhausted`). 오류를 돌려준 호출은 아무것도 바꾸지 않는다: 스냅샷, 판, 이력, 합치기의 조건이 그대로이고 사건이 없다.
4. 바이트를 하나도 바꾸지 않는 호출(빈 목록, 같은 글로 바꾸기)은 지금 스냅샷을 그대로 돌려주고 사건을 내지 않는다(`hbs_text.md` 4.2절 5번). 판과 이력이 그대로다.
5. `WithPrevious`는 가장 새 이력 걸음이 이 문서의 편집이고 그 뒤에 되돌리기, 다시 하기, 저장의 시작이 없었을 때 그 걸음에 합친다(`TextBuffer::apply_merged`, `hbs_text.md` 4.7절). 그 밖에는 새 걸음이다. `NewStep`은 언제나 새 걸음이다(GD-11). 무엇을 합칠지는 부르는 쪽이 정한다(5절).
6. 모든 종류의 편집(원문, 폼, 받아들인 제안)이 이 함수 하나를 쓴다. 그래서 이력은 하나다(EDT-2).
7. 바이트를 바꾼 호출은 그 변경이 낸 스냅샷을 돌려주고 `Changed`를 한 번 낸다(3.5절). 돌려준 스냅샷과 사건의 스냅샷은 같다.

### 3.4 되돌리기와 다시 하기

1. `undo`와 `redo`는 이력의 한 걸음을 간다(`hbs_text.md` 4.4절). 판은 새 값이다. 되돌려서 예전 바이트로 돌아와도 그렇다.
2. 갈 걸음이 없으면 `NothingToUndo`, `NothingToRedo`이고 아무것도 바뀌지 않으며 사건이 없다. 없는 id는 `UnknownDocument`다.
3. 걸음을 옮긴 호출은 새 스냅샷을 돌려주고 `Changed`를 한 번 낸다.
4. 걸음의 수와 바이트에는 `hbs_text`의 상한(`HISTORY_LIMIT`, `HISTORY_BYTES`)이 있다. 버린 걸음은 되돌릴 수 없다.

### 3.5 바뀐 것의 알림

1. 글이 바뀔 때마다 `Changed { id, snapshot }`이 한 번 나온다. `snapshot`은 그 변경이 낸 스냅샷이고, `snapshot.last_change`가 무엇이 바뀌었는지 말한다: `before`(앞 판), `after`(= `snapshot.revision`), `cause`, `span`.
2. `span`은 옛 글을 새 글로 바꾸는 바꾸기 하나다: `old.start` 앞과 `old.end` 뒤의 바이트는 그대로이고, 옛 글의 `old`가 새 글의 `new`가 되었다. `old.start == new.start`다.
3. 편집에서는 가장 앞 패치의 시작부터 가장 뒤 패치의 끝까지다: `old = 처음 시작..마지막 끝`, `new = 처음 시작..(마지막 끝 + 넣은 바이트 수 − 지운 바이트 수)`. 그 사이에 바뀌지 않은 바이트가 있어도 그렇다.
4. 되돌리기와 다시 하기에서는 가장 작은 바꾸기다. 두 글을 앞에서부터 견주어 같은 바이트의 수 `p`를 세고, 남은 것 안에서(`min(옛 길이, 새 길이) − p` 바이트까지) 뒤에서부터 같은 바이트의 수 `s`를 센다. 두 자름은 스칼라 경계로 물러난다. `old = p..옛 길이 − s`, `new = p..새 길이 − s`다.
   - 그래서 다시 하기의 `span`은 그 앞 되돌리기의 `span`에서 `old`와 `new`를 맞바꾼 것이다.
   - 그래서 되돌리기의 `span`은 편집의 `span`을 뒤집은 것과 다를 수 있다. 예: CRLF 줄 하나를 줄의 시작에 넣은 편집을 되돌리면, 앞에서 센 같은 바이트가 그 줄 머리의 공백까지 가므로 `span`이 그만큼 뒤에서 시작한다(`fixtures::edit_cases()`의 `crlf_bom_line_inserted`).
5. 글이 바뀌지 않은 호출(바이트가 같은 편집, 오류)에는 `Changed`가 없다.
6. 저장의 시작과 끝은 글을 바꾸지 않으므로 `Changed`를 내지 않는다. 판도 그대로다. 그때 바뀌는 것은 스냅샷의 `dirty`, `saving`, `save_error`이고, 저장의 끝은 `Saved`나 `SaveFailed`로 알린다(3.7절).

### 3.6 저장 안 됨 (`dirty`)

1. `dirty`는 지금 바이트가 이 서비스가 그 파일에서 마지막으로 읽었거나 그 파일에 마지막으로 쓴 바이트와 다를 때, 그때만 참이다(GD-13, `ux.md` 3절).
2. 되돌려서 저장된 글에 돌아오면 거짓이 된다. 판은 다르지만 바이트가 같기 때문이다.
3. 판을 견주지 않는다. 판은 되돌리기에서도 커지기 때문이다. 그래서 스냅샷에 "저장된 판" 필드가 없다.
4. 탭의 표시와 상태 표시줄의 낱말 `저장 안 됨`은 이 값에서 온다(2단계의 조립).

### 3.7 저장

1. `save(id)`는 쓰는 판을 돌려준다. 그 뒤 전경에서 그 판의 `Saved { id, revision }`와 `SaveFailed { id, revision, error }` 가운데 꼭 하나가 뒤따른다.
2. 시작할 때 `saving`이 그 판이 되고 `save_error`는 비워진다. 시작은 사건을 내지 않는다(호출의 답이 알린다).
3. 쓰는 바이트는 그 판의 `text.as_bytes()` 그대로다. 끝 줄바꿈을 더하지 않고, 줄 끝의 공백을 지우지 않고, 줄바꿈의 종류와 BOM을 바꾸지 않는다(`ux.md` 4.7절. Zed의 기본과 다르다, 참고서 §8.11).
4. 걸음은 셋이고 배경 실행기에서 돈다.
   1. 비교(`SaveStep::Compare`): 파일이 있고 그 바이트가 이 서비스가 마지막으로 읽었거나 쓴 바이트가 아니면 `ChangedOnDisk { disk }`이고 아무것도 쓰지 않는다(GD-14). `disk`는 그때 찾은 파일 전체의 판이다(계약 27, 27.3절). 파일이 없으면 새로 쓴다. 파일을 읽지 못하면 이 걸음의 `Io`다.
   2. 임시 파일(`SaveStep::WriteTemporary`): 대상과 같은 폴더에 새 파일을 배타적으로 만들고, 바이트를 쓰고, flush한다. 이름은 `.hbs-save-<프로세스 번호>-<앱 안의 번호>.tmp`다. 번호는 이 크레이트의 세 쓰기(문서 저장, 설정 쓰기, UI 상태 쓰기)가 한 차례로 받는다(27.42의 1). 그래서 남은 임시 파일을 알아볼 수 있다.
   3. 바꾸기(`SaveStep::Replace`): 그 파일이 대상을 바꾼다.
5. 실패하면: 임시 파일을 만들었으면 지운다. 대상의 바이트는 그대로다. 문서는 저장 안 됨으로 남고, `save_error`가 원인과 그 걸음을 가지며, `saving`은 비워진다(ER-7). `SaveFailed`의 `error`도 같은 값이다.
   - 오류는 실패한 걸음의 것이다. 임시 파일을 지우는 것마저 실패하면 그 임시 파일이 남고, 오류의 `leftover`가 그 파일의 경로와 둘째 원인을 갖는다(계약 27, S2-CG 계획 OD-14). 임시 파일을 지웠거나 만든 적이 없으면 `leftover`는 `None`이다. 1단계의 표면에는 둘째 원인이 없었다(결정 11절 1번). 남은 파일은 위의 이름으로도 알아본다.
6. 성공하면: 쓴 바이트가 "마지막으로 쓴 바이트"가 되고, `saving`이 비워진다. `dirty`는 지금 바이트와 쓴 바이트를 견준 값이다.
7. 쓰는 동안에도 편집, 되돌리기, 다시 하기를 받는다. 저장이 끝나면 쓴 것만 기록하므로, 그 사이에 고친 문서는 저장 안 됨으로 남는다. 늦게 온 저장 결과가 새 편집을 지우지 않는다.
8. 쓰는 동안의 두 번째 `save`는 `InProgress`다. 없는 id는 `UnknownDocument`다.
9. 저장의 시작은 되돌리기 묶음을 끊는다(3.3절 5번).
10. 저장한 파일의 속성과 접근 권한은 1단계에서 새 파일의 것이다(GD-14 c).

### 3.8 닫기

1. `close(id)`는 문서를 없애고 `Closed { id }`를 낸다. 묻지 않고 저장하지 않는다. 저장하지 않은 편집은 없어진다.
2. 쓰는 동안에는 `Saving`이고 아무것도 바뀌지 않는다. 부른 쪽은 쓰기가 끝난 뒤(`Saved`나 `SaveFailed` 뒤) 닫는다.
3. 닫은 뒤 그 id는 `ids()`에 없고 `snapshot(id)`는 `None`이다. 그 id는 다시 쓰이지 않으므로 같은 파일을 다시 열면 새 id다.
4. 없는 id는 `UnknownDocument`다.

### 3.9 숨은 저장 없음

파일을 쓰는 것은 `save`뿐이다(I9). 열기는 파일을 읽기만 한다. 서비스는 파일을 지켜보지 않고 다시 읽지 않는다.

### 3.10 스냅샷

1. 스냅샷은 불변이다. `snapshot(id)`는 문서가 바뀌기 전까지 같은 `Arc`를 돌려준다(RS-1). 바뀜은 글의 변경, 저장의 시작과 끝이다.
2. 복제는 `Arc` 하나다. 글은 `hbs_text`의 스냅샷(`Arc<TextDocument>`)을 나눠 쓰고 복사하지 않는다.
3. `DocumentSnapshot`은 `Send + Sync`다. 2단계의 원문 뷰는 찾기를 위해 스냅샷을 배경 실행기로 넘길 수 있다.
4. 상태는 전경에서만 바뀐다. 사건도 전경에서 나온다.

### 3.11 사건의 순서

1. 문서마다: `Opened`가 처음이고, `Closed`가 마지막이고, `Changed`는 판 순서로 온다.
2. 요청마다 `Opened`나 `OpenFailed`가 꼭 하나다. 저장마다 `Saved`나 `SaveFailed`가 꼭 하나다.
3. `ids()`는 문서가 열린 순서(그 문서의 첫 `Opened`가 나온 순서)다.
4. 서비스는 바뀐 것을 사건으로만 알리고 `cx.notify()`를 부르지 않는다(결정 11절 3번). 저장의 시작은 호출의 답이 알린다(3.7절 2번). 계약 27이 이것을 이 크레이트의 모든 서비스의 규칙으로 정했다: `cx.observe`는 쓰지 않고 사건을 구독한다(S2-CG 계획 OD-15, 27.9절).

### 3.12 전경의 비용

1. 1단계에서 편집 한 번의 비용은 바뀐 양이 아니라 문서의 크기에 비례한다. 계약 13이 변경마다 새 스냅샷(글과 줄 표)을 만들기 때문이다.
2. 서비스는 변경마다 저장 안 됨을 위한 비교 하나를 더한다: 먼저 스냅샷이 저장된 그것인지, 다음에 길이, 길이가 같을 때만 바이트. 되돌리기와 다시 하기에는 `span`을 위한 양끝의 비교를 더한다.
3. `DOCUMENT_MAX_BYTES`가 이 모두를 묶는다. 2단계의 측정 예(꾸러미 S2-GM)는 한도와 같은 크기의 문서를 예 안에서 지어 R2를 잰다. 이 크레이트의 fixture를 쓰지 않는다. 그 측정으로 한도는 그대로이고, 아주 긴 줄 하나가 R2를 깨므로 줄 길이의 한도가 생겼다(GD-15, GD-21, [ADR 0029](../adr/0029-line-length-limit.md), 27.18). 그 뒤로 예의 셋째 문서는 한도 크기에 길이가 정확히 `LINE_MAX_BYTES`인 줄 하나가 든 문서다: 편집기가 여는 가장 나쁜 경우다(꾸러미 S2-G3b, 결정 22절).
4. 파일 IO는 전경에서 하지 않는다(PF-3).

## 4. 호출자가 가정하면 안 되는 것

- `revision`이 내용의 해시다. 두 문서의 같은 판에 뜻이 있다. 판이 다르면 내용이 다르다. 내용이 같은지는 `text.as_bytes()`로 본다.
- `dirty == false`이면 디스크의 파일이 아직 이 바이트다. 다른 프로그램이 고쳤을 수 있다.
- `Saved`가 검사를 뜻한다(ER-8: 저장됨은 검사가 아니다). `Saved` 뒤에 문서가 깨끗하다.
- 받은 스냅샷이 뒤의 사건 뒤에도 지금 것이다.
- `path`가 정규 경로다. 뒤에 같은 파일을 연 요청의 철자다.
- 하드 링크 둘이 한 문서다.
- 저장이 파일의 속성과 접근 권한을 지킨다.
- `Documents`가 파일 종류, 프로젝트 폴더, 선택을 안다. 그것은 계약 27의 다른 서비스(`Project`, `Navigator`)의 일이다.
- 편집이 큰 문서에서도 싸다.
- `DocumentId`와 `OpenRequest`가 다른 `Documents`에서 뜻이 있다. 그 값에 순서가 있다.
- `Opened`가 새 문서를 뜻한다. 이미 연 파일이면 있는 문서의 id다.
- 여러 열기가 함께 돌 때 `ids()`의 순서가 `open`을 부른 순서다.
- 서비스가 `cx.notify()`로 알린다. `cx.observe`만으로 바뀜을 볼 수 있다(3.11절 4번).
- 실패한 저장이 임시 파일을 남기지 않는다. 지우기마저 실패하면 남고, 그 파일과 원인은 오류의 `leftover`에 있다(3.7절 5번).
- `IoFailure::message`의 글이 판마다 같다. 거기서 뜻을 읽어도 된다.
- 오류 열거의 갈래가 지금의 것뿐이다(`#[non_exhaustive]`).
- `Debug` 출력의 모양.

## 5. 호출자의 의무

1. `open`에는 절대 경로를 준다.
2. `edit`의 `base`는 패치를 계산한 스냅샷의 판이고, 패치의 범위는 그 스냅샷의 바이트를 가리킨다.
3. 무엇을 합칠지는 부르는 쪽이 정한다. 이어지는 입력(문서 편집기의 `EditRequest::continues`, `hbs_ui.md` 46.7)만 `WithPrevious`로 준다.
4. 사건은 문서마다 순서대로 받는다. 사건이 나르는 스냅샷은 그 판의 것이다. 지금 것은 `snapshot(id)`로 본다.
5. 닫기 전에 묻는 것은 부르는 쪽의 일이다(셸의 닫기 확인, `hbs_shell.md` 46.7, `ux.md` 2.1.1절).
6. 저장한 뒤 닫으려면 `Saved`가 온 뒤 `snapshot(id).dirty`를 보고, 거짓이면 닫는다. 참이면(쓰는 사이에 다시 고쳤으면) 다시 묻는다. `SaveFailed` 뒤에는 닫지 않는다(ER-7).
7. `Saving`을 받으면 쓰기가 끝난 뒤 닫는다. 탭이 닫힌 문서는 쓰기가 아직 돌고 있어도 그것이 끝난 뒤 닫는다(2단계의 조립).
8. `OpenFailed`의 원인과 `save_error`를 사용자에게 보인다(ER-7, WU-10). 보이는 글은 그것을 보이는 층이 정한다.
9. 서비스는 전경에서 부른다. 서비스의 update 안에서 같은 서비스를 다시 읽거나 update하지 않는다(gpui가 panic한다).

## 6. 이 단계에 없는 것과 그것을 넓히는 계약

| 없는 것 | 어디서 오나 | 계약 27에서(S2-CG 계획 13절) |
|---|---|---|
| 파생한 스크립트, 계획, 검사. 레지스트리 공급 | 계약 27(작업공간 서비스 전체, 이 문서를 넓힌다) | 행 b: `Registries`, `Analysis`(27.29~27.34). 본문은 물결 꾸러미 S2-G8, S2-G11 |
| 선택과 "위치로 이동" | 계약 27 | 행 a: `Navigator`(27.6) |
| 작업공간 상태(DUT 프로필, 벤치, 대상)와 설정 | 계약 27 | 행 a: `WorkspaceContext`(27.5), 설정 읽기(27.7). 설정 쓰기는 행 a2(27.20) |
| 프로젝트 폴더 훑기 | 계약 27 | 행 a: `Project`(27.4). 파일 종류와 테스트 색인은 행 a2(27.16) |
| 이름 없는 새 문서, 다른 이름으로 저장 | 계약 27 | 행 a: 경로를 먼저 고르는 새 문서(`create`, 27.3). 이름 없는 문서와 다른 이름으로 저장은 없다(OD-12) |
| 다시 읽기, "그래도 덮어쓰기", 파일 감시 | 계약 27(`ux.md` 4.7절: 화면이 필요하다) | 행 a: `reload`, 본 판만 덮어쓰는 `save_with`(27.3). 파일 감시는 없다 |
| 하드 링크를 한 문서로 보기(Win32의 파일 정체) | 계약 27, `windows` 크레이트와 함께 | 2단계에도 없다(OD-28) |
| 저장에서 파일의 속성과 권한을 지키기(Win32의 바꾸기 호출) | 사용자 파일이 그것을 필요로 할 때, 계약 27(GD-14 d) | 2단계에도 없다(OD-28) |
| 임시 파일을 지우지 못한 둘째 원인을 `SaveError`에 싣기 | 계약 27이 정한다(결정 11절 1번) | 행 a: `leftover`(3.7절 5번, 27.3) |
| 뷰가 `cx.observe`로 서비스를 지켜보기 | 계약 27이 정한다(결정 11절 3번) | 정했다: 사건만이다(OD-15, 27.9) |
| 오류의 사용자 글 | 그것을 보이는 층(2단계) | 조립의 글(계약 49). 이 크레이트는 `Display` 없는 값을 준다 |
| 창을 닫을 때 저장 안 된 문서, 열린 문서의 복원 | 2단계의 조립 계약(GD-20, GD-18) | 행 a: 열린 문서의 경로를 담는 UI 상태(27.8). 흐름은 계약 48과 49 |
| 한도 크기의 문서로 재는 R2 | 2단계의 측정 예(GD-15) | 측정 예는 같은 크기의 문서를 예 안에서 짓는다(꾸러미 S2-GM). 그 측정으로 2 MiB의 한도는 그대로이고 행 a2가 줄 길이의 한도를 더했다(GD-21, 27.18) |

## 7. fixture

`hbs_workspace::fixtures`. cargo 기능 `fixtures` 뒤에 있고, 이름은 `tests/`와 `src/fixtures/` 안에서만 부른다(`tools/README.md`). 모두 손으로 만든 값이다. 특수 바이트가 든 파일은 저장소에 없다: 문서는 fixture 코드의 리터럴이고 시험이 스크래치 폴더에 쓴다.

| 이름 | 내용 | 바이트 성질의 시험(`tests/fixture/`) |
|---|---|---|
| `DOC_LF` | LF만, 끝 줄바꿈, BOM 없음. 116바이트, 여섯 줄, 한글 테스트 이름 | 길이, CR 없음, 줄바꿈 여섯이 모두 LF |
| `DOC_CRLF_BOM` | BOM(EF BB BF)과 CRLF만, 끝 CRLF. 69바이트, 다섯 줄, 둘째 줄이 빔 | 길이, BOM, 줄바꿈 다섯이 모두 CRLF, CRLF 밖의 CR 없음 |
| `DOC_MIXED_NO_FINAL_NEWLINE` | CRLF와 LF가 섞임, 마지막 줄에 줄바꿈 없음, BOM 없음. 97바이트 | 길이, 줄바꿈의 차례(CRLF, LF, LF, CRLF, 없음) |
| `DOC_ODDITIES` | TS-3의 목록: 한글 제목의 주석 줄, 탭으로 시작하는 줄, 전각 공백(U+3000), 둥근 따옴표 넷, 병합 충돌 표식 셋, 문장 뒤의 주석, 깨진 줄(닫히지 않은 따옴표). LF, 305바이트 | 길이, 목록의 하나하나가 있음, 표식의 순서 |
| `NOT_UTF8`, `NOT_UTF8_ERROR` | 한국어 ANSI 코드 페이지(949)로 쓴 파일: `C0 FC BF F8`이 `전원`이다. 기대 오류 `InvalidUtf8 { valid_up_to: 23, error_len: Some(1) }` | `std::str::from_utf8`의 오류가 손으로 쓴 값과 같다 |
| `doc_at_limit()`, `doc_over_limit()`, `OVER_LIMIT_ERROR` | 한도와 같은 2 097 152바이트(`main.on` 줄 262 144개)와 한 바이트 넘는 2 097 153바이트의 UTF-8 문서. 기대 오류 `TooLarge { bytes: 2_097_153, limit: 2_097_152 }`(결정 4절 5번) | 길이, UTF-8, 한도와의 관계 |
| `edit_cases() -> Vec<EditCase>` | `EditCase { name, initial, patches: &[(start, end, text)], edited, edit_span, undo_span }` 여덟. 바이트와 `span`은 3.3절과 3.5절의 규칙으로 손으로 썼다. 네 문서가 모두 쓰이고, 패치가 여럿인 호출, 스칼라 경계에서 멈추는 `span`, 편집의 `span`을 뒤집은 것과 다른 되돌리기의 `span`이 있다 | 단순한 바이트 모형과 견준다: 패치의 순서와 경계, `edited`, `edit_span`, `undo_span`, 다시 하기의 `span`, BOM과 끝 줄바꿈이 남음 |
| `snapshot_lf(text) -> Arc<DocumentSnapshot>` | 서비스가 쥐지 않은 깨끗한 스냅샷. 글은 `hbs_text::fixtures::document_lf(text)`, 판은 새 `TextBuffer`의 판, 경로는 `C:\hbs-fixture\한글 폴더\벤치 시험 1.hbt`(아무도 열지 않는다), id는 부를 때마다 같다. 파일이 필요 없는 2단계의 뷰 시험용 | 바뀐 것이 없고 이력이 없음, 경로, id가 같음 |
| `FILE_NAMES` | `["한글 폴더", "벤치 시험 1.hbt"]`: 폴더 이름과 그 안의 파일 이름(WU-4). 파일 이름의 확장자에 ASCII 글자가 있어 대소문자를 바꿔 쓸 수 있다 | 조각 하나인 상대 이름, 한글과 공백이 있음 |

- fixture 모듈은 크레이트 안쪽의 `DocumentId::from_raw(u64)`를 부른다. 제품 코드도 그것으로 id를 짓는다. 계약 변경이 아닌 꾸러미는 `src/fixtures/`를 고칠 수 없으므로 이 이름과 시그니처를 지킨다. 안의 표현은 바꿔도 된다.
- `DocumentSnapshot`의 필드는 공개라서 fixture가 값을 그대로 짓는다.

## 8. 시험 틀

### 8.1 통합 시험 대상

통합 시험 대상은 `crates/hbs_workspace/tests/hbs_workspace.rs` 하나다. 기능 `fixtures` 없이 빌드하면 `compile_error!`로 멈춘다. 모듈은 폴더와 `mod.rs`다.

| 모듈 | 내용 | 누가 고치나 |
|---|---|---|
| `support` | `Scratch`(`hbs_testkit::scratch_dir`의 새 폴더. `write`는 상대 조각의 파일을 쓰고 경로를 돌려준다. `finish`는 통과한 시험의 끝에서 폴더를 지운다, TS-12), `file_names`(폴더 안의 이름, 정렬), `EventLog`(사건 기록기), `documents`(새 서비스와 그 기록기), 저장을 기다림 없이 실패시키는 두 도우미(아래). `checks`: 도우미의 시험과 8.2절의 확인. 계약 27 행 a가 더한 것은 27.10절 | 고치지 않는다 |
| `surface` | 동작하는 함수와 값 타입마다의 시험: 파생 trait, `Send + Sync`, 사건 발신, 한도의 값, 호출의 시그니처, 빈 서비스의 `ids`와 `snapshot`. 계약 27은 `surface/contract27/`(27.10) | 고치지 않는다 |
| `fixture` | fixture마다 그 성질의 시험(7절). 계약 27은 `fixture/contract27.rs` | 고치지 않는다 |
| `documents` | 서비스의 동작 시험(9절): `cases`, `open`, `edit`, `save`, `close` | S1-G3이 썼다. 계약 27 행 a가 `save`의 두 곳을 넓힌 오류에 맞췄다(27.1) |
| `documents2`, `project`, `settings`, `ui_state`, `navigate` | 계약 27 1부의 동작 시험(27.10의 사례 목록) | S2-G3이 썼다(27.11) |
| `index`, `settings_write`, `lines`, `places` | 계약 27 1b부의 동작 시험(27.24와 27.27의 사례 목록). 행 a2의 `surface/contract27a2/`, `fixture/contract27a2.rs`는 위의 `surface`, `fixture` 줄과 같다 | S2-G3b가 썼다(27.25, 27.27) |
| `registry`, `analysis`, `derived` | 계약 27 2부와 3부의 동작 시험(27.36의 사례 목록). 행 b의 `surface/contract27b/`, `fixture/contract27b.rs`는 위의 `surface`, `fixture` 줄과 같다 | 행 b: 단계 표지의 시험과 빈 모듈. S2-G8(`registry`, `analysis`), S2-G11(`derived`) |

저장을 실패시키는 두 도우미. 시험은 오류의 `SaveStep`을 확인한다.

- `remove_target_folder(target)`: 대상이 든 폴더를 지운다. 그 뒤의 저장은 파일이 없으니 비교를 지나고(없는 파일은 새로 쓴다), 임시 파일을 만들지 못해 `WriteTemporary`에서 실패한다. 임시 파일은 생긴 적이 없다.
- `hold_target_open(target)`: 시험이 대상을 읽기로 열고 읽기만 나눈다(쓰기와 지우기는 나누지 않는다). 값이 사는 동안 저장은 비교를 위해 읽을 수 있고 같은 폴더에 임시 파일을 만들고 쓰고 flush할 수 있지만, 대상을 바꾸지 못해 `Replace`에서 실패한다. 임시 파일을 지우는 것이 보이는 경우다. 값을 버리면 파일이 닫힌다.

### 8.2 이 PC에서 확인한 것

계획 5장의 확인할 문장 6과 7이다. `support/checks.rs`의 시험이 빌드마다 다시 확인한다.

| 문장 | 시험 | 결과 |
|---|---|---|
| 6. 시험 플랫폼은 배경 실행기에 준 `std::fs` 닫힘을 시험이 `run_until_parked`를 부를 때 돌린다 | 작은 entity가 서비스처럼 파일을 배경 실행기에서 읽고 결과를 전경에서 적용하고 사건을 낸다. `run_until_parked` 앞에는 결과도 사건도 없고, 뒤에는 둘 다 있다 | 맞다 |
| 7. `std::fs::canonicalize`는 있는 파일의 철자 둘과 대소문자 둘에 한 경로를 준다 | 한글과 공백이 든 폴더의 파일을 `.`이 든 철자, `..`이 든 철자, ASCII를 대문자로 바꾼 경로, 소문자로 바꾼 경로로 푼다. 넷 모두 원래 경로를 푼 것과 같다 | 맞다 |

도우미의 확인: 지운 폴더에는 새 파일을 만들 수 없다(`NotFound`). 잡은 대상은 읽히고 그 옆에 임시 파일을 만들 수 있지만 `std::fs::rename`이 그것으로 대상을 바꾸지 못하고 대상의 바이트가 그대로다. 잡은 것을 놓으면 바꿀 수 있다.

## 9. 구현과 시험

꾸러미 S1-G3이 본문을 채웠다(범위는 `crates/hbs_workspace/src/*.rs`와 `crates/hbs_workspace/tests/documents/**`). 수용 기준 ACC-1.7의 문서 부분(설계 12장 물결 3의 "창 없는 열기, 편집, 되돌리기, 저장의 바이트 시험")을 닫았다.

| 소스(`crates/hbs_workspace/src/`) | 담은 것 |
|---|---|
| `documents.rs` | `Documents`의 본문: 열린 문서마다의 항목(지금 스냅샷, `TextBuffer`, 정규 경로, 마지막으로 읽었거나 쓴 글, 합치기의 조건). 항목은 열린 순서다 |
| `disk.rs` | 배경 실행기에서 도는 파일 일: 정규 경로(`std::fs::canonicalize`), 크기를 먼저 보는 읽기와 해석(3.1절), 세 걸음의 저장과 실패한 저장의 임시 파일 지우기(3.7절). 계약 27 행 a가 넓혔다: 비교가 다르면 파일의 나머지를 읽어 `ChangedOnDisk`의 판을 내고, 지우지 못한 임시 파일을 `leftover`로 알린다 |
| `span.rs` | 편집의 `span`과 되돌리기·다시 하기의 가장 작은 바꾸기(3.5절). 경계 사례의 단위 시험이 같은 파일에 있고 fixture를 쓰지 않는다 |

`tests/documents/`의 동작 시험. 모든 시험이 한글과 공백이 든 `FILE_NAMES`의 경로에 쓴다(WU-4).

- `cases`: `edit_cases()`의 사례마다 처음 바이트를 쓰고, 열고, 패치를 적용하고, 되돌리고, 다시 하고, 저장하고, 파일을 다시 읽어 바이트와 `span`과 사건과 `dirty`를 견준다. 바이트 문서 넷(`DOC_LF`, `DOC_CRLF_BOM`, `DOC_MIXED_NO_FINAL_NEWLINE`, `DOC_ODDITIES`)은 그대로 열리고, 편집 없이 저장해도 바이트가 그대로다. BOM, CRLF, 섞인 줄바꿈, 끝 줄바꿈 없음이 여기서 보인다.
- `open`: 상대 경로(`NotAbsolute`), 실행기가 돌기 전에는 아무것도 보이지 않음, UTF-8이 아닌 바이트(`NOT_UTF8_ERROR`), 한도를 넘는 파일(`OVER_LIMIT_ERROR`)과 한도와 같은 파일, 한도를 넘고 UTF-8도 아닌 파일(`TooLarge`, 3.1절 7번), 읽지 못한 파일(`Io`), 다른 대소문자와 다른 철자의 경로가 한 문서, 함께 낸 두 열기가 한 문서, `ids()`의 순서와 다시 쓰이지 않는 id.
- `edit`: `StaleBase`, 없는 id, 버퍼가 거부한 패치, 바이트가 같은 편집, `NothingToUndo`와 `NothingToRedo`, `WithPrevious`가 합치는 때와 되돌리기, 다시 하기, 저장의 시작이 묶음을 끊는 때, 바이트로 견주는 `dirty`, 바뀌기 전까지 같은 `Arc`, 편집의 `span`, 사건의 순서.
- `save`: 임시 파일이 생기기 전에 실패하는 저장(`remove_target_folder`, `WriteTemporary`), 바꾸기에서 실패하는 저장(`hold_target_open`, `Replace`)과 그 임시 파일의 지우기, `ChangedOnDisk`와 없어진 파일의 새로 쓰기, 늦게 온 저장 결과, `InProgress`, `save`밖에 파일을 쓰지 않음.
- `close`: 닫으면 문서가 없어지고 저장하지 않은 편집도 없어진다. 쓰는 동안의 닫기는 `Saving`이다.

시험하지 않은 갈래 하나는 1단계에 받아들여졌다(결정 11절): 임시 파일을 만든 뒤에 쓰기가 실패하는 저장. 디스크가 가득 차지 않고는 그것을 만들 시험 수단이 없다.

## 10. 계획의 글자보다 더 정한 것

| # | 정한 것 | 계획이 말한 것 |
|---|---|---|
| 1 | 오류 열거에 `Display`가 없다. 사용자 글은 보이는 층이 가진다 | 3.7절의 표면에 `Display`가 적혀 있지 않다(3.1절의 `EditorError`와 달리) |
| 2 | `IoFailure::message`는 `std::io::Error`의 글이고 계약이 아니다 | `message: String` |
| 3 | `OpenRequest`도 한 `Documents`에서 다시 쓰이지 않는다 | `DocumentId`에만 "다시 쓰이지 않는다" |
| 4 | 되돌리기와 다시 하기의 `span`: 앞에서 먼저 세고 남은 것 안에서 뒤에서 센다. 그래서 다시 하기의 `span`은 되돌리기의 것을 맞바꾼 것이다 | "두 글을 양끝에서 견주고 스칼라 경계에서 멈추는 가장 작은 바꾸기". 같은 크기의 답이 둘일 때(`ab`에서 `abb`) 어느 것인지는 적혀 있지 않다 |
| 5 | 편집의 `span`의 "처음"과 "마지막"은 위치의 순서다 | "첫 패치의 시작부터 마지막 패치의 끝까지" |
| 6 | 오류인 호출은 아무것도 바꾸지 않고 사건이 없다. 합치기의 조건도 그대로다 | 3.7절은 오류의 효과를 적지 않았다. `hbs_text.md` 4.2절 9번과 같은 규칙 |
| 7 | 저장의 시작에는 사건이 없다. 저장의 시작과 끝은 판을 바꾸지 않지만 스냅샷을 바꾼다 | 사건의 목록에 시작이 없고 `Changed`는 "글의 모든 변경"이다 |
| 8 | `ids()`의 "여는 순서"는 첫 `Opened`의 순서다 | "opening order" |
| 9 | `DocumentSnapshot`은 `Send + Sync`다 | 계획 1.2절: 2단계의 찾기는 스냅샷 위에서 배경 실행기로 돈다 |
| 10 | 한 파일에 열기 오류가 둘일 때(한도를 넘고 UTF-8도 아님) 크기를 먼저 보므로 `TooLarge`다(3.1절 7번). 계약은 이것을 S1-G3에 맡겼고 주도 세션이 그 답을 받아들였다(결정 8절 2번, 11절 2번). 크기를 본 뒤에 자란 파일과 그때의 `bytes`도 3.1절 7번에 있다(꾸러미 S1-C 결정 18절이 구현대로 확인했다) | 적혀 있지 않다 |
| 11 | fixture `NOT_UTF8_ERROR`, `OVER_LIMIT_ERROR`, `doc_at_limit()`, `doc_over_limit()` | 계획 4.1절의 바이트 문서와 결정 4절 5번의 `TooLarge` 사례. 기대 오류를 fixture에 둬서 S1-G3의 시험이 손으로 쓴 기대값을 쓴다 |
| 12 | `snapshot_lf`의 id와 경로를 정했다 | "깨끗한 스냅샷" |
| 13 | `FILE_NAMES`는 `[폴더, 파일]`이다 | "한글과 공백이 든 상대 이름(`한글 폴더`, `벤치 시험 1.hbt`)" |
| 14 | `hold_target_open`은 읽기만 나누어 연다 | "지우기를 나누지 않고 읽기로 연다". 쓰기도 나누지 않는다. 이 PC에서 `std::fs::rename`이 실패하는 것을 확인했다(8.2절) |

## 계약 27 행 a 추가: 문서의 추가 동작, 프로젝트 훑기, 작업공간 상태, 이동, 설정 읽기, UI 상태

계약 27은 작업공간 서비스 전체다(설계 11장: "문서, 판, 선택, 파일 IO, 파생 계획, 레지스트리 공급, 설정"). 세 행으로 들어온다. 이 절은 행 a(꾸러미 S2-CGb1)의 몫이고, N 차선의 2단계 계약 없이 세울 수 있는 표면이다. 행 a2(파일 종류, 테스트 색인, `unsaved`, 설정 쓰기, 줄 옮기기, 앱 자리)와 행 b(레지스트리, 분석, 완성)가 뒤에 이 문서를 넓힌다.

- **근거.** 꾸러미 S2-CG의 계획(0절의 G-1~G-16, 2절, 4.1~4.7절, 8절, 9절의 확인할 것 2, 5, 6, 9, 10, 10.1~10.2절, 11절의 OD-12~OD-16, OD-18, OD-23, OD-30, OD-33, OD-38, OD-42)과 결정(2026-11-21: 1절, 2절, 8절, 9절), 부록 `part-g.md`의 G3절, `quality-rules.md` 2장과 ST·PF·RS·FB 규칙, `ux.md` 1절, 2.1.1절("열린 탭의 저장과 복원", "새 문서와 경로 창"), 2.1.3절, 3절, 4.7절, 11절, 설계 11장의 `hbs_workspace` 행. 이 절에서 "계획"은 그 계획이고 "결정"은 그 결정이다.
- **표기.** 1~10절과 같다. **[출발점]**은 계획이 "[ours]"로 적은 값이다: 설계, `ux.md`, 참고서가 정하지 않아 이 계약이 정했다.
- **상태.** 행 a가 표면, 값 타입, 상수와 표, `DiskVersion`, `ProjectSnapshot::new`, `writes_running`, 작업공간 상태와 이동의 본문, `Settings::new`, UI 상태의 글을 썼고, `ChangedOnDisk`의 판과 `leftover`를 기존 저장에 이었다. 나머지 본문(새 문서, 덮어쓰기, 다시 읽기, 폴더 훑기, 설정 읽기, UI 상태의 읽기와 쓰기)은 꾸러미 S2-G3이 쓴다. 그때까지의 자리는 27.11절이다.
- **앞 절에서 고친 문장.** 머리 문단, 2절의 `SaveError`, `ChangeCause`, `DocumentEvent`와 `Documents`의 주석 두 줄과 그 아래 문단, 3.7절 4번의 비교와 5번의 둘째 원인, 3.11절 4번, 4절의 두 줄, 6절의 표(새 칸), 8.1절의 표, 9절의 `disk.rs` 줄.

### 27.1 구현과 시험

| 무엇 | 소스(`crates/hbs_workspace/src/`) | 시험(`tests/hbs_workspace.rs`의 모듈) |
|---|---|---|
| 문서의 추가: 판, 저장 방식, 남은 임시 파일, 새 문서와 다시 읽기의 오류와 사건 | `version.rs`, `errors.rs`, `ids.rs`, `change.rs`, `snapshot.rs`, `documents.rs`(stub 셋과 `writes_running`), `disk.rs`(판과 `leftover`) | `surface/contract27/documents.rs`, `documents/save.rs`(바뀐 두 곳), `documents2` |
| 프로젝트 | `project.rs` | `surface/contract27/project.rs`, `fixture/contract27.rs`, `project` |
| 작업공간 상태, 공유 선택과 이동 | `context.rs`, `navigator.rs` | `surface/contract27/context.rs`, `navigate` |
| 앱 폴더, 설정 | `folders.rs`, `settings.rs` | `surface/contract27/settings.rs`, `fixture/contract27.rs`, `settings` |
| UI 상태 | `ui_state.rs` | `surface/contract27/ui_state.rs`(옆의 자료 파일 `ui_state/*.json`, `*.jsonl`), `ui_state` |
| fixture | `fixtures/project.rs`, `fixtures/settings.rs` | `fixture/contract27.rs` |
| 확인할 것 2, 6, 9, 10의 탐침 | | `surface/contract27/probes.rs` |

- **매니페스트.** `crates/hbs_workspace/Cargo.toml`의 일반 의존에 `hbs_files`, `hbs_schema`, `serde`(기능 `derive`), `serde_json`을 더했다. `Cargo.lock`은 `hbs_workspace` 항목의 의존 넷만 바뀌었다(`cargo update` 없이). 계획 9절은 행 a에 `hbs_files`, `serde`, `serde_json`을 적었고 `hbs_schema`는 행 b에 적었다. 행 a가 `hbs_schema`를 앞당긴 까닭은 27.13의 1이다.
- **바뀐 기존 시험**(계획 G-13). `documents/save.rs`의 두 곳이다. `SaveError::Io`를 짜 맞추는 도우미 `io_step`: 패턴에 `leftover: None`을 더했다. 그래서 실패한 저장 시험 둘이 임시 파일이 남지 않았다는 것까지 본다. `SaveError::ChangedOnDisk`를 견주는 다섯 자리: 손으로 지은 판 `DiskVersion::of(디스크의 바이트)`를 더했다. `ChangeCause`를 모든 갈래로 짜 맞추는 시험은 없었다. 그 밖의 기존 시험은 고치지 않았고 모두 통과한다.

### 27.2 표면

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `IoFailure`, `DocumentId`, `OpenError`, `SaveStep`은 2절의 것이다. `ByteRange`, `LineId`, `Revision`은 `hbs_text`의 것이다.

```rust
// 문서(27.3). 2절의 함수는 바뀌지 않고 동작한다
pub struct DiskVersion(/* 비공개: 바이트 전체의 다이제스트, 또는 "파일 없음" */);   // + Hash
impl DiskVersion { pub fn of(bytes: &[u8]) -> DiskVersion; pub fn missing() -> DiskVersion; pub fn is_missing(&self) -> bool; }
pub enum SaveMode { IfUnchanged, Overwrite { seen: DiskVersion } }
pub struct Leftover { pub path: Arc<Path>, pub failure: IoFailure }
#[non_exhaustive] pub enum SaveError { UnknownDocument, InProgress, ChangedOnDisk { disk: DiskVersion },
    Io { step: SaveStep, failure: IoFailure, leftover: Option<Leftover> } }
pub struct CreateRequest(/* 비공개 */);                         // + Copy, Hash. 공개 생성자 없음
#[non_exhaustive] pub enum CreateError { NotAbsolute }
#[non_exhaustive] pub enum CreateFailure { Exists, ParentMissing, AlreadyOpen(DocumentId), Io(IoFailure) }
#[non_exhaustive] pub enum ReloadError { UnknownDocument, Saving }
pub enum ChangeCause { Edit, Undo, Redo, Reload }               // + Copy
pub enum DocumentEvent { /* 2절의 여섯 */
    Created { request: CreateRequest, id: DocumentId },
    CreateFailed { request: CreateRequest, path: Arc<Path>, failure: CreateFailure },
    Reloaded { id: DocumentId },
    ReloadFailed { id: DocumentId, error: OpenError } }
impl Documents {
    pub fn create(&mut self, path: &Path, cx: &mut Context<Self>) -> Result<CreateRequest, CreateError>;
    pub fn save_with(&mut self, id: DocumentId, mode: SaveMode, cx: &mut Context<Self>) -> Result<Revision, SaveError>;
    pub fn reload(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<(), ReloadError>;
    pub fn writes_running(&self) -> usize;
}

// 프로젝트(27.4)
pub struct ScanLimits { pub entries: usize, pub depth: u16 }   // + Copy
impl ScanLimits { pub const PRODUCT: ScanLimits = ScanLimits { entries: 50_000, depth: 64 }; }   // [출발점]
pub enum EntryKind { Folder, Link, File }                       // + Copy, Hash
pub enum EntryIssue { Unreadable(IoFailure), TooDeep { limit: u16 } }
pub struct ProjectEntry { pub path: Arc<Path>, pub depth: u16, pub kind: EntryKind, pub issue: Option<EntryIssue> }
pub enum ScanState { Complete, Truncated { limit: usize } }     // + Copy
pub struct FileListItem { pub entry: u32, pub name: Arc<str>, pub folder: Arc<str> }
#[non_exhaustive] pub enum SnapshotError { Path { index: usize }, Depth { index: usize }, Order { index: usize }, TooMany }  // + Copy
pub struct ProjectSnapshot { /* 비공개 */ }                     // + Send, Sync
impl ProjectSnapshot {
    pub fn new(root: Arc<Path>, generation: u64, entries: Vec<ProjectEntry>, scan: ScanState) -> Result<ProjectSnapshot, SnapshotError>;
    pub fn root(&self) -> &Arc<Path>;  pub fn generation(&self) -> u64;  pub fn entries(&self) -> &[ProjectEntry];
    pub fn scan(&self) -> ScanState;  pub fn files(&self) -> &Arc<[FileListItem]>;
}
pub enum ProjectState { NoFolder, Scanning { root: Arc<Path>, previous: Option<Arc<ProjectSnapshot>> },
    Ready(Arc<ProjectSnapshot>), Failed { root: Arc<Path>, failure: IoFailure } }
#[non_exhaustive] pub enum ProjectError { NotAbsolute, NoFolder }
pub enum ProjectEvent { Changed(Arc<ProjectState>), InputsChanged(u64) }
pub enum TestKey { Id(Arc<str>), Title(Arc<str>) }              // + Hash
pub struct Project { /* 비공개 */ }                             // impl EventEmitter<ProjectEvent>
impl Project {
    pub fn new(documents: Entity<Documents>, limits: ScanLimits, cx: &mut Context<Self>) -> Self;
    pub fn state(&self) -> Arc<ProjectState>;  pub fn inputs(&self) -> u64;
    pub fn open_folder(&mut self, root: &Path, cx: &mut Context<Self>) -> Result<(), ProjectError>;
    pub fn rescan(&mut self, cx: &mut Context<Self>) -> Result<(), ProjectError>;
    pub fn close(&mut self, cx: &mut Context<Self>);
}

// 작업공간 상태(27.5)
pub enum Target { Simulation, Bench }                           // + Copy, Hash
pub struct ContextSnapshot { pub generation: u64, pub dut: Option<Arc<Path>>, pub bench: Option<Arc<Path>>, pub target: Option<Target> }
pub enum ContextEvent { Changed(Arc<ContextSnapshot>) }
pub struct WorkspaceContext { /* 비공개 */ }                    // impl EventEmitter<ContextEvent>
impl WorkspaceContext {
    pub fn new(cx: &mut Context<Self>) -> Self;  pub fn snapshot(&self) -> Arc<ContextSnapshot>;
    pub fn set(&mut self, dut: Option<Arc<Path>>, bench: Option<Arc<Path>>, target: Option<Target>, cx: &mut Context<Self>);
}

// 공유 선택과 이동(27.6)
pub struct ViewTag(/* 비공개 */);                                // + Copy, Hash. 공개 생성자 없음
pub struct SelectionSnapshot { pub document: DocumentId, pub line: LineId, pub range: Option<ByteRange>, pub revision: Revision, pub by: ViewTag }
pub enum NavTarget { Start, Line(LineId), Range { range: ByteRange, revision: Option<Revision> }, Test(TestKey) }
pub struct NavRequest { pub path: Arc<Path>, pub target: NavTarget }
pub enum NavigatorEvent { SelectionChanged(Arc<SelectionSnapshot>), Requested(NavRequest) }
pub struct Navigator { /* 비공개 */ }                           // impl EventEmitter<NavigatorEvent>
impl Navigator {
    pub fn new(cx: &mut Context<Self>) -> Self;  pub fn new_tag(&mut self) -> ViewTag;
    pub fn selection(&self) -> Option<Arc<SelectionSnapshot>>;
    pub fn select(&mut self, selection: SelectionSnapshot, cx: &mut Context<Self>);
    pub fn go_to(&mut self, request: NavRequest, cx: &mut Context<Self>);
}

// 앱 폴더와 설정 읽기(27.7)
pub struct AppFolders { pub roaming: Arc<Path>, pub local: Arc<Path> }
#[non_exhaustive] pub enum FolderError { Unavailable { folder: KnownFolder, os_code: i32, message: String }, NoCall }   // folder, message, NoCall은 S2-G3b(27.27)
pub const SETTINGS_FILE: &str = "settings.toml";
pub const SETTINGS_MAX_BYTES: usize = 1 << 20;                  // [출발점]
pub enum SettingKey { ClaudePath, CodexNodePath, CodexEntryPath, CopilotPath, ThemeMode, UiFontSize, ContentFontSize, CodexCliPath, Language,
    AgentOperationsWithoutApproval, ButtonDepth } // + Copy, Hash
impl SettingKey { pub const fn index(self) -> usize; pub const fn is_path(self) -> bool; }
pub const SETTING_KEYS: [(SettingKey, &str, u8); 11];          // (설정, 파일의 키, quality-rules.md 2의 번호)
pub const UI_FONT_DEFAULT: u32 = 14;  pub const CONTENT_FONT_DEFAULT: u32 = 15;
pub const FONT_PX_MIN: u32 = 12;  pub const FONT_PX_MAX: u32 = 24;
pub enum ThemeModeSetting { System, Light, Dark }               // + Copy, Hash
pub const THEME_MODE_WORDS: [(ThemeModeSetting, &str); 3];     // system, light, dark
pub const THEME_MODE_DEFAULT: ThemeModeSetting = ThemeModeSetting::Dark;
pub enum ButtonDepthSetting { Flat, Bevel, SoftShadow, Gradient } // 기본 SoftShadow
pub enum SettingValue { Mode(ThemeModeSetting), Depth(ButtonDepthSetting), Px(u32), Path(Arc<str>), Language(Language), Flag(bool) }   // Flag: 설정 11(AIC-S)
pub enum SettingFault { WrongType, OutOfRange { min: u32, max: u32 }, UnknownWord, UnknownLanguage, UnknownDepth, NotAbsolutePath }
pub enum SettingState { Unset, Set(SettingValue), Invalid { raw: Arc<str>, fault: SettingFault }, Unknown }
#[non_exhaustive] pub enum WriteRefusal { Io(IoFailure), ChangedOnDisk, Patch(PatchError) }   // Patch는 행 a2(27.20)
pub enum Stored { Yes, Writing, No(WriteRefusal) }
pub enum PathReason { Empty, Missing, NotAFile, Io(IoFailure), SettingError }
pub enum PathUse { NotAPathKey, NotChecked, Usable, Unavailable(PathReason) }
pub struct BrokenFile { /* 비공개 */ }                          // 같음은 발췌의 줄과 칸(행 a2, 27.21)
impl BrokenFile {
    pub fn new(range: Option<ByteRange>, detail: impl Into<Arc<str>>) -> BrokenFile;
    pub fn range(&self) -> Option<ByteRange>;  pub fn detail(&self) -> &str;
    // 행 a2(27.21): from_bytes, excerpt
}
pub enum SettingsFile { NoFolder(FolderError), NotRead, Missing, Read, Broken(BrokenFile), Unreadable(IoFailure), TooLarge { size: u64, limit: u64 } }
pub struct UnknownSetting { pub key: Arc<str>, pub raw: Arc<str> }
pub struct SettingsSnapshot { pub file: SettingsFile, pub changed_on_disk: bool, pub values: [SettingState; 11],
    pub stored: [Stored; 11], pub paths: [PathUse; 11], pub unknown: Arc<[UnknownSetting]> }   // + Send, Sync
impl SettingsSnapshot { pub fn language(&self) -> Language; pub fn agent_operations_without_approval(&self) -> bool; }   // 뒤의 것: AIC-S
pub enum SettingsEvent { Changed(Arc<SettingsSnapshot>) }
pub struct Settings { /* 비공개 */ }                            // impl EventEmitter<SettingsEvent>
impl Settings {
    pub fn new(folders: Result<AppFolders, FolderError>, cx: &mut Context<Self>) -> Self;
    pub fn snapshot(&self) -> Arc<SettingsSnapshot>;  pub fn reload(&mut self, cx: &mut Context<Self>);
}

// UI 상태(27.8)
pub const UI_STATE_FILE: &str = "ui-state.json";
pub const UI_STATE_MAX_BYTES: usize = 1 << 20;                  // [출발점]
pub const UI_STATE_VERSION: u32 = 3; // 꾸러미 UXR-WORK가 2, 꾸러미 UXR-W3M이 3
pub const RECENT_FOLDERS_MAX: usize = 10;  pub const SESSION_TABS_MAX: usize = 64;   // [출발점]
pub struct SessionState { pub folder: Arc<Path>, pub open: Vec<Arc<Path>>, pub active: Option<Arc<Path>> }
pub struct UiState { pub layout: Option<String>, pub layout_rejected: Option<String>,
    pub recent_folders: Vec<Arc<Path>>, pub session: Option<SessionState> }          // + Send, Sync
pub enum UiStateFault { TooLarge { size: u64, limit: u64 }, Version { found: Arc<str> }, Malformed { line: usize, column: usize } }
pub enum UiStateTextError { PathNotUnicode(Arc<Path>) }
pub enum UiStateLoad { NoFolder(FolderError), Missing, Loaded(Box<UiState>),
    Rejected { kept_as: Option<Arc<Path>>, reason: UiStateFault }, Unreadable(IoFailure) }
pub enum UiStateSaveFailure { Io(IoFailure), Text(UiStateTextError) }
pub enum UiStateEvent { Loaded(Arc<UiStateLoad>), Saved, SaveFailed(UiStateSaveFailure), SaveRefused }
pub fn ui_state_to_text(state: &UiState) -> Result<String, UiStateTextError>;
pub fn ui_state_from_text(bytes: &[u8]) -> Result<UiState, UiStateFault>;
pub struct UiStateStore { /* 비공개 */ }                        // impl EventEmitter<UiStateEvent>
impl UiStateStore {
    pub fn new(folders: Result<AppFolders, FolderError>, cx: &mut Context<Self>) -> Self;
    pub fn load(&mut self, cx: &mut Context<Self>);  pub fn save(&mut self, state: UiState, cx: &mut Context<Self>);
    pub fn idle(&self) -> bool;
}
```

- 오류와 값의 열거에는 `Display`가 없다(10절 1번과 같다). 사용자가 보는 글은 그것을 보이는 층(조립과 뷰, 계약 49)이 갖는다.
- 행 a2와 행 b가 넓힐 타입은 비공개 필드와 접근자를 갖거나(`ProjectSnapshot`, `BrokenFile`) `#[non_exhaustive]`다(`WriteRefusal`, `FolderError`). 그래서 뒤의 행이 더해도 쓰는 쪽의 구조 리터럴이 깨지지 않는다(계획 G-14).

### 27.3 문서의 추가

1. **새 문서(`create`).** [OD-12] 절대 경로가 아니면 호출이 바로 `Err(NotAbsolute)`이고 요청도 사건도 없다. 디스크가 필요한 것은 모두 배경 실행기에서 본다: 부모 폴더가 있는지(없으면 `ParentMissing`), 그 자리에 파일이나 폴더가 없는지(있으면 `Exists`), 같은 파일의 문서가 열려 있지 않은지(계약 45의 정규 경로 규칙. 열려 있으면 `AlreadyOpen(그 id)`), 그 밖의 IO 실패(`Io`). 호출이 `Ok(번호)`이면 그 번호의 `Created`나 `CreateFailed`가 꼭 하나 뒤따른다. 실행기가 돌기 전에는 아무것도 보이지 않는다(3.1절의 열기와 같다).
   - 결과는 그 경로에 묶인 빈 글의 열린 문서다. 파일은 쓰지 않는다. 스냅샷의 `path`는 준 경로 그대로다(3.2절 4번). 문서는 `ids()`의 끝에 든다.
   - 처음 저장할 때까지 `dirty`가 참이다: 그 파일에서 읽었거나 그 파일에 쓴 바이트가 없기 때문이다. `ux.md` 3절의 `저장 안 됨`을 없는 파일에 읽은 것이다(`ux.md` 4.7절 "새 문서").
   - 만든 문서에는 **기준 바이트가 없다.** 처음 저장할 때 그 경로에 파일이 생겨 있으면 빈 파일이라도 `ChangedOnDisk { disk }`이다. 파일이 없으면 새로 쓴다.
2. **덮어쓰기(`save_with`).** [OD-13] `save_with(id, IfUnchanged)`는 `save(id)`와 같다. `save_with(id, Overwrite { seen })`는 비교 걸음에서 파일의 판이 `seen`일 때만 쓴다. `seen`은 사용자에게 물은 때의 판이다(앞의 `ChangedOnDisk`가 실어 온 `disk`). 판이 다르면(그 사이에 또 바뀌었으면) 아무것도 쓰지 않고 `ChangedOnDisk { disk: 새 판 }`이다. 물음은 새 판으로 다시 뜬다. 사용자가 보지 않은 판을 바꾸는 일은 없다(`ux.md` 4.7절 "조용히 덮어쓰지 않는다"). 본 판이 `DiskVersion::missing()`이면 파일이 아직 없을 때만 쓴다. 성공하면 쓴 바이트가 "마지막으로 쓴 바이트"가 된다(3.7절 6번). 걸음, 사건, `InProgress`, 저장 안 됨, `leftover`는 3.7절과 같다. 조립은 사용자가 `덮어쓰기`를 고른 뒤에만 이것을 부른다(계약 49).
3. **판(`DiskVersion`).** 저장이 대상에서 찾은 파일의 판이다: 파일 바이트 전체의 다이제스트 사슬이거나 "파일 없음"이다. 사슬은 바이트를 64 KiB 조각으로 나누어 고리를 잇는다: 첫 고리는 빈 바이트의 `hbs_files::digest`(SHA-256)이고, 다음 고리는 앞 고리의 글 뒤에 다음 조각을 붙인 바이트의 `hbs_files::digest`다(꾸러미 S2-G3, 결정 14절. 파일 전체를 메모리에 쥐지 않고 계산한다, 결정 11절). 마지막 조각만 짧을 수 있으므로 SHA-256에 충돌이 없는 한 같은 판은 같은 바이트다. 표현은 비공개이고, 쓰는 쪽이 보는 것은 같음과 `of`, `missing`, `is_missing`이다. 같은 바이트는 같은 판이고, 빈 파일은 "파일 없음"이 아니다. 경로, 크기, 시각으로 판을 정하지 않는다. 비교 걸음은 기억한 바이트와 다를 때만 파일의 나머지를 끝까지 읽어 판을 낸다(행 a가 `save`에 이었다).
4. **다시 읽기(`reload`).** [OD-13] 파일을 배경 실행기에서 여는 규칙(3.1절과 27.18: 크기 한도를 먼저, 그다음 UTF-8, 그다음 줄 길이)으로 읽는다. 성공하면 버퍼가 그 바이트가 되고, 이것은 원인 `ChangeCause::Reload`의 **이력 한 걸음**이다: 문서가 열려 있는 동안 되돌리기로 그 전의 글을 되찾는다. `Changed`가 한 번 나오고 그 뒤에 `Reloaded { id }`가 나온다. 읽은 바이트가 "마지막으로 읽은 바이트"가 되므로 `dirty`는 거짓이다. 읽은 바이트가 지금 글과 같으면 글이 바뀌지 않으므로 이력 걸음과 `Changed`가 없고, `dirty`만 거짓이 된 스냅샷과 `Reloaded`가 나온다. 실패하면(3.1절의 열기 오류) `ReloadFailed { id, error }`이고 아무것도 바뀌지 않는다. 호출이 `Ok`이면 `Reloaded`나 `ReloadFailed`가 꼭 하나 뒤따른다. 저장이 도는 동안에는 `Err(Saving)`, 없는 id는 `Err(UnknownDocument)`이다. 다시 읽는 동안에 닫힌 문서에는 `Closed` 뒤에 답이 없다(3.11절: `Closed`가 마지막이다. 꾸러미 S2-G3, 결정 14절). 버퍼가 읽은 바이트를 거절하면 `ReloadFailed { error: Buffer(..) }`다(27.19).
   - 다시 읽기는 저장이 아니다: `Saved`를 내지 않는다. "저장됨"을 기다리는 쪽은 "`dirty`가 거짓이 됨"을 그 답으로 읽지 않는다(계약 48의 걸린 닫기, `hbs_shell.md` 48.6의 5).
5. **둘째 원인(`leftover`).** [OD-14] 3.7절 5번. 실패한 저장이 임시 파일을 지우지 못하면 `Io { step, failure, leftover: Some(Leftover { path, failure }) }`이다. `path`는 그 임시 파일(`.hbs-save-<프로세스>-<n>.tmp`), `failure`는 지우기가 실패한 원인이다. 임시 파일을 지웠거나 만든 적이 없으면 `None`이다. 시험은 실패한 두 걸음에서 `None`을 본다(`documents/save.rs`, 27.1). `Some`은 시험하지 않는다: 창 없는 시험이 서비스에 이음매 없이 지우기를 실패시킬 길이 없다(27.12의 확인할 것 5). 1단계가 디스크가 가득 찬 경우를 그렇게 적은 것과 같다(9절 끝).
6. **`writes_running`.** 결과 사건(`Saved`나 `SaveFailed`)이 아직 나오지 않은 저장의 수다. 모든 문서를 센다. 저장이 시작하면(`save`나 `save_with`가 `Ok`) 하나 늘고 그 결과 사건과 같은 갱신에서 하나 준다. 거절된 호출은 세지 않는다. 조립은 창을 닫기 전에 이것이 0이 되기를 사건으로 기다린다(계획 7.4의 6).
7. **그대로인 것.** 파일 감시가 없고, 요청 없이 다시 읽지 않고, 숨은 저장이 없다(3.9절, I9). 저장은 문서의 바이트를 그대로 쓴다. 3.11절의 사건 규칙에 새 사건이 든다: 요청마다 `Created`나 `CreateFailed`가 꼭 하나, 다시 읽기마다 `Reloaded`나 `ReloadFailed`가 꼭 하나다. 문서마다 `Created`가 처음이다.
8. **`move_lines`**는 행 a2다(계획 4.3의 6, 27.17).

#### 27.3.1 골격으로 시작하는 새 테스트 파일 (꾸러미 FX-AUTH, 판정 97, FR-UXA-58)

- **`create_with(path, text, cx)`**는 `create`와 같고 새 문서의 글이 빈 글 대신 `text`다. 그 글은 편집이 아니다: 문서가 그 글로 시작하고 되돌릴 것이 없다(`can_undo` 거짓). 만든 문서이므로 처음 저장할 때까지 `dirty`가 참이고 파일은 쓰지 않는다. `create`는 빈 글의 `create_with`다.
- **`new_test_skeleton(language)`**는 새 테스트 파일이 시작하는 글이다: 설계 6.2의 가장 작은 테스트, `test` 줄 하나와 줄바꿈(LF) 하나다. 제목은 `NEW_TEST_TITLE`의 그 언어 쪽(`New test`, `새 테스트`)이고, 사용자가 바꿀 자리다. 역할, 장비, 값은 짐작해 넣지 않는다. 그 글은 표준 꼴이고(`standard_form`이 패치를 내지 않는다) 해석기의 진단도 정적 검사의 오류도 없다(시험 `fx_auth::the_skeleton_is_one_test_in_the_standard_form_without_a_finding`).
- 조립이 이것을 쓰는 길은 `hbstudio.md` 49.11.2다.

#### 27.3.2 장비 없이 시작하는 새 프로젝트 (꾸러미 FX-NEWPRJ, 판정 96 물결 3, FR-GAP-3)

예제가 아닌 새 보드를 장비 없이 시뮬레이션으로 시작한다(UC-7.8 흐름 1~2, DUT-5). 마법사(`hbs_view_dut.md`의 FX-NEWPRJ 절)가 단계마다 이 표면의 선언에서 고르고, 이 크레이트가 파일을 짓고 쓴다. 파일 형식은 지금 계약(`hbs_bench.md` 4·16·23절, `hbs_sim.md`, 설계 6장)의 것이다. 새 형식이나 필드는 없다.

```rust
pub fn new_project_types(ready: &RegistryReady) -> Vec<NewProjectType>;
pub struct NewProjectType { pub id: TypeId, pub title: Option<String>, pub limit_kinds: Vec<Name>,
    pub safe_positions: Vec<Name>, pub safe_default: Option<Name>, pub refused: Option<LocalizedText> }
impl NewProjectType { pub fn needs_safe_position(&self) -> bool; }
pub struct NewProject { pub dut: Name, pub roles: Vec<NewProjectRole>, pub limits: Vec<NewProjectLimit> }
pub struct NewProjectRole { pub name: Name, pub kind: TypeId, pub safe: Option<Name> }
pub struct NewProjectLimit { pub role: Name, pub kind: Name, pub min: Option<String>, pub max: String }
impl NewProjectLimit { pub fn limit_name(&self) -> String; }               // <역할>_<종류>
impl NewProject { pub fn compose(&self, ready: &RegistryReady) -> Result<NewProjectFiles, LocalizedText>; }
impl NewProjectFiles { pub fn files(&self) -> &[(String, String)]; pub fn profile(&self) -> &str; pub fn test(&self) -> &str; }
pub fn new_project_place(folder: &Path, name: &str) -> Result<PathBuf, LocalizedText>;
pub fn create_new_project(folder: &Path, name: &str, files: &NewProjectFiles) -> Result<CreatedProject, LocalizedText>;
pub struct CreatedProject { pub root: PathBuf, pub profile: PathBuf, pub test: PathBuf }
pub const NEW_PROJECT_TEST_FILE: &str = "start.hbt";
pub const NEW_PROJECT_TEST_TITLE: &str = "Safe state";
pub const NEW_PROJECT_GITIGNORE: &str;    // 두 줄 ".hbstudio/runs/", "*.bench.local.toml"
pub const NEW_PROJECT_EDITORCONFIG: &str; // 세 줄 "[*.hbt]", "indent_style = space", "indent_size = 2"
```

- **고르는 목록(`new_project_types`).** 레지스트리의 타입, 그 차례다. 타입마다 선언한 한계 종류(선언 차례), 역할이 고르는 안전 위치(`[safe.position.<낱말>]`, 파일 차례. 고정된 안전 상태 하나나 없음이면 빈다)와 기본 위치다. 새 프로젝트의 역할이 쓸 수 없는 타입은 이유와 함께 선다(`refused`): 쌍둥이가 없는 타입(`twin = "none"`: `시뮬레이션 쌍둥이 없음(타입이 twin = "none"을 선언함)`), 제품 자리에 없는 팩의 타입(`제품 팩이 아님: {팩} · 새 프로젝트는 제품 팩만 찾음`: 새 폴더에는 프로젝트 팩이 없고 사용자 팩을 고정하지 않는다), 레지스트리가 팩을 말하지 않는 타입(`타입의 팩을 알 수 없음`). 이름에서 뜻을 짓지 않는다.
- **짓기(`compose`).** 순수하다. 고른 것을 선언에 다시 대어 본다: 역할이 하나 이상, 역할 이름이 겹치지 않음, 레지스트리가 선언하고 새 프로젝트가 쓸 수 있는 타입, 그 타입의 안전 위치(기본 위치가 없는 타입은 필요), 한 타입 이름의 두 판이 아님, 한계는 있는 역할의 것이고 그 역할 타입이 선언한 종류이며 역할·종류마다 하나, 최대값이 있음, 한계 이름이 겹치지 않음. 거부는 두 언어의 이유다. 그다음 파일을 짓고, 그 형식의 복호기로 다시 읽는다: 프로젝트 파일(`decode_project`), DUT 프로필(`decode_dut_profile`, 레지스트리의 단위 표, 기대 이름), 모델(`decode_sim_model`), 시작 테스트의 해석(`hbs_script::parse`). 오류나 풀리지 않음의 발견 하나가 있으면 `<파일> · <그 발견의 글>`로 거부한다. 그래서 사람이 친 값과 단위를 단위 표가 읽지 못하거나 최소가 최대보다 크면 그 단계에서 거부된다. 바이트는 화면 언어를 따르지 않는다.
- **지은 파일**은 이 차례다. 벤치 파일은 짓지 않는다(벤치는 벤치 설정 마법사의 일이다).
  1. `hbstudio.toml`: `schema = 1`과 `[type]`에 역할의 타입마다 주 버전 고정(역할 차례, 한 번씩. 점이 든 팩 타입 이름은 따옴표 키).
  2. `<dut>.dut.toml`: `schema = 1`, `name`, `sim = "<dut>.sim.toml"`, 역할마다 `[role.<r>]`의 `type`(판 없는 이름)과 고른 `safe`, 묶은 한계가 있으면 `[role.<r>.limits]`의 `<종류> = "<r>_<종류>"`(타입의 종류 차례), 그다음 `[limit.<r>_<종류>]`의 사람이 친 `min`(있을 때)과 `max`. 한계를 적지 않은 역할은 한계 없이 쓴다. 레일, 변수, 신원 확인은 쓰지 않는다: 사람이 적은 값이 아니다.
  3. `<dut>.sim.toml`: `schema = 1` 한 줄. 규칙 없는 모델이라 쌍둥이는 타입이 선언한 기본 동작을 한다.
  4. `start.hbt`: 시작 테스트(아래).
  5. `.gitignore`: `.hbstudio/runs/` 한 줄. 설계 7장("프로젝트를 만들 때 `.hbstudio\runs\`를 git에서 빼는 줄을 넣는다")이고 예제와 같은 바이트다. 꾸러미 LB-N(ADR 0057)이 둘째 줄 `*.bench.local.toml`을 더했다: 벤치의 로컬 층(이 PC의 주소와 신원)을 git에서 뺀다.
  6. `.editorconfig`: 설계 6.10("새 프로젝트에는 `.editorconfig`가 들어가고")이다. 설계 6.2의 규칙만 적는다: `[*.hbt]`의 `indent_style = space`, `indent_size = 2`(들여쓰기는 공백, 도구는 2칸).
- **시작 테스트.** 고른 역할만 부르고 타입이 선언한 동사와 읽기만 쓴다. 역할의 안전 상태(타입의 고정된 `safe = { verb, confirm }`, 또는 역할이 고른 위치, 없으면 타입의 기본 위치)가 동사를 보내면, 그 역할마다 `<r>.<동사>` 한 줄과 `expect <r>.<확인 조건>` 한 줄이다. 확인 조건은 타입의 `confirm`을 역할 앞에 붙여 쓴 것이다(`expect main.output == off`). 그래서 판정 줄이 역할마다 하나이고, 모든 동작이 안전 쪽이다(`de_energize`). 위치가 아무것도 보내지 않는 역할(debugger의 기본 `leave`)과 안전 상태가 없는 타입의 역할은 부르지 않고 `uses` 줄도 없다. 판정 줄이 하나도 없으면 `시작 테스트가 확인할 안전 상태가 있는 역할이 없음`으로 거부한다(설계 6.7: 판정 줄이 없는 테스트는 판정 없음이다). 제목은 `Safe state`다.
- **자리(`new_project_place`).** 프로젝트 폴더는 `<폴더>\<이름>`이다: 사람이 폴더를 고르고 프로젝트에 이름을 준다(예제가 고른 폴더 아래에 만들어지는 것과 같은 자리). 파일 형식에 프로젝트 이름의 필드는 없다. 이름은 설계 6.2의 이름 꼴이다. 거부: `절대 폴더 경로 필요`, `프로젝트 이름 형식이 아님 {이름}: …`, `폴더 없음 · {폴더}`, `폴더가 아님 · {경로}`(파일이나 링크), `폴더가 비어 있지 않음 · {경로}`, 시스템 오류(`{경로} · {시스템의 글}`. 운영체제의 오류 코드가 없으면 `{경로} · 시스템의 글 없음`, 판정 J85). 없거나 빈 폴더만 받는다. 아무것도 쓰지 않는다. 배경 실행기에서 부른다.
- **쓰기(`create_new_project`).** 자리를 같은 규칙으로 다시 본다(그 사이 생긴 파일도 거부한다). 없는 폴더는 만들고, 파일마다 새 파일로 쓴다(`create_new`: 그 사이 생긴 파일을 바꾸지 않고 실패한다). 통째로 만들거나 아무것도 남기지 않는다(FR-ALL-19, 예제와 같다): 쓰지 못하면 이 호출이 만든 파일과, 이 호출이 만든 폴더면 그 폴더를 지우고 첫 원인을 돌려준다. 원래 있던 빈 폴더는 남는다. 숨은 저장은 없다: 마법사의 마지막 단계에서 사람이 [만들기]를 누를 때만 부른다.
  - **만든 것만 지움(꾸러미 BB-FG, BB-X-5·BB-X-9).** 파일과 지우기의 규칙은 예제와 같은 `made` 모듈이다(「작성 화면의 고침 (FX-UI1, 판정 96)」 절의 예제 만들기 항목). 만든 파일은 만들기가 끝날 때까지 열어 두고 읽기만 나눈다: 그동안 다른 작성자는 그 파일을 쓰거나, 이름을 바꾸거나, 다른 파일로 바꾸거나, 지울 수 없다(그 열기가 거부된다). 그래서 그 이름의 파일은 이 호출이 만든 것이다. 바이트를 다 쓰지 못한 파일도 만든 파일이다. 되돌리기는 만든 파일마다 그 파일의 핸들로(이름으로가 아니라, `hbs_files::rename_handle_no_replace`) 곁의 `<이름>.hbs-rollback`으로 옮기고, 같은 핸들로 삭제를 예약한다. 마지막 핸들이 닫히면 해당 파일이 지워진다. 다른 작성자가 쓰는 이름을 이름으로 지우지 않는다. 옮기거나 지우지 못한 파일은 남고, 첫 원인 뒤에 `남은 파일 {경로}: {원인}`(`Remaining file {path}: {cause}`, 남은 자리)으로 알린다. 원래 있던 빈 폴더에서도 그렇다: 같은 자리에 다시 만들면 `폴더가 비어 있지 않음 · {경로}`로 거부되고, 그 까닭이 앞 실패의 글에 있다. 이 호출이 만든 폴더를 지우지 못하면 `남은 폴더 {경로}: {원인}`(`Remaining folder {path}: {cause}`, 전에는 `남은 폴더 {경로 · 원인}`)이다. 예제와 같은 꼴이다. 원인 글은 시스템의 글이고 두 언어에서 같다.
- 시험: 이 크레이트의 `tests/new_project`의 `the_new_project_is_the_hand_reference`(손 기준 `fixtures/s9/new_project/`와 바이트로 같고 폴더에 그 여섯뿐), `the_types_offered_are_the_registrys_with_why_one_cannot_be_chosen`, `the_start_test_sends_each_role_to_its_declared_safe_state`, `the_writer_refuses_what_the_declarations_do_not_hold`, `the_place_is_an_absent_or_empty_folder`, `src/new_project/place.rs`의 단위 시험 넷(쓰기 실패 뒤 아무것도 남지 않음, 원래 있던 빈 폴더는 남음, BB-X-5의 `another_writers_file_is_not_removed`: 없던 폴더와 있던 빈 폴더에서 만들기 동안 다른 작성자가 만든 파일을 바꾸려 하면 거부되고 그 파일이 바이트 그대로 남음, BB-X-9의 `a_made_file_left_in_a_folder_that_was_there_is_named`: 있던 빈 폴더에서 쓰다 실패하고 지우지 못한 파일의 경로와 원인, 다시 만들기의 거부).

### 27.4 프로젝트

1. **상태.** `ProjectState`는 넷이다: `NoFolder`(연 폴더 없음), `Scanning { root, previous }`(훑는 중. `previous`는 같은 뿌리의 마지막 스냅샷이고, 처음 훑기이면 `None`), `Ready(스냅샷)`, `Failed { root, failure }`(뿌리를 나열하지 못함). `state()`는 바뀔 때까지 같은 `Arc`이고, 바뀔 때마다 `Changed(새 상태)`가 한 번 나온다. 쓰는 쪽은 `Scanning` 동안 `찾는 중`을 보이고 "폴더 없음"이나 "일치 없음"으로 보이지 않는다(FB-5, `ux.md` 2.1.3절).
2. **열기, 다시 훑기, 닫기.** `open_folder(root)`: 절대 경로가 아니면 `NotAbsolute`이고 아무것도 바뀌지 않는다. 그 밖에는 열린 폴더를 바꾸고, 상태가 곧바로 `Scanning`이 되고, 훑기가 끝나면 `Ready`나 `Failed`다. `rescan()`은 연 폴더를 다시 훑는다. 연 폴더가 없으면 `NoFolder`다. `close()`는 상태를 `NoFolder`로 하고 도는 훑기를 멈춘다. 걷기와 스냅샷 짓기(차례, 파일 목록)는 배경 실행기에서 돌고 다 지은 `Arc`만 전경에서 놓는다(PF-3).
3. **한 번에 하나.** 훑기는 한 번에 하나다. 도는 동안의 `open_folder`나 `rescan`은 취소 표지를 세우고(걷기가 항목마다 본다) 앞의 것이 멈춘 뒤에 시작한다. 그사이의 요청은 하나로 합쳐지고 마지막 요청이 이긴다. 멈춘 훑기의 결과는 지금 것으로 놓지 않는다(계획 G-10, I3).
4. **나열하는 것** [출발점] (계획의 OD-23). 뿌리 아래의 모든 폴더, 링크, 파일이다. 다만 이름이 `.`으로 시작하는 폴더와, 어느 깊이에서든 이름이 `target`이나 `runs`인 폴더는 나열하지도 들어가지도 않는다. 이름은 글자 그대로 견준다(`Target`은 나열한다). 폴더가 아닌 것은 이름과 상관없이 나열한다.
5. **링크.** 다른 자리를 가리키는 재해석 지점(접합점, 기호 링크. 항목의 `std::fs::FileType::is_symlink`가 참인 것)은 `Link`로 나열하고 따라가지 않는다. 그래서 위 폴더를 가리키는 링크가 같은 나무를 되풀이하지 않고, 다른 드라이브를 가리키는 링크가 폴더 밖을 훑지 않는다. 파일을 가리키는 링크도 `Link`이고 파일 목록에 들지 않는다. 링크를 문서로 여는 것은 문서 서비스의 일이다(정규 경로, 3.2절). 이름 대리가 아닌 재해석 지점(클라우드 파일 같은 것)은 보통의 폴더와 파일이다.
6. **차례** [출발점](계획 4.3의 7). 깊이 먼저: 폴더 항목 바로 뒤에 그 안의 항목이 온다. 한 폴더 안에서는 폴더, 링크, 파일의 차례이고, 묶음 안에서는 이름의 유니코드 스칼라를 하나씩 `char::to_lowercase`로 바꾼 줄로 견주고, 같으면 이름의 바이트(`OsStr::as_encoded_bytes`)로 견준다. 유니코드가 아닌 이름은 U+FFFD를 넣어 읽은 글로 견준다. 예: 폴더 `A`, 폴더 `a`(소문자가 같고 바이트 `A` < `a`), 폴더 `b`, 링크 `Ab`, 파일 `README.md`, 파일 `z.hbt`, 파일 `전원.hbt`.
7. **깊이 한도.** 뿌리 바로 안의 항목이 깊이 0이다. 걷기는 반복문으로 돈다(스레드 스택의 재귀가 없다). 깊이가 `limits.depth`인 폴더는 나열하되 들어가지 않고 `TooDeep { limit: limits.depth }`를 단다. 그래서 항목의 깊이는 한도를 넘지 않는다.
8. **읽지 못한 폴더.** 나열하지 못한 폴더는 `Unreadable(failure)`와 함께 남는다. 지우지 않는다(AGENTS 2.2). 뿌리 자체를 나열하지 못하면 `Failed`다.
9. **항목 한도.** 나열한 항목이 `limits.entries`개가 되었는데 더 있으면 훑기가 멈추고 `scan = Truncated { limit: limits.entries }`이다. 스냅샷에는 `limits.entries`개가 있다. 쓰는 쪽은 목록이 모자란다는 것을 보인다. 폴더 전체로 보이지 않는다.
10. **스냅샷(`ProjectSnapshot::new`, 본문은 행 a).** 항목이 계약의 차례인지 본 뒤 짓는다. 거절은 처음 틀린 항목의 번호와 함께다.
    - `Path`: 경로가 비었거나, 상대 경로가 아니거나, 보통 이름이 아닌 조각(뿌리, 드라이브, `.`, `..`)이 있다.
    - `Depth`: 깊이가 조각 수 빼기 하나가 아니다. 또는 그 앞에 나열한, 들어간 마지막 폴더 안에 있지 않다(파일, 링크, 문제가 있는 폴더 바로 뒤의 더 깊은 항목, 떠난 폴더 아래의 항목).
    - `Order`: 그 폴더 안의 앞 항목보다 뒤가 아니다(같은 이름 둘도).
    - `TooMany`: `u32`로 셀 수 없을 만큼 많다. 이 갈래는 시험하지 않는다(그만한 항목을 메모리에 지을 수 없다, RS-9).
    - `ScanState`와 문제 칸은 보지 않는다. 어느 문제가 어느 항목에 오는지는 훑기의 일이다. 파일 목록은 여기서 한 번 짓는다. 훑기가 배경 실행기에서 부르므로 목록도 전경 밖에서 지어진다.
11. **파일 목록(`files()`).** 찾기가 보이는 목록이다(계획 4.3의 14): 모든 `File` 항목을 항목의 차례로, 항목 번호, 이름(마지막 조각), 폴더(뿌리에서의 상대 폴더, 조각 사이 `/`, 뿌리이면 빈 글)와 함께. 유니코드가 아닌 조각은 U+FFFD로 보인다. 찾기에 드는 파일은 이 규칙이고 조립이 따로 고르지 않는다.
12. **입력 세대(`inputs()`).** [계획 G-11, 4.3의 9] 어느 문서든 `DocumentEvent::Saved`가 올 때마다, 훑기가 끝날 때마다, 폴더가 바뀌거나 닫힐 때마다 하나 오르고 `InputsChanged(새 값)`가 나온다. 디스크에서 읽은 파일이 바뀌었을 수 있음을 파생 값이 아는 길이다(행 b). 처음 값은 0이다. 다른 세대(스냅샷의 `generation`, 레지스트리 세대, 문맥 세대)와 견주지 않는다.
13. **스냅샷의 `generation`**은 그 스냅샷을 지은 훑기의 번호다. 한 `Project` 안에서 훑기마다 오른다.
14. **파일 감시가 없다**(`dependencies.md` 4). 다른 프로그램이 바꾼 것은 `rescan` 뒤에 보인다(조립의 명령 `프로젝트: 새로 고침`). 서비스는 `Created` 뒤와 만든 문서의 첫 저장 뒤에 스스로 다시 훑는다.
15. **`TestKey`**는 설계 6.7절이 파일 안의 테스트를 가리키는 이름이다: `id` 줄이 있으면 `Id`, 없으면 쓴 그대로의 제목 `Title`. 행 a2의 테스트 색인, 행 b의 개요, 이동(27.6)이 쓴다.
16. 파일 종류(`kind`), 테스트 색인(`index`), 저장 안 된 항목(`unsaved`)은 행 a2다(계획 4.3의 11, 12, 14, 27.16).

### 27.5 작업공간 상태

1. `WorkspaceContext`는 고른 DUT 프로필, 벤치, 대상을 쥔다. 셋 다 선택 사항이다: "고르지 않음"은 값이지 기본값이 아니다(설계 2장). 처음에는 셋 다 `None`이고 세대가 0이다. (본문은 행 a다.)
2. `set(dut, bench, target)`은 셋을 모두 바꾸고, 세대를 하나 올리고, `ContextEvent::Changed(새 스냅샷)`을 한 번 낸다. 같은 값으로 불러도 그렇다. `snapshot()`은 다음 `set`까지 같은 `Arc`다.
3. 2단계에는 이것을 고르는 화면이 없다(고르기는 4단계, `ux.md` 2.1절). 시험이 고른다. 경로는 확인하지 않는다: 있는지, 맞는 파일인지는 행 b의 분석이 읽을 때 드러난다.
   - 뒤에 바뀜: 3단계부터 화면이 고른다(main `5e0d66c`의 실행 설정. 상태 표시줄의 고르기는 main `a216431`). 기준 트리에서 `set`을 부르는 곳은 `hbs_view_run`의 `src/settings.rs`(실행 설정의 DUT 프로필과 대상)와 `src/launch.rs`(`choose_profile`), `hbstudio`의 `src/assembly_selection.rs`(`apply_wiring`, `choose_target`), `src/assembly_welcome.rs`(`open_example_project`, `open_new_project`, `setup_at`), `src/assembly.rs`(`leave_other_folder_choices`: 다른 폴더를 열면 그 폴더 밖의 선택을 지운다)다. 되살림(27.8.1)은 `src/assembly_window.rs`가 부르는 `finish_restore`가 `restore`로 한다. `set`이 경로를 확인하지 않는 것은 그대로다.
4. 행 b의 분석은 `ContextEvent`로 문맥이 바뀐 것을 안다(계획 4.3의 19).

### 27.6 공유 선택과 이동

1. `Navigator`는 작업공간 전체의 선택 하나를 쥔다: 문서, 줄(`LineId`, 편집을 넘어 안정, I2), 선택 사항인 바이트 범위와 그것을 잰 판, 그것을 놓은 보기의 표지. 처음에는 없다. (본문은 행 a다.)
2. **표지.** `new_tag()`는 그 `Navigator`가 전에 준 적 없는 표지를 준다. 보기 인스턴스마다 하나를 받는다. 그래서 같은 종류의 두 보기가 서로의 선택을 무시하지 않는다. 보기가 표지를 짓지 않는다(공개 생성자 없음).
3. `select(selection)`은 그것을 선택으로 하고 `SelectionChanged(그 Arc)`를 한 번 낸다. 쥔 것과 같아도 그렇다. 자기 표지가 든 `SelectionChanged`를 받은 보기는 무시한다. `revision`이 자기 글보다 낡았으면 `line`만 쓴다.
4. `go_to(request)`는 `Requested(request)`를 낸다. 선택을 바꾸지 않고 아무것도 열지 않는다. 조립이 문서를 열거나 활성으로 하고 그 보기의 드러내기를 부른다(계약 28, 49). `Start`, `Line`, `Range`는 분석이 필요 없다(`Range`의 판이 보기의 지금 판이 아니면, 보기는 그 시작의 줄로 옮길 수 있으면 그 줄을 드러내고 아니면 알린다). `Test(key)`는 보기가 **지금** 분석에서 찾는다. 그런 분석이 아직 없으면 드러내기가 기다린다. 문서는 언제나 열린다(계획 4.3의 26).
5. 되돌리기와 다시 하기 뒤의 캐럿은 `ux.md` 4.2절 그대로다(GD-12 a). 공유 선택은 이력 걸음과 함께 저장되지 않는다. 1단계의 "그때 바꿀 수 있다"는 2단계에 바꾸지 않는 것으로 닫는다(계획 4.3의 27).

### 27.7 설정 읽기

1. **파일.** 로밍 폴더(`AppFolders::roaming`)의 `settings.toml`(`SETTINGS_FILE`) 하나다. 층은 하나다: 기본값과 사용자의 파일(`quality-rules.md` 2장). [OD-16]
2. **읽는 때.** 시작할 때(`new` 뒤 곧바로)와 `reload`일 때(설정 창이 열릴 때, 그 파일을 문서로 저장한 뒤). 배경 실행기에서 읽는다. 폴링하지 않는다(PF-4). 읽기가 끝나면 `Changed(새 스냅샷)`이 한 번 나온다. 읽기가 도는 동안의 `reload`는 그 뒤에 한 번 더 읽는다(합쳐진다).
3. **처음 스냅샷(`new`, 본문은 행 a).** 폴더가 있으면 첫 읽기가 끝날 때까지 `file = NotRead`, 모든 값 `Unknown`, 경로 키 `NotChecked`, 모양 키 `NotAPathKey`다(fixture `snapshot_not_read()`). 폴더가 없으면(`Err(FolderError)`) 읽을 수 없으므로 `file = NoFolder(error)`, 모든 값 `Unknown`, 경로 키 `Unavailable(SettingError)`이고 읽기도 사건도 없다. 둘 다 `stored`는 모두 `Yes`, `unknown`은 비었고 `changed_on_disk`는 거짓이다.
4. **읽은 결과의 `file`.** 폴더에 그 파일이 없으면 `Missing`(모든 값 `Unset`). 크기가 `SETTINGS_MAX_BYTES`보다 크면 `TooLarge { size, limit }`이고 해석하지 않는다. 읽지 못하면(잠김, 권한) `Unreadable(failure)`. 1단계의 `hbs_files::parse_toml`이 거절하면(구문 오류, 같은 키 둘, UTF-8이 아닌 바이트) `Broken(BrokenFile)`. 그 밖은 `Read`다.
5. **쓸 수 없는 파일**(`Broken`, `Unreadable`, `TooLarge`, `NoFolder`). 모든 값이 `Unknown`이지 `Unset`이 아니다: 사용자가 적은 것을 모르므로 기본값을 사용자가 고른 값처럼 보이지 않는다. 경로 키는 `Unavailable(SettingError)`이지 `Unavailable(Empty)`가 아니다(ST-6, FB-5). `unknown`은 비었다. `Missing`은 "폴더를 보았고 그런 파일이 없다"뿐이다.
6. **`BrokenFile`.** 해석기가 준 범위(`range()`)와 글(`detail()`)을 갖는다. 둘 다 해석기의 것이고 계약 16의 것이 아니다(`hbs_files.md` 3.1절 3번). 그래서 행 a에서 `BrokenFile`의 같음은 언제나 참이었고 스냅샷의 비교는 그것을 보지 않았다. 글은 보이되 아무도 뜻을 읽지 않는다. 행 a2가 계약 23의 규칙으로 줄, 칸, 발췌를 주는 접근자를 더했고, 그 뒤 같음은 발췌의 줄과 칸을 견준다(27.21).
7. **값의 해석**(`Read`일 때. 뿌리 표의 키만 본다). 키는 `SETTING_KEYS`의 파일 키와 글자 그대로 견준다.

   | 설정 | 받는 TOML 값 | `Set` | `Invalid`의 까닭 |
   |---|---|---|---|
   | 경로 다섯(번호 2~5, 9) | 글 | 절대 경로(`Path::is_absolute`)이면 `Path(글)`. 글은 탈출을 푼 것이다 | 절대 경로가 아니면(빈 글도) `NotAbsolutePath`, 글이 아니면 `WrongType` |
   | 테마 모드(6) | 글 | `THEME_MODE_WORDS`의 낱말과 글자 그대로 같으면 `Mode` | 다른 낱말이면(`Dark`도) `UnknownWord`, 글이 아니면 `WrongType` |
   | 단추 입체감(12) | 글 | `flat`, `bevel`, `soft_shadow`, `gradient`면 `Depth` | 다른 낱말이면 `UnknownDepth`, 글이 아니면 `WrongType` |
   | 글꼴 크기 둘(7, 8) | 정수 | `FONT_PX_MIN..=FONT_PX_MAX`(12~24)이면 `Px` | 범위 밖이면 `OutOfRange { min: 12, max: 24 }`, 정수가 아니면(부동소수 `15.5`, 글 `"16"`) `WrongType` |
   | 화면 언어(10) | 글 | en과 ko를 각각 English와 Korean으로 읽는다 | 다른 철자는 UnknownLanguage, 글이 아니면 WrongType |
   | AI 조작을 승인 없이 진행(11) | 참·거짓 | `true`, `false`를 `Flag`로 | 참·거짓이 아니면(글 `"true"`, 정수, 표, 배열) `WrongType`(AIC-S, 「AI 조작의 승인」) |

   - 키가 없으면 `Unset`이다. `Invalid`의 `raw`는 파일에 쓴 그 값의 글이다: 트리가 준 값의 범위의 바이트(따옴표를 포함한다. 머리 표 `[theme_mode]`이면 그 머리).
   - 잘못된 모양 값(6, 7, 8, 10, 12)은 쓰는 쪽이 `quality-rules.md` 2장의 기본값(One Dark, UI 14, 내용 15, 영어, 은은한 그림자)으로 그리고, 원문 값과 까닭과 기본값으로 그린다는 것을 고쳐질 때까지 보인다(3장 FB의 예외 하나). 경로 설정에는 적용하지 않는다: 그 쓰임은 `Unavailable(SettingError)`다. 서비스는 잘못된 값을 스스로 고쳐 쓰지 않는다.
8. **모르는 키.** 표 밖의 뿌리 키는 지우지 않고 파일의 차례로 `unknown`에 든다(`key`와 `raw`, 위와 같은 원문). 쓰는 쪽은 `이 버전이 모르는 설정`으로 보인다(`ux.md` 11절).
9. **경로의 쓰임(`paths`).** 모양 키는 언제나 `NotAPathKey`다. 경로 키는 값이 `Set`이면 그 경로에 대한 물음 하나(배경 실행기의 `std::fs::metadata`. 읽기마다 한 번, 폴링 없음)가 답하기 전까지 `NotChecked`이고, 답한 뒤 파일이면 `Usable`, 없으면 `Unavailable(Missing)`, 파일이 아니면 `Unavailable(NotAFile)`, 물음이 실패하면 `Unavailable(Io(failure))`다. 값이 `Unset`이면 `Unavailable(Empty)`, `Invalid`이면 `Unavailable(SettingError)`이고, 둘 다 물음이 필요 없어 읽기의 스냅샷에 바로 든다. 답이 오면 `Changed`가 다시 나온다. PATH를 찾지 않고 아무것도 띄우지 않는다. 그 파일이 맞는 프로그램인지는 모르고 주장하지 않는다(ST 표, `ux.md` 11절).
10. **`stored`와 `changed_on_disk`.** 읽기만 하는 행 a에서 `stored`는 모두 `Yes`이고 `changed_on_disk`는 거짓이다. 쓰기(행 a2, 27.20)가 이것을 바꾼다: 쓰는 동안 `Writing`, 쓰지 못하면 `No(WriteRefusal)`, 디스크의 파일이 바뀌었으면 `changed_on_disk`. 다시 읽기는 둘을 처음으로 돌린다.
11. **두 쓰는 쪽**(OD-38). 이 파일은 설정 창(`Settings::set`, 행 a2)과 문서로 연 편집기 둘이 쓴다. 둘 다 쓰기 전에 견준다: 설정의 쓰기는 마지막으로 읽었거나 쓴 바이트와 다르면 쓰지 않고(`changed_on_disk`), 문서의 저장은 `ChangedOnDisk`다. 문서가 저장되면 조립이 `Settings::reload`를 부른다.
12. **잘못된 값이 있을 때의 쓰기**(OD-42). 파일에 잘못된 값이 하나 있어도 다른 키는 쓸 수 있다(행 a2): 쓰기는 그 키의 바이트만 바꾸므로 잘못된 값의 바이트는 그대로다. `ux.md` 11절의 "고치기 전에는 파일을 덮어쓰지 않는다"는 잘못된 값과 깨진 파일의 바이트를 바꾸지 않는다는 뜻이다. 깨진 파일과 읽지 못한 파일에는 아무것도 쓰지 않는다.
13. **파일의 키** [출발점]. `SETTING_KEYS`의 둘째 칸이다: `claude_path`, `codex_node_path`, `codex_entry_path`, `copilot_path`, `theme_mode`, `ui_font_size`, `content_font_size`, `codex_cli_path`, `language`, `agent_operations_without_approval`, `button_depth`. 계획과 `quality-rules.md`는 설정과 번호만 정했고 파일의 키는 이 계약이 정했다(`SettingKey`의 이름을 snake case로 쓴 것, 27.13).

### 27.8 UI 상태

1. **파일.** 로컬 폴더(`AppFolders::local`)의 `ui-state.json`(`UI_STATE_FILE`) 하나다. 담는 것: 셸의 배치 글(그대로. 여기서는 뜻을 모른다), 셸이 거절한 배치 글(`layout_rejected`), 최근 폴더(가장 최근 것이 먼저, `RECENT_FOLDERS_MAX`개까지, 한 폴더는 한 번), 세션(연 폴더, 열린 문서의 경로를 탭의 차례로 `SESSION_TABS_MAX`개까지, 활성 문서의 경로, 그리고 FX-AUTH부터 프로젝트 폴더마다의 마지막 선택, 27.8.1. 판 2부터 문서마다의 캐럿과 스크롤), 판 2부터 탐색의 펼침과 끌어 바꾼 열 폭(「꾸러미 UXR-WORK」), 판 3부터 폴더마다의 중단점(「꾸러미 UXR-W3M」). 저장 안 된 글은 담지 않는다(`ux.md` 2.1.1절). [OD-18]
2. **글의 꼴(`ui_state_to_text`, 본문은 행 a).** JSON 한 줄이고 끝에 줄바꿈이 없다. 멤버는 이 차례다(판 2가 더한 멤버의 꼴은 아래 「꾸러미 UXR-WORK」, 판 3의 것은 「꾸러미 UXR-W3M」): `version`(수 3, `UI_STATE_VERSION`), `layout`, `layout_rejected`, `recent_folders`, `session`(`folder`, `open`, `active`, 빈 목록이 아닐 때만 쓰는 `choices`(27.8.1), `places`), `expansions`, `columns`, `breakpoints`. 기본값이 아닌 `conversation_choices`는 그 앞에 온다. 없는 값은 `null`이다. 경로는 JSON 글이다. ASCII가 아닌 글은 그대로 쓰고, 따옴표와 역빗금은 JSON의 탈출로 쓴다. 손으로 쓴 예가 시험의 자료 파일 `surface/contract27/ui_state/v3.json`이다. 유니코드가 아닌 경로는 JSON 글이 될 수 없어 `Err(PathNotUnicode(그 경로))`이다(처음 것 하나). 상태는 준 그대로 쓴다: 상한을 지키는 것은 부르는 쪽의 의무이고(27.9), 상한을 넘은 글은 읽을 때 거절된다.
3. **읽기(`ui_state_from_text`, 본문은 행 a).** 차례대로 본다.
   1. 바이트가 `UI_STATE_MAX_BYTES`보다 많으면 `TooLarge { size, limit }`이다. 해석하지 않는다.
   2. `version` 멤버만 읽는다(다른 멤버는 건너뛴다). 글은 JSON 객체 하나여야 하고 `version`이 꼭 한 번 있어야 한다. 그 값이 정수로 쓴 수 3(`UI_STATE_VERSION`)이 아니면 `Version { found }`이다. `found`는 그 값의 JSON 글이다(`1`, `2`, `"3"`, `3.0`, `null`, `0`).
   3. 글 전체를 판 3의 구조로 읽는다. 모든 멤버가 있어야 하고(선택 멤버 `choices`와 `conversation_choices`만 빼고. 없는 값은 `null`로 쓴다), 모르는 멤버와 두 번 쓴 멤버는 어느 깊이에서든 거절하고, 멤버의 차례와 공백(CR, LF 포함)은 상관없다. `recent_folders`가 `RECENT_FOLDERS_MAX`개보다 많거나, 한 폴더가 두 번 있거나(`Path`로 같음. `C:\a`와 `C:/a`는 같다), `open`이 `SESSION_TABS_MAX`개보다 많으면 거절한다. 객체 뒤의 글과 UTF-8이 아닌 바이트도 거절한다. 거절은 모두 `Malformed { line, column }`이다. 자리는 `serde_json`이 읽기를 멈춘 곳이다(줄은 1부터, 칸은 1부터 센 바이트). 두 번 쓴 멤버와 모르는 멤버에서는 그 멤버의 줄이다(27.12의 확인할 것 9).
   - `active`가 `open`에 드는지는 보지 않는다. 세션의 경로는 다음 시작에 없을 수도 있고 조립이 하나씩 열며 다룬다(27.9).
4. **불러오기(`load`).** 시작할 때 한 번 부른다. 배경 실행기에서 읽고 `Loaded(UiStateLoad)`로 답한다. 폴더가 없으면 `NoFolder`, 파일이 없으면 `Missing`, 읽지 못하면 `Unreadable`이다. 읽은 글을 3으로 받지 않으면 그 파일을 그 자리에서 덮어쓰지 않는다: 옆의 `ui-state.rejected-<n>.json`으로 이름을 바꾸고(`n`은 그 이름의 파일이 없는 가장 작은 양의 정수) `Rejected { kept_as: Some(새 경로), reason }`이다. 이름 바꾸기가 실패하면 `kept_as: None`이다. 너무 큰 파일은 크기를 보고 읽지 않은 채 같은 길이다.
5. **쓰기(`save`).** 한 번에 하나다. 도는 쓰기가 있으면 새 상태는 기다리고, 기다리는 더 낡은 상태를 바꾼다(가장 새 것만 쓴다). `load`의 답이 오기 전의 `save`도 그 답을 기다린다. 쓰기는 문서 저장의 임시 파일과 바꾸기 걸음을 쓴다(3.7절. 끊겨도 옛 파일이나 새 파일이 남고 잘린 파일은 남지 않는다). 쓰기마다 답이 하나다: `Saved`, `SaveFailed(Io(failure))`, `SaveFailed(Text(PathNotUnicode))`(아무것도 쓰지 않음), 또는 `SaveRefused`. `Rejected { kept_as: None }`, `Unreadable`, `NoFolder` 뒤에는 이 프로세스에서 아무것도 쓰지 않고 모든 `save`가 `SaveRefused`다: 그 자리의 원래 파일이 남는다.
6. **`idle()`**은 도는 쓰기도 기다리는 쓰기도 없을 때 참이다. 조립은 창을 닫기 전에 UI 상태 쓰기의 답을 기다린다(계획 7.4의 6). 기다림은 답 사건으로 끝난다. 타이머가 없다.
7. **조립이 보이는 것.** `Missing`, `Loaded`, `Saved` 밖의 모든 결과는 알림이다(계약 49의 메시지 항목). 답이 싣지 못하는 둘째 원인(옮기지 못한 까닭, 실패한 쓰기의 걸음과 남은 임시 파일)은 행 a2가 저장소의 접근자로 더했다(27.22).
8. **`layout_rejected`**(계획 4.3의 36). 셸이 불러온 파일의 배치 글을 거절하면(`hbs_shell.md` 48.11) 조립이 그 글을 바꾸지 않고 여기에 넣고 저장마다 다시 쓴다. 거절된 글은 버린 것이 아니다. 그 시작에서 한 번 보인다.
9. **`version`과 정책.** 멤버 이름 `version`은 `tools/policy/wire-keys.txt`의 이름이다. 제품 코드는 파생 구조라 그 글자 리터럴이 없고, `version` 멤버를 담은 시험의 글은 모두 자료 파일이다(결정 8절. 정책은 고치지 않았다).

#### 27.8.1 프로젝트 폴더마다의 마지막 선택 (꾸러미 FX-AUTH, 판정 97, FR-UXA-50, FR-GAP-21)

앱을 다시 띄우면 프로젝트 폴더마다 마지막 DUT 프로필, 벤치 파일, 대상이 되살아난다. 설정이 아니다(새 설정 키가 없다). 암묵적 선택 없음(설계 1장 원칙 7)과 부딪치지 않게 되살린 사실을 보인다.

1. **UI 상태의 자리.** `SessionState::choices: Vec<ProjectChoices>`(`folder`, `dut`, `bench`, `target`)다. 가장 최근 것이 먼저, 한 폴더는 한 번, `PROJECT_CHOICES_MAX`(16)개까지다. 글에서는 `session`의 넷째 멤버 `choices`이고 원소는 `folder`, `dut`, `bench`, `target`의 차례로 모두 쓴다(없는 값은 `null`, 대상은 `"simulation"`이나 `"bench"`). 선택 멤버다(`conversation_choices`와 같은 길. 판 1에서 들어왔고 판 3에서도 같다): 빈 목록은 쓰지 않고, 멤버가 없는 글(FX-AUTH 앞의 모든 글)은 빈 목록으로 읽는다. 상한을 넘거나 한 폴더가 두 번이거나 대상이 그 두 낱말이 아니면 27.8의 3처럼 `Malformed`다. 손으로 쓴 예는 시험의 자료 파일 `fx_auth/choices.json`이다. 세션이 없으면(연 폴더 없이 끝냄) 기억도 쓰지 않는다.
   - 이 자리를 `UiState`의 새 필드로 두지 않은 까닭: `UiState`를 짓는 범위 밖의 시험(`hbstudio`의 `fx_ui1`, `lang`, `scenario`, `surface`)이 깨진다(FX-AUTH 보고).
2. **기억(`WorkspaceContext`).** `remembered()`, `set_remembered(목록)`(시작에서 읽은 차례대로, 두 번 나온 폴더는 처음 것, 상한까지), `remember(ProjectChoices)`(그 폴더의 것을 맨 앞에 두고 같은 폴더의 옛것을 지우고 상한을 넘는 가장 오랜 것을 버린다. DUT 프로필도 벤치 파일도 없는 선택은 되살릴 것이 없어서(대상만으로는 되살리지 않는다) 그 폴더를 목록에서 빼기만 한다: 아무것도 고르지 않은 폴더가 다른 폴더의 기억을 밀어내지 않는다). 사건을 내지 않는다.
3. **되살림 표시.** `ContextSnapshot::restored: Restored { dut, bench, target }`. `restore(dut, bench, target)`는 `set`과 같고(세대 하나, `Changed` 하나) 준 선택마다 표시를 단다. `set`은 값이 그대로인 선택의 표시만 남긴다. 그래서 사용자가 고른 선택에는 표시가 없다.
4. **되살리기.** `open_project(root)`는 연 폴더가 바뀌었음을 알린다. 지난번과 같은 폴더면 아무것도 묻지 않고 `None`이다. 다른 폴더이고 그 폴더의 기억에 파일이 있으면 `RestoreRequest`를 준다. 부르는 쪽은 `RestoreRequest::check()`를 배경 실행기에서 부른다(막는 IO: 파일마다 `metadata`와 읽기 열기). 그 답을 `finish_restore(check)`가 받는다.
   - 그 사이 다른 폴더를 열었거나 선택이 바뀌었으면(세대) 아무것도 바꾸지 않고 빈 목록이다. 사용자의 선택을 늦은 되살리기가 덮지 않는다.
   - 그 밖에는 파일이고 읽기로 열리는 것만 되살린다(`restore`). 대상은 기억한 파일을 모두 되살렸고 하나 이상일 때만 되살린다(폴더를 바꿀 때 대상을 남기는 규칙과 같다).
   - 되살리지 않은 파일마다 `NotRestored { folder, file, path, fault }`를 돌려준다. `fault`는 `Missing`(없음), `NotAFile`(파일이 아님), `Io(IoFailure)`(시스템의 원인)다. 그 선택은 `선택 안 됨`으로 남고 다른 것을 대신 고르지 않는다.
5. 조립이 이것을 잇는 길(언제 기억하고 언제 묻는지, 상태 표시줄과 알림)은 `hbstudio.md` 49.10.1이다.

### 27.9 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 서비스 여섯(`Documents`, `Project`, `WorkspaceContext`, `Navigator`, `Settings`, `UiStateStore`)은 gpui 엔티티이고, 불변 `Arc` 스냅샷을 주고, 바뀐 것을 사건으로만 알리고, `cx.notify()`를 부르지 않는다(OD-15, RS-1). IO는 배경 실행기에서, 상태 변경은 전경에서만 한다(PF-3). 늦게 온 배경 결과가 지금 상태와 맞지 않으면 버리고 지금 것으로 놓지 않는다(계획 G-10, I3).
  - 뒤에 바뀜: 4단계에 더한 엔티티 `SetupWrite`(벤치 설정 마법사의 두 파일 쓰기, 「[벤치 설정의 두 파일 쓰기](#벤치-설정의-두-파일-쓰기)」)는 이 여섯에 들지 않는다. 바뀔 때마다 `SetupWriteEvent::Changed`를 내고 `cx.notify()`도 부른다(main `a216431`). 이 크레이트에서 `cx.notify()`를 부르는 엔티티는 그것 하나다. 쓰는 쪽(`hbs_view_bench`의 `src/setup.rs`)은 사건을 구독한다.
- 사용자가 보지 않은 디스크의 판을 덮어쓰지 않는다. 새 문서는 파일을 쓰지 않는다. 다시 읽기는 되돌릴 수 있다. 실패한 저장의 남은 임시 파일은 숨지 않는다(`leftover`).
- 모르는 것은 값이다: `Scanning`, `NotRead`와 `Unknown`, `NotChecked`, `Truncated`, `Unreadable`, `TooDeep`, `Link`. 0, 빈 목록, 기본값, "없음"으로 바꾸지 않는다(FB-5).
- 프로젝트 스냅샷의 항목은 계약의 차례이고(`new`가 본다), 파일 목록은 그 차례다.
- UI 상태의 글은 판 1의 값을 잃지 않는다: 경로가 유니코드이고 상한 안인 상태 `s`에 대해 `ui_state_from_text(ui_state_to_text(&s)?.as_bytes()) == Ok(s)`.
- 한도는 모두 코드 상수다(RS-5): `ScanLimits::PRODUCT`, `SETTINGS_MAX_BYTES`, `UI_STATE_MAX_BYTES`, `RECENT_FOLDERS_MAX`, `SESSION_TABS_MAX`. 설정이 아니다(ST-3).
- 프로세스를 띄우지 않고, PATH를 찾지 않고, 환경 변수를 읽지 않는다.

**호출자의 의무.**

- 서비스의 바뀜은 사건을 구독해 안다. `cx.observe`를 쓰지 않는다(OD-15).
- `open`, `create`, `open_folder`에는 절대 경로를 준다.
- `save_with(Overwrite { seen })`는 사용자가 `ChangedOnDisk`의 물음에 `덮어쓰기`를 고른 뒤에만, 그 물음이 보인 판 `seen`으로 부른다. `ChangedOnDisk`가 다시 오면 다시 묻는다.
- 문서와 탭은 `DocumentId`로 묶는다. 두 철자의 경로가 두 문서라고 보지 않는다(3.2절).
- 보기는 `Navigator::new_tag`로 받은 표지를 쓰고 자기 표지가 든 선택 사건은 무시한다.
- 잘못된 모양 설정은 기본값으로 그리고 그 사실을 보인다. 경로 설정의 쓰임은 `paths`로 본다. `Unknown`을 `Unset`처럼 보이지 않는다.
- `UiStateStore::save`에 주는 상태는 상한을 지킨다: 최근 폴더는 `RECENT_FOLDERS_MAX`개까지 한 폴더 한 번, 열린 문서는 `SESSION_TABS_MAX`개까지. 넘은 상태는 쓰이지만 다음 시작에 거절되어 옆으로 옮겨진다.
- 셸이 거절한 배치 글은 `layout_rejected`에 넣어 다시 쓴다(27.8의 8).
- 창을 닫기 전에 `writes_running() == 0`과 UI 상태의 답을 사건으로 기다린다(계약 49).
- `AppFolders`의 경로를 기록이나 fixture에 넣지 않는다(private 값, AGENTS 4). 시험은 스크래치 폴더를 준다.
- 서비스는 전경에서 부른다. 서비스의 update 안에서 같은 서비스를 다시 읽거나 update하지 않는다(5절 9번).

**호출자가 가정하면 안 되는 것.**

- 엔티티가 `notify`를 부른다. `cx.observe`만으로 바뀜을 본다.
- `Project`나 `Documents`가 다른 프로그램이 한 바뀜을 안다.
- `ProjectSnapshot::entries`가 폴더 전체다(`scan`을 본다). `NoFolder`와 `Scanning`이 같다. `Link`를 따라갔다. 파일 목록에 링크가 든다.
- `open`이나 `create`에 준 경로가 문서의 정규 경로다. 두 철자가 두 문서다.
- `create`가 파일을 썼다. `reload`가 이력을 버리거나 저장으로 센다. `Overwrite`가 아무도 묻지 않은 판을 바꾼다.
- `DiskVersion`이 경로, 크기, 시각을 담는다.
- `Usable` 경로가 동작하는 에이전트다. `Unset`과 `Unknown`이 같다. 보인 값이 파일에 있다(`stored`를 본다).
- `BrokenFile`의 범위와 글이 판마다 같다. 같음이 그것을 견준다.
- 세션의 경로가 다음 시작에 아직 있다. `active`가 `open`에 든다.
- `AppFolders`의 값을 기록하거나 fixture에 넣어도 된다.
- 선택 사건이나 `Requested`가 지금 판의 것이다. 견준다.
- 세대(스냅샷, 입력, 문맥, 행 b의 레지스트리)를 서로 견줄 수 있다.
- stub이 무엇을 답한다(27.11). 그 답에 기대지 않는다.

### 27.10 fixture, 시험 대상, 사례 목록

**fixture**(`src/fixtures/`, 7절의 규칙 그대로. 행 a가 썼고 물결 꾸러미는 고치지 않는다. 다른 크레이트가 읽는 것만 둔다, 계획 G-15).

| 값 | 담은 것 | 읽는 쪽 | 성질의 시험(`fixture/contract27.rs`) |
|---|---|---|---|
| `PROJECT_FILES`, `PROJECT_EMPTY_FOLDERS`(`project.rs`) | 지어낸 작은 프로젝트: 상대 경로(조각 사이 `/`)와 바이트 여섯. 뿌리의 `README.md`, `id`와 `tags` 줄이 없는 `tests/boot.hbt`, 한글과 공백이 든 폴더의 `tests/전원 시험/power cycle.hbt`(`id`와 `tags` 줄이 있다), 나열하지 않는 폴더 셋(`.hbstudio`, `target`, 깊이 1의 `runs`)에 하나씩, 빈 폴더 `drafts` | `hbs_workspace`(S2-G3, S2-G3b), `hbs_view_explorer`(S2-G5), `hbstudio`(S2-G7) | 경로의 꼴, 한글과 공백의 폴더, 점 폴더와 `target`과 `runs`, `.hbt` 둘 가운데 하나만 `id`와 `tags`를 가짐, LF 글, 빈 폴더가 비었음 |
| `snapshot_small()`, `PROJECT_ROOT`(`project.rs`) | 위 프로젝트를 다 훑은 스냅샷을 손으로 쓴 것: 뿌리 `C:\hbs-fixture\프로젝트 폴더`(아무도 열지 않는다), 세대 1, `Complete`, 항목 여섯(`drafts`, `tests`, `tests\전원 시험`, 그 안의 `power cycle.hbt`, `tests\boot.hbt`, `README.md`), 파일 셋 | 같다 | 항목의 집합이 나열 규칙(27.4의 4)의 작은 모형과 같음, 차례는 `new`가 받음, 파일 목록 |
| `SETTINGS_*` 일곱과 `SettingsCase`, `settings_cases()`(`settings.rs`) | 설정 글(LF, TOML)과 그 읽기가 주는 스냅샷: 키 열한 개 모두(`all_keys`), 주석과 모르는 키(`comments_unknown`), 모르는 모드 낱말(`invalid_mode`), 범위 밖의 글꼴 크기 둘(`font_out_of_range`), 틀린 타입 넷과 상대 경로(`wrong_types`), 같은 키 둘(`duplicate_key`), 닫히지 않은 글(`syntax_error`). 스냅샷은 읽기 뒤 첫 `Changed`의 것이다: 값이 있는 경로 키는 `NotChecked` | `hbs_workspace`(S2-G3), `hbs_view_settings`(S2-G6), `hbstudio`(S2-G7) | LF 글, 이름 붙은 성질(키 열한 개의 차례, 주석, 모르는 키, 겹친 키, 거절됨), 스냅샷이 1단계 TOML 트리 위에서 27.7 규칙의 작은 모형과 같음, 모든 잘못의 까닭이 나옴 |
| `snapshot_not_read()`(`settings.rs`) | 폴더가 있는 서비스의 첫 읽기 전 스냅샷 | 같다 | 모든 값 `Unknown`, 경로 키 `NotChecked` |

- 깨진 두 글의 기대 스냅샷의 `BrokenFile`은 `BrokenFile::new`로 지어 발췌가 없다. 행 a에서는 같음이 언제나 참이라 비교에 들었다. 행 a2부터 같음은 발췌의 줄과 칸을 견주므로(27.21), 읽은 스냅샷과 견줄 때는 `file`을 빼고 견준다(S2-G3의 시험이 그렇게 한다). 계약 23의 규칙으로 기대하는 줄, 칸, 발췌는 행 a2의 `settings_write.rs`의 `broken_cases()`다(27.24).
- fixture에는 실제 경로, 사용자 이름, 이 PC의 폴더가 없다. 경로는 `C:\hbs-fixture\…`의 지어낸 것이다.

**시험 대상**(`tests/hbs_workspace.rs`의 모듈).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `surface/contract27/` | 동작하는 것(27.11): 값 타입과 trait, 상수와 표(사본 시험과 근거 시험: `SETTING_KEYS`를 `include_str!`로 읽은 `quality-rules.md` 2장의 표와, 글꼴 범위와 기본값을 `hbs_ui.md`와, 설정 파일 이름을 `ux.md` 11절과 견준다), `DiskVersion`, `ProjectSnapshot::new`의 받음과 거절과 파일 목록, `writes_running`, 작업공간 상태와 이동, `BrokenFile`, `Settings::new`, UI 상태의 글(옆의 자료 파일), 확인할 것 2, 6, 9, 10의 탐침 | 행 a |
| `fixture/contract27.rs` | fixture의 성질(위 표) | 행 a |
| `documents/save.rs` | 바뀐 두 곳(27.1) | 행 a |
| `support` | 더한 것: `Scratch::root`, 아무 엔티티의 사건 기록기 `Recorder<E>`, `PROJECT_FILES`의 폴더를 스크래치에 쓰는 `write_project`, 스크래치의 앱 폴더 `app_folders`. 그 시험은 `support/checks.rs` | 행 a. 물결 꾸러미는 고치지 않는다 |
| `documents2`, `project`, `settings`, `ui_state`, `navigate` | 행 a: 단계 표지를 보는 시험(`navigate`는 빈 모듈). S2-G3: 아래 사례 목록 | S2-G3 |

**사례 목록.** S2-G3이 시험으로 쓴다(계획 G-15: 바이트는 S2-G3이 쓴다). 파일은 `hbs_testkit::scratch_dir` 아래에 쓴다.

- **프로젝트 훑기**(`project`): `PROJECT_FILES`와 `PROJECT_EMPTY_FOLDERS`를 쓴 폴더의 훑기가 `snapshot_small()`의 항목과 파일 목록을 줌(뿌리와 세대 밖). 차례: 한글, 공백, 대문자와 소문자, 소문자로 같은 두 이름(바이트로 가림). 점 폴더, `target`과 `runs`(깊이 0과 그 아래. `Target`은 나열), 빈 폴더. 읽지 못한 폴더(`Unreadable`, 남음). 위 폴더를 가리키는 링크와 파일을 가리키는 링크(따라가지 않음, 파일 목록에 없음. 27.12의 확인할 것 6: 수단이 올 때까지는 항목의 파일 종류를 `EntryKind`로 옮기는 크레이트 안의 함수를 소스 안 시험으로 보고, 실제 링크로 "따라가지 않음"은 시험하지 않았다고 적는다). 작은 `ScanLimits`로 항목 한도(`Truncated`, 그 개수)와 깊이 한도(`TooDeep`, 들어가지 않음, 한도 0). 훑는 동안의 둘째 요청(합쳐짐, 멈춘 결과를 놓지 않음). `previous`가 있는 `Scanning`(다시 훑기)과 없는 것(처음). `NotAbsolute`, 폴더 없는 `rescan`(`NoFolder`), 없는 뿌리(`Failed`), `close`. `inputs`가 `Saved`, 훑기의 끝, 폴더의 바뀜과 닫힘마다 오르고 `InputsChanged`가 나옴. `Created`와 만든 문서의 첫 저장 뒤의 다시 훑기.
- **문서**(`documents2`): `create`의 각 `CreateFailure`(`Exists`: 파일과 폴더, `ParentMissing`, `AlreadyOpen`: 다른 철자의 같은 파일, `Io`), 상대 경로(`NotAbsolute`, 요청 없음), 저장할 때까지 `dirty`, 파일을 쓰지 않음, 첫 저장 전에 생긴 파일(빈 파일도 `ChangedOnDisk`), 없는 채 첫 저장(새로 씀). `reload`의 바이트, `dirty` 거짓, 되돌리기로 앞 글과 다시 하기, `Changed`의 원인 `Reload`와 그 뒤의 `Reloaded`, 바이트가 같을 때(이력 걸음 없음, `Reloaded`만), 저장 중(`Saving`), 없는 id, 실패(`ReloadFailed`: 없는 파일, 한도를 넘는 파일, UTF-8이 아닌 파일. 아무것도 바뀌지 않음). `ChangedOnDisk`가 그 판을 실음. 본 판의 `Overwrite`(씀), 그 사이 또 바뀐 디스크의 `Overwrite`(쓰지 않음, 새 판), 파일 없음을 본 판. 실패하는 걸음마다 `leftover: None`. 한글과 공백이 든 경로. BOM, CRLF, 섞인 줄바꿈, 끝 줄바꿈 없음, UTF-8이 아닌 파일, 길이로 적은 `DOCUMENT_MAX_BYTES + 1` 바이트 파일(다시 읽기에서). `save_with`의 저장도 `writes_running`이 셈.
- **설정 읽기**(`settings`): `settings_cases()`의 글마다 읽기 뒤 첫 `Changed`가 그 스냅샷. `SettingsFile`의 상태마다 그 값들: `NoFolder`, `NotRead`(읽기 전), `Missing`(모두 `Unset`, 경로 `Empty`), `Read`, `Broken`(글이 비지 않음. 범위와 글은 견주지 않음), `Unreadable`(다른 핸들이 잠근 파일), `TooLarge`(`SETTINGS_MAX_BYTES + 1` 바이트, 길이로 적음). 경로의 물음: 있는 파일(`Usable`), 없는 경로(`Missing`), 폴더(`NotAFile`). `reload`가 다시 읽고 사건을 냄. 폴링 없음(물음은 읽기마다 한 번).
- **UI 상태**(`ui_state`): 글의 셋(판 1, 모르는 판, 두 번 쓴 멤버)과 너무 큰 파일의 불러오기(`Loaded`, `Rejected`와 `kept_as`, 옮긴 이름과 그 바이트가 그대로임, 옮길 수 없을 때 `kept_as: None`과 그 뒤의 `SaveRefused`), 없는 파일(`Missing`), 읽지 못하는 파일(`Unreadable`, 그 뒤 `SaveRefused`), 폴더 없음. 빠른 두 저장이 나중 상태로 끝남(가운데 상태는 기다리다 바뀜), 답이 쓰기마다 하나, `idle`. `load`의 답 전의 `save`. 유니코드가 아닌 경로의 저장(`SaveFailed(Text)`, 아무것도 쓰지 않음).
- **이동**(`navigate`): 행 a의 시험(`surface/contract27/context.rs`)에 더할 것이 없으면 빈 채로 둔다.
- 바이트 성질(BOM, CRLF, UTF-8 아님)의 시험은 따로 둔다(TS-8).

### 27.11 이 단계의 자리와 S2-G3의 몫

행 a의 자리는 계획 G-1의 단계 표지(`NotInThisStage`)였다. 꾸러미 S2-G3이 아래 표의 오른쪽 칸을 모두 쓰고 그 갈래를 지웠다(결정 14절). 단계 표지를 보던 시험은 S2-G3이 `documents2`, `project`, `settings`, `ui_state`에서 새 동작의 시험으로 다시 썼다(결정 9절). 표는 그 기록이다.

| 표면 | 행 a의 본문 | S2-G3이 쓴 것 |
|---|---|---|
| 값 타입, 상수, 표, `SettingKey::index`와 `is_path`, `BrokenFile`, `DiskVersion` | 동작한다 | - |
| `save`의 `ChangedOnDisk { disk }`와 `Io { leftover }` | 동작한다(27.3의 3, 5) | - |
| `writes_running` | 동작한다 | `save_with`의 쓰기도 센다 |
| `create`, `save_with`, `reload` | `Err(NotInThisStage)`. 아무것도 바뀌지 않는다 | 27.3. `CreateError`, `SaveError`, `ReloadError`의 `NotInThisStage`를 지웠다 |
| `ProjectSnapshot::new`와 접근자 | 동작한다 | - |
| `Project::new`, `state`, `inputs` | 동작한다: `NoFolder`, 0 | `Saved`의 구독(입력 세대) |
| `open_folder`, `rescan` | `Err(NotInThisStage)`. 아무것도 바뀌지 않는다 | 27.4. `ProjectError::NotInThisStage`를 지웠다 |
| `close` | 아무것도 바뀌지 않는다(폴더가 열린 적이 없다) | 27.4의 2 |
| `WorkspaceContext`, `Navigator` | 동작한다 | - |
| `Settings::new`, `snapshot` | 동작한다(27.7의 3) | 시작의 읽기 |
| `Settings::reload` | 아무것도 읽지 않고 사건도 없다 | 27.7 |
| `ui_state_to_text`, `ui_state_from_text` | 동작한다(27.8의 2, 3) | - |
| `UiStateStore::load`, `save` | 아무것도 읽거나 쓰지 않고 답하지 않는다 | 27.8의 4, 5 |
| `UiStateStore::idle` | 언제나 참(쓰기가 시작되지 않는다) | 27.8의 6 |

- 행 a는 `Project`가 `Documents`와 한도를 쥐게만 했다(필드 `_documents`, `_limits`). `Settings`와 `UiStateStore`의 폴더(`_folders`)도 그렇다. 구독, 훑기, 읽기, 쓰기는 S2-G3이 쓴다.
- 한 폴더 안의 차례를 견주는 것은 크레이트 안의 함수 하나(`project.rs`의 `sibling_order`)다. `ProjectSnapshot::new`가 그것으로 차례를 보므로 훑기도 같은 함수로 정렬한다.

### 27.12 확인할 것 2, 5, 6, 9, 10 (꾸러미 S2-CGb1의 탐침)

계획 9절의 물음이다. 탐침은 `surface/contract27/probes.rs`이고 빌드마다 다시 돈다. 아래는 이 PC의 결과다.

**확인할 것 2: 시험 플랫폼은 배경 실행기에 준 `std::fs` 일을 `run_until_parked`에서 돌리는가(계약 45에서 맞았다). 답: 그렇다.** 시험 `probe_check_2_a_background_folder_walk_is_applied_when_the_test_parks`: 작은 엔티티가 `PROJECT_FILES`를 쓴 폴더를 배경 실행기에서 `read_dir`로 걷고(반복문, 항목 자신의 파일 종류) 결과를 전경에서 놓고 사건을 낸다. `run_until_parked` 앞에는 결과도 사건도 없고, 뒤에는 손으로 쓴 열세 항목의 목록과 사건 하나가 있다.

**확인할 것 5: 창 없는 시험이 서비스에 이음매 없이 저장의 걸음과 임시 파일 지우기를 함께 실패시킬 수 있는가. 답: 아니다.** 계획의 대안대로 `leftover: Some`은 시험하지 않았다고 적는다(27.3의 5).

- 서비스는 임시 파일의 핸들을 바꾸기 전에 닫고, 만들기부터 지우기까지가 배경 실행기의 닫힘 하나 안에서 돈다. 지우기를 막는 길은 그 사이에 다른 핸들이 그 파일을 지우기를 나누지 않고 여는 것(시험 스레드와의 경주. 기다림 없이는 맞출 수 없다, TS-6)이나 지우기를 거부하는 접근 제어 항목(Win32 호출이나 프로세스. 이 크레이트의 시험에 없다, AGENTS 4)뿐이다.
- 이름(`.hbs-save-<프로세스>-<n>.tmp`)을 미리 잡으면 만들기가 실패해 임시 파일이 생기지 않는다(`WriteTemporary`, `leftover: None`). 대상을 잡는 1단계의 도우미(`hold_target_open`)는 바꾸기를 실패시키지만 지우기는 성공한다(8.1절).

**확인할 것 6: 시험이 관리자 권한과 `.cmd` 없이 스크래치 아래에 링크 항목(접합점이나 폴더 기호 링크)을 만들 수 있는가. 답: `std`만으로는 아니다. 작은 도우미로만 된다.** 시험 `probe_check_6_a_link_entry_needs_the_symbolic_link_privilege`.

- `std::os::windows::fs::symlink_dir`는 기호 링크 권한(관리자 권한, 또는 Windows 개발자 모드)이 있어야 하고, 없으면 OS 오류 1314(`ERROR_PRIVILEGE_NOT_HELD`)다. 시험은 두 결과를 다 단언하고 어느 것인지 한 줄로 찍는다.
- 이 PC의 시험은 관리자 권한(High 무결성)으로 돌아 링크를 만든 갈래를 지났다. 그 갈래에서 `read_dir`의 항목은 기호 링크이고(`is_symlink`) 폴더가 아니며(`is_dir`가 거짓) 걷기가 그 안에 들어가지 않았다. 권한에 기대는 시험은 다른 PC나 권한 없는 셸에서 실패하므로 S2-G3의 시험 수단이 아니다.
- 접합점은 권한 없이 만들 수 있지만 Win32 호출(`FSCTL_SET_REPARSE_POINT`)이 든다. 고정한 툴체인의 `std::os::windows::fs::junction_point`는 불안정 기능이다(rustc 1.98.1이 E0658로 거절하는 것을 확인했다). 이 크레이트의 시험에는 Win32 호출이 없다(`windows` 의존 없음, 외부 함수 선언 금지).
- 그래서 계획대로 `hbs_testkit`에 접합점 도우미를 청하고(27.13의 주도 세션에 묻는 것 2), 그것이 올 때까지 S2-G3은 링크 규칙을 파일 종류에서 `EntryKind`로 옮기는 크레이트 안의 함수로 시험하고 한계를 적는다(27.10).

**확인할 것 9: `serde_json`으로 `deny_unknown_fields`를 단 파생 구조에 읽으면 두 번 쓴 멤버와 모르는 멤버를 거절하는가. 답: 그렇다.** 시험 `probe_check_9_repeated_and_unknown_members_are_refused_at_every_level`이 손으로 쓴 여러 줄의 글(자료 파일)로 맨 위와 `session` 안의 두 번 쓴 멤버, 두 번 쓴 `version`(첫 읽기가 거절한다), 맨 위와 `session` 안의 모르는 멤버가 모두 `Malformed`이고 그 줄이 그 멤버의 줄임을 본다.

- 그래서 이 크레이트는 `hbs_wire`, `hbs_rpc` 옆에 겹침을 거절하는 셋째 읽기를 두지 않는다(계획 9절).
- 하나 더: 파생은 빠진 `Option` 멤버를 `None`으로 읽는다. 그래서 `layout`, `layout_rejected`, `session`, `active`는 `deserialize_with`로 꼭 쓰게 했다(`hbs_shell.md` 48.17과 같다. 시험 `a_text_of_another_shape_is_malformed`).

**확인할 것 10: 1단계 `hbs_files::parse_toml`의 트리는 뿌리 키의 값과 바이트 범위를 주고 겹친 키를 거절하는가. 답: 그렇다.** 시험 `probe_check_10_the_stage_1_toml_tree_gives_root_keys_with_ranges_and_refuses_duplicates`: 뿌리 키마다 키와 값의 범위(BOM과 CRLF를 센다)와 값의 종류(`Text`, `Integer`)를 주고, 표 아래의 키는 뿌리에 없고, 같은 키 둘과 닫히지 않은 글은 `Syntax`, UTF-8이 아닌 바이트는 `InvalidUtf8`이다.

- 그래서 설정 읽기는 계약 23 없이 된다. 다만 값의 종류(`hbs_schema::TreeKind`)를 이름으로 부르려면 `hbs_schema`가 의존이어야 한다(27.13의 1).

### 27.13 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 a가 정했다).

1. **`hbs_schema`를 행 a의 의존에 앞당겼다.** 계획 9절은 행 a에 `hbs_files`, `serde`, `serde_json`만 적었다. 그러나 1단계 `parse_toml`의 트리와 `digest`의 값은 `hbs_schema`의 타입(`Tree`, `TreeKind`, `Digest`)이다. 설정을 읽는 S2-G3은 `TreeKind`를 짜 맞춰야 하고 `DiskVersion`은 `Digest`를 쥔다. 행 a에 없으면 S2-G3이 매니페스트를 고쳐야 한다(꾸러미 S2-CGb1의 수용 기준 4에 어긋난다). `hbs_schema`는 계층 정책이 이미 허용하고(`@pure_data`) 행 b가 어차피 더한다. lock은 `hbs_workspace` 항목만 바뀌었다.
2. `DiskVersion`은 비공개 표현(다이제스트나 "파일 없음")에 생성자 `of`, `missing`과 `is_missing`을 두었다. 시험이 손으로 기대값을 짓는다.
3. `SaveError`에 `NotInThisStage`를 더했다(`save_with`의 stub). S2-G3이 지웠다.
4. `DocumentEvent::Reloaded { id }`를 더했다. 계획은 다시 읽기의 실패 사건만 적었다. 성공의 답이 없으면 읽은 바이트가 지금 글과 같을 때(글이 바뀌지 않아 `Changed`가 없다) 다시 읽기가 끝난 것도 `dirty`가 바뀐 것도 사건으로 알 수 없다. 요청마다 답이 꼭 하나가 된다(저장의 `Saved`와 `SaveFailed`처럼).
5. `SnapshotError::Path { index }`를 더했다: 상대 경로의 보통 이름 조각이 아닌 경로를 따로 알린다. `SnapshotError`는 `#[non_exhaustive]`다.
6. `ContextEvent`와 `WorkspaceContext::new`, `Navigator::new`를 더했다. 계획의 표면에 문맥의 사건이 없었는데, 계획 4.3의 19는 문맥이 바뀌면 분석이 곧바로 `Stale`을 내라고 한다. 엔티티는 사건으로만 알리므로(OD-15) 사건이 있어야 한다.
7. 행 a가 본문까지 쓴 것: `WorkspaceContext`, `Navigator`(오류 갈래가 없어 stub을 값으로 보일 수 없다, 계획 G-1), `writes_running`, `Settings::new`, UI 상태의 글 두 함수(확인할 것 9의 탐침이 제품의 읽기를 봐야 하고, 손으로 쓴 글과의 왕복을 행 a가 시험할 수 있다. `hbs_shell.md` 48.19의 3과 같은 까닭), `save`의 판과 `leftover`(넓힌 오류의 칸을 거짓 값으로 채울 수 없다).
8. `UiStateFault`의 꼴(계획은 이름만 적었다): `TooLarge`, `Version { found }`, `Malformed { line, column }`. 두 번 쓴 멤버, 모르는 멤버, 모양을 따로 가르지 않는다: `serde_json`은 그것을 글로만 알리고, 글을 읽어 가르면 ER-1에 어긋난다.
9. `ui_state_to_text`와 `ui_state_from_text`를 공개 함수로 두었다. 유니코드가 아닌 경로를 위해 `UiStateTextError`와 `UiStateSaveFailure`를 두었다: 계획의 `SaveFailed(IoFailure)`는 `SaveFailed(UiStateSaveFailure)`다. 경로를 JSON 글로 쓸 수 없는 것은 시스템이 말한 IO 실패가 아니기 때문이다.
10. 읽기가 상한(최근 폴더, 열린 문서)과 "한 폴더는 한 번"을 거절로 지킨다(27.8의 3). 계획은 상한을 적었지만 읽은 글이 그것을 넘을 때를 적지 않았다.
11. `THEME_MODE_WORDS`, `THEME_MODE_DEFAULT`, `SettingKey::index`와 `is_path`, `BrokenFile::new`를 더했다. 파일의 낱말과 기본값을 S2-G3과 설정 창이 따로 적지 않게 하려고.
12. fixture: `PROJECT_EMPTY_FOLDERS`(빈 폴더는 파일의 목록으로 적을 수 없다), `PROJECT_ROOT`, `SettingsCase`와 `settings_cases()`(글과 스냅샷의 짝), `snapshot_not_read()`. 계획이 둘(모르는 모드 낱말, 범위 밖의 크기)로 적은 잘못된 값의 글에 `wrong_types`(틀린 타입 넷과 상대 경로)를 더했다. 계획이 적은 "`.hbt` 둘 가운데 하나에 `id`와 `tags`"는 그대로이고 `hbstudio.toml`은 넣지 않았다(그 꼴은 N 차선의 계약 23이 정한다).
13. 시험 모듈 `documents2`, `project`, `settings`, `ui_state`, `navigate`를 `tests/hbs_workspace.rs`에 미리 걸었다. S2-G3은 그 파일을 고칠 수 없다(계획 10.2의 공통 규칙).

**읽기**(주도 세션이 받아들이거나 고친다).

1. 판은 파일 바이트 전체의 다이제스트 사슬이다(64 KiB 조각. S2-G3이 정했고 결정 14절이 받아들였다, 27.3의 3). 비교 걸음은 다를 때만 끝까지 읽으므로, 다른 프로그램이 아주 큰 파일로 바꿨으면 그만큼 읽는다(27.3의 3). 그 크기의 한도는 계획에 없다.
2. 파일 없음을 본 판으로 덮어쓰면 파일이 아직 없을 때만 쓴다(27.3의 2).
3. 다시 읽은 바이트가 지금 글과 같으면 이력 걸음과 `Changed`가 없고 `Reloaded`만 나온다(27.3의 4).
4. 이름은 글자 그대로 견준다: `Target`이라는 폴더는 나열한다(27.4의 4).
5. 이름 대리가 아닌 재해석 지점(클라우드 파일 같은 것)은 링크가 아니다(27.4의 5).
6. 깊이가 `limits.depth`인 폴더가 `TooDeep`이다. 항목의 깊이는 한도를 넘지 않는다(27.4의 7).
7. 설정의 `Invalid`의 `raw`는 따옴표를 포함한 값의 글이다. 빈 글의 경로는 `NotAbsolutePath`다(27.7의 7).
8. 값이 `Unset`이거나 `Invalid`인 경로 키는 물음 없이 읽기의 스냅샷에서 바로 `Empty`나 `SettingError`다(27.7의 9).
9. `ui-state.rejected-<n>.json`의 `n`은 그 이름의 파일이 없는 가장 작은 양의 정수다. `load`의 답 전의 `save`는 그 답을 기다린다(27.8의 4, 5).
10. `active`가 `open`에 드는지는 보지 않는다(27.8의 3).

**주도 세션에 묻는 것.**

1. **설정 파일의 키 이름**(27.7의 13)을 `ux.md` 11절이나 `quality-rules.md` 2장에 적을지. 사용자가 손으로 쓰는 파일의 낱말이다.
2. **링크 항목의 시험 수단**(확인할 것 6). `hbs_testkit`에 권한 없이 접합점을 만드는 도우미를 둘지. Win32 `FSCTL_SET_REPARSE_POINT`가 들어서 `hbs_testkit`의 `windows` 의존(기능 `Win32_Foundation`, `Win32_Storage_FileSystem`, `Win32_System_IO`, `Win32_System_Ioctl`)과 계약 47의 변경이 필요하다. 두면 뒤의 꾸러미가 실제 링크로 "따라가지 않음"을 시험한다. 두지 않으면 27.10의 한계가 남는다.
3. **`ux.md`에 적을 것**(문서 꾸러미): 위 읽기 가운데 화면에 닿는 것(`Target` 폴더, 다시 읽은 바이트가 같을 때, 세션의 상한을 넘은 파일의 거절), `ui-state.rejected-<n>.json`의 이름, 설정 파일의 키(1).
4. **의존성 대장**: `serde`와 `serde_json`의 사용처에 `hbs_workspace`를 더한다(`dependencies.md`).

## 계약 27 행 a2 추가: 파일 종류, 테스트 색인, 저장 안 된 항목, 설정 쓰기, 줄 옮기기, 줄 길이의 한도

이 절은 행 a2(꾸러미 S2-CGb2)의 몫이다. N 차선 계약의 1부와 2부(계약 13의 줄 옮기기, 22의 해석기, 23의 파일 종류와 범위 패치와 발췌)와 행 a의 본문(꾸러미 S2-G3) 위에 선다. 탐색(`hbs_view_explorer.md` 49.3), 설정 창(`hbs_view_settings.md` 49.5, 49.6), 조립이 더 필요로 하는 표면이다. 본문의 대부분은 꾸러미 S2-G3b가 쓴다(27.25).

- **근거.** 꾸러미 S2-CG의 계획(0절의 G-1~G-16, 3.1절의 B-1, B-3, 4.2~4.7절, 8절, 9절, 10.1~10.2절, 11절의 OD-9, OD-30, OD-33, OD-38, OD-42, OD-43)과 결정(2026-11-21: 9절, 11절, 13절, 14절, 19절, 20절), 꾸러미 S2-C의 결정 9절 행 a의 8, `hbs_files.md` 16절(발췌), 21절(범위 패치), 24절(파일 종류), `hbs_script.md` 2절, 16.1절, 18절, 19절, `hbs_text.md` 4.8절, `hbs_ui.md` 28.10절(줄 옮기기의 행), [ADR 0029](../adr/0029-line-length-limit.md). 이 절에서 "계획"과 "결정"은 27절의 머리와 같다.
- **상태.** 행 a2가 표면, 값 타입, 상수, fixture, 문서, ER-6과 `ux.md` 4.7절의 문장, ADR 0029의 초안을 썼다. 본문까지 동작하는 것: 스냅샷의 `kind`, `index`, `unsaved`(`ProjectSnapshot::new`가 짓는 값), 깨진 설정 파일의 발췌와 그 같음과 설정 읽기의 발췌, UI 상태의 둘째 원인. 나머지(테스트 색인과 저장 안 된 항목의 갱신, `move_lines`, 줄 길이의 검사, 다시 읽기의 버퍼 거절, 설정 쓰기)는 27.25절의 자리였고 S2-G3b가 썼다(27.27).
- **이 행에 없는 것.** 계획 4.2절의 앱 자리(`AppPlaces`, `app_places`)는 넣지 않았다. 그것이 넘겨줄 `hbs_files`의 함수가 없다(27.26의 1). 계약 변경 S2-C4가 그 함수를 `hbs_files`에 두었고, S2-G3b가 계약 변경으로 넘겨준다(27.27).
- **앞 절에서 고친 문장.** 머리의 크레이트와 상태, 1절의 열기 실패 줄, 2절의 `LINE_MAX_BYTES`, `OpenError`, `EditFailure`와 `Documents`의 주석, 3.1절 8번, 3.12절 3번(측정 예의 문서), 6절의 표 세 줄, 8.1절의 표, 27.2절의 `WriteRefusal`와 `BrokenFile`, 27.3절 8번, 27.4절 16번, 27.7절 6번과 10번, 27.8절 7번, 27.10절의 깨진 글.

### 27.14 구현과 시험

| 무엇 | 소스(`crates/hbs_workspace/src/`) | 시험(`tests/hbs_workspace.rs`의 모듈) |
|---|---|---|
| 파일 종류, 테스트 색인의 값, 저장 안 된 항목 | `project.rs` | `surface/contract27a2/index.rs`, `index` |
| 줄 옮기기, 줄 길이의 한도, 열기 오류의 두 갈래 | `documents.rs`(`LINE_MAX_BYTES`, `move_lines`의 stub), `errors.rs` | `surface/contract27a2/documents.rs`, `lines` |
| 설정 쓰기의 타입과 호출, 깨진 파일의 발췌 | `settings.rs` | `surface/contract27a2/settings.rs`, `fixture/contract27a2.rs`, `settings_write` |
| UI 상태의 둘째 원인 | `ui_state.rs` | `surface/contract27a2/ui_state.rs` |
| `hbs_files`의 값 셋을 넘겨줌 | `lib.rs` | `surface/contract27a2/index.rs`, `settings.rs` |
| fixture | `fixtures/settings_write.rs` | `fixture/contract27a2.rs` |

- **매니페스트.** `crates/hbs_workspace/Cargo.toml`의 일반 의존에 `hbs_script`를 더했다(계획 9절의 행 a2 줄). `windows`는 더하지 않았다(OD-43 (a)). `Cargo.lock`은 `hbs_workspace` 항목의 의존 하나만 바뀌었다(`cargo update` 없이).
- **바뀐 기존 시험.** 없다. 행 a와 S2-G3의 시험은 고치지 않은 채 통과한다. 고친 것은 fixture `settings.rs`의 주석 둘(머리와 깨진 파일의 스냅샷)과 `tests/hbs_workspace.rs`의 머리 주석이다.
- **행 a의 본문에서 고친 것.** 둘이다. 설정 읽기가 깨진 파일을 `BrokenFile::from_bytes`로 지어 발췌를 싣는다(27.21). UI 상태 저장소가 둘째 원인을 쥔다(27.22). 둘 다 사건과 답의 값은 그대로다.

### 27.15 표면

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Excerpt`, `FileKind`, `PatchError`는 `hbs_files`의 것을 그대로 넘겨준 것이다(뷰는 `hbs_files`에 의존할 수 없다, `layers.json`). `EditError`, `Revision`은 `hbs_text`의 것이다.

```rust
// hbs_files에서 넘겨준 값
pub use hbs_files::{Excerpt, FileKind, PatchError};             // FileKind: + Copy, #[non_exhaustive]

// 프로젝트(27.16)
pub enum Tags { Known(Arc<[Arc<str>]>), Unknown }
pub struct TestEntry { pub key: TestKey, pub title: Arc<str>, pub tags: Tags }
pub enum FileIndex { NotATest, NotIndexed, Tests(Arc<[TestEntry]>), Unreadable(OpenError) }
impl ProjectSnapshot {
    pub fn kind(&self, entry: u32) -> Option<FileKind>;
    pub fn index(&self, entry: u32) -> Option<&FileIndex>;
    pub fn unsaved(&self) -> &[u32];
}

// 문서(27.17~27.19)
pub const LINE_MAX_BYTES: u64 = 64 * 1024;
#[non_exhaustive] pub enum OpenError { /* 2절의 넷 */ LineTooLong { line: usize, bytes: u64, limit: u64 }, Buffer(EditError) }
#[non_exhaustive] pub enum EditFailure { /* 2절의 다섯 */ }   // move_lines도 이 다섯으로 답한다(27.17)
impl Documents {
    pub fn move_lines(&mut self, id: DocumentId, base: Revision, lines: Range<u32>, by: i32,
        cx: &mut Context<Self>) -> Result<Arc<DocumentSnapshot>, EditFailure>;
}

// 설정 쓰기(27.20)와 깨진 파일의 발췌(27.21)
#[non_exhaustive] pub enum WriteRefusal { Io(IoFailure), ChangedOnDisk, Patch(PatchError) }
#[non_exhaustive] pub enum SettingsError { FileNotUsable, NotRead, Invalid(SettingFault), WrongKind }
impl Settings {
    pub fn set(&mut self, key: SettingKey, value: SettingValue, cx: &mut Context<Self>) -> Result<(), SettingsError>;
    pub fn reset(&mut self, key: SettingKey, cx: &mut Context<Self>) -> Result<(), SettingsError>;
    // S2-G3b(27.27): pub fn write_failure(&self, key: SettingKey) -> Option<&SettingsWriteFailure>;
}
impl BrokenFile {
    pub fn from_bytes(bytes: &[u8], range: Option<ByteRange>, detail: impl Into<Arc<str>>) -> BrokenFile;
    pub fn excerpt(&self) -> Option<&Excerpt>;
}

// UI 상태의 둘째 원인(27.22)
pub struct UiStateWriteFailure { pub step: SaveStep, pub failure: IoFailure, pub leftover: Option<Leftover> }
impl UiStateStore {
    pub fn kept_aside_failure(&self) -> Option<&IoFailure>;
    pub fn write_failure(&self) -> Option<&UiStateWriteFailure>;
}
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `FileKind` | 프로젝트 파일의 종류. `hbs_files::kind_of`의 답 | `hbs_files.md` 24절의 표 |
| `Tags` | 테스트 하나의 태그 | `Known`의 이름은 쓴 그대로이고 줄의 차례다. `Unknown`은 "태그 없음"이 아니다 |
| `TestEntry` | 테스트 파일 안의 테스트 하나 | 27.16의 5 |
| `FileIndex` | 항목 하나에 대해 테스트 색인이 아는 것 | 저장된 바이트로 짓는다(OD-30) |
| `LINE_MAX_BYTES` | 여는 파일의 줄 내용의 가장 큰 길이(바이트) | 65 536. 설정이 아니다 |
| `SettingsError` | `set`과 `reset`이 곧바로 거절한 까닭 | 거절은 아무것도 바꾸지 않는다 |
| `UiStateWriteFailure` | 실패한 UI 상태 쓰기의 전부 | `failure`는 `SaveFailed(Io(failure))`의 그것이다 |

- 오류와 값의 열거에는 `Display`가 없다(10절 1번). 사용자가 보는 글은 그것을 보이는 층이 갖는다.
- 넓힌 열거는 모두 `#[non_exhaustive]`이고, 넓힌 구조체(`ProjectSnapshot`, `BrokenFile`)는 비공개 필드와 접근자를 갖는다. 그래서 쓰는 쪽의 코드가 깨지지 않았다(계획 G-14). `DocumentEvent`, `UiStateLoad`, `UiStateSaveFailure`, `UiStateEvent`, `SettingsFile`은 넓히지 않았다: 쓰는 쪽(원문 뷰, 조립)이 빠짐없이 짜 맞추고, S2-G3의 시험이 사건의 목록을 그대로 견준다(27.22, 27.26의 7, 8).

### 27.16 파일 종류, 테스트 색인, 저장 안 된 항목

1. **파일 종류(`kind`).** [계획 4.3의 11] `File` 항목은 그 상대 경로의 `hbs_files::kind_of`이고(마지막 조각의 이름만 본다, `hbs_files.md` 24절), 폴더와 링크는 `FileKind::Other`다. 링크는 따라가지 않으므로 그것이 가리키는 것의 종류를 모른다. 이 크레이트는 이름의 무늬를 따로 갖지 않고 이름의 다른 부분에서 뜻을 읽지 않는다(AGENTS 2.1). 없는 항목 번호는 `None`이다. 디스크를 보지 않는다(값이다).
2. **색인의 값(`index`).** 항목마다 하나다. `NotATest`: 종류가 `Test`인 파일이 아니다(폴더, 링크, 다른 파일). `NotIndexed`: 테스트 파일이고 그 저장된 바이트를 아직 읽지 않았다(`찾는 중`으로 보인다, `hbs_view_explorer.md` 49.3). `Tests(테스트들)`: 해석기가 이름 지을 수 있는 테스트들이고 줄의 차례다. `Unreadable(오류)`: 저장된 바이트를 여는 규칙으로 읽지 못했다. 없는 항목 번호는 `None`이다.
3. **`ProjectSnapshot::new`가 짓는 값.** 종류가 `Test`인 파일은 모두 `NotIndexed`, 나머지는 `NotATest`이고 `unsaved()`는 비었다. 색인과 저장 안 된 항목을 채우는 것은 `Project`다(아래 6~9). 시험이 디스크 없이 지은 스냅샷(5만 항목 같은 것)은 이 값이다.
4. **읽는 바이트.** [OD-30] 색인은 디스크에 저장된 바이트로 짓는다. 열린 문서의 글이 아니다. 읽기는 문서를 여는 규칙 그대로다(3.1절과 27.18: 크기, UTF-8, 줄 길이). 그 규칙이 거절하면 `Unreadable(그 OpenError)`이고, 읽지 못한 파일(잠김, 없어짐)은 `Unreadable(Io(..))`이다. 구문의 문제는 읽지 못한 것이 아니다: 해석기는 언제나 나무를 준다. 읽은 바이트는 `hbs_text::TextDocument::parse`와 `hbs_script::parse`(계약 22)로 읽는다. 모두 배경 실행기에서 한다.
5. **테스트와 그 이름.** 나무의 맨 위 줄 가운데 타입이 있는 `test` 줄(`NodeKind::Test`)마다 하나다. 테스트 줄은 파일 깊이에만 놓인다(그 밖의 자리는 `child-not-allowed`인 `Broken`이다, `hbs_script.md` 19.1절).
   - `title`은 그 `test` 줄의 제목, 해석기가 준 값 그대로다.
   - `key`는 설계 6.7절의 이름이다(27.4의 15): 그 테스트의 자식 줄 가운데 타입이 있는 `id` 줄(`NodeKind::Id`)이 있으면 줄의 차례로 첫 것의 이름(`TestKey::Id`), 없으면 `TestKey::Title(제목)`이다. `id` 줄 둘은 문법이 받고 계약 25가 본다(`hbs_script.md` 19.2절). 색인은 첫 것을 쓴다(27.26의 읽기 2).
   - `tags`는 그 테스트의 자식 줄 가운데 타입이 있는 `tags` 줄(`NodeKind::Tags`)마다 그 이름들을, 줄의 차례로, 쓴 그대로 이은 것(`Tags::Known`)이다. `tags` 줄이 없으면 `Known(빈 목록)`이다. 이름이 겹쳐도 그대로다.
   - **태그를 모름(B-1 a).** 해석기의 나무는 깨진 `tags` 줄과 다른 깨진 줄을 가르지 못한다: 둘 다 `Broken`이고 머리 낱말을 싣지 않는다. 그래서 그 테스트 아래(어느 깊이든)에 `Broken`이나 `Uninterpreted` 줄이 하나라도 있으면 `Tags::Unknown`이다(계획 3.1절 B-1의 대안). 태그를 지어내거나 빈 목록으로 보이지 않는다.
   - 타입이 없는 `test` 줄(해석기가 `Broken`이나 `Uninterpreted`로 둔 줄)은 이름 지을 수 없어 목록에 없다. 그 파일의 다른 테스트는 그대로 든다(27.26의 읽기 3).
6. **짓는 때.** [계획 4.3의 12] 훑기가 스냅샷을 놓기 전에 그 훑기가 나열한 테스트 파일마다 색인을 짓는다. 그래서 훑기가 놓은 스냅샷의 테스트 파일은 `NotIndexed`가 아니다. 짓는 동안에도 취소 표지를 파일마다 본다(27.4의 3). 그 뒤에는 다음 때에 그 파일의 항목만 다시 짓는다.
   - `Documents`가 어떤 문서의 `Saved`를 알리고 그 문서가 스냅샷의 테스트 파일 항목일 때: 그 항목이 `NotIndexed`인 새 스냅샷을 곧바로 놓고, 배경에서 읽은 색인을 든 새 스냅샷을 그 뒤에 놓는다. 저장한 뒤 다시 읽기 전의 색인을 지금 것으로 보이지 않는다.
   - `rescan`: 모든 항목을 새 훑기와 함께 다시 짓는다.
   - 그 밖에는 다시 짓지 않는다: 파일 감시가 없고(27.4의 14), 다른 프로그램이 바꾼 파일은 `rescan` 뒤에 보인다.
7. **문서와 항목.** 문서가 항목과 같은 파일인지는 3.2절의 규칙(정규 경로)으로 본다: 문서의 정규 경로가 뿌리의 정규 경로에 항목의 상대 경로를 이은 것과 같으면 그 항목이다. 정규 경로는 배경 실행기에서 구한다.
8. **저장 안 된 항목(`unsaved`).** [계획 4.3의 14] 저장 안 된 편집이 있는(`dirty`) 열린 문서인 항목들이고, 항목 번호가 오르는 차례이며, 한 항목은 한 번이다. 문서의 `dirty`가 바뀔 때(편집, 되돌리기, 다시 하기, 저장, 다시 읽기), 문서가 닫힐 때, 훑기가 스냅샷을 놓을 때 다시 정한다. 그 집합이 바뀔 때만 새 스냅샷을 놓는다. 그런 항목의 색인은 저장된 바이트의 것이고 탭의 글이 아니다. 쓰는 쪽은 그것을 보인다(`저장된 내용 기준`, `hbs_view_explorer.md` 49.3).
9. **새 스냅샷.** 6과 8이 놓는 스냅샷은 같은 훑기의 것이다: 뿌리, `generation`, 항목, `scan`, 파일 목록이 같고 새 `Arc`다. 상태는 `Ready(그 스냅샷)`이고 `Changed`가 한 번 나온다. 입력 세대(`inputs`)는 오르지 않는다(그것은 27.4의 12의 때에만 오른다). 다음 훑기의 `Scanning { previous }`는 그 뿌리에 마지막으로 놓은 스냅샷이다. 훑기, 닫힌 폴더, 늦게 온 결과의 규칙(계획 G-10, I3)은 27.4절과 같다: 그 뒤에 폴더가 바뀌었거나 다른 훑기가 시작되었으면 놓지 않는다.
10. **전경의 비용.** 읽기, 해석, 정규 경로, 집합의 계산은 배경 실행기에서 하고 전경은 다 지은 `Arc`를 놓기만 한다(PF-3). 한 훑기가 읽는 바이트는 테스트 파일의 수와 파일마다의 한도(2 MiB)만이 묶는다(27.26의 읽기 8).

### 27.17 줄 옮기기 (`move_lines`)

[OD-9 (a), 계획 4.3의 6] 계약 13의 id를 지키는 옮기기(`TextBuffer::move_lines`, `hbs_text.md` 4.8절)를 넘겨준다. 바이트, 줄, id의 규칙은 모두 `hbs_text.md` 4.8절이다. 여기서는 문서 서비스가 더하는 것만 적는다.

1. **인자.** `lines`와 `by`는 키트의 `LineMove { rows, by }`(`hbs_ui.md` 28.10절)의 수 그대로다(꾸러미 S2-C의 결정 9절 행 a의 8). `lines`는 `base` 판의 `TextDocument::lines()`의 자리(0부터)이고 `Line::number`가 아니다. 서비스는 `u32`와 `i32`를 `usize`와 `isize`로 손실 없이 바꿔 넘긴다. 키트의 끝 줄(`hbs_ui.md` 46.5)은 줄이 아니다. 키트는 그 줄을 닿은 줄로 삼지 않는다.
2. **거절.** 차례대로: 없는 id는 `UnknownDocument`, `base`가 지금 판이 아니면 `StaleBase { base, current }`, 버퍼가 거절하면 `Text(EditError)`(`InvalidLines { lines, by }`, `Exhausted`. 둘이 함께 맞을 때는 `hbs_text.md` 4.8절 10번). 거절한 호출은 아무것도 바꾸지 않고 사건이 없다(3.3절 3번과 같다).
3. **옮기는 것이 없는 호출.** `hbs_text.md` 4.8절 2번(빈 범위, `by`가 0)이면 지금 스냅샷을 그대로 돌려주고 사건이 없다(3.3절 4번과 같다).
4. **옮긴 호출.** 이력의 새 걸음 하나다(합치지 않는다). 그 뒤의 `WithPrevious` 편집은 이 걸음에 합치지 않는다: 옮기기는 이어 친 글자가 아니다(3.3절 5번의 "가장 새 걸음이 이 문서의 편집"에서 옮기기를 뺀다, 27.26의 읽기 6). 새 스냅샷을 돌려주고 `Changed`를 한 번 낸다. 원인은 `ChangeCause::Edit`이고 `span`은 `hbs_text.md` 4.8절 5번의 패치 하나의 범위다(`old`와 `new`가 같다: 바이트 길이가 그대로다).
5. **바이트가 같은 옮기기.** 같은 내용의 줄끼리 자리를 바꾸면 바이트는 그대로이고 id의 차례만 바뀐다(`hbs_text.md` 4.8절 9번). 그래도 새 판의 새 스냅샷과 `Changed`가 하나 나온다: 줄의 id를 쥔 쪽(공유 선택, 뒤 단계의 중단점)이 그것을 알아야 한다. `dirty`는 바이트를 견준 값이다(3.6절).
6. **되돌리기.** `undo`는 옮기기 전의 스냅샷으로, 그 뒤의 `redo`는 옮긴 뒤로 각각 그 id와 함께 간다(`hbs_text.md` 4.8절 9번). 원인은 `Undo`, `Redo`이고 `span`은 3.5절 4번이다.
7. 같은 바이트를 `edit`의 패치로 만들면 옮긴 줄이 id를 잃는다(`hbs_text.md` 4.3절). 줄을 옮기는 쪽(원문 뷰 2부, 꾸러미 S2-G9)은 이 함수를 쓴다.

### 27.18 줄 길이의 한도

[GD-21, 결정 20절, [ADR 0029](../adr/0029-line-length-limit.md)]

1. **한도.** `LINE_MAX_BYTES` = 64 KiB = 65 536바이트. 코드 상수다(RS-5. 설정이 아니다, ST-3). 줄의 길이는 줄의 내용(`hbs_text::Line::content`: 줄바꿈과, 1번 줄이면 BOM을 뺀 바이트)의 바이트 수다. 홀로 있는 CR은 내용이다(`hbs_text.md` 3절).
2. **규칙.** 내용이 한도보다 긴 줄이 하나라도 든 파일은 열지 않는다. 답은 `OpenError::LineTooLong { line, bytes, limit }`이다: `line`은 처음으로 넘은 줄의 번호(1부터, `Line::number`), `bytes`는 그 줄의 내용의 바이트 수, `limit`은 `LINE_MAX_BYTES`다. 길이가 한도와 같은 줄은 연다. 줄을 잘라 보이지 않는다.
3. **차례.** 크기(`TooLarge`, 바이트를 읽기 전), UTF-8(`InvalidUtf8`), 줄 길이의 차례다. 줄은 UTF-8인 글에서 정해지므로 줄 길이는 UTF-8을 본 뒤에 본다. 그래서 긴 줄이 있고 UTF-8도 아닌 파일은 `InvalidUtf8`이다. 크기를 본 뒤에 자란 파일의 규칙(3.1절 7번)은 그대로다.
4. **어디에.** 문서를 여는 규칙 하나이고 문서가 생기기 전에 본다(결정 20절): `open`(3.1절), `reload`(27.3의 4: 실패하면 `ReloadFailed { error: LineTooLong { .. } }`이고 아무것도 바뀌지 않는다), 테스트 색인의 읽기(27.16의 4). 설정 파일(27.7)과 UI 상태 파일(27.8)은 문서가 아니라 이 규칙을 쓰지 않는다.
5. **편집은 거절하지 않는다.** 편집, 붙여넣기, 줄 옮기기가 한도보다 긴 줄을 만들어도 거절하지 않고, 저장은 그 바이트를 쓴다. 그 파일은 다음에 열 때 거절된다(ADR 0029의 위험).
6. **보이는 글.** 이 크레이트는 값을 주고 글을 짓지 않는다. 글은 원인 낱말 `줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트`이고(꾸러미 S2-CG 결정 21절의 5, `ux.md` 1절과 4.7), 그것을 보이는 층이 짓는다: 조립의 `open_error_text`와 그것을 쓰는 `open_failed_text`, `reload_failed_text`(`hbstudio.md` 49.14, S2-G7), 탐색의 `open_error_note`(`hbs_view_explorer.md` 49.4.2, S2-G5: `쓸 수 없음(…)` 안에). 원문 뷰는 열기와 다시 읽기의 실패를 보이지 않는다(조립의 알림이다). 그래서 이 갈래가 FB-2의 꼴로 보이는 층은 없다(27.26의 묻는 것 5는 결정 21절의 5가 답했다).

### 27.19 다시 읽기를 버퍼가 거절할 때

1. 다시 읽기는 읽은 바이트를 가장 작은 바꾸기 하나로 버퍼에 적용한다(27.3의 4, S2-G3의 결정). 그 범위는 스칼라 경계에 있으므로 버퍼가 거절하는 까닭은 판이나 줄 id가 바닥난 것(`EditError::Exhausted`) 하나뿐이다.
2. 그때 답은 `ReloadFailed { id, error: OpenError::Buffer(그 EditError) }`이고 아무것도 바뀌지 않는다(실패한 다시 읽기의 규칙, 27.3의 4). `open`은 이 갈래로 답하지 않는다: 새 버퍼는 판을 쓰지 않았다.
3. 이 갈래가 `OpenError`에 든 까닭은 `ReloadFailed`가 `OpenError`를 싣기 때문이다. `DocumentEvent`에 갈래를 더하면 그것을 빠짐없이 짜 맞추는 원문 뷰가 깨진다(27.26의 8).
4. 행 a2까지 본문은 이 경우에 panic했다. S2-G3b가 그것을 이 답으로 바꾸었다(결정 14절). 시험하지 않는다: 창 없는 시험이 버퍼의 판 2^64개를 쓰게 할 길이 없다(1단계가 가득 찬 디스크를 그렇게 적은 것과 같다, 9절 끝).

### 27.20 설정 쓰기 (`set`, `reset`)

[계획 4.3의 34, OD-33, OD-38, OD-42]

1. **곧바로 거절.** 호출은 차례대로 본다. 하나라도 걸리면 `Err`이고 아무것도 바뀌지 않으며 사건이 없다.
   1. `set`의 값의 종류가 키의 것이 아니다(경로 키에 `Mode`나 `Px`, 모드에 `Path`나 `Px`, 글꼴 크기에 `Mode`나 `Path`, 설정 11 밖의 키에 `Flag`, 설정 11에 `Flag` 밖의 값): `WrongKind`.
   2. `set`의 값이 그 설정의 값이 아니다: 글꼴 크기가 `FONT_PX_MIN..=FONT_PX_MAX` 밖이면 `Invalid(OutOfRange { min, max })`, 경로가 절대 경로가 아니면(`Path::is_absolute`. 빈 글도) `Invalid(NotAbsolutePath)`. 읽기의 판정(27.7의 7)과 같은 규칙이다.
   3. 첫 읽기가 아직 끝나지 않았다(`file = NotRead`): `NotRead`. 고칠 바이트를 아직 모른다.
   4. 파일을 쓸 수 없다(`Broken`, `Unreadable`, `TooLarge`, `NoFolder`): `FileNotUsable`. `reload`가 쓸 수 있는 파일을 읽을 때까지 아무것도 쓰지 않는다(27.7의 5).
2. **받은 호출.** `Ok(())`이고 스냅샷이 곧바로 바뀌어 `Changed`가 한 번 나온다: `values[k]`가 `Set(값)`(`set`)이나 `Unset`(`reset`), `stored[k]`가 `Writing`, 경로 키의 `paths[k]`가 `NotChecked`(`set`)나 `Unavailable(Empty)`(`reset`). 그 밖은 그대로다. 경로 키의 `set`은 새 경로를 디스크에 한 번 묻고(27.7의 9와 같은 물음) 그 답이 `Changed`로 온다.
3. **한 번에 하나, 부른 차례.** 받은 호출마다 쓰기가 하나다. 같은 파일의 쓰기와 읽기(`reload`)는 한 줄에 서서 부른 차례대로 하나씩 돈다. 그래서 낡은 값이 새 값 뒤에 놓이지 않고, 쓰기 뒤에 부른 `reload`는 그 쓰기 뒤의 파일을 읽는다.
4. **쓰기의 걸음**(배경 실행기).
   1. 파일을 읽는다. 없으면 "파일 없음"이다.
   2. 그 바이트가 이 서비스가 마지막으로 읽었거나 쓴 바이트(또는 "파일 없음")와 다르면 아무것도 쓰지 않는다: `changed_on_disk`가 참이 되고, 이 쓰기와 기다리던 모든 쓰기의 키가 `stored = No(ChangedOnDisk)`이며, 기다리던 쓰기는 하지 않는다. 사용자가 다시 읽는다(설정 창이 권한다, `hbs_view_settings.md` 49.6).
   3. 같으면 그 바이트의 TOML 나무(`parse_toml`)에서 계약 23의 범위 패치 하나를 짓는다. `set`: 뿌리 표가 그 키를 가지면 `patch_set_value([키])`, 아니면 `patch_insert_key(뿌리, 키, 값)`. `reset`: 그 키를 가지면 `patch_remove_key([키])`, 아니면 쓸 것이 없다(쓰지 않고 4.5로 간다). 값의 토큰은 `Mode` → `TomlScalar::Text(THEME_MODE_WORDS의 낱말)`, `Px` → `Integer`, `Path` → `Text(준 글 그대로)`, `Flag` → `Bool`(`true`, `false`)이다. 바이트의 규칙은 `hbs_files.md` 21절이고 `set_cases()`가 손으로 쓴 예다(27.24).
   4. 패치가 거절되면(`PatchError`: 키가 패치 함수가 고치지 않는 꼴로 쓰였다) `stored[k] = No(Patch(그 오류))`이고 아무것도 쓰지 않는다.
   5. 패치를 적용한 바이트를 문서 저장의 임시 파일과 바꾸기 걸음(3.7절 4번의 2와 3)으로 쓴다. 로밍 폴더(`hbstudio`)가 없으면 임시 파일 앞에 그 한 단계만 만든다(27.27). 끊겨도 옛 파일이나 새 파일이 남고 잘린 파일은 남지 않는다. 성공하면 쓴 바이트가 "마지막으로 쓴 바이트"가 되고 `stored[k] = Yes`다(같은 키의 쓰기가 더 기다리면 `Writing`으로 남는다). 실패하면 `stored[k] = No(Io(실패한 걸음의 IoFailure))`이고 파일은 그대로다. 실패한 걸음과 남은 임시 파일은 `Settings::write_failure(k)`가 준다(27.27).
   6. 쓰기마다 그 끝에 `Changed`가 한 번 나온다.
5. **보인 값과 저장.** 거절된 쓰기 뒤에도 스냅샷은 사용자가 고른 값을 보이고 `stored`가 그것이 파일에 없다고 말한다. "저장 안 됨"은 키마다다: 다른 키의 쓰기가 성공해도 지워지지 않는다. 그 키를 다시 쓰는 데 성공하거나 `reload`가 지운다(27.7의 10). `changed_on_disk`도 `reload`까지 남는다.
6. **바이트를 지킴.** 쓰기는 그 키의 값의 바이트(또는 그 키의 줄 하나)만 바꾼다. 주석, 차례, 모르는 키, 다른 키의 잘못된 값은 바이트가 그대로다(I1, OD-42, 27.7의 12). 서비스는 파일을 다시 꾸미지 않는다.
7. **두 쓰는 쪽**(OD-38, 27.7의 11). 설정 창의 쓰기와 문서로 연 편집기의 저장은 둘 다 쓰기 전에 견준다. 그래서 어느 쪽도 읽지 않은 바이트를 바꾸지 않는다.
8. **없는 파일.** `Missing`(폴더에 그 파일이 없음)이면 "마지막으로 읽은 것"이 "파일 없음"이고 패치는 빈 바이트에 짓는다: `hbs_files.md` 21절의 규칙 (a)로 `<키> = <값>`과 LF다(결정 21절의 2). 로밍 폴더의 `hbstudio\`가 없으면 쓰기가 임시 파일 앞에 그 폴더 한 단계를 만든다. 부모는 만들지 않고, 만들지 못하면 임시 파일 걸음의 `No(Io(..))`다(결정 21절의 3, 27.27).
9. **본문은 S2-G3b가 썼다.** 행 a2까지 `set`과 `reset`은 단계 표지로 답했다(27.25). 이 절이 정하지 않아 S2-G3b가 고른 것은 27.27의 읽기다.

### 27.21 깨진 설정 파일의 발췌

1. **값.** `BrokenFile`은 해석기의 범위(`range()`), 해석기의 글(`detail()`), 계약 23의 발췌(`excerpt()`)를 갖는다. 발췌는 파일의 바이트에서 범위의 시작에서의 `hbs_files::excerpt`다(`hbs_files.md` 16절): 줄(1부터), 칸(1부터, 줄의 단위로 센다), 그 줄의 글(줄바꿈을 뺀 것, 160 단위를 넘으면 자르고 `cut_head`, `cut_tail`이 그렇다고 말한다). 범위가 없거나 그 시작이 글의 자리가 아니면 발췌가 없다.
2. **짓기.** `from_bytes(바이트, 범위, 글)`이 위의 발췌를 짓는다. `new(범위, 글)`은 바이트를 쥐지 않은 쪽을 위한 것이고 발췌가 없다.
3. **같음.** 두 `BrokenFile`은 발췌의 줄과 칸이 같을 때 같다. 둘 다 발췌가 없으면 같고, 하나만 있으면 다르다. 해석기의 범위와 글, 발췌의 글은 견주지 않는다(계획 4.5: 해석기의 글은 비교 밖이고, 행 a2부터 자리는 비교 안이다, 결정 11절).
4. **읽기가 짓는 것.** 설정 읽기(27.7의 4)는 해석기가 거절한 파일을 `from_bytes(파일의 바이트, 해석기의 범위, 해석기의 글)`로 짓는다. UTF-8이 아닌 파일은 처음 틀린 바이트의 범위와 `std::str::Utf8Error`의 글로 짓고, 발췌는 그 바이트에서다(UTF-8이 아닌 바이트는 `\xNN`). 행 a2가 이것을 행 a의 본문에 이었다.
5. **자리의 주인.** 해석기가 잘못의 자리를 어디로 주는지는 해석기(`toml_edit`)의 것이고 계약 16의 것이 아니다. fixture `broken_cases()`가 두 글에 대해 그 자리를 손으로 적었다: 같은 키 둘은 둘째 키(2줄 1칸), 닫히지 않은 글은 그 글을 끝낸 줄바꿈(1줄 19칸). 해석기의 판이 바뀌어 자리가 바뀌면 그 fixture의 시험이 알린다.
6. **쓰는 쪽.** 설정 창은 줄과 칸으로 배너의 글을, 발췌의 글로 그 아래 줄을 짓는다(`hbs_view_settings.md` 49.6). 잘린 발췌는 잘렸다고 보인다.

### 27.22 UI 상태의 둘째 원인

[ER-4, 결정 14절의 2]

1. **왜 저장소인가.** 답의 값(`UiStateLoad::Rejected { kept_as, reason }`, `UiStateSaveFailure::Io(IoFailure)`)에는 둘째 원인을 실을 칸이 없다. 칸이나 갈래를 더하면 그 값을 빠짐없이 짜 맞추는 조립의 글 함수(`hbstudio.md` 49.14)와, 사건의 목록을 그대로 견주는 S2-G3의 시험이 깨진다(계획 G-13). 그래서 저장소가 둘째 원인을 쥐고 접근자로 준다. 답의 값과 사건은 그대로다.
2. **옮기지 못한 까닭(`kept_aside_failure`).** 불러오기가 거절한 파일을 옆으로 옮기지 못했을 때(`Rejected { kept_as: None, .. }`), 시스템이 이름 바꾸기에, 또는 빈 이름을 찾는 물음에 답한 실패다. 그 답을 내는 갱신에서부터 `Some`이고, 답이 그것일 때만 `Some`이다.
3. **실패한 쓰기의 전부(`write_failure`).** 가장 최근에 끝난 쓰기가 `SaveFailed(Io(failure))`로 답했으면 `UiStateWriteFailure { step, failure, leftover }`다: 실패한 걸음(`WriteTemporary`나 `Replace`), 같은 `failure`, 지우지 못한 임시 파일과 그 까닭(지웠거나 만든 적이 없으면 `None`). 문서 저장의 `SaveError::Io`(3.7절 5번)와 같은 값이다. 그 뒤의 쓰기가 `Saved`나 `SaveFailed(Text(..))`로 끝나면 `None`이다.
4. **읽는 때.** 둘 다 답을 내는 그 갱신에서 놓인다. 그래서 답의 사건을 받는 구독자가 그 처리 안에서 읽으면 그 답의 것이다. 조립은 알림을 지을 때 함께 읽는다(27.8의 7).
5. **시험.** `surface/contract27a2/ui_state.rs`: 다른 핸들이 잡은 너무 큰 파일의 불러오기(`kept_as: None`과 그 까닭), 부모 폴더가 없는 로컬 폴더에 하는 쓰기(`WriteTemporary`, `leftover: None`)와 부모를 만든 뒤 성공한 쓰기(`None`). 쓰는 쪽이 앱 폴더를 만들게 되어(27.27) S2-G3b가 이 시험의 실패 수단을 "로컬 폴더를 지움"에서 "부모 폴더가 없음"으로 바꾸었다. `leftover: Some`은 시험하지 않는다(27.3의 5, 27.12의 확인할 것 5와 같은 까닭).

### 27.23 보장, 호출자의 의무, 가정하면 안 되는 것 (행 a2)

**보장.**

- 파일 종류는 `hbs_files::kind_of` 하나이고 이 크레이트에 이름의 무늬가 없다.
- 테스트 색인은 저장된 바이트로 짓고, 읽지 못한 파일, 아직 읽지 않은 파일, 태그를 모르는 테스트를 값으로 보인다. 빈 목록이나 "태그 없음"으로 바꾸지 않는다(FB-5).
- 저장 안 된 편집이 있는 파일은 `unsaved()`에 든다. 그 색인이 저장된 바이트의 것임을 쓰는 쪽이 보일 수 있다.
- 줄 옮기기는 옮긴 줄과 지나간 줄의 id를 지키고 바이트는 같은 옮기기를 패치로 한 것과 같다.
- 한도보다 긴 줄이 든 파일은 원인이 보이는 오류로 거절하고 잘라서 열지 않는다.
- 설정 쓰기는 그 키의 바이트만 바꾸고, 읽지 않은 바이트를 바꾸지 않고, 부른 차례로 하나씩 쓰고, 잘린 파일을 남기지 않는다.
- 둘째 원인(옮기지 못한 까닭, 실패한 쓰기의 걸음과 남은 임시 파일)은 숨지 않는다.
- 한도는 코드 상수다: `LINE_MAX_BYTES`.

**호출자의 의무.**

- 색인 행을 보일 때 `unsaved()`의 파일이면 저장된 내용 기준임을 보인다. `Tags::Unknown`을 "태그 없음"으로 보이지 않고 거르기에서 숨기지 않는다(`hbs_view_explorer.md` 49.5).
- 줄을 옮길 때는 `edit`이 아니라 `move_lines`를 부르고, `lines`와 `by`에는 키트의 `LineMove`를 그대로 준다.
- `set`과 `reset`의 `Err`를 보인다. `stored`와 `changed_on_disk`를 보이고, `changed_on_disk`이면 다시 읽기를 권한다.
- `UiStateLoad::Rejected { kept_as: None, .. }`와 `SaveFailed(Io(..))`를 알릴 때 `kept_aside_failure()`와 `write_failure()`를 함께 보인다.
- `OpenError`의 이 판이 모르는 갈래는 FB-2의 꼴로 보인다.

**호출자가 가정하면 안 되는 것.**

- 색인이 열린 문서의 글을 따른다. 색인이 다른 프로그램의 바뀜을 스스로 안다.
- 같은 세대의 스냅샷이 같은 `Arc`다. 색인이나 `unsaved`가 바뀌면 새 `Arc`다.
- `Tags::Known(빈 목록)`과 `Tags::Unknown`이 같다. 깨진 줄이 든 테스트의 태그를 안다.
- 파일의 테스트가 모두 색인에 든다(타입이 없는 `test` 줄은 빠진다, 27.16의 5).
- `kind`가 파일의 내용에 대해 무엇을 말한다. 링크의 종류를 안다.
- 옮기기 뒤에 줄 수가 같다(`hbs_text.md` 4.8절 7번). 옮기기가 앞 편집에 합쳐진다.
- 연 문서가 다시 열린다(편집이 긴 줄을 만들 수 있다, 27.18의 5).
- `set`의 `Ok`가 파일에 쓴 것이다(`stored`를 본다). 쓰기가 폴더를 만든다.
- `BrokenFile`의 같음이 해석기의 범위나 글, 발췌의 글을 견준다. 해석기가 고르는 자리가 판마다 같다.
- `kept_aside_failure()`와 `write_failure()`가 그 답을 처리한 뒤에도 그 답의 것이다(다음 답이 바꾼다).

### 27.24 fixture, 시험 대상, 사례 목록

**fixture**(`src/fixtures/settings_write.rs`, 7절의 규칙 그대로. 행 a2가 썼고 물결 꾸러미는 고치지 않는다, 계획 8.1, G-15).

| 값 | 담은 것 | 읽는 쪽 | 성질의 시험(`fixture/contract27a2.rs`) |
|---|---|---|---|
| `SetCase`, `SetChange`, `set_cases()` | 쓰기 스물일곱(행 a2의 열아홉, S2-G3b가 더한 규칙 (a), (b)의 셋(27.27), AIC-S가 더한 설정 11의 다섯): 쓰기 전 바이트, 키, `Set(값)`이나 `Reset`, 쓴 뒤 바이트. `hbs_files.md` 21절의 패치 규칙과 27.20의 쓰기 규칙에서 손으로 썼다: 값 토큰만(정수, 모드, 글자 그대로의 경로를 기본 글로, `0x10`을 십진수로, 줄 끝 주석과 `=` 둘레의 빈칸을 남김, 잘못된 값을 바꿈과 그 옆의 쓰기), 마지막 줄 끝의 새 줄(LF, CRLF, 섞인 글에서 마지막 줄의 것, 주석이 붙은 줄, 한글과 빈칸이 든 경로), 줄 지우기(가운데 줄, 주석과 CRLF가 붙은 줄, 끝 줄바꿈이 없는 파일의 앞 줄, 잘못된 값), 지울 것이 없는 `reset`, BOM과 CRLF, 끝 줄바꿈 없음, 주석과 모르는 키 | `hbs_workspace`(S2-G3b), `hbs_view_settings`(S2-G6) | 쓴 뒤 바이트가 패치 규칙의 작은 모형이 준 것과 같음, 쓴 뒤 그 값(또는 키 없음)이고 다른 키의 값 바이트가 같음, 규칙마다 사례가 있음, 줄바꿈의 종류와 BOM과 끝 줄바꿈이 그대로임 |
| `BrokenCase`, `broken_cases()` | `settings_cases()`의 깨진 두 글과 해석기의 범위 시작에서 계약 23의 줄, 칸, 발췌의 글(27.21의 5) | 같다 | 그 두 글임, `parse_toml`의 범위에서 `hbs_files::excerpt`가 같은 값을 줌, 발췌가 그 줄의 글임 |

- 행 a2는 그때 정하지 않은 규칙의 사례를 넣지 않았다(27.26의 묻는 것 2). 결정 21절의 2가 `hbs_files.md` 21절의 규칙 (a)~(d)를 정했고, S2-G3b가 (a) 빈 파일에 넣기와 (b) 줄바꿈 없이 끝나는 마지막 줄 뒤에 넣기(줄바꿈이 없는 문서와 CRLF 문서)의 사례를 더했다(27.27). (c) 줄바꿈 없는 마지막 줄 지우기와 (d) 뿌리 표 뒤에 주석이나 빈 줄이나 표 머리가 있을 때 넣는 자리의 사례는 `set_cases()`에 없다. 제어 문자가 든 경로도 없다.
- 경로는 지어낸 것(`C:\hbs-fixture\…`)이다.

**시험 대상**(`tests/hbs_workspace.rs`의 모듈).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `surface/contract27a2/` | 동작하는 것(27.25): 값 타입과 trait, 파일 종류의 표(`hbs_files.md` 24절의 이름 모두와 폴더, 링크, 폴더 안의 파일), 새 스냅샷의 색인과 `unsaved`, `LINE_MAX_BYTES`의 사본 시험과 근거 시험(`quality-rules.md` ER-6, `ux.md` 4.7절, ADR 0029를 `include_str!`로 읽는다), 열기 오류의 두 갈래, `move_lines`, `set`, `reset`의 시그니처, `BrokenFile`의 발췌와 같음, 깨진 두 글의 실제 읽기, UI 상태의 둘째 원인 | 행 a2 |
| `fixture/contract27a2.rs` | fixture의 성질(위 표) | 행 a2 |
| `index`, `settings_write`, `lines` | 아래 사례 목록. 행 a2가 둔 단계 표지의 시험은 S2-G3b가 새 동작의 시험으로 다시 썼다 | S2-G3b |
| `places` | 앱 자리와 쓰는 쪽이 만드는 앱 폴더(27.27) | S2-G3b |

**사례 목록.** S2-G3b가 시험으로 쓴다(계획 G-15). 파일은 `hbs_testkit::scratch_dir` 아래에 쓰고, 프로젝트는 `PROJECT_FILES`를 쓴 폴더에 더한다.

- **테스트 색인**(`index`): `PROJECT_FILES`의 훑기에서 `tests/전원 시험/power cycle.hbt`가 `Id(power_cycle)`, 제목, `Known([smoke, power])`이고 `tests/boot.hbt`가 `Title`, `Known([])`임. 훑기가 놓은 스냅샷에 `NotIndexed`가 없음. 테스트 둘인 파일(차례), `tags` 줄 둘, `id` 줄 둘(첫 것), 깨진 `tags` 줄(`tags`만)과 깨진 다른 줄이 든 테스트(`Unknown`), 타입이 없는 `test` 줄(빠짐, 나머지는 듦), 구문 오류가 있는 파일(읽지 못함이 아님), UTF-8이 아닌 파일, 한도를 넘는 파일(길이로 적음), 한도보다 긴 줄이 든 파일, 다른 핸들이 잠근 파일(`Unreadable(Io)`). TS-3의 목록: 줄 머리의 탭, 전각 빈칸과 둥근 따옴표, 병합 충돌 표식, 주석(`DOC_ODDITIES`의 줄을 테스트 안에 넣은 파일). `Saved` 뒤에 그 항목만 `NotIndexed`였다가 새 색인(다른 항목의 색인은 같은 값), `rescan`이 모두 다시 지음, 다른 프로그램이 바꾼 파일은 `rescan` 전에는 그대로(파일 감시 없음), 색인이 든 새 스냅샷의 세대가 같고 입력 세대가 오르지 않음, 닫힌 폴더와 그 뒤의 늦은 색인은 놓이지 않음.
- **저장 안 된 항목**(`index`): 편집한 문서가 `unsaved()`에 듦(다른 철자의 경로로 연 문서도), 되돌려 저장된 글에 돌아오면 빠짐, 저장과 다시 읽기와 닫기에 빠짐, 폴더 밖의 문서는 들지 않음, 훑기가 놓는 스냅샷이 열린 문서의 `dirty`를 따름, 집합이 그대로면 새 스냅샷이 없음.
- **줄 옮기기**(`lines`): `hbs_text.md` 4.8절 사례 표의 행 몇(위와 아래, 두 줄, 두 자리, CRLF, BOM, 끝 줄바꿈 없음, 같은 내용의 두 줄)을 문서 서비스로: 바이트, id(`text.lines()`의 `LineId`), `Changed`의 원인과 `span`, `dirty`, 되돌리기와 다시 하기의 id, 뒤의 `WithPrevious` 편집이 합쳐지지 않음. 같은 옮기기를 `edit`의 패치로 한 바이트와 같음. 거절: 없는 id, `StaleBase`, `InvalidLines`. 옮기는 것이 없는 호출(사건 없음, 같은 `Arc`). 한글과 빈칸이 든 경로.
- **줄 길이의 한도**(`lines`): `open`과 `reload`에서 내용이 `LINE_MAX_BYTES`인 줄은 열리고 한 바이트 더 긴 줄은 `LineTooLong { line, bytes: 65_537, limit: 65_536 }`(길이로 적은 바이트), 처음으로 넘은 줄의 번호, CRLF와 BOM을 내용에 세지 않음, 긴 줄이 있고 UTF-8이 아닌 파일은 `InvalidUtf8`, 한도를 넘는 크기가 먼저(`TooLarge`). 실패한 다시 읽기는 아무것도 바꾸지 않음.
- **설정 쓰기**(`settings_write`): `set_cases()`마다 그 글을 쓴 폴더에서 그 호출 뒤 파일 바이트가 "뒤"의 글과 같음, 곧바로 바뀐 스냅샷(`Writing`)과 쓴 뒤의 `Yes`. 연이은 두 `set`(부른 차례로 쓰임, 둘째가 첫째 뒤의 바이트에 패치됨), 쓰기와 `reload`의 차례. 읽은 뒤 밖에서 바뀐 파일(쓰지 않음, `changed_on_disk`, 기다리던 쓰기도 `No(ChangedOnDisk)`, `reload`가 지움). 실패한 쓰기(잠근 파일: `No(Io)`) 뒤 다른 키의 성공한 쓰기(앞 키의 `No`가 남음)와 같은 키의 성공(`Yes`). 곧바로 거절: `WrongKind`, 범위 밖의 크기, 상대 경로와 빈 경로, `NotRead`, 깨진 파일과 읽지 못한 파일과 너무 큰 파일과 폴더 없음의 `FileNotUsable`(파일이 그대로). 패치가 거절하는 꼴(머리 표 `[theme_mode]`: `No(Patch(NotAScalar))`, 아무것도 쓰지 않음). 경로 키의 `set` 뒤 경로의 물음 하나. 실패한 쓰기가 임시 파일을 남기지 않음.
- **다시 읽기의 버퍼 거절**: 시험하지 않는다(27.19의 4).
- **파일 종류**: 행 a2의 시험(`surface/contract27a2/index.rs`)이 덮는다.

### 27.25 이 단계의 자리와 S2-G3b의 몫

행 a2의 자리는 계획 G-1의 단계 표지(`NotInThisStage`)이거나, 답의 갈래가 없는 곳에서는 아래 표가 적은 그때의 동작이었다. 꾸러미 S2-G3b가 표의 오른쪽 칸을 모두 썼고 `EditFailure::NotInThisStage`와 `SettingsError::NotInThisStage`를 지웠다. 그 자리를 보던 시험은 `index`, `settings_write`, `lines`에서 새 동작의 시험으로 다시 썼다(결정 9절). 표는 그 기록이다.

| 표면 | 행 a2의 본문 | S2-G3b가 쓴 것 |
|---|---|---|
| `FileKind`, `Excerpt`, `PatchError`(넘겨줌), 값 타입, `LINE_MAX_BYTES` | 동작한다 | - |
| `ProjectSnapshot::kind`, `index`, `unsaved` | 동작한다: 스냅샷이 가진 값 | - |
| `ProjectSnapshot::new`의 색인과 `unsaved` | 동작한다: `NotIndexed`와 `NotATest`, 빈 `unsaved`(27.16의 3) | - |
| `Project`의 색인과 `unsaved` | 훑기가 `new`의 스냅샷을 놓는다: 테스트 파일은 `NotIndexed`, `unsaved`는 비었다 | 27.16의 4~10 |
| `move_lines` | `Err(EditFailure::NotInThisStage)`. 아무것도 바뀌지 않는다 | 27.17. `EditFailure::NotInThisStage`를 지웠다 |
| 줄 길이의 검사(`LineTooLong`) | 갈래만 있다. 긴 줄이 든 파일도 열린다 | 27.18. 열기, 다시 읽기, 색인의 읽기 |
| 다시 읽기의 버퍼 거절(`Buffer`) | 갈래만 있다. 그 경우에 본문이 panic한다 | 27.19. `ReloadFailed`로 답한다 |
| `Settings::set`, `reset` | `Err(SettingsError::NotInThisStage)`. 아무것도 바뀌지 않는다 | 27.20. `SettingsError::NotInThisStage`를 지웠다 |
| `BrokenFile::from_bytes`, `excerpt`, 같음, 설정 읽기의 발췌 | 동작한다 | - |
| `UiStateStore::kept_aside_failure`, `write_failure` | 동작한다 | - |

- S2-G3b가 고치는 것은 `src/*.rs`와 `tests/index/**`, `tests/settings_write/**`, `tests/lines/**`, 그리고 이 문서의 단계 문장과 읽기다(꾸러미 S2-C의 결정 17절). 행 a와 S2-G3의 시험 폴더, `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/hbs_workspace.rs`는 고치지 않는다(계획 10.2).
- S2-G3b가 지금의 S2-G3 시험과 함께 지켜야 하는 것: 훑기가 놓는 스냅샷에 색인을 넣어 놓는 것(27.16의 6)이라야, 다시 훑는 동안의 `previous`가 그 훑기의 스냅샷이라는 S2-G3의 시험(`project::state`)이 그대로 통과한다.

### 27.26 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 a2가 정했다).

1. **앱 자리(`AppPlaces`, `app_places`)를 넣지 않았다.** 계획 4.2절은 이것을 "`hbs_files`의 함수 하나를 넘겨주는 것"(B-3 c, OD-43 (a))으로 적었다. 그러나 main의 `hbs_files`에는 아는 폴더(로밍, 로컬)나 제품 팩 자리를 주는 함수가 없고 `windows` 의존도 없다. N 차선은 OD-62 (a)로 사용자 팩 자리를 2단계에 읽지 않기로 했고 그 함수를 계약 23에 넣지 않았다(꾸러미 S2-C 계획 8절의 N-4, 10절의 OD-62). 넘겨줄 함수 없이 이 크레이트가 아는 폴더를 부르면 OD-43 (b)이고 `windows` 의존이 든다(이 꾸러미의 지시가 막는다). 그래서 이 행은 그 표면을 짓지 않고 주도 세션에 묻는다(아래 묻는 것 1). 시험 모듈 `places`도 걸지 않았다.
2. `kind`와 `index`는 `Option`을 돌려준다. 없는 항목 번호에 종류나 색인을 지어내지 않는다(계획: `FileKind`, `&FileIndex`).
3. `BrokenFile::excerpt`는 `Option<&Excerpt>`(`hbs_files::Excerpt`를 넘겨준 것)다. 계획은 `Option<(u32, u32, &str)>`이었다. 줄과 칸은 `hbs_files`의 `usize`이고, 자른 표지(`cut_head`, `cut_tail`)를 잃지 않는다. 설정 창의 `broken_text`가 받는 `(u32, u32)`로는 쓰는 쪽이 바꾼다(설정 파일은 1 MiB까지라 넘치지 않는다). `from_bytes`를 더했고 `new`는 그대로다(조립의 시험이 부른다).
4. `Excerpt`, `PatchError`도 넘겨준다(계획은 `FileKind`만 적었다). `WriteRefusal::Patch`와 발췌를 뷰가 이름으로 부를 수 있게 하려고.
5. `SettingsError::NotRead`를 더했다. 첫 읽기 전에는 고칠 바이트를 모르고, 그것은 "파일을 쓸 수 없음"(`FileNotUsable`)이 아니다.
6. `EditFailure::NotInThisStage`를 더했다(`move_lines`의 stub, G-1). S2-G3b가 지웠다.
7. **UI 상태의 둘째 원인은 저장소의 접근자다**(`kept_aside_failure`, `write_failure`, `UiStateWriteFailure`). 결정 14절은 "실을 자리"를 이 행에 넘겼다. 답의 값에 칸이나 갈래를 더하면 조립(`hbstudio`의 `ui_state_load_text`, `ui_state_save_failed_text`)과 S2-G3의 시험이 깨지고, 이 꾸러미는 조립을 고칠 수 없다(27.22의 1). 본문까지 썼다: 행 a의 본문이 그 값을 이미 쥐고 있었고, 값으로 보이는 stub(`None`)은 "둘째 원인 없음"과 가를 수 없어 거짓이 되기 때문이다.
8. **다시 읽기의 버퍼 거절은 `OpenError::Buffer`다.** `ReloadFailed`의 칸이 `OpenError`이고, `DocumentEvent`에 갈래를 더하면 그것을 빠짐없이 짜 맞추는 원문 뷰가 깨진다(27.19의 3).
9. 시험 모듈의 이름은 `index`, `settings_write`, `lines`다. 계획 10.2의 S2-G3b 범위는 `tests/places/**`를 적었고 줄 옮기기와 줄 길이의 시험 폴더가 없었다(묻는 것 6).
10. 설정 읽기의 발췌(27.21의 4)와 UI 상태의 둘째 원인(27.22)은 행 a2가 행 a의 본문에 이었다. 두 곳 모두 사건과 답의 값은 그대로이고, 행 a와 S2-G3의 시험은 고치지 않은 채 통과한다.
11. `set_cases()`에는 정한 규칙의 사례만 넣었다(27.24).

**읽기**(주도 세션이 받아들이거나 고친다).

1. 태그를 모름: 테스트 아래 어느 깊이든 `Broken`이나 `Uninterpreted` 줄이 하나라도 있으면 `Tags::Unknown`이다(B-1 a의 대안을 글자대로. 해석기가 머리 낱말을 싣지 않는다, 27.16의 5).
2. `id` 줄이 둘이면 첫 것이 키다. `tags` 줄이 여럿이면 그 이름들을 줄의 차례로 잇는다(문법이 받고 계약 25가 본다).
3. 타입이 없는 `test` 줄은 색인에 없다. 그 파일은 그래도 `Tests`이고, 남는 테스트가 없으면 `Tests(빈 목록)`이다. 탐색은 그 줄을 보이지 않는다(그 진단은 행 b의 분석이 보인다).
4. 색인은 문서를 여는 규칙(줄 길이 포함)으로 읽는다. 그래서 편집기가 열지 못하는 테스트 파일은 탐색에서도 읽지 못한 파일이다.
5. 훑기가 색인을 지은 뒤 스냅샷을 놓는다. `Saved` 뒤에는 그 항목이 `NotIndexed`인 스냅샷이 먼저 놓인다. 색인과 `unsaved`가 바뀐 스냅샷은 같은 세대의 새 `Arc`이고 입력 세대를 올리지 않는다.
6. 줄 옮기기는 원인이 `Edit`인 새 걸음이고, 그 뒤의 `WithPrevious` 편집이 합치지 않는다. `span`은 패치 하나의 범위다.
7. `set`과 `reset`의 거절 차례: `WrongKind`, `Invalid`, `NotRead`, `FileNotUsable`. 지울 키가 없는 `reset`은 받되 아무것도 쓰지 않는다. 받은 호출은 값이 같아도 쓰기 하나다.
8. 경로 키의 `set`은 받은 곧바로 새 경로를 한 번 묻는다. 한 훑기가 읽는 색인의 바이트에는 파일마다의 한도와 항목 한도 밖의 한도가 없다.
9. 설정 쓰기와 `reload`는 한 줄에 서서 부른 차례로 돈다.
10. 줄 길이는 UTF-8을 본 뒤에 본다(크기, UTF-8, 줄 길이의 차례).
11. 값의 토큰: 글은 기본 글이고 `\`와 `"`는 TOML 탈출 표의 `\\`, `\"`로 쓴다. 정수는 십진수다.

**주도 세션에 묻는 것.** 결정 21절이 모두 답했다: 1은 S2-C4의 `hbs_files::app_places`와 S2-G3b의 넘겨줌(27.27), 2는 `hbs_files.md` 21절의 규칙 (a)~(d)와 `set_cases()`의 (a), (b) 사례(27.24), 3은 쓰는 쪽이 폴더를 만드는 것(27.27), 4는 `Settings`의 접근자(27.27), 5는 원인 낱말(조립과 탐색의 몫), 6은 S2-G3b의 범위, 7은 병합 때의 승인, 8은 행 b의 지시다.

1. **앱 자리**(계획 B-3 c, OD-43). `hbs_files`에 로밍과 로컬의 `hbstudio\` 폴더(아는 폴더 호출)와 제품 팩 자리(실행 파일의 자리에서)를 주는 함수 하나를 계약 23의 변경으로 둘지(`hbs_files`의 매니페스트에 `windows`의 아는 폴더 기능), 아니면 OD-43 (b)로 바꿀지. 정해지면 G 차선의 작은 계약 행이 `AppPlaces`, `app_places`, 시험 모듈 `places`를 더한다. 그때까지 조립의 실행 파일(`hbstudio.md` 49.3의 5)과 S2-G7의 진짜 `main`은 앱 폴더를 얻을 길이 없다.
2. **범위 패치의 정하지 않은 규칙**(`hbs_files.md` 21절, S2-N8 앞). 빈 문서(없는 파일)에 키를 넣을 때의 바이트, 줄바꿈 없이 끝나는 마지막 줄 뒤에 넣을 때의 줄바꿈(그 줄에는 줄바꿈이 없다), 줄바꿈 없이 끝나는 마지막 줄을 지울 때 지우는 줄바꿈, 뿌리 표의 몸 끝에 주석이나 빈 줄이나 표 머리가 있을 때 "몸의 마지막 줄". 설정 창의 첫 쓰기가 앞의 둘에 걸린다(빈 설정 파일, 끝 줄바꿈 없이 손으로 쓴 파일). 정해지면 `set_cases()`에 그 사례를 더하는 계약 행이 필요하다.
3. **앱 폴더를 누가 만드나.** 계획과 계약 어디에도 로밍과 로컬의 `hbstudio\` 폴더를 만드는 쪽이 없다. 없으면 처음 실행의 설정 쓰기와 UI 상태 저장이 임시 파일을 만들지 못해 실패한다(`No(Io)`, `SaveFailed(Io)`). 1의 함수가 만들지, 서비스가 첫 쓰기에 만들지.
4. **설정 쓰기의 둘째 원인.** `WriteRefusal::Io(IoFailure)`에도 실패한 걸음과 남은 임시 파일이 없다(UI 상태와 같은 ER-4의 빈 곳). 설정 창이 `WriteRefusal::Io(failure)`를 짜 맞추므로 칸을 더하면 그 크레이트가 바뀐다. UI 상태처럼 `Settings`의 접근자로 둘지(S2-G3b가 계약 행 없이 할 수 없다), 설정 창이 다음에 바뀔 때(S2-G6) 함께 넓힐지.
5. **새 갈래의 글.** `OpenError::LineTooLong`과 `Buffer`의 글이 조립(`hbstudio.md`의 `open_error_text`, `reload_failed_text`), 탐색(`hbs_view_explorer.md`의 `open_error_note`)에 없다. 그 문서가 줄을 더할 때까지 FB-2의 꼴로 보인다. `ux.md`에 줄 길이의 낱말(`줄이 너무 긺` 같은)을 둘지도 정해야 한다.
6. **S2-G3b의 범위.** `crates/hbs_workspace/tests/lines/**`를 넣고 `tests/places/**`는 1이 정해진 뒤의 몫으로 둔다.
7. **ADR 0029**의 색인 줄(`docs/adr/README.md`)과 상태(제안 → 승인)는 병합 때 주도 세션의 몫이다.
8. **B-3 b**(행 b의 몫): `FileKind`에는 이름 무늬가 없는 TOML 파일(`settings.toml`)의 갈래가 없어 `Other`다. 행 b의 분석이 그 파일에 색을 입히려면 N 차선의 답이 필요하다.

## 계약 27 행 a2의 본문과 계약 변경 (꾸러미 S2-G3b)

### 27.27 앱 자리, 앱 폴더, 설정 쓰기의 둘째 원인, 본문의 읽기

이 절은 꾸러미 S2-G3b의 몫이다: 행 a2의 자리(27.25)에 본문을 쓰고, 지시의 계약 변경(꾸러미 S2-CG 결정 21절의 1~4)으로 앱 자리, 쓰는 쪽이 만드는 앱 폴더, 설정 쓰기의 둘째 원인, `set_cases()`의 규칙 (a)와 (b) 사례를 더했다.

- **근거.** 꾸러미 S2-CG의 결정 14절(다시 읽기의 버퍼 거절, 판의 사슬, 다시 읽는 중에 닫힌 문서, 이 크레이트의 단계 문장), 20절(GD-21), 21절(1 앱 자리, 2 패치 규칙 (a)~(d), 3 앱 폴더를 쓰는 쪽이 만듦, 4 설정 쓰기의 둘째 원인, 6 범위), `hbs_files.md` 21절과 30절, `ux.md` 11절.
- **상태.** 27.25의 오른쪽 칸과 이 절의 표면이 모두 본문을 갖는다. 이 크레이트의 소스에는 단계 표지가 없다.

```rust
// 앱 자리(1)
pub use hbs_files::KnownFolder;                                                     // + Copy, Hash. 넘겨준 값(27.15와 같다)
#[non_exhaustive] pub enum FolderError {
    Unavailable { folder: KnownFolder, os_code: i32, message: String },             // folder와 message를 더했다(결정 22절)
    NoCall,                                                                          // 더했다
}
#[non_exhaustive] pub struct AppPlaces { pub folders: Result<AppFolders, FolderError>, pub product_packs: Arc<Path> }
pub fn app_places(executable: &Path) -> AppPlaces;

// 설정 쓰기의 둘째 원인(3)
pub struct SettingsWriteFailure { pub step: SaveStep, pub failure: IoFailure, pub leftover: Option<Leftover> }
impl Settings { pub fn write_failure(&self, key: SettingKey) -> Option<&SettingsWriteFailure>; }
```

값 타입은 `Clone, Debug, PartialEq, Eq`다. `Display`는 없다(10절 1번).

1. **앱 자리(`app_places`).** `hbs_files::app_places(executable)`(`hbs_files.md` 30절)를 넘겨준다. 이 크레이트는 아는 폴더를 부르지 않는다(OD-43 (a)). `folders`는 그 함수의 로밍과 로컬 `hbstudio` 폴더 그대로이고, `product_packs`는 실행 파일 옆의 `packs` 그대로다. 실패한 호출 `Call { folder, code, detail }`은 `Unavailable { folder, os_code: code, message: detail }`이다: 물은 폴더(`KnownFolder`, `hbs_files`의 것을 넘겨준다), 호출의 결과 코드(`HRESULT`), 그 코드에 대한 시스템의 글이다(결정 22절. 글은 `IoFailure::message`처럼 계약이 아니다). 그 호출이 없는 시스템(`NoCall`)은 `FolderError::NoCall`이다(그 시스템에서는 어느 폴더도 물을 수 없으므로 폴더는 싣지 않는다). 보이는 글은 설정 창(`no_folder_text`, S2-G6)과 조립(`app_folders_text`, S2-G7)이 더한다(읽기 2). 아무것도 만들지 않고 시작할 때 한 번 부른다. 사용자 팩 자리는 주지 않는다(OD-62 (a)). `AppPlaces`는 `#[non_exhaustive]`라서 뒤의 행이 자리를 더해도 읽는 쪽이 깨지지 않는다(계획 G-14). 그 경로는 이 PC의 사용자 경로다: 시험은 꼴만 보고 경로를 출력하거나 남기지 않는다.
2. **앱 폴더는 쓰는 쪽이 만든다.** 설정 쓰기(27.20)와 UI 상태 저장(27.8의 5)은 임시 파일을 만들기 바로 앞에서, 자기 폴더(로밍이나 로컬의 `hbstudio`)가 없으면 그 한 단계만 만든다. 부모는 만들지 않는다. 그 자리에 무엇이 이미 있으면 그대로 두고, 그것이 폴더가 아니면 임시 파일이 실패한다. 만들지 못하면 그 쓰기의 임시 파일 걸음(`SaveStep::WriteTemporary`)의 실패이고 시스템의 글을 싣는다(`leftover`는 `None`): 설정은 `No(Io(..))`와 `write_failure`, UI 상태는 `SaveFailed(Io(..))`와 `write_failure`다. 시작(`new`)과 읽기(`reload`, `load`)는 아무것도 만들지 않는다.
3. **설정 쓰기의 둘째 원인(`write_failure`).** 키마다다. `snapshot().stored[k]`가 `No(WriteRefusal::Io(failure))`일 때, 그때만 `Some(SettingsWriteFailure { step, failure, leftover })`이고 `failure`는 그 값이다. `step`은 실패한 걸음이다: `Compare`(파일을 읽지 못함), `WriteTemporary`(폴더나 임시 파일), `Replace`. `leftover`는 지우지 못한 임시 파일과 그 까닭이고, 지웠거나 만든 적이 없으면 `None`이다. 그 스냅샷을 내는 갱신에서 놓이므로 사건을 받는 구독자가 처리 안에서 읽으면 그 답의 것이다(27.22의 4와 같다). 그 키의 새 호출, 그 키의 성공한 쓰기, 다시 읽기가 지운다. `WriteRefusal::Io(IoFailure)`는 그대로라서 설정 창의 `refusal_text`는 바뀌지 않았다. 화면은 S2-G6이 보인다. `leftover: Some`은 시험하지 않는다(27.3의 5와 같은 까닭).
4. **`set_cases()`의 규칙 (a)와 (b).** 셋을 더했다: 빈 파일에 넣기(`ui_font_size = 14`와 LF), 줄바꿈이 하나도 없는 문서의 마지막 줄 뒤에 넣기(문서의 줄바꿈 LF를 먼저 쓰고 새 줄에는 줄바꿈이 없다), CRLF 문서의 줄바꿈 없는 마지막 줄 뒤에 넣기(CRLF를 먼저 쓴다). 바이트는 `hbs_files.md` 21절의 규칙에서 손으로 썼다. `fixture/contract27a2.rs`의 작은 모형이 두 규칙을 더했다. 그 시험의 "CRLF 문서에 맨 LF가 생기지 않음"은 CRLF가 든 글에만 적용하고, "끝 줄바꿈이 그대로임"은 빈 파일을 뺀다(규칙 (a)는 LF 하나로 끝난다).

**구현과 시험.**

| 무엇 | 소스(`crates/hbs_workspace/src/`) | 시험(`tests/hbs_workspace.rs`의 모듈) |
|---|---|---|
| 앱 자리 | `folders.rs`(넘겨줌과 오류의 옮김. 옮김의 단위 시험이 같은 파일에 있다) | `places` |
| 앱 폴더 만들기 | `disk.rs`(`make_folder`), `settings.rs`, `ui_state.rs` | `places`, `surface/contract27a2/ui_state.rs`(바꾼 시험 하나) |
| 설정 쓰기와 둘째 원인 | `settings.rs`(한 줄로 서는 읽기와 쓰기, 비교, 범위 패치, 쓰기) | `settings_write`(`cases`, `order`, `refusals`), `places` |
| 테스트 색인, 저장 안 된 항목 | `index.rs`(새 파일: 테스트의 이름, 덩어리로 쥔 색인 표, 문서와 항목의 대조), `scan.rs`(훑기의 색인), `project.rs` | `index`(`files`, `rebuild`, `unsaved`) |
| 줄 옮기기, 줄 길이, 버퍼 거절 | `documents.rs`, `disk.rs`(`read_document`), `errors.rs` | `lines`(`moves`, `limit`) |
| `set_cases()`의 (a), (b) | `fixtures/settings_write.rs` | `fixture/contract27a2.rs` |

- **바뀐 기존 시험**(계약 변경이 바꾼 자리). `surface/contract27a2/ui_state.rs`의 `a_failed_write_has_its_step_and_leftover`: 실패의 수단이 "로컬 폴더를 지움"에서 "부모가 없는 로컬 폴더"로 바뀌었다(2). `fixture/contract27a2.rs`: 모형에 규칙 (a), (b)와 그 사례의 검사를 더했다(4). `tests/hbs_workspace.rs`: 모듈 `places`와 머리 주석. `FolderError::Unavailable`을 짓는 시험은 새 칸 둘(`folder`, `message`)을 더한다(결정 22절): `surface/contract27/settings.rs`(그리고 `KnownFolder`가 `Copy`, `Hash`임), `settings_write/refusals.rs`, `places`, `settings`, `ui_state`. 행 a, S2-G3, 행 a2의 다른 시험은 고치지 않은 채 통과한다.
- **매니페스트와 lock**은 바꾸지 않았다.

**읽기**(이 꾸러미가 정했다. 주도 세션이 받아들이거나 고친다).

1. 앱 폴더를 만드는 일은 임시 파일 걸음(`WriteTemporary`)이다. `SaveStep`에 갈래를 더하면 그것을 빠짐없이 짜 맞추는 쪽이 깨진다.
2. `FolderError::Unavailable`은 실패한 호출의 물은 폴더, 코드, 시스템의 글을 싣는다(결정 22절이 이 꾸러미의 첫 읽기 "코드만 싣는다"를 고쳤다). 그것을 짜 맞추는 글 함수 둘(`hbs_view_settings::no_folder_text`, `hbstudio::app_folders_text`)은 컴파일에 필요한 만큼만 맞췄다(`Unavailable { os_code, .. }`): 지금도 코드만 보이고, 폴더와 글을 보이는 것은 S2-G6과 S2-G7의 몫이다. 폴더의 값은 `hbs_files::KnownFolder`를 넘겨준 것이다(뷰는 `hbs_files`에 의존할 수 없다, 27.15).
3. 설정의 읽기와 쓰기는 한 줄에 서서 부른 차례로 하나씩 돈다. 비교가 디스크의 바뀜을 찾으면 그 쓰기와, 다음 읽기 앞에서 기다리던 쓰기가 `No(ChangedOnDisk)`이고 `changed_on_disk`가 참이 된다. 그 읽기 뒤에 부른 쓰기는 그 읽기가 읽은 바이트에 쓴다(27.20의 4.2는 "기다리던 모든 쓰기"라고 적었다).
4. `changed_on_disk` 뒤에 차례가 온 쓰기는 다시 읽기 전까지 파일을 읽지도 쓰지도 않고 `No(ChangedOnDisk)`다(`ux.md` 11절: 다시 읽기 전에는 아무것도 쓰지 않는다). 쓸 수 없는 파일을 찾은 읽기 뒤에 차례가 온 쓰기도 그렇다. 그때 `changed_on_disk`는 거짓으로 남는다: 스냅샷이 디스크의 것이다.
5. 쓰기가 기다리는 동안 놓이는 읽기의 스냅샷은 기다리는 쓰기의 값과 `Writing`을 보인다(27.20의 2). 그 값이 경로이면 그 읽기가 다시 묻는다. 경로의 물음은 키마다 번호를 갖고, 읽기가 시작하면 그 앞의 물음의 답은 놓이지 않는다.
6. 같은 키의 쓰기가 더 기다리면, 실패한 쓰기도 `Writing`으로 남고 그 실패는 `write_failure`에 남지 않는다. 뒤의 쓰기가 답한다.
7. 저장 안 된 항목은 훑기가 시작할 때의 저장 안 된 문서로 훑기 안에서(배경) 정한다. 그 뒤 어떤 문서의 `dirty`가 바뀌면 놓인 스냅샷에 대해 배경 실행기에서 다시 정하고, 늦은 결과(그 사이에 문서나 훑기가 바뀜)는 놓지 않는다. `Saved` 뒤에 `NotIndexed`를 곧바로 놓으려고 그 문서의 항목은 전경에서 찾는다: 훑기가 배경에서 지은 표(항목의 상대 경로에서 번호)를 한 번 찾는 일이다. 문서의 정규 경로는 문서 서비스가 열거나 만들 때 배경에서 구한 것이다(3.2절, 27.3의 1).
8. 훑기는 나열한 뒤 뿌리의 정규 경로를 구한다. 구하지 못하면 문서를 항목과 대조할 수 없으므로 그 훑기는 그 실패의 `Failed`다.
9. 걷기가 도는 동안에 저장이 끝난 테스트 파일은 그 걷기의 스냅샷을 놓은 뒤 다시 색인한다: 걷기가 저장 앞의 바이트를 읽었을 수 있다.
10. 색인의 값은 256 항목의 덩어리로 쥔다. 한 항목이 바뀐 스냅샷은 한 덩어리와 덩어리의 목록만 복사한다(27.16의 10). 항목과 파일 목록은 같은 훑기의 스냅샷끼리 나눠 쓴다.
11. 줄 옮기기의 `span`은 옮긴 줄이 없어지는 경우(`hbs_text.md` 4.8절 7번)에도 패치 하나의 범위다(바이트 길이가 같다).
12. 테스트 파일이 아닌 항목이 저장되어도 색인은 바뀌지 않고 새 스냅샷이 없다. 저장된 테스트 파일이 이미 `NotIndexed`이면 그 스냅샷을 다시 놓지 않는다.

**시험하지 않은 것.** 다시 읽기의 버퍼 거절(27.19의 4), `leftover: Some`(27.3의 5), `FolderError::NoCall`이 실제로 나오는 시스템(이 PC는 Windows다. 옮김은 `folders.rs`의 단위 시험이 본다), 읽기 9(창 없는 시험이 걷기와 저장의 차례를 맞출 수 없다).

## 계약 27 행 b 추가: 레지스트리 공급, 분석, 빠른 수정, 완성

이 절은 행 b(꾸러미 S2-CGb3)의 몫이다. N 차선 계약의 3부(계약 25: 결합, 완성, 검사)와 2부(계약 23, 24, 26: 적재기, 복호기, 레지스트리)와 행 a2의 본문(꾸러미 S2-G3b) 위에 선다. 원문 뷰의 2부(꾸러미 S2-G9), 조립의 2부(S2-G10)가 기대는 표면이다. 본문은 꾸러미 S2-G8(작업공간 2부: 레지스트리 공급, 분석의 텍스트 층, 키와 일정, 빠른 수정, 완성)과 S2-G11(작업공간 3부: 레지스트리 층과 벤치 층, 파생 계획, 문서 옆의 파일, 팩의 표시)이 쓴다(27.37).

- **근거.** 꾸러미 S2-CG의 계획(0절의 G-1~G-16, 2.2절, 2.3절, 3.1절의 B-1, B-3, B-4, B-5, 4.2~4.7절, 8절, 9절, 10.1~10.2절, 11절의 OD-3, OD-32, OD-34, OD-35, OD-39, OD-41, OD-45)과 결정(2026-11-21: 1절, 2절, 9절, 21절의 8), 부록 `part-g.md`의 G3절, 꾸러미 S2-C의 결정 23절의 12와 14, 28~32절, 35절의 4, 37절, `hbs_catalog.md` 23절과 25절, `hbs_files.md` 16절, 18절, 19절, 24절, 29절, `hbs_plan.md` 2절, 4.10절, 7절, 8절, `hbs_script.md` 16.1절, 19절, 24절, 26절, 설계 4장, 5장, 6.2절, 6.6절, 6.9절, 6.10절, `ux.md` 3절. 이 절에서 "계획"과 "결정"은 27절의 머리와 같다.
- **상태.** 행 b가 표면, 값 타입, 상수, `freshness`, fixture, 시험 틀, 문서를 썼다. 행 b에서 두 서비스(`Registries`, `Analysis`)는 단계 표지(계획 G-1)였다: `Registries::state`는 `RegistryState::NotInThisStage`, `Analysis::snapshot`과 `now`는 `None`, `complete`는 `Err(AnalysisError::NotInThisStage)`이고 사건이 없었다(27.37). 꾸러미 S2-G8이 레지스트리 공급 전체와 분석의 2부를 쓰고 두 표지(`RegistryState::NotInThisStage`, `AnalysisError::NotInThisStage`)를 지웠다(27.39). 꾸러미 S2-G11이 레지스트리 층과 벤치 층, 파생 계획, 문서 옆의 파일, 팩의 표시, 프로필 있는 완성을 쓰고 마지막 표지 `LayerReason::NotInThisStage`를 지웠다(27.40). 아래 27.29의 표면 블록은 행 b가 쓴 그대로이고, 지운 세 갈래는 거기에 남아 있다. 블록에 더한 것은 S2-G11의 계약 변경 하나다: 쓸 수 없는 절차 파일의 이유 `ProfileProblem::Procedures`와 `ProcedureProblem`(27.40의 읽기 4).
- **행 b가 함께 닫은 것**(지시의 1~5). (1) 엔진 키워드의 정의: `hbs_catalog`의 `CommandKind::Keyword`와 상수 표 `KEYWORD_ENTRIES`(`hbs_catalog.md` 25절). (2) 완성의 차례: 줄 머리 키워드와 `$name`의 자리와 차례(`hbs_plan.md` 8절, 15절의 96~100, `completion_cases()`의 여섯 경우). (3) `PackState::ProductUnverified`의 낱말 `제품 자리(미검증)`(`ux.md` 3절의 팩 관리자 줄과 10절의 닫은 칸). (4) 이름 무늬 없는 TOML 파일은 `FileKind::Other`이고 분석이 하는 일이 없다(27.32의 4). `kind_of`는 바꾸지 않았다. (5) 넘어온 N 차선의 표면: `group_command`의 문서 인자와 두 갈래(27.33의 3), `PlanInput::pack_groups`(27.30의 9), 프로젝트 팩 자리는 그 폴더가 있을 때만(27.30의 2), 링크를 따라가지 않는 발견과 `TooMany`인 자리(27.30의 5).
- **앞 절에서 고친 문장.** 머리의 크레이트와 상태, 6절의 표 첫 줄, 8.1절의 표.

### 27.28 구현과 시험

| 무엇 | 소스(`crates/hbs_workspace/src/`) | 시험(`tests/hbs_workspace.rs`의 모듈) |
|---|---|---|
| 레지스트리 공급: 팩 자리, 프로젝트 파일, 발행한 레지스트리, 팩 그룹의 파일, 서비스 | `registry.rs` | `surface/contract27b`, `registry` |
| 분석: 키, 층, 이유, 신선도, 토큰, 개요, 발견과 수정, 문서 옆의 파일, 팩의 표시, 서비스 | `analysis.rs` | `surface/contract27b`, `analysis`, `derived` |
| 완성의 목록 | `completion.rs` | `surface/contract27b`, `analysis` |
| `hbs_files`, `hbs_plan`의 값을 넘겨줌 | `lib.rs` | `surface/contract27b` |
| fixture | `fixtures/analysis.rs` | `fixture/contract27b.rs` |
| 시험 틀 | | `support`(27.36) |

- **매니페스트.** `crates/hbs_workspace/Cargo.toml`의 일반 의존에 `hbs_catalog`, `hbs_bench`, `hbs_plan`을 더했다(계획 9절의 행 b 줄. `hbs_schema`는 행 a가 앞당겼다, 27.13의 1). 기능 `fixtures`는 fixture가 값을 짓는 순수 크레이트 `hbs_text`, `hbs_schema`, `hbs_script`의 `fixtures`를 켠다. 시험에서만 `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_files`의 `fixtures`를 쓴다(S2-G8과 S2-G11의 시험이 이름 부르는 N 차선의 fixture: `product_place()`, `example_project()`, `demo_project()`, `std_registry()`, `registry_demo()`, `dut_ecu_a()`, `completion_cases()`). `Cargo.lock`은 `hbs_workspace` 항목의 의존 셋만 바뀌었다(`cargo update` 없이).
- **바뀐 기존 시험.** `hbs_workspace`에는 없다. 행 a, S2-G3, 행 a2, S2-G3b의 시험은 고치지 않은 채 통과한다. 고친 것은 `tests/hbs_workspace.rs`(모듈 `registry`, `analysis`, `derived`와 머리 주석), `tests/surface/mod.rs`, `tests/fixture/mod.rs`(모듈 하나씩)와 `tests/support/`(더한 것, 27.36)다. 다른 크레이트에서 바뀐 시험은 `hbs_plan`의 둘이다(27.38의 "다른 크레이트에서 고친 것" 2).

### 27.29 표면

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Generation`, `PackState`, `RegistrySnapshot`, `CommandId`는 `hbs_catalog`의 것, `Diagnostic`, `Digest`, `Name`, `TypeName`은 `hbs_schema`의 것, `Script`, `FixRefusal`, `hbs_script::TokenClass`, `hbs_script::OutlineKind`는 `hbs_script`의 것(뒤의 둘은 이 크레이트의 같은 이름의 감싸개 `TokenClass`, `OutlineKind`와 다르다), `Plan`은 `hbs_plan`의 것, `ByteRange`, `LineId`, `Patch`, `Revision`, `TextDocument`는 `hbs_text`의 것이다. 뷰는 `hbs_files`에 의존할 수 없으므로(`layers.json`) 그 값은 넘겨준다. 원문 뷰의 일반 의존에는 `hbs_plan`이 없으므로(`hbs_view_source.md` 1절) 후보의 종류와 완성의 한도도 넘겨준다.

```rust
// 넘겨준 값
pub use hbs_files::{ChainError, FindProjectError, InputError, TomlError, excerpt};   // Excerpt, FileKind는 27.15
pub use hbs_files::InputLimitExceeded;                                                // FU-LANG: ProjectFileProblem::Limit
pub use hbs_plan::{CandidateKind, COMPLETION_ITEMS_MAX};                             // + Copy. 한도는 200

// 레지스트리 공급(27.30)
#[non_exhaustive] pub struct PackPlaceInputs { pub product: Arc<Path> }
impl PackPlaceInputs { pub fn new(product: Arc<Path>) -> PackPlaceInputs; }
pub struct FileFindings { pub path: Arc<Path>, pub diagnostics: Arc<[Diagnostic]>, pub text: Arc<str> }
#[non_exhaustive] pub enum ProjectFileProblem { Unreadable(IoFailure), NotToml(TomlError), Decode(FileFindings) }
                                                                      // FU-LANG: + Limit(InputLimitExceeded)(끝의 「꾸러미 FU-LANG」)
#[non_exhaustive] pub enum ProjectFileState { NoFolder, NotFound, SearchFailed(FindProjectError), Read(FileFindings),
    Problem { path: Arc<Path>, problem: ProjectFileProblem } }
pub struct PackGroupFile { pub id: CommandId, pub file: Arc<str>, pub document: Arc<TextDocument>, pub script: Arc<Script>, pub digest: Digest }
pub struct RegistryReady { /* 비공개 */ }
impl RegistryReady {
    pub fn new(snapshot: RegistrySnapshot, project_file: ProjectFileState, pack_groups: Arc<[PackGroupFile]>) -> RegistryReady;
    pub fn snapshot(&self) -> &RegistrySnapshot;  pub fn project_file(&self) -> &ProjectFileState;
    pub fn pack_groups(&self) -> &Arc<[PackGroupFile]>;
}
#[non_exhaustive] pub enum RegistryState { Loading { previous: Option<RegistryReady> }, Ready(RegistryReady), NotInThisStage }   // + Send, Sync
pub enum RegistryEvent { Changed(Arc<RegistryState>) }
pub struct Registries { /* 비공개 */ }                                // impl EventEmitter<RegistryEvent>
impl Registries {
    pub fn new(places: PackPlaceInputs, project: Entity<Project>, documents: Entity<Documents>, cx: &mut Context<Self>) -> Self;
    pub fn state(&self) -> Arc<RegistryState>;  pub fn reload(&mut self, cx: &mut Context<Self>);
}

// 분석(27.31, 27.32)
pub const ANALYSES_RUNNING_MAX: usize = 2;                            // [출발점]
pub struct AnalysisKey { pub document: DocumentId, pub revision: Revision, pub registry: Option<Generation>,
    pub inputs: u64, pub context: u64 }                               // + Copy, Hash
pub struct Now { pub revision: Revision, pub registry: Option<Generation>, pub inputs: u64, pub context: u64 }   // + Copy, Hash
pub enum CheckLayer { Text, Registry, Bench }                         // + Copy, Hash
impl CheckLayer { pub const fn index(self) -> usize; }
pub const CHECK_LAYERS: [CheckLayer; 3];                              // Text, Registry, Bench
#[non_exhaustive] pub enum ProfileProblem { Chain(ChainError), Findings(Arc<[FileFindings]>),
    Procedures(ProcedureProblem) }                                    // Procedures: S2-G11(27.40)
#[non_exhaustive] pub enum ProcedureProblem { Input(InputError),
    NotText { path: Arc<Path>, valid_up_to: usize, excerpt: Option<Box<Excerpt>> },    // S2-G11(27.40)
    NotUnicode { path: Arc<Path> } }                                  // NotUnicode: FX-GEN-W(27.40.1)
#[non_exhaustive] pub enum ProjectFileFault { Search(FindProjectError),
    File { path: Arc<Path>, problem: ProjectFileProblem } }           // FX-GEN-W(27.40.1)
#[non_exhaustive] pub enum LayerReason { NotThisKind, NotToml, RegistryLoading, ProjectFile(ProjectFileFault),
    NoDutProfile, DutProfileNotLoaded(ProfileProblem), PathNotUnicode, PackGroups(ReachError) }
                                                                      // PathNotUnicode: S2-RF-G(27.42)
                                                                      // ProjectFile의 원인, ProfileNotLoaded를 지움: FX-GEN-W(27.40.1)
pub enum LayerState { Done, Unavailable(LayerReason) }
pub enum Freshness { Current, Stale }                                 // + Copy, Hash. 현재 / 낡음
pub fn freshness(of: &AnalysisKey, now: &Now) -> [Freshness; 3];      // 진짜
pub enum TomlTokenClass { TableKey, Key, Text, Integer, Bool, Other } // + Copy, Hash
pub enum TokenClass { Script(hbs_script::TokenClass), Toml(TomlTokenClass) }   // + Copy
pub struct SourceToken { pub range: ByteRange, pub class: TokenClass }          // + Copy
pub enum OutlineKind { Script(hbs_script::OutlineKind), Table }       // + Copy
pub struct OutlineEntry { pub kind: OutlineKind, pub title: Option<Arc<str>>, pub line: LineId, pub range: ByteRange,
    pub depth: u32, pub test: Option<TestKey> }
pub enum FixState { Fix(Arc<[Patch]>), NoFix, Refused(FixRefusal), NoFixFunction }
pub struct Finding { pub diagnostic: Diagnostic, pub layer: CheckLayer, pub fix: FixState }
pub struct AnalysisInput { pub path: Arc<Path>, pub digest: Digest }
pub struct PackNote { pub pack: TypeName, pub state: PackState }
pub struct DocumentAnalysis { pub key: AnalysisKey, pub kind: FileKind, pub script: Option<Arc<Script>>,
    pub not_toml: Option<TomlError>, pub tokens: Arc<[SourceToken]>, pub outline: Arc<[OutlineEntry]>,
    pub indent_unit: Option<usize>, pub findings: Arc<[Finding]>, pub layers: [LayerState; 3],
    pub inputs: Arc<[AnalysisInput]>, pub pack_notes: Arc<[PackNote]>, pub plan: Option<Arc<Plan>> }   // + Send, Sync
#[non_exhaustive] pub enum AnalysisError { UnknownDocument, StaleBase { base: Revision, current: Revision },
    Unavailable(LayerReason), NotInThisStage }
pub enum AnalysisEvent { Updated { id: DocumentId, analysis: Arc<DocumentAnalysis> }, Stale { id: DocumentId },
    UnsavedInputs { id: DocumentId, paths: Arc<[Arc<Path>]> }, Completions(Arc<CompletionList>) }
pub struct Analysis { /* 비공개 */ }                                  // impl EventEmitter<AnalysisEvent>
impl Analysis {
    pub fn new(documents: Entity<Documents>, project: Entity<Project>, registries: Entity<Registries>,
        context: Entity<WorkspaceContext>, cx: &mut Context<Self>) -> Self;
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentAnalysis>>;
    pub fn now(&self, id: DocumentId) -> Option<Now>;
    pub fn unsaved_inputs(&self, id: DocumentId) -> Arc<[Arc<Path>]>;
    pub fn complete(&mut self, id: DocumentId, base: Revision, offset: usize, cx: &mut Context<Self>) -> Result<CompletionRequest, AnalysisError>;
}

// 완성(27.33)
pub struct CompletionRequest(/* 비공개 */);                           // + Copy, Hash. 공개 생성자 없음
pub enum ItemPack { NoPack, Pack(PackNote), NotNamed }
pub struct CompletionItem { pub label: Arc<str>, pub kind: CandidateKind, pub help: Option<Arc<str>>, pub pack: ItemPack,
    pub patches: Arc<[Patch]> }
pub struct CompletionList { pub request: CompletionRequest, pub document: DocumentId, pub revision: Revision,
    pub registry: Option<Generation>, pub offset: usize, pub items: Arc<[CompletionItem]>, pub left_out: usize }   // + Send, Sync
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `PackPlaceInputs` | 폴더 없이도 아는 팩 자리 | 2단계에는 제품 자리 하나다. 사용자 자리는 읽지 않는다(OD-62 (a)) |
| `FileFindings` | 한 파일에 대한 복호기의 지적과 그 파일의 글 | 지적의 범위는 `text`의 범위다. 발췌는 `excerpt(text.as_bytes(), range)`다 |
| `ProjectFileState` | 연 폴더의 프로젝트 파일에 대해 찾은 것 | 27.30의 3 |
| `PackGroupFile` | 고른 팩의 그룹 명령 하나의 명령 파일, 해석한 것 | 레지스트리에 그 id의 그룹 명령이 있다 |
| `RegistryReady` | 발행한 레지스트리 하나 | 세대는 이 서비스 안에서만 견준다 |
| `AnalysisKey` | 발행한 분석 하나가 무엇으로 지어졌나 | 네 수(판, 레지스트리, 입력, 문맥)를 서로 견주지 않는다(27.9) |
| `CheckLayer` | 설계 6.10절의 검사 층 셋 | `hbs_schema::Layer`와 다르다(계획 2.3절) |
| `LayerState`, `LayerReason` | 층이 돌았나, 돌지 않았으면 왜 | `Unavailable`이면 그 층의 발견이 하나도 없다 |
| `Freshness` | 파생 값이 지금 입력의 것인가 | `ux.md` 3절의 `현재` / `낡음` |
| `SourceToken` | 언어의 토큰 하나 | 부류이고 색이 아니다(계획 2.3절). 문서 차례이고 겹치지 않는다 |
| `OutlineEntry` | 개요의 항목 하나 | `range`가 오르는 차례다 |
| `Finding` | 진단 하나와 그 층과 그 수정 | 수정의 패치는 `key.revision`의 범위다 |
| `DocumentAnalysis` | 문서 하나의 판 하나의 분석 | 27.31, 27.32 |
| `CompletionList` | 완성 요청 하나의 답 | 27.33 |

- 오류와 값의 열거에는 `Display`가 없다(10절 1번). 사용자가 보는 글은 그것을 보이는 층(원문 뷰, 조립)이 갖는다.
- 넓힐 수 있는 열거는 `#[non_exhaustive]`다(`ProjectFileProblem`, `ProjectFileState`, `RegistryState`, `ProfileProblem`, `ProcedureProblem`, `LayerReason`, `AnalysisError`). 쓰는 쪽은 모르는 갈래를 FB-2의 꼴로 보인다. `PackPlaceInputs`도 `#[non_exhaustive]`이고 `new`로 짓는다: 3단계가 사용자 자리를 더해도 쓰는 쪽이 깨지지 않는다(계획 G-14). 사건의 열거(`RegistryEvent`, `AnalysisEvent`)와 값의 구조체는 넓히지 않는다: 쓰는 쪽(원문 뷰의 시험, S2-G9)이 손으로 분석을 짓는다(OD-45).
- `DocumentAnalysis`, `CompletionList`, `RegistryState`는 `Send + Sync`다. 원문 뷰가 장식을 배경 실행기에서 짓는다(계획 2.2절의 5).

### 27.30 레지스트리 공급 (`Registries`)

[계획 4.3의 15~17, B-4] 이 크레이트는 팩이나 타입이 무엇인지에 대해 자기 규칙을 더하지 않는다. 발견, 읽기, 다이제스트, 적재는 `hbs_files::load_registry`, 고르기, 단위, 복호, 명령은 `hbs_catalog::Registry::build`다. 모두 배경 실행기에서 한다. 프로세스를 띄우지 않고 팩의 코드를 돌리지 않는다(PF-5).

1. **뿌리와 프로젝트 폴더.** 연 폴더의 뿌리는 `Project`의 상태(`Scanning`, `Ready`, `Failed`)가 가진 뿌리다. `NoFolder`이면 프로젝트 파일은 `NoFolder`이고 프로젝트 자리가 없다. 뿌리가 있으면 `P = hbs_files::find_project(뿌리)`다: 뿌리이거나 그 조상이다(`hbs_files.md` 18절). `Ok(None)`은 `NotFound`, `Err(e)`는 `SearchFailed(e)`다.
2. **자리.** 적재기의 `PackPlaces`는 제품 자리 `PackPlaceInputs::product`와, `P`가 있을 때 `hbs_files::project_pack_place(P)`(`<P>\.hbstudio\packs`)다. 프로젝트 자리는 **그 폴더가 있을 때만** 준다(꾸러미 S2-C 결정 32절의 2): 없는 폴더는 문제가 아니다. 없는 제품 자리는 레지스트리의 문제(`Place(Unreadable { .. })`)로 남는다. 사용자 자리는 주지 않는다(`PackPlaces { user: None, .. }`): 레지스트리의 문제 `PlaceNotRead { User }` 하나가 그렇게 말한다(`hbs_catalog.md` 23.3절). 계약 변경 S3-CS 뒤로 명령줄은 사용자 자리를 읽지만 앱은 S3-GW2 전까지 읽지 않는다(꾸러미 S3-C 결정 6절의 3). 제품 자리의 std 팩은 적재기의 제품 팩 확인으로 `Product`다(`hbs_files.md` 33절, 명령줄과 같은 함수).
3. **프로젝트 파일.** `<P>\hbstudio.toml`을 `std::fs`로 통째로 읽는다(크기의 한도는 계획과 계약 50이 정하지 않았다, 27.38의 묻는 것 3). 뒤에 바뀜: 공통 입력 표의 `Project` 행(`hbs_files.md` 35절)으로 읽고, 크기나 줄이 한도를 넘으면 `Problem { path, problem: Limit(InputLimitExceeded) }`다(끝의 「꾸러미 FU-LANG」, 꾸러미 FU-LANG, main `80c44b1`). 읽지 못하면 `Problem { path, problem: Unreadable(IoFailure) }`, TOML이 아니면 `NotToml(TomlError)`(`hbs_files::parse_toml`, 발췌가 든다), `hbs_bench::decode_project`의 값이 `None`이면(오류인 지적이 있다) `Decode(FileFindings)`다. 값이 있으면 `Read(FileFindings)`이고 그 지적은 오류가 아닌 것들이다(없으면 빈 목록). `SearchFailed`와 `Problem`이면 레지스트리는 프로젝트 없이(프로젝트 자리 없이, 고정 없이) 짓고, **그 폴더의 어느 문서도 그것에 결합하지 않는다**: 분석의 레지스트리 층과 벤치 층은 `Unavailable(ProjectFile)`이고 완성은 `Unavailable(ProjectFile)`이다(설계 4장, I6: 고정하지 않은 판에 결합하면 테스트가 찾은 것에 묶인다).
4. **짓기.** `load_registry(&자리, 프로젝트, &[])`, 그다음 `Registry::build(조각, UnitTable::product())`다(B-4 (a)의 답: 제품 단위 표는 `hbs_schema::UnitTable::product()`이고 이 크레이트는 표를 베끼지 않는다). `states`는 비었다: 2단계에는 신뢰 기록이 없다(`hbs_machine_store`는 3단계). 그래서 제품 자리의 팩은 `ProductUnverified`, 프로젝트 자리의 팩은 `NotEnabled`이고 `Enabled`는 생기지 않는다(B-4 (b), `hbs_files.md` 29.1절의 4). 코드 없는 팩은 상태와 상관없이 선언을 내고, 코드 있는 팩은 아무것도 내지 않고 문제로만 보인다(결정 2절의 OD-35와 OD-39, ADR 0028).
5. **발견의 한계.** 발견은 링크를 따라가지 않고, 팩 수의 한도를 넘은 자리(`TooMany`)는 팩을 하나도 주지 않는다(꾸러미 S2-C 결정 32절의 6, `hbs_files.md` 19절). 이 크레이트는 그 자리를 다시 훑지 않는다: 문제가 레지스트리에 있다.
6. **스냅샷과 세대.** `RegistrySnapshot { generation, content, registry }`의 `content`는 `hbs_files::registry_content_digest`(고른 팩마다 `(id, version, digest)`와 `pins()`)다. `generation`은 이 서비스가 준다: 처음 발행하는 레지스트리가 1이고, 짓기가 끝났을 때 `content`가 발행한 것과 다르거나 `project_file`이 다르거나 레지스트리의 `problems()`가 다르면(`==`) 하나 오른 새 `RegistryReady`를 발행한다. 셋 다 같으면 새 세대도 새 값도 없다(다시 훑기가 같은 팩을 찾으면 분석은 낡지 않는다). 세대는 이 서비스 안에서만 견준다. (`problems()`는 꾸러미 S2-G11의 계약 변경이다, 꾸러미 S2-CG 결정 28절의 1: 고르지 않은 팩의 매니페스트가 다르게 깨지면 새 문제를 보인다. 27.40.)
7. **상태와 사건.** 짓기가 시작하면 `Loading { previous }`(발행한 것이 있으면 그것)가 되고 `Changed`가 나온다. 끝나면 `Ready(발행한 것)`이 되고 `Changed`가 나온다. 한 번에 짓기 하나가 돌고, 도는 동안 온 요청은 끝난 뒤의 짓기 하나로 합쳐진다. 늦게 온 결과는 계획 G-10의 규칙(그 사이에 폴더가 바뀌었으면 놓지 않는다)을 따른다.
8. **다시 짓는 때.** `new`(첫 짓기), `reload`, `Project`가 폴더를 열거나 닫거나 훑기를 끝냈을 때(`ProjectEvent::Changed`가 `NoFolder`, `Failed`, 또는 놓인 것과 다른 세대(`ProjectSnapshot::generation`)의 `Ready`를 실을 때. 색인과 저장 안 된 항목만 바뀐 같은 세대의 새 스냅샷(27.16의 9)으로는 다시 짓지 않는다), `Documents`가 `Saved`를 알린 문서가 `<P>\hbstudio.toml`이거나 팩 자리(제품 자리, 있으면 프로젝트 자리) 아래의 파일일 때다. 파일을 지켜보지 않는다(27.4의 14).
9. **팩 그룹의 줄**(꾸러미 S2-C 결정 29절의 2). 계획은 레지스트리가 아니라 팩의 명령 파일에서 그룹의 줄을 펼친다(`PlanInput::pack_groups`). 그래서 서비스는 짓기 전에 조각의 `GroupFilePart`들을 남겨 두고, 레지스트리에 그 id의 그룹 명령(`CommandKind::Group`, 출처 `CommandOrigin::Pack`)이 있는 것만 `hbs_text::TextDocument::parse`와 `hbs_script::parse`로 배경에서 읽어 `PackGroupFile`로 낸다. 차례는 레지스트리의 명령 차례다. 레지스트리가 그 파일에서 명령을 만들지 않았으면(오류가 든 파일, 그룹 줄이 정확히 하나가 아닌 파일) 그 파일은 없다.

### 27.31 분석: 일정, 키, 발행, 신선도 (`Analysis`)

[계획 4.3의 18, 19, G-10, G-11]

1. **따르는 것.** `Documents`의 사건(열린 문서마다 분석을 잡고, `Changed`이면 `Stale`을 내고 새 판을 잡고, `Closed`이면 그 문서의 것을 모두 버린다), `Project`의 `InputsChanged`(입력 세대), `Registries`의 `Changed`(레지스트리 세대), `WorkspaceContext`의 `Changed`(문맥 세대)다.
2. **일정과 한도.** 문서마다 발행한 분석은 많아야 하나, 도는 분석이 하나, 기다리는 것이 하나다. 새 키가 기다리던 것을 바꾼다. 모든 문서를 합쳐 `ANALYSES_RUNNING_MAX`개까지 돈다. 나머지는 기다리고, 마지막으로 바뀐 문서가 먼저다. gpui는 도는 닫힘을 멈추지 않으므로 한도는 시작하는 것에 건다.
3. **키.** 분석은 그 판의 글, 레지스트리(`Ready`나 `Loading { previous: Some }`의 것. 그 세대가 `key.registry`이고, 결합하지 않았으면 `None`), 입력 세대(`Project::inputs`), 문맥 세대로 짓고 그 넷을 `AnalysisKey`에 싣는다.
4. **발행.** 결과는 그 순간의 문서 판이 `key.revision`과 같을 때만 발행하고 `Updated`를 낸다. 아니면 버리고 기다리던 분석을 시작한다. `snapshot(id)`은 첫 분석이 발행되기 전에는 `None`이다: "아직 분석하지 않음"이고 쓰는 쪽은 `찾는 중`으로 보인다(빈 개요나 "문제 없음"이 아니다).
5. **낡음.** 발행한 키가 기대는 것(판, 레지스트리 세대, 입력 세대, 문맥 세대)이 바뀌면 곧바로, 다시 짓기 전에, 그리고 다시 짓기가 뒤에 실패해도 `Stale { id }`를 낸다. `now(id)`가 견줄 값이다: 지금 판, 지금 레지스트리 세대(3의 규칙), `Project::inputs()`, 문맥 세대. 서비스가 그 문서의 상태를 쥐지 않으면(열려 있지 않음) `None`이다.
6. **`freshness(key, now)`**(진짜). 층마다다(`CHECK_LAYERS`의 차례): 텍스트 층은 판이 같으면 `Current`, 레지스트리 층은 그에 더해 레지스트리 세대와 입력 세대가 같으면, 벤치 층은 그에 더해 문맥 세대가 같으면 `Current`다. 그래서 다시 훑기나 문맥의 바뀜은 텍스트 층의 표시를 흐리지 않는다.
7. **문서 옆의 파일**(3부, OD-34 (a)). 계획 입력의 파일(들여온 파일의 닫힘, DUT 프로필의 사슬, 목록의 프로필, 절차 파일)은 디스크에 저장된 바이트다. 입력 세대가 바뀔 때 읽고, 글자를 칠 때마다 읽지 않는다: 글자 하나는 이미 쥔 바이트로 다시 해석하고 다시 결합한다. `inputs`가 읽은 파일마다 다이제스트를 싣는다. 그 가운데 저장 안 된 편집이 있는 열린 문서가 있으면 분석은 사용자가 지금 보지 않는 바이트로 지은 것이다: `unsaved_inputs(id)`가 그 파일들이고, 그 집합이 바뀌면 `UnsavedInputs`를 낸다. 쓰는 쪽은 그것을 보인다(`ux.md` 4.8절 원문 뷰의 진단 띠).

### 27.32 분석: 종류마다 하는 일

종류는 문서의 경로의 `hbs_files::kind_of`다(27.16의 1과 같은 규칙. 이름의 무늬는 이 크레이트에 없다).

1. **`Test`(`.hbt`).**
   - **텍스트 층**(S2-G8): `hbs_script::parse`가 `script`, 진단(구문과 구조), `indent_unit`을 준다. 진단마다 `Finding { layer: Text }`다. 토큰은 `hbs_script::tokens`(`TokenClass::Script`), 개요는 `hbs_script::outline`에 줄마다의 범위(그 줄의 `Line::content`. `LineId`에서 찾는 표 하나로 배경에서)와 테스트 항목의 `TestKey`(27.16의 5의 규칙: 그 테스트의 첫 타입 있는 `id` 줄의 이름, 없으면 쓴 그대로의 제목)를 더한 것이다. 이 층은 언제나 돈다(`Done`).
   - **수정**(S2-G8, 27.34): 텍스트 층의 진단마다 `hbs_script::quick_fix`에 묻는다.
   - **레지스트리 층**(S2-G11): `hbs_plan::build`(계약 25)를 레지스트리와 함께, **프로필 없이** 부른다(OD-45 (a), N OD-70 (a)). 입력은 문서(그 판의 바이트), 그 `import`의 닫힘(`hbs_plan::close_imports`, 읽기는 `hbs_files::read_import`: 저장된 바이트), 레지스트리의 팩 그룹 파일(27.30의 9의 `PackGroupFile`을 `pack_groups`로)이다. 계획의 진단 가운데 스크립트의 것(이미 텍스트 층에 있다)이 아닌 것이 이 층의 발견이다(`Finding { layer: Registry, fix: NoFixFunction }`). 레지스트리가 없으면(`Loading { previous: None }`) `Unavailable(RegistryLoading)`, 프로젝트 파일이 쓸 수 없으면(27.30의 3) `Unavailable(ProjectFile(원인))`이다(원인은 꾸러미 FX-GEN-W, 27.40.1의 5).
   - **벤치 층**(S2-G11, 꾸러미 FX-GEN-W가 고침: 27.40.1): 문맥의 DUT 프로필(`ContextSnapshot::dut`)이 없으면 `Unavailable(NoDutProfile)`이다(문맥의 프로필은 화면에서 고른다: `작업공간: DUT 프로필 고르기`, 프로젝트 폴더마다 되살린 선택, `hbstudio.md`. 고르지 않았거나 되살리지 않았으면 이것이다. 꾸러미 FX-GEN-W2가 2단계의 낡은 문장 「고르는 화면이 없으므로 앱에서는 늘 이것이다」를 고쳤다). 있으면 `hbs_files::read_profile_chain`과 `hbs_bench::decode_dut_layer`, `resolve_profile`로 읽고, 그 사슬의 절차 파일을 모두 읽는다(판단 D-22, `hbs_cli.md` 20.4의 A6). 프로필이나 그 절차 파일 하나를 읽지 못하거나 오류가 있으면 `Unavailable(DutProfileNotLoaded(이유))`다. `duts` 줄이 이름 짓는 프로필 모두(`hbs_plan::listed_profiles`)는 실행의 프로필의 폴더의 `<이름>.dut.toml`을 사슬과 절차 파일과 함께 같은 규칙으로 읽는다(결정 2절의 OD-41 = N OD-69 (a), 판단 D-19, `hbs_cli.md` 20.4의 A8). 그 파일이 없으면 계획의 입력에 넣지 않고, 읽지 못하면 `Listed::NotLoaded`로 준다: 층은 돌고, 계획이 그 이름에 경고(`dut-profile-unknown`, `dut-profile-unreadable`)를 세운다(판단 D-21). 계획은 `build_with`를 그 프로필(`PlanInput::dut`, 가장 가까운 층의 절차 파일과 함께), 목록(`listed`), 먼 층의 절차 파일(`ProcedureLayers`)로 부른 것이고(꾸러미 FX-GEN-W2부터 그 입력은 명령줄과 같은 `hbs_plan::assemble`이 놓고 계획은 `build_assembled`다, 27.40.2), 그 진단 가운데 프로필 없는 결합(레지스트리 층)에 없는 것이 이 층의 발견이다(`layer: Bench, fix: NoFixFunction`). 레지스트리 층이 돌지 않았으면 벤치 층도 같은 이유로 돌지 않는다.
   - **계획.** `plan`은 세 층이 모두 `Done`일 때만 `Some`(벤치 층의 `build`가 낸 계획)이다. 풀리지 않은 줄이 든 계획을 돌 수 있는 것으로 발행하지 않는 일은 계약 25의 것이다(`Plan`과 `RunnablePlan`).
   - **팩의 표시**(S2-G11, 계획 4.3의 16, OD-39): `pack_notes`는 레지스트리 층이 돌았을 때, 이 문서의 `uses` 줄이 묶는 타입의 팩(`Registry::lookup`과 `pack_of_type`)과 `call` 줄이 부르는 팩 그룹 명령의 팩(`CommandOrigin::Pack`) 가운데 상태가 `Enabled`가 아닌 것이다(계약 변경 S3-CS 전에는 `Product`도 뺐다). 레지스트리의 팩 차례, 팩마다 한 번이다. 2단계에는 std 팩이 `ProductUnverified`(`제품 자리(미검증)`)였고, 3단계에는 확인된 std가 `Product`(`제품 자리(확인됨)`, `ux.md` 3절: 진단 띠에 `제품 자리(미검증)`이 보이던 자리)다. 프로젝트 팩은 `NotEnabled`(`허용 안 됨`)다. 그래서 std 타입을 쓰는 문서에는 늘 표시가 있다. 레지스트리 층이 돌지 않았으면 비었다.
2. **TOML 종류**(`DutProfile`, `SimModel`, `Bench`, `Project`, `PackManifest`, `TypeFile`).
   - **텍스트 층**(S2-G8): `hbs_files::parse_toml`의 나무다. 토큰은 나무의 범위에서: 값이 표이거나 표의 배열인 키는 `TableKey`, 다른 키는 `Key`, 값은 `Text`, `Integer`, `Bool`, `Other`(배열은 원소마다). 나무에 주석의 범위가 없어서 주석의 부류는 없다(B-3 (a)). 개요는 값이 표인 항목과 표 배열의 원소마다 하나다(`OutlineKind::Table`, `title`은 뿌리부터의 키를 `.`으로 이은 것, `line`과 `range`는 그 키가 있는 줄, `depth`는 품은 표의 수, `test`는 `None`). 범위의 차례다. 해석기가 거절하면 `not_toml`이 그 오류(`TomlError::Syntax`, 발췌가 든다)이고 토큰과 개요는 비었다. 어느 쪽이든 이 층은 `Done`이다. `script`와 `indent_unit`은 `None`이다. 거절은 이 층의 발견 하나이기도 하다(FR-UXA-12: 그 자리가 화면 어디에도 보이지 않았다): 종류 `toml-syntax`(`hbs_files`의 기술 파일 사례가 같은 거절에 쓰는 철자), 심각도 오류, 층 `syntax`, 범위는 해석기가 준 범위(주지 않았으면 글의 처음), 글은 명령줄의 낱말 뒤에 해석기의 글을 그대로(`TOML이 아니다: 해석기 원문: {detail}` / `Invalid TOML: Parser raw text: {detail}`, 꾸러미 UXR-L2가 표지를 더함), `Finding { layer: Text, fix: NoFixFunction }`. 그래서 밑줄, 메시지 띠, 다음 진단, 문제 패널이 그 자리를 보인다.
   - **레지스트리 층**(S2-G11): 그 종류의 복호기(계약 23과 24: `decode_dut_layer`, `decode_sim_model`, `decode_bench`, `decode_project`, `decode_manifest`, `hbs_catalog::decode_type`)를 레지스트리의 단위 표(`Registry::units`)로 부른다. 복호기가 기대하는 이름을 받는 곳에서는 명령줄의 적재기(계약 50)가 주는 이름을 주고, 그것이 정하지 않은 곳은 `None`이다. DUT 프로필은 그 뒤에 그 문서를 잎으로 하는 사슬의 풀이 지적을 단다(꾸러미 FX-GEN-W2, 27.40.2의 7). 지적마다 `Finding { layer: Registry, fix: NoFixFunction }`이다. 벤치 파일은 그 뒤에 `[dut.<이름>]`의 이름 가운데 프로젝트에 그 프로필이 없는 것마다 경고 하나를 더한다(GEN-X-05, 27.40.1의 6). 나무가 없으면(`not_toml`) 복호기가 읽을 것이 없어 이 층은 `Unavailable(NotToml)`이다("발견 없음"이 아니다). 레지스트리가 없거나 프로젝트 파일이 쓸 수 없으면 `.hbt`와 같은 이유다.
   - **벤치 층**: `Unavailable(NotThisKind)`.
3. **`Other`**: 토큰도 개요도 발견도 없고, 세 층이 모두 `Unavailable(NotThisKind)`이며, `key.registry`는 `None`이다.
4. **이름 무늬가 없는 TOML 파일**(B-3 (b), 결정 21절의 8, 지시의 4). `settings.toml`처럼 `hbs_files.md` 24절의 이름이 아닌 `.toml` 파일은 `FileKind::Other`다. 분석은 3의 `Other`가 하는 일만 한다: 확장자 `.toml`에서 TOML임을 읽지 않는다(AGENTS 2.1: 이름에서 뜻을 추론하지 않는다. 종류는 `kind_of` 하나다, 27.16의 1). 그래서 그 파일은 색 없이 그려지고 개요가 없으며, 원문 뷰는 세 층이 돌지 않았음을 그 이유(`NotThisKind`)와 함께 보인다(보이는 글은 원문 뷰의 것이다). 그 파일에 색을 입히려면 N 차선이 `FileKind`에 갈래를 더해야 한다(27.38의 묻는 것 1). `kind_of`는 바꾸지 않았다. 설정 파일을 읽는 것은 분석이 아니라 `Settings`다(27.7).
5. 분석은 문서의 바이트를 바꾸지 않고, 프로세스를 띄우지 않고, 파일을 쓰지 않는다.

### 27.32.1 프로젝트 검사 (꾸러미 FX-PRJ, 판정 96 물결 3, FR-UXA-45, FR-GAP-19)

ADR 0032 Q가 「4단계를 다시 정할 때 본다」고 미룬 프로젝트 범위 분석을 주도 세션의 판단(FX-PRJ 지시의 판단 1~5)이 닫았다. 결정 기록은 [ADR 0042](../adr/0042-project-scope-of-the-problems-panel.md)다(문서 2차 FX-DOC2가 썼다). 문제 패널이 그것을 보인다(`hbs_view_problems.md` 1.1), 조립의 팔레트 명령은 `hbstudio.md` 49.31.2다.

```rust
pub const PROJECT_CHECK_FILES_MAX: usize = 500;                      // [출발점]
pub struct ProjectCheckKey { pub inputs: u64, pub registry: Option<Generation>, pub context: u64 }   // + Copy, Hash
pub enum CheckedText { Editor { document: DocumentId, revision: Revision }, Disk }                     // + Copy
pub enum FileCheck { Checked { text: Arc<TextDocument>, findings: Arc<[Finding]>, layers: Box<[LayerState; 3]>,
    profile: Option<Arc<Path>> }, NotRead(OpenError) }
pub struct CheckedFile { pub path: Arc<Path>, pub source: CheckedText, pub check: FileCheck }
pub struct ProjectCheckReport { pub folder: Arc<Path>, pub key: ProjectCheckKey, pub dut: Option<Arc<Path>>,
    pub files: Arc<[CheckedFile]>, pub limit: usize, pub left: usize, pub scan: ScanState }
#[non_exhaustive] pub enum ProjectCheckRefusal { NoFolder, Scanning, FolderUnreadable(IoFailure) }
pub enum ProjectCheckPhase { Idle, Running, Refused(ProjectCheckRefusal) }
pub struct ProjectCheckSnapshot { pub phase: ProjectCheckPhase, pub report: Option<Arc<ProjectCheckReport>>,
    pub freshness: Option<Freshness> }
pub enum ProjectCheckEvent { Changed(Arc<ProjectCheckSnapshot>) }
pub struct ProjectCheck { /* 비공개 */ }                            // impl EventEmitter<ProjectCheckEvent>
impl ProjectCheck {
    pub fn new(documents: Entity<Documents>, project: Entity<Project>, registries: Entity<Registries>,
        context: Entity<WorkspaceContext>, cx: &mut Context<Self>) -> Self;            // 상한 PROJECT_CHECK_FILES_MAX
    pub fn with_limit(/* new와 같은 넷 */, limit: usize, cx: &mut Context<Self>) -> Self;   // 시험이 작은 상한을 준다
    pub fn snapshot(&self) -> Arc<ProjectCheckSnapshot>;
    pub fn now(&self, cx: &App) -> ProjectCheckKey;
    pub fn check(&mut self, cx: &mut Context<Self>) -> Result<(), ProjectCheckRefusal>;
}
impl Analysis { pub fn project_check(&self) -> Entity<ProjectCheck>; }   // 앱이 쓰는 하나, Analysis::new가 만든다
```

1. **요청으로 돈다.** `check`를 부를 때만 돈다: 늘 도는 배경 분석이 아니고 유휴 폴링이 없다. 열린 폴더가 없으면 `NoFolder`, 훑는 중이면 `Scanning`, 뿌리를 읽지 못했으면 `FolderUnreadable`로 거절하고 단계(`phase`)가 그 이유를 말한다. 폴더의 상태가 바뀌면 거절한 단계는 `Idle`로 돌아간다.
2. **같은 검사.** 프로젝트 폴더(레지스트리가 찾은 프로젝트 파일의 폴더, 없으면 연 폴더) 아래에서 훑기가 보인 `FileKind::Test` 파일마다, 훑기의 차례로, 열린 문서의 분석과 같은 함수(`analysis::check_script`: 텍스트 층 `TextLayer::of_script`, 그다음 27.32의 1의 레지스트리 층과 벤치 층 `derived::script_layers`, 입력은 명령줄 A10과 같은 `hbs_plan::assemble`, 27.40.2)를 지금 문맥의 DUT 프로필과 레지스트리로 부른다. 그래서 한 파일의 발견은 같은 글의 열린 문서가 가질 발견이고, 같은 파일과 같은 프로필의 `hbs check` 진단이다. 열린 문서는 편집기의 글(`CheckedText::Editor`, 그 판), 열지 않은 파일은 문서를 여는 규칙(3.1, 27.18: `DOCUMENT_MAX_BYTES`, UTF-8, 줄 길이)으로 읽은 저장된 바이트(`Disk`)다. 문서로 열 수 없는 파일은 `NotRead(OpenError)`이고 검사하지 않는다. 문서 옆의 파일(import의 닫힘, 프로필의 사슬, 절차 파일)은 분석처럼 저장된 바이트이고, 한 검사의 읽개 하나가 같은 파일을 한 번만 읽는다.
3. **범위와 시점.** 보고는 폴더, 문맥의 프로필, 검사한 때의 입력 세대(`key`: `Project::inputs`, 결합한 레지스트리의 세대, 문맥 세대)를 싣는다. 그 뒤 `now()`가 `key`와 다르거나(저장, 다시 훑기, 레지스트리의 새 세대, 프로필·벤치·대상의 바뀜), 검사한 파일의 열린 문서가 바뀌었거나(`Changed`), 저장 안 된 편집으로 검사한 문서가 닫혔으면 `freshness`가 `Stale`(`낡음`)이다. 보고를 지우지 않고 다시 돌리지 않는다. 다른 폴더를 열거나 폴더를 닫으면 도는 검사를 끝내고 보고를 버린다(그 폴더의 것이 아니다). 열린 문서의 분석(27.31)은 이 서비스와 따로 그대로 돈다.
4. **상한.** 파일 수는 `PROJECT_CHECK_FILES_MAX`(코드 상수)까지 검사하고, 넘는 파일의 수가 `left`, 상한이 `limit`이다. 파일 하나의 크기는 문서를 여는 한도 `DOCUMENT_MAX_BYTES`이고 넘는 파일은 `NotRead(TooLarge { bytes, limit })`다. 훑기가 잘렸으면(`ScanState::Truncated`) `scan`이 그것을 말한다. 조용히 자르지 않는다.
5. **배경과 끝내기.** 검사는 배경 실행기에서 돈다(전경은 문서의 스냅샷 `Arc`만 모은다). 다시 부르면 도는 검사의 멈춤 깃발을 세워 다음 파일 앞에서 끝내고, 그 결과는 놓지 않는다. 새 보고가 오기 전까지 앞 보고가 남는다(단계 `Running`).
6. **바뀐 것.** `Job::run`의 `.hbt` 갈래를 `script_beyond`로 떼어 분석과 이 검사가 함께 부른다(동작은 그대로다). `usable`은 크레이트 안에 열었다.
7. **시험.** `tests/project_check/`: `fixtures/s8/multi_profile` 사본의 모든 `.hbt`(nova_a로, 열린 `listed.hbt`는 편집기의 글과 그 분석의 발견 그대로, 나머지는 디스크의 바이트로, `crates/hbs_cli/tests/fx_gen`이 적은 `hbs check` 종료 코드와 `selftest_listed`의 1·11행), 프로필 바꿈·프로필 파일 저장·열린 파일 편집·팩을 바꾼 레지스트리 다시 짓기 뒤의 `낡음`과 남은 보고, 상한 3의 `left`, 문서로 열 수 없는 파일 둘(`TooLarge`, `InvalidUtf8`), 연이은 두 요청의 보고 하나, 다른 폴더의 보고 버림, 거절 둘.

#### 27.32.1.1 선언으로 뺀 파일, 시작 전에 묻는 거절 (꾸러미 FX-UI3, 판정 96의 FX-PRJ 요청 1·3)

```rust
#[non_exhaustive] pub enum NotOnItsOwn { ProcedureFile, PackGroupFile }          // + Copy, Hash
pub struct LeftOut { pub path: Arc<Path>, pub why: NotOnItsOwn }
pub struct ProjectCheckReport { /* 위의 일곱 */, pub left_out: Arc<[LeftOut]> }   // 필드 하나 더함
impl ProjectCheck { pub fn refusal(&self, cx: &App) -> Option<ProjectCheckRefusal>; }
impl RegistryReady { pub fn group_command_files(&self) -> &[PathBuf]; }
```

1. **선언으로 가른다(요청 3).** 2의 `FileKind::Test` 파일 가운데 선언이 테스트 파일이 아니라고 말하는 파일은 따로 검사하지 않는다. 이름에서 짓지 않는다(`*.proc.hbt` 같은 이름은 아무것도 말하지 않는다).
   - **절차 파일.** 프로젝트 폴더 아래 훑기가 보인 DUT 프로필 파일마다, 그 파일이 스스로 적은 `procedures`(`hbs_bench::DutLayer::procedures`)가 가리키는 파일(`resolve_sibling`)이다. 사슬의 층은 같은 폴더의 파일이라 저마다 적는다. 복호는 레지스트리의 단위 표로 하고, 쓸 레지스트리가 없으면 제품 단위 표로 한다. 읽거나 복호하지 못한 프로필은 선언을 알 수 없어 아무것도 빼지 않는다(그 문서가 이유를 말한다).
   - **팩의 그룹 명령 파일.** 레지스트리가 찾은 모든 팩(고르지 않은 팩도)의 매니페스트 `[[command]]`의 `file` 가운데 읽은 것이다: `RegistryReady::group_command_files`(`<자리>\<팩 폴더>\<파일>`, 로더의 차례. 손으로 지은 `RegistryReady::new`에는 없다). 쓸 레지스트리가 없으면 알 수 없어 빼지 않는다.
   - 두 쪽 모두 정규 경로(`Documents`가 파일을 이름 짓는 규칙)로 견준다.
   - 뺀 파일은 `left_out`에 훑기의 차례로 그 까닭과 함께 든다. 검사하지 않고 상한(`limit`, `left`)에 세지 않는다. 그것을 쓰는 테스트 파일의 검사가 그 파일을 읽는다(2: 절차 파일과 import의 닫힘).
   - `import`로만 닿는 파일(예: `duts/family.hbt`, `commands/common.hbt`)은 선언이 없어 지금처럼 검사한다.
2. **시작 전에 묻는 거절(요청 1).** `refusal()`은 `check`가 지금 거절할 이유다(1의 셋: 폴더 없음, 훑는 중, 뿌리를 읽지 못함). `check`도 같은 함수로 거절한다. 조립의 팔레트가 이것으로 명령을 이유와 함께 끈다(`hbstudio.md` 49.31.2).
3. **시험.** `tests/project_check/fx_ui3.rs`: 팩 자리 폴더(`.hbstudio\packs`)를 연 프로젝트에서 `lab`의 그룹 명령 파일 셋이 빠지고 검사한 파일이 없음, 프로필이 다른 이름으로 선언한 `steps.hbt`는 빠지고 이름이 `.proc.hbt`인 선언 없는 파일은 검사함, 시작 전의 거절(폴더 없음, 훑는 중, 없음). 바꾼 `tests/project_check/mod.rs`의 `every_test_file_is_checked_as_hbs_check_checks_it`: nova_base·nova_b·orion이 선언한 절차 파일 셋이 `left_out`이다.

### 27.33 완성 (`Analysis::complete`)

[계획 4.3의 23, OD-3, B-5]

1. **거절**(곧바로, 차례대로). 없는 id는 `UnknownDocument`, `base`가 지금 판이 아니면 `StaleBase { base, current }`, 문서의 종류가 `Test`가 아니면 `Unavailable(NotThisKind)`, 쓸 레지스트리가 없으면 `Unavailable(RegistryLoading)`, 프로젝트 파일을 쓸 수 없으면 `Unavailable(ProjectFile)`이다. 거절한 호출은 아무것도 바꾸지 않고 사건이 없다.
2. **답.** 받은 호출은 `Ok(요청 번호)`이고 그 번호의 `Completions(목록)`이 꼭 하나 뒤따른다. 그 사이에 문서가 바뀌어도 답은 `base`의 것이다: 쓰는 쪽이 판과 레지스트리 세대를 견주어 지금 것이 아닌 목록을 버린다. 계산은 배경 실행기에서 하고, `base` 판의 해석은 발행했거나 돌고 있는 것을 쓴다(같은 판을 두 번 해석하지 않는다).
3. **후보.** `hbs_plan::complete`(계약 25)다. 입력은 문서(그 판), 그 `import`의 닫힘(27.32의 1의 레지스트리 층과 같은 읽기), 팩 그룹 파일(`pack_groups`), 레지스트리, 그리고 문맥의 DUT 프로필을 풀었으면 그 프로필과 절차 파일이다(꾸러미 FX-GEN-W2부터 벤치 층과 같은 입력이고 먼 층의 절차 파일은 `CompletionInput::layers`다, 27.40.2의 4)(풀지 못했거나 없으면 `None`: 그때는 `uses` 줄의 역할만 나온다). **후보와 차례는 그 함수의 것 그대로다**: 이 크레이트는 다시 정렬하지 않고 거르지 않는다. 그래서 역할이 어디서 오는지, 줄 머리의 키워드와 역할의 차례, `$name`의 자리와 차례도 계약 25의 규칙이다(`hbs_plan.md` 8절, 15절의 96~100. 지시의 2). 그룹의 정의는 `hbs_catalog::group_command`이고 그 함수는 마디를 읽은 문서(`&TextDocument`)를 받으며 `Param`과 `NotInDocument`로 거절한다(꾸러미 S2-C 결정 30절): 계약 25가 그것을 부르고 이 크레이트는 부르지 않는다.
4. **항목.** 후보마다 `CompletionItem` 하나: `label`, `kind`, `help`(없으면 "제공 안 됨"), `patches`(`base` 판의 범위, 오르는 차례. `uses` 줄이 없는 역할은 그 줄을 넣는 패치를 함께 지닌다. 쓰는 쪽은 패치를 모두 한 이력 걸음으로 적용한다), `pack`이다.
5. **항목의 팩**(`ItemPack`, 계획 4.3의 16, OD-39). 후보의 종류에서 레지스트리의 선언을 찾을 수 있는 것만 이름 짓는다.

   | 후보의 종류 | `pack` |
   |---|---|
   | `Type` | 그 이름의 타입(`Registry::lookup`이 `Found`)의 팩(`pack_of_type`)이면 `Pack(팩, 상태)`, 아니면 `NoPack` |
   | `Group` | 그 이름의 명령(`Registry::command`가 `Found`)의 출처가 `CommandOrigin::Pack(id)`이면 그 팩의 `Pack`, 아니면(파일의 그룹, 절차) `NoPack` |
   | `Unit` | 그 기호를 `Registry::pack_units()`의 팩이 선언했으면 그 팩의 `Pack`, 아니면(제품 단위) `NoPack` |
   | `Member`, `Argument`, `Word` | `NotNamed`: 타입의 선언이지만 계약 25의 후보가 그 타입을 이름 짓지 않는다(B-5 (b)가 열려 있다, 27.38의 묻는 것 2) |
   | `Keyword`, `Role`, `DutValue`, `Reference`와 그 밖 | `NoPack` |

   쓰는 쪽은 상태가 `Product`도 `Enabled`도 아닌 `Pack`을 항목 옆에 보이고(`ux.md` 3절의 `허용 안 됨`, `제품 자리(미검증)` 같은 낱말. `제품 자리(확인됨)`은 완성 항목에 붙지 않는다, `ux.md` 3절), `NotNamed`를 허용된 것으로 보이지 않는다.
6. **목록.** `request`, `document`, `revision`(= `base`), `registry`(결합한 레지스트리의 세대), `offset`(물은 캐럿), `items`(계약 25가 자른 대로 `COMPLETION_ITEMS_MAX`개까지), `left_out`(계약 25의 `omitted`)이다. 한도는 계약 25의 것 하나이고 이 크레이트는 다시 자르지 않는다(키트의 메뉴 한도 `MENU_ITEMS_MAX`도 200이다: 행 c2의 사실 시험).
7. **S2-G8과 S2-G11.** 프로필을 읽는 것은 3부(S2-G11)다. 그래서 S2-G8의 완성은 문맥에 프로필이 있어도 `dut: None`으로 묻고, S2-G8의 시험은 문맥에 프로필을 두지 않는다(계획 G-16). S2-G11이 3의 프로필을 잇는다.

### 27.34 빠른 수정

[OD-32 (a), 계획 4.3의 21] 수정은 분석과 함께 배경에서 짓고 발견에 붙는다(`Finding::fix`). 메뉴의 제목은 원문 뷰의 표가 진단의 종류로 정한다(행 c2).

1. 텍스트 층의 진단마다 `hbs_script::quick_fix(그 판의 문서, script, 진단)`에 묻는다: `Ok(패치)`는 `Fix(패치)`(수정 하나, `key.revision`의 범위), `Err(NoFix)`는 `NoFix`, 다른 거절(`NotOfThisDocument`)은 `Refused(그 값)`이다. `Refused`는 내부의 어긋남이고 "수정 없음"이 아니다: 쓰는 쪽이 알림으로 보인다(ER-4).
2. 다른 층(레지스트리, 벤치)의 발견과 TOML 복호기의 지적은 2단계에 수정 함수가 없다: `NoFixFunction`이다. `NoFix`와 가른다(묻지 않은 것을 "수정 없음"이라 하지 않는다).
3. 적용은 쓰는 쪽의 일이다: `Documents::edit(id, key.revision, 패치, NewStep)` 한 번이 한 이력 걸음이다. 그 사이에 판이 바뀌었으면 `StaleBase`이고 아무것도 바뀌지 않는다(3.3절 2번).

### 27.35 보장, 호출자의 의무, 가정하면 안 되는 것 (행 b)

**보장.**

- 두 서비스는 gpui 엔티티이고, 불변 `Arc` 값을 주고, 바뀐 것을 사건으로만 알리고, `cx.notify()`를 부르지 않는다(OD-15). IO와 해석과 결합은 배경 실행기에서, 상태 변경은 전경에서만 한다(PF-3). 늦게 온 결과가 지금 것과 맞지 않으면 버린다(계획 G-10, I3).
- 파생한 값은 무엇으로 지었는지를 싣는다(`AnalysisKey`, `CompletionList::revision`과 `registry`). "아직 분석하지 않음", "층이 돌지 않음", "레지스트리를 짓는 중"은 이유가 있는 값이다. 빈 목록, "문제 없음", 0으로 바꾸지 않는다(G-11, FB-5).
- 낡음은 사건으로 곧바로 알린다(`Stale`). 쓰는 쪽은 물어볼 필요가 없다.
- 이 크레이트는 진단 종류, 키워드의 철자, 단위, 타입의 멤버, 파일 이름의 무늬, 팩 자리, 완성 후보의 차례를 짓지 않는다. 보이는 것은 N 차선의 값의 글 그대로다(계획 3.3절).
- 허용되지 않은 팩의 선언을 결코 허용된 것으로 보이지 않는다: 상태를 싣고(`PackNote`, `ItemPack::Pack`), 모를 때는 모른다고 싣는다(`ItemPack::NotNamed`).
- 프로젝트 파일에 문제가 있으면 그 폴더의 문서를 아무것에도 결합하지 않는다.
- 한도는 코드 상수다: `ANALYSES_RUNNING_MAX`, 그리고 계약 25의 `COMPLETION_ITEMS_MAX`.
- 프로세스를 띄우지 않고, 팩의 코드를 돌리지 않고, 파일을 쓰지 않는다.

**호출자의 의무.**

- 사건을 구독해 바뀜을 안다(`cx.observe`를 쓰지 않는다).
- 발행한 분석을 그릴 때 `freshness(key, now)`로 층마다 견주고, `Stale`인 층에 `낡음`을 보인다. `Stale` 사건을 받으면 `now`를 다시 묻는다.
- `layers`가 `Unavailable(이유)`인 층에 "문제 없음"이나 0을 보이지 않고 `쓸 수 없음(이유)`를 보인다. 이 판이 모르는 이유는 FB-2의 꼴로 보인다(`LayerReason`은 `#[non_exhaustive]`).
- `snapshot`이 `None`이면 `찾는 중`을 보인다.
- 완성 목록은 판과 레지스트리 세대가 지금 것일 때만 쓰고, 항목의 패치를 한 이력 걸음으로 적용한다. `ItemPack::Pack`의 상태가 `Product`도 `Enabled`도 아니면 그 상태를 항목에 보인다.
- `FixState::Refused`를 알림으로 보인다. 수정은 `key.revision`에 대해서만 적용한다.
- `unsaved_inputs`와 `UnsavedInputs`의 파일을 보인다(분석이 저장된 바이트로 지은 것이다).
- `FileFindings`와 `TomlError`의 발췌는 `excerpt`로 짓는다(뷰는 `hbs_files`에 의존하지 않는다).
- 서비스는 전경에서 부른다. 서비스의 update 안에서 같은 서비스를 다시 읽거나 update하지 않는다(5절 9번).

**호출자가 가정하면 안 되는 것.**

- 빈 `findings`가 깨끗한 문서다(`layers`를 본다). `snapshot`의 `None`이 "찾은 것 없음"이다.
- 완성 목록, 분석 사건이 지금 판의 것이다(견준다). `Updated`가 오지 않았으니 분석이 지금 것이다(`Stale`을 듣는다).
- 레지스트리의 팩이 허용되었다. 프로젝트 파일에 문제가 있을 때 지은 레지스트리에 결합해도 된다.
- 세대(레지스트리, 입력, 문맥, 스냅샷)를 서로 견줄 수 있다. 세대가 서비스나 프로세스를 넘어 뜻이 있다.
- 분석이 열린 문서의 글을 따라 문서 옆의 파일을 읽었다(디스크의 바이트다, OD-34 (a)).
- 이름 무늬가 없는 `.toml` 파일을 TOML로 분석한다(`Other`다, 27.32의 4).
- `NotNamed`인 항목의 팩이 허용되었다. `NoPack`이 아닌 항목만 팩의 선언이다.
- 이 크레이트가 후보를 거르거나 다시 정렬했다. 계약 25의 차례 그대로다.
- `ProjectFileState::Read`에 지적이 없다(오류가 아닌 지적이 들 수 있다).
- `TomlError`의 글(`detail`)과 `Diagnostic::message`가 판마다 같다.
- stub이 무엇을 답한다(27.37). 그 답에 기대지 않는다.

### 27.36 fixture, 시험 대상, 사례 목록

**fixture**(`src/fixtures/analysis.rs`, 7절의 규칙 그대로. 행 b가 썼고 물결 꾸러미는 고치지 않는다, 계획 8.1, G-15).

| 값 | 담은 것 | 읽는 쪽 | 성질의 시험(`fixture/contract27b.rs`) |
|---|---|---|---|
| `ANALYSIS_TEXT` | 작은 테스트 하나(LF, 끝 줄바꿈, 한글 제목): `uses supply main`, `test 전원 켜기`, `id power_on`, `main.on`, 그 바로 뒤 블록 자리의 `within 1 s`와 그 안의 `expect main.output == on`, 줄이 없는 `step 끝` | `hbs_workspace`(S2-G8), `hbs_view_source`(S2-G9) | 바이트의 성질 |
| `analysis_example() -> AnalysisExample` | `snapshot`(= `snapshot_lf(ANALYSIS_TEXT)`)과 그 분석의 변형 넷. `done`: 세 층 `Done`, 레지스트리 세대 1, 토큰 스물하나, 개요 둘(테스트: 키 `Id(power_on)`, step: 깊이 1), 텍스트 층의 발견 둘(`window-not-attached`: 경고, 수정이 있다. `empty-block`: 오류, `NoFix`). `unavailable`: 레지스트리 층과 벤치 층이 돌지 않은 넷(`RegistryLoading`, 읽지 못한 프로젝트 파일 `C:\hbs-fixture\프로젝트 폴더\hbstudio.toml`의 원인을 실은 `ProjectFile`, `NoDutProfile`, 읽지 못한 문맥 프로필의 `DutProfileNotLoaded`. 앞의 둘은 결합한 레지스트리가 없다. 꾸러미 FX-GEN-W 전에는 읽지 못한 `ecu_b`의 `ProfileNotLoaded`까지 다섯이었고 `ProjectFile`은 원인이 없었다, 27.40.1의 8). `pack_note`: std 팩의 `ProductUnverified` 표시. `with_inputs`: 문서 옆에서 읽은 프로필 사슬 둘(자리표시 다이제스트). 해석과 계획은 없다(`script`, `plan`이 `None`: 이 글에 맞는 손으로 지은 값이 없고 2단계의 뷰는 읽지 않는다) | 같다 | 토큰, 발견(글 밖), 수정, 개요, 들여쓰기 단위가 계약 22의 병합된 함수(`parse`, `tokens`, `outline`, `quick_fix`)가 같은 문서에 주는 것과 같음. 변형마다 그 층과 이유, 키, 표시, 읽은 파일 |

- fixture는 해석기를 부르지 않는다: 범위는 `hbs_script::fixtures::token`과 `line_id`로 줄 번호와 글에서 찾는다. 해석기는 성질의 시험이 견주는 데만 쓴다(N 차선의 병합된 본문. 시험 대상 코드가 아니다).
- 레지스트리의 fixture는 없다: 레지스트리 시험은 N 차선의 팩 파일과 `hbs_catalog::fixtures`를 읽는다(계획 4.5절). 완성의 표도 없다: 계약 25의 `completion_cases()`가 하나뿐인 표다.
- 경로는 지어낸 것(`C:\hbs-fixture\…`)이다.

**시험 대상**(`tests/hbs_workspace.rs`의 모듈).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `surface/contract27b/` | 동작하는 것(27.37): 값 타입과 trait, `Send + Sync`, 두 서비스의 사건, 상수(`ANALYSES_RUNNING_MAX`, 계약 25의 `COMPLETION_ITEMS_MAX`), `CHECK_LAYERS`와 `index`, 손으로 쓴 `freshness`의 표(입력 하나와 둘이 바뀐 아홉 줄), `PackPlaceInputs::new`, `RegistryReady`의 접근자, 넘겨준 값, 호출의 시그니처 | 행 b |
| `fixture/contract27b.rs` | fixture의 성질(위 표) | 행 b |
| `support` | 더한 것: N 차선의 폴더를 스크래치에 베끼는 `copy_folder`, `example_project`, `demo_project`, `product_place`(`hbs_files::fixtures`의 경로, 저장소의 `packs/`. 시험은 그 경로를 글로 쓰지 않는다), 폴더 아래의 파일과 바이트 `files_under`, 분석의 서비스 다섯을 차례로 짓는 `Services::new(제품 자리, cx)`. 그 시험은 `support/checks.rs` | 행 b. 물결 꾸러미는 고치지 않는다 |
| `registry`, `analysis` | 행 b: 단계 표지를 보는 시험 하나씩. S2-G8: 그것을 지우고 아래 사례 목록을 썼다(27.39) | S2-G8 |
| `derived` | 행 b: 빈 모듈. S2-G11: 아래 사례 목록(27.40) | S2-G11 |

**사례 목록.** 물결 꾸러미가 시험으로 쓴다(계획 G-15). 파일은 `hbs_testkit::scratch_dir` 아래에 쓰고, N 차선의 폴더는 `support`가 베낀 것을 쓴다.

- **레지스트리 공급**(`registry`, S2-G8): 제품 자리(std 팩)만: `Ready`, 세대 1, `content`가 `hbs_catalog::fixtures::std_snapshot()`의 것, 레지스트리가 `std_registry()`와 같음, 프로젝트 파일 `NoFolder`. 예제 프로젝트를 연 폴더: `Read`, 고정, `acme.relay8`이 프로젝트 자리의 `NotEnabled`. 데모 프로젝트: 팩 그룹 파일 `demo.spin_up`(`PackGroupFile`), `demo` 팩의 `NotEnabled`. 프로젝트 폴더 아래의 폴더를 연 뿌리(`P`가 조상). `.hbstudio\packs`가 없는 프로젝트(프로젝트 자리를 주지 않음, 문제 없음). 매니페스트가 깨진 팩(그 팩만 빠지고 문제가 발췌와 함께. 다른 팩은 남음). 해석되지 않는 `hbstudio.toml`(`NotToml`)과 복호되지 않는 것(`Decode`), 읽지 못하는 것(`Unreadable`): 프로젝트 없이 지은 레지스트리. 바뀌지 않은 다시 훑기(세대가 그대로이고 새 값이 없음). 팩 파일의 `Saved`와 `hbstudio.toml`의 `Saved`(다시 짓고 바뀐 내용이면 새 세대), 그 밖의 `Saved`(다시 짓지 않음). 폴더를 닫음(`NoFolder`). 짓는 동안의 둘째 요청(하나로 합쳐짐). `Loading`의 `previous`.
- **분석**(`analysis`, S2-G8): `ANALYSIS_TEXT`를 연 문서의 첫 발행이 `analysis_example().done`의 텍스트 층과 같음: 토큰, 발견, 수정, 들여쓰기 단위, 그리고 개요는 줄 id 밖에서(연 문서의 줄 id는 그 문서의 것이다). 레지스트리 층과 벤치 층의 상태는 보지 않는다(계획 10.2). 발행 전의 `None`과 `찾는 중`. 글자를 친 뒤의 `Stale`과 새 판의 `Updated`, 옛 판의 결과를 버림(결과가 오기 전에 다시 친다). 문서마다 하나가 돌고 하나가 기다림, 모든 문서를 합쳐 `ANALYSES_RUNNING_MAX`. 입력 세대, 레지스트리 세대, 문맥 세대의 바뀜마다 `Stale`과 `now`(그리고 `freshness`의 층: 텍스트 층은 `Current`로 남음). 닫은 문서(아무것도 남지 않음). TOML 문서(토큰과 표의 개요)와 해석되지 않는 TOML(`not_toml`). `Other`와 이름 무늬 없는 `settings.toml`(세 층 `NotThisKind`, 토큰 없음). 줄 머리의 탭, 전각 빈칸, 둥근 따옴표, 병합 충돌 표식(TS-3)의 발견과 수정. `Refused`를 만들 수단이 없으면 시험하지 않았다고 적는다. 완성: `completion_cases()`의 경우마다(프로필이 없는 경우. 레지스트리는 그 경우의 것을 짓는 제품 자리나 데모 프로젝트) 항목이 그 표의 후보와 같은 차례, 같은 패치, `left_out`; 항목의 팩(`Type`의 `demo.fan`은 `Pack(demo, NotEnabled)`, `Group`의 `demo.spin_up`도, std 타입은 `Pack(std, ProductUnverified)`, 멤버는 `NotNamed`, 키워드는 `NoPack`); 거절(`StaleBase`, `UnknownDocument`, TOML 문서의 `NotThisKind`, 레지스트리 없음, 프로젝트 파일의 문제); 답이 요청마다 하나이고 그 사이에 바뀐 판의 목록도 옴.
- **파생**(`derived`, S2-G11): 레지스트리 층의 발견(`hbs_plan`의 오류 말뭉치 `fixtures/s2/errors/boot.hbt`의 결합 줄 가운데 프로필 없는 결합의 것), 벤치 층의 발견(문맥에 `ecu_a`를 둔 예제 테스트), `NoDutProfile`, 읽지 못하는 문맥 프로필, 목록의 프로필이 없음(꾸러미 FX-GEN-W부터: 층이 돌고 그 이름에 `dut-profile-unknown`, 읽지 못하면 `dut-profile-unreadable`. 27.40.1), 세 층이 `Done`일 때만 `plan`. 문서 옆의 파일(`inputs`와 다이제스트), 그 파일을 열어 고침(`unsaved_inputs`, `UnsavedInputs`), 그 파일의 `Saved`(입력 세대, 레지스트리 층과 벤치 층의 `Stale`). 팩의 표시(std의 `ProductUnverified`, 데모 팩의 `NotEnabled`, 쓰지 않은 팩은 없음). 프로젝트 파일의 문제(`ProjectFile`). TOML 복호기의 발견(깨진 DUT 프로필), 해석되지 않는 TOML의 레지스트리 층(`NotToml`), 벤치 층의 `NotThisKind`. 완성에 문맥의 프로필(그 표의 `EcuA` 경우들).
- 바이트 성질(BOM, CRLF, UTF-8 아님)의 시험은 따로 둔다(TS-8).

### 27.37 이 단계의 자리와 S2-G8, S2-G11의 몫

행 b의 자리는 계획 G-1의 단계 표지다. 단계 표지를 보는 시험은 그것을 지우는 꾸러미의 시험 폴더에만 있다(결정 9절): `registry`와 `analysis`.

| 표면 | 행 b의 본문 | 물결 꾸러미 |
|---|---|---|
| 값 타입, 상수, `CheckLayer::index`, `freshness`, `PackPlaceInputs::new`, `RegistryReady`, 넘겨준 값 | 동작한다 | - |
| `Registries::new`, `state` | 받은 것을 쥐고 상태는 `RegistryState::NotInThisStage`. 아무것도 읽지 않고 사건이 없다 | S2-G8: 27.30. `RegistryState::NotInThisStage`를 지운다 |
| `Registries::reload` | 아무것도 하지 않고 사건이 없다 | S2-G8 |
| `Analysis::new` | 받은 것을 쥔다. 구독하지 않는다 | S2-G8: 27.31 |
| `snapshot`, `now` | `None` | S2-G8: 텍스트 층과 키. 레지스트리 층과 벤치 층은 `Unavailable(NotInThisStage)`(27.32의 1, 2) |
| `unsaved_inputs` | 빈 목록(발행한 분석이 없다) | S2-G11: 27.31의 7 |
| `complete` | `Err(AnalysisError::NotInThisStage)`. 아무것도 바뀌지 않는다 | S2-G8: 27.33(프로필 없이). `AnalysisError::NotInThisStage`를 지운다. S2-G11: 프로필 |
| 레지스트리 층, 벤치 층, `plan`, `inputs`, `pack_notes` | - | S2-G11: 27.32. `LayerReason::NotInThisStage`를 지운다. 이 크레이트의 마지막 단계 표지다 |

- S2-G8이 고치는 것은 `src/*.rs`와 `tests/registry/**`, `tests/analysis/**`, 그리고 이 문서의 단계 문장과 읽기다(꾸러미 S2-C의 결정 17절). S2-G11은 `src/*.rs`와 `tests/derived/**`와 이 문서의 단계 문장과 읽기다(이름 지은 예외: 꾸러미 S2-CG 결정 32절이 더한 `tests/analysis/text.rs`와 `hbstudio`의 `tests/scenario/commands.rs`, 27.40의 "바뀐 기존 시험"). 앞 꾸러미의 시험 폴더, `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/hbs_workspace.rs`는 고치지 않는다(계획 10.2).
- S2-G8의 시험은 `plan`, `inputs`, `unsaved_inputs`, `pack_notes`, 레지스트리 층과 벤치 층의 상태를 보지 않는다(계획 10.2의 표). 원문 뷰(S2-G9)는 `LayerReason::NotInThisStage`를 이름 부르지 않는다: 표에 없는 이유는 `이 버전이 모르는 값`과 그 철자다(계획 10.2).
- **S2-G8 뒤.** 위 표의 S2-G8 칸은 모두 본문을 갖는다(27.39). `RegistryState::NotInThisStage`와 `AnalysisError::NotInThisStage`는 없다. 남은 표지는 `.hbt` 문서의 레지스트리 층과 벤치 층, TOML 문서의 레지스트리 층이 답하는 `LayerReason::NotInThisStage` 하나이고, `unsaved_inputs`는 빈 목록이다(S2-G11).
- **S2-G11 뒤.** 위 표의 S2-G11 칸도 모두 본문을 갖는다(27.40). `LayerReason::NotInThisStage`는 없고, 이 크레이트에 단계 표지가 남지 않는다.

### 27.38 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 b가 정했다).

1. **`RegistryState`에 `Unavailable { cause }`가 없고 `NotInThisStage` 갈래가 있다.** 계획은 `Unavailable { cause: RegistryUnavailable { Io, NotInThisStage } }`였다. 적재기는 실패하지 않고(문제는 내용이다, `hbs_files.md` 29.1절), 프로젝트 파일의 문제는 `ProjectFileState`가 말하므로 레지스트리 전체를 쓸 수 없는 IO 실패가 없다. 그래서 S2-G8이 stub을 지우면 그 열거가 비게 된다. stub은 상태의 갈래 하나로 두었다.
2. **`PackPlaceInputs`에 `user`가 없다.** 2단계에는 사용자 자리를 읽지 않는다(OD-62 (a), N 계획 8절 N-4: "`PackPlaceInputs.user` of the G plan is absent"). `#[non_exhaustive]`와 `new`로 3단계가 더할 자리를 남겼다. 조립은 `AppPlaces::product_packs`로 짓는다.
3. **`RegistryReady`**(비공개 필드와 접근자)에 스냅샷, 프로젝트 파일, **팩 그룹 파일**을 함께 둔다. 계획의 `Ready { snapshot, project_file }`에 팩 그룹 파일을 더했다: 계약 25가 그룹의 줄을 레지스트리가 아니라 명령 파일에서 펼치기 때문이다(꾸러미 S2-C 결정 29절의 2). `Loading { previous }`도 그 값이다.
4. **`ProjectFileState`에 `SearchFailed`, `ProjectFileProblem`에 `Unreadable`, `NotToml`, `Decode(FileFindings)`**: 계획은 `Problem { Io, Decode }`만 적었다. `find_project`가 실패할 수 있고(`Read`, `ParentSegment`), 해석과 복호의 실패는 다른 값이다. `Read(FileFindings)`는 오류가 아닌 지적을 버리지 않으려고 지적과 글을 싣는다.
5. **`LayerReason`**: 계획의 `NoRegistry`와 `Failed(값)`을 두지 않았다. `NotToml`을 더했다: TOML이 아닌 문서의 복호기 층은 돌 것이 없다. 레지스트리가 없는 때는 첫 짓기의 동안뿐이고(`RegistryLoading`), 결합과 복호는 실패하지 않는다(문제는 진단이다). `DutProfileNotLoaded(ProfileProblem)`을 더했다: 문맥의 프로필을 읽지 못한 것은 "프로필 없음"이 아니다. `ProfileNotLoaded`의 원인은 `ProfileProblem`(사슬의 오류나 복호의 지적)이다. (S2-G11이 셋째 갈래, 쓸 수 없는 절차 파일의 `Procedures`를 더했다, 27.40의 읽기 4.)
6. **`Finding`**: 계획의 `fixes: Arc<[Fix]>`와 `refusal`은 계약 22의 실제 표면(`quick_fix -> Result<Vec<Patch>, FixRefusal>`: 진단 하나에 수정 하나)에 맞춰 `fix: FixState`가 되었고, `NoFixFunction`을 `NoFix`와 갈랐다. 어느 층의 발견인지(`layer`)를 더했다: `hbs_schema::Layer`는 층(검사의 단계)을 말하지 않는다.
7. **`DocumentAnalysis::not_toml`**을 더했다: TOML 해석기의 거절은 진단이 아니고(계약 23에 그 진단 종류가 없다) 이 크레이트가 진단 종류를 지을 수 없다(계획 3.3절).
8. **`CompletionItem`에 `detail`이 없고 `pack`은 `ItemPack`이다.** 계약 25의 후보에 그 글이 없다(짓지 않는다). `pack: Option<PackNote>`는 B-5 (b)가 답해지지 않아(후보가 팩을 이름 짓지 않는다) `None`이 "허용됨"으로 읽힐 수 있어서, 모르는 것을 `NotNamed`로 가르는 열거로 했다. `CompletionList`에 `replace` 대신 `offset`(물은 캐럿)과 `document`를 두었다: 바꿀 범위는 항목의 패치가 지닌다.
9. **`COMPLETION_ITEMS_MAX`는 계약 25의 것을 넘겨준다.** 계획 4.2절은 이 크레이트의 상수 200을 적었지만, 계약 25가 같은 한도로 자르고 `omitted`를 세며 "G 차선은 이 상수를 이름 부르고 자기 것을 짓지 않는다"(`hbs_plan` 소스의 주석, N 계획 8절)고 했다. 그래서 `left_out`은 계약 25의 `omitted` 하나다.
10. **`OutlineEntry::depth`는 `u32`**(계약 22의 `OutlineItem::depth`)이고, `range`는 그 줄의 `Line::content`다(계획: "of that line").
11. **`AnalysisInput`, `PackNote`, `unsaved_inputs`, 파생 계획**(3부의 표면)도 이 행에 넣었다: 행 b는 이 크레이트의 마지막 계약 행이고, S2-G11이 계약을 고치지 않고 끝내야 한다(지시의 수용 기준 3).
12. **시험 틀의 N 차선 목록.** 계획 8.2절은 `include_bytes!`의 목록(`EXAMPLE_PROJECT_FILES`, `STD_PACK_FILES`)을 적었다. N 계획의 W-5와 `fixtures/README.md`가 시험이 경로를 `hbs_files::fixtures`에서 받고 글로 쓰지 않게 했으므로(그래서 전환 꾸러미 S2-CX가 옮겨 둔 std 팩을 `packs/std/`로 옮길 때 G 크레이트를 고치지 않았다), 시험 틀은 그 폴더를 실행 때 스크래치로 베낀다(`copy_folder`). 목록은 없다.
13. **`Services`**(분석의 서비스 다섯을 짓는 시험 틀)와 빈 모듈 `derived`를 더했다: S2-G8과 S2-G11이 공유 파일(`tests/hbs_workspace.rs`, `tests/support/**`)을 고칠 수 없다.

**읽기**(주도 세션이 받아들이거나 고친다).

1. 프로젝트 파일이 쓸 수 없으면 레지스트리 층과 벤치 층과 완성이 모두 `ProjectFile`이다. 계획은 "그 폴더의 문서"라고 했다: 2단계의 레지스트리는 열린 폴더 하나의 것이라 열린 모든 문서에 같다.
2. 세대는 `content`나 `project_file`이 다를 때만 오른다(계획 4.3의 17). 다시 훑기가 같은 팩을 찾으면 `Loading`과 `Ready(같은 값)`의 사건 둘이 나오지만 세대와 분석의 신선도는 그대로다.
3. 프로젝트 자리 아래나 제품 자리 아래의 파일의 `Saved`가 다시 짓는다. 문서 옆의 파일(테스트, 프로필)의 `Saved`는 레지스트리를 다시 짓지 않고 입력 세대만 올린다(27.4의 12).
4. TOML 문서의 텍스트 층은 나무만이고, 그 종류의 복호기는 레지스트리의 단위 표가 필요하므로 레지스트리 층이다(DUT 프로필, 모델, 타입 파일. 나머지도 같은 층에 두었다). 계획은 "TOML 파일에는 레지스트리 층이 없다"(`NotThisKind`)고 했다: 복호기가 단위를 받는 지금의 표면과 맞지 않는다.
5. 레지스트리 층의 발견은 프로필 없는 결합의 진단 가운데 스크립트의 것이 아닌 것, 벤치 층의 발견은 프로필 있는 결합의 진단 가운데 프로필 없는 결합에 없는 것이다(OD-45 (a)). 진단에 층을 적는 칸이 없어 두 번의 결합으로 가른다.
6. 팩의 표시는 `uses` 줄의 타입과 `call` 줄의 팩 그룹에서 본다. 단위와 인자 값으로 쓴 팩 단위는 보지 않는다.
7. 완성의 항목의 팩은 표(27.33의 5)대로 후보의 종류와 글로 레지스트리에서 찾는다. 같은 이름의 파일 그룹과 팩 그룹은 없다(팩 그룹은 점으로 한정한 이름이다, 설계 6.2절).
8. S2-G8의 완성은 프로필 없이 묻는다(27.33의 7).

**다른 크레이트에서 고친 것**(지시가 범위에 둔 곳).

1. `hbs_catalog`: `CommandKind::Keyword`, `KeywordEntry`, `KEYWORD_ENTRIES`, `keyword_entry`와 그 문서(`hbs_catalog.md` 25절)와 시험(`tests/keywords`).
2. `hbs_plan`: 완성의 줄 머리 키워드, 줄 머리의 역할이 서는 자리, `$name`(`src/complete.rs`), 완성 표의 여섯 경우와 자름 경우의 이름(`src/fixtures/completion.rs`), 그 문서(`hbs_plan.md` 8절, 15절의 62, 64, 67, 96~100)와 시험. 1단계 계약의 시험 하나(`tests/skeleton`: 파일 첫 줄의 머리가 이제 키워드 일곱이다)와 S2-N9a의 시험 하나(`tests/scenarios/binding/completion`: 자름의 역할 이름 `r…`이 키워드 `repeat`과 겹쳐 `q…`로 바꿨다)를 고쳤다.
3. `ux.md`: 3절의 팩 관리자 줄에 `제품 자리(미검증)`, 10절의 미정 칸을 닫은 칸으로.

**주도 세션에 묻는 것.**

1. **이름 무늬 없는 TOML 파일의 색**(B-3 (b)). `FileKind`에 갈래가 없어 `settings.toml`은 `Other`이고 색이 없다(27.32의 4). 색을 원하면 N 차선의 계약 23 변경(`FileKind`의 갈래 하나, `kind_of`의 규칙)이다.
2. **완성 후보의 팩**(B-5 (b)). 계약 25의 `Candidate`가 멤버, 인자, 열거 낱말의 타입이나 팩을 이름 짓지 않아 그 항목은 `NotNamed`다. 허용되지 않은 팩(예: 데모 팩의 타입)의 멤버를 완성에서 그 상태와 함께 보이려면 계약 25가 후보에 선언의 팩(또는 타입 id)을 실어야 한다.
3. **프로젝트 파일의 크기 한도.** `hbstudio.toml`을 읽는 한도가 계획과 계약 50에 없다. 설정 파일(`SETTINGS_MAX_BYTES`)처럼 둘지.
4. **목록의 프로필을 찾는 함수**(OD-41 = N OD-69 (a)): "명령줄과 작업공간이 함께 부르는 `hbs_files` 함수 하나"가 아직 `hbs_files`에 없다(`resolve_sibling`, `profile_name_of`만 있다). S2-G11 앞에 그 함수가 있어야 두 적재기가 한 규칙을 쓴다.
5. **TOML 복호기의 기대 이름**(27.32의 2). 복호기 둘(`decode_bench`, `decode_dut_layer`)이 기대하는 이름을 받는다. 명령줄의 적재기(계약 50)가 그 이름을 어디서 얻는지가 정해지면 S2-G11이 같은 것을 준다. 정해지지 않으면 `None`이다.
6. **`hbs_plan.md` 15절의 73**은 "파일의 그룹과 절차의 `help`(그 `about`)는 정해지지 않았다"이고 꾸러미 S2-C의 결정 40절은 "73 includes: a file group's and a procedure's completion `help` is its `about` when present"다. 지금의 본문은 파일의 그룹에 도움말을 주지 않는다(`None`). 이 행은 고치지 않았다(지시의 범위는 키워드와 `$name`의 차례다).

## 계약 27 행 b의 본문 (꾸러미 S2-G8)

### 27.39 레지스트리 공급, 분석의 2부, 빠른 수정, 완성의 본문과 읽기

이 절은 꾸러미 S2-G8의 몫이다: 행 b의 자리(27.37) 가운데 S2-G8의 칸에 본문을 쓰고 단계 표지 둘을 지웠다. 계약 변경은 없다: 표면, fixture, 시험 틀, 매니페스트, lock은 그대로다.

- **근거.** 27.30~27.34, 27.36의 사례 목록, 27.37의 표, 꾸러미 S2-CG 계획 4.3절의 15~23, G-10, G-11, G-16과 10.2절의 S2-G8 행, 결정 27절(행 b의 판정).
- **상태.** `Registries`는 27.30 전체가 동작한다. `Analysis`는 27.31의 1~6, 27.32의 텍스트 층, 27.33(프로필 없이, 27.33의 7), 27.34가 동작한다. 레지스트리 층과 벤치 층은 `Unavailable(NotInThisStage)`, `plan`은 `None`, `inputs`와 `pack_notes`는 빈 목록, `unsaved_inputs`는 빈 목록이다(S2-G11). 지운 표지: `RegistryState::NotInThisStage`, `AnalysisError::NotInThisStage`.

**구현과 시험.**

| 무엇 | 소스(`crates/hbs_workspace/src/`) | 시험(`tests/hbs_workspace.rs`의 모듈) |
|---|---|---|
| 레지스트리 공급: 프로젝트 찾기, 프로젝트 파일, 자리, 적재와 짓기, 내용 다이제스트, 팩 그룹 파일, 세대, 다시 짓는 때, 합친 요청, 늦은 결과 | `registry.rs` | `registry`(`places`, `project_file`, `rebuild`) |
| 분석의 일정(문서마다 하나가 돌고 하나가 기다림, 모두 합쳐 `ANALYSES_RUNNING_MAX`, 마지막으로 바뀐 문서가 먼저) | `schedule.rs`(새 파일. 단위 시험이 같은 파일에 있다) | `analysis`(`schedule`) |
| 분석: 따르는 사건, 키, `now`, 발행, 낡음, 닫힌 문서 | `analysis.rs` | `analysis`(`schedule`, `text`) |
| 텍스트 층: `.hbt`(해석, 토큰, 개요, 발견과 수정), TOML(나무의 토큰과 표), 종류 없는 파일 | `text_layer.rs`(새 파일), `index.rs`(테스트 이름의 규칙을 색인과 나눠 씀) | `analysis`(`text`) |
| 완성: 거절, 쓰는 해석, import의 닫힘, 팩 그룹 파일, 항목과 항목의 팩 | `completion.rs`, `analysis.rs` | `analysis`(`complete`) |

- **바뀐 기존 시험.** `tests/registry/mod.rs`와 `tests/analysis/mod.rs`의 단계 표지 시험 하나씩을 지웠다(결정 9절). 다른 시험은 고치지 않은 채 통과한다.

**읽기**(이 꾸러미가 정했다. 주도 세션이 받아들이거나 고친다).

1. **프로젝트를 찾는 길.** `hbs_files::find_project(start)`는 `start`의 폴더부터 위로 본다(`hbs_files.md` 18절). 그래서 뿌리 자신을 먼저 보도록 `find_project(<뿌리>\hbstudio.toml)`로 부른다(27.30의 1: "뿌리이거나 그 조상"). `..` 조각이 든 뿌리는 `SearchFailed(ParentSegment)`다.
2. **프로젝트 자리를 주는 때.** 쓸 수 있는 프로젝트 파일(`Read`)이 있을 때, `<P>\.hbstudio\packs`의 메타데이터가 "없음"(`NotFound`)이 아니면 준다. 다른 실패나 폴더가 아닌 항목은 주고, 적재기의 발견이 그 문제(`Place(Unreadable { .. })`)를 레지스트리에 싣는다. "없음"만이 문제가 아니다(27.30의 2).
3. **`Saved`를 견주는 경로.** 짓기가 배경에서 프로젝트 파일과 읽은 자리(제품, 있으면 프로젝트)의 정규 경로를 구하고, `Saved`의 문서 파일(문서 서비스의 정규 경로)을 그것과 견준다: 프로젝트 파일과 같거나 자리 아래에 있으면 다시 짓는다. 정규 경로를 구하지 못한 경로(없는 자리)에는 견줄 문서 파일이 없다.
4. **`Loading`의 사건.** 짓기가 시작할 때 상태가 이미 `Loading`이면(놓지 않은 결과 뒤에 이어 짓는 때) 새 사건을 내지 않는다. 그래서 다른 폴더를 연 사이에 끝난 짓기는 `Ready`를 내지 않고, 다음 `Ready`가 새 폴더의 것이다(G-10). `new`는 `Loading { previous: None }`으로 시작하고 첫 짓기를 곧바로 시작한다. `new` 안에서는 사건이 없다(구독자가 아직 없다).
5. **세대가 오르지 않는 바뀜.** 27.30의 6대로 `content`와 `project_file`이 같으면 새 값이 없다. 그래서 고르지 않은 팩의 문제만 바뀐 짓기(깨진 매니페스트가 다르게 깨짐)는 발행한 레지스트리의 `problems()`를 바꾸지 않는다(묻는 것 1).
6. **키의 레지스트리.** `.hbt`와 TOML 종류의 문서는 레지스트리 층이 `NotInThisStage`인 동안에도 `key.registry`가 결합할 레지스트리(27.31의 3의 규칙: `Ready`나 `Loading { previous: Some }`의 것, 프로젝트 파일을 쓸 수 있을 때)의 세대다. 그 분석이 무엇으로 지어질 것인지를 싣고, S2-G11이 같은 키를 쓴다. 그 밖의 문서는 `None`이다(27.32의 3). `now(id)`도 같은 규칙이다.
7. **층의 상태(S2-G8).** `.hbt`: `[Done, NotInThisStage, NotInThisStage]`. TOML 종류: `[Done, NotInThisStage, NotThisKind]`(벤치 층은 그 종류에 없다, 27.32의 2). `Other`: 셋 다 `NotThisKind`. `FileKind`는 `#[non_exhaustive]`다: 이 크레이트가 모르는 종류는 `Other`처럼 다룬다(읽지 않는다).
8. **낡음의 사건.** 열린 문서마다 마지막으로 요청한 키를 쥐고, 판, 입력 세대, 레지스트리 세대, 문맥 세대 가운데 하나가 그 키를 바꾸면 발행한 분석이 있는 문서에 `Stale`을 한 번 내고 새 키를 요청한다. 발행한 분석이 없는 문서에는 `Stale`이 없다. 발행한 결과의 키가 판 밖에서 `now`와 다르면(그 뒤의 분석이 기다린다) `Stale`을 따로 내지 않는다: `freshness`가 그 층을 `Stale`로 답한다.
9. **같은 판의 다시 분석.** 판이 같고 다른 세대가 바뀐 분석은 발행한 분석의 텍스트 층을 그대로 쓴다(해석하지 않는다).
10. **완성이 쓰는 해석.** `base`의 해석이 발행되었으면 그것, 돌고 있으면 그 결과(발행되지 않아도), 기다리면 그것이 돌았을 때의 결과다. 기다리던 분석이 다른 판으로 바뀌거나 문서가 닫혀 `base`가 분석되지 않게 되면 그 답이 `base`를 한 번 해석한다. 답은 문서가 닫힌 뒤에도 온다(27.33의 2: 요청마다 하나).
11. **완성의 import.** 닫힘은 `hbs_plan::close_imports`와 `hbs_files::read_import`(저장된 바이트, OD-34 (a))다. 읽기 함수의 답은 입력 세대 하나 동안 이 서비스가 쥔다: 같은 입력 세대의 다음 완성은 다시 읽지 않고, `InputsChanged`가 비운다. 경로가 유니코드가 아닌 문서는 import를 읽지 않는다(`close_imports`의 읽기 함수가 파일을 글로 이름 짓는다). 그런 문서에 `import` 줄이 있으면 레지스트리 층과 벤치 층은 돌지 않고 `PathNotUnicode`다(27.42의 2). 완성은 그 문서 자신의 그룹만 내놓는다: 완성 목록에는 이유의 자리가 없고, 원문 뷰의 띠가 그 이유를 보인다. 팩 그룹 파일은 레지스트리의 `pack_groups`를 닫힘 뒤에 붙여 `PlanInput::pack_groups`의 꼴로 준다.
12. **완성 항목의 팩.** 표(27.33의 5)대로 찾은 팩 id의 고른 팩(`selected`)을 `Registry::packs()`에서 찾아 그 상태를 싣는다. 찾지 못하면(생기지 않는다) 상태를 모르므로 `NotNamed`다.
13. **한도.** `ANALYSES_RUNNING_MAX`는 분석만 센다. 완성의 답은 따로 배경에서 돈다.
14. **TOML의 토큰.** 값이 표이거나, 비지 않았고 원소가 모두 표인 배열이면 `TableKey`다. 나무에 범위가 있는 것만 토큰이다(B-3 (a)): 다시 쓴 머리(둘째 `[[name]]`, `[a.x]` 뒤 `[a.y]`의 `a`)는 키 범위가 없어 토큰이 없다. 한 나무의 범위는 겹치지 않는다(`hbs_schema.md` 10절). 겹치면 문서 차례로 앞의 것을 둔다(`SourceToken`의 약속).
15. **TOML의 개요.** 표 배열의 원소는 자기 머리의 줄이고 `title`은 배열의 경로다. `depth`는 품은 표의 수(뿌리는 세지 않는다)다. 차례는 줄, 한 줄 안에서는 키의 자리다(`[a.b]`의 `a`가 `a.b`보다 앞).
16. **개요의 테스트 이름.** 테스트 항목의 `TestKey`는 색인과 같은 함수(27.16의 5)로 정한다.

**시험하지 않은 것.** `FixState::Refused`: 같은 문서와 그 해석의 진단으로 묻는 서비스에서는 `quick_fix`가 `NotOfThisDocument`를 답하지 않는다. 공개 표면으로 그 경우를 만들 수단이 없다. `찾는 중`의 표시는 쓰는 쪽(원문 뷰)의 것이다: 여기서는 발행 전의 `None`을 본다. 모든 문서를 합친 한도는 공개 표면으로 도는 수를 볼 수 없어 `schedule.rs`의 단위 시험이 보고, 통합 시험은 기다린 문서가 빠지지 않음을 본다.

**주도 세션에 묻는 것.**

1. **세대 없이 바뀐 문제**(읽기 5). 고르지 않은 팩의 문제만 바뀐 짓기도 새 값을 낼지. 내려면 27.30의 6에 "`problems()`가 다르면"을 더하는 계약 변경이다.
2. **완성의 import를 쥐는 일**(읽기 11). 입력 세대 하나 동안 읽은 import를 쥐는 일은 S2-G11의 문서 옆의 파일(27.31의 7)과 같은 쥐기다. S2-G11이 레지스트리 층의 닫힘을 쓸 때 이 표를 나눠 쓸지.

## 계약 27 행 b의 본문 3부 (꾸러미 S2-G11)

### 27.40 레지스트리 층과 벤치 층, 파생 계획, 문서 옆의 파일, 팩의 표시, 프로필 있는 완성의 본문과 읽기

이 절은 꾸러미 S2-G11의 몫이다: 행 b의 자리(27.37) 가운데 S2-G11의 칸에 본문을 쓰고 마지막 단계 표지 `LayerReason::NotInThisStage`를 지웠다. 이 크레이트에 단계 표지가 남지 않는다. 계약 변경은 둘이다: 27.30의 6에 "`problems()`가 다르면"을 더했고(꾸러미 S2-CG 결정 28절의 1), 쓸 수 없는 절차 파일이 자기 이유 `ProfileProblem::Procedures(ProcedureProblem)`을 갖는다(결정 32절의 3, 읽기 4, 27.29의 블록). 표면의 다른 것, fixture, 시험 틀, 매니페스트, lock은 그대로다.

- **근거.** 27.30~27.33, 27.36의 사례 목록, 27.37의 표, 꾸러미 S2-CG 계획 1.2절의 "contract 27, part 3", 4.3절의 18~24, 10.2절의 S2-G11 행과 G-16, 결정 27절의 6과 7, 28절의 1과 2, 29절의 2, 32절. `hbs_plan.md` 4.9절, 4.10절, 7절, 8절, `hbs_files.md` 17절, 23절, 32절, `hbs_cli.md` 20.4절과 20.17절.
- **상태.** 27.31의 7(문서 옆의 파일과 `unsaved_inputs`), 27.32 전체(레지스트리 층, 벤치 층, 계획, 팩의 표시), 27.33의 3(문맥의 프로필)이 동작한다. 지운 표지: `LayerReason::NotInThisStage`.

**구현과 시험.**

| 무엇 | 소스(`crates/hbs_workspace/src/`) | 시험(`tests/hbs_workspace.rs`의 모듈) |
|---|---|---|
| 레지스트리 층과 벤치 층(두 번의 결합과 그 차), 프로필 사슬과 절차 파일(쓸 수 없는 절차 파일의 이유 포함), 목록의 프로필, TOML 복호기, 팩의 표시 | `derived.rs`(새 파일). 이유의 값은 `analysis.rs` | `derived`(`layers`, `toml`, `packs`, 절차 파일은 `beside`) |
| 문서 옆의 파일의 읽기와 입력 세대 하나 동안의 표(분석과 완성이 함께 쓴다) | `beside.rs`(새 파일) | `derived`(`beside`) |
| 분석: 층과 계획의 발행, 읽은 파일과 저장 안 된 입력, 결합하지 않는 이유의 바뀜 | `analysis.rs`, `text_layer.rs`(TOML 나무를 한 번 해석해 복호기와 나눔) | `derived`(`layers`, `beside`) |
| 완성: 문맥의 프로필과 그 절차 파일 | `completion.rs` | `derived`(`complete`) |
| 레지스트리 공급: 문제가 바뀐 짓기의 새 값 | `registry.rs` | `derived`(`problems`) |

- **바뀐 기존 시험**(꾸러미 S2-CG 결정 32절: 앞 꾸러미의 폴더를 고치지 않는다는 규칙의 이름 지은 예외). 앞 꾸러미의 시험 셋이 텍스트 층 밖에는 발견이 없다는 옛 답을 고정했다(계획 G-16이 막으려던 것). 셋을 아래처럼 바꿨다. 다른 단언은 그대로다.
  - `tests/analysis/text.rs`의 `the_first_analysis_of_the_example_is_its_text_layer`(S2-G8): `findings` 전체가 아니라 텍스트 층의 발견(`layer == Text`, 발행한 차례)을 `analysis_example().done`의 발견과 견준다. 근거: `done`의 발견은 텍스트 층의 둘뿐이고(27.36의 표), `ANALYSIS_TEXT`의 `main.on`에는 레지스트리 층의 경고 `energize-unset`과 `left-held`가 있다. 이 시험은 레지스트리 층과 벤치 층을 보지 않는다(27.36의 "분석").
  - 같은 파일의 `a_toml_document_has_the_tokens_and_tables_of_its_tree`(S2-G8): "발견이 없다"를 "텍스트 층의 발견이 없다"로. 근거: TOML 문서의 텍스트 층에는 발견이 없다(27.32의 2). `board.dut.toml`의 글에 대한 DUT 층 복호기의 지적은 레지스트리 층의 것이다(27.32의 2, `derived`의 `toml`).
  - `hbstudio`의 `tests/scenario/commands.rs`의 `the_diagnostic_commands_go_to_the_next_and_the_previous_mark`(S2-G10): 표식의 시작을 텍스트 층으로 거르지 않고 모든 발견에서 모은다. 머리 주석의 "two marks"도 고쳤다. 근거: 원문 뷰는 층과 상관없이 발견마다 표식을 그리고(`hbs_view_source.md` 9.4의 2), 다음 진단과 이전 진단은 그 표식 위를 움직인다(`hbs_ui.md` 28.7). 그 글에서는 레지스트리 층의 표식(`main.on`)이 텍스트 층의 첫 표식보다 앞에 있다.

**읽기**(이 꾸러미가 정했고 주도 세션이 받아들였다: 꾸러미 S2-CG 결정 32절의 1. 4는 같은 결정의 3대로 고쳤다).

1. **두 번의 결합과 그 차**(27.38의 읽기 5). 레지스트리 층의 발견은 프로필 없는 계획의 `diagnostics()`에서 해석의 진단(`Script::diagnostics`)을 하나씩 뺀 나머지, 벤치 층의 발견은 프로필 있는 계획의 `diagnostics()`에서 프로필 없는 계획의 `diagnostics()`를 하나씩 뺀 나머지다. 빼는 쪽의 진단 하나가 같은 진단 하나를 지운다(같음은 메시지를 보지 않는다, `hbs_schema.md` 9.2절). 차례는 그 계획의 차례다. 들여온 파일과 절차 파일과 팩 그룹 파일의 진단(`foreign_diagnostics`)은 이 문서의 발견이 아니다: 그 범위는 그 파일의 것이고, 이 문서의 `call` 줄은 `call-has-errors`를 받는다(`hbs_plan.md` 4.10절의 2).
2. **계획 입력의 파일.** `files`는 문서와 그 닫힘(읽은 차례), 벤치 층에서는 그다음 절차 파일, 그다음 레지스트리의 팩 그룹 파일 모두(27.30의 9, 명령 차례)다. 명령줄은 `call` 줄이 닿는 팩 그룹 파일만 준다(`hbs_cli.md` 20.17절의 3). 그래서 팩 그룹을 하나도 부르지 않는 테스트가 팩 그룹이 있는 폴더에 있으면 계획의 `file` 줄이 명령줄의 것보다 많다(물은 것 1). 예제 프로젝트의 테스트 여섯의 계획 일곱(`boot.hbt`는 `ecu_a`와 `ecu_b`로. 팩 그룹 없음)과 데모 프로젝트의 `fan.hbt`(`rig_a`로. 팩 그룹을 부른다)의 계획 글은 기준 계획 글(`fixtures/s2/plans/`)과 같다(시험).
3. **프로필의 읽기.** 문맥의 프로필은 `read_profile_chain(잎, 빈 목록)`, 사슬의 파일마다 그 파일 이름의 이름(`profile_name_of`)으로 `decode_dut_layer`(단위는 레지스트리의 표), 그다음 `resolve_profile`이다(`hbs_cli.md` 20.4절의 A4와 같다). 층이나 풀이의 값이 없으면(오류가 있으면) `Findings`이고 진단이 있는 파일마다 `FileFindings` 하나다(풀이의 진단은 잎의 것). 경고뿐인 프로필은 쓴다. 목록의 프로필은 `listed_profiles`의 이름에서 문맥 프로필의 이름을 뺀 것, 그 차례로 `profile_beside(문맥 프로필의 잎, 이름)`을 같은 규칙으로 읽고(A8), 처음 실패한 이름이 `ProfileNotLoaded`다. 목록의 프로필의 절차 파일은 읽지 않는다. (꾸러미 FX-GEN-W가 고쳤다: 목록의 프로필도 절차 파일을 읽고, 없거나 읽지 못한 프로필은 층을 멈추지 않는다. 27.40.1의 1, 3.)
4. **절차 파일.** 프로필의 `procedures`가 있으면 그 값을 쓴 층의 파일(`source_of("procedures")`) 옆에서 `resolve_sibling`, `read_input`, `TextDocument::parse`, `hbs_script::parse`다(A6). 쓸 수 없으면 그 프로필을 쓸 수 없고, 그 이유는 절차 파일의 것이다(결정 32절의 3: 사슬의 오류를 빌리지 않는다). 경로 규칙의 거절(`InputError::PathForm`, 쓴 글 그대로)과 읽지 못한 파일(`InputError::Read`)은 `DutProfileNotLoaded(Procedures(Input(..)))`다(뒤에 바뀜, 꾸러미 FU-LIM, main `2461e1b`: 읽기는 `Procedure` 한도의 `read_input_limited`이고, 한도를 넘은 파일은 같은 자리의 `InputError::Limit`이다). UTF-8이 아닌 바이트는 `Procedures(NotText { path, valid_up_to, excerpt })`다. `InputError`에 그 갈래가 없어 `ProcedureProblem`이 둘을 가른다. `NotText`의 값은 `ChainError::NotText`와 같고(발췌는 `hbs_files::excerpt`), 경로는 이 크레이트의 꼴 `Arc<Path>`다. 그 프로필의 사슬은 읽었으므로 `inputs`에 있다. UTF-8이 아닌 절차 파일은 읽었어도 쓰지 않은 파일이라 `inputs`에 없다(읽기 8). 절차 파일을 빼고 그 프로필로 결합하지 않는다(AGENTS 2절의 7: 대신 세우지 않는다). 목록의 프로필은 절차 파일을 읽지 않으므로(3) 이 이유는 `DutProfileNotLoaded`에만 나온다. (꾸러미 FX-GEN-W: 이 규칙은 사슬에서 `procedures`를 쓴 층마다의 절차 파일과 그 import의 닫힘에 쓴다. 목록의 프로필의 같은 실패는 `Listed::NotLoaded`의 이유다. 27.40.1의 1~3.)
5. **나무가 없는 TOML 문서.** 레지스트리가 무엇이든 레지스트리 층은 `NotToml`이다: 복호기가 읽을 것이 없다는 것은 그 파일의 사실이다. 나무가 있을 때만 `RegistryLoading`과 `ProjectFile`이 그 층의 이유다.
6. **TOML 복호기에 주는 이름**(27.32의 2, 결정 27절의 7). DUT 프로필은 그 파일 이름의 이름(`profile_name_of`), 팩 매니페스트는 그 폴더의 이름(적재기 `hbs_files::load_registry`가 `decode_manifest`에 주는 이름)이다. 벤치 파일은 `None`이다: 계약 50의 글은 `<이름>.bench.toml`의 `<이름>`이지만(`hbs_cli.md` 20.17절의 4) 그 이름을 짓는 `hbs_files`의 함수가 없고, 이 크레이트는 파일 이름의 무늬를 갖지 않는다(27.35). 그래서 이름이 다른 벤치 파일의 `name-mismatch`는 아직 나오지 않는다(물은 것 3). 모델, 프로젝트 파일, 타입 파일의 복호기는 이름을 받지 않는다. **2단계의 한계**(꾸러미 S2-RF-G, 단계 전체 검토의 e2e-5): 2단계 명령줄은 벤치 파일을 복호하지 않는다. 그래서 `hbs_cli.md` 20.17의 4가 적은 이름을 따르는 코드가 어느 쪽에도 없고, 두 계약은 같은 답을 낸다: 2단계에는 벤치 파일의 복호기에 이름을 주지 않는다. 명령줄이 벤치 파일을 복호하게 되면 두 쪽이 한 함수로 이름을 준다.
7. **문서 옆의 파일의 표**(결정 28절의 2의 답). 완성과 분석은 표 하나를 나눠 쓴다(`beside.rs`): import 하나의 답(`read_import`), 프로필 사슬(`read_profile_chain`), 통째로 읽은 파일(절차 파일), 읽은 파일의 정규 경로(`std::fs::canonicalize`). 표는 입력 세대 하나의 것이고 `InputsChanged`가 비운다. 배경에서 표에 없는 것만 읽고, 읽은 것은 그 일이 끝날 때 전경에서 표에 더한다. 다른 입력 세대의 표로 읽은 것은 더하지 않는다. 그래서 글자 하나는 이미 쥔 바이트로 다시 해석하고 결합하며, 디스크에서 바뀐 파일도 입력 세대가 오르기 전에는 다시 읽지 않는다(시험).
8. **`inputs`.** 닫힘의 파일(읽은 차례), 문맥 프로필의 사슬(잎 먼저), 절차 파일, 목록의 프로필의 사슬(목록의 차례)이고(꾸러미 FX-GEN-W부터 절차 파일은 층마다의 절차 파일과 그 import의 닫힘이고, 목록의 프로필마다 사슬 뒤에 그 절차 파일들이 온다. 27.40.1의 4), 경로마다 한 번이다(경로의 글로 견준다: `ecu_b`가 물려받는 `ecu_a`는 문맥의 `ecu_a`와 한 항목이다). import의 경로는 `read_import`가 지은 꼴 그대로다(`..` 조각이 남는다). 읽지 못한 파일은 다이제스트가 없어 없다. 레지스트리 층이 돌지 않으면 아무것도 읽지 않는다.
9. **저장 안 된 입력.** 발행한 분석의 입력 가운데, 그 정규 경로가 저장 안 된 편집이 있는 열린 문서의 파일(`Documents`의 정규 경로)과 같은 것이다. 차례는 `inputs`의 차례다. 문서의 저장 안 됨이 바뀔 때(편집, 저장, 다시 읽기, 닫기)와 새 분석을 발행할 때 다시 세고, 바뀌었으면 `UnsavedInputs`를 한 번 낸다. 발행할 때는 `Updated` 다음이고, 그 사건을 받은 쪽이 `unsaved_inputs`를 물으면 이미 새 집합이다. 정규 경로를 짓지 못한 입력은 열린 문서와 맞지 않는다.
10. **결합하지 않는 이유만 바뀜.** 첫 짓기가 쓸 수 없는 프로젝트 파일로 끝나면 키의 `registry`는 `None`에서 `None`이지만 층의 이유는 `RegistryLoading`에서 `ProjectFile`로 바뀐다. 서비스는 키 옆에 그 이유를 쥐고, 이유가 바뀌면 `Stale`을 내고 다시 분석한다. `freshness`는 키만 견주므로 그 사이의 발행한 분석에 `Current`로 답한다(물은 것 4).
11. **같은 판의 다시 분석.** 텍스트 층은 발행한 것을 그대로 쓰고(27.39의 읽기 9), 레지스트리 층과 벤치 층은 다시 짓는다(파일은 표에서 온다).
12. **팩의 표시.** 이 문서의 줄만 본다(들여온 파일은 아니다): `uses` 줄의 타입(`Registry::lookup`이 `Found`)의 `pack_of_type`, `call` 줄의 이름(`Registry::command`가 `Found`이고 출처가 `CommandOrigin::Pack`)의 팩. 레지스트리의 `packs()` 차례로, 고른 팩(`selected`) 가운데 상태가 `Enabled`가 아닌 것만(계약 변경 S3-CS: 확인된 `Product`도 든다), 팩마다 한 번이다.
13. **완성의 프로필.** 요청한 때의 문맥의 프로필을 3과 4의 규칙으로 풀고 그 절차 파일을 읽을 수 있으면 `CompletionInput::dut`로 준다(절차 파일은 닫힘 뒤, 팩 그룹 파일 앞). 풀지 못하면 `None`이고 `uses` 줄의 역할만 나온다(27.33의 3). 목록의 프로필은 완성에 들지 않는다(계약 25의 입력에 없다). (꾸러미 FX-GEN-W: 먼 층의 절차 파일도 읽고 하나라도 쓸 수 없으면 `None`이다. 계약 25의 완성 입력은 절차 파일 하나라서 `dut.` 후보는 가장 가까운 층의 것이다. 27.40.1의 7.)
14. **계획.** 세 층이 모두 `Done`일 때만 벤치 층의 `build`(꾸러미 FX-GEN-W부터 `build_with`)가 낸 계획이다. 그 계획이 돌 수 있는지는 계약 25의 `into_runnable`이 정한다.

**시험하지 않은 것.** (경로가 유니코드가 아닌 문서의 import는 이 꾸러미에서 `import-missing`이 되었고 시험하지 않았다. 꾸러미 S2-RF-G가 고치고 시험했다: 27.42의 2.) 사슬의 파일을 `parse_toml`이 거절하는 경우(`read_profile_chain`이 같은 바이트를 먼저 해석해 거절하므로 생기지 않는다). 정규 경로를 짓지 못한 입력. (절차 파일의 세 이유, 곧 경로 규칙의 거절과 없는 파일과 UTF-8이 아닌 바이트는 시험했다: `derived`의 `beside`.)

**주도 세션에 물은 것과 그 답**(꾸러미 S2-CG 결정 32절).

1. **계획 입력의 팩 그룹 파일**(읽기 2). 계약(27.32의 1)은 레지스트리의 팩 그룹 파일 모두, 명령줄은 닿는 것만이다. 한 테스트의 계획 글이 두 곳에서 같으려면 닿는 팩 그룹을 고르는 규칙이 한 함수(N 차선의 `hbs_plan`이나 `hbs_files`)여야 한다. 답(32절의 2): 2단계의 한계로 둔다. 그 함수 하나를 두 쪽이 쓰는 일은 3단계 G 계약(계획 보기가 그 줄을 처음 보일 때)의 것이다.
2. **절차 파일을 쓸 수 없는 이유**(읽기 4). 첫 실행은 `ChainError`의 갈래를 빌려 사슬의 오류처럼 보였다. 답(32절의 3): 자기 이유를 갖는다. 이 꾸러미의 이어짐이 `ProfileProblem::Procedures(ProcedureProblem)`으로 했다.
3. **벤치 파일의 이름**(읽기 6). `hbs_files`에 `profile_name_of`와 같은 벤치 파일의 이름 함수가 생기면 이 크레이트가 그것을 준다. 답(32절의 4): 단계 전체 검토로 간다. 검토의 판정(S2-R 결정, e2e-5): 2단계에는 주지 않는다는 한계를 두 계약에 적는다(읽기 6).
4. **이유만 바뀐 키**(읽기 10). `AnalysisKey`에 결합하지 않은 이유가 없어서, 이유만 바뀌는 동안 `freshness`가 `Current`로 답한다. 답(32절의 5): `AnalysisKey`는 꼴을 지킨다. 이유는 키 옆에 쥔다.
5. **앞 꾸러미의 시험 셋**(위 "바뀐 기존 시험"). 답(32절의 머리): 두 파일이 이 꾸러미의 범위에 들었고, 이 꾸러미가 텍스트 층만 견주게 바꿨다.
6. **경로가 유니코드가 아닌 문서의 import**(시험하지 않은 것). `close_imports`의 읽기 함수가 파일을 글로 이름 짓기 때문에 그 문서의 import를 읽지 않고, 결합은 그 줄을 `import-missing`으로 본다. 읽지 못했다는 이유를 값으로 보이려면 계약 25의 읽기 함수가 경로를 받거나, 이 크레이트가 그 줄에 `ImportSource::Unreadable`을 줄 글을 정해야 한다. 답(32절의 4): 단계 전체 검토로 간다. 검토의 판정(S2-R 결정, honesty-2): 지어낸 발견을 내지 않고 이유를 보인다. 꾸러미 S2-RF-G가 그런 문서의 두 층을 돌리지 않고 `PathNotUnicode`로 했다(27.42의 2).

### 27.40.1 멀티 프로필의 벤치 층 (꾸러미 FX-GEN-W, 판단 D-19~D-23, GEN-X-05)

같은 프로젝트와 같은 실행 프로필이면 「DUT 프로필과 벤치」 층의 발견이 `hbs check`의 진단과 같도록, 벤치 층이 명령줄의 적재기(`hbs_cli.md` 20.4의 A6, A8, A10)와 같은 입력을 계획에 준다. 위 27.32의 1과 읽기 3, 4, 8, 13, 14의 그 몫을 이 절이 바꾼다. 두 적재기는 `hbs_files`의 같은 읽기(`read_profile_chain`, `profile_beside`, `resolve_sibling`, `read_import`)와 계획의 같은 입력(`build_with`, `ProcedureLayers`, `Listed`)을 쓰고, 그 위의 차례와 갈래(어느 파일을 어느 자리에)는 각자 적는다. 그 둘이 갈리지 않음은 회귀 프로젝트 `fixtures/s8/multi_profile/`에 대한 두 시험이 같은 기대를 손으로 적어 지킨다(`crates/hbs_cli/tests/fx_gen`, 이 크레이트의 `tests/derived/multi_profile.rs`). 한 함수로 모으는 일은 N 차선의 표면이 필요하다(보고서의 요청).

1. **절차 파일**(판단 D-22). 프로필마다 사슬에서 `procedures`를 쓴 층마다(가까운 층부터, `DutLayer::procedures`) 그 값을 그 층의 파일 옆에서 읽는다(읽기 4의 규칙). 절차 파일마다 그 import의 닫힘을 테스트 파일처럼 읽는다(`close_imports`, 읽개는 문서와 같은 표). 계획의 입력 `files`는 문서와 그 닫힘, 문맥 프로필의 절차 파일들(각각 뒤에 그 닫힘, 닫힘 안의 import는 그 닫힘이 놓인 자리부터 센다), 목록 프로필 가운데 읽은 것마다 같은 꼴의 절차 파일들(이름의 차례), 팩 그룹의 명령 파일이다. 가장 가까운 층의 것이 `DutInput::procedures`, 먼 층의 것이 `ProcedureLayers`의 `run`과 `listed`다. 팩 그룹은 문서와 그 닫힘과 문맥 프로필의 절차 파일들에서 닿는 것이다(명령줄과 같다). 절차 파일 하나라도 쓸 수 없으면 그 프로필을 쓸 수 없다(읽기 4의 이유).
2. **유니코드가 아닌 절차 파일의 경로.** 경로가 유니코드가 아니고 `import` 줄이 있는 절차 파일은 import를 읽을 수 없어(27.42의 2와 같은 까닭) 쓸 수 없다: `ProcedureProblem::NotUnicode { path }`(이 꾸러미의 계약 변경). `import` 줄이 없으면 그대로 쓴다.
3. **목록의 프로필**(판단 D-19, D-21). `duts` 줄이 이름 짓는 프로필 모두(문맥 프로필의 이름을 뺀 것, 이름의 차례)를 `profile_beside(문맥 프로필의 잎, 이름)`에서 문맥 프로필과 같은 규칙(사슬, 절차 파일, 그 닫힘)으로 읽는다. 그 파일이 없으면(`try_exists`가 거짓, 표에 한 번 묻는다) 입력에 넣지 않아 계획이 그 이름에 `dut-profile-unknown`을 세운다. 있는데 쓸 수 없으면 `Listed::NotLoaded { name, reason }`이고 계획이 `dut-profile-unreadable`을 세운다. `reason`은 벤치 층이 그 원인을 말하는 글(아래 5의 꼴)의 영어 판이다: 계획이 한 이유를 두 언어의 자기 문장 뒤에 그대로 붙인다(계약 25가 읽개의 글에 하는 것과 같다, FR-FNA-28). (꾸러미 FX-GEN-W2부터 이유는 두 언어로 준다: 27.40.2의 2. FX-CLEAN부터 `reason` 자체가 두 언어 글 `LocalizedText`다: `hbs_plan.md` 4.10의 27.) 두 경고 모두 층을 멈추지 않는다. 그래서 `LayerReason::ProfileNotLoaded`는 쓰이지 않게 되어 지웠다. 문맥 프로필 자신을 쓸 수 없으면 지금처럼 `DutProfileNotLoaded`다.
4. **`inputs`.** 닫힘의 파일, 문맥 프로필의 사슬(잎 먼저)과 그 절차 파일들(각각 뒤에 그 닫힘), 목록의 프로필마다 사슬과 절차 파일들. 사슬은 그 프로필이 풀리면 넣는다(절차 파일이 그 뒤에 실패해도 있다, 읽기 4). 경로마다 한 번이다. 저장한 실행 입력(27.46)의 목록 프로필 몫도 명령줄의 A8, A12와 같다: 읽은 목록 프로필마다 사슬의 파일, 그다음 절차 파일들과 그 닫힘의 파일이고, 없거나 읽지 못한 프로필은 파일을 주지 않으며 실행 입력은 `Ready`다(전에는 그 사슬을 읽지 못하면 `Input`으로 쓸 수 없었고, 절차 파일을 싣지 않아 다이제스트가 명령줄과 달랐다).
5. **`LayerReason::ProjectFile`의 원인**(FX-UI1b의 요청 2, 공개 열거의 계약 변경). `ProjectFile(ProjectFileFault)`이고 원인은 `ProjectFileState`가 말한 것이다: `Search(FindProjectError)`(`SearchFailed`), `File { path, problem: ProjectFileProblem }`(`Problem`). `layer_reason_with_cause_in`이 `프로젝트 파일에 문제가 있음` / `Problem with the project file` 뒤에 ` · {원인}`을 붙인다. 원인의 글: `연 폴더의 경로가 절대 경로가 아님` / `The open folder's path is not absolute`, `연 폴더의 경로에 .. 조각이 있음` / `The open folder's path has a .. segment`, `{경로}: {시스템의 글}`(찾기의 읽기 실패, 읽지 못한 파일), 읽개의 거절(`InputError`의 글), `{경로}: {TOML 거절의 글}`, 첫 오류 발견의 `{파일 이름}:{줄}: {메시지}`(더 있으면 ` 외 {수}건` / ` and {n} more`). `layer_reason_text_in`은 원인 없는 글 그대로다. 뒤에 바뀜: 읽개의 거절은 입력 한도뿐이었고(`project_bytes`), 그 원인은 `{경로}: {한도의 글}`이다: 한도의 글은 `InputLimitExceeded::message_in`의 그 언어 글이다(끝의 「꾸러미 FU-LANG」, 꾸러미 FU-LANG, main `80c44b1`). 절차 파일의 `NotUnicode` 원인은 `{경로}: 들여올 파일을 읽지 못함: 경로가 유니코드가 아님` / `{path}: Could not read imported file: path is not Unicode`다.
6. **벤치 파일에 남은 프로필 이름**(GEN-X-05). 벤치 파일 문서의 레지스트리 층은 복호기의 지적 뒤에, `dut` 표의 키(`[dut.<이름>.wiring]`의 `<이름>`) 가운데 프로젝트에 그 이름의 프로필이 없는 것마다 경고 하나를 더한다. 종류 `dut-profile-unknown`(계획이 같은 사실에 쓰는 철자), 심각도 경고, 층 `binding`, 범위는 그 키, 데이터 없음, 글은 ``DUT 프로필 `{이름}`이 없다(프로젝트에 이 이름의 프로필이 없다).`` / `DUT profile {name}: missing (there is no profile of this name in the project).`다. 프로젝트의 프로필은 연 폴더의 완료된 훑기가 보인 `DutProfile` 종류의 파일 가운데 프로젝트 폴더(프로젝트 파일의 폴더, 없으면 연 폴더) 안의 것의 `profile_name_of`다. 훑기가 끝나지 않았거나 잘렸거나 그 폴더를 덮지 않으면(연 폴더가 프로젝트 폴더 아래) 모르는 것이라 보지 않는다. 벤치 파일이 프로젝트 폴더 밖이면 보지 않는다. 이름이 아닌 키는 복호기의 지적뿐이다. 훑기가 끝나면 입력 세대가 올라 다시 분석한다. 명령줄의 같은 진단은 꾸러미 FX-GEN2의 몫이다.
7. **완성과 구조 편집.** 완성은 문맥 프로필의 모든 절차 파일을 읽고(하나라도 쓸 수 없으면 프로필 없이 묻는다) 가장 가까운 층의 것을 준다(계약 25의 완성 입력은 절차 파일 하나). 구조 편집의 넣기 검사(`check_insertion`)는 벤치 층이 준 입력(목록 프로필의 절차 파일 자리와 `ProcedureLayers`)으로 `build_with`를 부른다: 목록 프로필의 절차를 부르는 줄을 넣을 때 `unresolved`로 거절하지 않는다. 폼(`hbs_plan::form`)은 먼 층을 받지 않는다(계약 25의 표면).
8. **시험.** `tests/derived/multi_profile.rs`: 세 칸(목록 프로필의 절차 그룹, 지운 프로필, 쓰이지 않는 역할)과 변형(보드 지움, 더함)을 `hbs check`의 기대(종료 코드와 그 시험이 적은 글)와 같은 파일, 같은 실행 프로필로 견준다. 줄 번호는 손으로 셌다. 벤치 파일의 남은 이름, 저장한 실행 입력의 목록 프로필 파일도 본다. `tests/derived/layers.rs`의 `a_listed_profile_that_is_missing_or_unreadable_is_said_on_its_name`(없음과 읽지 못함), `a_project_file_that_cannot_be_used_binds_nothing`(원인의 두 언어), `tests/derived/unicode.rs`의 `a_procedure_file_whose_path_is_not_unicode_and_that_imports_is_its_own_reason`. 손으로 지은 분석의 `unavailable`은 넷이 되었다(`ProfileNotLoaded`를 지웠고, `ProjectFile`은 읽지 못한 프로젝트 파일의 원인을 싣는다). 그 fixture의 성질 시험과 뷰의 시험(원문 뷰 9.9의 표, 문제 패널, 명령 패널)을 함께 고쳤다.

### 27.40.2 한 조립 함수, 먼 층의 완성과 폼, 프로필 문서의 사슬 풀이 (꾸러미 FX-GEN-W2)

27.40.1의 두 적재기는 이제 같은 함수 하나로 입력을 놓는다(FX-GEN-W 요청 1, FX-GEN2 요청 3). 27.40.1의 머리 문단(「그 위의 차례와 갈래는 각자 적는다」)과 1, 3, 4, 7을 이 절이 바꾼다.

1. **한 함수.** 벤치 층의 입력은 명령줄 A10과 같은 `hbs_plan::assemble`(`hbs_plan.md` 4.10.1)이 놓는다. 읽기는 `derived.rs`의 `read_bench` 하나다: 문맥 프로필과 그 층마다의 절차 파일(과 그 닫힘), `duts` 줄이 이름 짓는 프로필마다 같은 꼴(없음은 `Missing`, 쓸 수 없음은 두 언어의 이유와 `Unreadable`). 놓는 것은 `derived::assembled`이고, 레지스트리 층(프로필 없이), 벤치 층, 완성, 구조 편집의 넣기 검사, 저장한 실행 입력, 검토의 결합(`review_plan`)이 모두 그것을 부른다. 계획은 `build_assembled`(선택 없음)다. 작업공간에 따로 적은 조립(`with_pack_groups`, 파일을 놓는 `place`, `build_with`의 손 입력)은 지웠다. 레지스트리의 팩 그룹을 줄 수 없으면(`group_problem`) 입력이 없고 두 층은 지금처럼 `PackGroups`다.
2. **목록 프로필의 이유**(FX-GEN-W 요청 2). `ListedSource::Unreadable`에 두 언어의 이유(27.40.1의 5의 원인 글을 언어마다 지은 것)를 준다. 계획의 `dut-profile-unreadable` 글은 언어마다 그 언어의 이유를 든다. 그 앞에는 영어 이유 하나가 한국어 문장 안에 들었다.
3. **저장한 실행 입력**(27.46, `hbs_cli.md` 20.4 A12). 실행 프로필의 절차 파일은 `assemble`이 놓은 차례 그대로 모두다: 층마다(가까운 층부터) 그 절차 파일, 그 뒤에 그 import의 닫힘. 목록 프로필은 `Assembly::listed`의 차례로, 읽은 것마다 그 사슬(잎 먼저)과 같은 꼴의 절차 파일들이다. `RunInputFiles::procedure`는 그 목록(`&[InputFile]`)이다. 그래서 같은 프로젝트와 같은 실행 프로필이면 앱의 실행 입력 다이제스트가 명령줄의 것과 같다(그 앞에는 가장 가까운 층의 절차 파일 하나만 실어, 먼 층이나 import한 절차 파일이 있는 프로필의 엔진 모드 실행이 `digest_mismatch`로 거부되었다). `RunInputs::files`도 같은 차례로 그 파일들을 든다.
4. **완성과 폼의 먼 층**(FX-GEN-W 요청 3, 판단 D-22). 완성은 벤치 층과 같은 입력을 `Assembly::with_input`으로 `CompletionInput`에 주고 먼 층은 `CompletionInput::layers`다(`hbs_plan.md` 8절). 그래서 `call` 뒤의 `dut.` 후보는 층마다의 절차 파일과 그 import의 그룹이다(가까운 층의 같은 이름이 이긴다). 폼(`hbs_plan::form`)은 분석이 쥔 입력과 그 `ProcedureLayers`를 받는다: 먼 층에만 있는 그룹을 부르는 `call dut.<이름>` 줄의 폼은 그 그룹의 칸이다. 구조 편집의 그룹 목록(`call dut.<이름>`)도 같은 규칙으로 층마다의 그룹과 그 import의 그룹을 이름마다 한 번 보인다.
5. **넣기 검사**(`check_insertion`). 편집한 문서 둘레로 분석의 읽기(`BenchRead`, 레지스트리)에서 `assemble`을 다시 부르고 `build_assembled`로 검사한다. 그래서 문서가 아직 부르지 않던 팩 그룹을 부르는 줄을 넣어도 그 명령 파일이 입력에 든다(그 앞에는 분석한 입력의 팩 그룹 파일 그대로라 그 줄이 `unresolved`로 거절되었다). 편집이 `duts` 줄에 분석이 읽지 않은 이름을 더하면 그 이름은 「분석이 이 검사를 위해 이 프로필을 읽지 않았다」 / `the analysis did not read this profile for this check` 이유의 `Unreadable`이다(경고라 넣기를 막지 않는다. 없는 프로필로 짓지 않는다). 팩 그룹을 줄 수 없으면 거절 `둘 이상의 파일이 같은 팩 그룹을 선언함 · {id}` / `Multiple files declare the same pack group · {id}`다.
6. **`개발 중` 팩의 코드 명령**(FX-DOC1 요청 6d). 구조 편집은 코드 명령을 사전 점검과 호스트(`packs::command::selected`)가 받는 상태(`Enabled`, `Development`, `Product`)에서 켠다. 그 밖의 상태는 지금처럼 그 상태 낱말로 끈다. 켠 행도 팩의 상태가 제품·허용이 아니면 그 낱말을 메모로 단다(`개발 중 · {팩}`).
7. **프로필 문서의 사슬 풀이**(FX-GEN-W 요청 5, 27.32의 2를 넓힌다). DUT 프로필 문서의 레지스트리 층은 복호기의 지적 뒤에, 그 문서를 잎으로 하는 사슬의 풀이(`hbs_bench::resolve_profile`)가 낸 지적을 단다. 잎은 편집기의 그 문서이고, 그것이 `extends`로 이름 짓는 층부터는 그 옆의 저장된 바이트를 `read_profile_chain`의 규칙으로 읽어(`profile_beside`, 표의 사슬 읽기) 그 파일 이름의 이름으로 복호한다. 풀이의 지적(`features-dropped` 힌트, `sim-model-missing` 경고, 해석된 프로필의 검사)은 잎의 범위라 명령줄이 `--dut <그 파일>`의 사슬을 복호할 때(`decode_profile_chain`, `hbs_cli.md` 20.4 A4) 쓰는 그 줄에 선다. 사슬을 풀 수 없으면(먼 층을 읽거나 복호하지 못함, 사슬이 돎, `PROFILE_CHAIN_MAX`를 넘음) 풀이의 지적 대신 `profile-chain-unresolved` 하나가 잎의 `extends` 값에 원인과 함께 선다(꾸러미 FX-UI3, 27.40.2.1. 그 앞에는 아무 지적도 없었다). 읽은 먼 층의 파일은 그 문서의 `inputs`다(저장 안 된 편집이 있으면 `저장된 내용 기준`, 읽기 9).
8. **정리하지 않은 것.** `RunInputFiles`의 `Option` 꼴과 `Listed::NotLoaded`의 한 글 꼴은 그대로다. `hbs_cli`의 시험(`tests/run_digests`)이 `procedure: None`을, `hbs_knowledge_mcp`(`calculate.rs`)가 글 하나의 `NotLoaded`를 짓는다. 둘 다 이 꾸러미의 범위 밖이다(보고의 요청). (둘 다 정리됐다. `RunInputFiles::procedure`는 FX-CLI5가 목록 하나로 바꿨고, 그 이름 `ProcedureFiles`는 FX-CLEAN이 지웠다(`hbs_files.md` 39절). `Listed::NotLoaded`의 `reason`은 FX-CLEAN부터 두 언어 글이다(`hbs_plan.md` 4.10의 27): 폼(`form.rs`의 `FormProfile::Unavailable`)이 벤치 층이 준 두 언어 이유를 그대로 옮기고, 따로 쥐던 이름별 목록은 없다.)
9. **시험.** `tests/derived/fx_gen_w2.rs`: 저장한 실행 입력의 파일과 다이제스트(손으로 적은 A12 차례, 명령줄 `fx_gen2`의 `procedures`가 기록 머리에 적는 절차 파일), 먼 층의 `dut.` 후보와 그 `call`의 폼, nova_c 문서의 `features-dropped`(4행), 읽지 못한 목록 프로필의 두 언어 이유, `개발 중` 팩의 코드 명령, 넣은 팩 그룹 `call`의 검사. `tests/derived/multi_profile.rs`의 실행 입력 시험은 실행 프로필의 절차 파일에 `family.hbt`를 더해 기대한다.

#### 27.40.2.1 풀 수 없는 사슬의 지적 (꾸러미 FX-UI3, 판정 96의 FX-GEN-W2 요청 4)

```rust
pub const PROFILE_CHAIN_UNRESOLVED: DiagnosticKind = DiagnosticKind("profile-chain-unresolved");
```

DUT 프로필 문서가 잎이고 그 사슬을 풀 수 없으면, 7의 풀이 지적 대신 이 종류의 지적 하나가 그 문서의 레지스트리 층에 선다.

- **자리.** 잎의 `extends` 값의 범위다(따옴표를 포함한 값, `DutLayer::extends`).
- **심각도와 층.** `error`, `binding`(다른 파일, 곧 먼 층과 견주는 값이다). 그 프로필은 쓸 수 없고, 그것으로 검사한 테스트의 벤치 층이 `DutProfileNotLoaded`로 말한다.
- **원인과 글.** 글은 `프로필 사슬을 풀 수 없다: <원인>` / `The profile chain cannot be resolved: <cause>`이고 원인은 넷이다. 이름에서 뜻을 짓지 않는다.

  | 원인 | 언제 | 한국어 | 영어 |
  |---|---|---|---|
  | 먼 층을 읽지 못함 | 사슬 읽기의 `ChainError::Input` | `먼 층을 읽지 못한다(<읽기의 글>)` | `a farther layer cannot be read (<reader's words>)` |
  | 복호 실패 | 사슬 읽기의 `Toml`, `NotText`, `ExtendsForm`, 또는 먼 층의 이름이나 TOML이나 층(`decode_dut_layer`)을 읽지 못함 | `먼 층을 복호하지 못한다(<읽기의 글 또는 그 층의 파일>)` | `a farther layer cannot be decoded (<…>)` |
  | 사슬이 돎 | 사슬 읽기의 `Cycle`, 또는 먼 층의 이름이 잎의 이름 | `사슬이 돈다(<잎> → … → <다시 나온 이름>)` | `the chain comes back to a profile it holds (<…>)` |
  | 길이 한도 | 사슬 읽기의 `TooDeep`, 또는 잎과 먼 층이 `PROFILE_CHAIN_MAX`를 넘음 | `사슬이 길이 한도 <n>층을 넘는다` | `the chain is longer than its limit of <n> layers` |

  사슬이 돈 이름의 목록은 잎부터이고, 잎의 이름이 다시 나오면 거기서 끝난다(`ring_a → ring_b → ring_a`).
- 시험: `tests/derived/fx_ui3.rs`의 `a_profile_whose_chain_cannot_be_resolved_says_why_on_its_extends`(원인마다 손으로 쓴 프로필 문서: 없는 먼 층, TOML이 아닌 먼 층, 이름 없는 먼 층, 서로 가리키는 둘, 아홉 층. 3행의 `extends` 값, 두 언어. 풀리는 nova_a에는 없음).

## 2단계 끝 손질 (꾸러미 S2-GD)

### 27.41 G 차선의 단계 끝 손질

2단계 끝의 G 차선 손질이 이 크레이트의 시험과 이 문서에서 고친 것이다(꾸러미 S2-CG 결정 23절의 3, 32절 뒤 문단, S2-CX 검토의 경미 F2, 꾸러미 S2-C 결정 52절). 표면, 본문, fixture는 그대로다.

1. **`ProcedureProblem`의 trait 시험**(`tests/surface/contract27b/`). 값 타입의 trait 목록(`Clone`, `Debug`, `PartialEq`, `Eq`)에 들었고, `a_procedure_problem_is_its_own_comparable_value`가 두 갈래의 값을 지어 본다: 넘겨준 `InputError`와 `Excerpt`를 싣는다, 같은 실패의 사슬의 오류(`ProfileProblem::Chain`)와 같지 않다, 필드(`path`, `valid_up_to`, `excerpt`)가 하나라도 다르면 같지 않다, `Debug`가 갈래와 값을 적는다.
2. **낡은 글.** 27.18의 6(줄 길이의 글은 조립과 탐색이 보인다), 27.36의 `support` 행과 27.38의 12(std 팩은 S2-CX 뒤 저장소의 `packs/std/`에 있다), 시험 주석 둘(`tests/registry/rebuild.rs`, `tests/support/mod.rs`의 `product_place`).
3. 원문 뷰가 `DutProfileNotLoaded(Procedures(_))`를 사슬의 오류와 다른 글로 보인다(`hbs_view_source.md` 9.15).

## 단계 전체 검토의 수정 (꾸러미 S2-RF-G)

### 27.42 임시 파일의 이름, 유니코드가 아닌 경로의 import

2단계 단계 전체 검토(S2-R)의 G 차선 결함 가운데 이 크레이트의 둘을 고쳤다(주도 세션의 판정: S2-R 결정). 계약 변경은 `LayerReason`의 갈래 하나(`PathNotUnicode`, 27.29의 블록)다. 다른 표면, fixture, 매니페스트, lock은 그대로다.

1. **임시 파일의 이름**(검토의 arch-6). 문서 저장(3.7절 4번의 2), 설정 쓰기(27.20), UI 상태 쓰기(27.8의 5)는 임시 파일의 이름 `.hbs-save-<프로세스 번호>-<n>.tmp`(ER-7)의 `n`을 한 곳에서 받는다(`temporary.rs`, 앱 하나에 하나인 gpui global). `n`은 앱의 첫 쓰기에 1이고 세 쓰기를 통틀어 하나씩 오른다. 그래서 한 실행의 두 쓰기는 어느 서비스의 것이든 같은 이름을 만들지 않고, 실패한 쓰기가 남긴 임시 파일의 이름은 같은 실행의 뒤 쓰기의 이름이 아니다. 전에는 서비스마다 1부터 셌다. 설정 파일을 문서로 열어 저장하면(`설정: 설정 파일 열기`) 두 서비스가 한 폴더에 쓰므로, 한쪽이 다른 쪽의 이름을 배타적으로 만들려다 실패할 수 있었다(서비스마다 이름이 다르다는 주석은 사실이 아니었다). 시험: `temporary`(첫 이름을 남은 파일이 잡은 폴더에서 문서 저장은 그 이름에서 실패하고, 같은 폴더의 설정 쓰기와 UI 상태 쓰기는 쓰며, 그 밖의 파일이 남지 않는다).
2. **경로가 유니코드가 아닌 문서의 import**(검토의 honesty-2, 27.40의 물은 것 6). 경로가 유니코드가 아니고 파일 수준의 `import` 줄이 있는 `.hbt` 문서는 import를 읽을 수 없다(`close_imports`의 읽기 함수가 파일을 글로 이름 짓는다, 27.39의 읽기 11). 그 문서의 레지스트리 층과 벤치 층은 돌지 않고 둘 다 `Unavailable(LayerReason::PathNotUnicode)`다. 두 층의 발견, 문서 옆에서 읽은 파일(`inputs`), 계획이 없다. 팩의 표시(`pack_notes`)는 이 문서의 줄로 정해지므로 그대로다(27.40의 읽기 12). 전에는 import 없이 결합해 층을 `Done`이라 하면서 있는 파일의 `import` 줄에 `import-missing`을 냈다(지어낸 발견, AGENTS 2절의 1). `import` 줄이 없는 문서는 경로와 상관없이 그대로 결합한다: 옆에서 읽을 것이 없다. 원문 뷰의 글은 `들여올 파일을 읽지 못함: 경로가 유니코드가 아님`이다(`hbs_view_source.md` 9.9, 9.16) [출발점]. 완성은 27.39의 읽기 11 그대로 그 문서 자신의 그룹만 내놓는다: `CompletionList`에는 이유의 자리가 없고, 띠가 이유를 보인다. 시험: `derived`의 `unicode`(짝 없는 서로게이트가 든 폴더의 예제 `tests/boot.hbt`와 그것이 들여오는 `commands/power.hbt`, 같은 두 파일의 유니코드 폴더, `import` 줄이 없는 `power.hbt`).
3. **벤치 파일의 이름**(검토의 e2e-5): 27.40의 읽기 6에 2단계의 한계를 적었다. 동작은 그대로다.
## 계약 27 4부 — 투영과 폼 답 (S3-CGa1)

### 27.43 표면과 책임

계약 56의 단계 카드·명령 패널과 다이어그램에 같은 원천을 공급한다. 설계 6.10절,
10장, `ux.md` 5·6절, EDT-2·3·4·9·10, CMD-7, TYP-11, ACC-3.11 앞부분이 근거다.
원천 규칙은 `hbs_plan.md` 18절이다. 모델과 뷰는 계획·결합·범위를 다시 구현하지 않는다.

`DocumentAnalysis`에 `projection: Option<Arc<hbs_plan::Projection>>`와
`projection_error: Option<hbs_plan::ProjectionError>`가 더해진다. 둘은 동시에 Some이
아니다. 전자는 이 분석의 파일 0에 대한 `project`의 값, 후자는 실패 이유와 원문 위치다.
투영이 없음은 빈 계획이라는 뜻이 아니다. 계획 생성에 필요한 층이 돌지 않았으면 기존
`layers`의 이유가 있으며, 투영까지 도달해 실패하면 `projection_error`에 남는다.
파일이 테스트 종류가 아니면 투영을 만들지 않는다. 기존 `plan`의 공개 조건은 그대로다.

`Analysis::form(id, base, line, cx) -> Result<FormRequest, AnalysisError>`가 더해진다.
거절은 상태와 사건을 바꾸지 않는다. 열린 문서·현재 판·현재 줄·쓸 수 있는 입력을
확인한 요청만 받아들인다. 수락한 요청 번호는 한 서비스에서 다시 쓰지 않는다.
`AnalysisEvent::Form(Arc<FormAnswer>)`가 답이다. `FormAnswer`는 요청, `AnalysisKey`,
줄, `Result<hbs_plan::FormAnswer, hbs_plan::FormError>`, `units`, `help`, `help_error: Option<Arc<LocalizedText>>`를 가진다. `help_error`는 두 화면 언어의 원인이다(S7-LANG3).
`units: Arc<UnitTable>`은 같은 레지스트리 세대의 단위 표 그대로다. 소비자가 필드의
단위 목록에서 표를 다시 지으면 팩 선언의 문법을 잃으므로 답이 표를 함께 운반한다.
알 수 없는 줄/원천 불일치 등 함수의 오류도 원래 갈래 그대로 답에 남긴다.

`FormHelp`는 제목·설명(`Option<Arc<str>>`), 선언 순서의 매개변수(`Arc<[Param]>`),
효과(`Option<Effects>`)다. 폼과 같은 입력의 레지스트리/그룹 선언에서 복사한다.
멤버는 카탈로그 명령, pack 그룹은 그 명령, 파일/DUT 그룹은 그 원천의 `group_command`,
스트림은 타입의 `Stream` 선언이다. 스트림은 효과 선언이 없으므로 None이다.
원천이 주지 않은 항목은 None으로 보존한다. 이름에서 설명이나 효과를 만들지 않는다.
해결하지 못한 명령과 명령 아닌 줄은 help와 help_error가 모두 None이다. 해결한 명령에서 도움말 원천을 찾지 못하거나 그룹 선언을 읽지 못하면 help_error가 그 원인을 담는다. 이 추가 표면은 도움말과 폼이
다른 세대의 선언을 읽는 일을 막기 위한 것이다. `FormHelp`는 그리기를 하지 않는다.

`DerivedState`는 소비자가 함께 쓰는 값이다: Searching, Current, Stale,
Unavailable(Arc<str>). 문자열은 원인을 보존하기 위한 것이며 상태의 어휘는 `ux.md`
3절이다. 각 뷰가 소유한 이유 표는 `hbs_view_source.md` 9.9절과 같은 알려진 글을 쓴다.

### 27.44 발행·비용·짝

1. 투영은 분석 작업의 백그라운드에서 만든다. 같은 분석 키의 계획만 사용한다.
   구문·레지스트리 층이 현재이면 그 입력으로 확정되는 계획 투영과 명령 폼을 발행한다.
   지정한 프로필 읽기 실패와 DUT 미선택을 포함하여 DUT/벤치 층이 쓸 수 없는 경우에는
   그 층의 원래 이유와 경로를 보존한다. 이때 DUT를 묶은 실행 계획은 없고 그 층의 한계와 값도 없다.
2. 분석의 기존 교체·취소·폐기 규칙(27.31)을 그대로 쓴다. 투영도 같은 분석과 한 번에
   발행하며 분석을 바꾸지 않은 별도 현재 투영을 끼워 넣지 않는다. 큰 값은 Arc다.
3. 폼은 요청 시점의 문서 판, registry, inputs, context를 묶는다. 그 판의 공개/진행 중
   구문을 재사용하고 무거운 읽기·묻기는 백그라운드다. import·프로필·DUT 절차·pack 그룹의
   원천과 오류 처리는 분석과 같고 `hbs_plan::form`이 필드/범위를 정한다.
4. `AnalysisKey`의 다섯 필드 모두와 줄을 답에 실어 돌린다. 서로 다른 요청은 순서가
   뒤집혀 올 수 있다. 서비스가 일을 마칠 때 닫힌 문서나 현재가 아닌 전체 키의 답은
   발행하지 않는다. 같은 키의 요청 둘은 각자 답할 수 있다. 소비자는 **최신 요청 번호와
   현재 선택**까지 확인해서 이전 요청 답을 버린다. 시간이나 응답 도착 순서로 짝짓지 않는다.
5. 작업공간은 선택을 소유하지 않는다. Navigator 선택이 바뀌어도 실행 중인 다른 소비자의
   요청을 취소하지 않는다. 각 소비자가 자기 기다리는 요청을 바꾼다.
6. 폼을 묻고 답하는 일은 문서 편집·저장·이력을 만들지 않는다. 편집은 계약 56이 구조
   편집의 패치를 `Documents::edit(NewStep)`로 보내는 한 경로다.
7. 모델은 이 값을 실제 장비의 확인, 측정, 실행 중 회차로 부르지 않는다. Projection에는
   실제 회차가 없다. `LengthUnknown`, 미결합/프로필 없음/호출 때 한계, vendor 비트와
   원문 extra 인자를 생략하거나 0·기본값·추정으로 바꾸지 않는다.

### 27.45 손 기준·시험·이 단계의 상태

`fixtures/projection.rs`는 `hbs_plan::fixtures`의 F1–F10과 P1–P2를 독립 리터럴로
옮겼다. 각 사본의 전체 필드 동등 시험이 `tests/fixture/projection.rs`에 있다.
문서·줄·토큰은 지정한 손 문서의 위치로 만든다. form/project/build/파서로 기대값을
생성하지 않는다. `projected_analysis(snapshot, projection)`와
`form_reply(request, key, line, value)`는 소비자가 고른 손 값을 싸기만 한다.
F1–F10 wrapper의 단위 표는 원천 std의 제품 표다. 팩 단위 사례는 공개 FormAnswer의
units에 그 손 표를 명시한다. `form_request(raw)`는 fixture에서만 요청 번호를 지을 수 있는 길이다.

S3-GW1에서 투영은 분석과 같은 키로 함께 발행한다. 분석이 끝나기 전의 폼 요청은 번호·사건 없이 `AnalysisPending`이다. 뷰는 `찾는 중`을 보이고 다음 분석 발행 사건에서 다시 요청한다. 발행한 입력에 프로필 사슬이나 레지스트리의 실패가 있으면 무엇을 읽지 못했는지와 그 원인을 `Unavailable(LayerReason)`에 담아 번호 없이 즉시 거부한다. 프로필을 고르지 않은 경우에는 프로필 없는 입력을 사용한다. 수락한 요청만 번호를 받으며, 발행된 분석이 보존한 입력으로 `hbs_plan::form`을 부른다. 그 순수 함수가 준 오류도 같은 `AnalysisEvent::Form`에 실린다. 요청 후 전체 키 또는 문서가 사라지면 답을 발행하지 않는다(판정 52).

S3-GW1의 사례: P1/P2 순수 함수와 발행 값 일치, 모든 층과 NoDutProfile/실패한 지정
프로필의 구별, 투영 오류 원문 보존, F1–F9 폼과 도움말 선언 일치, NotACommand,
닫힌 문서·낡은 base의 거절, 판/레지스트리/입력/문맥 교체 중 늦은 답 폐기, 같은 키의
서로 다른 요청 번호, 폼 요청이 문서와 이력을 바꾸지 않음. 본문 시험 자리는
`tests/projection`이며 fixture/support/surface/시험 대상/매니페스트는 바꾸지 않는다.

## 27.46 계약 27 5부 · 저장한 실행 입력과 신뢰

`PackPlaceInputs::with_user`가 받은 사용자 자리에서 프로젝트가 고정한 팩만 적재한다. 고정하지 않은 팩의 문제와 제품 팩의 확인 상태는 공통 적재기의 값이다. `with_trust_root`는 제품의 한 루트 함수가 준 값 또는 시험이 명시한 뿌리를 받는다. 앱은 계약 51의 읽기 표면을 쓰며 실패 이유를 레지스트리 문제에 남긴다. `AppPlaces`는 사용자 팩 자리, 엔진 경로, 신뢰 기록 뿌리를 전달한다.

`Analysis::run_inputs(id)`의 `Ready`에는 현재 분석 키, 테스트, 선택한 DUT와 잎에서 부모로 이어진 프로필 파일, 입력별 경로와 다이제스트, 전체 다이제스트와 기록 부모 폴더가 있다. 세 층이 현재이고 관련 문서가 모두 저장된 때에만 낸다. 저장하지 않은 입력은 그 경로들, 낡은 입력은 Stale, 프로필을 고르지 않았으면 NoDutProfile이고 층·입력 읽기에 실패하면 그 까닭이다. 입력 목록과 다이제스트는 분석이 실제로 읽은 바이트를 계약 26의 `collect_run_inputs`에 준 결과를 쓴다. 기록 부모는 공통 `run_folder_place`가 프로젝트 또는 연 폴더에서 정한 값이다.

계획은 계약 25의 선택 함수가 돌려준 팩 그룹 파일만 쓴다. 문서 저장, 문서 곁 import 매핑과 입력 파일 및 프로젝트 파일 크기 한도는 `hbs_files`의 공통 구현을 쓴다. 기술 파일은 TOML로 열고 기술 파일 검사 층은 이유와 함께 `쓸 수 없음`으로 보인다. fixtures의 hold_registry/release_registry는 레지스트리 빌드 결과의 발행을 붙잡고 풀어 준다. GW2 구현은 현재 레지스트리 세대와 공개된 분석의 키를 확인한 후 실행 입력을 반환한다. 신뢰 저장소의 읽기 오류와 선언한 팩 그룹의 도달 오류는 각각 해당 층에 원인과 함께 남긴다.

편집기의 문서·설정·화면 상태는 하나의 저장 경로와 임시 파일 번호를 사용한다. 디스크에서 본 판과 실제 교체 시점의 판을 대조하고, 실패 단계·원인·남은 임시 파일을 돌려준다. 저장 판의 조각 경계와 SHA 기준값은 hbs_files의 save_version 시험에서 검증한다. 편집기는 27.18의 물리 줄 의미로 공통 한도 수치를 적용한다. 실행 입력은 계약 26의 입력 한도와 물리 줄 규칙을 따른다.

판정 60의 공통 손 기준은 `fixtures/s3/digests/run-import.txt` 판 2다. 명령줄과 작업공간은 같은 테스트 원문에서 `import 'commands.hbt'`를 해석해 파일을 찾고 다섯 구성 줄과 전체 다이제스트를 대조한다.

단계 카드와 다이어그램은 계획 시계의 기준점과 길이를 같은 말로 표시한다. 동작 지령·앞 줄 끝·call 끝·조건 성립·창 시작이 기준점이며, 알 수 없는 길이는 모름과 계획이 준 이유를 보인다. 그 글을 짓는 곳은 `hbs_plan::words` 하나이고(`hbs_plan.md` 「계획의 낱말」, 꾸러미 FU3-KIT K1), 이 크레이트는 그 모듈을 `plan_words`로 다시 내보낸다(`pub use hbs_plan::words as plan_words`): `hbs_plan`에 닿지 않는 실행 보기가 여기로 닿는다. 길이의 이유 낱말은 `모름(장비 동작)` / `Unknown (device action)`, `모름(조건 대기)` / `Unknown (condition wait)`, `모름(슬롯 n)` / `Unknown (slot n)`, 그리고 사람의 줄(`LengthUnknown::Person`, 꾸러미 FX-ASK2)의 `모름(사람의 답)` / `Unknown (person's answer)`이다. 이 크레이트가 따로 짓던 `plan_length_text_in`, `plan_interval_text_in`, `PlanAnchor`, `PLAN_POSITION`, `PLAN_CLOCK`은 지웠다(FU3-KIT). 사람의 줄의 시험은 `hbs_plan`의 `src/words.rs`로 옮겼다(`a_person_line_s_interval_is_the_unknown_of_the_person_s_answer`).

파생 보기는 `DerivedState::label_in`과 공용 서식 선택, `value_text_in`, 계획의 위치·시계 낱말(`plan_words::POSITION`, `plan_words::RELATIVE`)을 함께 쓴다. 문서 열기·저장 오류 원인의 공용 표기는 `document_words`에 있다. 시스템 원문과 남은 임시 파일의 경로·이유를 보존한다.

### 벤치 문서의 설정 (계약 38.3)

RegistryReady는 선택한 드라이버의 기술 파일을 읽은 같은 회차에서 설정·타깃의 스키마를 보존한다. BenchForm은 문서 판과 레지스트리 세대를 보유한다. 해석과 패치 작성은 백그라운드에서 수행하고 패치 적용은 Documents의 판 검사를 지난다. 폼은 파일을 저장하지 않는다.

벤치 드라이버 스키마는 장비·드라이버·팩의 이름과 허용 상태, 기술 파일의 템플릿 지정을 보존한다. 설정 흐름은 저장할 때의 레지스트리에서도 각 드라이버의 팩 허용을 확인한다.

#### FX-WIZ2 · 드라이버가 선언한 채널과 신원 항목 (판정 96의 FX-WIZ 요청 2)

같은 회차에서 레지스트리 스냅샷(`RegistryReady`)은 각 벤치 드라이버의 기술 파일이 선언한 채널과 신원 항목도 싣는다. `hbs_bench`가 읽은 선언을 옮기기만 하고 이름에서 뜻을 짓지 않는다. 벤치 설정 마법사의 끝점·채널과 기대 신원 항목 칸이 이것에서 고른다(`hbs_view_bench.md` 38.2의 FX-WIZ2 절).

```rust
impl RegistryReady {
    pub fn bench_driver_channels(&self, driver: &TypeName) -> Option<Range<u32>>;
    pub fn bench_driver_identity(&self, driver: &TypeName) -> Option<&[Name]>;
}
```

- `bench_driver_channels`: `channels = { first, count }`(`hbs_bench.md` 32.2)의 `first .. first + count`. 채널의 이름은 이 수의 십진수다(설계 14의 `channels = { first = 1, count = 8 }`과 `relay1.3`). 기술 파일이 채널을 선언하지 않았으면 `None`이다(수를 채우지 않는다).
- `bench_driver_identity`: `identify`의 답(`reply`)이 캡처하는 필드 이름, 답의 차례, 한 번씩(같은 이름이 둘이면 한 값이다, 32.3). `identify = "none"`이면 `None`이다.
- 그 id의 벤치 드라이버가 없으면 둘 다 `None`이다. 같은 id의 선언이 둘이면 `bench_drivers()` 차례의 첫 선언의 것이다(쓰기 함수 `BenchSetup::compose`는 그런 벤치를 거부한다).
- 자리: 이 값은 `BenchDriverFields`(`src/bench_document.rs`)의 필드가 아니라 `RegistryReady`의 메서드다. 이 꾸러미의 범위가 `src/registry.rs`와 `src/registry/`뿐이어서다. 차례는 `bench_drivers()`와 같다.
- 손으로 만든 `RegistryReady::new`에는 드라이버가 없으므로 둘 다 `None`이다.
- 시험: `tests/registry/drivers.rs`의 `the_registry_carries_the_channels_and_identity_fields_each_descriptor_declares`(예제 프로젝트의 `acme.relay8`은 채널 `1..9`·신원 질의 없음, 멀티 프로필의 `lab.dmm_scpi`는 `maker, model, serial, firmware`, 답을 `{maker}` 두 번으로 바꾼 사본은 `maker, model, serial`).

## 5단계 · 소스 줄의 중단점

한 문서의 중단점은 TextDocument의 줄 ID에 묶인다. 일치하는 저장 판의 계획과 현재 선택을 얻었을 때 계약 54로 해석한다. 논리 줄과 실제 중단 위치를 모두 보존한다. 파일을 다시 읽은 뒤에는 양쪽에 한 번씩 나타나는 동일한 줄 또는 살아 있는 같은 내용의 줄 ID만 다시 붙인다. 모호하거나 없어진 줄의 중단점은 위치 잃음으로 남는다. 문서 판·계획·선택이 바뀌면 이전 해석을 다음 실행에 보내지 않는다.

실행 설정은 저장된 테스트와 그 import 폐쇄의 경로·다이제스트로 각 문서의 중단점을 같은 실행 계획에 대응시킨다. 가져온 파일의 줄 ID는 동일한 저장 바이트의 물리 행에서 계획이 읽은 줄 ID에 대응한다. 디버그 중 F9는 이 집합 전체를 교체한다. 시작 또는 교체를 엔진이 받기 전의 표식은 기다리는 중이며, 응답은 요청을 소유한 실행에만 적용한다.

### 중단점 목록이 읽는 것 (꾸러미 FX-BRK, 판정 96, FR-GAP-23, FR-UXB-30)

실행·디버그 패널의 중단점 목록(`hbs_view_run.md`의 FX-BRK 절)은 따로 중단점을 두지 않는다. `Documents`가 쥔 모음을 읽고 `Documents`로 바꾼다. 원문 gutter와 목록은 아래의 한 답을 그린다. 이 크레이트의 `lib.rs`를 고치지 않으려고 새 이름은 내보내지 않고, 내보낸 타입의 연관 함수와 메서드로 둔다(`src/breakpoints/list.rs`).

```rust
impl BreakpointRow {
    pub fn shown(doc: &DocumentSnapshot, entries: &Arc<Breakpoints>,
        live: Option<Option<Arc<SourceBreakpoints>>>, analysis: Option<(Arc<DocumentAnalysis>, Arc<RunInputs>)>,
        scope: DebugSelection) -> (Arc<[BreakpointRow]>, Option<BreakpointError>);   // 막는다: 백그라운드에서
}
impl Documents {
    pub fn shown_breakpoints(&self, analysis: Option<&Analysis>, id: DocumentId)
        -> Option<impl FnOnce() -> (Arc<[BreakpointRow]>, Option<BreakpointError>) + Send + 'static + use<>>;
    pub fn breakpoint_documents(&self) -> Vec<DocumentId>;
    pub fn document_file(&self, id: DocumentId) -> Option<Arc<Path>>;
    pub fn clear_breakpoints(&mut self, expected: &[(DocumentId, Arc<Breakpoints>)], cx) -> Result<(), BreakpointError>;
    pub fn file_on_disk(file: &Path) -> Result<bool, IoFailure>;                     // 막는다
    pub fn file_inside(file: &Path, folder: &Path) -> Result<bool, IoFailure>;       // 막는다
}
```

- **`shown`.** 한 문서의 중단점이 지금 화면에서 무엇인지다. 행은 모음의 차례다.
  - 디버그 실행에 든 문서(`live`가 `Some`)는 엔진이 받은 답이고, 엔진이 지금 모음을 아직 받지 않았으면 모든 행이 `Pending`(`중단점 확인 대기`)이다.
  - 그 밖에는 분석의 저장 입력과 문서의 디버그 선택으로 푼 답(`resolve_source_breakpoints`)이다. 풀 수 없으면 모든 행이 `Pending`이고 그 오류가 둘째 값이다.
  - 줄이 지금 글에 없는 `Set`과 `Lost`는 줄 없는 `Lost`다.
- **`shown_breakpoints`.** 그 답의 재료(글, 모음, 실행의 몫, 디버그 선택, 분석과 저장 입력)를 포그라운드에서 잡고, 답을 짓는 일을 돌려준다. gutter(`hbs_view_source`)와 목록이 이것을 부른다. 그래서 둘은 같은 상태다.
- **`breakpoint_documents`.** 중단점이 하나라도 있는 열린 문서, 연 차례다.
- **`document_file`.** 문서의 정규 경로(3.2)다. 연 뒤에 지워진 파일은 그때의 경로이고, 아직 없는 새 문서는 정규 폴더와 파일 이름이다.
- **`clear_breakpoints`.** 사람이 확인한 모두 지우기다. `expected`의 문서마다 지금 모음이 그 모음 그대로일 때(`Arc::ptr_eq`)만 그 문서들의 중단점을 모두 뺀다. 하나라도 바뀌었으면 `Stale`, 닫혔으면 `UnknownDocument`이고 아무것도 바뀌지 않는다. `remove_breakpoint`처럼 뺀 중단점마다 `BreakpointChange`가 하나 뒤따른다. 편집, 되돌리기 걸음, 저장 안 됨은 없다.
- **`file_on_disk`, `file_inside`.** 목록이 지워진 파일과 연 폴더 밖의 파일을 그 사실과 함께 보이려고 쓴다(FX-BRK 판단 3). `file_on_disk`: 파일이 있으면 `Ok(true)`, 시스템이 찾지 못하거나 폴더가 서 있으면 `Ok(false)`, 시스템이 답하지 못하면 그 글의 `Err`다. `file_inside`: 폴더를 정규 경로로 푼 뒤 그 안인지다. 폴더를 풀지 못하면 `Err`다.
- 시험: `tests/run_inputs/fx_brk.rs`.

## 6단계의 설정 10

ST-6의 기존 읽기·저장 경로가 뿌리 키 `language`를 처리한다. 값 `en`과 `ko`만 유효하다. `SettingsSnapshot::language`는 표시 언어를 주며 `values`는 유효하지 않은 원문과 원인을 보존한다. 키가 없는 파일과 잘못된 모양 설정에는 영어를 적용한다. 설정 자체를 고르거나 초기화하는 한 번의 쓰기로 해당 키만 바꾼다.

## 시나리오 작성 (계약 27 확장)

작성 후보와 미리보기는 활성 문서 식별자·판과 정적 분석의 레지스트리·프로젝트 입력·DUT 문맥을 기준으로 한다. 선언한 타입·역할·명령·인자의 정보와 팩의 상태를 함께 사용한다. 쓸 수 없는 선언에는 이유를 보존한다. 블록의 앞·뒤·안은 원문 줄 식별자로 찾는다. 적용 직전 같은 입력인지 확인해 `Documents::edit`와 `EditMerge::NewStep`으로 반영한다. 쓰기·저장·실행은 작성 동작에 없다.

**사람의 줄(꾸러미 FX-ASK2).** 작성 목록의 키워드 행(`hbs_catalog::KEYWORD_ENTRIES`의 차례)에 `ask`와 `operator`가 있다. 칸은 하나이고 따옴표 글이다(`AuthorValue::Typed(ValueType::Text)`): `ask`는 `Question`, `operator`는 `Instruction`이며 뷰가 화면 언어로 이름을 쓴다(`질문`, `지시`). 쓴 줄은 `ask "<글>"`, `operator "<글>"`이고 글 안의 따옴표와 역빗금은 이스케이프한다. 자리는 다른 항목 줄처럼 삽입 규칙(`hbs_script::insertion_rules`)이 정한다(파일의 깊이에는 없다). 넣기 전의 검사는 다른 줄과 같다(창 안, `watch`가 무장된 동안의 사람의 줄은 그 오류로 거절된다). 시험: `tests/derived/fx_ask2.rs`.

**슬롯의 꼴(꾸러미 SLOT-N1, ADR 0067).** 작성 목록의 키워드 행에 `slot`과 `then`이 있다(`KEYWORD_ENTRIES`의 차례, `Keyword`와 빠짐없이 짝지음). `slot`은 칸 하나(`Duration`, 시간 양)이고 `slot <값>`을 쓴다. `then`은 `expect`처럼 선언에서 오는 줄이다: 역할의 사건 읽기마다 `then <역할>.<읽기>` 행(비교와 값, 그리고 `· occurs`)이 서고, 맞는 선언이 없으면 키워드 행 하나가 "맞는 선언 없음"으로 꺼진다. 자리는 삽입 규칙이 정한다: `slot`은 `step`의 첫 자식 자리에서만, `then`은 창이나 슬롯 아래의 `expect`(`for`, `at end` 없음) 아래에서만 받는다(`hbs_script.md` 32.5절).

**세션의 꼴(꾸러미 P3-N1, ADR 0061).** 작성 목록의 키워드 행에 `update`가 있다(`KEYWORD_ENTRIES`의 차례, `Keyword::Update`와 빠짐없이 짝지음). `update`는 선언에서 오는 줄이다: 역할 타입의 세션마다 `start <역할>.<세션>` 행(인자와 `Handle` 칸, 스트림의 행과 같은 꼴)이 서고, `update`에 인자를 선언한 세션마다 `update · <역할>.<세션>` 행(`Handle` 칸, 그 뒤에 `update` 인자의 칸)이 선다. 맞는 선언이 없으면 키워드 행 하나가 "맞는 선언 없음"으로 꺼진다. 삽입 검사는 단계 거부 `not-in-this-stage`를 넣은 줄의 오류로 세지 않는다(SLOT-N1의 전례): 쓰는 것은 되고 문제 목록이 거부를 보인다.

**끝 읽기(꾸러미 SLOT-G, ADR 0067).** 역할의 레벨 읽기마다 끝 읽기 행 `expect <역할>.<읽기> · at end`가 선다(비교와 값, 값 칸 뒤에 ` at end`를 쓴다: `expect main.output == on at end`). 사건 읽기에는 없다(`at-end-needs-level`). 키워드는 `expect`라서 삽입 규칙이 창 안에서도 받지만, 끝 읽기는 `slot` 줄 바로 아래에만 설 수 있으므로(`at-end-needs-slot`) 그 자리(`slot` 줄 안, 그 자식의 앞뒤)가 아니면 행이 `이 위치에 넣을 수 없음`으로 꺼진다. 완성(`hbs_plan::complete`)은 줄 끝의 낱말(`for`, `timeout`, `at end`)을 내지 않는다: `slot`과 `then`의 완성은 SLOT-N1의 것 그대로다. 시험: `tests/derived/slot_g.rs`.

UI 상태 판 1에서 conversation_choices는 선택 멤버다. 생략한 기존 파일은 빈 선택으로 읽는다. claude·codex·copilot의 model·mode에는 사용자가 선택하고 상대가 확인한 선택지 id와 원래 값의 쌍을 둔다. 대화 원문과 인증값은 이 파일에 쓰지 않는다.

### 테스트 파일의 보기·가져오기·내보내기

scenario_file은 Format, convert, RegistrySnapshot과 변환기의 CSV 표 `CsvTable`, `CsvRow`를 다시 내보낸다(`Reason`, `Refusal`도). 표의 두 타입은 꾸러미 FU3-KIT K2가 더했다: `hbs_plan`에 제품 의존이 없는 원문 뷰가 `Format::csv_table`의 값을 이름으로 쓴다. format(path)은 알려진 테스트 형식만 돌려준다. read(path, to, registry)는 제한을 검사하고 원본과 같은 형식이면 바이트를 그대로 읽는다. prepare(from, document, to, registry)는 편집 중인 문서의 현재 바이트에 같은 규칙을 적용한다. 두 함수가 돌려주는 (bytes, converted)의 bool은 변환 여부다. publish(path, to, input)은 형식과 한도를 확인한 뒤 Absent 기준으로 게시한다. FileError::message(Language)는 형식·레지스트리·읽기·텍스트·한도·줄별 변환·쓰기 실패를 설명한다. 경쟁으로 이미 생긴 파일의 바이트도 보존한다.

BenchForm::read와 BenchSetup::compose는 화면 언어를 받는다. 입력과 폼의 검증, 프로필 사슬 오류는 그 언어로 표시한다. saved_bench_files와 RunInputsReason::Input은 다시 표시할 수 있는 LocalizedText를 전달한다. 뒤에 바뀜(꾸러미 FU3-FIX-A): 둘은 이제 값을 준다. `saved_bench_files`의 오류는 `BenchFilesError`, `RunInputsReason::Input`은 `InputProblem`이고, 글은 그 `message_in`과 `message_with_paths`가 짓는다(끝의 「꾸러미 FU3-FIX-A」).

### 화면 언어의 나머지 글 (S7-LANG3, ACC-7.5)

화면에 닿는 이 크레이트의 글은 두 화면 언어로 준다. 한국어만 내던 기본 함수는 화면이 쓰지 않아 지웠다.

- `DerivedState::label()`, `PlanAnchor::label()`, `plan_length_text`, `plan_interval_text`, `plan_skip_text`, `structural_edit_text`, `edit_failure_text`, `value_text`, `document_words::create_failed_cause`, `create_refused_cause`를 지웠다. 언어를 받는 `_in` 짝이 남는다.
- `PLAN_POSITION: StatusWord`(= `StatusWord::Plan`, `ux.md` 3의 선언된 짝)과 `PLAN_CLOCK: Phrase`(`Relative`/`상대`)였다. `plan_interval_text_in`의 영어는 `Plan · Relative · Anchor {기준} · Length {길이}`였다(단계 카드의 `Plan · Relative · Anchor`와 같은 꼴). 꾸러미 FU3-KIT가 이 셋을 지웠다: 같은 값과 글은 `plan_words`(`hbs_plan::words`)의 `POSITION`, `RELATIVE`, `interval`이다.
- `FormAnswer::help_error: Option<Arc<LocalizedText>>`. 원인 낱말: 명령 선언을 찾을 수 없음(Command declaration not found), 스트림 선언을 찾을 수 없음(Stream declaration not found), 팩 명령 선언을 찾을 수 없음(Pack command declaration not found), DUT 절차 이름을 읽지 못함(Could not read the DUT procedure name), 그룹 원문 파일을 읽지 못함(Could not read the group source file), 그룹 이름을 읽지 못함(Could not read the group name), 그룹 정의가 아님(Not a group definition), 그룹 정의가 현재 원문에 없음(The group definition is not in the current source), `그룹 인자 {줄}줄 · {진단}`(`Group argument line {줄} · {진단}`, 진단은 그 언어의 글).
- `AuthorField::range: Option<(Value, Value)>`. 뷰가 화면 언어로 쓴다(`value_text_in`).
- `SetupWrite::states_in(Language) -> [(Arc<Path>, String); 2]`(`states()`를 바꿈). 낱말: 작성 전(Before writing), 파일 확인 중(Checking file), 저장 전(Before save), `저장 중`·`저장됨`(선언된 짝 Saving·Saved), `저장하지 못함 · {원인}`(`Could not save · {원인}`). 원인은 두 언어로 쥔다: 선택한 폴더 안의 파일 이름 필요(A file name in the chosen folder is required), 문서가 닫힘(Document closed), 문서를 만든 뒤 다른 편집이 있음(The document was edited after it was created), 저장할 문서의 판이 달라짐(The revision of the document to save changed), 만들기·저장의 원인(`document_words`의 `_in`).
- `create_welcome_example`의 오류는 `LocalizedText`다: 절대 폴더 경로 필요(An absolute folder path is required). 시스템 오류는 `{경로} · {시스템의 글}`이다(`document_words::io_text_in`, 꾸러미 UXR-L2: 앞에는 한 글 문 `same`과 `String`의 `?`로 표준 라이브러리의 글을 실었다). 운영체제의 오류 코드가 없는 오류는 그 자리가 `시스템의 글 없음` / `No system text`다(판정 J85, 꾸러미 BB3-FIX-TAIL).
- `ProjectError`의 한국어 `Display`를 지웠다(10절 1번: 오류 열거에는 `Display`가 없다).
- 팩 판을 읽지 못한 저장소 형식 오류의 `detail`은 팩이 쓴 값 그대로(`{팩 id}: {판}`)이고 낱말이 없다.
- `layer_reason_text_in`의 `ProfileNotLoaded`, `PackGroups`는 다른 갈래와 같은 짝의 꼴이다.
- 언어를 받아도 파일에 쓰는 바이트는 언어를 따르지 않는다(ADR 0037 A의 5): `BenchSetup::compose`의 두 글과 `BenchForm::edit`의 패치는 두 언어에서 같다. 시험: `hbs_view_bench`의 `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`, 이 크레이트의 `written_default_missing_and_unknown_remain_separate_and_only_one_token_changes`.

### 한국어를 고르던 기본을 지움 (S7-LANG4, ACC-7.5)

- `layer_reason_text(reason)`, `document_words`의 `io_text`, `unknown_text`, `open_error_text`, `save_cause_text`, `step_cause_text`, `BreakpointTarget::reason()`, `BreakpointError`의 한국어 `Display`를 지웠다(모두 한국어를 고르던 기본). 남는 것은 언어를 받는 `_in` 짝과 `BreakpointTarget::reason_in`, `BreakpointError::message_in`이다. 이 문서와 `hbstudio.md`의 표가 적은 글은 한국어 판이다.
- `BreakpointError::unavailable_reason_in(lang)`과 `AuthorIssue::unavailable_reason_in(lang)`은 명령·작성 후보가 꺼진 이유를 준다. 영어 고정 이유는 소문자로 시작하며 파일명과 인용한 원문의 대소문자를 보존한다.
- 다른 크레이트에서 다시 내보내는 `StoreError`(`hbs_machine_store`)도 `Display` 없이 `message_in(Language)`만 준다.

### 작성 화면의 고침 (FX-UI1, 판정 96)

- **안전 항목 잠금**(FR-UXA-2, 설계 10장 "DUT 프로필 쪽"). `Documents::set_safety_locked(bool)`과 `safety_locked()`. 잠긴 동안 종류가 `DutProfile`이나 `Bench`인 문서의 `edit`, `move_lines`, `undo`, `redo`는 `EditFailure::SafetyLocked`, `save`는 `SaveError::SafetyLocked`로 거절하고 아무것도 바꾸지 않는다. 다시 읽기는 거절하지 않는다(디스크의 바이트로 돌아갈 뿐 아무것도 쓰지 않는다). 이 서비스는 벤치를 모른다: 조립이 벤치 상태에서 정한다(`hbstudio.md`의 FX-UI1 절). 글은 `안전 항목 읽기 전용`(`Safety fields are read-only`, `display_words::SAFETY_READ_ONLY`)이다.
- **여는 한도를 넘는 저장**(FR-UXA-33, `ux.md` 4.7). 크기가 `DOCUMENT_MAX_BYTES`를 넘거나 내용이 `LINE_MAX_BYTES`를 넘는 줄이 든 문서의 `save`는 곧바로 `SaveError::TooLarge { bytes, limit }`나 `SaveError::LineTooLong { line, bytes, limit }`(처음으로 넘은 줄)이고 아무것도 쓰지 않는다. 글은 여는 거절과 같다(`한도를 넘음: …`, `줄이 너무 긺: …`). 편집은 막지 않는다: R2의 측정 예(`hbs_view_source`의 `examples/measure`)가 한도 크기의 문서에 글자를 치고, 붙여 넣은 긴 줄도 고칠 수 있게 문서에 남는다.
- **TOML 문서의 거절**(FR-UXA-12)은 27.32의 2: 텍스트 층의 발견 `toml-syntax` 하나다.
- **예제 만들기**(FR-ALL-19, FR-UXA-38). `create_welcome_example`은 예제를 통째로 만들거나 아무것도 남기지 않는다: 파일 하나를 쓰지 못하면 그 호출이 쓴 파일과 만든 폴더를 지우고 첫 원인을 돌려준다. 그래서 원인을 없앤 뒤 같은 부모를 다시 고를 수 있고, 반쯤 만든 폴더가 예제의 이름으로 남지 않는다. 지우기도 실패하면 첫 원인 뒤에 `남은 폴더 {경로}: {원인}`(`Remaining folder {path}: {cause}`)이 붙고 그 폴더는 남는다(폴더는 비었을 때만 지운다).
  - **만든 것만 지움(꾸러미 BB-FG, BB-X-5·BB-X-9).** 만든 파일은 예제를 다 만들 때까지 열어 두고 읽기만 나눈다(`src/made.rs`): 그동안 다른 작성자는 그 파일을 쓰거나, 이름을 바꾸거나, 다른 파일로 바꾸거나, 지울 수 없다. 바이트를 다 쓰지 못한 파일도 만든 파일이다. 되돌리기는 경로로 지우지 않는다: 만든 파일마다 그 파일의 핸들로 곁의 `<이름>.hbs-rollback`으로 옮기고(`hbs_files::rename_handle_no_replace`), 같은 핸들로 삭제를 예약한다. 마지막 핸들이 닫히면 해당 파일이 지워진다. 그래서 다른 작성자가 둔 파일은 지우지 않고, 그 파일이 있어 폴더를 지우지 못하면 `남은 폴더 {경로}: {원인}`으로 알린다. 옮기거나 지우지 못한 만든 파일은 남고, 첫 원인 뒤 폴더 앞에 `남은 파일 {경로}: {원인}`(`Remaining file {path}: {cause}`, 남은 자리)이 붙는다. 새 프로젝트의 쓰기(27.3.2)도 같은 모듈이다.
  - 시험: `src/example.rs`의 `another_writers_file_is_not_removed_and_its_folder_is_named`(만들기 동안 다른 작성자의 바꾸는 이름 바꾸기·지우기·덮어쓰기가 거부되고, 되돌리기 뒤에 그 파일이 바이트 그대로 남고 폴더가 남은 폴더로 알려짐), `a_made_file_that_cannot_be_removed_is_named_with_the_first_cause`(쓰다 실패한 파일을 옮길 이름이 막혀 남으면 경로와 원인, 그다음 남은 폴더, 두 언어).
- **구조 편집의 거절**(FR-UXA-7). `AuthorIssue::originals()`: 거절이 인용한 원문 글, 이유마다 하나(인용이 없으면 빈 글). 대화 상자는 그 글로 거절이 가리키는 칸을 찾는다.
- 시험: `documents`의 잠금과 저장 한도는 `hbstudio`의 `fx_ui1::armed`와 이 크레이트의 `run_inputs::a_test_beyond_the_line_limit_is_not_saved_and_is_no_saved_input`, TOML 거절은 `analysis::text::a_toml_document_the_parser_refuses_is_not_toml`과 `derived::toml`, 예제는 `example`의 `#[cfg(test)]` 다섯 시험이다(`a_failed_write_leaves_nothing_and_the_same_parent_works_again`, `the_example_keeps_its_run_records_out_of_git`, `a_folder_that_cannot_be_removed_is_named_with_the_first_cause`, `another_writers_file_is_not_removed_and_its_folder_is_named`, `a_made_file_that_cannot_be_removed_is_named_with_the_first_cause`. 꾸러미 AIC-C가 BB-FG 별도 검토 F1대로 수를 고쳤다).

## 꾸러미 FX-UI1b (물결 2)

판정 96과 99의 작성 화면 지적 가운데 작업공간이 맡은 것이다. 시험은 `tests/derived/mod.rs`, `tests/derived/layers.rs`, `tests/analysis/complete.rs`, `src/example.rs`의 단위 시험이다.

- **대문자 확장자**(FR-UXA-48). 파일 종류는 `hbs_files`의 정확한 대소문자 규칙 그대로다(이 꾸러미는 `hbs_files`를 고치지 않는다). `scenario_file::format_of(path)`는 테스트 형식을 묻고, `letter_case_suffix(path)`는 소문자로 쓰면 테스트 형식인 확장자(`.CSV`, `.HBT`)를 준다. 읽기와 가져오기의 거절은 `FileError::LetterCase { found }`: `테스트 파일이 아님: 소문자 .hbt나 .csv가 아닌 확장자 {found}`(`Not a test file: the extension {found} is not lowercase .hbt or .csv`)이다.
- **문서 정리**(FR-GAP-11). `standard_form(text) -> Result<String, FormatRefusal>`은 `hbs fmt`와 같은 표준형이다(`hbs_script`의 것을 그대로 부른다). `FormatRefusal`을 다시 내보낸다.
  - 바로잡음: 시그니처는 `standard_form(text: &hbs_text::TextDocument) -> Result<Vec<hbs_text::Patch>, FormatRefusal>`이다. 답은 `text`를 표준형(설계 6.3)으로 바꾸는 패치들이다(`text`의 파싱 위에 `hbs_script::format`을 그대로 부른다). 문법이나 구조 오류가 있는 문서는 통째로 거절한다. 편집기의 `문서 정리`가 그 패치들을 한 걸음으로 적용한다. 막는 일이라 부르는 쪽이 배경 실행기에서 부른다(`src/lib.rs`의 문서 주석). 이 함수를 넣은 병합(main `9d7558b`)부터 코드가 그렇다.
- **완성의 거절과 문맥**(FR-UXA-28, GEN-X-06). `ReachError`와 `reach_error_text_in(error, language)`(`명령 파일 두 개가 선언한 이름: {이름}`)을 내보낸다. `CompletionList.context`는 목록을 만든 문맥의 세대(`Now::context`)다. 소비자는 다른 세대의 목록을 버리고, 보인 목록도 문맥이 바뀌면 고르지 않는다.
- **완성 항목의 팩**(FR-UXA-29). 멤버, 인자, 열거 낱말은 그 이름을 선언한 타입들의 팩이다: 선언한 타입들의 팩이 모두 같으면 그 팩, 다르거나 선언한 타입이 없으면 `NotNamed`다. `true`와 `false`는 `NoPack`이다. 계약 25가 후보의 타입을 주지 않아 이름으로 묻는다.
- **검사한 프로필**(GEN-R-7). `DocumentAnalysis.profile`은 벤치 층이 돈 문맥의 DUT 프로필 경로다(돌지 않았으면 `None`). 문제 패널이 층 요약에 그 이름을 보인다. `CompletionList.profile`은 `$dut.` 값과 `dut.` 절차가 온 문맥의 프로필이다. 원문 뷰가 그 항목 옆에 이름을 보인다. 목록 프로필(`duts`)의 절차를 읽는 몫은 FX-GEN이다(판단 D-19). (작업공간의 몫은 꾸러미 FX-GEN-W가 했다: 27.40.1.)
- **구조 편집의 팩 그룹**(GEN-X-07). 허용되지 않은 팩의 선언형 그룹(`call {팩}.{그룹}`)은 원문으로 쓸 수 있는 것처럼 고를 수 있고, `AuthorChoice.note`에 팩의 상태(`허용 안 됨 · {팩}`)를 단다. 코드 명령은 전처럼 `disabled`다.
- **미리 보기의 자리**(FR-UXA-55). 구조 편집의 미리 보기는 바뀌는 자리를 `[{줄}:{칸}]`(범위면 `[{줄}:{칸}–{줄}:{칸}]`)로 보인다. 칸은 문제 패널과 같은 셈이다.
- **층 이유의 원인**(FR-UXA-44). `layer_reason_with_cause_in(reason, language)`은 `layer_reason_text_in`의 글에 `DutProfileNotLoaded`와 `ProfileNotLoaded`의 원인을 ` · ` 뒤에 붙인다. 한 문서의 층을 보이는 뷰(원문 뷰의 띠와 완성의 거절, 문제 패널)가 이것을 쓰고, 짧은 글이 맞는 자리(명령 패널, 다이어그램, 실행 패널의 상태 줄)는 `layer_reason_text_in` 그대로다. 원인은 이렇다: 사슬의 오류와 절차 파일의 오류는 그 오류의 글(파일 경로와 운영체제 원문. 뒤에 바뀜, 꾸러미 FU-LIM, main `2461e1b`: 넘은 입력 한도는 운영체제 원문이 아니라 그 언어의 한도 글이다), UTF-8이 아닌 절차 파일은 `{경로}: {n}바이트에서 올바르지 않은 UTF-8`, 오류 발견은 첫 오류의 `{파일 이름}:{줄}: {메시지}`와 더 있으면 ` 외 {수}건`이다. `ProjectFile`은 원인을 싣지 않는 값이라 그대로다(보고서의 요청). (꾸러미 FX-GEN-W가 고쳤다: `ProjectFile`이 원인을 싣고 같은 꼴로 붙는다. `ProfileNotLoaded`는 지웠다. 27.40.1의 3, 5.)
- **설정 항목 보기의 이유**(FR-UXA-18). `document_words::form_reasons_in(language, writable, doc) -> [Option<&str>; 3]`은 [되돌리기], [다시 하기], [저장]이 쓸 수 없는 이유다: `문서가 닫힘`, `안전 항목 읽기 전용`, `되돌릴 편집 없음`, `다시 할 편집 없음`, 저장 중의 낱말, `저장할 변경 없음`.
- **예제의 `.gitignore`**(FR-FNB-26). 예제 만들기는 다섯 파일을 쓴다. 다섯째는 `.gitignore`이고 그 글은 `.hbstudio/runs/` 한 줄이다. 꾸러미 LB-N(ADR 0057) 뒤로 둘째 줄 `*.bench.local.toml`이 있다(새 프로젝트와 같은 바이트).

## AI 조작의 승인: 설정 11 (계약 59, ADR 0045)

`quality-rules.md` 2장의 11 "AI 조작을 승인 없이 진행". 이 크레이트의 몫은 설정의 읽기와 쓰기(27.7, 27.20)에 키 하나를 더하는 것이다. 꾸러미 AIC-S가 본문을 썼다(표면의 바뀜은 27.2의 블록에 적었다).

- **키와 값.** `SettingKey::AgentOperationsWithoutApproval`(`index` 9), 파일의 키 `agent_operations_without_approval`, `quality-rules.md`의 번호 11. 설정 12를 포함해 `SETTING_KEYS`와 스냅샷의 배열(`values`, `stored`, `paths`)은 열한 칸이다. 값은 `SettingValue::Flag(bool)`이고 TOML의 참·거짓만 받는다(27.7의 7의 표). 글 `"true"`, 정수, 표, 배열은 `Invalid`(원문과 `WrongType`, 글 `값의 종류가 맞지 않음`)다. `is_path`는 거짓이고 `paths`는 `NotAPathKey`다.
- **비었을 때와 잘못된 값.** 없으면 `Unset`이고 뜻은 꺼짐이다. `Invalid`도 꺼짐으로 친다(그 원문과 이유는 지금의 잘못된 값처럼 설정 창과 상태 표시줄에 보인다). 설정 파일 오류(`Broken`, `Unreadable`, `TooLarge`, `NoFolder`)와 첫 읽기 전(`NotRead`)에는 값이 `Unknown`이고 꺼짐으로 친다. 켜짐으로 짐작하지 않는다. 쓰는 쪽은 그 뜻을 한 함수로 받는다: `SettingsSnapshot::agent_operations_without_approval() -> bool`은 스냅샷의 값이 `Set(Flag(true))`일 때만 참이다.
- **보인 값을 따른다.** 그 함수는 스냅샷이 보이는 값을 읽는다: `set`을 부른 때부터 사용자가 고른 값(27.20의 2)이고, 그 쓰기가 끝나지 않았거나 저장되지 못했어도(`Writing`, `No(..)`) 같다. 모양 설정을 그 값으로 그리는 것과 같은 읽기다(ST-6 "바꾸면 바로 반영"). 저장되지 못한 것은 `stored`가 말한다.
- **쓰기.** 설정 창의 토글이 `true`나 `false`를 쓴다(27.20의 건드린 바이트만 규칙 그대로, 토큰은 `TomlScalar::Bool`). `기본값으로`는 키의 줄을 지운다. 설정 11에 `Flag` 밖의 값, 다른 키에 `Flag`는 `WrongKind`다.
- **조립.** 스냅샷이 바뀔 때마다 그 값을 `hbs_assist::Assist::set_operations_without_approval`에 준다(`hbstudio.md`의 「AI 조작의 조립」, 꾸러미 AIC-P).
- **바꿈은 사람만.** 설정 11과 에이전트 경로(설정 2~5, 9)를 바꾸는 AI 조작은 없다. AI의 `set_setting`은 모양 설정 넷(6, 7, 8, 10)만 받는다(계약 59의 3.2절, ADR 0045 B의 10). 그 입력 타입과 검사는 `hbs_view_settings`의 `AppearanceSetting`, `appearance_change`다(`hbs_view_settings.md`의 「설정 11」).
- **fixture.** `SETTINGS_ALL_KEYS`가 `agent_operations_without_approval = true`와 `button_depth = "bevel"`을 담는다(키 열한 개 모두). `set_cases()`에 설정 11의 쓰기 다섯이 더해졌다(스물일곱): 주석과 모르는 키 옆에서 `false`를 `true`로, CRLF 파일에서 `false`로 끔, 글 `"true"` 위에 `true`, 마지막 줄 뒤에 넣기, 지우기.
- 시험: `tests/settings/approval.rs`(참만 켜짐, `false`·키 없음·글·정수·표·배열의 꺼짐과 원문, 깨진·잠긴·너무 큰 파일과 읽기 전과 폴더 없음의 꺼짐, 쓰기를 따르는 뜻), `tests/surface/contract27/settings.rs`(`SETTING_KEYS`의 사본, `quality-rules.md` 2의 번호 행 1~12와 AI 조작 승인·단추 입체감의 칸, 파일의 키의 표와 `ux.md` 11의 키), `tests/settings_write/refusals.rs`(`Flag`의 `WrongKind`), `tests/settings_write/cases.rs`·`tests/fixture/contract27a2.rs`(쓰기 사례와 그 모형), `tests/fixture/contract27.rs`(읽기의 모형).

### AI 조작이 읽는 것 (계약 59의 4.4절)

조립이 AI 조작의 경로 규칙에 지금의 표면을 읽는다. 표면에 더한 것은 셋이다(계약 변경 꾸러미 AIC-F와 그 수정 회차 1).

- **프로필 사슬.** `pub use hbs_files::{ProfileChain, read_profile_chain, read_profile_chain_in}`: 엔진과 실행 설정이 읽는 그 사슬 읽기를 다시 내보낸다. AI 조작 `list_profiles`의 `extends`가 그 부모의 이름이다(G2). 뒤에 바뀜(꾸러미 FU-LIM, main `2461e1b`): `read_profile_chain_in`은 언어가 답을 바꾸지 않는 `read_profile_chain`이다. 넘은 한도가 값(`InputError::Limit`)이고 글은 `message_in(lang)`이 짓는다. 조립이 그것을 부르는 동안 남는다. 뒤에 바뀜(꾸러미 FU3-UI): 다시 내보내기는 `pub use hbs_files::{HeldPath, ProfileChain, read_profile_chain}`이다. `read_profile_chain_in`은 `hbs_files`에서 없어졌고, 그것을 부르던 조립의 시험은 `read_profile_chain`을 부른다.
- **저장된 벤치 장비.** `saved_bench_devices(bench: &Path, shown: &Path) -> Result<Vec<(Name, TypeName)>, LocalizedText>`: 저장된 벤치 파일을 벤치 패널의 검사처럼 읽고(`saved_bench_files`의 한도) 분석처럼 풀어(`hbs_bench::decode_bench`) 장비의 이름과 드라이버 id를 파일의 차례로 준다. 주소, 단위, 신원, 설정은 주지 않는다. 읽기의 글은 파일을 `shown`으로 말한다(조립이 프로젝트 경로를 준다. 꾸러미 BB2-FIX-FN). AI 조작 `list_benches`의 `devices`다(G3). 시험은 조립의 `aic_f::pickers`.

- **테스트의 줄.** `ProjectSnapshot::test_line(&self, entry: u32, test: usize) -> Option<NonZeroU32>`: 색인의 `FileIndex::Tests`의 `test`번째 테스트의 `test` 줄의 1부터 센 줄(색인이 읽은 저장된 바이트의 것)이다. 색인이 그 테스트를 지니지 않으면 `None`이다. 색인이 이미 파싱한 줄을 지닐 뿐이고(내부의 `Indexed`), `TestEntry`와 `FileIndex`는 그대로다. 탐색의 테스트 행이 가리키는 줄이고, AI 조작 `list_tests`의 `line`이다(`hbs_control_mcp.md` 3.1절). 시험: `tests/index/files.rs`의 `each_test_of_the_index_has_its_line`, `tests/index/rebuild.rs`의 `a_saved_test_file_is_indexed_again`(저장 뒤 다시 읽은 줄).

- **최근 폴더.** AI의 `open_folder`는 UI 상태의 최근 폴더(27.8, `RECENT_FOLDERS_MAX`)에 있는 폴더만 받는다. 목록에 드는 규칙은 지금 그대로다: 앱이 연 폴더(`hbstudio.md`의 「최근 폴더는 `open_folder`가 성공할 때마다 맨 앞」).
- **예제.** AI의 `open_example`은 `create_welcome_example`을 그대로 부른다: 준 부모 아래 새 폴더에 제품의 바이트를 쓰고, 있는 폴더에는 쓰지 않는다.
- **새 파일.** AI의 `import_test`가 제안한 새 파일을 사람이 검토에서 수락하면, 조립이 지금의 새 파일 쓰기(`new_test`와 같은 덮지 않는 쓰기)로 쓴다.

## 공개 표면의 나머지

앞 절들이 적지 않은 `pub` 항목이다(기준 main `72ad54d`). 시그니처는 코드 그대로이고, 뜻은 그 코드의 문서 주석과 본문에서 왔다. 다른 크레이트의 계약에 이미 적힌 것은 마지막 소절이 그 절로 잇는다.

### 디버그 실행의 몫 (Documents)

디버그 실행의 중단점 답과 실행 중 위치를 문서 서비스가 쥔다. 실행 설정(`hbs_view_run`의 `src/launch.rs`, `src/settings.rs`)이 놓고, 원문 gutter(`hbs_view_source`)와 중단점 목록(위 「[중단점 목록이 읽는 것](#중단점-목록이-읽는-것-꾸러미-fx-brk-판정-96-fr-gap-23-fr-uxb-30)」의 `BreakpointRow::shown`)이 읽는다.

```rust
impl Documents {
    pub fn set_live_breakpoints(&mut self, accepted: Option<Arc<RunBreakpoints>>, cx: &mut Context<Self>);
    pub fn live_breakpoints(&self, id: DocumentId) -> Option<Option<Arc<SourceBreakpoints>>>;
    pub fn set_live_step(&mut self, step: Option<&hbs_schema::StepRef>, cx: &mut Context<Self>);
    pub fn live_step(&self) -> Option<Arc<hbs_schema::StepRef>>;
    pub fn debug_scope(&self, id: DocumentId) -> Option<&hbs_plan::Selection>;
    pub fn select_debug_scope(&mut self, id: DocumentId, scope: hbs_plan::Selection, cx: &mut Context<Self>);
}
```

- `set_live_breakpoints`: 디버그 실행의 중단점(`RunBreakpoints`)을 둔다. `None`은 디버그 실행이 없다는 것이다. 부를 때마다 `LiveLineChanged`를 낸다. 실행 설정은 시작을 엔진이 받기 전에는 답(`sources`)이 빈 값을, 엔진이 받은 뒤와 교체의 답 뒤에는 엔진이 받은 값을, 실행이 끝나면 `None`을 준다.
- `live_breakpoints(id)`: 바깥 `None`은 그 문서가 디버그 실행 밖이라는 것이다(디버그 실행이 없거나 그 문서가 실행의 기준 `BreakpointBasis`에 들지 않는다). 안쪽 `None`은 그 문서의 지금 중단점이나 원문의 판을 엔진이 아직 받지 않았다는 것이다. 실행의 답이 그 문서의 지금 판의 것이고, 문서가 저장 안 됨이 아니고, 지금 중단점 모음과 같은 `Arc`일 때만 `Some(답)`이다.
- `set_live_step`, `live_step`: 엔진의 실행 중 위치(`StepRef`)다. 값이 바뀔 때만 `LiveLineChanged`를 낸다. 실행 설정이 실행 모델의 디버그 위치를 주고, 끝난 실행은 `None`이다. 위치를 이 문서의 줄로 바꾸는 것은 `live_source_row`다(아래 「다른 계약에 적힌 것」).
- `debug_scope`, `select_debug_scope`: 문서마다의 디버그 선택(`hbs_plan::Selection`, 다시 내보낸 이름 `DebugSelection`)이다. 값이 바뀔 때만 `BreakpointChange`를 낸다. 실행 설정이 고른 범위(파일 전체, 테스트 하나, 태그 하나)를 그 테스트 문서에 준다.

### 구조 편집의 원문

```rust
impl Analysis {
    pub fn author_source(&self, id: DocumentId) -> Result<AuthorSource, AnalysisError>;
}
#[derive(Clone)] pub struct AuthorSource { pub key: AnalysisKey, /* 비공개 */ }
#[derive(Clone, Copy, Debug)] pub enum AuthorOp {
    Insert(hbs_script::WritePlace), Duplicate(LineId), Remove(LineId), Move { line: LineId, up: bool } }
impl AuthorSource {
    pub fn duplicate_fields(&self, line: LineId) -> Option<AuthorChoice>;
    pub fn units(&self) -> &hbs_schema::UnitTable;
    pub fn choices(&self, place: hbs_script::WritePlace) -> Result<Vec<AuthorChoice>, AuthorIssue>;
    pub fn preview(&self, plan: &hbs_script::EditPlan) -> Result<LocalizedText, AuthorIssue>;   // UXR-L2: 두 언어(잘린 발췌의 `(+{n}바이트)` / `(+{n} bytes)`). 전에는 String과 `(+{n} B)`
    pub fn prepare(&self, op: AuthorOp, choice: Option<&AuthorChoice>, values: &[String])
        -> Result<hbs_script::EditPlan, AuthorIssue>;
}
```

- `author_source(id)`: 그 테스트 문서의 지금 분석이 쓴 작성 입력을, 그 분석의 키(`key`)와 함께 준다(「시나리오 작성」의 기준). 열린 문서가 아니면 `UnknownDocument`, 테스트 파일이 아니면 `Unavailable(LayerReason::NotThisKind)`, 발행한 분석이 지금 원하는 키의 것이 아니거나 분석이 돌거나 기다리면 `AnalysisPending`이다.
- `AuthorSource`의 함수는 모두 그 판의 글 위에서 답한다. `choices(place)`는 그 자리에 넣을 수 있는 선언이다(넣을 수 없는 것은 `disabled`에 이유). `duplicate_fields(line)`은 복제할 그룹이나 테스트의 새 이름 칸이다(그 정의에 `id` 줄이 있으면 `id` 칸도). 그룹이나 테스트가 아니면 `None`이다. `prepare`는 `AuthorOp`의 편집 계획을 짓고, `preview`는 그 계획의 바뀌는 자리와 앞뒤 발췌다(위 FX-UI1b의 「미리 보기의 자리」). `units()`는 그 판의 단위 표다.
- `AuthorOp`: 자리(`WritePlace`)에 넣기, 블록 복제(그룹과 테스트는 새 이름과 `id`로), 블록 지우기, 형제 사이에서 위나 아래로 옮기기(`hbs_script::move_sibling`)다.
- 부르는 곳: `hbs_view_command`의 `src/author.rs`(구조 편집 대화 상자), `hbstudio`의 `src/assembly_author.rs`. 시험: `tests/derived/mod.rs`, `tests/derived/fx_ask2.rs`, `tests/derived/fx_gen_w2.rs`.

### 풀리지 않은 계획 줄

`pub fn unresolved_plan_lines(analysis: &DocumentAnalysis, text: &TextDocument) -> Vec<LineId>`: 정적 계획이 원문의 식을 묶지 못한 줄이다. 파일 차례이고 한 줄은 한 번이다. 심각도가 `Unresolved`인 발견의 시작 줄이고, 벤치 층(`CheckLayer::Bench`)이 `Unavailable`이면 `$dut.`로 시작하는 참조 토큰의 줄도 든다. 이 줄은 해석기가 참조로 분류한 토큰만 본다: 글 리터럴, 주석, 제목은 그런 줄을 만들지 않는다. 부르는 곳: `hbs_view_steps`의 `src/rows.rs`, `hbs_view_diagram`의 `src/layout.rs`.

### 벤치 설정의 두 파일 쓰기

벤치 설정 마법사(`hbs_view_bench`의 `src/setup.rs`)가 확인한 설정의 두 새 문서(DUT 프로필과 벤치 파일)를 `Documents`로 만들고 저장한다. 4단계에 더했다(main `a216431`). 뒤에 바뀜(꾸러미 UXR-W3H): 쓰는 것은 편집안(`SetupPlan`)의 파일들이고 고치는 파일도 있다. 아래 글은 그 앞의 것이고 지금은 끝의 「꾸러미 UXR-W3H」다.

```rust
pub struct SetupWrite { /* 비공개 */ }                      // gpui 엔티티, EventEmitter<SetupWriteEvent>
pub enum SetupWriteEvent { Changed, Saved { dut: PathBuf, bench: PathBuf } }
impl SetupWrite {
    pub fn new(documents: Entity<Documents>, folder: &Path, texts: SetupTexts, cx: &mut Context<Self>) -> Self;
    pub fn begin(&mut self, cx: &mut Context<Self>);
    pub fn can_retry(&self) -> bool;
    pub fn states_in(&self, lang: Language) -> [(Arc<Path>, String); 2];
}
```

- `new`: 두 파일은 `folder`에 `SetupTexts`의 `dut_file`, `bench_file`을 붙인 경로이고 글은 `dut`, `bench`다(`BenchSetup::compose`의 값). 문서 서비스의 사건을 구독한다.
- `begin`: 폴더가 절대 경로가 아니거나 파일이 그 폴더 바로 안이 아니면 두 파일 모두 실패다(`선택한 폴더 안의 파일 이름 필요`). 그 밖에는 아직 문서가 없는 파일마다 `Documents::create`를 부른다. 두 파일의 문서가 모두 생긴 뒤에만 쓴다: 같은 전경 갱신에서 둘을 먼저 대어 보고(만든 뒤 다른 편집이 있으면 `문서를 만든 뒤 다른 편집이 있음`, 저장할 판이 달라졌으면 `저장할 문서의 판이 달라짐`), 그다음 글을 한 편집 걸음으로 넣고(`EditMerge::NewStep`) 저장한다. 실패가 하나라도 있으면 그 뒤로 가지 않는다. 이미 시작했고 다시 할 수 없으면 아무것도 하지 않는다.
- `can_retry`: 실패한 파일이 있고 만들기나 저장이 도는 파일이 없을 때 참이다. 다시 `begin`하면 실패한 파일만 다시 한다: 저장이 실패한 문서는 다시 저장하고, 저장된 파일은 그 결과를 지닌다.
- 사건: 바뀔 때마다 `Changed`를 내고 `cx.notify()`를 부른다(27.9의 「뒤에 바뀜」). 두 파일이 모두 저장되면 `Saved { dut, bench }`를 낸다. 글을 넣기 전에 만든 문서가 닫히면 그 파일은 `문서가 닫힘`으로 실패한다.
- `states_in`의 낱말은 위 「화면 언어의 나머지 글」이다. 시험: `hbs_view_bench`의 `tests/setup/mod.rs`(`an_existing_bench_prevents_both_setup_writes_and_preserves_its_bytes`, `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`).

### 팩의 폴더

`Registries::pack_folder(&self, pack: &hbs_catalog::PackEntry, place: hbs_catalog::PackPlace) -> Option<PathBuf>`: 레지스트리가 그 팩을 그 자리에서 읽었을 때(`pack.places`에 그 자리가 있을 때) 그 팩의 폴더다. 제품 자리는 `PackPlaceInputs::product` 아래 `<id>`, 사용자 자리는 `with_user`가 준 자리 아래 `<id>\<판>`, 프로젝트 자리는 프로젝트 파일을 읽었을 때 `hbs_files::project_pack_place`(프로젝트 파일의 폴더) 아래 `<id>`다. 그 밖에는 `None`이다. 경로를 짓기만 하고 폴더를 훑지 않는다. 부르는 곳: 팩 관리자(`hbs_view_packs`의 `src/lib.rs`)가 목록에서 고른 팩의 폴더를 폴더 칸에 넣는다.

### 검토의 거부 글

```rust
pub struct ReviewIssue { pub label: hbs_schema::language::Phrase, pub raw: String }
impl ReviewContext {
    pub fn roots(&self) -> Result<ReviewRoots, ReviewIssue>;   // ReviewRoots = Vec<(Arc<Path>, Arc<TextDocument>)>. 그 별칭은 비공개 모듈에 있어 크레이트 밖에 이름이 없다
    pub fn check_review_data(&self, path: &Path, base: &TextDocument, text: &TextDocument)
        -> Result<Vec<hbs_schema::language::LocalizedText>, ReviewIssue>;
}
```

- `ReviewIssue`: 제품의 설명(`label`, 두 언어의 짝)과 그 원래 자리나 원문 값(`raw`, 없으면 빈 글)이다. 짓는 것은 이 크레이트뿐이다(생성자가 비공개다).
- `roots`: 검토가 계획을 견줄 테스트 뿌리다. 열린 테스트 문서는 편집기의 글이고, 프로젝트 스냅샷의 테스트 파일 가운데 열리지 않은 것은 디스크의 바이트(테스트 입력의 한도)다. 경로마다 한 번이다. 연 폴더가 없으면 열린 문서뿐이다. 거부는 훑기가 끝나지 않은 스냅샷(`프로젝트 탐색이 불완전함`), 훑는 중이거나 실패한 프로젝트(`프로젝트 탐색을 쓸 수 없음`), 읽지 못한 파일, UTF-8이 아닌 파일이다. 문서 주석대로 파일의 내용은 이 길로 대화의 스냅샷에 들지 않는다.
- `check_review_data`: 테스트가 아닌 문서(TOML)에서 바뀐 글이 새로 낸 진단의 글이다. 새 글의 오류와 미확정 진단 가운데, 바뀌지 않은 자리에서 기준 글(`base`)에 같은 진단(범위, 종류, 심각도, 메시지)이 있던 것을 뺀다. 테스트 파일은 빈 목록이다. 거부는 TOML이 아닌 글(`TOML 문법 오류`, `잘못된 UTF-8 바이트 위치`), 모르는 원문 형식, 줄 비교의 한도를 넘음(`쓸 수 없음(비교 한도를 넘음)`)이다.
- 조립(`hbstudio`의 `src/assembly_assist_review.rs`)이 두 거부를 검토의 거부 `hbs_assist`의 `ReviewRefusal::Explained`로 옮긴다.

### 다른 계약에 적힌 것

| 항목 | 표면(코드 그대로) | 적힌 곳 |
|---|---|---|
| `NavLineEvent`, `Navigator::request_line`, `Navigator::answer_line` | `Navigator`가 `NavLineEvent`(`Requested { number, path, recorded, line }`, `Answered { number, result }`)를 낸다. `request_line(&mut self, path: Arc<Path>, recorded: Arc<TextDocument>, line: u32, cx) -> NavRequestId`는 `Requested`를, `answer_line(&mut self, number: NavRequestId, result: Result<(DocumentId, LineId), LocalizedText>, cx)`는 `Answered`를 낸다. 실패의 이유는 두 언어의 짝이고, 요청한 뷰가 그 순간의 화면 언어로 그린다(UXR-L2, 검토 I9). `line`은 기록한 문서의 1부터 센 물리 줄이다 | 조립의 답: [hbstudio.md 「기록에서 원문 줄로 이동」](hbstudio.md#기록에서-원문-줄로-이동-판정-62). 부르는 뷰: [hbs_view_results.md 「기록에서 줄로」](hbs_view_results.md#기록에서-줄로), [hbs_view_problems.md 1.1절](hbs_view_problems.md#11-프로젝트-검사의-범위-꾸러미-fx-prj-판정-96-물결-3-fr-uxa-45-fr-gap-19). `answer_line`은 그 이름으로는 어느 계약에도 없고, 조립의 `src/assembly_nav_line.rs`가 부른다 |
| `ReviewContext`, `Analysis::review_context` | `review_context(&self, cx: &gpui::App) -> Result<ReviewContext, LayerReason>`: 레지스트리가 준비되지 않았으면 `RegistryLoading`, 프로젝트 파일에 결함이 있으면 `ProjectFile`이다. `ReviewContext`(`Clone`)는 그때의 레지스트리, 문맥, 프로젝트, 열린 문서의 스냅샷을 쥐고 `is_current`, `knowledge`, `with_edit`, `compare`, `compare_inputs`, `roots`, `check_review_data`를 준다 | [hbstudio.md 「AI 조작의 조립」](hbstudio.md#ai-조작의-조립-계약-59-adr-0045)의 「새 파일 제안의 낡음」, 위 「검토의 거부 글」 |
| `energize_channels` | `pub use hbs_machine_store::read::{ChannelKey, StoreError, StoreRoot, energize_channels}` | [hbs_machine_store.md 8절](hbs_machine_store.md#8-통전-의도와-지움), [hbstudio.md 「안전 상태로와 남은 통전의 알림」](hbstudio.md#안전-상태로와-남은-통전의-알림-허가의-테스트-묶음-꾸러미-fx-ui2-판정-96-fx-ui2-요청-2) |
| `Documents::toggle_breakpoint` | `toggle_breakpoint(&mut self, id: DocumentId, base: Revision, row: usize, cx) -> Result<(), BreakpointError>`: `row`는 `base` 판의 0부터 센 물리 줄이다. 그 줄의 중단점이 있으면 빼고 없으면 둔다. 테스트 파일이 아니면 `NotTest`, 판이 다르면 `Stale`, 줄이 없으면 `NoLine`, 더할 때 그 문서에 이미 4096개가 있으면 `Limit`이다. 바꾸면 `BreakpointChange`를 낸다. 편집, 되돌리기 걸음, 저장 안 됨은 없다 | [hbstudio.md 「AI 조작의 조립」](hbstudio.md#ai-조작의-조립-계약-59-adr-0045)(`set_breakpoint`) |
| `LiveLineChanged` | `pub struct LiveLineChanged;` `Documents`가 낸다(위 「디버그 실행의 몫」) | [hbstudio.md 49.11.3](hbstudio.md#49113-꾸러미-fx-brk-중단점-목록-판정-96-fr-gap-23-fr-uxb-30) |
| `live_source_row` | `live_source_row(doc: &DocumentSnapshot, step: &StepRef) -> Option<usize>`: 문서가 저장 안 됨이 아니고, 그 줄이 있고, 문서의 바이트 다이제스트가 위치의 입력(`step.input`)과 같을 때만 0부터 센 물리 줄(`step.line - 1`)이다 | [hbstudio.md 「계획 재생」](hbstudio.md#계획-재생-꾸러미-fx-replay-판정-96-물결-3-fr-gap-4-fr-uxb-2-fr-all-09) |
| `DutDocumentReader` | `DutDocumentReader`(`Default`)의 `resolve(&mut self, path: &Path, bytes: &[u8], units: &UnitTable, lang: Language) -> Result<(Tree, DutProfile), String>`: 고치는 잎을 지금 저장된 부모들 위에서 푼다(엔진과 같은 사슬 길이, 파일 이름, 고리의 규칙). 장비에 닿지 않는다 | [hbs_view_run.md 「FX-START」](hbs_view_run.md#fx-start--테스트-파일-여러-프로필-이미지-실제-속도-판정-96-물결-3-fr-uxb-25-fr-gap-10-2-fr-gap-14-fr-fnb-27-판단-d-28의-화면-몫) |

## 꾸러미 FU-LANG: 프로젝트 파일의 입력 한도

- **결함.** `registry.rs`의 `project_bytes`가 넘은 한도(`hbs_files::InputLimitExceeded`)를 그 영어 `Display`로 글로 바꿔 `ProjectFileProblem::Input(InputError::Read { detail })`에 넣었다(꾸러미 S3-GW2). 그 글은 `InputError::message_in`에서 `{경로} · 운영체제 원문: {detail}`이 되었다. 그래서 한국어 창에 영어 글이 나왔고, 운영체제의 글이 아닌 것을 "운영체제 원문"이라 불렀다. 닿는 화면은 문제 패널의 층 줄, 원문 보기의 띠와 알림, AI 조작 `get_diagnostics`의 층 줄이다. 모두 `layer_reason_with_cause_in`을 쓴다.
- **표면.** `ProjectFileProblem::Input(InputError)`을 `ProjectFileProblem::Limit(InputLimitExceeded)`로 바꿨다. 그 갈래를 짓는 곳은 `project_bytes`의 한도 검사 둘(메타데이터의 크기, 읽은 바이트의 `check_input_limits`)뿐이었다. 쓰는 쪽이 그 값을 이름 짓도록 `hbs_files::InputLimitExceeded`를 다시 내보낸다(뷰는 `hbs_files`에 의존하지 않는다). 열거는 `#[non_exhaustive]` 그대로다.
- **원인의 글.** `{경로}: {한도의 글}`이다. 한도의 글은 `hbs_files.md` 35절의 짝이다. 예(줄 한도): `프로젝트 파일에 문제가 있음 · C:\…\hbstudio.toml: 쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트` / `Problem with the project file · C:\…\hbstudio.toml: Unavailable (input limit): line 1 is 65537 bytes, limit 65536 bytes`. 문제 패널의 층 줄은 그것을 `레지스트리: 쓸 수 없음(…)` 안에 넣는다.
- **남은 것(이 꾸러미가 고치지 않았다).** DUT 프로필의 사슬(`ProfileProblem::Chain`)과 그 절차 파일(`ProcedureProblem::Input`)은 `hbs_files`의 언어를 받지 않는 한도 있는 읽기(`read_profile_chain`, `read_input_limited`)로 읽는다. 그 읽기는 넘은 한도의 영어 글을 `InputError::Read`의 `detail`에 싣는다(`hbs_files.md` 35절). 그래서 그 두 원인에서는 한도의 글이 지금도 영어이고 `운영체제 원문`이라 불린다. 값으로 지니려면 `InputError`나 `ChainError`에 갈래가 있어야 한다. 그 두 열거는 `hbs_cli`와 `hbs_simhost`가 빠짐없이 `match`하므로 계약 변경의 일이다. 뒤에 바뀜: 계약 변경 꾸러미 FU-LIM이 `InputError::Limit`을 더해 고쳤다(main `2461e1b`, 끝의 「꾸러미 FU-LIM」).
- **시험.**
  - `tests/adopt/mod.rs`의 `project_inputs_report_the_shared_line_and_byte_limits_before_toml`: 손으로 적은 값(`Line { line: 1, size: 65537, limit: 65536 }`, `Bytes { size: 2097153, limit: 2097152 }`)이 레지스트리의 문제다. 열린 테스트의 레지스트리 층 이유가 그 값의 `ProjectFile`이다. 그 원인 글이 두 언어에서 손으로 쓴 글과 같고 `운영체제 원문`·`OS message`가 없다.
  - `tests/derived/layers.rs`의 `each_project_file_fault_is_said_after_the_reason_in_both_languages`: 크기와 줄의 두 행이 표에 더해졌다.
  - `hbs_view_problems`의 소스 안 시험 `a_project_file_over_its_input_limit_is_said_in_the_windows_language`: 문제 패널의 층 줄이 두 언어에서 손으로 쓴 글이다.

## 꾸러미 FU-LIM: DUT 프로필 사슬과 절차 파일의 입력 한도

- **결함.** 위 「꾸러미 FU-LANG」의 「남은 것」이다. 작업공간은 DUT 프로필의 사슬(`beside.rs`의 `Reader::chain`, `read_profile_chain`)과 절차 파일(`Reader::file`, `read_input_limited`)을 한도 있는 읽기로 읽는다. 그 읽기가 넘은 한도의 영어 글을 `InputError::Read`의 `detail`에 실어서, 한국어 창에 `DUT 프로필을 읽지 못함 · {경로} · 운영체제 원문: Unavailable (input limit): …`이 나왔다. 같은 글이 실행 입력의 거부(`run_inputs.rs`), 프로필 문서의 `extends` 발견(`profile-chain-unresolved`의 「먼 층을 읽지 못한다」), 검토의 뿌리(`ReviewContext::roots`)에도 들어갔다.
- **값.** `hbs_files`가 넘은 한도를 `InputError::Limit { path, exceeded }`로 준다(`hbs_files.md`의 「꾸러미 FU-LIM」). 작업공간의 표면은 그대로다: `ProfileProblem::Chain(ChainError::Input(..))`과 `ProcedureProblem::Input(..)`이 그 값을 싣는다. 뷰는 다시 내보낸 `InputError`, `ChainError`, `InputLimitExceeded`로 그 값을 이름 짓는다.
- **글.** `layer_reason_with_cause_in`의 원인은 `InputError::message_in`의 `{경로} · {한도의 글}`이다.
  - 사슬(크기 한도): `DUT 프로필을 읽지 못함 · C:\…\big.dut.toml · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트` / `Could not read the DUT profile · C:\…\big.dut.toml · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes`
  - 절차 파일(줄 한도): `DUT 절차 파일을 읽지 못함 · C:\…\long.hbt · 쓸 수 없음(입력 한도): 2행 길이 65537바이트, 한도 65536바이트` / `Could not read the DUT procedure file · C:\…\long.hbt · Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes`
  - 문제 패널의 층 줄, 원문 보기의 띠와 알림, AI 조작 `get_diagnostics`의 층 줄이 이 함수를 쓰므로 함께 고쳐졌다. `extends` 발견은 `프로필 사슬을 풀 수 없다: 먼 층을 읽지 못한다({경로} · {한도의 글})` / `The profile chain cannot be resolved: a farther layer cannot be read ({path} · {limit})`이고, 실행 입력의 거부(`RunInputsReason::Input`)는 두 언어의 그 글이다.
  - 운영체제가 읽기를 거절한 파일은 `{경로} · 운영체제 원문: {detail}` / `{경로} · OS raw text: {detail}`이다(꾸러미 UXR-L2. 앞에는 영어 표지가 `OS message`였다).
- **검토의 뿌리.** `ReviewIssue`(검토 거부 `Explained`의 머리말과 원문)는 한도를 머리말의 두 언어로, 원문을 언어 없이 짓는다: 크기 한도는 `Unavailable (input limit): file size` / `쓸 수 없음(입력 한도): 파일 크기`와 `{경로} · {size} > {limit}`, 줄 한도는 `Unavailable (input limit): line length` / `쓸 수 없음(입력 한도): 줄 길이`와 `{경로}:{line} · {size} > {limit}`이다. 앞에는 머리말이 `테스트 입력을 읽지 못함`이고 원문이 한도의 영어 글이었다.
- **남은 것(이 꾸러미가 고치지 않았다).**
  - `read_profile_chain_in`의 다시 내보내기는 조립(`crates/hbstudio`의 `list_profiles`와 그 시험)이 부르는 동안 남는다. 뒤에 바뀜(꾸러미 FU3-UI): 없앴다(위 「프로필 사슬」 줄).
  - import의 한도는 `hbs_files`가 글로 싣는 답(`ImportRead::Unreadable`의 `detail`)이고, 작업공간은 언어를 받지 않는 `read_import`로 읽는다. 그래서 import가 한도를 넘으면 계획의 `import-unreadable` 진단과 실행 입력의 거부(`원문: {detail}` / `Raw text: {detail}`, 꾸러미 UXR-L2. 앞에는 `읽기 원문` / `Reader message`)에 한국어 창에서도 영어 한도 글이 든다. 값으로 지니려면 `ImportRead`와 `hbs_plan::ImportSource`의 계약 변경이 필요하다.
- **시험.**
  - `tests/derived/fu_lim.rs`의 `a_profile_chain_or_procedure_file_over_its_limit_is_said_in_the_windows_language`: 실제 분석이 읽은 먼 층(2097153바이트)과 절차 파일(둘째 줄 65537바이트)의 값과 두 언어의 손 글, 없는 파일의 `운영체제 원문` / `OS message`.
  - 같은 곳의 `the_extends_of_a_profile_whose_farther_layer_is_over_its_limit_says_the_limit`(`extends` 발견의 두 언어 손 글)과 `the_review_refuses_a_test_file_over_its_limit_with_the_limit_in_its_caption`(검토 거부의 머리말과 원문).
  - `hbs_view_problems`의 소스 안 시험 `a_profile_chain_or_procedure_file_over_its_input_limit_is_said_in_the_windows_language`: 문제 패널의 벤치 층 줄이 두 언어에서 손으로 쓴 글이다.

## 프로젝트 탐색기의 선언 목록 (UIX-B)

프로젝트 스냅샷의 groups(entry)는 저장된 .hbt 인덱스를 만들 때 같은 구문 트리에서 읽은 최상위 group 선언을 원문 순서로 돌려준다. 인덱스를 다시 만드는 동안의 상태, 파일 읽기 실패 및 저장되지 않은 변경은 기존 파일 인덱스와 같은 세대를 따른다.

프로필 인덱스는 백그라운드에서 기존 프로필 해석기로 상속 사슬을 읽는다. 해석한 항목은 역할 이름·역할 타입의 쌍과 선언된 시뮬레이션 모델을 제공한다. 해석 실패는 두 언어의 사유로 남는다. 프로젝트 안의 DUT 프로필을 저장하면 인덱스를 다시 읽어 상속한 프로필에도 변경을 반영한다.

## 화면 확대와 글꼴 설정 (ADR 0054)

조립은 키·보기 메뉴·팔레트에서 `Settings::zoom_available(FontZoom)`으로 같은 가용성을 읽고, 실행할 때 `Settings::zoom`을 호출한다. `In`과 `Out`은 현재 UI·내용 크기(미설정이면 각각 14와 15)에서 둘을 함께 1 px 바꾼다. 둘 중 하나라도 12~24 px 밖으로 나가면 두 값 모두 보존한다. `Reset`은 두 뿌리 키를 지운다.

한 요청은 두 키를 한 스냅샷에서 `Writing`으로 보이고 한 파일 쓰기로 끝낸다. 큐에서 차례가 되면 파일 바이트를 대조하고, 메모리 안에서 두 범위 패치를 차례로 만든 뒤 한 번 교체한다. 연속 요청은 호출 순서를 지킨다. 기본값 문법, 주석, 개행, 모르는 키는 기존 단일 키 쓰기의 범위 패치 규칙을 따른다. 읽기 전, 다시 읽는 중, 모양 설정 오류, 읽기 전용 파일, 알려진 쓰기 실패·외부 변경은 명령의 꺼진 이유가 된다. 새 오류가 쓰는 도중 확인되면 기존 쓰기와 같은 `Stored::No`와 저장 실패 세부를 남긴다.

## 소유자 리뷰 회차의 표시

Analysis::project_root는 현재 프로젝트의 뿌리를 반환한다. 파일을 나열하는 뷰는 이 경로 아래에 있는 파일만 상대 경로로 표시한다.

## 꾸러미 BB2-FIX-FN과 FU3-FIX-A: 고른 파일, 자리의 글

AI 조작이 경로 인자로 고른 파일(`HeldPath`, `hbs_files.md`의 「고른 파일」)을 문서와 변환이 그대로 쓰고, 조작의 글이 자리를 열린 프로젝트에서 말하도록(계약 59의 7절, 판정 J84) 값을 준다. 리뷰 FU3의 A-F5와 D-F1이 이 표면을 계약에 적으라고 했다.

```rust
pub use hbs_files::{HeldPath, HeldPathError, relative_in};
impl Documents {
    pub fn open_selected(&mut self, path: &Path, selected: Option<Arc<HeldPath>>, cx) -> Result<OpenRequest, OpenError>;
    pub fn save_selected(&mut self, id: DocumentId, mode: SaveMode, selected: Option<Arc<HeldPath>>, cx) -> Result<Revision, SaveError>;
    pub fn create_selected(&mut self, path: &Path, text: Option<TextDocument>, selected: Option<Arc<HeldPath>>, cx) -> Result<CreateRequest, CreateError>;
    pub fn selected_document(&self, selected: &HeldPath) -> Option<DocumentId>;
}
pub mod scenario_file {
    pub fn read_held(held: &HeldPath, to: Format, registry: Option<&Registry>) -> Result<(Vec<u8>, bool), FileError>;
    impl FileError { pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String; }
}
pub fn layer_reason_with_paths(reason: &LayerReason, language: Language, show: &dyn Fn(&Path) -> String) -> String;
pub mod document_words {
    pub fn save_cause_text_with_paths(lang: Language, error: &SaveError, show: &dyn Fn(&Path) -> String) -> String;
    pub fn step_cause_system_text_with_paths(lang: Language, step: SaveStep, failure: &IoFailure, leftover: Option<&Leftover>, show: &dyn Fn(&Path) -> String) -> String;
}
pub enum BenchFilesError { Bench(InputError), Chain(ChainError) }   // LB-G: Bench(BenchLayerError) (끝의 「LB-G」)
impl BenchFilesError { pub fn message_in(&self, lang: Language) -> String; pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String; }
pub fn saved_bench_files(bench: &Path, dut: &Path) -> Result<(AnalysisInput, Vec<AnalysisInput>), BenchFilesError>;   // LB-G: SavedBenchFiles
pub enum RunInputsReason { /* 나머지 그대로 */ Input(Arc<InputProblem>) }
pub struct InputProblem { pub path: Arc<Path>, pub cause: InputCause }
#[non_exhaustive] pub enum InputCause { Limit(InputLimitExceeded), Input(InputError), Chain(ChainError), Import { name: String, detail: LocalizedText } }
impl InputProblem { pub fn message_in(&self, lang: Language) -> String; pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String; }
```

- **문서.** `open_selected`, `save_selected`, `create_selected`는 `open`, `save_with`, `create_with`와 같고, `selected`가 있으면 그 핸들의 최종 위치(`HeldPath::path`)에 묶는다.
  - 여는 바이트는 그 핸들로 읽는다. 그 사이 링크가 바뀌어도 문서는 검사한 위치의 것이다.
  - 저장은 `hbs_files::save_selected`로 그 핸들을 비교와 교체에 쓴다. 문서의 파일이 아닌 선택을 받으면 아무것도 쓰지 않고 `SaveError::Io { step: Compare, .. }`로 바로 거부한다.
  - 새 문서는 확인한 부모에 묶는다. 부모가 없는 선택은 `CreateFailure::ParentMissing`이다.
  - `selected_document`는 그 최종 위치의 열린 문서다(조립이 탭을 찾는다).
- **변환.** `read_held`는 `read`와 같고 그 핸들을 한도 있게 읽는다(`hbs_files::read_limited_file`).
- **자리의 글.** `*_with_paths`는 같은 이름의 글에 각 자리를 `show`가 고른 이름으로 싣는다. 이름 없는 쪽(`message`, `message_in`, `save_cause_system_text_in`, `layer_reason_with_cause_in`)은 `show`가 경로 그대로인 것이다. 층 이유의 모든 갈래가 `show`를 지난다(절차 파일의 경로가 유니코드가 아닌 갈래도. 리뷰 FU3 A-F4).
- **값으로 주는 실패.** `saved_bench_files`의 실패(`BenchFilesError`)와 실행 입력의 문제(`InputProblem`)는 이제 미리 지은 글이 아니라 값이다. 그 글은 `{파일} · {원인}`이고 원인이 말하는 자리도 `show`를 지난다. import의 갈래는 쓴 이름과 읽기의 글이다(호스트 자리를 싣지 않는다). 사람의 화면은 경로로, AI 조작의 글은 자리로 보인다.
- **시험.** `analysis.rs`의 `every_location_of_a_layer_reason_is_the_callers_to_name`, `run_inputs.rs`의 `a_run_input_problem_names_its_files_by_the_callers_words`, `document_words.rs`의 `a_failed_save_and_a_file_error_name_their_files_by_the_callers_words`, `tests/documents/open.rs`의 `selected_document_reads_the_handle_after_the_link_changes`(검사한 위치에 묶임, 리뷰 FU3 C-F18), `a_new_document_whose_checked_parent_is_missing_is_not_made`, `a_save_with_the_selection_of_another_file_writes_nothing`(리뷰 FU3 C-F21).

## 꾸러미 BB3-FIX-TAIL: 시스템의 글이 없는 실패 (판정 J85, J105)

- **원인의 글.** `document_words::system_text_in(lang, failure)`은 실패의 원인 글이다(꾸러미 UXR-FIN부터 표지 없는 꼴은 없다). 열기, 다시 읽기, 만들기, 저장의 걸음과 남은 임시 파일, 폴더 훑기, 설정과 화면 상태 파일, 프로젝트 파일, 예제와 새 프로젝트 만들기가 이 글을 쓴다.
  - 운영체제의 오류 코드(`os_code`)가 있으면 시스템의 글이다: `message`에서 앞뒤 공백을 지운 것이고, 비었으면 `시스템 오류 {code}` / `System error {code}`다. 두 언어에서 같고 뜻을 읽지 않는다(ER-2).
  - 코드가 없으면 시스템이 준 오류가 아니다(표준 라이브러리나 앱이 지은 영어 글). 원인은 `시스템의 글 없음` / `No system text`이고, 그 영어 글도 `ErrorKind`의 철자도 그 자리에 싣지 않는다(`ux.md` 3의 「경로를 확인하지 못한 까닭」과 같은 규칙).
  - 앞 판: 글이 있으면 코드와 상관없이 그 글이었다. 글도 코드도 없으면 `ErrorKind`의 `Debug` 철자(`NotFound` 같은 것)였다.
- **코드 없는 실패가 생기는 곳.** 이 크레이트와 `hbs_files`가 시스템에 묻지 않고 지은 오류다. 그 원인은 이제 `시스템의 글 없음`이다.
  - 문서의 파일이 아닌 선택으로 저장할 때: `파일을 견주지 못함: 시스템의 글 없음`. 앞 판은 `invalid input parameter`였다.
  - 임시 파일 번호가 다 쓰였을 때: `임시 파일을 쓰지 못함: 시스템의 글 없음`. 앞 판은 `temporary file numbers are used up`이었다.
  - 이름을 바꿀 자리가 절대 경로가 아니거나 NUL 글자가 있을 때(`hbs_files::rename_handle_no_replace`).
  - 화면 상태 파일을 옮길 이름이 없을 때.
  - 표준 라이브러리가 시스템에 묻기 전에 거부한 경로(NUL 글자).
- **시험.** `document_words.rs`의 `system_text::a_cause_is_the_systems_text_or_no_system_text`가 두 언어로 코드 있음과 없음을 함께 본다. `hbstudio`의 `tests/surface/text.rs`의 `io_text_is_the_message_else_the_code_else_no_system_text`도 같은 것을 본다.

## 키 파일의 모델 `Keymap` (계약 변경 KEY-C, ADR 0064)

사용자 키 파일 `keymap.toml`의 모델이다. `Settings`(27.7, 27.20)의 곁이고 같은 디스크 규칙을 쓴다. 해석과 판정은 `hbs_keymap`(순수, [hbs_keymap.md](hbs_keymap.md)), 바이트와 패치는 `hbs_files`(3, 36, 42절)다.

- **상태.** 계약(KEY-C). 구현은 KEY-G1(읽기, 스냅샷, 적용에 주는 표)과 KEY-G2(쓰기)다. 쓰기는 **KEY-G2가 구현했다**(7의 「KEY-G2가 정한 이름과 읽기」). **KEY-G1이 구현했다**: `Keymap::new(folders, catalog)`(gpui 문맥을 받지 않는다. 처음 읽기는 주인이 `reload`로 곧바로 부른다: 조립은 UI 상태를 읽기 시작한 바로 뒤에 부른다), `snapshot`, `reload`, `catalog`, `path`, 스냅샷 `KeymapSnapshot { file: KeymapFile, user, table }`, 사건 `KeymapEvent::Changed`, 바이트에서 사용자 층까지의 순수 함수 `keymap_from_bytes`(시험이 바이트부터 잇는다, 판정 J140). 4의 `stored`, `changed_on_disk`는 쓰기와 함께 KEY-G2가 더한다.

1. **파일.** `AppFolders::roaming`의 `keymap.toml`(`hbs_keymap::KEYMAP_FILE`). 크기의 한도는 `hbs_keymap::KEYMAP_MAX_BYTES`(1 MiB)다. 층은 기본 표와 이 파일 하나다. 프로젝트 층은 없다.
2. **엔티티.** `Keymap::new(folders: Result<AppFolders, FolderError>, catalog: Arc<hbs_keymap::Catalog>, cx)`. 카탈로그는 조립이 시작할 때 지어 준다(`hbstudio.md`의 KEY-C 절). gpui 엔티티이고 불변 `Arc` 스냅샷과 사건을 낸다. `cx.notify()`를 부르지 않는다(27.9의 보장).
3. **읽는 때.** 시작할 때(`new` 뒤 곧바로)와 `reload`일 때: 키 편집기를 열 때, 그 파일을 문서로 저장한 뒤, 명령 `키: 키 파일 다시 읽기`. 배경 실행기에서 읽는다. 폴링과 파일 감시는 없다(PF-4). 읽기가 도는 동안의 `reload`는 그 뒤에 한 번 더 읽는다(합쳐진다). 읽기는 아무것도 만들지 않는다.
4. **스냅샷 `KeymapSnapshot`**(싸게 복제한다).
   - `file`: `NotRead`(처음), `NoFolder(FolderError)`, `Missing`, `TooLarge { size, limit }`, `Unreadable(IoFailure)`, `Broken(BrokenFile)`(`parse_toml`의 거절. 27.21의 발췌), `Refused(hbs_keymap::KeymapFileError)`(판, 꼴, 행 수), `Read`.
   - `user`: `Read`일 때만 `Some(Arc<UserKeymap>)`.
   - `table: Arc<EffectiveTable>`: 언제나 있다. `Read`이면 그 행으로 지은 표이고, 그 밖(`NotRead` 포함)에는 `effective(catalog, None)`(기본 표와 잠긴 묶음)이다. 그래서 시작의 묶음은 파일을 기다리지 않는다(49.3). 이것은 **지은 표**이고 등록된 표가 아니다: 등록은 조립의 적용 함수가 정하고, 거절될 수 있다. 키를 보이는 자리와 키 편집기는 조립이 준 등록된 표를 읽고 이 표를 키로 보이지 않는다(판정 J133의 5, `hbstudio.md`의 KEY-C 절 2).
   - `stored`, `changed_on_disk`: 27.20의 꼴(쓰는 동안 `Writing`, 쓰지 못하면 그 까닭, 디스크의 파일이 바뀌었는지).
5. **모르는 것은 값이다.** `NotRead`는 빈 사용자 층이 아니다(화면은 `찾는 중`). 오류의 파일은 "사용자 키 없음"이 아니다(화면은 `쓸 수 없음(키 파일 오류)`과 이유). 기본 표를 사용자가 고른 키처럼 보이지 않는다.
6. **사건.** `KeymapEvent::Changed(Arc<KeymapSnapshot>)` 하나. 조립이 그것을 받아 적용 함수를 부른다.
7. **쓰기**(KEY-G2). `bind(keys, action, context)`, `unbind(keys, action, context)`, `remove_row(RowRef)`, `set_row_key(RowRef, keys)`, `reset_action(action)`(그 동작의 `bind` 행과 `unbind` 행을 지운다), `reset_all()`(모든 `bind`·`unbind` 행을 지운다. `version`, 뿌리의 다른 키, 주석은 그대로). 이름은 KEY-G2가 정하고 이 절에 적는다: 아래 「KEY-G2가 정한 이름과 읽기」.
   - 쓰기 전에 `hbs_keymap::check_candidate`로 판정한다: 받을 수 없는 행은 쓰지 않고 그 이유(`RowReason`)를 돌려준다. 잠긴 키, `키 없음`의 동작에 쓰는 길은 없다.
   - 한 번에 하나, 부른 차례대로다. 쓰기마다 먼저 파일을 읽어, 마지막으로 읽었거나 쓴 바이트와 다르면 아무것도 쓰지 않고 `changed_on_disk`다. 깨진 파일, 읽지 못한 파일, `Refused`의 파일에는 쓰지 않는다. 파일이 없으면 첫 쓰기가 만든다(`hbs_files.md` 42절의 첫 쓰기). 쓰기는 그 행의 바이트만 바꾼다(42절의 패치). 36절의 저장 하나: 끊겨도 옛 파일이나 새 파일이 남는다.
   - 쓴 뒤 다시 읽은 표로 스냅샷을 내고 `Changed`가 나온다.
8. **두 쓰는 쪽.** 키 편집기와 문서로 연 편집기. 둘 다 쓰기 전에 견준다(27.7의 11과 같다). 문서가 저장되면 조립이 `Keymap::reload`를 부른다.
9. **AI.** AI 조작의 어떤 도구도 이 엔티티의 쓰기를 부르지 않는다([ADR 0065](../adr/0065-keys-and-bench-safety.md)).
10. **한도는 코드 상수다**(RS-5): `KEYMAP_MAX_BYTES`, `KEYMAP_ROWS_MAX`. 설정이 아니다(ST-3, ST-9).

### KEY-G2가 정한 이름과 읽기 (키 파일의 쓰기)

```rust
pub enum KeymapEdit { Bind { keys: KeySequence, action: ActionId, context: Option<KeyContext> },
    Unbind { keys, action, context }, RemoveRow(RowRef), SetRowKey { row: RowRef, keys: KeySequence },
    ResetAction(ActionId), ResetAll }                                            // Clone, Hash
pub enum KeymapWriteError { NotRead, Writing, FileNotUsable, ChangedOnDisk,
    NoSuchRow { edit: usize }, Refused { edit: usize, reason: RowReason } }
impl Keymap {
    pub fn write(&mut self, edits: Vec<KeymapEdit>, cx) -> Result<(), KeymapWriteError>;
    pub fn write_failure(&self) -> Option<&SettingsWriteFailure>;               // stored가 No(Io)일 때 걸음과 남은 임시 파일
}
pub struct KeymapSnapshot { /* file, user, table */ pub stored: Stored, pub changed_on_disk: bool }
pub fn edited_rows(user: Option<&UserKeymap>, edits: &[KeymapEdit]) -> Result<UserKeymap, KeymapWriteError>;   // 쓰기 뒤의 행(바이트 없음)
pub fn row_action(row: &Row) -> Result<(ActionId, Option<KeyContext>), RowReason>;
```

1. **이름.** 7의 여섯 연산은 메서드 여섯이 아니라 편집 값 `KeymapEdit`의 갈래 여섯이고, `write` 한 번이 편집 여럿을 한 쓰기(한 저장)로 한다. 키 편집기의 [키 바꾸기]가 기본 행에서 `Unbind`와 `Bind`를 함께 쓰므로 둘이 따로 저장되어 중간 상태가 파일에 남지 않게 했다. `stored`는 `Stored`(27.20의 꼴)를 그대로 쓰고 파일 하나에 하나다.
2. **판정.** `write`는 곧바로 이 차례로 거절하고 아무것도 바꾸지 않으며 사건도 없다: 읽기가 돌거나 끝난 읽기가 없음(`NotRead`), 쓰기가 돎(`Writing`: 한 번에 하나다. 차례를 기다리게 하지 않는 까닭은 `RowRef`가 부른 때의 파일의 자리라서다), 사용자 층을 적용하지 않는 파일(`FileNotUsable`), 디스크에서 바뀐 파일(`ChangedOnDisk`), 그다음 편집마다: 없는 행이나 `unbind` 행의 `SetRowKey`(`NoSuchRow`), 적용하지 않을 행(`Refused`). `Bind`와 `SetRowKey`(그 행의 동작과 문맥으로)는 `check_candidate`로, `Unbind`는 그 행 하나만 있는 사용자 층의 판정(`effective`의 행 결과, 효과 없는 `unbind`도 거절)으로 본다. 그래서 잠긴 키와 `키 없음` 동작에 쓰는 길이 없다.
3. **바이트.** 배경에서: 파일을 마지막으로 읽었거나 쓴 바이트와 견주고(`disk::compare`, 설정 파일과 같은 함수로 옮겼다), 다르면 쓰지 않고 `changed_on_disk`와 `Stored::No(ChangedOnDisk)`다. 같으면 새 키(값 패치, 자리 그대로), 지울 행(배열마다 뒤의 자리부터), 새 행(파일 끝, 편집의 차례)의 차례로 `hbs_files.md` 42절의 패치를 하나씩(매번 다시 해석해) 한다. 파일이 없으면 새 행 앞에 `version = 1`을 넣는다. 바뀐 바이트가 없으면(행 없는 동작의 되돌리기) 쓰지 않는다. 패치가 거절하면(`NotATable` 같은 것) 쓰지 않고 `Stored::No(Patch(_))`다. 저장은 36절의 저장 하나다.
4. **스냅샷.** `write`는 곧바로 `stored = Writing`인 스냅샷을 낸다. 끝나면 쓴 바이트를 해석한 스냅샷(다시 읽은 것과 같다)을 내고, 실패면 앞 스냅샷에 그 `stored`를 단다. 읽기는 `stored = Yes`, `changed_on_disk = false`로 되돌린다. 쓰기 중의 `reload`는 쓰기 뒤에 한 번 읽는다(읽기 중과 같이 합쳐진다).
5. **`edited_rows`.** 쓰기 뒤의 행 목록을 바이트 없이 짓는다(새 키는 제자리, 지운 행은 빠지고, 새 행은 그 배열의 끝, 자리 번호는 해석기의 것과 같이). 키 편집기의 녹화 판정과 `Unbind`의 판정이 쓴다. 시험이 그 결과를 실제로 쓴 바이트의 해석과 견준다.
6. **시험.** `tests/keymap/writes.rs`: `the_first_write_makes_the_file_with_its_version`(첫 쓰기, 기본 키 바꾸기의 두 행), `each_edit_changes_only_the_bytes_of_its_rows`(주석과 두 배열이 섞인 손 파일에서 넷의 손 바이트), `a_write_is_judged_before_any_byte`(잠긴 키 둘, `키 없음`, 부품 키, 없앨 기본 없음, 없는 행, `unbind` 행의 새 키, 한 편집의 거절이 전체를 거절, 쓰기 중, 깨진 파일, 읽기 전), `a_file_changed_on_disk_is_not_written`, `a_row_the_patch_cannot_remove_says_why`(KEY-N1 F3), `the_previewed_rows_are_the_rows_written`.

### KEY-G2 수정 회차 1 (판정 J159)

- **행의 이름(F2).** `RemoveRow`와 `SetRowKey`는 `RowRef`가 아니라 `RowId { row: RowRef, key, action, context: Option<String> }`(그 칸들의 원문)를 싣는다(`RowId::of(row)`, `matches`). `write`는 그 자리에 같은 내용의 행이 없으면 `RowChanged { edit }`로 거절한다. `unbind` 행의 `SetRowKey`는 여전히 `NoSuchRow`다. `edited_rows`도 같다.
- **한도(F3).** 거절 차례는 2의 차례 뒤에 하나를 더한다: 편집마다의 판정이 모두 지난 뒤, 쓰기 뒤의 행 수가 `KEYMAP_ROWS_MAX`를 넘으면 곧바로 `TooManyRows { count, limit }`다. 쓰기 뒤의 바이트 수는 배경에서 패치를 한 뒤, 저장 앞에 본다: `KEYMAP_MAX_BYTES`를 넘으면 쓰지 않고 `Stored::No(WriteRefusal::TooLarge { size, limit })`다(새 갈래). 그래서 키 편집기는 사용자 층 전체가 적용되지 않을 파일을 쓰지 않는다.
- **시험.** `a_row_named_before_the_file_changed_is_not_written`(F2), `a_new_key_and_an_unbind_of_the_locked_key_are_judged`(F4: `SetRowKey`의 잠긴 키 두 자리와 부품 키, 잠긴 키의 `unbind` 셋), `a_write_over_the_limits_is_refused`(F3).

## 꾸러미 LB-G: 벤치의 로컬 층 (계약 변경 P2-C, ADR 0057)

앱 쪽의 읽기와 「이 PC」 구역의 모델이다. 화면은 `hbs_view_bench.md`, 보내기는 `hbs_station.md`의 「P2-C」다.

```rust
pub enum BenchFilesError { Bench(BenchLayerError), Chain(ChainError) }   // BenchLayerError는 hbs_files의 것을 다시 내보냄
pub struct SavedBenchFiles { pub bench: AnalysisInput, pub bench_local: Option<AnalysisInput>, pub chain: Vec<AnalysisInput> }
pub fn saved_bench_files(bench: &Path, dut: &Path) -> Result<SavedBenchFiles, BenchFilesError>;
pub fn saved_bench_declaration(bench: &Path) -> Result<LayeredBench, LocalizedText>;   // 앞 판: Result<BenchDeclaration, _>
pub use hbs_bench::local::{LayeredBench, DeviceLayers as BenchDeviceLayers};
pub use hbs_bench::Device as DeclaredDevice;

pub enum LocalKey { Address, Unit, Expect, Settings }   // ALL, key(), label(lang), input_hint(lang)
pub enum LocalLayerState { Absent, Present, Unavailable(LocalizedText) }
pub struct LocalRow { pub device: Name, pub key: LocalKey, pub value: Option<String>, pub layer: Option<BenchLayer> }
pub struct LocalSection { pub path: Option<PathBuf>, pub state: LocalLayerState, pub rows: Vec<LocalRow>, /* 읽은 바이트, 이름, 탭의 벤치 */ }
impl LocalSection {
    pub fn read(bench: &Path, page: &[u8]) -> LocalSection;                                   // 디스크를 읽는다: 배경에서
    pub fn editable(&self) -> bool;
    pub fn edit(&self, index: usize, input: &str, lang: Language) -> Result<Option<Vec<u8>>, String>;   // 읽지 않는다
    pub fn write(&self, bytes: &[u8], lang: Language) -> Result<(), String>;                 // 디스크에 쓴다: 배경에서
}
```

- **점검의 파일.** `saved_bench_files`는 벤치 파일과 그 곁의 로컬 층을 `hbs_files::bench_layers::read_bench_layers`(`LocalExpect::Unchecked`)로 한 번 읽는다. 로컬 층이 없음은 폴더에 그 이름의 항목이 없을 때뿐이다(판정 J131). 있는데 읽지 못하면 `BenchFilesError::Bench(BenchLayerError::Local(_))`이고 점검을 보내지 않는다. 글은 공용 층의 읽기 오류는 앞 판 그대로, 로컬 층의 것은 `벤치 로컬 층 · {파일} · {원인}`, 이름이 `<이름>.bench.toml`이 아니면 `{파일} · 벤치 파일의 이름이 아님(<이름>.bench.toml)`이다. 자리는 `show`를 지난다.
- **선언.** `saved_bench_declaration`은 두 층을 같은 길로 읽고, 공용 층을 앞 판처럼 복호하고(`decode_bench(tree, None)`), 로컬 층을 그 파일 이름의 이름으로 복호하고(`decode_bench_local`), 합친다(`layer_bench`). 로컬 층을 읽지 못하거나 복호·합침에 오류가 있으면 `벤치 로컬 층 · {원인}`의 오류다: 로컬 층의 값을 공용 층의 것으로 주지 않는다. `saved_bench_devices`(AI 조작 `list_benches`)는 이름과 드라이버만 주므로 공용 층만 읽는다(로컬 층은 그 둘을 바꾸지 못한다).
- **「이 PC」 구역의 모델(`LocalSection`).**
  - `read(bench, page)`: 로컬 층을 위와 같이 읽고, `page`(벤치 쪽 탭의 지금 글)를 공용 층으로 합친다. 행은 장비의 차례, 장비마다 `LocalKey::ALL`의 차례다. 값의 글은 파일의 글이다: 주소는 따옴표 없는 `{전송}:{주소}`, unit은 정수, 기대 신원은 `{ k = "v", … }`, 설정은 그 값을 쓴 층의 바이트에서 잘라 낸 인라인 표다(머리 표면 `{ 키 = 값, … }`로 모은다). 읽지 못하거나 복호·합침이 거부하면(이름이 다른 벤치 파일, 탭의 글이 벤치로 복호되지 않음 포함) `Unavailable(원인)`이고 행이 없다.
  - `edit(index, input, lang)`: 그 행의 키를 `input`으로 쓴 로컬 층의 새 바이트다. 주소는 글(`hbs_files::basic_string`), unit은 `u32`(아니면 `정수 필요`), `expect`와 `settings`는 인라인 표 하나(아니면 `인라인 표 하나 필요: { key = "value" }`. 뒤의 주석은 버린다). 빈 입력은 키를 지운다. 없는 층에서 빈 입력, 쓰지 않은 키의 빈 입력은 `Ok(None)`이다. 로컬 층이 없으면 `schema = 1`, `bench = "{이름}"`, 빈 줄에서 시작한다. 바꾸기는 `hbs_files`의 범위 패치(값의 범위 바꾸기, `patch_insert_key`, `patch_append_table`, `patch_remove_key`)이고, 새 키와 새 표는 자리 값 `0`을 넣은 뒤 그 값의 범위를 바꾼다. 머리 표로 쓴 값(`[device.psu1.settings]`)과 인라인 장비 표처럼 패치가 받지 않는 꼴은 `여기서 고칠 수 없는 값 · 파일에서 편집` 같은 거부다. 새 바이트를 복호하고 탭의 벤치와 합쳐 오류가 있으면 `벤치 로컬 층 · {진단}`으로 거부한다.
  - `write(bytes, lang)`: `hbs_files::save_file`. 읽을 때 없었으면 `SaveBaseline::Absent`(그 사이 생긴 파일은 바꾸지 않는다), 있었으면 `Unchanged { 읽은 바이트, MissingFile::Refuse }`다. 실패의 글은 문서 저장의 글(`document_words::save_cause_text_in`)이다. `Unavailable`이면 아무것도 쓰지 않는다.
- **안전 잠금.** `Documents::set_safety_locked`가 `FileKind::BenchLocal` 문서에도 걸린다(`DutProfile`, `Bench`와 같다): 무장 동안 로컬 층의 편집과 저장은 `SafetyLocked`다. 로컬 층의 `address`와 `expect`는 벤치의 접속과 신원이다.
- **시험.** `tests/bench_local/mod.rs`(단위 시험, `src/bench_local.rs`가 묶는다): `the_rows_are_the_hand_layers_values_with_the_layer_that_wrote_each`(손 두 층과 `layered.cases`, 없는 층), `a_first_edit_makes_the_local_layer_beside_the_bench`(손 바이트, 쓰기 전에는 아무것도 없음, 그 사이 생긴 파일을 바꾸지 않음), `an_edit_changes_only_its_key_and_a_write_needs_the_bytes_read`(주석과 다른 키가 그대로, 넣기·새 표·지우기, 디스크에서 바뀌면 쓰지 않음), `an_edit_the_engine_would_refuse_is_refused_and_writes_nothing`, `a_broken_local_layer_is_shown_with_its_cause_and_left_as_it_is`(허용 밖 키, 자리의 폴더, 다른 이름의 벤치 파일), `the_inspection_reads_the_local_layer_beside_the_bench`(점검 파일의 경로와 다이제스트, 없음, 읽지 못함), `the_saved_declaration_is_the_layered_bench`, `a_local_layer_document_is_read_only_while_the_safety_fields_are`(안전 잠금의 편집과 저장 거부).

## 꾸러미 SUITE-G: 실행 묶음 (계약 변경 P2-C, ADR 0058)

앱 쪽의 묶음 파일 읽기와 묶음 실행의 다이제스트다. 화면은 `hbs_view_explorer.md`, `hbs_view_run.md`, `hbs_view_results.md`의 「P2-C」다.

```rust
pub struct SuiteEntryFacts { pub file: Arc<Path>, pub tags: Arc<[Name]>, pub tests: Arc<[Arc<str>]> }
pub struct SuiteFacts { pub name: Arc<str>, pub entries: Arc<[SuiteEntryFacts]>, pub scope: Option<Arc<Path>>, pub stop_on: Arc<[StopOn]>, pub duts: Option<Arc<[Arc<Path>]>> }
pub enum ProjectSuite { Ready(Arc<SuiteFacts>), Unavailable(LocalizedText) }
pub struct SuiteScopeRead { pub file: AnalysisInput, pub imports: Arc<[AnalysisInput]> }
pub struct SuiteRead { pub file: AnalysisInput, pub facts: Arc<SuiteFacts>, pub scope: Option<SuiteScopeRead> }   // files(): 묶음, 범위, 범위가 가져온 파일
pub fn suite_facts(path: &Path, bytes: &[u8]) -> Result<SuiteFacts, LocalizedText>;   // 읽지 않는다
pub fn read_suite(path: &Path) -> Result<SuiteRead, LocalizedText>;                    // 디스크를 읽는다: 배경에서
pub fn suite_run_digest(read: &SuiteRead, entries: &[Arc<RunInputs>]) -> Option<Digest>;
impl ProjectSnapshot { pub fn suite(&self, entry: u32) -> Option<&ProjectSuite>; }
```

- **복호와 경로.** `suite_facts`는 `hbs_files::parse_toml`과 `hbs_bench::suite::decode_suite`(이름은 파일 이름에서 `.suite.toml`을 뺀 것)만 쓴다. 경로(항목, `scope`, `duts`)는 엔진처럼 푼다: `hbs_files::resolve_sibling`(묶음 파일에서) 뒤 `std::path::absolute`(`..`를 덜어 낸다). 그래서 엔진의 `suite_entries`·`suite_duts` 대조와 같은 경로다. 복호에 오류가 있으면 첫 오류 진단의 `<줄>:<칸> · <진단의 글>`(두 언어), TOML이 아니면 `TOML이 아니다: <원인>`이다.
- **스캔.** 스캔은 `FileKind::Suite` 항목마다 저장된 바이트를 `InputClass::Suite`의 한도로 읽어 `ProjectSuite`를 둔다(`ProjectSnapshot::suite`). 프로젝트 안의 묶음 파일을 저장하면 DUT 프로필처럼 다시 스캔한다.
- **열린 문서.** `text_layer::language`가 `FileKind::Suite`를 TOML(`Decoder::Suite`)로 읽는다: 레지스트리 층의 발견이 `decode_suite`의 진단이다(파일 이름의 이름으로). 앞 판은 `Unread`였다.
- **실행의 읽기.** `read_suite`는 묶음 파일을 다시 읽어(다이제스트와 함께) 복호하고, 범위 파일을 테스트 파일의 한도(`InputClass::Test`)로 읽고 가져오기를 닫는다(`close_imports`, 분석과 같은 읽기). 가져온 파일을 읽지 못하면 그 `InputProblem`의 글이다.
- **다이제스트.** `suite_run_digest`는 `hbs_files::suite_run_inputs_digest`에 엔진의 적재기와 같은 줄을 준다(`hbs_cli`의 `run_inputs.rs`): 묶음, 범위, 항목의 테스트 파일(항목 차례), 첫 항목의 DUT 사슬·모델·절차 파일, 범위의 가져온 파일 뒤에 항목마다의 가져온 파일, 항목들이 부른 목록 프로필(잎의 경로로 한 번씩, 항목 차례), 레지스트리. 항목의 몫은 `RunInputs`가 지닌 줄별 다이제스트(`parts`, 크레이트 안)다. `entries`가 비면 `None`이다.
- **시험.** `tests/suites/mod.rs`: `the_scan_reads_each_suite_file_as_the_engine_decodes_it`(손 묶음 `nightly`의 사실, 거부하는 손 묶음 넷의 `*.diag` 자리, 두 언어), `a_suite_runs_digest_is_the_one_the_engine_checks`(`start.lines` 첫 몸의 `input_sha256`과 손 기록 머리의 묶음·범위 다이제스트), `an_open_suite_document_shows_its_decoders_findings`.

## 꾸러미 CALC-G: 계산 명령의 도움말과 완성 (ADR 0059)

- **`FormHelp::outputs: Arc<[hbs_catalog::Output]>`(새 멤버).** 선언의 출력이 선언 차례로 든다: 코드 명령의 출력(타입 `like`·`like_unit`·고정 단위·`int` 따위와 출처 `computed`), 읽기의 칸, 동작의 출력. 출력이 없는 선언(그룹, 스트림, 벤더 동작)은 빈 목록이다. 선언에서 그대로 옮기고 짓지 않는다. 명령 패널이 도움말 카드에 보인다(`hbs_view_command.md`의 「CALC-G」).
- **`let`의 `call`.** 폼의 답은 `hbs_plan::form`의 것 그대로다: 값이 `call`의 출력인 `let` 줄은 그 `call`의 폼이고(`hbs_plan.md`의 「CALC-G」), 도움말은 `call` 줄과 같은 길(`CallOrigin::Code`는 레지스트리의 선언)로 읽는다.
- **완성 항목의 팩(27.33의 5).** 새 후보 종류 `CandidateKind::Command`(코드 명령)는 `Group`처럼 레지스트리의 그 이름의 명령이 온 팩이다. 인자(`Argument`)와 열거 낱말(`Word`)은 지금처럼 그 이름을 선언한 타입들의 팩에 더해 팩 명령(코드 명령과 팩의 그룹, `CommandOrigin::Pack`)의 매개변수도 본다: 선언한 곳들의 팩이 하나면 그 팩, 여럿이거나 그 팩이 레지스트리의 고른 팩이 아니면 `NotNamed`(지금 규칙 그대로). 그래서 `calc.diff`의 `a`는 팩 `calc`이고, 허용되지 않은 팩이면 그 줄에 `허용 안 됨`이 붙는다.
- 시험: 폼과 완성의 규칙은 `hbs_plan`의 `tests/scenarios/binding/calc_g/`, 도움말 카드는 `hbs_view_command`의 `tests/form/calc_g.rs`다.

## 꾸러미 CSVD-G: CSV 초안 (ADR 0056)

CSV 초안 가져오기(ADR 0056)의 앱 몫이다. 변환 자체는 `hbs_plan::scenario_csv`(`draft`, `reconvert`)이고 이 크레이트는 그 답을 화면에 나른다.

- **가져오기.** `scenario_file::import(path, draft, registry) -> Result<Imported, FileError>`는 새 `.hbt`로 가져올 원본을 한 번 읽는다: `.hbt`는 그 바이트, CSV는 엄격한 변환이나(`draft`가 거짓) 초안이다. `Imported`는 `bytes`, `converted`, `draft`(초안이면 그 수, 글은 `bytes`로 옮겼다), `timeout_header`(CSV가 시간 열을 `Timeout`으로 썼음: `WindowTime`으로 읽었다, ADR 0066)다. `timeout_header_text(source, lang)`은 `hbs convert`의 그 줄 `<CSV 파일> · header Timeout read as WindowTime` / `<CSV 파일> · 머리 Timeout을 WindowTime으로 읽음`이다(`hbs_cli.md` 23.3). 앞의 가져오기(`read`)는 원본 바이트만 주었고 `read`는 AI 조작에 그대로다.
- **초안 읽기.** `scenario_file::read_draft(path, registry) -> Result<Draft, FileError>`는 CSV 테스트 파일의 초안이다(`Draft`를 다시 내보낸다: `text`, `converted`, `unconverted`). CSV가 아닌 파일은 `FileError::Format`, 레지스트리가 없으면 `Registry`, 초안이 없는 CSV는 엄격한 변환과 같은 거부(`Conversion`)다. 엄격한 변환이 되는 CSV의 초안은 그 바이트다. `scenario_file::draft_summary(draft, path, lang)`는 초안이 만든 것의 글이다: `Draft (<m> unconverted lines) · <새 파일> · rows converted <n> · <이유> <수>, …` / `초안(변환 안 된 줄 <m>) · <새 파일> · 바뀐 행 <n> · <이유> <수>, …`(`hbs convert --draft`의 요약 줄과 같은 꼴, `hbs_cli.md` 23절). 이유는 `UnconvertedReason::ALL`의 차례이고 수가 없는 이유는 쓰지 않는다.
- **분석의 자리 줄.** `DocumentAnalysis::unconverted: Arc<[UnconvertedLine]>`은 텍스트 층이 읽은 `unconverted` 줄이다(어느 깊이든, 줄 차례). `UnconvertedLine`은 `line`(분석한 판의 줄), `range`(그 줄의 노드 범위: `unconverted-line`의 범위), `reason`(`UnconvertedReason`, 다시 내보낸다), `original`(CSV 행, `hold`는 해제 명령)이다. `label(lang)`은 `변환 안 된 줄(<이유>) · <원문>` / `Unconverted line (<reason>) · <original>`이고 이유의 낱말은 `unconverted_label`이다. `unconverted_reason_label(reason, lang)`은 `변환 안 된 줄(<이유>)`, `draft_label(n, lang)`은 `초안(변환 안 된 줄 <n>)`이다(ux.md 3절의 고정 어휘). 다른 종류의 문서는 비었다.
- **빠른 수정.** `FixState::ConvertAgain(LineId)`: 레지스트리 층의 `unconverted-line`이 행의 자리 줄에 있으면 그 수정은 그 줄을 다시 변환하는 것이다. 수정은 고를 때 그 순간의 대응표로 짓는다(아래). `hold` 줄의 발견은 `NoFixFunction`이다(사람이 지운다).
- **다시 변환.** `Analysis::reconvert(id, line, cx) -> Result<Task<ReconvertAnswer>, AnalysisError>`는 열린 테스트 문서의 지금 판에서 `line`을 그 문서가 묶이는 레지스트리의 대응표로 다시 본다(배경 실행기). `ReconvertAnswer`는 읽은 판 `revision`과 `answer: Result<Reconverted, ReconvertRefusal>`이다(둘 다 `hbs_plan`의 것을 다시 내보낸다). 패치는 그 판에만 맞고, 그새 바뀐 문서는 `Documents::edit`이 `StaleBase`로 거부한다. 열리지 않은 문서는 `UnknownDocument`, 테스트 파일이 아니면 `Unavailable(NotThisKind)`, 레지스트리를 쓸 수 없으면 그 이유의 `Unavailable`이다. 사건을 내지 않는다. `reconvert_refusal_text(refusal, lang)`은 거부의 글이다: 슬롯의 행마다 `<줄> · Cannot convert (<이유>: <세부>) · <원문>`(한 줄에 하나), `hold` 줄은 `쓸 수 없음(hold 줄은 사람이 지울 때까지 남음)`, 다른 줄은 `쓸 수 없음(변환 안 된 줄이 아님)`.
- **실행 입력.** `RunInputsReason::Draft { path, lines }`: 지금 판의 게시된 분석에 `unconverted` 줄이 있으면 `Analysis::run_inputs`는 저장 여부를 보기 전에 이것이다(저장해도 돌지 않으므로 `저장하고 실행`을 내지 않는다). 실행, 사전 점검, 계획 재생이 이 이유로 거부된다(ADR 0056 결정 8).
- 시험: `tests/csv_draft/mod.rs`의 `a_csv_is_read_as_a_draft_with_its_counts_and_its_words`(엄격 바이트, 이유별 수, 두 언어의 요약, 초안이 없는 CSV와 `.hbt`), `a_drafts_lines_are_published_with_their_fix_and_refuse_its_run`(자리 줄과 원문, `ConvertAgain`과 `hold`의 `NoFixFunction`, `Draft` 실행 입력, 대응표를 고치기 전의 거부와 고친 뒤 그 슬롯과 `uses` 줄만 바뀜).

## UXR-L2 · 한 글 문과 원문 표지 (꾸러미 UXR-L2, ADR 0070)

- **한 글 문 없음.** 제품 코드에 `LocalizedText::same`도 `String`을 `LocalizedText`로 바꾸는 암묵 변환도 없다. 예제 만들기(`example.rs`)의 시스템 원인은 `{경로} · {io_text_in}`이고, 새 프로젝트의 시작 테스트가 UTF-8이 아니면 `{파일} · UTF-8이 아님` / `{file} · Not UTF-8`이다(앞에는 두 언어에 같은 `{파일} · UTF-8`).
- **진단.** 이 크레이트가 짓는 지적(`dut-profile-unknown`, `profile-chain-unresolved`, 텍스트 층의 `toml-syntax`)은 `Diagnostic::paired`로 짓는다(앞에는 구조체 리터럴로 한국어를 `message`에, 영어를 `translation`에 두었다). `message_in`의 글은 같다. `message` 필드를 바로 읽으면 이제 영어다.
- **원문 표지.** 표지는 `hbs_schema::language::RawSource`에서 읽는다. 텍스트 층의 TOML 해석기 글은 `해석기 원문` / `Parser raw text` 뒤다. 실행 입력의 import 읽기 실패(`ImportTarget::Unreadable`)의 세부는 시스템의 글이거나 읽는 쪽과 닫힘이 한 언어로 쓴 한도의 글이다. 타입이 어느 쪽인지 말하지 않아 낸 쪽을 이름 붙이지 않은 표지 `원문: {detail}` / `Raw text: {detail}` 뒤에 그대로 싣는다.
- **시험.** `tests/analysis/text.rs`가 텍스트 층 지적의 두 언어 표지를 본다. `tests/derived/fu_lim.rs`, `tests/adopt/mod.rs`가 새 영어 표지 `OS raw text`를 본다.

## 꾸러미 UXR-L3: 시스템의 글의 운영체제 표지

[`ux.md`](../spec/ux.md) 1절의 「시스템의 글은 원문이다」와 13.1절의 이 크레이트 몫이다(판정 UXR-W의 「UXR-L2」 2).

- **`document_words::system_text_in(lang, failure)`.** 제품의 글 안에 서는 시스템의 글이다: 운영체제의 오류 코드와 글이 있으면 `운영체제 원문: {앞뒤 공백을 지운 글}` / `OS raw text: {text}`(표지는 `hbs_schema::language::RawSource::Os`의 선언), 그 밖은 `io_text_in`과 같다(`시스템 오류 {code}`, `시스템의 글 없음`. 제품의 낱말이라 표지가 없다).
- **`SystemWords`와 `…_with`, 표지 없는 꼴.** 꾸러미 UXR-FIN이 지웠다(아래 「꾸러미 UXR-FIN」).
- **이 크레이트가 짓는 글.** 표지 붙은 꼴로 바꿨다: 예제 만들기(`example.rs`), 만든 파일(`made.rs`), 새 프로젝트 자리(`new_project/place.rs`), 실행 묶음(`suite.rs`), 벤치 로컬 층 저장(`bench_local.rs`), 시나리오 파일 쓰기(`scenario_file.rs`), 설정 항목 쓰기(`setup_write.rs`).
- 시험: `src/document_words.rs`의 `the_systems_text_is_marked_inside_a_product_text`(두 언어의 표지, 제품 낱말에는 표지 없음, 짜인 원인의 `…_with`와 옛 이름).

## 꾸러미 UXR-TEST: 색인한 바이트의 다이제스트

- `ProjectSnapshot::saved_digest(entry) -> Option<&Digest>`: 테스트 색인이 그 파일의 테스트를 읽은 저장된 바이트의 SHA-256(`hbs_files::digest`). 테스트를 아직 읽지 않았거나 읽지 못했으면 `None`이다. 탐색의 마지막 판정이 기록의 입력 다이제스트와 견준다(`현재` / `낡음`).

## 꾸러미 UXR-NAV: 선언으로 가기, 프로젝트 찾기, 자리로 가기 (계약 변경 UXR-C2, ADR 0071의 결정 3, `ux.md` 4.9)

### 27.50 선언으로 가기

- `Analysis::declaration(id, base, offset, cx) -> Result<DeclarationRequest, AnalysisError>`: 완성(27.33)과 같은 길이다. 그 판의 분석이 돌면 그 답에 붙어 기다리고, 아니면 곧 배경에서 답한다. 답은 `AnalysisEvent::Declaration(Arc<DeclarationAnswer>)` 하나다(`request`, `document`, `revision`, `offset`, `context`, `declaration`). 거절은 완성과 같다(`UnknownDocument`, `StaleBase`, `.hbt`가 아니면 `Unavailable(NotThisKind)`, 레지스트리를 쓸 수 없으면 그 이유).
- 답은 그 판의 글을 분석과 같은 입력(들여온 파일의 저장된 바이트, 문맥의 DUT 프로필과 절차 파일, 팩 그룹: `hbs_plan::assemble`)으로 결합하고 `hbs_plan::name_uses`의 캐럿 아래 이름을 본다. 캐럿이 이름 안이나 바로 뒤에 있으면 그 이름이다.
- `Declaration`: `Found { kind, name, place }`(`DeclarationPlace { path, text, line }`: 읽은 파일, 그때의 글, 1부터의 줄. 조립이 `Navigator::request_line`으로 열린 문서의 그 줄을 찾는다), `Missing { kind, name, why: PlaceMissing }`(선언은 찾았고 자리를 모름: `NoPath`, `NotInProfile`), `NoDeclaration`, `NeedsProfile { kind, name }`, `Unknown { kind, name, range, candidates }`(`DeclaredCandidate { name, place }`, `hbs_plan::declared_names`의 차례 그대로), `Unavailable(LayerReason)`(들여올 경로가 유니코드가 아님, 팩 그룹, 고른 프로필을 읽지 못함).
- 프로필의 자리는 항목을 쓴 층의 파일(`LoadedProfile::layer_of(DutProfile::source_of(item))`)을 사슬의 바이트에서 다시 TOML로 읽고 키를 따라간 키의 줄이다. 조상이 쓴 값은 조상의 파일이다.
- `PackGroupFile.path: Option<Arc<Path>>`: 팩의 자리와 폴더에 매니페스트의 `file`을 이은 경로(선언으로 가기가 연다). 자리를 모르는 팩은 `None`이고 답은 `Missing(NoPath)`다.

### 27.51 프로젝트 찾기

- `ProjectSearch`(`Analysis::project_search()`, 프로젝트 검사와 같은 서비스 위의 엔티티): 사람이 부를 때만 하나가 배경에서 돈다. 새 요청과 `stop()`이 도는 것을 끝낸다. `snapshot() -> Arc<SearchSnapshot { phase, report, freshness }>`, 사건 `SearchEvent::Changed`.
  - `find_text(query, case_sensitive)`: 스캔이 나열하는 모든 파일(탐색의 규칙). 열린 문서는 편집기의 글(`SearchText::Editor`), 그 밖은 저장된 바이트를 문서를 여는 규칙으로 읽는다(`Disk`). 읽지 못한 파일은 이유와 함께 `skipped`(`SkipReason::NotRead`)이고 "일치 없음"으로 세지 않는다. 빈 검색어와 줄바꿈이 든 검색어는 `SearchRefusal::Query`.
  - `find_references(path, text, offset)`: 캐럿 아래 이름을 위처럼 결합하고(`NoName`, `NeedsProfile`, `Unknown(name)`, `Unavailable`이면 거절), 프로젝트 검사가 검사하는 테스트 파일(같은 목록, 같은 상한 `PROJECT_CHECK_FILES_MAX`, 따로 검사하지 않는 파일 제외)을 문맥의 프로필로 결합해 같은 선언(파일의 정규 경로와 선언한 이름, 또는 프로필의 자리)으로 풀리는 이름만 든다. `group` 줄은 들지 않는다. 결합하지 못한 파일(`NotBound`)과 풀리지 않은 이름이 있는 파일(`Unresolved`)은 그 수와 이유다.
  - `again()`: 마지막 결과의 찾기를 다시(같은 검색어, 같은 선언).
- `literal_matches(text, from, query, case_sensitive)`: 검색어를 글자 그대로 유니코드 스칼라마다 견주는 규칙(겹치지 않음, 대소문자는 한 스칼라의 소문자로 접음). 찾기 막대(`hbs_view_source`)와 프로젝트 찾기가 함께 쓴다. 정규식을 읽지 않는다.
- `SearchReport`: `query`, `root`, `key`(`ProjectCheckKey`), 파일 행(`SearchFile { path, relative, source, lines }`, 줄 `SearchLine { number, text, ranges }`), `lines`, `cut`, `skipped`, `left`(참조 찾기에서 상한을 넘은 테스트 파일 수), `scan`. 상한은 코드 상수 `SEARCH_LINES_MAX` 2000과 `SEARCH_FILES_MAX` 500이고 넘으면 `cut`이다.
- 신선도: 찾은 뒤 읽은 파일의 글이 바뀌거나 저장된 파일이 바뀌면 `낡음`(참조 찾기는 프로필과 레지스트리도). 몰래 다시 돌지 않는다. 다른 폴더는 결과를 버린다.

### `NavTarget::Position`

- `NavTarget::Position { line, column, expect }`: 1부터의 줄과 칸(유니코드 스칼라). 글에 없는 자리는 `TargetGone`이고 가까운 자리로 깎지 않는다. `expect`가 있으면 그 줄의 글이 그것이 아닐 때 그 줄로 가고 `찾은 뒤에 바뀐 줄`을 알린다(`hbs_view_source.md`의 「꾸러미 UXR-NAV」).
- 시험: `tests/search/mod.rs`(손 폴더와 일반성 회귀 프로젝트), `tests/registry/places.rs`(팩 그룹 파일의 경로).

## 꾸러미 UXR-WORK: UI 상태 판 2 (ADR 0071의 결정 5, `ux.md` 1, 2.1.1 「캐럿과 스크롤의 복원」, 2.1.3 「펼침의 저장」)

ADR 0071 「결과」의 「안고 가는 것」의 UI 상태 파일의 꼴이 이 절이다. 27.8의 글은 판 2로 읽는다: 아래에 적은 것 밖의 멤버와 규칙은 그대로다.

- **판 2.** `UI_STATE_VERSION`은 2다(지금은 3이다: 「꾸러미 UXR-W3M」). **판 1의 파일은 다른 판**이다: 27.8의 4대로 `Rejected { reason: Version { found: "1" } }`이고, 받지 않은 파일은 지금처럼 `ui-state.rejected-<n>.json`으로 옆에 옮겨지고 알림이 된다(`ux.md` 1 「알림의 글」의 `화면 상태 파일을 쓰지 않음: 모르는 판 1: 옮긴 자리 {경로}`). 창은 기본 배치로 뜬다. 옛 판을 조용히 옮겨 읽는 갈래는 없다. 판 1 안의 셸 배치 글도 판 1이었다(`hbs_shell.md`의 「꾸러미 UXR-WORK」).
- **새 값.**
  - `SessionState::places: Vec<DocumentPlace>`: 열린 문서마다의 캐럿과 스크롤. `DocumentPlace { path, line, column, top_line }`, 줄과 칸은 1부터, 칸은 유니코드 scalar다. 한 경로는 한 번, `SESSION_TABS_MAX`개까지.
  - `UiState::expansions: Vec<TreeExpansion>`: 탐색의 펼침. `TreeExpansion { folder, rows }`, 가장 최근 폴더가 먼저, 한 폴더는 한 번, `EXPANSION_FOLDERS_MAX`(= `RECENT_FOLDERS_MAX`, 10)개까지. `rows`는 탐색이 짓는 글이고 여기서는 뜻을 읽지 않는다(배치 글과 같은 길), `EXPANDED_ROWS_MAX`(512)개까지.
  - `UiState::columns: ColumnWidths { results_history, run_summary }`: 끌어 바꾼 열 폭. 기본 UI 크기의 DIP 정수이고(패널이 열 폭을 주는 단위), 끌지 않은 열은 `None`이다. 1 이상 `COLUMN_WIDTH_MAX`(65536) 이하.
  - 상수와 값은 모두 [출발점]이고 `UiState`는 여전히 `Eq`다.
- **글의 꼴(판 2).** 27.8의 2의 차례에서 `session`은 `choices`(빈 목록이면 쓰지 않음) 뒤에 `places`를 늘 쓴다(원소는 `path`, `line`, `column`, `top_line`). 최상위는 `session` 뒤에 `expansions`(원소는 `folder`, `rows`)와 `columns`(`results_history`, `run_summary`, 없는 값은 `null`)를 늘 쓴다. 손으로 쓴 예는 시험의 자료 파일 `surface/contract27/ui_state/v2.json`(`v1.json`에서 고침)이다.
- **읽기(판 2).** 27.8의 3에 더해: `places`, `expansions`, `columns`(와 그 두 멤버)가 없으면, 줄·칸·첫 줄이 0이면, 한 경로의 자리나 한 폴더의 펼침이 두 번이면, 상한을 넘으면, 열 폭이 0이거나 상한을 넘거나 정수가 아니면 `Malformed`다. 첫 단계의 `version` 읽기는 이제 JSON 객체만 받는다: 배열(`[2]`)은 판이 아니라 `Malformed`다(판 2에서 그 글이 `Version`으로 읽히던 빈틈을 막았다).
- 왕복 속성(위 「보장」)은 판 2의 값에도 그대로다.
- 시험: `tests/surface/contract27/ui_state.rs`와 그 자료 파일(판 2의 글, 다른 판 다섯 가운데 판 1, 새 멤버의 거절 다섯), `tests/ui_state/mod.rs`(`version_1.json`의 파일이 옆으로 옮겨짐), `tests/fx_auth`(판 2의 `choices`).

## 꾸러미 UXR-FIN: 표지 없는 시스템의 글을 지움, 선언된 이름에서 고르기

- **`document_words`의 꼴은 하나다.** 시스템의 글은 늘 운영체제의 표지 뒤에 선다. 남은 공개 함수:
  - `system_text_in(lang, failure)`: 운영체제의 코드와 글이 있으면 `운영체제 원문: {앞뒤 공백을 지운 글}` / `OS raw text: {text}`, 글이 비면 `시스템 오류 {code}`, 코드가 없으면 `시스템의 글 없음` / `No system text`(판정 J85. 제품의 낱말에는 표지가 없다).
  - `open_error_system_text_in(lang, error)`, `save_cause_system_text_in(lang, error)`, `save_cause_system_text_with_paths(lang, error, show)`, `step_cause_system_text_with_paths(lang, step, failure, leftover, show)`, `create_failed_system_cause_in(lang, failure)`: 짜인 원인. 시스템의 글은 모두 `system_text_in`으로 말한다(남은 임시 파일의 글도).
  - 지운 것: `io_text_in`, `open_error_text_in`, `open_error_text_with`, `save_cause_text_in`, `save_cause_text_with_paths`, `save_cause_text_with`, `step_cause_text_in`, `step_cause_text_with_paths`, `step_cause_text_with`, `create_failed_cause_in`, `create_failed_cause_with`, `SystemWords`.
- **옮긴 자리.** `analysis.rs`의 프로젝트 파일 고장(`ProjectFileProblem::Unreadable`)도 표지 붙은 꼴이다: `{경로}: 운영체제 원문: {글}`. 뷰(`hbs_view_bench`, `hbs_view_dut`, `hbs_view_problems`, `hbs_view_run`, `hbs_view_settings`)와 조립(`hbstudio`의 `assembly_work.rs`)도 표지 붙은 꼴만 쓴다.
- **`FixState::ChooseDeclared(ByteRange)`.** 풀리지 않은 이름의 빠른 수정 `선언된 이름에서 고르기…`(`ux.md` 4.9 「빠른 수정」): 심각도 `unresolved`인 지적의 범위에, 결합이 선언에 잇지 못한 이 문서의 이름(`hbs_plan::name_uses`의 `Declared::Unknown`)이 있고 그 종류의 선언된 이름이 하나라도 있으면(`hbs_plan::declared_names`) 그 지적의 수정이다. 값은 그 이름의 바이트다. 레지스트리 층의 지적은 프로필 없는 결합으로, 벤치 층의 지적은 프로필과 묶인 결합으로 본다. 선언된 이름이 없으면 지적의 상태는 그대로다(수정이 없다). 후보와 그 자리는 고를 때 `Analysis::declaration`(그 이름의 첫 바이트)이 준다. 앱은 이름을 고르지 않는다.
- **시험.** `src/document_words.rs`의 `a_cause_is_the_marked_systems_text_or_the_products_words`, `a_composed_cause_marks_each_systems_text`. `tests/derived/layers.rs`의 프로젝트 파일 고장(두 언어의 표지). 빠른 수정은 `hbstudio`의 `uxr_nav::the_quick_fix_of_an_unresolved_call_lets_the_person_choose_a_declared_name`. `hbs_cli`의 `tests/language_sources/`의 `the_systems_text_is_never_bare`(지운 이름을 어느 크레이트가 부르거나 `document_words.rs`가 다시 정의하면 실패, 손 목록 없음).

## 꾸러미 UXR-FIN2: 프로젝트 찾기의 읽기 실패 표지, 지적의 글

- 열린 폴더 위로 프로젝트 파일을 찾다가 읽지 못한 이유(`FindProjectError::Read { path, detail }`, 층의 이유 「프로젝트 파일」)는 운영체제 원문 표지 뒤에 선다: `{경로}: 운영체제 원문: {글}` / `{path}: OS raw text: {text}`(`ux.md` 13.1. 전에는 표지가 없었다).
- 검토의 바뀐 지적과 분석의 새 지적을 견줄 때(`analysis.rs`, `analysis/review_delta.rs`) 지적의 두 언어 글을 견준다(`Diagnostic::words`. 지적의 글은 이제 비공개다, `hbs_schema.md`의 「꾸러미 UXR-FIN2」).
- 시험: `tests/derived/layers.rs`의 표지 붙은 두 언어.

## 꾸러미 UXR-W3M: 프로젝트 단위의 중단점, 켜고 끄기, UI 상태 판 3 (계약 변경 UXR-C4, ADR 0072의 묶음 M)

화면의 규칙은 `ux.md` 7.1절 「중단점 목록」과 7.2절 「중단점의 유지와 켜고 끄기」, 모음의 규칙은 `hbs_debug.md`의 「계약 변경 UXR-C4」와 「꾸러미 UXR-W3M」이다.

```rust
// breakpoints/kept.rs
pub struct KeptBreakpoint { pub line: u32, pub text: Arc<str>, pub on: bool }       // 줄은 1부터, 글은 줄바꿈 없는 그 줄
pub struct KeptFile { pub file: Arc<Path>, pub breakpoints: Arc<[KeptBreakpoint]> } // 정규 경로
pub struct KeptBreakpointsChanged;                                                  // Documents의 사건
// Documents
pub fn breakpoint_folder(&self) -> Option<&Arc<Path>>;
pub fn keep_breakpoints_of(&mut self, root: Option<Arc<Path>>, kept: Vec<KeptFile>, cx);
pub fn folder_breakpoints(&self) -> Vec<KeptFile>;
pub fn kept_files(&self) -> Vec<KeptFile>;
pub fn document_at(&self, file: &Path) -> Option<DocumentId>;
pub fn kept_version(&self) -> u64;
pub fn set_breakpoint_enabled(&mut self, id: DocumentId, line: LineId, on: bool, cx) -> Result<(), BreakpointError>;
pub fn remove_kept_breakpoint(&mut self, file: &Path, at: usize, version: u64, cx) -> Result<(), BreakpointError>;
pub fn set_kept_enabled(&mut self, file: &Path, at: usize, on: bool, version: u64, cx) -> Result<(), BreakpointError>;
pub fn clear_kept_breakpoints(&mut self, version: u64, cx) -> Result<(), BreakpointError>;
pub fn kept_lines(file: &Path, kept: &[KeptBreakpoint]) -> Result<Vec<Option<usize>>, OpenError>; // 막는 함수
// Project
pub fn canonical_root(&self) -> Option<&Path>;
// BreakpointTarget에 Off, Kept. BreakpointBasis::capture는 CapturedBreakpoints를 내고 resolve가 받는다.
pub struct RunBreakpoints { /* 앞의 셋 */ pub kept: u64, pub lost: usize }
// UI 상태 판 3
pub const BREAKPOINT_FOLDERS_MAX: usize = 4;
pub const FOLDER_BREAKPOINTS_MAX: usize = 128;
pub const BREAKPOINT_TEXT_MAX: usize = 256;
pub struct FolderBreakpoints { pub folder: Arc<Path>, pub files: Vec<FileBreakpoints> }
pub struct FileBreakpoints { pub path: Arc<Path>, pub breakpoints: Vec<KeptBreakpoint> } // 폴더 안의 상대 경로
pub struct UiState { /* 앞의 것 */ pub breakpoints: Vec<FolderBreakpoints> }
```

1. **지키는 폴더.** `Documents`는 한 폴더의 중단점을 지닌다(`keep_breakpoints_of`의 정규 경로 `root`). 조립이 연 폴더의 훑기가 정규 경로를 놓으면(`Project::canonical_root`) 그 폴더의 UI 상태 몫을 주고, 다른 폴더가 열리기 전에 앞 폴더의 것을 `folder_breakpoints`로 거둔다. 폴더가 없으면 아무것도 지니지 않는다.
2. **닫을 때.** 그 폴더 안 문서의 탭이 닫히면 그 모음이 (줄 번호, 그 줄의 글, 켬·끔)으로 남는다. 줄은 그 파일에서 마지막으로 읽거나 쓴 글(`known`)에서 찾고, 저장하지 않은 줄이면 지금 글에서 찾는다(저장하지 않고 닫으면 파일에 그 줄이 없어 다시 열 때 `위치 잃음`이다). 다시 읽기가 잃은 중단점(`Breakpoint::Lost`)은 잃을 때의 줄 번호와 글로 남는다(`Entry::lost_places`). 폴더 밖 문서의 중단점은 열려 있는 동안만 있다.
3. **열 때(엄격한 다시 붙이기).** 남은 것은 그 줄 번호의 줄이 그 글과 바이트까지 같을 때만 그 줄에 `set`(꺼 둔 것은 `set_enabled(…, false)`)으로 들어간다. 아니면 남은 채로 있다(`kept_files`가 그 파일의 것으로 주고, 화면은 `중단점 위치 잃음`과 남은 줄 번호와 글을 보인다). 닮은 줄이나 같은 글의 다른 줄로 옮기지 않는다. 그 줄에 중단점이 이미 있으면 그대로다.
4. **켜고 끄기와 지우기.** `set_breakpoint_enabled`는 열린 문서의 모음의 그 줄을 그 자리에서 켜거나 끄고 `BreakpointChange` 하나를 낸다(F9처럼 편집·되돌리기·dirty가 없다). 남은 것은 자리(`at`)와 그것을 본 판(`kept_version`)으로 바꾸고 지우며, 판이 달라졌으면 `Stale`이고 아무것도 바뀌지 않는다. 남은 것이 바뀌면 `KeptBreakpointsChanged`다. `toggle_breakpoint`(F9)는 그대로 `clear` 아니면 `set`이라서 꺼 둔 줄에서는 지운다.
5. **디버그 실행과 계획 재생.** `BreakpointBasis::capture`는 열린 입력 문서의 모음에 더해 열리지 않은 입력 파일(`RunInputs::script_paths`의 1번부터)의 켜진 남은 것을 잡는다. `resolve`(배경 실행기)는 그 파일을 읽어 계획의 다이제스트와 같은지 보고(다르면 `Stale`) 3의 규칙으로 붙여 `resolve_breakpoints`로 푼다. 꺼 둔 것은 엔진에 가지 않는다(`Resolution::Off`는 노드가 없다). 서 있지 않은 켜진 것의 수가 `RunBreakpoints::lost`다(열린 입력 문서의 `Lost`와 붙지 않은 켜진 남은 것, 닫힌 파일에서 붙지 않거나 읽지 못한 것). `current`는 남은 것의 판도 견준다.
6. **목록의 몫.** `BreakpointTarget::Off`(꺼 둠: 풀지 않는다), `BreakpointTarget::Kept`(열리지 않은 파일의 켜진 것으로 그 줄에 서 있음: 실행이 쓸 때 풀린다). `BreakpointRow::shown`은 계획이 없을 때 꺼 둔 행을 `Off`로 보인다(확인을 기다리지 않는다). `kept_lines`는 열리지 않은 파일을 읽어 남은 것마다 서 있는 줄을 준다.
7. **UI 상태 판 3.** `UI_STATE_VERSION`이 3이다. 판 2 이하의 파일은 27.8의 4대로 받지 않고 옆으로 옮기고 알린다. 새 멤버 `breakpoints`는 늘 쓰고 아무것도 없으면 `[]`다. 원소는 `folder`(연 폴더 그대로), `files`(원소는 `path`: 폴더 안의 상대 경로를 `/`로 이은 것, `breakpoints`: 원소는 `line`, `text`, `on`)의 차례다. 읽을 때 `Malformed`인 것: 폴더가 `BREAKPOINT_FOLDERS_MAX`보다 많음, 한 폴더가 두 번, 한 폴더의 중단점이 모든 파일을 합쳐 `FOLDER_BREAKPOINTS_MAX`보다 많음, 한 폴더 안에 한 파일이 두 번, 경로가 상대 경로가 아님(빈 마디, `.`, `..`, `\`, `:`), 줄이 0, 글이 `BREAKPOINT_TEXT_MAX` 바이트보다 길거나 줄바꿈을 지님, 모르는 멤버. 상한은 쓰는 쪽의 의무다(27.8의 2): 조립은 폴더마다 차례대로 128개까지, 글이 256 바이트 이하인 것만 쓴다. 그 밖의 중단점은 앱이 끝날 때까지만 있다(이름 붙은 한계, `hbstudio.md`의 「꾸러미 UXR-W3M」). 손으로 쓴 예가 시험의 자료 파일 `surface/contract27/ui_state/v3.json`이다.
8. **시험.** `tests/run_inputs/uxr_w3m.rs`(닫고 다시 열기, 줄이 바뀐 파일의 `위치 잃음`과 옮기지 않음, 다시 읽기가 잃은 것의 줄과 글, 폴더 밖, 폴더의 중단점과 다시 붙이기, 켜고 끄기와 꺼 둔 줄의 F9, 닫힌 입력 파일의 남은 것이 디버그 실행의 노드가 되고 꺼 둔 것과 서 있지 않은 것은 되지 않음), `tests/surface/contract27/ui_state.rs`(판 3의 손 글, 판 1·2의 거절, 새 `Malformed` 열 줄, 세 상한), `tests/ui_state/mod.rs`(`a_version_2_file_is_kept_aside_since_version_3`: 판 2 파일이 옆으로 옮겨지고 그 바이트가 그대로이며 다음 저장이 판 3을 씀).

## 꾸러미 UXR-W3H: 벤치 설정 마법사의 두 층, 더하기, 쓰기, 실린 템플릿 (계약 변경 UXR-C4, ADR 0072의 묶음 H)

쓴 글의 성질은 `hbs_bench.md`의 「계약 변경 UXR-C4」, 화면은 `ux.md` 2.3절과 `hbs_view_bench.md`의 「꾸러미 UXR-W3H」다. 위 「벤치 설정의 두 파일 쓰기」를 대신한다.

```rust
pub struct SetupDevice { pub name: Name, pub driver: TypeName, pub address: Option<String>, pub expect: Vec<(Name, String)> }
impl BenchSetup {
    pub fn check(&self, ready: &RegistryReady, lang: Language) -> Result<(), String>;      // 이 PC 값 없이
    pub fn compose(&self, ready: &RegistryReady, lang: Language) -> Result<SetupTexts, String>;
}
pub struct SetupTexts { pub dut_file, pub dut, pub bench_file, pub bench, pub local_file, pub local: String }
impl SetupTexts { pub fn plan(&self, folder: &Path) -> SetupPlan; }                        // 세 새 파일
pub struct SetupPlan { pub files: Vec<SetupFile>, pub raised_schema: bool }
pub struct SetupFile { pub path: PathBuf, pub kind: SetupFileKind, pub text: String, pub change: SetupFileChange }
pub enum SetupFileKind { DutProfile, Bench, BenchLocal }                                    // label_in: DUT 프로필 · 벤치 파일 · 벤치 로컬 층
pub enum SetupFileChange { New, Changed { before: String, lines: Vec<SetupDiffLine> } }
pub struct SetupDiffLine { pub removed: bool, pub line: usize, pub text: String }        // display(): `- {n}: {글}`, `+ {n}: {글}`
pub fn line_diff(before: &str, after: &str) -> Vec<SetupDiffLine>;
pub struct BenchAddition { pub dut_path, pub dut_text, pub bench_path, pub bench_text, pub local_path, pub local_text: Option<String>, pub device: SetupDevice, pub roles: Vec<SetupRole> }
impl BenchAddition { pub fn plan(&self, ready: &RegistryReady, lang: Language) -> Result<SetupPlan, String>; }
pub struct ExistingBench { pub name: Name, pub schema: i128, pub devices: Vec<Name>, pub wired: Vec<Name> }
pub fn existing_bench(bench: &str, lang: Language) -> Result<ExistingBench, String>;
pub fn device_there(name: &Name, lang: Language) -> String;                               // 쓸 수 없음(이미 있는 장비 {이름})
pub fn role_wired(name: &Name, lang: Language) -> String;                                 // 쓸 수 없음(이미 배선된 역할 {역할})
pub struct AdditionTexts { pub dut: String, pub bench: String, pub local_path: PathBuf, pub local: Option<String> }
pub fn read_addition_texts(dut: &Path, bench: &Path, given: &[(PathBuf, String)]) -> Result<AdditionTexts, LocalizedText>;
pub fn gitignore_lists_local_layer(root: &Path) -> Result<bool, LocalizedText>;
pub fn read_templates(place: &Path) -> Result<TemplateShelf, LocalizedText>;              // TEMPLATE_FOLDERS_MAX = 256
pub struct TemplateShelf { pub templates: Vec<ShippedTemplate>, pub unreadable: Vec<(Arc<Path>, LocalizedText)> }
pub struct ShippedTemplate { pub folder: Arc<Path>, pub pack: TypeName, pub drivers: Vec<TemplateDriver> }
pub struct TemplateDriver { pub id: TypeName, pub implements: Vec<TypeId>, pub transports: Vec<Name> }
pub fn pack_state_text(state: PackState, lang: Language) -> &'static str;
impl PackPlaceInputs { pub fn with_templates(self, templates: Arc<Path>) -> Self; pub fn templates(&self) -> Option<&Arc<Path>>; }
impl Registries { pub fn templates_place(&self) -> Option<&Arc<Path>>; pub fn project_pack_place(&self) -> Option<PathBuf>; }
impl LocalSection { pub fn driver_of(&self, device: &Name) -> Option<&TypeName>; }
pub struct AppPlaces { /* 앞의 것 */ pub templates: Arc<Path> }                             // 실행 파일 옆 `templates`
```

- **새 벤치의 세 글.** `compose`는 DUT 프로필(앞과 같은 바이트), 공용 층 `schema = 2`(`name`, 장비마다 `[device.<이름>]`과 `driver`, `[wiring]`), 로컬 층 `schema = 1`(`bench`, 장비마다 `address`, 적었으면 `expect`)이다. 주소 없는 장비가 있으면 `쓸 수 없음(장비 {이름}의 이 PC 주소 없음)`이다. 세 글을 엔진의 판독기로 읽고(`decode_dut_profile`, `decode_bench`, `decode_bench_local`, `layer_bench`), 공용 층의 장비에 주소나 기대 신원이 있으면, 합친 값에서 주소나 기대 신원이 로컬 층의 것이 아니면, 주소를 그 전송의 주소로 읽지 못하면 거부한다. 같은 입력은 화면 언어와 상관없이 같은 바이트다. `check`는 주소 없이 앞 두 글만 짓고 판독한다(마법사의 역할 걸음).
- **더하기.** `BenchAddition::plan`은 건드린 줄만 바꾼다(`hbs_files::patch`의 범위 패치와 같은 규칙): 공용 층의 `schema = 1`이면 그 값만 `2`로(`patch_set_value`, `raised_schema`), `[wiring]` 머리 줄 바로 앞에 `[device.<새 장비>]`와 `driver` 줄과 빈 줄, `[wiring]`의 마지막 짝 줄 뒤에 역할마다의 줄(`patch_insert_key`). `[wiring]`이 없으면 끝에 장비와 `[wiring]`을 붙인다. 머리 없는 `wiring`(인라인 표 같은 것)은 `쓸 수 없음(벤치 파일을 이 자리에서 고칠 수 없음 · …)`이다. 로컬 층은 있으면 끝에 그 장비의 표를, 없으면 새 파일이다. DUT 프로필은 새 역할의 표와 그 한계·레일의 표를 끝에 붙인다. 줄바꿈은 그 글의 것(CRLF 글이면 CRLF)이다. 거부: 이미 있는 장비, 이미 배선된 역할(덮어쓰기 없음), DUT 프로필에 이미 있는 한계·레일 이름(`쓸 수 없음(DUT 프로필에 이미 있는 한계 {이름})`, 레일도 같다), 이미 있는 역할이 다른 타입이거나 무엇을 더 선언하는 경우(`쓸 수 없음(DUT 프로필에 이미 있는 역할 {역할})`. 같은 타입이고 더 선언하는 것이 없으면 배선만 더하고 프로필은 그대로다). 고친 세 글을 판독해 새 장비의 성질 1~3과 장비·배선의 수(있는 것 + 새 것)를 본다. 바뀌는 파일은 `Changed { before, lines }`이고 바뀌지 않는 DUT 프로필은 편집안에 없다.
- **줄 비교.** `line_diff`는 Myers의 최단 편집이다. 줄 합이 8000을 넘거나 편집이 2000을 넘으면 앞 글 전체를 지우고 뒤 글 전체를 더한 것으로 보인다(벤치 파일은 그보다 훨씬 작다).
- **쓰기(`SetupWrite::new(documents, plan)`).** 새 파일은 `Documents::create`, 고치는 파일은 `Documents::open`(열려 있으면 그 문서)이다. 모든 파일의 문서가 생긴 뒤 같은 전경 갱신에서 대어 본다: 만든 문서는 비고 편집이 없어야 하고, 연 문서는 저장 안 된 편집이 없어야 하며(`쓸 수 없음(저장 안 된 편집 {경로})`) 글이 편집안의 `before`와 바이트까지 같아야 한다(`편집안을 지은 뒤 파일이 바뀜`). 하나라도 실패하면 어느 파일도 바꾸지 않는다. 그 뒤 파일마다 바뀐 바이트만의 패치 하나를 한 편집 걸음으로 넣고 저장한다. `states_in`은 파일마다(편집안 차례)이고 `Saved { files }`는 모든 파일이 저장된 뒤다. 경로는 절대 경로여야 한다(`파일의 절대 경로 필요`).
- **읽기.** `read_addition_texts`는 DUT 프로필과 공용 층을 입력 한도(`DutLayer`, `Bench`)로 읽고 로컬 층은 `BenchLocal`로(없으면 `None`) 읽는다. `given`에 있는 경로는 그 글(열린 문서의 글)을 쓴다. `gitignore_lists_local_layer`는 프로젝트 뿌리의 `.gitignore`에 줄 `*.bench.local.toml`이 글자 그대로(CR 하나는 줄 끝) 있는지만 본다. 파일이 없으면 `Ok(false)`다. 쓰지 않는다.
- **실린 템플릿.** `read_templates`는 앱 폴더 `templates`의 폴더마다 `pack.toml`을 매니페스트 한도로 읽어 `decode_manifest`로 해석한다(폴더 이름 차례). `pack.toml`이 없는 폴더는 템플릿이 아니고, 읽지 못한 매니페스트는 `unreadable`에 이유와 함께 남는다. `of_type(kind)`는 그 타입을 구현한다고 선언한 드라이버의 템플릿이다. 레지스트리의 읽기는 템플릿 자리를 읽지 않는다: 자리는 `PackPlaceInputs::with_templates`로 받아 `Registries::templates_place`로 마법사에 줄 뿐이다.
- **시험.** `tests/bench_wizard`: `a_new_bench_is_written_in_two_layers_with_the_address_local`(손 기준 `fixtures/s16/bench_wizard/new`, 두 언어, `layered.cases`), `a_device_added_to_a_bench_changes_only_its_lines`(`add`, `add-layered`, 줄 비교), `an_addition_refuses_a_device_or_role_that_is_there`, `the_plan_is_written_as_shown_and_only_over_the_text_it_was_made_from`(저장 안 된 편집, 바뀐 파일, 그대로인 글), `the_gitignore_line_is_read_as_written`, `the_templates_are_read_from_their_manifests`. `src/bench_setup.rs`의 `the_line_comparison_names_each_changed_line_once`.

## 꾸러미 UXR-T1: 실행이 읽은 글 (`ux.md` 7.2 「멈춘 까닭」)

```rust
impl RunTextSources {
    pub fn capture(documents: &Documents, inputs: impl IntoIterator<Item = (Arc<Path>, Digest)>) -> RunTextSources;
    pub fn read(self) -> RunTexts;   // 막는다: 배경 실행기에서
}
impl RunTexts { pub fn text(&self, digest: &Digest) -> Option<&Arc<TextDocument>>; pub fn line(&self, step: &StepRef) -> Option<&str>; }
```

- 실행 입력 가운데 테스트와 그룹 파일(`.hbt`)의 글을 다이제스트로 지닌다. 열린 문서의 글이 먼저고, 없으면 디스크의 파일이다. 바이트의 다이제스트가 실행의 것과 같은 글만 그 실행의 글이다: 고친 문서나 바뀐 파일은 아무 글도 주지 않는다.
- `line`은 그 줄의 글에서 앞뒤 공백을 뺀 것이다. 글이나 줄이 없으면 `None`이다.
- 시험: `hbs_view_run`의 `tests/run/uxr_t1.rs`의 `the_expected_source_is_the_runs_and_never_a_later_text`.
