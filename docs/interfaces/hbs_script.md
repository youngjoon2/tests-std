# 접점 15·22: 스크립트 구문과 조건 문법 (`hbs_script`)

계약 15와 계약 22의 설명 문서다. 코드와 fixture는 `crates/hbs_script/`에, 말뭉치는 `fixtures/s1/`(계약 15)과 `fixtures/s2/`(계약 22)에 있다.

- 크레이트: `hbs_script`. 순수 계층의 셋째 층이다. `hbs_text`와 `hbs_schema`에만 의존하고, 시험에서만 `proptest`를 쓴다.
- 하는 일: `.hbt` 문서를 줄마다 노드로 읽는다. 조건 하나를 읽는다(`.hbt`의 `expect`와 `always`, 시뮬레이션 모델의 `when`, 타입 파일의 `when`과 `safe.confirm`이 같은 문법을 쓴다).
- 하지 않는 일: 명령, 읽기, 타입, 단위가 무엇을 선언했는지 묻지 않는다. 타입 있는 노드는 "글이 이 꼴이다"라는 뜻이고 "실행할 수 있다"는 뜻이 아니다. 결합은 `hbs_plan`의 일이다.
- 상태: 계약 15는 구현되었다(구현 꾸러미 S1-4, ACC-1.4). 계약 22는 골격이 병합되었다(꾸러미 S2-C1 행 b). 계약 22가 넓힌 표면과 규칙은 16절부터다.
- `parse`는 아직 계약 15의 해석기다. HBT 1의 부분집합만 타입으로 읽고, 그 밖의 올바른 HBT 1은 줄을 그대로 두고 진단 `not-supported-yet` 하나를 낸다. 어떤 줄도 버리거나 건너뛰지 않는다. 3~15절이 그 동작이다. 구현 꾸러미 S2-N4a가 16~21절의 규칙으로 바꾸고, 그때 3~15절 가운데 16.2절이 적은 곳은 효력을 잃는다.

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
| 계약 22의 표면, 규칙, 말뭉치, 편집, 빠른 수정, 표준 표기, 토큰 부류와 개요, 깊이의 상한 | 꾸러미 S2-C 계획 4절의 계약 22와 부록 A 3절, 그 결정. 설계 6.2~6.11절, 11장, 14장. 16절부터 |
| 부분집합 경계의 이름 하나 `not-supported-yet`(C-7), 새 종류 이름은 계약 저자가 정한다(OD-27) | 꾸러미 S1-C의 결정 |
| 수용 기준 ACC-1.4 | 설계 12장. `spec/requirements.md` |
| 문서 fixture가 담아야 하는 것, 바이트 성질의 시험 | `quality-rules.md` TS-3, TS-8 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 15절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C의 결정 7절 27).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Spanned`, `Name`, `Decimal`, `Diagnostic`은 `hbs_schema`의 것이고 `ByteRange`, `LineId`, `TextDocument`는 `hbs_text`의 것이다. 이 크레이트는 다시 내보내지 않는다.

```rust
pub fn parse(document: &TextDocument) -> Script;
pub fn parse_condition(text: &str) -> Result<Condition, Diagnostic>;

pub struct Script { pub nodes: Vec<Node>, pub diagnostics: Vec<Diagnostic>, pub indent_unit: Option<usize> }
pub struct Node { pub line: LineId, pub range: ByteRange, pub kind: NodeKind, pub children: Vec<Node> }
#[non_exhaustive] pub enum NodeKind {
    Version(Spanned<u32>), Uses(Uses), Test(Spanned<String>), About(Spanned<String>), Setup, Teardown,
    Action(Action), Within(Within), Expect(Judge), Always(Judge), Wait(Spanned<ValueExpr>),
    Unsupported(UnsupportedKind), Broken, Uninterpreted,
    // 계약 22가 더한 갈래(18절)
    Import(Spanned<String>), Group(Spanned<Name>), Param(Param), Id(Spanned<Name>), Tags(Vec<Spanned<Name>>),
    Duts(Vec<Spanned<Name>>), Needs(Vec<Spanned<Name>>), OnFail(Spanned<OnFail>),
    Watch { mode: Spanned<WatchMode>, condition: Condition }, Step(Option<Spanned<String>>), Never(Judge),
    WaitUntil { condition: Condition, timeout: Spanned<ValueExpr> }, Let { name: Spanned<Name>, source: Operand },
    Call(Call), Start(Start), Stop(Spanned<Name>), Attach(Spanned<Name>), Repeat(Spanned<ValueExpr>),
    ForEach { variable: Spanned<Name>, values: Vec<Spanned<ValueExpr>> }, In(Vec<Spanned<ValueExpr>>),
    ArgumentLine(Vec<Argument>),
}
#[non_exhaustive] pub enum UnsupportedKind { Keyword(Keyword), ArgumentLine, VendorAction, Form }
pub enum Keyword { Hbt, Uses, Import, Group, Param, Test, About, Id, Tags, Duts, Needs, On, Watch, Setup, Teardown,
    Step, Within, Expect, Always, Never, Wait, Let, Call, Start, Stop, Attach, Repeat, For, In }   // + Copy
impl Keyword { pub fn as_str(&self) -> &'static str; }
pub struct Uses { pub type_name: Spanned<TypeName>, pub role: Spanned<Name>, pub needs: Vec<Spanned<Name>> }
pub struct Action { pub role: Spanned<Name>, pub vendor: Option<Spanned<Name>>, pub verb: Spanned<Name>,
    pub primary: Option<Spanned<ValueExpr>>, pub args: Vec<Argument> }
pub struct Argument { pub name: Spanned<Name>, pub value: Spanned<ValueExpr> }
pub struct Judge { pub condition: Condition, pub hold: Option<Spanned<ValueExpr>> }
#[non_exhaustive] pub enum ValueExpr { Number(Decimal), Quantity { number: Decimal, unit: Spanned<String> }, Word(Name), Unsupported,
    Integer { value: i128, radix: Radix }, Text(String), Raw(String), Bytes(Vec<u8>), Reference(Reference),
    Toleranced { center: Box<Spanned<ValueExpr>>, tolerance: Box<Spanned<ValueExpr>> } }
pub struct Within { pub delay: Option<Spanned<ValueExpr>>, pub length: Spanned<ValueExpr>, pub full: Option<ByteRange> }
pub struct Condition { pub range: ByteRange, pub left: Operand, pub test: ConditionTest }
#[non_exhaustive] pub enum Operand {
    Reading { role: Spanned<Name>, reading: Spanned<Name>, field: Option<Spanned<Name>>, args: Vec<Argument> },
    Bare(Spanned<Name>), Call(Call), Reference(Spanned<Reference>),
}
#[non_exhaustive] pub enum ConditionTest {
    Compare { op: Spanned<CompareOp>, value: Spanned<ValueExpr> },
    InRange { low: Spanned<ValueExpr>, high: Spanned<ValueExpr> },
    Occurs, Contains(Spanned<ValueExpr>), Matches(Spanned<ValueExpr>),
}
pub enum CompareOp { Eq, Ne, Lt, Le, Gt, Ge }                                // + Copy
impl CompareOp { pub fn as_str(&self) -> &'static str; }
pub enum ScriptKind { VersionUnknown, TitleDuplicate, SectionOrder, UnknownKeyword, NumberInvalid, LineInvalid,
    TabInIndent, TabInLine, SpaceNotAscii, QuoteNotAscii, ConflictMarker, IndentNotMultiple, IndentJump,
    OrphanIndent, ChildNotAllowed, NotSupportedYet,
    AlwaysNeedsWindow, EmptyWindow, UnitNotAscii, UnitOnRadix, EscapeInvalid, ThenReserved, WindowNotAttached,
    NeverNeedsWindow, HoldNeedsWindow, HoldNotAllowed, EmptyBlock, StepInStep, IdDuplicate, DepthLimit }   // + Copy
impl ScriptKind { pub fn as_str(&self) -> &'static str; }
```

계약 22가 더한 나머지 표면(`Call`, `Start`, `Param`, `ParamType`, `OnFail`, `WatchMode`, `Radix`, `Reference`, `MAX_DEPTH`, 편집, 빠른 수정, 표준 표기, 토큰, 개요)은 16.1절이다. 위의 갈래 가운데 `Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`, `ScriptKind::NotSupportedYet`는 구현 꾸러미 S2-N4a가 없앤다(16.3절).

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `Script` | 문서 하나를 읽은 결과 | 바이트는 `TextDocument`에 남는다. 모든 범위는 그 스냅샷의 범위다. `nodes`는 파일 깊이의 줄이고 줄 순서다 |
| `Node` | 빈 줄도 주석 줄도 아닌 물리 줄 하나 | `line`은 그 줄의 `LineId`. `range`는 3.3절. `children`은 이 줄 아래의 줄이고 줄 순서다 |
| `NodeKind` | 줄이 무엇인가 | 계약 15의 타입 있는 갈래 11개, `Unsupported`, `Broken`, `Uninterpreted`, 그리고 계약 22의 갈래 21개(18절). 지금의 `parse`는 계약 22의 갈래를 내지 않는다 |
| `UnsupportedKind` | 부분집합 밖의 어느 것인가 | `Keyword`는 뒤 계약의 머리 키워드, `ArgumentLine`은 명령 아래의 인자 줄, `VendorAction`은 `역할.벤더.동작`, `Form`은 1단계 꼴로 시작해 뒤 계약의 꼴로 이어지는 줄 |
| `Keyword` | 줄 머리 키워드 29개 | 설계 6.2절의 순서 그대로다. `parse`가 `UnsupportedKind::Keyword`에 담는 것은 1단계 밖의 19개뿐이다 |
| `ValueExpr` | 글이 준 값 하나 | 수는 쓴 그대로의 `Decimal`. 양의 단위는 쓴 낱말 그대로이고 찾아보지 않는다. `Unsupported`는 뒤 계약의 값 꼴이고 그 글은 `Spanned`의 범위가 가진다. 계약 22의 갈래는 17절 |
| `Judge` | 판정 줄의 조건과 유지 `for D` | `hold`는 `for` 뒤의 값이다. 지금의 `parse`는 언제나 `None`을 준다 |
| `Condition` | 조건 하나 | `range`는 왼쪽 피연산자의 첫 바이트부터 마지막 값의 끝까지. 이 크레이트가 돌려준 조건 안에는 `ValueExpr::Unsupported`가 없다(6절) |
| `ScriptKind` | 이 크레이트가 내는 지적의 종류 | `as_str()`이 `Diagnostic::kind`에 들어가는 고정 이름이다(7절, 20절). `#[non_exhaustive]`가 아니다: 계약 22가 이 크레이트의 종류를 모두 적었다 |

이 계약의 타입에는 `Display` 구현이 없다. 진단을 `파일:줄:칸`으로 보이는 일은 문서를 가진 쪽이 `range`에서 한다(`hbs_schema.md` 9.2절).

`parse_condition`에는 clippy의 `result_large_err`를 이유와 함께 받아들인 표시가 있다. 계획이 오류 타입을 `Diagnostic` 그대로로 정했기 때문이다. 그대로 둔다.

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
  - 닫는 따옴표가 없으면 구간은 내용의 끝까지다. 줄 끝의 공백도 그 구간에 든다. 그래서 그런 줄의 코드와 `Node::range`도 내용의 끝까지다.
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

**깊이를 모르는 줄**(2, 3, 4번의 `Broken`)은 사슬의 가장 깊은 줄의 마지막 자식이 된다. 그 줄이 `Unsupported`나 `Broken`이어도 그렇다. 사슬이 비었으면 `Script::nodes`의 끝에 놓인다. 사슬은 바뀌지 않는다. 이 줄이 묶는 머리가 된다.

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
- 깊이를 아는 줄의 부모가 `Unsupported`나 `Broken` 줄이면(묶이지 않은 줄이 그 줄의 깊이 바로 아래에 온 경우) 표의 마지막 행에 걸리므로 `child-not-allowed`다.
- 뒤 계약의 머리 키워드로 시작하는 줄, 벤더 동작, 인자 줄은 자리를 따지지 않는다. 어디에 있든 `Unsupported`다.

### 4.5 구획 순서

타입 있는 줄이 형제 사이에서 제자리에 있는지 본다. 틀리면 그 줄은 **타입을 지키고** 진단 `section-order` 하나를 받는다. 그 줄의 자식은 평소대로 읽힌다.

- 파일: `hbt`는 파일의 첫 노드 줄일 때만 제자리다. 나머지는 `uses` 1, `setup` 2, `teardown` 3, `test` 4의 번호를 가진다.
- `test` 아래: `about` 0, `setup` 1, 본문(명령, `within`, `expect`, `always`, `wait`) 2, `teardown` 3.
- 줄의 번호가 같은 부모 아래에서 앞서 제자리에 놓인 줄들의 가장 큰 번호보다 작으면 틀린 것이다.
- `setup`과 `teardown`은 부모 아래에 하나씩이다. 같은 번호의 줄이 이미 제자리에 있으면 틀린 것이다.
- 틀린 줄은 "가장 큰 번호"를 바꾸지 않는다.
- `setup`, `teardown`, 명령, `within` 아래에는 순서가 없다.
- `Unsupported`, `Broken`, `Uninterpreted` 줄은 순서에 끼지 않는다. 번호를 올리지도 않고 지적받지도 않는다. 다만 `hbt`의 "첫 노드 줄"을 셀 때는 노드 줄이다: `Broken`이나 `Unsupported` 줄 뒤의 `hbt`는 `section-order`다.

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

`Diagnostic::kind`는 `DiagnosticKind(kind.as_str())`이고 `kind`는 `ScriptKind`의 갈래다. 지금의 `parse`가 내는 진단의 심각도는 모두 `error`다(계약 22의 `window-not-attached`만 `warning`이다. 20절). `data`는 언제나 `DiagnosticData::None`이다. `message`는 사람이 읽는 한국어 문장이고 계약이 아니다. 아무것도 그 글에 기대지 않는다.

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

줄 하나의 진단 수:

- `Unsupported` 줄: 정확히 하나.
- `Broken` 줄: 정확히 하나. 예외는 줄 머리의 탭으로 깨진 줄 가운데 파일의 첫 줄이 아닌 줄뿐이고, 그 줄에는 진단이 없다.
- `Uninterpreted` 줄: 없다.
- 타입 있는 줄: 없거나, 다음에서 하나씩이다: 그 줄의 구문 지적(`version-unknown`이나 값의 `not-supported-yet`), `section-order`, `title-duplicate`.

`Script::diagnostics`는 범위의 시작 순서다. 위의 범위 규칙에서, 한 문서의 두 진단은 같은 바이트에서 시작하지 않는다.

`not-supported-yet`은 "HBT 1의 꼴이지만 이 단계의 부분집합 밖이다"라는 뜻이다. 뒤 계약의 머리로 시작한 줄은 나머지가 올바른지 보지 않았다. 1단계가 끝나도 남고, 부분집합을 넓히는 계약(22)이 없앤다.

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

계약 15를 쓸 때 뒤로 미룬 것은 모두 계약 22가 받았다(16절). 표면은 지금 있고 본문은 구현 꾸러미 S2-N4a와 S2-N4b가 채운다. 무엇을 어느 꾸러미가 닫는지는 29절이다.

| 미룬 것 | 계약 22의 자리 |
|---|---|
| 전체 문법: 그룹, `param`, `import`, `step`, `let`, `call`, `start`·`stop`·`attach`, `repeat`, `for each`, `watch`, `never`, 테스트 머리의 `id`·`tags`·`duts`·`needs`·`on fail`, 인자 줄, 벤더 동작, `wait until`, `for D`, 읽기의 인자, `contains`, `matches`, `$` 참조, 문자열과 바이트, `0x`·`0b`·`_`, `+-`, 팩의 타입 이름 | 17~21절 |
| `step` 줄의 제목 | 17.2절 |
| 6.6절의 의미 표 가운데 글만 보는 자리 규칙 | 19절, 20절. 부류 규칙(레지스트리)은 계약 25 |
| 구조 편집과 `reparented`, 주석과 빈 줄의 소속, 표준 표기(`hbs fmt`의 글) | 22~25절 |
| 6.9절의 오류 말뭉치, ASCII가 아닌 단위 글자의 진단과 수정, 빠른 수정 | 20절, 24절, 27절 |
| `Keyword`와 `CompareOp`의 철자 함수 | 2절. 계약 시점에 실제 본문이다 |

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

- **CRLF와 BOM이 든 두 파일에는 `document_<id>()`가 없다.** `document_lf`는 LF 글만 받고, 이 크레이트는 `TextDocument`를 손으로 만들 길이 없다. 그래서 `script_bom_crlf`와 `script_mixed_endings`는 문서를 받는다. 시험(`tests/lossless/`)은 `TextDocument::parse(TEXT_BOM_CRLF.as_bytes())`의 결과를 준다. 빌더는 그 문서의 줄에서 토큰을 찾으므로 범위는 실제 바이트의 것이다. 그 시험은 `parse`가 그 문서에서 이 스크립트를 낸다는 것과 손으로 센 바이트 범위를 본다.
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

## 13. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-4가 ACC-1.4를 닫았다. 시험은 통합 시험 대상 하나(`tests/hbs_script.rs`)의 모듈이다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다.

- 같음 시험: 1단계 부분집합만 든 말뭉치 파일마다 `parse(&document_<id>()) == script_<id>()`다(`tests/scripts_read/`). `script_bom_crlf`와 `script_mixed_endings`는 그 바이트를 `TextDocument::parse`한 문서로 본다(`tests/lossless/`). `bom_crlf`의 1번 줄 `hbt`의 범위는 `3..6`이다.
- 기준 진단: `DIAG_CASES`의 사례마다, `parse`가 낸 진단을 12.1절의 형식으로 적은 글이 `.diag`와 바이트로 같다(`tests/reference/`). 말뭉치 자체의 형식과 위치는 `tests/diag/`가 손으로 적은 표와 견준다.
- 속성 시험: 임의의 UTF-8 문서에서 9절의 덮음과 범위 규칙, 8절 1번과 9번, 7절의 진단 수(`tests/properties/`). 실패 기록 파일이 소스 옆에 생기지 않게 `failure_persistence: None`으로 돈다.
- 3~5절과 7절의 규칙은 작은 문서로 하나씩 본다(`tests/rules/`). 줄 머리의 탭은 파일당 진단 하나다.
- `parse_condition`: 계획 1.2절의 조건 넷을 `fixtures::condition`으로 지은 값과 견주고, 6절 표의 행마다 사례가 있고, `.hbt` 줄의 조건과 같은 결과라는 것(8절 10번)을 본다(`tests/conditions_read/`).
- 종류 이름은 7절에서 손으로 적은 목록과 견준다(`tests/kind/`). fixture 빌더, 조건 fixture, 손으로 지은 스크립트, 시나리오 테스트 파일과 다이제스트 파일은 `tests/builder/`, `tests/condition/`, `tests/scripts/`, `tests/test_files/`가 본다. 표면의 파생 trait은 `tests/surface/`가 컴파일로 본다.
- 구현이 규칙을 글자대로 읽은 넷을 주도 세션이 받아들였다(꾸러미 S1-4의 `fix.md`). 깊이를 모르는 줄은 가장 깊은 열린 줄의 자식이고, 그 줄이 `Unsupported`여도 그렇다. 깊이를 아는 줄의 부모가 `Unsupported`이면 `child-not-allowed`다. 닫히지 않은 따옴표는 줄 끝 공백까지 간다(3.2절). `Broken`과 `Unsupported` 줄도 노드 줄로 세므로, 그런 줄 뒤의 `hbt`는 `section-order`다(4.5절). 시험은 `tests/rules/`와 `tests/properties/`에 있다. 계약 22가 이 넷을 3.2절, 4.2절, 4.4절, 4.5절의 문장으로 맞췄다.
- `src/fixtures/`, `fixtures/`, 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 14. 말뭉치를 만든 방법

- 시나리오 테스트 파일과 진단 말뭉치의 `.hbt`는 계획 1.3절과 이 문서의 규칙에서 손으로 썼다. 바이트 사례는 바이트를 명시해 썼다(BOM `EF BB BF`, `\r\n`).
- `.diag`의 줄은 손으로 정한 (줄, 종류, 범위가 덮는 글)에서 나왔다. 바이트 위치와 칸은 그 글을 줄 안에서 찾는 독립된 스크립트로 셌다. 해석기는 쓰지 않았다(그때는 없었다). `tests/diag/`가 같은 (줄, 종류, 글)을 손으로 다시 적은 표와 모든 `.diag`를 견주고, 줄과 칸을 `TextDocument::position`과 견준다.
- 다이제스트는 `Get-FileHash -Algorithm SHA256`으로 계산했고 `sha256sum`의 값과 같았다.

## 15. 계획의 글자보다 더 정한 것

S1-4가 이 문서만 읽고 구현하므로 계약 단위가 정했다. 기준 `.diag`가 이 읽기에 기댄다. 주도 세션이 스물한 읽기를 모두 확인했다(꾸러미 S1-C의 결정 7절 27). 바뀌면 말뭉치가 함께 바뀐다.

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

**계약 22: HBT 1 전체 문법, 의미 표의 글 부분, 말뭉치, 구조 편집, 표준 표기**

16절부터는 계약 22다. 계약 22는 계약 15를 넓히고(`hbs_script`), 계약 14의 넓힘(`hbs_schema`, 행 a1)을 쓴다. 근거는 꾸러미 S2-C 계획 4절의 계약 22와 부록 A 3절, 그리고 그 결정이다. 계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 30절에 모았다.

## 16. 범위, 표면, 상태

### 16.1 더한 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `TypeName`은 `hbs_schema`의 것이고 `Patch`는 `hbs_text`의 것이다.

```rust
pub const MAX_DEPTH: usize = 16;                                                   // 17.10절

pub struct Call { pub name: Spanned<TypeName>, pub primary: Option<Spanned<ValueExpr>>, pub args: Vec<Argument> }
pub struct Start { pub role: Spanned<Name>, pub member: Spanned<Name>, pub primary: Option<Spanned<ValueExpr>>,
    pub args: Vec<Argument>, pub handle: Spanned<Name> }
pub struct Param { pub name: Spanned<Name>, pub type_word: Spanned<ParamType>,
    pub range: Option<(Spanned<ValueExpr>, Spanned<ValueExpr>)>, pub default: Option<Spanned<ValueExpr>> }
#[non_exhaustive] pub enum ParamType { Word(Name), Enumeration(Vec<Name>), TypeName(TypeName) }
pub enum OnFail { Stop, Continue }                                                 // + Copy
pub enum WatchMode { Always, Never }                                               // + Copy
pub enum Radix { Hex, Binary }                                                     // + Copy
pub enum Reference { Name { name: Name, field: Option<Name> }, Dut { path: Vec<Name> } }

// 소속과 구조 편집(22절, 23절)
pub struct Block { pub first: LineId, pub last: LineId }                           // + Copy
pub fn block_of(document: &TextDocument, script: &Script, node: LineId) -> Result<Block, EditRefusal>;
#[non_exhaustive] pub enum EditOp {
    ReplaceToken { range: ByteRange, text: String },
    AddArgument { line: LineId, name: Name, value: String },
    InsertChild { parent: LineId, at: ChildPlace, text: String },
    InsertUses { type_name: TypeName, role: Name },
    RemoveBlock { node: LineId },
    MoveBlock { node: LineId, parent: Option<LineId>, before: Option<LineId> },
}
pub enum ChildPlace { First, Last, Before(LineId), After(LineId) }                  // + Copy
pub struct EditPlan { pub patches: Vec<Patch>, pub reparented: Vec<LineId>, pub reindented: Vec<LineId> }
pub enum EditRefusal { UnknownLine, NotANode, PlaceNotAllowed, BrokenContext, NotOneLine, NotInThisStage }   // + Copy
pub fn edit(document: &TextDocument, script: &Script, op: &EditOp) -> Result<EditPlan, EditRefusal>;

// 빠른 수정(24절)과 표준 표기(25절)
pub enum FixRefusal { NoFix, NotOfThisDocument, NotInThisStage }                   // + Copy
pub fn quick_fix(document: &TextDocument, script: &Script, diagnostic: &Diagnostic) -> Result<Vec<Patch>, FixRefusal>;
pub enum FormatRefusal { HasErrors, NotInThisStage }                               // + Copy
pub fn format(document: &TextDocument, script: &Script) -> Result<Vec<Patch>, FormatRefusal>;

// 토큰 부류와 개요(26절)
pub struct Token { pub range: ByteRange, pub class: TokenClass }                   // + Copy
#[non_exhaustive] pub enum TokenClass { Keyword, Role, Member, Argument, Name, Type, Number, Unit, Word, Text,
    Reference, Operator, Comment, Title, Broken, NotInThisStage }                  // + Copy
pub fn tokens(document: &TextDocument, script: &Script) -> Vec<Token>;
pub struct OutlineItem { pub line: LineId, pub kind: OutlineKind, pub title: Option<String>, pub depth: u32 }
pub enum OutlineKind { Test, Step, Setup, Teardown, Group }                         // + Copy
pub fn outline(script: &Script) -> Vec<OutlineItem>;
```

### 16.2 본문의 종류

| 표면 | 본문 | 채우는 꾸러미 |
|---|---|---|
| `parse` | 넓혀진 함수(W-1, W-2 (a)). 1단계 입력과 1단계 시험이 고정한 입력의 답은 그대로다. 뒤 계약의 꼴은 지금도 `not-supported-yet`이다 | S2-N4a가 17~21절의 규칙으로 바꾼다 |
| `parse_condition` | 위와 같다 | S2-N4a |
| `Keyword::as_str`, `CompareOp::as_str`, `ScriptKind::as_str` | 실제 본문 | 끝났다 |
| `outline` | 실제 본문(26.2절). 어떤 나무에도 정의된 전함수다 | 끝났다 |
| `tokens` | 단계 골격. 오류 통로가 없으므로 골격은 값에 보인다: 노드 줄마다 `Node::range`를 덮는 토큰 하나, 부류 `TokenClass::NotInThisStage` | S2-N4a가 26.1절로 바꾸고 `TokenClass::NotInThisStage`를 없앤다 |
| `block_of`, `edit`, `quick_fix`, `format` | 단계 골격: 어떤 입력에도 그 거절 열거의 `NotInThisStage` | S2-N4b가 22~25절로 바꾸고 세 거절 열거의 `NotInThisStage`를 없앤다 |

`parse`가 계약 22의 규칙으로 바뀌면 3~15절 가운데 다음이 효력을 잃는다: 3.2절의 제목 줄 목록(17.2절이 대신한다), 3.3절의 범위 규칙 가운데 `step`(17.2절), 4.4절과 4.5절의 표(19절), 5.1~5.4절(17, 18절), 6절(21절), 7절의 `not-supported-yet` 행과 표(20절), 12절의 1단계 진단 말뭉치(27절이 물러남을 적는다). 1~2절, 3.1절, 4.1~4.3절, 8~10절은 남고 17~21절이 그 위에 더한다.

### 16.3 부분집합 표지의 끝

`NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`, `ScriptKind::NotSupportedYet`는 계약 22에서도 남는다. 지금의 `parse`가 그것으로 답하고 병합된 하류가 그 답에 기대기 때문이다(W-1). 하류가 자기 `not-supported-yet`으로 넘겨받은 뒤(행 c, W-4) S2-N4a가 넷을 없앤다. 그 뒤로 이 크레이트에 `not-supported-yet`은 없다.

## 17. 어휘

17~21절은 S2-N4a 뒤의 `parse`와 `parse_condition`의 규칙이다. 줄, 들여쓰기, 사슬, 묶는 머리, 깊이를 모르는 줄은 3.1절, 4.1~4.3절 그대로다.

### 17.1 토큰과 따옴표 구간

3.2절 그대로다: 토큰은 U+0020으로만 나뉘고, 따옴표 구간 안의 U+0020은 토큰을 끊지 않고, 닫히지 않은 따옴표 구간은 내용의 끝까지 간다. 큰따옴표 구간 안에서 `\` 다음의 한 글자는 건너뛴다. 작은따옴표 구간 안의 `''`는 구간을 끝내지 않는다.

### 17.2 제목 줄

첫 토큰이 정확히 `test`, `about`, `step`인 줄이 제목 줄이다(설계 6.2절). 키워드 뒤의 U+0020들을 건너뛴 곳부터 내용의 끝까지가 제목이고, 그 안의 `#`, 탭, 따옴표, ASCII가 아닌 공백은 글자다.

- `test`와 `about`의 제목이 비면 `Broken`, `line-invalid`다(5.4절 그대로).
- `step`의 제목이 비면 제목 없는 `step`이다: `Step(None)`이고 `Node::range`는 키워드 `step`이다. 제목이 있으면 `Step(Some(..))`이고 `Node::range`는 키워드부터 내용의 끝까지다.

### 17.3 조각

제목 줄이 아닌 줄의 코드를 조각으로 나눈다. 조각은 토큰에서 다음 둘을 떼어 낸 것이다.

- **`=`.** 따옴표 구간 밖의 `=` 가운데 바로 앞이나 바로 뒤의 바이트가 `=`, `!`, `<`, `>`가 아닌 것은 저 혼자 조각이다. 그래서 `voltage=12V`는 `voltage`, `=`, `12V`이고, `==`, `!=`, `<=`, `>=`는 한 조각으로 남는다. 계약 15에서는 명령 줄에서만 뗐다. 계약 22에서는 제목 줄이 아닌 모든 줄에서 뗀다(인자는 명령, `call`, `start`, 인자 줄, 읽기의 인자에 오고, `let`과 `param`은 `=`를 띄어 쓴다).
- **`,`.** `for each` 줄의 `in` 뒤와 `in` 줄에서, 따옴표 구간 밖의 `,`는 저 혼자 조각이다(`100 ms, 1 s`는 `100`, `ms`, `,`, `1`, `s`). 그 밖의 자리에서 `,`는 글자다.

연산자(`==`, `!=`, `<`, `<=`, `>`, `>=`), `..`, `+-`, 줄 안의 낱말(`until timeout each in as for full needs fail contains matches then`)은 저 혼자 조각일 때만 그 낱말이다.

### 17.4 수

**수 꼴 조각**은 첫 글자가 숫자이거나, `+`나 `-` 다음이 숫자나 `.`이거나, `.` 다음이 숫자인 조각이다(5.3절 그대로). 다음을 차례로 본다.

1. **접두어.** 부호를 뗀 글이 `0x`와 16진 숫자로, 또는 `0b`와 `0`이나 `1`로 시작하면 접두어 수다.
   - 부호가 붙어 있으면 `Broken`, `number-invalid`이고 범위는 조각이다(설계 6.3절은 부호를 십진수에만 준다).
   - 숫자 열은 그 진법의 숫자 하나와, 그 뒤의 "숫자" 또는 "`_`와 숫자"의 되풀이다. 16진의 `A`~`F`와 `a`~`f`는 숫자다.
   - 숫자 열 뒤에 남은 글이 숫자, `_`, `.`으로 시작하면 `Broken`, `number-invalid`이고 범위는 조각이다(`0b102`).
   - 값이 `i128`에 들지 않으면 `Broken`, `number-invalid`이고 범위는 조각이다.
   - 남은 글이 있으면(붙은 단위) `Broken`, `unit-on-radix`이고 범위는 남은 글이다(`0x0CV`의 `V`).
   - 남은 글이 없고 다음 조각이 단위 낱말(17.5절)이면 `Broken`, `unit-on-radix`이고 범위는 그 조각이다(`wait 0x10 ms`의 `ms`).
   - 그 밖에는 `Integer { value, radix }`이고 범위는 조각이다.
2. **십진수.** 부호, 정수부, 그리고 `.`이 있으면 소수부를 가장 길게 읽는다. 정수부와 소수부는 숫자 하나와, 그 뒤의 "숫자" 또는 "`_`와 숫자"의 되풀이다(`12_000`). 남은 글이 나머지다.
   - 정수부가 비었거나(`.5`), `.`이 있는데 소수부가 비었거나(`5.`), 정수부의 숫자가 둘 이상이면서 `0`으로 시작하면(`012`, `00`, `0_1`) `Broken`, `number-invalid`이고 범위는 조각이다(붙은 단위 포함).
   - 수(부호, 정수부, 소수부에서 `_`를 뺀 것)를 `Decimal`이 담지 못하면 `number-invalid`다.
   - 나머지가 있으면 그것이 붙은 단위다(17.6절). 나머지가 `_`로 시작해도 단위다: `1__0`의 단위는 `__0`이고, 모르는 단위는 `hbs_plan`이 지적한다.
   - 나머지가 없고 다음 조각이 단위 낱말이면 띄운 단위다. 값의 범위는 수의 시작부터 단위의 끝까지다.
   - 단위가 있으면 `Quantity`, 없으면 `Number`다. `_`는 값에 들지 않고 토큰의 글에만 남는다.

### 17.5 단위 낱말

단위가 붙지 않은 수 다음의 조각은 다음을 모두 채울 때 단위 낱말이다(설계 6.3절: "수 다음의 낱말은, 뒤에 `=`가 오지 않고 그 자리의 키워드가 아니면 단위다").

1. 연산자 조각(`=`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `..`, `+-`, `,`)이 아니다.
2. 첫 글자가 숫자, `+`, `-`, `.`, `"`, `'`, `$`가 아니고, 따옴표 구간이 없다.
3. 그 자리의 키워드가 아니다: `within` 줄의 `full`. 조건 안의 `in`, `contains`, `matches`, `for`, `then`. `wait until` 줄의 `timeout`. `start` 줄의 `as`.
4. 인자 목록(명령, `call`, `start`, 인자 줄의 인자, 읽기의 인자) 안에서는 그다음 조각이 `=`가 아니다. 인자 목록 밖(`param` 줄의 범위와 기본값, `within`, `wait`, `repeat`, 값 목록, 비교의 값)에서는 이 조건이 없다. 그래서 `param limit current in 0.1 A .. 3 A = 2 A`의 `3 A`는 양이다.

### 17.6 단위의 글자

붙은 단위나 단위 낱말에 ASCII가 아닌 글자가 있으면 줄은 `Broken`, `unit-not-ascii`이고 범위는 그 단위 전체다(`500µA`의 `µA`, `10 kΩ`의 `kΩ`). 빠른 수정이 있는 글자는 24절의 표다. 단위는 그 밖에는 쓴 그대로이고 표에서 찾지 않는다.

### 17.7 글과 바이트

- **`"..."`.** 조각 전체가 큰따옴표 구간 하나이면 `Text`다. 값은 따옴표 안의 글에서 탈출을 푼 것이다: `\"` `\\` `\n` `\r` `\t`, 그리고 `\xNN`(16진 숫자 둘, 값이 `7F` 이하)이다. 그 밖의 `\`는 줄을 `Broken`, `escape-invalid`로 만든다. 범위는 `\`와 그다음 글자다(`\p`). `\x` 뒤에 16진 숫자가 둘이 아니면 범위는 `\x`이고, 둘인데 `7F`보다 크면 범위는 `\xNN` 네 바이트다. 한 조각에서는 처음 걸린 탈출이 결과다.
- **`'...'`.** 조각 전체가 작은따옴표 구간 하나이면 `Raw`다. 값은 따옴표 안의 글이고 `''`는 작은따옴표 하나다. 탈출은 없다.
- **`hex"..."`.** 조각이 `hex`와 큰따옴표 구간 하나이면 `Bytes`다. 따옴표 안은 비었거나, 16진 숫자 두 개씩의 묶음이 이어지거나 U+0020 하나로 나뉜 것이다(`hex"DEADBEEF"`, `hex"DE AD BE EF"`). 그 밖이면 줄은 `Broken`, `line-invalid`다.
- 따옴표 구간이 조각의 일부만 덮거나(`a"b"`), 닫히지 않았으면 값이 아니다(`line-invalid`).

### 17.8 참조

`$`로 시작하는 조각은 참조다. `$` 뒤는 이름을 점 하나씩으로 이은 것이어야 한다.

- 첫 이름이 `dut`이고 그 뒤에 이름이 하나 이상 있으면 `Reference::Dut { path }`이다. 경로는 `dut` 뒤의 이름들이고 쓴 그대로다.
- 이름 하나이면 `Reference::Name { name, field: None }`, 둘이면 `field`가 있다.
- 그 밖(`$dut` 혼자, `dut`이 아닌 이름에 이름 셋 이상, 이름이 아닌 글)은 값이 아니다(`line-invalid`).

### 17.9 허용 오차

값은 단순값 하나, 또는 `단순값 +- 단순값`이다. `+-`는 저 혼자 조각이다. `Toleranced { center, tolerance }`의 두 값은 범위를 가지고, 값 전체의 범위는 중심의 시작부터 허용 오차의 끝까지다. `+-` 뒤에 단순값이 없거나 `+-`가 둘이면 `line-invalid`다. 어느 쪽이 절대값이고 비율인지는 `hbs_schema::Tolerance`(계약 14)와 계획의 일이다.

### 17.10 깊이의 상한

깊이 d(4.2절의 4번)가 `MAX_DEPTH`(16) 이상인 줄은 `Broken`, `depth-limit`이고 범위는 `Node::range`다. 그 줄은 묶는 머리가 되므로 그 아래의 줄은 `Uninterpreted`다. 깊이를 모르는 줄은 4.2절대로 놓인다. 그래서 `parse`가 내는 나무의 노드 깊이는 많아야 17이다(깊이 15의 줄, 그 아래의 깨진 줄, 그 아래의 나란한 `Uninterpreted` 줄).

- 이유: 나무를 걷는 이 크레이트의 함수들과 `Node`의 파생 `Clone`, `PartialEq`, `Debug`, `Drop`이 단계마다 한 번 되부른다. 문서는 바깥 입력이므로 그 깊이가 스택의 깊이를 정하면 안 된다(`quality-rules.md` ER-5, RS-5). 테스트가 쓰는 가장 깊은 줄은 깊이 12쯤이다(파일, 테스트, step, 겹친 반복 몇, 명령, 창, 판정 줄). 16은 그 위에 여유를 두고 걷기를 작은 고정 단 수로 묶는다.
- 설계 11장의 "임의 깊이"는 "이 상한까지의 어떤 깊이"로 읽는다. 설계의 글은 주도 세션이 맞춘다.

## 18. 줄의 꼴

### 18.1 머리

줄의 첫 토큰으로 가른다. 위에서부터 먼저 맞는 것이다.

| 첫 토큰 | 줄 |
|---|---|
| 정확히 `<<<<<<<`, `=======`, `>>>>>>>` | `Broken`, `conflict-marker` |
| 정확히 `test`, `about`, `step` | 제목 줄(17.2절). 아래의 글자 검사를 하지 않는다 |
| (여기서 5.2절의 글자 검사를 한다) | |
| 부모가 타입 있는 명령, `call`, `start` 줄이고, 첫 조각이 이름이고 둘째 조각이 `=`인 줄 | 인자 줄. 키워드보다 먼저 본다: `id=0x18FF50E5`와 `in = 3`도 인자 줄이다 |
| 머리 키워드 29개 | 그 키워드의 꼴(18.2절) |
| 이름 둘을 점 하나로 이은 것 | 명령 |
| 이름 셋을 점으로 이은 것 | 벤더 동작 |
| 그 밖 | `Broken`, `unknown-keyword` |

키워드와 이름은 대소문자를 가린다. 키워드는 줄 머리에서만 키워드다(`on.set`, `for.on`은 명령이다). 머리가 정해지면 자리(19절)를 보고, 그다음에 줄의 나머지를 읽는다.

### 18.2 꼴과 결과

"끝"은 코드의 끝이다. 표의 꼴에 맞지 않는 줄은 `Broken`, `line-invalid`이고 범위는 `Node::range`다. 줄은 왼쪽에서 오른쪽으로 읽고 처음 걸린 것이 결과다. **인자**는 `이름 = 값`이다. **인자 목록**은 "값 하나(이름 없는 맨 앞 값)와 그 뒤의 인자들" 또는 "인자들"이다: 머리 다음 조각이 이름이고 그다음이 `=`이면 인자로 시작하고, 아니면 맨 앞 값 하나로 시작한다. 맨 앞 값은 하나까지이고 인자보다 앞이다.

| 줄 | 꼴 | 결과와 범위 |
|---|---|---|
| `hbt` | 5.4절 그대로 | `Version` |
| `uses` | `uses 타입 역할` 끝, 또는 그 뒤에 `needs`와 그룹 하나 이상. 타입은 이름을 점 하나씩으로 이은 것(`supply`, `acme.chamber`), 역할과 그룹은 이름 | `Uses`. `type_name`은 `TypeName` |
| `import` | `import`와 `'...'` 조각 하나 끝. 큰따옴표 글이나 그 밖의 값은 꼴이 아니다 | `Import`. 값은 17.7절의 원문 값, 범위는 따옴표를 포함한 조각 |
| `group` | `group 이름` 끝 | `Group` |
| `param` | `param 이름 타입낱말` 다음에 `in 값 .. 값`이 올 수 있고, 그다음에 `= 값`이 올 수 있다, 끝. 타입낱말은 이름, 이름을 점으로 이은 것, 또는 `(`와 `|`로 나눈 이름 하나 이상과 `)`로 된 조각 하나 | `Param`. `ParamType::Word`(이름 하나: `voltage`, `int`, `supply`), `TypeName`(점이 있는 것), `Enumeration`(쓴 순서). 어느 낱말이 차원, 값 타입, 장비 타입인지는 계획이 정한다 |
| `test`, `about` | 17.2절 | `Test`, `About` |
| `id` | `id 이름` 끝 | `Id` |
| `tags`, `duts`, `needs` | 키워드와 이름 하나 이상 끝 | `Tags`, `Duts`, `Needs` |
| `on` | `on fail stop` 끝, 또는 `on fail continue` 끝 | `OnFail`. 범위는 마지막 낱말 |
| `watch` | `watch always` 또는 `watch never` 다음에 조건(21절), 끝. `for`는 없다 | `Watch`. `mode`의 범위는 `always`나 `never` |
| `setup`, `teardown` | 키워드 끝 | `Setup`, `Teardown` |
| `step` | 17.2절 | `Step` |
| 명령 | `역할.동작` 또는 `역할.벤더.동작` 다음에 인자 목록, 끝 | `Action`. `vendor`는 가운데 이름 |
| `call` | `call 이름` 다음에 인자 목록, 끝. 이름은 이름을 점 하나씩으로 이은 것(`power_up`, `dut.reset`, `acme.adc_read`) | `Call` |
| `start` | `start 역할.이름` 다음에 인자 목록, 그다음 `as 핸들`, 끝 | `Start`. `as`가 없으면 꼴이 아니다 |
| `stop`, `attach` | 키워드와 이름 하나 끝 | `Stop`, `Attach` |
| `within` | 5.4절 그대로 | `Within` |
| `wait` | `wait 값` 끝 | `Wait`. 둘째 조각이 `until`이면 아래 행 |
| `wait until` | `wait until` 다음에 조건(21절), `timeout`, 값 하나, 끝 | `WaitUntil`. `timeout`이 없으면 꼴이 아니다 |
| `expect`, `always`, `never` | 키워드 다음에 조건(21절), 그다음 `for 값`이 올 수 있다, 끝 | `Expect`, `Always`, `Never`(`Judge`). `hold`는 `for` 뒤의 값 |
| `let` | `let 이름 = 원천` 끝. 원천은 21절의 원천이고 비교가 없다 | `Let` |
| `repeat` | `repeat 값` 끝 | `Repeat` |
| `for` | `for each 이름` 끝, 또는 그 뒤에 `in`과 값 목록 | `ForEach`. 값 목록은 값 하나와 그 뒤의 "`,`와 값"의 되풀이 |
| `in` | `in`과 값 목록 끝 | `In` |
| 인자 줄 | 인자 하나 이상 끝 | `ArgumentLine`. 범위는 `Node::range` |

- **`then`.** `expect`, `always`, `never`, `watch` 줄에서 조건(과 `for 값`)이 끝난 자리의 조각이 `then`이면 줄은 `Broken`, `then-reserved`이고 범위는 그 조각이다(설계 6.5절: 순서 있는 기대를 위해 예약한 낱말). 아무것도 가정하지 않는다.
- 값의 꼴은 17.4~17.9절이고, 값에서 걸린 진단(`number-invalid`, `unit-on-radix`, `unit-not-ascii`, `escape-invalid`)이 그 줄의 진단이다.
- 인자 이름이 겹치는지, 맨 앞 값을 받는지, 값의 타입과 단위가 맞는지, 이름이 있는지는 보지 않는다. `hbs_plan`의 일이다.

## 19. 자리와 구획 순서

### 19.1 자리가 받는 줄

**항목 줄**은 명령, `call`, `start`, `within`, `wait`, `wait until`, `expect`, `always`, `never`, `let`, `stop`, `attach`, `repeat`, `for each`다. **본문 줄**은 항목 줄과 `step`이다. **머리 줄**은 `about`, `id`, `tags`, `duts`, `needs`, `on`, `watch`다.

| 부모 | 받는 줄 |
|---|---|
| 파일(깊이 0) | `hbt`, `uses`, `import`, `setup`, `teardown`, `group`, `test` |
| `group` | `about`, `param`, 본문 줄 |
| `param` | `about` |
| `test` | 머리 줄, `setup`, `teardown`, 본문 줄 |
| `step` | 본문 줄(`step` 안의 `step`은 19.3절) |
| `repeat` | 본문 줄 |
| `for each` | `in`, 본문 줄 |
| 파일과 테스트의 `setup`, `teardown` | 항목 줄 가운데 `repeat`와 `for each`를 뺀 것(설계 6.6절: 반복은 "본문, step, 그룹") |
| 명령, `call`, `start` | 인자 줄, `within` |
| `within` | `expect`, `always`, `never`, `let` |
| 그 밖의 타입 있는 줄, `Unsupported`, `Broken` | 없음 |

받지 않으면 `Broken`, `child-not-allowed`다. 그 줄은 묶는 머리가 되므로 그 아래의 줄은 `Uninterpreted`다.

### 19.2 구획 순서

4.5절의 규칙(타입을 지키고 `section-order` 하나, `setup`과 `teardown`은 부모 아래 하나씩, 틀린 줄은 가장 큰 번호를 바꾸지 않는다, 깨진 줄과 묶인 줄은 끼지 않는다)을 다음 번호로 쓴다.

| 부모 | 번호 |
|---|---|
| 파일 | `hbt`는 첫 노드 줄일 때만 제자리. `uses`, `import` 1, `setup` 2, `teardown` 3, `group`, `test` 4 |
| `test` | 머리 줄 0, `setup` 1, 본문 줄 2, `teardown` 3 |
| `group` | `about`, `param` 0, 본문 줄 1 |
| `for each` | `in` 0, 본문 줄 1 |
| 명령, `call`, `start` | 인자 줄 0, `within` 1 |
| 그 밖 | 순서 없음 |

같은 머리 줄이 둘인 것(테스트 하나에 `id` 둘, `on fail` 둘)은 여기서 보지 않는다. 문법(설계 6.4절의 `{ .. }`)이 받기 때문이다.

### 19.3 의미 표의 글 부분

설계 6.6절의 "쓰는 곳"과 그 아래 문단 가운데 글만으로 정해지는 것이다(계획 OD-18, 부록 A 1.2절의 왼쪽 열). 모두 층 `structure`이고 줄은 **타입을 지킨다**: 계획은 그 줄이 무엇을 하려 했는지 보아야 한다.

| 규칙 | 종류 | 범위 |
|---|---|---|
| `always`의 부모가 `within`이 아니다 | `always-needs-window` | `Node::range` |
| `never`의 부모가 `within`이 아니다 | `never-needs-window` | `Node::range` |
| `for D`가 있는 `expect`의 부모가 `within`이 아니다 | `hold-needs-window` | `for`의 시작부터 D의 끝까지 |
| `for D`가 있는 `always`, `never` | `hold-not-allowed` | `for`의 시작부터 D의 끝까지 |
| 자식 줄이 없는 `within` | `empty-window` | `Node::range` |
| `in` 줄이 아닌 자식 줄이 없는 `step`, `repeat`, `for each` | `empty-block` | `Node::range` |
| 부모가 명령, `call`, `start`가 아닌 `within`의 바로 앞 형제가 타입 있는 명령, `call`, `start` 줄이다 | `window-not-attached`(경고) | `Node::range` |
| 조상 가운데 `step`이 있는 `step` | `step-in-step` | `Node::range` |
| 타입 있는 `id` 줄의 이름이 파일에서 앞선 타입 있는 `id` 줄의 이름과 같다 | `id-duplicate` | 이름 |

- 깨진 줄과 묶인 줄도 "자식 줄"이다. `empty-window`와 `empty-block`은 자식이 하나도 없을 때뿐이다.
- 어느 줄이 레벨이고 사건인지(`needs-window`, `wait-until-event`, `hold-on-event`, `needs-hold`)는 레지스트리가 정하므로 계약 25다. `window-from-send`, `stimulus-unconfirmed`, `left-held`, `stop-without-start`, `start-duplicate`, `group-recursion`, 그룹 호출을 통한 `step` 안의 `step`도 그렇다.
- 계획 OD-18에 따라 `always-needs-window`와 `empty-window`는 이 크레이트의 종류다. `hbs_plan`의 같은 이름의 종류(`PlanKind`)는 계약 25가 정리한다.

## 20. 진단

`Diagnostic::kind`는 `ScriptKind::as_str()`이다. `data`는 언제나 `DiagnosticData::None`이다. `message`는 계약이 아니다. 종류마다 문장 꼴 하나를 코드가 갖고(계획 OD-24 (b)), 설계 6.9절의 열 줄의 글은 계약 25의 `boot.messages`가 고정한다.

| 이름 | 층 | 심각도 | 줄 | 범위 |
|---|---|---|---|---|
| `version-unknown` | `syntax` | `error` | `Version`(타입을 지킨다) | 수 토큰 |
| `title-duplicate` | `structure` | `error` | `Test`(타입을 지킨다) | 제목 |
| `section-order` | `structure` | `error` | 타입 있는 줄(타입을 지킨다) | `Node::range` |
| `unknown-keyword` | `syntax` | `error` | `Broken` | 첫 토큰 |
| `number-invalid` | `syntax` | `error` | `Broken` | 그 수 꼴 조각(17.4절) |
| `line-invalid` | `syntax` | `error` | `Broken` | `Node::range` |
| `tab-in-indent` | `syntax` | `error` | `Broken` | 그 줄의 들여쓰기 |
| `tab-in-line` | `syntax` | `error` | `Broken` | 그 탭 한 바이트 |
| `space-not-ascii` | `syntax` | `error` | `Broken` | 그 글자 |
| `quote-not-ascii` | `syntax` | `error` | `Broken` | 그 글자 |
| `conflict-marker` | `syntax` | `error` | `Broken` | 표식 토큰 |
| `indent-not-multiple` | `structure` | `error` | `Broken` | `Node::range` |
| `indent-jump` | `structure` | `error` | `Broken` | `Node::range` |
| `orphan-indent` | `structure` | `error` | `Broken` | `Node::range` |
| `child-not-allowed` | `structure` | `error` | `Broken` | `Node::range` |
| `not-supported-yet` | `syntax` | `error` | 7절. S2-N4a가 없앤다 | 7절 |
| `always-needs-window` | `structure` | `error` | `Always`(타입을 지킨다) | 19.3절 |
| `empty-window` | `structure` | `error` | `Within`(타입을 지킨다) | 19.3절 |
| `unit-not-ascii` | `syntax` | `error` | `Broken` | 그 단위(17.6절) |
| `unit-on-radix` | `syntax` | `error` | `Broken` | 그 단위(17.4절) |
| `escape-invalid` | `syntax` | `error` | `Broken` | 그 탈출(17.7절) |
| `then-reserved` | `syntax` | `error` | `Broken` | `then` 조각 |
| `window-not-attached` | `structure` | `warning` | `Within`(타입을 지킨다) | 19.3절 |
| `never-needs-window` | `structure` | `error` | `Never`(타입을 지킨다) | 19.3절 |
| `hold-needs-window` | `structure` | `error` | `Expect`(타입을 지킨다) | 19.3절 |
| `hold-not-allowed` | `structure` | `error` | `Always`, `Never`(타입을 지킨다) | 19.3절 |
| `empty-block` | `structure` | `error` | `Step`, `Repeat`, `ForEach`(타입을 지킨다) | 19.3절 |
| `step-in-step` | `structure` | `error` | `Step`(타입을 지킨다) | 19.3절 |
| `id-duplicate` | `structure` | `error` | `Id`(타입을 지킨다) | 19.3절 |
| `depth-limit` | `structure` | `error` | `Broken` | `Node::range` |

줄 하나의 진단 수:

- `Broken` 줄: 정확히 하나(7절의 탭 예외 그대로). 그 아래의 줄은 진단을 더하지 않는다.
- 타입 있는 줄: 없거나, 위 표에서 그 줄에 걸리는 종류마다 하나씩이다. `section-order`, `title-duplicate`, `id-duplicate`, `step-in-step`과 19.3절의 종류는 함께 걸릴 수 있다(창 밖의 `always … for 1 s`는 `always-needs-window`와 `hold-not-allowed`를 함께 받는다).
- `Uninterpreted` 줄: 없다.

`Script::diagnostics`는 범위의 시작 순서이고, 시작이 같으면 위 표의 순서다. 계약 15와 달리 두 진단이 같은 바이트에서 시작할 수 있다(`section-order`와 `always-needs-window`는 둘 다 `Node::range`다).

## 21. 조건 문법

```
cond    = source [ OP value | "in" value ".." value | "contains" value | "matches" value ]
source  = ROLE "." READING [ "." FIELD ] { NAME "=" value }
        | "call" QNAME [ value ] { NAME "=" value }
        | "$" NAME [ "." FIELD ]
        | NAME
OP      = "==" | "!=" | "<" | "<=" | ">" | ">="
```

- **읽기의 인자.** `역할.읽기[.필드]` 다음에 이름과 `=`가 오는 동안 인자를 읽는다. 인자의 값 다음 조각이 비교나 `in`, `contains`, `matches`, 줄의 키워드(`for`, `then`, `timeout`)이면 원천이 끝난다.
- **`call` 원천.** `call` 다음에 이름을 점으로 이은 것, 그다음 조각이 연산자, `in`, `contains`, `matches`, `for`, `then`, `timeout`이 아니고 `이름 =`도 아니면 맨 앞 값 하나, 그다음 인자들이다.
- **`$` 원천.** `Operand::Reference`이고 `Reference::Name`뿐이다. `$dut.`으로 시작하는 원천은 꼴이 아니다(`line-invalid`): 설계 6.4절의 원천은 `"$" NAME [ "." FIELD ]`다.
- **이름 하나.** `Operand::Bare`다. 어느 문맥이 받는지는 그 문맥이 정한다(6절의 표 그대로).
- **비교가 없는 원천**은 `ConditionTest::Occurs`("발생한다")다. 사건에만 쓰는지는 계획이 본다.
- `contains`와 `matches`의 값은 값 하나다(글, 원문, 참조. 어느 것을 받는지는 계획이 본다). `matches`는 `*`, `?`의 양 끝 고정 와일드카드이고 정규식이 아니다(설계 6.4절).
- `Condition::range`는 원천의 첫 바이트부터 시험의 마지막 바이트까지이고, `Occurs`이면 원천의 마지막 바이트(인자 포함)까지다.
- `parse_condition`은 `for`, `then`, `timeout`을 읽지 않는다: 머무름과 시간 제한은 줄의 것이다. 조건 뒤에 조각이 남으면 `line-invalid`다. 세 문맥(`.hbt`, 시뮬레이션 모델의 `when`, 타입 파일의 `when`과 `safe.confirm`)이 같은 해석기를 쓰고, 문맥이 받지 않는 꼴은 그 문맥의 진단이다(W-4: 각 소비자의 자기 `not-supported-yet`).

## 22. 주석과 빈 줄의 소속

설계 6.10절이다. `block_of`가 이 규칙을 따른다.

- 노드 줄 바로 위에 빈 줄 없이 붙고 그 노드 줄과 들여쓰기가 같은 주석 줄은 그 노드에 속한다. 그런 주석 줄이 여럿 이어지면 모두 속한다.
- 줄 끝 주석은 그 줄에 속한다.
- 빈 줄은 어느 노드에도 속하지 않고 제자리에 남는다. 빈 줄 바로 위의 주석 줄은 어느 노드에도 속하지 않는다.
- `block_of(node)`의 `first`는 그 노드에 속한 가장 위의 주석 줄(없으면 노드의 줄), `last`는 노드의 하위 나무의 마지막 줄이다. 그 사이의 빈 줄과 주석 줄도 블록에 든다.
- 거절: 스냅샷에 없는 줄 id는 `UnknownLine`, 빈 줄이나 주석 줄은 `NotANode`다.

## 23. 구조 편집

모든 편집 함수는 주어진 스냅샷에 대한 패치를 돌려주고 아무것도 적용하지 않는다(`hbs_text::TextBuffer::apply`가 적용한다). 줄 id는 그 스냅샷의 것이다. 패치가 덮지 않는 바이트는 바뀌지 않는다(편집 국소성, HBT-9).

| 편집 | 바이트 |
|---|---|
| `ReplaceToken` | 그 범위의 바이트가 `text`가 된다. 범위는 한 줄 안이어야 한다 |
| `AddArgument` | 그 줄의 마지막 코드 토큰 뒤, 줄 끝 주석 앞의 공백 구간 앞에 ` 이름=값`을 넣는다 |
| `InsertChild` | 부모의 들여쓰기에 한 단위(파일의 단위, 없으면 2)를 더한 들여쓰기와 `text`로 된 줄 하나를 넣는다. 줄바꿈은 이웃 줄의 것이다. `text`에 줄바꿈이 있으면 `NotOneLine`이다 |
| `InsertUses` | `uses 타입 역할` 줄을 마지막 `uses`나 `import` 줄 뒤에, 없으면 `hbt` 줄과 맨 앞의 주석 줄들 뒤에 넣는다 |
| `RemoveBlock` | `block_of`의 줄들을 지운다 |
| `MoveBlock` | `block_of`의 줄들을 새 자리로 옮기고 다시 들여 쓴다. 머리 공백만 바뀐 줄은 `reindented`에, 소속 노드가 바뀐 줄(옛 이웃에 붙어 있던 주석이 남는 경우 같은 것)은 `reparented`에 적는다 |

- 문법이 그 자리에 그 줄을 받지 않으면(19.1절) `PlaceNotAllowed`다.
- `Broken`, `Unsupported`, `Uninterpreted` 줄이나 그 머리를 건드리는 편집은 `BrokenContext`다.
- 편집 뒤의 문서를 해석하면 새 진단이 없다(S2-N4b의 수용 기준).
- 옮긴 줄의 `LineId`가 남는지는 `hbs_text`의 줄 옮기기(계약 13 넓힘, OD-35)가 정한다. `EditPlan`은 어느 경우든 주어진 스냅샷의 id를 적는다.

## 24. 빠른 수정

진단 하나에 수정 하나다(계획 2절 21번). `quick_fix`는 그 진단의 종류가 아래 표에 있고 진단이 이 스크립트의 것일 때만 패치를 돌려준다. 그 밖의 종류는 `NoFix`, 다른 스크립트의 진단은 `NotOfThisDocument`다. 메뉴의 제목은 보이는 쪽이 종류로 정한다.

| 종류 | 패치 |
|---|---|
| `tab-in-indent` | 파일의 모든 줄 머리 탭(설계 6.2절의 "일괄 수정"). 탭 하나가 한 단위(파일의 단위, 없으면 2칸)가 된다 |
| `tab-in-line` | 그 줄의, 따옴표 구간과 제목과 주석 밖의 모든 탭이 공백 하나가 된다 |
| `space-not-ascii` | 그 줄의, 따옴표 구간과 제목과 주석 밖의 모든 U+00A0, U+3000이 U+0020이 된다 |
| `quote-not-ascii` | 그 줄의, 따옴표 구간과 제목과 주석 밖의 모든 U+201C, U+201D가 `"`, U+2018, U+2019가 `'`가 된다. 원래 줄에서 밖에 있던 것을 한꺼번에 바꾸므로 짝이 함께 바뀐다 |
| `unit-not-ascii` | 진단의 범위(단위) 안에서 U+00B5 `µ`와 U+03BC `μ`가 `u`, U+2126 `Ω`와 U+03A9 `Ω`가 `ohm`, U+2103 `℃`가 `degC`가 된다. 범위에 이 다섯 밖의 ASCII 아닌 글자가 있으면 `NoFix`다 |
| `window-not-attached` | 그 `within` 줄과 하위 나무의 줄 가운데 빈 줄이 아닌 것의 머리에 한 단위의 공백을 더한다(설계 6.5절, 6.9절) |

말뭉치 `fixtures/s2/script/fix/`의 쌍이 각 줄의 바이트를 고정한다(27절).

## 25. 표준 표기

설계 6.3절의 표준 표기다(계획 OD-23 (a)). `format`은 사용자가 요청할 때만 도는 함수이고, 그 결과는 패치다.

- **바꾸는 것.**
  - 들여쓰기: 깊이마다 공백 두 칸. 들여쓰기가 파일의 단위의 배수인 주석 줄도 그 깊이로 다시 들여 쓴다. 주석의 글은 그대로다.
  - 코드 토큰 사이: 공백 하나. `=`, `,`, `.`은 아래 규칙대로.
  - 인자의 값(명령, `call`, `start`, 인자 줄, 읽기의 인자): `이름=값`으로 붙이고, 양은 단위를 붙인다(`voltage=12V`).
  - 그 밖의 양(`within`, `wait`, 비교의 값, 범위, `param`의 범위와 기본값, 값 목록, `for`의 값): 수와 단위 사이에 공백 하나(`within 3 s`, `in 0.1 A .. 0.5 A`).
  - 값 목록의 `,`는 앞 값에 붙이고 뒤에 공백 하나(`9 V, 12 V`). `let`과 `param`의 `=`는 앞뒤에 공백 하나.
- **바꾸지 않는 것.** 제목과 `about`의 글, 주석과 줄 끝 주석 앞의 공백 구간, 빈 줄, 따옴표 안의 글, 수의 철자(`0x`, `_`, 부호, 끝의 0), BOM, 줄바꿈, 마지막 줄바꿈의 유무.
- **거절.** 스크립트에 층 `syntax`나 `structure`의 `error` 진단이 하나라도 있으면 통째로 `HasErrors`이고 패치가 없다(OD-23 (i)). 경고(`window-not-attached`)는 거절하지 않는다.
- **보장.** 결과에 `format`을 다시 하면 패치가 없다. 정리한 문서는 같은 노드 종류와 값을 같은 순서로 갖고 새 진단이 없다. 이미 표준인 문서는 패치가 없다.

말뭉치 `fixtures/s2/script/fmt/`의 쌍이 바이트를 고정한다(27절).

## 26. 토큰 부류와 개요

### 26.1 `tokens`

문서 순서이고 겹치지 않는다. 부류는 그 줄의 꼴이 그 토큰을 무엇이라고 하는지이고 철자에서 추측하지 않는다. S2-N4a의 수용 기준: 타입 있는 줄의 코드 바이트(공백 밖)를 정확히 한 번씩 덮는다.

| 부류 | 토큰 |
|---|---|
| `Keyword` | 머리 키워드, 자리에 있는 줄 안의 낱말(`needs`, `until`, `timeout`, `each`, `in`, `as`, `for`, `full`, `fail`, `contains`, `matches`), `watch` 뒤의 `always`·`never`, `on fail` 뒤의 `stop`·`continue`, 원천의 `call` |
| `Role` | `uses`의 역할, 명령·원천·`start`의 역할 |
| `Member` | 동작, 벤더, 읽기, 필드, `start`의 이름, `group` 줄의 이름, `call`의 이름 전체 |
| `Argument` | 인자의 이름 |
| `Name` | `param`의 이름, 반복 변수, `let`의 이름, 핸들, 태그, 프로필, 기능, `needs`의 그룹, `id`의 이름 |
| `Type` | `uses`의 타입 전체, `param`의 타입낱말 |
| `Number` | 수(부호와 접두어 포함). 붙은 단위는 따로다 |
| `Unit` | 붙은 단위와 단위 낱말 |
| `Word` | 값 자리의 맨 낱말 |
| `Text` | 글, 원문, `hex"..."`(따옴표와 `hex` 포함) |
| `Reference` | `$` 조각 전체 |
| `Operator` | 이름 사이의 `.`, `=`, `..`, `+-`, `,`, 비교 연산자 |
| `Comment` | 주석 줄의 `#`부터 끝, 줄 끝 주석 |
| `Title` | `test`, `step`의 제목, `about`의 글 |
| `Broken` | `Broken`, `Unsupported`, `Uninterpreted` 줄의 코드 토큰. 그 줄의 줄 끝 주석은 `Comment`다 |

화면 기준(`ux.md` 9절 "구문 색")의 여섯 종류와의 대응은 G 차선의 `token_kind`가 정한다. 이 문서가 권하는 대응은 키워드 ← `Keyword`, 이름 ← `Role`·`Argument`·`Name`, 명령 ← `Member`, 값 ← `Number`·`Unit`·`Word`, 글 ← `Text`·`Title`, 주석 ← `Comment`이고, `Type`, `Reference`, `Operator`, `Broken`은 색이 없다(`editor.foreground`).

### 26.2 `outline`

`test`, `step`, `setup`, `teardown`, `group` 줄을 줄 순서로 내놓는다(실제 본문).

- `title`: 테스트의 제목, 제목이 있는 `step`의 제목, 그룹의 이름. `setup`, `teardown`, 제목 없는 `step`은 `None`이다.
- `depth`: 그 항목을 품는 개요 항목의 수. 파일 깊이의 테스트, 그룹, 파일의 `setup`·`teardown`은 0이다. 개요에 들지 않는 줄(`for each`, `repeat`, 명령)은 깊이를 더하지 않는다.
- 나무의 모든 노드를 본다. `Broken`, `Unsupported`, `Uninterpreted` 줄은 항목이 아니다.

## 27. fixture (계약 22)

### 27.1 데이터

모두 `.gitattributes`의 `* -text` 아래에서 바이트 그대로다. 따로 적지 않으면 LF, BOM 없음, 끝 줄바꿈 하나다.

| 파일 | 바이트 성질 | 대조 |
|---|---|---|
| `fixtures/s2/example/tests/s1_boot.hbt`, `s2_flash.hbt`, `s3_cycle.hbt` | 설계 6.11절의 S1~S3 코드 블록 그대로(한국어 주석 포함)에 끝 줄바꿈. 22, 23, 31줄 | 설계 6장을 `include_str!`로 싣고 "펜스 줄, 파일, 펜스"가 정확히 한 번 나온다 |
| `fixtures/s2/example/tests/boot.hbt`, `commands/power.hbt` | 설계 14장의 테스트와 사용자 명령 그대로. 31줄, 8줄 | 설계 14장과 같은 방법 |
| `fixtures/s2/digests/tests.txt` | 첫 줄 `hbs-digests 1`, 위 다섯 파일의 `sha256:<16진 64자>`, U+0020 둘, 저장소 뿌리의 경로. S1, S2, S3, 14장의 테스트, 사용자 명령의 순서 | 값이 `digest_<id>()`와 같다. 값은 `Get-FileHash -Algorithm SHA256`으로 계산했다 |
| `fixtures/s2/script/lossless/full_bom_crlf.hbt` | BOM(`EF BB BF`) 다음에 S3의 글, 31줄 모두 CRLF. 1006바이트 | BOM과 CR을 빼면 `s3_cycle.hbt`다 |
| `fixtures/s2/script/lossless/args_and_in_lines.hbt` | 21줄, BOM 없음. 3의 배수 번째 줄은 CRLF, 나머지는 LF. 549바이트. 4~10번 줄은 설계 6.8절의 그룹 예, 13~21번 줄은 인자 줄과 `in` 줄의 예(코드 블록 그대로) | CR을 빼면 두 블록이 설계 6장에 그대로 있다 |
| `fixtures/s2/script/diag/<사례>.hbt`, `<사례>.diag` | 12.1절의 `hbs-diag 1` 형식. 사례 33개(27.3절) | 손으로 적은 표(줄, 종류, 범위가 덮는 글)와 `TextDocument::position`에 견준다 |
| `fixtures/s2/errors/boot.hbt` | 21줄. 14번 줄에 탭 하나 | 27.4절 |
| `fixtures/s2/errors/cycle.hbt` | 10줄 | 27.4절 |
| `fixtures/s2/script/fix/<사례>.hbt`, `<사례>.fixed.hbt` | 24절의 종류마다 한 쌍. 앞 파일에는 그 종류의 진단이 정확히 하나다 | 시험이 손으로 적은 바꿈(24절)을 앞 파일에 하면 뒤 파일과 같다 |
| `fixtures/s2/script/fmt/<사례>.hbt`, `<사례>.fmt.hbt` | `spacing`(토큰 사이의 여러 공백, 띄운 `=`, 붙인 단위와 띄운 단위), `indent4`(네 칸 들여쓰기와 주석 줄), `comments`(줄 끝 주석은 자기 공백 구간을 지킨다), `standard`(이미 표준: 두 파일이 같다), `refused`(깨진 줄 하나. `.fmt.hbt`가 없다) | 줄 수, 손대지 않는 줄, 코드의 공백 하나와 두 칸 들여쓰기 |

### 27.2 코드 (`hbs_script::fixtures`)

12.2절의 규칙(손으로 만든 값, `parse`를 부르지 않음, 틀린 선언은 `panic!`)이 그대로다.

| 이름 | 돌려주는 것 |
|---|---|
| `TEXT_S1_BOOT`, `TEXT_S2_FLASH`, `TEXT_S3_CYCLE`, `TEXT_BOOT`, `TEXT_POWER` | 다섯 파일의 글 |
| `TEXT_DIGESTS_TESTS_S2` | `fixtures/s2/digests/tests.txt` |
| `document_<id>()`, `script_<id>()`, `digest_<id>()` | 위 다섯의 문서, S2-N4a 뒤의 `parse`가 내야 하는 `Script`, 다이제스트 |
| `TEXT_FULL_BOM_CRLF`, `TEXT_ARGS_AND_IN_LINES` | 바이트 사례 |
| `S2_DIAG_CASES: [DiagCase; 33]`, `s2_diag_case(name)` | 진단 말뭉치 |
| `FIX_CASES: [FixCase; 6]` | `FixCase { name, text, fixed }` |
| `FMT_CASES: [FmtCase; 5]` | `FmtCase { name, text, formatted: Option<&str> }` |
| `TEXT_ERRORS_BOOT`, `TEXT_ERRORS_CYCLE` | 오류 말뭉치의 글 |
| `ERRORS_BOOT_SCRIPT_DIAG`, `ERRORS_CYCLE_SCRIPT_DIAG` | 오류 말뭉치 가운데 이 크레이트의 층(`syntax`, `structure`)의 줄. `hbs-diag 1` 형식 |

`ScriptBuilder`가 더한 것. 줄 번호는 1부터, 선언은 줄의 순서다.

```rust
impl<'a> ScriptBuilder<'a> {
    pub fn import(&self, line: usize, written: &str, path: &str) -> Node;
    pub fn group(&self, line: usize, name: &str, children: Vec<Node>) -> Node;
    pub fn param(&self, line: usize, name: &str, kind: ParamType, range: Option<(Written, Written)>,
        default: Option<Written>, children: Vec<Node>) -> Node;
    pub fn id(&self, line: usize, name: &str) -> Node;
    pub fn tags(&self, line: usize, names: &[&str]) -> Node;
    pub fn duts(&self, line: usize, names: &[&str]) -> Node;
    pub fn needs(&self, line: usize, names: &[&str]) -> Node;
    pub fn on_fail(&self, line: usize, what: OnFail) -> Node;
    pub fn watch(&self, line: usize, mode: WatchMode, source: Source, check: Check) -> Node;
    pub fn step(&self, line: usize, title: Option<&str>, children: Vec<Node>) -> Node;
    pub fn action_vendor(&self, line: usize, role: &str, vendor: &str, verb: &str, args: Vec<(&str, Written)>, children: Vec<Node>) -> Node;
    pub fn call(&self, line: usize, name: &str, primary: Option<Written>, args: Vec<(&str, Written)>, children: Vec<Node>) -> Node;
    pub fn start(&self, line: usize, role: &str, member: &str, args: Vec<(&str, Written)>, handle: &str, children: Vec<Node>) -> Node;
    pub fn stop(&self, line: usize, handle: &str) -> Node;
    pub fn attach(&self, line: usize, handle: &str) -> Node;
    pub fn repeat(&self, line: usize, count: Written, children: Vec<Node>) -> Node;
    pub fn for_each(&self, line: usize, variable: &str, values: Vec<Written>, children: Vec<Node>) -> Node;
    pub fn in_line(&self, line: usize, values: Vec<Written>) -> Node;
    pub fn argument_line(&self, line: usize, args: Vec<(&str, Written)>) -> Node;
    pub fn expect_judge(&self, line: usize, source: Source, check: Check, hold: Option<Written>) -> Node;
    pub fn always_judge(&self, line: usize, source: Source, check: Check, hold: Option<Written>) -> Node;
    pub fn never(&self, line: usize, source: Source, check: Check, hold: Option<Written>) -> Node;
    pub fn wait_until(&self, line: usize, source: Source, check: Check, timeout: Written) -> Node;
    pub fn let_line(&self, line: usize, name: &str, source: Source) -> Node;
}
pub fn integer(written: &str, value: i128, radix: Radix) -> Written;        // "0x123"
pub fn text(written: &str, value: &str) -> Written;                         // "\"BOOT OK\"", 푼 값
pub fn raw(written: &str, value: &str) -> Written;                          // "'a''b'", 푼 값
pub fn bytes(written: &str, value: &[u8]) -> Written;                       // "hex\"DE AD\""
pub fn reference(written: &str, name: &str, field: Option<&str>) -> Written; // "$limit"
pub fn dut(written: &str, path: &[&str]) -> Written;                        // "$dut.var.boot_banner"
pub fn toleranced(center: Written, tolerance: Written) -> Written;          // "c +- t"
pub fn occurs() -> Check;  pub fn contains(value: Written) -> Check;  pub fn matches(value: Written) -> Check;
pub fn reading(names: &[&str], args: Vec<(&str, Written)>) -> Source;      // 역할.읽기[.필드] 인자..
pub fn bare(name: &str) -> Source;
pub fn call_source(name: &str, primary: Option<Written>, args: Vec<(&str, Written)>) -> Source;
pub fn reference_source(written: &str, name: &str, field: Option<&str>) -> Source;
pub fn condition_of(text: &str, source: Source, check: Check) -> Condition;
```

- `uses`는 점이 있는 타입 이름도 받는다. `expect_line`과 `always_line`은 그대로이고 `hold`가 없는 `Judge`를 짓는다. `condition`은 그대로이고 `condition_of`의 짧은 꼴이다.
- 빌더는 해석기가 아니다. 글자의 값(푼 글, 수의 mantissa와 scale, 정수, 바이트, 참조의 이름)은 선언한 것이고 글에서 읽지 않는다. 빌더는 선언한 토큰이 그 자리에 있는지 확인하고 범위를 가져온다.

### 27.3 진단 말뭉치

사례마다 그 종류가 걸린 줄과 걸리지 않은 이웃 노드 줄이 있다. 줄과 범위가 덮는 글은 `tests/s2_diag/`의 표와 `.diag`가 같다.

1단계 해석기는 계약 22의 종류를 내지 않으므로, 종류마다의 층과 심각도(20절의 표)는 `src/kind.rs`의 단위 시험 `every_kind_has_the_layer_and_severity_of_the_table_of_section_20`이 그 표를 손으로 옮긴 것과 견준다. 30종류 모두이고, 이 크레이트의 진단 하나가 그 층, 심각도, 이름, 범위, 빈 데이터를 갖는지도 본다.

| 사례 | 담은 것 | 진단 수 |
|---|---|---|
| `version_unknown`, `title_duplicate`, `unknown_keyword`, `tab_in_indent`, `tab_in_line`, `space_not_ascii`, `conflict_marker`, `indent_not_multiple`, `indent_jump`, `orphan_indent`, `broken_head` | 1단계 사례의 글 그대로. 그 글은 전체 문법에서도 같은 진단을 낸다 | 1, 2, 5, 1, 2, 2, 3, 1, 1, 1, 1 |
| `quote_not_ascii` | 1단계의 글 그대로. 따옴표 안의 둥근 따옴표가 든 문자열 값은 이제 타입으로 읽힌다 | 2 |
| `number_forms` | 1단계의 글 그대로. `0x0C`, `0b1100`, `12_000mV`도 타입으로 읽힌다 | 0 |
| `section_order` | 파일 `setup` 뒤의 `import`, 그룹 본문 뒤의 `param`, `setup` 뒤의 머리 줄, `within` 뒤의 인자 줄, 본문 뒤의 `in` 줄, `teardown` 뒤의 줄, 테스트 뒤의 파일 `teardown`, 첫 줄이 아닌 `hbt` | 8 |
| `number_invalid` | 1단계의 다섯과 부호 있는 접두어 수, `0b102`, `i128`을 넘는 16진 수 | 8 |
| `line_invalid` | 줄의 꼴 열아홉(역할 없는 `uses`, 큰따옴표 `import`, 타입 없는 `param`, `on fail maybe`, 이름 없는 `tags`, `watch sometimes`, `timeout` 없는 `wait until`, `=` 없는 `let`, `as` 없는 `start`, 값 없는 `repeat`, 이름 없는 `for each`, 이름 없는 `stop` 같은 것) | 19 |
| `child_not_allowed` | 1단계의 여덟 꼴과 그룹 안의 `group`, `setup` 안의 `step`과 `repeat`, 테스트 아래의 `in`과 `import`, `step` 아래의 `watch` | 14 |
| `always_needs_window`, `never_needs_window` | `setup`, 본문, `step`의 판정 줄과 창 안의 같은 줄 | 3, 2 |
| `empty_window` | 명령 아래와 블록 자리의 빈 창 | 2 |
| `unit_not_ascii` | `µA`(U+00B5), `kΩ`(U+2126), `℃`(U+2103), `μs`(U+03BC)와 ASCII `uA` | 4 |
| `unit_on_radix` | 붙은 단위, 띄운 단위, 그리고 `mask=0xF0 == 0x30`(단위가 아니다) | 2 |
| `escape_invalid` | 올바른 탈출 여섯, `\p`, `\x80`, 원문의 `\` | 2 |
| `then_reserved` | 두 조건을 잇는 `then` | 1 |
| `window_not_attached` | 명령 다음의 블록 자리 창, `wait` 다음의 창, 붙은 창 | 1(경고) |
| `hold_needs_window`, `hold_not_allowed` | 창 밖의 `expect … for`, `always … for`와 `never … for` | 1, 2 |
| `empty_block` | 빈 `step`, 빈 `repeat`, `in` 줄뿐인 `for each` | 3 |
| `step_in_step` | `step` 안의 `step`, `step` 안의 `repeat` 안의 `step`, `for each` 안의 `step`(허용) | 2 |
| `id_duplicate` | 같은 `id`의 테스트 둘과 다른 `id` | 1 |
| `depth_limit` | 깊이 1~15의 `repeat`, 깊이 16의 명령, 그 아래의 줄 | 1 |
| `forms_all` | 설계 6.4절의 산출 규칙을 모두 한 번씩 | 0 |
| `keywords_as_names` | 줄 안의 낱말을 역할 이름과 인자 이름으로, 머리 키워드를 역할 이름으로(`on.set`, `for.on`, `probe.wait_halt timeout=5s`) | 0 |

### 27.4 설계 6.9절의 오류 말뭉치

`fixtures/s2/errors/boot.hbt`와 `cycle.hbt`는 6.9절 목록의 파일 이름마다 하나다. 6.9절의 진단을 모두 내고, 이 크레이트의 층과 결합 층의 줄이 함께 있다. 위치는 이 파일의 위치이고 6.9절의 위치를 따르지 않는다(계획 OD-25 (a)). 6.9절의 목록은 주도 세션이 이 파일에 맞춘다.

| 6.9절의 줄 | `boot.hbt`의 자리 | 층(주인) |
|---|---|---|
| `unit-missing` | 10번 줄 `limit=2` | 결합(계약 25) |
| `needs-window` | 12번 줄, 창 밖의 `uart.line` | 결합 |
| `unit-unknown` | 13번 줄 `Ms` | 결합 |
| `tab-in-line` | 14번 줄의 탭 | 구문(이 크레이트) |
| `window-not-attached` | 16번 줄, `ign.close` 다음의 블록 자리 `within 3 s` | 구조(이 크레이트) |
| `needs-hold` | 17번 줄, 창 안에서 `for` 없이 범위로 본 레벨 | 결합 |
| `orphan-indent` | 20번 줄, 부모가 주석(19번 줄)이 된 줄 | 구조(이 크레이트) |
| `path-needs-raw` | 21번 줄 `image="scripts\reset.cmm"` | 결합 |
| `unresolved` | 6번 줄 `uses acme.chamber box` | 결합 |
| `dut-value-missing` | `cycle.hbt` 10번 줄 `$dut.var.alive_id`, 6번 줄의 `duts ecu_a ecu_b` | 결합 |

이 크레이트의 층의 줄은 `ERRORS_BOOT_SCRIPT_DIAG`(셋)와 `ERRORS_CYCLE_SCRIPT_DIAG`(없음)다. 계약 25의 `boot.diag`와 `cycle.diag`는 이 줄들을 그대로 담고 결합 층의 줄을 더한다. `dut-value-missing`이 나려면 `ecu_a` 프로필에 `var.alive_id`가 있고 `ecu_b`에 없어야 한다(계약 23의 프로필, 30절의 요청).

### 27.5 물러나는 기준

`fixtures/s1/script/diag/*`와 `DIAG_CASES`는 S2-N4a부터 거짓이 된다(뒤 계약의 꼴이 타입으로 읽히므로). S2-N4a가 자기 시험을 `S2_DIAG_CASES`로 옮기고, 지우는 일은 전환 꾸러미 S2-CX가 한다(`fixtures/README.md`의 2단계 절). 1단계의 시나리오 파일, 다이제스트, `script_<id>()`, 바이트 사례 다섯은 참으로 남는다.

## 28. 호출자가 가정하면 안 되는 것 (계약 22)

10절에 더한다.

- 지금의 `parse`가 계약 22의 갈래를 낸다. S2-N4a 전까지는 내지 않는다(16.2절).
- 구조 지적(`structure`)이 있는 줄에 타입이 없다. 19.3절의 줄은 타입을 지킨다. 타입이 없는 것은 `Broken` 줄뿐이다.
- `ParamType::Word("voltage")`가 차원이다. 쓴 낱말이다. `ValueExpr::Word`는 열거 낱말, 역할, 핸들, `true`일 수 있다.
- `ValueExpr::Raw`가 경로다, `ValueExpr::Text`가 경로가 아니다. 무엇이어야 하는지는 매개변수의 선언된 타입이 정한다(`path-needs-raw`는 계획의 것).
- `Reference::Dut`의 경로가 어느 프로필에 있다. 쓴 이름이다.
- `format`, `edit`, `quick_fix`가 문서를 바꾼다. 한 스냅샷에 대한 패치를 돌려줄 뿐이다. 범위와 `LineId`는 그 스냅샷의 것이다(`hbs_text.md`).
- `format`이 파일을 올바르게 만든다. 오류가 있는 파일은 거절한다.
- 두 진단의 시작이 다르다. 계약 22에서는 같을 수 있다(20절).
- 지금의 `tokens`가 부류를 준다. S2-N4a 전까지는 노드 줄마다 `NotInThisStage` 토큰 하나다.
- `MAX_DEPTH`의 값. 그 값에 기대는 기준은 자기 경계 사례(`depth_limit`)뿐이다.
- `parse`의 비용. 1만 줄 문서의 측정은 S2-N5가 보고한다(ACC-2.1).

## 29. 이 단계에 없는 것과 구현 꾸러미가 닫는 것

| 꾸러미 | 닫는 것 |
|---|---|
| S2-N4a | 17~21절의 `parse`와 `parse_condition`. `parse(&document_<id>()) == script_<id>()`(다섯 파일, 진단 없음). `S2_DIAG_CASES`의 사례마다 `.diag`와 바이트로 같음, 오류 말뭉치의 이 크레이트 층 줄. 생성한 유효 나무가 진단 없이 그 나무로 다시 읽힌다는 속성(해석기와 코드를 나누지 않는 출력기로). 임의 UTF-8 문서의 덮음, 범위, panic 없음, 줄마다의 진단 수, `Unsupported`와 `not-supported-yet`이 없음. `tokens`(26.1절의 덮음 속성). 1만 줄 문서가 진단 없이 읽히고 노드 수가 맞음(시간은 재지 않는다). `depth-limit`의 경계와 그 하나 위. 16.3절의 넷과 `TokenClass::NotInThisStage`를 없앤다 |
| S2-N4b | 22~25절. `FIX_CASES`와 `FMT_CASES`의 쌍, `format`의 멱등과 "같은 스크립트"(무작위 공백으로 찍은 유효 나무의 속성), BOM과 CRLF가 남음. `EditOp`마다 편집 국소성, 줄 끝 주석이 있는 줄의 `AddArgument`, `for each` 안팎으로 `step`을 옮길 때의 `reindented`와 남는 주석의 `reparented`, 문법이 막는 자리와 깨진 문맥의 거절, 편집 뒤 새 진단 없음. 세 거절 열거의 `NotInThisStage`를 없앤다 |
| S2-N5 | `hbs fmt`(계약 50의 `fmt` 절). 이 크레이트의 표면만 쓴다 |

## 30. 계획의 글자보다 더 정한 것 (계약 22)

주도 세션의 확인을 받을 읽기다(계획 OD-33의 목록 포함). 바뀌면 말뭉치가 함께 바뀐다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `ValueExpr::Integer`는 `0x`와 `0b`의 수뿐이고 `Radix`는 `Hex`, `Binary`다. `_`가 든 십진수는 `Number`나 `Quantity`다 | 계획 4절: `Integer`는 "0x…, 0b…, and decimal with `_`". `12_000mV`는 양이어야 하고, 같은 값에 철자로 갈래가 둘이면 철자에서 뜻을 읽는 것이다 |
| 2 | `Toleranced`의 중심도 `Spanned`다 | 계획: `center: Box<ValueExpr>`. 중심의 범위가 없으면 토큰마다 범위가 있다는 규칙(설계 6.10절)이 깨진다 |
| 3 | `Operand::Reference(Spanned<Reference>)`, `Start::primary`, `NodeKind::ArgumentLine(Vec<Argument>)` | 계획: `Reference(Reference)`, `primary` 없음, `ArgumentLine(Argument)`. 범위, 설계 6.4절의 `args = [ value ] { … }`, 인자 줄 하나에 인자 여럿(`{ NAME "=" value { NAME "=" value } }`) |
| 4 | `TokenClass`에 `Name`, `Type`, `Word`를 더했다. 대응은 26.1절 | 계획의 열둘에는 핸들, 변수, 태그와 타입낱말, 값 낱말의 자리가 없다(`ux.md` 9절: 이름에 핸들, 값에 열거 낱말) |
| 5 | `tokens`의 골격은 값에 보이고(`TokenClass::NotInThisStage`), `outline`은 실제 본문이다 | 계획: 둘 다 S(골격). 둘 다 오류 통로가 없어 C-1의 골격을 쓸 수 없다. 빈 목록은 "없음"을 "0"으로 보이는 것이다(AGENTS 2절 6번) |
| 6 | `MAX_DEPTH = 16`, 깊이 16 이상의 줄이 `depth-limit` | 계획: 값과 이유는 저자(RS-5) |
| 7 | `=`는 제목 줄이 아닌 모든 줄에서 혼자 떼고 `==` `!=` `<=` `>=`는 떼지 않는다. `,`는 값 목록에서만 뗀다 | 부록 A 3.2절 1번: "where `=` splits a token"을 정하라 |
| 8 | 단위 낱말의 조건(17.5절): 연산자 조각은 단위가 아니다, 자리의 키워드 목록, "`=`가 뒤따르지 않음"은 인자 목록 안에서만 | 설계 6.3절의 한 문장. 그대로 읽으면 `param … in 0.1 A .. 3 A = 2 A`의 `3 A`와 `addr=5 == 3`이 틀리게 읽힌다 |
| 9 | 접두어 수에 부호가 붙으면 `number-invalid`. 숫자 열 뒤가 숫자, `_`, `.`이면 `number-invalid`, 글자이면 `unit-on-radix` | 설계 6.3절은 부호를 십진수에만 준다 |
| 10 | ASCII가 아닌 단위: 범위는 단위 전체, 수정은 다섯 글자(24절), 그 밖은 수정 없음 | 계획 OD-33: 코드 포인트는 저자가 정한다 |
| 11 | `escape-invalid`의 범위(17.7절), `hex"..."`의 꼴과 그 밖의 `line-invalid` | 설계 6.3절은 목록만 준다 |
| 12 | `$dut` 혼자와 `$a.b.c`는 값이 아니다. `$dut.…`은 원천이 아니다 | 설계 6.3절, 6.4절 |
| 13 | `import`의 경로는 원문 조각만 받고 그 밖은 `line-invalid` | 설계 6.4절의 `"import" 'path'` |
| 14 | 명령, `call`, `start` 아래에서는 인자 줄을 키워드보다 먼저 본다 | 설계 6.8절의 `id=0x18FF50E5`(머리 키워드 `id`) |
| 15 | `then-reserved`의 자리는 판정 줄과 `watch` 줄의 조건 뒤다 | 설계 6.5절: "`then`을 예약해 둔다" |
| 16 | `step` 안의 `step`은 타입을 지키는 `step-in-step`이다. `setup`, `teardown` 아래의 `step`, `repeat`, `for each`는 `child-not-allowed`다 | 계획 1.2절은 `step-in-step`을 그룹 호출의 결합 규칙으로, 3.3절은 이 크레이트의 종류로 적었다. 둘 다 같은 이름을 쓴다 |
| 17 | `empty-block`은 `step`, `repeat`, `for each`에만 쓴다 | 설계 6.6절은 빈 `step`, 계획은 반복의 빈 본문을 든다 |
| 18 | `id-duplicate`는 이 크레이트의 구조 지적이고 범위는 이름이다 | 부록 A 1.3절은 결합 종류 목록에, 3.3절은 이 크레이트의 종류에 적었다. 글만으로 정해진다(OD-18) |
| 19 | `hold-needs-window`와 `hold-not-allowed`의 범위는 `for D` | 계획은 범위를 정하지 않았다 |
| 20 | 한 줄에 여러 구조 지적이 걸리고 두 진단이 같은 바이트에서 시작할 수 있다 | 계약 15의 보장(7절)을 계약 22가 넓혔다 |
| 21 | 같은 머리 줄 둘(`id` 둘, `on fail` 둘)은 이 크레이트가 보지 않는다 | 설계 6.4절의 문법이 받는다. 계획(계약 25)의 몫이다 |
| 22 | 빠른 수정의 넓이: 줄 머리 탭은 파일 전체, 글자 셋은 그 줄 전체, 단위는 그 단위, 창은 그 블록 | 부록 A 3.2절 10번 |
| 23 | 표준 표기에서 주석 줄을 다시 들여 쓴다. 인자 값은 읽기의 인자와 인자 줄에서도 붙인다. `let`, `param`의 `=`는 띄운다 | 부록 A 3.2절 11번. 주석 줄을 두면 단위가 바뀔 때 `orphan-indent`가 생긴다 |
| 24 | `ParamType::Word`는 점 없는 모든 낱말(장비 타입 포함), `TypeName`은 점 있는 것 | 부록 A 3.1절: "which word is a dimension is the plan's question" |
| 25 | 오류 말뭉치의 위치는 파일의 것이다 | 계획 OD-25 (a) |
