# S1-C: stage-1 contract plan

- Author role: contract architect (launched by the lead session). Status: final plan after four independent critiques; for the lead to accept.
- Input: design chapters 00-07, 10-14, appendix A; `docs\architecture\*`; `docs\process\lead.md`, `workflow.md`; `AGENTS.md`; `tools\README.md`, `tools\gate.ps1` (clippy and test steps), `tools\policy\layers.json`, `wire-fields.txt`; `docs\interfaces\hbs_rpc.md`, `hbs_ui.md`, `hbs_shell.md`; `docs\spec\ux.md` sections 3 and 4, `requirements.md` (ACC-1.x); ADR 0021, 0024; public surface of `crates\hbs_rpc`; pre-pivot text core and salvaged supervisor (read as raw material only).
- Output of this plan: what the stage-1 contracts 13-21 and 43-47 must fix, so that the lead can write the contract packages and the wave packages.
- Every item marked **[OD-n]** is not decided by the design; section 8 lists it with options and a recommendation. The rest of the text assumes the recommendation.
- Nothing in this plan was built or run. Statements about cargo, clippy and the gate come from reading `tools\README.md`, `gate.ps1` and the sources; the scaffold agent verifies them with the first full gate run.

## 0. Conventions used by every contract

**C-1 Skeleton rule.** A skeleton holds types, traits and signatures. Every `pub fn` another crate calls is in the skeleton. Three kinds of bodies exist:

| Kind | Skeleton body | Example |
|---|---|---|
| real at contract time: plain data (constructors from parts, accessors, `as_str`/`parse` of closed enums) and the small total functions each contract lists as "real", each with a test in the contract unit | real body | `Decimal::from_parts`, `Verdict::as_str`, `Registry::lookup`, `DutProfile::limit`, `exit_code`, `hbs_files::digest` |
| computation with an error or diagnostic channel | returns the stage stub through that channel: an error variant `NotInThisStage` of the crate's own error enum, or one diagnostic whose kind is the variant `NotInThisStage` of the crate's diagnostic-kind enum | `Decimal::parse`, `hbs_script::parse`, `hbs_plan::build`, `fold` |
| implementations of std traits without a failure mode (`Display`) | not in the skeleton; the description document states the exact output; the wave package adds them; adding one is not a contract change | `impl Display for Decimal`, `impl Display for Quantity` |

The stub variant is removed by the wave package that fills the last body of that enum (`tools\README.md`, stage-stub marker).

**C-2 Fixture rule.**

- Every crate that owns cross-crate types has `pub mod fixtures` behind the cargo feature `fixtures` **[OD-24]**. The module is the directory `crates/<crate>/src/fixtures/` (`mod.rs` plus files). Wave packages have no scope entry for that directory (section 7.2), so the gate's `paths` stage refuses a wave package that edits an expectation it is tested against.
- Feature forwarding: a crate's `fixtures` feature turns on the `fixtures` feature of every upstream crate whose fixtures its own fixture code calls (`fixtures = ["hbs_text/fixtures", ...]`, section 6). Dev-dependencies of a crate also name the feature. Without forwarding, a test run of a downstream crate would build an upstream fixture module whose own upstream fixtures are off.
- A fixture is a value built by hand: struct literals, `from_parts` constructors, or a small builder that locates byte ranges in an embedded corpus text by line number and token text. No fixture calls a parser, decoder, planner, guard, fold or codec. Fixtures are complete at contract time (they compile and return real values in the skeleton commit).
- Fixture code is library code under clippy pass 1 (`unwrap` and `expect` are forbidden there). A builder that cannot find what it was told to find reports it with an explicit `panic!` that names the fixture and the missing piece (a broken fixture is a broken internal invariant, ER-5). Each owning crate offers infallible helpers (`name("main")`, `volts(12, 0)`), so downstream fixture code never needs a fallible call.

**C-3 Scenario ids.** Fixed ids used in file names and fixture function names (`<thing>_<id>()`, for example `hbs_plan::fixtures::runnable_pass()`):

| Group | Ids | Driven by |
|---|---|---|
| simulator scenarios | `pass`, `fail_current`, `fail_teardown`, `limit_static`, `foreign_setpoint`, `nothing`, `no_verdict` | `hbs.exe` with the real `hbs-sim.exe` (`limit_static` and `nothing` end before a child is started) |
| replay-peer scenarios **[OD-36]** | `peer_faults`, `sim_lost` | `hbs.exe` with the replay peer placed as `hbs-sim.exe` |
| process-free cases | listed in section 1.4 | `hbs_engine` tests with a scripted port |

**C-4 Data embedding.** Pure crates cannot read files (`std::fs`, `std::path` are forbidden, tests included). They embed corpus and reference files with `include_str!` / `include_bytes!` and a relative literal path. `tools\README.md` allows such data paths to leave the crate directory (not into `legacy\`), so one shared folder `fixtures\s1\` serves all crates.

**C-5 Plain data first.** Cross-crate value types have public fields unless an invariant needs a constructor. `#[non_exhaustive]` is put on every enum that a later contract widens, so that downstream `match` already has a wildcard arm. Enumerations whose spellings are frozen with the record core carry every spelling the design already names, also those stage 1 never produces.

**C-6 Naming limits from the gate.** In pure crates no module, variable or field may be named `std`, `core` or `alloc` (so no `mod core`). No Rust string literal outside `crates\hbs_wire\` may equal a name listed in `tools\policy\wire-fields.txt` or contain it as a quoted key (section 3.9, **[OD-10]**).

**C-7 One marker for the subset boundary.** Everything that is valid in the design but not in the stage-1 subset uses one identifier, `NotSupportedYet` (enum variants) and one diagnostic kind spelling, `not-supported-yet`. It is not the stage stub: it survives the end of stage 1 and is removed by the contracts that widen the subset (22, 23, 24, 25, and the CLI contract of **[OD-42]**). A mechanical end check for it is **[OD-45]**.

## 1. The slice

### 1.1 Processes and command

```
hbs.exe run <test.hbt> --dut <file.dut.toml> --simulated --out <folder>
```

- `hbs.exe` (crate `hbs_cli`) hosts the engine. `hbs-sim.exe` (crate `hbs_simhost`) hosts the supply twin. One `hbs-sim.exe` per run, launched by `hbs.exe` through `hbs_rpc`, stdio only.
- Install layout **[OD-7]**: `hbs-sim.exe` and the folder `packs\std\` sit next to `hbs.exe`. `hbs.exe` finds both from its own executable path. No PATH search, no option, no environment variable.
- Stage-1 arguments: exactly one test file, `--dut`, `--simulated`, `--out`. Any other option of design chapter 7 is refused with a usage error that names the option (`--bench`, `--arm`, `--test`, `--tag`, `--image`, `--require` are later contracts, **[OD-42]**).
- Exit codes (design chapter 7): 0, 1, 2, 3 and 4. Code 4 has two halves in the design. "Record incomplete" is produced in stage 1 (a record without a tail, or a record that could not be written). "Bench end state unconfirmed" needs a bench and is not produced. The exit code of a simulated run whose end state is not confirmed is **[OD-34]**.

### 1.2 Inputs and references

| Path (repository) | Owner contract | Purpose |
|---|---|---|
| `packs/std/types/supply.type.toml` | 17 | The `supply@1` type with its twin. The only type file `hbs.exe` and `hbs-sim.exe` load in stage 1 **[OD-7]** |
| `fixtures/s1/project/duts/board_a.dut.toml` | 16 | DUT profile: rail `vbat`, role `main` |
| `fixtures/s1/project/duts/board_a.sim.toml` | 16 | Simulation model: one rule that draws current |
| `fixtures/s1/project/duts/board_a_foreign.dut.toml` | 16 | Same profile, named `board_a_foreign`, pointing at the model below |
| `fixtures/s1/project/duts/board_a_foreign.sim.toml` | 16 | Same rule plus a foreign start state of the supply twin |
| `fixtures/s1/project/tests/<id>.hbt` | 15 | One test file per simulator scenario (seven) and `peer_faults.hbt`. `sim_lost` runs `pass.hbt` |
| `fixtures/s1/runs/<id>.run.jsonl` | 19 | Reference record per simulator and replay-peer scenario (nine files) |
| `fixtures/s1/runs/variants.lines` | 19 | Hand-written record lines for every line variant that no scenario record holds |
| `fixtures/s1/transcripts/<id>.transcript` | 18 | Reference sessions: `pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict` (real simulator), `sim_faults` (error replies the simulator itself gives), `peer_faults`, `sim_lost` (replay peer only) |
| `fixtures/s1/transcripts/variants.lines` | 18 | Hand-written message lines for every member and enumeration value of bundle A that no session holds |
| `fixtures/s1/digests/tests.txt`, `types.txt`, `duts.txt` | 15, 17, 16 | `sha256:<hex>  <path>` for the files each contract owns; computed with an independent tool (section 5) |
| `fixtures/s1/digests/runs.txt` | 19 | The registry digest and, per scenario, the run input digest, each with the exact text that was hashed (section 3.11) |

Each owner writes the digests of its own files, so no unit waits for another unit's bytes. The owning crate's fixtures also expose them as `Digest` values (`hbs_script::fixtures::digest_pass()`, `hbs_catalog::fixtures::digest_supply_v1()`, `hbs_bench::fixtures::digest_dut_board_a()`, `hbs_record::fixtures::registry_digest()`, `run_input_digest_<id>()`).

**`supply.type.toml` (complete stage-1 content, design 14 plus the keys design 14 does not show [OD-3]).**

- Top level: `type = "supply@1"`, `per_channel = true`, `safe = { verb = "off", confirm = "output == off" }`, `limit_kinds = ["voltage", "current"]`.
- `[verb.set]` `effect = "setpoint"`; `[verb.set.param.voltage]` `type = "voltage"`, `limit = "voltage"`; `[verb.set.param.limit]` `type = "current"`, `limit = "current"`. Both parameters required (no default).
- `[verb.on]` `effect = "energize"`, `requires_fresh = ["setpoint"]`. `[verb.off]` `effect = "de_energize"`.
- `[reading.voltage]` `class = "level"`, `unit = "V"`, `origin = "measured"`, `poll_period = "100 ms"`.
- `[reading.current]` `class = "level"`, `unit = "A"`, `origin = "measured"`, `poll_period = "100 ms"`.
- `[reading.setpoint]` `class = "level"`, `origin = "setpoint_readback"`, `poll_period = "100 ms"`; `[reading.setpoint.field.voltage]` `unit = "V"`, `limit = "voltage"`; `[reading.setpoint.field.limit]` `unit = "A"`, `limit = "current"`.
- `[reading.output]` `class = "level"`, `values = ["on", "off", "tripped", "unknown"]`, `origin = "setpoint_readback"` **[OD-15]**, `poll_period = "100 ms"`. Which word means "not known" is not declared by the type; the product infers nothing from the word `unknown` **[OD-44]**.
- `[twin]` `state = { voltage = "0 V", limit = "0 A", output = "off" }`, `input = { current = "0 A" }` (a value the DUT model may drive; the literal is its value while no rule drives it).
- `[twin.verb.set]` `set = { voltage = "{voltage}", limit = "{limit}" }`. `[twin.verb.on]` `set = { output = "on" }`. `[twin.verb.off]` `set = { output = "off" }`.
- `[twin.reading.voltage]` `when = ["output == on"]`, `value = "voltage"`, `otherwise = "0 V"`.
- `[twin.reading.current]` `when = ["output == on"]`, `value = "current"`, `otherwise = "0 A"`.
- `[twin.reading.setpoint]` `fields = { voltage = "voltage", limit = "limit" }`. `[twin.reading.output]` `value = "output"`.
- Not in the stage-1 file: groups (`protection`, `watchdog`, `remote_sense`, `ramp`, `telemetry`), `trip` event, ratings. The stage-1 twin never produces `tripped` and does not model current limiting. Contract 24 adds them.
- String forms inside `[twin]`: `"{name}"` is the verb parameter `name`; a bare name is a twin state variable or input; anything else is a value literal (quantity or enumeration word). `when` entries use the condition grammar with a bare name on the left (section 2.4).

**`board_a.dut.toml` (complete).** `schema = 1`, `name = "board_a"`, `sim = "board_a.sim.toml"`, `[rail.vbat]` `nominal = "12 V"`, `min = "6 V"`, `max = "16 V"`, `max_current = "3 A"`, `[role.main]` `type = "supply"`, `feeds = "vbat"`. No other key (every other key of design 14 is outside the stage-1 schema subset and would be a diagnostic, section 4 contract 16).

**`board_a.sim.toml` (complete).** One `[[rule]]`: `when = ["main.output == on", "main.voltage >= 9 V"]`, `after = "300 ms"`, `draw = { role = "main", current = "250 mA" }`.

**`board_a_foreign.*`.** The DUT profile differs only in `name` and `sim`. The model adds `[initial.main]` `voltage = "30 V"`, `limit = "5 A"` **[OD-4]**: the twin of role `main` starts with these state values instead of the type's defaults ("어제 남은 30 V", design 3).

All TOML files are LF without BOM (the gate's `format` stage requires LF in `.toml`).

### 1.3 Simulator and replay-peer scenarios

Virtual time is in ns from 0. `p` is the poll period 100 ms. Lines are 1-based physical lines of the test file; the contract-15 author fixes the exact bytes (LF, no BOM, two-space indent, no trailing spaces, final newline) and the line numbers follow from them. Value spellings follow the scale rules of contract 14: an argument written `12V` travels and is recorded as `12` with unit `V`; the twin's current is `0` A and, while the rule draws, `0.25` A (`0 A` plus `250 mA` converted to `A`).

**pass** (`tests/pass.hbt`, `--dut duts/board_a.dut.toml`). Exit 0.

```
uses supply main

test Power on draws nominal current
  about 전원을 넣으면 1초 안에 소비 전류가 범위에 들어온다
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      expect main.current in 0.1 A .. 0.5 A
      always main.voltage in 11 V .. 13 V
  wait 100 ms
  expect main.output == on
  teardown
    main.off
```

Expected order of events: safe plan stored for `main`; test entered at 0; `main.set` done at [0,0]; precondition read of `main.setpoint` at 0 (12 V, 2 A, inside `vbat`); `main.on` done at [0,0]; window [0, 1 000 000 000]; at every sampling instant 0, p, 2p, ... one read per undecided line in line order. `main.current` is 0 A at 0, p, 2p and 0.25 A at 3p (rule active from 300 ms), so `expect` passes at 3p: evidence [3p,3p], value 0.25 A, 4 samples, gap p. `main.voltage` is 12 V at all 11 instants 0..10p, so `always` passes at the window end: evidence [0,10p], 11 samples, gap p. `wait 100 ms` ends at 1 100 000 000 with lateness 0. `expect main.output == on` reads `on`, passes. Teardown `main.off` done. End of run: safe, confirm read `output == off`, end state 확인됨 **[OD-9]**. Test verdict 통과. The plan carries one warning, `window-from-send`, on the `always` line (design 6.5: `always` on an action line without a delay judges from the send instant); warnings do not stop a run.

**fail_current** (`tests/fail_current.hbt`, `board_a`). Exit 1. Same file as `pass` with the title changed and the `expect` range `0.4 A .. 0.5 A`. `expect` never holds: 11 samples 0..10p, coverage complete, verdict 실패 at the window end: evidence [0,10p], value 0.25 A (the last sample). `always` passes. Default `on fail stop`: `wait` does not run, `expect main.output == on` is recorded as 미평가(앞의 실패), teardown runs. Test verdict 실패.

**fail_teardown** (`tests/fail_teardown.hbt`, `board_a`). Exit 1. Two tests in one file. Test 1: `setup` with `main.set voltage=12V limit=2A`; body `main.on` with `within 1 s` holding `always main.current in 0.1 A .. 0.5 A`; `teardown` with `main.off`. The first sample (0 A at 0) violates `always`: verdict 실패 at the moment of violation (1 sample, gap 0), the window ends early, teardown runs, `main.off` reaches the twin. Test 2: the whole test of `pass` (setup, body, teardown) with another title; it passes (tests are independent, design 14); its times continue from the virtual time test 1 ended at, and the draw appears 300 ms after its own `main.on` (the activation pending from test 1 was cancelled by `main.off`). The record shows the `main.off` of test 1 before test 2 is entered. Verdicts 실패, 통과.

**limit_static** (`tests/limit_static.hbt`, `board_a`). Exit 2 **[OD-8]**. One test whose setup holds `main.set voltage=20V limit=2A`. The plan reports `limit-exceeded` on the token `20V` with typed data: limit `rail.vbat.max`, kind `voltage`, bound 16 V, value 20 V, from `arg:voltage`. Preflight refuses the plan: no test is entered, `hbs-sim.exe` is not launched, the record holds header, one `refused` line that carries the same data, tail. Consequence to accept: with literals only, every limit violation written in a stage-1 test is caught by the static check, so the guard's run-time refusal of an out-of-limit argument cannot be reached through `hbs run` in stage 1. It is closed by the process-free case `limit_runtime` (section 1.4), and through real processes by the read-back path below.

**foreign_setpoint** (`tests/foreign_setpoint.hbt`, `--dut duts/board_a_foreign.dut.toml`). Exit 2.

```
uses supply main

test Output stays off when the setpoint is foreign
  main.on
  teardown
    expect main.output == off
    main.off
```

`main.on` has `requires_fresh = ["setpoint"]`: the engine reads `main.setpoint`, gets 30 V and 5 A, compares the fields with the limits bound to role `main`, and refuses `on` with `limit_refused` (limit `rail.vbat.max` 16 V, value 30 V, from `main.setpoint.voltage`; the current field also exceeds `rail.vbat.max_current`, both are named). No `device.invoke` for `on` is sent. Teardown: `expect main.output == off` reads `off`; its line verdict is 통과 (evidence that the twin never switched on) and it does not count as a check of the test **[OD-35]**; `main.off` done. Test verdict 오류. This scenario energizes without any `set` in the test; a later static check for that form would change it **[OD-43]**.

**nothing** (`tests/nothing.hbt`, `board_a`). Exit 3. The file holds `uses supply main` and one comment line, no `test`. Nothing ran: `hbs-sim.exe` is not launched; the record holds header and tail.

**no_verdict** (`tests/no_verdict.hbt`, `board_a`). Exit 0, verdict 판정 없음 (lead decision 2, ADR 0024 C, ER-8).

```
uses supply main

test Output switches without a check
  setup
    main.set voltage=5V limit=2A
  main.on
  wait 100 ms
  teardown
    main.off
```

The test runs to its end with no judging line: verdict 판정 없음, `checks` 0, exit 0, and the stdout line of the test shows the word 판정 없음, never 통과. The voltage 5 V is below the rail minimum 6 V: `main.set` is accepted and its record line carries `below_min` (from `arg:voltage`); `main.on` is sent after the read-back and carries `below_min` (from `main.setpoint.voltage`) (design 7: "정격 하한 미만" on the plan and on the result).

**peer_faults** (`tests/peer_faults.hbt`, `board_a`, replay peer). Exit 2. One file with several short tests; the peer answers from `peer_faults.transcript`. It gives the failure half of bundle A a consumer before the freeze. The contract-18 and contract-19 authors fix the tests so that the session holds at least: an `outcome` `rejected` and an `outcome` `failed` on an action; an error reply of each kind `not_sent`, `rejected`, `outcome_unknown`, `io`; a read whose `origin` spelling this version does not know; a read value that does not fit the declared type; a value whose reported `t` has an unknown earlier bound; a `device.safe` reply with `commanded` false followed by a confirm read that still shows `on` (end state 실패). The record shows each as its own outcome with the raw detail (section 3.10).

**sim_lost** (`tests/pass.hbt`, `board_a`, replay peer). Exit 2. The peer answers from `sim_lost.transcript`, which follows the `pass` session up to the request of the first window read; the peer takes that request and ends the process instead of answering (so the request was written and its reply is lost, the same way in every run). The record holds that read with outcome `unknown` and the detail `reply_lost`, a `fault` line (`port_lost`), the `leave` of the test with flow `port_lost` (verdict 오류), end state 알 수 없음 for `main`, and the tail **[OD-31]**.

### 1.4 Process-free cases (wave 4, `hbs_engine` with a scripted port)

Each case has a hand-built plan (`hbs_plan::fixtures::runnable_<id>()`), a hand-written port script (`hbs_engine::fixtures::script_<id>()`: the answer the host gives to each expected effect, with its time interval), the expected events (`hbs_record::fixtures::events_<id>()`) and the expected fold (`result_<id>()`).

| Id | What is scripted | What must be observed |
|---|---|---|
| `limit_runtime` | the body of `limit_static` forced into a runnable plan by the fixture (the planner would refuse it) | the guard refuses `main.set` with `limit_refused`, `from` = `arg:voltage`; the port log holds no call for it; test 오류 |
| `unbound_runtime` | a hand-built DUT profile whose role has no `feeds`, `main.on` | refusal `limit_unbound` naming the kind; no call |
| `effect_refused` | a hand-built type with a `destructive` verb | refusal `effect_refused`; no call (stage 1 has no board identity check, section 2.3) |
| `precondition_<cause>` (seven) | the precondition read of `main.setpoint` answered with: `failed`; device `rejected`; `not_sent`; a lost reply; a `done` reply without the field `limit`; a value of the wrong type; origin `commanded` | `on` refused with `precondition_unverified` and the cause `read_failed`, `read_rejected`, `read_not_sent`, `read_unknown`, `field_missing`, `value_unreadable`, `origin_lowered`; no call for `on` |
| `setup_expect_fails` | an `expect` in `setup` whose read does not satisfy it | test 오류 (준비 실패), body not run, teardown runs |
| `teardown_expect_fails` | body with a passing `expect`, a failing `expect` in `teardown` | test 통과 with `cleanup_failed` true; teardown continues |
| `teardown_action_fails` | `main.off` in teardown answered `failed` | verdict unchanged, `cleanup_failed` true |
| `earlier_error` | an action in the body answered `failed` | test 오류; later judging lines 미평가(앞의 오류) |
| `weak_origin` | a window sample with origin `commanded_unconfirmed` | line 판정 불가(약한 근거), test 판정 불가 |
| `observation_gap` | `main.on` whose reply arrives 250 ms after it was sent | `always` 판정 불가(관측 공백): the stretch from the send instant to the first sample exceeds the poll period |
| `edge_straddle` | the last sample of a window is asked at the window end and answered after it, and it is the only sample that satisfies `expect` | 판정 불가(가장자리에 걸침) |
| `too_few_samples` | `within 0 s` holding an `always` | 판정 불가(표본 부족) |
| `reply_<kind>` (table) | an action answered with each `CallReply` variant | the action line shows the matching outcome and detail; `unknown` is never recorded as `failed` |
| `end_state_<cell>` (table) | every cell of the end-state table of section 2.3 | the `safe` line and the `end_state` line of each cell |
| `two_roles` | two supply roles, `on` for the first then the second | at the end the second is made safe before the first (design 7: reverse order of energizing) |
| `port_lost` | `Input::PortLost` in the middle of a window, in three runs: the sample request written and the connection ended, written and the limit passed, not written | the outstanding read as `unknown` (`reply_lost` or `deadline`) or `not_sent`, then the `fault` line, `leave` with flow `port_lost`, end state 알 수 없음 for every opened role, `Finished(PortLost)` |

### 1.5 What the references must contain

- Each `<id>.run.jsonl` is written by hand from section 3.10 and the timelines above. Digests in it (`in`, `registry`, `input_digest`) are the values of `fixtures/s1/digests/`.
- Each `<id>.transcript` is written by hand from section 3.8: every request `hbs.exe` sends and every reply the adapter gives, in order.
- `variants.lines` (records) and `variants.lines` (messages) hold, by hand, every line kind, member and enumeration spelling that the scenario files do not hold, so that nothing is frozen without a hand-written line (TS-16, FX-3).
- Evidence that a refused call did not reach the twin: (1) process-free: the port's call log in the engine tests; (2) through processes: the reference transcript holds no `device.invoke` for it, `hbs_simhost` answers exactly the transcript's requests in its own test, the replay peer's journal of what `hbs.exe` really sent equals the transcript's request lines, and the record's later `expect main.output == off` passes.

## 2. The stage-1 language subset

Rule for everything outside the subset: the line stays in the document byte for byte, it gets exactly one diagnostic, and a plan with such a diagnostic is refused at preflight. No layer drops a line or runs around it (honesty rule 2, FB-7). The diagnostic kind for "valid HBT 1, not executable by this stage" is `not-supported-yet` (severity error, C-7).

### 2.1 Layer 1: `hbs_script` parses

Lexing and structure are complete for every line (so any depth is read and no byte is lost): UTF-8, BOM kept, indentation unit from the first indented line, tokens split on ASCII spaces, `#` comments outside quotes, title lines (`test`, `about`) raw to the end of line. The syntax layer has no command knowledge (design 11): it never asks what a verb declares.

| Construct (design 6.4) | Stage-1 result |
|---|---|
| `hbt N` | typed (`Version`); `N` other than `1` is diagnostic `version-unknown` |
| `uses TYPE ROLE [needs GROUP..]` | typed (`Uses`) |
| `test TITLE` | typed (`Test`); duplicate titles in a file: `title-duplicate` |
| `about TEXT` | typed (`About`), inert |
| `setup`, `teardown` (any depth) | typed (`Setup`, `Teardown`); order head lines, `setup`, body, `teardown` enforced (`section-order`) |
| `ROLE.VERB [value] [NAME=value ..]` | typed (`Action`); spaces around `=` accepted; one unnamed leading value is kept as `primary` (whether the verb declares a primary parameter is the plan's question) |
| `ROLE.VENDOR.VERB ..` (vendor action, design 6.4) | `Unsupported(VendorAction)` + `not-supported-yet` |
| `within D [.. D] [full]` | typed (`Within` with `delay`, `length`, `full`) |
| `expect cond`, `always cond` | typed (`Expect`, `Always`) with the condition subset of 2.4; a trailing `for D` makes the line `Unsupported(Form)` |
| `expect SOURCE` without a comparison ("occurs", design 6.4) | `Unsupported(Form)` + `not-supported-yet` |
| `wait D` | typed (`Wait`); `wait until ..` is `Unsupported(Form)` |
| any other head keyword of design 6.2 (`import group param id tags duts needs on watch step never let call start stop attach repeat for in`) | `Unsupported(Keyword(k))` + `not-supported-yet` |
| child argument line `NAME=value` under an action | `Unsupported(ArgumentLine)` + `not-supported-yet` |
| a line under an `Unsupported` or `Broken` head line | `Uninterpreted`: a node without a diagnostic of its own; the head line's one diagnostic stands for the block (design 6.2) |
| first token neither keyword nor `ROLE.VERB` | `Broken` + `unknown-keyword` |
| a number the design refuses: integer with a leading zero, no digit on one side of the point | `Broken` + `number-invalid` |
| structural violations of 6.2 | `Broken` + one of `tab-in-indent` (once per file), `tab-in-line`, `space-not-ascii`, `quote-not-ascii`, `conflict-marker`, `indent-not-multiple`, `indent-jump`, `orphan-indent`, `child-not-allowed` |

Values typed in stage 1: decimal number, quantity (number and unit word, spaced or not; the unit is kept as written and not looked up), bare word. Every other value token (`0x`, `0b`, `_` separators, strings, `hex"…"`, `$` references, `+-`) is `ValueExpr::Unsupported` with its byte range; the line it sits on gets `not-supported-yet`.

Kinds fixed by design 6.9 keep their spelling (`orphan-indent`, `tab-in-line`, `unit-missing`, `unit-unknown`). The other names in this section are new **[OD-27]**.

### 2.2 Layer 2: `hbs_plan` accepts

| Parsed construct | Stage-1 plan |
|---|---|
| `uses` | binds the role: DUT profile has the role (`role-undeclared`), its type equals the `uses` type (`role-type-mismatch`), the registry has the type (`unresolved`, severity 풀리지 않음; two majors of one bare name: `type-ambiguous` **[OD-25]**), `needs` groups exist in the type (`group-missing`; the stage-1 type has none) |
| `test` with test-scope `setup`, body, `teardown` | `PlanTest` |
| file-scope `setup` / `teardown` | `not-supported-yet` |
| `Action` | `Invoke` node: verb exists in the role's type (`unresolved`); a primary value where the verb declares no primary parameter is `primary-undeclared` (no stage-1 verb declares one); arguments bound by name (`arg-unknown`, `arg-missing`, `arg-duplicate`); value type and dimension (`unit-missing`, `unit-unknown`, `dimension-mismatch`, `value-type`); a limit-bound literal against the role's binding (`limit-exceeded` with typed limit data, negative value `limit-negative`); a limit kind without a binding on the role, for a parameter or for a limit-bound field of a `requires_fresh` reading, is `limit-unbound` on the action token (ADR 0021: no default); a value below a rail `min` is accepted and noted on the node (`below_min`) |
| `Within` under an `Action`, no delay, not `full` | the node's window |
| a second `Within` under the same action; `Within` with delay or `full`, or at block position | `not-supported-yet` (design 6.5 allows them; order and interleaving of several windows arrive with contract 25) |
| `Expect` / `Always` inside a window | `Observer`; reading exists (`unresolved`), field exists (`field-unknown`), comparison type-checks, `==`/`!=` on a quantity is `eq-needs-tolerance`; an `Always` gets the warning `window-from-send` (design 6.5) |
| `Expect` outside a window | `Check` node (one read; design 6.6, levels only. The stage headline does not name it; the slice uses it for the proof that the output stayed off) |
| `Always` outside a window, empty window | `always-needs-window`, `empty-window` |
| `Wait` | `Wait` node, duration converted to whole ns (`duration-not-whole-ns`) |
| `About`, `Version` | no node |
| `Unsupported`, `Broken`, `Uninterpreted` | no node; the script diagnostics are carried into the plan's diagnostics |

A plan is runnable only when no diagnostic has severity error or 풀리지 않음. Warnings do not stop it; they are printed (contract 21). A file with zero tests is a runnable plan with zero tests. Static checks of design 5 that are outside this table (a line that energizes without a setting, windows shorter than the poll period, resources) arrive with contract 25 **[OD-43]**.

### 2.3 Layer 3: `hbs_engine` executes

- **Per test.** Enter, `setup` nodes, body nodes, `teardown` nodes, leave. Teardown runs once the test was entered, except after a lost port (below). A deadline for the whole teardown (design 6.7) is not in stage 1; every call has its own deadline.
- **Guard.** Every call the engine issues passes the guard, and the guard reads the declarations, not the plan node: it takes the role's type from the registry and the role's bindings from the DUT profile (both given to the engine). So a plan the planner got wrong, or a plan built around the planner, cannot switch a check off. Stage-1 checks, in order: effect class (`observe`, `setpoint`, `stimulate`, `energize`, `de_energize` are allowed on the simulated target; `destructive` and `unguarded` are refused with `effect_refused`, because their preconditions are outside the stage-1 subset); every limit-bound argument against the role's binding (`limit_refused`; a missing binding is `limit_unbound`); every `requires_fresh` reading by reading it now **[OD-29]**. The call for `on` is issued only when that read is `done`, every limit-bound field is present, fits its type and unit, has the origin the type declares, has a binding, and lies within it. Out of limits is `limit_refused` naming each field; anything else is `precondition_unverified` with its cause. A refused call produces no `Effect::Call`. Values below a rail minimum are allowed and noted (`below_min`) on the action line.
- **Window on an `Invoke`.** Judgment interval [s, d + T] with s the send instant and d the reply instant on the engine clock (design 6.5). Level observers are sampled by polling **[OD-12]**: a sample is asked at d, d + p, d + 2p, ... and at d + T, where p is the reading's `poll_period`; at each instant one read per undecided line in line order. Each sample has an evidence interval [asked, answered] on the engine clock. The rule is stated on intervals:
  - A sample counts as evidence for a pass only when its interval lies inside [s, d + T] (design 6.5).
  - Coverage is complete when the first sample was asked no later than s + p, every later sample was asked no later than p after the one before, and a sample was asked at d + T. `gap` is the longest of these distances, the stretch from s to the first sample included.
  - `expect`: 통과 at the first sample that holds and lies inside; 실패 at the window end when none held and coverage is complete; a holding sample that straddles the window end is 판정 불가(가장자리에 걸침); incomplete coverage is 판정 불가(관측 공백).
  - `always`: 실패 at the first sample inside the window that does not hold; a violating sample that straddles the end is 판정 불가(가장자리에 걸침); 통과 at the window end with complete coverage and at least two samples; one sample is 판정 불가(표본 부족); incomplete coverage is 판정 불가(관측 공백).
  - A sample whose origin is 알 수 없음 or 지령(미확인) makes the line 판정 불가(약한 근거) at once.
  - The window ends when all its lines are decided. With the twin, every interval is a point and s equals d, so the rule gives the timelines of section 1.3.
- **`Check`.** One read; 통과 or 실패 by the value; 판정 불가(약한 근거) by origin.
- **`Wait`.** Asks the host to reach `now + D`, records lateness. The engine never asks for a time equal to the current time.
- **What a verdict line records** (so that hand-written references and the engine agree):

  | Line and result | `evidence` | `value`, `origin` | `samples`, `gap` |
  |---|---|---|---|
  | `expect` in a window, 통과 | the interval of the sample that held | that sample's | samples taken so far; `gap` as above |
  | `expect` in a window, 실패 | from the first sample's start to the last sample's end | the last sample's | all; `gap` |
  | `always`, 통과 | from the first sample's start to the last sample's end | the last sample's value; the lowest origin among the samples | all; `gap` |
  | `always`, 실패 | the violating sample's interval | that sample's | samples taken so far; `gap` |
  | 판정 불가 | the span of the samples taken; absent with none | absent; `origin` present for 약한 근거 | taken; `gap` when a sample exists |
  | `expect` outside a window | the read's interval | the read's | 1; no `gap`, no `window` |
  | 미평가 | absent | absent | 0; no `gap` |

  A sample read is recorded as a `read` line with cause `window` and the step of the judging line that asked for it. The `t` of an action line is [send instant, reply instant].
- **Context decides the kind of result** (design 6.6). Body: a call or read that does not end `done` ends the body and makes the test 오류; a 실패 verdict stops the body (`on fail stop`) and remaining judging lines are recorded 미평가. Setup: anything that goes wrong, a judging line that does not pass included, ends setup and makes the test 오류 (준비 실패); the body is not run. Teardown: anything that goes wrong is 정리 실패; teardown continues and the verdict is not rewritten. Judging lines in setup and teardown never count as checks **[OD-35]**.
- **Safing at the end of a run [OD-9].** After the last test, for every opened role, first those that were energized in reverse order of their first `energize` call, then the others in open order: `Effect::Safe`, then one confirm read of the type's `safe.confirm`. The end state of each channel follows from the read, not from the adapter's word (HB-17, I15):

  | Confirm read | `commanded` reported true | `commanded` false, or the safe exchange did not end `done` |
  |---|---|---|
  | done, declared origin, condition holds | 확인됨 | 확인됨 |
  | done, declared origin, condition does not hold | 실패 | 실패 |
  | not usable (not `done`, lowered or weak origin, field missing, value unreadable) | 지령됨(확인 불가) | 알 수 없음 |

- **Lost port.** `Input::PortLost` ends the run: the engine first records the call that was outstanding (`unknown` with detail `reply_lost` or `deadline` when its request had been written, `not_sent` when not), then a `fault` line, leaves the test in progress with flow `port_lost` (its teardown cannot be sent and is not attempted), records end state 알 수 없음 for every channel of every opened role, and finishes with `RunEnd::PortLost` **[OD-31]**.
- **Zero tests.** `hbs_cli` never starts the simulator or the engine for a plan without tests. An engine given such a plan answers `Started` with `Finished(Completed)` and nothing else.
- The engine has no code path for constructs outside 2.2: the plan type cannot express them.

### 2.4 Condition grammar (shared with the simulation model and the twin)

One parser, `hbs_script::parse_condition`, three contexts.

```
cond    = operand ( OP value | "in" value ".." value )
operand = NAME "." NAME [ "." NAME ]        # role.reading[.field]
        | NAME                              # bare name
OP      = "==" | "!=" | "<" | "<=" | ">" | ">="
value   = NUMBER [ UNIT ] | WORD
```

| Context | Left operand allowed | Checked by |
|---|---|---|
| `.hbt` (`expect`, `always`) | `role.reading[.field]` | `hbs_plan` (bare name: `operand-not-allowed`) |
| simulation model `when` | `role.reading[.field]` | `hbs_bench::decode_sim_model` (syntax), `hbs_sim::World::new` (names) |
| type file `twin.*.when`, `safe.confirm` | bare name (a twin state variable; for `safe.confirm` a reading of the type) | `hbs_catalog::decode_type` |

Later contracts add to the same grammar: a source without a comparison ("occurs"), reading arguments, `contains`, `matches`, `call`, `$` operands, `+-` (contract 22). The parser returns `not-supported-yet` for those forms in stage 1; an operand kind that a context does not allow is that context's diagnostic, not a parse error.

## 3. Cross-crate vocabulary

### 3.1 Text (`hbs_text`, contract 13)

| Type | Meaning | Invariants |
|---|---|---|
| `ByteRange { start: usize, end: usize }` | half-open UTF-8 byte offsets into one document snapshot | `start <= end`; ranges produced by product code lie on character boundaries; a range is valid only for the snapshot it was produced from |
| `LineId` | identity of one physical line inside one `TextBuffer` | never derived from content; never reused in a buffer; survives edits that do not touch the line, and undo/redo (design 6.10, I2); not persistent across buffers or processes; has equality and hash, no order |
| `Revision` | edit state of one `TextBuffer` | strictly increasing in one buffer, also for undo and redo; not a content hash |
| `LineEnding` | `None`, `Lf`, `CrLf` | a lone CR is content, not an ending **[OD-19]** |
| `Line { id, number, range, content, ending }` | one physical line | `number` 1-based; `range` includes the ending; `content` excludes ending and, on line 1, the BOM |
| `Position { line, column }` | human position | both 1-based; column counts Unicode scalar values (design 6.9) |
| `TextDocument` | immutable snapshot: owned bytes, lines, BOM range | `as_bytes()` equals the parsed bytes exactly (I1); a freshly parsed document has the ids 1..n in line order |
| `Patch { range, text }` | one replacement | ranges of one `apply` call refer to the current snapshot and do not overlap |
| `TextBuffer` | one source, one bounded history | section 4, contract 13 |

### 3.2 Values and labels (`hbs_schema`, contract 14)

| Type | Meaning | Invariants |
|---|---|---|
| `Decimal` | exact decimal: `mantissa: i128`, `scale: u8` (value = mantissa / 10^scale) | no float anywhere; the scale as written is kept (`12.0` prints `12.0`); `==` is "same spelling" (same mantissa and scale); numeric comparison is `cmp_value`; arithmetic is checked, never rounds, and its result scale is fixed by rule (contract 14) |
| `Dimension` | `Voltage, Current, Power, Resistance, Frequency, Duration, Ratio` (`#[non_exhaustive]`) | temperature and data dimensions are left to a later contract **[OD-20]** |
| `Unit { symbol, dimension, factor: Decimal }` | one spelled unit | `factor` converts to the dimension's base unit by multiplication; symbols are ASCII and listed one by one (design 6.3), no prefix arithmetic |
| `UnitTable` | symbol to `Unit` | the product table is a constant; packs add units in contract 24/26 |
| `Quantity { value: Decimal, unit: Unit }` | a number with a unit | never unit-less; comparison only inside one dimension; conversion is exact or an error |
| `Name` | identifier `[A-Za-z_][A-Za-z0-9_]*`, case-sensitive (design 6.2) | validated on construction |
| `TypeName`, `TypeId { name, major }` | `supply`, `supply@1` | text form `name@major`; a dotted prefix (pack namespace) is accepted by the type, used from contract 24 |
| `ValueType` | `Quantity(Dimension)`, `Int`, `Bool`, `Text`, `Enum(Vec<Name>)` (`#[non_exhaustive]`) | `duration` is `Quantity(Duration)`; bytes, address, path, image, role arrive later **[OD-42]** |
| `Value` | `Quantity(Quantity)`, `Int(i128)`, `Bool(bool)`, `Text(String)`, `Word(Name)` (`#[non_exhaustive]`) | a value alone does not carry its `ValueType`; it is checked against a declared type |
| `EffectClass` | `Observe, Setpoint, Stimulate, Energize, DeEnergize, Destructive, Unguarded` | spellings `observe setpoint stimulate energize de_energize destructive unguarded` (design 2) |
| `Origin` (출처) | `Commanded, Acknowledged, CommandedUnconfirmed, SetpointReadback, Measured, Unknown` | spellings `commanded acknowledged commanded_unconfirmed setpoint_readback measured unknown`; `Unknown` and `CommandedUnconfirmed` are "weak" (`is_weak()`); `rank()` gives the order used for "an adapter may only lower" (HB-25) **[OD-15]** |
| `Source` (원천) | `Simulated`, `Bench` | spellings `simulated`, `bench`; written by the host only (HB-25) |
| `ClockName` | `Engine, Adapter, Device, Virtual` | spellings `engine adapter device virtual`; every time value travels with one |
| `Nanos(pub u64)` | a time on a named clock, ns | origin of the engine and virtual clock is the start of the run (0) |
| `TimeSpan { start: Nanos, end: Nanos }` | an interval both of whose ends are known (a window, the send-to-reply interval of a call) | `start <= end` |
| `TimeInterval { earliest: Option<Nanos>, latest: Nanos }` | when something happened, as a bound | `None` is "이른 쪽 경계 알 수 없음" (design 7), written `null`; an interval with an unknown earlier bound is never inside a window |
| `StepRef { input: Digest, line: u32, path: Vec<ScopeSeg> }` | names one plan node across processes and in the record (design 2 "단계 참조") | `input` is the digest of the file that holds the line; `line` is the 1-based physical line; text form of `path` in 3.10 |
| `ScopeSeg` | `File, Test(u32), Setup, Teardown` (`#[non_exhaustive]`) | `Test` is the 1-based ordinal of the test in its file; step, group, repeat segments arrive with contract 25 |
| `Verdict` | `Pass, Fail, Inconclusive(InconclusiveReason), NotEvaluated(NotEvaluatedReason), Error, Skipped(SkipReason), Aborted, NoVerdict` | spellings `pass fail inconclusive not_evaluated error skipped aborted no_verdict`; `NoVerdict` is never a pass; weight order `Aborted > Error > Fail > Inconclusive > Pass`, the other three carry no weight **[OD-14]** |
| `VerdictKind` | the eight words without their reasons | the record writes `verdict` and `reason` as two members; `Verdict::kind()`, `Verdict::from_parts(kind, reason)` |
| `InconclusiveReason` | `PausedInWindow, NoSample, EdgeStraddle, ObservationGap, TooFewSamples, WeakOrigin` (`#[non_exhaustive]`) | spellings `paused_in_window no_sample edge_straddle observation_gap too_few_samples weak_origin` (the six reasons design 6.5 and 6.7 name); stage 1 produces the last four |
| `NotEvaluatedReason` | `EarlierFailure, EarlierError` (`#[non_exhaustive]`) | spellings `earlier_failure earlier_error` |
| `SkipReason` | `NotApplicable, FeatureMissing` (`#[non_exhaustive]`) | spellings `not_applicable feature_missing` (design 6.7); stage 1 produces neither |
| `Digest` | opaque content digest, text form `sha256:<64 lowercase hex>` | pure code compares, stores and prints it; only `hbs_files` computes one (RS-8) |
| `LimitNote { limit, limit_kind, bound, got, from }` | one value against one limit: the limit's name (`rail.vbat.max`), its kind, the bound, the value, where the value came from (`arg:<name>` or `role.reading.field`) | used by the static diagnostic, the run-time refusal and the below-minimum note, so all three name the limit and its source the same way (design 7, HB-12) |
| `Detail { kind: String, text: Option<String> }` | what the other side said, kept as written | `kind` is a spelling from the wire or a fixed host word; `text` is a raw excerpt; never interpreted downstream (FB-2) |
| `Diagnostic { severity, layer, kind, range, message, data }` | one finding on one byte range of one document | `kind` is a fixed name (`DiagnosticKind(&'static str)`); `severity` is `Error`, `Warning`, `Unresolved` (spellings `error warning unresolved`); `layer` is `Syntax`, `Structure`, `Binding` (spellings `syntax structure binding`); `data` is `None` or `Limit(LimitNote)`; equality ignores `message`, so tests and reference plans compare kind, range and data, never wording |
| `Tree`, `TreeTable`, `TreeEntry`, `TreeValue` | a decoded TOML document as tables, arrays and scalars with the byte range of every key and value **[OD-22]** | scalars: `Text(String)`, `Integer(i128)`, `Bool(bool)`, `Other { raw: String }` (floats, dates: kept as written, never converted); key order of the file is kept; a `Tree` never has two equal keys in one table; one range rule per TOML construct (contract 14) |

### 3.3 Registry and type model (`hbs_catalog`, contract 17)

| Type | Meaning | Invariants |
|---|---|---|
| `DeviceType { id, per_channel, safe, limit_kinds, verbs, readings, twin }` | one type file, typed | verb and reading names are unique across both lists **[OD-2]**; every `limit` of a parameter or field is in `limit_kinds`; every `requires_fresh` entry names a reading |
| `Verb { name, effect, params, requires_fresh }` | one action | |
| `Param { name, value_type, limit: Option<Name>, required }` | one named argument | stage 1: every parameter is required; the type-file subset has no key that declares a primary (unnamed) parameter |
| `Reading { name, class, origin, fields, poll_period }` | one reading | `class` is `Level` or `Event`; `origin` is the ceiling; a single-valued reading has one field with the reading's own name; `poll_period` is required for levels |
| `ReadingField { name, value_type, unit: Option<Unit>, limit: Option<Name> }` | one value of a reading | `unit` is the unit the reading reports in |
| `SafeState { verb, confirm: Condition }` | how safing reaches and confirms the safe state | `confirm` refers to a reading of the same type |
| `Twin { state, inputs, verbs, readings }` | the data twin | section 1.2; every name used by a twin entry is declared |
| `Registry` | immutable set of types and the unit table | at most one type per `TypeId`; lookup by bare name answers `Found`, `Missing` or `Ambiguous` (two majors) **[OD-25]** |

### 3.4 Bench-side model (`hbs_bench`, contract 16)

| Type | Meaning | Invariants |
|---|---|---|
| `DutProfile { name, sim, rails, roles }` | stage-1 subset of `*.dut.toml` | names unique per table. The rule "the name equals the file name without `.dut.toml`" (design 14) is checked by the process that was given the user's path, not by one that reads a stored copy |
| `Rail { name, nominal, min, max, max_current }` | a supply rail | voltages in `Voltage`, `max_current` in `Current`; `min <= nominal <= max` |
| `Role { name, type_name, needs, feeds }` | a logical device | `feeds` names a rail of the profile |
| `LimitBinding { kind, min: Option<Quantity>, max: Quantity, origin: String, min_origin: Option<String> }` | the limit one role has for one limit kind | `origin` is the TOML path that set the maximum (`rail.vbat.max`), `min_origin` the path of the minimum (`rail.vbat.min`); both name the limit in refusals and notes (design 7); `min` is advisory (below it is allowed and noted) |
| `SimModel { initial, rules }` | stage-1 subset of `*.sim.toml` | |
| `Rule { when: Vec<Condition>, after: Nanos, effects: Vec<RuleEffect> }` | one DUT rule | `RuleEffect` stage 1: `Draw { role, input, value: Quantity }` (`#[non_exhaustive]`; `emit` arrives with contract 24) |
| `InitialState { role, values: Vec<(Name, Value)> }` | start state of one role's twin **[OD-4]** | |

### 3.5 Plan IR (`hbs_plan`, contract 43)

| Type | Meaning | Invariants |
|---|---|---|
| `SourceMap { line: LineId, range: ByteRange }` | back-reference of a node into the document snapshot the plan was built from | valid for that snapshot only (I3) |
| `Plan` | the deterministic lowering: roles, tests, diagnostics | fields are private and read through accessors; no public function takes plan parts back, so a plan cannot be assembled or changed outside `hbs_plan`; equal inputs give equal plans; no map with unspecified order inside |
| `RunnablePlan` | a plan that passed preflight | only `Plan::into_runnable` and `hbs_plan::fixtures` construct it. It is not the guard's authority: the guard reads the declarations (2.3) |
| `PlanRole { role, type_id, safe: PlanSafe }` | a bound role | `PlanSafe { verb, effect, confirm: Observation }` is the type's `safe` entry lowered for this role (the engine does not infer the safe verb or the confirm reading from names) |
| `PlanTest { step, source, title, setup, body, teardown }` | one test | three `Vec<PlanNode>` |
| `PlanNode { step, source, kind }` | one executable line | `PlanNodeKind`: `Invoke(Invoke)`, `Wait { duration: Nanos }`, `Check(Observation)` (`#[non_exhaustive]`) |
| `Invoke { role, verb, args, below_min: Vec<LimitNote>, window: Option<PlanWindow> }` | one action as written and bound | `below_min` is what the static check saw, for display; the guard computes its own |
| `PlanWindow { step, source, length: Nanos, observers }` | the window attached to its `Invoke` | |
| `Observer { step, source, mode, observation }` | one judging line in a window | `mode`: `Expect`, `Always` |
| `Observation { role, reading, field, poll_period: Nanos, test }` | what is read and how it is judged | `test`: `Compare { op, value }` or `InRange { low, high }`; operands already converted to `Value` |

### 3.6 Engine boundary (`hbs_engine`, contract 21)

The engine is a state machine without IO, clock or threads: the host feeds inputs with their time stamps and performs the effects **[OD-1]**.

| Type | Meaning | Invariants |
|---|---|---|
| `RunTarget` | `Simulated` (`#[non_exhaustive]`) | `Bench` is added by the commit that passes the stage-3 gate (HB-22); stage-1 code cannot express a bench run. `RunTarget::source()` is the one place a target becomes a `Source`: the header, the record store and every line take the label from it |
| `CheckedCall` | a device call that passed the guard | no public constructor, no `Clone`, no `Default`, no fixture; private fields; created only in the engine's guard module; consumed by `into_parts(self)`. One checked call can become one request, once (I7) |
| `CallParts { serial, role, member, kind, args, effect, cause, step }` | the content of a checked call, for encoding | plain data. Holding one is no permission to send: the link's only entry for a device call takes a `CheckedCall` (contract 21) |
| `CallKind`, `CallCause` | `Verb`, `Reading`; `Line`, `Window`, `Precondition`, `SafeConfirm` | |
| `CallSerial(u64)` | identity of one call inside one run | strictly increasing; text form `c<n>` is the wire `call` |
| `OpenedRole { role, channels: Vec<String> }` | what the host opened for a role | channel identity is host knowledge; the engine learns it here and writes it into the safe plan and the end states |
| `Effect` | what the host must do next | `Call { call: CheckedCall, deadline_ms }`, `StoreSafePlan { role, revision, entries }`, `Safe { role }`, `WaitUntil { at }`, `Record(EventBody)`, `Finished(RunEnd)` (`#[non_exhaustive]`; not `Clone`); effects of one step are performed in order; at most one `Call`, `StoreSafePlan`, `Safe` or `WaitUntil` is outstanding at a time in stage 1 |
| `Input` | what the host reports | `Started { now, opened }`, `Reply { serial, reply: CallReply, at: TimeSpan }`, `SafePlanResult { role, revision, outcome: ExchangeOutcome }`, `SafeResult { role, outcome: ExchangeOutcome, channels: Vec<SafeChannelResult>, at: TimeSpan }`, `TimeReached { now }`, `PortLost { detail: Detail, now, outstanding: Outstanding }` (`#[non_exhaustive]`). `PortLost` takes the place of the answer to the effect that was outstanding; `Outstanding` is `None`, `NotWritten` or `Written(UnknownCause)` (what the host knows about that request: never written, or written and then the connection ended, `ReplyLost`, or the limit passed, `Deadline`) |
| `CallReply` | result of one call as the host saw it | `Done { values: Vec<Observed> }`, `DeviceRejected { detail }` (the device answered with a refusal), `Failed { detail }`, `AdapterRejected { detail }` (refused before the device was touched), `NotSent { detail }`, `Unknown { cause: UnknownCause, detail }` (I7) |
| `UnknownCause` | why the result is not known | `Deadline`, `ReplyLost`, `AdapterSaidUnknown`, `Io`, `NotUnderstood` (ER-3 keeps a passed deadline and a lost reply apart) |
| `ExchangeOutcome` | result of a safe-plan store or a safe request | `Done`, `AdapterRejected { detail }`, `NotSent { detail }`, `Unknown { cause, detail }` |
| `SafeChannelResult { channel, commanded: Option<bool> }` | what the adapter said about one channel | `None` when the reply did not say |
| `Observed { name, value: Value, origin: Origin, t: TimeInterval, clock: ClockName }` | one returned value | the host has already checked it against the declared type and the origin ceiling; `t` and `clock` are what the adapter reported, recorded and not used for judging (design 7) |
| `RunEnd` | `Completed`, `PortLost` | |

The injected clock is the `now` and `at` values of the inputs: the engine never reads time. The device port is the pair `Effect::Call` / `Input::Reply`. Contract 32 (stage 3) widens `Input` and `Effect` (control, events, parallel safing); it does not change the driving model.

### 3.7 Record model (`hbs_record`, contract 19)

| Type | Meaning | Invariants |
|---|---|---|
| `Event { n: u64, source: Source, body: EventBody }` | one record line | `n` counts from 0 without gaps; assigned by the writer; every line of one record has the header's target as its `source` (I13) |
| `EventBody` | `Header, Refused, Fault, SafePlan, Enter, Leave, Action, Read, Wait, Verdict, Safe, EndState, Tail` (`#[non_exhaustive]`) | shapes in 3.10; the engine emits all but `Header`, `Refused`, `Tail` and the host's own faults |
| `RunResult { complete, refused, faults, source, tests, end_states }` | the fold of one record | `complete` is false without a tail (미완); nothing in it is stored in the record |
| `TestResult { step, title, verdict, checks, setup_failed, cleanup_failed, lines }` | one test | `checks` counts the weighted verdict lines of the body; `verdict` is `NoVerdict` when the test ran to its end with `checks == 0` |
| `ExitCode` | `Clean = 0, Failed = 1, Errored = 2, NothingRan = 3, Unconfirmed = 4` | design 7 |

Fold rules (design 6.6, 6.7, 7; **[OD-14]**, **[OD-35]**):

1. The context of a line is read from its `step.path`: a `setup` segment, a `teardown` segment, or neither (body).
2. Body: the test's verdict is the heaviest of the body's verdict lines, and `Error` for any body action or read whose outcome is not `done`.
3. Setup: an action or read that is not `done`, or a verdict line that is not `pass`, makes the test `Error` and sets `setup_failed`. Teardown: the same things set `cleanup_failed` and nothing else.
4. A test whose `leave` has flow `port_lost`, or that was entered and never left, is `Error`.
5. Exit code, first match: 4 when the record is incomplete; 2 when the run was refused, has a `fault` line, has a test that is `Error` or `Aborted`, or has an end state other than `confirmed` **[OD-34]**; 1 when a test is `Fail` or `Inconclusive`; 3 when no test was entered; else 0 (`NoVerdict` tests included; the words never call them passed).
6. A line whose `source` differs from the header's target is a fold error, not a result.

### 3.8 Protocol bundle A (`hbs_wire`, contract 18)

Transport: `hbs_rpc` line JSON-RPC 2.0 over the child's stdio. Requests go from the host to the adapter; bundle A has no adapter-to-host message. Numbers that are quantities travel as decimal strings; times, counts and deadlines are JSON integers. Field order of `params` and `result` is the order of this table (the reference transcripts are byte-exact).

| Method | `params` | `result` |
|---|---|---|
| `initialize` | `protocol` (1), `host` {`name`, `version`}, `manifest_sha256` | `protocol`, `adapter` {`name`, `version`}, `manifest_sha256` |
| `device.open` | `instance`, `driver`, `address`, `unit`?, `settings` (object), `target`?, `mode` (`normal` \| `safe_only`), `deadline_ms` | `device`, `identity` (object \| null), `endpoints` [{`id`, `type`, `groups`, `channels`, `ratings`}], `sent` (array of hex strings) |
| `device.safe_plan` | `device`, `revision`, `plan` [{`endpoint`, `channel`, `target`, `delay_ms`, `grace_ms`}] | `stored` (the revision) |
| `device.invoke` | `device`, `endpoint`, `call`, `verb`, `channel`?, `args` {name: {`value`, `unit`?}}, `deadline_ms` | `outcome` (`done` \| `rejected` \| `failed`), `values` {name: {`value`, `unit`?, `origin`, `t` [ns \| null, ns], `clock`}} |
| `device.safe` | `device`, `deadline_ms` | `channels` [{`endpoint`, `channel`, `commanded` (bool)}] |
| `device.close` | `device` | `{}` |
| `shutdown` | `{}` | `{}` |
| `sim.advance` (simulator host only) | `to_ns` | `delivered_through_ns` |
| error reply (any method) | | JSON-RPC `error` = {`code`, `message`, `data` {`kind`, `detail`?}} |

- A level reading is read with `device.invoke` whose `verb` is the reading's name; the reply's `values` holds one entry per field **[OD-2]**.
- A value is decoded against the declared `ValueType`: quantity = decimal string plus `unit`; integer = decimal string; enumeration word and text = string; bool = JSON bool.
- Error replies **[OD-16]**: `kind` is one of `not_sent rejected outcome_unknown io unsupported out_of_range` (design 4). `code` is fixed per kind (1 to 6 in that order) and `message` is the kind's spelling, so error lines are byte-exact and nothing reads meaning from free text; `detail` carries the free text. Error `rejected` means refused before the device was touched; outcome `rejected` means the device answered with a refusal.
- Nothing received is dropped or guessed. An unknown `kind`, `outcome`, `origin`, `clock` or `mode` spelling is kept as `Known::Unrecognized(raw)`; an unknown field in a known object is reported by name (`unknown_fields`); a value that does not fit its declared type is a fault that carries the raw text. Contract 21 fixes what the host makes of each: in stage 1 every one of them is "not understood" and the call's result is 알 수 없음 with the raw text recorded **[OD-41]**.
- Safe plan **[OD-33]**: `target` is the name of the verb that reaches the safe state as the type (and later the role) declares it; `delay_ms` counts from the start of the plan's execution; `grace_ms` is how long an uninterruptible action in progress may go on first; `revision` rises by one per stored plan of a device, and a revision not above the stored one is error `out_of_range`.
- Not in bundle A: `device.subscribe`, `device.mark`, `device.credit`, `device.event`, `through_ns` (B); `driver.discover`, control and debug (C); `command.run`, `host.*` (D). `device.cancel`, `device.kick`, `device.health` and `log` are not assigned by the design **[OD-17]**.
- Simulated session profile **[OD-5]**: one `device.open` per plan role, `instance` = role name, `driver` = `sim`, `address` = `sim:<role>`, `settings` = `{}`, `mode` = `normal`; the reply has `device` = `d<k>` (k from 1 in open order), `identity` = null, one endpoint {`id`: `twin`, `type`: the type id, `groups`: [], `channels`: [`1`], `ratings`: {}}, `sent` = []. Every later call uses `endpoint` = `twin`, `channel` = `1`. `manifest_sha256` is the hex part of the registry digest (3.11) on both sides. Fixed strings **[OD-40]**: `host.name` = `hbs`, `adapter.name` = `hbs-sim`; every `deadline_ms` is the engine constant `CALL_DEADLINE_MS`.
- Order of a stage-1 simulated run: `initialize`; per role `device.open`; per role `device.safe_plan` (revision 1, one entry per channel, `target` = the type's safe verb, delays 0); the test calls (`device.invoke`, `sim.advance`); the safing of 2.3 (`device.safe`, confirm read per role); per role `device.close`; `shutdown` **[OD-9]**.
- Message classes for the `hbs_rpc` lanes (contract 20): `device.safe` urgent; everything else normal in bundle A.

### 3.9 Wire field names and `tools\policy\wire-fields.txt`

The scan fails on any Rust string literal outside `crates\hbs_wire\` that equals a listed name or holds it as a quoted key. Today's workspace already has such literals for `id`, `name`, `version`, `type`, `error`, `value`, `path`, `mode`, `n`, `end`, `args`, `call`, `run`, `title`, `window`, `late`, `fault`; the stage-1 crates add script keywords (`in`, `step`, `call`), TOML keys (`type`, `unit`, `verb`, `limit`, `origin`, `role`, `target`, `state`) and enumeration spellings (`commanded`, `error`, `precondition`, `done`). So only distinctive names can be listed **[OD-10]**.

Complete field names of bundle A and the record core:

- Device protocol: `protocol host name version manifest_sha256 adapter instance driver address unit settings target mode deadline_ms device identity endpoints id type groups channels ratings sent revision plan endpoint channel delay_ms grace_ms stored call verb args value outcome values origin t clock commanded to_ns delivered_through_ns code message data kind detail`
- Record: `k n source record protocol tool name version run started_utc target clock checked dut in sim_model registry input_digest inputs kind path roles role type driver flags stage diagnostics line column range severity layer exceeded step scope title at flow verb args t outcome error refusal precondition below_min limit limit_kind bound got from reading cause detail text values value unit origin late mode window evidence samples gap verdict reason revision plan channel delay_ms grace_ms channels commanded state`

Listed in `wire-fields.txt` in stage 1 (16 names): `manifest_sha256 deadline_ms delay_ms grace_ms to_ns delivered_through_ns started_utc input_digest sim_model limit_kind endpoints ratings stored refusal below_min exceeded`. No enumeration spelling of a pure crate may equal a listed name (this is why the record's outcome words do not include `stored`). All other names are in `hbs_wire` only by review (DR-5) until the scan can tell field names from other literals.

### 3.10 Record lines (`run.jsonl`)

One JSON object per line, LF, UTF-8, no BOM, no spaces, keys in the order written here: `k`, `n`, the members of the table, and `source` last (the order of the action line printed in design 14). A member marked `?` is absent when it has nothing to say; no member is written as 0, false or an empty string in place of "nothing". A line with any time member has `clock`. Simulated runs write `"source":"simulated"` on every line and `"clock":"virtual"` on every line with a time (I13) **[OD-13]**. `step` is `{"in":"sha256:…","line":N,"path":[…]}`; path segments are `"file"`, `"test:<k>"`, `"setup"`, `"teardown"` (body lines have no third segment, design 14). A quantity is `{"value":"<decimal>","unit":"<symbol>"}`; a word is `{"value":"<word>"}`. An interval is `[ns, ns]`; where the earlier bound may be unknown it is `[null, ns]`. A limit entry is {`limit`, `limit_kind`, `bound`, `got`, `from`}. A detail is {`kind`, `text`?}.

| `k` | Members between `n` and `source` | Notes |
|---|---|---|
| `header` | `record` (1), `protocol` (1), `tool` {`name`, `version`}, `run`, `started_utc`, `target`, `clock`, `checked`, `dut` {`name`, `in`}, `sim_model` ({`in`} \| null), `registry`, `input_digest`, `inputs` [{`kind`, `path`, `in`}], `roles` [{`role`, `type`, `source`, `driver`}], `flags` | `n` is 0. `tool.name` is `hbs`. `checked` is `["test","plan","engine"]` for a simulated run (design 7: "기록 머리가 그렇게 적는다"). `sim_model` null means "DUT 모델 없음". `driver` is null in a simulated run. `inputs[].kind` is `test`, `dut`, `sim`, `type`; test files in command-line order. `flags` is `[]` in stage 1 |
| `refused` | `stage` (`preflight`), `diagnostics` [{`in`, `line`, `column`, `range` [start, end], `severity`, `layer`, `kind`, `exceeded`? (a limit entry)}] | only after a header, only before the tail; the refusing diagnostics (error and 풀리지 않음); no message text |
| `fault` | `kind` (`launch_failed` \| `handshake_failed` \| `open_failed` \| `port_lost` \| `sim_not_exited`), `detail`?, `at`?, `clock`? | a fault of the run, not of a test **[OD-31]**; `at` when the engine clock was running |
| `safe_plan` | `role`, `revision`, `plan` [{`channel`, `target`, `delay_ms`, `grace_ms`}], `outcome` (`done` \| `adapter_rejected` \| `not_sent` \| `unknown`), `detail`? | one per role after open |
| `enter` | `step`, `scope` (`test`), `title`, `at`, `clock` | stage 1 emits scopes of kind `test` only |
| `leave` | `step`, `scope`, `flow` (`ran_to_end` \| `stopped_on_fail` \| `stopped_on_error` \| `port_lost`), `at`, `clock` | `flow` says why the body ended; it is not a verdict |
| `action` | `step`, `verb` (`role.verb`), `args`? {name: quantity or word}, `t`?, `clock`?, `outcome` (`done` \| `device_rejected` \| `adapter_rejected` \| `failed` \| `unknown` \| `not_sent` \| `refused`), `error`? (`limit_refused` \| `limit_unbound` \| `precondition_unverified` \| `effect_refused`), `refusal`? [limit entries], `precondition`? {`reading`, `cause`}, `below_min`? [limit entries], `detail`? | `args` absent for an action without arguments; `t` present when the request was written; `error` only with `refused`; `refusal` with `limit_refused` (limit entries) and with `limit_unbound` (entries {`limit_kind`, `from`}); `precondition` with `precondition_unverified`; `effect_refused` names the effect class in `detail`; `detail` for `device_rejected`, `adapter_rejected`, `failed`, `not_sent` and `unknown` (for `unknown` its `kind` is the cause: `deadline`, `reply_lost`, `outcome_unknown`, `io`, `not_understood`) |
| `read` | `step`? (absent for `safe_confirm`), `reading` (`role.reading`), `cause` (`line` \| `window` \| `precondition` \| `safe_confirm`), `t`?, `clock`?, `outcome` (as `action`, without `refused`), `values`? {field: quantity or word plus `origin`, `t` [ns \| null, ns], `clock`}, `detail`? | every engine read is recorded, samples included; `t` is the engine-clock interval of the exchange; each value keeps the time and clock the adapter reported (design 7) |
| `wait` | `step`, `t`, `clock`, `late` | `late` is ns past the lower bound |
| `verdict` | `step`, `mode` (`expect` \| `always`), `window`? [ns, ns], `evidence`? [ns \| null, ns], `clock`?, `value`?, `origin`?, `samples`, `gap`?, `verdict`, `reason`? | member rules in the table of 2.3; `reason` for `inconclusive`, `not_evaluated` and `skipped` |
| `safe` | `role`, `t`?, `clock`?, `outcome` (as `safe_plan`), `channels` [{`channel`, `commanded` (true \| false \| null)}], `detail`? | from `device.safe`; `commanded` null when the reply did not say |
| `end_state` | `role`, `channel`, `state` (`confirmed` \| `commanded` \| `failed` \| `unknown`) | design 7 "끝 상태표"; the table of 2.3 |
| `tail` | (none) | last line; a record without it is 미완 |

Header fields to mask when a record is compared with a reference (TS-15): `tool.version`, `run`, `started_utc`, `inputs[].path`. Nothing else. The reference files hold the literal string `*` at these four places.

Design 14 prints two record lines of a bench run. This table keeps the action line's member order. It differs from the printed verdict line by adding `clock` and `source` (the same chapter says every line carries the source, and honesty rule 4 gives every time a clock) and `value`; the lead amends the example in the same change **[OD-13]**.

### 3.11 Input digest

- File digest: `sha256:` plus 64 lowercase hex digits of the exact file bytes.
- Registry digest: SHA-256 of the UTF-8 text made of one line `type <type id> <file digest>` plus LF per loaded type file, the lines sorted by their bytes.
- Run input digest: SHA-256 of the lines `test <file digest>` (one per test file, in command-line order), `dut <file digest>`, `sim <file digest>` (absent without a model), `registry <registry digest>`, each plus LF, in this order. Stage 1 accepts one test file; the rule for several is fixed now because the header's `inputs` and this digest are compared between processes later (HB-20).
- Only `hbs_files` computes them (`sha2`). The pure layer receives `Digest` values. Paths are not part of any digest.

### 3.12 Virtual time rule (contract 18)

1. The virtual clock belongs to the engine. It starts at 0 when `hbs-sim.exe` starts and moves only by `sim.advance`.
2. `to_ns` is absolute and not below the current virtual time; a lower value is the error `out_of_range` and changes nothing. The host sends no `sim.advance` for a step of zero.
3. Before replying, the simulator applies every rule activation and removal with a time up to and including `to_ns`, in time order; `delivered_through_ns` equals `to_ns`. (Bundle B adds: every event up to `to_ns` is delivered before the reply.)
4. `device.invoke` does not move time. Its values are stamped `t` = [now, now], `clock` = `virtual`.
5. In a simulated run the engine clock is the virtual clock: the host turns `Effect::WaitUntil { at }` into one `sim.advance { to_ns: at }` and answers `Input::TimeReached { now: at }` after the reply. The host never sleeps for test time.
6. `deadline_ms` is measured by the adapter in real time from the receipt of the request. The twin never waits, so it never expires inside `hbs-sim.exe`. What bounds a call in a simulated run is the liveness of the simulator, watched by the host in real time: a reply that does not arrive within the host limit `sim_reply` is `Input::PortLost`. The limit is a constant of `hbs_cli` with its reason (ST-3) **[OD-40]**.
7. Equal inputs and equal request order give byte-equal replies. The simulator uses no wall clock and no randomness.

## 4. Per contract

Legend for signatures: `// S` = the skeleton body returns the stage stub (C-1); `// real` = a small total function delivered working by the contract unit with its test; no mark = plain data, real body. Std trait impls the wave adds are named in comments. Derives are `Clone, Debug, PartialEq, Eq` unless noted (`Effect` and `CheckedCall` are not `Clone`). "Deps" is checked against `tools\policy\layers.json`.

### Contract 13: `hbs_text` surface and id guarantees

- **Crate:** `hbs_text` (pure, tier 1). **Deps:** none. Dev: `proptest`.
- **Purpose in stage 1:** owns the bytes of every `.hbt` the engine runs and every document the workspace edits; gives lines stable ids for the script, the plan's source map and the editor.

```rust
pub struct ByteRange { pub start: usize, pub end: usize }                  // + Copy, Hash
pub struct LineId(u64);                                                     // + Copy, Hash; no order; no public constructor
pub struct Revision(u64);                                                   // + Copy, Ord, Hash
pub enum LineEnding { None, Lf, CrLf }                                      // + Copy
pub struct Line { pub id: LineId, pub number: usize, pub range: ByteRange, pub content: ByteRange, pub ending: LineEnding }
pub struct Position { pub line: usize, pub column: usize }
pub enum TextError { InvalidUtf8 { valid_up_to: usize, error_len: Option<usize> }, NotInThisStage }
pub struct TextDocument { /* private */ }
impl TextDocument {
    pub fn parse(bytes: &[u8]) -> Result<TextDocument, TextError>;          // S
    pub fn as_bytes(&self) -> &[u8];
    pub fn as_str(&self) -> &str;
    pub fn bom(&self) -> Option<ByteRange>;
    pub fn lines(&self) -> &[Line];
    pub fn text(&self, range: ByteRange) -> Option<&str>;
    pub fn line(&self, id: LineId) -> Option<&Line>;                        // real
    pub fn position(&self, offset: usize) -> Option<Position>;              // real
}
pub struct Patch { pub range: ByteRange, pub text: String }
pub struct EditOutcome { pub changed: bool, pub revision: Revision }
pub enum EditError { InvalidRange(ByteRange), Overlap { first: ByteRange, second: ByteRange }, Exhausted, NotInThisStage }
pub const HISTORY_LIMIT: usize = 200;                                       // steps        [OD-19]
pub const HISTORY_BYTES: usize = 64 * 1024 * 1024;                          // snapshot bytes kept, whichever limit is reached first
pub struct TextBuffer { /* private */ }
impl TextBuffer {
    pub fn new(document: TextDocument) -> TextBuffer;
    pub fn snapshot(&self) -> std::sync::Arc<TextDocument>;
    pub fn revision(&self) -> Revision;
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;
    pub fn apply(&mut self, patches: &[Patch]) -> Result<EditOutcome, EditError>;   // S
    pub fn undo(&mut self) -> Result<EditOutcome, EditError>;                        // S
    pub fn redo(&mut self) -> Result<EditOutcome, EditError>;                        // S
}
```

- **Guarantees the document states:**
  1. `parse(b)?.as_bytes() == b` for every UTF-8 input; non-UTF-8 is the only content error. A freshly parsed document has the ids 1..n in line order, so `fixtures::document_lf(t) == TextDocument::parse(t.as_bytes())` for LF text.
  2. `apply` changes exactly the patched bytes; all patches of one call are one history step.
  3. Id rules. A line is *touched* by a patch when the patch range intersects the line's range, or ends at the line's start and removes the line ending before it (so the line is joined to the one above). An untouched line keeps its id. A patch inside one line keeps that line's id. When a patch replaces or joins several lines, the first resulting line keeps the id of the first affected line and every further resulting line gets a fresh id. A line removed or joined away loses its id; only `undo` brings it back. `undo` and `redo` restore the snapshot together with its ids.
  4. An `apply` that changes no byte creates no revision and keeps redo.
  5. History holds at most `HISTORY_LIMIT` steps and at most `HISTORY_BYTES` of snapshot data; the oldest step is dropped first; a changing `apply` clears redo.
  6. Snapshots are immutable and cheap to share.
- **Callers must not assume:** an id or revision means anything in another buffer or process; ids of a document that was edited are 1..n; `Line::number` survives an edit; a `ByteRange` is valid for another snapshot.
- **What the document lists against the pre-pivot core** (so the wave author migrates and does not copy): ids are on every physical line; a lone CR is content; history is bounded; overlapping patches are their own error; the row, cell and parameter vocabulary, the tabular dialect, form edits, row moves and the diff are not part of this crate's stage-1 surface. The document names these by kind, without the old identifiers.
- **Left for later:** line diff and per-hunk apply (design 11 names them for this crate; no listed contract widens `hbs_text`, proposal: contract 27, **[OD-19]**); comment and blank-line ownership (a script matter, contract 22).
- **Fixtures:** `hbs_text::fixtures::document_lf(text: &str) -> TextDocument` (hand builder for LF-only text without BOM; ids are 1..n in line order; this is how a downstream fixture gets a `TextDocument`). No data files: byte-important cases (BOM, CRLF, mixed endings, no final newline, Hangul, astral characters) are built from byte literals in the tests (TS-8).
- **Wave package closes:** ACC-1.1: property tests for arbitrary UTF-8 round trip, edit locality, id stability over edits and undo (migrated), and the history bound (new: the pre-pivot core had none). Raw material: the pre-pivot text core's patch-and-reattach algorithm and its property tests.

### Contract 14: units and values (`hbs_schema`)

- **Crate:** `hbs_schema` (pure, tier 2). **Deps:** `hbs_text` (for `ByteRange`). Dev: `proptest`.
- **Purpose in stage 1:** the shared words of every other crate (3.2), the product unit table, the diagnostic shape, the step reference, the ranged data tree.

```rust
#[derive(Copy, Hash)] pub struct Decimal { /* mantissa: i128, scale: u8 */ }   // `==` is "same mantissa and scale"; no Ord
pub enum DecimalError { Syntax { at: usize }, TooPrecise, Overflow, Inexact, NotInThisStage }
impl Decimal {
    pub const MAX_SCALE: u8 = 30;
    pub fn from_parts(mantissa: i128, scale: u8) -> Option<Decimal>;
    pub fn mantissa(&self) -> i128;
    pub fn scale(&self) -> u8;
    pub fn parse(text: &str) -> Result<Decimal, DecimalError>;                             // S
    pub fn cmp_value(&self, other: &Decimal) -> std::cmp::Ordering;                        // real (numeric, total, cannot overflow)
    pub fn checked_add(&self, other: &Decimal) -> Result<Decimal, DecimalError>;           // S
    pub fn checked_sub(&self, other: &Decimal) -> Result<Decimal, DecimalError>;           // S
    pub fn checked_mul(&self, other: &Decimal) -> Result<Decimal, DecimalError>;           // S
    pub fn checked_div(&self, other: &Decimal) -> Result<Decimal, DecimalError>;           // S  (Inexact when it does not terminate)
}
// wave: impl Display for Decimal (optional '-', digits, and when scale > 0 a '.' and exactly `scale` digits)

#[non_exhaustive] #[derive(Copy, Hash)] pub enum Dimension { Voltage, Current, Power, Resistance, Frequency, Duration, Ratio }
pub struct Unit { pub symbol: String, pub dimension: Dimension, pub factor: Decimal }
pub struct UnitTable { /* private */ }
impl UnitTable { pub fn product() -> UnitTable; pub fn units(&self) -> &[Unit]; pub fn lookup(&self, symbol: &str) -> Option<&Unit>; }
pub struct Quantity { pub value: Decimal, pub unit: Unit }
pub enum QuantityError { DimensionMismatch { left: Dimension, right: Dimension }, Number(DecimalError), NotInThisStage }
pub enum QuantityParseError { Number(DecimalError), UnitMissing, UnitUnknown { symbol: String }, Trailing { at: usize }, NotInThisStage }
impl Quantity {
    pub fn parse(text: &str, units: &UnitTable) -> Result<Quantity, QuantityParseError>;   // S  ("12 V" and "12V")
    pub fn to_base(&self) -> Result<Decimal, QuantityError>;                                // S
    pub fn compare(&self, other: &Quantity) -> Result<std::cmp::Ordering, QuantityError>;  // S
    pub fn convert(&self, to: &Unit) -> Result<Quantity, QuantityError>;                    // S
    pub fn checked_add(&self, other: &Quantity) -> Result<Quantity, QuantityError>;         // S  (result in self's unit)
    pub fn checked_sub(&self, other: &Quantity) -> Result<Quantity, QuantityError>;         // S
    pub fn to_nanos(&self) -> Result<Nanos, QuantityError>;                                 // S  (Duration only; Inexact below 1 ns)
}
// wave: impl Display for Quantity ("<decimal> <symbol>", the spaced standard form of design 6.3)

#[derive(Hash, PartialOrd, Ord)] pub struct Name(String);
impl Name { pub fn new(text: &str) -> Option<Name>; pub fn as_str(&self) -> &str; }
#[derive(Hash, PartialOrd, Ord)] pub struct TypeName(String);                               // names joined by dots
impl TypeName { pub fn new(text: &str) -> Option<TypeName>; pub fn as_str(&self) -> &str; }
#[derive(Hash, PartialOrd, Ord)] pub struct TypeId { pub name: TypeName, pub major: u32 }
impl TypeId { pub fn parse(text: &str) -> Option<TypeId>; }                                 // real
// wave: impl Display for TypeId

#[non_exhaustive] pub enum ValueType { Quantity(Dimension), Int, Bool, Text, Enum(Vec<Name>) }
#[non_exhaustive] pub enum Value { Quantity(Quantity), Int(i128), Bool(bool), Text(String), Word(Name) }
pub enum EffectClass { Observe, Setpoint, Stimulate, Energize, DeEnergize, Destructive, Unguarded }
pub enum Origin { Commanded, Acknowledged, CommandedUnconfirmed, SetpointReadback, Measured, Unknown }
pub enum Source { Simulated, Bench }
pub enum ClockName { Engine, Adapter, Device, Virtual }
#[non_exhaustive] pub enum InconclusiveReason { PausedInWindow, NoSample, EdgeStraddle, ObservationGap, TooFewSamples, WeakOrigin }
#[non_exhaustive] pub enum NotEvaluatedReason { EarlierFailure, EarlierError }
#[non_exhaustive] pub enum SkipReason { NotApplicable, FeatureMissing }
pub enum Verdict { Pass, Fail, Inconclusive(InconclusiveReason), NotEvaluated(NotEvaluatedReason), Error, Skipped(SkipReason), Aborted, NoVerdict }
#[derive(Copy)] pub enum VerdictKind { Pass, Fail, Inconclusive, NotEvaluated, Error, Skipped, Aborted, NoVerdict }
// every closed enum above except Verdict: as_str(&self) -> &'static str; parse(text: &str) -> Option<Self>     (closed tables)
// Verdict::kind(&self) -> VerdictKind; Verdict::reason(&self) -> Option<&'static str>;
// Verdict::from_parts(kind: VerdictKind, reason: Option<&str>) -> Option<Verdict>; Verdict::weight(&self) -> Option<u8>;
// Origin::is_weak(&self) -> bool; Origin::rank(&self) -> u8                                                    [OD-15]

#[derive(Copy, Hash, PartialOrd, Ord)] pub struct Nanos(pub u64);
#[derive(Copy)] pub struct TimeSpan { pub start: Nanos, pub end: Nanos }
#[derive(Copy)] pub struct TimeInterval { pub earliest: Option<Nanos>, pub latest: Nanos }
#[derive(Hash)] pub struct Digest(String);
impl Digest { pub fn new(text: &str) -> Option<Digest>; pub fn as_str(&self) -> &str; pub fn hex(&self) -> &str; }   // shape check only
#[derive(Hash)] pub struct StepRef { pub input: Digest, pub line: u32, pub path: Vec<ScopeSeg> }
#[non_exhaustive] #[derive(Copy, Hash)] pub enum ScopeSeg { File, Test(u32), Setup, Teardown }
impl ScopeSeg { pub fn as_text(&self) -> String; pub fn parse(text: &str) -> Option<ScopeSeg>; }                     // real
pub struct LimitNote { pub limit: String, pub limit_kind: Name, pub bound: Quantity, pub got: Quantity, pub from: String }
pub struct Detail { pub kind: String, pub text: Option<String> }

#[derive(Copy)] pub enum Severity { Error, Warning, Unresolved }                            // + as_str, parse
#[derive(Copy)] pub enum Layer { Syntax, Structure, Binding }                               // + as_str, parse
#[derive(Copy)] pub struct DiagnosticKind(pub &'static str);
#[non_exhaustive] pub enum DiagnosticData { None, Limit(LimitNote) }
#[derive(Clone, Debug)] pub struct Diagnostic { pub severity: Severity, pub layer: Layer, pub kind: DiagnosticKind, pub range: ByteRange,
    pub message: String, pub data: DiagnosticData }                                         // PartialEq/Eq by hand: `message` is not compared
pub struct Decoded<T> { pub value: Option<T>, pub diagnostics: Vec<Diagnostic> }            // result of decoding a Tree
pub struct Spanned<T> { pub value: T, pub range: ByteRange }                                // a value with the range it was read from

pub struct Tree { pub root: TreeTable }
pub struct TreeTable { pub range: ByteRange, pub entries: Vec<TreeEntry> }
pub struct TreeEntry { pub key: String, pub key_range: ByteRange, pub value: TreeValue }
pub struct TreeValue { pub range: ByteRange, pub kind: TreeKind }
pub enum TreeKind { Text(String), Integer(i128), Bool(bool), Other { raw: String }, Array(Vec<TreeValue>), Table(TreeTable) }
impl TreeTable { pub fn get(&self, key: &str) -> Option<&TreeEntry>; }                      // real
```

- **Stage-1 unit table (design 6.3):** voltage `uV mV V kV`; current `uA mA A`; power `mW W kW`; resistance `mohm ohm kohm Mohm`; frequency `Hz kHz MHz GHz`; time `ns us ms s min h`; ratio `% ppm`. Base units `V A W ohm Hz s` and the pure number for ratio (`%` = 0.01, `ppm` = 0.000001).
- **Result scale (fixed, because hand-written references spell results):** `parse` keeps the number of digits written after the point. Add and subtract: the larger of the two scales. Multiply: the sum of the scales; above `MAX_SCALE` trailing zero digits are removed until it fits, else `TooPrecise`. Divide and convert: the smallest scale not below the scale of the dividend (the converted value) at which the result is exact, else `Inexact`. Quantity add and subtract convert the right operand to the left operand's unit first. Examples the document carries: `250 mA` to `A` is `0.25`; `12.0 V` to `mV` is `12000.0`; `1500 mV` to `V` is `1.5`; `0 A` plus `250 mA` is `0.25 A`.
- **Origin order [OD-15]:** `unknown` < `commanded_unconfirmed` < `commanded` < `acknowledged` < `setpoint_readback` < `measured`. An origin reported above the type's ceiling is not lowered by the host; the reply is "not understood" (contract 21).
- **Tree range rules (one per TOML construct; the document carries a small byte-level example of each):**
  1. Key: the key text where it is written, quotes included. A dotted key or a dotted header gives one entry per segment; each segment's `key_range` is its own text.
  2. Scalar value: the whole token, quotes included.
  3. Inline table: `{` to `}` inclusive. Array: `[` to `]` inclusive. Their members follow rules 1 to 3.
  4. Header table `[a.b]`: the header from `[` to `]` inclusive.
  5. A table that exists only as a parent in a header or dotted key (`verb` and `set` in `[verb.set.param.voltage]`): the range of its key segment where it first appears.
  6. Array of tables `[[rule]]`: the array's range is the first header from `[[` to `]]`; each element is a table whose range is its own header.
  7. Root table: the whole document.
  8. Entries are in order of first appearance in the file.
- **Guarantees:** `parse` then `Display` gives the input back for every canonical spelling; `Display` then `parse` gives an equal `Decimal`; numeric results are exact or an error, with the scale of the rule above; a quantity comparison across dimensions is an error, never false; no `f32`/`f64` in the crate (RS-7); `as_str` and `parse` of every label are inverse; `Diagnostic` equality ignores the message.
- **Callers must not assume:** `Decimal ==` is numeric (use `cmp_value`); a `Value` knows its type; `Decimal` keeps the sign of zero or a `0x`/`_` spelling (the token text does); a `Digest` was verified by anyone; a `StepRef` resolves in the current document.
- **Left for later:** temperature and data units and their open questions **[OD-20]**; pack units (24/26); value types `bytes address path image role` and tolerance `+-` arithmetic. No listed contract widens `hbs_schema` **[OD-42]**.
- **Fixtures:** `hbs_schema::fixtures` (all infallible): `decimal(mantissa, scale)`, `volts`, `amps`, `millis`, `seconds` (same arguments), `unit(symbol)`, `name(text)`, `type_id(text_name, major)`, `digest(fill: char)` (a fake digest of one repeated hex digit), `step(input: &Digest, line, path)`, `limit_note(..)`, `TreeBuilder` (builds a `Tree` whose ranges are found in a given source text by key path and occurrence, by exactly the eight rules above; used by the catalog and bench fixtures and by `hbs_files` tests).
- **Wave package closes:** ACC-1.2. Round trip of parse and print; dimension properties; "no float" is closed by exactness tests that a float-based implementation fails (`0.1 + 0.2 == 0.3` by value, 28-digit scales, mantissas above 2^53, the conversion examples above), and the reviewer searches the diff of every pure crate for the float type names (RS-7 names review and tests as its check; a scan rule is a possible tools follow-up).

### Contract 15: grammar subset, condition grammar, corpus (`hbs_script`)

- **Crate:** `hbs_script` (pure, tier 3). **Deps:** `hbs_text`, `hbs_schema`. No grant. Dev: `proptest`.
- **Purpose in stage 1:** section 2.1 and 2.4.

```rust
pub fn parse(document: &TextDocument) -> Script;                                   // S (one diagnostic of kind NotInThisStage)
pub fn parse_condition(text: &str) -> Result<Condition, Diagnostic>;               // S (ranges are offsets into `text`)

pub struct Script { pub nodes: Vec<Node>, pub diagnostics: Vec<Diagnostic>, pub indent_unit: Option<usize> }
pub struct Node { pub line: LineId, pub range: ByteRange, pub kind: NodeKind, pub children: Vec<Node> }
#[non_exhaustive] pub enum NodeKind {
    Version(Spanned<u32>), Uses(Uses), Test(Spanned<String>), About(Spanned<String>), Setup, Teardown,
    Action(Action), Within(Within), Expect(Condition), Always(Condition), Wait(Spanned<ValueExpr>),
    Unsupported(UnsupportedKind), Broken, Uninterpreted,
}
#[non_exhaustive] pub enum UnsupportedKind { Keyword(Keyword), ArgumentLine, VendorAction, Form }   // Form: a stage-1 keyword with a later tail
#[derive(Copy)] pub enum Keyword { Hbt, Uses, Import, Group, Param, Test, About, Id, Tags, Duts, Needs, On, Watch, Setup, Teardown,
    Step, Within, Expect, Always, Never, Wait, Let, Call, Start, Stop, Attach, Repeat, For, In }   // the head keywords of design 6.2
// Spanned<T> is hbs_schema::Spanned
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
#[derive(Copy)] pub enum CompareOp { Eq, Ne, Lt, Le, Gt, Ge }
#[derive(Copy)] pub enum ScriptKind { /* one variant per kind of 2.1 */ NotSupportedYet, NotInThisStage }
impl ScriptKind { pub fn as_str(&self) -> &'static str; }
```

- **Guarantees:** `parse` never fails and never panics on any document; every line that is not blank and not a comment is in exactly one `Node` (typed, `Unsupported`, `Broken` or `Uninterpreted`), in line order; `Node::range` is the line content without indentation and trailing comment; token ranges are document ranges; a broken or unsupported line has exactly one diagnostic and the lines under it add none; diagnostics are sorted by range start; kinds are the fixed names; the unit word of a quantity is kept as written and not looked up (design 6.3: lexing needs no unit table); no result depends on what a verb or type declares; the same bytes give the same `Script`.
- **What "lossless" means for this crate (ACC-1.4).** The script has no serializer; the bytes stay in `hbs_text`. The observable is: (a) coverage: the node lines, in order, are exactly the document's lines that are neither blank nor comment-only, each once; (b) exact ranges: for every token range, `document.text(range)` is the token as written (`12V`, `voltage`, a title to the end of its line), ranges inside a line are ordered, do not overlap and lie inside `Node::range`, and never include the BOM, a line ending, indentation or a trailing comment. A property test checks (a) and the range rules of (b) on arbitrary UTF-8 documents; each corpus file checks its token texts. A parser that drops a line, trims a title or shifts a range by a byte fails.
- **Callers must not assume:** a typed node is executable (binding is the plan's job); a role, verb, reading or unit exists; ranges of `parse_condition` are file offsets (a TOML string may contain escapes; the caller reports the whole string's range).
- **Left for later (contract 22):** the full grammar and the meaning table of 6.6, structure editing and `reparented`, `hbs fmt`, comment ownership, the full error corpus of 6.9.
- **Fixtures (data, owner contract 15):**
  - `fixtures/s1/project/tests/{pass,fail_current,fail_teardown,limit_static,foreign_setpoint,nothing,no_verdict,peer_faults}.hbt` (section 1.3) and `fixtures/s1/digests/tests.txt`.
  - `fixtures/s1/script/lossless/{bom_crlf,mixed_endings,no_final_newline,hangul_title,comments_and_blanks}.hbt`: byte cases of TS-3; a test asserts the byte property of each (TS-8).
  - `fixtures/s1/script/diag/<case>.hbt` with `<case>.diag`: one case per kind of 2.1, plus `broken_head` (lines under a broken head line), `later_keywords` (every keyword outside the subset once, one of them with child lines), `vendor_action`, `bare_source`, `primary_value` (typed, no syntax diagnostic), `number_forms`. `.diag` format, version line first: `hbs-diag 1`, then one line per expected diagnostic `<line>:<column> <severity> <layer> <kind> <start>..<end>`, sorted by start.
- **Fixtures (code):** `hbs_script::fixtures`: `TEXT_<ID>` (`include_str!`), `document_<id>()`, `script_<id>()` (built with `ScriptBuilder`, which finds a token's range by line number, token text and occurrence), `digest_<id>()`, `condition(text, ..)` builders for the conditions of the type file and the two simulation models.
- **Wave package closes:** ACC-1.4 (lossless as defined above, reference diagnostics per range, one diagnostic per broken line). The equality tests parse `document_<id>()`. Reference files: every `.diag`.

### Contract 16: DUT profile and simulation model subset (`hbs_bench`, `hbs_files`)

- **Crates:** `hbs_bench` (pure, tier 3; deps `hbs_text`, `hbs_schema`, grant `hbs_script`), `hbs_files` (IO; deps `@pure_data`; external `toml_edit`, `sha2`).
- **Purpose in stage 1:** read the two DUT files of a run into typed models; compute digests; nothing about benches, wiring, packs, images. Reading and writing of documents for the editor is not here: design 11 gives file IO for documents to `hbs_workspace` (contract 45).

```rust
// hbs_bench
pub struct DutProfile { pub name: Name, pub sim: Option<Spanned<String>>, pub rails: Vec<Rail>, pub roles: Vec<Role> }
pub struct Rail { pub name: Name, pub nominal: Quantity, pub min: Quantity, pub max: Quantity, pub max_current: Quantity }
pub struct Role { pub name: Name, pub type_name: TypeName, pub needs: Vec<Name>, pub feeds: Option<Name> }
pub struct LimitBinding { pub kind: Name, pub min: Option<Quantity>, pub max: Quantity, pub origin: String, pub min_origin: Option<String> }
pub enum LimitLookup { Bound(LimitBinding), Unbound, NoSuchRole }
pub struct SimModel { pub initial: Vec<InitialState>, pub rules: Vec<Rule> }
pub struct InitialState { pub role: Name, pub values: Vec<(Name, Value)> }
pub struct Rule { pub when: Vec<Condition>, pub after: Nanos, pub effects: Vec<RuleEffect> }
#[non_exhaustive] pub enum RuleEffect { Draw { role: Name, input: Name, value: Quantity } }
#[derive(Copy)] pub enum BenchKind { /* decode kinds below */ NotSupportedYet, NotInThisStage }
pub fn decode_dut_profile(tree: &Tree, units: &UnitTable, expected_name: Option<&str>) -> Decoded<DutProfile>;   // S
pub fn decode_sim_model(tree: &Tree, units: &UnitTable) -> Decoded<SimModel>;                                    // S
impl DutProfile { pub fn limit(&self, role: &Name, kind: &Name) -> LimitLookup; }                                // real

// hbs_files
pub enum TomlError { InvalidUtf8 { valid_up_to: usize }, Syntax { range: Option<ByteRange>, detail: String }, NotInThisStage }
pub fn parse_toml(bytes: &[u8]) -> Result<Tree, TomlError>;                                           // S
pub struct InputFile { pub path: PathBuf, pub bytes: Vec<u8>, pub digest: Digest }
pub enum InputError { Read { path: PathBuf, detail: String }, DigestMismatch { path: PathBuf, expected: Digest, actual: Digest },
    PathForm { text: String }, NotInThisStage }
pub fn read_input(path: &Path, expected: Option<&Digest>) -> Result<InputFile, InputError>;          // S
pub fn resolve_sibling(base_file: &Path, relative: &str) -> Result<PathBuf, InputError>;             // S (design 6.3 path rule)
pub fn profile_name_of(path: &Path) -> Result<String, InputError>;                                   // S (file name without `.dut.toml`)
pub fn digest(bytes: &[u8]) -> Digest;                                                                // real
pub fn registry_digest(types: &[(TypeId, Digest)]) -> Digest;                                         // real (section 3.11)
pub fn run_input_digest(tests: &[Digest], dut: &Digest, sim: Option<&Digest>, registry: &Digest) -> Digest;   // real
```

- **The profile name rule.** Design 14: the `name` must equal the file name. The file name is the last path component without the suffix `.dut.toml`. The process that was given the user's path checks it: `hbs_cli` passes `Some(profile_name_of(path))`. A process that reads a stored copy under another name passes `None`: `hbs-sim.exe` reads the profile from the run's input store, where files are named by digest, and the digest ties those bytes to the ones the host checked.
- **Stage-1 schema subset.** DUT profile: `schema` (must be 1), `name`, `sim`, `[rail.<name>]` with `nominal min max max_current`, `[role.<name>]` with `type`, `feeds`, `needs`. Simulation model: `[[rule]]` with `when`, `after`, `draw`; `[initial.<role>]`; an optional `schema = 1` **[OD-21]**. Limit rule of `feeds`: limit kind `voltage` is bound to `[rail.min, rail.max]` with origins `rail.<name>.max` and `rail.<name>.min`; limit kind `current` to `[none, rail.max_current]` with origin `rail.<name>.max_current` (design 14: "전압과 전류 한계를 vbat에 묶는다").
- **Decode kinds:** `key-unknown` (not in any design schema), `not-supported-yet` (a key of design 14 outside the subset: `extends features safe_order pause_limit allow_unguarded identify image var limit`, role keys `switches safe flash_regions target`, rule key `emit`), `key-missing`, `value-type`, `schema-unknown`, `name-invalid`, `name-mismatch` (only when an expected name was given), `unit-missing`, `unit-unknown`, `dimension-mismatch`, `rail-unknown`, `rail-order`, `condition-invalid`, `effect-missing`, and the warning `sim-model-missing` (a profile without `sim`; design 7: the session is labelled "DUT 모델 없음" and preflight warns). Every diagnostic carries the byte range of the key or value in the TOML file; a diagnostic about a missing key carries the range of the table that lacks it.
- **Guarantees:** a file outside the subset is never decoded with the unknown part ignored: `Decoded::value` is `None` when any diagnostic has severity error; `parse_toml` keeps file key order and gives every key and value its byte range by the rules of contract 14; a document with a repeated key in one table is refused (`TomlError::Syntax`), never decoded with one of the values (FB-9); `read_input` returns the exact bytes and their digest and fails with `DigestMismatch` when an expected digest is given and differs (HB-20); floats and dates are kept as raw text and never used as numbers.
- **Why no separate duplicate-key error.** The TOML parser refuses a repeated key itself and, as far as its public interface was read, reports it only as a message with a span, not as a typed kind. A typed variant would mean reading the parser's message text. The contract keeps one refusal with the parser's range passed through; the `hbs_files` wave pins what the parser reports with a hand-written expected range, and reports to the lead if the parser gives no range or if a range rule of contract 14 cannot be met from the parser's spans.
- **Callers must not assume:** a role's type exists in the registry (the plan checks); the `sim` path exists (the CLI resolves it with `resolve_sibling`); a digest covers the path.
- **Left for later (contract 23):** all other DUT keys, `extends`, `[limit.*]`, benches and wiring, `hbstudio.toml`, manifests, descriptors, range patches for form edits, pack discovery, image segment readers.
- **Fixtures (data):** the four files of section 1.2 and `fixtures/s1/digests/duts.txt`. All `.toml` fixtures are LF; CRLF, BOM and duplicate-key inputs for `hbs_files` tests are built from byte literals in the test code.
- **Fixtures (code):** `hbs_bench::fixtures`: `TEXT_DUT_BOARD_A`, `TEXT_SIM_BOARD_A` and the two `_FOREIGN` texts, `tree_dut_board_a()`, `tree_sim_board_a()` and the `_foreign` trees (built with `hbs_schema::fixtures::TreeBuilder` over the embedded text), `dut_board_a()`, `dut_board_a_foreign()`, `sim_board_a()`, `sim_board_a_foreign()` (struct literals), `digest_*()` for the four files, and the hand-built profiles of the process-free cases (`dut_no_feeds()`, `dut_two_roles()`).
- **Wave packages close:** ACC-1.9 (schema examples load, duplicate key refused). `hbs_files` asserts `parse_toml(file bytes) == tree fixture` for all five TOML files, the file digests of `fixtures/s1/digests/*.txt` and of the Rust digest fixtures, the registry and run input digests of `runs.txt`, and reads a file under a path with Hangul and spaces (WU-4). `hbs_bench` asserts `decode(tree fixture).value == model fixture`, with and without an expected name.

### Contract 17: the `supply@1` type file with its twin (`hbs_catalog`, std pack)

- **Crate:** `hbs_catalog` (pure, tier 3; deps `hbs_text`, `hbs_schema`, grant `hbs_script`). **Data:** `packs/std/types/supply.type.toml`, `fixtures/s1/digests/types.txt`.
- **Where the std pack lives [OD-7]:** repository `packs/std/`; installed next to `hbs.exe` as `packs\std\` (design 4 "`<설치>\packs\`"). Stage 1 has no `pack.toml`: `hbs_cli` and `hbs_simhost` load the fixed list `types\supply.type.toml`. Contract 23/24 add the manifest and replace the list by it.

```rust
pub struct DeviceType { pub id: TypeId, pub per_channel: bool, pub safe: SafeState, pub limit_kinds: Vec<Name>,
    pub verbs: Vec<Verb>, pub readings: Vec<Reading>, pub twin: Twin }
pub struct SafeState { pub verb: Name, pub confirm: Condition }
pub struct Verb { pub name: Name, pub effect: EffectClass, pub params: Vec<Param>, pub requires_fresh: Vec<Name> }
pub struct Param { pub name: Name, pub value_type: ValueType, pub limit: Option<Name>, pub required: bool }
#[derive(Copy)] pub enum ReadingClass { Level, Event }
pub struct Reading { pub name: Name, pub class: ReadingClass, pub origin: Origin, pub fields: Vec<ReadingField>, pub poll_period: Option<Nanos> }
pub struct ReadingField { pub name: Name, pub value_type: ValueType, pub unit: Option<Unit>, pub limit: Option<Name> }
pub struct Twin { pub state: Vec<TwinVar>, pub inputs: Vec<TwinVar>, pub verbs: Vec<TwinVerb>, pub readings: Vec<TwinReading> }
pub struct TwinVar { pub name: Name, pub initial: Value }
pub struct TwinVerb { pub verb: Name, pub set: Vec<(Name, TwinExpr)> }
pub struct TwinReading { pub reading: Name, pub when: Vec<Condition>, pub values: Vec<(Name, TwinExpr)>, pub otherwise: Option<Value> }
#[non_exhaustive] pub enum TwinExpr { Param(Name), Var(Name), Literal(Value) }
#[derive(Copy)] pub enum CatalogKind { /* decode kinds */ NotSupportedYet, NotInThisStage }
pub fn decode_type(tree: &Tree, units: &UnitTable) -> Decoded<DeviceType>;          // S
pub struct Registry { /* private */ }
pub enum RegistryError { DuplicateType(TypeId), NotInThisStage }
pub enum TypeLookup<'a> { Found(&'a DeviceType), Missing, Ambiguous(Vec<TypeId>) }
impl Registry {
    pub fn new(types: Vec<DeviceType>, units: UnitTable) -> Result<Registry, RegistryError>;   // S
    pub fn types(&self) -> &[DeviceType];
    pub fn units(&self) -> &UnitTable;
    pub fn lookup(&self, name: &TypeName) -> TypeLookup<'_>;                                    // real
}
impl DeviceType { pub fn verb(&self, name: &Name) -> Option<&Verb>; pub fn reading(&self, name: &Name) -> Option<&Reading>; }   // real
```

- **Type-file subset:** exactly the keys of section 1.2. `[verb.<v>.param.<p>]` keys `type`, `limit`; a parameter type word is one of design 6.8 that maps to a stage-1 `ValueType` (`voltage current power resistance frequency duration ratio int bool text`). A twin `[twin.reading.<r>]` has either `value` (single-valued reading) or `fields`; `when` and `otherwise` are optional and come together.
- **Decode kinds:** `key-unknown`, `not-supported-yet` (group tables, events, `per_channel` forms, anything of design 3 outside the subset), `key-missing` (including a missing `safe`, `twin` or `poll_period` of a level), `value-type`, `type-id-invalid`, `effect-unknown`, `origin-unknown`, `member-duplicate` (a name used by a verb and a reading, or twice), `limit-kind-undeclared`, `fresh-unknown`, `unit-unknown`, `twin-name-unknown`, `condition-invalid`.
- **Guarantees:** the registry is immutable; a type is known only as declared (no meaning from names); an unknown effect or origin spelling is a diagnostic that shows the raw text, not a default; two types with one `TypeId` are refused, not merged; a bare name with two majors is `Ambiguous`, never the first match (FB-8).
- **Callers must not assume:** a bare type name resolves when two majors are registered **[OD-25]**; a reading has a unit (words do not); the twin models anything the file does not say; an enumeration word has a meaning the product knows **[OD-44]**.
- **Left for later:** all other types, groups, events and streams, ratings, vendor verbs, a key that declares a primary parameter, help texts, commands, search, the generation id and the snapshot (contracts 24, 26).
- **Fixtures (code):** `hbs_catalog::fixtures`: `TEXT_SUPPLY_V1`, `tree_supply_v1()`, `supply_v1() -> DeviceType`, `digest_supply_v1()`, `registry_std() -> Registry`, `registry_two_majors()` (the std type and a hand-made `supply@2`), `registry_with_destructive()` (for the process-free case `effect_refused`); registries are built through private fields, not through `Registry::new`.
- **Wave package closes:** ACC-1.9 (the type file loads: `decode_type(tree_supply_v1()).value == Some(supply_v1())`; a duplicate type is refused; the bare name is ambiguous in `registry_two_majors()`).

### Contract 18: protocol bundle A and the virtual time rule (`hbs_wire`)

- **Crate:** `hbs_wire` (IO; deps `hbs_text`, `hbs_schema`, `hbs_record`; external `serde`, `serde_json` with `preserve_order` and `raw_value`). It does not depend on `hbs_rpc` (policy decision 11) or `hbs_engine`: it turns typed bodies into raw JSON and back; the hosts hand those to `hbs_rpc`.
- **Purpose in stage 1:** the only place that knows field names: bundle A bodies (3.8), the error object, and record lines (3.10).

```rust
pub const PROTOCOL: u32 = 1;
pub enum Known<T> { Known(T), Unrecognized(String) }                       // FB-2
pub struct Received<T> { pub value: T, pub unknown_fields: Vec<String> }
#[derive(Clone, Debug)] pub struct RawJson(Box<RawValue>);                 // opaque member; PartialEq/Eq by hand: same JSON text
impl RawJson { pub fn new(raw: Box<RawValue>) -> RawJson; pub fn get(&self) -> &str; }
pub enum WireError { NotObject, DuplicateKey { key: String }, Missing { field: &'static str }, WrongType { field: &'static str },
    Unencodable { detail: String }, NotInThisStage }

pub mod device {
    #[derive(Copy)] pub enum Method { Initialize, DeviceOpen, DeviceSafePlan, DeviceInvoke, DeviceSafe, DeviceClose, Shutdown, SimAdvance }
    #[non_exhaustive] #[derive(Copy)] pub enum MessageClass { Urgent, Normal }
    impl Method { pub const ALL: [Method; 8]; pub fn as_str(&self) -> &'static str; pub fn parse(text: &str) -> Option<Method>; pub fn class(&self) -> MessageClass; }
    pub trait Body: Sized {
        fn encode(&self) -> Result<Box<RawValue>, WireError>;              // S in every impl
        fn decode(raw: &RawValue) -> Result<Received<Self>, WireError>;    // S in every impl
    }
    pub struct PeerInfo { pub name: String, pub version: String }
    pub struct Initialize { pub protocol: u32, pub host: PeerInfo, pub manifest_sha256: String }
    pub struct Initialized { pub protocol: u32, pub adapter: PeerInfo, pub manifest_sha256: String }
    #[derive(Copy)] pub enum OpenMode { Normal, SafeOnly }
    pub struct DeviceOpen { pub instance: String, pub driver: String, pub address: String, pub unit: Option<String>,
        pub settings: RawJson, pub target: Option<RawJson>, pub mode: Known<OpenMode>, pub deadline_ms: u64 }
    pub struct Endpoint { pub id: String, pub type_id: String, pub groups: Vec<String>, pub channels: Vec<String>, pub ratings: RawJson }
    pub struct DeviceOpened { pub device: String, pub identity: Option<RawJson>, pub endpoints: Vec<Endpoint>, pub sent: Vec<String> }
    pub struct SafePlanEntry { pub endpoint: String, pub channel: String, pub target: String, pub delay_ms: u64, pub grace_ms: u64 }
    pub struct SafePlan { pub device: String, pub revision: u64, pub plan: Vec<SafePlanEntry> }
    pub struct SafePlanStored { pub stored: u64 }
    pub struct ArgValue { pub value: String, pub unit: Option<String> }
    pub struct Invoke { pub device: String, pub endpoint: String, pub call: String, pub verb: String, pub channel: Option<String>,
        pub args: Vec<(String, ArgValue)>, pub deadline_ms: u64 }
    #[derive(Copy)] pub enum Outcome { Done, Rejected, Failed }
    pub struct ValueOut { pub value: RawJson, pub unit: Option<String>, pub origin: Known<Origin>, pub t: TimeInterval, pub clock: Known<ClockName> }
    pub struct Invoked { pub outcome: Known<Outcome>, pub values: Vec<(String, ValueOut)> }
    pub struct Safe { pub device: String, pub deadline_ms: u64 }
    pub struct SafeChannel { pub endpoint: String, pub channel: String, pub commanded: bool }
    pub struct SafeDone { pub channels: Vec<SafeChannel> }
    pub struct Close { pub device: String }
    pub struct Empty {}
    pub struct SimAdvance { pub to_ns: u64 }
    pub struct SimAdvanced { pub delivered_through_ns: u64 }
    #[derive(Copy)] pub enum ErrorKind { NotSent, Rejected, OutcomeUnknown, Io, Unsupported, OutOfRange }
    impl ErrorKind { pub fn code(&self) -> i64; pub fn as_str(&self) -> &'static str; pub fn parse(text: &str) -> Option<ErrorKind>; }
    pub struct ErrorData { pub kind: Known<ErrorKind>, pub detail: Option<String> }
    pub struct ErrorObject { pub code: i64, pub message: String, pub data: ErrorData }       // the whole JSON-RPC error value
    // impl Body for every params and result struct above and for ErrorObject
    pub enum ValueFault { NotOfType { raw: String }, UnitUnknown { symbol: String }, UnitMissing, NotInThisStage }
    pub fn value_to_wire(value: &Value) -> Result<ArgValue, WireError>;                                             // S
    pub fn value_from_wire(raw: &ValueOut, expected: &ValueType, units: &UnitTable) -> Result<Value, ValueFault>;   // S
    pub const MASKED_TRANSCRIPT_FIELDS: [&str; 2] = ["host.version", "adapter.version"];
    pub fn mask_transcript_line(line: &str) -> Result<String, WireError>;                                           // S (identity on other lines)
}
pub mod record {
    pub const MASKED_HEADER_FIELDS: [&str; 4] = ["tool.version", "run", "started_utc", "inputs[].path"];
    pub const MASK: &str = "*";
    pub fn encode_line(event: &Event) -> Result<String, WireError>;                 // S (no line ending)
    pub fn decode_line(line: &str) -> Result<Received<Event>, WireError>;           // S
    pub fn mask_header(line: &str) -> Result<String, WireError>;                    // S (identity on non-header lines)
}
```

- **Guarantees:** encoding is deterministic and byte-stable (field order of 3.8 and 3.10, no insignificant spaces, decimals as `Decimal`'s canonical text); `decode(encode(x)) == x`, where an opaque member (`RawJson`) is equal when its JSON text is equal; an object with a repeated key is `DuplicateKey` and no value is chosen (FB-9); a missing required field or a wrong JSON type is an error that names the field (FB-1); unknown enumeration spellings are kept (`Known::Unrecognized`); unknown fields are reported, not consumed; quantities never pass through a float; the error object is written and read only here (`code`, `message`, `data`).
- **Callers must not assume:** a decoded value fits the type model (`value_from_wire` checks it against the declaration); `outcome: done` is a verdict; a reply arrives at all (that is `hbs_rpc`'s `NoResponse`); `message` of an error means anything beyond the kind.
- **Members that are opaque in bundle A.** `settings`, `target`, `identity`, `ratings` are carried as JSON without a shape; `unit`, `groups`, `sent` and `mode: safe_only` are carried with their shape but have no stage-1 producer. Their content is defined by contracts 23, 24 and 32. What the freeze covers is **[OD-41]**.
- **Reference transcripts (owner contract 18):** `fixtures/s1/transcripts/{pass,fail_current,fail_teardown,foreign_setpoint,no_verdict,sim_faults,peer_faults,sim_lost}.transcript` and `variants.lines`.
  - Session format: first line `hbs-transcript 1 bundle A`; then one message per line, `> ` plus the request line the host writes, `< ` plus the reply line the adapter writes; LF. A line `! exit <code>` tells the replay peer to end there; only `sim_lost` has one. Envelope keys in the order `hbs_rpc` emits them (`id`, `jsonrpc`, `method`, `params`; `id`, `jsonrpc`, `result` or `error`). Request ids are `rpc:1`, `rpc:2`, ... as `hbs_rpc` assigns them; `call` is `c1`, `c2`, ...; `device` is `d1`. The two `version` strings are written `*`.
  - `sim_faults` is a session the real simulator can answer: an unknown method (`unsupported`), a `sim.advance` below the current time (`out_of_range`), a `device.invoke` for a member the type does not have (`unsupported`), a safe plan with a stale revision (`out_of_range`).
  - `variants.lines`: first line `hbs-lines 1 bundle A`; then `> ` and `< ` lines in no session order: an `initialize` and `device.open` with every optional member present, `mode` `safe_only`, a non-null `identity`, non-empty `groups`, `ratings` and `sent`, every error kind, every outcome, an unknown spelling of each enumeration, an unknown field, a `t` with `null`.
- **Left for later:** bundles B, C, D; the control protocol and the knowledge snapshot shapes; conformance vectors (contract 34).
- **Wave package closes:** part of ACC-1.6 and the check of ACC-1.8. Tests: every `params`, `result` and `error` of every transcript line and of `variants.lines` decodes into its struct and encodes back to the same bytes; every line of every reference record and of the record `variants.lines` decodes and encodes back to the same bytes and equals `encode_line` of the matching `hbs_record::fixtures` event; both mask functions on lines with real values give the reference lines; a pin test holds `PROTOCOL`, `RECORD_VERSION`, the two version lines and the spellings of `Method::ALL` against hand-written literals, so a later drift of the frozen surface fails a test.
- **Freeze (ACC-1.8):** after the last stage-1 merge the lead sets contract 18 and the record core to "동결"; from then on a change of a message or a record line goes through a contract-change package and raises the version line of the reference files (interfaces.md section 5) **[OD-41]**.

### Contract 19: record core and the header mask list (`hbs_record`, `hbs_run_store`)

- **Crates:** `hbs_record` (pure, tier 5; deps `hbs_text`, `hbs_schema`; for its fixtures only, as optional dependencies: `hbs_script`, `hbs_catalog`, `hbs_bench`, whose fixtures give the digests the headers cite), `hbs_run_store` (IO; deps `hbs_schema`, `hbs_record`, `hbs_wire`, `hbs_files`). `hbs_record` does not depend on `hbs_plan`: the step reference lives in `hbs_schema`, so a record can be read and folded without the planner.
- **Purpose in stage 1:** the event model the engine emits, the fold to verdicts and exit code, the run folder.

```rust
// hbs_record: one struct per line kind of 3.10, public fields
pub const RECORD_VERSION: u32 = 1;
pub struct Header { pub record: u32, pub protocol: u32, pub tool: Tool, pub run: String, pub started_utc: String, pub target: Source, pub clock: ClockName,
    pub checked: Vec<String>, pub dut: DutRef, pub sim_model: Option<Digest>, pub registry: Digest, pub input_digest: Digest,
    pub inputs: Vec<InputRef>, pub roles: Vec<RoleRef>, pub flags: Vec<String> }
pub struct Tool { pub name: String, pub version: String }
pub struct DutRef { pub name: Name, pub input: Digest }
#[derive(Copy)] pub enum InputKind { Test, Dut, Sim, Type }
pub struct InputRef { pub kind: InputKind, pub path: String, pub input: Digest }
pub struct RoleRef { pub role: Name, pub type_id: TypeId, pub source: Source, pub driver: Option<String> }
#[non_exhaustive] #[derive(Copy)] pub enum RefusalStage { Preflight }
pub struct Refused { pub stage: RefusalStage, pub diagnostics: Vec<RefusedDiagnostic> }
pub struct RefusedDiagnostic { pub input: Digest, pub position: Position, pub range: ByteRange, pub severity: Severity, pub layer: Layer,
    pub kind: String, pub exceeded: Option<LimitNote> }
#[non_exhaustive] #[derive(Copy)] pub enum FaultKind { LaunchFailed, HandshakeFailed, OpenFailed, PortLost, SimNotExited }
pub struct FaultEvent { pub kind: FaultKind, pub detail: Option<Detail>, pub at: Option<Nanos>, pub clock: Option<ClockName> }
#[derive(Copy)] pub enum LineOutcome { Done, DeviceRejected, AdapterRejected, Failed, Unknown, NotSent }
pub struct SafePlanLine { pub channel: String, pub target: Name, pub delay_ms: u64, pub grace_ms: u64 }
pub struct SafePlanEvent { pub role: Name, pub revision: u64, pub plan: Vec<SafePlanLine>, pub outcome: LineOutcome, pub detail: Option<Detail> }
#[non_exhaustive] #[derive(Copy)] pub enum ScopeKind { Test }
pub struct Enter { pub step: StepRef, pub scope: ScopeKind, pub title: String, pub at: Nanos, pub clock: ClockName }
#[derive(Copy)] pub enum Flow { RanToEnd, StoppedOnFail, StoppedOnError, PortLost }
pub struct Leave { pub step: StepRef, pub scope: ScopeKind, pub flow: Flow, pub at: Nanos, pub clock: ClockName }
#[derive(Copy)] pub enum PreconditionCause { ReadFailed, ReadRejected, ReadNotSent, ReadUnknown, FieldMissing, ValueUnreadable, OriginLowered }
pub struct UnboundNote { pub limit_kind: Name, pub from: String }
#[non_exhaustive] pub enum RefusalError { LimitRefused(Vec<LimitNote>), LimitUnbound(Vec<UnboundNote>),
    PreconditionUnverified { reading: Name, cause: PreconditionCause }, EffectRefused { effect: EffectClass } }
pub enum ActionOutcome { Issued(LineOutcome), Refused(RefusalError) }      // Issued: the guard let the call through
pub struct ActionEvent { pub step: StepRef, pub role: Name, pub verb: Name, pub args: Vec<(Name, Value)>,
    pub t: Option<TimeSpan>, pub clock: Option<ClockName>, pub outcome: ActionOutcome, pub below_min: Vec<LimitNote>, pub detail: Option<Detail> }
#[derive(Copy)] pub enum ReadCause { Line, Window, Precondition, SafeConfirm }
pub struct ReadValue { pub field: Name, pub value: Value, pub origin: Origin, pub t: TimeInterval, pub clock: ClockName }
pub struct ReadEvent { pub step: Option<StepRef>, pub role: Name, pub reading: Name, pub cause: ReadCause,
    pub t: Option<TimeSpan>, pub clock: Option<ClockName>, pub outcome: LineOutcome, pub values: Vec<ReadValue>, pub detail: Option<Detail> }
pub struct WaitEvent { pub step: StepRef, pub t: TimeSpan, pub clock: ClockName, pub late: u64 }
#[derive(Copy)] pub enum Mode { Expect, Always }
pub struct VerdictEvent { pub step: StepRef, pub mode: Mode, pub window: Option<TimeSpan>, pub evidence: Option<TimeInterval>,
    pub clock: Option<ClockName>, pub value: Option<Value>, pub origin: Option<Origin>, pub samples: u32, pub gap: Option<u64>, pub verdict: Verdict }
pub struct SafeChannelLine { pub channel: String, pub commanded: Option<bool> }
pub struct SafeEvent { pub role: Name, pub t: Option<TimeSpan>, pub clock: Option<ClockName>, pub outcome: LineOutcome,
    pub channels: Vec<SafeChannelLine>, pub detail: Option<Detail> }
#[derive(Copy)] pub enum EndState { Confirmed, Commanded, Failed, Unknown }
pub struct EndStateEvent { pub role: Name, pub channel: String, pub state: EndState }
#[non_exhaustive] pub enum EventBody { Header(Header), Refused(Refused), Fault(FaultEvent), SafePlan(SafePlanEvent), Enter(Enter), Leave(Leave),
    Action(ActionEvent), Read(ReadEvent), Wait(WaitEvent), Verdict(VerdictEvent), Safe(SafeEvent), EndState(EndStateEvent), Tail }
pub struct Event { pub n: u64, pub source: Source, pub body: EventBody }
// every closed enum above: as_str / parse (closed tables)

pub struct LineResult { pub step: StepRef, pub verdict: Verdict }
pub struct TestResult { pub step: StepRef, pub title: String, pub verdict: Verdict, pub checks: u32, pub setup_failed: bool,
    pub cleanup_failed: bool, pub lines: Vec<LineResult> }
pub struct EndStateResult { pub role: Name, pub channel: String, pub state: EndState }
pub struct RunResult { pub complete: bool, pub refused: bool, pub faults: Vec<FaultKind>, pub source: Source,
    pub tests: Vec<TestResult>, pub end_states: Vec<EndStateResult> }
#[derive(Copy)] pub enum ExitCode { Clean = 0, Failed = 1, Errored = 2, NothingRan = 3, Unconfirmed = 4 }
pub enum FoldError { NoHeader, UnknownRecordVersion { record: u32 }, OutOfOrder { n: u64 }, AfterTail { n: u64 }, MixedSource { n: u64 }, NotInThisStage }
pub fn fold(events: &[Event]) -> Result<RunResult, FoldError>;      // S
pub fn exit_code(result: &RunResult) -> ExitCode;                    // real (rule 5 of section 3.7, with its table test)

// hbs_run_store
pub enum StoreError { Create { path: PathBuf, detail: String }, Exists { path: PathBuf }, Write { path: PathBuf, detail: String },
    Read { path: PathBuf, detail: String }, Line { number: u64, error: WireError }, SourceMismatch, NotInThisStage }
pub struct RunStore { /* private */ }
pub fn create_run(out: &Path, started_utc: &str, run: &str, source: Source) -> Result<RunStore, StoreError>;   // S
impl RunStore {
    pub fn folder(&self) -> &Path;
    pub fn run(&self) -> &str;
    pub fn store_input(&mut self, bytes: &[u8], digest: &Digest) -> Result<PathBuf, StoreError>;   // S
    pub fn append(&mut self, body: &EventBody) -> Result<u64, StoreError>;                          // S (assigns n, stamps the store's source, writes one line, flushes)
}
pub struct RunRecord { pub events: Vec<Event>, pub trailing: Option<Vec<u8>> }                    // bytes after the last line ending, kept as they are
pub fn read_run(folder: &Path) -> Result<RunRecord, StoreError>;                                   // S
```

- **Folder layout [OD-11]:** `--out` names the parent. A run is `<out>\<started>-<run>\run.jsonl`, with `<started>` = `YYYYMMDDThhmmssZ` (UTC) and `<run>` = 8 lowercase hex digits chosen by the caller; the folder is created exclusively and an existing folder is `Exists` (the caller picks the next id; nothing is reused or overwritten). Inputs are stored once per content at `<out>\inputs\<64 hex>` (design 7: content-addressed, shared between runs). `attachments\` (inside the run folder) is not created in stage 1.
- **Guarantees:** the record is append-only; a line is complete on disk before `append` returns; the store never rewrites or deletes a run (AR-7); `store_input` of existing equal content is a no-op and of different content under the same name is an error; the store stamps every line with the source it was created with, and a header whose `target` differs is `SourceMismatch`; `fold(read_run(f).events)` equals the fold of the events the engine emitted (EXE-3); a record without `Tail`, or with trailing bytes, folds to `complete: false` and `exit_code` gives 4 before any other code; `NoVerdict` is never mapped to pass or to a non-zero code by itself; every line of a simulated run says so (I13).
- **Line details beyond 3.10:** `Header::record` is `RECORD_VERSION` and is checked by the fold (`UnknownRecordVersion`); `Header::protocol` is `hbs_wire::PROTOCOL`, written by the host. On the action line, `refusal` holds limit entries for `limit_refused` and entries {`limit_kind`, `from`} for `limit_unbound`; `effect_refused` names the effect class in `detail.kind`. Which outcome words a line kind may hold: `safe_plan` and `safe` use `done`, `adapter_rejected`, `not_sent`, `unknown`; `read` and `action` all six.
- **Callers must not assume:** `leave.flow` is a verdict; a `done` action is a pass; a passing judging line in setup or teardown makes a test pass; a run folder exists after a usage or load error; the header's masked fields are stable.
- **Left for later:** events for `let`, `watch`, repeats, groups, attachments, arming, flags, pause (contracts 25, 29, 33); JUnit and CSV export (stage 7, EXE-6; the `NoVerdict` rule of ADR 0024 C is already in the fold); "기록 정리" (stage 5).
- **Fixtures (data, owner contract 19):** `fixtures/s1/runs/<id>.run.jsonl` for the seven simulator scenarios and the two replay-peer scenarios, masked fields written `*`; `fixtures/s1/runs/variants.lines` (first line `hbs-lines 1 record`; one record line per line, every line kind, member and spelling that no scenario record holds, among them the `fault` kinds, `inconclusive` with each reason, `skipped`, `aborted`, `[null, ns]` evidence); `fixtures/s1/digests/runs.txt`.
- **Fixtures (code):** `hbs_record::fixtures`: `events_<id>() -> Vec<Event>` for every scenario and every process-free case (for a scenario: the typed form of its reference file, line for line), `result_<id>() -> RunResult`, `exit_<id>() -> ExitCode`, `line_variants() -> Vec<Event>` (the typed form of `variants.lines`), `events_truncated()` (a record cut before its tail, expected exit 4), `registry_digest()`, `run_input_digest_<id>()`.
- **Wave packages close:** ACC-1.10 (record part: `fold(events_<id>()) == result_<id>()` and `exit_code(..) == exit_<id>()` for every scenario and case; the truncated record is incomplete and folds to 4; a mixed-source record is a fold error), ACC-1.6 (store part: append then `read_run` gives the same events; byte equality of the written file with the reference after `mask_header`; a file cut in the middle of a line is read with its trailing bytes kept; Hangul and spaces in `--out`).

### Contract 20: device-side `hbs_rpc`

- **Crate:** `hbs_rpc` (IO; deps none). Widens contract 10 in `docs\interfaces\hbs_rpc.md`. Dev: `hbs_testkit` (new), existing dev deps.
- **Purpose in stage 1:** `hbs.exe` talks to `hbs-sim.exe` with deadlines and can always get a safe request out; `hbs-sim.exe` serves requests on its own stdio and sees EOF independently of its work.

```rust
#[non_exhaustive] #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)] pub enum Lane { Urgent, Normal }   // send order
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Intake { Urgent, Normal, Lossy }                             // receive class
#[derive(Clone, Copy)] pub struct DevicePolicy { pub classify: fn(&Message) -> Intake }       // the caller's table; this crate knows no method name
pub async fn connect_device(spec: LaunchSpec, policy: DevicePolicy) -> Result<(Connection, Events), Error>;        // S
impl Connection {
    pub fn request_in(&mut self, lane: Lane, method: &str, params: Option<&RawValue>) -> Result<PendingResponse, Error>;   // S
    pub fn reap_within(&self, limit: Duration) -> Reaped;                                                                   // S
    pub fn dropped(&self) -> DropCount;                                                                                     // cumulative, like stderr_loss()
}
pub enum Reaped { Exited(Exit), StillRunning, Failed(Error) }
pub struct Server { /* private; not Clone */ }
pub fn serve_stdio(policy: DevicePolicy) -> Result<(Server, Events), Error>;                                        // S
impl Server {
    pub fn respond(&self, id: &Id, outcome: Outcome<'_>) -> Result<Receipt, Error>;                                 // S
    pub fn close_output(&self);
    pub fn end_reason(&self) -> Option<EndReason>;
    pub fn termination(&self) -> TerminationSignal;
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct DropCount { pub messages: u64, pub faults: u64, pub overflowed: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Elapsed;
pub fn wait_until<F: Future + Unpin>(future: &mut F, limit: Duration) -> Result<F::Output, Elapsed>;                // real
// widened enums: Event::Dropped(DropCount); EndReason::InputClosed; ErrorKind::AlreadyServing; ErrorKind::NotInThisStage (stub only)
```

- **What the document must state (semantics the skeleton cannot show):**
  - *Server loop.* `serve_stdio` may succeed once per process (`AlreadyServing` after that). Requests of the parent arrive as `Event::Message` in arrival order; the caller answers with `respond`. EOF of the process's stdin is `EndReason::InputClosed`, published through `Events` and through `termination()` by the reader thread, whatever the caller's thread is doing (design 4: "EOF를 보는 스레드는 장비 IO와 독립").
  - *Lanes.* The send queue keeps its 16 slots and gains one reserved slot for `Urgent`; the writer takes `Urgent` first and is FIFO inside a lane; a frame being written is never interrupted. `request`, `notify`, `respond` of contract 10 are `Lane::Normal`. The pending-request limit of 32 applies to `Normal`; `Urgent` has one pending slot of its own, so an urgent request is accepted while 32 normal requests are outstanding (an elapsed request keeps its slot, so without this a safe request could be refused). Further lanes (cancel, kick, credit) and sending from the served side arrive with bundles B and C.
  - *Intake* **[OD-37]**. With a `DevicePolicy`, an `Urgent` message may use one reserved slot beyond the 16. On such a connection, `Lossy` messages and faults for lines that are not protocol messages are accepted only while a fixed headroom stays free; otherwise they are dropped and counted, the count is delivered as `Event::Dropped` before the next delivered event and is readable as `dropped()`, and it is never an end of the connection. This amends the contract-10 guarantee "malformed input is not discarded" for device connections only (design 4 asks for it: malformed lines, `log` and stderr must not starve safe and cancel); connections made with `connect` keep the old guarantee. `Normal` overflow ends the connection as in contract 10. Constants are code constants with their reasons (ST-3).
  - *Deadlines.* `wait_until` drives the future on the caller's thread and returns `Elapsed` when the limit passes. It borrows the future: the caller keeps the `PendingResponse`, the request stays pending, nothing is cancelled or resent, and a late reply is still delivered to the same future (I7). The limit is measured with a monotonic clock; no timer thread, no runtime. A wait without a limit uses the `futures` executor that the ledger already allows for the hosts **[OD-38]**.
  - *Bounded reaping.* `reap_within` waits for the child and the IO workers up to the limit; `StillRunning` changes nothing; a `Cooperative` child is never killed (I8, HB-1).
  - *Thread model.* A launched connection uses four host threads (stdout reader, stderr reader, writer, waiter; design 4); a served connection uses two (stdin reader, stdout writer); `wait_until` runs on the caller's thread. The caller keeps consuming `Events` while it waits for a response (contract 10).
- **Callers must not assume:** a deadline cancels anything; `Elapsed` means the peer did not act; lossy items arrive; an urgent send overtakes a frame already being written; EOF ends the process.
- **Left for later:** `SafeOnEof` (contract 31); requests and notifications from the served side, more lanes (contracts 29, 33); credit and stream helpers stay in the callers.
- **Fixtures:** none shared. The tests use the test executable itself as peer (existing pattern) under `hbs_testkit::supervise`.
- **Wave package closes:** ACC-1.3. Event-triggered cases: served-side EOF is seen while the serving thread is blocked; child exit and refusal paths; under a flood of lossy notifications, stderr and malformed lines, an `Urgent` request written after 16 queued and 32 pending `Normal` requests is the next frame the peer journal shows and its reply is delivered; dropped items are counted. Two cases let a real-time limit pass, and they are the stall tests of TS-14: `wait_until` returns `Elapsed` while the peer holds its reply behind a barrier, the request stays pending, and after the barrier opens the same future gets the reply; `reap_within` returns `StillRunning` for a child held behind a barrier and `Exited` after it opens. Both assert the order of what was observed, not a duration. The package also moves the existing process tests onto `hbs_testkit` and deletes the crate's own bounded supervisor under `tests\support\` (no second implementation, AGENTS.md section 10); the lead points TS-11 at `hbs_testkit` in the stage document package. New tests are modules of the `transport` target (the `integrationTests.exempt` entry stays).
- **Policy follow-up:** add `hbs_rpc::connect_device` to the `knowledge` API rule (policy decision 15).

### Contract 21: input passing rule (`hbs_cli`, `hbs_engine`)

- **Crates:** `hbs_engine` (pure, tier 5; deps lower tiers; grants `hbs_record`, and `hbs_sim` for dev use), `hbs_cli` (exe; library plus binary `hbs`; deps of the policy: `@pure`, `hbs_rpc`, `hbs_wire`, `hbs_files`, `hbs_run_store`; external `futures` without `executor`).
- **The rule (design 7, I9, HB-20):** a run is given saved files by path, each with an optional expected digest. The engine process reads the bytes itself, computes the digest, refuses on mismatch, stores the exact bytes in the run's input store and builds its own plan from them. Test bytes never travel on a control channel. The pure engine sees a `RunnablePlan`, the registry, the DUT profile and `Digest` values.

```rust
// hbs_engine (section 3.6 for the enums)
impl RunTarget { pub fn source(&self) -> Source; }
pub struct RunConfig { pub target: RunTarget, pub call_deadline_ms: u64 }
pub enum EngineError { ContextMismatch { role: Name }, UnexpectedInput { detail: String }, AlreadyFinished, NotInThisStage }
pub struct Engine { /* private */ }
impl Engine {
    pub fn new(plan: RunnablePlan, registry: Arc<Registry>, dut: Arc<DutProfile>, config: RunConfig) -> Result<Engine, EngineError>;   // S
    pub fn handle(&mut self, input: Input) -> Result<Vec<Effect>, EngineError>;   // S
    pub fn is_finished(&self) -> bool;
}
pub struct CheckedCall { /* private; no constructor outside the guard module; not Clone */ }
impl CheckedCall { pub fn into_parts(self) -> CallParts; }
pub struct CallParts { pub serial: CallSerial, pub role: Name, pub member: Name, pub kind: CallKind, pub args: Vec<(Name, Value)>,
    pub effect: EffectClass, pub cause: CallCause, pub step: Option<StepRef> }

// hbs_cli (library part)
pub struct InputRef { pub path: PathBuf, pub expected: Option<Digest> }
pub struct RunRequest { pub tests: Vec<InputRef>, pub dut: InputRef, pub target: RunTarget, pub out: PathBuf }
pub struct Install { /* private */ }
impl Install { pub fn beside(executable: &Path) -> Install; }                       // the layout of [OD-7]; the only constructor
#[non_exhaustive] pub enum Command { Run(RunRequest) }
pub enum UsageError { Unknown { argument: OsString }, Missing { option: &'static str }, Repeated { option: &'static str },
    NotSupportedYet { option: &'static str }, NotInThisStage }
pub enum CliError { Input(InputError), Text(TextError), Toml(TomlError), Decode { path: PathBuf }, Store(StoreError), NotInThisStage }
pub struct HostLimits { pub sim_reply: Duration, pub reap: Duration }               // real time; liveness of hbs-sim.exe only (3.12)
impl HostLimits { pub const PRODUCT: HostLimits; }                                  // values and reasons: [OD-40]
pub const CALL_DEADLINE_MS: u64;                                                    // the deadline_ms of every call; value: [OD-40]
pub fn parse_args(args: &[OsString]) -> Result<Command, UsageError>;               // S
pub fn run(request: &RunRequest, install: &Install, limits: &HostLimits, tool_version: &str,
    out: &mut dyn Write, err: &mut dyn Write) -> Result<ExitCode, CliError>;        // S
```

- **Engine and declarations.** `Engine::new` checks that every role of the plan exists in the profile with the same type and that the registry has the type (`ContextMismatch` otherwise). The guard takes effect classes, limit-bound parameters and fields, `requires_fresh` and bindings from the registry and the profile (2.3).
- **Order of `run` (the document fixes it):**
  1. read the test file, parse text and script;
  2. read the DUT profile, decode with the expected name;
  3. resolve and read the simulation model named by `sim`, decode;
  4. read the std type files, decode, build the registry;
  5. compute registry and run input digest;
  6. build the plan; print every diagnostic (errors, 풀리지 않음, warnings, also those of the DUT files) to `err` in the form of design 6.9;
  7. create the run folder (pick a run id, next id on `Exists`, a fixed number of tries), store every input, write the header;
  8. plan not runnable: write `refused` and tail, no child process **[OD-8]**;
  9. no test: write tail, no child process;
  10. launch `hbs-sim.exe` `Cooperative` **[OD-18]**, working folder the run folder, no environment variable, `--input` arguments that point into the input store; a failed launch is `fault launch_failed`;
  11. `initialize`, compare `protocol` and `manifest_sha256` (`fault handshake_failed`), open the plan's roles (`fault open_failed`);
  12. build the engine, report `Started` with the opened roles, drive it: perform effects, append every `Record`;
  13. on `Finished`: close, `shutdown`, close the child's stdin, `reap_within`; a child that is still running is `fault sim_not_exited` (it is not killed); write the tail;
  14. read the record back, fold, print the result lines to `out`, return the folded exit code.
  A failure in 1 to 5 is exit 2 with a message that names file, position and excerpt (ER-2) and writes no run folder. After a `fault` in 10 or 11 the run goes to 13. A store error after step 7 stops the run: the host makes the simulator safe and shuts it down as far as it can, writes nothing more, and returns 4 (the record is incomplete; design 7 puts that before every other code).
- **The link (I12, HB-11).** One module of `hbs_cli` owns the connection to the simulator privately. Its only entry for a device call takes a `CheckedCall` by value, turns it into `hbs_wire::device::Invoke` with `into_parts`, and sends it once. No other module holds the connection or names the invoke method. This is module privacy plus review inside one crate; it becomes a crate boundary when `hbs_link` takes the host loop over in stage 3. A scan rule that confines the invoke path to that crate is a tools follow-up for the lead.
- **Reply mapping (the document carries the whole table; ER-3, FB-2, FB-5, I7).** What the host makes of each result of a device call, before the engine sees it:

  | What the host saw | `CallReply` | Recorded detail |
  |---|---|---|
  | result, `outcome` `done`, every declared field present, each value fits its type and unit, origin not above the type's ceiling | `Done` | none |
  | result, `outcome` `rejected` / `failed` | `DeviceRejected` / `Failed` | the outcome word, any text the reply gave |
  | error `rejected`, `unsupported`, `out_of_range` | `AdapterRejected` | the error kind and `detail` |
  | error `not_sent`; the request could not be written | `NotSent` | the kind or the write error |
  | error `outcome_unknown` | `Unknown(AdapterSaidUnknown)` | kind and `detail` |
  | error `io` | `Unknown(Io)` | kind and `detail` |
  | the reply did not arrive within the host limit `sim_reply` (`wait_until` elapsed) | no `Reply`: `Input::PortLost` with `outstanding: Written(Deadline)`; a simulator that does not answer is lost (3.12 rule 6). On a bench the same event will be `Unknown(Deadline)` for the call and the ladder for the endpoint (contract 32) | the limit; the engine records the call as `unknown` with `deadline` |
  | the connection ended before the reply | no `Reply`: `Input::PortLost` with `outstanding: Written(ReplyLost)` (or `NotWritten` when the request could not be written because the connection had ended) | the end reason; the engine records the call as `unknown` with `reply_lost`, or as `not_sent` |
  | anything not understood after the request was written: an unknown spelling, an unknown field, a value that does not fit, a declared field missing, an origin above the ceiling, a reply that does not decode | `Unknown(NotUnderstood)` | what was not understood and the raw text |

  A reply that is not understood is never `Failed` and never `Done`. The mapping does not depend on why the engine asked. An origin below the ceiling is not a fault (HB-25 allows an adapter to lower) and reaches the engine as reported; the guard and the judging rules decide what it is worth. The guard still checks presence and type of the fields it compares (causes `field_missing`, `value_unreadable`), so it does not rest on the host's check. The same table applies to `device.safe_plan` and `device.safe` with `ExchangeOutcome`.
- **Guard checks in stage 1 and later** (the document carries this table so nobody takes the stage-1 guard for the whole guard):

  | Check (design 7) | Stage 1 | Arrives with |
  |---|---|---|
  | effect class against the target | simulated target; `destructive` and `unguarded` refused | arming, token, undefined verbs as `energize` or above: contract 32, stage-3 gate |
  | limit-bound arguments against the role's limits | yes | device ratings: contract 24 |
  | `requires_fresh` | read before every `on`, no freshness memory | invalidation events: contract 32 |
  | debugger regions, image segments, board identity, allow list | no (their keys are refused at decode) | contracts 23, 24, 32 |
  | safe plan, ladder, energized ledger, device lock, health, console control handler | safe plan stored and run once at the end; no ladder | contracts 31, 32 and `hbs_machine_store` |

- **Guarantees:** the exit code is the fold of the record that was written and read back, or 4 when the record could not be written (one source of truth); every result line on `out` carries the stage label 시뮬레이션 실행 and the fixed verdict word of ux.md section 3, with its reason where the word needs one (I13, ER-8) **[OD-26]**; a profile without a model prints the label "DUT 모델 없음"; `hbs.exe` reads no environment variable and no setting; it launches nothing but the `hbs-sim.exe` beside it and never kills it; a refused call produces no `Effect::Call`; the engine is deterministic: equal plan, declarations and inputs give equal effects.
- **Callers must not assume:** a `CheckedCall` can be sent twice; the engine keeps time; `hbs run` accepts unsaved text; a run folder exists after a usage or load error.
- **Left for later:** `check`, `plan`, `fmt`, `pack`, `probe`, `safe`, `engine` mode, `--bench`, `--arm`, `--test`, `--tag`, `--image`, `--require`: no listed contract owns them **[OD-42]**; device, clock and transport traits and the control inputs (contracts 32, 33); `hbs_link` takes over the host loop in stage 3.
- **Fixtures:** `hbs_engine::fixtures`: `script_<id>() -> PortScript` for every process-free case (plain data: for each effect the engine is expected to issue, in order, the answer the host gives and its interval). No fixture builds a `CheckedCall`. Engine tests use `hbs_plan::fixtures::runnable_*`, the registry and profile fixtures and `hbs_record::fixtures::events_*`, with two test-local hosts under `crates/hbs_engine/tests/`: a scripted port (answers from the `PortScript`, keeps a call log) and a twin port over `hbs_sim::World`.
- **Wave packages close:**
  - ACC-1.5 (`hbs_engine`): for the simulator scenarios that reach the engine (`pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict`) over the twin port, and for every process-free case of section 1.4 over the scripted port, the emitted bodies equal `events_<id>()` without header and tail, and the port log holds no call for a refused action. A contract-time self-test already checks that every step reference in `events_<id>()` names a node of `runnable_<id>()`.
  - ACC-1.6 (`hbs_cli`), under `hbs_testkit`: the seven simulator scenarios through the real `hbs-sim.exe`, each from an install layout assembled in a scratch folder whose path has Hangul and spaces: exit codes 0, 1, 1, 2, 2, 3, 0; `run.jsonl` equals the reference after `mask_header`; the stdout line of each test is the stage label, the fixed verdict word and the title. Then, with the replay peer placed as `hbs-sim.exe` **[OD-36]**: for each of the five real-simulator transcripts the peer's journal of what `hbs.exe` sent equals the transcript's `> ` lines after `mask_transcript_line`; `peer_faults` and `sim_lost` give their reference records and exit 2. One stall test: the peer stops answering (the `sim_lost` script with `! hold` in place of its `! exit` line, made by the test) and `run` with a short `sim_reply` limit records `port_lost` (TS-14). A table test feeds every reply line of `peer_faults.transcript` and of the message `variants.lines` through the reply mapping and compares with expectations written from the table above.
  - The tests find `hbs-sim.exe` and the replay peer next to the `hbs.exe` cargo built for them (`CARGO_BIN_EXE_hbs`, same folder) and fail with a message that names the missing file; the gate builds both first (`testBins`).

### Contract 43: plan IR subset (`hbs_plan`)

- **Crate:** `hbs_plan` (pure, tier 4). **Deps:** `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`. No grant. Dev: `proptest`.
- **Purpose in stage 1:** section 2.2; the types of 3.5.

```rust
#[derive(Copy)] pub struct SourceMap { pub line: LineId, pub range: ByteRange }
pub struct PlanInput<'a> { pub document: &'a TextDocument, pub script: &'a Script, pub file: &'a Digest, pub registry: &'a Registry, pub dut: &'a DutProfile }
pub fn build(input: &PlanInput<'_>) -> Plan;                               // S (one diagnostic of kind NotInThisStage)
pub struct Plan { /* private: roles, tests, diagnostics */ }
impl Plan {
    pub fn roles(&self) -> &[PlanRole];
    pub fn tests(&self) -> &[PlanTest];
    pub fn diagnostics(&self) -> &[Diagnostic];
    pub fn into_runnable(self) -> Result<RunnablePlan, Plan>;              // Err when a diagnostic is Error or Unresolved
}
pub struct RunnablePlan { /* private */ }
impl RunnablePlan { pub fn plan(&self) -> &Plan; }
pub struct PlanRole { pub role: Name, pub type_id: TypeId, pub safe: PlanSafe }
pub struct PlanSafe { pub verb: Name, pub effect: EffectClass, pub confirm: Observation }
pub struct PlanTest { pub step: StepRef, pub source: SourceMap, pub title: String, pub setup: Vec<PlanNode>, pub body: Vec<PlanNode>, pub teardown: Vec<PlanNode> }
pub struct PlanNode { pub step: StepRef, pub source: SourceMap, pub kind: PlanNodeKind }
#[non_exhaustive] pub enum PlanNodeKind { Invoke(Invoke), Wait { duration: Nanos }, Check(Observation) }
pub struct Invoke { pub role: Name, pub verb: Name, pub args: Vec<(Name, Value)>, pub below_min: Vec<LimitNote>, pub window: Option<PlanWindow> }
pub struct PlanWindow { pub step: StepRef, pub source: SourceMap, pub length: Nanos, pub observers: Vec<Observer> }
#[derive(Copy)] pub enum ObserveMode { Expect, Always }
pub struct Observer { pub step: StepRef, pub source: SourceMap, pub mode: ObserveMode, pub observation: Observation }
pub struct Observation { pub role: Name, pub reading: Name, pub field: Name, pub poll_period: Nanos, pub test: PlanTestExpr }
pub enum PlanTestExpr { Compare { op: CompareOp, value: Value }, InRange { low: Value, high: Value } }
#[derive(Copy)] pub enum PlanKind { /* binding kinds of 2.2 */ NotSupportedYet, NotInThisStage }
```

- **Guarantees:** `build` never fails; it is a function of its input only (equal inputs give `==` plans; no clock, no address, no map order); every diagnostic of the script is carried over unchanged; every plan node has the `StepRef` and the `SourceMap` of its line; a plan with an error or 풀리지 않음 diagnostic cannot become a `RunnablePlan`; a limit diagnostic carries its `LimitNote`; nothing is defaulted (a missing unit, argument or binding is a diagnostic); a plan cannot be built or changed from outside the crate.
- **Callers must not assume:** a `SourceMap` is valid for a later revision; the plan holds the DUT profile or registry; a runnable plan is permission to call a device (the guard decides, from the declarations); a runnable plan is safe to run on a bench (arming and the gate are stage 3).
- **Depends on a check that is not there yet.** `foreign_setpoint.hbt` energizes without a setting; design 5 lists a static check for that form. The document records that the scenario's reference changes if contract 25 makes that check an error **[OD-43]**.
- **Left for later (contract 25):** steps, groups with expansion map, repeat nodes, `let`, `watch`, resources, file scope, `$` values, events, several windows on one action, delayed and `full` windows, the static checks of design 5 beyond 2.2, preflight against a bench, edit impact.
- **Fixtures (code):** `hbs_plan::fixtures`: `plan_<id>() -> Plan` for the seven simulator scenarios and `peer_faults` (with their diagnostics: the `window-from-send` warnings, the `limit-exceeded` of `limit_static` with its note); `runnable_<id>()` for those of them that are runnable and for every process-free case of section 1.4 (`runnable_limit_runtime()` is the body of `limit_static` forced into a runnable plan; `runnable_two_roles()` and the others are hand-built); step references use `hbs_schema::fixtures::step` with `hbs_script::fixtures::digest_<id>()`.
- **Wave package closes:** ACC-1.10 (plan part): for each scenario `build(fixture inputs) == plan_<id>()` (reference plan per fixture; equality does not look at message text); building twice and building from a re-created equal input give equal plans (determinism); `limit_static` reports `limit-exceeded` on the range of `20V` with its note and is not runnable (static limit error); with `registry_two_majors()` the `uses` line is `type-ambiguous`; with `dut_no_feeds()` the `on` line is `limit-unbound`.

### Contract 44: twin model and simulator host subset (`hbs_sim`, `hbs_simhost`)

- **Crates:** `hbs_sim` (pure, tier 5; deps lower tiers: `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`; no grant), `hbs_simhost` (exe, binary `hbs-sim`; deps `hbs_sim`, `@pure_data`, `hbs_rpc`, `hbs_wire`, `hbs_files`; external `futures` with `executor` for the wait without a limit, **[OD-38]**). Neither depends on a driver crate (DR-6) or on `hbs_engine`.

```rust
// hbs_sim
pub struct SimRole<'a> { pub role: &'a Name, pub device_type: &'a DeviceType }
pub enum SimError { UnknownRole(Name), UnknownName { role: Name, name: Name }, TimeBackwards { now: Nanos, to: Nanos },
    Value(QuantityError), NotInThisStage }
pub struct TwinValue { pub name: Name, pub value: Value, pub origin: Origin }
#[non_exhaustive] pub enum TwinReply { Done { values: Vec<TwinValue> }, Unsupported, Rejected { detail: String } }
pub struct World { /* private */ }
impl World {
    pub fn new(roles: &[SimRole<'_>], model: Option<&SimModel>, units: &UnitTable) -> Result<World, SimError>;   // S
    pub fn now(&self) -> Nanos;
    pub fn advance(&mut self, to: Nanos) -> Result<Nanos, SimError>;                                             // S
    pub fn invoke(&mut self, role: &Name, member: &Name, args: &[(Name, Value)]) -> Result<TwinReply, SimError>; // S
}
```

- **Twin semantics the document fixes [OD-4]:** a twin has the state variables and inputs of its type, started from the type's literals and then from `[initial.<role>]`. A verb applies its `set` entries at once. A reading returns its fields from state or input when all `when` conditions hold, else `otherwise`, converted to the field's unit by the scale rule of contract 14; its origin is the type's declared origin. A rule is *active* from `t0 + after` when all its conditions became true at `t0` and stayed true; conditions turning false before that cancel the pending activation; while active, each `draw` adds its value to the named input of the named role; when a condition turns false the contribution is removed at that instant. Rule conditions are evaluated on twin readings after every verb and every time step. No noise, no current limiting, no trip.
- **`hbs-sim.exe` argument contract [OD-6]:** `hbs-sim.exe --input type <digest> <path> [--input type ..] --input dut <digest> <path> [--input sim <digest> <path>]`. It reads each file, compares its digest, decodes with the same crates as the host, builds one twin per DUT role. The paths are whatever the host passes (in a run: files of the input store, named by digest), so it decodes the profile without an expected name. Any argument, read, digest or decode failure: message on stderr, exit 2, before it serves.
- **Serving.** It serves bundle A as in 3.8 and 3.12, answers requests strictly in arrival order, answers `unsupported` for a method outside bundle A and for a member the type does not have, `out_of_range` for a backwards `sim.advance` and for a stale safe-plan revision, writes only protocol lines to stdout, writes no file, exits 0 after `shutdown`. `device.safe` runs the stored plan of the device: it invokes each entry's `target` on the twin and reports `commanded` true; without a stored plan it answers error `rejected`. End of stdin is acted on only after every earlier request was answered; then it exits 0.
- **Not verified in stage 1.** Design 4 says an adapter runs its stored safe plan when stdin closes. The simulator holds no hardware and nothing can observe a twin after its process ended, so stage 1 neither claims nor tests that `hbs-sim.exe` does it. The stage-3 gate ("close the control channel and the twin becomes safe") needs an observable for it; contract 24 or 31 must define one.
- **Guarantees:** equal inputs and equal request order give byte-equal replies (3.12 rule 7); a session without a model runs unconnected twins and the host labels it "DUT 모델 없음"; a role whose type has no twin cannot occur in stage 1 (the type decoder requires `[twin]`).
- **Callers must not assume:** the twin proves a driver (design 13); a twin refuses values a real instrument would refuse (ratings are contract 24); the stage-1 twin has fault modes (stage-3 gate, TS-19).
- **Left for later (contract 24):** the other four twins, events and `emit`, memory values, streams with credit, fault modes, real-time pacing (a UI state), the EOF observable.
- **Fixtures:** the transcripts of contract 18 are the references for `hbs_simhost`; `hbs_sim` tests use `hbs_catalog::fixtures::supply_v1()` and `hbs_bench::fixtures::sim_*()`.
- **Wave packages close:** ACC-1.10 (sim part: a table test of the rule timing: draw appears exactly at `on + 300 ms`, is cancelled by `off` before that, disappears at `off`; `initial` overrides; the reading spellings of section 1.3; determinism), ACC-1.6 (`hbs_simhost`, under `hbs_testkit::supervise`: for each of the five real-simulator transcripts and for `sim_faults`, the test launches `hbs-sim.exe` with `hbs_rpc::connect_device`, sends one request at a time with the method and params of each `> ` line and compares the raw reply with the `< ` line byte for byte; stdin EOF ends the process with exit 0; a wrong digest ends it with exit 2 before any reply; a profile stored under a file name that is not its `name` is served).

### Contract 47: bounded supervisor and replay peer (`hbs_testkit`)

- **Crate:** `hbs_testkit` (dev; deps none; no external crate; may spawn and declare foreign functions under the policy's `spawn` and `ffi` exceptions). Library used only as a dev-dependency, plus the binary `hbs-peer`.
- **Purpose in stage 1:** every test that waits for a child process runs under it (TS-11): the `hbs_rpc` device tests, `hbs_simhost`, `hbs_cli`. The replay peer answers with raw fixture lines, without the codec (design 11 rule 5, DR-5). The crate knows nothing about the product.

```rust
#[derive(Clone, Copy, Debug)] pub struct Limits { pub case: Duration, pub reap: Duration }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Role { Supervisor, Worker }
pub fn supervise(test_name: &str, limits: Limits) -> Role;
pub struct Bounded { pub exit_code: Option<i64>, pub stdout: Vec<u8>, pub stderr: Vec<u8> }
pub fn run_bounded(program: &Path, args: &[OsString], cwd: &Path, stdin: &[u8], limits: Limits) -> Bounded;
pub fn scratch_dir(prefix: &str) -> PathBuf;
```

- **Supervisor semantics:** `supervise` called in a test re-runs the same test executable for exactly `test_name` as a worker inside an owned Windows job, behind a stdin barrier so the worker cannot launch anything before it is owned; in the supervisor it returns `Role::Supervisor` after the worker passed (the test then returns), in the worker it returns `Role::Worker` (the test body runs). It panics, with the tails of the worker's stdout and stderr and what was waited for, when the case limit passes, when the worker fails, when the tree is not reaped within the reap limit, or when the worker never entered the named test (a run of zero tests does not pass). `run_bounded` may be called only in a worker (it panics elsewhere): the worker's job then owns whatever the program starts, so no second ownership step is needed. It runs one program with an argument vector (not a `Command`, policy decision 6), feeds `stdin` and closes it, and returns exit code and captured output; a limit is a panic after the tree is reaped. Whether the job is empty is asked from the job's member list in a loop bounded by the reap limit, not from a completion message (the frozen `hbs_rpc` document records that such messages are not guaranteed). `scratch_dir` creates a new exclusive folder under the workspace `target\testkit\`; a name clash never reuses or deletes another folder; the caller removes its folder on success (TS-12).
- **Replay peer `hbs-peer.exe` [OD-36]:** a test copies it into a scratch install layout under the name of the program it replaces. It reads the session file `<its own file name>.script` beside itself and writes `<its own file name>.journal`. The journal holds the arguments it was started with (one per line, prefixed `# arg `) and then every line it received on stdin, as received. It answers the k-th received line with the `< ` lines that follow the k-th `> ` line of the script, and then carries out a directive line that follows them. It does not compare what it received with the script and knows no JSON: the test compares the journal. `! exit <code>` ends the process (after a request without reply lines: the request was read and is never answered); `! hold` stops answering and keeps reading; a request beyond the script ends it with a fixed non-zero code; end of stdin ends it with 0; a missing script is a message on stderr and a fixed non-zero code.
- **No stub:** the contract package delivers the working supervisor and the peer with their own regression tests (stalled worker with a live descendant is reaped and reported; reap deadline diagnostics; folder exclusivity; the peer replays a three-line script and journals what it got). The supervisor is salvage (`legacy\salvage\supervisor\`, three files), rewritten to this surface: the fixed limits become the `Limits` argument, the old task markers and messages go, the completion-message wait is replaced, the `futures` helper is dropped. This unit is larger than a skeleton unit; the lead sizes it so.
- **Guarantees:** no child of a supervised test outlives the test; a hung child ends the test within `case + reap`; diagnostics name the test and the wait. **Callers must not assume:** the limits are product timeouts; it can kill a process it did not start; it works for GUI programs; the peer checks anything.
- **Left for later:** the fake GDB peer, the stand-in debugger library (design 11; stage 5).

### Contract 45: workspace document service, document part (`hbs_workspace`, G lane, coarse)

- **Crate:** `hbs_workspace` (model, gpui without `gpui_platform`; policy deps `@pure_data`, `hbs_wire`, `hbs_files`). Enters the workspace with the G-lane contract package.
- **Surface (level of detail for the contract author):** one gpui entity, the document service. Operations: open a file by path (background read, UTF-8 check, `TextBuffer`), edit (a list of `hbs_text::Patch`), undo, redo, save, close. State handed out: an immutable snapshot per document (`Arc`): document id, path, `Arc<TextDocument>`, `Revision`, the saved revision, a dirty flag. Events: opened, changed (with revision), saved, save failed (with cause), closed.
- **File IO lives here.** Design 11 gives `hbs_workspace` "문서, 판, 선택, 파일 IO"; the ledger already expects Win32 file calls in this crate. Reading a document and writing it atomically are functions of `hbs_workspace`, run on the background executor. Nothing is added to `hbs_files` for it, so the N-lane contract of `hbs_files` is not touched by the G lane.
- **Guarantees to state:** bytes are preserved (I1); open fails only on IO error or non-UTF-8 (ER-6); no hidden auto-save (I9); a failed save leaves the document dirty and no half-written file (ER-7); one history per document for every kind of edit (ux 4); IO runs on the background executor and state changes on the foreground; a late result for an outdated request is not applied (overview 5).
- **Not in the document part (contract 27):** derived script, plan and checks, registry supply, selection and "go to position", workspace state (DUT profile, bench, target), settings, project folder scanning.
- **Boundary:** no dependency on `hbs_ui` or `hbs_shell`; views adapt its snapshots.
- **Wave package closes:** ACC-1.7 (document part): windowless open, edit, undo, save with byte assertions, including a path with Hangul and spaces and a failing save.

### Contract 46: editor minimum (widget part), document tabs, command palette (`hbs_ui`, `hbs_shell`, G lane, coarse)

- **Reads first:** `docs\interfaces\hbs_ui.md`, `hbs_shell.md`, `docs\spec\ux.md` section 4, interfaces.md 4.3 and 4.4, and the new Zed reference sections.
- **`hbs_ui` (widens contract 3): a multi-line text editing widget, a find-and-replace bar, a picker, a table, a tree.** The kit still knows no other `hbs_` crate (interfaces 4.3), so the editor widget is a controlled part:
  - It is given the text as a read-only source (line count, line text by index, a revision number) and optional highlight ranges; it does not own the document or its history.
  - It owns caret, multi-line selection, scrolling, virtualized fixed-height rows, IME composition (WU-5, WU-6: the composing string is never part of the value), clipboard access, and the keys of editing.
  - It reports intents as events: replace a UTF-8 byte range with text (typing, delete, paste, cut, block indent and outdent, line move and duplicate, comment toggle with a prefix the owner supplies), undo request, redo request, selection change. The owner applies them to the document and hands back the new source in the same foreground turn, so typed text shows before any background re-parse (ux 4).
  - Find and replace (ux 4 lists it in the editor minimum; design 10 leaves only completion, diagnostics and outline to contract 28, and stage 2 wave 1 already needs it): the kit provides the bar (query and replacement fields built on the existing `TextInput`, next, previous, replace, replace all, close, a match count given by the owner) and the widget provides what the bar needs from it: a list of match ranges to mark, a current match, and "reveal this range". The bar reports intents; a replacement is the same "replace a byte range" event as typing. Searching the text is the owner's job (it can exceed 1 ms and belongs on the background executor); matches are counted in characters, not bytes (WU-7).
  - Relation to the existing kit: contract 3 guarantees one text-editing core. The editor widget is a third front on that core beside `TextInput` and `TextArea` (same IME handling, same UTF-16 range rules, same protected keymap). It differs from `TextArea` by being controlled (no own value, no size cap, no own undo) and by drawing through the kit's virtual list and scrollbar. `TextArea` stays for the conversation input. The document says which parts are shared.
  - Not in the widget: completion, inline diagnostics, outline, token colours (contract 28 and `hbs_view_source`, stage 2).
- **`hbs_shell` (widens contract 4): document tabs and the command palette.** The shell still knows no document type (interfaces 4.4): a tab is an id, a title, a dirty mark and an opaque view; the shell reports "close requested" and the registrant answers (close, or keep after the unsaved-changes confirmation). Today's `TabBar` has no close action and no dirty mark; the contract widens it or adds a document tab strip in the kit. The palette lists registered commands (id, title, callback) through the kit's picker and lists only commands that work (design 10). New keys (palette, find, replace, tab keys) are a change of the fixed keymap and belong to this contract (interfaces 4.4).
- **Later `hbs_view_source` (stage 2):** binds the widget to `hbs_workspace` snapshots and `hbs_text` ranges, runs the search, adds completion, diagnostics, outline.
- **Must exist first:** the Zed reference sections for the editor (caret and selection keys, indent, line operations, clipboard, undo, find and replace, IME notes), for tabs and pane (dirty mark, close and its confirmation, tab keys) and for the command palette and picker (`docs\spec\zed-reference.md`; design 12, ux 12). They are a document package before the G-lane contract package.
- **Open point for the contract author:** the unsaved-changes confirmation needs a modal part; the stage-1 kit list (design 12 wave 1) names editor widget, picker, table, tree only **[OD-30]**.
- **Wave packages close:** ACC-1.7: `frame()` record tests, IME cases (Hangul syllables, astral characters), gallery example for the widgets (wave 1); windowless tab open, close, unsaved confirmation and palette invocation (wave 2).

## 5. Fixture and reference-file rules

| Files | Owner (contract) | Version field | How compared | Who reads |
|---|---|---|---|---|
| `packs/std/types/supply.type.toml` | 17 | the major in `type = "supply@1"` | decoded, equals `hbs_catalog::fixtures::supply_v1()` | `hbs_catalog`, `hbs_files`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s1/project/tests/*.hbt` | 15 | `hbt 1` (implicit, design 6.2) | parsed, equals `script_<id>()` | `hbs_script`, `hbs_plan`, `hbs_cli` |
| `fixtures/s1/script/lossless/*.hbt` | 15 | none (byte cases) | the coverage and range properties of contract 15; a test per file asserts its byte property | `hbs_script` |
| `fixtures/s1/script/diag/*.hbt`, `*.diag` | 15 | first line `hbs-diag 1` | the diagnostics of the `.hbt` equal the `.diag` lines exactly (position, severity, layer, kind, range) | `hbs_script` |
| `fixtures/s1/project/duts/*.toml` | 16 | `schema = 1` (profiles) | parsed, equals the tree fixtures; decoded, equals the model fixtures | `hbs_files`, `hbs_bench`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s1/digests/*.txt` | 15, 16, 17, 19 | first line `hbs-digests 1` | `hbs_files::digest(file bytes)` equals the listed value and the owner's Rust digest fixture; the computed registry and run input digests equal `runs.txt` | `hbs_files` |
| `fixtures/s1/runs/*.run.jsonl` | 19 | `record` in the header line | line count equal; line 1 equal after `hbs_wire::record::mask_header`; all other lines byte-equal | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s1/runs/variants.lines` | 19 | first line `hbs-lines 1 record` | each line decodes to the matching element of `line_variants()` and encodes back to the same bytes | `hbs_wire` |
| `fixtures/s1/transcripts/*.transcript` | 18 | first line `hbs-transcript 1 bundle A` | byte-equal per line after `mask_transcript_line` | `hbs_wire`, `hbs_simhost`, `hbs_cli` (also as the replay peer's script) |
| `fixtures/s1/transcripts/variants.lines` | 18 | first line `hbs-lines 1 bundle A` | each line decodes and encodes back to the same bytes | `hbs_wire`, `hbs_cli` (reply mapping table) |
| Rust fixtures, `crates/<crate>/src/fixtures/**` | the crate's contract | none (code) | compared with `==` | downstream tests |

Rules:

1. **Location.** Product data lives where the product ships it (`packs/std/`). Everything that exists only for tests lives under `fixtures/s1/`. Rust fixture code lives in the owning crate's `src/fixtures/` directory (C-2). No source file is shared between crates (policy decision 23); data is shared with `include_str!` / `include_bytes!`.
2. **Hand-made.** A reference file is written from this plan and the design, never copied from the output of the code under test (TS-5, TS-16, FX-3). Digests are computed with an independent tool (`Get-FileHash -Algorithm SHA256`); the registry and run input digests by hashing the text of 3.11 written to a scratch file, and `runs.txt` shows that text. The contract package's report lists the commands.
3. **Read-only for wave packages, checked by the gate.** No wave package has a scope entry for `fixtures/`, `packs/`, `docs/interfaces/` or any `src/fixtures/` directory (section 7.2), so the `paths` stage refuses such an edit. A reference that looks wrong is reported ("리드에게 요청"), not edited.
4. **Regeneration.** Only a contract-change package changes a reference file or a fixture module. A change of format raises the file's version field; a change of content only (a fixture test edited) does not. Because records and transcripts cite digests, an edit of any cited input changes the digest files, the records and the transcripts in the same package.
5. **Bytes.** All fixture files are LF without BOM, except `fixtures/s1/script/lossless/*`. `.toml` files are always LF (gate `format`); TOML inputs with CRLF, BOM or duplicate keys are built from byte literals in test code. Git converts nothing (`* -text`).
6. **Values.** Names are invented (`board_a`, `vbat`, `main`). No address, serial, port or user path appears; stage 1 needs none.
7. **Masking.** A mask is a named list with one function in `hbs_wire` (`MASKED_HEADER_FIELDS` with `mask_header`, `MASKED_TRANSCRIPT_FIELDS` with `mask_transcript_line`); the reference holds `*` at masked places; nothing else is tolerated by a comparison. A test that needs another field masked is a contract request.
8. **Two hand-made forms of one thing are compared early.** Each scenario's record exists as typed events and as bytes, and its steps exist in the plan fixture and in the events. The engine contract unit carries a self-test that every step reference of `events_<id>()` names a node of `runnable_<id>()`; the `hbs_wire` wave package (wave 3, **[OD-23]**) compares the typed events with the bytes before the engine is written.

## 6. Policy changes

**`tools\policy\layers.json`** (scaffold step, exact entries):

| Change | Why |
|---|---|
| `crates.hbs_catalog.extraDeps = ["hbs_script"]` | the type model holds parsed conditions (`twin.*.when`, `safe.confirm`); the condition grammar belongs to `hbs_script` (design 11). Stage 2 needs the same edge for group commands. Consequence: `hbs_catalog`'s wave package runs after `hbs_script`'s (wave 2a, 2b) |
| `crates.hbs_bench.extraDeps = ["hbs_script"]` | the simulation model's `when` entries are conditions of the same grammar (design 7, 14). Same consequence |
| `crates.hbs_engine.extraDeps = ["hbs_record", "hbs_sim"]` | the engine emits `hbs_record::EventBody` (one event model, no copy in the host); `hbs_sim` is used by the engine's scenario tests only (dev-dependency; policy decision 2 counts dev edges). The contract document forbids it as a normal dependency |
| `testBins.map = { "hbs_cli": ["hbs_simhost", "hbs_testkit"] }` | the `hbs_cli` tests launch `hbs-sim.exe` and the replay peer; core mode must build both first |
| `api` rule `knowledge`: add path `hbs_rpc::connect_device` | policy decision 15: the launching names follow `hbs_rpc` |
| no change: `sets`, `pureOrder`, `reach`, `integrationTests` (the `hbs_rpc` exemption stays), other `api` rules, `devOnly` | all stage-1 crates are already listed with their layers |

Grants not needed: `hbs_sim`, `hbs_plan`, `hbs_record` depend only on lower tiers (`hbs_record` does not depend on `hbs_plan`); `hbs_bench` does not depend on `hbs_catalog` (a role's type is a name until the plan binds it). To verify in the scaffold's full gate run: that a binary target in the dev-only crate `hbs_testkit` passes the `layers` stage.

**`tools\policy\wire-fields.txt`** (scaffold step): the 16 names of 3.9. **[OD-10]**

**Root `Cargo.toml`** (scaffold step):

- `members`: add `hbs_text hbs_schema hbs_script hbs_catalog hbs_bench hbs_plan hbs_record hbs_sim hbs_engine hbs_wire hbs_files hbs_run_store hbs_simhost hbs_cli hbs_testkit` (15) **[OD-32]**. `hbs_workspace` is added by the G-lane contract package.
- `[workspace.dependencies]`: a path entry for each `hbs_` crate; external entries `serde = "=1.0.229"`, `serde_json = { version = "=1.0.154", features = ["preserve_order", "raw_value"] }`, `futures = { version = "=0.3.34", default-features = false, features = ["std", "async-await"] }` (`hbs_simhost` adds `executor`, **[OD-38]**), `proptest = { version = "=1.12.0", default-features = false, features = ["std"] }` (already in the lock), `sha2 = "=0.10.9"` (already in the lock), `toml_edit` pinned to one of the two versions the lock holds **[OD-39]**.
- `Cargo.lock`: regenerated by the same package.
- For the lead's ledger (`dependencies.md`): `proptest`, `sha2`, `toml_edit` become "도입됨"; `serde`/`serde_json` are used by `hbs_wire`; `futures` by `hbs_cli` (no `executor`) and `hbs_simhost` (`executor`, the ledger's exception); no new external crate is requested; `hbs_testkit` has no external dependency.

**Per-crate manifests** (scaffold step; complete, so that no later package edits a manifest). The `fixtures` feature of a crate forwards to the `fixtures` feature of each upstream crate named in the third column (C-2); a dev-dependency on an `hbs_` crate with fixtures names `features = ["fixtures"]`.

| Crate | Normal deps | Own `fixtures` feature forwards to | Dev deps | Targets |
|---|---|---|---|---|
| `hbs_text` | none | (nothing) | `proptest` | lib |
| `hbs_schema` | `hbs_text` | `hbs_text` | `proptest` | lib |
| `hbs_script` | `hbs_text`, `hbs_schema` | both | `proptest` | lib |
| `hbs_catalog` | `hbs_text`, `hbs_schema`, `hbs_script` | all three | `proptest` | lib |
| `hbs_bench` | `hbs_text`, `hbs_schema`, `hbs_script` | all three | `proptest` | lib |
| `hbs_plan` | `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench` | all five | `proptest` | lib |
| `hbs_record` | `hbs_text`, `hbs_schema`; optional, switched on by `fixtures`: `hbs_script`, `hbs_catalog`, `hbs_bench` | `hbs_text`, `hbs_schema` and the three optional ones | `proptest` | lib |
| `hbs_sim` | `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench` | no fixtures of its own | `proptest`, `hbs_schema`, `hbs_catalog`, `hbs_bench` | lib |
| `hbs_engine` | `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record` | `hbs_schema`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record` | `proptest`, `hbs_sim` | lib |
| `hbs_wire` | `hbs_text`, `hbs_schema`, `hbs_record`, `serde`, `serde_json` | no fixtures of its own | `hbs_schema`, `hbs_record` | lib |
| `hbs_files` | `hbs_text`, `hbs_schema`, `toml_edit`, `sha2` | no fixtures of its own | `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_record`, `hbs_testkit` | lib |
| `hbs_run_store` | `hbs_schema`, `hbs_record`, `hbs_wire`, `hbs_files` | no fixtures of its own | `hbs_record`, `hbs_testkit` | lib |
| `hbs_simhost` | `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_rpc`, `hbs_wire`, `hbs_files`, `futures` | none | `hbs_testkit`, `hbs_catalog`, `hbs_bench` | bin `hbs-sim` |
| `hbs_cli` | `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record`, `hbs_engine`, `hbs_rpc`, `hbs_wire`, `hbs_files`, `hbs_run_store`, `futures` | none | `hbs_testkit`, `hbs_record` | lib, bin `hbs` |
| `hbs_testkit` | none | none | none | lib, bin `hbs-peer` |
| `hbs_rpc` (existing) | unchanged | none | add `hbs_testkit` | unchanged |

Every new crate has `[lints] workspace = true` and exactly one integration test target `tests/<crate>.rs` with modules (AR-5).

**Per-crate `clippy.toml`** (scaffold step): a copy of `tools\policy\clippy-pure.toml` in each of the nine pure crates; a copy of the root `clippy.toml` without the spawn-ban block in `crates\hbs_testkit\`. No other copy.

**`tools\README.md` "Policy decisions to confirm" this plan relies on (stay as they are):** 1 and 2 (same-tier and dev edges forbidden, hence the three grants), 3 (`proptest` only), 4 and 5 (no `std::path`, no print macros, no `std`/`core` names in pure crates, tests included: paths stay in IO crates, pure fixtures embed data; `#[path]` is forbidden in pure crates, so fixture modules sit under `src/`), 6 (spawning only in `hbs_rpc` and `hbs_testkit`: `run_bounded` takes program and arguments), 11 (`hbs_wire` and `hbs_files` see only pure data crates), 12 (`hbs_simhost` without `hbs_engine`; `hbs_cli` without `hbs_adapter`), 14 (`hbs_testkit` without `hbs_` crates), 18 (the stub marker is counted in `.rs` only, so documents may name it), 20 (the `hbs_rpc` test-target exemption), 23 (no shared source file).

**What the gate builds.** Every cargo step of the gate runs with `--all-features`, so `fixtures` is on in every gate run, and the `hbs.exe` and `hbs-sim.exe` the tests launch are built with fixture code linked in. No product path may call a fixture; today only review sees that **[OD-24]**. An ad-hoc `cargo.ps1 test -p <crate>` needs `--all-features` too, and an ad-hoc run of the `hbs_cli` tests needs the two other binaries built first.

**Document follow-ups for the lead** (not policy files): interfaces.md 4.10 for the device-connection intake **[OD-37]**; the `block_on` sentence of `dependencies.md` and of `hbs_rpc.md` if **[OD-38]** is answered differently; TS-11's pointer to the model supervisor; the verdict line of design 14 **[OD-13]**.

## 7. The work cut

### 7.1 Producing the contracts

**Step 0 (lead).** Decide the open decisions marked "blocks" in section 8.

**Step 1: scaffold package `S1-C0`** (N lane, alone; the only stage-1 N package that touches shared files) **[OD-32]**. Protected entries of its scope: `Cargo.toml`, `Cargo.lock`, `tools/policy/layers.json`, `tools/policy/wire-fields.txt`, `crates/hbs_rpc/Cargo.toml`, and for each of the 15 new crates `crates/<crate>/Cargo.toml` and, where section 6 says so, `crates/<crate>/clippy.toml`. Its `path` entries: `crates/<new crate>/src/**`, `fixtures/README.md`. It creates: the manifests of section 6 complete (features and forwarding included); `src/lib.rs` (crate doc line and, where the crate has fixtures, an empty `fixtures` module behind the feature) and, for the three executables, `src/main.rs` (an empty `main`); `fixtures/README.md` stating the rules of section 5. Acceptance: the full gate passes with 18 members; no later stage-1 package needs a manifest, lock, clippy or policy edit.

**Step 2: contract units in dependency order.** A skeleton names types of the crates it depends on, and its fixtures call their fixture helpers, so a unit starts when the units in its "needs" column are merged. Units of one row touch disjoint paths and run in parallel. The description document of a unit is written by the same agent as its skeleton.

| Row | Unit (contract) | Needs merged | Paths (besides `docs/interfaces/<name>.md`) |
|---|---|---|---|
| a | `hbs_text` (13) | scaffold | `crates/hbs_text/**` |
| a | `hbs_rpc` device side (20): document, skeleton, working `wait_until` | scaffold | `crates/hbs_rpc/src/**`, `docs/interfaces/hbs_rpc.md` |
| a | `hbs_testkit` (47): working supervisor and replay peer | scaffold | `crates/hbs_testkit/**` |
| b | `hbs_schema` (14) | 13 | `crates/hbs_schema/**` |
| c | `hbs_script` (15) | 14 | `crates/hbs_script/**`, `fixtures/s1/project/tests/**`, `fixtures/s1/script/**`, `fixtures/s1/digests/tests.txt` |
| d | `hbs_catalog` and the std pack (17) | 15 | `crates/hbs_catalog/**`, `packs/std/**`, `fixtures/s1/digests/types.txt` |
| d | `hbs_bench`, `hbs_files` (16) | 15 | `crates/hbs_bench/**`, `crates/hbs_files/**`, `fixtures/s1/project/duts/**`, `fixtures/s1/digests/duts.txt` |
| e | `hbs_plan` (43) | 16, 17 | `crates/hbs_plan/**` |
| e | `hbs_record` (19, pure part) with the reference records | 16, 17 | `crates/hbs_record/**`, `fixtures/s1/runs/**`, `fixtures/s1/digests/runs.txt` |
| e | `hbs_sim` (44, pure part) | 16, 17 | `crates/hbs_sim/**` |
| f | `hbs_engine` (21, engine part) with the port scripts | 43, 19 | `crates/hbs_engine/**` |
| f | `hbs_wire` (18), `hbs_run_store` (19, store part) with the transcripts | 19 | `crates/hbs_wire/**`, `crates/hbs_run_store/**`, `fixtures/s1/transcripts/**` |
| g | `hbs_simhost` (44, host part), `hbs_cli` (21, CLI part) | f | `crates/hbs_simhost/**`, `crates/hbs_cli/**` |

- The same timelines are written four times by hand: plan fixtures (43), events and records (19), port scripts (21), transcripts (18). The lead should give 43 and 19 to one agent and the transcripts to an agent who has the records in front of it; rule 8 of section 5 names the cross-checks.
- Each unit's acceptance: the skeleton compiles; fixtures return values; every function marked "real" has its test; a fixture self-test per embedded data file (its stated byte properties hold); the core gate passes; `NotInThisStage` appears only as section 4 says. After row g the lead runs the full gate and sets contracts 13-21, 43, 44, 47 to "골격 병합".

**Step 3: G lane.** Document package for the three Zed reference sections, then one G-lane contract package for 45 and 46 (protected: root `Cargo.toml`, `Cargo.lock`, `crates/hbs_workspace/Cargo.toml`, and the manifests of `hbs_ui` and `hbs_shell` if dev-dependencies change). It touches no N-lane crate. It can run while the N wave packages run; it must not overlap in time with another package that edits the root manifest (none after `S1-C0`).

### 7.2 Implementation packages (waves of design 12)

Scope of every package, for its crate only: `path crates/<crate>/src/*.rs`, `path crates/<crate>/src/<dir>/**` for each implementation directory the brief grants (never `src/fixtures/`), and `path crates/<crate>/tests/**`. Scope globs have no exclusion, which is why the fixture directory is kept out by not granting it. No protected entry. `base` is the main commit that holds all contracts (and the previous wave).

| Id | Wave | Wave in design 12 | Lane | Crate | Extra `crate` entries | Contract documents it reads | Acceptance |
|---|---|---|---|---|---|---|---|
| S1-1 | 1 | 1 | N | `hbs_text` | `hbs_schema`, `hbs_script` | `hbs_text.md` | ACC-1.1 as in contract 13 |
| S1-2 | 1 | 1 | N | `hbs_schema` | `hbs_script`, `hbs_catalog`, `hbs_bench` | `hbs_schema.md` | ACC-1.2 as in contract 14 |
| S1-3 | 1 | 1 | N | `hbs_rpc` (device side) | `hbs_simhost`, `hbs_cli` | `hbs_rpc.md`, `hbs_testkit.md` | ACC-1.3 as in contract 20; the crate's own supervisor removed |
| S1-G1 | 1 | 1 | G | `hbs_ui` (editor widget, find bar, picker, table, tree) | `hbs_shell` | `hbs_ui.md`, Zed reference | ACC-1.7 widget part |
| S1-4 | 2a | 2 | N | `hbs_script` | `hbs_catalog`, `hbs_bench`, `hbs_plan` | `hbs_script.md`, `hbs_text.md`, `hbs_schema.md` | ACC-1.4; references: every `.diag` |
| S1-7 | 2a | 2 | N | `hbs_files` | `hbs_run_store` | `hbs_bench.md` (files part), `hbs_catalog.md`, `hbs_schema.md` | ACC-1.9 file part: tree equality for all five TOML files, repeated key refused, all digest files |
| S1-5 | 2b | 2 | N | `hbs_catalog` | `hbs_plan`, `hbs_sim` | `hbs_catalog.md`, `hbs_schema.md`, `hbs_script.md` | ACC-1.9 type part |
| S1-6 | 2b | 2 | N | `hbs_bench` | `hbs_plan`, `hbs_sim` | `hbs_bench.md`, `hbs_schema.md`, `hbs_script.md` | ACC-1.9 DUT and model part |
| S1-G2 | 2 | 2 | G | `hbs_shell` (tabs, palette) | none | `hbs_shell.md`, `hbs_ui.md`, Zed reference | ACC-1.7 tab part |
| S1-8 | 3 | 3 | N | `hbs_plan` | `hbs_engine` | `hbs_plan.md` and the documents of contracts 14 to 17 | ACC-1.10 plan part; references: `plan_<id>()` |
| S1-9 | 3 | 3 | N | `hbs_record` | `hbs_engine`, `hbs_wire` | `hbs_record.md` | ACC-1.10 record part; references: `result_<id>()`, `exit_<id>()` |
| S1-10 | 3 | 3 | N | `hbs_sim` | `hbs_engine`, `hbs_simhost` | `hbs_sim.md`, `hbs_catalog.md`, `hbs_bench.md` | ACC-1.10 sim part |
| S1-12 | 3 | 5 | N | `hbs_wire` | `hbs_run_store`, `hbs_simhost`, `hbs_cli` | `hbs_wire.md`, `hbs_record.md` | contract 18 tests; references: all transcripts, records and both `variants.lines` |
| S1-G3 | 3 | 3 | G | `hbs_workspace` (documents) | none | `hbs_workspace.md`, `hbs_text.md` | ACC-1.7 document part |
| S1-11 | 4 | 4 | N | `hbs_engine` | `hbs_cli` | `hbs_cli.md` (engine part), `hbs_plan.md`, `hbs_record.md`, `hbs_sim.md` | ACC-1.5; references: `events_<id>()`, `script_<id>()` |
| S1-13 | 4 | 5 | N | `hbs_run_store` | `hbs_cli` | `hbs_record.md` (store part), `hbs_wire.md` | contract 19 store tests; references: all records |
| S1-14 | 4 | 5 | N | `hbs_simhost` | `hbs_cli` | `hbs_sim.md` (host part), `hbs_wire.md`, `hbs_rpc.md`, `hbs_testkit.md` | contract 44 host tests; references: the real-simulator transcripts and `sim_faults` |
| S1-15 | 5 | 5 | N | `hbs_cli` | `hbs_simhost`, `hbs_run_store`, `hbs_wire` | `hbs_cli.md` and all of the above | ACC-1.6; references: all records, all transcripts |
| S1-D2 | 5 | (document package) | N | documents | none | this plan's outcomes | name scan and link check |

- Packages of one wave do not overlap: each owns one crate directory.
- Wave 2 has an inner order: `hbs_catalog` and `hbs_bench` call `hbs_script::parse_condition` when they decode, and their acceptance is the decoded value, so they start when S1-4 is merged. With two build slots this costs no time: wave 2 has four N packages.
- `hbs_wire` is pulled from wave 5 to wave 3, and `hbs_run_store` and `hbs_simhost` to wave 4 **[OD-23]**. The codec needs only types and labels that exist after wave 1. In wave 3 it compares the hand-written typed events with the hand-written bytes before the engine is built against one of them; left in wave 5, a slip between the two forms is found three merges late and needs a contract-change package. `hbs_cli` stays last.
- The last package of each crate removes that crate's `NotInThisStage` variants. After S1-15 the lead runs `gate.ps1 -Mode full -StageEnd`, the scenario run of S1-15 is the stage scenario, and bundle A is frozen (ACC-1.8, **[OD-41]**).
- Build slots are two for N and G together; at most two wave packages build at a time whatever the table allows.

## 8. Open decisions

"Blocks" = the named package cannot write its skeleton, document or reference without an answer. "Can wait" = the recommendation is safe to build on and can change before the freeze with a small contract change.

| # | Question | Options | Recommendation and reason | Blocks |
|---|---|---|---|---|
| OD-1 | How is the pure engine driven? | (a) blocking `DevicePort` and `Clock` traits called by an engine loop; (b) a state machine: `handle(Input) -> Vec<Effect>` | (b). A pure crate has no threads; stage 3 needs several calls in flight (parallel safing), control input during a call and stream events, which a blocking loop cannot take. Choosing (a) now means rewriting the engine at contract 32 | contract 21 skeleton |
| OD-2 | How does a level reading travel, and may a verb and a reading share a name? | (a) `device.invoke` with `verb` = reading name, one name space per type; (b) a second field or method for readings | (a). It is the sketch of design 4 unchanged (`invoke` already returns `values`); the name-space rule is a load-time check (`member-duplicate`) | 17, 18 |
| OD-3 | Type-file keys design 14 does not show: reading fields, `poll_period`, enumeration `values`, twin `input`, twin `fields` | as section 1.2; or two separate readings instead of fields for `setpoint` | Section 1.2. Fields are the mechanism design 3 already uses for events (`halted{reason, pc}`); `requires_fresh = ["setpoint"]` needs one reading | 17 |
| OD-4 | Simulation model: start state of a twin and rule timing | (a) `[initial.<role>]` plus the activation rule of contract 44; (b) no start state: the foreign-setpoint case is process-free only | (a). Without a start state the scenario "남의 설정값" cannot run through real processes | 16, 44 |
| OD-5 | Simulated session on `device.open`: values of `instance`, `driver`, `address`, endpoint, channel; meaning of `manifest_sha256` for the simulator | as 3.8; or simulator-specific methods | 3.8. No message beyond the design-4 sketch; `manifest_sha256` = registry digest keeps "both sides agree on the static declarations" | 18, 44 |
| OD-6 | How does `hbs-sim.exe` get the type files, DUT profile and model? | (a) argv `--input <kind> <digest> <path>` pointing into the run's input store; (b) a configure message; (c) embedded data | (a). It is the input passing rule applied once more (path plus digest, bytes read by the process that uses them), needs no new message, and one process per run keeps twin state clean. Stored files are named by digest, so the simulator does not check the profile name against the file name (contract 16) | 21, 44 |
| OD-7 | Where the std pack lives and how the executables find it; pack manifest in stage 1? | (a) repository `packs/std/`, installed beside `hbs.exe`, fixed list of type files until contract 23; (b) embed type files in the binary; (c) a `--packs` option | (a). Design 4 names `<설치>\packs\`; embedding is a back door around "same format, same path" (I14); an option is a new setting. The fixed list is one constant that contract 23 removes | 17, 21 |
| OD-8 | Result of a preflight refusal in `hbs run` | (a) exit 2, record = header + `refused` + tail, no child; (b) exit 3 (nothing ran); (c) exit 2 and no run folder | (a). A refusal is an error, not an empty selection (CI must tell them apart), and a record keeps it visible. Consequence stated in 1.3: stage 1 cannot show a run-time argument refusal through `hbs run` | 19, 21 references |
| OD-9 | Does a stage-1 simulated run store a safe plan at start and safe, confirm and record an end state at the end? | (a) yes; (b) no, only `invoke` and `sim.advance` | (a). Bundle A is frozen "after a real consumer used it"; (b) would freeze `device.safe_plan` and `device.safe` unused | 18, 19, 21 |
| OD-10 | `wire-fields.txt` cannot list generic names (`id`, `type`, `value`, `in`, `step`, ...) without failing on legitimate literals | (a) list only the 16 distinctive names now; (b) change the scan first (for example: a second list checked only in quoted-key form, or per-name crate exceptions); (c) rename fields | (a) now, (b) as a tools package before the bundle-A freeze. (c) would leave the design's field names for the sake of a scan | section 6 |
| OD-11 | Run folder name, place of the input store, who picks the run id | as contract 19 (`<out>\<utc>-<8 hex>\`, shared `<out>\inputs\`, the caller picks the id and takes the next one on a clash); or inputs inside each run folder | Contract 19. Design 7 asks for content addressing "between runs", which needs a shared place; an existing folder is never reused | 19 |
| OD-12 | Judging level conditions in a window without bundle B | as 2.3: poll at `d + k·p` and at the window end; the rule stated on evidence intervals; reasons 관측 공백, 표본 부족, 가장자리에 걸침, 약한 근거 | 2.3. It is design 6.5's rule for polled levels with the watermark replaced by "a sample was asked at the window end and no stretch exceeds the period". Stating it on intervals keeps it honest when a reply takes time (a bench); with the twin it reduces to instants. Contract 29 replaces polling by streams where a type has them | 43, 21, references |
| OD-13 | Record header fields, mask list, `source` and `clock` on every line, `virtual` as the clock of a simulated run, member order | as 3.10: `source` last (the order of design 14's action line); the verdict line gets `clock`, `source` and `value`, which design 14's printed verdict line does not show | 3.10, and the lead amends the printed verdict line in the same change. The same chapter says every line carries the source, and honesty rule 4 gives every time a clock; stage 2 takes reference tests from that chapter (TS-4) after the record core is frozen | 19 |
| OD-14 | Fold: weight of 미평가, 건너뜀, 판정 없음; exit code when both a failure and an error exist; effect of 정리 실패 | as 3.7 (three weightless verdicts; 4 before 2 before 1; cleanup failure changes neither verdict nor code) | 3.7. Design 6.7 gives the order of five verdicts and says teardown failure does not rewrite the verdict; design 7 puts code 4 first | 19 fold fixtures |
| OD-15 | Origin: order for "an adapter may only lower"; origin of `supply.output` | order `unknown < commanded_unconfirmed < commanded < acknowledged < setpoint_readback < measured`; `output` = `setpoint_readback` | As listed. The order is needed now: the host checks a reported origin against the type's ceiling (HB-25) and the precondition names a lowered origin | 14, 17 |
| OD-16 | `rejected` is both an `outcome` and an error; shape of the error object; outcome words of the record | error object {`code`, `message`, `data` {`kind`, `detail`?}} with `code` 1 to 6 by kind and `message` = the kind's spelling; or one code for all kinds; or JSON-RPC's own codes for `unsupported` and `out_of_range`. Record words `device_rejected` and `adapter_rejected` | As listed. `hbs_rpc` requires an integer code and a string message; fixing both keeps error lines byte-exact and keeps meaning out of free text; one family of codes means hosts decode one shape. The two refusals are recorded as different words (ER-3) | 18, 19 |
| OD-17 | Bundle of `device.cancel`, `device.kick`, `device.health`, `log` | A, B or C | C for cancel, kick, health (their consumer is the ladder and arming of stage 3); B for `log`. None is needed by the slice | can wait |
| OD-18 | Termination policy for `hbs-sim.exe` in stage 1 (`SafeOnEof` is contract 31) | (a) `Cooperative`; (b) `OwnedTree` | (a). HB-1 keeps `OwnedTree` for agents and test peers; the simulator exits on EOF by contract 44; a simulator that does not is recorded as `sim_not_exited`, not killed | 21 |
| OD-19 | `hbs_text`: lone CR; history limit; where line diff is contracted | CR is content; history bounded by 200 steps and by 64 MiB of snapshot data, whichever comes first; diff with contract 27 | As listed. Design 6.2 names LF and CRLF only. A snapshot of a 10 000-line file costs about a megabyte if nothing is shared, so 200 unshared steps would be near 200 MB; the byte bound keeps the worst case fixed and leaves sharing to the implementer. No stage-1 consumer needs diff | can wait (the enum and the constants follow the recommendation) |
| OD-20 | Unit questions: factor of `kB`/`MB` (1000 or 1024), `degC` offset arithmetic | decide with the contract that widens `hbs_schema` (OD-42) | Leave temperature and data units out of the stage-1 table; nothing in the slice uses them | can wait |
| OD-21 | Format version key in `*.sim.toml` and type files (design 14 shows none) | optional `schema = 1`, absent means 1 | As listed, the same rule as the `hbt 1` line (design 6.2) | can wait |
| OD-22 | Where TOML schema knowledge lives | (a) `hbs_files` parses to a ranged `Tree` (type in `hbs_schema`), pure crates decode it; (b) `hbs_files` fills the model structs directly | (a). Decoding and its diagnostics are testable without IO, and key and value ranges are what stage-2 form edits patch | 14, 16, 17 skeletons |
| OD-23 | Order of the implementation packages | (a) as 7.2: wave 2 in two steps, `hbs_wire` in wave 3, `hbs_run_store` and `hbs_simhost` in wave 4, `hbs_cli` in wave 5; (b) the design-12 table as printed, with an inner order in wave 5 (wire, then store and simulator host, then CLI) and the same inner order in wave 2 | (a). The inner order of wave 2 is forced by the two grants in both options. Moving the codec forward lets the two hand-written forms of each record be compared before the engine is written, and shortens the tail of the stage | the wave schedule, not the contracts |
| OD-24 | Fixtures behind a cargo feature; how product code is kept from calling them | (a) feature `fixtures` with forwarding, reviewer rule only; (b) the same plus a gate rule: a `fixtures` path of an `hbs_` crate may appear only under `tests\` and inside `src\fixtures\`, and one full-gate step builds the binaries without features; (c) fixture crates of their own | (b). The gate builds everything with all features, so gate-built executables link fixture code, among it a runnable plan the planner would refuse. The guard takes its checks from the declarations, not from the plan (2.3), so that plan cannot weaken a check; the scan rule makes "nothing calls it" checked. The feature and its forwarding are needed for the scaffold; the rule is a tools change by the lead | scaffold manifests (the feature); the gate rule before wave 4 |
| OD-25 | Bare type name (`uses supply`, `type = "supply"`) without `hbstudio.toml` | resolve to the single registered major; two majors are `Ambiguous` | As listed until the project file pins versions (contract 23) | can wait |
| OD-26 | Exit code of usage and load errors; stdout form of `hbs run` | exit 2, no run folder; stdout: one line per test `[시뮬레이션 실행] <판정 낱말>: <제목>`, a line per end state that is not 확인됨, "DUT 모델 없음" when it applies, last line the run folder | As listed. Tests assert the test lines exactly (stage label, fixed verdict word with its reason, title), because ER-8 forbids calling 판정 없음 a pass and only an exact check catches that; other lines are asserted by presence | 21 document |
| OD-27 | Names of diagnostic kinds design 6.9 does not list (2.1, 2.2, decode kinds) | as written in this plan | The contract authors fix the final spelling in their documents; contract 22 merges them into the error corpus | 15, 16, 17, 43 (names only) |
| OD-29 | Precondition of `supply.on` in stage 1 and the names of its refusals | always re-read `setpoint` before every `on` (no freshness memory); `limit_refused` (values out of limits), `limit_unbound`, and `precondition_unverified` with a cause: `read_failed`, `read_rejected`, `read_not_sent`, `read_unknown`, `field_missing`, `value_unreadable`, `origin_lowered` | As listed. Stricter than design 7 and without invalidation tracking, which arrives with the guard of stage 3. The causes are in the record core so that the frozen record can tell them apart; the names are new | 21, 19, references |
| OD-30 | G lane: a modal part for the unsaved-changes confirmation in stage 1; one or two wave-1 packages for `hbs_ui` | contract author proposes | Add the modal to the stage-1 kit list or let the shell report "confirmation needed" to the registrant; split `hbs_ui` into editor widget with find bar, and picker, table, tree, if the skeleton pre-declares the modules. (Where document file IO lives is not open: design 11 gives it to `hbs_workspace`.) | G-lane contract only |
| OD-31 | How a fault of the run (simulator lost, launch or handshake failed, simulator did not exit) appears in the record core | (a) a `fault` line, `leave` flow `port_lost`, end state `unknown` for every opened role, folded to exit 2; (b) members on the tail; (c) nothing in the record, exit code from the host | (a). Without a line the fold of the record cannot give the exit code the host must return (a lost simulator after a passed test would fold to 0), and the loss would not be visible in the result. The teardown of the test in progress cannot be sent and is recorded as not run by the flow word, not as a row of failed calls | 19, 21 |
| OD-32 | The scaffold enters all 15 crates into the root manifest, lock and policy as empty libraries before their contract units | (a) one scaffold package, then contract units that touch no shared file; (b) each contract unit adds its own crate (the letter of design 12 and interfaces.md) | (a). With (b) every unit edits the root manifest and the units must run one at a time (lead decision 3). The scaffold is the first part of the stage-1 contract; no wave package starts before the units are merged | scaffold |
| OD-33 | Meanings of the safe plan in bundle A: `target`, the instants `delay_ms` and `grace_ms` count from, `revision` | as 3.8: `target` = the name of the verb that reaches the safe state (later the word for "leave as it is" where a type allows it); delay from the start of the plan's execution; grace = time an uninterruptible action may go on; revision rises by one, a stale one is `out_of_range` | As listed. Design 4 and 7 say "target state" and "start delay"; a verb name is what a data-defined type can declare for every type of design 3. Stage 1 uses one entry with zeros, so this is the place where the freeze fixes meanings no consumer has stressed | 18 |
| OD-34 | Exit code of a simulated run whose end state is not 확인됨 | (a) 2; (b) 4; (c) no effect on the code | (a). Design 7 defines 4 for benches. A twin that does not reach its safe state is a defect of the type file or the simulator and must not exit 0 | 19 fold fixtures |
| OD-35 | Do judging lines in `setup` and `teardown` count as checks of the test? | (a) never: a passing one changes nothing, a failing one is 준비 실패 (오류) or 정리 실패; (b) they count like body lines | (a). Design 6.6 gives the failing cases; (b) would let a test whose body judges nothing be called 통과 because of a cleanup check, against "판정 없음 is never a pass" | 19 fold fixtures |
| OD-36 | How the host's request lines are observed, and how the failure half of bundle A gets a consumer before the freeze | (a) the replay peer of design 11 rule 5 as a binary of `hbs_testkit` in stage 1, placed as `hbs-sim.exe` in a scratch layout; (b) a port seam inside `hbs_cli` and an in-process replay; (c) drop the check and rely on the simulator's own transcript test | (a). The design already assigns this tool to `hbs_testkit`; it checks what really crosses the process boundary, gives `peer_faults` and `sim_lost` a deterministic driver, and adds no switch to a product binary. Cost: contract 47 grows | 47, 21 |
| OD-37 | `hbs_rpc` on device connections: dropping and counting malformed lines and lossy messages under pressure amends the frozen contract-10 guarantee; `Urgent` gets a pending-request slot of its own | (a) amend for `connect_device` and `serve_stdio` only, with `Event::Dropped` and a cumulative count; (b) keep the old guarantee and let a flood end the connection | (a). Design 4 asks for reserved slots so that malformed lines and logs cannot starve safe; without the pending slot an urgent request is refused while 32 normal ones are outstanding. The lead edits interfaces.md 4.10 | 20 |
| OD-38 | Where the wait on an `hbs_rpc` future lives | (a) deadline wait `wait_until` in `hbs_rpc` (contract 20's item); a wait without a limit uses the `futures` executor the ledger already allows (only `hbs_simhost` needs it); (b) both in `hbs_rpc`, and the ledger and `hbs_rpc.md` sentences change | (a). No ledger change; the host never waits without a limit | scaffold manifests (`futures` features), 20 |
| OD-39 | TOML version | `toml_edit` 0.22 line (TOML 1.0) or 0.25 line (TOML 1.1); both are in the lock through gpui | The 1.0 line if it is in the Windows graph: project files are also read by users' editors and other tools, and 1.0 is the published stable grammar. It is a format decision, not a lock detail | scaffold |
| OD-40 | Constants that appear in byte-exact references or bound a run | `CALL_DEADLINE_MS` = 5000; `HostLimits::PRODUCT` = `sim_reply` 10 s, `reap` 5 s; `host.name` and `tool.name` = `hbs`; `adapter.name` = `hbs-sim` | As listed, as engine constants with their reasons (ST-3): the twin answers at once, the limits only bound a broken simulator, and `sim_reply` must exceed the call deadline | 18 transcripts, 21 |
| OD-41 | What the freeze of bundle A and the record core covers after one type and one consumer; what an added member means; what the host does with an unknown field | Freeze: the method set, member names and order, the error object, the record line kinds and their members. Opaque members (`settings`, `target`, `identity`, `ratings`) keep only their JSON type; their content is defined later. Any added member or enumeration value is a contract change that raises the version line of the reference files. Unknown field or spelling in a reply: (a) the reply is not understood, result 알 수 없음; (b) accepted and recorded | Freeze scope as listed; (a) for stage 1: protocol 1 defines exact shapes and a safety reply with an unknown member must not be read as "commanded". interfaces.md says a bundle is not frozen looking at one type; the lead decides whether stage 1 freezes or only pins | the unknown-field rule: 21; the freeze scope: before the freeze |
| OD-42 | Owners of parts left for later that no listed contract covers | `hbs_schema` (more units, value types, tolerance): contract 22 for value forms and 24 for units, registered as widening 14; `hbs_text` diff: contract 27; CLI subcommands and options (`check`, `plan`, `--test`, `--tag`, `--image`, `--require`, `safe`): a CLI contract before stage 2 or 3 | As listed; the lead registers them in interfaces.md | can wait |
| OD-43 | Later static checks that touch stage-1 references: "a line that energizes without a setting" (design 5) against `foreign_setpoint.hbt` | (a) a warning; (b) an error, and the scenario becomes process-free | (a). The run-time precondition is the guard; a warning keeps the through-process proof of "남의 설정값" | can wait until contract 25 |
| OD-44 | The word `unknown` among a reading's values has no declared meaning; `always main.output != on` holds while the state is not known | a type-file key that names the word meaning "not known", making conditions over it 판정 불가 | Decide with contract 24. Stage 1 infers nothing from the word | can wait |
| OD-45 | Nothing mechanical removes the stage-1 subset boundary (`NotSupportedYet`) when contracts 22 to 25 widen it | a second marker in the gate's stage-end check, per stage | A tools follow-up by the lead; the plan uses one identifier everywhere so that one check can count it | can wait |

(OD-28 is not used.)

## 9. CRITIQUE HANDLING

Four critics reviewed the first version of this plan: coverage (Cov), downstream (Down), safety (Safe), Rust (Rust). Findings are numbered in the order each critic listed them. "Accepted" means the plan was changed as the last column says. No blocker or major finding was rejected outright; where the remedy differs from the critic's suggestion, or the stated mechanism was not confirmed, the row says so.

### Blockers and majors

| Finding | Decision | What changed |
|---|---|---|
| Down-B1, Rust-M4: `hbs-sim.exe` fails `name-mismatch` on files read from the input store | accepted | `decode_dut_profile` takes `expected_name: Option<&str>`; the host passes the name from the user's path (`profile_name_of`), the simulator passes none; the name rule is defined as "file name without `.dut.toml`"; `hbs_simhost` test with a differently named file (contracts 16, 44, OD-6) |
| Cov-F1, Down-M1, Rust-M3: `hbs_catalog` and `hbs_bench` need `parse_condition` implemented | accepted | wave 2 has an inner order: 2a `hbs_script`, `hbs_files`; 2b `hbs_catalog`, `hbs_bench` (7.2, section 6, OD-23). The skeleton rule is kept; the parser is not delivered by the contract unit |
| Cov-F2, Down-M2, Rust-M2: contract tiers contain units that need each other | accepted | 7.1 lists units by real dependency (rows a to g, with a "needs merged" column). `StepRef` and `ScopeSeg` moved to `hbs_schema`, so `hbs_record` no longer depends on `hbs_plan`; digests are written per owner (`fixtures/s1/digests/`), so no unit waits for another unit's bytes |
| Down-M3, Rust-M1: the `fixtures` feature is not forwarded to upstream fixtures | accepted | C-2 and section 6: each `fixtures` feature forwards to the upstream fixtures it calls; the manifest table has a column for it. The cross-crate failure (a downstream test builds an upstream fixture module whose own upstream is off) follows from cargo's feature rules. The failure of clippy pass 1 that Rust-M1 states was not confirmed: the gate passes `--examples`, which may bring dev-dependency features in; forwarding makes the question moot |
| Cov-F3, Safe-M7 (c, d): exit code 4 for an incomplete record was dropped; store failure had no code | accepted | `ExitCode::Unconfirmed = 4`; rule 5 of 3.7 tests it first; a store error after the run folder exists returns 4 (contract 21); fixture `events_truncated()`; `RunRecord::trailing` keeps a torn last line |
| Cov-F4, Safe-M14: no fixture for 판정 없음 and the other honesty verdicts | accepted | scenario `no_verdict` through `hbs run` (exit 0, word 판정 없음, `checks` 0); process-free cases for weak origin, observation gap, edge straddle, too few samples, earlier error, failing setup and teardown lines (1.3, 1.4); stdout verdict words are asserted exactly (OD-26) |
| Cov-F5, Safe-M12, Down-M13, Rust-M10: the failure half of bundle A and several record variants had no hand-written line and no consumer; the error object lacked `code` and `message` | accepted | error object {`code`, `message`, `data`} with fixed codes and a typed `ErrorObject` in `hbs_wire` (3.8, OD-16); transcripts `sim_faults` (the real simulator answers it) and `peer_faults` (the host consumes it through the replay peer); `variants.lines` for messages and for record lines; opaque members listed; safe-plan meanings and freeze semantics are open decisions OD-33 and OD-41 |
| Cov-F6, Down-M11: no expected-events fixtures for the run-time limit refusal and the "not re-read" case | accepted | process-free cases `limit_runtime` and `precondition_<cause>` with plan, port script, events and result fixtures (1.4, contracts 19, 21, 43) |
| Cov-F7: result of judging lines in setup and teardown contradictory | accepted | 2.3 and fold rules 1 to 3 of 3.7 follow design 6.6 (setup: 오류; teardown: 정리 실패, verdict not rewritten); whether such lines count as checks is OD-35 (recommended: never); fixtures `setup_expect_fails`, `teardown_expect_fails`, `teardown_action_fails` |
| Cov-F8, Safe-M7 (a, b), Rust-M5: a lost simulator is not representable in the record; the exit code contradicted the fold | accepted | record line `fault`, `leave` flow `port_lost`, end state `unknown` after a lost port, fold rule 4 and 5; reference `sim_lost.run.jsonl`; process-free case `port_lost` (2.3, 3.7, 3.10, OD-31) |
| Cov-F9: valid HBT 1 productions without a stage-1 result | accepted | 2.1 rows for the vendor action, the bare-source condition, lines under an unsupported or broken head (`Uninterpreted`), refused number forms (`number-invalid`); the unnamed leading value is typed in the syntax layer (`Action::primary`) and judged by the plan (`primary-undeclared`); a corpus case for each |
| Cov-F10, Safe-M10: "정격 하한 미만" had no place in the record | accepted | `below_min` on the action line (limit entries), also for the read-back path; `LimitBinding::min_origin`; scenario `no_verdict` runs at 5 V and its reference holds both forms |
| Cov-F11: "lossless" not provable against `hbs_script` | accepted | contract 15 defines the observable: line coverage and exact token ranges, with a property test and per-file token checks |
| Cov-F12: reference fixtures inside the scope of the package they judge | accepted | fixture code in `src/fixtures/`; wave scopes are `src/*.rs`, granted directories and `tests/**` (C-2, section 5 rule 3, 7.2) |
| Cov-F13: find and replace moved out of contract 46; relation to the existing kit missing | accepted | contract 46: find bar in the kit, match marking and reveal in the widget, search by the owner; relation to `TextInput`, `TextArea`, `TabBar` stated; `hbs_ui.md`, `hbs_shell.md`, `ux.md` are inputs |
| Cov-F14, Down-M14: OD-30 (file IO in `hbs_files`) would change the N-lane contract | accepted, other remedy | design 11 gives document file IO to `hbs_workspace`; contract 45 says so, `hbs_files` gets nothing for it, the G-lane contract touches no N-lane crate; OD-30 keeps only the modal and the package split |
| Down-M4: the plan IR lacks the safe verb, the confirm observation and the channel | accepted | `PlanRole::safe` (`PlanSafe`); `Input::Started { opened }` gives the channels; `SafeResult` carries per-channel results (3.5, 3.6) |
| Down-M5, Safe-M5: record lines must carry `source` but no type had it; `scope`, `stage`, precondition reading untyped | accepted | `Event { n, source, body }`; `create_run(.., source)`, `StoreError::SourceMismatch`, `FoldError::MixedSource`; `RunTarget::source()` is the one origin of the label; typed `ScopeKind`, `RefusalStage`, `precondition` {`reading`, `cause`} |
| Down-M6: `Tree` range conventions not fixed | accepted | eight range rules in contract 14; `TreeBuilder` implements exactly them; `hbs_files` reports if a rule cannot be met from the parser's spans |
| Down-M7, Rust-M9: result scale of decimal arithmetic not fixed | accepted | scale rule per operation in contract 14 with examples; section 1.3 states the spellings (`12`, `0`, `0.25`) |
| Down-M8: byte-exact rules for `evidence`, `value`, `gap`, sample reads open | accepted | table "what a verdict line records" in 2.3; sample reads carry the judging line's step; no time step of zero; `t` of an action |
| Down-M9, Cov-F21 (b): the design's warning for `always` without a delay missing | accepted | warning `window-from-send` in 2.2 and in the plan fixtures; warnings are printed, not recorded |
| Down-M10: plan equality depends on message text | accepted | `Diagnostic` equality ignores `message`; limit data is typed (`DiagnosticData::Limit`) |
| Down-M12, Rust-M8: the host's request lines cannot be observed | accepted | replay peer `hbs-peer.exe` in `hbs_testkit`, placed as `hbs-sim.exe`; its journal is compared with the `> ` lines (contracts 47, 21; OD-36) |
| Safe-M1: the guard's knowledge is caller-supplied plan data | accepted | the guard reads the registry and the DUT profile (`Engine::new(plan, registry, dut, ..)`); the node's check lists are removed; `Plan` has private fields and cannot be assembled outside `hbs_plan`; `limit_runtime` proves a forged plan is still refused |
| Safe-M2: "the link accepts only `CheckedCall`" had no surface | accepted | one link module in `hbs_cli` owns the connection; its only device-call entry takes `CheckedCall` by value; `into_parts(self)` replaces the borrow accessors; the claim is stated as module privacy plus review until `hbs_link` (contract 21) |
| Safe-M3: fixture constructor of a runnable plan in gate-built binaries | accepted in part | stated in section 6; the guard no longer trusts the plan; the scan rule and a feature-free build are a tools change the plan cannot make: OD-24, recommended before wave 4 (the critic asked for it before the scaffold; the scaffold needs only the feature) |
| Safe-M4: precondition of `on` undecided in three points | accepted | unbound kind of a fresh field is `limit-unbound` at plan time and `limit_unbound` in the guard; the read must be `done`, complete, typed, of the declared origin and within limits; seven causes in the record; a case per cause (2.3, OD-29) |
| Safe-M6, Rust-M6: unknown spellings, value faults and error details had no carrier past `hbs_wire` | accepted | `CallReply` with `DeviceRejected`, `AdapterRejected`, `Unknown { cause }` and `Detail`; reply mapping table in contract 21 ("not understood" is never `failed`); `detail` on action, read, safe and safe-plan lines; a deadline and a lost reply are different causes |
| Safe-M8: the safe path loses "unknown"; record too thin for stage 3; end states ignored by the result | accepted | `SafePlanResult` and `SafeResult` with outcomes; `safe_plan` line with per-channel entries, delays and outcome; `safe` line with outcome and nullable `commanded`; end-state table in 2.3 with a case per cell; `RunResult::end_states`; exit-code effect is OD-34 |
| Safe-M9: the static limit refusal named the limit only in message text | accepted | `LimitNote` in the diagnostic and in the `refused` line (`exceeded`); asserted in `plan_limit_static()` and in the reference record |
| Safe-M11: adapter-reported times dropped; unknown earlier bound not expressible | accepted | each read value keeps `t` and `clock` as reported; `TimeInterval::earliest` is optional and written `null` in the wire and record grammar |
| Safe-M13: the judging rule was honest only for instant replies | accepted | the rule is stated on evidence intervals: coverage from the send instant, straddling the window end is 판정 불가(가장자리에 걸침); cases `observation_gap` and `edge_straddle` (2.3, OD-12) |
| Rust-M7, Down minor: the simulator-host test could overflow the 16-slot queue | accepted | the test drives one request at a time through `hbs_rpc::connect_device`; contract 44 fixes arrival order and that EOF is acted on after earlier requests |
| Rust-M11: device intake contradicts the frozen contract-10 guarantee | accepted as an open decision | declared as an amendment for device connections only, with `Event::Dropped` and `dropped()`; the lead decides and edits interfaces.md 4.10 (OD-37) |
| Rust-M12: reserved send slots do not reserve a pending-request slot | accepted | `Urgent` has its own pending slot; ACC-1.3 case with 32 pending normal requests (contract 20) |

### Accepted minors

- Cov-F15, Down: the two hand-made forms of a record are compared late: `hbs_wire` moved to wave 3; engine contract self-test (section 5 rule 8, OD-23).
- Cov-F16: transcript mask: `MASKED_TRANSCRIPT_FIELDS` and `mask_transcript_line` in `hbs_wire`.
- Cov-F17: "no float" and deadline tests named: exactness tests plus review (contract 14); the two real-time cases are the stall tests of TS-14 (contract 20).
- Cov-F18: unprovable behaviours: EOF safing is stated as not verified in stage 1; safe order across roles gets the case `two_roles`; one window per action in stage 1; `registry_two_majors()` for the ambiguous lookup.
- Cov-F19: the scaffold's departure from "a crate enters by its contract commit" is OD-32.
- Cov-F20: member order follows design 14's action line (`source` last); the differences from its verdict line are in OD-13.
- Cov-F21: the energize-without-setting check is OD-43; the teardown deadline is listed as not in stage 1; `expect` outside a window is declared in 2.2.
- Cov-F22: owners of deferred parts are OD-42; the order rule for several test files is in 3.11 and 3.10.
- Cov-F23: S1-3 removes the supervisor under `hbs_rpc`'s tests; the lead repoints TS-11.
- Cov-F24: one identifier `NotSupportedYet` for the subset boundary (C-7); the end check is OD-45.
- Cov-F25: freeze scope and the check of ACC-1.8 (pin test) are in contract 18 and OD-41.
- Cov-F26, Rust: fixture builders report a miss with an explicit `panic!`; owners give infallible helpers (C-2).
- Down: registry and run input digests are listed with their input text in `digests/runs.txt`.
- Down: fixed strings and constants of byte-exact references are OD-40; `Severity` and `Layer` have spellings.
- Down, Rust: `RawJson` wrapper with text equality instead of `Box<RawValue>` in derived types.
- Down: `TypeName::new` and `as_str` are in the skeleton.
- Down: `run` takes an output and an error writer; `create_run` takes the id and fails on a clash; `RunStore::run()`.
- Down: an engine given a plan without tests finishes at once; `nothing` is not an engine case.
- Down: end state `unknown` for every opened role after a lost port.
- Down: every cross-crate function is in the skeleton; small total ones are delivered working (C-1); S1-3 lists `hbs_simhost` and `hbs_cli` as crate entries.
- Down, Rust: the reason given for the fixtures feature is restated (section 6, OD-24).
- Down, Rust: a freshly parsed document has ids 1..n; equality tests use the document fixtures.
- Down, Rust: the `hbs_cli` tests find `hbs-sim.exe` and the peer beside `CARGO_BIN_EXE_hbs` and fail by name when missing.
- Safe: `gap` is absent where no sample exists; `t` and `clock` are optional on read and safe lines; `clock` is present with any time.
- Safe: the origin ceiling has an owner: order fixed in contract 14, check in the host, result "not understood" (OD-15).
- Safe: guard checks "stage 1 / arrives with" table in contract 21; `effect_refused` and its case.
- Safe: `Install` has private fields and one constructor.
- Safe: the `unknown` enumeration word is OD-44.
- Safe: `deadline_ms` has a stated clock; `sim_not_exited` is a fault line; `sim-model-missing` warning; `Effect` and `CheckedCall` are noted as not `Clone`.
- Rust: no `Ord` on `Decimal`; `cmp_value` is total and cannot overflow.
- Rust: `VerdictKind` and `Verdict::from_parts`; `SkipReason` has the two values the design names.
- Rust: `wait_until(&mut F, limit)` borrows the future; the ledger question is OD-38.
- Rust: `RECORD_VERSION` lives in `hbs_record`.
- Rust: id rule reworded with a definition of "touched"; "only undo brings an id back".
- Rust: the document lists what differs from the pre-pivot core by kind; `LineId` has no order; the memory figure is corrected and a byte bound added (OD-19).
- Rust: registry digest lines are sorted by their bytes; no typed duplicate-key variant; the TOML version is OD-39.
- Rust: `run_bounded` only inside a worker; the job is polled for emptiness instead of waiting for a completion message; contract 47 is sized for it.
- Rust: launch choices for `hbs-sim.exe` (working folder, no environment); constants have values (OD-40); the host keeps consuming `Events`.
- Rust: record structs match 3.10 (`not_sent` detail, optional times, per-channel results); `Lane` has two values and the served side only responds in stage 1.

