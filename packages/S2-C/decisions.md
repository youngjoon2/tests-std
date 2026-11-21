# S2-C decisions (lead, 2026-11-21)

Answers to the open decisions of `plan.md` section 10 (N lane, stage 2). Where this file and the plan differ, this file is right. The plan was written against main `b91c248`; Step 0 of the plan (re-check the `hbs_cli` pins and the adaptation lists) runs on the base of the first contract package, which is main after S1-15, S1-D3, S1-F2, the stage-wide review fixes and the bundle-A freeze.

## 1. Accepted as recommended

OD-1 (a), OD-2 (a), OD-3 (a), OD-5 (a, simulated target only; the guard rules are contract text with process-free cases), OD-6 (a), OD-8 (a), OD-9 (a), OD-10 to OD-19 as recommended, OD-20 (b), OD-21 to OD-33 as recommended, OD-34 (a), OD-35 (a), OD-36 (a), OD-37 (a, named still open), OD-38 as listed, OD-39, OD-40 (a), OD-41 (a) and (i), OD-42 (a), OD-43 as listed, OD-44 (c, still open), OD-45 as listed, OD-46 (a, a precondition of the stage-3 gate), OD-47 (a), OD-48 (b), OD-49 (a), OD-50 as listed, OD-51 (a), OD-52 (a), OD-53 (a), OD-54 (a), OD-55 (a), OD-56 (a, the risk is named at the freeze of bundle B), OD-57 as listed, OD-58 as listed, OD-59 (b, still open), OD-60 (a), OD-61 (the cut of 7.2), OD-62 (a: user pack place not read in stage 2), OD-63 (a), OD-64 (a), OD-65 (a), OD-66 (a), OD-67 (a), OD-68 (b), OD-69 (a), OD-70 (a), OD-71 (a).

## 2. Decided differently or with a condition

- **OD-4 (packs that are not enabled).** (b): in stage 2 a pack whose manifest declares no `run` anywhere contributes its listed files (types, units, group commands) to the catalogue, the static check and a simulated run, whatever its state; the state is carried in the header and shown. A pack with code contributes nothing and is one registry problem with the reason. The design-6.9 sentence "허용된 팩 가운데 …" becomes "쓸 수 있는 팩 가운데 …" and design 4 gains the stage-2 reading; both by ADR 0028. This is a lead decision (design wording, simulated runs only, no code of a pack runs); the owner is informed, not asked. The G lane follows this answer (S2-CG OD-35, OD-39).
- **OD-7 (contract numbers).** 48 is the shell's stage-2 contract and 49 the first runnable app (the G plan's working numbers stay). The command-line and host contract of this plan is **50**. Every brief and document uses these numbers.
- **OD-9.** The rule "a frozen bundle's messages and lines do not change; a later bundle adds methods, lines and optional members; the table argument of the line functions is Rust surface, not bytes" goes into `interfaces.md` 5 by the stage-2 document package and into ADR 0028.

## 3. Owner

- **O1.** The type set is fixed when contract 24 (row d2) merges. Default: five types (supply, relay, debugger, console, can). The lead tells the owner before row d2 starts; the answer only changes the set if the owner asks for another one.
- Nothing else in this plan needs the owner.

## 4. Follow-ups the lead takes before the first contract package

- ADR 0028 (stage-2 contract decisions): OD-4 and 6.9 wording, OD-6 (amends ADR 0027 C4), OD-9, OD-62 (staged delivery of the user pack place), OD-67 (narrows design 7), OD-2 and OD-68 and OD-63 (design 14), design 12's stage-2 table (OD-60, the G plan's OD-1), the new contract numbers 48 to 50.
- A stage-2 document package before the contracts: design 4, 6.9, 7, 12, 14 by ADR 0028; `ux.md` 3 new words (see S2-CG decisions); `interfaces.md` rows 48 to 50 and section 5; the Zed reference sections of the G plan 12 item 1.

## 5. Inputs from the stage-1 stage-wide review (`packages\S1-R\decisions.md`)

- safety-4: the order in which the host's abort path safes the opened roles (it does not know the energize order). Contract 50 states who gives the order (the engine's power order, or reverse open order as the stated fallback-free rule) and tests it.
- arch-3: a run's record has no code-constant bound on its lines and the CLI reads the whole record into memory to fold it. Contract 25 (a bound on samples per window or per run, refused as a diagnostic) or contract 50 (a fold that reads line by line) closes it; the plan names which.
- safety-1 (rejected for stage 1, kept for the gate): the decoder checks only that the type's safe verb exists. Before the stage-3 safety gate a contract states and tests that a safe verb is `de_energize` (or the declared toward-safe class) and takes no arguments.

## 6. Annexes and Step 0 (2026-11-21)

- The annexes `part-lang.md` (A), `part-data.md` (B), `part-proto.md` (C) are in this folder; `part-g.md` is in `..\S2-CG\`. They were rebuilt byte for byte (same sizes) from the planning agents' transcripts after the planning worktree was removed.
- Step 0 (7.1) was done on main `f75f328` by a read-only agent; its report is `step0.md` in this folder. The briefs of S2-C1 to S2-C3 cite it. The plan's "contract 48" for the command line reads "contract 50" everywhere (decision 2, OD-7).

## 7. S2-D1 accepted (2026-11-21)

- ADR 0028 is accepted ("승인" at the merge).
- The design amendments of plan L-1 that S2-D1 did not carry (design 3 safe verbs of `console` and `can`, the end state of a position that sends nothing; design 4 manifest shapes, `program` separator, no manifest `[[unit]]` in stage 2, the not-verified product pack state, the message sketch; design 5 the severity `hint`; design 6.9 corpus positions; design 7 the early stop of `sim.advance` and roles left out of `safe_order`; design 11 line 11 bounded depth; design 14 the type excerpt's groups and events, `hbstudio.toml`, `[role.<r>.limits]`, the image table, `value` and `as`) follow the merged contracts at stage-2 end in one document pass, as ADR 0027 did for stage 1. The contract documents are the norm until then.
- `hbs_record.md` lines 182 and 340 (the spelling of `Int`, `Bool`, `Text` given to contract 24) are corrected by row d3 (S2-C2), which owns `hbs_record` and writes the `as` member of OD-6.
- Design 10 line 31 and `interfaces.md` 3.3 and 3.5 on the timing of the reference sections, and the S2 rows of the `requirements.md` mapping table, go to the stage-2 end document pass.
- The bench `desk3` of design 14 has no `bus` wiring: contract 23 (row d1) decides whether the example bench wires it; until then S3 runs only simulated.
- Separate reviews follow the crate list of ADR 0026: the packages of `hbs_cli`, `hbs_engine`, `hbs_wire`, `hbs_rpc`, `hbs_simhost` get one; `hbs_files` (S2-N8) does not.

## 8. Contract packages: separate reviews and one adaptation (2026-11-21)

- As in stage 1 (`S1-C\decisions.md` 107), a contract package that holds a crate of the ADR 0026 list gets one review of the whole package after its last row, one fix round for accepted defects, no re-review: S2-C1 (`hbs_rpc` 29a), S2-C2 (`hbs_wire` 29b), S2-C3 (engine, simulator host, command line).
- Step 0 item 7.8: if row e2 changes the signatures of `decode_line` and `encode_line`, row e2 also adapts the five calls in `hbs_cli` tests (W-3); S2-C2's scope lists `hbs_cli`.

## 9. S2-C1 report: answers to the requests (2026-11-21)

Row a (`S2-C1\report.md`, "주도 세션에 넘길 요청" 1 to 13):

1. `ScopeSeg::parse` stays a real body (plan 3.1). The removed line of `hbs_schema/tests/step/mod.rs` pinned a stage-1 limit ("a segment of a later contract" → `None`); it is accepted as a handover in the sense of W-4 and listed with them.
2. Accepted as written: `Dimension::Pack(TypeName)`, the shape of `with_units` (all packs in one call, both declarations refused, `UnitProblem` with the pack, the order of `hbs_schema.md` 4.6), `bit` as the base of data, no words for `Data` and `DataRate`, `TemperatureScales`, the arithmetic of `Tolerance::bounds` (4.7).
3. **A tolerance below zero** (absolute or ratio) is refused by `bounds` with a typed error of `QuantityError`; `bounds` never takes the absolute value and never swaps the ends. A zero tolerance gives two equal ends. S2-N1 adds the variant, the sentence of 4.7 and the test.
4. The value shape of `ValueType::Unit` (OD-45) is decided by row d2 (contract 24, where a type declares such a parameter). Until then `Value` has no variant for it.
5. Inputs to the S2-N1 brief: the widened product table and the two stage-1 table tests replaced by tests of that table; the temperature rule; `with_units`; `bounds` with item 3; removing `QuantityError::NotInThisStage` and `UnitProblem::NotInThisStage`.
6. 29a readings accepted: `FLOW_SEND_SLOTS`; the ordinary refusals before the stub on `Flow`; a full `Flow` queue answers `QueueFull`; an urgent notification uses an urgent send slot. The S2-C3 brief (unit i3, 29f) names `FLOW_SEND_SLOTS`.
7. `interfaces.md` 3.3 row 29: the lead adds `hbs_rpc` to the crate list at the merge. The text of 4.10 (notifications from the receiving side, the `Flow` lane, the receive order) goes to the document package S2-D2.
8. `move_lines` readings accepted (`hbs_text.md` 4.8): `usize`/`isize`; ends of lines and BOM stay; the case where one empty line and its id go; equal contents swapped count as a change. Which of `InvalidLines` and `Exhausted` wins when both hold is decided and tested by S2-N3. The G contract row S2-CGb2 converts from the kit's `u32`/`i32` and points to `hbs_text.md` 4.8 for the byte rules (item 10).
9. `EditError` stays without `#[non_exhaustive]` (C-5; widening is a W-3 change).
10. See 8.
11. `hbs_text.md` line 22 ("계약 28이 넓힌다") is corrected by S2-D2 (one line, the move is contract 13 widened by OD-35).
12. Scope files: accepted as the lead's omission. From S2-C2 on, every N contract and wave scope lists as `crate` entries the N crates that read the changed crates (W-1), including `hbs_testkit` where it reads them.
13. Noted: `hbs_cli` library tests need `hbs-peer.exe` built (`hbs_testkit`).

Row b (requests 1 to 14):

1. The 25 readings of `hbs_script.md` 30 are accepted, including the changed signatures, `tokens` answering the stub as a value until S2-N4a, `outline` real, `MAX_DEPTH = 16`, the `TokenClass` list and the colour mapping of 26.1.
2. Inputs to the G briefs S2-CGc2 and S2-G9: `ArgumentLine(Vec<Argument>)`, `Operand::Reference(Spanned<Reference>)`, `Start::primary`, the sixteen `TokenClass` variants (`NotInThisStage` goes with S2-N4a), `outline` is real, the six kinds `quick_fix` repairs (24, `QUICK_FIX_TITLES`).
3. The `fixtures/README.md` sentence on `fixtures/s2/errors/*.hbt` is corrected by row j3 as the report proposes (and `hbs_script::fixtures::DIAG_CASES` joins the table).
4. The positions of the design-6.9 corpus follow the files (`hbs_script.md` 27.4) in the stage-2 end document pass (section 7).
5. **`dut-value-missing` in `cycle.hbt`.** Row d1 writes the example's `ecu_a.dut.toml` and `ecu_b.dut.toml` so that the diagnostic arises as `hbs_script.md` 27.4 lists (for example `alive_id` in `ecu_a`'s `[var]`, and `ecu_b` with its own `[var]` without it), and reports the lines of design 14 that differ. Design 14 follows the merged contract in the stage-2 end document pass (section 7): until then the contract documents and fixtures are the norm.
6. Input to the S2-C3 brief (row h2): `boot.diag` holds the three lines of `ERRORS_BOOT_SCRIPT_DIAG`; `path-needs-raw` assumes contract 24's `debugger@1` declares `load`'s `image` as an image type; `unresolved` is the type of line 6.
7. and 8. Closed by row c.
9. Input to the S2-C3 brief (row h1): `hbs_plan.md` records that `always-needs-window` and `empty-window` moved to `hbs_script` (OD-18) and how equal spellings in two crates are told apart.
10. Design 11 ("임의 깊이" → up to `MAX_DEPTH`) and the new kind names of design 6.9 go to the stage-2 end document pass.
11. and 12. Inputs to the S2-N4a and S2-N4b briefs: the stub tests of `hbs_script/tests/s2_surface` are theirs to rewrite; S2-N4a's `crate` entries are `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_sim`, `hbs_cli`, `hbs_record`.
13. See row a 12.
14. Accepted as a stated limit (the neighbour line is hand-written, not tested to be of the kind's form).

Row c (requests 1 to 6):

1. The builder rules are accepted. Input to the S2-C2 brief: each of rows d1, d2, d3, e1 converts, under W-3, the literals of its own crate (src, `src/fixtures`, tests) and the downstream src and `#[cfg(test)]` literals it breaks, and adds new members to the builders as "not declared"; a row that turns a member into an `Option` keeps the builder's arguments.
2. The two stage-1 expectations that change with S2-N4a (`hbs_bench/tests/model_findings/mod.rs`, the case `main.output == on for 1 s`; `hbs_plan/tests/cases/mod.rs`, `only_the_cases_of_later_forms_have_script_findings`) are changed by S2-N4a: its scope gets exactly those two files as extra paths, and the brief lists them as handovers like W-4 (the case name follows the new answer).
3. The W-4 sentences of the documents go to the rows that own them: row d1 (`hbs_bench.md`), row d2 (`hbs_catalog.md`), row h1 (`hbs_plan.md`), with the lines the report lists.
4. `dependencies.md`: `proptest` gains `hbs_files` as a user (lead, at the merge).
5. The seven open items of `hbs_cli.md` 19.7 are decided by the lead when the S2-N5 brief is written.
6. See row a 12.

## 10. Document lines granted to wave packages (2026-11-21)

- Wave packages do not edit `docs\` (plan 7.2), except these lines, which record a decision of section 9 next to the code that implements it: S2-N1 (`hbs_schema.md` 4.7, the open-question row on a tolerance below zero, and the stage sentences of 2.1 and the stage table), S2-N3 (`hbs_text.md` 4.8 and line 22 of section 1; this replaces S2-D2 in section 9, row a, item 11).

## 11. S2-C1 review (2026-11-21)

The review (`S2-C1\review.md`, 수정 필요) is judged in `S2-C1\fix.md`: F1, F2, F4, F5, F6 and contract problem 3 (as F8) accepted for one fix round; F3 deferred to S2-C3 (h1, i2); F7 accepted as reported. Decisions that go with it:

- **Frozen record paths (F2).** `ScopeSeg::parse` stays a real body (plan 3.1). Every reader of a frozen line keeps its stage-1 answer: a record path takes only the four segments of `hbs_record.md` 4.1, others are refused as in stage 1. Contract 29c (S2-C2 rows d3 and e2) widens record paths together with `hbs_record.md`. A frozen bundle's readers change only through the contract that widens the bundle (ADR 0028 rule, `interfaces.md` 5).
- **W-4 document sentences** are corrected by the fix round (scope widened to `hbs_plan.md`, `hbs_catalog.md`, `hbs_bench.md`); this replaces section 9, row c, item 3 and the matching bullet of the S2-C2 brief.
- **`hbs_text.md` line 22** is corrected by the fix round (F4); this replaces the S2-N3 part of section 10.
- **Review contract problem 6.** Acceptance 3 of S2-C1 asked for a byte comparison of the design-6.9 error corpus with the design; the design holds no file text for it. The corpus is checked by the diagnostics it gives (`hbs_script.md` 27.4) and the README says so.
- **`#[non_exhaustive]`.** `QuantityError`, `EditError` and `hbs_rpc::ErrorKind` stay without it (C-5).

## 12. S2-C1 fix round (2026-11-21)

The fix commit `bd973a6` was read by the lead (no re-review, ADR 0026): F1 moves the body of `request_in` unchanged into `Core::request` and tests the refusal order and that no refusal spends an id or a pending slot; F2 adds `record_segment` in `hbs_wire` (only the four segments of `hbs_record.md` 4.1) with a test; F4, F5, F6, F8 as `fix.md` asked. Accepted. Its requests:

1. **Record path segments in writing.** The line writer writes any `ScopeSeg`; the frozen reader refuses the three new ones; no producer makes such a path yet. Contract 29c widens writing and reading of record paths together with `hbs_record.md` 4.1 (S2-C2 rows d3 and e2). No change before that.
2. **`hbs_plan.md` 13, item 20 (`empty-window`)** stops being true when S2-N4a makes `expect … for D` a typed line. S2-N4a corrects that sentence (one sentence of `hbs_plan.md`, granted in its scope).
3. **`hbs_plan.md` 9, "`+-`, 문자열 … | 계약 22"**: left to row h1 (contract 25), which owns `hbs_plan.md`.

## 13. S2-C2 beside wave 1a (2026-11-21)

S2-C2 and wave 1a (S2-N1, S2-N3, S2-N4a, later S2-N2) start on the same main (`f216108`). Their scopes are disjoint except two test files that both may touch: `crates/hbs_plan/tests/cases/mod.rs` and `crates/hbs_bench/tests/model_findings/mod.rs`. S2-N4a changes in them only the two named handover cases (section 9, row c, item 2); S2-C2 changes in them only literal and builder sites and does not touch those two cases. In `hbs_script`, S2-C2 owns `src/fixtures/**`, `tests/hbs_script.rs` and a new `tests/s2_scenarios/**`; S2-N4a owns `src/*.rs` and the other test folders and adds no module to `tests/hbs_script.rs`. The full gate after each merge catches a semantic clash between the two; a git conflict at the second merge is resolved by re-cutting the smaller package (lead.md 10).

## 14. S2-N1 report (2026-11-21)

- **A ratio tolerance on a centre below zero** (`-12 V +- 5 %`): the tolerance is the ratio times the magnitude of the centre, so `-12 V +- 5 %` is (`-12.60 V`, `-11.40 V`). A test of a negative rail must be writable; refusing it would hide a legitimate value. Section 9, row a, item 3 stands for the tolerance itself: a tolerance below zero is refused, the ends are never swapped.
- **A ratio tolerance on a temperature** (`20 degC +- 5 %`) is refused with a typed error: the zero of a temperature scale is a convention, so a percentage of it depends on the scale (5 % of 20 degC is not 5 % of 293.15 K). An absolute tolerance on a temperature stays allowed.
- Accepted: the third stage-1 table test changed with the two the document named (same handover); the wider stub sentences of `hbs_schema.md` S2-N1 corrected; the order of checks (dimension and conversion before the sign); two factor-1 units in a new pack dimension (`rpm`, `RPM`) are accepted as written, no rule is added.
- The fix round may also correct the stale `celsius` comment of `crates/hbs_schema/src/fixtures/mod.rs` with `hbs_schema.md` 13.1, and record in 14 the tests S2-N1 added. The stale comments in `hbs_plan/src/action.rs` and `hbs_simhost/src/text.rs`, and the diagnostic name for `TemperatureScales` at a limit, go to S2-C3 (rows h1, i2) with review F3 (section 11).

## 15. S2-N1 fix round (2026-11-21)

The fix commit `81a452f` was read by the lead: D1 (the ratio is a part of the size of the centre; the product's sign turned when the centre is below zero), D2 (`QuantityError::RatioOfTemperature`, raised before any number, `0 %` included), D3 (stale text) as `fix.md` asked. Accepted, with the name `RatioOfTemperature` and the wider lines of the section-2 code block and 2.1 that list the new variant. The words a diagnostic shows for it belong to contract 25 (S2-C3 row h1), with `TemperatureScales` (section 14).

## 16. S2-N4a intake (2026-11-21)

S2-N4a (`bd90bc9`) is accepted. The report was saved by the lead from the agent's final message.

- The readings 1 to 10 of its "설계 결정과 이유" are accepted: `depth-limit` lines do not join the chain (depth 17 and more is `indent-jump`); `Operand::Bare` is of class `Member`; `then` after a `for` value is not a unit; the words that end a value (17.5 item 3; `timeout` also after a source's argument values and a `call` source's first value, so `parse_condition("x == 5 timeout")` is the quantity `5 timeout`); a quoted run covering part of a piece makes no piece a value; heads are split by the first token; the `,` of `for each`; `start … as` takes no first value; the `line-invalid` range of `parse_condition`; diagnostics ordered by (range start, the order of the table of 20).
- **`hbs_script.md`** is brought up to date by **S2-N4b**, which owns the crate next: the readings above (17.5, 17.10, 18.2, 21, 26.1), and the sentences that still describe the state before S2-N4a (2, 3 to 7, 16.2, 23, 28, 29). S2-N4b's scope gets `docs/interfaces/hbs_script.md` for this (as sections 10 and 14 did for S2-N1 and S2-N3).
- The case name `later_forms_have_the_script_findings_only` in `hbs_plan`'s case list no longer fits its answer; row h1 (contract 25) renames it. `empty-window` from both `hbs_script` (structure) and `hbs_plan` (binding) is row h1's to tidy (section 9, row b, item 9).
- Inputs to the S2-N4b brief: the two stub tests of `tests/s2_surface`, and the tree generator and printer of `tests/properties/trees.rs`, reusable for the `format` property.
- **Sub-wave 1b** (S2-N4b) starts on the main that holds S2-N4a; it does not wait for S2-N2 and S2-N3, which touch neither `hbs_script` nor its surface (lead.md 3 allows a package once the packages it reads are merged; the full gate after each merge stands).

## 17. Wave packages keep their crate's document true (2026-11-21)

- From now on a wave package's scope includes its crate's description document (`docs/interfaces/<crate>.md`) for these lines only: sentences that describe a stub or a stage state the package ends, and the readings the package decided where the contract left a choice. Behaviour the contract states is not changed there; a contract difference is still stopped and reported. This replaces the one-off grants of sections 10, 14 and 16 for later packages and keeps documents true at each merge instead of waiting for the stage-end pass.
- S2-N3 (`c17605f`): accepted. The reading "both refusals → `InvalidLines`" is accepted. One documents-only fix round brings `hbs_text.md` up to date: 4.8 item 8 widened (a lone CR content also occurs on a CRLF line, `a\r\r\n`), and the stale stage sentences the report lists (head state, the code block's `NotInThisStage`, 2, 5, 7, 9).
- S2-N3 fix round (`0f0744c`, documents only) accepted. The stale doc comment of `crates/hbs_text/tests/line_move/mod.rs` lines 276 to 278 ("where number 8 names no case") goes to the stage-2 end tidy, or to the next package that touches `hbs_text`. The status of contract 13 in `interfaces.md` stays "골격 병합" (that column records contract states, not implementation).

## 18. S2-N2 review (2026-11-21)

The review (`S2-N2\review.md`, PASS at `1b6bf10`) finds three minor defects; none blocks the merge, all are follow-up candidates for the next package that changes `hbs_rpc` (or the stage-2 end tidy): F1 the served-side process test takes one event after the second answer, so it does not catch a notification that overtakes that answer (the unit test does; the report's mutation list over-claims it); F2 the test doubles `Recorded`/`Broken` of `server.rs` duplicate those of `rpc.rs` (AGENTS 10); F3 no test checks the refusal order of `request_in(Lane::Flow)` with the flow send lane full. The two readings are accepted: (a) the refusal order of `notify_in` on every lane is that of contract 10's `notify` (frame checks first); (b) `Server::notify` accepts after `InputClosed` until the output is closed, as `respond` does. Input to the S2-N15 and S2-N16b briefs: a caller that relies on the receive order drains `Events` without waiting once a response future is ready (example: the `queued` helper of `tests/transport/served.rs`).

## 19. S2-N4b intake (2026-11-21)

S2-N4b (`ff0c8f7`) is accepted. The readings 26 to 36 of `hbs_script.md` 30 are accepted, among them: a new diagnostic (a warning too) makes an edit `PlaceNotAllowed`; a title line keeps the spaces after its keyword; `AddArgument` on a `start … as h` line is refused; `InsertUses` placed after a leading comment can take that comment's ownership; a quantity whose standard spelling would read as another value keeps its written spacing. The property fix of `tests/properties/mod.rs` (`condition_parts`, expectations brought to 21, parser unchanged) is accepted.

- The record sentences of `hbs_script.md` 12 to 15 (`Unsupported`, `not-supported-yet` of contract 15) go to the stage-2 end document pass.
- Inputs to the G briefs (S2-G8, S2-G9): `edit` parses once more per edit, so the editor calls it off the foreground for large documents; lines moved by `MoveBlock` get new line ids (the edit plan is patches, not `TextBuffer::move_lines`); `EditPlan.reparented` names comment lines whose ownership changed and any edit may report it.
- S2-N5 (`hbs fmt`) can start: its brief decides the seven open items of `hbs_cli.md` 19.7 (section 9, row c, item 5).

## 20. `hbs fmt` open items and S2-N5 beside S2-C2 (2026-11-21)

- The seven open items of `hbs_cli.md` 19.7 are decided as the contract row proposed them: (1) the `run` argument rules of 3.3 with the usage line `사용법: hbs fmt <file.hbt>... [--check]`; (2) a new `UsageError` variant and one row of 8.1 for a file that is not `.hbt`; (3) each file on its own, the others still processed after a failure, the exit code the largest of the files' codes (2, 1, 0); (4) a failed save is code 2 with a row of 8 naming the path and the failing step; (5) `--check` writes one path line on stdout per file that would change; (6) a file given twice is processed twice, in order; (7) no warnings and no stage label. S2-N5 writes them into 19.
- S2-N5 runs beside S2-C2. S2-C2 adapts `hbs_cli`'s `load.rs`, `run.rs`, `link.rs`, `session.rs`, `output.rs` and their tests; S2-N5 changes only what `fmt` needs (arguments, the command branch, a new `fmt` module and its tests, the message table) and rewrites no other line of those files. A git conflict at the second merge re-cuts the smaller package (S2-N5).

## 21. S2-N5 review (2026-11-21)

The review (`S2-N5\review.md`, 수정 필요 at `714e30e`) is judged in `S2-N5\fix.md`: F1 (no test with a warning or a refused file's diagnostics) accepted; contract problem 1 accepted as **F4, major**: `hbs fmt` must not overwrite a file that changed on disk after it was read (data loss); it reports that file's failure (code 2) as the editor's save does with its compare step (ER-7); contract problem 4 accepted as **F5**: the no-command message `이 단계의 명령은 run 하나다` is false since `fmt` exists (honesty rule), so it and the stage-1 tests that pin it change now, with the stale lines of `hbs_cli.md`; F2 and F3 (minor) accepted for the same round.

- Deferred: the two save implementations (`hbs_cli/src/save.rs`, `hbs_workspace/src/disk.rs` `write_replacing`); one shared function in `hbs_files` is a contract change for both crates (candidate for the stage-wide review or the package after S2-C2 that touches `hbs_files`).
- Kept: the save-failure texts in 19.8 (S2-N5's placement), the 3.3 `fmt` row change, the supervisor's deletion of a passed case folder (the 10 000-line time is the report's one measurement).

## 22. S2-N5 fix round (2026-11-21)

The fix commit `cc8363d` was read by the lead (no re-review): F1 two process tests with a warning-only file and a refused file with an error and a warning; F4 a compare step first in `save.rs` (`SaveFailure::ChangedOnDisk`, code 2, nothing written), unit-tested with four mutations caught; F5 the no-command text `hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다` and the stale lines of `hbs_cli.md`; F2 the path line compared as bytes; F3 the dead branch removed. Accepted, with:

- the spelling `Missing { option: "<command>" }` for the missing command (the old `"run"` also said that `run` is the only command);
- a target that is gone at the compare step counts as changed on disk and is not created again (19.7 item 16): the bytes `fmt` would write come from a file the user deleted.
- Input to the S2-N16a and S2-N16b briefs: adding `check`, `plan` (and the wider `run`) changes the no-command text and its tests again.
- Input to the later save unification (section 21): both saves now begin with a compare step; they differ in the reference (bytes read here; the editor's last read or written bytes or a seen version) and in a missing target (not written here; written by the editor).

## 23. S2-C2 report requests (2026-11-21)

S2-C2 closed its seven rows at `55512b0`. The row closers could not write `report.md`; the lead assembled it from their final messages (row g's request 5): row g and the whole-package acceptance first, rows d1 to f as an appendix. The intake core gate (main's copy) passed. A trial merge with main `2aa0684` was clean (`hbs_cli/src/text.rs` and `hbs_plan/tests/cases/mod.rs` auto-merged, e2's request 7); the merged tree is branch `pkg/S2-C2m` in `n2` (section 24). The row requests are judged here; the separate review is section 24.

Accepted as written (the separate review checks them): d1 8 (`hbs_bench.md` 29, `hbs_files.md` 28), d1 1 second half (`desk3`'s `can1` and `bus` wiring), d2 1 (spellings, the `pair` rule, the twin forms, the OD-33 reading, row 21 of 22), e1 1 (`hbs_sim.md` 16 items 21 to 34, `hbs_bench.md` 5.4), e1 3 (the "not known" rule binds model conditions only), f 7 (`hbs_catalog.md` 23.12, `hbs_files.md` 29.6), g 4 (`demo-pack.md` 11: the pair `running`, no `parts_demo()`, the fixture names), g 6 (the scenario texts in `hbs_record.md` 16).

Decided:

1. **Bundle B `data` without `as`** (e2 2): refused with `NotOfType`. ADR 0028 D writes `as` beside every value of bundle B `data` that is neither a quantity nor a word; reading by the declared type would be a second form. Bundle A keeps its frozen reading.
2. **Bundle A Rust shape** (e2 3: `ArgValue::value: RawJson`, `ArgValue::kind`, `ValueOut::kind`): accepted under OD-9 (Rust surface, not bytes) while the frozen bundle A transcripts pass unchanged.
3. **A value whose unit the header does not declare** (e2 1 and 8): a record-side value that carries its text. The type belongs to `hbs_record` (contract 29c), not to `hbs_schema::Value`. S2-C3 adds it and corrects `hbs_record.md` 4.5; until then `hbs_wire` keeps `WrongType { field: "unit" }`. Needed before S2-N12.
4. **`Value::Unit(Unit)`** (d2 2): S2-C3 adds the variant to `hbs_schema` (contract 14 widened) before S2-N9a.
5. **Record spelling of `Value::Path` and `Value::Role`** (d3 5): S2-C3 adds them to the `as` list (contract 29) before row j1 writes `s2_flash`.
6. **Header members** (d3 4, f 3): the selection as written (OD-66 (a)) and the image hashes (design 7) go into the record header; S2-C3 adds them (row i3 with the run input, contract 50). The run input digest keeps the lines of plan 3.5 (no image line); the header's image hashes name the images. The rule for a file that is in both `dut` and `listed_dut` is contract 50's (row i3).
7. **Defaults a type declares** (e1 2: `mask` of `probe.read32`): the plan's binding fills them (contract 25, row h1), with their origin, so the guard and the record see the value sent. The world never fills them.
8. **A model condition that reads an event** (e1 4): the diagnostic (`operand-not-allowed`, annex B D-3.6) belongs to contract 25's checks, which have the registry (rows h1, h2). The world keeps `UnknownName`.
9. **`boot.hbt` is not simulated** (e1 7): the `debugger@1` twin gets a `reset` entry (contract 24 change: the type file, `std.txt`, the `hbs_catalog` fixture and document), so the simulated run of design 14 ends with code 0. Design 14 stays. Only `boot.hbt` calls `probe.reset`, and no record of S2-C3 is of `boot.hbt`, so the change is its own small contract package **S2-C4**, cut after S2-N6 merges (both touch `hbs_catalog`) and merged before S2-N10 starts.
10. **`ImportRead::PathForm` and `Unreadable`** (d1 3): row h1 gives the plan input a way to carry them so they show as diagnostics at the import line; nothing is dropped.
11. **Skip rule** (d3 1): S2-N11 changes the two `Skipped` rows of `no_test_is_3_and_the_weightless_words_are_0` as a handover in the W-4 form; its brief names the test.
12. **The word for `PackState::ProductUnverified`** (f 1): `제품 자리(미검증)`, added to the pack-manager row of `ux.md` 3 and the open row of `ux.md` 10 by the next package that edits `ux.md` for packs (the G contract row b, S2-CGb3).
13. **Two `PackPlace` types** (f 4): kept; contract 50 converts when it writes the header. No manifest change.
14. **Engine keyword titles and help** (f 2): the lead writes the texts into the S2-CGb3 brief (completion needs them); the keyword variant of `CommandKind` is added there.
15. **The std pack licence** `LicenseRef-hbstudio` (d2 7): a placeholder; the owner's question goes to the stage-2 end list.
16. **Handover gap after S2-N6** (d2 5): no reordering. The briefs of S2-N9a, S2-N10 and S2-N14 list the new members each starts to honour; until then only tests reach them. The stage-wide review checks that none is dropped silently.
17. **`wire-keys.txt`** (e2 6): after the merge the lead adds the keys of bundle B and record part B, then drops any name the full gate shows to be a legitimate key elsewhere.
18. **The example `demo.speed`** in `crates/hbs_schema/src/unit.rs`, `hbs_schema.md` 4.6 and `hbs_catalog.md` 16.4 (g 1, proof rule L-7): S2-C3 changes the `hbs_schema` two (with `Value::Unit`), S2-C4 the `hbs_catalog.md` one.
19. **Part 3a review**: S2-C3's separate review (section 8) is one review of the whole package after its last row. Part 3a (row h1: `hbs_plan` and literal adaptations in `hbs_engine` and `hbs_cli`) merges on the intake checks and the core gate; the review reads h1 with the rest.

Routed to briefs:

- **S2-C3**: d1 6, f 5, g 3 (`fixtures/README.md`, row j3); d3 2 and e2 4 (rows of `hbs_cli.md` 8: the two `FoldError` messages, `StoreError::NotInThisStage`, `WireError::NotInThisStage`, row i3); e2 4 (row i1: `ratings_from_wire`, `groups` from `Endpoint::groups`; row i2: `ratings_to_wire`, `of_bundle_b` and `handle`, the two `premises` tests); e1 8 (inputs to row j1); g 2 (`parse(&document_<id>()) == script_<id>()` for the seven files); g 7 (how a test the selection leaves out shows in the record); g 8 (the step "Window end without a watermark" under B16 (c): row j1 changes it if the simulation cannot produce it, and says why); d3 7 (`MAX_SCOPE_DEPTH` against the deepest plan `MAX_CALL_DEPTH` allows; also S2-N11).
- **S2-N6**: f 6 (`build(parts_two_dimensions(), ..) == registry_two_dimensions()`); e1 3 (narrow the sentence of `hbs_catalog.md` 16.8).
- **S2-N7**: d1 4 (the four stage-1 tests as a handover; `ecu_b` stays unreadable for the stage-1 load until S2-N16a); e1 6 (three tests); d1 7 (the 22 kind names each produced by a test).
- **S2-N8**: d1 5 (`hbs_files/tests/skeleton` becomes behaviour tests).
- **S2-N10**: e1 5 (`crates/hbs_simhost/src/text.rs` in its scope; the tests listed).
- **S2-N12**: e2 5.
- **Stage-end document pass** (section 7): d1 1 (design 14 lines and the `hbstudio.toml` example), d2 6 (design 3 and 14 type excerpts), e1 9 (design 14's model).

## 24. S2-C2 review (2026-11-21)

The review (`S2-C2\review.md`, 수정 필요 at `55512b0`; six row-sliced reviewers and one combiner that re-read every finding at the commit) finds no blocker, six majors (F1 to F6) and twenty-five minors. Judged in `S2-C2\fix.md`: all six majors and twenty-three minors are accepted for one fix round, with two contract problems promoted to defects: problem 1 as **F33** (`find_project` refuses a relative path with a visible error; contract 50's caller makes the path absolute) and problem 8 as **F32** (the `ratings` wire form is the element form `{ kind, min?, max }` of OD-D-10 (a): fixed field names, no data value as a key). Problem 5 (which place a discovery problem belongs to) goes with F1.

- **Where the fix round runs.** On `n2`, branch `pkg/S2-C2m`: main `2aa0684` with `55512b0` merged by the lead (no conflict, the core gate passed on it). The fix is written and tested against the bodies that main already has (S2-N1's `with_units`, S2-N4a/b, S2-N5). The scope file's `base` becomes `2aa0684`; every changed path since then is inside the package's scope. The lead merges the fix head into main (the merge of the branch carries `55512b0`).
- **Not accepted here:** F15 (`hbs_schema.md` 586, outside the scope) goes to S2-C3 row h1. F23: S2-N8 removes `PlaceProblem::NotInThisStage` (its scope gets that variant's file in `hbs_catalog`).
- **Contract problems decided without a fix:**
  - 2: the stage-end document pass that changes design 14 also changes the `hbs_bench` tests that compare its blocks (`tests/example`, `tests/ecu_a_model`); its scope lists them.
  - 3: S2-CX may change the path column of `std.txt` and the three tests that compare it (paths only; content digests unchanged). W-5's "no test names the staged path" is read as "after S2-CX".
  - 4: e2's changes to `hbs_wire/tests/pin`, `tests/transcripts` and `hbs_simhost/tests/premises` are accepted: the contract surface (annex C 3.2.2, `Method` with thirteen variants) forced them, the expected error kinds and bytes are unchanged. Acceptance criterion 2 is met with that note.
  - 6: `Verb::typical` (annex B D-3.1) is accepted over the plan's `Timing::typical`.
  - 7: `safe-word-unknown` in `hbs_catalog` and in contract 25: row h1 tells the two apart as with `empty-window` (S2-C3 brief).
  - 9: where `with_units` problems of a record's header go (store, `read_run`): the S2-C3 29c unit decides it with the text-carrying value (decision 23 item 3).
  - 10: the arithmetic of `MAX_SCOPE_DEPTH` against nested group calls (about 15 + 8 × 15 scopes; the compile-time assertion of row f compares other quantities) goes with decision 23 item 5 to S2-C3's 29c unit.
  - 11: S2-C3's scope holds `hbs_record.md`; row j1 keeps section 16 true when it amends a scenario text.

## 25. S2-C2 fix round (2026-11-21)

The fix commit `33dbc98` on `pkg/S2-C2m` (five unit agents and a closer, 56 paths) was read by the lead (no re-review) and passes the core gate with main's copy. Every accepted defect is fixed, none disputed. Accepted, with these readings:

- **F32** the `ratings` object keeps its frozen stage-1 shape (an object, `"ratings":{}` in the frozen transcripts) and holds the elements `{kind, min?, max}` under the member `items`; an empty `items` is refused, two elements of one kind too. `ratings_from_wire` answers `Received<Vec<Rating>>`.
- **F6** the one W-1 exception left is `encode(decode(x))` of a received `Invoke` with non-standard escapes (it now gives the received bytes back); no product path re-encodes a received `Invoke`. `hbs_wire.md` 17.5 names it.
- **F33** `find_project` also refuses an absolute path with a `..` segment (`ParentSegment`): the walk would leave the folders that hold the file on disk.
- **F1** the content errors carry place, range and excerpt; `DiscoveryProblem::FolderName` is gone (the manifest decoder already reports `name-mismatch` on the `id` value, so one fault showed twice) and with it `PlaceProblem::FolderName`. The load problems of `hbs_catalog` (`PartProblem::NotToml`, `Manifest`, `Findings`) carry no excerpt because a part holds no file bytes (`hbs_files.md` 16.1, last row). **Decided (request 3): way (a)**: the parts carry the bytes of their manifest and type files, so a load problem shows its excerpt (annex B D-2.3, ACC-2.3). It is a contract change of `hbs_catalog` and `hbs_files`; it goes into **S2-C4** with the `reset` entry (section 23 item 9), cut after S2-N6 merges and merged before S2-N8 starts.
- **F2** `debugger.power_on` takes a `voltage` argument bound to the limit kind `voltage`, so the role's `feeds` rail checks it (design 3). The hold it makes is not released at scope end or run end: no safe position sends `power_off` and the type has `leave`. `hbs_catalog.md` 16.3 names the exception. **Decided (request 4):** S2-C3 row i1 (contract 29d) states the rule that lowers target power turned on by a non-safe action at scope end and run end, or names it as an item of the stage-3 safety gate; it may not stay unnamed.
- **F10** `supply.clear_trip` and `relay.pulse` join their pairs (`output`, `contact`): they make holds the role's safe action releases.
- **F9** a new finding kind `chain-empty` (error, structure) for `resolve_profile(&[])`.
- **F30** the demo's level `expect` in a window gets `for 200 ms`; the scenario passes the static checks without a warning (decided against contract 25's text by reading; row h1's plan fixture is the final answer).
- Request 1: the lead adds `items`, `min`, `max` (with the keys of section 23 item 17) to `wire-keys.txt` after the merge.
- Request 5 (inputs to S2-C3 rows i1, i2, i3) is written into the S2-C3 brief. Request 6 (`hbs_sim.md` 26's test list) is left to S2-N15. Request 7 (what a second change of `debugger.type.toml` drags along) goes to the S2-C4 brief.

## 26. S2-C2 merge: the full gate breaks one G crate (2026-11-21)

The fix head `33dbc98` merged into main as `e667866`; with the registry and `wire-keys.txt` commit `78149aa` (twenty keys of bundle B and record part B; the scans stage passed with 107 key names) the full gate fails at clippy: `crates/hbs_workspace/src/settings.rs:527` matches `TomlError::Syntax { range, detail }`, and row d1 added `excerpt` to that variant. No core gate of S2-C2 builds a G crate, and the trial merge in `n2` ran the N crates only. It is the only use of the widened `hbs_files` surface in the G crates.

- **S2-C2f** (G lane, `g1`, scope `crates/hbs_workspace/src/*.rs` with the four G readers as `crate` entries) makes the smallest change; main is not pushed until it merges and the full gate passes.
- **Order.** lead.md 10 holds the next wave until the full gate passes. Here the break is one pattern in one G crate, and no N package builds a G crate: S2-N6, S2-N7 and S2-C3 start now on `78149aa` (their core gates build N crates only, which the trial merge's core gate passed). S2-CGb2 (`hbs_workspace`) waits for S2-C2f. If the full gate after S2-C2f shows another failure, the N packages are held where they stand.
- Lesson for later contract packages that widen an N surface the G crates read (`hbs_files`, `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`): their scope lists the G readers as `crate` entries, or the lead runs the full gate on the trial merge before the merge.

## 27. S2-N7 intake; S2-C4 widened (2026-11-21)

S2-N7 (`dd5c29f`, `hbs_bench`) is accepted: the twenty-four readings of `hbs_bench.md` 30; a chain whose links do not hold has no value and one `extends-needs-chain` (request 2; no product path makes such a chain); a role whose type the driver does not offer is `TypeNotOffered` (3); a control character in a channel name refuses the fingerprint like one in an identity note (4, section 30 is enough); the split reading of model conditions (5); the two test files outside the handover list, forced by removing the stage variants (6). Request 7 goes to the S2-N8 brief (a chain is read layer by layer with `decode_dut_layer` and resolved with `resolve_profile`; a layer's findings are ranges of that layer's file and `resolve_profile`'s of the leaf file, so each excerpt is built from its own file's bytes; the demo files read with a unit table that has `rpm`).

S2-C4 grows by two items from `S2-CG\decisions.md` 21: the app-places function of `hbs_files` (OD-43 (a), known-folder features of `windows` in the `hbs_files` manifest and `Cargo.lock`) and the four patch rules (a) to (d) written into `hbs_files.md` 21. S2-C4 is the one package that touches `Cargo.lock` while it runs.

## 28. S2-N6 intake; S2-C4 widened again (2026-11-21)

S2-N6 (`7ab140b`, `hbs_catalog`) is accepted with the twenty readings of `hbs_catalog.md` 24. The requests:

1. **An emit field that reads a word of its enumeration before a variable** (reading 4; the std `supply` trip rule writes `cause = "ocp"` where `ocp` is also a state variable): accepted as the rule, way (a): S2-C4 writes it into 16.6 as a contract change (the field's declared type decides; a word of its enumeration is that word). The std file stays.
2. **Line numbers of `group_command`** (23.6 promises 1-based line numbers; the signature has no document): S2-C4 changes the surface so the caller gets them (the document as an argument, or line ids the caller maps); before contract 25 (S2-C3) and contract 27 (S2-CGb3) call it.
3. **A group line whose range or default has no value** (a `$dut.…` reference, a unit not in the table, a quantity without a unit): S2-C4 adds a `GroupCommandError` variant that carries the line and the finding; `NotAGroup` stays for what it says.
4. The readings are accepted (the stage-wide review reads them).
5. `tests/std_stage_one` is gone (S2-N6's `std_decode` replaces it); the S2-C4 brief's drag-along list changes: a `reset` entry changes `std_debugger_v1()` with the file so `std_decode` and `build` pass.
6. The hand-computed digests are checked by `hbs_files` (accepted).
7. S2-N8 removes `PlaceProblem::NotInThisStage` with the head sentence of `hbs_catalog.md` and the comment of 23.1.

The handover gap of section 23 item 16 is now real: `decode_type` gives reading arguments, defaulted arguments, group members, events and the new twin forms; `hbs_sim` refuses the new twin forms (`NotInThisStage`), `hbs_plan` refuses positional safe forms and `BySafeSide` (`not-supported-yet`); the rest is unknown to its consumers until S2-N9a, S2-N10, S2-N14, whose briefs list them.

## 29. S2-C3 row h1 (part 3a) intake (2026-11-21)

Row h1 (`5578b90`: contract 25's IR, `render`, the ten `.plan` texts, `Value::Unit` in `hbs_schema`) is accepted for the part-3a merge with its deviations 1 to 10 (`hbs_plan.md` 15 items 26 to 43). The requests:

1. The engine answers a contract-25 form with `ContextMismatch` (`hbs_engine/src/fit.rs`, `later`); row i1 makes it `NotInThisStage` and writes into `hbs_engine.md` that the engine lowers a plan to its stage-1 shape (request 9).
2. **Lines of pack groups.** Accepted as row h1 built it: `PlanInput::pack_groups` carries the group command files and the loader passes them (S2-N16a for `hbs cli`, the G analysis of row b). The registry keeps `CommandDef` only; the pack files stay the one source.
3. **`stimulus_unconfirmed` and `left-held`** (`hbs_plan.md` 3.6, 4.13) are accepted. The warnings they give (`suite` line 17 `left-held`; `stream_faults` line 38 and `demo_fan` line 16 `stimulus-unconfirmed`) are expected diagnostics: row h2 writes the check section to match, row j1 writes the records with them, and `demo-pack.md` 3.7 (which says the demo has no diagnostic, S2-C2 F30) is corrected by row j1 (the S2-C3 scope gains `docs/interfaces/demo-pack.md`).
4. Input to the S2-N9a brief: the handover that removes `always-needs-window` and `empty-window` from the binding changes three stage-1 tests (`tests/cases`, two cases; `tests/kind`, `KINDS`).
5. Acceptance split: S2-N9a closes nodes, roles, slots and binding diagnostics; S2-N9b the static-check diagnostics (`left-held`, `stimulus-unconfirmed`).
6. Inputs to row h2: the stage-2 twins of the stage-1 plan fixtures carry `effective_period`, `needs-hold`, `energize-unset`; the check section of 4.13 agrees with item 3.
7. **Line-head keywords of the completion table**: decided with the engine keyword titles in the S2-CGb3 brief (section 23 item 14); `completion_cases()` gets that case then.
8. Input to row j3: `fixtures/README.md` lists the `.plan` files, `completion_cases()` and `plan_every_form()`.
10. The bounds are accepted: `MAX_REPEAT` 1 000 000, `MAX_LOOP_DEPTH` 8, `MAX_EACH_VALUES` 1024, `MAX_PLAN_NODES` 65 536, `MAX_CLOSURE_FILES` 64; `$dut.image.<name>` is the path the profile wrote (`Value::Path`).

## 30. S2-C4 stopped at its gate (2026-11-21)

S2-C4's first run committed `6ccb9a2` with `gate=FAIL`: `crates/hbs_sim/tests/premises_s2/mod.rs` pins the `debugger@1` twin without a `reset` entry, outside the scope. Two comments in `hbs_bench` product source (`src/dut_file.rs` near 404, `src/project.rs` near 152, written by S2-N7) name the demo pack against proof rule L-7 (`demo-pack.md` 5); the third finding (`hbs_schema/src/unit.rs:31`) is already fixed on main by row h1. The scope gains those three paths and `crate hbs_bench`; the same worktree finishes the package (lead.md 7, a blocked run is resumed after the question is answered).

Accepted with it: the `reset` twin entry without a wider twin form (a state variable `reset_mode` and two twin rules that turn `halt` and `run` into `halted` and `running`; writing `state = {mode}` directly would put a word outside the `state` list into a reading); the file bytes carried with the load problems as well as `TypeFilePart::text`; `group_command` taking the `&TextDocument` with `GroupCommandError::Param` and `NotInDocument`; `app_places(executable)` with `SHGetKnownFolderPath` (no flags, nothing created) and the product pack place `executable.with_file_name("packs")`. Inputs to briefs: the new `group_command` signature (S2-N9a, S2-CGb3), the loader rules of 29.1 and the patch rules of 21 (S2-N8), the two `reset` rules and `hbs_sim.md` 13.9 row 13, 13.14 rows 9a to 9d (S2-N10), `app_places` (S2-G3b, S2-N16a).

The finishing run (`f0574a8`) adapted `premises_s2` to the whole hand-built `reset` rules and changed the two `hbs_bench` comments to `acme.chamber` and `supply`; its update of `demo-pack.md` 5 (the search result at S2-C4's commit) is accepted. The first run's own `report.md` was overwritten by the lead with that run's final message before it was committed (the lead now looks at a report file before saving one); the finishing run's report covers both runs.

## 31. S2-C3 rows h2 and 29c (2026-11-21)

Row h2 + 29c (`75c8efa`) is accepted: the 35 check cases with pass, fail and `.diag` files, the two check profiles, the corpus `.diag` files and `boot.messages`, five stage-2 twins of the stage-1 plan fixtures (the other four stay true unchanged), and the 29c widening (`LineValue`/`LineQuantity`/`LineLimitNote` with `UnknownUnit { value: Decimal, symbol }`, `ValueKind` with `Path` and `Role`, `Header::selection` and `Header::images`). The requests:

1. **A model condition that reads an event** (section 23 item 8): `build` has no model, so it is a **preflight** refusal (contract 25's `preflight` has the model) with the model file's range; S2-N9b writes its case. `vendor-action` stays without a case while OD-44 (c) is open.
2. **The four corpus lines outside design 6.9** (`boot.hbt` 6 `role-undeclared`; `left-held` at `boot.hbt` 11 and 15 and `cycle.hbt` 8) are accepted: the rules give them. The stage-end document pass aligns design 6.9's list and its `(12행)` with the corpus (`(6행)`).
3. **Owner of the message texts.** `boot.messages` (design 6.9's texts) is the norm. S2-N9b brings `hbs_plan`'s binding texts to it and also the three script texts (`tab-in-line`, `window-not-attached`, `orphan-indent`), with its scope granting `crates/hbs_script/src/kind.rs` for those texts only. Before S2-N16a.
4. The eleven readings of `hbs_plan.md` 4.13.7 are accepted; S2-N9b moves them into section 15's table and points 12.1, 12.2 and 13.3 to 4.13.6.
5. and 6. To row j3 (given in its run) and to the S2-N16b brief (`a_peer_faults` stderr gains `left-held` with the stage-2 std pack).
7. `tests/skeleton`'s file list gains `fixtures/checks.rs`: S2-N9a.
8. `wire-keys.txt` gains `selection`, `tests`, `tags`, `images` after the part-3b merge (the full gate tells whether one is a legitimate key elsewhere).
9. **`MAX_LOOP_DEPTH` counts the depth of the expanded plan across calls**, so the deepest plan is 18 scopes and `MAX_SCOPE_DEPTH = 64` holds. S2-N9a writes it into `hbs_plan.md` and tests it; S2-N14 (`hbs_engine` sees both crates) asserts `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH` at compile time.
10. **Record and wire spelling of `Value::Unit`**: `as: "unit"` with the unit's symbol as the value text. S2-N12 implements it and corrects `hbs_wire.md` 16 row 28 and `hbs_record.md` 14 row 39.
11. Into the S2-N12 brief: the handover of `hbs_wire/tests/lines` `a_value_is_a_quantity_of_the_product_table_or_a_word` (`Volt`, `v`, `mV2` from `WrongType` to `UnknownUnit`, the empty symbol unchanged); the header reader keeps `units` as written; the refusal tests of `tests/line_values` become body tests.
12. `hbs_run_store.md` 13 row 14 is aligned by S2-N13.
13. Accepted: `path` and `role` in the one `ValueKind` table (so they also stand for `as` in bundles A and B); `images` holds only the images that were hashed; `selection` is not an `Option` (empty is no selection); `demo` → `alpha` in the test module of `hbs_run_store/src/units.rs`.

Rows i1 and i2 stopped before their close: unit i1 added `EngineError::NotInThisStage`, which breaks the exhaustive `match` of `hbs_cli/src/text.rs` (`engine()`), outside its unit paths. A new run of the same workflow closes rows i1 and i2 (the closer adds that arm, in the package scope) and goes on with i3, j1, j2, j3; the units' reports are kept in `S2-C3\units-i1-i2.md`.

## 32. S2-N8 intake (2026-11-21)

S2-N8 (`bfc4dc8`, `hbs_files`) is accepted with the twenty-one readings of `hbs_files.md` 31 (among them: a patch's tree check is a re-parse, `parse_toml(source) == tree`; inserts and removals are taken only in the root table and header tables, so a dotted key's pair or an inline table is `NotATable`; discovery follows no link; a place that is `TooMany` gives no pack; `read_exact` serves both `read_import` and `load_registry`). The requests:

2. **A project without `.hbstudio\packs`.** The caller gives the project pack place only when that folder exists (S2-N16a for `hbs cli`, the G analysis of row b); a missing product place stays a registry problem. No contract change.
3. **An integer outside i64 in a patch.** The caller's duty: `Settings::set` checks a value against its key's type and bounds before patching (the settings keys are small integers). No `PatchError` variant.
4. The sentence of rule (c) in `hbs_files.md` 21 ("the file still ends without a line ending") is not true when the line before is blank: the stage-end document pass rewrites it to "the line and one line break before it are removed".
5. The three extra ELF refusals (load segment data outside the file, `PN_XNUM`, a program header entry shorter than the header) are accepted.
6. Inputs to the S2-N16a and S2-G3b briefs: discovery follows no link; a `TooMany` place gives no pack; `CaseMismatch::on_disk` is the written path in the disk's spelling; a settings key a patch inserts or removes stands in the root table or a header table.

## 33. S2-N10 intake (2026-11-21)

S2-N10 (`9186f4a`, `hbs_sim`) is accepted with the readings 35 to 49 of `hbs_sim.md` 16. The requests:

2. **A twin argument or literal of `ValueType::Unit`.** In stage 2 a twin refuses it (`Rejected`, the reason named, `hbs_sim.md` 16 item 37). Only `console@1`'s derived event `number` declares a unit-typed input and no stage-2 scenario uses it; the stage-wide review takes it up again.
3. **A model condition without a field** reads the field named like the reading (`hbs_sim.md` 4.3); `Reading::default_field` is for events in script conditions (`can`, `debugger`); no std or demo level has one. The stage-end document pass aligns the sentence of `hbs_catalog.md` 16.1.
4. Stale sentences outside the scope (`hbs_bench.md` 5.3 on `twin_forms`; `hbs_catalog.md` 18's `hbs_sim` row and 22 row 20 on `SimError::NotInThisStage`) go to the stage-end document pass.
5. Inputs to the S2-N14 and S2-N15 briefs: `World::new` can give events from the choice at time 0 (an unconditioned model `emit`); a waiting block counts among the change instants of `next_event_time` and `advance`; the host drains events at every call and change instant so the event queue stays under 65 536.
6. **Procedure.** The agent once ran cargo through Git Bash (AGENTS 6) and used the session scratchpad for its mutation tools, where an old folder of stage-1 work (`mut\backup`, 2026-11-20) was moved and put back; no running package uses it, and the commit holds only the package's paths. The workflow's agent text now says that temporary files, mutation tools and backups stay under the agent's own worktree `target\`, and that cargo runs from PowerShell.

## 34. S2-C3 rows i1, i2, i3 and the blocked row j1 (2026-11-21)

Rows i1 + i2 (`4c43f09`) and i3 (`cd78b77`) are accepted with their readings (`hbs_engine.md` 16.22, `hbs_sim.md` H20 to H35, `hbs_cli.md` 20.15 and 21.8, among them: the header's `registry` is the registry content digest and the type-set digest stays in `initialize`; a file in both `dut` and `listed_dut` is listed in each place; the abort-path safing order is the stored safe plan's; registry problems show as lines and do not stop a run or count in `check`'s exit code, because the unread user place is a problem in every stage-2 run). Row j1 (`c54888f`) wrote `demo_fan_limit` and record part B's `variants.lines` and stopped on three contract questions. The answers, written by a new row **j0** of S2-C3 before j1 goes on:

1. **A role whose type has `per_channel = false`** (j1 1, i1 4, i2 Q3, i3 4; it blocks seven records). Not a made-up channel `1`. The single channel of such a device is named by its endpoint id; the open answer, the safe plan, `device.safe` and the record keep their frozen shapes with that name. Contracts 29d, 29e, 29c and 50 write the rule; `per_channel = true` is unchanged.
2. **The lines `s2_flash` needs** (j1 2, i1 3): the identity read and its cause, the error spellings and members of the stage-2 guard refusals (no group, outside the region, no image fact, identity mismatch with both values, identity not verifiable with its cause), a refused read, and the line that says a run stopped on an identity mismatch: contract 29c names them (row j0).
3. **`pair`** (j1 3): a role that only tests outside the selection use is not opened; a file with no selected test runs nothing (no file setup or teardown) and the record shows it as such. Contracts 50 and 29d write it (row j0); row j1 writes the record.
4. The new fault of `stream_faults`' sixth step (a `commanded_unconfirmed` item `"QUIET"` inside the window) is accepted.
5. **The selection reaches the engine** (i1 5, i3 2): contract 25 gives `RunnablePlan` the selected tests (row j0).
6. **Simulator unit table** (i2 Q1): way (b): the simulator gets the run's pack unit declarations as one input, the same list the record header carries (`PackUnit { pack, unit }`); `hbs_sim.md` 18.1 and the launch arguments say how (row j0). The registry gives the selected packs' unit declarations with their pack (i3 3: an accessor of contract 26 in `hbs_catalog`, row j0).
7. **A rating refusal is a device refusal** (i2 Q2): the world answers it with its own reply, distinct from an argument refusal, so it becomes `outcome rejected` / `device_rejected` (contract 24 change in `hbs_sim`, row j0; the body exists since S2-N10).
8. **Subscriptions** (i1 8, i2 Q4): a subscription to a stream the twin does not produce is refused `unsupported` (it cannot be simulated); a subscription to an event reading follows annex C. Only the last message of a split instant carries `through` (H27). `hbs_engine.md` 16.14 is aligned with `hbs_sim.md` 21.2 (row j0).
9. **A preflight refusal in the record** (i3 1): contracts 25 and 29c give the refused line's diagnostic a layer and kind spelling for preflight and say what stands when a `Refusal` has no source (row j0).
10. `hbs_record.md` 5.4 gains `credit_exceeded`, `subscription_unknown` and `stream_budget` (i3 6); `hbs_engine.md` 16.21's stale sentence is tidied (i3 7) (row j0).
11. **arch-3** (whole-record fold, i3 5): deferred to stage 3 (recording on a bench makes long records real); stage 2 runs are simulated and short. It goes on the BOARD's stage-3 list.
12. To briefs: S2-N11, N12, N13, N14 each remove their `NotInThisStage` variant with its `hbs_cli/src/text.rs` arm and the 8.3/8.4 row (i3 8); the handover lists of S2-N16a and S2-N16b (i3 9); S2-N15 (i2 6); S2-N12 (j1 7); S2-N16a merges `Install::packs()` with `PRODUCT_PACKS` (i3 11); `hbs_plan.md` 185 (i1 2) and `demo-pack.md` 9 and 11 (j1 5) to S2-N9b; `hbs_record.md` 11 (j1 8) to the stage-end pass. The rule that lowers target power turned on by a non-safe action (i1 6) goes onto the stage-3 safety gate list.
13. `sim.advance`'s understood refusal keeps the stage-1 reading (i3 12).

S2-C3's scope gains `crates/hbs_sim/{src,tests}` and `crates/hbs_catalog/src/registry.rs` with `docs/interfaces/hbs_catalog.md` 23 for items 6 and 7.

## 35. S2-N9a intake (2026-11-21)

S2-N9a (`0b033da`, the binding of `hbs_plan`) is accepted with the readings 44 to 67 of `hbs_plan.md` 15 (one binder per input gathered at run level; `MAX_PLAN_NODES` counts bound lines; `MAX_LOOP_DEPTH` counted across calls, tested). Its trial build against row h2's check files (S2-C3 branch) gave every binding diagnostic of the `.diag` files. The requests:

1. To S2-N9b: `effective_period`, `needs-hold` and `order-on-word` (4.10 item 24); `order-on-word` changes `hbs_engine/tests/compare`, so S2-N9b's scope holds that test file.
2. To S2-N9b: `tests/skeleton`'s file list gains `fixtures/checks.rs` (section 31 item 7; the file comes to main with part 3b).
3. **A role whose safe position is not known** (a plan without a profile, 4.10 item 18): not left out of the plan. `RoleSafe` gets a "not known" variant so the role shows as unknown (honesty rule 2, a contract-25 change), written by S2-N9b with its consumers.
4. The order of line-head keywords and `$name` candidates in completion goes with the keyword texts to S2-CGb3 (section 29 item 7).
5. `hbs_plan.md` 4.12's paragraph on equal spellings (now past) is tidied by S2-N9b.
7. S2-N14 asserts `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH` (section 31 item 9).

## 36. Wave 3b scopes (2026-11-21)

S2-N9b, S2-N11 and S2-N12 are cut for wave 3b (after the part-3b merge). S2-N11 and S2-N12 both remove a stage variant that `crates/hbs_cli/src/text.rs` matches (`FoldError`, `WireError`), so both scopes hold that file, `hbs_cli/tests/**` and `hbs_cli.md`: an accepted overlap, limited by their briefs to their own arm, row and test case. If the second merge conflicts, the smaller package is re-cut (lead.md 10). `hbs_record.md` belongs to S2-N11 alone (it also aligns row 39 of section 14 for `as: "unit"`, section 31 item 10).

## 37. Engine keyword texts drafted by the contract row (2026-11-21)

Section 23 item 14 said the lead writes the titles and help of the 29 engine keywords into the S2-CGb3 brief. Changed: as with every contract text (lead.md 1), the contract row S2-CGb3 drafts them from design 6.2 and 6.6 (one line each, no new meaning), writes them as a table in `hbs_catalog.md` with an evidence test, and the lead accepts them at its intake.

S2-CGb3's scope holds `hbs_plan`'s completion table, tests and document for item 2 of its brief (the order of line-head keywords and `$name`), which S2-N9b also touches: S2-CGb3 starts after S2-N9b merges (one package per path at a time).

## 38. S2-C3 finished; its merge onto main conflicts (2026-11-21)

S2-C3's rows all closed with their core gates passing (j0 `f55196b`, j1 `bdb3f2d`, j2 `0d1c223`, j3 `9af6608`); the report is complete with row j0's section as an appendix (its closer could not write the file). Its separate review (section 8) runs over the whole package in seven row slices with a combiner (as S2-C2's).

A trial merge onto main `0acdb2d` conflicts in three files (`crates/hbs_sim/tests/hbs_sim.rs`: its head comment and module list; `docs/interfaces/hbs_catalog.md`; `docs/interfaces/hbs_plan.md`): the branch left main at `78149aa` and S2-C4, S2-N6 to S2-N10 have since changed those files. Re-cutting a nine-row contract package for three doc and list conflicts would throw away its work, and the lead does not resolve conflicts by hand (lead.md 10). So: the lead started the merge in a new worktree (`n1`, branch `pkg/S2-C3m` at main, `git merge --no-ff --no-commit 9af6608`) and **package S2-C3m** (an agent) finishes it: the three conflicts, keeping both sides, and the part-3b adjustments row j0 named (main's `hbs_sim` answers a rating refusal with the new `OutsideRating`; main's `hbs_catalog::build` fills `Content::pack_units`; the doc lines that meet), committed as one merge commit, with the core gate on the scope of S2-C3 at base `0acdb2d`. The review's fix round, if any, runs on that branch (as S2-C2's ran on `pkg/S2-C2m`). The lead merges the final head into main and runs the full gate there.

S2-C3m's first run committed the merge `e1796f6` (the three conflicts kept both sides; `hbs_sim` answers a rating refusal with `OutsideRating`, `hbs_catalog::build` fills `pack_units`, accepted) with `gate=FAIL`: S2-C4's `reset` entry changed the std pack's bytes and so the std pack and registry digests, which S2-C3's hand-written references (records, transcripts, `runs.txt`, fixtures, document quotes) still carry. Way (a) of its request 1: the same branch re-issues them in one more commit (hand-built hashed text, two tools). Input to the S2-N15 brief (its request 2): until S2-N15 the host's open answer carries no groups or ratings, `OutsideRating` is an error `rejected`, and the host does not drain the world's events (section 33 item 5).

## 39. S2-C3 review judged; one fix round on the merged tree (2026-11-21)

S2-C3's separate review (`review.md`, reviewed `9af6608`) says 수정 필요: no blocker, majors F1 to F10, minors F11 to F42, twenty contract problems. All defects are accepted. F10 (digests quoted from before S2-C4) was already closed by S2-C3m's `b809c98`. The fix round runs on `D:\hbstudio-wt\n1`, branch `pkg/S2-C3m` (the merged tree, section 38); `S2-C3/scope.txt` now carries the S2-C3m scope (base `0acdb2d`). There is no re-review (ADR 0026); the lead merges the fixed head after its core gate and runs the full gate with the G crates.

Answers to the contract problems are in `S2-C3/fix.md` (C1 to C20). Those that change a rule:
1. C1: a confirm reading whose origin rests on a capability group (the memberless `readback` included) confirms only when the role's `needs` lists that group (design 3, "a relay without readback is 지령(미확인)").
2. C2, C3, C5: `role-conflict` carries the earlier file, the record's `refused` line carries the `Profile` data, `safe-order-unknown`/`safe-order-incomplete` carry the names.
3. C8: not accepted. `[정적 검사] 건너뜀(<이유>)` in `hbs check` stays (contract 50); the lead writes that place into `ux.md` 3's rule.
4. C9: `PlaceNotRead` reads `쓸 수 없음(이 단계에서 읽지 않음)`.
5. C11: B8 (telemetry cannot overflow the safe connection) goes on the stage-3 safety-gate list; this round only makes the written guarantee true.
6. C12: `Input::Stream`'s `at` is the message's instant, not "now".
7. C14: a scope with no weighted candidate and some not-evaluated line takes the first not-evaluated verdict; `판정 없음` is only a scope with no verdict line. A stage-1 test pinning the old answer is named as a handover to S2-N11.
8. C16: row j0's form (the layerless list `refusals`) replaces section 34 item 9.
9. C7: the S2-N14 and S2-N15 briefs state that the host empties ratings and groups until S2-N16b.

## 40. S2-C3 fix round intake, merge, open questions (2026-11-21)

The fix round closed in three rows on `pkg/S2-C3m` (r1 `7cde77e`, r2 `6ccdb51`, r3 `fc29ce2`, each core gate PASS; r3 ran twice because the first attempt stopped at the weekly usage limit; its two uncommitted lines were correct and kept). Merged into main as `c5db1cd`; the lead added the twenty new record and bundle-B keys to `tools/policy/wire-keys.txt` (`1220610`, the request of `hbs_record.md` 19.4 item 3 and j0 request 4). No re-review (ADR 0026).

Readings confirmed as written: `hbs_engine.md` 16.23 and 16.24, `hbs_sim.md` H36 to H41, `hbs_record.md` 19.3, `hbs_cli.md` 21.8 (fix-round rows), `hbs_plan.md` 15 rows 68 to 73 (73 includes: a file group's and a procedure's completion `help` is its `about` when present). C3 widened to all three data variants (`Profile`, `SafeOrder`, `File`) is accepted. The stage-wide review checks these tables again.

Open questions answered:
1. `hbs_cli.md` 20.16 item 6 (`sim.advance` answered with a known refusal): the stage-1 reading stays for stage 2 (the simulator is lost; `not_understood` with the text). Contract 32 may split the word for bench runs.
2. 20.16 item 7 (procedure files of listed profiles): not read in stage 2. `call dut.<name>` is checked against the run profile only; the document states it as a limit.
3. 20.16 item 8 (`err` text of a preflight refusal): one line per refusal in the 7.3 shape with the stage label `사전 점검`, the kind's spelling (`PreflightKind::as_str`) and the subject; the Korean message per kind is drafted by S2-N16b from the design's words into the 20.9 message table (no new meaning) and checked by the lead at intake (as decision 37).
4. 20.16 item 9 (`Stream::at` of a message under `sim.advance` that carries neither a run-clock watermark nor a run-clock item time): way (b). Such a message breaks V1/V2 of the simulator, so the port is lost (`not_understood` with the raw text); B8's order is not changed and no instant is invented. Bench runs get their rule with contract 32.
5. `hbs_record.md` 19.4 item 1 (a scope whose verdict lines are all weightless): precedence not-evaluated, then skipped, then no verdict. The first not-evaluated line's verdict if any (C14), else the first skipped line's verdict (건너뜀 with its reason), else 판정 없음. S2-N11 writes it with C14.
6. 19.4 item 4 (message-level unknown members of `device.event` are not recorded): unreachable in stage 2 (only `hbs-sim.exe` speaks bundle B and sends none). Named as a third limit at the bundle-B freeze (beside L-9's two) and given to the stage-3 adapter contract, to close before external pack drivers run.
7. Row r1 request 9 (a) (a type key relating a confirm reading's origin to a capability group, which could narrow C1): not in stage 2; C1 stays as decided (the stricter reading). A candidate for the stage-3 or stage-4 type contract.

Handovers (the fix round's request 5) are written into the briefs of S2-N9b, S2-N11, S2-N12, S2-N14, S2-N15 and S2-N16b.

## 41. S2-N11 intake (2026-11-21)

S2-N11 (`00d4d22`, `hbs_record`: the fold of record part B, verdicts and exit codes, the scope depth) is accepted with the readings 41 to 53 of `hbs_record.md` 14 (45: equal weight is decided by the number of the line that gave the candidate; 46: a scope never left is an error and any scope's `file_setup_failed` is an error; 42, 43, 49: a malformed `enter`/`leave` and a release with no open scope are `Misplaced`). Sixteen mutations of `fold.rs` were each caught. The agent could not write `report.md`; the lead saved it from the run's last message. Its requests:

1. Readings 41 to 53: accepted (the stage-wide review checks them again).
2. **`FileResult` has no place for a file `setup`'s or `teardown`'s verdict lines and the calls inside them** (14 item 48). Not in stage 2: the record holds them, the result shows the four flags. The stage-3 results contract (`hbs_runs`, `hbs_view_results`) decides whether results carry them.
3. **Where the engine writes a file scope's releases** (14 item 49), into the S2-N14 brief: (a) a file without `teardown` writes its releases inside the file scope, just before the file scope's `leave`; S2-N14's scope gains `crates/hbs_record/src/fold.rs` and its tests for that one place if the fold must accept it. (b) Whether a release `resource` line carries a step: the reference records are the norm; S2-N14 aligns `hbs_record.md` 4.2 and `hbs_engine.md` 16.10 H2 to what they hold.
4. To the stage-end document pass: the stale module comment of `hbs_record/src/fixtures/results_b.rs` 1 to 5, the bullet at the end of `hbs_cli.md` 8.4 that names `Fold(NotInThisStage)` (after S2-N12, N13, N14 remove their rows), and the name of the stage-1 test `weightless_lines_give_no_verdict_and_no_check`, which now expects a not-evaluated verdict.

## 42. S2-N9b and S2-N12 first runs: gate FAIL on scope, widened (2026-11-21)

Both wave-3b packages finished their crate with the crate's own tests passing; each core gate fails on tests outside its scope that pin the old answer (the S2-C4 lesson again: a widening's stage-1 pins in other crates belong to the package that makes them untrue). Their reports were saved from the runs' last messages. Each continues on its branch with a wider scope; no fix round (no review yet).

**S2-N9b** (`6b75b2b`, `hbs_plan` part 2). Gate: nine `hbs_cli` scenario tests (the stage-1 scenarios' stderr now holds the plan's `needs-hold` and `energize-unset` warnings, which `plan_<id>_s2()` carries) and one `hbs_engine` guard test.
1. Scope gains `crates/hbs_cli/tests/scenarios/**` and `docs/interfaces/hbs_cli.md` (section 10 only) for those expectations (W-2 (a) handover, each named in the report), and `crates/hbs_engine/tests/guard/**` for `effect_refused_names_the_effect_class` (the plan's profile gets `allow_unguarded`, the engine's stays).
2. `window-not-attached`: `boot.messages` is the norm (section 31 item 3). Scope gains `crates/hbs_script/src/parse.rs` for that text only (the line above's name).
3. The model-condition refusal stays in its present form (`source: None`, `CannotSimulate`, `역할.읽기`) for stage 2; a file range for model rules is a later contract candidate, stated as a limit.
4. The five stage-1 plan fixtures and their `runnable_…` stay as the stage-1 binding's answers that the engine's stage-1 tests take as input; the document says so. Retiring them is for the stage-end pass once no test reads them.
5. Readings 74 to 94 of `hbs_plan.md` 15 accepted: 88 (`--test` and `--tag` together select the tests that satisfy both), 89 (member checks look at every line, unselected tests included: no partial run, design 7), 86, 87, 90, 91.
6. To the S2-N16a brief: `hbs check`'s corpus texts are `Diagnostic::message` as is; the `.plan` comparison is whole-file.

**S2-N12** (`dbbeab7`, `hbs_wire`). Gate: one `hbs_run_store` test; two stage variants left because their match arms are outside the scope.
1. Scope gains `crates/hbs_cli/src/why.rs` and `crates/hbs_simhost/src/text.rs` (the `WireError::NotInThisStage` and `ValueFault::NotInThisStage` arms only), and `crates/hbs_run_store/tests/append/**` (`a_refused_header_gives_no_unit_table_to_the_lines_after_it`: S2-N12 changes it to the rule now visible on the surface, the header line in the product table and the lines after it in that header's table, with its reason).
2. **A `Value::Unit` whose symbol the record's unit table does not hold** cannot be read today (no `LineValue` variant), so a line the writer wrote is not read back. Decided: add a `LineValue` variant that keeps the symbol's text (honesty rule 2, round trip), a small contract-29c change. Scope gains `crates/hbs_record/src/value.rs`, `crates/hbs_record/tests/**` and `docs/interfaces/hbs_record.md` (4.5 and 19). `LineValue` is matched only in `hbs_wire`.
3. Readings 39 to 55 of `hbs_wire.md` 16 are checked by its separate review.

## 43. S2-N9b merged; S2-N12 to review; wave 4 starts (2026-11-21)

S2-N9b (`6b75b2b` and the continuation `6642704`) is merged as `41d55e6` (full gate PASS). Accepted with reading 95 of `hbs_plan.md` 15 (the "line above" of `window-not-attached` is that line's head: `ROLE.VERB`, `call <name>`, `start ROLE.STREAM`, no arguments, handle or comment); the text is built in `hbs_script/src/kind.rs` beside the other texts, and the corpus comparison of `hbs_plan` now matches all ten lines with no exception. To the stage-end document pass: copy reading 95 into `hbs_script.md` 20; the nameless `WindowNotAttached` arm of `kind.rs`'s `message()` (needed by the exhaustive match, unused by the parser) is looked at again by the stage-wide review.

S2-N12 (`dbbeab7` and the continuation `39e943d`, gate PASS) goes to its separate review (two slices and a combiner). A trial merge onto `41d55e6` conflicts only in `docs/interfaces/hbs_record.md` (two neighbouring lines that S2-N11 and S2-N12 each edited); its fix round, or a merge row if the review passes, runs on a merged tree as S2-C3's did. Its other deviations (the `hbs_record.md` 2 surface lines, one match arm in `hbs_record/tests/stage_two_records`, the single `WrongType { field: "as" }` answer of reading 56) are accepted pending the review.

Wave 4 starts with S2-N14 (`n2`, three rows: nodes and scopes, streams, scenarios and finish) and, on the G lane, S2-CGb3 (`g1`), both on `41d55e6`. S2-N13 starts after S2-N12 merges; S2-N15 and S2-N16a after S2-N14 (S2-N16a shares `hbs_cli` with S2-N14).

## 44. S2-N12 review judged; fix round on a merged tree (2026-11-21)

S2-N12's separate review (`review.md`, reviewed `39e943d`) says 수정 필요: majors F1 (stale "this version" sentences in `hbs_wire.md` 4, 16 and 18.2 that contradict the new body) and F2 (`resource` with an empty `path` is written but not read back), minors F3 to F7. All accepted. Contract problems: C1 the W-1 sentences of `hbs_wire.md` 17.5 and 8.1 point to the 22.2 list of W-2 (a) handovers; C2 a guard-refused read carries the refused action's `error` and members (the body's reading), `hbs_record.md` 18.1 and `hbs_wire.md` 16 item 48 aligned; C3 the `hbs_simhost` text of `UnitUnknown` for a unit-typed value names no dimension; C4 the stale sentences of `hbs_record.md`, `hbs_run_store.md` 14.1 and `hbs_cli.md` 6.1 item 8 are fixed in this round (scope gains `hbs_run_store.md`).

The round runs on `n3`, branch `pkg/S2-N12m` from main `41d55e6`: it first merges `39e943d` (the one doc conflict in `hbs_record.md`, both sides kept), then fixes. `S2-N12/scope.txt` now has base `41d55e6`. No re-review (ADR 0026).

Correction to section 40 (2026-11-21): `hbs_plan.md` 15 item 73 leaves the completion `help` of file groups and procedures undecided and the body gives `None`; in stage 2 they have no help (S2-CG decision 27 item 8).

S2-N12's fix round closed at `114d3bd` on `pkg/S2-N12m` (merge `0e189e8` of `39e943d` onto `41d55e6`, both sides of the `hbs_record.md` conflict kept; F1 to F7 and C1 to C4 fixed, nine mutations caught; gate PASS). Beyond the C4 list it fixed the same stale sentences in `hbs_record.md` 4.5, 10, 19.1 and `hbs_run_store.md` 13 item 13 (accepted). C3's text is one text for both cases ("not one of the session's units for the declared type"), because the caller that knows the declared type is outside the scope (accepted). **Procedure slip:** one PowerShell line gave a .NET file call a relative path, so the agent wrote once into the main checkout (`D:\hbstudio\docs\interfaces\hbs_record.md`); it saw it, restored that file with `git restore` and wrote nothing else there. The lead checked: the main checkout is clean at its HEAD. The workflow text already says to use absolute paths; it now names .NET file calls explicitly.

## 45. S2-CGb3 merged locally; the full gate met an intermittent property test; S2-N1f (2026-11-21)

S2-CGb3's intake core gate passed and it is merged as `e0bfce4`. The full gate then failed in `hbs_schema`: the property test `tolerance::an_absolute_tolerance_is_the_distance_to_each_end` (S2-N1, unchanged since) drew a rare input (centre 0 kHz, tolerance 1701411834604692318 GHz) where `bounds` succeeds but the test's own check `(high - center).compare(&tolerance)` honestly reports `Overflow`. Not caused by S2-CGb3. Main is not pushed: the full gate must pass first. Fix package **S2-N1f** (`n1`, base `e0bfce4`, scope the test file and `hbs_schema.md`): the test must fail only when the distance rule breaks, the failing input becomes a fixed case, product code keeps its meaning. After it merges, the full gate runs again and main is pushed; then S2-N12m is taken in.

The G lane starts on `e0bfce4` (merged locally, the failure unrelated): S2-CGc2 (`g2`) and S2-G8 (`g1`).

S2-N1f (`0b46310`) is accepted: the property test's body is one function shared with a fixed case of the failing input; the distance is checked in the centre's unit (where no legitimate overflow exists), and a base-unit `compare` overflow is accepted only when the tolerance's own base value overflows at that scale; generators stay wide. 200 000 cases pass (the old test fails at case 1518 with the same overflow); mutations M1 to M5 are each caught. Its observation goes to the stage-wide review: the sibling property `the_ends_are_ordered_around_the_centre_in_its_unit` checks order with `prop_assert_ne!(.., Ok(Greater))`, which an `Err` passes; in the centre's unit the order can be checked with `cmp_value`.

S2-N1f merged as `8072add` and S2-N12 (`114d3bd` on `pkg/S2-N12m`) as `5fb4090`, each with its full gate passing; main is pushed (S2-CGb3's `e0bfce4` with them). Wave 3b is closed. S2-N13 starts on `n1` at `5fb4090` (S2-N12's request 4: the two stale comments of `hbs_run_store/src/units.rs` go to it).

## 46. S2-N13 intake (2026-11-21)

S2-N13 (`84839ae`, `hbs_run_store`: the unit table, attachment files, the stage variant removed) is accepted with the readings 17 to 24 of `hbs_run_store.md` 13 (one `LineFile` type for record and attachments; exclusive creation, so a handle differing only in case is `Exists` on NTFS; the table read only up to the first header). The lead saved its report. Its requests:

1. Readings 17 to 24: accepted.
2. **A handle named like a Windows device** answers `InvalidName`, whose `hbs_cli.md` 8.3 text speaks only of the run folder. Decided: S2-N16b (the caller of attachments) widens that text to name the attachment handle; no static plan check in stage 2.
3. `read_attachment`'s `Line` and `UnknownFields` carry no path (the line may be the attachment's or the record's up to its first header): accepted as a stage-2 limit; a caller tells them apart by calling `read_run` first. Stated in the document.
4. Attachment lines before the record's first header: unreachable (the engine captures only after the header); the rule stays written, no new error.
5. **Nobody checks an attachment's line numbers and source against the record's `attach` line** in stage 2. Goes to the stage-3 results contract (`hbs_runs`, `hbs_view_results`) with the other result-side checks (decision 41 item 2).
6. The bullet at the end of `hbs_cli.md` 8.4 that names the removed stage variants and test: S2-N16b tidies it when it removes `CliError::NotInThisStage` (it is the last package to touch those rows).

S2-N13 merged as `d33de66` (full gate PASS). Correction to section 43's order: S2-N15 needs only S2-N2, N8, N10, N12 and shares no path with S2-N14, so it starts now on `n1` at `d33de66` (two rows: bundle-B serving, then the contract-24 twins and the finish). S2-N16a still waits for S2-N14 (both touch `hbs_cli`).

## 47. S2-N14 review judged; fix round on a merged tree (2026-11-21)

S2-N14's separate review (`review.md`, reviewed `53aaa6f`) says 수정 필요 with one blocker: F1, the guard's region check has an open arm, so an `address` or `image` argument whose value does not have the declared type passes a `destructive` call without its region being checked (safety, AGENTS 3). Majors F2 (an error or watch violation at the same instant as a held `on fail continue` failure does not stop the body), F3 (a slot of a `let` that never ran reads as an error, not as not-evaluated, X3), F4 (`repeat $n` clamps a slot value to 0 or `u32::MAX`), F5 (the interleaving property judges by the engine's own `through`), F6 (a derived reading gives `ContextMismatch` and an "internal fault" text); minors F7 to F17. All accepted; the blocker is fixed, not waived.

Contract problems answered in `S2-N14/fix.md` (C1 to C11). Those that change a rule:
1. C9 (safety): the guard checks an argument that comes from a slot against its parameter's declared type and range at run time and refuses it outside (never clips); an out-of-range `repeat` count or a negative time slot is that node's error with its cause.
2. C4: when the running part has a `destructive` action, the roles the run profile's `[identify]` conditions read are opened (`roles_to_open` widens; its `hbs_cli` caller follows).
3. C5: a subscription passes the guard's group check like a call.
4. C6: position before filter; items outside the judging interval are recorded and do not judge, and their filter failures do not make the line an error.
5. C2: no watermark above the barrier's own means no `through` on the verdict line (판정 불가(표본 없음)).
6. C3: after a lost port no verdict lines are invented; the flow `port_lost` says it (5.8 wins over the annex row).
7. C8 and C10: stage 2's engine does not read derived readings, and does not take a type whose safe action has required parameters; `Engine::new` refuses either with an honest variant that names the declaration (`쓸 수 없음(<역할>.<읽기>: ...)` in `hbs_cli.md` 8.4), a stated limit for the stage-3 engine, not a stage stub.
8. C1: row r1's reading of the release place of a file without `teardown` (outside any open scope) replaces section 41 item 3 (a).
9. C11: the stale sentences of `hbs_cli.md` 8.4, 20.11 and 21.7 go to S2-N16b.

The round runs on `n2`, branch `pkg/S2-N14m` from main `c2b6662` (merge `53aaa6f` first; the one `hbs_record.md` conflict keeps both sides), in three rows (guard and safety; judging and flow; finish). The scope gains `crates/hbs_cli/src/*.rs` (the `roles_to_open` call site), and `hbs_record`/`hbs_wire` sources and tests and `hbs_wire.md` for at most one refusal word. No re-review (ADR 0026).

## 48. S2-N15 review PASS; follow-up S2-N15f (2026-11-21)

S2-N15's separate review (`review.md`, reviewed `7de53a8`) says PASS: no blocker or major, minors F1 to F6 (an untested event drain after `device.safe`'s items; the `bundle_b` replay cannot catch a host that ignores credit or answers before its messages; the profile-chain test cannot catch a host that reads only the root file; no case for the H33 refusal; `sim.advance` builds its answer after moving the world; stale stage sentences in `hbs_sim.md`). It merges now; the minors and the contract answers below go to the follow-up **S2-N15f** (`hbs_simhost` and `hbs_sim.md` only), so nothing blocks wave 5.

Contract problems answered:
1. **Where events are drained**: section 33 item 5 stands. The host drains the world's events at every change instant of a `sim.advance`, whether or not a subscription is live; whether time can pass must not depend on who listens (B5, 25). `hbs_sim.md` 21.2's two-stage text and the test that pins the present answer change.
2. **H42**: 21.1 item 3's stage-1 sentence ("a reading with any argument is refused") is widened to the contract's present reading arguments (5.5 item 1, the `s2_flash` reference), a contract-text change owned by S2-N15f.
3. **H43 (safety)**: an `EventOverflow` inside `device.safe` does not reject the whole request and does not undo items already commanded. Each item answers for itself (21's table: an item that is not `Ok(Done)` is `commanded: false` with its reason); safing that was done stays done. `device.safe` never answers `rejected` for a world event overflow.
4. **H46**: a subscription to a derived event reading, which no twin emits, answers `unsupported` with its reason in stage 2 (the engine refuses derived readings too, decision 47 item 7); it is not accepted to deliver nothing.
5. The stale "awaiting confirmation" heads of `hbs_sim.md` 17 and 27 (H36 to H41 were confirmed in section 40) are fixed by S2-N15f.

S2-N15f (`a5960b4`) is accepted: every `sim.advance` goes in steps (draining events at each change instant whoever listens; sessions without a subscription answer as in stage 1), the world is cloned per advance for rollback, `device.safe` answers per item without rollback (an overflowing item is `commanded: false` and its reason goes to stderr through `Reply::notes`), derived event subscriptions answer `unsupported`; F1 to F6 closed; eleven mutations caught. Readings H44, H45, H47, H48 and the new H49 to H51 of `hbs_sim.md` are confirmed. The stderr reason of an uncommanded safe item stays on the simulator's stderr in stage 2 (the record already holds each channel's end state from the answer); carrying such reasons into the record is a stage-3 adapter-contract item. Procedure note: the agent ran `cargo fmt -p hbs_simhost` once directly (no compile, no build slot); `tools\cargo.ps1` stays the rule.

## 49. S2-N14 fix round accepted; follow-up S2-N9c (2026-11-21)

S2-N14's fix round closed on `pkg/S2-N14m` (merge `47c2663` of `53aaa6f` onto `c2b6662`; r1 `5f85a10`, r2 `6b2e13d`, r3 `c9e0ad5`, each core gate PASS). The blocker F1 is fixed (an `address`/`image` argument whose value does not have the declared type is refused); C9 adds one refusal word `arg_unfit` (an argument from a slot outside its declared type or range is refused, never clipped); a `repeat` count outside 0..`MAX_REPEAT` and a negative time slot are that node's error; the roles `[identify]` reads are opened; subscriptions pass the group check (a refused subscription is written as `not_sent` with detail `group_not_offered`); derived readings and safe verbs with required parameters are refused by `Engine::new` with `EngineError::Unsupported { cause }`. Mutations were run per row and caught. The agent could not write the fix-round section; the lead added it to `report.md` from the rows' last messages. No new wire keys. Readings 16.31 1 to 8, 16.32 1 to 9, 16.33 1 to 7 of `hbs_engine.md` are confirmed (the stage-wide review reads them again).

Its requests:
1. **`always` (and `watch always`, `for D`) on an event reading**: the plan accepts it and the engine answers E9 `ContextMismatch`, which `hbs_cli` shows as an internal fault, a false text. Decided: a static check of contract 25 refuses it in the plan, so the editor and `hbs check` show it on the line. Follow-up package **S2-N9c** (`hbs_plan` and its check fixtures and document only), which runs beside S2-N16a.
2. **The cause of an error of a node without a verdict line** (`wait`, `repeat` with an unfit slot): the record keeps the `let` line that filled the value and `stopped_on_error`, but no line states the cause. A record line form for it is a stage-3 record-contract item (with arch-3); stated as a stage-2 limit in `hbs_record.md` 19.
3. The refused-subscription form (`not_sent` with `group_not_offered`): confirmed.
4. **Declared defaults of a safe verb's parameters** are not filled when the engine calls a safe verb (release, the stored safe plan): unreachable with the std pack; goes on the stage-3 safety-gate list (the safing path must call exactly what the type declares).
5. C11 stays with S2-N16b.

S2-N9c's first run (`0ee8005`) adds the binding kind `always-on-event` (error, range on the source token, one finding per line; `for D` on an event was already `hold-on-event`, so no new kind for it) with the text "`<원천>`은 사건이다. `always`는 레벨에만 쓴다. 사건은 순간이라 구간 내내 참인지 판정할 수 없다." (accepted, from design 6.5, 6.6, 6.9 and decision 49 item 1). Its core gate fails on one engine test outside its scope that pinned the old answer. The scope gains `crates/hbs_engine/tests/stage_two/**` (that test now expects the planner's refusal; the engine's E9 guard stays as written), `docs/interfaces/hbs_engine.md` (the stale lines of 16.27 item 16, 16.28 request 2, 16.33 item 3 and request 1) and `crates/hbs_plan/src/fixtures/**` with completion: in a window `always` or a `watch always` condition completion offers level readings only (an event candidate would always be refused), so the table and `complete` agree. It continues on its branch.

S2-N9c continued (`9eae9e5`, gate PASS): the engine test now expects the planner's `always-on-event` refusal on `uart.line`'s range, the stale `hbs_engine.md` lines are fixed, and completion offers level readings only where the line's keyword is `always` (a window `always`, `watch always`, and also an `always` outside a window, reading 102 of `hbs_plan.md` 15: such a line is `always-needs-window` by place and would be `always-on-event` once moved into a window). Readings 101 and 102, 8's "conditions" and 13.6 are accepted; the new completion case uses profile `ecu_a` (the G table tests run only profile-less cases; the full gate confirms). The lead added the second section to `report.md`.

## 50. S2-N16a intake (2026-11-21)

S2-N16a (r1 `e596fba` the loader A0 to A10 with the `hbs_files` function that finds listed profiles; r2 `8ae31e0` `hbs check` and `hbs plan`; each core gate PASS; 15 of 16 mutations caught, the sixteenth is the same behaviour) is accepted with the readings of `hbs_cli.md` 20.17 (15) and 20.18 (3: `plan`'s output failure reads as `check`'s; 4: a failed `flush` is a failed write; 5: `check` and `plan` find the install by `current_exe` and run without a simulator; 12: the handover range). The lead saved its report from both rows. Its requests:

1. `check`'s `TestCount { count: 0 }` text and the rows that cannot be built as cases (`NotAbsolute`, `Unit(DimensionTaken)`, an unknown registry problem: their text only, by unit tests): accepted as written.
2. **`hbs plan` takes one test file** (annex A 5 read for single-file scenarios); `pair` (two files) is shown by `hbs run` only. A stated stage-2 limit; a multi-file `plan` would be a contract change.
3. **`hbs_cli`'s dev dependency on `hbs_files` with `fixtures`**, so its `tests/` reach the staged std pack through `product_place()` (W-5) and never name the staged path: granted to S2-N16b (its scope gains `protected crates/hbs_cli/Cargo.toml` and `protected Cargo.lock`, that one dependency line).
4. `loader::Inputs` may change shape in S2-N16b (20.8's `inputs`, A11, A12). F25's four handovers are already in the S2-N16b brief.
5. To the stage-end document pass: the `TYPE_FILE` comment of `hbs_files/tests/load_cases` ("decodes without a finding" is not true).

## 51. S2-N16b review judged; one fix round (2026-11-21)

S2-N16b's separate review (`review.md`, reviewed `9bfb6fa`) says 수정 필요: majors F1 (while messages keep coming the host checks neither the reply already there nor the `sim_reply` bound: in stage 2's simulator unreachable, but carried into stage 3's link it could delay abort-path safing without bound) and F2 (no test sees the profile's `safe_order` reach `run`'s abort path), minors F3 to F12. All accepted. Contract problems answered in `S2-N16b/fix.md`:
1. C10 (safety): a code-constant bound on messages received before the reply and the bound are checked; written into 6.4, 21.9 item 8 and 29a's order.
2. C9 (b) and F4 (safety): on the abort path safing comes first; a failed record write does not stop the stored safe plan's `device.safe`.
3. C7 and C12: dropped `device.event` messages outside the engine's run and refused `unsupported` replies are counted on `err`, not lost silently.
4. C8: a message later than `to_ns` breaks V1/V2 like decision 40 item 4 (the port is lost).
5. C3: a profile role no `uses` line names whose type is Missing or Ambiguous stops the load before the simulator starts (exit 2).
6. C5: the preflight refusal line is `hbs: [사전 점검] <kind>: <subject>` (8's rule, the stage label one bracketed token), correcting section 40 item 3's "7.3 shape".
7. C1, C4, C11, C13 accepted as described in `fix.md`; C9 (a) uses an existing word or is reported.
8. **C6**: a static-check rejection and a preflight refusal share `refused.stage = preflight` and the stderr word in the frozen stage-1 record core: an honesty item (rule 3) for the stage-3 record contract, put on the stage-3 list.

The round runs on `n1`, branch `pkg/S2-N16b` (no conflict with main), two rows (link and safety; finish). No re-review (ADR 0026).

S2-N16b's fix round closed (r1 `95c3e29`, r2 `653d34e`, each core gate PASS; mutations caught, including the two F1 variants "count from zero each call" and "messages handed over not counted"): a code-constant bound on messages handed over before the reply and the bound are checked; on the abort path credit is returned, the outstanding reply awaited up to `sim_reply`, the stored safe plan's `device.safe` sent, and a failed record write shown after safing; `device.event` messages that fail checks 1 to 3 while no engine runs, and `unsupported` replies refused while the connection lives, are counted on `err` at the session's end; messages past `to_ns` lose the port; a profile role no `uses` line names with a Missing or Ambiguous type stops the load (`RoleTypeMissing`, `RoleTypeAmbiguous`, exit 2); the preflight refusal line is `hbs: [사전 점검] <kind>: <subject>`; `safe_order` reaching `run`'s abort path is tested both ways. The four new texts (8.5's two counting lines, the two load errors) are accepted. To the stage-3 record-contract list: C9 (a), a written request abandoned because a received message lost the port is recorded as `unknown {kind: reply_lost}` for want of a fitting word; and a `subscription_unknown` whose subscription text is empty cannot be recorded (an empty `text` is refused, exit 4). To the stage-wide review: the abort-path branches after a credit refusal and the `unanswered` link counter that no process test reaches.

## 52. S2-CX done; retired stage-1 files stay as frozen references (2026-11-21)

S2-CX (`9b89951`, core gate PASS) moved the staged std pack to `packs/std/` with the same bytes (digests unchanged, checked two ways), points `product_place()` at it, froze the stage-1 `supply.type.toml` as `fixtures/s1/types/supply.type.toml` behind `TEXT_SUPPLY_V1`, and changed only path strings in tests (the three `std.txt` tests of decision 24 item 3, two `types.txt` tests and the `product_place` test, the same kind of change, accepted). It deleted nothing: every file W-5 named as retired is still read by a passing test (`hbs_script` diag corpus, `hbs_wire` support, `hbs_record` files, `hbs_run_store`, the stage-1 plan fixtures). Decided: those files stay as frozen stage-1 references (bundle A and the record core are frozen; the tests that read them pin stage-1 behaviour that still holds); deleting them would mean rewriting those crates' stage-1 tests for no gain. The stale sentences that say S2-CX deletes or retires them (`hbs_cli/src/link.rs` 855, `hbs_cli/tests/scenarios/mod.rs` 12, `hbs_cli.md` 1544, the head of `hbs_script/tests/diag`), `fixtures/README.md` addendum 5, the search path of `demo-pack.md` 5 (no longer `fixtures/s2/packs/std`), the sentences that put the cutover in the future (`hbs_cli.md` 171 and 1540, `hbs_workspace.md` 1471, test comments of `hbs_simhost`, `hbs_wire`, `hbs_workspace`) and the three test names with "staged" in `hbs_catalog/tests/properties` go to the stage-end document pass. Its separate review runs now; the lead's full gate is its acceptance.

S2-CX's separate review (`review.md`) says PASS (blob ids identical, only path strings and `include_str!` paths changed in tests, no staged path left). Its minors go to the stage-end document pass: F1 the commit message says retired references were deleted (none were; the merge message says so); F2 more stale "staged" or old-supply text (`hbs_cli/src/intake.rs` 509, `hbs_cli/tests/check/mod.rs` 8, line 4 of `hbs_plan/src/fixtures/completion.rs`, `src/fixtures/stage2.rs`, `tests/completion_table/mod.rs`, `hbs_record.md` 603's hashing command, `hbs_simhost/tests/support/mod.rs` 220, `hbs_workspace/tests/registry/rebuild.rs` 88); F3 `product_place()`'s doc comment ("no test of another crate" changed). Contract note: `fixtures/README.md`'s frozen-copy row lists `hbs_sim` (does not read it) and omits `hbs_record`.

## 53. S2-T first run: the new scans find two lines; widened (2026-11-21)

S2-T (`7c15a8c`) adds both L-7 checks to the gate: the `NotSupportedYet` stage-end allow list (`stageEndCrates` = `hbs_plan`, `hbs_cli`; refused elsewhere under `-StageEnd`) and the demo-pack proof scan of `demo-pack.md` 5 (every run, case-sensitive, test code told apart by module path, leaning to product code when unsure; 12 hits in test code allowed). The gate's self-test passes (273). The scans find two real lines: `crates/hbs_plan/src/node.rs` 75 names `spin_up` in a doc comment (way (a): S2-T's scope gains that file for the comment only, an example that is no demo name, as row g did for `command.rs`); and `crates/hbs_script/tests/s2_surface/mod.rs` 231 writes `NotSupportedYet` in a test that checks the marker is gone (the stage-end tidy takes it with the `NotInThisStage` lines of the same file). Dropping `hbs_cli` from the allow list at stage 3's end is the lead's.

## 54. S2-D3 accepted; S2-R judged; the `hbs_text` property finding (2026-11-21)

1. **S2-D3** (`a72d5b9`, three rows, each core gate PASS) is accepted and merged after S2-GD, with the full gate on the merged tree as the acceptance (its base `1b1b651` predates S2-T, S2-CG decision 33's follow-up). Its requests:
   - (r1-1) The stage-2 design alignment gets its own ADR like 0027: the lead writes ADR 0031.
   - (r1-2) `interfaces.md` 3.3 status cells: the lead updates them at the stage end (L-10).
   - (r1-3) Design 4 stated "telemetry cannot overflow the connection that carries safe" as a present guarantee; the lead rewrote it as the stage-3 safety-gate item B8 (with ADR 0031). B8 was already on the inventory 5 safety list.
   - (r1-4) Comparing the 6.9 list positions against `boot.messages` in `hbs_plan` tests: not now (optional, no defect).
   - (r2-2, r2-3) The README "reading crates" column meaning and the `hbs_catalog.md` 22 head: left for stage 3's document pass (no defect in behaviour).
   - (r3-1) The `hbs_rpc` changes are test-only (two test doubles reused, one new test whose two mutations are caught) and comments; no product behaviour changed, so no separate review under ADR 0026.
   - (r3-2) Removing the word `NotSupportedYet` from `hbs_script/tests/s2_surface` is accepted (decision 53's stage-end allow list).
   - (r3-5) see 3 below.
2. **S2-R** (stage-wide review of `1b1b651`): blocker 0, major 10, minor 16, contract problems 23. Judged in `S2-R\decisions.md`: all defects accepted; fixes in S2-RF-N (after S2-D3) and S2-RF-G; the deferrals are in `S2-END\inventory.md` 5. Contract problem 21 (the `windows` ledger row) the lead fixed on main (`c6fefca`).
3. **`hbs_text` 4.2 item 5 against 4.3 item 8.** S2-D3's first r3 gate run failed `edit::several_patches_are_single_patches_from_the_back` on a reduced input where a call of two patches leaves the bytes as they were (source `"\u{feff}\n…\r"`, patches `0..3` and `3..10`), while the same patches applied one by one from the back each change the bytes and give line B a new id. The rerun passed: the property is sound only on most seeds, so the full gate can fail at random. **Decision:** 4.2 item 5 wins. A call whose result bytes equal the snapshot before it changes nothing: no version, no history, the ids stay (`changed = false`). 4.3 item 8 names this as its second exception. Fix package **S2-N3f** (contract text and the property; the buffer's behaviour is already this if the whole call is first compared to the snapshot, otherwise the buffer too).

4. **S2-N3f** (`491f759`, gate PASS) is accepted. `hbs_text.md` 4.2 item 5 and 4.3 item 8 now say the same: a call whose result bytes equal the snapshot keeps every id (whole-call comparison). The buffer already did this (`edit_document`'s first comparison); the property test now checks that branch, a new property builds byte-keeping calls on purpose (M2, a silent re-numbering, escaped the old one at 256 cases), and an example test holds the reduced input. 4096 cases passed once.

## 55. S2-RF-N (stage-wide review fixes, N) accepted (2026-11-22)

S2-RF-N (`e6c5525`, rows r1 `da0a784`, r2 `268010b`, r3, each core gate PASS) closes the N share of `S2-R\decisions.md`. It is a fix round of the stage-wide review, so no re-review (ADR 0026); every fix names the mutations its tests catch (r1 fourteen, r2 four, r3 nine). The report was assembled by the lead from the three rows' last messages.

1. **Safety (r1).** safety-1: an image with no segments is refused by preflight (`image-no-segments`) and by the guard (record `ImageCause::NoSegments` = `no_segments`); `hbs_files::image_segments` is unchanged (zero segments is the file's fact). safety-2: a declared `[identify]` with no bound condition is not identity (`Identity::Unbound`, fail-closed; reachable only by an internal defect after e2e-1, then `ContextMismatch`, exit 4), a mismatch during release stops the run. e2e-1: `hbs_plan` binds the identify conditions by one rule (`identity.rs`), preflight refuses a condition that does not bind (`identify-unbound`, subject `identify.check[<n>]`), `check` and `plan` show it, `run` stops before the simulator; the engine binds by the same rule (a test holds both to one answer). e2e-4: preflight needs only what the engine calls. safety-3: the credit refusal at the start of the abort path is tested; the live-connection `Flow`-full branch cannot be made by an event (contract problem 11, stage-3 safety list).
   - **Accepted:** the three new spellings (values, no new keys); `ImageCause` gains a variant though it is not `#[non_exhaustive]` (only `hbs_record`'s spelling table matches it); `hbs_plan`'s new surface and `hbs_engine.md` 16.34, `hbs_plan.md` 6.4.
2. **Honesty and end to end (r2).** e2e-8: design 14's `hbs run tests\boot.hbt --dut duts\ecu_a.dut.toml --simulated` with the real `hbs-sim.exe` exited 4 (`기록이 아니다: 자리가 없는 줄`): the engine gave a file scope's `enter`/`leave` the step of the part's first node, so a file `setup` that begins with `call` broke the fold. Fixed in `walk.rs` (`first_step` builds the step from the part's path, as `hbs_record.md` 16.5 reading 2 already said); reference records unchanged. Now exit 0 with both tests passing; `streams::example::the_boot_test_of_design_14_runs_with_exit_code_0` is the ACC row for design 14's run. honesty-1, e2e-9 (`run_input_digest` removed), e2e-5, contract problems 2, 3, 4 done.
   - **Accepted texts:** the file-scope line `[<단계>] 파일 <경로>: <낱말>`, `<판정>, 파일 준비 실패: <제목>`, `hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다`, `문제 진단` for the diagnostic count, the unknown-value form and the `레지스트리 문제: ` head.
   - **Contract problem 6 (linked pack folder) is not done:** it needs a new `hbs_catalog::PlaceProblem` variant and an `hbs_files` discovery variant outside this scope. Stage 3 takes it with the user pack place (inventory 5).
   - The stale sentence in `hbs_engine.md` 16.28's request 3 stays (an answered question's old text).
3. **Structure and tests (r3).** arch-1: `hbs_wire::device::event_from_wire` with `ReceivedEvent`/`ReceivedItem` gives each item its raw text and unknown members; `hbs_cli` intake has no wire field name now. Accepted as the widening of contract 29b (`hbs_wire.md` 23); contract problem 14 is closed. One behaviour changed: a member named like `items.0.x` beside `items` is a message-level unknown member (`hbs_cli.md` 21.12 the 1). arch-8: `kind.rs` keeps an exhaustive match whose `WindowNotAttached` arm is `unreachable!` with its reason. Accepted for stage 2 (the parser makes that kind only through `Finding::NotAttached`); stage 3 replaces the panic with a type-level guarantee or a non-panicking path, because the editor's analysis runs it (inventory 5). tests-4, private-1 done. tests-5: the two 1.5 s process tests became a unit test under a test-only `Link::limit_replies` and an event-driven test; accepted, no 10 s process stall test.

## 56. ACC-2.x check at the stage end (2026-11-22)

The lead had every ACC-2.x row checked clause by clause against named tests on main `d53d22f` (`S2-END\acc2-check.md`). Rows 2.1, 2.3, 2.6, 2.10, 2.11 are covered; 2.9 is the owner's. The gaps:

1. **S2-AN (N tests):** G1 (each `twin-incomplete` branch of `hbs_catalog.md` 16.9), G2 (b) (each check of the 4.13.1 "프로필" column with and without a profile), G2 (a) pinned as deferred (`vendor-action` stays `unresolved` under OD-44 (c); ACC-2.4's row names it as stage 3's), G3 (level `never` windows and level `watch never` judged), G9 (a process test of limit 3 through `hbs.exe` with a replay peer).
2. **S2-AG (G test):** G6 (the assembly reads the active tab's document for the status item).
3. **Accepted without a test now:**
   - G4: ACC-2.7's "레지스트리에서 완성" is held at the service level (`hbs_workspace::derived::complete`) and in the view; the app-level registry scenario is stage 3's (S2-CG decision 29's 2 and 4, inventory 5).
   - G5: that the status item's icon is drawn has no observation point; it is on the owner's screen checklist 1.
   - U1: the 10k-line measurement is S2-N5's report numbers (dev build, no p95); stage 3's performance work measures in release (QLT, 7단계 성능 예제).
   - U5: "줄 입력" is the typed `ma` and the pasted and moved lines of the scenario; accepted.
4. **G7, G8, G9 doc side (bundle B freeze):** the lead closes the open items of bundle B's documents first, then records the freeze (interfaces.md 3.3 and 5, `hbs_wire.md` 14, the three named limits in the owner document of the bundle).
5. **U7:** the owner's screen checklist 1 is handed over as a page grouped by screen, with the steps to reach each item and a place to answer, without internal references (`ux.md` 12 stays the source).

## 57. Bundle B: the open items closed and the freeze (2026-11-22)

The lead had the bundle-B contract documents read for every open item (`S2-END\bundle-b-open.md`, main `d53d22f`). Decisions:

1. **Readings confirmed as written (A):** `hbs_wire.md` 16 rows 39~56 (reviewed in S2-N12, decisions 42's 3, 43, 44), 20.11 rows 1~8, 21.3's "정한 것"; `hbs_record.md` 14 rows 23~28 and 33~38, 16.5 rows 3, 5, 7, 9, 11, 18.5 rows 2, 4, 5, 6; `hbs_engine.md` 16.25, 16.27, 16.29; `hbs_cli.md` 21.9~21.11; every other (A) of the survey. The documents say "확인했다(S2-C 결정 57절)" instead of "주도 세션이 확인한다".
2. **Closed items (D)** get their text fixed to say so, with the closing decision (the survey names each).
3. **The (C) items:**
   - W3/W4, the freeze's reach: (a) the five methods, their members and order, B1~B17, V1~V6, the error meanings; (b) record part B (the subscribe, mark, event, let, resource lines, the widened header, the spellings of rows j0, S2-N14, S2-RF-N); (c) the optional member `as` and its eight spellings; (d) the content of `ratings` (17.3); `settings`, `target`, `identity` stay JSON-type only; (e) `EVENT_ITEMS_MAX` = 32 and the refusal above it; (f) the reserved `fixture.no_such_method`; (g) the host constants the reference sessions pin (credit 1, credit after the answer).
   - W13: the reference of `as: "unit"` is 4.1's spelling and the hand tests (`tests/bundle_b`, `tests/line_values`); no new reference line.
   - W14: 17.1's rule widens to "a stream the type does not declare, or one this adapter cannot produce, is `unsupported`" (what the simulator already answers, H50; stage 3's bench adapters use the same rule).
   - W15, W16: V2 says only the last message of a split instant carries `through` (decision 34's 8, H27); V5 names the port-losing cases (decisions 40's 4, 51's C8, `hbs_cli.md` 21.9's 4). `hbs_cli.md` 20.16's 9 marks (b) as decided.
   - RPC-7: (b). Contract 20 stays "골격 병합"; the freeze record says 29a has no bytes and bundle B relies on the lane order (`Urgent` < `Flow` < `Normal`) and the receive order, which nothing may weaken.
   - REC-2: (a). The spellings of other contracts a record line carries (pack `state`, a diagnostic's and a preflight refusal's `kind`, the `subject` forms) freeze as they are now; those contracts may only add.
   - Engine C-1 (`start … arg=v`: the arguments are fitted but not sent, B1 has no arguments): a named limit of the freeze; stage 3 makes `Engine::new` refuse a `start` with arguments before any user pack is read (inventory 5). In stage 2 no pack declares a stream with parameters.
   - Engine C-2: (a). A window `let` that reads a name with no value writes its line (X3); a window `let` of a node that did not run writes none (16.25's 3). One sentence in 16.25's 3.
   - Engine C-3: (a). An erroneous line at a window's opening does not stop the body or `setup` because every path that empties a name already stops there; 16.25's 8 says so. If such a path is found, the engine is fixed (a stage-3 review item).
4. **The freeze record names these limits** (each with what closes it): 1 no level-stream consumer (contract 32); 2 no bench-clock mapping of watermarks (contract 32); 3 message-level unknown members of `device.event` are not recorded (stage 3's adapter contract, before an outside pack driver runs); 4 `reply_lost` also covers an exchange lost to a received message (decision 51's C9 (a), stage 3's record contract); 5 an empty subscription text cannot be recorded (decision 51, stage 3's record contract); 6 B8, telemetry is not proven unable to flood the connection that carries safe, including the `hbs_rpc` share (RPC-6) and a server's one send lane (RPC-12) (stage 3 safety gate); 7 `start` arguments are not sent (above); 8 a static refusal and a preflight refusal both write `stage = preflight` (decision 51's C6, stage 3's record contract); 9 no line records the cause of a node error without a verdict line (decision 49's 2, stage 3's record contract); 10 the record length bound and the fold that reads the whole record (arch-3, stage 3). `hbs_run_store.md`'s open `.hbstudio\runs\` place and concurrent writes to one `out` (RS-6, RS-7) are not bundle B; they stay open there, pointed at stage 3.
5. **Who writes it:** package S2-BF (documents only) applies 1~4 to the contract documents and writes the freeze in `hbs_wire.md` 14 and `interfaces.md` 5 and 3.3 (contract 29 `동결(2026-11-22, 2단계 끝)`). The lead marks ACC-2.8 after S2-BF merges.

6. **S2-AN** (`5727eca`, gate PASS) is accepted: G1 (every `twin-incomplete` branch, the case list bound twice), G2 (the "프로필" column checks both ways, the deferred `vendor-action` pinned), G3 (level `never` and level `watch never` judged, four mutations of `judge.rs`), G9 (two process tests through `hbs.exe` with a replay peer, `hbs_cli.md` 21.13). G9's "the watermark does not pass a verdict" is accepted in the honest form the run allows: the line that watches that stream is not a pass and does not carry the raw watermark as its `through` (B16 (c) counts `sim.advance` answers as every subscription's watermark in a simulated run). G1 counts in ACC-2.2 (design 12's S2-N6 column). The closing of `hbs_record.md` 19.4's 4 is S2-BF's (limit 3).

7. **S2-BF** (`74e663f`, gate PASS, documents only) is accepted: the confirmed readings, the closed items, the (C) texts and the freeze record (`hbs_wire.md` 14.1 with the reach (a)~(g) and limits 1~10, the limit places in the six neighbour documents, `interfaces.md` 3.3 and 5). Its requests:
   - (1) The reach (b) covers what 14.1 points at: the widened `enter`, `leave`, `action`, `read`, `wait`, `verdict` lines (`hbs_record.md` 4.2's table of lines contract 29c widened) and the members of `hbs_record.md` 19 (`through_raw`, the data of a `refused` diagnostic). Confirmed.
   - (2) Closing limits 4 and 8 by a new word changes the bytes of an existing case (not an addition). That is the one allowed exception: the stage-3 record contract that closes them decides the record's version line for it, and says so in its package (inventory 5).
   - (3) Stale text outside its scope (inventory 1's lines, `acc2-check.md` G8 (2) and (3), `hbs_plan.md` 6.3's C14 sentence): the coordination files are the lead's and need no change (they record what was true then); `hbs_plan.md` 6.3 goes to stage 3's document pass. OD-P-9 (keeping an adapter's `log`, contract 32) stays out of the limit table: it is contract 32's open decision, not a property of bundle B.
   - (4) `hbs_record.md` 16.5 row 4's part beyond `through` (where and how a non-`done` subscription's or barrier's observer gets its verdict line) and the heads of `hbs_cli.md` 20.19 and 20.20 are confirmed as written (the reference records and `tests/stage_two` hold them); stage 3's document pass changes their wording to "확인했다".
   - **Bundle B is frozen at the merge of S2-BF (2026-11-22).** ACC-2.8 is marked by the lead.
