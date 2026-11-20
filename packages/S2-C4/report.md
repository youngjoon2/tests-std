S2-C4 is blocked and the core gate fails. Everything else in the brief is done and committed as `6ccb9a2b76fc295bd6f850a486317f2074dba755` on `pkg/S2-C4`; the worktree is clean. The full report is at D:\hbstudio-wt\coord\packages\S2-C4\report.md (status: blocked, gate: FAIL). The full gate log is D:\hbstudio-wt\n1\target\c4-gate.txt.

**Why it fails:** one test outside the scope still asserts the old `debugger@1` twin. It is `crates/hbs_sim/tests/premises_s2/mod.rs::the_debugger_twin_has_the_state_machine_tables_and_halted_event`. It expects only the state variables `state` and `image`, verb entries without `reset`, and "reset has no entry". Any `reset` entry breaks it, so the brief cannot be met without changing it. `hbs_sim.md` 13.6 says that file must change in the same contract change, but neither the scope nor the drag-along list in decision 28 item 5 names it.
- Every stage up to tests passes: paths (29 paths, all inside the scope), format, layers, scans, dependencies, clippy.
- In the tests stage, `hbs_catalog` 209, `hbs_cli` 49+1+88, `hbs_engine` 76, `hbs_files` 3+132 and `hbs_plan` 1+35 pass. `hbs_sim` has 123 passing and 1 failing (the test above).
- Cargo stopped at that failure, so `hbs_simhost` did not run inside the gate. I ran it separately on the same tree and its 1+29 tests pass.

**What was done:**
1. **Parts carry file bytes (way (a)).**
   - `TypeFilePart` gets `text`.
   - The content variants of `PartProblem` carry their file's bytes: `Manifest {diagnostics, text}`, `NotToml {.., text}`, `NotText {file, valid_up_to, bytes}`, `Findings {.., text}`.
   - `Registry::build` puts the type file text or command file text into the `Findings` it makes, so the bytes stay with the problem inside `RegistryProblem::Pack`.
   - Callers make the excerpt with `hbs_files::excerpt(bytes, range)`. `hbs_files.md` 16.1 now has a table per variant, including the variants that carry none and why.
   - A non-UTF-8 manifest or type file is now `NotText`, not `NotToml` (29.1).
   - New tests: `hbs_catalog/tests/build::a_problem_about_a_file_carries_the_bytes_of_that_file` and `hbs_files/tests/registry_load::every_load_problem_about_content_makes_its_excerpt_from_its_own_bytes`.
2. **`debugger@1` twin `reset`, without widening the twin form.**
   - `reset` stores its mode in a new state variable `reset_mode` (starts `none`). Two twin rules turn `halt` into `state = halted` and `run` into `state = running`, then set `reset_mode` back to `none`. No event is emitted.
   - Writing `state = {mode}` directly would put `halt`, a word outside the `state` list, into a reading that model rules evaluate. That would make the call fail with `Mismatch`, so I used the extra variable instead.
   - The std file, `std_debugger_v1()`, the byte and line counts (4801, 243) and a new test in `tests/std_types` are updated.
   - New digests, each computed with both Git Bash `sha256sum` and `Get-FileHash`:

     | What | Digest |
     |---|---|
     | `debugger.type.toml` | `bc5426d7dd8b5c96f12225cb8e0bd6e9ac4861c01a81dc27381c59c1247eb0df` |
     | pack std | `cda20240ff301cd798ec25d42fc816d967193d7d4dcec3fed88bd955aacad17f` |
     | registry std | `666839687b3ee182418b49f4f44f6c477f0f1ade4ad8ad7c19f43d28b6c0cdb9` |
     | registry example | `3717f3f86d2baca66ebbd0704b806f4f07dc354d649d56ebfed12d9f58a1e89e` |
     | registry demo | `c934b114643ddaabfb62f63289f8c19602cb9e19dd784dd002b9c1b5c8ada52a` |

   - They are written in `std.txt`, `registry.txt`, `demo.txt`, `hbs_files.md` 29.4, `demo-pack.md` 4, `hbs_catalog.md` 17.3 and the fixture functions.
   - `hbs_catalog.md` 17.2 and 22 (rows 13 and 25) are updated. In `hbs_sim.md` only section 13 changed: 13.6, 13.9 row 13 and 13.14 rows 9a–9d.
3. **App places.**
   - New `hbs_files::app_places(executable) -> AppPlaces { folders: Result<AppFolders, AppFolderError>, product_packs }`, with `KnownFolder` and the constants `APP_FOLDER` and `PRODUCT_PACKS`.
   - The folders come from `SHGetKnownFolderPath` with no flags, so nothing is created. A failure is `Call {folder, code, detail}`. There is no fallback folder and no environment read. On other operating systems the answer is `NoCall`.
   - The product pack place is `executable.with_file_name("packs")`.
   - The manifest gets a Windows-only `windows =0.62.2` dependency with the features `Win32_System_Com` and `Win32_UI_Shell`. `Cargo.lock` changed by one line only (the `hbs_files` entry gains `windows 0.62.2`); no `cargo update`.
   - Tests: `tests/places` checks the folders' form only, never the actual paths on this PC. Unit tests in `src/places.rs` cover the failure answer, including a real call with an unknown folder id. Documented in new `hbs_files.md` section 30, plus sections 14 and 28.
4. **Patch rules (a)–(d)** are written into `hbs_files.md` 21.
5. **`group_command`.**
   - It now takes the `&TextDocument` the node was parsed from, so its line numbers are the file's real line numbers.
   - New `GroupCommandError::Param {line, diagnostic: Box<Diagnostic>}` for a `param` line whose range or default has no value. New `NotInDocument` when the node's lines are not in that document, so no line number is made up.
   - Tests and `hbs_catalog.md` 23.1, 23.6, 23.12 rows 26–27 and 24 rows 15–16 are updated.
6. **16.6 rule "a word of the field's enumeration before a variable".**
   - Written as a rule.
   - The rule did not apply to a twin reading's `value` (S2-N6 looked the field up under the key `value`). I fixed it in `crates/hbs_catalog/src/twin.rs` and added a test in `tests/schema`.
7. The 16.4 example `demo.speed` is now `acme.speed`.

**Requests to you:**
1. Add `crates/hbs_sim/tests/premises_s2/mod.rs` to the scope. The exact change to that one test is in report request 1:
   - add `reset_mode` to the expected state variables;
   - add `reset` to the expected verb entries;
   - check the `reset` set and the two rules;
   - remove `reset` from the "no entry" loop.

   With that path in scope a fix round can make the gate pass.
2. Acceptance 4 is not fully met: the `demo` search still finds three places outside my scope. They are `hbs_schema/src/unit.rs:31` (S2-C3's) and `hbs_bench/src/dut_file.rs:404` and `project.rs:152` (added by S2-N7).
3. The new `group_command` signature needs to go into the S2-N9a and S2-CGb3 briefs.
4. S2-N8 needs the new 29.1 loader rules (bytes in problems, `NotText` for manifest and type files, `TypeFilePart::text`) and the 21 patch rules.
5. S2-N10 should know the debugger twin now has two rules; `hbs_sim.md` 13.9 row 13 and 13.14 rows 9a–9d are its tests.
6. S2-G3b and the `hbs_cli` loader package can now use `hbs_files::app_places`.
7. Please confirm the new decision rows: `hbs_catalog.md` 22 rows 25–26 and 23.12 rows 25–27; `hbs_files.md` 28 rows 17–18 and 29.6 rows 11–12. Two choices in particular:
   - the `reset` twin built with `reset_mode` and two rules instead of a wider twin form;
   - the file bytes carried by the problems rather than by the parts alone.
