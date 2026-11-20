# S2 contract plan, part LANG: contract 22 (full grammar, meaning table, corpus) and contract 25 (full plan IR, static checks, preflight)

- Author role: planning agent for the lead session. Nothing was built or run. Statements about the present code come from reading `crates\hbs_script`, `crates\hbs_plan`, the contract documents and `tools\policy\layers.json` at main `b91c248`.
- Input: design 00, 01, 02, 03, 05, 06, 07, 08, 11, 12, 13, 14; `docs\architecture\interfaces.md` 3.3 and 3.4, `quality-rules.md`, `dependencies.md`; `docs\process\lead.md` 3 to 5, `workflow.md`; ADR 0024 to 0027; `docs\interfaces\hbs_script.md`, `hbs_plan.md`, `hbs_text.md`, `hbs_schema.md`, `hbs_catalog.md`, `hbs_bench.md`, `hbs_cli.md`, `hbs_engine.md`; `packages\S1-C\plan.md` and `decisions.md`, `packages\S1-CG\decisions.md`, `packages\S1-11\fix.md` and `review.md`; `fixtures\README.md`.
- Output: what contracts 22 and 25 must fix, their wave packages, the manifest and policy changes, the follow-ups for the lead.
- Every point the design does not decide is marked **[OD-L-n]** and listed in section 10 with options and a recommendation. The rest of the text assumes the recommendation.
- References to other parts of the stage-2 plan (contracts 23, 24, 26, 27, 28, 29, 30 and the engine widening) are written as **[X-n]** and collected in section 11.2. They are requirements on those parts or questions to them, not decisions of this part.

## 0. Conventions of this part

The conventions C-1 to C-7 of `S1-C\plan.md` section 0 hold unchanged (skeleton rule, fixture rule, scenario ids, data embedding, plain data first, naming limits, one marker for the subset boundary). Stage 2 adds four, because stage 2 widens crates that are implemented and have merged consumers.

**W-1 Widening keeps main green.** The contract commit of a widened crate keeps every stage-1 behaviour and every stage-1 test of that crate and of its consumers: the full gate passes after the contract package merges. A widened function keeps its stage-1 results for stage-1 inputs. A new function is a stub (`NotInThisStage` through its error channel, C-1). A widened function whose new forms are not implemented yet keeps answering as in stage 1 (`not-supported-yet`), not with the stage stub: the stage-1 scenarios run through it.

**W-2 Shape changes are listed.** A new variant of a `#[non_exhaustive]` enum, a new type and a new function are additive. Every other change of a public type that a merged crate reads (a new field of a struct, a changed field type, a changed variant payload) is listed by name in the contract section, with the downstream files the contract unit adapts. The adaptation is mechanical (the new field in a pattern or a literal); it changes no behaviour and no downstream test expectation.

**W-3 Boundary handover.** In stage 1 the parser is the place that refuses later forms (`Unsupported` nodes, `ValueExpr::Unsupported`, `Err(not-supported-yet)` of `parse_condition`), and three consumers lean on it (`hbs_bench\src\decode_model.rs:147`, `hbs_catalog\src\forms.rs:211`, `hbs_plan\src\build.rs`, `observe.rs`, `value.rs`; `hbs_sim` tests build `ValueExpr::Unsupported` by hand). When wave 1 makes the parser type those forms, each consumer would silently accept them or lose its diagnostic. So each consumer's own stage-2 contract unit moves the boundary into the consumer before wave 1 starts: the consumer refuses, with its own `not-supported-yet`, every node kind, value form and condition form it does not implement yet, by matching on the value, and its tests build those inputs by hand (`ScriptBuilder`, `fixtures::condition`) instead of through `parse`. After that no consumer references `NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported` or `ScriptKind::NotSupportedYet`, and the `hbs_script` wave package removes them. This binds the units of contracts 23 (`hbs_bench`), 24 (`hbs_catalog`, `hbs_sim`) and 25 (`hbs_plan`) **[X-1]**, **[OD-L-2]**.

**W-4 Retired references.** A stage-1 reference that the widening makes untrue is not edited while code still passes against it. The contract unit writes the stage-2 reference beside it (`fixtures\s2\`, a new fixture function), the document names the stage-1 reference as retired and from which package on, the wave package's tests use the stage-2 one, and one cleanup package of the lead (contract change, section 11.1) deletes the retired files and functions before the stage end.

**Light process (ADR 0026, decision 3).** The contracts write by hand only the references that cross a crate border: the corpus files, their expected diagnostics, the script and plan fixtures of the stage scenarios, the plan text references. Cases that close inside one crate (one case per rule of a document section, one pass and one fail case per static check as test code) are written by the wave package from the contract document. Where this plan asks for a data file per check, it says so and says why.

## 1. The language slice of stage 2

### 1.1 Who decides what

Design 6.10 and CHK-1 name three layers of static checks: text only, registry, DUT profile and bench. Design 6.9 names three diagnostic layers: syntax, structure, binding. Stage 2 fixes the mapping.

| Question | Needs | Crate | Layer of the diagnostic |
|---|---|---|---|
| Is this line a form of HBT 1 (6.2, 6.3, 6.4)? | the line | `hbs_script` | `syntax` |
| Is this line allowed at this place (indentation, parent, section order, the "쓰는 곳" column of 6.6 as far as it names a place: window, test head, step, group)? | the file's text | `hbs_script` | `structure` **[OD-L-1]** |
| Does the name resolve, do arguments, types, units, dimensions, ranges fit; is the reading a level or an event where 6.6 asks for one | registry snapshot | `hbs_plan` | `binding` |
| Limits, roles, groups of the DUT role, features, `$dut` values, unguarded allowance, resources, windows against poll periods | registry and DUT profiles | `hbs_plan` | `binding` |
| Can this plan run on this target (simulation possible, images, wiring) | plan, registry, DUT profile, target description | `hbs_plan::preflight` | not a document diagnostic: a typed refusal list (contract 25) |

Rule kept from stage 1: every line stays in the document byte for byte; a line that cannot be typed gets exactly one diagnostic; a plan with an error or 풀리지 않음 diagnostic is refused at preflight; no layer drops a line or runs around it (AGENTS 2, FB-7).

### 1.2 The meaning table of design 6.6, row by row

The table of 6.6 is the norm ("표에 없는 조합은 오류다"). Each row gets its place rule (text only), its class rule (registry) and the diagnostic kinds. Kinds printed in design 6.9 keep their spelling; kinds of stage 1 keep theirs; the others are proposals and the contract authors fix the final spelling in their documents (stage-1 OD-27 rule).

| Row of 6.6 | Place rule, `hbs_script` (`structure`) | Class and binding rule, `hbs_plan` (`binding`) |
|---|---|---|
| `역할.동작 …` anywhere | allowed under file `setup`/`teardown`, `test`, test `setup`/`teardown`, `step`, `group`, `repeat`, `for` | verb resolves in the role's type or capability group, vendor form `역할.벤더.동작` resolves in the pack; arguments; limits; effect class against `allow_unguarded` |
| `call 이름 …` anywhere | same places | name resolves to a group (file, import, `dut.`, pack) or a code command; group arguments bound to `param` lines; role parameters bound to roles of the declared type; a group with `step` called inside a `step` is `step-in-step`; recursion is `group-recursion` |
| `wait D` anywhere | same places | D is a duration (literal, `$` reference) |
| `wait until C timeout D` anywhere, levels only | same places; `until` without `timeout` is `line-invalid` | the source of C is a level: an event is `wait-until-event` (error, design 6.5) |
| `expect C` outside a window, levels only | block position | an event source is `needs-window` (error, design 6.9); a source without comparison ("occurs") is `occurs-needs-event` when the source is a level |
| `let x = 읽기` outside a window, levels only | block position | an event source is `needs-window`; second assignment of a name in one scope is `let-duplicate` |
| `within …` under an action line or at block position | under `ROLE.VERB`, `call`, `start`, or block position; an empty `within` is `empty-window`; a block-position `within` whose previous sibling is an action, `call` or `start` line is the warning `window-not-attached` (design 6.9) with a quick fix | window shorter than the declared latency or the effective poll period: `window-too-short` (design 5) |
| `expect C` in a window | child of `within` | level compared by range or order without `for`: warning `needs-hold` (design 6.9) |
| `expect C for D` | child of `within` only; outside a window `for` is `hold-needs-window` | level source only: `for` on an event is `hold-on-event` |
| `always C`, `never C` | child of `within` only (`always-needs-window`, `never-needs-window`); `always … for` and `never … for` are `hold-not-allowed` (6.6: "`always … for`는 오류") | in a window without delay attached to an action: warning `window-from-send` (stage 1, extended to `never`); `never` after an unconfirmed stimulus: warning `stimulus-unconfirmed` (design 5, 6.7) **[X-6]** |
| `let x = 읽기` in a window | child of `within` | first value in the interval; type and unit of `x` from the source |
| `watch always C`, `watch never C` in the test head | child of `test`, before `setup`; elsewhere `child-not-allowed` | source resolves; a polled level records its poll period in the plan (6.7) |
| `start … as h`, `stop h`, `attach h` anywhere | same places as actions | `start` target is a start-form reading or stream of the type; `stop`/`attach` name a handle in scope: `stop-without-start`, `start-duplicate`, a handle left held at the end of its scope: `left-held` (design 5 "자원") |
| `repeat N`, `for each` in body, step, group | allowed under `test` (body), `step`, `group`, `repeat`, `for`; 6.6 names "본문, step, 그룹" only, so under `setup` or `teardown` it is `child-not-allowed`; an empty body is `empty-block` | count is a non-negative integer within `MAX_REPEAT`; nesting within `MAX_LOOP_DEPTH`; every `in` value has one type |
| empty `step` | `empty-block` (6.6: "빈 `step`은 오류") | |

Context decides the kind of result (6.6, last paragraph): body, `setup`, `teardown`. That is run-time behaviour and belongs to the engine widening; the plan carries the section of every node (it already does through `PlanTest::setup/body/teardown`).

### 1.3 Design 5 static checks, check by check

Every item of the list in design 5 gets one row: the kind, the severity, what it needs. ACC-2.4 asks for a passing and a failing fixture per check (CHK-2); section 4.6 says in which form.

| # | Design 5 item | Kind(s) | Severity | Needs |
|---|---|---|---|---|
| 1 | unresolved command | `unresolved` (verb, reading, vendor action, group, code command, type) | 풀리지 않음 | registry |
| 2 | unknown, duplicate, missing argument | `arg-unknown`, `arg-duplicate`, `arg-missing`, `primary-undeclared` (stage 1), for actions, `call`, `start`, reading arguments | error | registry |
| 3 | type, unit, dimension | `value-type`, `unit-missing`, `unit-unknown`, `dimension-mismatch` (stage 1); `path-needs-raw` (design 6.9, 6.3); `ref-unknown`, `ref-type` for `$name`; `order-on-word` (an ordered comparison or a range on an enumeration, text or bool field: stage-1 gap, S1-C decisions 12, S1-8 item 3) | error | registry |
| 4 | range | `range-exceeded`: a literal, `$dut` value or `for each` value outside the declared range of a parameter (`param … in lo .. hi`, a type's declared range) | error | registry |
| 5 | limit exceeded by a literal or `$dut` value | `limit-exceeded`, `limit-negative` with `LimitNote` (stage 1); checked for every `for each` value that reaches the argument; a value known only at run time (`let`) gets no static limit diagnostic and the guard decides | error | registry, DUT |
| 6 | action without bound limit | `limit-unbound` (stage 1) | error | registry, DUT |
| 7 | a line that energizes without a setting | `energize-unset` | warning (decided: S1-C OD-43 (a)) | registry |
| 8 | undeclared role, wrong role type, missing group or feature | `role-undeclared`, `role-type-mismatch`, `role-duplicate`, `role-unknown` (stage 1); `group-missing` widened **[OD-L-14]**; `feature-missing` **[OD-L-13]** | error | registry, DUT |
| 9 | `==` without tolerance on a value that is not integer, enumeration, bool, text | `eq-needs-tolerance` (stage 1); with `+-` it passes | error | registry |
| 10 | window shorter than the declared latency or the effective poll period | `window-too-short` | warning **[OD-L-15]**, formula **[OD-L-16]** | registry (latency: **[X-5]**) |
| 11 | resources: stop without start, double start, left on at the end | `stop-without-start`, `start-duplicate` (error); `left-held` (warning: the engine releases and records "엔진이 해제", 6.7) | as listed **[OD-L-15]** | registry |
| 12 | unguarded action without allowance; vendor action (hint) | `unguarded-not-allowed` (error; DUT `allow_unguarded`); `vendor-action` (hint) | error; hint **[OD-L-4]** | registry, DUT |
| 13 | absence verdict after an unconfirmed stimulus | `stimulus-unconfirmed` | warning | registry, DUT **[X-6]** |

Further binding kinds that the design asks for outside that list: `dut-value-missing` (6.9; a `$dut.<path>` absent in a profile of the `duts` list, with the profile named as data), `dut-profile-unknown` (a name in `duts` for which the caller supplied no profile), `import-missing`, `import-cycle`, `import-case` (6.8: the case of the path differs from the name on disk), `group-duplicate` (6.8, on the `import` line), `id-duplicate` (two tests with the same `id` in a file), `repeat-limit`, `expansion-limit`, `not-supported-yet` (code commands only, section 4.9).

## 2. Cross-crate vocabulary that this part changes

Contracts 22 and 25 widen contract 14 (`hbs_schema`) as S1-C OD-42 and `hbs_schema.md` 12 registered. The widening is one contract unit, done before the unit of contract 22 (section 9.1).

| Item (`hbs_schema`) | Change | Kind (W-2) | Owner |
|---|---|---|---|
| `ValueType` | new variants `Bytes`, `Address`, `Path`, `Image`, `Role(TypeName)` | additive (`#[non_exhaustive]`) | 22 |
| `Value` | new variants `Bytes(Vec<u8>)`, `Address(u64)` **[OD-L-22]**, `Path(String)`, `Role(Name)`; an image value is a `Path` (the argument type says it is an image) | additive | 22 |
| tolerance | `pub struct Tolerance { pub center: Quantity, pub tolerance: Quantity }` and `Tolerance::bounds(&self) -> Result<(Quantity, Quantity), QuantityError>`: a tolerance of the centre's dimension is absolute, a tolerance of dimension `Ratio` (`%`, `ppm`) is a ratio of the centre (design 6.3); the bounds are exact decimals in the centre's unit, both ends included; a result that is not exact within `Decimal::MAX_SCALE` is `Number(Inexact)`, never rounded | new type and function (stub until the `hbs_schema` wave package) | 22 |
| `ScopeSeg` | new variants `Step(u32)`, `Call(u32)`, `Iter(u32)` with text forms `step:<k>`, `call:<line>`, `iter:<i>` **[OD-L-11]** | additive (`#[non_exhaustive]`); `as_text` and `parse` are plain data and real at contract time, with tests | 25 |
| `Severity` | new variant `Hint`, text `hint` **[OD-L-4]** | not additive: `Severity` is not `#[non_exhaustive]`. The unit adapts the exhaustive matches (`hbs_cli` diagnostic line, `hbs_plan::into_runnable`) | 25 |
| `DiagnosticData` | new variant for the profile a diagnostic was found in (a name and, for limits, the note): `Profile { profile: Name, limit: Option<LimitNote> }` or the like | additive (`#[non_exhaustive]`) | 25 |
| `LimitNote::from` | one more spelling beside `arg:<name>` and `역할.읽기.필드`: none. A `$dut` value that reaches an argument is reported with `from = "arg:<name>"`; the range of the diagnostic is the `$dut.…` token, which names the source | no change | 25 |

- The units of the unit table (temperature, data: `degC K bit byte kB MB bps kbps Mbps`) are contract 24's widening of 14 (`hbs_schema.md` 12). The corpus of contract 22 uses only units of the stage-1 table plus those, so the corpus files that use them are typed by the parser regardless (lexing has no unit table) **[X-7]**.
- New record spellings (`ScopeSeg` texts, values of the new types in record lines) are wire-visible. The part that owns contract 29 and the record lines takes them into `hbs_wire` and the references **[X-3]**.

## 3. Contract 22: full grammar, meaning table (text part), corpus, structure edits, `format` (`hbs_script`)

- **Crate:** `hbs_script` (pure, tier 3). **Deps:** `hbs_text`, `hbs_schema`. No grant. Dev: `proptest`. No manifest change.
- **Widens:** contract 15 (`hbs_script.md` is rewritten as the document of 15 and 22; the stage-1 sections stay true for the subset) and contract 14 (section 2).
- **Covers:** every line form of design 6.4 typed; the lexical rules of 6.2 and 6.3 complete; the place rules of 6.6 (section 1.2, left column); comment and blank-line ownership, structure edits and `reparented` (6.10); quick fixes of 6.2, 6.3, 6.5, 6.9; `format` (6.3 "표준 표기", HBT-12); the corpus: S1 to S3, the example of design 14, the error corpus of 6.9 with every kind this crate emits.
- **Does not cover:** anything that asks what a verb, reading, type, unit or profile declares (contract 25); the `hbs fmt` command line (section 5); completion, outline and the diagnostics view (contract 28 reads `Script`; this contract adds no surface for them beyond the tree and `Keyword::as_str`).

### 3.1 Public surface (sketch)

`S` marks a stub at contract time, `R` a real body with a test in the contract unit, `W` a widened function under W-1.

```rust
pub fn parse(document: &TextDocument) -> Script;                                          // W
pub fn parse_condition(text: &str) -> Result<Condition, Diagnostic>;                      // W

// structure, widened
pub struct Script { pub nodes: Vec<Node>, pub diagnostics: Vec<Diagnostic>, pub indent_unit: Option<usize> }   // unchanged
pub struct Node { pub line: LineId, pub range: ByteRange, pub kind: NodeKind, pub children: Vec<Node> }       // unchanged
#[non_exhaustive] pub enum NodeKind {
    // stage 1, unchanged: Version, Uses, Test, About, Setup, Teardown, Action, Within, Wait, Broken, Uninterpreted
    // stage 1, payload changed (W-2): Expect(Judge), Always(Judge)        was Expect(Condition), Always(Condition)
    // stage 1, kept until S2-L1 removes it: Unsupported(UnsupportedKind)
    Import(Spanned<String>),                       // the raw path text of '…'
    Group(Spanned<Name>), Param(Param),
    Id(Spanned<Name>), Tags(Vec<Spanned<Name>>), Duts(Vec<Spanned<Name>>), Needs(Vec<Spanned<Name>>),
    OnFail(Spanned<OnFail>), Watch { mode: Spanned<WatchMode>, condition: Condition },
    Step(Option<Spanned<String>>),                 // title to the end of the line; `#` is a character (6.2)
    Never(Judge), WaitUntil { condition: Condition, timeout: Spanned<ValueExpr> },
    Let { name: Spanned<Name>, source: Operand },
    Call(Call), Start(Start), Stop(Spanned<Name>), Attach(Spanned<Name>),
    Repeat(Spanned<ValueExpr>), ForEach { variable: Spanned<Name>, values: Vec<Spanned<ValueExpr>> },
    In(Vec<Spanned<ValueExpr>>),                   // an `in` line under `for each`
    ArgumentLine(Argument),                        // `NAME=value` under an action, `call` or `start` line
}
pub struct Judge { pub condition: Condition, pub hold: Option<Spanned<ValueExpr>> }      // `for D`
pub struct Uses { pub type_name: Spanned<TypeName>, pub role: Spanned<Name>, pub needs: Vec<Spanned<Name>> }   // W-2: type_name was Spanned<Name>
pub struct Action { pub role: Spanned<Name>, pub vendor: Option<Spanned<Name>>, pub verb: Spanned<Name>,
    pub primary: Option<Spanned<ValueExpr>>, pub args: Vec<Argument> }                    // W-2: `vendor` is new
pub struct Call { pub name: Spanned<TypeName>, pub primary: Option<Spanned<ValueExpr>>, pub args: Vec<Argument> }   // QNAME: `power_up`, `dut.x`, `acme.x`
pub struct Start { pub role: Spanned<Name>, pub member: Spanned<Name>, pub args: Vec<Argument>, pub handle: Spanned<Name> }
pub struct Param { pub name: Spanned<Name>, pub type_word: Spanned<ParamType>, pub range: Option<(Spanned<ValueExpr>, Spanned<ValueExpr>)>,
    pub default: Option<Spanned<ValueExpr>> }
#[non_exhaustive] pub enum ParamType { Word(Name), Enumeration(Vec<Name>), TypeName(TypeName) }   // as written; which word is a dimension is the plan's question
pub enum OnFail { Stop, Continue }   pub enum WatchMode { Always, Never }                // + Copy

// values, widened (ValueExpr is #[non_exhaustive])
//   stage 1: Number(Decimal), Quantity { number, unit }, Word(Name); kept until S2-L1 removes it: Unsupported
//   new: Integer { value: i128, radix: Radix }      0x…, 0b…, and decimal with `_` (the token text keeps the spelling)
//        Text(String)                               "…" with escapes decoded; '…' raw with '' decoded
//        Raw(String)                                '…' (kept apart from Text: a path must be written raw, 6.3)
//        Bytes(Vec<u8>)                             hex"DE AD BE EF"
//        Reference(Reference)                       $name[.field], $dut.<path>
//        Toleranced { center: Box<ValueExpr>, tolerance: Box<Spanned<ValueExpr>> }      v +- tol
pub enum Reference { Name { name: Name, field: Option<Name> }, Dut { path: Vec<Name> } }

// conditions, widened (Operand and ConditionTest are #[non_exhaustive])
//   Operand: Reading gains `args: Vec<Argument>` (W-2); new Call(Call), Reference(Reference); Bare stays
//   ConditionTest: new Occurs, Contains(Spanned<ValueExpr>), Matches(Spanned<ValueExpr>); Compare and InRange stay

// spellings (deferred from stage 1, S1-C decisions 7 item 33: "no spelling functions in stage 1")
impl Keyword { pub fn as_str(&self) -> &'static str; }        // R
impl CompareOp { pub fn as_str(&self) -> &'static str; }      // R

// ownership of comments and blank lines (6.10)
pub struct Block { pub first: LineId, pub last: LineId }       // the lines that move with a node: attached comment lines above, the node, its subtree
pub fn block_of(document: &TextDocument, script: &Script, node: LineId) -> Result<Block, EditRefusal>;   // S

// structure edits (6.10); every function returns patches for `hbs_text::TextBuffer::apply` and applies nothing
#[non_exhaustive] pub enum EditOp {
    ReplaceToken { range: ByteRange, text: String },
    AddArgument { line: LineId, name: Name, value: String },          // ` name=value` before the trailing comment
    InsertChild { parent: LineId, at: ChildPlace, text: String },     // one line, without indentation and line ending
    InsertUses { type_name: TypeName, role: Name },
    RemoveBlock { node: LineId },
    MoveBlock { node: LineId, parent: Option<LineId>, before: Option<LineId> },
}
pub enum ChildPlace { First, Last, Before(LineId), After(LineId) }
pub struct EditPlan { pub patches: Vec<Patch>, pub reparented: Vec<LineId>, pub reindented: Vec<LineId> }   // ids of the snapshot given
pub enum EditRefusal { UnknownLine, NotANode, PlaceNotAllowed, BrokenContext, NotOneLine, NotInThisStage }
pub fn edit(document: &TextDocument, script: &Script, op: &EditOp) -> Result<EditPlan, EditRefusal>;   // S

// quick fixes (6.2, 6.3, 6.5, 6.9)  [OD-L-5]
pub enum FixRefusal { NoFix, NotOfThisDocument, NotInThisStage }
pub fn quick_fix(document: &TextDocument, script: &Script, diagnostic: &Diagnostic) -> Result<Vec<Patch>, FixRefusal>;   // S

// format (6.3, HBT-12)  [OD-L-7]
pub enum FormatRefusal { HasErrors, NotInThisStage }
pub fn format(document: &TextDocument, script: &Script) -> Result<Vec<Patch>, FormatRefusal>;         // S

// kinds: ScriptKind gains the kinds of 3.3 (the enum is not #[non_exhaustive]: W-2, adapt `hbs_script\tests\kind`)
```

Shape changes under W-2 and who adapts: `NodeKind::Expect`/`Always` payload and `Uses::type_name` (read by `hbs_plan` only: the unit of contract 25 adapts `build.rs`, `roles.rs`, `observe.rs` in the same branch, behaviour unchanged); `Action::vendor` (struct literals in `hbs_script\src\fixtures\builder.rs` and `hbs_plan` tests); `Operand::Reading { args }` (patterns and literals in `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan`: the unit of contract 22 lists each file it touches; an operand with a non-empty `args` is refused by those consumers under W-3). If the lead prefers no cross-crate edit in this unit, the alternative is a separate variant for a reading with arguments; the author states which and why.

### 3.2 Behaviour the description document must state

The document keeps the structure of `hbs_script.md` (lines, structure, forms, condition grammar, diagnostics, guarantees, "lossless", what callers must not assume, fixtures, "decided beyond the design"). It must state, as rules a reader can check against the corpus:

1. **Lexing (6.2, 6.3), complete.** Tokens split on U+0020 only; quoted sections; where `=` splits a token (action, `call`, `start`, argument, `let`, `param` lines and the arguments of a source) and that `==`, `!=`, `<=`, `>=` are never split; comment start; title lines are `test`, `about` and `step` (S1-C `hbs_script.md` 11: "`step` 줄의 제목"). Numbers: decimal with sign, `0x`, `0b`, `_` between digits, leading zero refused, no unit on a `0x` or `0b` number (`unit-on-radix`). Text escapes `\" \\ \n \r \t \xNN` with NN at most 7F, every other escape is `escape-invalid`; raw text with `''`; `hex"…"` with an even number of hex digits and single spaces allowed between bytes. References `$name`, `$name.field`, `$dut.<path>`. `+-` with spaces on both sides. Non-ASCII unit characters `µ`, `Ω`, `℃` (and the code points the author lists) are `unit-not-ascii` with a fix (6.3).
2. **Keywords by context (6.2).** The 29 head keywords and the 12 in-line words `until timeout each in as for full needs fail contains matches then`; a word is a keyword only at its place (`probe.wait_halt timeout=5s` is an argument name). `then` at the place design 6.5 reserves is `then-reserved` (error): the line stays, nothing is assumed.
3. **Forms (6.4), one row per production** of `file`, `group`, `param`, `test`, `body`, `step`, `items`, `item`, `action`, `args`, `window`, `cond`, `source`, `values`: the typed node and its ranges. Argument lines and `in` lines as children (6.8). The enumeration type word `(a|b)` is one token.
4. **Places.** The table "which parent accepts which line" for every node kind (stage-1 4.4 widened), with the head lines of `test` before `setup`, `param` and `about` before the group body, `in` lines before the body of `for each`, argument lines before windows under an action (6.4: `{ NAME "=" value } { window }`), `step` not inside `step`, `uses` and `import` before file `setup`, file `setup` and `teardown` before the first `group` or `test` (6.4, `file`). Violations of order are `section-order` and the line keeps its type (stage-1 rule 11); violations of parentage are `child-not-allowed`.
5. **Text part of the meaning table** (section 1.2, left column), each rule with its kind, layer `structure`, range and whether the line keeps its type. All of them keep the type: the plan must still see what the line tried to do. Severity `warning` appears in this crate for the first time (`window-not-attached`).
6. **Condition grammar, complete (6.4):** `cond = source [ OP value | "in" range | "contains" text | "matches" text ]`, `source = ROLE "." READING [ "." FIELD ] { NAME "=" value } | "call" QNAME args | "$" NAME [ "." FIELD ]`. The three contexts of stage 1 stay (`.hbt`, simulation model `when`, type file `when` and `safe.confirm`); which forms a context accepts is that context's diagnostic (W-3). `parse_condition` never reads `for D`: holding belongs to the line.
7. **Diagnostics:** the table of kinds with layer, severity, range, "keeps its type" (3.3). One diagnostic per broken line, none for the lines under it (stage-1 rule), at most one of each named class on a typed line. `not-supported-yet` is gone from this crate.
8. **Ownership (6.10).** A comment line directly above a node without a blank line between, at the node's indentation, belongs to that node; a trailing comment belongs to its line; blank lines belong to no node and stay where they are; a comment line above a blank line belongs to no node. `block_of` returns exactly these lines.
9. **Edits (6.10).** For each `EditOp`: which bytes the patches touch and that no other byte changes (edit locality, HBT-9); `AddArgument` inserts ` name=value` after the last code token and before the space run that precedes a trailing comment; `InsertChild` writes one line with the parent's indentation plus one unit (the file's unit, 2 when the file has none) and the line ending of the neighbouring line; `InsertUses` puts the line after the last `uses` or `import` line, or at the top after `hbt` and leading comment lines; `MoveBlock` moves the `block_of` lines and re-indents them, reports every moved line in `reindented` when only its leading spaces changed and in `reparented` every line whose owning node changed because of the move (a comment that was attached to the moved node's old neighbour, for example). An edit whose place the grammar does not allow is refused (`PlaceNotAllowed`); an edit that touches a `Broken` or `Uninterpreted` line or its head is refused (`BrokenContext`). The functions return patches against the given snapshot; they apply nothing.
10. **Quick fixes.** The list of kinds that have a fix and the exact bytes of each: `tab-in-indent` (every line-head tab of the file in one patch set: the "일괄 수정" of 6.2; a tab becomes one indentation unit), `tab-in-line` (the tab becomes one space), `space-not-ascii`, `quote-not-ascii`, `unit-not-ascii` (`µ` to `u`, `Ω` to `ohm`, `℃` to `degC`), `window-not-attached` (the `within` block is indented one unit: 6.5, 6.9). Every other kind answers `NoFix`.
11. **`format` (6.3).** The standard form: indentation of two spaces per level; one space between code tokens; an argument value written joined (`voltage=12V`, no spaces around `=`, the unit attached); every other quantity written with one space (`within 3 s`, `in 0.1 A .. 0.5 A`); nothing else. Not touched: titles, comments and the space run before a trailing comment, blank lines, quoted text, number spellings (`0x`, `_`, sign, trailing zeros), BOM, line endings, the final line ending. A script with an error diagnostic of layer `syntax` or `structure` is refused whole (`HasErrors`) **[OD-L-7]**. Guarantees: `format` of its own result gives no patch; the formatted document parses to a script with the same node kinds and values in the same order and no new diagnostic; a document already in standard form gives no patch.
12. **Bounds.** Whether the nesting depth of nodes is bounded, by which constant and with which kind (`depth-limit`): the tree types derive `Clone`, `PartialEq` and `Drop` recursively, and ER-5 forbids a panic or stack overflow on external input. Design 11 says "임의 깊이"; the author decides and writes the reason into the constant's comment (ST-3, RS-5) **[OD-L-22]**.
13. **The four readings of S1-4** that `hbs_script.md` 13 promised to align "계약 22를 쓸 때" (a line of unknown depth is the child of the deepest open line; a line whose parent is unsupported; an unclosed quote runs to the end of the content; broken lines count as node lines for the `hbt` rule) are written into sections 3 to 5 in the wording of the code.

### 3.3 Diagnostic kinds of this crate after contract 22

Stage-1 kinds that stay: `version-unknown`, `title-duplicate`, `section-order`, `unknown-keyword`, `number-invalid`, `line-invalid`, `tab-in-indent`, `tab-in-line`, `space-not-ascii`, `quote-not-ascii`, `conflict-marker`, `indent-not-multiple`, `indent-jump`, `orphan-indent`, `child-not-allowed`. Removed by S2-L1: `not-supported-yet`.

Moved here from `hbs_plan` (layer changes from `binding` to `structure`) **[OD-L-1]**: `always-needs-window`, `empty-window`.

New (proposed spellings): `unit-not-ascii`, `unit-on-radix`, `escape-invalid`, `then-reserved`, `window-not-attached` (warning; design 6.9), `never-needs-window`, `hold-needs-window`, `hold-not-allowed`, `empty-block`, `step-in-step`, `id-duplicate`, `depth-limit` (if 3.2 item 12 decides a bound). The fourteen stage-1 names that design 6.9 does not list (S1-C report request 34, decisions 7 item 34) and these are merged into the error corpus here; the lead aligns the printed list of design 6.9 (section 11.1).

Messages: `Diagnostic::message` stays outside equality. The document holds one Korean sentence pattern per kind; for the ten lines of design 6.9 the exact text is a reference **[OD-L-8]**.

### 3.4 What callers must not assume

- A typed node is executable, or its names exist (stage 1, unchanged). `ParamType::Word("voltage")` is a word as written; `ValueExpr::Word` may be an enumeration word, a role, a handle or `true`.
- `ValueExpr::Raw` is a path; `ValueExpr::Text` is not a path. Which it must be is the parameter's declared type (`path-needs-raw` is the plan's).
- `Reference::Dut` exists in any profile. The path is names as written.
- A line with a `structure` diagnostic has no type. It keeps its type (3.2 item 5); only `Broken` lines have none.
- `format`, `edit`, `quick_fix` change the document. They return patches for one snapshot; ranges and `LineId`s are of that snapshot (`hbs_text.md`). A moved line keeps its `LineId`: not promised; whether a move can keep ids is decided with contract 28 as a widening of contract 13 (S1-C decisions 6, item 4) **[X-8]**.
- `format` makes a file valid, or fixes what a quick fix fixes. It refuses a file with errors.
- The cost of `parse`. The contract does not fix it; the wave package measures a 10 000-line document (ACC-2.1) and reports the number.
- `Diagnostic::message` text, `Debug` output.

### 3.5 Fixtures and reference files (hand-made; owner contract 22)

Folder `fixtures\s2\`; `fixtures\README.md` gets the rows (section 6). All files LF without BOM unless the row says otherwise.

| Files | Content | Compared how |
|---|---|---|
| `fixtures\s2\project\tests\s1_boot.hbt`, `s2_flash.hbt`, `s3_cycle.hbt` | the texts of design 6.11 S1, S2, S3, byte for byte as printed (Korean comments included), final line ending added | a contract-unit test embeds `docs\design\06-script-format.md` with `include_str!` and asserts that each scenario text occurs in it verbatim (TS-4: "기대값 옆에 설계의 절"); `parse` equals `script_<id>()` |
| `fixtures\s2\project\tests\boot.hbt`, `fixtures\s2\project\commands\power.hbt` | the test and the user command of design 14, byte for byte | same check against `docs\design\14-example.md`; `parse` equals `script_<id>()` |
| `fixtures\s2\digests\tests.txt` | `hbs-digests 1`, one line per file above | `hbs_files::digest` equals the listed value (computed with `Get-FileHash`, command in the unit's report) |
| `fixtures\s2\script\lossless\full_bom_crlf.hbt` | the S3 text with BOM and CRLF on every line; `args_and_in_lines.hbt` (the two examples of 6.8 with argument lines and `in` lines, mixed endings) | byte property test (TS-8); coverage and range properties; `format` and each `EditOp` keep BOM and line endings |
| `fixtures\s2\script\diag\<case>.hbt`, `<case>.diag` | format `hbs-diag 1` of stage 1 (`<line>:<column> <severity> <layer> <kind> <start>..<end>`); one case per kind of 3.3 with at least one line that has the diagnostic and one neighbouring line that does not; the stage-1 cases re-authored for the full grammar (`section_order`, `child_not_allowed`, `unknown_keyword`, `line_invalid`, `number_forms`, `broken_head`, …); `forms_all` (every production of 6.4 once, no diagnostic); `keywords_as_names` (every in-line keyword used as an argument or role name where 6.2 allows it, no diagnostic) | the diagnostics of `parse` written in the `.diag` form equal the file byte for byte; a unit test compares every `.diag` with a hand-written table (line, kind, text the range covers) as in stage 1 |
| `fixtures\s2\errors\boot.hbt`, `cycle.hbt`, `boot.diag`, `cycle.diag`, `boot.messages` | the error corpus of design 6.9: one file per file name of the listing, each producing the listed diagnostics, script and binding layers together (`unit-missing`, `window-not-attached`, `needs-hold`, `needs-window`, `orphan-indent`, `path-needs-raw`, `unit-unknown`, `tab-in-line`, `dut-value-missing`, `unresolved`). Owner of the `.hbt` and of the `syntax`/`structure` lines: contract 22. Owner of the `binding` lines and of `boot.messages`: contract 25 (it needs the registry and profile fixtures of **[X-2]**) | `hbs_script` compares the lines whose layer is `syntax` or `structure`; `hbs_plan` compares all lines. Positions **[OD-L-9]** |
| `fixtures\s2\script\fix\<case>.hbt`, `<case>.fixed.hbt` | one pair per quick fix of 3.2 item 10 (the tab cases hold literal tabs; `tab_in_indent` holds three tabbed lines for the batch fix) | applying the patches of `quick_fix` to the first gives the second byte for byte |
| `fixtures\s2\script\fmt\<case>.hbt`, `<case>.fmt.hbt` | `spacing` (several spaces between tokens, spaced `=`, spaced and joined units in both positions), `indent4` (a file indented by four), `comments` (aligned trailing comments stay aligned to their own space run), `standard` (already standard: the two files are equal), `refused` (a file with one broken line; no `.fmt.hbt`) | applying `format` patches gives the second file; `refused` gives `HasErrors` and the bytes stay |

Rust fixtures (`hbs_script::fixtures`, extended; hand-made, no parser call):

- `TEXT_<ID>`, `document_<id>()`, `script_<id>()`, `digest_<id>()` for `s1_boot`, `s2_flash`, `s3_cycle`, `boot`, `power`.
- `ScriptBuilder` gains one method per new node kind and `Written` constructors for the new value forms (`integer`, `text`, `raw`, `bytes`, `reference`, `dut`, `toleranced`); `condition(…)` gains the new operand and test forms. Consumers need them at contract time for W-3.
- `S2_DIAG_CASES`, `s2_diag_case(name)`; `FIX_CASES`, `FMT_CASES` (name, text, expected text).
- Retired under W-4, from S2-L1 on: `fixtures\s1\script\diag\*` and `DIAG_CASES` (their `not-supported-yet` lines and the lines that depended on the subset's parent table). The stage-1 scenario files, their digests, `script_<id>()` and the five lossless byte cases stay valid and stay.

### 3.6 Tests of the contract unit

Skeleton compiles; the stage-1 tests of `hbs_script` and of its consumers pass unchanged (W-1); `Keyword::as_str` and `CompareOp::as_str` against a hand-written list; every data file's stated byte properties; the design-text check of 3.5; every `.diag` against its hand table and against `TextDocument::position`; every `script_<id>()` covers every node line of its document (the builder's `finish` check); the new builder methods on one line each; `NotInThisStage` appears only in `EditRefusal`, `FixRefusal`, `FormatRefusal` and the `Tolerance` stub of `hbs_schema`.

### 3.7 What the wave package closes (S2-L1, ACC-2.1 without the command line)

1. `parse(document_<id>()) == script_<id>()` for the five corpus files; S1 to S3 and the design-14 files give no diagnostic.
2. Every case of `S2_DIAG_CASES` gives its `.diag` byte for byte; the script-layer lines of `fixtures\s2\errors\*.diag` likewise.
3. Property (ACC-2.1 "생성한 유효 트리가 진단 없이 다시 해석된다"): a generator of valid trees over every production of 6.4, written to text by a printer in the test code that shares no code with the parser, parses with no diagnostic and to the generated tree.
4. Properties on arbitrary UTF-8 documents: coverage, exact ranges, no panic, the diagnostic counts per line (stage-1 properties, kept); no node of kind `Unsupported` and no diagnostic `not-supported-yet` for any document; then the package removes `NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`, `ScriptKind::NotSupportedYet` (the downstream crates in its `crate` entries compile without them, W-3).
5. Every `FIX_CASES` and `FMT_CASES` pair; `format` idempotence and "same script" as properties over generated valid trees printed with random spacing; a document with BOM and CRLF keeps both.
6. Every `EditOp`: the bytes outside the patched ranges are unchanged (edit locality); `AddArgument` on a line with a trailing comment; `MoveBlock` of a `step` into and out of a `for each` reports `reindented` for the moved lines and `reparented` for an attached comment that stays behind; refusals for a place the grammar forbids and for a broken context. After applying an `EditPlan`, parsing gives no new diagnostic.
7. A 10 000-line document, built in the test by repeating the S3 test block with numbered titles, parses with no diagnostic and the expected node count. Pure crates cannot read a clock (layer policy), so the time is measured by the `hbs fmt --check` process test of S2-L2 under the bounded supervisor and written into its report; no test asserts a duration (TS-13, TS-14).
8. `NotInThisStage` is gone from the crate.

## 4. Contract 25: full plan IR, static checks, preflight (`hbs_plan`)

- **Crate:** `hbs_plan` (pure, tier 4). **Deps:** `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`. No grant, no manifest change. Dev: `proptest`.
- **Widens:** contract 43 (`hbs_plan.md` rewritten as the document of 43 and 25) and contract 14 (section 2).
- **Needs merged first:** contract 22 (types and builder), contract 23 (full DUT profile: `extends`, `features`, `var`, `image`, `[limit.*]`, `allow_unguarded`, role `needs`, `safe`, `switches`, `flash_regions`; the bench model), contract 24 (all type files: events, capability groups, primary and default parameters, declared ranges, latency and timing class, holds and releases, start-form readings, vendor verbs), contract 26 (registry snapshot with group and code command definitions, generation id) **[X-2]**.
- **Covers:** binding of every node kind of contract 22; group expansion with its map; the IR for steps, calls, repeats, `for each`, `let`, `watch`, resources, file scope, several windows, delayed and `full` windows, block-position windows, events; the class rules of 6.6 (section 1.2, right column); every static check of design 5 (section 1.3); the `duts` rule of 6.7 (CHK-6); preflight (design 7, CHK-3); the plan text form (CHK-5).
- **Does not cover:** running any of it (engine widening **[X-4]**); resolving an `import` path on disk and reading files (IO, contract 23 **[X-9]**); image hashing and segment reading (`hbs_files`); edit impact **[OD-L-19]**.

### 4.1 Public surface (sketch)

```rust
// input: one test file with the closure of its imports and the DUT procedure files   [OD-L-10]
pub struct SourceFile<'a> { pub document: &'a TextDocument, pub script: &'a Script, pub digest: &'a Digest,
    pub imports: Vec<(LineId, ImportTarget)> }                    // one entry per `import` line of this file
pub enum ImportTarget { File(usize), Missing, CaseMismatch { on_disk: String }, NotText }   // index into PlanInput::files
pub struct DutInput<'a> { pub profile: &'a DutProfile, pub procedures: Option<usize> }       // index of its procedure file, when it has one
pub struct PlanInput<'a> { pub files: &'a [SourceFile<'a>],     // files[0] is the test file
    pub registry: &'a Registry,
    pub dut: DutInput<'a>,                                       // the profile of this run
    pub listed: &'a [DutInput<'a>] }                             // every other profile a `duts` line of files[0] names and the caller could load
pub fn build(input: &PlanInput<'_>) -> Plan;                     // W (W-2: PlanInput changes shape; `hbs_cli` and `hbs_engine` tests adapt)

pub struct Plan { /* private */ }
impl Plan {
    pub fn roles(&self) -> &[PlanRole];
    pub fn files(&self) -> &[Digest];                            // the digests of PlanInput::files, same order
    pub fn file_setup(&self) -> &[PlanNode];   pub fn file_teardown(&self) -> &[PlanNode];
    pub fn tests(&self) -> &[PlanTest];
    pub fn slots(&self) -> &[PlanSlot];                          // `let` names, loop variables, handles
    pub fn diagnostics(&self) -> &[Diagnostic];                  // of files[0] only   (4.2 item 9)
    pub fn foreign_diagnostics(&self) -> &[(usize, Diagnostic)]; // of imported and procedure files, by file index
    pub fn into_runnable(self) -> Result<RunnablePlan, Plan>;    // W: unchanged rule
}
pub fn render(plan: &Plan) -> String;                            // R: the plan text form `hbs-plan 1`  [OD-L-17]

pub struct SourceMap { pub file: u32, pub line: LineId, pub range: ByteRange }       // W-2: `file` is new
pub struct PlanTest { /* stage 1: step, source, title, setup, body, teardown */
    pub id: Option<Name>, pub tags: Vec<Name>, pub duts: Vec<Name>, pub needs: Vec<Name>,
    pub on_fail: OnFail, pub watches: Vec<Observer>, pub skip: Option<SkipReason> }  // W-2: new fields
#[non_exhaustive] pub enum PlanNodeKind {
    Invoke(Invoke), Wait { duration: PlanValue }, Check(Observation),                 // W-2: Wait's payload
    Step(PlanStep),                       // title, nodes
    Call(PlanCall),                       // call site, bound arguments, expanded nodes, windows attached to the call
    WaitUntil { observation: Observation, timeout: PlanValue },
    Let { slot: SlotId, observation: Observation },
    Window(PlanWindow),                   // block position
    Start(PlanStart), Stop { slot: SlotId }, Attach { slot: SlotId },
    Repeat { count: PlanValue, nodes: Vec<PlanNode> },
    ForEach { slot: SlotId, values: Vec<PlanValue>, nodes: Vec<PlanNode> },
}
pub struct Invoke { pub role: Name, pub vendor: Option<Name>, pub verb: Name, pub args: Vec<(Name, PlanValue)>,
    pub below_min: Vec<LimitNote>, pub windows: Vec<PlanWindow> }                    // W-2: `window: Option<_>` becomes `windows`
pub struct PlanWindow { pub step: StepRef, pub source: SourceMap, pub anchor: WindowAnchor,
    pub delay: Option<PlanValue>, pub length: PlanValue, pub full: bool, pub entries: Vec<WindowEntry> }
pub enum WindowAnchor { Action, Call, Block }                    // the three rows of the table in design 6.5
pub enum WindowEntry { Observer(Observer), Let { step: StepRef, source: SourceMap, slot: SlotId, observation: Observation } }
pub enum ObserveMode { Expect, Always, Never }                   // W-2: not #[non_exhaustive] today
pub struct Observer { /* stage 1 */ pub hold: Option<PlanValue> }                    // `for D`
pub struct Observation { pub source: ObservedSource, pub test: PlanTestExpr }        // W-2
pub enum ObservedSource {
    Reading { role: Name, reading: Name, field: Name, args: Vec<(Name, PlanValue)>, class: ReadingClass,
              poll_period: Option<Nanos>, effective_period: Option<Nanos> },         // [OD-L-16]
    Slot(SlotId),                                                                    // `$name` on the left
    Command { /* the code command call; bound, not runnable in stage 2: 4.9 */ },
}
#[non_exhaustive] pub enum PlanTestExpr { Compare { op, value: PlanValue }, InRange { low, high }, Near(PlanTolerance),
    Contains(PlanValue), Matches(PlanValue), Occurs }
#[non_exhaustive] pub enum PlanValue {
    Literal(Value),                               // as written
    Dut { path: String, value: Value },           // `$dut.<path>`, read from the profile of this run at build time
    Slot(SlotId),                                 // a `let` name or a loop variable: known at run time
}
pub struct PlanSlot { pub id: SlotId, pub name: Name, pub kind: SlotKind, pub value_type: Option<ValueType>, pub declared: SourceMap }
pub enum SlotKind { Let, LoopVariable, Handle }

// preflight (design 7)
#[non_exhaustive] pub enum PreflightTarget<'a> { Simulated { model: Option<&'a SimModel> }, Bench(&'a Bench) }   // Bench: [OD-L-18]
pub struct PreflightInput<'a> { pub target: PreflightTarget<'a>, pub registry: &'a Registry, pub dut: &'a DutProfile,
    pub images: &'a [ImageFact], pub selection: &'a Selection }
pub struct ImageFact { pub name: Name, pub state: ImageState }   // computed by the IO layer, opaque here: Present { digest }, Missing, Unreadable
pub struct Selection { pub tests: Vec<String>, pub tags: Vec<Name> }                 // `--test`, `--tag`; empty means all
pub struct Preflight { pub refusals: Vec<Refusal>, pub notes: Vec<Refusal>, pub selected: Vec<usize> }
pub struct Refusal { pub kind: PreflightKind, pub source: Option<SourceMap>, pub subject: String }
pub enum PreflightKind { PlanHasErrors, CannotSimulate, DutModelMissing, ImageMissing, ImageDigestMismatch,
    RoleNotWired, DriverTypeMismatch, GroupNotOffered, NothingSelected, NotSupportedYet, NotInThisStage }
pub fn preflight(plan: &RunnablePlan, input: &PreflightInput<'_>) -> Preflight;      // S
```

Shape changes under W-2 and who adapts at contract time, behaviour unchanged: `PlanInput` (the call in `hbs_cli` and the scenario tests of `hbs_plan`, `hbs_engine`), `Invoke::windows`, `Observation`, `PlanTest` fields, `Wait`'s payload, `SourceMap::file` (the readers in `crates\hbs_engine\src`, chiefly `fit.rs`, `run` and `judge`; the fixtures `crates\hbs_plan\src\fixtures`). The engine keeps refusing, as today (`fit.rs:99`), every plan that holds a node kind, a second window, a delay, `full`, a `PlanValue` other than `Literal`, a mode `Never` or a `hold`: such a plan "does not fit" until the engine wave. Which role name `ContextMismatch` carries then is the stage-1 review item S1-11 F5, deferred to contract 25: the plan side gives the engine nothing to name, so the error needs a variant without a role; that variant belongs to the engine's contract **[X-4]**. If the lead prefers that the engine's own contract unit does these adaptations, the two units share one row of the work cut (section 9.1).

### 4.2 Behaviour the description document must state

1. **Files and names (6.8).** `import` brings the groups of the named file into the importing file's name space, not its tests and not its imports' groups; a group is expanded in the name space of the file that defines it. A cycle of imports is `import-cycle` on each `import` line of the cycle; two visible groups of one name are `group-duplicate` on the `import` line; `ImportTarget::Missing`, `CaseMismatch`, `NotText` are `import-missing`, `import-case`, `import-missing` with their own data. `call dut.<name>` resolves in the procedure file of the profile; `call <pack>.<name>` in the registry snapshot **[OD-L-10]**.
2. **Expansion and its map (design 5, ACC-2.4 "펼침 대응표").** A `call` of a group becomes a `Call` node that holds the call site (`step`, `source`) and the expanded lines as child nodes. Every expanded node has the `SourceMap` of its own line in the group's file and a `StepRef` whose `input` is the digest of the file that holds that line, whose `line` is its line there and whose `path` is the path of the call site followed by `call:<line of the call line>` **[OD-L-11]**. So limit checks, records and Step In see the inner lines (design 5), and two calls of one group give different step references. Parameters are substituted at expansion: a `$param` in the group becomes the caller's `PlanValue` or the declared default (`Literal`); a role parameter becomes the caller's role. Static checks run on the expanded nodes; a diagnostic on an expanded line is a diagnostic of the group's file (`foreign_diagnostics`) with the call site in its data, and the `call` line of the test file gets one diagnostic `call-has-errors` that makes the plan not runnable. Recursion is `group-recursion`; expansion is bounded by `MAX_CALL_DEPTH` and `MAX_PLAN_NODES` (`expansion-limit`).
3. **Loops (6.8, HBT-8).** `Repeat` and `ForEach` are nodes with their body once; the plan is not unrolled. Step references inside carry `iter:<i>` at run time (the engine adds the segment; the plan's own references have none). Static checks of a body that reads the loop variable run once per listed value; a diagnostic names the value. Bounds `MAX_REPEAT`, `MAX_LOOP_DEPTH`, `MAX_EACH_VALUES` are constants with their reason in a comment (RS-5).
4. **Values.** A literal is kept as written (stage-1 rule). `$dut.<path>` is read from the profile of this run as a TOML path (`rail.vbat.nominal`, `var.boot_banner`, `image.app`); a path absent in the run's profile or in a listed profile is `dut-value-missing` with the profile as data; its type must fit the place. `$name` resolves to a `param` (substituted), a loop variable or a `let` (a slot); unknown is `ref-unknown`. A `let` is assigned once in its scope; its type and unit come from the source's declared field. Tolerance: `v +- tol` is bound to `PlanTolerance` and checked with `hbs_schema::Tolerance`; `tol` of another dimension that is not a ratio is `dimension-mismatch`.
5. **Windows (6.5).** Every `within` under an action, a `start` or a `call`, and at block position, becomes a `PlanWindow` with its anchor; several windows under one line are kept in line order; `delay`, `length`, `full` as written. The plan does not compute judgment intervals: the engine does, from the anchor (design 6.5 table).
6. **Levels and events (6.6).** `ObservedSource::Reading::class` is the class the type declares. The class rules of section 1.2 give their kinds. `poll_period` is the declared period of a polled level; an event has none.
7. **`duts` and `needs` (6.7).** `PlanTest::skip` is `NotApplicable` when the test has a `duts` line and the run's profile is not on it, `FeatureMissing` when a `needs` feature is absent from the run's profile; a skipped test has no nodes and no binding diagnostics against the run's profile. `$dut` checks and `call dut.<group>` checks run for every listed profile (CHK-6) **[OD-L-12]**. File `setup` and `teardown` are checked against the run's profile and every profile listed by any test of the file.
8. **Static checks.** One subsection per row of section 1.3: the exact rule, the range, the data, whether the node stays (stage-1 rule 4.7: limit diagnostics and warnings keep the node). In particular: `energize-unset` (an invoke of effect `energize` whose `requires_fresh` readings have limit-bound fields, with no earlier invoke of effect `setpoint` on the same role in the file `setup`, the test's `setup` or its body before it); `window-too-short`; the resource rules over `start`/`stop` handles and the declared holds of verbs, per scope (test, file; a group must release what it started, 6.7); `group-missing` **[OD-L-14]**; `unguarded-not-allowed`; `vendor-action`; `stimulus-unconfirmed`.
9. **Diagnostics.** Script diagnostics are carried over unchanged (stage-1 guarantee 3). `diagnostics()` holds those of the test file in range order; diagnostics of other files are kept apart with their file index, because a range means nothing without its document (`hbs_schema.md` 9.2). Runnable means: no error and no 풀리지 않음 diagnostic in any file of the closure that an expanded node comes from. `hint` and `warning` never stop a plan.
10. **Preflight (design 7, CHK-3).** `preflight` opens nothing and reads no file. For `Simulated`: a role whose type has no twin and a code command without `sim = "host_only"` are `CannotSimulate` (HB-23: no partly simulated run); a profile without a simulation model gives the note `DutModelMissing` (a warning, design 7); an image the plan loads must be `Present`, and a profile `sha256` that differs is `ImageDigestMismatch`. For `Bench`: every role of the plan is wired, the wired driver implements the role's type, the driver's declared groups cover the role's `needs` **[OD-L-18]**; ratings, identity and anything a device reports when opened are not preflight (design 7: "통신은 열지 않는다"; design 3: "정격은 열 때 알리고"). `selected` is the tests chosen by `Selection` that are not skipped; an empty choice is `NothingSelected`. A code command is `NotSupportedYet` (4.9).
11. **The plan text form** `hbs-plan 1`: one line per role, test, node, window, entry, slot and diagnostic, in plan order, indentation by nesting, values in the standard text of `hbs_schema`, step references in the record spelling. The document gives the grammar of the form; `render` writes it and nothing reads it back **[OD-L-17]**.
12. **Guarantees** of stage 1 kept: `build` never fails or panics; it is a function of its input; nothing is defaulted; a plan cannot be built or changed outside the crate; every node, window, entry and test has its `StepRef` and `SourceMap`; a limit diagnostic carries its `LimitNote`.
13. **The stage-1 gap 13 item 23** (a script whose `LineId`s are not of the given document has no nodes and no diagnostic) is closed: with several files the mismatch is likelier, and the document names the kind (`source-mismatch`, on range `0..0` of that file).

### 4.3 What callers must not assume

- A runnable plan may call a device, or is safe on a bench (stage 1, unchanged: the guard reads the declarations; arming is stage 3).
- A static pass means the run-time check passes. Values in slots, re-read setpoints, device ratings and device-reported groups are checked by the guard and at open.
- `PlanValue::Dut::value` is valid for another profile. It is the run's profile; a plan is built per run profile.
- `effective_period` is the period the engine will achieve. It is the plan's estimate from declarations (design 5); the record holds what was sampled.
- A skipped test was checked against the run's profile. It was not.
- `preflight` without refusals means the bench will open or the simulator will start.
- `render` output can be parsed back, or is stable across format versions (the version line says which).
- The plan holds the registry, the profiles or the documents; `SourceMap` is valid for a later revision.

### 4.4 Fixtures and reference files (hand-made; owner contract 25)

| Files | Content | Compared how |
|---|---|---|
| `fixtures\s2\plans\<id>.plan` for `s1_boot`, `s2_flash`, `s3_cycle`, `boot` (design 14, with its import expanded), and the demo-pack test of contract 30 **[X-10]** | the plan text of `build` with the stage-2 registry and profile `ecu_a` (and `boot` also with `ecu_b`: design 14 "일어나는 일" 1), written by hand from the document's grammar | `render(build(inputs))` equals the file byte for byte; `render(plan_<id>())` equals it too (two hand forms compared early, `fixtures\README.md` rule 8) |
| `fixtures\s2\errors\*.diag` (binding lines), `boot.messages` | section 3.5 | `build` diagnostics in `.diag` form equal the file |
| `fixtures\s2\checks\<check>_pass.hbt`, `<check>_fail.hbt`, `<check>_fail.diag`, one triple per row of section 1.3 | CHK-2 and ACC-2.4 name "fixture" per check, and `hbs check` (section 5) and the problems view of stage 3 read the same files, so these are data files, not test code. Each fail file holds the one line that fails and nothing else that could | `build` of the pass file gives no diagnostic of that kind and is runnable (or carries only the stated warnings); the fail file gives its `.diag` |

Rust fixtures (`hbs_plan::fixtures`): `plan_<id>()` and `runnable_<id>()` for the scenario ids above, built with a `PlanBuilder` that takes line numbers and token texts through `hbs_script::fixtures::token` and `line_id` (no call of `build`). Which of these ids are also simulator scenarios with records and transcripts is the engine part's choice; this unit writes the plan fixture for every id that part names **[X-10]**.

The stage-1 fixtures `plan_<id>()` and `runnable_<id>()` of the eight stage-1 scenarios are rewritten in the widened types (W-2) with the same content. Two of the new warnings fire on stage-1 files: `needs-hold` on line 9 of `pass.hbt` and its three relatives, `energize-unset` on `foreign_setpoint.hbt` line 4 (S1-C OD-43). How the stage-1 references take them is **[OD-L-3]**.

### 4.5 Tests of the contract unit

Skeleton compiles; stage-1 tests of `hbs_plan`, `hbs_engine`, `hbs_cli` pass (W-1); `ScopeSeg` text forms both ways; `render` of every plan fixture equals its `.plan` file and `render` covers every node kind (a hand-built plan with one node of each kind against a hand-written text); every plan fixture's step references and source maps point at the lines the builder was told (the builder's own check); boundary handover (W-3): for each new node kind, value form and condition form a hand-built script gives `not-supported-yet` (binding) from the present `build`; `NotInThisStage` appears only in `PreflightKind`.

### 4.6 What the wave package closes (S2-L3, ACC-2.4)

1. `build` equals `plan_<id>()` and renders to `<id>.plan` for every scenario id, from the parsed script and from the hand-built script.
2. Expansion map: for `boot` and `s3_cycle`, every expanded node's `SourceMap` and `StepRef` name the group line and the call site as the reference says; two calls of one group in one test give distinct step references; recursion, import cycle, duplicate group, missing import, case mismatch each give their kind.
3. Every static check of section 1.3: its pass file and its fail file with the reference diagnostics; kinds, severities and layers against a hand-written table.
4. The class rules of section 1.2, one case per kind (test code, from the document).
5. `duts`: the `cycle` error file gives `dut-value-missing` naming `ecu_b` (design 6.9); a test not applicable to the run's profile is skipped with `NotApplicable` and has no nodes; `boot` builds without error for `ecu_a` and for `ecu_b` (design 14: `2A` equals the 2 A rail limit of `ecu_b` and passes).
6. Determinism: equal inputs give equal plans; rebuilding from re-read bytes gives equal plans (stage-1 property), over generated valid scripts of the full grammar.
7. Preflight: every `PreflightKind` once, from hand-built inputs; a plan with an unresolved line cannot reach `preflight` (it takes a `RunnablePlan`); nothing is skipped silently (CHK-3).
8. Properties: `build` never panics on any script over the full grammar with arbitrary names; every script diagnostic is carried over; no node is made from a line with an unbound part.
9. `NotInThisStage` is gone from the crate; `PlanKind::NotSupportedYet` remains for code commands only (4.9), and a test pins that it appears for nothing else.

### 4.7 Stage-1 items that land here

`hbs_plan.md` 8, 9 and 13: steps, groups with expansion map, repeat nodes, `let`, `watch`, resources, file scope, `$` values, events, several windows, delayed and `full` windows, the remaining static checks, preflight against a bench, tolerance and text values: all in 4.1 to 4.2. The DUT role's `needs` (13 item 24, `hbs_bench.md` 4): **[OD-L-14]**. Ordered comparison on a word field (13 item 24): `order-on-word`. OD-43: `energize-unset`, warning. The secondary `role-unknown` after a dotted type name (13 item 25) disappears: `uses acme.chamber th` is typed by contract 22. Edit impact: still open **[OD-L-19]**.

### 4.8 Limits of what stage 2 can check statically

- A limit-bound argument fed from a `let` slot has no static limit check; the plan marks the argument as run-time checked in the plan text so that a reader of `hbs plan` sees it (AGENTS 2: what is not known is shown).
- `stimulus-unconfirmed` and `window-too-short` depend on declarations of contract 24 (**[X-5]**, **[X-6]**). If a type does not declare the latency, the check does not run for that verb and the plan text says "제공 안 됨" for the latency (design 5, last sentence).

### 4.9 Code commands

Design 5: code commands are implemented in stage 5 (contract 39). If the registry snapshot of contract 26 models `[[command]]` definitions, the plan binds and type-checks a `call` of a code command, its use as a source in a condition and in `let` (design 6.4, 14), and `preflight` refuses the plan with `NotSupportedYet`; `build` marks the line with `not-supported-yet` (binding, error) so that `hbs check` shows it at the line. If the snapshot does not model them, the name is `unresolved`. Either way the one marker of C-7 survives stage 2 in `hbs_plan` for this case only **[OD-L-20]**.

## 5. Command-line unit: `hbs fmt`, `hbs check`, `hbs plan` (widens contract 21, `hbs_cli.md`)

Design 12 puts "`hbs_script` 전체와 `hbs fmt`" into wave 1 and CHK-5 puts `hbs check` and `hbs plan` into stage 2; no contract of `interfaces.md` 3.3 covers them (S1-C OD-42: "a CLI contract before stage 2 or 3") **[OD-L-21]**. Coarse content, for the part that owns `hbs_cli` to complete:

- `hbs fmt <file.hbt>… [--check]`: reads each file, `format`s it, writes it back with the save rule of ER-7 (temporary file, rename; a failed save leaves the old bytes). `--check` writes nothing. Exit codes: 0 nothing to change or all written; 1 `--check` found a file that would change; 2 a file could not be read, is not UTF-8, or was refused (`HasErrors`: its diagnostics go to stderr in the line form of `hbs_cli.md` 7.3, the file is not touched). A file that is not `.hbt` is a usage error. No option changes the standard form (ST-8).
- `hbs check <file.hbt>… --dut <file>`: loads as `hbs run` does, builds the plan, prints every diagnostic in the 7.3 form with the stage word 정적 검사, runs no engine and starts no simulator. Exit 0 without error or 풀리지 않음, 1 otherwise, 2 for load errors.
- `hbs plan <file.hbt> --dut <file>`: prints `hbs_plan::render` on stdout, diagnostics on stderr; same exit codes.
- Acceptance (observable, process tests under the bounded supervisor): `hbs fmt` on each `FMT_CASES` file in a scratch folder under `target\` leaves the expected bytes; `--check` leaves the bytes and exits 1; on `refused` it exits 2 and the bytes are unchanged; a path with Hangul and a space works (WU-4); BOM and CRLF survive; the 10 000-line document is checked within the supervisor's bound and the measured time is in the report. `hbs check` prints for `fixtures\s2\errors\boot.hbt` the lines of `boot.diag` with the texts of `boot.messages`; `hbs plan` prints `<id>.plan` for the scenario ids (CHK-5: "창 없이 같은 진단과 계획").

## 6. Fixture and reference rules for this part

Rows to add to `fixtures\README.md` (the rules 1 to 8 of that file hold for `fixtures\s2\` unchanged):

| Files | Owner | Version field | Compared how | Read by |
|---|---|---|---|---|
| `fixtures\s2\project\tests\*.hbt`, `commands\*.hbt` | 22 | `hbt 1` (implicit) | parsed, equals `script_<id>()`; text occurs verbatim in the design chapter | `hbs_script`, `hbs_plan`, `hbs_cli`, the G-lane scenario of contract 28 |
| `fixtures\s2\script\{lossless,diag,fix,fmt}\*` | 22 | `hbs-diag 1` for `.diag`; none for byte pairs | section 3.5 | `hbs_script`, `hbs_cli` (`fmt`) |
| `fixtures\s2\errors\*` | 22 (files, script lines), 25 (binding lines, messages) | `hbs-diag 1`; `boot.messages`: first line `hbs-messages 1` | section 3.5 | `hbs_script`, `hbs_plan`, `hbs_cli` |
| `fixtures\s2\checks\*` | 25 | `hbs-diag 1` | section 4.4 | `hbs_plan`, `hbs_cli` |
| `fixtures\s2\plans\*.plan` | 25 | first line `hbs-plan 1` | section 4.4 | `hbs_plan`, `hbs_cli` |
| `fixtures\s2\digests\tests.txt` | 22 | `hbs-digests 1` | section 3.5 | `hbs_files` |

- The project folder `fixtures\s2\project\` is shared with contracts 23 (DUT profiles, bench, `hbstudio.toml`), 24 (it reads `packs\std\`) and 30 (demo pack). This part owns only the `.hbt` files in it **[X-2]**.
- S3 uses a role `bus` of type `can` and names the profiles `ecu_a` and `ecu_b`; the profiles printed in design 14 have no such role. The stage-2 fixture profiles need `[role.bus]` (type `can`), or S3 gets profiles of its own; without one of the two, S3's reference plan is a `role-undeclared` error **[X-11]**.
- Values: invented names only; the corpus needs no address, port or serial (HBT-11: a test has no place for one).

## 7. Manifest and policy changes of this part

| File | Change | By |
|---|---|---|
| root `Cargo.toml`, `Cargo.lock` | none. No new crate, no new external dependency (`dependencies.md` unchanged) | |
| `crates\hbs_script\Cargo.toml`, `crates\hbs_plan\Cargo.toml`, `crates\hbs_schema\Cargo.toml` | none: dependencies and `fixtures` forwarding already cover the units | |
| `tools\policy\layers.json` | none. `hbs_plan` keeps tier 4 and needs no grant; `hbs_script` gains no dependency (it must not see `hbs_catalog`, design 11 rule 1) | |
| `crates\hbs_cli\Cargo.toml` | none for `fmt`, `check`, `plan`: `hbs_cli` already depends on `hbs_script`, `hbs_plan`, `hbs_files` | |
| `fixtures\README.md` | the rows of section 6 and the list of retired stage-1 references (W-4) | contract unit of 22 (path entry, not protected) |
| `tools\policy\names.json` or the gate's stage-end check | S1-C OD-45: a second marker for the subset boundary (`NotSupportedYet`, `not-supported-yet`) with a per-crate allow list at the stage end. After stage 2 the list for this part is `hbs_plan` (code commands) and `hbs_cli` (commands of stage 3) | tools package of the lead |
| `tools\policy\wire-keys.txt` | no name from this part; the `ScopeSeg` texts are values, not keys | |

New crates enter through a contract commit: this part brings none.

## 8. Wave packages of this part

Scope of each, for its crate only: `path crates/<crate>/src/*.rs`, `path crates/<crate>/src/<dir>/**` for the implementation directories the brief grants (never `src/fixtures/`), `path crates/<crate>/tests/**`. No protected entry. No package edits `fixtures\`, `docs\`, a manifest or a policy file.

| Id | Wave | Lane | Crate | Extra `crate` entries | Documents it reads | Acceptance | Review (ADR 0026) |
|---|---|---|---|---|---|---|---|
| S2-L0 | 1 | N | `hbs_schema` (tolerance, text of the new value types; together with the unit widening of contract 24 if the lead cuts one package for the crate) | `hbs_script`, `hbs_plan`, `hbs_wire` | `hbs_schema.md` | the tolerance table of the document: absolute and ratio tolerances, mixed units, inexact results refused, bounds exact (property: `center - tol <= center + tol`, both ends in the centre's unit); no float (ACC-1.2 rule kept) | none |
| S2-L1 | 1 | N | `hbs_script` | `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_sim`, `hbs_cli` | `hbs_script.md`, `hbs_text.md`, `hbs_schema.md` | section 3.7 (ACC-2.1 without the command line) | none |
| S2-L2 | 1, after S2-L1 | N | `hbs_cli` (`fmt` only) | none | `hbs_cli.md` (the `fmt` section), `hbs_script.md` 3.2 item 11, `hbs_testkit.md` | section 5, `fmt` lines (ACC-2.1 "`hbs fmt`", "1만 줄 측정 예") | separate review (`hbs_cli`) |
| S2-L3 | 3 | N | `hbs_plan` | `hbs_engine`, `hbs_cli` | `hbs_plan.md` and the documents of contracts 14, 22, 23, 24, 26 | section 4.6 (ACC-2.4) | none |
| S2-L4 | 3, after S2-L3 (or folded into the wave-4 `hbs_cli` package of the engine part) | N | `hbs_cli` (`check`, `plan`) | none | `hbs_cli.md`, `hbs_plan.md` 4.2 items 9 to 11 | section 5, `check` and `plan` lines (CHK-5) | separate review (`hbs_cli`) |

- S2-L1 may be cut in two sequential packages on the same crate if the lead finds it too large for one agent: S2-L1a (lexing, forms, places, conditions, diagnostics, corpus: items 1 to 4, 7 of 3.7) in wave 1 and S2-L1b (ownership, edits, quick fixes, `format`: items 5, 6, 8) directly after it. S2-L2 then waits for S2-L1b **[OD-L-6]**.
- `hbs_cli` has other stage-2 work (several test files, `--test`, `--tag`, packs, the wider `hbs run`), owned by another part. Packages on one crate do not overlap in time; the lead orders S2-L2, S2-L4 and those.
- The last package of each crate removes that crate's `NotInThisStage`: S2-L0 (`Tolerance`), S2-L1 (three refusal enums), S2-L3 (`PreflightKind`).

## 9. Producing the contracts of this part

### 9.1 Units in dependency order

| Row | Unit | Needs merged | Paths (besides the description document) |
|---|---|---|---|
| a | `hbs_schema` widening for 22 and 25 (section 2) | stage-1 main | `crates/hbs_schema/**`; the listed adaptations in `crates/hbs_cli/src/**`, `crates/hbs_plan/src/**` for `Severity::Hint` |
| b | contract 22, `hbs_script` | a | `crates/hbs_script/**`, `fixtures/s2/project/tests/**`, `fixtures/s2/project/commands/**`, `fixtures/s2/script/**`, `fixtures/s2/errors/*.hbt`, `fixtures/s2/digests/tests.txt`, `fixtures/README.md`; the listed W-2 adaptations in `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan` |
| c | (other parts) contracts 23, 24, 26, each with its W-3 handover | b | theirs |
| d | contract 25, `hbs_plan` | b, c | `crates/hbs_plan/**`, `fixtures/s2/plans/**`, `fixtures/s2/checks/**`, `fixtures/s2/errors/*.diag`, `fixtures/s2/errors/boot.messages`; the listed W-2 adaptations in `crates/hbs_engine/src/**`, `crates/hbs_cli/src/**` |
| e | command-line unit (section 5) | b for `fmt`, d for `check` and `plan` | `docs/interfaces/hbs_cli.md`, `crates/hbs_cli/src/**` (the three commands move from `NotSupportedYet` to stubs) |

- Rows a and b can merge as "S2-C part 1" so that wave 1 starts while rows c to e are written (the stage-1 pattern, S1-C decisions 8). Wave 1 then holds S2-L0, S2-L1, S2-L2; but W-3 requires that the handover of `hbs_catalog`, `hbs_bench`, `hbs_sim` and `hbs_plan` is merged before S2-L1 merges. If rows c and d are not ready by then, a small handover unit per consumer goes into part 1 (it changes only how the consumer refuses later forms) **[OD-L-2]**.
- Each unit's acceptance: the skeleton compiles; the full gate of the branch passes (W-1); fixtures return values; every function marked R has its test; a self-test per data file; `NotInThisStage` appears only where sections 2 to 5 say.

### 9.2 Who should write what together

The S1 to S3 and design-14 timelines are written several times by hand in stage 2: script fixtures (22), plan fixtures and plan texts (25), events, records and transcripts (engine and wire parts). As in stage 1 (S1-C plan 7.1), the lead should give 22 and 25 to agents that hand over in order, and give the record references to an agent who has the `.plan` files in front of it.

## 10. Open decisions

| # | Question | Options and impact | Recommendation | Blocks |
|---|---|---|---|---|
| OD-L-1 | Which crate enforces the place rules of 6.6 that need only the text (`always` outside a window, empty `within`, empty `step`, `for` outside a window, `always … for`, `window-not-attached`)? | (a) `hbs_script`, layer `structure`; `always-needs-window` and `empty-window` move from `PlanKind` to `ScriptKind`. Text-only checks then work without registry and profile (CHK-1, the editor diagnostics of contract 28). (b) `hbs_plan` in a first pass without registry: the editor needs a plan call for text rules. (c) leave them in `build` as today: no text-only layer for them | (a). `interfaces.md` 3.3 gives "6.6절의 의미 표" to contract 22, and CHK-1's first layer is "텍스트만" | 22, 25 |
| OD-L-2 | How do the merged consumers survive the parser's widening (W-3)? | (a) boundary handover in each consumer's contract unit before S2-L1 merges; (b) a second parser entry for the full grammar until all consumers moved (a compatibility branch, AGENTS 10 forbids leaving one); (c) wave packages that edit the consumers' tests (breaks "one crate per package") | (a) | the order of rows b to d and of wave 1; parts 23, 24 |
| OD-L-3 | Two new warnings fire on stage-1 scenario files (`needs-hold` on `pass`, `fail_current`, `fail_teardown`; `energize-unset` on `foreign_setpoint`). How do `plan_<id>()` of stage 1 and the stderr list of `hbs_cli.md` 10 take them? | (a) the contract unit of 25 implements these two checks for real (small total rules, each with pass and fail case), updates the eight fixtures and `hbs_cli.md` 10 in the same commit: one reference set, main stays green; it is behaviour written in a contract unit. (b) W-4: stage-2 twins of the eight plan fixtures, old ones retired at S2-L3, deleted by the cleanup package: two sets for the stage. (c) a paired contract-change package merged in the same wave merge as S2-L3: the core gate of S2-L3 fails on `crate hbs_cli` until the pair is merged | (a); if the lead does not want behaviour in a contract unit, (b). The lead checks whether the `hbs_cli` scenario tests of S1-15 compare stderr exactly | 25, S2-L3 |
| OD-L-4 | Design 5 calls the vendor-action notice a "힌트". `Severity` has error, warning, 풀리지 않음 | (a) add `Severity::Hint` (`hint`): one more exhaustive match in `hbs_cli` and `into_runnable`, one more word in `.diag`; (b) report it as `warning`: vendor actions then look like problems; (c) no diagnostic, a mark on the plan node only: the problems view cannot list it | (a) | row a |
| OD-L-5 | Where does a quick fix live? | (a) a function from a diagnostic to patches (`quick_fix`), references as `.hbt` pairs; `Diagnostic` and `.diag` unchanged. (b) fix data inside `DiagnosticData`: every producer and every reference carries it | (a) | 22 |
| OD-L-6 | Does contract 22 fix the whole edit surface of design 6.10 now, and in how many wave packages? | (a) whole surface in 22, bodies in S2-L1 (one large package) or S2-L1a and S2-L1b; the first consumers are `hbs fmt` (wave 1), the `uses` insertion of completion (wave 3) and `hbs_view_command` at the start of stage 3, for which 3.4 lists no `hbs_script` contract. (b) only `format`, `quick_fix`, `InsertUses` in 22; the rest in a stage-3 contract: the stage-3 list needs a new row | (a) with two sequential packages | S2-L1 cut |
| OD-L-7 | What does `format` normalise, and what does it do with a file that has errors? | Rule set: (a) indentation, one space between code tokens, joined argument values, spaced other quantities, nothing else; (b) also trailing spaces and the final line ending. Errors: (i) refuse the whole file; (ii) format typed lines and leave broken ones. (ii) can re-indent lines under a line of unknown depth | (a) and (i). 6.3 says tools do not correct what the user typed; `fmt` on request changes only what 6.3 names as standard form | 22, section 5 |
| OD-L-8 | Are diagnostic messages part of the contract? Stage 1: no (`message` outside equality). `hbs_cli.md` 18 item 7 says the sentence per kind belongs to the corpus of contract 22 | (a) stay free; (b) a sentence pattern per kind in the documents, and exact text only for the ten lines of design 6.9 (`boot.messages`), asserted by `hbs check`; (c) exact text for every kind | (b). ER-2 asks what, where and the excerpt; the ten lines are the examples the design printed | 22, 25 |
| OD-L-9 | Must the error corpus reproduce the positions printed in design 6.9 (`boot.hbt:9:35`, …)? | (a) kinds, severities and wording are the norm, positions are those of the corpus file, and the lead amends the listing in 6.9 to the corpus; (b) the corpus file is shaped until all ten positions match | (a) | 22; design change by the lead |
| OD-L-10 | Reading of 6.8 "들여온 파일의 import는 따라오지 않는다. 순환은 오류다" and who resolves paths | (a) names are not transitive, but a group is expanded in its own file's name space, so the builder receives the closure of files; an IO crate resolves paths, checks the case against the disk and reads the files, and hands `ImportTarget` values to the pure builder; (b) an imported file may not import: no closure, "순환" could not occur | (a) | 25; contract 23 **[X-9]** |
| OD-L-11 | Spellings of the new scope segments and the `input` of an expanded line's step reference | `step:<k>` (k-th `step` of its test, in file order, 1-based; design 14 prints `step:1`), `call:<line>` (line of the `call` line in the file that holds it), `iter:<i>` (1-based round of the enclosing `repeat` or `for each`); `input` is the digest of the file that holds the line. Alternative for `input`: always the test file, with the group file in the path | as listed. Wire-visible: agree with the record part before row a | row a; **[X-3]** |
| OD-L-12 | How far do checks run "for every profile of the `duts` list" (6.7, CHK-6)? | (a) as written in 6.7: `$dut` values (present, type, limits they reach) and `call dut.<group>` for every listed profile; all other binding against the run's profile; a test not applicable to the run's profile gets no binding against it; (b) full binding per listed profile: roles and limits too; more diagnostics, each needs the profile as data | (a) | 25 |
| OD-L-13 | Design 5 lists a static check for a missing feature flag; 6.7 says a missing feature skips the test | (a) no static diagnostic; (b) error `feature-missing` when the test has a `duts` list and no listed profile declares the feature (the test can never run); otherwise skip at run; (c) warning whenever the run's profile lacks it | (b) | 25 |
| OD-L-14 | Capability groups: what does `uses T R needs G` require, and may a verb of group G be called on a role whose DUT profile does not list G? (stage-1 gap, `hbs_plan.md` 13 item 24) | (a) `group-missing` when G is not a group of the type (stage 1), when the DUT role's `needs` lacks a G the file's `uses` asks for, and when a verb or reading of group G is used on a role whose DUT `needs` lacks G; whether the device offers G is preflight (bench) and open; (b) only the first two; a group verb on a role without the group in `needs` is found at open | (a). Design 3: "그룹이 없으면 … 정적 오류 또는 사전 점검 오류다. 낮춰서 돌지 않는다" | 25 |
| OD-L-15 | Severities the design does not print: `window-too-short`, `left-held`, `stop-without-start`, `start-duplicate` | `window-too-short`: warning (a shorter window is still judged at its end) or error; `left-held`: warning (the engine releases and records it, 6.7) or error; the other two: error | warning, warning, error, error | 25 |
| OD-L-16 | "실효 폴링 주기는 한 장비에 걸린 관측자 수로 계산한다" (design 5): the formula and what "한 장비" is before wiring | (a) per role: declared period times the number of polled level observers of that role that can be active at the same time (same window set, plus watches); the bench preflight recomputes per wired instance; (b) leave it to the engine and do the check at run time only | (a), agreed with the engine part | 25; **[X-4]** |
| OD-L-17 | Is there a plan text form, and does contract 25 own it? | (a) yes: `hbs-plan 1`, written by `hbs_plan::render`, printed by `hbs plan`, hand-written `.plan` references for the scenarios; (b) no text form in stage 2: CHK-5 ("`hbs plan`이 … 같은 계획을 낸다") cannot close in stage 2 | (a) | 25, section 5 |
| OD-L-18 | Is the bench part of preflight in stage 2? | (a) yes, as a pure function over the bench model of contract 23 (wired, type, declared groups), tested with fixtures, no command-line path until stage 3; (b) stage 3 with contract 32: `PreflightTarget::Bench` is then absent in stage 2 (the enum is `#[non_exhaustive]`) | (a) if contract 23 delivers the bench model in wave 2 as design 12 says; else (b). No stub may remain at the stage end | 25 |
| OD-L-19 | Edit impact (design 11 "편집 영향"; design 7: lines that newly energize or raise a setpoint are listed before the next run) | (a) defer: no consumer before the arming flow of stage 4 and the plan comparison of stage 6; register it as a widening of 25 in `interfaces.md`; (b) contract it now with a stub: forbidden, a stub cannot survive the stage end; (c) implement in stage 2 without a consumer | (a). Named here as still open | none |
| OD-L-20 | Code commands in the stage-2 plan (design 5: stage 5) | (a) bind and type-check when contract 26 models `[[command]]`; refuse at the line (`not-supported-yet`) and at preflight; (b) `unresolved` until stage 5 | (a) | 25; **[X-2]** |
| OD-L-21 | Number and owner of the command-line contract for `fmt`, `check`, `plan` (S1-C OD-42) | (a) a new row in `interfaces.md` 3.3 (next free number), widening 21, written with the other `hbs_cli` widening of stage 2 by the part that owns `hbs_cli`; (b) fold `fmt` into 22 and `check`/`plan` into 25 as command-line sections | (a); section 5 is the input of this part | S2-L2, S2-L4 |
| OD-L-22 | Small readings the authors fix in the documents and list for the lead's confirmation (stage-1 pattern, `hbs_script.md` 15): the width of `Value::Address` (proposal `u64`); the form of the enumeration type word; where `=` splits; the bound on nesting depth; the code points treated as non-ASCII unit characters; the values of `MAX_REPEAT`, `MAX_LOOP_DEPTH`, `MAX_CALL_DEPTH`, `MAX_EACH_VALUES`, `MAX_PLAN_NODES` | decided by the contract authors, each with its reason; no reference depends on a constant's value except its own boundary case | as listed | none |

## 11. Follow-ups

### 11.1 For the lead

1. **Design amendments (lead only, with a decision record):** design 6.9's listing aligned with the corpus and the merged kind names (S1-C report request 34; OD-L-9); design 5 "힌트" as a severity (OD-L-4); design 12 stage-2 wave table: `hbs fmt` is a `hbs_cli` package after `hbs_script`, `hbs check` and `hbs plan` get a package after `hbs_plan`, `hbs_schema` gets a wave-1 package; design 14 if the fixture profiles gain `[role.bus]` (X-11); design 6.8 if OD-L-10 is answered (b).
2. **`interfaces.md`:** contract 22 widens 14 and 15; contract 25 widens 14 and 43; the command-line row (OD-L-21); edit impact as an open widening of 25 (OD-L-19).
3. **Tools:** the stage-end check for the subset marker with its allow list (S1-C OD-45; section 7).
4. **Cleanup package before the stage end (contract change):** delete `fixtures\s1\script\diag\*` and `hbs_script::fixtures::DIAG_CASES`; under OD-L-3 (b) the retired plan fixtures; update `fixtures\README.md`.
5. **Requirements:** ACC-2.1 names "6.9절의 오류 말뭉치가 기준 진단을 낸다": with this plan the script-layer lines close in S2-L1 and the binding lines in S2-L3; the checklist row should say so. CHK-5 closes in S2-L4.
6. **Board:** the stage-1 gaps "계획이 DUT 역할의 `needs`를 보지 않음" and "낱말 필드의 순서 비교를 정적으로 막지 않음" close with contract 25 (OD-L-14, `order-on-word`); `teardown`'s overall deadline (design 6.7, `hbs_engine.md` 10: "정하는 계약이 아직 없다") is not a plan matter and stays with the engine part.
7. **Process note for briefs:** S2-L1 and S2-L3 are not in the reviewed list of ADR 0026; S2-L2 and S2-L4 are (`hbs_cli`).

### 11.2 Requirements on and questions to the other parts

| # | To | Content |
|---|---|---|
| X-1 | 23, 24 | W-3: the contract units of `hbs_bench`, `hbs_catalog`, `hbs_sim` stop leaning on the parser's refusals and drop every reference to `ScriptKind::NotSupportedYet`, `NodeKind::Unsupported`, `ValueExpr::Unsupported` before S2-L1 merges |
| X-2 | 23, 24, 26 | Contract 25 reads from them: full `DutProfile` (features, `var`, `image` with optional `sha256`, `[limit.*]`, `allow_unguarded`, role `needs`, `extends` resolved), procedure file link; type model with events, capability groups and the group of each member, primary and default parameters, declared ranges, latency and timing class, declared holds and releases per verb, start-form members, vendor verbs, `sim` for commands; registry snapshot with pack groups and command definitions; the stage-2 fixtures `registry_std()` (five types), `dut_ecu_a()`, `dut_ecu_b()` matching `fixtures\s2\project\` |
| X-3 | record and wire part (29) | New `ScopeSeg` texts and new `Value` variants in record lines; the verdict line of a text value (ADR 0027 item 4) |
| X-4 | engine part | The engine reads the widened IR (4.1); its `fit` refuses the new forms until its wave; the error for a plan that does not fit needs a variant without a role (S1-11 F5); OD-L-16; `iter:<i>` is added by the engine at run time |
| X-5 | 24 | A declared latency per verb and the timing class (design 5 "시간 성질"); without it `window-too-short` runs on poll periods only |
| X-6 | 24 | What makes a stimulus "confirmed" in declarations (a reading the verb is confirmed by, the origin ceiling of the state reading with and without the `readback` group), so that `stimulus-unconfirmed` reads a declaration and no name |
| X-7 | 24 | The unit table widening (temperature, data) lands before S2-L3; the corpus of 22 does not depend on it |
| X-8 | 28 (with 13) | Whether a move keeps `LineId`s; `EditPlan` reports ids of the snapshot it was given either way |
| X-9 | 23 (`hbs_files`) | Import resolution: relative to the importing file's folder, `/` separators, case compared with the name on disk (6.3, 6.8, WU-7), returning the values of `ImportTarget`; the loader of `hbs_cli` and of `hbs_workspace` (contract 27) builds `PlanInput::files` |
| X-10 | engine part, 30 | Which scenario ids are simulator scenarios of stage 2 (records, transcripts); the demo-pack test file whose plan fixture and `.plan` this part writes |
| X-11 | 23 | `[role.bus]` of type `can` in the fixture profiles, or separate profiles for S3 |

### 11.3 Deferred items of stage 1 and where they land

| Source | Item | Lands in |
|---|---|---|
| `hbs_script.md` 11 | full grammar; `step` title; structure edits, `reparented`, `hbs fmt`, comment ownership; full error corpus, non-ASCII unit characters, quick fixes | contract 22 (3.1 to 3.5); `hbs fmt` command: section 5 |
| `hbs_script.md` 11 | meaning table and context checks of window and judging lines | 22 (place rules), 25 (class rules): section 1.2 |
| `hbs_script.md` 11, S1-C decisions 7 item 33 | spelling functions of `Keyword`, `CompareOp` | 22 (real at contract time) |
| `hbs_script.md` 13 | the four S1-4 readings to align | 22 (3.2 item 13) |
| S1-C report request 34, decisions 7 item 34, OD-27 | kind names merged into the corpus, design 6.9 aligned | 22 (3.3), lead (11.1 item 1) |
| `hbs_text.md` 7 | comment and blank-line ownership | 22 (3.2 item 8) |
| `hbs_schema.md` 12, OD-42 | value types `bytes address path image role`, tolerance | section 2, unit a |
| `hbs_schema.md` 8.3 and 12 | scope segments of step, group, repeat | section 2 (OD-L-11) |
| `hbs_plan.md` 8, 9, 13 | everything listed in 4.7 | contract 25 |
| S1-C OD-43 | "energizes without a setting" as a warning | 25 (`energize-unset`, OD-L-3) |
| S1-C decisions 12, S1-8 items 2 and 3 | DUT role `needs`; ordered comparison on a word field | 25 (OD-L-14, `order-on-word`) |
| S1-11 `fix.md` F5 | role named by `ContextMismatch` for an unknown node kind | engine part (X-4) |
| S1-C OD-42 | CLI commands `check`, `plan`, `fmt` | section 5 (OD-L-21); `--test`, `--tag`, `--image`, `--require`, `safe` are not this part's |
| S1-C OD-45 | mechanical end check of the subset marker | lead, tools (11.1 item 3) |
| `hbs_plan.md` 9 | edit impact | still open (OD-L-19) |
| `hbs_engine.md` 10 | deadline of a whole `teardown` | still open, engine part (11.1 item 6) |
| S1-C OD-44 | the word `unknown` of a reading | contract 24, not this part; contract 25 infers nothing from the word |

### 11.4 Owner

No decision O1 to O9 is reopened by this part. O9 (after a failed expectation stop the test and go to cleanup; `on fail continue` in the test head) is used with its recommended value in the grammar and the IR (`OnFail::Stop` as the value when the line is absent, which is the default the design fixes, not a filled-in guess). O1: the corpus S1 to S3 and design 14 use all five default types; if the owner changes the type set before the stage-2 contracts merge, the corpus files of contract 22 change with the design chapters they are copied from. O7 (Korean UI, English keywords) holds for diagnostics: kinds and keywords are English, messages Korean.
