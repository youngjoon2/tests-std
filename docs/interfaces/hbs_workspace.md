# 접점 45와 27: 작업공간 서비스 (`hbs_workspace`)

계약 45(문서 부분)와 계약 27(작업공간 서비스 전체)의 설명 문서다. 1절부터 10절까지가 계약 45이고, 계약 27은 끝의 "계약 27 행 a 추가" 절부터다. 구현, fixture, 시험은 `crates/hbs_workspace/`에 있다.

- 크레이트: `hbs_workspace`. 모델 계층이다: gpui를 쓰되 그리지 않는다. 일반 의존은 `gpui`(`gpui_platform` 없이), `hbs_text`, 그리고 계약 27 행 a부터 `hbs_files`, `hbs_schema`, `serde`(기능 `derive`), `serde_json`이다(27.1). 시험에서만 `gpui`의 `test-support`, `hbs_text`의 `fixtures`, `hbs_testkit`을 쓴다. 새 외부 크레이트는 없다. `windows` 크레이트는 쓰지 않는다(아는 폴더의 호출은 `hbs_files`의 것이다, S2-CG 계획 OD-43).
- 하는 일: 문서 파일을 열고, `hbs_text::TextBuffer`로 고치고 되돌리고 다시 하고, 저장하고, 닫는다. 문서마다 불변 스냅샷을 주고 바뀐 것을 사건으로 알린다. 파일은 `std::fs`로 gpui의 배경 실행기에서 읽고 쓰고, 결과는 전경에서 적용한다. 계약 27이 더하는 것: 새 문서, 덮어쓰기, 다시 읽기, 연 폴더와 그 훑기, 작업공간 상태(DUT 프로필, 벤치, 대상), 공유 선택과 이동, 설정, 시작 사이에 남기는 UI 상태, 그리고 뒤의 행에서 레지스트리 공급과 분석.
- 하지 않는 일: 언어를 해석하지 않는다(해석은 순수 크레이트가 하고 이 크레이트는 배경 실행기에서 부른다, 계약 27 행 b). 묻지 않는다(닫기 확인은 셸과 등록한 쪽의 일이다). 파일을 지켜보지 않고 스스로 다시 읽지 않는다. `hbs_ui`와 `hbs_shell`에 의존하지 않는다.
- 상태: 계약 45는 꾸러미 S1-G3이 본문을 채웠고 main에 병합되었다. 2절의 표면은 모두 동작한다. 구현의 자리와 시험은 9절에 있다. 계약 27은 세 행으로 들어온다(꾸러미 S2-CGb1 = 행 a, S2-CGb2 = 행 a2, S2-CGb3 = 행 b). 행 a의 표면과 그 자리는 27.2절과 27.11절에 있다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 문서, 판, 파일 IO는 이 크레이트의 몫이다 | 설계 11장 |
| 모델 서비스는 gpui entity이고 불변 `Arc` 스냅샷과 사건을 낸다. 스냅샷은 싸게 복제된다 | `quality-rules.md` RS-1, 설계 11장 |
| IO는 배경 실행기에서, 상태 변경은 전경에서만 한다. 글 편집은 전경에서 동기로 하고 그 비용은 여는 크기 한도가 묶는다 | `quality-rules.md` PF-3, `architecture/overview.md` 5절 |
| 바이트가 원천이고 그대로다. UTF-8이 아니면 명시적 오류다 | `architecture/overview.md` I1, `spec/ux.md` 4.7절 |
| 열기가 실패하는 경우는 셋이다: 읽지 못함, UTF-8이 아님, 한도를 넘음. 구문의 문제는 열기 실패가 아니다. 한도는 2 MiB이고 코드 상수다 | `quality-rules.md` ER-6, `spec/ux.md` 4.7절, 결정 GD-15 |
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

pub struct IoFailure { pub kind: std::io::ErrorKind, pub os_code: Option<i32>, pub message: String }
#[non_exhaustive] pub enum OpenError { NotAbsolute, Io(IoFailure), InvalidUtf8 { valid_up_to: usize, error_len: Option<usize> },
    TooLarge { bytes: u64, limit: u64 } }
#[non_exhaustive] pub enum EditFailure { UnknownDocument, StaleBase { base: Revision, current: Revision }, Text(EditError),
    NothingToUndo, NothingToRedo }
pub enum SaveStep { Compare, WriteTemporary, Replace }         // + Copy
#[non_exhaustive] pub enum SaveError { UnknownDocument, InProgress, ChangedOnDisk { disk: DiskVersion },
    Io { step: SaveStep, failure: IoFailure, leftover: Option<Leftover> }, NotInThisStage }   // 계약 27이 넓혔다(27.2)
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
    // 계약 27(27.3): create, save_with, reload, writes_running
}
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `DocumentId` | `Documents` 하나 안의 열린 문서 하나 | 서비스가 고른다. 한 `Documents`에서 다시 쓰이지 않는다(닫은 뒤에도). 같음과 해시만 있고 순서가 없다 |
| `OpenRequest` | `open` 한 번의 번호 | 한 `Documents`에서 다시 쓰이지 않는다. 같음과 해시만 있다 |
| `DOCUMENT_MAX_BYTES` | 여는 파일의 가장 큰 크기(바이트) | 2 MiB = 2 097 152. 설정이 아니다 |
| `IoFailure` | 실패한 파일 조작에 대해 시스템이 말한 것 | `kind`는 `std::io::Error::kind()`, `os_code`는 `raw_os_error()`, `message`는 그 오류의 글이다. 글은 계약이 아니다 |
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
8. 구문의 문제는 열기 오류가 아니다. 이 크레이트는 언어를 해석하지 않는다.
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
   2. 임시 파일(`SaveStep::WriteTemporary`): 대상과 같은 폴더에 새 파일을 배타적으로 만들고, 바이트를 쓰고, flush한다. 이름은 `.hbs-save-<프로세스 번호>-<서비스 안의 번호>.tmp`다. 그래서 남은 임시 파일을 알아볼 수 있다.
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
3. `DOCUMENT_MAX_BYTES`가 이 모두를 묶는다. 2단계의 측정 예가 한도 크기의 문서(`fixtures::doc_at_limit()`)로 R2를 잰다(GD-15).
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
| 파생한 스크립트, 계획, 검사. 레지스트리 공급 | 계약 27(작업공간 서비스 전체, 이 문서를 넓힌다) | 행 b와 그 물결 꾸러미 S2-G8, S2-G11 |
| 선택과 "위치로 이동" | 계약 27 | 행 a: `Navigator`(27.6) |
| 작업공간 상태(DUT 프로필, 벤치, 대상)와 설정 | 계약 27 | 행 a: `WorkspaceContext`(27.5), 설정 읽기(27.7). 설정 쓰기는 행 a2 |
| 프로젝트 폴더 훑기 | 계약 27 | 행 a: `Project`(27.4). 파일 종류와 테스트 색인은 행 a2 |
| 이름 없는 새 문서, 다른 이름으로 저장 | 계약 27 | 행 a: 경로를 먼저 고르는 새 문서(`create`, 27.3). 이름 없는 문서와 다른 이름으로 저장은 없다(OD-12) |
| 다시 읽기, "그래도 덮어쓰기", 파일 감시 | 계약 27(`ux.md` 4.7절: 화면이 필요하다) | 행 a: `reload`, 본 판만 덮어쓰는 `save_with`(27.3). 파일 감시는 없다 |
| 하드 링크를 한 문서로 보기(Win32의 파일 정체) | 계약 27, `windows` 크레이트와 함께 | 2단계에도 없다(OD-28) |
| 저장에서 파일의 속성과 권한을 지키기(Win32의 바꾸기 호출) | 사용자 파일이 그것을 필요로 할 때, 계약 27(GD-14 d) | 2단계에도 없다(OD-28) |
| 임시 파일을 지우지 못한 둘째 원인을 `SaveError`에 싣기 | 계약 27이 정한다(결정 11절 1번) | 행 a: `leftover`(3.7절 5번, 27.3) |
| 뷰가 `cx.observe`로 서비스를 지켜보기 | 계약 27이 정한다(결정 11절 3번) | 정했다: 사건만이다(OD-15, 27.9) |
| 오류의 사용자 글 | 그것을 보이는 층(2단계) | 조립의 글(계약 49). 이 크레이트는 `Display` 없는 값을 준다 |
| 창을 닫을 때 저장 안 된 문서, 열린 문서의 복원 | 2단계의 조립 계약(GD-20, GD-18) | 행 a: 열린 문서의 경로를 담는 UI 상태(27.8). 흐름은 계약 48과 49 |
| 한도 크기의 문서로 재는 R2 | 2단계의 측정 예(GD-15) | 바뀌지 않음 |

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
| `documents2`, `project`, `settings`, `ui_state`, `navigate` | 계약 27 1부의 동작 시험(27.10의 사례 목록) | S2-G3. 그때까지는 단계 표지를 보는 시험(27.11) |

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
    Io { step: SaveStep, failure: IoFailure, leftover: Option<Leftover> }, NotInThisStage }
pub struct CreateRequest(/* 비공개 */);                         // + Copy, Hash. 공개 생성자 없음
#[non_exhaustive] pub enum CreateError { NotAbsolute, NotInThisStage }
#[non_exhaustive] pub enum CreateFailure { Exists, ParentMissing, AlreadyOpen(DocumentId), Io(IoFailure) }
#[non_exhaustive] pub enum ReloadError { UnknownDocument, Saving, NotInThisStage }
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
#[non_exhaustive] pub enum ProjectError { NotAbsolute, NoFolder, NotInThisStage }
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
#[non_exhaustive] pub enum FolderError { Unavailable { os_code: i32 } }
pub const SETTINGS_FILE: &str = "settings.toml";
pub const SETTINGS_MAX_BYTES: usize = 1 << 20;                  // [출발점]
pub enum SettingKey { ClaudePath, CodexNodePath, CodexEntryPath, CopilotPath, ThemeMode, UiFontSize, ContentFontSize, CodexCliPath } // + Copy, Hash
impl SettingKey { pub const fn index(self) -> usize; pub const fn is_path(self) -> bool; }
pub const SETTING_KEYS: [(SettingKey, &str, u8); 8];           // (설정, 파일의 키, quality-rules.md 2의 번호)
pub const UI_FONT_DEFAULT: u32 = 16;  pub const CONTENT_FONT_DEFAULT: u32 = 15;
pub const FONT_PX_MIN: u32 = 12;  pub const FONT_PX_MAX: u32 = 24;
pub enum ThemeModeSetting { System, Light, Dark }               // + Copy, Hash
pub const THEME_MODE_WORDS: [(ThemeModeSetting, &str); 3];     // system, light, dark
pub const THEME_MODE_DEFAULT: ThemeModeSetting = ThemeModeSetting::System;
pub enum SettingValue { Mode(ThemeModeSetting), Px(u32), Path(Arc<str>) }
pub enum SettingFault { WrongType, OutOfRange { min: u32, max: u32 }, UnknownWord, NotAbsolutePath }
pub enum SettingState { Unset, Set(SettingValue), Invalid { raw: Arc<str>, fault: SettingFault }, Unknown }
#[non_exhaustive] pub enum WriteRefusal { Io(IoFailure), ChangedOnDisk }   // 행 a2가 Patch를 더한다
pub enum Stored { Yes, Writing, No(WriteRefusal) }
pub enum PathReason { Empty, Missing, NotAFile, Io(IoFailure), SettingError }
pub enum PathUse { NotAPathKey, NotChecked, Usable, Unavailable(PathReason) }
pub struct BrokenFile { /* 비공개 */ }                          // 같음은 언제나 참(27.7의 6)
impl BrokenFile {
    pub fn new(range: Option<ByteRange>, detail: impl Into<Arc<str>>) -> BrokenFile;
    pub fn range(&self) -> Option<ByteRange>;  pub fn detail(&self) -> &str;
}
pub enum SettingsFile { NoFolder(FolderError), NotRead, Missing, Read, Broken(BrokenFile), Unreadable(IoFailure), TooLarge { size: u64, limit: u64 } }
pub struct UnknownSetting { pub key: Arc<str>, pub raw: Arc<str> }
pub struct SettingsSnapshot { pub file: SettingsFile, pub changed_on_disk: bool, pub values: [SettingState; 8],
    pub stored: [Stored; 8], pub paths: [PathUse; 8], pub unknown: Arc<[UnknownSetting]> }   // + Send, Sync
pub enum SettingsEvent { Changed(Arc<SettingsSnapshot>) }
pub struct Settings { /* 비공개 */ }                            // impl EventEmitter<SettingsEvent>
impl Settings {
    pub fn new(folders: Result<AppFolders, FolderError>, cx: &mut Context<Self>) -> Self;
    pub fn snapshot(&self) -> Arc<SettingsSnapshot>;  pub fn reload(&mut self, cx: &mut Context<Self>);
}

// UI 상태(27.8)
pub const UI_STATE_FILE: &str = "ui-state.json";
pub const UI_STATE_MAX_BYTES: usize = 1 << 20;                  // [출발점]
pub const UI_STATE_VERSION: u32 = 1;
pub const RECENT_FOLDERS_MAX: usize = 10;  pub const SESSION_TABS_MAX: usize = 64;   // [출발점]
pub struct SessionState { pub folder: Arc<Path>, pub open: Vec<Arc<Path>>, pub active: Option<Arc<Path>> }
pub struct UiState { pub layout: Option<String>, pub layout_rejected: Option<String>,
    pub recent_folders: Vec<Arc<Path>>, pub session: Option<SessionState> }          // + Send, Sync
pub enum UiStateFault { TooLarge { size: u64, limit: u64 }, Version { found: Arc<str> }, Malformed { line: usize, column: usize } }
pub enum UiStateTextError { PathNotUnicode(Arc<Path>) }
pub enum UiStateLoad { NoFolder(FolderError), Missing, Loaded(UiState),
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
3. **판(`DiskVersion`).** 저장이 대상에서 찾은 파일의 판이다: 파일 바이트 전체의 다이제스트(`hbs_files::digest`, SHA-256)이거나 "파일 없음"이다. 같은 바이트는 같은 판이고, 빈 파일은 "파일 없음"이 아니다. 경로, 크기, 시각으로 판을 정하지 않는다. 비교 걸음은 기억한 바이트와 다를 때만 파일의 나머지를 끝까지 읽어 판을 낸다(행 a가 `save`에 이었다).
4. **다시 읽기(`reload`).** [OD-13] 파일을 배경 실행기에서 여는 규칙(3.1절: 크기 한도를 먼저, 그다음 UTF-8)으로 읽는다. 성공하면 버퍼가 그 바이트가 되고, 이것은 원인 `ChangeCause::Reload`의 **이력 한 걸음**이다: 문서가 열려 있는 동안 되돌리기로 그 전의 글을 되찾는다. `Changed`가 한 번 나오고 그 뒤에 `Reloaded { id }`가 나온다. 읽은 바이트가 "마지막으로 읽은 바이트"가 되므로 `dirty`는 거짓이다. 읽은 바이트가 지금 글과 같으면 글이 바뀌지 않으므로 이력 걸음과 `Changed`가 없고, `dirty`만 거짓이 된 스냅샷과 `Reloaded`가 나온다. 실패하면(3.1절의 열기 오류) `ReloadFailed { id, error }`이고 아무것도 바뀌지 않는다. 호출이 `Ok`이면 `Reloaded`나 `ReloadFailed`가 꼭 하나 뒤따른다. 저장이 도는 동안에는 `Err(Saving)`, 없는 id는 `Err(UnknownDocument)`이다.
   - 다시 읽기는 저장이 아니다: `Saved`를 내지 않는다. "저장됨"을 기다리는 쪽은 "`dirty`가 거짓이 됨"을 그 답으로 읽지 않는다(계약 48의 걸린 닫기, `hbs_shell.md` 48.6의 5).
5. **둘째 원인(`leftover`).** [OD-14] 3.7절 5번. 실패한 저장이 임시 파일을 지우지 못하면 `Io { step, failure, leftover: Some(Leftover { path, failure }) }`이다. `path`는 그 임시 파일(`.hbs-save-<프로세스>-<n>.tmp`), `failure`는 지우기가 실패한 원인이다. 임시 파일을 지웠거나 만든 적이 없으면 `None`이다. 시험은 실패한 두 걸음에서 `None`을 본다(`documents/save.rs`, 27.1). `Some`은 시험하지 않는다: 창 없는 시험이 서비스에 이음매 없이 지우기를 실패시킬 길이 없다(27.12의 확인할 것 5). 1단계가 디스크가 가득 찬 경우를 그렇게 적은 것과 같다(9절 끝).
6. **`writes_running`.** 결과 사건(`Saved`나 `SaveFailed`)이 아직 나오지 않은 저장의 수다. 모든 문서를 센다. 저장이 시작하면(`save`나 `save_with`가 `Ok`) 하나 늘고 그 결과 사건과 같은 갱신에서 하나 준다. 거절된 호출은 세지 않는다. 조립은 창을 닫기 전에 이것이 0이 되기를 사건으로 기다린다(계획 7.4의 6).
7. **그대로인 것.** 파일 감시가 없고, 요청 없이 다시 읽지 않고, 숨은 저장이 없다(3.9절, I9). 저장은 문서의 바이트를 그대로 쓴다. 3.11절의 사건 규칙에 새 사건이 든다: 요청마다 `Created`나 `CreateFailed`가 꼭 하나, 다시 읽기마다 `Reloaded`나 `ReloadFailed`가 꼭 하나다. 문서마다 `Created`가 처음이다.
8. **`move_lines`**는 행 a2다(계획 4.3의 6).

### 27.4 프로젝트

1. **상태.** `ProjectState`는 넷이다: `NoFolder`(연 폴더 없음), `Scanning { root, previous }`(훑는 중. `previous`는 같은 뿌리의 마지막 스냅샷이고, 처음 훑기이면 `None`), `Ready(스냅샷)`, `Failed { root, failure }`(뿌리를 나열하지 못함). `state()`는 바뀔 때까지 같은 `Arc`이고, 바뀔 때마다 `Changed(새 상태)`가 한 번 나온다. 쓰는 쪽은 `Scanning` 동안 `찾는 중`을 보이고 "폴더 없음"이나 "일치 없음"으로 보이지 않는다(FB-5, `ux.md` 2.1.3절).
2. **열기, 다시 훑기, 닫기.** `open_folder(root)`: 절대 경로가 아니면 `NotAbsolute`이고 아무것도 바뀌지 않는다. 그 밖에는 열린 폴더를 바꾸고, 상태가 곧바로 `Scanning`이 되고, 훑기가 끝나면 `Ready`나 `Failed`다. `rescan()`은 연 폴더를 다시 훑는다. 연 폴더가 없으면 `NoFolder`다. `close()`는 상태를 `NoFolder`로 하고 도는 훑기를 멈춘다. 걷기와 스냅샷 짓기(차례, 파일 목록)는 배경 실행기에서 돌고 다 지은 `Arc`만 전경에서 놓는다(PF-3).
3. **한 번에 하나.** 훑기는 한 번에 하나다. 도는 동안의 `open_folder`나 `rescan`은 취소 표지를 세우고(걷기가 항목마다 본다) 앞의 것이 멈춘 뒤에 시작한다. 그사이의 요청은 하나로 합쳐지고 마지막 요청이 이긴다. 멈춘 훑기의 결과는 지금 것으로 놓지 않는다(계획 G-10, I3).
4. **나열하는 것** [출발점](OD-23). 뿌리 아래의 모든 폴더, 링크, 파일이다. 다만 이름이 `.`으로 시작하는 폴더와, 어느 깊이에서든 이름이 `target`이나 `runs`인 폴더는 나열하지도 들어가지도 않는다. 이름은 글자 그대로 견준다(`Target`은 나열한다). 폴더가 아닌 것은 이름과 상관없이 나열한다.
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
16. 파일 종류(`kind`), 테스트 색인(`index`), 저장 안 된 항목(`unsaved`)은 행 a2다(계획 4.3의 11, 12, 14).

### 27.5 작업공간 상태

1. `WorkspaceContext`는 고른 DUT 프로필, 벤치, 대상을 쥔다. 셋 다 선택 사항이다: "고르지 않음"은 값이지 기본값이 아니다(설계 2장). 처음에는 셋 다 `None`이고 세대가 0이다. (본문은 행 a다.)
2. `set(dut, bench, target)`은 셋을 모두 바꾸고, 세대를 하나 올리고, `ContextEvent::Changed(새 스냅샷)`을 한 번 낸다. 같은 값으로 불러도 그렇다. `snapshot()`은 다음 `set`까지 같은 `Arc`다.
3. 2단계에는 이것을 고르는 화면이 없다(고르기는 4단계, `ux.md` 2.1절). 시험이 고른다. 경로는 확인하지 않는다: 있는지, 맞는 파일인지는 행 b의 분석이 읽을 때 드러난다.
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
6. **`BrokenFile`.** 해석기가 준 범위(`range()`)와 글(`detail()`)을 갖는다. 둘 다 해석기의 것이고 계약 16의 것이 아니다(`hbs_files.md` 3.1절 3번). 그래서 `BrokenFile`의 같음은 언제나 참이고 스냅샷의 비교는 그것을 보지 않는다. 글은 보이되 아무도 뜻을 읽지 않는다. 계약 23의 규칙으로 줄, 칸, 발췌를 주는 접근자는 행 a2다.
7. **값의 해석**(`Read`일 때. 뿌리 표의 키만 본다). 키는 `SETTING_KEYS`의 파일 키와 글자 그대로 견준다.

   | 설정 | 받는 TOML 값 | `Set` | `Invalid`의 까닭 |
   |---|---|---|---|
   | 경로 다섯(번호 2~5, 9) | 글 | 절대 경로(`Path::is_absolute`)이면 `Path(글)`. 글은 탈출을 푼 것이다 | 절대 경로가 아니면(빈 글도) `NotAbsolutePath`, 글이 아니면 `WrongType` |
   | 테마 모드(6) | 글 | `THEME_MODE_WORDS`의 낱말과 글자 그대로 같으면 `Mode` | 다른 낱말이면(`Dark`도) `UnknownWord`, 글이 아니면 `WrongType` |
   | 글꼴 크기 둘(7, 8) | 정수 | `FONT_PX_MIN..=FONT_PX_MAX`(12~24)이면 `Px` | 범위 밖이면 `OutOfRange { min: 12, max: 24 }`, 정수가 아니면(부동소수 `15.5`, 글 `"16"`) `WrongType` |

   - 키가 없으면 `Unset`이다. `Invalid`의 `raw`는 파일에 쓴 그 값의 글이다: 트리가 준 값의 범위의 바이트(따옴표를 포함한다. 머리 표 `[theme_mode]`이면 그 머리).
   - 잘못된 모양 값(6, 7, 8)은 쓰는 쪽이 `quality-rules.md` 2장의 기본값(`THEME_MODE_DEFAULT`, `UI_FONT_DEFAULT`, `CONTENT_FONT_DEFAULT`)으로 그리고, 원문 값과 까닭과 기본값으로 그린다는 것을 고쳐질 때까지 보인다(3장 FB의 예외 하나). 경로 설정에는 적용하지 않는다: 그 쓰임은 `Unavailable(SettingError)`다. 서비스는 잘못된 값을 스스로 고쳐 쓰지 않는다.
8. **모르는 키.** 여덟 밖의 뿌리 키는 지우지 않고 파일의 차례로 `unknown`에 든다(`key`와 `raw`, 위와 같은 원문). 쓰는 쪽은 `이 버전이 모르는 설정`으로 보인다(`ux.md` 11절).
9. **경로의 쓰임(`paths`).** 모양 키는 언제나 `NotAPathKey`다. 경로 키는 값이 `Set`이면 그 경로에 대한 물음 하나(배경 실행기의 `std::fs::metadata`. 읽기마다 한 번, 폴링 없음)가 답하기 전까지 `NotChecked`이고, 답한 뒤 파일이면 `Usable`, 없으면 `Unavailable(Missing)`, 파일이 아니면 `Unavailable(NotAFile)`, 물음이 실패하면 `Unavailable(Io(failure))`다. 값이 `Unset`이면 `Unavailable(Empty)`, `Invalid`이면 `Unavailable(SettingError)`이고, 둘 다 물음이 필요 없어 읽기의 스냅샷에 바로 든다. 답이 오면 `Changed`가 다시 나온다. PATH를 찾지 않고 아무것도 띄우지 않는다. 그 파일이 맞는 프로그램인지는 모르고 주장하지 않는다(ST 표, `ux.md` 11절).
10. **`stored`와 `changed_on_disk`.** 읽기만 하는 행 a에서 `stored`는 모두 `Yes`이고 `changed_on_disk`는 거짓이다. 쓰기(행 a2)가 이것을 바꾼다: 쓰는 동안 `Writing`, 쓰지 못하면 `No(WriteRefusal)`, 디스크의 파일이 바뀌었으면 `changed_on_disk`. 다시 읽기는 둘을 처음으로 돌린다.
11. **두 쓰는 쪽**(OD-38). 이 파일은 설정 창(`Settings::set`, 행 a2)과 문서로 연 편집기 둘이 쓴다. 둘 다 쓰기 전에 견준다: 설정의 쓰기는 마지막으로 읽었거나 쓴 바이트와 다르면 쓰지 않고(`changed_on_disk`), 문서의 저장은 `ChangedOnDisk`다. 문서가 저장되면 조립이 `Settings::reload`를 부른다.
12. **잘못된 값이 있을 때의 쓰기**(OD-42). 파일에 잘못된 값이 하나 있어도 다른 키는 쓸 수 있다(행 a2): 쓰기는 그 키의 바이트만 바꾸므로 잘못된 값의 바이트는 그대로다. `ux.md` 11절의 "고치기 전에는 파일을 덮어쓰지 않는다"는 잘못된 값과 깨진 파일의 바이트를 바꾸지 않는다는 뜻이다. 깨진 파일과 읽지 못한 파일에는 아무것도 쓰지 않는다.
13. **파일의 키** [출발점]. `SETTING_KEYS`의 둘째 칸이다: `claude_path`, `codex_node_path`, `codex_entry_path`, `copilot_path`, `theme_mode`, `ui_font_size`, `content_font_size`, `codex_cli_path`. 계획과 `quality-rules.md`는 설정과 번호만 정했고 파일의 키는 이 계약이 정했다(`SettingKey`의 이름을 snake case로 쓴 것, 27.13).

### 27.8 UI 상태

1. **파일.** 로컬 폴더(`AppFolders::local`)의 `ui-state.json`(`UI_STATE_FILE`) 하나다. 담는 것: 셸의 배치 글(그대로. 여기서는 뜻을 모른다), 셸이 거절한 배치 글(`layout_rejected`), 최근 폴더(가장 최근 것이 먼저, `RECENT_FOLDERS_MAX`개까지, 한 폴더는 한 번), 세션(연 폴더, 열린 문서의 경로를 탭의 차례로 `SESSION_TABS_MAX`개까지, 활성 문서의 경로). 저장 안 된 글은 담지 않는다(`ux.md` 2.1.1절). [OD-18]
2. **글의 꼴(`ui_state_to_text`, 본문은 행 a).** JSON 한 줄이고 끝에 줄바꿈이 없다. 멤버는 이 차례다: `version`(수 1, `UI_STATE_VERSION`), `layout`, `layout_rejected`, `recent_folders`, `session`(`folder`, `open`, `active`). 없는 값은 `null`이다. 경로는 JSON 글이다. ASCII가 아닌 글은 그대로 쓰고, 따옴표와 역빗금은 JSON의 탈출로 쓴다. 손으로 쓴 예가 시험의 자료 파일 `surface/contract27/ui_state/v1.json`이다. 유니코드가 아닌 경로는 JSON 글이 될 수 없어 `Err(PathNotUnicode(그 경로))`이다(처음 것 하나). 상태는 준 그대로 쓴다: 상한을 지키는 것은 부르는 쪽의 의무이고(27.9), 상한을 넘은 글은 읽을 때 거절된다.
3. **읽기(`ui_state_from_text`, 본문은 행 a).** 차례대로 본다.
   1. 바이트가 `UI_STATE_MAX_BYTES`보다 많으면 `TooLarge { size, limit }`이다. 해석하지 않는다.
   2. `version` 멤버만 읽는다(다른 멤버는 건너뛴다). 글은 JSON 객체 하나여야 하고 `version`이 꼭 한 번 있어야 한다. 그 값이 정수로 쓴 수 1이 아니면 `Version { found }`이다. `found`는 그 값의 JSON 글이다(`2`, `"1"`, `1.0`, `null`, `0`).
   3. 글 전체를 판 1의 구조로 읽는다. 모든 멤버가 있어야 하고(없는 값은 `null`로 쓴다), 모르는 멤버와 두 번 쓴 멤버는 어느 깊이에서든 거절하고, 멤버의 차례와 공백(CR, LF 포함)은 상관없다. `recent_folders`가 `RECENT_FOLDERS_MAX`개보다 많거나, 한 폴더가 두 번 있거나(`Path`로 같음. `C:\a`와 `C:/a`는 같다), `open`이 `SESSION_TABS_MAX`개보다 많으면 거절한다. 객체 뒤의 글과 UTF-8이 아닌 바이트도 거절한다. 거절은 모두 `Malformed { line, column }`이다. 자리는 `serde_json`이 읽기를 멈춘 곳이다(줄은 1부터, 칸은 1부터 센 바이트). 두 번 쓴 멤버와 모르는 멤버에서는 그 멤버의 줄이다(27.12의 확인할 것 9).
   - `active`가 `open`에 드는지는 보지 않는다. 세션의 경로는 다음 시작에 없을 수도 있고 조립이 하나씩 열며 다룬다(27.9).
4. **불러오기(`load`).** 시작할 때 한 번 부른다. 배경 실행기에서 읽고 `Loaded(UiStateLoad)`로 답한다. 폴더가 없으면 `NoFolder`, 파일이 없으면 `Missing`, 읽지 못하면 `Unreadable`이다. 읽은 글을 3으로 받지 않으면 그 파일을 그 자리에서 덮어쓰지 않는다: 옆의 `ui-state.rejected-<n>.json`으로 이름을 바꾸고(`n`은 그 이름의 파일이 없는 가장 작은 양의 정수) `Rejected { kept_as: Some(새 경로), reason }`이다. 이름 바꾸기가 실패하면 `kept_as: None`이다. 너무 큰 파일은 크기를 보고 읽지 않은 채 같은 길이다.
5. **쓰기(`save`).** 한 번에 하나다. 도는 쓰기가 있으면 새 상태는 기다리고, 기다리는 더 낡은 상태를 바꾼다(가장 새 것만 쓴다). `load`의 답이 오기 전의 `save`도 그 답을 기다린다. 쓰기는 문서 저장의 임시 파일과 바꾸기 걸음을 쓴다(3.7절. 끊겨도 옛 파일이나 새 파일이 남고 잘린 파일은 남지 않는다). 쓰기마다 답이 하나다: `Saved`, `SaveFailed(Io(failure))`, `SaveFailed(Text(PathNotUnicode))`(아무것도 쓰지 않음), 또는 `SaveRefused`. `Rejected { kept_as: None }`, `Unreadable`, `NoFolder` 뒤에는 이 프로세스에서 아무것도 쓰지 않고 모든 `save`가 `SaveRefused`다: 그 자리의 원래 파일이 남는다.
6. **`idle()`**은 도는 쓰기도 기다리는 쓰기도 없을 때 참이다. 조립은 창을 닫기 전에 UI 상태 쓰기의 답을 기다린다(계획 7.4의 6). 기다림은 답 사건으로 끝난다. 타이머가 없다.
7. **조립이 보이는 것.** `Missing`, `Loaded`, `Saved` 밖의 모든 결과는 알림이다(계약 49의 메시지 항목).
8. **`layout_rejected`**(계획 4.3의 36). 셸이 불러온 파일의 배치 글을 거절하면(`hbs_shell.md` 48.11) 조립이 그 글을 바꾸지 않고 여기에 넣고 저장마다 다시 쓴다. 거절된 글은 버린 것이 아니다. 그 시작에서 한 번 보인다.
9. **`version`과 정책.** 멤버 이름 `version`은 `tools/policy/wire-keys.txt`의 이름이다. 제품 코드는 파생 구조라 그 글자 리터럴이 없고, `version` 멤버를 담은 시험의 글은 모두 자료 파일이다(결정 8절. 정책은 고치지 않았다).

### 27.9 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 서비스 여섯(`Documents`, `Project`, `WorkspaceContext`, `Navigator`, `Settings`, `UiStateStore`)은 gpui 엔티티이고, 불변 `Arc` 스냅샷을 주고, 바뀐 것을 사건으로만 알리고, `cx.notify()`를 부르지 않는다(OD-15, RS-1). IO는 배경 실행기에서, 상태 변경은 전경에서만 한다(PF-3). 늦게 온 배경 결과가 지금 상태와 맞지 않으면 버리고 지금 것으로 놓지 않는다(계획 G-10, I3).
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
| `SETTINGS_*` 일곱과 `SettingsCase`, `settings_cases()`(`settings.rs`) | 설정 글(LF, TOML)과 그 읽기가 주는 스냅샷: 키 여덟 모두(`all_keys`), 주석과 모르는 키(`comments_unknown`), 모르는 모드 낱말(`invalid_mode`), 범위 밖의 글꼴 크기 둘(`font_out_of_range`), 틀린 타입 넷과 상대 경로(`wrong_types`), 같은 키 둘(`duplicate_key`), 닫히지 않은 글(`syntax_error`). 스냅샷은 읽기 뒤 첫 `Changed`의 것이다: 값이 있는 경로 키는 `NotChecked` | `hbs_workspace`(S2-G3), `hbs_view_settings`(S2-G6), `hbstudio`(S2-G7) | LF 글, 이름 붙은 성질(키 여덟의 차례, 주석, 모르는 키, 겹친 키, 거절됨), 스냅샷이 1단계 TOML 트리 위에서 27.7 규칙의 작은 모형과 같음, 모든 잘못의 까닭이 나옴 |
| `snapshot_not_read()`(`settings.rs`) | 폴더가 있는 서비스의 첫 읽기 전 스냅샷 | 같다 | 모든 값 `Unknown`, 경로 키 `NotChecked` |

- 깨진 두 글의 기대 스냅샷에서 `BrokenFile`의 범위와 글은 비교 밖이다(27.7의 6). 계약 23의 규칙으로 줄, 칸, 발췌를 기대하는 값은 행 a2의 `settings_write.rs`가 더한다.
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

행 a의 자리는 계획 G-1의 단계 표지(`NotInThisStage`)다. S2-G3이 본문을 쓰고 그 갈래를 지운다. 단계 표지를 보는 시험은 S2-G3이 다시 쓰는 `documents2`, `project`, `settings`, `ui_state`에만 있다(결정 9절).

| 표면 | 행 a의 본문 | S2-G3 |
|---|---|---|
| 값 타입, 상수, 표, `SettingKey::index`와 `is_path`, `BrokenFile`, `DiskVersion` | 동작한다 | - |
| `save`의 `ChangedOnDisk { disk }`와 `Io { leftover }` | 동작한다(27.3의 3, 5) | - |
| `writes_running` | 동작한다 | `save_with`의 쓰기도 센다 |
| `create`, `save_with`, `reload` | `Err(NotInThisStage)`. 아무것도 바뀌지 않는다 | 27.3. `CreateError`, `SaveError`, `ReloadError`의 `NotInThisStage`를 지운다 |
| `ProjectSnapshot::new`와 접근자 | 동작한다 | - |
| `Project::new`, `state`, `inputs` | 동작한다: `NoFolder`, 0 | `Saved`의 구독(입력 세대) |
| `open_folder`, `rescan` | `Err(NotInThisStage)`. 아무것도 바뀌지 않는다 | 27.4. `ProjectError::NotInThisStage`를 지운다 |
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
3. `SaveError`에 `NotInThisStage`를 더했다(`save_with`의 stub). S2-G3이 지운다.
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

1. 판은 파일 바이트 전체의 다이제스트다. 비교 걸음은 다를 때만 끝까지 읽으므로, 다른 프로그램이 아주 큰 파일로 바꿨으면 그만큼 읽는다(27.3의 3). 그 크기의 한도는 계획에 없다.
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
