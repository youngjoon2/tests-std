# S2-C: stage-2 contract plan, N lane

- Author role: planning agent for the lead session. Status: revised after three critiques (honesty, arch, cut); section 12 lists every finding, the decision and where the plan changed. For the lead to accept.
- Assembled from three part files in the same folder, which are annexes of this plan: **annex A** = `part-lang.md` (contracts 22, 25, command line), **annex B** = `part-data.md` (contracts 23, 24, 26, 30), **annex C** = `part-proto.md` (contract 29 and the run semantics). The Rust sketches, behaviour lists and reference tables of the annexes are part of this plan. **Where this plan and an annex differ, this plan holds**; section 2 lists every such difference with its reason.
- Input beyond the annexes: design 00, 01, 02, 11, 12, 13; `docs\architecture\interfaces.md` 3.3 and 3.4, `quality-rules.md`, `dependencies.md`; `tools\policy\layers.json`; `docs\process\lead.md` 3 to 5, `workflow.md`; ADR 0024 to 0027; `packages\S1-C\plan.md`, `decisions.md`; `packages\S1-CG\plan.md`, `decisions.md`; `part-g.md` section G1.3 (requests N-1 to N-6); `crates\hbs_cli\tests\install\mod.rs` and `crates\hbs_cli\src\install.rs` (how the std pack is found today); main read at `b91c248`. At that commit `hbs_cli` is still the skeleton (`crates\hbs_cli\src\run.rs` answers `CliError::NotInThisStage`) because S1-15 is still running; the base of the contract packages is a later commit (7.1 Step 0) and every statement of this plan about `hbs_cli` tests is re-checked there (L-11).
- Output: what the stage-2 contracts 22, 23, 24, 25, 26, 29, 30 and one new command-line contract (working number 48; the G plan uses 48 and 49 as working numbers for other rows, so the lead assigns the final numbers once for both plans, **[OD-7]**) must fix, the widenings of 13, 14, 19, 20, 21, 43, 44 they carry, the contract package rows and the wave packages.
- Every item marked **[OD-n]** is not decided by the design; section 10 lists it with options and a recommendation. The rest of the text assumes the recommendation. The annex numbers (OD-L-n, OD-D-n, OD-P-n) are given beside each row so that the detail can be found.
- Nothing in this plan was built or run.

## 0. Conventions used by every contract

**Kept from stage 1 unchanged** (`S1-C\plan.md` 0): C-1 skeleton rule (three kinds of bodies; the stage stub is the variant `NotInThisStage` of the crate's own error or diagnostic-kind enum), C-2 fixture rule (feature `fixtures`, directory `src/fixtures/`, hand-made, no call of a parser, decoder, planner, guard, fold or codec), C-4 data embedding (`include_str!` with a relative literal path), C-5 plain data first, C-6 naming limits of the gate, C-7 one subset marker (`NotSupportedYet`, `not-supported-yet`).

**Changed.**

- **C-3 scenario ids** are replaced by the table of section 1.3. The stage-1 ids stay valid for the stage-1 files and get the prefix `a_` where a stage-2 reference re-issues them (W-5).
- **C-4 folder.** Stage-2 data lives under `fixtures\s2\` (annex B D-C4). `fixtures\s1\` and `packs\std\` are not edited by the contract package (W-5).
- **C-7 after stage 2.** `NotSupportedYet` survives stage 2 only in `hbs_plan` (code commands, annex A 4.9) and `hbs_cli` (commands and options of stage 3). Everywhere else the wave package that implements the last later form removes it. The mechanical check is still missing (S1-C OD-45) and is follow-up L-7.

**Added for stage 2** (stage 2 widens crates that are implemented and have merged consumers).

- **W-1 Widening keeps main green.** After every merged part of the contract packages the full gate passes on main. Each row passes the core gate with every N-lane crate that reads the changed crates as a `crate` entry; the gpui crates (`hbs_workspace` reads `hbs_text`) are covered by the full gate the lead runs at each part merge and after each wave, not by a row or an N wave package (N worktrees do not build gpui). A widened function keeps its stage-1 result for every stage-1 input and for every input a stage-1 test or reference pins. A new function is a stub (C-1). The one exception is W-4.
- **W-2 One marker rule for forms that are new in stage 2** (the annexes disagreed, section 2 item 1). (a) Where a stage-1 test or reference pins the answer of an existing function for a later form (the parser's `not-supported-yet` on a `step` line, a decoder's `not-supported-yet` on `extends`), the answer stays until the wave package implements the form. (b) Where the input could not be built in stage 1 (a new `Input` variant of the engine, a plan with a new node kind, a new function), the answer is the stage stub `NotInThisStage`. So nothing is decoded with a part ignored, no stage-1 test changes in a contract row except the listed tests of W-4, and the stage-end check finds every (b) place mechanically.
- **W-3 Shape changes are listed.** A new variant of a `#[non_exhaustive]` enum, a new type and a new function are additive. Every other change of a public type that a merged crate reads (new struct field, changed payload) is listed by name in the contract's section and the contract row adapts the downstream files itself: mechanical edits (the new field with its "nothing declared" value in a literal or pattern), no behaviour change, no changed test expectation. The unit that defines a field adapts the downstream files for it (annex B D-C2); it is not done ahead by another row, because the open decisions of that unit can still change the field. This is why the units of row d run one after the other (7.1). To keep those edits small, row c gives every plain struct of `hbs_bench`, `hbs_catalog` and `hbs_record` that a later row widens one minimal builder in the crate's fixtures and rewrites the downstream literals to use it, with no new field and no changed value; after that a new field breaks patterns only.
- **W-4 Boundary handover.** In stage 1 the parser refuses later forms and three consumers lean on that (`hbs_bench\src\decode_model.rs`, `hbs_catalog\src\forms.rs`, `hbs_plan\src\build.rs`, `observe.rs`, `value.rs`; `hbs_sim` tests). Before the full parser merges (S2-N4a), each consumer refuses by itself, with its own `not-supported-yet`, every node kind, value form and condition form it does not implement yet, and its tests build those inputs by hand. This is contract row c (section 7.1). After it no consumer names `NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported` or `ScriptKind::NotSupportedYet`, and S2-N4a removes them. **W-4 is the one exception to W-1 and W-2: row c changes stage-1 test expectations, and only these.** (1) `crates/hbs_plan/tests/cases/mod.rs`: every case whose expectation is "the script's finding only" for a later form (`later_forms_have_the_script_findings_only`: `main.acme.ramp rate=1`, `repeat 3`, `+- 1V`; the string argument of `value_types`) gains one diagnostic of layer `binding` with `PlanKind`'s `not-supported-yet` per later form, at that form's line and range; the script findings and the runnable flag stay. (2) `crates/hbs_plan/tests/kind/mod.rs:69` and `crates/hbs_bench/tests/kind/mod.rs:73`: the test that compares the crate's spelling with `ScriptKind::NotSupportedYet` compares it with the literal `not-supported-yet`. (3) `crates/hbs_sim/tests/hand_built/mod.rs:206` and `crates/hbs_sim/tests/properties/mod.rs:486`: the input built with `ValueExpr::Unsupported` is built with a value form of contract 22 that `hbs_sim` does not implement yet (row b adds the variants; the row names which one); the expected result, a build error, stays. Step 0 completes this list on the package base by searching `crates/*/tests` for the four names. A test that is not on the list is not changed; a row that needs another one stops and reports.
- **W-5 Retired references and the staged std pack.** A stage-1 reference that a widening makes untrue is not edited while merged code passes against it. The contract row writes the stage-2 reference beside it, and the wave package that makes the old one untrue switches its own crate's tests to the new one in the same package. Only these become untrue: `fixtures\s1\script\diag\*` (from S2-N4a), the stage-1 process references whose handshake digest or header changes with the pack (`hbs_simhost` from S2-N15, `hbs_cli` from S2-N16b), and the stage-1 plan fixtures under **[OD-20]**. Every other stage-1 reference stays true and stays in place: bundle A and the record core are frozen and S2-N12 proves them byte-equal. The std pack **[OD-1]**: the stage-2 pack (manifest and six type files) is written to `fixtures\s2\packs\std\`; `packs\std\types\supply.type.toml` keeps its bytes until the cutover. Every test of either lane that needs the product place takes it from one fixture function, `hbs_files::fixtures::product_place()` (the folder `fixtures\s2\packs\` until the cutover; found the way `crates\hbs_cli\tests\install\mod.rs` finds the repository today), so no test names the staged path and no G crate is edited at the cutover. The cutover package S2-CX (7.2) moves files and re-points paths; it changes no test expectation. `fixtures\README.md` rule 1 ("product data lives in `packs\std\`") gets this exception in writing, with its end. Reason in section 2 item 2.
- **W-6 Light process (ADR 0026 decision 3).** The contracts write by hand only what crosses a crate border: data files other crates read, their digests, model values downstream crates need, scenario plans, records and transcripts. Cases that close inside one crate are written by the wave package as tests from tables in the description document. Where this plan asks for a data file per case it says why.
- **W-7 TOML keys and the wire scan.** No TOML key of contracts 23 and 24 may equal a name of `tools\policy\wire-fields.txt` (annex B D-C5): the plan writes `rating`, `endpoint` (singular). Bundle B adds only `through_ns` and `mark_seq` to that file; every generic word (`stream`, `credit`, `emit`, `items`, `data`, `level`, `text`, `as`, …) goes to `wire-keys.txt`, which is refused only as a JSON key.

## 1. The slice

### 1.1 What exists at the end of stage 2 (N lane)

```
hbs.exe fmt   <file.hbt>... [--check]
hbs.exe check <file.hbt>... --dut <file.dut.toml>
hbs.exe plan  <file.hbt> --dut <file.dut.toml>
hbs.exe run   <file.hbt>... --dut <file.dut.toml> --simulated --out <folder> [--test <title>]... [--tag <tag>]...
```

- The whole of HBT 1 is parsed, placed, bound, checked, planned and run in simulation: every line form of design 6.4, the meaning table of 6.6, every static check of design 5, preflight for a simulated target, and preflight for a bench as a pure function without a command-line path **[OD-36]**.
- Types, commands and units come from packs found in the product place and the project place through manifests (the user place is not read by `hbs.exe` in stage 2, **[OD-62]**); the fixed list `types\supply.type.toml` of `hbs_cli` is gone. The std pack holds `supply@1` with its groups, `relay@1`, `debugger@1`, `console@1`, `can@1` and the endpoint type `raw@1`; five of them have twins.
- DUT profiles with `extends`, `[limit.*]`, images, variables; bench files, wiring, rating intersection and the safety fingerprint exist as decoded models and pure functions. No bench is opened: `--bench` and `--arm` stay usage errors (contract 32, stage 3).
- The engine judges events from streams under bundle B (subscribe, credit, barrier, watermark) and runs every mode, `watch`, `let`, `wait until`, loops, steps, calls, file scope and scope release. One `hbs-sim.exe`, one engine, one open and one end safing per run, also when the run holds several test files **[OD-66]**; stdio only, virtual time.
- A pack the product source does not name (`demo`) is loaded, checked, run and recorded without a window (ACC-2.6). It contributes because its manifest declares no code **[OD-4]**; the header says in which state it was used.
- Still refused, visibly: code commands (`not-supported-yet` at the line and at preflight, stage 5), a `raw` role in simulation ("시뮬레이션할 수 없음"), every std member without a twin entry (annex B D-3.3), levels judged from a stream **[OD-56]**.
- Install layout as stage 1: `hbs-sim.exe` and `packs\` beside `hbs.exe`; the project place from `find_project` on the test path. The user place (`<local app data>\hbstudio\packs`, design 4) is not read in stage 2 **[OD-62]**: the registry carries one problem that says so and the header one entry, so no test result and no record depends on what is installed for the user of the machine. No option, no environment variable, no setting names a place.

### 1.2 Inputs and references

| Path (repository) | Owner | Purpose |
|---|---|---|
| `fixtures/s2/packs/std/pack.toml`, `types/{supply,relay,debugger,console,can,raw}.type.toml` | 24 | the stage-2 std pack, staged (W-5). Moved to `packs/std/` by S2-CX |
| `fixtures/s2/example/hbstudio.toml`, `duts/ecu_a.dut.toml`, `duts/ecu_b.dut.toml`, `benches/desk3.bench.toml`, `.hbstudio/packs/acme.relay8/**`, `build/ecu_{a,b}/app.elf` | 23 | the project of design 14 (`ecu_b` extends `ecu_a`); profiles carry `[role.bus]` of type `can` **[OD-2]** |
| `fixtures/s2/example/duts/ecu_a.sim.toml` | 24 | the model of design 14 with `emit`, plus the memory, symbol and frame rules the scenarios need, among them the memory value at the address `ecu_a`'s `[identify]` reads (so that `s2_flash` has a readable identity) |
| `fixtures/s2/example/tests/boot.hbt`, `commands/power.hbt` | 22 | design 14, byte for byte |
| `fixtures/s2/example/tests/s1_boot.hbt`, `s2_flash.hbt`, `s3_cycle.hbt` | 22 | design 6.11 S1 to S3, byte for byte |
| `fixtures/s2/example/tests/suite.hbt`, `stream_faults.hbt`, `pair_a.hbt`, `pair_b.hbt` | 29 | the forms S1 to S3 do not hold; the replay-peer input (annex C 1); the two files of one run **[OD-66]**. Written in row g by the author of 29 from annex C 2; row j1 may amend them with their fixtures before it writes records (7.1) |
| `fixtures/s2/script/{lossless,diag,fix,fmt}/**`, `fixtures/s2/errors/*.hbt` | 22 | byte cases, diagnostics per kind, quick-fix pairs, format pairs, the error corpus of 6.9 |
| `fixtures/s2/errors/*.diag` (binding lines), `boot.messages`, `fixtures/s2/checks/**`, `fixtures/s2/plans/*.plan` | 25 | binding diagnostics, one pass and one fail file per static check, plan texts `hbs-plan 1` |
| `fixtures/s2/demo/**` (project, pack `demo`, profile `rig_a`, model, `tests/fan.hbt`, `tests/fan_limit.hbt`) | 30 | the outside pack, part 1 |
| `fixtures/s2/demo/runs/*.run.jsonl`, `transcripts/*.transcript` | 30, written in the reference row | records and session of the demo scenarios |
| `fixtures/s2/runs/*.run.jsonl`, `s3_cycle.trace.jsonl`, `variants.lines` | 29 | reference records, the attachment of `s3_cycle`, line variants of record part B |
| `fixtures/s2/transcripts/*.transcript`, `variants.lines` | 29 | reference sessions `bundle B`, message variants |
| `fixtures/s2/runs/a_<id>.run.jsonl`, `fixtures/s2/transcripts/a_<id>.transcript` | 29 (reference row) | the nine stage-1 scenarios under the stage-2 loader and pack **[OD-1]** |
| `fixtures/s2/digests/tests.txt` (22), `example.txt` (23), `std.txt` (24, types), `model.txt` (24, twin row), `registry.txt` (26: pack digests, the registry content digest, one run input digest with its hashed text), `scenarios.txt` (29, the row-g scenario texts), `demo.txt` (30), `runs.txt` (29, the reference rows) | as named | `hbs-digests 1`. One file per writing unit, so no unit waits for or shares a file with another (the stage-1 rule, S1-C critique Cov-F2) |

One project folder serves the design-14 example, S1 to S3 and the G-lane tests (section 2 item 3). Addresses in any file are `192.0.2.0/24`, `localhost` or `EXAMPLE0001` forms only.

### 1.3 Scenarios

| Id | Driven by | Input | What it proves |
|---|---|---|---|
| `s1_boot` | `hbs.exe` with the real `hbs-sim.exe` | `tests/s1_boot.hbt`, `ecu_a` | one event stream (`uart.line`), subscribe, barrier before `ign.close`, an event that ends a window early, a polled level with `for 200 ms`, steps, teardown. **The stage scenario** (lead.md 3 step 5) |
| `s3_cycle` | real simulator | `tests/s3_cycle.hbt`, `ecu_a` | group expansion, `for each`, a call window, an event filter, a frame before the barrier, `start`/`stop`/`attach` with an attachment, credit refills |
| `s2_flash` | real simulator | `tests/s2_flash.hbt`, `ecu_a` | debugger twin, image, `destructive` verbs on the simulated target after the region and identity checks of contract 29 **[OD-5]**, **[OD-67]**; without OD-5 (a) the scenario is a check-and-plan scenario only |
| `suite` | real simulator | `tests/suite.hbt`, `ecu_a` | file setup and teardown, three tests, `watch never` with a violation, `let` in and out of a window, `never`, `within D .. T`, `full`, two windows on one action, block window, `wait until` pass and timeout, `on fail continue`, `repeat`, a test skipped by `duts`, a holding released by the engine |
| `demo_fan` | real simulator | `fixtures/s2/demo/tests/fan.hbt`, `rig_a` | a pack type's verbs, event and twin; a pack group through `call demo.spin_up`; a pack unit; the pack in the record header |
| `demo_fan_limit` | `hbs.exe`, no child started | `tests/fan_limit.hbt`, `rig_a` | a `[limit.*]` bound to a pack limit kind refuses before anything runs |
| `pair` | real simulator | `tests/pair_a.hbt`, `tests/pair_b.hbt`, `ecu_a`, one `--tag` that leaves out one test of `pair_b` | one run over two test files: file scopes in argument order, one open and one end safing, a test the selection left out, exit code over both files **[OD-66]** |
| `stream_faults` | replay peer placed as `hbs-sim.exe` | `tests/stream_faults.hbt`, `ecu_a` | what the real simulator never produces (annex C 1): item before the barrier, sequence gap, window end without watermark, watermark on a foreign clock, item not understood, event without credit, subscribe and mark answered with errors, `log` |
| `sim_streams` | simulator test only | none (requests one by one) | credit 1, waiting for `device.credit` inside `sim.advance`, mark with nothing pending, second subscribe, credit for an unknown subscription, early stop |
| `ex_boot` | `hbs check`, `hbs plan` | `tests/boot.hbt` with `ecu_a` and with `ecu_b` | import expansion, `$dut` values of two profiles, the plan text; no run reference **[OD-3]** |
| `a_pass` … `a_sim_lost` (nine) | as in stage 1 | `fixtures/s1/project/**` unchanged | bundle A and the record core unchanged under the stage-2 loader and pack. These scenarios have no project file; each process test asserts the header's pack list, so a project file found further up the path of the scratch folder fails the test visibly (residual machine dependence, L-11) |

Error corpus (`fixtures/s2/errors/boot.hbt`, `cycle.hbt`) and the check files are not scenarios: `hbs check` prints their diagnostics.

### 1.4 Process-free cases

The engine cases of annex C 3.4.4 (about thirty rows: barriers, watermarks, gaps, edges, holds, watches, `let`, `wait until`, scopes, releases) are acceptance text of S2-N14, written by that package from the table (W-6). The engine also runs every simulator scenario against `hbs_sim::World` as its port and `stream_faults` against a scripted port, and compares with `hbs_record::fixtures::events_<id>()`. How `World` is driven as a stream port (batching under `EVENT_ITEMS_MAX`, `seq`, `through_ns`, early stop V3, mark flush V2) is written once, in `hbs_engine.md` (the stage-1 place of the port mapping, section 11), by reference to the host rules of unit 29e; the test harness of S2-N14 and the host of S2-N15 both implement that text.

Rows this revision adds to the process-free table (unit 29d writes them into the document with their expected events; hand-built plans and profiles, no file):

| Case | Input | Expected |
|---|---|---|
| `safe_order_declared` | a profile whose declared `safe_order` differs from the reverse of the energize order | end safing and the stored safe plan follow the declared order |
| `safe_order_partial` | a `safe_order` that leaves out an opened role | the order of **[OD-65]** |
| `identity_mismatch` | the `[identify]` read returns another value than the profile declares | the destructive call is refused, the run is safed, the outcome names the mismatch with both values |
| `identity_unreadable` | the read is not `done`, lacks the field, returns the declared not-known word, or has a weak origin (one row each) | the destructive call is refused with its own refusal kind; nothing is sent |
| `region_unreadable` | a `load` or a memory write whose `ImageFact` is not `Present` | refused; nothing is sent |
| `group_not_offered` | a member of a group the opened endpoint did not report | refused at call time with an outcome word |
| `confirm_not_known` | the end-state confirm read returns the declared not-known word | end state 알 수 없음, never 실패 |
| `position_sends_nothing` | a role whose safe position sends nothing | the end state of **[OD-64]** |

## 2. Where the parts disagreed, and what this plan chose

| # | Disagreement | Choice | Reason |
|---|---|---|---|
| 1 | Marker for a stage-2 form that reaches an existing function before its wave: annex A W-1 keeps `not-supported-yet`; annex B D-C1 answers the stage stub for each new key; annex C makes new plan nodes `NotInThisStage` in `Engine::new`, annex A 4.1 keeps the engine's "does not fit" | W-2: pinned answers stay, unpinned new inputs get the stage stub. For the engine: `NotInThisStage` (annex C); for parser and decoders: `not-supported-yet` stays where stage-1 tests assert it | a contract row may not change a stage-1 test expectation (W-1), and the stub gives the mechanical end check wherever it is free to be used. It also settles S1-11 F5 for the stage |
| 2 | Annex B OD-D-31 (a) edits `packs/std/types/supply.type.toml` and rewrites the stage-1 references in one merge; annex C OD-P-1 says stage-1 files stay byte-identical; annex A W-1 wants main green | W-5 and **[OD-1]**: staged std pack, stage-1 files untouched, re-issued references `a_<id>`, cutover package S2-CX | the stage-1 `hbs_cli` installs `packs\std\types\supply.type.toml` from the repository (`tests\install\mod.rs:50`, `src\install.rs:11`) and decodes it with the stage-1 decoder. A widened file in that place fails `hbs_catalog`, `hbs_simhost` and `hbs_cli` tests from the contract merge until waves 2 and 5: no single merge can be green |
| 3 | Folder of the test corpus: annex A and C `fixtures/s2/project/`; annex B `fixtures/s2/example/` | `fixtures/s2/example/` for everything that is a file of the example project | one project with `hbstudio.toml` exercises `find_project`, the project pack place and pins with the same files, and is the one folder the G lane copies (request N-6) |
| 4 | Scenario ids: `boot` is the design-14 test in annex A and S1 in annex C; the demo scenario is `demo` in annex C and `demo_fan` in annex B | section 1.3: `s1_boot`, `s2_flash`, `s3_cycle`, `ex_boot`, `demo_fan`, `demo_fan_limit` | one name per concept; the file `tests/boot.hbt` keeps the name design 14 prints |
| 5 | Owner and place of the demo records: annex B contract 30 under `fixtures/s2/demo/`; annex C contract 29 under `fixtures/s2/runs/` | contract 30, under `fixtures/s2/demo/`, written by the agent of the reference row (7.1 row j) | the demo project stays self-contained when parts 2 and 3 add to it; the timeline is written by the agent that has the record documents in front of it |
| 6 | World surface for events: annex B `take_events(max)`, `pending_events`, bounded queue, `TwinEvent::fields`; annex C `next_event_time(limit)`, `take_events()`, `TwinEvent::values` | owner contract 24; surface of annex B D-3.5 plus `next_event_time(limit: Nanos) -> Option<Nanos>`, which answers the next *scheduled change instant* not after `limit` (a pending `later` block or an activation: what `World::advance` already computes as `next_activation`), not "the first instant a twin emits"; the member is `fields` | V3 of annex C (stop at the first instant a subscribed stream gets an item) is met by the host's loop: advance to the next change instant, take events, stop if a subscribed stream got an item, else repeat. No speculative settle on a clone of the world is needed. The bound and the name are the data owner's. The host drops events of streams nobody subscribed (B5) |
| 7 | `hbs_sim` wave package: wave 3 (annex B S2-D4) or wave 4 (annex C S2-P4) | one package S2-N10 in wave 3 | the twin depends only on `hbs_catalog` and `hbs_bench`; the engine's wave-4 tests use `World` |
| 8 | `hbs_schema` has two contract units (annex A row a, annex B row b) and two wave packages (S2-L0, S2-D0) | one contract unit (row a) and one wave package S2-N1 | one owner per crate directory per row |
| 9 | Record and wire spelling of values that are neither quantity nor word: annex B OD-D-30 (owner 24, boolean arguments as strings); annex C OD-P-10 (member `as`, owner 29c; the `Bool` argument left to 24) | one rule for records, `values` of bundle A and `data` of bundle B: member `as` beside `value`; owner unit 29b/29c **[OD-6]**. This amends an accepted decision (ADR 0027 C4 and the S1-C decisions gave the spelling of the verdict `value` to contract 24) and needs a decision record (L-1) | `hbs_wire` owns every wire spelling and one function decodes all three places (annex C 3.2.1) |
| 10 | Pack admission before the trust record exists: annex B OD-D-34 (a) (every selected pack contributes static data, state shown); annex C OD-P-12 (a) (only packs that declare no `run`) | annex C's rule **[OD-4]**: a selected pack contributes the files its manifest lists when no entry of the manifest declares `run`; a pack with code is not in the registry and is one registry problem that names it. The header's pack entries carry the state the pack was used in | the first version of this plan chose annex B's rule for a wrong reason: `acme.relay8` declares `descriptor = "relay8.driver.toml"`, not `run` (design 14, annex B D-1.2), so annex C's rule admits it. Under annex B's rule a pack nobody allowed resolves lines, the 6.9 message "허용된 팩 가운데 … 없다" (pinned by `boot.messages`, OD-24) becomes untrue, and a record could not tell such a run from one with an allowed pack |
| 11 | Command line and hosts: annex A OD-L-21 (a new row), annex B OD-D-41 (a host contract), annex C OD-P-15 (everything under 29) and R-7 | one new contract, proposed number 48 **[OD-7]**: commands, loading, selection, simulator launch arguments. The stream serving of the hosts (annex C 3.5.2, 3.6) stays under 29 | commands and loading are not protocol and do not freeze with bundle B |
| 12 | `hbs_cli` packages: annex A wants `fmt` in wave 1 and `check`/`plan` after wave 3; annex C wants one last package | three packages: S2-N5 (`fmt`, wave 1c), S2-N16a (the loader, `check`, `plan`; wave 4), S2-N16b (`run`, streams, the process references; wave 5) | one package for all of it is too large for one review round (workflow 7). The loader is written once, in N16a; `run` keeps its stage-1 loading for one wave, and N16b switches it and removes the stage-1 path, so main holds two loading paths between waves 4 and 5 and one after (AGENTS 10). CHK-5 closes in wave 5 |
| 13 | Stream identity: `hbs_engine::StreamId` and `hbs_record::StreamRef` (both annex C) | one type, `hbs_record::StreamRef` (text `s<n>`), used by the engine | `hbs_engine` already depends on `hbs_record` (`layers.json` `extraDeps`) |
| 14 | Annex C 3.3.3 leaves the struct literals broken by new record fields to the wave packages | the record row adapts them (W-3) | W-1 |
| 15 | Import resolution: annex A X-9 asks `hbs_files` for it; annex B's `hbs_files` surface has none; the G plan reads the edited document from its buffer and the other files from disk | split by kind of work. `hbs_files::read_import` is the path rule and the read (IO). `hbs_plan::close_imports` is the one closure function (pure; the reader is passed in): it takes the root file already parsed and returns `SourceFile`s keyed by `LineId` with `hbs_plan::ImportTarget`. `hbs_plan::listed_profiles` names the profiles of the `duts` lines | one resolution for `hbs_cli` and `hbs_workspace` that also works on an unsaved buffer; no second enum, no mapping from line numbers to ids, and `hbs_files` does not parse `.hbt` (design 11: codec, discovery, digests, image reader) |
| 16 | Images: annex A `ImageFact` carries only a state; annex B says the plan compares segments with `flash_regions`; annex C hands segments to the guard | `ImageFact::Present { digest, segments }`; preflight kind `ImageOutsideRegions` (contract 25); the guard's run-time check reads the same facts, which reach the engine as `RunnablePlan::images` (set by `into_runnable` from the preflight input) **[OD-5]**; one range type `hbs_schema::AddressRange` (inclusive `first ..= last`) for image segments, `flash_regions` and the fact | one source for both checks, computed once by the IO layer |
| 17 | `ScopeSeg` for file setup and teardown (asked by annex C R-3; annex A adds only `Step`, `Call`, `Iter`) | no new segment: the paths `File, Setup` and `File, Teardown` of stage 1; the record `scope` words are `file_setup`, `file_teardown` | the segments exist; the document of contract 25 states the two paths |
| 18 | Unit table for reading a record: annex C passes a live `&UnitTable` to `decode_line`, `read_run`, `read_attachment`; annex B F-5 proposed that the header lists the unit declarations | the header gains an optional member with the non-product unit declarations of the run; a record is read with the table built from its own header; a symbol the header does not declare decodes to a value that keeps its text ("이 버전이 모르는 값"), never a line error | a record must stay readable after the pack changed or left (design 7: the result is a projection of the record; FB-2). The first version dropped annex B's proposal without a row here |
| 19 | A run in which nothing is selected or every selected test is skipped: annex A 4.2 item 10 makes it the preflight refusal `NothingSelected` (exit 2, no skipped scopes); annex C 3.3.4 rule 6 and contract 48 make it a run with exit 3 | not a refusal: the run writes the skipped scopes and exits 3; `NothingSelected` leaves `PreflightKind` | design 7 exit codes (3 = nothing ran); `hbs_cli.md` (2 = preflight refusal) |
| 20 | Rating and address ranges in several types: `hbs_bench::Rating`, `hbs_catalog::TwinRating`; `hbs_files::Segment { address, length }`, `AddressRange` | `hbs_schema::Rating` and `hbs_schema::AddressRange`, one each | no mapping code and no second end convention inside a destructive-write check (AGENTS 10) |
| 21 | Shape of a fix: annex A `Vec<Patch>`; the first version of this plan `Vec<Fix>`; the G plan one fix per diagnostic (`has_fix: bool`) | `quick_fix -> Result<Vec<Patch>, FixRefusal>`: one fix per diagnostic | both lanes agree; no kind has two fixes (annex A 3.2 item 10) |
| 22 | Where pack units are declared: design 3 (the type file), design 4 (`[[unit]]` of the manifest); annex B takes both | stage 2: the type file only; a type file uses product units and the units it declares itself; the manifest's `[[unit]]` is refused with a named finding and is still open **[OD-41]** | the simulator receives type files only, and the handshake digest must cover everything both ends decode with |

## 3. Cross-crate vocabulary

Only what more than one contract reads. Details in the annex sections named.

### 3.1 `hbs_schema` (contract 14, widened by 22, 24, 25; one unit)

| Item | Change | For |
|---|---|---|
| `ValueType` | + `Bytes`, `Address`, `Path`, `Image`, `Role(TypeName)`, and a type word for a unit symbol **[OD-45]** | 22, 24 |
| `Value` | + `Bytes(Vec<u8>)`, `Address(u64)`, `Path(String)`, `Role(Name)`; an image value is a `Path` | 22 |
| `Tolerance { center, tolerance }`, `Tolerance::bounds` | new; absolute or ratio; exact or `Inexact`, never rounded | 22, 25 |
| `ScopeSeg` | + `Step(u32)`, `Call(u32)`, `Iter(u32)`; texts `step:<k>`, `call:<line>`, `iter:<i>` **[OD-27]**; `as_text`/`parse` real | 25, 29 |
| `Severity` | + `Hint` (`hint`) **[OD-21]**; not `#[non_exhaustive]`: the row adapts `hbs_cli`, `hbs_plan::into_runnable` and `crates/hbs_simhost/src/text.rs:160` (it filters `!= Severity::Warning` and would list a hint among the errors) | 25 |
| `DiagnosticData` | + a variant that names the profile a finding was found in | 25 |
| `Dimension` | + `Temperature`, `Data`, `DataRate`, `Pack(Name)`: the name is the dimension's qualified name (`<pack id>.<word>`), so a pack dimension is the same value in every table and in none. `Dimension` loses `Copy`; row a adapts the copies **[OD-41]** | 24 |
| `UnitDecl`, `UnitTable::product` (gains `degC K bit byte kB MB bps kbps Mbps`), `with_units`, `dimension_named`, `dimension_name` | new; `with_units` takes the declarations of all selected packs in one call; a symbol or a dimension name declared twice is refused for both, never a winner **[OD-42]** | 24, 26, 29c (the table of a record) |
| `Rating { kind, min, max }` | new; the one rating type: what an opened endpoint reports, what a twin declares, what `intersect` takes (section 2 item 20) | 23, 24, 29 |
| `AddressRange { first, last }` | new; inclusive at both ends; image segments, `flash_regions`, `ImageFact` | 23, 25, 29 |

### 3.2 Names used across contracts

| Concept | The one name | Owner |
|---|---|---|
| registry value handed around | `hbs_catalog::RegistrySnapshot { generation: Generation, content: Digest, registry: Arc<Registry> }` | 26 |
| what the loader gives the pure builder | `hbs_catalog::RegistryParts`, made by `hbs_files::load_registry`: per found pack the place, the manifest data and the *read and parsed* type files (`hbs_schema` trees with their digests), no decoded type. `Registry::build(parts, product_units)` selects versions and pins, merges the unit declarations of all selected packs into one table, and only then decodes the type files with that table; it never fails, problems are content | 26, 23 |
| a command of any kind | `hbs_catalog::CommandDef` with `CommandKind { Member, Keyword, Group, Code }` | 26 |
| effect of a verb for a role | `DeviceType::effect_of(verb, safe_word)`; safe state of a role `safe_for(safe_word)` | 24 |
| the word that means "not known" | `ReadingField::not_known` **[OD-39]**. One rule wherever a condition is evaluated: a condition over a declared not-known word is neither true nor false | 24 (data and the rule's text), 29d (verdicts L5, the end-state table, the guard, `wait until`, watches) |
| limit of a role | `DutProfile::limit(role, kind) -> LimitLookup`, with `[role.<r>.limits]` **[OD-10]**; effective limit with a rating: `hbs_bench::intersect` | 23 |
| rating | `hbs_schema::Rating`, one type (section 2 item 20); `hbs_bench::intersect` and the twin data both use it | 14 (row a) |
| value a test reads with `$dut.<path>` | `DutProfile::value_at(path) -> DutValue`; the set of paths is closed (annex B D-2.2) | 23 |
| plan input | `hbs_plan::PlanInput { files, registry, dut, listed }`: `files` is the closure of one test file from `close_imports`, `files[0]` the test file. A run of several test files is one plan built from several inputs **[OD-66]**; whether `dut` may be absent is **[OD-70]** | 25 |
| import closure | `hbs_plan::close_imports` (pure) over `hbs_files::read_import` (IO); `hbs_plan::listed_profiles` (section 2 item 15) | 25, 23 |
| completion result | `hbs_plan::Completion { candidates, omitted }`, bound `hbs_plan::COMPLETION_ITEMS_MAX` (the G plan names it and defines none) | 25 |
| stream in engine and record | `hbs_record::StreamRef` | 29 |
| event of a twin | `hbs_sim::TwinEvent { role, reading, at, fields }` | 24 |
| stage word of a command | `hbs check` and `hbs plan` print 정적 검사; `hbs run --simulated` 시뮬레이션 실행 (`ux.md` 3) | 48 |

### 3.3 Diagnostic kinds

Kinds of design 6.9 and of stage 1 keep their spelling. New kinds are proposals; each contract author fixes the final spelling in its document (S1-C OD-27 rule), and the error corpus of contract 22 lists the kinds of all N-lane crates (annex B F-1). Layers: `hbs_script` gives `syntax` and `structure`, including the place rules of 6.6 that need only the text **[OD-18]** (so `always-needs-window` and `empty-window` move from `PlanKind` to `ScriptKind`); `hbs_plan` gives `binding`; decoders keep their stage-1 layers. Tables: annex A 1.2, 1.3, 3.3; annex B D-2.2, D-3.2.

### 3.4 Bundle B and record part B

Methods `device.subscribe`, `device.mark`, `device.credit`, `device.event`, `log` (annex C 3.2.1); semantics B1 to B17, V1 to V6, E1 to E10, L1 to L5, W1, W2, T1 to T4, X1 to X4, S1 to S6, H1 to H5 of annex C 2 are the text of `hbs_wire.md`, `hbs_engine.md` and `hbs_sim.md`. Record lines: new kinds `subscribe`, `mark`, `event`, `let`, `resource`; widened `header` (pack list with states, unit declarations, listed inputs **[OD-8]**), `enter`, `leave`, `action`, `read`, `wait`, `verdict` (annex C 3.3.1). No version line rises **[OD-9]**. One restriction on annex C: E3 (the reported bound of an item as the window instant `e`) and B16 (a) (`through_ns` on the run clock counts as a watermark) hold only on a simulated run, where virtual time belongs to the engine through `sim.advance`. On any other target the barrier end is used and adapter watermarks do not count until contract 32 maps clocks. `hbs_engine.md` states this as the named exception to guarantee 7 of its section 8 ("장비가 알린 시각은 … 판정에 쓰이지 않는다"), so that the semantics that freeze with bundle B do not let an adapter decide a verdict with its own stamps.

### 3.5 Digests

- Type set digest: stage-1 rule and function unchanged; it is what both ends of a simulated session compare (`manifest_sha256`). It covers everything both ends decode with, because in stage 2 a type file uses only product units and the units it declares itself (section 2 item 22).
- Pack digest: SHA-256 over `file <path> <file digest>` lines of the listed files, sorted.
- Registry content digest: lines `pack <id> <version> <pack digest>` of selected packs and `pin <type name> <major>`, sorted. It is `RegistrySnapshot::content` and the `registry` line of the run input digest.
- Run input digest: one `dut` line per file of the profile chain, leaf first; lines for imported command files, the DUT procedure file and listed profiles **[OD-69]**; `registry`. The exact lines are fixed by contract 26 in `hbs_files.md` in row f (annex B D-4.4 fixes two of them already), with one hand-hashed sample and its hashed text in `digests/registry.txt`; S2-N8 closes against that file. Contract 48 only refers to the text. The comparison of the reference runs with `runs.txt` is S2-N16b's (the stage-1 pattern: S1-C decisions 16).

## 4. Per contract

Each entry: crates and documents, what it covers, what this plan adds to or changes in the annex, what the contract row tests, what the wave packages close.

### Contract 22: full grammar, meaning table (text part), corpus, edits, `format` (`hbs_script`; widens 15 and 14)

- Annex A 3 in full (surface 3.1, behaviour 3.2 items 1 to 13, kinds 3.3, non-assumptions 3.4, fixtures 3.5, tests 3.6, wave acceptance 3.7), with the folder change of section 2 item 3.
- **Added for the G lane (request N-1):**

```rust
pub struct Token { pub range: ByteRange, pub class: TokenClass }
#[non_exhaustive] pub enum TokenClass { Keyword, Role, Member, Argument, Number, Unit, Text, Reference, Operator, Comment, Title, Broken }
pub fn tokens(document: &TextDocument, script: &Script) -> Vec<Token>;                    // S; in document order, never overlapping
pub struct OutlineItem { pub line: LineId, pub kind: OutlineKind, pub title: Option<String>, pub depth: u32 }
pub enum OutlineKind { Test, Step, Setup, Teardown, Group }                                 // + Copy
pub fn outline(script: &Script) -> Vec<OutlineItem>;                                        // S
// one fix per diagnostic (annex A 3.1 and 3.2 item 10; section 2 item 21); the title text is the showing layer's, keyed by the diagnostic's kind
pub fn quick_fix(document: &TextDocument, script: &Script, diagnostic: &Diagnostic) -> Result<Vec<Patch>, FixRefusal>;
```

  A class is what the line's form says the token is, never a guess from its spelling (AGENTS 2 rule 1): a token of a `Broken` line is `Broken`. The author fixes the class list against the six colour kinds of the G plan (OD-G-4) and reports the mapping **[OD-33]**. `Script::indent_unit` already answers the indentation unit.
- **Shape changes (W-3) the row adapts:** `NodeKind::Expect`/`Always` payload, `Uses::type_name`, `Action::vendor`, `Operand::Reading::args`, `ScriptKind` (not `#[non_exhaustive]`).
- **Depth is bounded, and this is not the author's choice.** The depth of the tree is bounded by a constant of `hbs_script` (`MAX_DEPTH`; value and reason by the author, RS-5). A line nested deeper gets the `structure` diagnostic `depth-limit` and stays in the tree as a broken line. The kind is in `ScriptKind` and in the corpus from row b on, so no later row changes the enum for it (`ScriptKind` is not `#[non_exhaustive]`). Every recursive consumer (build, format, edit, outline, tokens, and the derived `Clone`, `PartialEq`, `Debug`, `Drop` of `Node`) relies on this bound (ER-5); design 11's "임의 깊이" is read as "any depth up to the bound" and L-1 says so.
- **Contract-row tests:** annex A 3.6. **Wave:** S2-N4a closes 3.7 items 1 to 4 and 7 plus `tokens` and `outline` (coverage property: token ranges cover every code byte of every typed line exactly once); S2-N4b closes items 5, 6, 8.
- The demo `.hbt` files, `suite.hbt` and `stream_faults.hbt` join the lossless property set of the crate as file lists in fixtures (row g), not as corpus of this contract.

### Contract 23: the full TOML schemas (`hbs_bench`, `hbs_files`; widens 16)

- Annex B D-2 in full, with the std pack path of W-5.
- **Added to `hbs_files`:**

```rust
// one import of one file: the path rule and the read (section 2 item 15; design 6.3, 6.8; WU-7)
pub enum ImportRead { File { path: PathBuf, file: InputFile }, Missing, CaseMismatch { on_disk: String }, NotText, NotInThisStage }
pub fn read_import(importing_file: &Path, written: &str) -> ImportRead;                      // S
// document kind by file name (request N-3 of the G lane)
#[non_exhaustive] pub enum FileKind { Test, DutProfile, SimModel, Bench, Project, PackManifest, TypeFile, Other }   // + Copy
pub fn kind_of(path: &Path) -> FileKind;                                                     // real, table test
```

  `read_import` resolves the written path relative to the importing file's folder with `/` separators and compares the case with the name on disk. It does not parse `.hbt`. Following the imports of imported files, the bound on the number of files and the cycle report belong to `hbs_plan::close_imports` (contract 25), which calls a reader the loader builds from this function (the workspace gives its buffer for an open document instead). The procedure file of a profile (`procedures`, **[OD-11]**; the key is decoded by `hbs_bench` in this contract, so the answer is needed before row d) is read with `read_input` by the caller. `kind_of` is the table `*.hbt`, `*.dut.toml`, `*.sim.toml`, `*.bench.toml`, `hbstudio.toml`, `pack.toml`, `*.type.toml`; it reads no content.
- **`hbs_files` gains normal dependencies** `hbs_catalog` and `hbs_bench` (allowed by `layers.json`: `@pure_data`). It needs neither `hbs_script` nor `hbs_plan`: the closure is the plan's and the type files are decoded by the catalog.
- **Changed against annex B D-2.**
  - `DutProfile::safe_order` is `Option<Vec<Name>>`. An absent key is `None`. A declared empty array is refused by the decoder (`safe-order-empty`), so "declared" and "absent" never look alike (design 7: without it the reverse energize order holds).
  - `flash_regions` and image segments are `hbs_schema::AddressRange`; ratings are `hbs_schema::Rating`.
  - `[var]`: a TOML string is text. A quantity is written in an explicit form **[OD-68]**; the type of `$dut.var.x` is never guessed from the spelling of a string (AGENTS 2 rule 1).
  - There is no `load_pack(found, units)`. `hbs_files` discovers packs, reads, digests and parses TOML, and hands trees to `Registry::build` (contract 26).
  - A folder without `pack.toml` in the product place is a discovery problem that names the folder; an installed product whose std manifest is missing must say so (AGENTS 2 rules 2 and 6). In the project place such a folder is still not a pack.
  - The user place is not read in stage 2 **[OD-62]**: `load_registry` reports it as one problem ("not read in this stage"), never as an empty place. If the lead answers otherwise, the place comes from one function `hbs_files::user_pack_place() -> Result<PathBuf, InputError>` that both loaders call, a failed known-folder call is a visible load error, and row c adds the `windows` feature to the manifest of `hbs_files` as a protected entry (dependencies.md gives the known-folder use to `hbs_files`).
- **Contract-row tests:** annex B D-2.4. **Wave:** S2-N7 (`hbs_bench`, annex B D-2.5 first item), S2-N8 (`hbs_files`, D-2.5 second item, plus the `read_import` cases: missing, case mismatch, not text, a path with Hangul and a space; the digest lines against `digests/registry.txt`). The cycle and bound cases of the closure are S2-N9a's.

### Contract 24: all type files with twins; the twin model (`hbs_catalog`, `hbs_sim` pure part, `hbs_schema` units, std pack; widens 17, 44, 14)

- Annex B D-3 in full, with: the pack written to `fixtures/s2/packs/std/` (W-5); the world surface of section 2 item 6; the stage-1 fixtures `supply_v1()`, `registry_two_majors()`, `registry_with_destructive()` and `TEXT_SUPPLY` kept as they are (new fields empty) and the stage-2 values under new names (`std_supply_v1()`, `std_relay_v1()`, …, `registry_std()`), so that the stage-1 tests stay green until S2-CX.
- What annex C asks of this contract (R-1, R-4, R-5) is covered: event readings with fields, default field and filter parameters; `not_known`; started forms as `[stream.<s>]`; twin `emit`. **Not covered by annex B and added here:** the *state pairs* of a type (annex C H1: "a verb the type declares as the first of a state pair") and the declared latency and confirming reading of a verb (annex A X-5, X-6). The type file gains, per verb, `holds = "<name>"` / `releases = "<name>"` and `confirmed_by = "<reading>"`; `Timing::typical` is the latency. Spellings and whether `releases` may be inferred from the safe verb are **[OD-40]**; nothing is read from a verb's name.
- **Safe states the engine can execute (changed against annex B D-3.3).** Design 3 gives `console` the safe state `close`, confirmed by `state == closed`, and `can` the safe state `bus_off`, confirmed by `state == off`. In annex B neither word is a verb of its type and neither `state` reading has a twin entry. The stage-1 engine stores a safe plan and safes every opened role (`hbs_engine.md` 5.1, 5.7), and the simulator rejects a safe plan whose target is not a verb of the type (`hbs_sim.md` 21). So `s1_boot` (role `uart`) and `s3_cycle` (role `bus`) would end with 알 수 없음 and exit 2 while their references expect 0. Therefore:
  - `console` and `can` declare their safe verbs with an effect class, and the `state` readings, with twin entries **[OD-63]**.
  - Decode rule: a type with a twin has a twin entry for every safe verb and every safe-confirm reading of every safe position, and for every reading a verb names in `requires_fresh` or `confirmed_by`. A type file that breaks the rule is refused with a named finding (`twin-incomplete`). The std files and the demo type are checked by it in the contract row.
  - A position that sends nothing (debugger `leave`) contributes no entry to the safe plan. What the end-state table shows for such a role is **[OD-64]**; no row of `hbs_engine.md` 5.7 covers it today.
- **Pack units** are declared in the type file that uses them, and a type file uses product units and its own only; a unit of another file is a named finding (section 2 item 22, **[OD-41]**).
- **The not-known rule** (3.2) is written here as data and text: a condition over a declared not-known word is neither true nor false. `hbs_engine.md` refers to it for every place the engine evaluates a condition. For the `when` conditions of twins and models the author states the reading (proposed: the condition does not hold and no alternative branch is taken) and lists it for confirmation (OD-33).
- `hbs_sim.md` is split: sections 1 to 16 (pure world) belong to this contract's rows; sections 17 to 27 (host) to unit 29e.
- **O1:** the type set is fixed by merging this contract; the lead asks the owner once more before that merge (L-12).
- **Wave:** S2-N1 (`hbs_schema`), S2-N6 (`hbs_catalog`, type part), S2-N10 (`hbs_sim`: annex B D-3.9 third item, the demo twin table, and the split-advance property with events of annex C 3.5.2).

### Contract 25: full plan IR, static checks, preflight, completion (`hbs_plan`; widens 43 and 14)

- Annex A 4 in full (surface 4.1, behaviour 4.2 items 1 to 13, non-assumptions 4.3, fixtures 4.4, tests 4.5, wave acceptance 4.6, limits 4.8, code commands 4.9), with: `ImageFact` and `ImageOutsideRegions` of section 2 item 16; plan fixtures and `.plan` files for every scenario id of section 1.3 that has a test file (`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `ex_boot` for both profiles, `demo_fan`, `demo_fan_limit`); the engine side of the IR change is `NotInThisStage` (section 2 item 1).
- Plan checks that annex B hands over (F-3) and annex A does not list; each gets a kind and a row in `fixtures/s2/checks/`: the role's `safe` word unknown to the type or missing where the type has positions and no default (`safe-word-unknown`, `safe-word-missing`); a `safe_order` that names a role the profile does not have (`safe-order-unknown`, error) or leaves out an opened role (`safe-order-incomplete`; meaning and severity under **[OD-65]**). Under a simulated target, preflight answers `CannotSimulate` with the member named for a type with `twin = "none"` and for every member without a twin entry that a test uses **or that the engine itself calls for a role of the plan**: the safe verb and the safe-confirm reading of the role's position, `requires_fresh` and `confirmed_by` readings, the `[identify]` reading. (The decode rule of contract 24 makes this impossible for a well-formed type; preflight still checks, because a pack file is external input.) For a bench (the pure function of **[OD-36]**): a driver of a pack that is not enabled is refused.
- What annex C asks (R-3) is covered by annex A 4.1 except one item, added here: the per-observer flag "stimulus unconfirmed" (`Observer::stimulus_unconfirmed: bool`). The plan sets it unless the DUT role's `needs` guarantee the group that holds the confirming reading; the type's ceiling is not enough, because groups are reported per opened device (design 3: a relay without `readback` is 지령(미확인)). The engine copies the flag to the verdict note, and also sets the note when the origin it observed for the stimulus' confirmation is not a confirmation. It never clears it.
- **Completion (request N-5 of the G lane) [OD-34]:**

```rust
pub struct CompletionInput<'a> { pub files: &'a [SourceFile<'a>], pub file: usize, pub offset: usize,   // the closure, as PlanInput has it; `file` indexes `files`
    pub registry: &'a Registry, pub dut: Option<&'a DutProfile> }     // the procedure file travels as in PlanInput
#[non_exhaustive] pub enum CandidateKind { Keyword, Role, Member, Argument, Unit, Word, DutValue, Group, Type }
pub struct Candidate { pub label: String, pub kind: CandidateKind, pub patches: Vec<Patch>, pub help: Option<String> }
pub struct Completion { pub candidates: Vec<Candidate>, pub omitted: usize }   // omitted > 0: the list was cut; never a marker element
pub const COMPLETION_ITEMS_MAX: usize = 200;                                   // the one bound; the G plan names this constant and defines none
pub fn complete(input: &CompletionInput<'_>) -> Completion;          // S; order of design 5; `help: None` is "제공 안 됨"
```

  A candidate that needs a `uses` line carries the `InsertUses` patch of contract 22. The function is pure and reads no clock and no file. With the closure it offers the groups of imported files, the `dut.<name>` procedures and the `$name` of a `let`, a loop variable or a `param`, so the editor offers what `hbs check` accepts. A cut is the count `omitted`, never an element of the list. `hbs_plan.md` states the order inside each category (design 5 fixes only the order of the categories; proposed: the order of declaration in the type file, the profile and the test, with no re-sorting), and row h1 writes one hand table `hbs_plan::fixtures::completion_cases()` (position, expected labels in order, expected patches, expected `omitted`) from design 5, design 6.10 and the std type files. The G fixtures reuse this table and write none of their own (section 8).
- **Added: the closure and the listed profiles (section 2 item 15).**

```rust
pub enum ImportSource { File { path: String, bytes: Vec<u8> }, Missing, CaseMismatch { on_disk: String }, NotText }
pub fn close_imports(root: RootFile<'_>, read: &mut dyn FnMut(&str, &str) -> ImportSource) -> Closure;   // S; pure. root = path, document, script; read(importing path, as written)
pub const MAX_CLOSURE_FILES: usize;                                                                       // a cut is `ClosureLimit` in the result, with the limit
pub fn listed_profiles(script: &Script) -> Vec<Name>;                                                     // S; pure: the profile names of every `duts` line, in file order, once each
```

  `Closure` owns the files it read and lends them as `SourceFile`s whose imports are keyed by the `LineId` of the import line and resolved to `ImportTarget`; a cycle is reported as files that import each other (`import-cycle`). The root is taken already parsed, so an editor passes its buffer and `hbs_cli` passes the bytes it read: equal saved files give equal closures in both (CHK-5). Both loaders call `listed_profiles` and then load exactly that set by the rule of **[OD-69]**.
- **Several test files in one run [OD-66].** With the recommended answer, `hbs_plan` builds one run-level plan from one `PlanInput` per test file, in argument order: the role set is the union, one role name bound to two types or two `safe` words is a plan error that names both files, and `RunnablePlan` holds the file scopes in order. `Engine::new` keeps its signature. The surface is written by row h1 after the answer.
- **Other changes against annex A.** `PreflightKind` has no `NothingSelected` (section 2 item 19): `selected` may be empty and the run then exits 3. `expansion-limit` uses `hbs_catalog::MAX_CALL_DEPTH`, the constant the catalog uses when it derives group effects (contract 26), so one bound has one owner. Whether `build` runs without a profile is **[OD-70]**.
- **Wave:** two packages, one after the other. S2-N9a closes: `build` equal to the plan fixtures of every scenario id, expansion, values, class rules, `close_imports` (cycle, bound, case mismatch through a scripted reader), `listed_profiles`, and `complete` against `completion_cases()`. S2-N9b closes: the static checks (annex A 4.6 with `fixtures/s2/checks/`), the binding lines of the corpus and `boot.messages`, the handed-over checks, preflight; stubs removed. `render` is real in row h1 (its row test compares `render(plan_<id>())` with `<id>.plan`), so no wave package closes it.
- Still open by design: edit impact **[OD-37]**.

### Contract 26: the registry snapshot (`hbs_catalog`, loader in `hbs_files`)

- Annex B D-4 with the changes below. The pack admission rule is **[OD-4]**; the mapping from `hbs_bench::PackManifest` to `RegistryParts` lives in `hbs_files::load_registry` and needs no layer change **[OD-48]**.
- **Who decodes, and when (changed; critique arch-1).** Annex B let `hbs_files` decode each pack's type files with a unit table made for that pack, and `Registry::build` make a second table. Types decoded under one table would then be compared under another. Now: `RegistryParts` carry, per found pack, the place, the manifest data and the read and parsed type files (`hbs_schema` trees with digests). `Registry::build` (pure) selects versions and pins, collects the unit declarations of all selected packs, builds one table (a symbol or dimension name declared twice: neither is added, both packs get a problem, and a type that uses the refused unit gets a problem instead of a decoded value), and only then decodes the type files with that table. A pack dimension is its qualified name (3.1), so values of two registries or two generations compare by meaning. `Registry` exposes the selected packs with their digests; the supplier computes the content digest from that.
- **States.** A pack in the product place that nothing verified has its own state (name by the author, shown with a `ux.md` 3 word); in stage 2 that is every product-place pack, because no install list exists **[OD-46]**. It is not the state that needs no admission. A pack with code that does not contribute (**[OD-4]**) and the unread user place (**[OD-62]**) are problems of the registry, each with its reason.
- **Call depth.** `hbs_catalog::MAX_CALL_DEPTH` bounds nested group calls. The catalog derives each group's effects once (memo by command id), so a diamond of groups is visited once per group, and reports recursion as `GroupRecursion` and depth as its own problem.
- **Run input digest lines** (3.5) are written in `hbs_files.md` by this contract's row, with the sample in `digests/registry.txt`.
- **Fixtures added:** `hbs_catalog::fixtures::parts_two_dimensions()` (two selected packs that each declare a dimension and a unit; hand-made parts, no file) and `parts_unit_conflict()` (two packs declare one symbol), with the expected registry content as hand-written values.
- For the G lane (request N-4): `RegistrySnapshot` with `Generation`; the loader does the IO (`hbs_files`), the catalog stays pure; per-pack issues are `PackPart::problems` and `Registry::problems()`; help of a verb, reading and parameter is `CommandDef::help` / `CommandParam::help`, `None` meaning "제공 안 됨". The supplier of generations is the workspace service (contract 27) or `hbs_cli` for one run **[OD-49]**.
- **Wave:** S2-N6 (annex B D-4.5 "S2-D1 closes"; plus: a quantity in a unit of one pack does not bind to a parameter typed with the other pack's dimension, and the conflict case), S2-N8 (`load_registry` over `fixtures/s2/packs/`, the example project and the demo project).

### Contract 29: protocol bundle B and the run semantics (widens 18, 19, 20, 21 engine part, 44 host part)

Units as annex C 3, with the changes of section 2 (items 6, 9, 13, 14) and these rows of interfaces.md 3.3 registered under 29 **[OD-7]**:

| Unit | Crate, document | Content (annex C) | Wave package |
|---|---|---|---|
| 29a | `hbs_rpc`, `hbs_rpc.md` | `Server::notify`, `Lane::Flow`, `Connection::notify_in` (3.1). **Added:** the receive-order guarantee, written into the section "받는 쪽 분류": the future of a reply becomes ready only after every message read before that reply is in `Events` or counted as dropped (V5, W2 and B13 of annex C rely on it). The slot count of `Flow` is a public constant of `hbs_rpc` | S2-N2, with a process test: a served child writes notifications and then the reply; when the future is ready the parent finds all of them in `Events` |
| 29b | `hbs_wire`, `hbs_wire.md` | the five message bodies, `MessageClass`, `data_from_wire`/`data_to_wire`, the value spelling with `as` for `values` and `data`, the content of `ratings` (annex B OD-D-10), the widened virtual time rule (3.2, 2.5) | S2-N12 |
| 29c | `hbs_record`, `hbs_wire::record`, `hbs_run_store`; `hbs_record.md`, `hbs_run_store.md` | line kinds and members, the header's pack list, values, fold rules part B, attachments (3.3) | S2-N11, S2-N12, S2-N13 |
| 29d | `hbs_engine`, `hbs_engine.md` | `Input::{Subscribed, Marked, Stream}`, `Effect::{Subscribe, Mark, Capture}`, the driving model, sections 2.6 to 2.13, end safing by `safe_order`, the guard additions with their order and surfaces (below), the stream port mapping (1.4), the process-free table (3.4 and 1.4) | S2-N14 |
| 29e | `hbs_simhost`, `hbs_sim.md` 17 to 27 | serving subscriptions, credit, mark, early stop by the loop of section 2 item 6 (3.5.2); the launch arguments (document part and argument skeleton have this one owner; contract 48 refers to them) | S2-N15 |
| 29f | `hbs_cli`, `hbs_cli.md` 6.5, 9, 11 | effects and inputs of streams, `STREAM_CREDIT`, `STREAM_BUDGET` (asserted at compile time not to exceed the `Flow` slot count of `hbs_rpc`), reply mapping (3.6). The intake (subscription map, credit rule B8, checks B9, item decoding) is written against a connection and a registry, not against the simulator launch **[OD-71]**. `log`: one stderr line per message up to a per-run code constant, then one line that counts the rest (RS-5) | S2-N16b |

- **The unit table of a record (section 2 item 18; unit 29c).** The header's optional member `units` lists the non-product unit declarations of the run's registry (symbol, dimension name, factor), under the growth rule of **[OD-8]** and **[OD-9]**. `hbs_wire::record` gains a function from a header to its `UnitTable`. `decode_line` and `encode_line` take a `&UnitTable` that the caller built from the header with it; `read_run` and `read_attachment` take no table and build it themselves. A symbol the table does not hold decodes to a value that keeps its text, never a line error and never a guess; the rule of `hbs_wire.md` 8 (an unknown symbol is `WrongType`) stays for bundle messages and no longer applies to record lines. The header's `packs` entries are {`id`, `version`, `digest`, `state`}; a place that was not read is one entry that says so. `FoldError` gains a variant for scope nesting deeper than an `hbs_record` constant: a record is external input, and `fold` and the drop of its result must not recurse without bound (ER-5). The change of Rust surface of functions frozen with the record core is confirmed under **[OD-9]**.
- **The guard (unit 29d).** It keeps taking every check from declarations and stays below the plugin layer; arming, tokens and the bench target stay with contract 32. With **[OD-5]** (a) stage 2 adds the following, on the simulated target only (no other target exists before the gate). Every rule below is text of `hbs_engine.md`, not a choice of S2-N14.
  1. *Order.* The checks of `hbs_engine.md` 6.1 run first, unchanged and in their order. Then: group offered; rating and limit (`hbs_bench::intersect` of the profile limit with the opened `ratings`; a call beyond it is refused, never clipped); `allow_unguarded` for an `unguarded` verb; for a `destructive` verb the region check and then the identity check (last, because it is the only check that sends). The first refusal wins and is recorded with its kind.
  2. *Group.* A member of a group that the opened endpoint did not report (`OpenedRole::groups`) is refused at call time with an outcome word. Preflight cannot know it, because nothing is opened (design 7).
  3. *Region.* A `load` or a memory write is allowed only inside `flash_regions`, compared as `AddressRange`s with the segments in `RunnablePlan::images`. An image fact that is not `Present` with segments refuses the call (design 7: "읽지 못하는 형식은 거부한다").
  4. *Identity.* `[identify]` names a reading of a role and the expected value. It does not use the opaque `identity` member of the open reply, which stays open for contracts 31 and 32. The engine issues that read immediately before the first `destructive` call of the run **[OD-67]**: design 7 says "at the first moment the reading is possible", no declaration says when that is, and the engine must not infer it from a verb named `connect` (AGENTS 2 rule 1). Outcomes: equal, the call goes out; different, the call is refused and the run is safed, and the record carries both values; the read is not `done`, lacks the field, returns the declared not-known word or has a weak origin, the call is refused with its own refusal kind and nothing destructive is sent. A profile without `[identify]`: a `destructive` verb is refused as in stage 1.
  5. *Surfaces (W-3, by name).* `OpenedRole { role, channels }` gains `ratings: Vec<hbs_schema::Rating>` and `groups: Vec<Name>`, typed by unit 29b from the open reply; `RunnablePlan` gains `images`. `Engine::new(plan, registry, dut, config)` and `RunConfig` (`Copy`) keep their shape. No wave package adds a surface.
- **End safing (unit 29d; changes annex C H5, which kept the stage-1 order).** The stored safe plan and the end safing follow the profile's `safe_order` when it is declared, and the stage-1 order (reverse of first energize, then opened order) when it is not (design 7). Roles a declared order leaves out: **[OD-65]**. The end-state table of `hbs_engine.md` 5.7 gains the row for a confirm read that returns a not-known word (알 수 없음, not 실패) and the row for a position that sends nothing **[OD-64]**.
- Bundle B freezes after S2-N16b with two named limits written into the decision file: no level-stream consumer **[OD-56]**, no bench clock mapping for watermarks (contract 32).

### Contract 30: the demo pack, part 1 (pack files, no crate; `docs/interfaces/demo-pack.md`)

- Annex B D-5 in full. The proof rule: no file under `crates/*/src/` outside `src/fixtures/`, and no file under `packs/` or `fixtures/s2/packs/std/`, names the pack, its type, its unit or its command. A scan for it is follow-up L-7.
- ACC-2.6 closes in S2-N14 (process-free, plan of `demo_fan` against `World`) and S2-N16b (`hbs run` on the demo project with the real simulator against `demo_fan.run.jsonl` and `demo_fan.transcript`).

### Contract 48 (proposed): command line and loading of stage 2 (`hbs_cli`, launch arguments of `hbs_simhost`; widens 21 CLI part) **[OD-7]**

- **Document:** `hbs_cli.md` (commands, loading, selection, messages). The launch arguments are unit 29e's part of `hbs_sim.md` and the run input digest lines are contract 26's part of `hbs_files.md`; this contract refers to both and writes neither.
- **Covers:** `hbs fmt`, `hbs check`, `hbs plan` (annex A 5: arguments, exit codes, the 7.3 line form, stage word). `hbs check` prints every test it did not check against the given profile as 건너뜀(이유) under 정적 검사, so a file whose tests do not apply never reads as a clean check (`ux.md` 3: a skip always has its reason). `hbs run` with several test files **[OD-66]**, `--test`, `--tag` (`hbs_plan::Selection`). The loader: `find_project`, the product and project pack places **[OD-62]**, `load_registry`, `Registry::build`, generation 1, `read_profile_chain`, `close_imports` over `read_import`, the listed profiles **[OD-69]**, the procedure file, images to `ImageFact`s. What the simulator is given: one `--input dut` per chain file, leaf first **[OD-47]**, and one `--input type` per type of a role of the run's profile, bounded by a code constant with a named error (not one per type of the registry: the command line would grow without bound and the simulator would decode types no role uses). The header's inputs, pack list and unit declarations. Exit code 3 when nothing is selected or every selected test is skipped, with the skipped scopes written (section 2 item 19). The Korean message table for every new load, decode and usage error (S1-C decisions 6 item 5).
- **Refused as before:** `--bench`, `--arm`, `--image`, `--require`, `safe`, `pack enable` (usage error naming the option; stage 3).
- **Skeleton:** the document text, and stubs for functions that are new. Pinned stage-1 answers stay (W-2 (a)): `fmt`, `check`, `plan`, `--test`, `--tag` and a second test file keep answering `NotSupportedYet { option }` with the line `hbs: <option>: 쓸 수 없음(이 단계에 없음)` (`hbs_cli.md` 3.3 and its test item 4) until S2-N5, S2-N16a and S2-N16b implement them. No contract row turns a pinned answer into `NotInThisStage`. `STD_TYPE_FILES` stays until S2-N16b removes it.
- **Wave:** S2-N5 (`fmt`: annex A 5 acceptance lines for `fmt`, the 10 000-line measurement in the report, no test asserts a duration); S2-N16a (the loader; `check` and `plan`: annex A 5 lines, the skipped-test lines, the listed-profile cases); S2-N16b (`run`: annex C 3.6 "wave package closes"; the `a_<id>` references, `pair`, `demo_fan`, `demo_fan_limit`; the comparison with `runs.txt`; the stage-1 loading removed).

### Contract 13, widened: a line move that keeps `LineId`s (`hbs_text`) **[OD-35]**

Requested by the G lane (N-2, OD-G-9; deferred by S1-C decisions 6 item 4). One function on `TextBuffer` that moves a run of lines and keeps their ids, with a stub in the contract row and the wave package S2-N3; `hbs_script::EditPlan` reports ids of the snapshot it was given either way (annex A 3.4). If the answer is "no", the row and S2-N3 do not exist.

## 5. Fixtures and test means

- The rules 1 to 8 of `fixtures\README.md` hold for `fixtures\s2\`. The contract package adds the rows of annex A 6, annex B D-6 and annex C 4 with the paths of section 1.2, and the list of retired stage-1 references (W-5): `fixtures\s1\script\diag\*` from S2-N4a on; the stage-1 process references of `hbs_simhost` and `hbs_cli` from S2-N15 and S2-N16b on (named file by file in the row); `packs\std\types\supply.type.toml` (stage-1 bytes) at S2-CX, where a frozen copy stays under `fixtures\s1\` for the stage-1 type fixture. All other stage-1 references stay (W-5).
- **Byte-for-byte design texts.** The S1 to S3 files and the design-14 files are checked against the design chapters by a contract-row test that embeds the chapter (annex A 3.5). If **[OD-2]** adds `[role.bus]` to the profiles, the lead amends design 14 first so that the check holds.
- **Two hand forms compared early** (README rule 8): `render(plan_<id>())` against `<id>.plan` in the contract row of 25; every step reference of `events_<id>()` names a node of `runnable_<id>()` (row j1, as a test in `crates/hbs_engine/tests/steps/`, the stage-1 home of this check; `hbs_record` has no edge to `hbs_plan`); the `hbs_wire` package compares typed events with record bytes before the engine package starts.
- **Binary fixtures:** the two ELF files are written with explicit bytes and a self-test checks length, magic and digest (annex B D-2.4).
- **Process tests** run under `hbs_testkit::supervise` with the replay peer for `stream_faults`; triggers are events (EOF, exit, refusal), never sleep; the transcript format needs one sentence in `hbs_testkit.md` and no code (annex C 3.2.4), so contract 47 is not widened.
- **Measurement, not assertion:** the 10 000-line parse time (ACC-2.1) is measured by the `hbs fmt --check` process test and written into the report of S2-N5.
- **Test means per criterion:** ACC-2.1 S2-N4a, N4b, N5 (binding lines of the error corpus: S2-N9b); ACC-2.2 S2-N6, N7; ACC-2.3 S2-N8; ACC-2.4 S2-N9a, N9b; ACC-2.5 S2-N10, N14, N16b; ACC-2.6 S2-N14, N16b; ACC-2.8 the freeze after S2-N16b. No criterion needs a person, a device, a screenshot or synthesized input.

## 6. Policy and manifest changes

| File | Change | By |
|---|---|---|
| `crates/hbs_files/Cargo.toml` | normal dependencies `hbs_catalog`, `hbs_bench`; dev-dependency `proptest`. No `windows` feature under **[OD-62]** (a); under another answer the known-folder feature of `windows` (=0.62.2) is added here, which is a manifest change by dependencies.md | row c (protected) |
| `Cargo.lock` | regenerated for the new edges; no new external package | row c (protected) |
| root `Cargo.toml` | none. No crate enters the workspace in the N lane of stage 2 | |
| manifests of `hbs_schema`, `hbs_script`, `hbs_plan`, `hbs_bench`, `hbs_catalog`, `hbs_sim`, `hbs_record`, `hbs_wire`, `hbs_run_store`, `hbs_engine`, `hbs_simhost`, `hbs_cli`, `hbs_rpc`, `hbs_text` | none expected; a row that finds it needs one reports it | |
| `tools/policy/layers.json` | none (`hbs_files` may already use `@pure_data`; `hbs_catalog` does not see `hbs_bench`, **[OD-48]**) | |
| `tools/policy/wire-fields.txt` | + `through_ns`, `mark_seq` | row e, unit 29b (protected) |
| `tools/policy/wire-keys.txt` | + the bundle B and record part B key names (annex C 6) | the lead, after the merge |
| `tools/policy/names.json` or the gate | stage-end allow list for `NotSupportedYet`; scan for the demo pack's names in product source | the lead (L-7) |
| `fixtures/README.md` | one stage-2 section with every path of 1.2 and its owner, and the exception to rule 1 (W-5) | row a, written once from 1.2; row j3 corrects it where a later row reported a difference. No other row edits it |
| `docs/architecture/dependencies.md` | `proptest` gains `hbs_files` as a user | the lead |

No new setting, environment variable, command-line option that selects a place, or fallback path comes from this plan. Version requirements, the three image formats and the search rule are read by hand; no external crate is requested.

Only one package that edits the root manifest or the lock file runs at a time across both lanes (lead.md 4, workflow 1; the rule is per package). S2-C1 is the only N contract package with such an entry and is sequenced with S2-CGa, S2-CGb, S2-CGc; S2-C2 and S2-C3 hold none and can run beside them.

## 7. The work cut

### 7.1 The contract packages S2-C1, S2-C2, S2-C3

Three packages, one after the other, each with its own scope file and its own merge: **S2-C1** (rows a to c), **S2-C2** (rows d to g), **S2-C3** (rows h to j, merged in two parts). Reason for three: the rule "one package with a manifest or lock entry at a time" is per package (lead.md 4, workflow 1); as one package the lock entry of row c would hold back the G contract packages until the last row. One commit per row. A row is ownership inside a package: the gate sees only the package's scope file (given below, without braces and without exclusions), and the table says which unit may touch which of those paths. No two units of one row write the same file; where a file is shared across rows, the table names its one writer per row. "Needs" = merged into the package branch (or main) before the unit starts. Every row: the skeleton compiles, the core gate passes with every N crate that reads the changed crates as `crate` entries (W-1), fixtures return values, every function marked real has its test, a self-test per data file, `NotInThisStage` appears only where the contract section says. At each part merge the lead runs the full gate.

**Step 0 (lead), before S2-C1 starts.**

1. **Base.** The base of S2-C1 is main after S1-15, S1-D3 and the freeze of bundle A are merged. This plan was written against `b91c248`, where `hbs_cli` is the skeleton.
2. **Re-check on that base**, and write the result into the briefs: the answers `hbs_cli` tests pin for `fmt`, `check`, `plan`, `--test`, `--tag` and a second test file; whether they compare stderr exactly (OD-20); the callers of `decode_line`, `encode_line`, `read_run`, `PlanInput`, `OpenedRole` in `crates/hbs_cli/src` and `tests`; the install test; the W-4 list (search for the four names); the adaptation lists of rows a1, c, d1 to d3, e2, h1, i1.
3. Answer the open decisions marked "before row …" in section 10; ask the owner what L-12 lists.
4. Assign the contract numbers (OD-7).

| Row | Unit | Needs | Owns (besides its description documents) |
|---|---|---|---|
| a1 | `hbs_schema` (14 widened for 22, 24, 25, 29: tolerance, value types, scope segments, `Hint`, units and dimensions, `Rating`, `AddressRange`); the stage-2 section of `fixtures/README.md` | base | `hbs_schema` (src, tests). Adaptations: `Severity::Hint` in `hbs_cli` src, `hbs_plan` src, `crates/hbs_simhost/src/text.rs`; `Dimension` without `Copy` in src and tests of every merged N crate that copies one (list from Step 0). `fixtures/README.md` |
| a2 | 29a `hbs_rpc` | base | `hbs_rpc` (src, tests) |
| a3 | 13 widened, `hbs_text` **[OD-35]** | base | `hbs_text` (src, tests) |
| b | 22 `hbs_script` with the corpus | a1 | `hbs_script` (src, tests); `fixtures/s2/example/tests/boot.hbt`, `s1_boot.hbt`, `s2_flash.hbt`, `s3_cycle.hbt`; `fixtures/s2/example/commands/`; `fixtures/s2/script/`; `fixtures/s2/errors/*.hbt`; `fixtures/s2/digests/tests.txt`. W-3 adaptations for the changed payloads in src and tests of `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan` |
| c | scaffold and handover. (1) One builder per plain struct that rows d to f widen, and the downstream literals rewritten to use it; no new field, no changed value (W-3). (2) The boundary handover of `hbs_bench`, `hbs_catalog`, `hbs_sim`, `hbs_plan` with the listed test changes (W-4). (3) The `hbs_files` manifest. (4) The `fmt` section of `hbs_cli.md`, text only: the command keeps its pinned answer (contract 48) | b | src and tests of `hbs_bench`, `hbs_catalog`, `hbs_sim`, `hbs_plan`, `hbs_record`, `hbs_files`, `hbs_engine`, `hbs_wire`, `hbs_run_store`, `hbs_simhost`, `hbs_cli` (literals to builders and the handover only); protected `crates/hbs_files/Cargo.toml`, `Cargo.lock` |
| | **Merge S2-C1 (part 1). Wave 1a can start.** | | |
| d1 | 23 `hbs_bench` (everything but the simulation model), `hbs_files`, the example data | part 1 | `hbs_bench` src and tests except the model files of e1; `hbs_files` (src, tests); `fixtures/s2/example/hbstudio.toml`, `duts/ecu_a.dut.toml`, `duts/ecu_b.dut.toml`, `benches/`, `.hbstudio/`, `build/`; `fixtures/s2/digests/example.txt`. Its own field adaptations in src and tests of `hbs_plan`, `hbs_engine`, `hbs_simhost`, `hbs_cli` |
| d2 | 24 type model and the staged std pack | d1 | `hbs_catalog` (src, tests); `fixtures/s2/packs/std/`; `fixtures/s2/digests/std.txt`. Its own field adaptations in src and tests of `hbs_plan`, `hbs_sim`, `hbs_engine`, `hbs_simhost`, `hbs_cli` |
| d3 | 29c types: `hbs_record` structs, spellings, the header's pack list and unit declarations | d2 | `hbs_record` (src, tests). Its own adaptations in src and tests of `hbs_engine`, `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| e1 | 24 twin model, model effects, `ecu_a.sim.toml` | d2 | `hbs_sim` (src, tests); the model files of `hbs_bench`: `src/model.rs`, `src/decode_model.rs`, `src/fixtures/models.rs` and the model test modules; `fixtures/s2/example/duts/ecu_a.sim.toml`; `fixtures/s2/digests/model.txt`; `hbs_sim.md` 1 to 16. Adaptations in tests of `hbs_simhost`, `hbs_engine` |
| e2 | 29b `hbs_wire` bodies; 29c store part | d3, e1 | `hbs_wire` (src, tests); `hbs_run_store` (src, tests: six test modules call the widened functions); protected `tools/policy/wire-fields.txt` |
| f | 26 registry part, loader signatures, the run input digest lines | d2; written after e2 on the same branch, or beside e1 and e2 in its own worktree (it shares no owned path with them) | the registry source files and `src/fixtures/registry.rs` of `hbs_catalog`; the loader files of `hbs_files`; the digest section of `hbs_files.md`; `fixtures/s2/digests/registry.txt`. Its own adaptations for the registry structs in src and tests of `hbs_plan`, `hbs_engine`, `hbs_cli` |
| g | 30 files and model fixtures; the scenario texts of 29 (written by the author of 29 from annex C 2); script fixtures for these and the demo tests | e1, f | `fixtures/s2/demo/` without `runs/` and `transcripts/`; `fixtures/s2/example/tests/suite.hbt`, `stream_faults.hbt`, `pair_a.hbt`, `pair_b.hbt`; new fixture files `crates/hbs_catalog/src/fixtures/demo.rs`, `crates/hbs_bench/src/fixtures/demo.rs`, `crates/hbs_script/src/fixtures/scenarios.rs`; `fixtures/s2/digests/demo.txt`, `scenarios.txt`; `docs/interfaces/demo-pack.md` |
| | **Merge S2-C2 (part 2). Wave 2a can start; S2-N10 can start.** | | |
| h1 | 25 IR: document, skeleton, `render` real, plan fixtures and `.plan` texts of every scenario id, the closure and completion surfaces with `completion_cases()` | part 2 | `hbs_plan` src and tests except `src/fixtures/checks.rs`; `fixtures/s2/plans/`. W-3 adaptations for `PlanInput` and `RunnablePlan` in src **and tests** of `hbs_engine` (`tests/lines/mod.rs:38` builds a `PlanInput`) and `hbs_cli` |
| | **Merge part 3a (row h1). S2-N9a can start, and with it G wave 3.** | | |
| h2 | 25 checks: one pass, fail and diagnostics triple per static check, the binding lines of the corpus, `boot.messages`; the stage-2 twins of the stage-1 plan fixtures (OD-20) | h1; beside row i | `fixtures/s2/checks/`; `fixtures/s2/errors/*.diag`; `fixtures/s2/errors/boot.messages`; `crates/hbs_plan/src/fixtures/checks.rs`; the checks section of `hbs_plan.md` |
| i1 | 29d engine boundary | h1 | `hbs_engine` (src, tests for the `OpenedRole` literals); `hbs_engine.md`; the `OpenedRole` literals in `hbs_cli` src and tests |
| i2 | 29e simulator host with the launch arguments | h1 | `hbs_simhost` (src); `hbs_sim.md` 17 to 27 |
| i3 | 48 (all but `fmt`) with 29f | i1 | `hbs_cli` (src); `hbs_cli.md`; `hbs_testkit.md` (one sentence) |
| j1 | records: `*.run.jsonl`, the attachment, `events_<id>()`, `result_<id>()`, `exit_<id>()`, the record `variants.lines`, the demo runs; the early check of step references | h2, i | `fixtures/s2/runs/` (not the `a_` files); `fixtures/s2/demo/runs/`; the fixture files of `hbs_record`; `crates/hbs_engine/tests/steps/`. It may amend the four scenario texts of row g and then re-issues, in the same commit, their script fixtures, plan fixtures, `.plan` texts and digest lines; nothing else of an earlier row |
| j2 | transcripts: `*.transcript`, the message `variants.lines`, the demo transcripts | j1 | `fixtures/s2/transcripts/` (not the `a_` files); `fixtures/s2/demo/transcripts/` |
| j3 | the nine `a_<id>` re-issues (records and transcripts), `runs.txt`, corrections of the README section | j2 | `fixtures/s2/runs/a_*.run.jsonl`; `fixtures/s2/transcripts/a_*.transcript`; `fixtures/s2/digests/runs.txt`; `fixtures/README.md` |
| | **Merge part 3b (rows h2 to j). Waves 3b to 5 can start. The lead runs the full gate and sets 22 to 26, 29, 30, 48 to "골격 병합".** | | |

Scope files. For each crate named, two lines: `path crates/<crate>/src/**` and `path crates/<crate>/tests/**`.

```
# S2-C1
crates: hbs_schema hbs_rpc hbs_text hbs_script hbs_bench hbs_catalog hbs_sim hbs_plan hbs_record hbs_files hbs_engine hbs_wire hbs_run_store hbs_simhost hbs_cli
path fixtures/s2/example/tests/boot.hbt
path fixtures/s2/example/tests/s1_boot.hbt
path fixtures/s2/example/tests/s2_flash.hbt
path fixtures/s2/example/tests/s3_cycle.hbt
path fixtures/s2/example/commands/**
path fixtures/s2/script/**
path fixtures/s2/errors/*.hbt
path fixtures/s2/digests/tests.txt
path fixtures/README.md
path docs/interfaces/hbs_schema.md
path docs/interfaces/hbs_rpc.md
path docs/interfaces/hbs_text.md
path docs/interfaces/hbs_script.md
path docs/interfaces/hbs_cli.md
protected crates/hbs_files/Cargo.toml
protected Cargo.lock

# S2-C2
crates: hbs_bench hbs_files hbs_catalog hbs_record hbs_sim hbs_wire hbs_run_store hbs_script hbs_plan hbs_engine hbs_simhost hbs_cli
path fixtures/s2/example/hbstudio.toml
path fixtures/s2/example/duts/**
path fixtures/s2/example/benches/**
path fixtures/s2/example/.hbstudio/**
path fixtures/s2/example/build/**
path fixtures/s2/example/tests/suite.hbt
path fixtures/s2/example/tests/stream_faults.hbt
path fixtures/s2/example/tests/pair_a.hbt
path fixtures/s2/example/tests/pair_b.hbt
path fixtures/s2/packs/std/**
path fixtures/s2/demo/**
path fixtures/s2/digests/example.txt
path fixtures/s2/digests/std.txt
path fixtures/s2/digests/model.txt
path fixtures/s2/digests/registry.txt
path fixtures/s2/digests/demo.txt
path fixtures/s2/digests/scenarios.txt
path docs/interfaces/hbs_bench.md
path docs/interfaces/hbs_files.md
path docs/interfaces/hbs_catalog.md
path docs/interfaces/hbs_record.md
path docs/interfaces/hbs_sim.md
path docs/interfaces/hbs_wire.md
path docs/interfaces/hbs_run_store.md
path docs/interfaces/demo-pack.md
protected tools/policy/wire-fields.txt

# S2-C3
crates: hbs_plan hbs_engine hbs_simhost hbs_cli hbs_record hbs_script
path fixtures/s2/plans/**
path fixtures/s2/checks/**
path fixtures/s2/errors/*.diag
path fixtures/s2/errors/boot.messages
path fixtures/s2/runs/**
path fixtures/s2/transcripts/**
path fixtures/s2/demo/runs/**
path fixtures/s2/demo/transcripts/**
path fixtures/s2/example/tests/suite.hbt
path fixtures/s2/example/tests/stream_faults.hbt
path fixtures/s2/example/tests/pair_a.hbt
path fixtures/s2/example/tests/pair_b.hbt
path fixtures/s2/digests/scenarios.txt
path fixtures/s2/digests/runs.txt
path fixtures/README.md
path docs/interfaces/hbs_plan.md
path docs/interfaces/hbs_engine.md
path docs/interfaces/hbs_sim.md
path docs/interfaces/hbs_cli.md
path docs/interfaces/hbs_testkit.md
```

The document names are those of `docs\interfaces\` on the base; the lead corrects a name that differs when it writes the scope file.

- The letters are sequential; units of one letter are sequential too unless the table says "beside". The longest chain is a1, b, c, d1, d2, d3, e1, e2, f, g, h1, h2 (beside i1, i2, i3), j1, j2, j3.
- The same timelines are written by hand several times: script fixtures (22), plan fixtures and plan texts (25), events and records, transcripts (29, 30). Rows b and h1 go to agents that hand over in order. Row j is three units in the stage-1 order (records, then transcripts, then the re-issues), each with the `.plan` files in front of it; a slip found by S2-N12 costs one unit, not the row.
- If row h1 is late, wave 2 is not held (it needs part 2 only). If rows d to g are late, wave 1 is not held. If rows h2 to j are late, S2-N9a and G wave 3 are not held.

### 7.2 Wave packages

Scope of every package, for its crate only: `path crates/<crate>/src/*.rs`, `path crates/<crate>/src/<dir>/**` for each implementation directory the brief grants (never `src/fixtures/`), `path crates/<crate>/tests/**`. No protected entry. No package edits `fixtures\`, `docs\`, a manifest or a policy file. A sub-wave (1a, 1b, …) is a wave in the sense of lead.md 3: its packages do not overlap and run at the same time, it is merged as a whole, and the lead runs the full gate after it. `base` of a package is the main commit that holds the contract part and the previous sub-wave. No N package lists a gpui crate as a `crate` entry; `hbs_workspace` (which reads `hbs_text`) is checked by the full gate after the sub-wave (W-1). "Review" = separate review by ADR 0026.

| Id | Wave | Design 12 | Crate | Base holds | Extra `crate` entries | Reads | Acceptance | Review |
|---|---|---|---|---|---|---|---|---|
| S2-N1 | 1a | (new) | `hbs_schema` | part 1 | `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_wire`, `hbs_record` | `hbs_schema.md` | tolerance table and properties (annex A S2-L0); unit table, `with_units` over several packs with the double-declaration refusal, temperature refusal, `dimension_named` (annex B D-3.9 first item) | no |
| S2-N2 | 1a | 4 | `hbs_rpc` | part 1 | `hbs_simhost`, `hbs_cli` | `hbs_rpc.md`, `hbs_testkit.md` | annex C 3.1 "wave package closes"; the receive-order process test (contract 29, unit 29a) | yes |
| S2-N3 | 1a | (new) | `hbs_text` **[OD-35]** | part 1 | `hbs_schema`, `hbs_script` | `hbs_text.md` | a move keeps the ids of the moved lines; byte and history properties of contract 13 hold for it | no |
| S2-N4a | 1a | 1 | `hbs_script` part 1 | part 1 | `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_sim`, `hbs_cli` | `hbs_script.md`, `hbs_text.md`, `hbs_schema.md` | annex A 3.7 items 1 to 4, 7; `tokens`, `outline`; `depth-limit` at the bound and one past it; the subset marker removed | no |
| S2-N4b | 1b | 1 | `hbs_script` part 2 | wave 1a | same | same | annex A 3.7 items 5, 6, 8 (ownership, edits, fixes, `format`); stubs removed | no |
| S2-N5 | 1c | 1 | `hbs_cli` (`fmt` only) | wave 1b | none | `hbs_cli.md` (`fmt`), `hbs_script.md`, `hbs_testkit.md` | contract 48 `fmt` lines (ACC-2.1) | yes |
| S2-N6 | 2a | 2 | `hbs_catalog` | part 2, wave 1a (it needs S2-N1 for the unit functions and S2-N4a for conditions) | `hbs_plan`, `hbs_sim`, `hbs_files` | `hbs_catalog.md`, `hbs_schema.md`, `hbs_script.md`, `demo-pack.md` | ACC-2.2 type and search part (annex B D-3.9 second item, D-4.5, D-5.2); `twin-incomplete`; the two-pack and conflict fixtures of contract 26; group effects once per group | no |
| S2-N7 | 2a | 2 | `hbs_bench` | part 2, wave 1a | `hbs_plan`, `hbs_sim`, `hbs_files` | `hbs_bench.md`, `hbs_schema.md`, `hbs_script.md`, `demo-pack.md` | ACC-2.2 bench part (annex B D-2.5 first item, D-5.2); `safe_order` absent, declared and declared empty | no |
| S2-N8 | 2b | 2 | `hbs_files` | wave 2a | `hbs_run_store`, `hbs_simhost`, `hbs_cli` | `hbs_files.md`, `hbs_bench.md`, `hbs_catalog.md`, `demo-pack.md` | ACC-2.3 (annex B D-2.5 second item, D-4.5 last item); `read_import` cases; a product-place folder without a manifest is a problem; the digest lines against `digests/registry.txt` | lead's choice (path rules) |
| S2-N9a | 3a | 3 | `hbs_plan` part 1 | part 3a, wave 2b | `hbs_engine`, `hbs_cli` | `hbs_plan.md` and the documents of 14, 22, 23, 24, 26 | contract 25 "Wave", first package | no |
| S2-N10 | 3a | 4 | `hbs_sim` | part 2, wave 2a | `hbs_engine`, `hbs_simhost` | `hbs_sim.md` 1 to 16, `hbs_catalog.md`, `hbs_bench.md`, `demo-pack.md` | ACC-2.5 twin part; `next_event_time` equals the next change instant; the split-advance property with events | no |
| S2-N9b | 3b | 3 | `hbs_plan` part 2 | part 3b, wave 3a | `hbs_engine`, `hbs_cli` | same as N9a | ACC-2.4 (annex A 4.6); contract 25 "Wave", second package | no |
| S2-N11 | 3b | 4 | `hbs_record` | part 3b | `hbs_engine`, `hbs_wire`, `hbs_run_store` | `hbs_record.md` | annex C 3.3.6 record part; the fold depth bound | no |
| S2-N12 | 3b | 4 | `hbs_wire` | part 3b | `hbs_run_store`, `hbs_simhost`, `hbs_cli` | `hbs_wire.md`, `hbs_record.md` | annex C 3.2.4 and 3.3.6 wire part: every stage-2 reference and every stage-1 reference byte-equal; a record with a unit its header declares reads without a registry; a symbol the header does not declare keeps its text | yes |
| S2-N13 | 4 | 4 | `hbs_run_store` | wave 3b | `hbs_cli` | `hbs_run_store.md`, `hbs_record.md`, `hbs_wire.md` | annex C 3.3.6 store part | no |
| S2-N14 | 4 | 4 | `hbs_engine` | wave 3b | `hbs_cli` | `hbs_engine.md` (with the stream port mapping), `hbs_plan.md`, `hbs_record.md`, `hbs_sim.md`, design 6.5 to 6.8, design 8 (what not to preclude) | ACC-2.5 engine part, ACC-2.6 process-free part (annex C 3.4.4 and the rows of 1.4) | yes |
| S2-N15 | 4 | 4 | `hbs_simhost` | wave 3b (S2-N2, N8, N10, N12 are in it or before) | `hbs_cli` | `hbs_sim.md` 17 to 27, `hbs_wire.md`, `hbs_rpc.md`, `hbs_testkit.md` | annex C 3.5.2; the launch arguments; the `a_<id>` transcripts | yes |
| S2-N16a | 4 | (new) | `hbs_cli`: the loader, `check`, `plan` | wave 3b (S2-N5, N8, N9b are in it or before) | none | `hbs_cli.md`, `hbs_files.md`, `hbs_plan.md`, `hbs_catalog.md` | contract 48 "Wave", second package. `run` is not touched | no |
| S2-N16b | 5 | (new) | `hbs_cli`: `run`, streams | wave 4 | `hbs_simhost`, `hbs_run_store`, `hbs_wire` | `hbs_cli.md` and all of the above | contract 48 "Wave", third package, and annex C 3.6: ACC-2.5 and ACC-2.6 through processes, CHK-5; the stage scenario `s1_boot` | yes |
| S2-CX | directly after S2-N16b, nothing merged between | (lead, contract change) | data and fixture paths | S2-N16b | every N crate whose fixtures embed a moved path; built where gpui builds, because the full gate is its acceptance | this plan W-5, L-8 | the stage-2 std pack is at `packs/std/` with the same bytes (digests unchanged); `product_place()` answers the new place; the retired files are gone; no test expectation changed; full gate | yes (separate review) |

- Scopes of one sub-wave never overlap: each package owns one crate directory. `hbs_script` (N4a, N4b), `hbs_plan` (N9a, N9b) and `hbs_cli` (N5, N16a, N16b) have several packages, each in its own sub-wave.
- Wave 2 has the inner order of annex B: `hbs_files` after `hbs_catalog` and `hbs_bench`, because its acceptance is the loaded value of every data file.
- The last package of each crate removes that crate's `NotInThisStage`: N1, N2, N3, N4b, N6, N7, N8, N9b, N10, N11, N12, N13, N14, N15, N16b. N4a, N6, N7 also remove their crate's `NotSupportedYet`.
- Between S2-N16b and S2-CX the folder `packs\std\` of main has no manifest. An `hbs.exe` built in that gap reports it as a discovery problem (contract 23) and the tests install the staged pack through `product_place()`; the lead merges S2-CX next and runs the stage-end gate only after it.
- After S2-CX the lead runs `gate.ps1 -Mode full -StageEnd`, runs `s1_boot`, and freezes bundle B (ACC-2.8).

### 7.3 Order, worktrees, build slots

- Build slots are two for N and G together; at most two packages build at a time whatever the table allows. With the G lane running one package, the N lane has one slot.
- N worktrees `D:\hbstudio-wt\n<k>`, one per running package; each contract package keeps one worktree for its rows (a unit marked "beside" needs its own).
- Suggested N order within the slots: wave 1a N4a first (it gates wave 2a) with N1, then N2, N3; 1b N4b; 1c N5. Wave 2a N6 and N7 together; 2b N8. Wave 3a N9a and N10; 3b N9b, then N11, N12. Wave 4 N14 beside N13, then N15 and N16a. Wave 5 N16b, then S2-CX.
- What the G lane waits for is in section 8.

## 8. Boundary: what the G lane gets from the N lane

The G plan (contracts 27, 28) can refer to this section. Each row answers a request of `part-g.md` G1.3.

| Request | Answer | Contract, available from |
|---|---|---|
| N-1 tokens, text and structure diagnostics, fixes, outline, indentation unit | `hbs_script::tokens`, `TokenClass`; `Script::diagnostics` as `hbs_schema::Diagnostic` (layer, severity with `Unresolved` and `Hint`, kind, range, message outside equality); `hbs_script::quick_fix -> Result<Vec<Patch>, FixRefusal>` (one fix per diagnostic, which is what the G plan's `has_fix: bool` assumes; the menu title is keyed by the diagnostic's kind); `hbs_script::outline`; `Script::indent_unit` | 22; skeleton from part 1, bodies from S2-N4a (tokens, outline, diagnostics) and S2-N4b (fixes, edits, `format`) |
| N-2 line move that keeps ids | **[OD-35]**: a function of `hbs_text` | 13 widened; skeleton part 1, body S2-N3 |
| N-3 file kinds, TOML tree with ranges, decode diagnostics, range patches | `hbs_files::kind_of`; `hbs_files::parse_toml` and the tree of `hbs_schema` (stage 1); `Decoded<T>` findings in the same `Diagnostic` shape; `patch_set_value`, `patch_insert_key`, `patch_remove_key`, `patch_append_table` (the settings file of OD-G-16 can use them) | 23; skeleton part 2, bodies S2-N7 and S2-N8 |
| N-4 registry snapshot, loader, issues, help | `hbs_catalog::RegistrySnapshot`, `Generation`; `hbs_files::load_registry(places, project, states) -> RegistryParts` (found packs with parsed type files); `Registry::build` (selection, units, decoding); `PackPart::problems`, `Registry::problems`; `CommandDef::help`, `CommandParam::help` (`None` = "제공 안 됨"); `Registry::search` for the picker. Places: the product place in tests is `hbs_files::fixtures::product_place()` (W-5; never a literal path, so the cutover edits no G crate); the user place is not read in stage 2 **[OD-62]**, so `PackPlaceInputs.user` of the G plan is absent and shown as the registry problem that says so | 26; skeleton part 2, bodies S2-N6 and S2-N8. The workspace service owns the generation counter |
| N-5 completion, registry-layer and bench-layer diagnostics | `hbs_plan::complete(&CompletionInput) -> Completion { candidates, omitted }` **[OD-34]**, with the closure as input; the bound `hbs_plan::COMPLETION_ITEMS_MAX`; the hand table `hbs_plan::fixtures::completion_cases()`; `hbs_plan::close_imports` and `listed_profiles` for the loader of the workspace; `Plan::diagnostics()` and `foreign_diagnostics()`; `Plan` against `RunnablePlan`. Request B-5 (ii) of the G plan (does `build` run with a registry and no DUT profile?) is **[OD-70]** | 25; skeleton part 3a, bodies S2-N9a (closure, completion, binding) and S2-N9b (checks) |
| N-6 one fixture project folder | `fixtures/s2/example/` (project file, `tests/boot.hbt`, `tests/s3_cycle.hbt` with tags, two profiles, the model, a project pack); the text-layer error file is `fixtures/s2/errors/boot.hbt`, which a G test copies into its scratch project under another name | 22, 23, 24; parts 1 and 2 |
| completion data | members of a role's type (`Registry::members_of`), missing required parameters (`CommandParam::required`), units of a dimension (`Registry::units_of`), enumeration words (`ValueType::Enum`), `$dut` values (`DutProfile::values`) | 26, 23 |

Rules at the border: every one of these functions is pure or reads only the files it is given; none is for a render path (PF-1); the snapshot and the plan are immutable values to be held in an `Arc`. Staleness is decided by the workspace service from `Generation`, the document revision and its context key; the N lane promises only that equal inputs give equal outputs. The G lane must not assume a registry without problems, a pack that contributed anything, or that a found pack is enabled.

G waves and N waves: `hbs_view_source` part 1 needs nothing of the N waves; the assembly (G wave 2) needs part 2 skeletons and, for real registries, S2-N6 and S2-N8; `hbs_view_source` part 2 (G wave 3) needs S2-N4a and S2-N9a; the plan layer of the workspace (G wave 4) needs S2-N9.
Changes this revision asks of the G plan (the lead carries them over; L-14): it names `hbs_plan::COMPLETION_ITEMS_MAX` and defines no constant of its own; `complete: false` becomes `omitted > 0`; `completion_cases()` of `hbs_workspace::fixtures` is replaced by the table of `hbs_plan::fixtures`; its loader calls `close_imports` with a reader that answers the open document from its buffer and `read_import` for the rest, and `listed_profiles` for the profiles; its tests take the std pack place from `product_place()`; its working contract numbers are settled with OD-7.

## 9. Where every deferred item of stage 1 lands

Sources: `S1-C\decisions.md`, the "left for later" sections of the contract documents, `S1-C\plan.md` open decisions. A bare OD number in the left column is a stage-1 decision of `S1-C\plan.md`; a bracketed one is of section 10. G-lane deferrals of `S1-CG\decisions.md` (contract 27: `SaveError` second cause, `cx.observe`; the status bar item; `TabSelected` on an unchanged selection; palette `Rejected`; the screen checklist) are the G plan's and are not repeated.

| Deferred item (source) | Lands in |
|---|---|
| full grammar, `step` title, structure edits, `reparented`, comment ownership, error corpus, non-ASCII unit characters, quick fixes (`hbs_script.md` 11) | 22 |
| `hbs fmt`, `check`, `plan`; several test files, `--test`, `--tag` (S1-C OD-42) | 48; what one run of several files is: 25 and 29d under **[OD-66]**. `--bench`, `--arm`, `--image`, `--require`, `safe`: still open, stage 3 |
| meaning table and context checks of window and judging lines | 22 (places), 25 (classes) |
| spelling functions of `Keyword`, `CompareOp` (decisions 7 item 33) | 22, real at contract time |
| the four S1-4 readings to align (`hbs_script.md` 13) | 22 |
| kind names merged into the corpus; design 6.9 aligned (decisions 7 item 34, OD-27) | 22; the design text: lead (L-1) |
| a move that keeps line ids (decisions 6 item 4) | 13 widened **[OD-35]** |
| value types `bytes address path image role`, tolerance (`hbs_schema.md` 12, OD-42) | 14 widened, row a |
| scope segments of step, group, repeat (`hbs_schema.md` 8.3) | 14 widened **[OD-27]** |
| temperature and data units, `kB`, `degC` (OD-20); units added by packs | 24 **[OD-41]**, **[OD-42]**: declared in type files. The manifest's `[[unit]]` (design 4): still open, refused with a named finding in stage 2 |
| the subset marker in `hbs_bench`, `hbs_catalog`, `hbs_script`, `hbs_plan` (C-7); its end check (OD-45) | removed by N4a, N6, N7; stays in `hbs_plan` for code commands; the check: still open, lead (L-7) |
| std pack manifest; the fixed list in `hbs_cli` (OD-7) | 23, 24, 26; removed by S2-N16b |
| the user pack place (design 4 "위치") | still open: stage 3, with the machine store **[OD-62]** |
| all DUT keys, `extends`, `[limit.*]`; benches, wiring, rating intersection, fingerprint; manifest model; `hbstudio.toml`, pins (OD-25) | 23, 26 |
| range patches, excerpts, pack discovery, image segments (`hbs_files.md` 9) | 23 |
| the descriptor file model (`hbs_bench.md` 9) | still open by design: contract 35 |
| the other four types and `raw`; groups, events, streams, ratings, primary parameter, help (`hbs_catalog.md` 11) | 24 |
| vendor verbs (TYP-11) | id form and flag: 26; declaration form: still open **[OD-44]**, contract 34 or 35 |
| commands, search, generation id, snapshot | 26 |
| the word `unknown` (OD-44) | 24 (`not_known`), 29d (rule L5) |
| the other twins, `emit`, console lines, memory values, trip, ratings (`hbs_sim.md` 11) | 24 |
| current limiting, noise | still open, no consumer; noise never (determinism) |
| twin fault modes (TS-19) | still open by design: the stage-3 safety gate |
| the EOF observable for "the twin became safe" (`hbs_sim.md` 27) | still open: contract 31 |
| `device.subscribe`, `mark`, `credit`, `event`, `through_ns`, `log` (OD-17); the served side sends; "every event up to `to_ns`" | 29a, 29b |
| `device.cancel`, `kick`, `health` | still open: contract 33 |
| stream judging, barriers, watermarks (OD-12); steps, groups, repeat, `let`, `watch`, several windows, delay, `full` executed | 29d on the IR of 25 |
| levels judged from streams | still open **[OD-56]** |
| deadline of a whole teardown (`hbs_engine.md` 10) | still open **[OD-59]**: contract 32 |
| device ratings in the guard; debugger regions, identity, allow list | 29d, with the surfaces contract 29 names (`OpenedRole::ratings`, `groups`; `RunnablePlan::images`); **[OD-5]**, **[OD-67]** |
| freshness memory with invalidation, `RunTarget::Bench`, ladder, parallel safing, control input, arming | stage 3 (31 to 33); nothing here blocks them |
| record lines for `let`, `watch`, repeats, groups, attachments; `attachments\` (`hbs_record.md` 10) | 29c |
| record and wire spelling of `Int`, `Bool`, `Text`; record lines with pack units; design 14's verdict `value` (ADR 0027 C4) | 29b, 29c **[OD-6]** |
| content of the opaque members `settings`, `target`, `ratings`; who makes `groups` (OD-41) | `settings`, `target`: 23 (schema, carried as written); `ratings`: 29b with the shape of 23; `groups`, `ratings` of a simulated open: 24; both typed into `OpenedRole` by 29b and 29d. `identity`, `unit`, `sent`, `mode: safe_only`: still open, 31 and 32 (the `[identify]` check of stage 2 uses a declared reading, not `identity`) |
| "energizes without a setting" (OD-43) | 25, `energize-unset`, warning **[OD-20]** |
| DUT role `needs` not read by the plan; ordered comparison on a word field (decisions 12 items 2, 3) | 25 (`group-missing` **[OD-30]**, `order-on-word`) |
| S1-11 F5 (which role `ContextMismatch` names for an unknown node kind) | 29d: `NotInThisStage` during the stage; after S2-N14 the engine runs every node kind of 25 and the wildcard arm answers an error variant without a role |
| the safe-plan word for "leave as it is" (OD-33) | 24: a position without a verb contributes no entry to the safe plan. The end state of such a role: 29d under **[OD-64]** (the first version named 29d without writing anything there). The safe verbs `console` and `can` lacked: 24 under **[OD-63]** |
| `safe_order` used by the engine (design 7; stage 1 had no `safe_order`) | 23 (`Option`), 25 (checks), 29d (end safing); roles left out: **[OD-65]** |
| simulator termination when a host does not exit (decisions, OD-18) | still open: contract 31 |
| the catalogue matcher behind the picker (S1-CG plan) | 26, `Registry::search` **[OD-50]** |
| edit impact (`hbs_plan.md` 9) | still open **[OD-37]** |
| the test that compares `runs.txt` with the digest functions (`hbs_files.md` 11) | S2-N16b, on `fixtures/s2/digests/runs.txt`; S2-N8 closes the digest functions against the hand-hashed sample of `digests/registry.txt` |
| std pack verification by the install list (design 4) | stage 2: a product-place pack has a state that says it is not verified **[OD-46]**. The verification itself is still open and is a precondition of the stage-3 gate (L-13), not a packaging matter |

## 10. Open decisions

One table. "Annex" names the entry with the full options and impact. "Before" names the contract row (7.1) or package that cannot be written without the answer; "can wait" means the recommendation is safe to build on and can change by a small contract change before its first real consumer. Rows 1 to 9 and 34 to 35 come from the assembly or concern more than one part; rows 62 to 71 come from the critiques (section 12), and the recommendations of 4, 20, 41 and 46 changed with them. "row d", "row h", "row i", "row j" mean the unit of that row which owns the item (7.1).

| # | Question | Options | Recommendation and reason | Before | Annex |
|---|---|---|---|---|---|
| OD-1 | How does the std pack grow while stage-1 code and references still run against `packs\std\types\supply.type.toml`? | (a) staged pack in `fixtures\s2\packs\std\`, stage-1 files untouched, nine re-issued references `a_<id>`, cutover S2-CX; (b) edit in place and rewrite the stage-1 references in the contract merge: main is red from that merge until waves 2 and 5; (c) keep a frozen stage-1 pack for ever and never re-run the stage-1 scenarios under the new loader | (a). W-1 cannot hold under (b) (section 2 item 2). Cost: one cutover package and seventeen small re-issued files | row d | OD-D-31, R-6 |
| OD-2 | S3 uses a role `bus` of type `can` and names `ecu_a`, `ecu_b`; design 14's profiles have no such role | (a) the fixture profiles gain `[role.bus]`, the lead amends design 14; (b) a second project folder with its own profiles for S1 to S3; (c) S3 keeps a `role-undeclared` reference | (a). One project folder; the amendment is three lines | row d | X-11 |
| OD-3 | Does the design-14 test `boot.hbt` get a run reference (record, transcript)? | (a) no: check and plan only; its run forms are covered by `s1_boot` and `s2_flash`; (b) yes: one more hand-written timeline | (a). Risk named: "일어나는 일" of design 14 is then not reproduced as a record in stage 2 | row j | |
| OD-4 | May a discovered pack that is not enabled on this PC contribute types, units and group commands to the catalogue, the static check and a simulated run? No trust record exists before stage 3 | (a) yes, every selected pack; enabling gates process start, bytes to a device and the pack's lines on an armed bench; (b) only packs whose manifest declares no `run` anywhere, and only the files the manifest lists; a pack with code is a registry problem; (c) only enabled packs (needs stage-3 work now); (d) `hbs.exe` loads only std until stage 3, ACC-2.6 closes process-free | **(b)** (changed from (a)). `acme.relay8` and `demo` declare no `run`, so the example and the demo still load. The header entries carry the pack's state, so a record shows that the pack was used without an allow step. The 6.9 message "허용된 팩 가운데 …" then needs one decision of the lead: reword it ("쓸 수 있는 팩 가운데") by decision record, or accept that "허용된" covers code-free packs in stage 2. Bench preflight (OD-36) refuses a driver of a pack that is not enabled. It narrows a sentence of design 4 about trust: decision record, and the lead decides whether the owner is asked (lead.md 13) | row f | OD-D-34, OD-P-12 |
| OD-5 | `destructive` and `unguarded` verbs on the simulated target in stage 2 (stage 1 refuses both) | (a) add the checks whose data exists, with the rules, order and surfaces written in contract 29 (group, rating, `allow_unguarded`, region, identity); `s2_flash` runs; (b) keep refusing until contract 32; `s2_flash` is check-and-plan only | (a), simulated target only. The guard code is reused by stage 3, which is why every rule is contract text and has a process-free case (1.4). Touches AGENTS 3, so it is named for the lead. (b) stays the fallback if OD-67 is not answered | row i1 (29d), row j1 | OD-P-11 |
| OD-6 | Spelling of values that are neither quantity nor word in record lines, in `values` and `args` of bundle A and in `data` of bundle B | (a) a member `as` (`text int bool bytes address`) beside `value`; quantity and word lines keep their bytes; booleans as JSON `true`/`false` with `as`; (b) one key per kind; (c) boolean arguments as strings, no kind in records | (a) for all three places, owned by 29b/29c. It amends ADR 0027 C4 (the spelling was given to contract 24): decision record in L-1 | row d3 (29c types) | OD-D-30, OD-P-10 |
| OD-7 | Number and cut of the contracts around `hbs_cli` and the hosts | (a) new row 48 (commands, loading, selection, launch arguments) and row 29 widened to list `hbs_rpc`, `hbs_record`, `hbs_run_store`, `hbs_engine`, `hbs_simhost`, `hbs_cli` (stream serving); (b) everything under 29; (c) `fmt` under 22, `check`/`plan` under 25, the rest under 29 | (a). Only what bundle B needs freezes with it. The number: this plan writes 48 as a working number; the G plan uses 48 and 49 for its own rows and expects the command line at 50. The lead assigns once, before any brief cites a number | Step 0; interfaces.md | OD-L-21, OD-D-41, OD-P-15 |
| OD-8 | The record header with packs: design 7 asks for pack ids, versions and digests; the header is frozen | (a) optional members appended to the header: `packs` [{`id`, `version`, `digest`, `state`}] with an entry for a place that was not read; `units` (the non-product unit declarations of the run); new input kinds for imported files, the procedure file and listed profiles; (b) packs only through the input digest | (a). ACC-2.6 says "기록된다"; a record must be readable without the registry of that day (section 2 item 18); under OD-9 (a) appended optional members are the accepted cost | row d3 (29c types) | F-4, F-5, R-6 |
| OD-9 | Do the additions raise `PROTOCOL`, `RECORD_VERSION` or the version lines? Does the changed Rust surface of `decode_line`, `encode_line`, `read_run` count as a change of the frozen core? | (a) nothing rises; the rule goes into interfaces.md 5: a frozen bundle's messages and lines do not change, a later bundle adds methods, lines and optional members; the table argument of the line functions (built from the record's own header, never a live registry) is Rust surface, not bytes; (b) `record` 2 and `protocol` 2; (c) `record` rises only | (a) | rows d3, e2 | OD-P-1 |
| OD-10 | How a role binds a limit kind to a `[limit.*]` that is not a rail | (a) `[role.<r>.limits]` kind = limit name; bound twice is an error; (b) role keys `limit_<kind>`; (c) the limit names its roles | (a) | row d | OD-D-3 |
| OD-11 | The key that links a DUT procedure file | (a) `procedures = '<path>'`; (b) an array; (c) a file-name convention | (a) | row d1 (the key is decoded by `hbs_bench`; S2-N7 and S2-N16a need it in contract 23) | OD-D-4 |
| OD-12 | Shape of `hbstudio.toml` | (a) `schema`, `[pack]` id = requirement, `[type]` name = major; (b) arrays of tables; (c) type pins only | (a) | row d | OD-D-1 |
| OD-13 | How versions and requirements are read | (a) by hand: `x.y.z`, `=x.y.z`, `^x[.y[.z]]`; (b) the `semver` crate; (c) opaque strings | (a) | row d | OD-D-2 |
| OD-14 | `[image]` entry form | a string or a table `{ path, sha256, base }` | as listed. The `[var]` half moved to OD-68 | row d1 | OD-D-5 |
| OD-15 | `extends`: what a layer replaces, arrays, depth, where ancestor findings show | (a) named entries of `rail`, `limit`, `role`; whole `image`, `var`, `identify`; arrays replaced; depth 8; `extends-invalid` at the leaf; (b) whole top-level tables; (c) key-level merge | (a) | row d | OD-D-7 |
| OD-16 | Keys the design names without spelling (`idle_limit`, device `unit`, `allow_unguarded` entry form); wiring rules; rating shape; fingerprint form | the tables of annex B D-2.2: no first channel, no override, shared channel is a problem; rating `{ kind, min?, max }` per endpoint; fingerprint as sorted text lines with values as written | as listed | row d; first real consumer stage 3 | OD-D-8 to OD-D-11 |
| OD-17 | Manifest shapes and the pack id rule; TOML patch operations; image reading details; no hand-made tree fixtures | annex B: manifest keys per design 4 with `/` paths; every declared id starts with the pack's first segment, `std` is the exception; patches set, insert, remove, append; ELF program headers with the physical address, HEX records 00 01 02 04; trees declared by the wave tests | as listed | row d | OD-D-12 to OD-D-16 |
| OD-18 | Which crate enforces the place rules of 6.6 that need only the text | (a) `hbs_script`, layer `structure`; two kinds move from `PlanKind`; (b) a registry-free pass of `hbs_plan`; (c) leave them in `build` | (a) | row b | OD-L-1 |
| OD-19 | How merged consumers survive the parser's widening | (a) boundary handover in row c (W-4); (b) a second parser entry; (c) wave packages that edit consumers' tests | (a) | row c | OD-L-2 |
| OD-20 | Two new warnings fire on stage-1 scenario files (`needs-hold`, `energize-unset`) | (a) row h implements these two checks for real and updates the stage-1 plan fixtures and `hbs_cli.md` 10; (b) stage-2 twins of the eight plan fixtures (row h2), the old ones retired when S2-N9b makes them untrue; (c) a paired contract change at S2-N9b | **(b)** (changed from (a)): a contract row ships no behaviour and changes no stage-1 expectation (W-1, C-1). Step 0 checks whether the S1-15 tests compare the stderr of these scenarios exactly; if they do, S2-N9b cannot change `hbs_cli` tests, so the affected expectations are listed at Step 0 and re-issued by a small contract-change package of the lead that is merged together with S2-N9b | row h2 | OD-L-3 |
| OD-21 | The vendor-action notice is a "힌트" (design 5) | (a) `Severity::Hint`; (b) a warning; (c) a mark on the plan node only | (a) | row a | OD-L-4 |
| OD-22 | Where a quick fix lives; whether 22 fixes the whole edit surface now | a function from a diagnostic to fixes; whole surface in 22, bodies in N4b | as listed | row b | OD-L-5, OD-L-6 |
| OD-23 | What `format` normalises and what it does with errors | (a) indentation, one space between code tokens, joined argument values, spaced other quantities; a file with errors is refused whole; (b) also trailing spaces and the final line ending; format typed lines only | (a) | row b | OD-L-7 |
| OD-24 | Are diagnostic messages contract? | (a) free; (b) a pattern per kind, exact text only for the ten lines of 6.9 (`boot.messages`); (c) exact for every kind | (b) | rows b, h | OD-L-8 |
| OD-25 | Must the error corpus reproduce the positions printed in 6.9? | (a) kinds and wording are the norm, positions are the corpus file's, the lead amends 6.9; (b) shape the file until they match | (a) | row b | OD-L-9 |
| OD-26 | Reading of 6.8 on imports of imported files | (a) names are not transitive, a group is expanded in its own file's name space, the builder gets the closure from the IO layer; (b) an imported file may not import | (a) | rows d (closure), h | OD-L-10 |
| OD-27 | Spellings of the new scope segments and the `input` of an expanded line's step reference | `step:<k>`, `call:<line>`, `iter:<i>`; `input` is the digest of the file that holds the line; or always the test file | as listed; wire-visible | row a | OD-L-11 |
| OD-28 | How far checks run for every profile of a `duts` list | (a) `$dut` values and `call dut.<group>` for every listed profile, everything else against the run's profile; (b) full binding per listed profile | (a) | row h | OD-L-12 |
| OD-29 | Static check for a missing feature flag | (a) none; (b) error when no listed profile declares it, else skip at run; (c) warning | (b) | row h | OD-L-13 |
| OD-30 | Capability groups: what `uses T R needs G` requires | (a) `group-missing` for an unknown group, for a DUT role without it, and for a group member used on such a role; (b) only the first two | (a) | row h | OD-L-14 |
| OD-31 | Severities the design does not print | `window-too-short` warning, `left-held` warning, `stop-without-start` error, `start-duplicate` error, `safe-order-incomplete` warning | as listed | row h | OD-L-15 |
| OD-32 | The effective poll period formula | (a) per role: declared period times the number of polled level observers of that role that can be active together; bench preflight recomputes per instance; (b) run time only | (a), agreed with 29d | row h | OD-L-16 |
| OD-33 | Small readings the authors fix in their documents and list for confirmation: token classes against the G colour kinds; width of `Value::Address`; the enumeration type word; where `=` splits; non-ASCII unit code points; `MAX_*` constants of plan and closure; `EVENT_ITEMS_MAX`; the order inside a completion category; the reading of the not-known rule for twin and model `when` conditions. Not in this list any more: whether nesting is bounded (it is: contract 22) and the completion cut (`omitted`) | decided by the authors, each with its reason | as listed | none | OD-L-22 |
| OD-34 | Where completion candidates are computed | (a) a pure function `hbs_plan::complete` (contract 25); (b) a module of `hbs_workspace`; (c) in the view | (a): the binder knows missing arguments, dimensions and `$dut` types; no second reader of argument schemas. Result `Completion { candidates, omitted }`, input with the closure, one bound and one hand table for both lanes (contract 25) | row h1; G S2-CGb row b | OD-G-3 |
| OD-35 | Does a line move keep `LineId`s? | (a) yes: `hbs_text` gains an id-keeping move (row a, S2-N3); (b) no: moved lines get new ids | (a), as the G plan asks; a selected or broken-on line otherwise loses its identity on a move | row a; G S2-CGb row a | OD-G-9, X-8 |
| OD-36 | Is the bench part of preflight in stage 2? | (a) yes, as a pure function over the bench model, no command-line path; (b) stage 3 with contract 32 | (a); no stub may remain at the stage end | row h | OD-L-18 |
| OD-37 | Edit impact (design 11, design 7) | (a) defer, register as an open widening of 25; (b) implement now without a consumer | (a). Named as still open | none | OD-L-19 |
| OD-38 | Plan text form; code commands in the plan | `hbs-plan 1` written by `render`, never read back; code commands are bound and type-checked, refused at the line and at preflight | as listed | row h | OD-L-17, OD-L-20 |
| OD-39 | Type-file spellings; `state` levels for `console` and `can`; relay ceiling; role-dependent effect and safe positions; `not_known` | the table of annex B D-3.2; `effect = { toward_safe, otherwise }`, `[safe.position.<word>]`, `safe = "none"`; field key `not_known` | as listed; the author fixes spellings, the lead confirms and re-aligns design 14 | row d (24) | OD-D-18 to OD-D-20 |
| OD-40 | Declarations the engine and plan need and annex B does not give: state pairs (`holds`/`releases`), `confirmed_by`, latency | (a) per-verb keys in the type file; (b) pairs derived from the safe verb and the effect classes; (c) no pairs in stage 2: only `start` handles are holdings | (a) for `confirmed_by` and latency; for pairs (a) too, because (b) reads structure the type did not state | row d (24) | H1, X-5, X-6 |
| OD-41 | Pack units and pack dimensions | Where declared: (a) in the type file only in stage 2, the manifest's `[[unit]]` refused with a named finding and named still open; (b) both places, and the simulator also receives the manifests' declarations, with `unit` lines in the type set digest. Identity of a pack dimension (never an index into a table): (i) `Dimension::Pack(Name)` with the qualified name, `Dimension` loses `Copy`; (ii) a `Copy` key computed from the qualified name by a fixed function, with a collision refused when a table is built; (iii) product dimensions only (no `rpm`) | (a) and (i). (a) keeps the inputs of contract 44 and the digest rule. (i) is the declared name itself; `Quantity` is not `Copy` today, so the cost is the places that copy a bare `Dimension` (row a1 lists them). (ii) keeps `Copy` at the price of a value nobody declared | row a1 | OD-D-22 |
| OD-42 | `kB`, `MB`; `degC` | (a) factors of 1000; `degC` and `K` exist, mixing them is a typed error; (b) 1024, offset arithmetic; (c) leave out | (a) | can wait | OD-D-23 |
| OD-43 | `raw`; ratings of twins; the std members that get a twin entry | `raw@1` with unguarded `send`, `query` with an output, `safe = "none"`, `twin = "none"`; `[twin.rating.<kind>]`; the last column of annex B D-3.3 | as listed | row d (24), row e | OD-D-21, OD-D-24, OD-D-29 |
| OD-44 | Where vendor verbs are declared | (a) manifest `[[driver]]`; (b) a type file; (c) decide with the first driver, id form and flag now | (c). Still open: contract 34 or 35 | none | OD-D-25 |
| OD-45 | Twin forms beyond stage 1; device-timed verbs in simulation; `console.number` | tables, `put`, `emit`, `later`, twin rules, lookup, mask; effects of known length as `later` blocks with an immediate reply; `number` declared by `from` and `extract` with a closed extractor list | as listed | row e | OD-D-26 to OD-D-28 |
| OD-46 | Verification of the std pack ("설치 목록의 해시"); design 4 frees product packs from the allow step *because* they are verified | (a) stage 2: a product-place pack has a state that says "not verified", its digest is recorded, and stage 3 treats that state as not enabled for process start and arming; before the stage-3 gate one of: an install list, or expected ids and digests built into `hbs.exe`; (b) the built-in digests now; (c) state `Product` without verification until packaging | **(a)** (changed from (c), which the first version recommended). Under (c) a code pack copied into the install folder would start its adapter against a device unadmitted and unverified once stage 3 exists. Named as a precondition of the stage-3 gate (L-13) | row f | OD-D-32 |
| OD-47 | What the simulator receives | (a) one `--input dut` per chain file, leaf first; one `--input type` per type of a role of the run's profile, bounded by a constant; pack units inside those type files; type set digest as handshake; (b) one resolved file | (a) | row i2 | OD-D-33 |
| OD-48 | `hbs_catalog` and the manifest model are one tier | (a) grant the edge; (b) plain `RegistryParts` mapped by `hbs_files`; (c) move the model | (b): no policy change | row f | OD-D-35 |
| OD-49 | Generation id and digests | (a) a counter owned by the supplier plus a content digest; (b) digest alone; (c) a counter inside `hbs_catalog` | (a) | row f | OD-D-36 |
| OD-50 | Group command ids; search rule; keyword entries | pack groups named with a major in the manifest, project and procedure groups stay documents; the subsequence rule; a constant table with Korean help | as listed | row f; search can wait | OD-D-37 to OD-D-39 |
| OD-51 | Place, id and content of the demo pack | (a) project `fixtures/s2/demo/` with pack `demo`, type `demo.fan@1`; (b) a pack outside a project; (c) `acme.chamber` | (a) | row g | OD-D-40 |
| OD-52 | Members the design-4 sketch does not show: `clock` on the mark result, message-level `clock`, `origin` per item | (a) add all three; (b) follow the sketch; (c) name the clock once at subscribe | (a): honesty rules 4 and 5 | row e (29b) | OD-P-2 |
| OD-53 | How a subscription ends | (a) run-long, ended by `device.close`; (b) `device.unsubscribe`; (c) widen `device.cancel` in bundle C | (a) | row e | OD-P-3 |
| OD-54 | Does `sim.advance` stop at the first instant a subscribed stream gets an item? | (a) yes; (b) always run to `to_ns`; (c) fixed quantum | (a) | rows e, i | OD-P-4 |
| OD-55 | Unit and refill of credit | (a) messages; grant 1, refill 1; at most 8 subscriptions per connection; (b) items; (c) larger grants | (a): the bound that protects `device.safe` is on messages; lockstep makes every session hand-writable | row e, row j | OD-P-5 |
| OD-56 | Levels judged from streams in stage 2 | (a) no; (b) yes for `supply.telemetry` | (a). Risk at the freeze: bundle B has no level-stream consumer | row i | OD-P-6 |
| OD-57 | Which stream items go into `run.jsonl`; the capture attachment | every message handed to the engine as an `event` line; `attachments\<handle>.jsonl` in record line shape, written while captured | as listed; alternative for the first: only while an observer is armed | row d (29c types) | OD-P-7, OD-P-8 |
| OD-58 | `log` | closed level spellings kept in `Known`; stderr with a count, nothing in the record | as listed | row e | OD-P-9 |
| OD-59 | Deadline of a whole teardown | (a) an engine constant now; (b) contract 32 | (b). Still open | none | OD-P-13 |
| OD-60 | The wave cut against design 12's table (schema and rpc and text in wave 1, sim, record, wire in wave 3, a wave 5 for `hbs_cli`, the cutover) | (a) section 7.2; (b) the rows as printed with an inner order | (a) | the schedule | OD-P-14, annex B D-7.2 |
| OD-61 | `hbs_script`, `hbs_plan` and `hbs_cli` in one or several packages | one each, or the cut of 7.2 | 7.2: `hbs_script` in two, `hbs_plan` in two (the G lane's wave 3 starts on N9a), `hbs_cli` in three (workflow 7: one review round per package) | the briefs | OD-L-6 |
| OD-62 | The user pack place in stage 2. `hbs.exe` process tests would read the real `%LOCALAPPDATA%\hbstudio\packs\` of the machine: any pack there changes the registry digest, the header and the handshake, and nothing may redirect the place (ST-4) | (a) stage 2 reads the product and project places only; the user place is one registry problem and one header entry that say "not read in this stage"; it arrives with the machine store and `hbs pack enable` (stage 3); (b) an `hbs.exe` option that names the place (changes 1.1 "no option names a place"); (c) tests redirect the known folder through the child's environment (rests on unverified Windows behaviour and is the hidden channel ST-4 forbids) | (a): a staged delivery of design 4, decided by the lead. Under (b) or (c): one function `hbs_files::user_pack_place()`, the `windows` known-folder feature as a protected manifest entry in row c, a failed call is a visible load error | rows c, d1; S2-N8, S2-N16a | critiques honesty-6, arch-11, cut-8, cut-9 |
| OD-63 | Safe verbs of `console` and `can`: design 3 names the safe states `close` and `bus_off` with their confirm readings; annex B's verb lists hold neither | (a) both types declare the verb with an effect class, the `state` reading and twin entries; (b) both types get a position that sends nothing (then OD-64 decides their end state, and every console run depends on it) | (a). The effect class is the one design 3's table gives a verb that only moves toward the safe state; if the author finds none declared, it stops and reports. The lead re-aligns design 14's excerpt (L-1) | row d2 | critique honesty-1 |
| OD-64 | End state of a role whose safe position sends nothing (debugger `leave`). `ux.md` 3 offers 확인됨 / 지령됨(확인 불가) / 실패 / 알 수 없음; 알 수 없음 gives exit 2 for every debugger run, against design 14 ("종료 코드는 0") | (a) the role is not in the end-state table; the record line that stores the safe plan names the role and its declared position as the reason; the exit rule is unchanged; (b) the exit rule ignores such a role but the table shows 알 수 없음; (c) a new vocabulary word (a change of `ux.md` 3: the owner's) | (a): nothing was commanded, so no state is claimed, and the reason is in the record (AGENTS 2 rule 6) | rows d2, i1, j1 | critique honesty-1 |
| OD-65 | Roles a declared `safe_order` leaves out (design 14's own `ecu_a` lists `ign, main` and leaves out `uart` and `probe`) | (a) the listed roles first, in the declared order, then the others in the stage-1 order; `safe-order-incomplete` is a warning only for a left-out role whose type has an energizing verb; (b) a partial order is an error (design 14 must then list every role) | (a): it is the reading under which design 14 is valid | rows d1, h2, i1 | critique honesty-2 |
| OD-66 | What one run of several test files is, and how a test that `--test` or `--tag` left out appears | (a) one run-level plan from one `PlanInput` per file; the role set is unified, a conflict is a plan error; one engine, one open, one stored safe plan, one end safing; file scopes in argument order; a test the selection left out is not in the record, and the header carries the selection as written (an optional member, OD-8); scenario `pair`; (b) one engine per file on one simulator connection, repeated opens and safe plans, the record marks where each starts; (c) one test file per run in stage 2; a second file stays the usage error of stage 1 and the item is named still open | (a): it matches `RunResult.files` of annex C and keeps one guard context per run. (c) is the fallback that costs nothing | rows h1, i1, i3, j1 | critiques arch-3, cut-6 |
| OD-67 | When the `[identify]` read is issued. Design 7: "그 읽기가 가능해지는 첫 순간"; no declaration says when a reading becomes possible | (a) immediately before the first `destructive` call of the run: a narrowing of design 7, recorded as such; (b) the type declares after which verb its readings are possible; the engine reads then; (c) OD-5 (b): no destructive verb before contract 32 | (a). Under (a) a wrong board is found before anything is destroyed, which is what the rule protects; (b) can be added by contract 32 without changing (a)'s outcomes | row i1 | critique honesty-3 |
| OD-68 | Type of a `[var]` value written as a string | (a) a string that `Quantity::parse` reads is a quantity, else text (annex B OD-D-6 (a)); recorded as a named exception to "no meaning from spelling"; (b) a string is text; a quantity is written `{ quantity = "5 V" }` | (b): `banner = "5 V"` stays text and a mistyped `"12 Vv"` is a decode finding at its own line, not a type error on an innocent line (AGENTS 2 rule 1, design 1 principles 5 and 7). The lead amends design 14 if its example uses a bare string for a quantity | row d1 | critique honesty-13 |
| OD-69 | Profiles a `duts` line lists and `--dut` does not give (`ex_boot`: `duts ecu_a ecu_b`): where they are found, and what they are to the record | (a) `<name>.dut.toml` in the folder of the run's profile; the `extends` chain is read; each file read is a header input and a line of the run input digest; a listed profile that cannot be read is a diagnostic at the `duts` line with the reason and counts as an error for `hbs check` and for the run; (b) as (a) but looked up in the project's `duts\` folder; (c) only the run's profile is read in stage 2 and checks "for every listed profile" (CHK-6) are reported as not done | (a) | rows d3 (input kinds), f (digest lines), i3 | critique cut-7 |
| OD-70 | Does `hbs_plan::build` run with a registry and no DUT profile (G plan B-5 (ii); the registry pass of CHK-1)? | (a) `PlanInput::dut` is optional; without it roles bind to the types their `uses` lines name, every profile-dependent check is reported as not run with its reason (a value, not an empty list), and `into_runnable` refuses; (b) the profile is required; the editor shows the registry and bench passes as 쓸 수 없음(DUT 프로필 없음) | (a): the type a role uses is written in the test, so the registry pass does not need a profile; `complete` already takes an optional profile | row h1; G S2-CGb | critique cut-29 |
| OD-71 | Is the stream intake of 29f tied to the simulator link of `hbs_cli`? In stage 3 adapters are hosted by `hbs_link` | (a) 29f states the intake against a connection and a registry; it lives in `hbs_cli` in stage 2 and can move to `hbs_link` without a change of behaviour; (b) decide in stage 3 (after the freeze: a contract change or a second copy) | (a) | row i3 | critique arch-16 |


## 11. Follow-ups for the lead

**L-1 Design amendments (lead, with a decision record).** Design 6.9 listing aligned with the corpus and the merged kind names (OD-25); design 5 "힌트" as a severity; design 4: the `program` separator, the shapes of `[[type]]`, group `[[command]]`; `[[unit]]` of the manifest named as not in stage 2 (OD-41); the trust clarification of OD-4 with the wording of the 6.9 message; the not-verified state of OD-46; the user place as a stage-3 delivery (OD-62); the message sketch (three members of OD-52, credit counts messages, no unsubscribe); design 7: early stop of `sim.advance`; the identity read before the first destructive call as a named narrowing (OD-67); `safe_order` with left-out roles (OD-65); design 3: the safe verbs of `console` and `can` (OD-63), the end state of a position that sends nothing (OD-64); design 11: "임의 깊이" bounded (contract 22); decision records for the amended ADR 0027 C4 (OD-6); design 14: `[role.bus]` (OD-2), the type excerpt with a group and an event, `hbstudio.toml`, `[role.<r>.limits]`, the image table form, the verdict line's `value` with `as`, the `step:1` segment; design 12: the wave table of 7.2.

**L-2 `interfaces.md`.** Row 48; row 29 with its crates and widened documents; 22 widens 14 and 15; 24 widens 14, 17, 44; 25 widens 14, 43; 23 holds the image reader, the project file and the import closure; 13 widened (OD-35); section 4.10 (the served side sends notifications, lane `Flow`); section 5 (the growth rule of OD-9); edit impact as an open widening of 25.

**L-3 Sequencing with the G lane.** S2-C1 holds `Cargo.lock`; S2-CGa, S2-CGb, S2-CGc edit the root manifest or the lock: one at a time (lead.md 4). S2-C2 and S2-C3 have no such entry. S2-CGb row b waits for part 3a of S2-C3 (section 8).

**L-4 Briefs.** S2-N14 gets design 6.5 to 6.8 and design 8 as required reading and the process-free table as acceptance text; S2-N15 and S2-N16b get S1-C decisions 9.61 (sorted envelope keys) and the lockstep rule B8 under "추측 금지"; S2-N4a's brief names the consumers in its `crate` entries because it removes the parser's subset marker (W-4).

**L-5 The reference rows.** Row j is three units (records, transcripts, the `a_<id>` re-issues), about thirty-five hand files in all; row h is two (IR, checks). Each unit of j has the `.plan` files of h1 in front of it; the `hbs_wire` package (S2-N12) is the first mechanical cross-check.

**L-6 `wire-keys.txt`** after part 3 merges (annex C 6); before that, compare the bundle B names with the TOML keys of contracts 23 and 24 (W-7).

**L-7 Tools (gate changes by the lead, not in a contract package).** The stage-end allow list for `NotSupportedYet` (S1-C OD-45; after stage 2: `hbs_plan`, `hbs_cli`); a scan that fails when product source or the std pack names the demo pack.

**L-8 The cutover package S2-CX** (contract change, separate review, directly after S2-N16b). It does exactly this: moves `fixtures\s2\packs\std\` to `packs\std\`; changes `hbs_files::fixtures::product_place()`; copies the stage-1 bytes of `supply.type.toml` to a frozen file under `fixtures\s1\` and re-points the `include_str!` of the stage-1 type fixture (`TEXT_SUPPLY_V1`) to it; deletes the files W-5 names as retired, which no test reads any more because the wave packages N4a, N9b, N15, N16b switched their own tests; updates `fixtures\README.md`. The stage-1 type fixtures (`supply_v1()`, `registry_two_majors()`, `registry_with_destructive()`), used by about 36 test files, stay as hand-made values. Its brief lists every file it touches per crate; a test whose expectation would have to change is a finding, not an edit. G crates are not touched.

**L-9 At the freeze.** Record that bundle B freezes without a level-stream consumer and without a bench clock mapping for watermarks, both named as work of contract 32.

**L-10 Requirements.** ACC-2.1's corpus sentence closes in two places (script lines S2-N4a, binding lines S2-N9b); CHK-5 closes in S2-N16b; the checklist rows should say so. Board: the gaps "계획이 DUT 역할의 `needs`를 보지 않음" and "낱말 필드의 순서 비교" close with contract 25.

**L-11 Not verified by this plan.** Everything about `hbs_cli` beyond its skeleton: S1-15 was not merged when the plan was written (Step 0 re-checks). Whether the S1-15 tests compare stderr exactly (OD-20); that a fixture function can find the repository the way the install test does (W-5); that no project file lies above the scratch folders of process tests on this PC (`find_project` walks up; the `a_<id>` tests assert the pack list so a foreign file fails visibly); the line numbers the critiques cite in stage-1 tests were spot-checked, not all; whether `hbs_text::Patch` fits the TOML patch functions as it is (annex B D-2.3); the ELF and Intel HEX rules were derived from the formats and not checked against a tool chain on this PC; no statement about cargo, clippy or the gate was run.

**L-12 Owner.**

- O1: the type set (the default five) is fixed by merging contract 24. Ask once more before row d merges.
- OD-4 (trust wording of design 4) and OD-5 (destructive verbs reach a twin before the stage-3 gate; no device can be reached) are within the lead's authority by lead.md 13; they are named because one touches trust and the other AGENTS section 3.
- OD-4 is now (b): a pack without code is used without an allow step in static checks and simulated runs. This is still a trust rule; the lead decides whether to ask.
- OD-64 option (c) would add a word to `ux.md` 3; only that option needs the owner.
- OD-62 delivers the user pack place of design 4 in stage 3, not stage 2. Within the lead's authority; named because it is a visible gap of the stage-2 command line.
- No decision O2 to O9 is reopened. O9 (`on fail`), O5 (no mixed runs), O6 (bench files in the project), O7 (Korean help and messages, English keywords and kinds), O4 (parse-only `toml_edit`) are used as decided.

**L-13 Preconditions this plan hands to the stage-3 gate.** (1) Std pack verification exists (an install list or built-in digests) before any pack in the product place counts as needing no admission (OD-46). (2) The guard rules of contract 29 (order, group, rating, region, identity) are reviewed again against the bench target; they were proven on a twin only. (3) E3 and B16 (a) stay limited to simulated runs until contract 32 maps clocks (3.4). (4) Whether the stream intake moved to `hbs_link` unchanged (OD-71).

**L-14 Changes to carry into the G plan** (section 8, last paragraph): the completion bound, result and hand table; the closure and listed-profile functions; `product_place()`; the absent user place; one fix per diagnostic confirmed; contract numbers.

## 12. CRITIQUE HANDLING

Three critics reviewed the first version of this plan: honesty (H), architecture (A), work cut and testability (C). Findings keep the critics' numbers. "Accepted" means the plan changed as the last column says. No blocker or major finding was rejected. Where the remedy differs from the critic's proposal the row says how. None of the critics' statements about code was run; those about stage-1 files were spot-checked by reading (`hbs_cli\src\run.rs` and `command.rs` at `b91c248`, the W-4 test files, `Dimension` and `Name` in `hbs_schema`, the `windows` users, design 14's `descriptor` line, the BOARD row of S1-15).

### Blocker

| Finding | Decision | What changed |
|---|---|---|
| A-1: pack dimensions as indices of a per-pack load-time table; types decoded before the units are merged | accepted | `Dimension::Pack(Name)` with the qualified name, never an index (3.1, OD-41 (i); option (ii) is the `Copy` key the critic also offers). `RegistryParts` carry parsed trees; `Registry::build` selects, merges units, then decodes; `hbs_files` only discovers, reads, digests, parses; no `load_pack(found, units)` (3.2, contracts 23 and 26). Fixtures `parts_two_dimensions()`, `parts_unit_conflict()` and the S2-N6 acceptance for them |

### Majors

| Finding | Decision | What changed |
|---|---|---|
| H-1: `console`/`can` safe verbs and confirm readings missing; end state of a position that sends nothing | accepted | contract 24: safe verbs and `state` readings with twin entries (OD-63), the decode rule `twin-incomplete`; contract 25: `CannotSimulate` covers every member the engine itself calls; OD-64 for the nothing-sent position with the three options; 1.4 rows; section 9 row corrected (it claimed 29d without content) |
| H-2: `safe_order` decoded but never used; `[]` equals absent | accepted | contract 29 "End safing" follows a declared `safe_order`; `Option<Vec<Name>>`, declared empty refused (contract 23); OD-65 for left-out roles; process-free cases `safe_order_declared`, `safe_order_partial` (1.4); `safe-order-unknown` (contract 25) |
| H-3: destructive verbs unlocked without written rules | accepted | contract 29 "The guard": order, group, region, identity outcome table, surfaces; OD-67 (when the read is issued, a named narrowing of design 7); `ecu_a.sim.toml` holds the identity value (1.2); cases `identity_mismatch`, `identity_unreadable`, `region_unreadable` (1.4) |
| H-4: admission rule chosen for a wrong reason; state not recorded | accepted | section 2 item 10 and OD-4 now recommend annex C's rule (code-free packs, listed files); header `packs` entries carry `state` (OD-8); the 6.9 wording is a named decision of the lead; bench preflight refuses drivers of packs that are not enabled (contract 25) |
| H-5, A-4: a record readable only with today's registry | accepted | section 2 item 18; header member `units`; table built from the record's header; unknown symbol keeps its text; `read_run`/`read_attachment` take no table (contract 29 "The unit table of a record", OD-8, OD-9); S2-N12 acceptance |
| H-6, C-8: process tests read the machine's user pack place | accepted | OD-62, recommendation (a): stage 2 reads product and project places only, the user place is a reported problem and a header entry (1.1, contracts 23, 26, 48, section 9). The project-file walk above scratch folders is named as residual in 1.3 and L-11, with the pack-list assertion |
| H-7: unverified product packs get the state that needs no admission | accepted | OD-46 recommendation changed to a not-verified state; contract 26 "States"; L-13 names verification as a precondition of the stage-3 gate |
| A-2: no surface carries ratings, groups, image segments or identity to the guard | accepted, with one difference | `OpenedRole` gains `ratings` and `groups`; `RunnablePlan::images`; listed as W-3 changes of unit 29d (contract 29 item 5, section 2 item 16). Difference: `[identify]` uses a reading the profile names, so the opaque `identity` member is not needed and stays open for 31 and 32 (section 9) |
| A-3, C-6: a run of several test files is undefined | accepted | OD-66 with the three options, recommendation (a), fallback (c); scenario `pair` with a selection (1.2, 1.3); contract 25 bullet; rows h1, i1, i3, j1 blocked by it |
| A-5: closure in the IO crate, keyed by line numbers, second enum | accepted | section 2 item 15; `hbs_files::read_import` (path rule and read) and `hbs_plan::close_imports`, `listed_profiles` (pure); `ImportResolution` and `read_test_closure` removed; `hbs_files` loses the `hbs_script` edge (contracts 23, 25, section 6) |
| A-6, H-12, C-13: completion input without closure; sentinel element; two bounds; two hand tables | accepted | `CompletionInput` with the closure, `Completion { candidates, omitted }`, `COMPLETION_ITEMS_MAX` in `hbs_plan`, one table `hbs_plan::fixtures::completion_cases()` with the in-category order stated in `hbs_plan.md` (contract 25, 3.2, section 8, L-14) |
| A-7: `Vec<Fix>` against one fix per diagnostic | accepted | `quick_fix -> Result<Vec<Patch>, FixRefusal>` (contract 22, section 2 item 21, section 8 N-1) |
| A-8: unstated receive-order guarantee; `Flow` slots and `STREAM_BUDGET` in two crates | accepted | unit 29a: the guarantee in `hbs_rpc.md`, a process test in S2-N2, the slot count as a public constant; 29f asserts `STREAM_BUDGET` against it at compile time |
| A-9: unbounded depth in the tree, in `fold`, in group expansion | accepted | contract 22 "Depth is bounded" (`MAX_DEPTH`, `depth-limit` in the corpus from row b); `FoldError` variant with an `hbs_record` constant (contract 29); `hbs_catalog::MAX_CALL_DEPTH` with memoised group effects, used by `hbs_plan` (contracts 25, 26); removed from OD-33 |
| A-10: manifest units never reach the simulator | accepted, option (a) | section 2 item 22, OD-41 (a): units in type files only, a type file uses its own and product units, manifest `[[unit]]` refused and named still open (section 9, L-1); 3.5 |
| A-11, C-9: nobody owns the known-folder call or the `windows` feature | accepted | under OD-62 (a) no call exists in stage 2; under another answer contract 23 fixes `hbs_files::user_pack_place()` for both loaders and section 6 names the protected manifest entry of row c. The wrong source "ST-6" was removed from 1.1 |
| A-12, C-5: S2-N8 depends on text and files of part 3 | accepted | the run input digest lines are fixed in row f (`hbs_files.md`, `digests/registry.txt` with a hand-hashed sample); S2-N8 closes against it; the `runs.txt` comparison moved to S2-N16b (3.5, section 9); the launch arguments have one owner, unit 29e (contract 29 table, contract 48 "Document") |
| C-1: row c adds fields of contracts not yet written | accepted | W-3: the defining unit adapts downstream; row c only makes builders and converts literals; rows d1, d2, d3 run in sequence with their own downstream paths (7.1) |
| C-2: the handover cannot be done without changing stage-1 tests | accepted | W-4 is stated as the one exception to W-1 and W-2, with the five test places and their new expectations, completed at Step 0 by search |
| C-3, A-17: the plan was written against the `hbs_cli` skeleton | accepted | header; Step 0 items 1 and 2 (base after S1-15, S1-D3 and the freeze; re-check of pins and adaptation lists); L-11 |
| C-4: contract rows turn pinned `NotSupportedYet` answers into stubs | accepted | contract 48 "Skeleton": pinned answers stay until S2-N5, N16a, N16b; row c writes the `fmt` section as text only |
| C-7: listed profiles: lookup, chain, failure, record | accepted as an open decision | OD-69 (before rows d3, f, i3); `hbs_plan::listed_profiles` so both loaders load one set; 3.5 and OD-8 name the input kind |
| C-10: G packages find no stage-2 std pack before S2-CX | accepted, by another means | `hbs_files::fixtures::product_place()` is the one way any test names the product place (W-5, section 8 N-4), so G tests use the staged pack without a path and S2-CX edits no G crate; the README exception is written (W-5, section 6) |
| C-11: shared files and files without a writer | accepted | one digest file per writing unit (1.2); `fixtures/README.md` written once in row a1 and corrected in j3 (section 6); launch arguments owned by 29e |
| C-12: rows h and j too large for one agent | accepted | h1 (IR) and h2 (checks, beside row i); j1, j2, j3 (7.1, L-5) |
| C-14, H-16: OD-20 (a) ships behaviour in a contract row | accepted | OD-20 recommends (b); the stderr question is a Step 0 check with a paired contract change at S2-N9b if needed |
| C-15: S2-CX rewrites stage-1 tests in ten crates | accepted | W-5 and L-8: only untrue references retire, their tests are switched by the wave package that made them untrue; stage-1 type fixtures stay; `TEXT_SUPPLY_V1` points at a frozen copy; CX moves and re-points only, with a file list and a separate review |

### Minors

| Finding | Decision | What changed |
|---|---|---|
| H-8: E3 and B16 (a) let an adapter decide verdicts | accepted | 3.4: both hold on simulated runs only; the exception is written into `hbs_engine.md`; L-13 |
| H-9: static "stimulus unconfirmed" flag from the type's ceiling | accepted | contract 25: set unless the role's `needs` guarantee the group; the engine also sets the note from the observed origin and never clears it |
| H-10: not-known word only for judging lines | accepted | 3.2 one rule; contract 24 text; 5.7 row and guard outcome in contract 29; case `confirm_not_known`. The twin `when` reading is proposed and listed for confirmation (OD-33) |
| H-11: nothing selected: refusal or exit 3 | accepted | section 2 item 19; `NothingSelected` removed (contract 25); contract 48 |
| H-13: `[var]` type guessed from the string | accepted as an open decision | OD-68, recommendation (b) explicit quantity form; OD-14 keeps the image half |
| H-14: a product folder without manifest vanishes; gap before S2-CX | accepted | contract 23: discovery problem in the product place; 7.2: S2-CX directly after S2-N16b, the gap named |
| H-15: `hbs check` silent on tests it did not check | accepted | contract 48 "Covers": each is printed as 건너뜀(이유) |
| H-17: OD-6 changes an accepted decision without saying so | accepted | section 2 item 9, OD-6, L-1 name ADR 0027 C4 and the decision record |
| A-13: rating and range in several types | accepted | `hbs_schema::Rating`, `hbs_schema::AddressRange` inclusive (3.1, 3.2, section 2 item 20) |
| A-14: `next_event_time` needs a speculative settle | accepted | section 2 item 6: the next scheduled change instant; the host loops; S2-N10 acceptance |
| A-15: one `--input type` per registry type | accepted, with one difference | types of the roles of the run's profile, not of the plan, because the model file is decoded for every role of the profile; bounded by a constant with a named error (contract 48, OD-47) |
| A-16: stream intake tied to the simulator link | accepted | OD-71; unit 29f row |
| A-18: unbounded `log` output | accepted | unit 29f: a per-run constant, then one counting line |
| C-16: missing paths (engine tests, run store tests, `text.rs`, the step-reference check) | accepted | 7.1 rows a1, e2, h1, j1; section 5 |
| C-17: sequential packages inside one wave | accepted | sub-waves 1a, 1b, 1c, 2a, 2b, 3a, 3b, 4, 5, each a wave with its merge and full gate (7.2) |
| C-18: N6, N7, N8 need S2-N1 | accepted | 7.2 "Base holds" of N6 and N7: wave 1a |
| C-19: N9 waits for the largest row; f waits for e | accepted | part 3a (row h1) merges alone and starts S2-N9a; row f needs d2 only (7.1) |
| C-20: S2-N16 too large | accepted | S2-N16a and S2-N16b (section 2 item 12, 7.2); the two loading paths between waves 4 and 5 are named |
| C-21: OD-11 "can wait" | accepted | OD-11 before row d1 |
| C-22: scenario texts fixed before their semantics | accepted in part | they stay in row g, because row h1 needs them for the plan fixtures, but are written by the author of 29 from annex C 2, and row j1 may amend them with a stated re-issue duty (1.2, 7.1). Moving them to row i, as proposed, would leave h1 without input |
| C-23: stream port mapping implemented twice | accepted | 1.4 and unit 29d: stated once in `hbs_engine.md` by reference to 29e; S2-N14 reads it |
| C-24: `render` real in the row and closed by N9b | accepted | contract 25 "Wave" |
| C-25: G crates as `crate` entries of N packages | accepted | W-1 and 7.2: not listed; the full gate after each sub-wave and part merge is the check; S2-CX runs where gpui builds |
| C-26: one package holds the lock from row a to row j | accepted | S2-C1, S2-C2, S2-C3 with their scope files (7.1, section 6, L-3) |
| C-27: contract number 48 clashes with the G plan | accepted | header, OD-7, Step 0 item 4; 48 is a working number here |
| C-28: path notation not usable in a scope file | accepted | 7.1: scope lists per package without braces or exclusions; rows are ownership, not scope |
| C-29: `build` without a profile unanswered | accepted as an open decision | OD-70, recommendation (a); section 8 N-5 |
