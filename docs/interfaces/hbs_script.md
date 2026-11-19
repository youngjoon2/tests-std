# 접점 15: 스크립트 구문 부분집합과 조건 문법 (`hbs_script`)

계약 15의 설명 문서다. 골격과 fixture는 `crates/hbs_script/`에, 말뭉치는 `fixtures/s1/`에 있다.

- 크레이트: `hbs_script`. 순수 계층의 셋째 층이다. `hbs_text`와 `hbs_schema`에만 의존하고, 시험에서만 `proptest`를 쓴다.
- 하는 일: `.hbt` 문서를 줄마다 노드로 읽는다. 조건 하나를 읽는다(`.hbt`의 `expect`와 `always`, 시뮬레이션 모델의 `when`, 타입 파일의 `when`과 `safe.confirm`이 같은 문법을 쓴다).
- 하지 않는 일: 명령, 읽기, 타입, 단위가 무엇을 선언했는지 묻지 않는다. 타입 있는 노드는 "글이 이 꼴이다"라는 뜻이고 "실행할 수 있다"는 뜻이 아니다. 결합은 `hbs_plan`의 일이다.
- 상태: 계약을 병합할 때는 골격이다. 2절의 표가 그때 동작하는 것과 "이 단계에 없음"을 돌려주는 것을 가른다. 본문은 구현 꾸러미 S1-4가 채운다. 3절부터의 규칙은 본문이 채워진 뒤의 동작이다.
- 1단계는 HBT 1의 부분집합만 타입으로 읽는다. 그 밖의 올바른 HBT 1은 줄을 그대로 두고 진단 `not-supported-yet` 하나를 낸다. 어떤 줄도 버리거나 건너뛰지 않는다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| UTF-8, BOM과 줄바꿈 보존, 공백 들여쓰기와 첫 들여쓴 줄이 정하는 단위, ASCII 공백으로만 나누는 토큰, 줄 머리 키워드 29개, 이름의 꼴, 제목 줄, `#` 주석, `hbt 1`, 병합 충돌 표식 | 설계 6.2절 |
| 수와 양의 철자, 붙인 꼴과 띄운 꼴, 수 다음 낱말이 단위가 되는 조건, 따옴표 글자, `$` 참조, `+-` | 설계 6.3절 |
| 파일의 문법, `=` 양옆의 공백, 이름 없는 맨 앞 값, 벤더 동작, 구획 순서, 조건은 비교 하나 | 설계 6.4절 |
| 진단의 모양: 줄과 칸(칸은 유니코드 스칼라 수), 바이트 범위, 고정된 종류 이름, 층. 깨진 줄 하나에 진단 하나. `orphan-indent`, `tab-in-line`의 철자 | 설계 6.9절. 요구 HBT-10 |
| 줄마다 `LineId`, 토큰마다 바이트 범위 | 설계 6.10절. `hbs_text.md` |
| 크레이트의 몫: 명령 지식 없는 구문, 임의 깊이, 조건 문법(시뮬레이션 규칙과 공용) | 설계 11장 |
| 형식이 틀린 줄과 범위 밖의 줄은 원문 그대로 두고 그런 줄이 든 계획은 거부한다 | 설계 1장. `architecture/quality-rules.md` FB-7 |
| 1단계 부분집합(구문마다의 결과), 조건 문법, 공개 표면, 말뭉치의 목록, `.diag` 형식, "무손실"의 뜻 | 꾸러미 S1-C 계획 2.1절, 2.4절, 계약 15, 5장 |
| 부분집합 경계의 이름 하나 `not-supported-yet`(C-7), 새 종류 이름은 계약 저자가 정한다(OD-27) | 꾸러미 S1-C의 결정 |
| 수용 기준 ACC-1.4 | 설계 12장. `spec/requirements.md` |
| 문서 fixture가 담아야 하는 것, 바이트 성질의 시험 | `quality-rules.md` TS-3, TS-8 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 15절에 모았다. 주도 세션의 확인이 필요하다.

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Spanned`, `Name`, `Decimal`, `Diagnostic`은 `hbs_schema`의 것이고 `ByteRange`, `LineId`, `TextDocument`는 `hbs_text`의 것이다. 이 크레이트는 다시 내보내지 않는다.

```rust
pub fn parse(document: &TextDocument) -> Script;
pub fn parse_condition(text: &str) -> Result<Condition, Diagnostic>;

pub struct Script { pub nodes: Vec<Node>, pub diagnostics: Vec<Diagnostic>, pub indent_unit: Option<usize> }
pub struct Node { pub line: LineId, pub range: ByteRange, pub kind: NodeKind, pub children: Vec<Node> }
#[non_exhaustive] pub enum NodeKind {
    Version(Spanned<u32>), Uses(Uses), Test(Spanned<String>), About(Spanned<String>), Setup, Teardown,
    Action(Action), Within(Within), Expect(Condition), Always(Condition), Wait(Spanned<ValueExpr>),
    Unsupported(UnsupportedKind), Broken, Uninterpreted,
}
#[non_exhaustive] pub enum UnsupportedKind { Keyword(Keyword), ArgumentLine, VendorAction, Form }
pub enum Keyword { Hbt, Uses, Import, Group, Param, Test, About, Id, Tags, Duts, Needs, On, Watch, Setup, Teardown,
    Step, Within, Expect, Always, Never, Wait, Let, Call, Start, Stop, Attach, Repeat, For, In }   // + Copy
pub struct Uses { pub type_name: Spanned<Name>, pub role: Spanned<Name>, pub needs: Vec<Spanned<Name>> }
pub struct Action { pub role: Spanned<Name>, pub verb: Spanned<Name>, pub primary: Option<Spanned<ValueExpr>>, pub args: Vec<Argument> }
pub struct Argument { pub name: Spanned<Name>, pub value: Spanned<ValueExpr> }
#[non_exhaustive] pub enum ValueExpr { Number(Decimal), Quantity { number: Decimal, unit: Spanned<String> }, Word(Name), Unsupported }
pub struct Within { pub delay: Option<Spanned<ValueExpr>>, pub length: Spanned<ValueExpr>, pub full: Option<ByteRange> }
pub struct Condition { pub range: ByteRange, pub left: Operand, pub test: ConditionTest }
#[non_exhaustive] pub enum Operand {
    Reading { role: Spanned<Name>, reading: Spanned<Name>, field: Option<Spanned<Name>> },
    Bare(Spanned<Name>),
}
#[non_exhaustive] pub enum ConditionTest {
    Compare { op: Spanned<CompareOp>, value: Spanned<ValueExpr> },
    InRange { low: Spanned<ValueExpr>, high: Spanned<ValueExpr> },
}
pub enum CompareOp { Eq, Ne, Lt, Le, Gt, Ge }                                // + Copy
pub enum ScriptKind { VersionUnknown, TitleDuplicate, SectionOrder, UnknownKeyword, NumberInvalid, LineInvalid,
    TabInIndent, TabInLine, SpaceNotAscii, QuoteNotAscii, ConflictMarker, IndentNotMultiple, IndentJump,
    OrphanIndent, ChildNotAllowed, NotSupportedYet, NotInThisStage }       // + Copy. 끝 갈래는 골격에만 있다
impl ScriptKind { pub fn as_str(&self) -> &'static str; }
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `Script` | 문서 하나를 읽은 결과 | 바이트는 `TextDocument`에 남는다. 모든 범위는 그 스냅샷의 범위다. `nodes`는 파일 깊이의 줄이고 줄 순서다 |
| `Node` | 빈 줄도 주석 줄도 아닌 물리 줄 하나 | `line`은 그 줄의 `LineId`. `range`는 3.3절. `children`은 이 줄 아래의 줄이고 줄 순서다 |
| `NodeKind` | 줄이 무엇인가 | 타입 있는 갈래 11개, `Unsupported`, `Broken`, `Uninterpreted` |
| `UnsupportedKind` | 부분집합 밖의 어느 것인가 | `Keyword`는 뒤 계약의 머리 키워드, `ArgumentLine`은 명령 아래의 인자 줄, `VendorAction`은 `역할.벤더.동작`, `Form`은 1단계 꼴로 시작해 뒤 계약의 꼴로 이어지는 줄 |
| `Keyword` | 줄 머리 키워드 29개 | 설계 6.2절의 순서 그대로다. `parse`가 `UnsupportedKind::Keyword`에 담는 것은 1단계 밖의 19개뿐이다 |
| `ValueExpr` | 글이 준 값 하나 | 수는 쓴 그대로의 `Decimal`. 양의 단위는 쓴 낱말 그대로이고 찾아보지 않는다. `Unsupported`는 뒤 계약의 값 꼴이고 그 글은 `Spanned`의 범위가 가진다 |
| `Condition` | 조건 하나 | `range`는 왼쪽 피연산자의 첫 바이트부터 마지막 값의 끝까지. 이 크레이트가 돌려준 조건 안에는 `ValueExpr::Unsupported`가 없다(6절) |
| `ScriptKind` | 이 크레이트가 내는 지적의 종류 | `as_str()`이 `Diagnostic::kind`에 들어가는 고정 이름이다(7절) |

이 계약의 타입에는 `Display` 구현이 없다. 진단을 `파일:줄:칸`으로 보이는 일은 문서를 가진 쪽이 `range`에서 한다(`hbs_schema.md` 9.2절).

계약을 병합할 때의 골격:

| 동작한다(시험이 있다) | "이 단계에 없음"을 돌려준다 |
|---|---|
| 모든 타입(평범한 데이터) | `parse` → 노드가 없고 진단이 하나인 `Script`. 그 진단은 종류 `not-in-this-stage`, 심각도 `error`, 범위 `0..0`이다 |
| `ScriptKind::as_str` | `parse_condition` → `Err`(같은 진단) |
| `fixtures`의 전부(12절) | |

- 골격의 `parse`가 내는 것은 오류 진단이다. 그래서 골격 위에서 만든 계획은 거부된다. "테스트가 없는 파일"로 읽히지 않는다.
- `ScriptKind::NotInThisStage`는 S1-4가 두 본문을 채우면서 없앤다. 호출자는 이 갈래를 이름으로 가려 쓰지 않는다.
- `parse_condition`에는 clippy의 `result_large_err`를 이유와 함께 받아들인 표시가 있다. 계획이 오류 타입을 `Diagnostic` 그대로로 정했기 때문이다. 그대로 둔다.

## 3. 줄

`parse`는 `document.lines()`를 위에서 아래로 본다. 줄의 **내용**은 `Line::content`의 글이다. 줄바꿈과 BOM은 `hbs_text`가 이미 뺐다. LF가 뒤따르지 않는 CR은 내용이다(`hbs_text.md` 3절).

### 3.1 빈 줄, 주석 줄, 노드 줄

- **들여쓰기**는 내용의 맨 앞에서 U+0020과 U+0009가 이어지는 가장 긴 구간이다.
- **빈 줄**: 들여쓰기 뒤에 아무것도 없는 줄. 노드도 진단도 없다.
- **주석 줄**: 들여쓰기 뒤의 첫 바이트가 `#`인 줄. 노드도 진단도 없다. 들여쓰기 단위(4.1절)와 `orphan-indent`(4.3절)를 정할 때만 본다.
- 그 밖의 줄은 모두 **노드 줄**이다. 노드 줄 하나가 `Node` 하나가 된다.

### 3.2 토큰, 따옴표 구간, 주석

노드 줄의 들여쓰기 뒤를 왼쪽에서 오른쪽으로 읽는다.

- **토큰**은 U+0020이 아닌 바이트가 이어지는 구간이다. 토큰을 나누는 것은 U+0020뿐이다(설계 6.2절).
- **따옴표 구간** 안의 U+0020은 토큰을 끊지 않는다.
  - 토큰 안에서 `"`를 만나면 다음의 탈출되지 않은 `"`까지가 구간이다. `\` 다음의 한 글자는 건너뛴다.
  - `'`를 만나면 다음의 `'`까지가 구간이다. 구간 안의 `''`는 작은따옴표 한 글자이고 구간을 끝내지 않는다.
  - 닫는 따옴표가 없으면 구간은 내용의 끝까지다.
- **제목 줄**: 첫 토큰이 정확히 `test`이거나 `about`인 줄. 이 줄에는 주석도 따옴표 구간도 없다. 키워드 뒤의 U+0020들을 건너뛴 곳부터 내용의 끝까지가 **제목**이다. 제목 안에서는 `#`, 탭, 따옴표, ASCII가 아닌 공백이 모두 글자다. 줄 끝의 공백도 제목에 든다.
- 제목 줄이 아닌 줄에서, 따옴표 구간 밖에 있고 토큰의 첫 바이트인 `#`은 **주석**을 시작한다. 거기서 내용의 끝까지가 주석이다. 토큰의 첫 바이트가 아닌 `#`(`a#b`, `on#`)은 글자다.
- **코드**는 첫 토큰의 시작부터 주석 앞 마지막 토큰의 끝까지다.

### 3.3 `Node::range`

- 제목 줄: 첫 토큰의 시작부터 내용의 끝까지.
- 그 밖의 줄: 코드. 그래서 들여쓰기, 줄 끝 주석, 주석 앞의 공백, 줄 끝의 공백, 줄바꿈, BOM이 들지 않는다.
- 줄의 종류와 무관하다. `Broken`, `Unsupported`, `Uninterpreted` 줄의 범위도 이 규칙이다.

## 4. 구조

### 4.1 들여쓰기 단위

파일의 줄 가운데, 빈 줄이 아니고 들여쓰기가 비어 있지 않으며 그 들여쓰기가 U+0020만으로 된 첫 줄이 단위를 정한다. 단위는 그 줄의 들여쓰기 칸 수다. 주석 줄도 이 줄이 될 수 있다. `Script::indent_unit`이 그 값이고, 그런 줄이 없으면 `None`이다.

### 4.2 줄이 놓이는 자리

상태는 둘이다.

- **사슬**: 지금 열려 있는 줄들. 깊이 0, 1, 2, …의 줄이 하나씩이다. 처음에는 비어 있다.
- **묶는 머리**: 바로 앞의 `Unsupported`나 `Broken` 줄. 없을 수 있다.

노드 줄마다 다음을 차례로 본다. 먼저 맞는 것이 그 줄의 결과다.

1. **묶인 줄.** 묶는 머리가 있고, 이 줄의 들여쓰기가 머리의 들여쓰기로 시작하면서 더 길면: `Uninterpreted`이고 머리의 자식이다. 진단이 없다. 사슬과 머리는 그대로다. 그렇지 않으면 머리를 잊고 다음으로 간다.
2. **줄 머리의 탭.** 들여쓰기에 U+0009가 있으면: `Broken`이고 종류는 `tab-in-indent`다. 깊이를 모르는 줄이다(아래).
3. **배수가 아님.** 들여쓰기 칸 수가 단위의 배수가 아니면: `Broken`, `indent-not-multiple`. 깊이를 모르는 줄이다.
4. **깊이.** 깊이 d는 칸 수를 단위로 나눈 값이다(들여쓰기가 없으면 0). 사슬에서 깊이가 d 이상인 줄을 닫는다. d가 0이면 부모는 파일이다. d가 1 이상이면 사슬의 가장 깊은 줄의 깊이가 d − 1일 때 그 줄이 부모다. 부모가 없으면: `Broken`이고 종류는 4.3절이 정한다. 깊이를 모르는 줄이다. (사슬의 깊이는 0부터 빈틈이 없으므로, 부모가 없는 것은 줄이 사슬의 가장 깊은 줄보다 두 단계 이상 깊을 때뿐이고 그때 닫힌 줄은 없다.)
5. **꼴.** 부모가 정해졌다. 줄의 꼴을 읽는다(5절). 줄은 부모의 마지막 자식이 되고(부모가 파일이면 `Script::nodes`의 끝에 놓인다), 깊이 d로 사슬에 들어간다. 결과가 `Unsupported`나 `Broken`이면 이 줄이 묶는 머리가 된다.

**깊이를 모르는 줄**(2, 3, 4번의 `Broken`)은 사슬의 가장 깊은 줄의 마지막 자식이 된다. 사슬이 비었으면 `Script::nodes`의 끝에 놓인다. 사슬은 바뀌지 않는다. 이 줄이 묶는 머리가 된다.

이 규칙의 결과:

- 노드를 바깥에서 안으로, 위에서 아래로 읽으면 문서의 노드 줄이 줄 순서대로 한 번씩 나온다.
- `Uninterpreted` 줄은 머리의 자식으로 나란히 놓인다. 서로를 품지 않고 자식이 없다.
- `Unsupported`나 `Broken` 줄의 자식은 `Uninterpreted`뿐이다.
- 깨진 줄은 사슬을 건드리지 않거나 자기 깊이에만 들어간다. 그래서 그 뒤의, 머리 아래가 아닌 줄은 평소대로 읽힌다(설계 6.9절: "다음 줄에서 해석을 잇는다").
- 줄 머리에 탭이 있는 줄들은 저마다 `Broken`이다. 진단 `tab-in-indent`는 파일에서 그런 줄 가운데 첫 줄에만 붙는다(설계 6.2절: "파일당 진단 하나"). 나머지는 진단 없는 `Broken`이다.
- 병합 충돌 표식 줄은 보통의 `Broken` 줄이다. 들여쓰기가 없으므로 깊이 0에 놓이고, 그 뒤의 들여쓴 줄은 다음 깊이 0의 줄이 나올 때까지 그 표식에 묶인다.

### 4.3 `indent-jump`와 `orphan-indent`

4.2절 4번에서 부모가 없는 줄, 곧 사슬의 가장 깊은 줄보다 두 단계 이상 깊은 줄(사슬이 비었는데 깊이가 1 이상인 줄 포함)이다.

- 사슬의 가장 깊은 줄(사슬이 비었으면 파일의 처음)과 이 줄 사이에, 들여쓰기가 정확히 (d − 1) × 단위 칸의 U+0020인 주석 줄이 있으면 `orphan-indent`다. 부모가 되었을 줄이 주석이 된 경우다.
- 없으면 `indent-jump`다.

### 4.4 자리가 받는 줄

4.2절 5번에서 줄의 머리가 1단계의 꼴일 때(5.1절), 부모가 그 줄을 받는지 본다. 받지 않으면 `Broken`이고 종류는 `child-not-allowed`다.

| 부모 | 받는 줄 |
|---|---|
| 파일(깊이 0) | `hbt`, `uses`, `setup`, `teardown`, `test` |
| `test` | `about`, `setup`, `teardown`, 명령, `within`, `expect`, `always`, `wait` |
| `setup`, `teardown` | 명령, `within`, `expect`, `always`, `wait` |
| 명령 | `within` |
| `within` | `expect`, `always` |
| `hbt`, `uses`, `about`, `expect`, `always`, `wait` | 없음 |

- `always`가 창 밖에 있는 것, `within`이 블록 자리에 있는 것, 파일 범위의 `setup`과 `teardown`은 여기서 막지 않는다. 타입으로 읽고, 받아들일지는 `hbs_plan`이 정한다.
- 뒤 계약의 머리 키워드로 시작하는 줄, 벤더 동작, 인자 줄은 자리를 따지지 않는다. 어디에 있든 `Unsupported`다.

### 4.5 구획 순서

타입 있는 줄이 형제 사이에서 제자리에 있는지 본다. 틀리면 그 줄은 **타입을 지키고** 진단 `section-order` 하나를 받는다. 그 줄의 자식은 평소대로 읽힌다.

- 파일: `hbt`는 파일의 첫 노드 줄일 때만 제자리다. 나머지는 `uses` 1, `setup` 2, `teardown` 3, `test` 4의 번호를 가진다.
- `test` 아래: `about` 0, `setup` 1, 본문(명령, `within`, `expect`, `always`, `wait`) 2, `teardown` 3.
- 줄의 번호가 같은 부모 아래에서 앞서 제자리에 놓인 줄들의 가장 큰 번호보다 작으면 틀린 것이다.
- `setup`과 `teardown`은 부모 아래에 하나씩이다. 같은 번호의 줄이 이미 제자리에 있으면 틀린 것이다.
- 틀린 줄은 "가장 큰 번호"를 바꾸지 않는다.
- `setup`, `teardown`, 명령, `within` 아래에는 순서가 없다.
- `Unsupported`, `Broken`, `Uninterpreted` 줄은 순서에 끼지 않는다. 번호를 올리지도 않고 지적받지도 않는다.

### 4.6 제목 중복

타입 있는 `test` 줄의 제목이, 파일에서 그보다 앞선 타입 있는 `test` 줄의 제목과 바이트로 같으면 뒤의 줄이 진단 `title-duplicate`를 받는다. 줄은 타입을 지킨다. 첫 줄은 지적받지 않는다.

## 5. 줄의 꼴

### 5.1 머리 토큰

줄의 첫 토큰으로 가른다. 위에서부터 먼저 맞는 것이다.

| 첫 토큰 | 줄 |
|---|---|
| 정확히 `<<<<<<<`, `=======`, `>>>>>>>` 가운데 하나 | `Broken`, `conflict-marker` |
| 정확히 `test`, `about` | 제목 줄(5.4절). 아래의 글자 검사를 하지 않는다 |
| (여기서 5.2절의 글자 검사를 한다) | |
| 1단계 키워드 `hbt`, `uses`, `setup`, `teardown`, `within`, `expect`, `always`, `wait` | 그 구문(5.4절) |
| 그 밖의 머리 키워드 `import group param id tags duts needs on watch step never let call start stop attach repeat for in` | `Unsupported(Keyword(k))`, `not-supported-yet`. 줄의 나머지는 보지 않는다 |
| 이름 둘을 점 하나로 이은 것(`main.set`) | 명령(5.4절) |
| 이름 셋을 점으로 이은 것(`main.acme.ramp`) | `Unsupported(VendorAction)`, `not-supported-yet`. 줄의 나머지는 보지 않는다 |
| 부모가 타입 있는 명령이고, 첫 토큰이 `이름=`로 시작하거나, 첫 토큰이 이름이고 다음 토큰이 `=`로 시작하는 줄 | `Unsupported(ArgumentLine)`, `not-supported-yet` |
| 그 밖 | `Broken`, `unknown-keyword` |

- 키워드와 이름은 대소문자를 가린다. `Test`는 키워드가 아니다.
- 키워드는 줄 머리에서만 키워드다. `on.set`은 역할 `on`의 명령이다.
- 1단계의 머리(1단계 키워드, `test`, `about`, 명령)는 이 다음에 자리(4.4절)를 보고, 그다음에 줄의 나머지를 읽는다.

### 5.2 글자 검사

제목 줄이 아닌 줄의 코드에서, 따옴표 구간 밖에 다음 글자가 있으면 줄은 `Broken`이다. 가장 앞의 글자 하나가 종류와 범위를 정한다.

| 글자 | 종류 |
|---|---|
| U+0009 | `tab-in-line` |
| U+00A0, U+3000 | `space-not-ascii` |
| U+2018, U+2019, U+201C, U+201D | `quote-not-ascii` |

주석 안, 제목 안, 따옴표 구간 안의 이 글자들은 보지 않는다.

### 5.3 조각과 값

줄의 나머지는 **조각**으로 읽는다. 조각은 토큰이다. 명령 줄에서만, 따옴표 구간 밖의 `=`가 저 혼자 조각이 되어 토큰을 나눈다(`voltage=12V`는 `voltage`, `=`, `12V`. 설계 6.4절: "`=` 양옆의 공백은 받아들인다"). 비교 연산자, `in`, `..`, `+-`는 앞뒤가 띄어진 토큰일 때만 그 낱말이다.

**값**은 단순값 하나, 또는 `단순값 +- 단순값`이다. 단순값은 다음 가운데 하나다.

1. **수 꼴 조각.** 첫 글자가 숫자이거나, `+`나 `-` 다음이 숫자나 `.`이거나, `.` 다음이 숫자인 조각. 아래를 차례로 보고 먼저 맞는 것이 결과다.
   - 부호를 뗀 글이 `0x`와 16진 숫자로, 또는 `0b`와 `0`이나 `1`로 시작하면 뒤 계약의 값 꼴이다.
   - 그 밖에는 부호, 정수부(숫자 0개 이상), 그리고 `.`이 있으면 소수부(숫자 0개 이상)를 가장 길게 읽는다. 남은 글이 나머지다.
   - 나머지가 `_`와 숫자로 시작하면 뒤 계약의 값 꼴이다(`1_000`).
   - 정수부가 비었거나(`.5`), `.`이 있는데 소수부가 비었거나(`5.`), 정수부가 두 자리 이상이면서 `0`으로 시작하면(`012`, `00.5`) 줄은 `Broken`, `number-invalid`다.
   - 읽은 수(부호, 정수부, 소수부)를 `Decimal`이 담지 못하면(소수점 뒤 30자리 초과, `i128` 초과) 그것도 `number-invalid`다.
   - 나머지가 비어 있지 않으면 `Quantity`다. 단위는 나머지 그대로다(`12V`의 `V`, `1e3`의 `e3`).
   - 나머지가 비었고 다음 조각이 단위 낱말이면 `Quantity`다. 값의 범위는 수의 시작부터 단위의 끝까지다(`0.1 A`).
   - 그 밖에는 `Number`다.
2. **이름인 조각.** `Word`다(`on`, `true`도 낱말이다).
3. **뒤 계약의 값 꼴.** 조각 전체가 큰따옴표 구간 하나(`"BOOT OK"`), 작은따옴표 구간 하나(`'a b'`), `hex`와 큰따옴표 구간 하나(`hex"DE AD"`), 또는 `$`와 이름과 그 뒤의 `.이름`들(`$dut.rail.vbat.nominal`)인 것.
4. 그 밖의 조각은 값이 아니다. 줄은 `Broken`, `line-invalid`다. 닫히지 않은 따옴표 구간이 든 조각도 값이 아니다.

**단위 낱말**은 수 다음의 조각이 다음을 모두 채울 때다(설계 6.3절: "수 다음의 낱말은, 뒤에 `=`가 오지 않고 그 자리의 키워드가 아니면 단위다").

- `=`가 아니고, 그다음 조각이 `=`가 아니다.
- 첫 글자가 숫자, `+`, `-`, `.`, `"`, `'`, `$`가 아니고, 따옴표 구간이 없다.
- 그 자리의 키워드가 아니다: `within` 줄의 `full`, 조건의 `for`.

단위는 쓴 그대로 둔다. 표에서 찾지 않는다. 모르는 단위(`Ms`, `e3`)는 `hbs_plan`이 지적한다.

값의 결과:

- 뒤 계약의 값 꼴이 하나라도 든 값, 그리고 `+-`가 든 값은 `ValueExpr::Unsupported`다. 범위는 값 전체다(`12 V +- 100 mV`는 `12`부터 `mV`까지).
- `+-` 뒤에 단순값이 없으면 줄은 `Broken`, `line-invalid`다.
- 수의 범위는 조각이다. `Spanned<ValueExpr>`의 범위에는 부호와 붙은 단위가 든다.

### 5.4 구문

"끝"은 코드의 끝이다. 표의 꼴에 맞지 않는 줄은 `Broken`, `line-invalid`다.

| 줄 | 꼴 | 결과 |
|---|---|---|
| `hbt` | `hbt N` 끝. N은 ASCII 숫자만으로 된 토큰 | `Version`. N이 1이 아니면 타입을 지키고 진단 `version-unknown`. N이 두 자리 이상이면서 `0`으로 시작하거나 `u32`에 들지 않으면 `Broken`, `number-invalid` |
| `uses` | `uses 타입 역할` 끝, 또는 `uses 타입 역할 needs 그룹 …` 끝(그룹 하나 이상). 타입, 역할, 그룹은 이름 | `Uses`. 타입이 이름 둘 이상을 점으로 이은 것(`acme.chamber`)이면 `Unsupported(Form)`, `not-supported-yet`이고 나머지는 보지 않는다 |
| `test`, `about` | 키워드와 제목 | `Test`, `About`. 값은 제목의 글, 범위는 제목. 제목이 비었으면 `Broken`, `line-invalid` |
| `setup`, `teardown` | 키워드 끝 | `Setup`, `Teardown` |
| 명령 | `역할.동작 [값] {이름 = 값}` 끝 | `Action`. 머리 다음 조각이 이름이고 그다음이 `=`이면 이름 붙은 인자이고, 아니면 맨 앞 값(`primary`)이다. 맨 앞 값은 하나까지이고 이름 붙은 인자보다 앞이다 |
| `within` | `within 값` 끝, `within 값 .. 값` 끝, 그리고 둘 다 끝 앞에 `full`이 올 수 있다 | `Within`. `..`이 있으면 앞의 값이 `delay`, 뒤의 값이 `length`. `full`은 그 낱말의 범위 |
| `wait` | `wait 값` 끝 | `Wait`. 둘째 토큰이 정확히 `until`이면 `Unsupported(Form)`, `not-supported-yet`이고 나머지는 보지 않는다 |
| `expect`, `always` | 키워드와 조건(6절) 끝 | `Expect`, `Always`. 조건이 뒤 계약의 꼴이면 `Unsupported(Form)`, `not-supported-yet` |

- 명령, `within`, `wait`의 값이 `ValueExpr::Unsupported`이면 줄은 타입을 지키고 진단 `not-supported-yet` 하나를 받는다. 범위는 그런 값 가운데 첫 값이다.
- 줄은 왼쪽에서 오른쪽으로 읽고, 처음 걸린 것이 결과다. `Broken`이나 `Unsupported`가 된 줄의 진단은 그 하나뿐이다. 그 앞에서 본 `Unsupported` 값의 진단은 내지 않는다.
- 인자 이름이 겹치는지, 동작이 맨 앞 값을 받는지, 값의 타입과 단위가 맞는지는 보지 않는다. `hbs_plan`의 일이다.

## 6. 조건 문법과 `parse_condition`

```
cond    = operand ( OP value | "in" value ".." value )
operand = NAME "." NAME [ "." NAME ]        # 역할.읽기[.필드]
        | NAME                              # 맨 이름
OP      = "==" | "!=" | "<" | "<=" | ">" | ">="
value   = NUMBER [ UNIT ] | WORD            # 5.3절의 Number, Quantity, Word
```

`parse_condition(text)`는 `text` 전체를 조건 하나로 읽는다.

- `text`를 3.2절의 토큰으로 나눈다. 주석은 없다: `#`은 글자다. 앞뒤의 U+0020은 버린다.
- 5.2절의 글자가 따옴표 구간 밖에 있으면 `Err`이고 종류와 범위는 그 표와 같다.
- 피연산자는 토큰 하나다. 이름 하나면 `Operand::Bare`, 이름 둘이나 셋을 점으로 이은 것이면 `Operand::Reading`이다.
- 연산자, `in`, `..`은 저 혼자 토큰이어야 한다. `main.output==on`은 조건이 아니다.
- `in low .. high`는 `ConditionTest::InRange`다.
- 결과와 진단의 범위는 `text` 안의 바이트 위치다.

| `text` | 결과 |
|---|---|
| 위 문법 그대로이고 값이 `Number`, `Quantity`, `Word` | `Ok(Condition)` |
| 뒤 계약의 꼴(아래) | `Err`, 종류 `not-supported-yet`, 범위는 첫 토큰의 시작부터 마지막 토큰의 끝까지 |
| 수가 5.3절의 `number-invalid` | `Err`, 종류 `number-invalid`, 범위는 그 수 꼴 조각 |
| 그 밖(토큰이 없는 글 포함) | `Err`, 종류 `line-invalid`, 범위는 첫 토큰의 시작부터 마지막 토큰의 끝까지. 토큰이 없으면 `0..0` |

뒤 계약의 꼴은 왼쪽에서 읽다가 다음을 만난 경우다. 그 뒤의 글은 보지 않는다.

- 피연산자 자리의 토큰이 `call`이거나 `$`로 시작한다.
- 피연산자 뒤에 토큰이 없다(비교 없는 읽기, "발생한다").
- 피연산자 다음 토큰이 `contains`이거나 `matches`다.
- 피연산자 다음 토큰이 `이름=`로 시작하거나, 이름이고 그다음 토큰이 `=`로 시작하되 `==`가 아니다(읽기의 인자).
- 값이 5.3절의 `ValueExpr::Unsupported`다(`0x30`, `"text"`, `$ref`, `12 V +- 100 mV`).
- 비교나 범위가 끝난 뒤의 토큰이 `for`다.

그래서 `Ok`인 조건에는 `ValueExpr::Unsupported`가 없다. 진단은 모두 심각도 `error`, 층 `syntax`다.

`parse`는 `expect`와 `always` 뒤의 코드를 같은 규칙으로 읽는다.

| 조건의 결과 | 줄 |
|---|---|
| `Ok` | `Expect`, `Always`. 범위는 문서의 범위다 |
| `not-supported-yet` | `Unsupported(Form)`. 진단의 범위는 `Node::range` |
| `number-invalid` | `Broken`. 진단의 범위는 그 수 꼴 조각 |
| `line-invalid` | `Broken`. 진단의 범위는 `Node::range` |

세 문맥이 같은 해석기를 쓴다. 어느 피연산자를 받는지는 문맥이 정하고, 받지 않는 피연산자는 그 문맥의 진단이다. 구문 오류가 아니다.

| 문맥 | 받는 왼쪽 피연산자 | 확인하는 곳 |
|---|---|---|
| `.hbt`의 `expect`, `always` | `역할.읽기[.필드]` | `hbs_plan` |
| 시뮬레이션 모델의 `when` | `역할.읽기[.필드]` | `hbs_bench`, `hbs_sim` |
| 타입 파일의 `twin.*.when`, `safe.confirm` | 맨 이름 | `hbs_catalog` |

## 7. 진단

`Diagnostic::kind`는 `DiagnosticKind(kind.as_str())`이고 `kind`는 `ScriptKind`의 갈래다. 심각도는 모두 `error`다. `data`는 언제나 `DiagnosticData::None`이다. `message`는 사람이 읽는 한국어 문장이고 계약이 아니다. 아무것도 그 글에 기대지 않는다.

층은 이렇게 가른다: 그 줄의 글만으로 정해지면 `syntax`, 다른 줄과의 관계로 정해지면 `structure`. `binding`은 이 크레이트가 내지 않는다.

| 이름 | 층 | 줄 | 범위 |
|---|---|---|---|
| `version-unknown` | `syntax` | `Version`(타입을 지킨다) | 수 토큰 |
| `title-duplicate` | `structure` | `Test`(타입을 지킨다) | 제목 |
| `section-order` | `structure` | 타입 있는 줄(타입을 지킨다) | `Node::range` |
| `not-supported-yet` | `syntax` | `Unsupported(..)` | `Node::range` |
| `not-supported-yet` | `syntax` | `Unsupported` 값이 든 타입 있는 줄 | 그런 값 가운데 첫 값 |
| `unknown-keyword` | `syntax` | `Broken` | 첫 토큰 |
| `number-invalid` | `syntax` | `Broken` | 그 수 꼴 조각(붙은 단위 포함, 띄운 단위 제외) |
| `line-invalid` | `syntax` | `Broken` | `Node::range` |
| `tab-in-indent` | `syntax` | `Broken` | 그 줄의 들여쓰기 |
| `tab-in-line` | `syntax` | `Broken` | 그 탭 한 바이트 |
| `space-not-ascii` | `syntax` | `Broken` | 그 글자 |
| `quote-not-ascii` | `syntax` | `Broken` | 그 글자 |
| `conflict-marker` | `syntax` | `Broken` | 표식 토큰(7바이트) |
| `indent-not-multiple` | `structure` | `Broken` | `Node::range` |
| `indent-jump` | `structure` | `Broken` | `Node::range` |
| `orphan-indent` | `structure` | `Broken` | `Node::range` |
| `child-not-allowed` | `structure` | `Broken` | `Node::range` |
| `not-in-this-stage` | `syntax` | (골격의 두 본문만) | `0..0` |

줄 하나의 진단 수:

- `Unsupported` 줄: 정확히 하나.
- `Broken` 줄: 정확히 하나. 예외는 줄 머리의 탭으로 깨진 줄 가운데 파일의 첫 줄이 아닌 줄뿐이고, 그 줄에는 진단이 없다.
- `Uninterpreted` 줄: 없다.
- 타입 있는 줄: 없거나, 다음에서 하나씩이다: 그 줄의 구문 지적(`version-unknown`이나 값의 `not-supported-yet`), `section-order`, `title-duplicate`.

`Script::diagnostics`는 범위의 시작 순서다. 위의 범위 규칙에서, 한 문서의 두 진단은 같은 바이트에서 시작하지 않는다.

`not-supported-yet`은 "HBT 1의 꼴이지만 이 단계의 부분집합 밖이다"라는 뜻이고 골격 표시가 아니다. 뒤 계약의 머리로 시작한 줄은 나머지가 올바른지 보지 않았다. 1단계가 끝나도 남고, 부분집합을 넓히는 계약(22)이 없앤다.

## 8. 보장

1. `parse`는 어떤 문서에도 실패하지 않고 panic하지 않는다.
2. 빈 줄도 주석 줄도 아닌 줄은 정확히 한 `Node`에 든다. 노드를 바깥에서 안으로, 위에서 아래로 읽으면 그 줄들이 줄 순서대로 나온다.
3. `Node::range`는 들여쓰기, 줄 끝 주석, 줄바꿈, BOM을 뺀 그 줄이다(3.3절).
4. 토큰의 범위는 문서의 범위이고, `document.text(range)`는 쓴 그대로의 토큰이다. 한 줄의 토큰 범위들은 줄 순서이고, 겹치지 않고, `Node::range` 안에 있다. 양의 단위 범위는 그 값의 범위 안에 있다.
5. 깨진 줄과 범위 밖의 줄의 진단 수는 7절과 같다. 그 아래의 줄은 진단을 더하지 않는다.
6. 진단은 범위의 시작 순서이고 종류는 7절의 고정 이름이다.
7. 양의 단위는 쓴 그대로이고 찾아보지 않는다. 어휘 분석에 단위 표가 없다.
8. 어떤 결과도 동작, 읽기, 타입이 선언한 것에 기대지 않는다. 같은 바이트는 같은 `Script`를 준다.
9. `parse_condition`은 어떤 글에도 panic하지 않는다. `Ok`인 조건 안에는 `ValueExpr::Unsupported`가 없다.
10. `.hbt` 줄의 조건과 `parse_condition`은 같은 문법이다. 같은 조건 글에 대해, `Ok`이면 범위의 기준점만 다른 같은 `Condition`이고 `Err`이면 같은 종류다.

## 9. "무손실"의 뜻 (ACC-1.4)

스크립트에는 직렬화가 없다. 바이트는 `hbs_text`에 남는다. 그래서 무손실은 다음 둘로 본다.

- **덮음.** 노드의 줄을 차례로 읽은 것이, 문서의 줄 가운데 빈 줄도 주석 줄도 아닌 것과 정확히 같다. 하나도 빠지지 않고 한 번씩이다.
- **정확한 범위.** 모든 토큰 범위에서 `document.text(range)`가 쓴 그대로의 토큰이다(`12V`, `voltage`, 줄 끝까지의 제목). 한 줄 안의 범위는 줄 순서이고, 겹치지 않고, `Node::range` 안에 있다. BOM, 줄바꿈, 들여쓰기, 줄 끝 주석이 들지 않는다.

임의의 UTF-8 문서에 대한 속성 시험이 덮음과 범위 규칙을 확인하고, 말뭉치 파일마다의 시험이 토큰의 글을 확인한다. 줄을 빠뜨리거나, 제목을 다듬거나, 범위를 한 바이트 밀어 쓴 해석기는 실패한다.

## 10. 호출자가 가정하면 안 되는 것

- 타입 있는 노드를 실행할 수 있다. 결합은 `hbs_plan`의 일이다. 타입 있는 줄에도 진단이 있을 수 있다(7절).
- 역할, 동작, 읽기, 필드, 단위가 있다. 이름은 꼴만 본 것이다.
- `ValueExpr::Word`가 열거 낱말이다. 역할일 수도, `true`일 수도 있다. 선언에 대어 보는 쪽이 정한다.
- `ValueExpr::Number`에 단위가 필요 없다. 단위가 빠진 양도 `Number`로 읽힌다(`hbs_plan`의 `unit-missing`).
- `Decimal`이 부호의 철자를 기억한다(`+12`, `-0`). 그것은 토큰의 글에 있다.
- `Operand::Bare`가 `.hbt`에서 허용된다. 구문은 받고 `hbs_plan`이 지적한다.
- `parse_condition`의 범위가 파일의 위치다. `text` 안의 위치다. TOML 문자열에는 탈출이 있을 수 있으므로, 타입 파일과 시뮬레이션 모델의 복호기는 문자열 전체의 범위로 알린다.
- `Unsupported`나 `Broken` 줄의 자식에 타입이 있다. 모두 `Uninterpreted`다.
- `Uninterpreted` 줄의 글이 올바르다. 그 줄은 읽지 않았다.
- `indent_unit`이 2다. 파일이 정한다. 들여쓴 줄이 없으면 `None`이다.
- 범위가 다른 스냅샷에서도 맞다(`hbs_text.md`).
- `Diagnostic::message`의 글. `Debug` 출력의 모양.
- `parse`의 비용. 이 계약은 정하지 않는다.

## 11. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| `parse`와 `parse_condition`의 본문 | 구현 꾸러미 S1-4(1단계 물결 2a). 본문과 함께 `NotInThisStage`가 없어진다 |
| 전체 문법: 그룹, `param`, `import`, `step`, `let`, `call`, `start`·`stop`·`attach`, `repeat`, `for each`, `watch`, `never`, 테스트 머리의 `id`·`tags`·`duts`·`needs`·`on fail`, 인자 줄, 벤더 동작, `wait until`, `for D`, 읽기의 인자, `contains`, `matches`, `$` 참조, 문자열과 바이트, `0x`·`0b`·`_`, `+-`, 팩의 타입 이름 | 계약 22. 그때 `not-supported-yet`의 자리가 타입으로 바뀐다 |
| `step` 줄의 제목(1단계에서는 `step` 줄을 코드로 나눠 `Node::range`를 정한다) | 계약 22 |
| 6.6절의 의미 표, 창과 판정 줄의 문맥 검사 | `hbs_plan`(계약 43)과 계약 25 |
| 구조 편집과 `reparented`, `hbs fmt`, 주석과 빈 줄의 소속 | 계약 22 |
| 6.9절의 전체 오류 말뭉치, ASCII가 아닌 단위 글자의 진단과 수정, 빠른 수정 | 계약 22. 이 문서의 새 종류 이름은 그때 말뭉치에 합쳐진다 |
| `Keyword`와 `CompareOp`의 철자 함수 | 정해진 것이 없다. 쓰는 쪽이 생기면 계약 변경으로 더한다 |

## 12. fixture

### 12.1 데이터 (주인: 계약 15)

`.hbt` 파일은 `.gitattributes`의 `* -text` 아래에서 바이트 그대로다.

**시나리오 테스트 파일** `fixtures/s1/project/tests/<id>.hbt`. LF, BOM 없음, 2칸 들여쓰기, 탭 없음, 줄 끝 공백 없음, 끝 줄바꿈 하나.

| id | 줄 수 | 내용 |
|---|---|---|
| `pass` | 14 | 계획 1.3절이 실은 글 그대로 |
| `fail_current` | 14 | `pass`와 3번 줄(제목 `Power on draws high current`)과 9번 줄(범위 `0.4 A .. 0.5 A`)만 다르다 |
| `fail_teardown` | 23 | 테스트 둘. 3~10번 줄이 첫 테스트(`always main.current in 0.1 A .. 0.5 A`가 8번 줄), 12~23번 줄이 `pass`의 3~14번 줄에서 제목만 바꾼 것 |
| `limit_static` | 5 | 테스트 하나. `setup` 아래 5번 줄이 `main.set voltage=20V limit=2A`이고 그 밖에는 없다. 토큰 `20V`는 5번 줄 22칸, 바이트 `95..98` |
| `foreign_setpoint` | 7 | 계획 1.3절이 실은 글 그대로 |
| `nothing` | 2 | `uses supply main`과 주석 한 줄 |
| `no_verdict` | 9 | 계획 1.3절이 실은 글 그대로 |
| `peer_faults` | 33 | 테스트 열(아래) |

`peer_faults.hbt`의 테스트. 본문은 `done`이 아닌 첫 호출에서 끝나므로(계획 2.3절) 결함 하나에 테스트 하나를 두었다. 어느 테스트도 `teardown`이 없다. 재생 상대가 줄 대응의 결함을 답한다는 것은 이 파일이 아니라 대화록(계약 18)이 정한다.

| 테스트 줄 | 제목 | 본문 줄 | 계획 1.3절의 요구 가운데 겨냥한 것 |
|---|---|---|---|
| 3 | Output is switched on and left on | 4 `setup`, 5 `main.set voltage=12V limit=2A`, 6 `main.on` | 끝의 `device.safe`가 `commanded` false이고 확인 읽기가 여전히 `on` |
| 8 | Device rejects a setting | 9 `main.set voltage=12V limit=2A` | 동작의 `outcome` `rejected` |
| 11 | Device fails a setting | 12 같은 줄 | 동작의 `outcome` `failed` |
| 14 | Request is not sent | 15 같은 줄 | 오류 응답 `not_sent` |
| 17 | Adapter rejects a request | 18 같은 줄 | 오류 응답 `rejected` |
| 20 | Outcome of switching off is not known | 21 `main.off` | 오류 응답 `outcome_unknown` |
| 23 | Connection fails while switching off | 24 `main.off` | 오류 응답 `io` |
| 26 | Reading has an origin this version does not know | 27 `expect main.output == on` | 모르는 `origin` 철자의 읽기 |
| 29 | Reading has a value outside its type | 30 같은 줄 | 선언한 타입에 맞지 않는 읽기 값 |
| 32 | Reading has no earlier time bound | 33 같은 줄 | 보고된 `t`의 이른 쪽 경계가 알 수 없음인 값 |

**다이제스트** `fixtures/s1/digests/tests.txt`. 첫 줄 `hbs-digests 1`. 그다음 줄마다 `sha256:<소문자 16진수 64자>`, U+0020 둘, 저장소 뿌리에서의 경로(`/` 구분). 위 표의 순서로 여덟 줄이다. LF이고 끝 줄바꿈이 있다.

**바이트 사례** `fixtures/s1/script/lossless/`. 모두 부분집합 안의 글이라 진단이 없다.

| 파일 | 바이트 성질 | 함께 담은 꼴 |
|---|---|---|
| `bom_crlf.hbt` | 137바이트. UTF-8 BOM으로 시작하고 8줄이 모두 CRLF로 끝난다 | `hbt 1`, `uses … needs protection` |
| `mixed_endings.hbt` | 200바이트. BOM 없음. 10줄의 줄바꿈이 차례로 CRLF, LF, LF, CRLF, LF, CRLF, LF, CRLF, CRLF, LF | `within 100 ms .. 1 s full`, `>=` |
| `no_final_newline.hbt` | 88바이트. LF. 7번 줄(마지막)에 줄바꿈이 없다 | `wait 0.5 s` |
| `hangul_title.hbt` | 175바이트. LF. 3번 줄의 제목과 4번 줄의 설명이 한글이다(3바이트 글자). 5번 줄 앞까지가 113바이트이고 65글자다 | `!=` |
| `comments_and_blanks.hbt` | 426바이트. LF. 주석 줄(1, 4, 8, 12, 14, 17번), 줄 끝 주석(2, 9, 11, 13번), 빈 줄(3, 7번), 공백 네 칸뿐인 줄(10번), 제목 안의 `#`(5, 6번). 첫 들여쓴 줄이 주석 줄(4번, 2칸)이다 | `<` |

**진단 말뭉치** `fixtures/s1/script/diag/<사례>.hbt`와 `<사례>.diag`. `.hbt`는 LF이고 BOM이 없다.

`.diag`의 형식: 첫 줄 `hbs-diag 1`. 그다음 기대 진단마다 한 줄, 범위의 시작 순서.

```
<줄>:<칸> <심각도> <층> <종류> <시작>..<끝>
```

- 사이는 U+0020 하나씩이다. LF이고 끝 줄바꿈이 있다. 진단이 없는 사례는 첫 줄뿐이다.
- `<줄>:<칸>`은 `document.position(range.start)`다(`hbs_text.md` 4.6절). 칸은 유니코드 스칼라 수다.
- `<심각도>`와 `<층>`은 `Severity::as_str`, `Layer::as_str`의 철자다. `<종류>`는 7절의 이름이다.
- `<시작>..<끝>`은 `range.start`와 `range.end`의 십진수다.
- `message`와 `data`는 적지 않는다.

| 사례 | 담은 것 | 진단 수 |
|---|---|---|
| `version_unknown` | `hbt 2` | 1 |
| `title_duplicate` | 제목이 둘씩 겹친 테스트 넷. 뒤의 둘이 지적받는다 | 2 |
| `section_order` | `setup` 뒤의 `about`, 본문 뒤의 `setup`, `teardown` 뒤의 줄, 테스트 뒤의 `uses`, 첫 줄이 아닌 `hbt` | 5 |
| `unknown_keyword` | 키워드 오타, 점 없는 이름, 점으로 끝난 머리, 명령 아래가 아닌 `이름=값` 줄 | 5 |
| `number_invalid` | `012V`, `5.V`, `.5V`, `00`, `1.` | 5 |
| `line_invalid` | 역할 없는 `uses`, 남는 토큰, 값 없는 `=`, 이름 없는 둘째 값, 값 없는 `wait`, `..` 없는 범위, 낱말이 붙은 `teardown` | 10 |
| `tab_in_indent` | 탭으로 시작하는 줄 셋 | 1 |
| `tab_in_line` | 토큰 사이의 탭 둘. 제목과 주석 안의 탭은 지적하지 않는다 | 2 |
| `space_not_ascii` | U+00A0, U+3000. 제목과 주석 안의 것은 지적하지 않는다 | 2 |
| `quote_not_ascii` | U+201C, U+2018. 따옴표 구간 안의 것은 지적하지 않고, 그 줄은 문자열 값의 `not-supported-yet`을 받는다 | 3 |
| `conflict_marker` | 표식 셋 | 3 |
| `indent_not_multiple` | 3칸 들여쓴 줄과 그 아래의 줄 | 1 |
| `indent_jump` | 두 단계를 건너뛴 줄과 그 아래의 줄 | 1 |
| `orphan_indent` | 부모가 주석이 된 줄과 그 아래의 줄. 파일의 첫 들여쓴 줄이 그 주석이다 | 1 |
| `child_not_allowed` | `uses`·`about`·`wait`·`expect` 아래의 줄, 명령 아래의 `wait`, `within` 아래의 명령, 테스트 아래의 `uses`, 파일 깊이의 명령 | 8 |
| `not_supported_yet` | 팩의 타입 이름, 인자 줄 둘, `$` 참조, 문자열, `wait until`, `for D`, `+-`, `contains`, `matches`, 읽기의 인자, `call`, `$` 피연산자 | 14 |
| `broken_head` | 깨진 머리 줄과, 혼자였다면 저마다 진단을 받았을 그 아래의 줄 다섯 | 1 |
| `later_keywords` | 부분집합 밖의 머리 키워드 19개를 한 번씩. `group`, `step`, `repeat`, `for`에는 자식 줄이 있다 | 19 |
| `vendor_action` | `main.acme.ramp`과 그 아래의 줄 | 1 |
| `bare_source` | 비교 없는 `expect` 둘과 `always` 하나 | 3 |
| `primary_value` | 이름 없는 맨 앞 값 셋(붙인 양, 띄운 양과 띄운 `=`, 낱말). 타입으로 읽힌다 | 0 |
| `number_forms` | 타입으로 읽히는 수의 철자(`12.0V`, `+12V`, `-0.5V`, `250 mA`, `0.0A`, 단위 없는 수)와 `0x0C`, `0b1100`, `12_000mV` | 3 |

### 12.2 코드 (`hbs_script::fixtures`)

cargo 기능 `fixtures` 뒤에 있다. 손으로 만든 값만 돌려준다. `parse`와 `parse_condition`을 부르지 않는다. 만들 수 없는 것을 받으면 fixture 이름과 틀린 것을 적은 `panic!`으로 알린다.

| 이름 | 돌려주는 것 |
|---|---|
| `TEXT_PASS`, `TEXT_FAIL_CURRENT`, `TEXT_FAIL_TEARDOWN`, `TEXT_LIMIT_STATIC`, `TEXT_FOREIGN_SETPOINT`, `TEXT_NOTHING`, `TEXT_NO_VERDICT`, `TEXT_PEER_FAULTS` | 시나리오 테스트 파일의 글(`include_str!`) |
| `TEXT_DIGESTS_TESTS` | `tests.txt`의 글 |
| `TEXT_BOM_CRLF`, `TEXT_MIXED_ENDINGS`, `TEXT_NO_FINAL_NEWLINE`, `TEXT_HANGUL_TITLE`, `TEXT_COMMENTS_AND_BLANKS` | 바이트 사례의 글. BOM과 CR이 그대로 들어 있다 |
| `DIAG_CASES: [DiagCase; 22]`, `diag_case(name)` | 진단 말뭉치. `DiagCase { name, text, diag }` |
| `document_<id>()` | 그 파일의 문서. 시나리오 여덟, `no_final_newline`, `hangul_title`, `comments_and_blanks`, `primary_value`. `hbs_text::fixtures::document_lf`로 짓는다 |
| `script_<id>()` | `parse(&document_<id>())`가 내야 하는 `Script`. 위와 같은 열둘 |
| `script_bom_crlf(document)`, `script_mixed_endings(document)` | 그 파일의 `Script`. 문서를 인자로 받는다(아래) |
| `digest_<id>()` | 시나리오 테스트 파일 여덟의 `Digest`. `tests.txt`의 값과 같다 |
| `condition(text, left, check)` | `text` 안의 위치로 범위를 가진 `Condition`. 타입 파일과 시뮬레이션 모델이 문자열로 가진 조건에 쓴다 |
| `number`, `quantity`, `word`, `compare`, `in_range` | `condition`과 `ScriptBuilder`에 주는 값과 비교 |
| `ScriptBuilder` | 문서 위에 `Script`를 손으로 짓는다 |
| `token(fixture, document, line, text, occurrence)`, `line_id(fixture, document, line)` | 말뭉치 파일의 토큰 범위와 줄 id. 다른 크레이트의 fixture가 쓴다 |

- **CRLF와 BOM이 든 두 파일에는 `document_<id>()`가 없다.** `document_lf`는 LF 글만 받고, 이 크레이트는 `TextDocument`를 손으로 만들 길이 없다. 그래서 `script_bom_crlf`와 `script_mixed_endings`는 문서를 받는다. S1-4는 `TextDocument::parse(TEXT_BOM_CRLF.as_bytes())`의 결과를 준다. 빌더는 그 문서의 줄에서 토큰을 찾으므로 범위는 실제 바이트의 것이다. 계약 시점의 시험은 BOM과 CR을 뺀 글로 이 두 함수를 돌려, 선언한 토큰이 선언한 줄에 있는지만 본다.
```rust
pub struct ScriptBuilder<'a> { /* 비공개 */ }
impl<'a> ScriptBuilder<'a> {
    pub fn new(fixture: &'a str, document: &'a TextDocument) -> ScriptBuilder<'a>;
    pub fn version(&self, line: usize, number: u32) -> Node;                                     // hbt N
    pub fn uses(&self, line: usize, type_name: &str, role: &str, needs: &[&str]) -> Node;
    pub fn test(&self, line: usize, title: &str, children: Vec<Node>) -> Node;
    pub fn about(&self, line: usize, text: &str) -> Node;
    pub fn setup(&self, line: usize, children: Vec<Node>) -> Node;
    pub fn teardown(&self, line: usize, children: Vec<Node>) -> Node;
    pub fn action(&self, line: usize, role: &str, verb: &str, args: Vec<(&str, Written)>, children: Vec<Node>) -> Node;
    pub fn action_primary(&self, line: usize, role: &str, verb: &str, primary: Written, args: Vec<(&str, Written)>, children: Vec<Node>) -> Node;
    pub fn within(&self, line: usize, length: Written, children: Vec<Node>) -> Node;
    pub fn within_forms(&self, line: usize, delay: Option<Written>, length: Written, full: bool, children: Vec<Node>) -> Node;
    pub fn expect_line(&self, line: usize, left: &[&str], check: Check) -> Node;
    pub fn always_line(&self, line: usize, left: &[&str], check: Check) -> Node;
    pub fn wait(&self, line: usize, duration: Written) -> Node;
    pub fn finish(self, nodes: Vec<Node>, indent_unit: Option<usize>) -> Script;
}
pub fn number(written: &str, mantissa: i128, scale: u8) -> Written;                              // "12"
pub fn quantity(written: &str, mantissa: i128, scale: u8, unit: &str) -> Written;               // "12V", "0.1 A"
pub fn word(written: &str) -> Written;                                                           // "on"
pub fn compare(op: CompareOp, value: Written) -> Check;                                          // OP value
pub fn in_range(low: Written, high: Written) -> Check;                                           // in low .. high
pub fn condition(text: &str, left: &[&str], check: Check) -> Condition;
pub fn token(fixture: &str, document: &TextDocument, line: usize, text: &str, occurrence: usize) -> ByteRange;
pub fn line_id(fixture: &str, document: &TextDocument, line: usize) -> LineId;
```

줄 번호는 1부터 센다. 빌더가 짓는 것은 타입 있는 줄뿐이다. `Unsupported`, `Broken`, `Uninterpreted` 줄이 든 사례의 기준은 `.diag`다.

- **`ScriptBuilder`는 해석기가 아니다.** fixture를 쓰는 사람이 줄마다 토큰을 줄 순서대로 선언한다. 빌더는 그 줄을 한 번 지나가며 선언한 토큰이 그 자리에 있는지 확인하고 범위를 가져온다. 수는 mantissa와 scale로 준다. 글에서 읽지 않는다. `finish`는 노드의 줄이 문서의 노드 줄과 줄 순서까지 같지 않으면 `panic!`한다. 그래서 여기서 지은 스크립트는 줄을 빠뜨리지 않는다. `indent_unit`은 손으로 준다.
- `condition("output == off", &["output"], compare(CompareOp::Eq, word("off")))`처럼 쓴다. `left`는 이름 하나, 둘, 셋이다. `quantity("9 V", 9, 0, "V")`는 쓴 글, mantissa, scale, 단위다.
- `token`은 줄 안에서 그 글이 나오는 `occurrence`번째(1부터) 자리다. 토큰의 경계를 보지 않으므로, 다른 토큰의 일부와 헷갈리지 않는 글을 준다(`20V`, `main.set voltage=20V limit=2A`).
- fixture가 부르는 것은 공개 표면뿐이다: 이 크레이트의 공개 타입, `hbs_text::fixtures::document_lf`, `TextDocument`의 `lines`·`line`·`text`·`as_str`, `Name::new`, `Decimal::from_parts`, `Digest::new`. 구현 꾸러미가 지켜야 할 크레이트 안쪽 시그니처는 없다.

## 13. 구현 꾸러미가 닫는 것

S1-4가 읽는 계약 문서는 이것과 `hbs_text.md`, `hbs_schema.md`다. ACC-1.4를 닫는다.

- 같음 시험: `parse(&document_<id>()) == script_<id>()`를 열두 fixture에 대해. `script_bom_crlf`와 `script_mixed_endings`는 그 바이트를 `TextDocument::parse`한 문서로.
- 기준 진단: `DIAG_CASES`의 사례마다, `parse`가 낸 진단을 12.1절의 형식으로 적은 글이 `.diag`와 바이트로 같다. 문서는 `document_lf(case.text)`다.
- 속성 시험: 임의의 UTF-8 문서에서 9절의 덮음과 범위 규칙, 그리고 8절 1번. 실패 기록 파일이 소스 옆에 생기지 않게 `failure_persistence: None`으로 돌린다.
- 깨진 줄 하나에 진단 하나(7절의 수), 줄 머리의 탭은 파일당 하나.
- `parse_condition`: `fixtures::condition`으로 지은 값과의 같음(계획 1.2절의 조건 넷: `output == off`, `output == on`, `main.output == on`, `main.voltage >= 9 V`), 6절의 표의 갈래마다 하나 이상, `.hbt` 줄의 조건과 같은 결과라는 것(8절 10번).
- 바이트 사례의 줄바꿈과 BOM이 범위에 들지 않는다는 것(`bom_crlf`의 1번 줄 `hbt`의 범위는 `3..6`이다).
- 골격의 시험 가운데 `NotInThisStage`를 확인하는 `tests/skeleton/`은 본문을 채울 때 그 동작의 시험으로 바꾼다. `tests/kind/`의 이름 표와 `tests/diag/`의 한 시험이 그 갈래를 이름으로 쓰므로 갈래를 없앨 때 함께 고친다.
- `src/fixtures/`, `fixtures/`, 이 문서는 고칠 수 없다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 14. 말뭉치를 만든 방법

- 시나리오 테스트 파일과 진단 말뭉치의 `.hbt`는 계획 1.3절과 이 문서의 규칙에서 손으로 썼다. 바이트 사례는 바이트를 명시해 썼다(BOM `EF BB BF`, `\r\n`).
- `.diag`의 줄은 손으로 정한 (줄, 종류, 범위가 덮는 글)에서 나왔다. 바이트 위치와 칸은 그 글을 줄 안에서 찾는 독립된 스크립트로 셌다. 해석기는 쓰지 않았다(없다). `tests/diag/`가 같은 (줄, 종류, 글)을 손으로 다시 적은 표와 모든 `.diag`를 견주고, 줄과 칸을 `TextDocument::position`과 견준다.
- 다이제스트는 `Get-FileHash -Algorithm SHA256`으로 계산했고 `sha256sum`의 값과 같았다.

## 15. 계획의 글자보다 더 정한 것

S1-4가 이 문서만 읽고 구현하므로 계약 단위가 정했다. 기준 `.diag`가 이 읽기에 기댄다. 주도 세션의 확인이 필요하고, 바뀌면 말뭉치가 함께 바뀐다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | 종류 `line-invalid`를 더했다: 아는 꼴로 시작했는데 나머지가 그 꼴이 아닌 줄, 값이 아닌 조각, 문법에 맞지 않는 조건 | 계획 2.1절에는 이런 줄의 종류가 없다. 그런데 "깨진 줄에는 진단이 정확히 하나"다 |
| 2 | `child-not-allowed`는 "이 자리가 이 줄을 받지 않는다" 전부다(4.4절의 표, 파일 깊이 포함) | 설계 6.2절은 "자식을 가질 수 없는 줄 아래의 줄"만 말한다. 계획 2.2절의 표는 문법에 맞게 놓인 나무만 다룬다 |
| 3 | 조건 안의 뒤 계약 값 꼴은 `Err(not-supported-yet)`이고 `.hbt`에서는 `Unsupported(Form)`이다. `Ok`인 조건에는 `ValueExpr::Unsupported`가 없다 | 계획 2.1절은 값 토큰을 `ValueExpr::Unsupported`로, 2.4절은 뒤의 꼴을 "해석기가 `not-supported-yet`을 돌려준다"로 적었다 |
| 4 | 명령, `within`, `wait`의 `Unsupported` 값: 줄은 타입을 지키고 진단은 하나, 범위는 첫 그런 값 | 계획 2.1절: "그 줄이 `not-supported-yet`을 받는다" |
| 5 | 종류마다의 층과 범위(7절의 표) | 설계 6.9절은 층이 셋이라는 것과 예 몇 줄만 준다 |
| 6 | `Node::range`는 마지막 토큰에서 끝난다(주석 앞의 공백과 줄 끝 공백 제외). 제목은 내용의 끝까지이고 줄 끝 공백이 든다. 제목이 비면 `line-invalid` | 계획: "들여쓰기와 줄 끝 주석을 뺀 줄", "제목은 줄 끝까지" |
| 7 | 들여쓰기 단위는 주석 줄도 정한다 | 설계 6.2절: "파일의 첫 들여쓴 줄" |
| 8 | `orphan-indent`와 `indent-jump`를 가르는 규칙(4.3절) | 설계 6.2절과 6.9절: "윗줄이 주석이 되어 부모를 잃은 줄" |
| 9 | 나무 안의 자리: 깊이를 모르는 `Broken` 줄은 사슬의 가장 깊은 줄의 자식, "아래"는 들여쓰기가 머리의 들여쓰기로 시작하고 더 긴 것, `Uninterpreted`는 나란히 | 계획: "어느 블록에도 붙이지 않는다", "머리 줄 아래의 줄은 `Uninterpreted`" |
| 10 | 줄 머리의 탭으로 깨진 둘째부터의 줄은 진단 없는 `Broken`이다. 층은 `syntax` | 설계 6.2절: "파일당 진단 하나" |
| 11 | `version-unknown`, `title-duplicate`, `section-order`의 줄은 타입을 지킨다. 구획 순서의 세부(4.5절): `hbt`는 첫 노드 줄, `setup`과 `teardown`은 하나씩, 깨진 줄과 범위 밖의 줄은 끼지 않는다 | 계획 2.1절: "typed … enforced (`section-order`)" |
| 12 | `uses`의 점 있는 타입 이름은 `Unsupported(Form)`이다 | `Uses::type_name`이 `Name`이다. 설계 6.9절은 `acme.chamber`를 올바른 것으로 든다 |
| 13 | `number-invalid`는 `Decimal`이 담지 못하는 수와 `hbt`의 `u32` 초과에도 쓴다. 범위는 수 꼴 조각 | 계획 2.1절: "설계가 거부하는 수" |
| 14 | 비교 연산자, `in`, `..`, `+-`는 띄어진 토큰이어야 한다. 붙여 쓸 수 있는 것은 명령의 `=`뿐이다 | 설계 6.2절: "토큰은 ASCII 공백으로만 나눈다". 6.4절: "`=` 양옆의 공백은 받아들인다" |
| 15 | 따옴표 구간의 규칙(3.2절), 닫히지 않은 따옴표는 `line-invalid` | 설계 6.3절은 탈출의 목록만 준다 |
| 16 | 띄운 단위가 될 수 있는 조각의 조건, `0x`·`0b`·`_`를 알아보는 조건(5.3절) | 설계 6.3절 |
| 17 | ASCII가 아닌 공백은 U+00A0과 U+3000 둘, 둥근 따옴표는 U+2018, U+2019, U+201C, U+201D 넷 | 설계 6.2절은 앞의 둘과 "둥근 따옴표"를 든다 |
| 18 | 병합 충돌 표식은 첫 토큰이 정확히 그 일곱 글자일 때다. 표식 줄은 보통의 `Broken` 줄이라 그 뒤의 들여쓴 줄을 묶는다 | 설계 6.2절: "전용 진단이 있다" |
| 19 | 뒤 계약의 머리 키워드, 벤더 동작, 인자 줄은 자리와 나머지를 보지 않는다 | 계획 2.1절 |
| 20 | `.diag`의 `<줄>:<칸>`은 범위 시작의 위치다. `tests.txt`의 경로는 저장소 뿌리 기준이고 구분은 U+0020 둘이다 | 계획 계약 15, 1.2절 |
| 21 | `fail_current`, `fail_teardown`, `limit_static`의 제목, `nothing`의 주석, `limit_static`이 `setup` 한 줄뿐이라는 것, `peer_faults`의 테스트 열 | 계획 1.3절은 내용을 말로 적었다. `peer_faults`의 테스트는 계약 18과 19의 저자가 정한다고 적혀 있다 |
