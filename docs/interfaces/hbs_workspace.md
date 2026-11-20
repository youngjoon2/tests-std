# 접점 45: 작업공간 서비스의 문서 부분 (`hbs_workspace`)

계약 45의 설명 문서다. 구현, fixture, 시험은 `crates/hbs_workspace/`에 있다.

- 크레이트: `hbs_workspace`. 모델 계층이다: gpui를 쓰되 그리지 않는다. 일반 의존은 `gpui`(`gpui_platform` 없이)와 `hbs_text`뿐이다. 시험에서만 `gpui`의 `test-support`, `hbs_text`의 `fixtures`, `hbs_testkit`을 쓴다. 새 외부 크레이트는 없다. `windows` 크레이트는 1단계에 쓰지 않는다.
- 하는 일: 문서 파일을 열고, `hbs_text::TextBuffer`로 고치고 되돌리고 다시 하고, 저장하고, 닫는다. 문서마다 불변 스냅샷을 주고 바뀐 것을 사건으로 알린다. 파일은 `std::fs`로 gpui의 배경 실행기에서 읽고 쓰고, 결과는 전경에서 적용한다.
- 하지 않는 일: 언어를 해석하지 않는다. 묻지 않는다(닫기 확인은 셸과 등록한 쪽의 일이다). 파일을 지켜보지 않고 다시 읽지 않는다. `hbs_ui`와 `hbs_shell`에 의존하지 않는다. 작업공간 서비스의 나머지는 계약 27이다(6절).
- 상태: 꾸러미 S1-G3이 본문을 채웠고 main에 병합되었다. 2절의 표면은 모두 동작한다. 구현의 자리와 시험은 9절에 있다.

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
#[non_exhaustive] pub enum SaveError { UnknownDocument, InProgress, ChangedOnDisk, Io { step: SaveStep, failure: IoFailure } }
#[non_exhaustive] pub enum CloseError { UnknownDocument, Saving }

pub enum EditMerge { NewStep, WithPrevious }                   // + Copy
pub enum ChangeCause { Edit, Undo, Redo }                      // + Copy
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

공개 표면은 위의 것이 전부이고 모두 동작한다. 크레이트 안쪽에는 fixture가 부르는 `DocumentId::from_raw`(7절)와 서비스가 쓰는 `OpenRequest::from_raw`가 있다. 둘 다 공개 표면이 아니다.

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
   1. 비교(`SaveStep::Compare`): 파일이 있고 그 바이트가 이 서비스가 마지막으로 읽었거나 쓴 바이트가 아니면 `ChangedOnDisk`이고 아무것도 쓰지 않는다(GD-14). 파일이 없으면 새로 쓴다. 파일을 읽지 못하면 이 걸음의 `Io`다.
   2. 임시 파일(`SaveStep::WriteTemporary`): 대상과 같은 폴더에 새 파일을 배타적으로 만들고, 바이트를 쓰고, flush한다. 이름은 `.hbs-save-<프로세스 번호>-<서비스 안의 번호>.tmp`다. 그래서 남은 임시 파일을 알아볼 수 있다.
   3. 바꾸기(`SaveStep::Replace`): 그 파일이 대상을 바꾼다.
5. 실패하면: 임시 파일을 만들었으면 지운다. 대상의 바이트는 그대로다. 문서는 저장 안 됨으로 남고, `save_error`가 원인과 그 걸음을 가지며, `saving`은 비워진다(ER-7). `SaveFailed`의 `error`도 같은 값이다.
   - 오류는 실패한 걸음의 것 하나다. 임시 파일을 지우는 것마저 실패하면 그 임시 파일이 남고, 그 둘째 원인은 1단계의 표면에 없다(결정 11절 1번). 남은 파일은 위의 이름으로 알아본다. `SaveError`가 둘째 원인을 가질지는 계약 27이 정한다(6절).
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
4. 서비스는 바뀐 것을 사건으로만 알리고 `cx.notify()`를 부르지 않는다(결정 11절 3번). 저장의 시작은 호출의 답이 알린다(3.7절 2번). 뷰가 `cx.observe`로 서비스를 지켜볼지는 계약 27(2단계)이 정한다.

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
- 서비스가 파일 종류, 프로젝트 폴더, 선택을 안다.
- 편집이 큰 문서에서도 싸다.
- `DocumentId`와 `OpenRequest`가 다른 `Documents`에서 뜻이 있다. 그 값에 순서가 있다.
- `Opened`가 새 문서를 뜻한다. 이미 연 파일이면 있는 문서의 id다.
- 여러 열기가 함께 돌 때 `ids()`의 순서가 `open`을 부른 순서다.
- 서비스가 `cx.notify()`로 알린다. `cx.observe`만으로 바뀜을 볼 수 있다(3.11절 4번).
- 실패한 저장이 임시 파일을 남기지 않는다. 지우기마저 실패하면 남고, 그 원인은 표면에 없다(3.7절 5번).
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

| 없는 것 | 어디서 오나 |
|---|---|
| 파생한 스크립트, 계획, 검사. 레지스트리 공급 | 계약 27(작업공간 서비스 전체, 이 문서를 넓힌다) |
| 선택과 "위치로 이동" | 계약 27 |
| 작업공간 상태(DUT 프로필, 벤치, 대상)와 설정 | 계약 27 |
| 프로젝트 폴더 훑기 | 계약 27 |
| 이름 없는 새 문서, 다른 이름으로 저장 | 계약 27 |
| 다시 읽기, "그래도 덮어쓰기", 파일 감시 | 계약 27(`ux.md` 4.7절: 화면이 필요하다) |
| 하드 링크를 한 문서로 보기(Win32의 파일 정체) | 계약 27, `windows` 크레이트와 함께 |
| 저장에서 파일의 속성과 권한을 지키기(Win32의 바꾸기 호출) | 사용자 파일이 그것을 필요로 할 때, 계약 27(GD-14 d) |
| 임시 파일을 지우지 못한 둘째 원인을 `SaveError`에 싣기 | 계약 27이 정한다(결정 11절 1번) |
| 뷰가 `cx.observe`로 서비스를 지켜보기 | 계약 27이 정한다(결정 11절 3번) |
| 오류의 사용자 글 | 그것을 보이는 층(2단계) |
| 창을 닫을 때 저장 안 된 문서, 열린 문서의 복원 | 2단계의 조립 계약(GD-20, GD-18) |
| 한도 크기의 문서로 재는 R2 | 2단계의 측정 예(GD-15) |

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
| `support` | `Scratch`(`hbs_testkit::scratch_dir`의 새 폴더. `write`는 상대 조각의 파일을 쓰고 경로를 돌려준다. `finish`는 통과한 시험의 끝에서 폴더를 지운다, TS-12), `file_names`(폴더 안의 이름, 정렬), `EventLog`(사건 기록기), `documents`(새 서비스와 그 기록기), 저장을 기다림 없이 실패시키는 두 도우미(아래). `checks`: 도우미의 시험과 8.2절의 확인 | 고치지 않는다 |
| `surface` | 동작하는 함수와 값 타입마다의 시험: 파생 trait, `Send + Sync`, 사건 발신, 한도의 값, 호출의 시그니처, 빈 서비스의 `ids`와 `snapshot` | 고치지 않는다 |
| `fixture` | fixture마다 그 성질의 시험(7절) | 고치지 않는다 |
| `documents` | 서비스의 동작 시험(9절): `cases`, `open`, `edit`, `save`, `close` | S1-G3이 썼다 |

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
| `disk.rs` | 배경 실행기에서 도는 파일 일: 정규 경로(`std::fs::canonicalize`), 크기를 먼저 보는 읽기와 해석(3.1절), 세 걸음의 저장과 실패한 저장의 임시 파일 지우기(3.7절) |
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
