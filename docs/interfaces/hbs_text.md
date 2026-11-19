# 접점 13: 무손실 텍스트 핵 (`hbs_text`)

계약 13의 설명 문서다. 골격과 fixture는 `crates/hbs_text/`에 있다.

- 크레이트: `hbs_text`. 순수 계층의 첫 층이다. 의존하는 크레이트가 없고, 시험에서만 `proptest`를 쓴다.
- 하는 일: 엔진이 실행하는 `.hbt`와 작업공간이 편집하는 문서의 바이트를 가진다. 물리 줄마다 안정된 id를 준다. 스크립트 노드, 계획의 원문 대응, 편집기가 그 id와 바이트 범위를 쓴다.
- 상태: 계약을 병합할 때는 골격이다. 2절의 표가 그때 동작하는 것과 "이 단계에 없음"을 돌려주는 것을 가른다. 본문은 구현 꾸러미 S1-1이 채운다. 3절부터의 보장은 본문이 채워진 뒤의 동작이다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 텍스트가 원천이다. `직렬화(해석(바이트)) == 바이트`이고 편집은 건드린 바이트만 바꾼다. UTF-8이 아니면 명시적 오류다 | 설계 1장 원칙 1, 6.2절. `architecture/overview.md` I1. 요구 HBT-9 |
| 줄마다 `LineId`가 있다. 편집과 되돌리기를 넘어 유지되고 줄의 내용에서 만들지 않는다 | 설계 6.10절. I2. 요구 EDT-2 |
| 판은 파생한 것이 "현재 / 낡음"을 가리는 기준이다 | 설계 2장. I3 |
| 위치의 칸은 유니코드 스칼라 수다 | 설계 6.9절 |
| 크레이트의 몫: 소유한 원문, 물리 줄, 패치와 재해석, `LineId`, 상한 있는 스냅샷 이력, 판 | 설계 11장 |
| 원문 편집과 폼 편집은 같은 문서와 같은 이력을 쓴다 | 요구 EDT-2. `spec/ux.md` 4절 |
| 원료는 피벗 전의 텍스트 핵이다 | 설계 부록 A |
| 수용 기준 ACC-1.1 | 설계 12장. `spec/requirements.md` |
| 홀로 있는 CR은 내용이다. 이력 상한은 200걸음과 64 MiB다. 줄 비교는 뒤의 계약이다 | 꾸러미 S1-C의 결정 OD-19, OD-42 |
| 이력의 바이트 셈은 저장된 되돌리기·다시 하기 스냅샷만 센다. 줄을 옮기며 id를 지키는 편집은 계약 28이 넓힌다. 오류 열거에는 `Display`가 없고 사용자가 보는 글은 `hbs_cli.md`가 가진다 | 꾸러미 S1-C의 결정(행 a·b의 요청 3, 4, 5에 대한 답) |
| 이력 바이트 상한은 이력을 바꾸는 모든 조작 뒤에 확인한다. 걸음을 버리는 순서. 혼자 상한을 넘는 스냅샷은 저장하지 않는다 | 꾸러미 S1-C의 결정(행 a·b 보완의 요청 26에 대한 답) |
| `apply_merged`: 바꾼 것을 가장 새 이력 걸음에 합친다. 편집기가 이어진 입력을 걸음 하나로 묶어, 친 글자마다 걸음이 생겨 이력이 차지 않게 한다 | G 차선 계약 계획(꾸러미 S1-CG)의 GD-11과 그 결정(S1-CG의 결정 2절 2번). 이력이 하나인 것은 요구 EDT-2. `spec/ux.md` 4절 |

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다.

```rust
pub struct ByteRange { pub start: usize, pub end: usize }                  // + Copy, Hash
pub struct LineId(u64);                                                     // + Copy, Hash. 순서 없음. 공개 생성자 없음
pub struct Revision(u64);                                                   // + Copy, Ord, Hash. 공개 생성자 없음
pub enum LineEnding { None, Lf, CrLf }                                      // + Copy
pub struct Line { pub id: LineId, pub number: usize, pub range: ByteRange, pub content: ByteRange, pub ending: LineEnding }
pub struct Position { pub line: usize, pub column: usize }
pub enum TextError { InvalidUtf8 { valid_up_to: usize, error_len: Option<usize> }, NotInThisStage }   // 끝 갈래는 골격에만 있다
pub struct TextDocument { /* 비공개 */ }
impl TextDocument {
    pub fn parse(bytes: &[u8]) -> Result<TextDocument, TextError>;
    pub fn as_bytes(&self) -> &[u8];
    pub fn as_str(&self) -> &str;
    pub fn bom(&self) -> Option<ByteRange>;
    pub fn lines(&self) -> &[Line];
    pub fn text(&self, range: ByteRange) -> Option<&str>;
    pub fn line(&self, id: LineId) -> Option<&Line>;
    pub fn position(&self, offset: usize) -> Option<Position>;
}
pub struct Patch { pub range: ByteRange, pub text: String }
pub struct EditOutcome { pub changed: bool, pub revision: Revision }
pub enum EditError { InvalidRange(ByteRange), Overlap { first: ByteRange, second: ByteRange }, Exhausted, NotInThisStage }   // 끝 갈래는 골격에만 있다
pub const HISTORY_LIMIT: usize = 200;
pub const HISTORY_BYTES: usize = 64 * 1024 * 1024;
pub struct TextBuffer { /* 비공개 */ }
impl TextBuffer {
    pub fn new(document: TextDocument) -> TextBuffer;
    pub fn snapshot(&self) -> std::sync::Arc<TextDocument>;
    pub fn revision(&self) -> Revision;
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;
    pub fn apply(&mut self, patches: &[Patch]) -> Result<EditOutcome, EditError>;
    pub fn apply_merged(&mut self, patches: &[Patch]) -> Result<EditOutcome, EditError>;
    pub fn undo(&mut self) -> Result<EditOutcome, EditError>;
    pub fn redo(&mut self) -> Result<EditOutcome, EditError>;
}
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `ByteRange` | 스냅샷 하나 안의 UTF-8 바이트 위치로 된 반열린 범위 | `start <= end`. 이 크레이트가 내는 범위는 문자 경계에 있다. 범위는 그것을 낸 스냅샷에서만 뜻이 있다 |
| `LineId` | `TextBuffer` 하나 안에서 물리 줄 하나의 정체 | 내용에서 만들지 않는다. 한 버퍼에서 다시 쓰이지 않는다. 같음과 해시만 있고 순서가 없다 |
| `Revision`(판) | `TextBuffer` 하나의 편집 상태 | 한 버퍼에서 엄격히 커진다. 되돌리기와 다시 하기에서도 커진다. 내용의 해시가 아니다 |
| `LineEnding` | 줄이 끝나는 방식 | `None`은 줄바꿈 없이 문서 끝에서 끝난 마지막 줄이다 |
| `Line` | 물리 줄 하나 | 3절 |
| `Position` | 사람이 읽는 위치 | 둘 다 1부터 센다. 칸은 유니코드 스칼라 수다 |
| `TextDocument` | 불변 스냅샷: 바이트, 줄, BOM의 범위 | `as_bytes()`는 해석한 바이트 그대로다. `==`는 바이트, BOM, 줄(id 포함)이 모두 같을 때 참이다. `Send + Sync`다 |
| `Patch` | 바꾸기 하나: 지금 스냅샷의 `range`가 `text`가 된다 | 4.2절 |
| `EditOutcome` | 편집 호출이 한 일 | `changed`는 버퍼가 다른 스냅샷으로 갔는지, `revision`은 호출 뒤의 판이다 |
| `TextBuffer` | 원문 하나와 상한 있는 이력 하나 | 4.2~4.4절, 4.7절 |

이 계약의 타입에는 `Display`와 `std::error::Error` 구현이 없다.

오류 열거(`TextError`, `EditError`)에 `Display`가 없는 것은 정해진 것이다: 순수 크레이트는 오류 열거에 `Display`를 주지 않는다. 사용자가 보는 글은 그것을 보이는 층이 가진다: `hbs run`이 알릴 수 있는 읽기, 복호, 사용 오류의 한국어 글은 계약 21의 `hbs_cli.md`가 표로 가지고, CLI가 오류 값을 그 표에 대응시킨다. 그 밖의 어디도 오류 값을 사용자에게 출력하지 않는다.

계약을 병합할 때의 골격:

| 동작한다(시험이 있다) | "이 단계에 없음"을 돌려준다 |
|---|---|
| `TextDocument`의 `as_bytes`, `as_str`, `bom`, `lines`, `text`, `line`, `position` | `TextDocument::parse` → `Err(TextError::NotInThisStage)` |
| `TextBuffer`의 `new`, `snapshot`, `revision`, `can_undo`, `can_redo` | `TextBuffer`의 `apply`, `apply_merged`, `undo`, `redo` → `Err(EditError::NotInThisStage)` |
| `fixtures::document_lf`(8절) | |

`NotInThisStage` 두 갈래는 S1-1이 본문을 채우면서 없앤다. 그 뒤에는 오른쪽 칸의 것도 4절대로 동작한다. 호출자는 이 갈래를 이름으로 가려 쓰지 않는다.

## 3. 줄과 범위

- 물리 줄은 줄바꿈으로 끝나는 바이트 열이다. 줄바꿈은 LF(`\n`)와 CRLF(`\r\n`) 둘뿐이다. 한 문서에 둘이 섞여 있어도 그대로 둔다.
- 문서가 줄바꿈으로 끝나지 않으면 마지막 줄은 줄바꿈 없이 문서 끝에서 끝난다(`LineEnding::None`). `None`은 마지막 줄에만 나온다.
- LF가 뒤따르지 않는 CR은 줄바꿈이 아니고 줄의 내용이다.
- 줄들의 `range`는 문서를 처음부터 끝까지 빈틈없이, 겹치지 않게 덮는다. `lines()`의 순서가 파일 순서다.
- `range`는 줄바꿈을 포함한다. `content`는 줄바꿈을 뺀 부분이다.
- 문서가 BOM(U+FEFF, 3바이트)으로 시작하면 `bom()`이 그 범위(`0..3`)를 준다. BOM은 1번 줄의 `range`에 들어 있고 `content`에서는 빠진다. 문서 맨 앞이 아닌 자리의 U+FEFF는 내용이다.
- 줄에는 바이트가 하나 이상 있다. 그래서 빈 문서는 0줄이고, 줄바꿈으로 끝나는 문서에 빈 마지막 줄은 없다.
- `number`는 스냅샷 안에서 1부터 세는 순번이다.

| 바이트 | 줄 (`range`, `content`, 줄바꿈) |
|---|---|
| (빈 문서) | 없음 |
| `a\n` | `0..2`, `0..1`, `Lf` |
| `a\nb` | `0..2`, `0..1`, `Lf` / `2..3`, `2..3`, `None` |
| `\n` | `0..1`, `0..0`, `Lf` |
| `a\r\nb\n` | `0..3`, `0..1`, `CrLf` / `3..5`, `3..4`, `Lf` |
| `a\rb\n` | `0..4`, `0..3`, `Lf` |
| BOM `a\n` | `0..5`, `3..4`, `Lf` |
| BOM만 | `0..3`, `3..3`, `None` |

## 4. 보장

### 4.1 해석과 왕복

1. 올바른 UTF-8이면 `parse(b)`는 성공하고 `parse(b)?.as_bytes() == b`다. BOM, 줄바꿈의 종류, 끝 줄바꿈의 유무, 공백을 고치지 않는다.
2. UTF-8이 아닌 것이 내용에 대한 단 하나의 오류다: `TextError::InvalidUtf8`. 두 필드는 `std::str::Utf8Error`의 `valid_up_to()`와 `error_len()`이다. 이 크레이트는 줄에 대한 진단을 내지 않는다.
3. 방금 해석한 문서의 id는 줄 순서로 1..n이다. 그래서 LF 글 `t`에 대해 `Ok(fixtures::document_lf(t)) == TextDocument::parse(t.as_bytes())`다.

### 4.2 편집

1. `apply(patches)`의 범위는 모두 호출 앞의 스냅샷을 가리킨다. 앞 패치의 결과에 맞춰 뒤 패치의 범위를 옮겨 적지 않는다.
2. 결과의 바이트는 패치 범위 밖이 그대로이고, 범위마다 그 `text`가 들어간 것이다. 다른 바이트는 바뀌지 않는다.
3. 한 호출의 패치 전부가 이력의 한 걸음이다. `apply_merged`에서는 그 패치 전부가 함께 합칠 걸음에 든다(4.7절). 이 절의 다른 번호는 `apply_merged`에도 그대로다.
4. 편집 뒤 스냅샷의 줄(순번, 범위, 내용, 줄바꿈)과 BOM은 그 바이트를 `parse`한 것과 같다. 다른 것은 id뿐이다.
5. 결과의 바이트가 호출 앞의 스냅샷과 같은 호출(빈 목록, 같은 글로 바꾸기)은 판을 올리지 않고 이력을 건드리지 않는다. 다시 하기도 남는다. `changed`는 `false`다.
6. 범위가 뒤집혔거나, 스냅샷의 끝을 넘거나, 문자 경계에 있지 않으면 `EditError::InvalidRange(그 범위)`다.
7. 두 범위 `a`, `b`는 `a.start < b.end && b.start < a.end`일 때 겹친다. 한 호출에 겹치는 두 패치가 있으면 `EditError::Overlap`이다. `first`와 `second`가 그 두 범위이고 `first`의 시작이 `second`의 시작보다 뒤가 아니다.
8. 맞닿기만 한 범위는 겹치지 않는다. 같은 위치의 삽입(빈 범위) 여럿도 겹치지 않고, 준 순서대로 놓인다. 삽입은 같은 위치에서 시작하는 바꾸기의 글보다 앞에 놓인다.
9. 오류를 돌려준 호출은 버퍼를 바꾸지 않는다. 스냅샷, 판, 이력이 그대로다.

### 4.3 줄 id

패치가 줄을 **건드린다**는 것은 다음 둘 가운데 하나다.

- 패치의 범위가 그 줄의 `range`와 겹친다(4.2절 7번의 뜻으로). 빈 범위는 줄의 안쪽(`range.start < p < range.end`)에 있을 때만 그 줄과 겹친다.
- 패치가 그 줄의 시작에서 끝나면서 그 앞의 줄바꿈을 없애고, 그래서 그 줄이 앞의 글에 이어 붙는다(결과에서 그 줄의 첫 바이트가 줄의 시작이 아니다).

규칙:

1. 건드리지 않은 줄은 id를 지킨다. 결과에서 그 줄의 바이트가 든 줄이 그 id를 가진다.
2. 패치가 줄 하나의 안에 있으면 그 줄이 id를 지킨다.
3. 패치가 줄을 건드리면, 건드린 줄들의 남은 바이트와 넣은 글로 된 결과의 줄들 가운데 첫 줄이 건드린 첫 줄의 id를 지키고 나머지는 새 id를 받는다. 여러 줄을 바꾸는 패치, 줄을 잇는 패치, 한 줄을 여럿으로 나누는 패치가 모두 이 규칙을 따른다.
4. 건드린 줄이 없는 패치(줄의 경계나 문서 끝에 넣은 글)에서 새로 생긴 줄은 새 id를 받는다.
5. 없어진 줄과 앞줄에 이어 붙은 줄은 id를 잃는다. 패치가 줄을 통째로 지워서 3번의 결과 줄이 하나도 없으면 건드린 줄의 id는 모두 없어진다. 잃은 id를 되살리는 것은 `undo`뿐이다. 같은 글을 다시 넣어도 새 id다.
6. 새 id는 그 버퍼에서 한 번도 쓰인 적이 없는 값이다.
7. `undo`와 `redo`는 스냅샷을 그 id와 함께 되돌린다.
8. 패치가 여럿이면 바이트와 id는 패치를 문서의 뒤쪽 것부터 하나씩 적용한 결과와 같다. 이력에는 한 걸음만 남는다.
9. `TextBuffer::new`는 받은 문서의 id를 그대로 쓴다.

사례. 줄의 id를 A, B, C로 적는다.

| 앞 | 패치 | 뒤 | 뒤의 id | 이유 |
|---|---|---|---|---|
| `a\nb\nc\n` | `2..3` → `x` | `a\nx\nc\n` | A, B, C | 줄 하나의 안 |
| `a\nb\nc\n` | `2..3` → `x\ny` | `a\nx\ny\nc\n` | A, B, 새 id, C | 나뉜 첫 줄이 id를 지킨다 |
| `a\nb\nc\n` | `1..2` → 빈 글 | `ab\nc\n` | A, C | B는 앞줄에 이어 붙었다 |
| `a\nb\nc\n` | `2..4` → 빈 글 | `a\nc\n` | A, C | B는 없어졌다. C는 이어 붙지 않았으니 건드리지 않은 줄이다 |
| `a\nb\nc\n` | `1..3` → 빈 글 | `a\nc\n` | A, C | 건드린 첫 줄은 A다 |
| `a\nb\nc\n` | `2..4` → `x\ny\n` | `a\nx\ny\nc\n` | A, B, 새 id, C | 결과의 첫 줄이 B의 id를 지킨다 |
| `a\nb\nc\n` | `0..6` → `z\n` | `z\n` | A | 건드린 첫 줄은 A다 |
| `a\nb\nc\n` | `2..2` → `x\n` | `a\nx\nb\nc\n` | A, 새 id, B, C | 줄 사이에 넣은 온전한 줄은 어느 줄도 건드리지 않는다(설계 6.10절) |
| `a\nb\nc\n` | `2..2` → `x` | `a\nxb\nc\n` | A, B, C | 건드리지 않은 줄 |
| `a\nb\nc\n` | `2..2` → `x\ny` | `a\nx\nyb\nc\n` | A, 새 id, B, C | B는 건드리지 않은 줄이고, 자기 바이트가 든 줄에 남는다 |
| `a\nb\nc\n` | `6..6` → `d\n` | `a\nb\nc\nd\n` | A, B, C, 새 id | 끝에 더한 줄 |
| `a\nb` | `3..3` → `c` | `a\nbc` | A, B | 건드리지 않은 줄 |
| `a\nb` | `3..3` → `\nc` | `a\nb\nc` | A, B, 새 id | 건드리지 않은 줄 |

### 4.4 이력과 판

1. 이력의 걸음 하나는 바이트를 바꾼 편집 한 번에서 시작한다: `apply`, 또는 합칠 걸음이 없을 때의 `apply_merged`. 뒤에 그 걸음에 합친 `apply_merged`의 변경도 그 걸음에 든다(4.7절). `undo`는 한 걸음 앞의 스냅샷으로, `redo`는 한 걸음 뒤의 스냅샷으로 간다.
2. 바이트를 바꾼 `apply`와 `apply_merged`는 다시 하기를 비운다.
3. 갈 걸음이 없는 `undo`와 `redo`는 오류가 아니다. `Ok`이고 `changed`는 `false`이며 판은 그대로다.
4. 판은 버퍼가 다른 스냅샷으로 갈 때마다 엄격히 커진다: 바이트를 바꾼 `apply`와 `apply_merged`, 걸음을 옮긴 `undo`와 `redo`. 되돌려서 예전 바이트로 돌아와도 판은 새 값이다. `TextBuffer::new` 직후의 판이 그 버퍼에서 가장 낮다.
5. 이력의 상한은 둘이다. 되돌릴 걸음과 다시 할 걸음을 합쳐 `HISTORY_LIMIT`걸음을 넘지 않는다. 이력이 쥔 스냅샷(되돌리기나 다시 하기로 갈 수 있는, 지금 것이 아닌 스냅샷)의 `as_bytes().len()` 합이 `HISTORY_BYTES`를 넘지 않는다. 바이트 셈은 저장된 되돌리기와 다시 하기의 스냅샷만 세고, 지금 스냅샷은 세지 않는다. 안에서 메모리를 나눠 쓰더라도 이렇게 센다.
6. 상한은 이력을 바꾸는 모든 조작 뒤에 확인한다: `apply`, `apply_merged`, `undo`, `redo`. 지금 스냅샷은 셈에 들지 않으므로, 걸음을 새로 만들지 않는 `undo`와 `redo`도 셈을 늘릴 수 있다. 지금이 아니게 된 스냅샷이 셈에 들어가기 때문이다. 그래서 `undo`와 `redo` 뒤에도 걸음이 버려질 수 있다.
7. 걸음 수가 `HISTORY_LIMIT`를 넘으면 가장 오래된 걸음부터 버린다. 걸음 수는 걸음을 새로 만드는 편집 뒤에만 늘고 그때 다시 하기는 비어 있으므로(2번), 버리는 것은 되돌리기 쪽의 가장 오래된 걸음이다.
8. 저장된 스냅샷의 바이트 합이 `HISTORY_BYTES`를 넘는 동안 걸음을 이 순서로 버린다: 되돌리기 쪽 걸음을 가장 오래된 것부터 버린다. 되돌리기 쪽 걸음이 남지 않으면 다시 하기 쪽 걸음을 지금 상태에서 가장 먼 것부터 버린다.
   - 예: 되돌리기 쪽에 30 MiB(더 오래된 것)와 5 MiB의 스냅샷이 있고 지금 스냅샷이 50 MiB이면 셈은 35 MiB다. `undo` 한 번이면 지금 스냅샷이 5 MiB가 되고 셈은 30 + 50 = 80 MiB가 된다. 그래서 되돌리기 쪽의 30 MiB 걸음을 버린다. 셈은 50 MiB이고, `can_undo()`는 `false`, `can_redo()`는 `true`다.
9. 혼자서 `HISTORY_BYTES`를 넘는 스냅샷은 저장하지 않는다. 그것을 쥘 걸음은 생기지 않는다. `undo`와 `redo`는 한 걸음씩만 가므로, 그 걸음 너머에 있을 같은 쪽 걸음도 남지 않는다.
   - 걸음을 새로 만드는 편집(`apply`, 합칠 걸음이 없을 때의 `apply_merged`)의 앞 스냅샷이 그렇다면 되돌리기 쪽 걸음이 하나도 남지 않는다. 그런 편집 뒤에는 `can_undo()`가 `false`다.
   - `undo`가 떠나는 스냅샷이 그렇다면 다시 하기 쪽 걸음이 남지 않는다(`can_redo()`가 `false`). `redo`가 떠나는 스냅샷이 그렇다면 되돌리기 쪽 걸음이 남지 않는다(`can_undo()`가 `false`).
   - 저장하지 않는 스냅샷은 셈(5번)에 들지 않는다. 그래서 그 스냅샷 때문에 다른 쪽 걸음을 버리지는 않는다.
10. 버린 걸음은 되돌릴 수 없다. 2번과 7~9번 밖에서는 걸음을 버리지 않는다: 걸음 수가 `HISTORY_LIMIT` 이하이고, 저장된 스냅샷의 바이트 합이 `HISTORY_BYTES` 이하이고, 혼자 넘는 스냅샷이 없는 동안에는 걸음이 남는다.
11. `EditError::Exhausted`는 버퍼가 새 id나 다음 판을 더 줄 수 없다는 뜻이다(둘 다 `u64`다).

### 4.5 스냅샷

1. `TextDocument`는 불변이다. `snapshot()`은 지금 스냅샷을 `Arc`로 나눠 준다. 문서를 복사하지 않는다.
2. 받은 스냅샷은 버퍼가 그 뒤에 무엇을 하든 바뀌지 않는다.

### 4.6 읽기와 위치

1. `text(range)`는 그 범위의 글이다. 범위가 뒤집혔거나, 끝을 넘거나, 문자 경계에 있지 않으면 `None`이다.
2. `line(id)`는 이 스냅샷에서 그 id를 가진 줄이다. 없으면 `None`이다.
3. `position(offset)`은 `offset`이 문서 길이보다 크거나 문자 경계가 아니면 `None`이다. BOM의 안쪽도 문자 경계가 아니다.
4. 위치의 줄은 `range`가 그 바이트 위치를 가진 줄이다. 문서 끝(`offset`이 길이와 같을 때)은, 마지막 줄에 줄바꿈이 없으면 그 줄이다. 마지막 줄이 줄바꿈으로 끝났거나 문서가 비었으면 마지막 줄 다음의 순번이고(빈 문서는 1), 칸은 1이다. 그 순번의 `Line`은 없다.
5. 위치의 칸은 그 줄의 `content` 시작부터 `offset`까지의 유니코드 스칼라 수에 1을 더한 값이다. 탭과 결합 문자도 하나씩 센다. BOM은 세지 않는다: BOM의 앞(0)과 뒤(3)는 둘 다 1칸이다. CRLF의 CR과 LF 사이는 내용의 끝보다 한 칸 뒤다.

### 4.7 합치는 편집 (`apply_merged`)

`apply_merged(patches)`는 `apply`와 같되, 바꾼 것이 새 걸음이 되지 않고 가장 새 이력 걸음에 합쳐진다. 편집기가 이어진 입력을 걸음 하나로 묶는 데 쓴다. 무엇을 합칠지는 부르는 쪽이 정한다.

1. 합칠 걸음은 다음 `undo`가 되돌릴 걸음이다. `can_undo()`가 `false`이면 합칠 걸음이 없고, 그때 `apply_merged`는 모든 점에서 `apply`와 같다.
2. 인자와 결과의 타입, 패치의 뜻(4.2절), 줄 id의 규칙(4.3절)은 `apply`와 같다. 범위는 모두 호출 앞의 지금 스냅샷을 가리킨다. 합칠 걸음이 시작되기 전의 스냅샷이 아니다.
3. 결과의 바이트가 호출 앞의 스냅샷과 같은 호출은 `apply`처럼(4.2절 5번) 버퍼를 바꾸지 않는다. 판, 되돌리기와 다시 하기 쪽 걸음이 그대로이고 `changed`는 `false`다.
4. 바이트를 바꾼 호출의 판은 `apply`처럼 엄격히 커진다(4.4절 4번). 다시 하기 쪽 걸음은 `apply`처럼 모두 버려진다(4.4절 2번).
5. 합친 뒤의 `undo` 한 번은 합쳐진 변경 전체를 되돌린다. 그 걸음이 시작되기 전의 스냅샷으로, 그 id와 함께 간다. 그 걸음에 몇 번 합쳤든 같다. 걸음 안의 중간 스냅샷으로는 갈 수 없다. 그 뒤의 `redo`는 합친 끝의 스냅샷으로 간다(4.4절 1번).
6. 걸음 수와 바이트 셈. 합칠 걸음이 있으면 걸음이 새로 생기지 않는다. 되돌리기 쪽 걸음과 그 스냅샷은 그대로다: 합칠 걸음이 쥔 스냅샷은 그 걸음이 시작되기 전의 것이고 합쳐도 바뀌지 않는다. 걸음 수와 바이트 셈(4.4절 5번)은 버려진 다시 하기 쪽 걸음만큼 줄고 늘지 않는다. 그래서 합칠 걸음이 있는 호출은 상한 때문에 걸음을 버리지 않는다. 합칠 걸음이 없으면 `apply`처럼 걸음 하나가 생기고 4.4절의 상한이 그대로 적용된다.
7. `undo`나 `redo` 뒤에도 1번 그대로다. `undo` 뒤의 `apply_merged`는 방금 되돌린 걸음이 아니라 그 앞 걸음에 합쳐지고, 되돌린 걸음은 다시 하기 쪽과 함께 버려진다. `redo` 뒤의 `apply_merged`는 방금 다시 한 걸음에 합쳐진다.
8. 오류는 `apply`와 같다(4.2절 6, 7번, 4.4절 11번). 오류를 돌려준 호출은 버퍼를 바꾸지 않는다. 스냅샷, 판, 되돌리기와 다시 하기 쪽 걸음이 모두 그대로다.

## 5. 호출자가 가정하면 안 되는 것

- id나 판이 다른 버퍼나 다른 프로세스에서 뜻이 있다. 두 버퍼의 id가 같아도 같은 줄이 아니다. `TextBuffer`를 복제한 것은 다른 버퍼다.
- 편집한 문서의 id가 1..n이다. id가 파일 순서대로 커진다.
- `Line::number`가 편집 뒤에도 같다.
- `ByteRange`가 다른 스냅샷에서도 맞다.
- 판이 다르면 내용이 다르다. 내용이 같은지는 `as_bytes()`로 본다.
- 지운 줄을 같은 글로 다시 넣거나 줄을 다른 곳으로 옮기면 id가 따라온다. 이 표면에는 줄을 옮기는 편집이 없고, 지우고 넣은 줄은 새 id를 받는다.
- `position`이 준 줄 순번의 `Line`이 있다(4.6절 4번).
- `Debug` 출력의 모양.
- `line(id)`와 `position(offset)`의 비용. 이 계약은 정하지 않는다.
- 한 호출에 유효하지 않은 범위와 겹침이 함께 있을 때 어느 오류가 오는지, 유효하지 않은 범위나 겹친 쌍이 여럿일 때 어느 것이 오는지.
- `apply_merged`가 합쳐도 되는 변경인지 가린다. 이 크레이트는 합칠 걸음이 어떤 편집으로 생겼는지, `undo`나 `redo` 뒤인지 보지 않는다(4.7절 1번, 7번). 합칠지는 부르는 쪽이 정한다.
- 합친 걸음 안의 중간 스냅샷으로 돌아갈 수 있다.
- `undo`와 `redo`는 걸음을 버리지 않는다. 바이트 상한 때문에 버릴 수 있다(4.4절 6번, 8번, 9번).

## 6. 피벗 전 핵과 다른 점

구현 꾸러미가 옛 코드를 그대로 옮기지 않도록 종류로 적는다. 옛 핵은 `legacy\crates\hbs_doc`에 있고 원료로만 읽는다.

| 종류 | 옛 핵 | 이 계약 |
|---|---|---|
| id의 대상 | 데이터 행에만 있었다(머리 줄, 주석, 빈 줄에는 없었다) | 모든 물리 줄에 있다 |
| 홀로 있는 CR | 줄바꿈의 한 종류였고 진단을 냈다 | 내용이다 |
| BOM | 어느 줄의 범위에도 들지 않았다 | 1번 줄의 `range`에 든다 |
| 줄에 대한 진단 | 줄을 나누면서 냈다(섞인 줄바꿈, 공백뿐인 줄) | 없다. 오류는 UTF-8이 아닌 것 하나다 |
| 이력 | 상한이 없었다 | 걸음 수와 바이트로 상한이 있다 |
| 이어진 편집을 한 걸음으로 묶기 | 없었다. 편집 호출마다 걸음이었다 | `apply_merged`가 가장 새 걸음에 합친다(4.7절) |
| 겹친 패치 | 유효하지 않은 범위와 같은 오류였다 | 따로 `Overlap`이다 |
| 한 호출의 좌표 | 명령마다 앞 명령의 결과를 가리켰다 | 모든 패치가 호출 앞의 스냅샷을 가리킨다 |
| 줄의 시작에 넣은 글이 줄바꿈을 품고 줄바꿈으로 끝나지 않을 때 | 넣은 첫 줄이 원래 줄의 id를 가져갔다 | 원래 줄이 자기 바이트가 든 줄에서 id를 지킨다(4.3절 사례) |
| 바닥난 id와 판 | 오류가 둘이었다 | `Exhausted` 하나다 |
| 판의 글 표현 | 있었다 | 없다 |
| 표면에 없는 것 | 행, 칸, 매개변수의 어휘. 표 형식 방언과 그 진단. 폼 편집. 행 옮기기와 복제. 줄 비교 | 물리 줄, 바이트 범위, 패치뿐이다 |

## 7. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| `parse`, `apply`, `apply_merged`, `undo`, `redo`의 본문 | 구현 꾸러미 S1-1(1단계 물결 1). 마지막 본문과 함께 `NotInThisStage`가 없어진다 |
| 줄 비교와 조각별 반영(설계 11장이 이 크레이트에 둔 것) | 계약 27과 함께 온다(꾸러미 S1-C의 결정 OD-19, OD-42) |
| 주석과 빈 줄의 소속 | 스크립트의 일이다. 계약 22 |
| 줄을 옮기면서 id를 지키는 편집 | 계약 13에 들지 않는다. 2단계의 편집기 계약(계약 28)과 함께 계약 13을 넓혀 정한다. 1단계에는 그것을 쓰는 쪽이 없다 |
| 오류 열거(`TextError`, `EditError`)의 `Display`와 `std::error::Error` 구현 | 오지 않는다(2절). 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 가진다 |
| 그 밖의 타입의 `Display` | 정해진 것이 없다. 더하려면 출력의 정확한 글을 이 문서에 먼저 적는다 |

## 8. fixture

- `hbs_text::fixtures::document_lf(text: &str) -> TextDocument`. cargo 기능 `fixtures` 뒤에 있다. 하류 fixture가 `TextDocument`를 얻는 길이다.
- 손으로 만든다: 글을 LF 뒤마다 자르고, 줄의 순번과 id를 줄 순서로 1..n으로 준다. `parse`를 부르지 않는다. 결과는 같은 바이트를 방금 해석한 문서와 같은 값이다(4.1절 3번).
- 입력은 BOM 없이 LF만 쓰는 글이다. CR이 하나라도 있거나 BOM으로 시작하면 fixture 이름과 이유를 적은 `panic!`으로 알린다.
- 데이터 파일은 없다. 바이트가 중요한 사례(BOM, CRLF, 섞인 줄바꿈, 끝 줄바꿈 없음, 한글, 기본 평면 밖의 문자)는 시험 코드의 바이트 리터럴로 만든다(`quality-rules.md` TS-8).
- fixture 모듈은 크레이트 안쪽의 `LineId::from_raw(u64)`와 `TextDocument::from_parts(String, Option<ByteRange>, Vec<Line>)`를 부른다. 구현 꾸러미는 `src/fixtures/`를 고칠 수 없으므로 이 둘의 이름과 시그니처를 지킨다. 그 안의 표현은 바꿔도 된다.

## 9. 구현 꾸러미가 닫는 것

S1-1이 읽는 계약 문서는 이것 하나다. ACC-1.1을 닫는다.

- 속성 시험: 임의의 UTF-8 왕복(4.1절), 편집 국소성(4.2절), 편집과 되돌리기에서 id 안정(4.3절), 이력 상한(4.4절). 앞의 셋은 옛 핵의 속성 시험을 옮겨 오고, 이력 상한은 새로 쓴다.
- 이력 상한의 시험은 `undo`와 `redo` 뒤의 확인(4.4절 6~9번)도 다룬다.
- 합치는 편집(4.7절)은 옛 핵에 없어서 시험을 새로 쓴다. 편집과 합치는 편집을 섞은 임의의 순서에서 `undo` 한 번이 합쳐진 변경 전체를 되돌리는 것을 속성 시험으로 확인한다.
- 바이트 사례는 시험 코드의 바이트 리터럴로 쓴다: BOM, CRLF, 섞인 줄바꿈, 끝 줄바꿈 없음, 한글, 기본 평면 밖의 문자.
- `Ok(fixtures::document_lf(t)) == TextDocument::parse(t.as_bytes())`를 LF 글에 대해 확인한다.
- 원료는 옛 핵의 패치와 id 대응 알고리즘, 그리고 그 속성 시험이다. 6절이 다른 점이다.
- 골격의 시험 가운데 `NotInThisStage`를 확인하는 둘(`tests/document/`, `tests/buffer/`)은 본문을 채울 때 그 동작의 시험으로 바꾼다.
