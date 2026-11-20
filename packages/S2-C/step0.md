# Step 0 item 2 on main `f75f32895bbd151d5b90317dafc528022efb9a60`

Read-only report of a research agent of the lead session (2026-11-21). Everything comes from reading files, grep and awk; no cargo, no gate, no program. Paths are relative to the repository root. "lit" = a full struct literal (breaks when a field is added). "(..)" = struct update or rest syntax (survives a new field). "[pat]" = an exhaustive destructuring pattern (breaks when a field is added).

## 1. What the `hbs_cli` tests pin

`parse_args` is in `crates/hbs_cli/src/command.rs:83-150`. Later commands are listed at `:62` (`["check","plan","fmt","pack","probe","safe","engine"]`), later options at `:66-73` (`--bench --arm --test --tag --image --require`). A second test file is refused at `:119-121` with `NotSupportedYet { option: "<test.hbt>" }`. Messages: `crates/hbs_cli/src/main.rs:22-45`; usage line `main.rs:16`; a usage error exits 2 (`main.rs:66-69`).

| Form | Test (file:line) | Pinned answer |
|---|---|---|
| `hbs fmt` | `tests/args/mod.rs:69-88` `the_first_argument_is_the_command`, loop `:72-78` | `parse_args(["fmt","x"]) == Err(UsageError::NotSupportedYet { option: "fmt" })`. No binary-level test. By `main.rs:41-43` stderr would be `hbs: fmt: 쓸 수 없음(이 단계에 없음)` plus the usage line, exit 2 |
| `hbs check` | same loop; binary `tests/binary/mod.rs:22-97` `every_usage_error_is_its_message_and_the_usage_line_with_code_2`, case `:80-83` | parse: `NotSupportedYet { option: "check" }`. Binary `["check","t.hbt"]`: exit 2 (`:88`), stdout empty (`:89`), stderr exactly `"hbs: check: 쓸 수 없음(이 단계에 없음)\n사용법: hbs run <test.hbt> --dut <file.dut.toml> --simulated --out <folder>\n"` (`:90-94`), no out folder (`:95`) |
| `hbs plan` | same loop only | `NotSupportedYet { option: "plan" }`. No binary test |
| `--test`, `--tag` | `tests/args/mod.rs:90-157` `every_row_after_run_has_its_answer`, loop `:118-132` | `Err(NotSupportedYet { option: "--test" })`, same for `--tag`; the value is never read. No binary test (the binary test pins only `--bench`, `binary/mod.rs:76-79`) |
| second test file (parse) | `tests/args/mod.rs:143-149` | `["run","a.hbt","b.hbt"]` gives `NotSupportedYet { option: "<test.hbt>" }` |
| second test file (binary) | `tests/binary/mod.rs:72-75` | exit 2; stderr exactly `"hbs: 둘째 테스트 파일: 쓸 수 없음(이 단계는 테스트 파일 하나만 받는다)\n" + USAGE + "\n"` (a different line from `이 단계에 없음`: `main.rs:38-40`, `hbs_cli.md` 8.1) |
| second test file (library `run`) | `tests/load/mod.rs:101-123` `a_request_without_exactly_one_test_file_stops_at_once` | `tests=[]`: `Err(CliError::TestCount{count:0})`, stderr exactly `hbs: 테스트 파일은 하나여야 한다(받은 것 0개)`; two tests: `TestCount{count:2}`, `…(받은 것 2개)`; exit 2, no output, no folder (`:82-89`). Source `src/load.rs:192-195` |
| `TestCount` exit code | `tests/exit/mod.rs:25-56` (`:29`) | `TestCount{count:2}.exit_code() == Errored` |
| `TestCount` text | `src/text.rs:413-419` | `test_count(2) == "hbs: 테스트 파일은 하나여야 한다(받은 것 2개)"` |

Other pins that become untrue once commands are added: the "no command" answer `Missing { option: "run" }` (`tests/args/mod.rs:71`) and its message `hbs: 명령이 없다. 이 단계의 명령은 run 하나다` (`binary/mod.rs:38`, `main.rs:30-32`); the usage line (`binary/mod.rs:16`, `main.rs:16`, `hbs_cli.md` 3.1); `RunRequest { tests: Vec<InputRef>, … }` literals at `tests/args/mod.rs:27-40`, `tests/support/mod.rs:130-143`, `src/command.rs:138-149`, `src/session.rs:733-742` (unit test); signatures pinned at `tests/surface/mod.rs:13-32`; `main.rs:65` is `unreachable!` for any `Command` other than `Run`. The only src unit tests touching these forms are `main.rs:103-109` and `text.rs:413`.

## 2. OD-20: stderr of the stage-1 scenario runs

Yes. `assert_scenario` (`tests/scenarios/real.rs:194-241`) compares stderr strictly: every expected diagnostic present, matched by start and end (`:210-218`); the `hbs: ` lines equal the expected list exactly (`:219-228`); any other line fails ("a stderr line nobody expects", `:229-234`). Expectations in `expected_stderr` (`:82-106`): `pass`, `fail_current`: `window-from-send` at 10:7; `fail_teardown`: 8:7 and 19:7; `limit_static`: `error[limit-exceeded]` at 5:22 plus the preflight `hbs:` line; `nothing`: no diagnostic plus `hbs: 테스트가 없다…`; `sim_lost`: window at 10:7 plus `hbs: 시뮬레이터와의 연결을 잃었다: 출력이 닫혔다`; `foreign_setpoint`, `no_verdict`, `peer_faults`: stderr empty.

Users of `assert_scenario`: real simulator `real.rs:249-303` (`pass, fail_current, fail_teardown, limit_static, foreign_setpoint, nothing, no_verdict`); replay peer via `replayed` (`peer.rs:127-140`): `peer.rs:142-229` (`pass, fail_current, fail_teardown, foreign_setpoint, no_verdict, peer_faults, sim_lost`). A new warning on any of `fixtures/s1/project/tests/*.hbt` fails 14 tests.

Not strict (filter to `hbs: ` lines or `contains`), unaffected: `peer.rs:499, 554, 607-613, 671-678, 755, 822, 856, 900, 1007`; `results/mod.rs:76, 114-119, 143-152, 187-193`; `src/session.rs:813-821`. Records hold only Error and Unresolved diagnostics (`src/run.rs:146-149`), so a new warning changes no record.

## 3. Callers

**`hbs_cli`**
- `decode_line` (tests only): `tests/results/mod.rs:21` (use), `:177`; `tests/scenarios/peer.rs:53` (use), `:295`, `:394`, `:456`; `tests/scenarios/real.rs:29` (use), `:111`.
- `encode_line`: none (doc comment only, `src/reply.rs:66`).
- `read_run`: `src/run.rs:13` (use), `:258`; `src/session.rs:567`/`:605` (unit test `tests`) and `:650`/`:811` (unit test `aborted`).
- `PlanInput`: `src/load.rs:19` (use), `:289-295`. None in tests.
- `OpenedRole`: `src/session.rs:17` (use), `:467-470`. None in tests.

**`hbs_wire`** (rows d3, e2): definitions `src/record.rs:28` `encode_line`, `:38` `decode_line`, `:45` `mask_header` (`read_attachment` does not exist yet). Tests: `tests/generated/mod.rs:34`, `:822`, `:826`, `:856`, `:860`, `:866`; `tests/lines/mod.rs:21`, `:33`, `:50`, `:57`, `:64`, `:199`, `:581`, `:752`; `tests/reading/mod.rs:77`, `:431`.

**`hbs_run_store`** (row e2): src `src/read.rs:6`, `:17` `pub fn read_run`, `:45` `decode_line(text)`; `src/store.rs:6`, `:150` `encode_line(&event)`; `src/lib.rs:27` (re-export). Tests: `append/mod.rs:8, 49, 204` (read_run); `folder/mod.rs:9, 27` (read_run); `read/mod.rs:12, 15`, read_run at `:31, 58, 67, 85, 169, 200, 207, 238, 291`, decode_line at `:165, 192, 229`; `references/mod.rs:12, 23, 139` (read_run); `support/mod.rs:22, 117` (`encode_line`); `surface/mod.rs:4, 18`. Six modules; only `read` and `support` call `decode_line`/`encode_line`.

**`hbs_engine` and `hbs_plan`** (rows h1, i1)
- `PlanInput`: `hbs_engine/tests/lines/mod.rs:7` (use), `:40-46` (in `plan_of`, `:33`); `hbs_plan`: `src/plan.rs:27-40` (def, `#[derive(Clone, Copy, Debug)]`, fields `document, script, file, registry, dut: &DutProfile`), `src/build.rs:13, 27, 46, 54`, `src/lib.rs:28`, `tests/properties/mod.rs:310`, `tests/scenarios/mod.rs:30, 100, 138, 261, 295`, `tests/support/mod.rs:260`.
- `OpenedRole`: `hbs_engine/src/port.rs:21-24` (def `{ role, channels }`), `:135`; `src/lib.rs:29`; `src/run.rs:32, 99, 534-552` (no literal). Lits: `hbs_engine/tests/harness/mod.rs:55-58`, `tests/inputs/mod.rs:240-243`, `tests/surface/mod.rs:137-140`.
- `RunnablePlan`: only field private (`hbs_plan/src/plan.rs:108-110`), no literal outside `hbs_plan`; `into_runnable` called at `hbs_cli/src/run.rs:141`, `hbs_cli/src/session.rs:751` (unit test), `hbs_engine/tests/lines/mod.rs:51`; the type is used at `hbs_engine/src/engine.rs:51` and `hbs_cli/src/session.rs:313`.

## 4. The install test

`crates/hbs_cli/tests/install/mod.rs`: `:9-22` `the_simulator_host_and_the_std_type_files_sit_beside_the_executable` (`Install::beside(<folder>\hbs.exe)` gives `<folder>\hbs-sim.exe` and `[<folder>\packs\std\types\supply.type.toml]`); `:24-41` `the_layout_follows_the_executable_and_nothing_else` (paths formed, never looked up); `:43-55` `the_repository_holds_the_std_pack_in_the_layout_the_install_expects` (`repository()` = `env!("CARGO_MANIFEST_DIR")/../..`, `tests/support/mod.rs:16-18`; `in_repository` `:21-27`).

Source: `src/install.rs:8` `SIM_HOST`, `:11` `STD_PACK`, `:16` `STD_TYPE_FILES`, `:29-48` `beside`, `:51` `sim_host`, `:56` `type_files`; `main.rs:71-78` (`current_exe()` then `Install::beside`); signatures pinned at `tests/surface/mod.rs:26-28`.

Other places that take the std pack from the repository (relevant to W-5 and `product_place()`): `tests/support/mod.rs:75-99` `install()` copies `packs/std/types/supply.type.toml` (`:93-97`); `tests/load/mod.rs:35-52` `Case::new` (`:39-45`); header type paths asserted at `tests/scenarios/real.rs:166-181` and `tests/results/mod.rs:225-242`; `tests/load/mod.rs:378` overwrites `install.type_files()[0]`; `src/session.rs:672-674` has its own `repository()` (used by `:745`); `include_str!` of the file at `src/link.rs:498` (test module) and `hbs_catalog/src/fixtures/supply.rs:18`; the path string at `hbs_catalog/tests/type_file/mod.rs:151` and `hbs_files/tests/fixture_files/mod.rs:107`; the type-set digest `a60433e3…` is hard-coded at `src/session.rs:669` and `tests/scenarios/peer.rs:467`.

## 5. W-4: the four names (`NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`, `ScriptKind::NotSupportedYet`)

Consumer src (row c hands these over): `hbs_bench/src/decode_model.rs:147` (in `condition()`, `:140-155`); `hbs_catalog/src/forms.rs:211`; `hbs_plan/src/build.rs:88`, `:153`; `hbs_plan/src/observe.rs:62`, `:83`; `hbs_plan/src/value.rs:30` (doc), `:37`, `:79` (gives `NoValue::Later`); `hbs_sim/src`: none.

Consumer tests naming the names (exactly the four of W-4 (2) and (3)): `hbs_bench/tests/kind/mod.rs:73` (in `the_subset_boundary_is_spelled_as_in_the_script_crate`, `:68-75`); `hbs_plan/tests/kind/mod.rs:69` (`:64-71`); `hbs_sim/tests/hand_built/mod.rs:206` (in `values_that_break_the_decoded_shapes_are_refused`, `:176`; expectation `build_with(..).is_err()` at `:207`); `hbs_sim/tests/properties/mod.rs:486` (in `value_expr()`, `:476`, weight 1).

W-4 (1) cases (name none of the four): `hbs_plan/tests/cases/mod.rs:513-519` `later_forms_have_the_script_findings_only` (findings empty, parts `[2, 7]`, runs false; later forms on lines 3, 4, 6); `:520-535` `value_types` (string argument on line 7, comment `:525`); `:641-652` `only_the_cases_of_later_forms_have_script_findings` (stays true).

Consumer tests whose unchanged expectations depend on the handover: `hbs_bench/tests/model_findings/mod.rs:457-470` (`contains`, `+-`, `for`); `hbs_catalog/tests/diagnostics/mod.rs:400-406` (`when = ["output == 0x30"]`).

`hbs_script` itself (owner; removed by S2-N4a): src `condition.rs:88, 197`; `kind.rs:64, 87, 109`; `lib.rs:25`; `node.rs:51, 62`; `parse.rs:16, 139, 148, 295, 296, 359, 369, 372, 423, 471, 590, 750, 815, 822`; `value.rs:198`. Tests: `conditions_read/mod.rs:9, 177, 231, 238, 356, 413, 414, 419`; `kind/mod.rs:24, 46`; `properties/mod.rs:13, 294, 339, 455, 494, 495, 576, 577, 581`; `rules/mod.rs:8, 33-36, 312, 335, 401, 599, 767, 839`; `scripts/mod.rs:90`; `surface/mod.rs:10, 24, 162, 169, 173, 174, 177, 178, 181, 182`.

## 6. Adaptation lists

### a1, `Severity::Hint`

`Severity` is not `#[non_exhaustive]` (`hbs_schema/src/diagnostic.rs:10-21`); no exhaustive `match` on it outside `hbs_schema`, so the variant compiles everywhere. Places to look at: `hbs_simhost/src/text.rs:165` (`findings()`, `:162`, called from `start.rs:201`, filters `!= Severity::Warning`, so a hint would be listed as an error: **the only behavioural fix**); `hbs_cli/src/diagnostic.rs:40-45` (`hint[…]`); `hbs_cli/src/load.rs:143-148` (counts only Error, correct); `hbs_cli/src/run.rs:146-149` (records only Error and Unresolved, correct); `hbs_plan/src/plan.rs:66-75` (`into_runnable` refuses only on Error or Unresolved); also read: `hbs_bench/src/read.rs:46`, `hbs_wire/src/line_read.rs:331`, `line_write.rs:193`; `hbs_schema`'s own `diagnostic.rs:17-21`, `tests/diagnostic/mod.rs:10-12`, `tests/surface/mod.rs:109`.

### a1, `Dimension` loses `Copy`

`Dimension` at `hbs_schema/src/unit.rs:10-20`; `ValueType`, `Quantity`, `QuantityError`, `Unit` are already only `Clone`.

Sites that stop compiling, src: `hbs_schema/src/unit.rs:84`, `:190`, `:199`, `:271`, `:276`; `hbs_bench/src/decode_profile.rs:144`; `hbs_catalog/src/members.rs:157`, `:254`; `hbs_plan/src/value.rs:42`; `hbs_sim/src/condition.rs:12` (derive Copy on `Kind`), `:33` (derive Copy on `Left<'a>`), `:25`, `:77-78`; `hbs_sim/src/setup.rs:119/125/126`, `:167`, `:497`.

Tests: `hbs_schema/tests/surface/mod.rs:74` (`copied::<Dimension>()`); `hbs_schema/tests/unit/mod.rs:66`, `:131`, `:538-542`, `:551-552`; `hbs_sim/tests/premises/mod.rs:338`.

Checked and fine: `hbs_bench/src/read.rs:163-164`, `decode_model.rs:158`; `hbs_catalog/src/forms.rs:57-63, 90`, `fixtures/supply.rs:274-306`; `hbs_engine/src/fit.rs:256-259`, `guard.rs:327`; `hbs_sim/src/arguments.rs:64-65`, `condition.rs:72, 145`, `setup.rs:121, 134-138, 276, 367-371, 400, 420-421, 531`; `hbs_wire/src/device.rs:514-523`; `hbs_simhost/src/text.rs:154`; `hbs_cli/src/link.rs:757, 760`; `hbs_catalog/tests/properties/mod.rs:204-205`, `forms/mod.rs:128-183`; `hbs_schema/tests/fixture/mod.rs:49-57`; other test literals (`hbs_engine/tests/fitting/mod.rs:216`, `hbs_plan/tests/cases/mod.rs:143`, `hbs_wire/tests/{lines:452, reading:451, values:64, 465, 539}`). The gpui crates name neither `Dimension` nor `Severity`.

### c (1): builders and the literals to convert

**`hbs_bench`**
- `SimModel` (`model.rs:9`): own `src/decode_model.rs:33`, `src/fixtures/models.rs:41, 50`, `tests/model_findings/mod.rs:41, 104`, `tests/surface/mod.rs:57` [pat]; downstream `hbs_sim/tests`: `activations:31`, `hand_built:252`, `properties:286, 303, 607`, `refusals:353, 366, 396, 438, 500, 506`, `settling:158`.
- `InitialState` (`:18`): own `decode_model.rs:65`, `fixtures/models.rs:51`, `tests/model_findings:106, 113`; `hbs_sim/tests`: `activations:32`, `hand_built:235`, `properties:595`, `refusals:118`, `settling:153`.
- `Rule` (`:26`): own `decode_model.rs:118`, `fixtures/models.rs:124`, `tests/model_findings:119, 128`, `tests/surface:59` [pat]; `hbs_sim/tests`: `activations:36`, `hand_built:226`, `properties:288, 306, 316, 587`, `refusals:355, 368, 399, 408, 490, 495`, `settling:96`.
- `DutProfile` (`profile.rs:14`): own `decode_profile.rs:91`, `fixtures/models.rs:18, 30, 65, 77`, `tests/models:90` (..), `tests/profile_findings:71, 102`, `tests/surface:32` [pat]; downstream none (`hbs_plan/tests/cases/mod.rs:86-91` mutates a fixture).
- `Rail` (`:27`): own `decode_profile.rs:158`, `fixtures/models.rs:82, 99`, `tests/profile_findings:74`, `tests/surface:38` [pat]; downstream `hbs_engine/tests/fitting/mod.rs:266` (..).
- `Role` (`:37`): own `decode_profile.rs:207`, `fixtures/models.rs:113`, `tests/profile_findings:152, 158`, `tests/surface:45` [pat]; downstream none.
- `LimitBinding` (`:49`): own `profile.rs:100, 107`, `tests/limit:14, 29, 114, 124`; downstream none.

**`hbs_catalog`**
- `DeviceType` (`model.rs:17`): own `decode.rs:114`, `fixtures/registry.rs:21` (..), `fixtures/supply.rs:135`, `tests/decode:207, 321` (..), `tests/registry:66, 128` (..); downstream `hbs_engine/tests/compare/mod.rs:51` (..), `fitting/mod.rs:99` (..).
- `SafeState` (`:32`): own `decode.rs:175`, `fixtures/supply.rs:138`.
- `Verb` (`:42`): own `fixtures/registry.rs:33`, `fixtures/supply.rs:144, 153, 159`, `members.rs:53`; downstream `hbs_engine/tests/guard/mod.rs:438`, `hbs_plan/tests/cases/mod.rs:111`.
- `Param` (`:54`): own `fixtures/supply.rs:275`, `members.rs:82`, `tests/decode:185`; downstream `hbs_engine/tests/fitting/mod.rs:214`, `hbs_plan/tests/cases/mod.rs:102`.
- `Reading` (`:72`): own `fixtures/supply.rs:285`, `members.rs:169`; downstream `hbs_cli/src/link.rs:752` (test module from `:463`), `hbs_engine/tests/compare/mod.rs:25`.
- `ReadingField` (`:85`): own `fixtures/supply.rs:188, 301`, `members.rs:155, 161, 252`, `tests/decode:144`; downstream `hbs_cli/src/link.rs:746` (test module), `hbs_engine/tests/compare/mod.rs:29`.
- `Twin` (`:96`): own `fixtures/supply.rs:201`, `twin.rs:40` (`hbs_engine/tests/harness/mod.rs:309` is the harness's own `Twin`).
- `TwinVar` (`:107`): own `fixtures/supply.rs:310`, `twin.rs:60`; downstream `hbs_sim/tests/hand_built/mod.rs:132`.
- `TwinVerb` (`:114`): own `fixtures/supply.rs:209, 216, 220`, `twin.rs:121`.
- `TwinReading` (`:121`): own `fixtures/supply.rs:226, 232, 238, 247`, `twin.rs:214`.
- `Registry` (`registry.rs:11`): fields private; only literals `registry.rs:47, 55`.

**`hbs_record`** (`event.rs`; downstream lits; own sites after the semicolon)
- `Header` (`:22`): `hbs_cli/src/run.rs:92`; `hbs_engine/tests/lines/mod.rs:503`; `hbs_wire/src/line_read.rs:299`; `hbs_wire/tests/generated/mod.rs:560`. Own: `fixtures/build.rs:145`, `fixtures/variants.rs:33` (`hbs_files/src/codec.rs:303` is a different `Header`).
- `Tool` (`:56`): `hbs_cli/src/run.rs:95`; `hbs_cli/tests/results/mod.rs:220`; `hbs_cli/tests/scenarios/real.rs:184`; `hbs_engine/tests/lines:506`; `line_read.rs:249`; `generated:563`. Own: `build.rs:148`, `variants.rs:36`.
- `DutRef` (`:63`): `hbs_cli/src/run.rs:104`; `hbs_engine/tests/lines:515`; `line_read.rs:260`; `generated:572`. Own: `build.rs:157`, `variants.rs:45`.
- `InputRef` (`:87`): `hbs_cli/src/run.rs:113`; `line_read.rs:275`; `generated:579`. Own: `build.rs:122, 128, 134, 140`; `variants.rs:54, 59, 64` (the other `InputRef {` in `hbs_cli` are `hbs_cli::InputRef`).
- `RoleRef` (`:97`): `hbs_cli/src/run.rs:122`; `line_read.rs:291`; `generated:595`. Own: `build.rs:168`, `variants.rs:70`.
- `Refused` (`:118`): `hbs_cli/src/run.rs:164`; `line_read.rs:351`; `generated:612`. Own: `scenarios.rs:280`, `variants.rs:222`, `tests/properties:139`, `tests/verdicts:454`.
- `RefusedDiagnostic` (`:126`): `hbs_cli/src/run.rs:150`; `line_read.rs:341`; `generated:614`. Own: `scenarios.rs:282`, `variants.rs:88`.
- `FaultEvent` (`:161`): `hbs_cli/src/session.rs:73, 612` (612 unit test); `hbs_cli/tests/scenarios/peer.rs:485, 540, 594, 886`; `hbs_engine/src/run.rs:1452`; `hbs_engine/tests/lines:422`; `hbs_engine/tests/lost:216, 269`; `hbs_run_store/tests/append:22`; `line_read.rs:144`; `generated:632`. Own: `scenarios.rs:652`, `variants.rs:103`, `tests/support/record.rs:308`.
- `SafePlanLine` (`:198`): `hbs_engine/src/run.rs:665`; `lines:116`; `line_read.rs:157`; `generated:648`. Own: `build.rs:185`, `variants.rs:123`.
- `SafePlanEvent` (`:208`): `hbs_engine/src/run.rs:708, 1423`; `lines:113`; `line_read.rs:153`; `generated:645`. Own: `build.rs:182`, `variants.rs:118`.
- `Enter` (`:230`): `hbs_engine/src/run.rs:739`; `lines:128`; `line_read.rs:170`; `generated:657`. Own: `build.rs:197`, `support/record.rs:127`.
- `Leave` (`:257`): `hbs_engine/src/run.rs:757, 1468`; `lines:138`; `line_read.rs:180`; `generated:664`. Own: `build.rs:207`, `support/record.rs:137`.
- `UnboundNote` (`:297`): `hbs_engine/src/guard.rs:166, 179, 357`; `hbs_engine/tests/guard:373, 377, 392, 396`; `line_read.rs:412`; `generated:520, 525`. Own: `variants.rs:285`, `support/record.rs:187`.
- `ActionEvent` (`:412`): `hbs_engine/src/run.rs:394, 940`; `lines:156, 201`; `line_read.rs:381`; `generated:687`. Own: `build.rs:229`, `support/record.rs:208`.
- `ReadValue` (`:450`): `hbs_engine/src/run.rs:354`; `lines:218`; `line_read.rs:543`; `generated:705`. Own: `build.rs:305`, `variants.rs:367, 377, 387` (..).
- `ReadEvent` (`:460`): `hbs_engine/src/run.rs:410`; `lines:240`; `line_read.rs:553`; `generated:716`. Own: `build.rs:290`, `support/record.rs:230`.
- `WaitEvent` (`:478`): `hbs_engine/src/run.rs:876, 1195`; `lines:359`; `line_read.rs:190`; `generated:733`. Own: `build.rs:428`, `support/record.rs:275`.
- `VerdictEvent` (`:501`): `hbs_engine/src/judge.rs:60`; `lines:304`; `line_read.rs:598`; `generated:747`. Own: `build.rs:376`, `support/record.rs:259`.
- `SafeChannelLine` (`:520`): `hbs_engine/src/run.rs:1281`; `lines:381`; `line_read.rs:211`; `generated:767`. Own: `build.rs:450`, `support/record.rs:290`.
- `SafeEvent` (`:528`): `hbs_engine/src/run.rs:1288, 1436`; `lines:374`; `line_read.rs:213`; `generated:762`. Own: `build.rs:444`, `support/record.rs:285`.
- `EndStateEvent` (`:560`): `hbs_engine/src/run.rs:1512`; `lines:391`; `line_read.rs:224`; `generated:774`. Own: `build.rs:461`, `support/record.rs:299`.
- `Event` (`:587`): `hbs_cli/src/run.rs:270` [pat (..)]; `hbs_engine/tests/lines:531`; `hbs_engine/tests/steps:92` [pat (..)]; `hbs_run_store/src/store.rs:145`; `hbs_run_store/tests/append:46, 98, 103`; `hbs_run_store/tests/read:304`; `hbs_wire/src/line_read.rs:51`; `generated:851`. Own: `build.rs:35`, `tests/fold:184, 191, 412`, `tests/properties:183, 474`, `support/record.rs:90`.
- `TestResult` / `RunResult` / `EndStateResult` (`fold.rs:23/49/41`): `hbs_cli/src/output.rs:127/143/151` (test module from `:109`). Own: `fixtures/results.rs:22, 30, 50, 157(..), 275(..), 298(..)`; `fold.rs:228, 251, 366`; `tests/exit:11, 23, 32, 44-151` (mostly ..); `tests/verdicts:36, 42, 479, 493`; `tests/properties:298`; `tests/results:70`.
- `LineResult` (`fold.rs:16`): own only: `fixtures/results.rs:15`, `fold.rs:335`, `tests/properties:310`, `tests/results:65`, `tests/verdicts:213-225`.

### c (2), (3), (4)

- (2) The W-4 handover: section 5.
- (3) `crates/hbs_files/Cargo.toml:8-20` today: normal deps `hbs_text`, `hbs_schema`, `toml_edit`, `sha2`; dev deps `hbs_schema`/`hbs_script`/`hbs_catalog`/`hbs_bench`/`hbs_record` with fixtures and `hbs_testkit`; no `proptest`, **no `[features] fixtures`**, no `src/fixtures/` (src is `codec.rs, digests.rs, input.rs, lib.rs`); `layers.json:51` allows `@pure_data`.
- (4) The pinned answer for `fmt`: section 1.

### d1, d2, d3: downstream sites inside each row's named crates

- **d1** (`hbs_plan`, `hbs_engine`, `hbs_simhost`, `hbs_cli`): only `hbs_engine/tests/fitting/mod.rs:266` `Rail` (..), which survives. The `SimModel`/`Rule`/`InitialState` literals are all in `hbs_sim/tests` (row e1).
- **d2** (`hbs_plan`, `hbs_sim`, `hbs_engine`, `hbs_simhost`, `hbs_cli`): `Verb` `hbs_engine/tests/guard/mod.rs:438`, `hbs_plan/tests/cases/mod.rs:111`; `Param` `hbs_engine/tests/fitting/mod.rs:214`, `hbs_plan/tests/cases/mod.rs:102`; `Reading` `hbs_cli/src/link.rs:752`, `hbs_engine/tests/compare/mod.rs:25`; `ReadingField` `hbs_cli/src/link.rs:746`, `hbs_engine/tests/compare/mod.rs:29`; `TwinVar` `hbs_sim/tests/hand_built/mod.rs:132`; `DeviceType` (..) `hbs_engine/tests/compare/mod.rs:51`, `fitting/mod.rs:99`; `hbs_simhost`: none.
- **d3** (`hbs_engine`, `hbs_wire`, `hbs_run_store`, `hbs_cli`): the `hbs_record` downstream sites of c (1). `hbs_cli` src `run.rs:92-130, 150, 164, 270`, `session.rs:73` (test-only `session.rs:612`, `output.rs:127, 143, 151`); `hbs_cli` tests `results:220`, `real:184`, `peer:485, 540, 594, 886`; `hbs_engine` src `run.rs`, `judge.rs:60`, `guard.rs:166, 179, 357`; `hbs_engine` tests `lines`, `lost`, `guard`, `steps:92`; `hbs_wire` `src/line_read.rs`, `tests/generated`; `hbs_run_store` `src/store.rs:145`, `tests/append:22, 46, 98, 103`, `tests/read:304`.

### e2

Callers of `decode_line`/`encode_line`/`read_run`: section 3. Six `hbs_run_store` test modules use one of the three; only `read` and `support` use `decode_line`/`encode_line`. `wire-fields.txt` is at `tools/policy/wire-fields.txt`.

### h1

`PlanInput` lits: `hbs_engine/tests/lines/mod.rs:40-46` and `hbs_cli/src/load.rs:289-295`, plus `hbs_plan`'s own (section 3). `RunnablePlan` has no literal outside `hbs_plan`.

### i1

`OpenedRole` lits: `hbs_cli/src/session.rs:467-470`, `hbs_engine/tests/harness/mod.rs:55-58`, `tests/inputs/mod.rs:240-243`, `tests/surface/mod.rs:137-140`. `hbs_cli` tests have none.

## 7. Where the plan no longer matches main

1. 3.1 cites `crates/hbs_simhost/src/text.rs:160`; the filter is now at `:165` (in `findings`, `:162`).
2. Row h1 cites `hbs_engine/tests/lines/mod.rs:38`; the `PlanInput` literal is now at `:40` (`plan_of` at `:33`).
3. Section 2 item 2 cites `src/install.rs:11` (`STD_PACK`); the file list `STD_TYPE_FILES` is at `:16`. `tests/install/mod.rs:50` is still right.
4. Contract 50 (the plan says 48) skeleton says every pinned form answers `hbs: <option>: 쓸 수 없음(이 단계에 없음)`. Wrong for the second test file: its line is `hbs: 둘째 테스트 파일: 쓸 수 없음(이 단계는 테스트 파일 하나만 받는다)` (`main.rs:38-40`, `binary/mod.rs:72-75`), and `run()` pins it as `CliError::TestCount` (`load.rs:192-195`, `tests/load/mod.rs:101-123`, `tests/exit/mod.rs:29`, `src/text.rs:413-419`). The message table is `hbs_cli.md` 8.1; 3.3 holds only the parse rules. `fmt`, `plan`, `--test`, `--tag` are pinned only at `parse_args` level.
5. The plan does not list the "no command" message and the usage line (`binary/mod.rs:16, 38`, `args/mod.rs:71`, `main.rs:16, 30-32`, `hbs_cli.md` 3.1); both say `run` is the only command.
6. The plan's intro (`run.rs` answering `NotInThisStage`) is outdated: `hbs_cli` is fully implemented; `NotInThisStage` appears nowhere in `crates/` or `docs/interfaces/`.
7. W-5 relies on `hbs_files::fixtures::product_place()`, but `hbs_files` has no `fixtures` feature and no `src/fixtures/`; row c (3) adds the feature to the protected manifest.
8. Unit 29c gives `decode_line`/`encode_line` a `&UnitTable`. Row e2 owns only `hbs_wire` and `hbs_run_store`. The five `decode_line` calls in `hbs_cli` tests (`results:177`, `peer:295, 394, 456`, `real:111`) belong to no row that changes the signature; d3 lists `hbs_cli` but runs before e2. `read_run` keeps its signature (`hbs_cli/src/run.rs:258` unaffected). "Six test modules call the widened functions" is right only if `read_run` counts.
9. "Severity: the row adapts `hbs_plan::into_runnable`" needs no code change (`plan.rs:70`, `hbs_cli/src/run.rs:148`).
10. The annexes were not in the S2-C folder at the time of this check (since restored by the lead, decision 6).
11. `decisions.md` OD-7 numbers the command-line contract 50; the plan text says 48 throughout (rows c(4), i3, section 4).
12. Unchanged and matching main: the W-4 line numbers (`hbs_plan/tests/kind/mod.rs:69`, `hbs_bench/tests/kind/mod.rs:73`, `hbs_sim/tests/hand_built/mod.rs:206`, `hbs_sim/tests/properties/mod.rs:486`); the case names in `hbs_plan/tests/cases/mod.rs`; the `docs/interfaces/*.md` names in the scope files (`demo-pack.md` is new); `hbs_workspace` depends only on `hbs_text`; `fixtures/s2/` does not exist yet.
