# S1-C: lead decisions on the stage-1 contract plan

- Decided by the lead session on 2026-11-19, after reading `plan.md` (final, after four critiques).
- `plan.md` marks every point the design does not decide as **[OD-n]** and assumes its recommendation in the rest of the text. This file settles them. Where this file and `plan.md` differ, this file wins. Where `plan.md` and the design differ on a point not listed here, stop and report.

## 1. Accepted as recommended

All open decisions of `plan.md` section 8 are accepted with the recommended option:

OD-1 (b), OD-2 (a), OD-3 (section 1.2), OD-4 (a), OD-5 (3.8), OD-6 (a), OD-7 (a), OD-8 (a), OD-9 (a), OD-10 (a now, the scan change before the freeze), OD-11 (contract 19), OD-12 (2.3), OD-13 (3.10), OD-14 (3.7), OD-15, OD-16, OD-17, OD-18 (a), OD-19, OD-20, OD-21, OD-22 (a), OD-23 (a), OD-24 (b), OD-25, OD-26, OD-27, OD-29, OD-31 (a), OD-32 (a), OD-33 (3.8), OD-34 (a), OD-35 (a), OD-36 (a), OD-37 (a), OD-38 (a), OD-39 (the TOML 1.0 line if it is in the Windows graph; otherwise report before choosing), OD-40, OD-41 (unknown field: (a); freeze scope as listed), OD-42, OD-43 (a), OD-44, OD-45.

OD-30 is left to the G-lane contract package.

## 2. Notes that bind the contract authors

1. **OD-14, cleanup failure.** The verdict and the exit code do not change. The failure must still be visible without opening the record: the stdout line of a test whose `cleanup_failed` is true carries the fixed words `정리 실패` after the verdict word (contract 21 states the exact form, and a test asserts it exactly).
2. **OD-18, simulator termination.** `Cooperative` in stage 1. The description document of contract 44 states that a simulator host has no device to protect and that contract 31 (`SafeOnEof`, stage 3) decides whether a host that does not exit is ended after the real-time limit. Nothing in stage 1 kills it.
3. **OD-13, design example.** The record line shapes of `plan.md` 3.10 are the norm. The lead amends the printed verdict line of design chapter 14 when the contracts are merged; contract authors do not edit `docs\design\`.
4. **OD-23, wave order.** The wave table of `plan.md` 7.2 replaces the stage-1 wave table of design chapter 12. The lead amends the design when the contracts are merged.
5. **OD-32, scaffold first.** The scaffold is step one of this package, not a package of its own. All of S1-C is one package on one branch (`pkg/S1-C`), worked row by row (plan 7.1), with one commit per row.
6. **OD-37.** The device-connection intake rule is written into `docs\interfaces\hbs_rpc.md` by the contract-20 unit. The lead amends `docs\architecture\interfaces.md` section 4.10.
7. **OD-24 and OD-10, tools.** The gate rule for fixture paths, the feature-free build step and the wire-field scan change are tools packages by the lead; they are not part of S1-C. S1-C only adds the feature, its forwarding and the 16 names.
8. **Contract 47.** `hbs_testkit` is delivered working by its unit (bounded supervisor from the salvaged source, replay peer), with its tests. It is carried code, not a skeleton: the process tests of the stage-1 packages run under it.

## 3. Gate facts decided after the plan was written

The text scan of the gate (package S0-4b, merged before S1-C starts) reads every file outside `legacy\` this way:

- A file with a byte order mark is text in that encoding. If it cannot be decoded, the `scans` stage fails and names the file.
- A file without a byte order mark that holds a NUL byte is binary. It is not read.
- A file with neither must be valid UTF-8, or the `scans` stage fails and names the file. There is no exemption list.

So a fixture file under `fixtures\` is valid UTF-8 (with or without BOM, any line ends), or it holds a NUL byte. A case that needs bytes that are not UTF-8 is written as a byte literal in test code (`AGENTS.md` section 7), not as a file.

## 4. What the lead does around this package (not the agents)

- Policy and ledger follow-ups listed in `plan.md` section 6 under "Document follow-ups for the lead".
- Design amendments: chapter 12 (stage-1 wave table, contract list), chapter 14 (verdict line, the type-file and simulation-model keys of OD-3 and OD-4), and a decision record for them.
- `docs\architecture\interfaces.md`: contract states and the widening rows of OD-42.

## 5. OD-39 settled after the scaffold measured both versions (2026-11-19)

Neither version of `toml_edit` is in the Windows graph today: the lock holds both only for other targets or build paths.

- Decision: the TOML 1.0 line. `toml_edit = { version = "=0.22.27", default-features = false, features = ["parse"] }` in the root `[workspace.dependencies]`, used by `hbs_files` only.
- Reason: hbstudio's TOML files (DUT profiles, simulation models, type files, pack manifests) are also read by pack authors' own tools, and the standard-library readers they use accept TOML 1.0. A file that hbstudio accepts must be readable there. TOML 1.1 is a superset of 1.0, so moving to it later breaks no file; moving back would. The owner default O4 approves `toml_edit` as a parse-only dependency, so the `display` feature is not enabled; editing is done by range patches on the text (design 11, `hbs_files`).
- Cost accepted: three or four packages new to the Windows graph (`toml_edit` 0.22.27, `toml_datetime` 0.6.11, `winnow` 0.7.15, and `toml_write` 0.1.2 only if `parse` alone still pulls it), licences MIT or MIT OR Apache-2.0.
- If `features = ["parse"]` alone does not give the parser with spans that contract 16 needs, do not widen the features silently: report what is missing.

## 6. Answers to the requests of rows a and b (2026-11-20)

Numbers are the request numbers of `report.md` ("주도 세션에 넘길 요청").

hbs_text (contract 13)
- 1: the document's reading stands. Inserting `x\ny` at the start of line B: B keeps its id on the line that still holds B's bytes (`yb`); `x` gets a new id. The pre-pivot matching algorithm is not the norm.
- 2: readings (a), (b), (c), (e), (f) of `hbs_text.md` are confirmed.
- 3: the history byte bound counts the stored undo and redo snapshots, not the current snapshot.
- 4: an edit that moves a line and keeps its id is not part of contract 13. It is decided with the editor contract of stage 2 (contract 28) as a widening of 13. Stage 1 has no consumer.
- 5 and 23: pure crates give their error enums no `Display`. The text a user sees is owned by the layer that shows it: `hbs_cli.md` (contract 21) holds the table of user-visible messages for every load, decode and usage error `hbs run` can report, in Korean, and the CLI maps error values to it. Nothing else prints an error value to a user.
- 6: the cost of `line(id)` is not contracted. The implementation package may index.
- 7, 8, 22: go into the briefs of S1-1 and S1-2; the lead tidies the "skeleton" wording of the documents when those packages merge.

hbs_rpc (contract 20)
- 9, 13: lead follow-ups (interfaces.md 4.10, TS-11), done with the design amendments.
- 10: readings a to h of `hbs_rpc.md` are confirmed. The reserve of the lossy intake stays a code constant outside the contract.
- 15: `hbs_rpc.md` links to `hbs_testkit.md`.

hbs_testkit (contract 47)
- 12: the fake GDB peer and the stand-in debugger library are added by the stage-5 contract package (contract 40) as a widening of 47.
- 14: accepted: the second job per program in `run_bounded`, the added surface (`Bounded` derives, `pub mod peer` with its constants), the two stall tests.

hbs_schema (contract 14)
- 17: readings (a), (d), (e), (f), (g), (h), (i), (j), (k) of `hbs_schema.md` are confirmed.
  - (b) changes: division by zero is its own error. `DecimalError` gets the variant `DivisionByZero`; `Inexact` keeps the meaning "no exact quotient within the scale limit".
  - (c) is decided: arithmetic uses checked `i128` operations; when an intermediate value exceeds `i128` the result is `Overflow` even if the final value would fit. Which inputs hit this is fixed by the implementation's tests; no reference file depends on that boundary.
- 18: `Dimension` gets no spelling. The type words of a type file belong to contract 17.
- 19: the fieldless label enums get `Copy` and `Hash`: `EffectClass`, `Origin`, `Source`, `ClockName`, `InconclusiveReason`, `NotEvaluatedReason`, `SkipReason`, and `Verdict` if every payload it carries is `Copy`. Other derives stay as planned.
- 20: `DiagnosticData` keeps `LimitNote` inline with the `expect` attribute.
- 21: the `TreeBuilder` of `hbs_schema.md` 13.2 (declared in file order, checked against the text, panics on undeclared text) is accepted. The units of row d write their tree fixtures with it.

Gate
- 16 and 24: the feature-free build of the gate builds executables only (package S1-T1), so a test target that stops with `compile_error!` without the `fixtures` feature is fine.

## 7. Answers to the requests of the rows "a·b 보완" and c (2026-11-20)

- 25: converting with a hand-made `Unit` whose factor is 0 gives `Number(DivisionByZero)`. `hbs_schema.md` 4.4 says so.
- 26: the history byte bound of contract 13, completed.
  1. The bound is checked after every operation that changes the history: `apply`, `apply_merged`, `undo`, `redo`.
  2. While the stored snapshots exceed `HISTORY_BYTES`, steps are dropped in this order: undo steps, oldest first; when no undo step is left, redo steps, the one farthest from the current state first.
  3. A snapshot that alone exceeds `HISTORY_BYTES` is never stored: the step that would hold it does not exist (after such an edit `can_undo` is false).
- 27: the 21 readings of `hbs_script.md` section 15 are confirmed, among them the new kind `line-invalid`, the widened `child-not-allowed`, the layer and range table, and "a tab at the head of a line: one diagnostic per file" (design 6.2).
- 28: `peer_faults.hbt` stands as written. The units of rows e and f write the records and the transcripts to its ten tests. If a test cannot carry what bundle A or the record core needs, they report it; they do not edit the file.
- 29: `limit_static` stays one action in `setup`. The process-free case `limit_runtime` is that one refused action (test 오류, 준비 실패, no body, no call in the port log). "The body does not run and teardown runs after a failed setup" is the case `setup_expect_fails`.
- 30: goes into the unit instructions of rows d and e (condition fixtures of `hbs_script::fixtures`, `token` and `line_id`, the line form of the digest files).
- 31: goes into the brief of S1-4.
- 32: no document builder for CRLF and BOM bytes in `hbs_text::fixtures`. The two byte-case script fixtures keep taking the document as an argument.
- 33: no spelling functions for `Keyword` and `CompareOp` in stage 1.
- 34: lead follow-up with contract 22.
- 35: done. The lead merged main into `pkg/S1-C` (tools of S1-T1 and S1-T2) and moved the `base` of `scope.txt` to that main commit, so that every later row runs under the fixture path rule, the wire key scan and the default-feature build of executables.

One addition to contract 13 ordered by the G-lane plan (`packages\S1-CG\decisions.md` 2.2): `TextBuffer::apply_merged`. It is done as its own row in this package.

## 8. Light process (owner decision, ADR 0026, 2026-11-20)

- The contract parts already committed (scaffold, rows a to d, contract-13 supplement, commit `692cea2`) were merged into main as "S1-C 1부" so that wave 1 starts while rows e to g are written.
- Rows e to g drop the fixtures of the process-free engine cases of plan 1.4 (`runnable_<id>()`, `script_<id>()`, `events_<id>()`, `result_<id>()` for those cases). The engine's implementation package writes those cases as its own tests from the contract documents. The contract keeps the plan IR, record core, engine and wire surfaces, and the fixtures and reference files of the simulator scenarios and the two replay-peer scenarios of plan 1.3 (they cross crate borders and freeze bundle A).
- After row g there is one review of the whole package by a separate agent (the package holds engine, wire, CLI, simulator host and device-side rpc). Accepted defects get one fix round; no re-review after it.

## 9. Answers to the requests of rows e to g (2026-11-20)

- 51, 60: done (`crates/hbs_engine/tests/steps/`).
- 52, 58: `limit_runtime` and `unbound_runtime` take option (a): the engine package builds the runnable plan with a hand-made DUT profile whose limits allow the call, and runs it against `board_a` (or a profile without `feeds`). This shows the guard reads limits from the DUT profile at run time, not from the plan.
- 53, 57, 65, 69, 71: the readings written in `hbs_plan.md` 13, `hbs_record.md` 14, `hbs_sim.md` 16 and 27 (H1 to H12), `hbs_engine.md` 15, `hbs_wire.md` 16, `hbs_run_store.md` 13 and `hbs_cli.md` 18 are confirmed, unless the package review finds a defect in one of them.
- 54, 55, 59, 66: settled inside rows f and g (row g checked both sides).
- 56, 74: go into the briefs of S1-10 and S1-15.
- 61: the envelope keys are written in sorted order; whoever writes protocol lines (`Server::respond` included) uses the sorted-key encoder, so the transcript bytes match. The simulator host package checks it against the transcripts.
- 62: the variants line with an unknown member is accepted as an exception; the fix round states it in `fixtures/README.md`.
- 63: the fix round corrects the pointer sentence in `hbs_record.md` (the store part is `hbs_run_store.md`).
- 64: the lead fills `tools/policy/wire-keys.txt` with those names after this package merges and runs the full gate.
- 67: the lead runs the full gate after the review and the fix round.
- 68: contract 18 is widened with the two simulator-side conversions in `hbs_wire`, so the value rules live in one place. Done in the fix round as skeleton plus document.
- 70: `HostError::NotInThisStage` in `crates/hbs_simhost/src/main.rs` is an accepted stub place.
- 72: the fix round corrects the `hbs_plan.md` section 2 sentence: a diagnostic's message belongs to the crate that makes it; `hbs_cli.md` owns only the line form and the messages of the CLI's own errors.
- 73: the word of `SkipReason::FeatureMissing` is `필요한 기능 없음`.

## 10. Answers to the requests of the fix row 수정 A (2026-11-20)

- 75: done. `scope.txt` now has base `5f3d354` (the main commit merged into this branch as `48d3465`), as in section 7, 35.
- 76: `rule` joins the names of request 64; the lead adds it to `tools/policy/wire-keys.txt` with them after the merge.
- 77: the four differences are accepted: the spelling `above_max` (since `exceeded` is a wire field name), the refusal entry as an enum that holds a `bound` only for the rule that broke a limit, `ContextMismatch { role }` for arguments that do not match the declaration (no separate duplicate check, since a runnable plan cannot hold duplicates), and the port-lost word list that splits `Fault` and names every `EndReason` variant.
- 78: where `plan.md` (3.9, 3.10, contract 19, chapter 5 table) and the merged contract documents differ, the contract documents are right. The plan is not rewritten; it is the record of how the contracts were cut.

## 11. Answers to the requests of the fix row 수정 B (2026-11-20)

- 79: the six differences are accepted: `CliError::Output { detail, code }` (the code is the fold's), `NotUnicode` in `run` as well as in `parse_args`, one reason table for the fault lines (with the new `transport` text), an `device.open` answer of the wrong shape recorded as `not_understood` under `open_failed`, `value_out_to_wire` returning `Result` (its `Err` is the error reply `rejected`), and the B-F6 gap: until S1-14 no test matches the read replies of the transcripts against the `supply_v1()` declarations. S1-14 closes it (`hbs_sim.md` 26).
- 80, 81, 82: go into the briefs of S1-14, S1-12 and S1-15.
- 83: noted. The names of request 64 plus `rule` (request 76) and the four envelope names `jsonrpc method params result` go into `tools/policy/wire-keys.txt` after the merge.

## 12. Answers to the requests of wave 3 (S1-8, S1-9, S1-10, S1-12; 2026-11-20)

S1-8 (`hbs_plan`)
- 1: the readings (decisions 3, 4, 7 to 11, 13, 15 and the first three "계약과 다른 점") are accepted.
- 2: in stage 1 the plan does not read a DUT role's `needs`; a verb of a missing group already fails as `unresolved`. Contract 25 (stage 2) decides the check and its range. Gap recorded on the board.
- 3: an ordered comparison or a range on a word field is not refused statically in stage 1; the engine treats it as incomparable at run time, which is visible. A static kind is for contract 25.
- 4: the secondary `role-unknown` after a dotted type name stays.
- 5: noted (one `cargo fmt` without the token script; nothing was built).

S1-9 (`hbs_record`)
- 1: decision 3 is accepted: rules 2 to 4 each give a candidate and the heaviest wins, ties to the earlier line (design 6.7, a parent is its heaviest child).
- 2: decisions 1 and 2 are accepted.
- 3: the stale skeleton sentences of `hbs_record.md` go to the lead's document package.

S1-10 (`hbs_sim`)
- 1: conditions are evaluated without short circuit. Accepted.
- 2: the settling loop at one instant needs a code-constant bound (AGENTS 11): a rule that changes a quantity every step never repeats a state. Exceeding the bound answers `Unsettled { at }` (the rules did not settle at that time); no new variant. Follow-up package S1-10b does it.
- 3: the stale skeleton text of `hbs_sim.md` goes to the lead's document package.
- 4: `Unsettled { at: 0 }` for the later-contract forms is accepted (they cannot be built in stage 1).

S1-12 (`hbs_wire`)
- 1: the seeded generator with 256 cases per body and line kind stands as the property test of this crate for stage 1; no `proptest` dependency is added.
- 2: decisions 1 to 12 are accepted, including 5 (`identity` as a JSON object), 6 (what writing refuses) and 7 (an excluded member is `WrongType`). For 6: a peer reply whose `detail.text` is empty is a reply the host does not understand (`not_understood` with the raw reply); the host never writes a line `encode_line` refuses. This goes into S1-15's brief.
- Review F1 (mask functions answer `DuplicateKey`), F2 (no case with an unknown origin or clock for `value_from_wire`) and contract problem 6 (non-canonical decimal spellings in record lines) are minor and go to follow-up package S1-12b. F3 is settled (the report is saved). Contract problems 2 (`MAX_DEPTH = 128`, answered `NotObject`), 3 (the wider `Unencodable` list), 4 (`RawJson` is written as received) and 5 (unknown spellings of record labels are `WrongType`) are accepted; the lead's document package writes them into `hbs_wire.md` and `hbs_record.md` 4.3. Problem 7 (the stale comment in `hbs_simhost` tests) goes to S1-14.

## 13. Late answers and follow-ups (2026-11-20)

- S1-3 request 1: yes. `hbs_rpc.md` states that on a device connection the intake classification keeps arrival order (an `Urgent` message in its reserved slot still comes after the events before it). The lead's document package S1-D2 writes it.
- S1-3 request 2: the changed contract-10 test (`changing_membership_is_neither_an_error_nor_completion` replaced by `a_list_shorter_than_its_count_in_room_enough_completes_the_drain`) is accepted as the exception to acceptance 4 (decision 3 of the S1-3 fix).
- S1-12 review F1: the masking functions keep answering `DuplicateKey` for a line with a repeated key. A line that cannot be read unambiguously is not masked and not passed through (a pass-through could leave a private header member unmasked). `hbs_wire.md` 8 and 9.3 gain this third answer (S1-D2). S1-12b does F2 and contract problem 6 only.

## 14. Answers to the requests of S1-12b (2026-11-20)

- 1: the three sentences it proposes (`hbs_wire.md` 8 "값." and 13, `hbs_record.md` 4.1) go into the stage-end document pass; S1-D2 was already running.
- 2: the device side keeps reading quantities and integers with the grammar of `Decimal::parse` (an adapter's `+12` is the value 12); the record then holds the standard text of that value. `hbs_wire.md` 4 states this in the stage-end document pass. The number is the same; only the spelling of the reply is not kept in the record (the transcript keeps the reply bytes).
- 3: noted: `1.50` is a standard text (`scale` 2); the brief's example was wrong, the implementation is right.

## 15. Answers to the requests of wave 4 (S1-11, S1-13, S1-14, S1-10b; 2026-11-20)

S1-11 (`hbs_engine`): the review asks for fixes; `packages\S1-11\fix.md` holds the decisions (F1 to F4, F6 to F8 accepted, F5 deferred to contract 25; report readings 1 to 10 accepted; `Int` and `Bool` compare among themselves).

S1-13 (`hbs_run_store`)
- 1: a failure to create, write or sync an input file is `Write` (contract 4.4). Accepted.
- 2: the empty run folder left by a `create_run` that fails after making it, and a CR before LF read as part of the line, go into `hbs_run_store.md` in the stage-end document pass.

S1-14 (`hbs_simhost`)
- 1: a role is opened at most once per session; opening it again after `device.close` is `rejected` (H5). Accepted.
- 2: the receiving side takes at most `EVENT_CAPACITY` requests written ahead of their answers; `hbs.exe` writes one request and waits for its answer. This goes into `hbs_sim.md` 20 or 23 (stage-end document pass) and into S1-15's brief.
- 4: a clean end (code 0) writes nothing to stderr; the "one line at the end" is the line of a failing end. Accepted.
- Review F1 (a TOML syntax message with a line break gives two stderr lines) and F2 (a refusal `detail` that repeats an over-long request text can exceed the line limit and end the session without an answer) are minor; follow-up package S1-14b fixes both. Contract problems 1 (`serve_stdio` failure cannot be caused by a test: mark it unreachable in 26), 2 (the twin's `detail` text is not contract: one sentence for 21.1 and 22) and 3 (a peer's response is classified `Normal`) go into the stage-end document pass.

S1-10b (`hbs_sim` settle bound)
- 1: `hbs_sim.md` 6.2 and 8 state the bound and its answer (`Unsettled { at }`); the value (1024) is a crate constant and goes into 10 (what callers must not assume). Stage-end document pass.
- 2: the bound's tests stay in `tests/settling/`.

## 16. S1-D2 accepted; input of the stage-end document pass S1-D3 (2026-11-20)

- ADR 0027 is accepted as written ("승인" at the merge): `저장 중` joins the fixed vocabulary for the stage-2 status bar item; design 14's verdict line has no `value` (its spelling belongs to contract 24); the ADR README rule's examples gain 0027.
- S1-D3 (after S1-15 and before the freeze) does, from the S1-D2 report and the decisions above:
  - the documents of wave 4 and 5: `hbs_engine.md`, `hbs_run_store.md`, `hbs_cli.md`, `hbs_sim.md` 17 onwards (skeleton text; decisions 15 and the S1-11 `fix.md`; S1-14 and S1-14b readings; S1-13 readings);
  - the text made stale by the merges after S1-D2's base: `hbs_sim.md` 8 and 6.2 (the bound of S1-10b, value in 10), the S1-12b sentences (`hbs_wire.md` 4, 8, 13; `hbs_record.md` 4.1), decision 14;
  - the open "확인이 필요하다" lines (`hbs_bench.md` 14, `hbs_files.md` 13, `hbs_catalog.md` 15) where a decision exists, and the readings of S1-5, S1-6, S1-1 (request 1: `hbs_text.md` 4.3 item 8 against the code and its test) that have none: those are reported to the lead, not written;
  - the out-of-scope mismatches S1-D2 listed (`interfaces.md` 3.2 and 3.3 future tense, `hbs_shell.md` backticks for `저장 중`, `hbs_ui.md` 199 "U1b의 몫", `requirements.md` status bar row);
  - the three stale code comments go to whichever package touches those crates next (not a document package).
- `docs/process/lead.md` line 63 and design 12 "일하는 방식" against ADR 0026: the lead's own update.
- S1-7 request 1 (a test that compares the `runs.txt` digests): goes into S1-15's acceptance (the CLI computes input digests).

## 17. S1-14b and the failed full gate after S1-D2 (2026-11-20)

- S1-14b: the readings are accepted (CR and LF in stderr text shown as U+240D and U+240A; `detail` bounded at 1024 bytes with the left-out count shown; a request whose `id` alone leaves no room for any answer still ends with the transport failure of 23). Its three proposed sentences for `hbs_sim.md` 22, 24 and 25 go into S1-D3.
- The full gate on main after S1-D2 and ADR 0027 (`9977f9f`) failed: `hbs_ui` test `fixture::kit::the_fixed_strings_are_the_words_of_ux_md` compared the `ux.md` 3 "문서" cell with one word, and ADR 0027 made it a list. Main is not pushed until S1-G4 (the test reads the word list) merges. S1-D2's core gate selected no crate, so it did not run that test; S1-T3 makes the core gate select the crates that read a changed file at compile time.

## 18. Confirmations for the stage-end document pass (2026-11-20)

- The sections in which a contract unit wrote down what the plan and the design left open (`hbs_bench.md` 14, `hbs_files.md` 13, `hbs_catalog.md` 15, and the like sections of `hbs_text.md`, `hbs_schema.md`, `hbs_script.md`) are confirmed as merged: the wave packages implemented them and their tests pass. S1-D3 replaces "주도 세션의 확인이 필요하다" by a pointer to this section.
- S1-1 request 1: the reading "a patch that writes the same bytes is not an edited line" (`hbs_text.md` 4.3 item 8 as implemented, test `edit::a_patch_that_rewrites_the_same_lines_follows_the_rules_inside_a_changing_call`) is confirmed; S1-D3 makes 4.3 item 8 say what the code does.
- The readings of S1-5, S1-6 (part 1, row d requests 36 and 42) that S1-D2 found without a decision are confirmed as implemented, unless the stage-wide review finds a defect in one of them.
- The S1-G2 "남은 것" 3 (a floating close confirmation keeps the title it opened with), S1-G2 design decisions 1 and 2, S1-G1a's CRLF and caret decisions and S1-G3 decision 2 are confirmed as implemented; S1-D3 writes them where the documents describe that behaviour.

## 19. S1-15 (2026-11-21)

- The review asked for fixes; `packages\S1-15\fix.md` holds the decisions (F1 to F6 accepted; contract problem 1: after an unanswered request nothing more is sent on that connection; F4: a lost connection while ending gets its own stderr line and no record fault).
- Fix-round readings accepted: the F4 line is also used for the `device.safe` of the abort path; decision 1 also applies to the abort path; the test peer lives in the crate's unit-test executable behind `#[cfg(test)]` (the same pattern as the test peer of `hbs_rpc`), launched through the link under the bounded supervisor; the remaining events of a simulator that does not exit are left to the cumulative counters of `hbs_rpc` (no new line).
- Follow-up (stage-end): the `sim_lost` scenario can see `pipe_write_failed` instead of `stdout_closed` as the first end reason when the peer exits just before a write. The scenario must not depend on that race; a small package makes it deterministic (the peer ends only after the host's last write is read, or the test accepts the two words the contract allows for that event).
- S1-D3 gets the document items of both S1-15 reports (13 and 7) and the 8.5 row of F4.

## 20. S1-F2 (2026-11-21)

- The follow-up of section 19 is closed as S1-F2 reports: `sim_lost` has no write race (the peer ends right after it has read the host's last request in full, and the host writes nothing before it sees the end); the race exists in the test of a peer that ends after the greeting, which already accepts the two words the contract allows. The three events that fix the order go as one line into `hbs_cli.md` 17 (next document pass).
- `hbs_wire` tests read their files through literal `include_str!` paths; the gate reports 0 unresolved compile-time reads.

## 21. S1-D3 accepted; corrections of earlier records (2026-11-21)

- Section 18, S1-1 item: the summary sentence was the wrong way round. What is confirmed is the code and its test: inside a call that changes bytes, a patch that rewrites the same bytes still touches its lines (new ids). `hbs_text.md` 4.3 item 8 now says so.
- `packages\S1-15\fix.md`, contract problem 1: "시뮬레이터는 `OwnedTree`" was wrong. The contract (`hbs_cli.md` 5 and 13, I8, HB-1) launches the simulator `Cooperative` and never kills it; the code does so. What holds of that decision is only: after an unanswered request nothing more is sent on that connection.
- `fix.md` item "2: 여러 줄 TOML 오류 글의 한 줄 꼴": the CLI writes the parser's detail as given (it may hold line breaks). Accepted for stage 1; contract 50 decides whether the CLI's messages are one line (the simulator's are, after S1-14b).
- S1-D3 requests 4 to 8 go to the stage-2 document package (S1-5 and S1-6 readings into their documents; the stale `sim_lost` sentence of `hbs_cli.md` 16 and the line for 17 of section 20; design 11 line 50 and `workflow.md` 23 against ADR 0026; the ACC row of the status bar item in `requirements.md` 4) and to the stage-2 briefs (behaviours whose only evidence is code get a test in the next package that changes that crate).
