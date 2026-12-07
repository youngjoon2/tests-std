# tools: gate, build tokens, policy

Everything here runs on Windows PowerShell 5.1, except the cmd.exe entries `cargo.cmd`, `gate.cmd`, `ops\env.cmd`,
`ops\setup.cmd`, `ops\build-app.cmd` and `ops\package-app.cmd` (section "cmd.exe entries") and the native gate
`hbs-gate.exe` that `gate.cmd` and `gate.ps1` build from `crates\hbs_gate` (ADR 0069; section "Gate stages"). PowerShell scripts are ASCII only (5.1
reads a UTF-8 file without BOM as ANSI); `.cmd` files are ASCII with CRLF line ends; the gate checks both. No try in a `.ps1`
file here or under `ops\` has more than two catch clauses (5.1 runs a wrong one once it has compiled the function); the gate
checks that too (section "Gate stages", PowerShell catch clauses).
Run `.\ops\env.ps1` (or `ops\env.cmd` in cmd.exe) once per shell, inside the tree (your worktree, a
clone, or a source bundle without `.git`), before any command below.

The build-token rules, the commit hook and the toolchain override of each lane are the rules of the
multi-worktree arrangement of the development PC: a git repository whose common git folder is a folder
named `.git`, held by a folder named `hbstudio` (the integration tree) with a folder named `hbstudio-wt`
beside it, names compared without letter case. There they hold as before. In any other tree (a clone in
a folder of any name, on any branch, or a source bundle without `.git`) `cargo.ps1` and `cargo.cmd` run
cargo as given, the hook allows every commit, and `ops\setup.cmd` checks git only in a repository
(sections "Build tokens", "cmd.exe entries", "Worktrees and hook"; `docs\process\setup.md` section 0).
The gate and the self-tests need git; they keep their slots and four jobs in any repository.

| File | What it is |
|---|---|
| `gate.ps1` | The gate: `-Mode core` for a package, `-Mode full` for the workspace. It builds `hbs-gate.exe` and runs the stages that have moved there first (section "Gate stages") |
| `test-gate.ps1` | Self-tests of the gate, the scanner, the link checker, the token scripts, the cmd.exe entries, the app folder scripts, the portable ZIP scripts, the third-party list and its writer, the vendored sources and their script, the hook and `ops\worktree.ps1` |
| `cargo.ps1` | Run cargo under the rules of the tree: the build-token rules in the multi-worktree arrangement, cargo as given anywhere else (use it for every ad-hoc cargo command) |
| `third-party.ps1` | Write the folder `third-party\` anew from `Cargo.lock` and the package sources in `vendor\`, offline: the external packages the product executables link and their license texts (section "Third-party licenses") |
| `vendor.ps1` | Write the folder `vendor\` and `.cargo\config.toml` anew from `Cargo.lock` and cargo's own copy of the package sources, offline: the sources every build reads, so a clone builds without network (section "Vendored sources") |
| `cargo.cmd` | The same from cmd.exe, on the same slots (section "cmd.exe entries") |
| `gate.cmd` | The gate from cmd.exe, for a PC whose execution policy refuses PowerShell scripts: `ops\env.cmd`, then `cargo.cmd build -p hbs_gate --locked`, then `hbs-gate.exe` with the arguments of `gate.ps1` (ADR 0069; sections "Gate stages" and "cmd.exe entries") |
| `..\crates\hbs_gate` | The native gate `hbs-gate.exe`, layer `tool` of the layer policy: the stages of `gate.ps1` move into it one package at a time (E-1 to E-4); since E-1 it runs `inputs`, `toolchain`, `paths` and `format`, and until all have moved it ends with `[gate] INCOMPLETE (...)` (section "Gate stages"). `catch-clauses.ps1` beside its sources is the PowerShell part of the `format` stage that it starts (section "Gate stages", PowerShell catch clauses) |
| `..\ops\build-app.ps1`, `..\ops\build-app.cmd` | Build the product executables in release (or, with the argument `dev`, in cargo's dev profile) through `cargo.ps1` or `cargo.cmd` and lay out the app folder `target\app\`, with the debugger drivers in their pack templates, the programs of product packs in their packs and the licenses and notices of what the executables carry (section "App folder") |
| `..\ops\package-app.ps1`, `..\ops\package-app.cmd` | Lay out the app folder of a release build, pack it into `target\dist\hbstudio-<version>.zip` with its SHA-256, and check the ZIP unpacked (section "Portable ZIP") |
| `lib\tokens.ps1` | Build slots, disk check, four jobs (used by `gate.ps1`, `cargo.ps1`, `ops\worktree.ps1`) |
| `lib\TokenNative.cs` | The job object that ties a slot holder's children to it, loaded by `Add-Type` (C# 5); with `HBS_CARGO_EXE` defined also the token helper of `cargo.cmd` (class `CargoCmd`) |
| `lib\RustScan.cs` | Rust tokenizer, path checker, module-source checker and test-code finder, loaded by `Add-Type` (C# 5) |
| `lib\links.ps1` | The Markdown link checker of the `links` stage: a Markdown reader in C# 5 (`HbsGate.Markdown`, compiled by `Add-Type` on first use) and the check of each link against the tree (section "Markdown links") |
| `policy\layers.json` | Layer policy: every planned crate, its layer and allowed dependencies, reach rules, API rules |
| `policy\clippy-pure.toml` | The `clippy.toml` every pure crate carries (per-crate clippy lists, design 11 rule 1) |
| `policy\names.json` | Banned vocabulary for the name scan, the stage-stub marker, the subset marker and its stage-end crates, the proof pack's names |
| `policy\wire-fields.txt` | Wire field names allowed as string literals only in `crates\hbs_wire` |
| `policy\wire-keys.txt` | Wire field names allowed as JSON keys in string literals only in `crates\hbs_wire` and the crates it excepts (the bare word stays free) |

## Commands

```powershell
.\ops\env.ps1

# Gate for a package (scope file from the coordination worktree)
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\<id>\scope.txt

# Same, checking another tree with the trusted copy of the gate in this tree
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope <scope.txt> -Tree D:\hbstudio-wt\n1

# Whole workspace (lead, at merges); -StageEnd also forbids the stage-stub marker, and the subset
# marker outside its stage-end crates
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full -StageEnd

# Self-tests (no gpui build; fixtures under target\gate-selftest\)
powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1

# Ad-hoc cargo. From a PowerShell prompt quote the separator: PowerShell drops a bare -- before a
# script sees it (through powershell -File it arrives unchanged).
.\tools\cargo.ps1 test -p hbs_text --all-features
.\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings
powershell -NoProfile -ExecutionPolicy Bypass -File tools\cargo.ps1 test -p hbs_text --all-features -- --nocapture

# The app folder target\app\ (release build of the product executables; section "App folder"),
# a dev build of it for quick checks, and the portable ZIP of a release build (section "Portable ZIP")
.\ops\build-app.ps1
.\ops\build-app.ps1 dev
.\ops\package-app.ps1

# The vendored package sources and the cargo configuration, after Cargo.lock changed (section
# "Vendored sources"); then the license texts of the linked packages (section "Third-party licenses")
.\tools\vendor.ps1
.\tools\third-party.ps1
```

The same from cmd.exe (a bare `--` arrives unchanged there):

```bat
ops\env.cmd
tools\cargo.cmd test -p hbs_text --all-features
tools\cargo.cmd clippy -p hbs_text --all-targets --all-features -- -D warnings
ops\build-app.cmd
ops\build-app.cmd dev
ops\package-app.cmd
tools\gate.cmd -Mode core -Scope D:\hbstudio-wt\coord\packages\<id>\scope.txt
```

Run tests and `clippy --all-targets` with `--all-features`, as the gate's `clippy` and `tests` stages
do. Without the feature `fixtures`, the integration test target of seventeen crates stops at a
`compile_error!` that says so: `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`,
`hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_workspace`, `hbs_ui`, `hbs_shell`, `hbs_view_source`,
`hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram` and `hbstudio` (the
first lines of `crates\<name>\tests\<name>.rs`). In other crates with a `fixtures` feature, the tests
that use it sit behind `#[cfg(feature = "fixtures")]` and are left out without a word (for example
in `hbs_runs`, the `approval` tests of `hbs_view_bench`, and the `hbs_link` modules
`conformance_judgment` and `conformance_process`). `--all-features` runs what the gate runs.

The last gate line is `[gate] PASS (<mode>: <stages>)` or `[gate] FAIL [<stage>]: <reason>`; the exit code
is 0 or 1. When `gate.ps1` cannot prepare the run of `hbs-gate.exe` (the build slot folder, the scanner,
the policy files, the build of `hbs-gate.exe`), the gate does not start: `[gate.ps1] REFUSED: <reason>;
the gate did not start.` below that step's messages, exit code 3. Details of a failure are the `[gate]   ...` lines just above it. In those lines and in the
reason, every character of a banned term (`policy\names.json`) is printed as `?`, so a file whose name
holds one is shown as a glob that still finds it (`git ls-files 'docs/????????-notes.md'`). The
self-tests end with `[test-gate] PASS (N passed, 0 failed)` or `[test-gate] FAIL (...)`.

`gate.cmd` (the native gate `hbs-gate.exe`) takes the same arguments and ends with the same lines,
and with a third one while stages of `gate.ps1` have not moved to it:
`[gate] INCOMPLETE (not run here: <stages>)`, exit code 2, never PASS (section "Gate stages",
"Where each stage runs"); since E-1 `(not run here: links, vendor, layers, scans, dependencies,
clippy, tests)` in both modes. When `ops\env.cmd` refuses or the gate does not build, the gate does
not start: `[gate.cmd] REFUSED: <reason>` below the messages of that step, exit code 3.

## Gate stages

Stages run cheapest first, so a path or layer problem shows in seconds, not after a build:

| Stage | Core | Full | Runs in | What |
|---|---|---|---|---|
| inputs | yes | yes | `hbs-gate.exe` | arguments, `-Tree` is a top-level working tree, scope file parsing, base is a commit and an ancestor of HEAD |
| toolchain | yes | yes | `hbs-gate.exe` | cargo on PATH, `rustc -vV` is 1.98.1 / x86_64-pc-windows-msvc; `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN`, `CLIPPY_CONF_DIR` unset |
| paths | yes | no | `hbs-gate.exe` | every changed path since base (committed, index, working tree, untracked) matches the scope; two paths that differ only in letter case are two paths; a path below `vendor/` needs the scope entry `path vendor/**` itself |
| format | yes | yes | `hbs-gate.exe` | LF in `.rs .toml .ps1 .psm1 .psd1 .cs`, `tools/policy/*`, `ops/hooks/*`; ASCII in PowerShell and C# sources; ASCII and CRLF in `.cmd` (any letter case, any folder but `vendor/`; a lone LF or CR fails; the only exception to LF); no file-system links (junctions, symbolic links); no try with three or more catch clauses in a `.ps1` file under `tools/` or `ops/` (core mode: the changed ones; full mode: every one), counted in PowerShell's syntax tree by `crates\hbs_gate\catch-clauses.ps1` (below); `cargo fmt --all -- --check` |
| links | changed documents and the links to changed paths | every Markdown file | `gate.ps1` | the relative links of the Markdown files outside `vendor/`: each names a file or folder of the tree (not one below `vendor/`) in its letter case, each anchor a heading of the Markdown file it names (section "Markdown links"); external links are not followed |
| vendor | whole tree | whole tree | `gate.ps1` | `vendor\` and `.cargo\config.toml` against `Cargo.lock`: the package folders, each `.cargo-checksum.json` and the bytes it lists, the configuration text; then, with `cargo metadata` and `cargo tree` reading `vendor\`, which packages keep their sources and which only their manifest (section "Vendored sources") |
| layers | whole tree | whole tree | `gate.ps1` | the `cargo metadata` of the `vendor` stage against `policy\layers.json`, path packages outside the workspace, the `fixtures` feature, clippy configuration files, module sources (`#[path]`, `include!`), fixture paths, forbidden-API scan, the app folder of `ops\build-app.*` against the code and its notices against the policy (section "App folder"), the folder `third-party\` against what `cargo tree` reports from `Cargo.lock` and the package sources (section "Third-party licenses"); finds the compile-time reads (`include_str!`, `include_bytes!`) and prints the unresolved ones, and each crate's test code for the proof-pack scan |
| scans | whole tree but `vendor/` | whole tree but `vendor/` | `gate.ps1` | text files the scans cannot read, names, the proof pack's names, wire fields and wire keys, private paths, stage-stub marker, subset marker |
| dependencies | whole tree | whole tree | `gate.ps1` | cargo-deny licenses and sources (as before, see below) |
| clippy | selection | workspace | `gate.ps1` | two passes (below), then the compiled-sources check on the compiler's dep-info, compile-time reads included |
| tests | selection | workspace | `gate.ps1` | full mode: every bin with default features, which must build them without fixture code, judged by cargo's report of what it built; then the tests and the executables they may run are built, and cargo must have reported every one of these executables (core mode: the bins and examples of the `testBins.map` packages; full mode: every bin too) before a test starts; then `cargo test --all-features --locked` |

**Where each stage runs** (ADR 0069). The column "Runs in" names the one implementation of each
stage. The stages move from `gate.ps1` to the native gate `hbs-gate.exe` (`crates\hbs_gate`) one
package at a time, in the order they run (J200): E-1 inputs, toolchain, paths and format; E-2 links,
vendor, layers and scans with the Rust token scanner; E-3 dependencies and clippy; E-4 tests, then
`gate.ps1` becomes a thin entry like `gate.cmd` or goes. A package that moves a stage deletes it
from `gate.ps1`, calls `hbs-gate.exe` there instead, and shows that the same faulty trees give the
same FAIL line (stage and reason) through `gate.ps1` and through `gate.cmd`; at no commit has a stage
two implementations.

- **Both entries run `hbs-gate.exe`.** `gate.cmd` builds it (`cargo.cmd build -p hbs_gate --locked`)
  and runs it with the arguments as given. `gate.ps1` first prepares what its own stages read (the
  build slot folder, `lib\RustScan.cs`, `policy\layers.json`, `policy\names.json`; the line
  `[gate] policy from <tools>; build slots in <folder>`), then builds it from its own repository
  (`cargo build --manifest-path <repository>\crates\hbs_gate\Cargo.toml --locked
  --message-format=json` through `lib\tokens.ps1`, so on a build slot; the executable is the one
  cargo reports) and runs it with its arguments and `-Handoff <file>`. It prints the executable's
  lines as they come (each stage's `[gate] START <stage>` line too), with banned terms in the
  failure details and the reason printed as `?` (below); a FAIL there ends the gate with exit 1.
  When those stages pass, the executable leaves the values the remaining stages read in the handoff
  file (next item), prints `[gate] HANDED OVER to tools\gate.ps1 (not run here: <stages>)` and ends
  with exit 4: no verdict, and never 0, so a caller that runs `gate.cmd` or the executable with
  `-Handoff` does not take it for PASS. Only `gate.ps1` goes on from exit 4 with a whole handoff file
  (it does not print that line); any other end of the executable but 1 (FAIL) is a FAIL of the
  stage it last started. `gate.ps1` then runs the rest and prints the PASS line with every stage. A
  failure before the executable starts is `[gate.ps1] REFUSED` and exit 3 (section "Commands"); a
  build that cannot start or fails says what the toolchain stage of the executable would have asked
  for (run `.\ops\env.ps1` first, leave `CARGO_TARGET_DIR` and `RUSTUP_TOOLCHAIN` unset).
- **Handoff file.** `gate.ps1` names it `target\hbs-gate\handoff-<process id>.txt` of its own
  repository, deletes it before the run and after reading it. `hbs-gate.exe` writes no other file:
  `-Handoff` must name a file `handoff-<number>.txt` in the folder `target\hbs-gate\` of the tree it
  was built from, one that is not there yet (otherwise `FAIL [inputs]`), and it creates it new. UTF-8 records, each ended by a NUL
  character (a path git prints never holds one): the record's kind, a tab, its value. The first
  record is `handoff` with the layout's version `1`; then `tree` (the checked tree, a full path), in
  core mode one `crate` per `crate` entry of the scope file and one `changed` per changed path since
  the base outside `vendor/` and `changed-vendor` per one below it (ordinal order), then one `file`
  per file of the tree outside `vendor/` and `vendor-file` per one below it (the tracked and
  untracked files not ignored by git that exist, in ordinal order), and one `stage` per stage that
  ran there, in order; the last record is `end` with the number of records before it. `gate.ps1`
  refuses another first record, an unknown kind, a missing or wrong `end` record (a file not written
  whole) and stage records other than those of the mode that have moved (core: `inputs`,
  `toolchain`, `paths`, `format`; full: without `paths`). The writer is
  `crates\hbs_gate\src\handoff.rs`, the reader `Read-Handoff` in `gate.ps1`.
- **What hbs-gate.exe starts** (layer `tool`, section "Layer policy"), by argv, each in the tree:
  `git` (the inputs checks and the tree's files), `cargo --version` (that cargo is on PATH),
  `rustc -vV`, `cargo fmt --all -- --check` (with `CARGO_BUILD_JOBS=4` and `CARGO_INCREMENTAL=0`; it
  needs no build slot), and for the catch clause rule
  `powershell.exe -NoProfile -File <its tree>\crates\hbs_gate\catch-clauses.ps1 <paths>`, with no
  `-ExecutionPolicy`: the PC's policy decides whether the script runs (J123: no way around the
  policy). Each name is found as Rust's `std::process::Command` finds a program without a path on
  Windows: the folder of `hbs-gate.exe` (`target\debug\`), the Windows system folders, then the
  folders of PATH (`gate.ps1` looked in PATH alone; none of these programs lies in the first two).
- **The PowerShell catch clause rule** needs PowerShell's parser (decision 7 of ADR 0069; J200). In
  core mode `hbs-gate.exe` gives the script the changed `.ps1` files under `tools/` and `ops/`; with
  none, PowerShell does not start and the line says that its parser was not needed. Full mode gives
  it every such file. The script prints one line per problem and a last line with the number of
  files it read, then exits with 0; any other end (PowerShell not on PATH, a script refused by the
  execution policy as on a PC whose policy is AllSigned or Restricted, a file it cannot read) fails the
  stage with the reason, `<paths>: the catch clauses of <n> script(s) are not counted: <why>` as a
  detail and `...; the catch clause rule needs PowerShell's parser: run the gate on a PC where
  PowerShell runs scripts (ADR 0069, decision 7)` at the end of the FAIL line. It is not imitated.
  The script lies beside the crate's sources, a part of the gate that starts it, so the rule is the
  gate's own tree's also with `-Tree`.
- **Differences from `gate.ps1` before E-1.** Parameter names of `hbs-gate.exe` without letter case
  as in PowerShell and `-Name:value`, but no abbreviated name and no value without its name (an
  unknown argument); `-Handoff` is `gate.ps1`'s. A relative `-Scope` is taken from the current
  folder (before, `gate.ps1` took it from `-Tree`). `base` only in lowercase, as the scope file's
  rules say (before, `gate.ps1` also took upper-case digits). `-Tree` that names no folder fails with
  `-Tree names no folder: <path>` (before, PowerShell's message). The catch clause rule counts the
  changed scripts only in core mode (before, every script on every run). Through `gate.cmd` the
  details print banned terms as they are; `gate.ps1` prints them as `?` until the scans move (E-2).
  The line `[gate] policy from ...; build slots in ...` is `gate.ps1`'s, printed before the build of
  `hbs-gate.exe`; `hbs-gate.exe` prints `[gate] policy from <its tree>\tools` in `inputs`.

Clippy passes (both `--all-features --locked --message-format=json`; the gate prints every rendered
diagnostic):

1. Non-test targets (`--lib --bins --examples`; `--lib` only when a selected crate has a library):
   `-D warnings`, and `-F` (forbid) for `clippy::disallowed_methods`, `clippy::disallowed_types`,
   `clippy::disallowed_macros`, `clippy::unwrap_used`, `clippy::expect_used`, `clippy::dbg_macro`,
   `clippy::todo`.
2. All targets (`--all-targets`): `-D warnings`, `-F` for the three `disallowed_*` lints, `-D` for the
   unwrap family.

A forbidden lint cannot be lowered from the source: `#[allow]`, `#[expect]` or `#[warn]` of it, of a
group that holds it (`clippy::all`, `clippy::restriction`), or inside `cfg_attr`, is error E0453. So
the spawn ban and the pure lists cannot be switched off anywhere, and the unwrap family cannot be
switched off outside test code. Test code (`#[cfg(test)]` items, `tests\`, benches) is compiled only in
pass 2, where `#[allow(clippy::unwrap_used)]` stays possible; `clippy.toml` already allows unwrap,
expect and dbg in tests. Both passes check the non-test targets; that is the price of the exact
cfg(test) boundary. A warning that `-D warnings` leaves (a `clippy.toml` path that does not resolve)
fails the stage.

Each pass has its own build folder: pass 1 `target\clippy-non-test\` (`--target-dir`), pass 2 `target\`
(package GATE-SLIM). cargo takes a result made with other clippy arguments for out of date, so in one
folder each pass had every crate checked again for the other, also when nothing had changed. Now a
crate that did not change keeps the result of each pass: cargo decides, as for every build, by the
files the compiler read, the manifest, the features, the toolchain and the clippy arguments. `clippy.toml`
is among the files read (changed or deleted: checked again), but a `clippy.toml` newly put nearer to a
crate is not. So both passes carry `--cfg hbs_gate_clippy_files_<16 hex digits>` in their clippy arguments, a hash
of the paths and bytes of the tree's clippy configuration files: any change of these files checks every
crate again. No source reads that name.

Compiled sources: after both passes, the gate reads the dep-info file of every workspace artifact of
pass 2 (the compiler's list of every file a crate compiled: modules, `#[path]` and `include!` targets,
`include_str!`/`include_bytes!` data), which lies in `target\`; pass 2 compiles every target that pass 1
does. It fails when a `.rs` file is not one that the crate's
source scans read (outside the crate directory, ignored by git, or under `target\`), and when any
other file is not among the files the scans cover, the tracked and untracked, not ignored files of
the tree (it lies outside the repository, is ignored by git, or is under `target\`); this holds for
every crate, also one with an unresolved read. This is what makes "the scans see all compiled
code" checkable, also for paths built with `concat!`/`env!`. It also fails when a crate compiles
any other file of the tree (tracked or untracked, not ignored by git) outside its own directory
that none of its compile-time reads (below) names: then the core selection, which reads the
source, would not select the crate when
that file changes (a renamed `include_str!`, a macro of another crate, a procedural macro). Not
checked there: workspace-wide files (clippy records the root `Cargo.toml` and the `clippy.toml` it
reads; the selection notes them), and the crates with an unresolved read (selected as below). The
line says how many reads of files outside their crate it checked and which crates it did not check.

- **Selection (core).** The workspace crates that own changed files (longest crate directory prefix;
  a crate at the tree root owns none), the readers of changed files (at compile time and, declared,
  at run time) and, when a changed file is not a `.rs` file, the unresolved readers (all below), plus
  the scope's `crate` entries. A crate entry
  that is not a workspace member fails `layers`. The line names each group and, for each reader, the
  changed files it reads:
  `[gate] Selection: owners of changed files [hbs_ui]; crate entries []; readers of changed files [hbs_shell (docs/spec/ux.md)]; unresolved readers [hbs_wire]`.
  When no crate is selected, clippy and tests print "no crate selected". When a workspace-wide file
  changed (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rustfmt.toml`, `rust-toolchain.toml`,
  `deny.toml`, `.cargo/`) the gate prints a note: core mode still checks only the selection; run the
  full gate. A crate is not selected because a crate it depends on changed.
- **Compile-time reads.** The files a crate reads at compile time besides its code are the
  `include_str!` and `include_bytes!` calls of its `.rs` files (also as `std::`/`core::` paths),
  found by `gate.ps1` on the tokens of `lib\RustScan.cs`, so a comment or a string never counts. A
  call names its file when its argument is one string literal (a trailing comma allowed) without a
  backslash, it stands outside every `macro_rules!` body, and the path, taken from the file's
  directory as rustc takes it, stays inside the repository. A crate that reads a changed file this
  way is a **reader** of it, unless the file lies in the crate's own directory (then it owns it).
  Paths are matched without letter case (Windows opens `docs/Spec/UX.md` for `docs/spec/ux.md`).
  Every other call is an **unresolved read**: a `concat!`, a metavariable or a constant as the
  argument; a call in a `macro_rules!` body (rustc takes that path from the file that invokes the
  macro); a backslash (the tokens do not tell an escape from a raw string; write paths with `/`); an
  absolute path or one that leaves the repository. The layers stage prints how many calls there are
  and every unresolved one with its file and line
  (`[gate] Unresolved read: hbs_wire: crates/hbs_wire/tests/support/mod.rs:30: include_str! inside a macro_rules! body (...)`).
  A crate with an unresolved read may read any file the scans cover but a `.rs` file outside its
  own directory (the compiled-sources check refuses the rest), so core mode selects it, as an
  **unresolved reader**,
  whenever a changed file is not a `.rs` file, and a note says so; when every changed file is a
  `.rs` file the note says why it is not selected. Rewriting the call with a literal path ends that.
- **Run-time reads.** A test that reads a file of the tree when it runs (`std::fs::read_to_string`
  of `docs/spec/glossary.md`, say) is no compile-time read: the scan does not see it, and a change
  of that file alone would select no crate. The policy entry `runReads` of `policy\layers.json`
  declares those files: `{ "map": { "<crate>": ["<tree path>", ...] } }`. A crate is then a
  **reader** of each of its files, as above: core mode selects it when one of them changes (unless
  the file is its own), and the selection line names it with the file. The layers stage checks
  every entry and fails on a crate that is no workspace crate, a path that is no file of the tree,
  and a path that none of the crate's scanned `.rs` files writes as it stands (the read the entry
  declares names it; a path built from pieces does not count). It prints
  `[gate] Run-time reads: <n> file(s) that the tests of <m> crate(s) read when they run (policy entry runReads)`.
  No entry, no run-time reads. Today `hbs_cli` declares `docs/spec/glossary.md` (its language
  sources test reads the glossary's tables; package UXR-FIN2).
- **Executables for tests.** A test may run an executable of another package, found by its name in
  `target\debug\` or `target\debug\examples\`. cargo does not know of that, so one that an earlier run
  or the default-feature build (below) left there would do as well. The gate names the executables the
  tests may run: the bins and the examples of the packages listed for the crates under test in
  `policy\layers.json` → `testBins.map`, and in full mode every bin of the workspace. An example counts because a
  test may run one: `hbs_view_bench` copies the example `approval_session` of `hbs_cli` as its engine.
  1. What `cargo test` would not build is built apart first
     (`cargo build -p <package>... --bins --examples --all-features --locked`). `cargo test` builds the
     bins of a package under test that has an integration test, and the examples of every package under
     test but those with `test = true` (these only as tests). So in full mode only the packages with a
     bin and no integration test are built apart (today `hbs_gate`), and in core mode the listed
     packages that are not selected themselves.
  2. `cargo test <selection> --all-features --locked --no-run` builds the tests and the rest.
  3. Every executable named must be among the artifacts cargo reported in 1 and 2 (built now, or found up
     to date with the sources), and the file must be there; otherwise the stage fails with the
     executables' names, and no test starts. A `testBins.map` package that is no workspace crate with a
     bin or an example fails too.
  4. `cargo test <selection> --all-features --locked` runs the tests.

  The line is `[gate] Executables for the tests: <n>, each reported by cargo in this run with all
  features; built apart from the tests: [<packages>]`. Until GATE-SLIM full mode built every bin with all features first;
  the default-feature build and then `cargo test` replaced each of them, so that build served no test.
- **Executables without fixture code** (full mode only; S1-C plan C-2 and OD-24). Every other cargo
  step runs with `--all-features`, so the feature `fixtures` is on and the executables the tests launch
  link fixture code. Before the builds above, full mode builds the workspace's executables with default
  features: `cargo build --workspace --bins --locked --message-format=json`. What that build did is
  taken from cargo's own report (its `compiler-artifact` messages), not from the manifests, and the
  `tests` stage fails when:
  - the build fails: an executable that builds only with fixture code (product code that calls
    something only the feature provides), with the compiler's errors above the reason;
  - a bin target of the workspace is not among the artifacts: cargo skips, with exit code 0, a bin
    whose `required-features` are off, so such an executable was not built and is never reported
    as built (every executable must build with default features, whatever feature it requires);
  - a workspace crate was built with a feature named `fixtures` (cargo lists each artifact's
    features): fixture code reached the build through some route the manifests open.

  The gate prints the executables it asks for before the build, saying only how it asks for them
  (`Executables to build with default features (no --all-features): ...`): whether `fixtures`
  stayed off is known only from cargo's report. After the build it prints the executables built,
  how many workspace crates were built (none with `fixtures` on) and how long it took (a wait for
  a build slot included), or the problems above the failure. It runs first because the executables it
  leaves in `target\debug\` are not the ones the tests run.
- **The `fixtures` feature in the manifests** (`layers`, every mode, so a package sees it before a
  full gate). The stage follows, through the manifests of all workspace crates, the features the
  default-feature build turns on, and fails at every route to a feature named `fixtures` of a
  workspace crate. Routes start at a crate's `default` feature, at a normal or build dependency on
  a workspace crate that is not optional (the features the declaration asks for), and at a bin's
  `required-features`. They go on through features (`name`, `crate/name`, `crate?/name`, in any
  workspace crate, through any number of features) and through optional dependencies that a
  feature on the route switches on (`dep:x`, `x/name`, or `x` naming the dependency), with the
  features their declarations ask for. A dev-dependency may ask for `fixtures` (the tests need it),
  and so may an optional dependency that only the crate's own `fixtures` feature switches on.
  Each route is printed step by step: a feature of the crate the route starts in by its name, an
  optional dependency as `dep:<key>` with the key its manifest gives it, and a step in another
  workspace crate with that crate's package name in front, also where the manifest names the
  dependency by another key: with `txt = { package = "hbs_text", ... }` and
  `default = ["txt/extras"]` the route is `default -> hbs_text/extras -> hbs_text/fixtures`
  (`hbs_link -> hbs_text (normal) asks for features that turn on fixtures (hbs_text/extras -> hbs_text/fixtures)`,
  `hbs_script: its default features turn on fixtures (default -> dep:hbs_text -> hbs_text/fixtures)`).
- **Text comparison.** Paths, file contents the gate compares and package ids are compared ordinally
  (character by character). The culture-aware comparison of `String.StartsWith(string)`,
  `EndsWith(string)` and of PowerShell's `-eq`, `-ceq`, `-contains`, `-in`, `switch`, `@{}` keys and
  `Select-Object -Unique` ignores characters such as U+00AD (soft hyphen), so under ko-KR a file under
  `crates/hbs_wi<U+00AD>re/` would pass for `crates/hbs_wire/` and leave the wire-field scan. The
  extension `.rs` is matched in any letter case (Windows opens `Foo.RS` for `mod foo;`); a folder
  prefix (`crates/hbs_wire/`, a crate's `target/`, `tests/`, `src/fixtures/`) only as written, so a
  variant in another letter case is scanned, not skipped.
- **One folder is excepted: `vendor\`** (ACC-7.1 for the rest; J98, ADR 0055). Every stage covers
  every other file of the tree by the same rules: a file under `legacy/` or any other folder is
  checked for its format, scanned and, when a crate compiles it, checked as a file anywhere else.
  `vendor\` holds the sources of external packages as their authors wrote them (their own line
  ends, encodings, names, links in their documents), which nobody here edits: only the `vendor`
  stage reads it, and cargo-deny sees its packages through cargo (`dependencies`). The exceptions
  that remain belong to single rules (`names.json` itself for the names, `crates\hbs_wire\` and the
  `except` crates for the wire names, the proof pack's `except` globs). What the scans do not cover
  is what lies outside the repository, what git ignores, `target\` and `vendor\`, and no workspace
  crate may use it: a path package that is not a workspace member fails `layers` wherever it lies,
  a `#[path]` or `include!` that leaves the crate fails `layers`, and a compiled file that the
  scans do not cover fails the compiled-sources check of `clippy`.
- **PowerShell catch clauses** (`format`, J117). Windows PowerShell 5.1 interprets a function for its
  first 32 calls and then runs a compiled form of it, built on another thread. That form runs a wrong
  clause of a try with three or more catch clauses: an earlier one, for an exception that the third or
  a later clause matches (TOK found it in the slot read of `lib\tokens.ps1`, section "Build tokens").
  Two clauses choose rightly, also when one of them names several types. So no try in a `.ps1` file
  under `tools/` or `ops/` (any folder below them, any letter case) has more than two catch clauses;
  where more kinds of exception need their own answer, one clause sorts the exception with `-is` and
  throws again what it does not know (as `Read-HbsSlotFile` does). The stage parses each such script
  (core mode: each changed one) with PowerShell's own parser, in PowerShell (`crates\hbs_gate\catch-clauses.ps1`,
  started by `hbs-gate.exe`; "Where each stage runs" above), and counts the clauses of every try in the syntax tree, never in the
  text: a try inside another try, in a catch block, a function or a script block is a try of its own,
  and the words of a try in comments, strings and arguments are none. Each try over the limit is a
  line with file, line and count
  (`tools/x.ps1:12: try with 3 catch clauses, more than two: Windows PowerShell 5.1 runs a wrong one once it has compiled the function (catch once and sort the exception with -is)`),
  and a script that does not parse fails with its first parse error and the number of the others,
  since its clauses cannot be counted. Other `.ps1` files of the tree (a crate's example) are not
  covered. Which files it covers is decided in `crates\hbs_gate\src\format.rs` (`is_catch_script`,
  tested by `cargo test -p hbs_gate`); `Find-CrowdedTry` in `catch-clauses.ps1` counts, and the
  self-tests define it from that text.
- **Policy source.** The policy, `deny.toml` and the scanner come from the repository that holds the
  `gate.ps1` being run; `-Tree` only says which working tree to check.
- **Builds.** Every cargo step goes through `lib\tokens.ps1` with `CARGO_INCREMENTAL=0` and four jobs.
- **Dependencies stage** keeps the old mechanism: cargo-deny 0.20.2 treats every `publish = false`
  package as private, also external ones, so the gate clears `publish` only for non-workspace package
  ids in an in-memory copy of the metadata and passes that copy to `cargo deny check licenses sources`
  (Windows target, all features, normal, build and dev dependencies). License exception files are refused.
  Its graph holds every package whose sources `vendor\` keeps (what a build compiles for that
  target is a part of what that resolve names), so the code in `vendor\` is under the allowed
  licenses; cargo metadata reports the sources of the lock (crates.io, the git URLs), not
  `vendor\`, so the sources check is as before.

## Markdown links (`links` stage, `lib\links.ps1`)

The documents link to one another and to the code, and GitHub renders those links. The stage
reads every Markdown file (`.md` in any letter case) among the tree's files (tracked and untracked,
not ignored by git: the files the scans cover) and checks its relative links. A link with a scheme
(`https:`, `mailto:`) or one that starts with `//` is external and is not followed (no network).

- **What is a link.** What GitHub (CommonMark) renders as one: inline links and images
  (`[text](dest "title")`, `![alt](dest)`, also `<dest>`, a title in quotes or parentheses, a
  link whose text wraps a line inside its paragraph, an image inside a link), reference
  definitions (`[label]: dest`; the uses `[text][label]` and `[label]` are not checked), and the
  `href` and `src` attributes of HTML tags. Not read: fenced code blocks (fences of backticks or
  tildes, also inside lists and block quotes), code spans, HTML comments, autolinks
  (`<https://...>`), a bracket that no destination follows (`[label]` alone), an escaped bracket
  (`\[`). A code span counts only when it begins before the link: ``[x](`y`)`` is a link to
  `` `y` `` (the destination is read first), and `[x](y (z))` is a link to `y` with the title `z`;
  both are links on GitHub. Not modelled:
  indented code blocks and HTML blocks (a link written inside one is read as a link), and the
  cells of a table (a link is read across `|`).
- **Where it points.** The destination, its backslash escapes taken out and percent-decoded
  (`%20`), is taken from the file's folder (`/` at its start: from the repository's root) without
  its `?query` and `#anchor`. It must name a file or a folder of the tree, written as the tree
  writes it: GitHub compares letter case, Windows does not, so `../Design/x.md` for
  `docs/design/x.md` fails with the name the tree has. A destination that ends in `/` must be a
  folder; one that leaves the repository fails. An empty destination or `#anchor` alone is this
  file.
- **Anchors.** An anchor into a Markdown file must be one of its headings as GitHub writes heading
  anchors (github-slugger): the heading's text as a reader sees it (code spans keep their text,
  links their text, images and HTML tags nothing, emphasis markers go), in lower case, without the
  characters that are not letters, marks, decimal or letter numbers, `_`, `-` or space, each space
  a `-`; a repeated anchor gets `-1`, `-2`, ... in file order. ATX headings (`#` to `######`,
  closing `#`s dropped) and setext headings (a line of `=` or `-` under a paragraph line) count, a
  heading inside a fence does not. Anchors are compared as written (a case-only difference is
  named in the finding). Into another file only the GitHub line anchors `#L12` and `#L12-L20` are
  known: the line must be in the file. Any other anchor into a file that is not Markdown, and any
  anchor into a folder, fails: the stage cannot check it.
- **Core and full.** Full mode checks every link of every Markdown file. Core mode checks every
  link of the changed Markdown files and, in the other Markdown files, the links to a changed path
  (the path itself, also a deleted one, or a folder that holds it): what the package's change can
  break. A broken link that no change reaches is left to the full gate.
- **Output.** `[gate] Links: <which files>; N relative link(s) checked, M with an anchor; K external
  link(s) not followed (no network)`, and on failure one line per link with the file, the line, the
  destination as written and what is wrong (`links: docs/x.md:12: '../y.md#z': no heading #z in
  docs/y.md`).

## Scope file

UTF-8 text, one entry per line, `#` starts a comment (anywhere on the line).

```text
# Package S1-1 (hbs_text)
base 0123456789abcdef0123456789abcdef01234567
path crates/hbs_text/**
path docs/interfaces/hbs_text.md
protected crates/hbs_text/Cargo.toml
crate hbs_schema
```

| Entry | Meaning |
|---|---|
| `base <40-hex>` | Exactly one. Lowercase full commit id the package branch starts from; must be an ancestor of HEAD |
| `path <glob>` | Repository-relative, forward slashes; `*` within a segment, `**` across segments, `?` one character; a trailing `/` means `/**`. No leading `/`, no `.` or `..` segment, no drive, no whitespace or brackets. Matched case-sensitively |
| `protected <path>` | An exact path from the protected set that the package may create, change or delete. Globs are refused here, and a `path` glob never covers a protected path |
| `crate <name>` | Optional. A workspace crate whose clippy and tests core mode runs besides the owners of changed files |

Protected set (matched case-insensitively): `**/Cargo.toml`, `Cargo.lock`, `deny.toml`,
`rust-toolchain.toml`, `rustfmt.toml`, `**/clippy.toml`, `.cargo/**`, `tools/**`, `ops/**`, `AGENTS.md`,
`CLAUDE.md`, `.gitattributes`, `docs/process/**`, `docs/design/**`, `docs/adr/**`.

`vendor/` is protected as one folder (J98): `tools\vendor.ps1` writes thousands of files there at
once, so no exact entry names them. A change below it (any letter case) is authorized only by the
entry `path vendor/**` itself (or `path vendor/`); a wider glob such as `path **` does not cover
it (`protected path not authorized: vendor/x-1.0.0/Cargo.toml is below vendor/, which needs the
scope entry 'path vendor/**' itself`). A package that changes `Cargo.lock` runs `tools\vendor.ps1`
and names `vendor/**` and `.cargo/config.toml` in its scope.

All scope errors are listed together; the gate stops in `inputs` before any build (but the one of `hbs-gate.exe` itself).

## Layer policy (`policy\layers.json`)

Source: design chapter 11 (crate table and the eight dependency rules). Every planned crate is listed with
its layer: `pure`, `io`, `model`, `ui`, `exe`, `dev` or `tool`. A workspace crate missing from the file fails the
gate; the gate prints how many crates it checked. `tool` (ADR 0069) holds the native gate `hbs_gate`:
no gpui, no workspace dependency (`deps` empty), linked by no crate (a `reach` rule), not a product
executable (the app folder does not hold it), and excepted from the API rule `spawn`.

- `sets`: named crate lists (`@pure`, `@pure_data` = pure without `hbs_engine` and `hbs_sim`, `@io`,
  `@model`, `@views`, `@ui`, `@drivers`, `@spawn`, `@tool`). Sets may name sets.
- `pureOrder`: the pure tiers text → schema → script, catalog, bench → plan → record, engine, sim, debug.
  A pure crate may depend only on pure crates of strictly lower tiers (plus its optional `extraDeps`).
  So `hbs_script` cannot depend on `hbs_catalog` or `hbs_plan`.
- `crates.<name>.deps`: the workspace crates it may depend on directly, for every dependency kind
  (normal, build, dev). Dependencies are read from manifest declarations, so renamed and bin-only
  packages are covered.
- `gpui`: `none`, `gpui` (gpui family without `gpui_platform`) or `all`; defaults per layer: model `gpui`,
  ui `all`, others `none`; `hbstudio` has `all`. Only `gpui` and `gpui_platform` may be direct
  dependencies from the Zed repository, and all Zed packages in `Cargo.lock` use one commit.
- `devOnly`: `hbs_testkit` may appear only as a dev-dependency (any crate may use it so).
- Pure crates: no external normal or build dependency, no build script; external dev-dependencies only
  from `pureDevExternal` (`proptest`).
- Path packages: a package without a source (a path dependency or a `[patch]` with a path) must be a
  workspace member. clippy does not lint other local packages and the source scans do not read
  them, so a vendored copy, a crate in a folder that the workspace excludes or a folder beside the
  tree is refused. External crates
  come from a registry or git (cargo-deny checks the sources).
- `reach`: rules over paths through the workspace graph (first hop: every kind; later hops: normal and
  build, because dev-dependencies are not transitive). `onlyFrom` = only these crates may reach the
  target; `from`/`to`/`via` = these crates must not reach the target except through `via`.
  Encoded: `hbs_transport` only from `hbs_driver_*`; `hbs_link` only from `hbs_cli`; model crates reach
  `hbs_engine` only through `hbs_engine_client`; `hbs_sim` and `hbs_simhost` never reach a driver crate;
  `hbs_knowledge_mcp` never reaches `hbs_agent`, model or UI crates; `hbs_control_mcp` (the AI operation
  server, design rule 8) never reaches the engine (`hbs_engine`, `hbs_engine_client`, `hbs_link`,
  `hbs_cli`), the device side (`hbs_transport`, `hbs_adapter`, `hbs_machine_store`, the drivers), the
  stores (`hbs_files`, `hbs_run_store`), `hbs_agent`, `hbs_knowledge_mcp`, model or UI crates;
  `hbs_cmd_calc` (the calc command program, design rule 9, ADR 0059) never reaches the engine
  (`hbs_engine`, `hbs_engine_client`, `hbs_link`, `hbs_cli`), the simulator (`hbs_sim`, `hbs_simhost`),
  the device side (`hbs_transport`, `hbs_machine_store`, the drivers), the stores (`hbs_files`,
  `hbs_run_store`), model or UI crates; `hbs_testkit` never reaches `hbs_wire`; no crate reaches the
  gate tool `@tool` (`onlyFrom` empty, ADR 0069).
- `integrationTests`: at most one integration test target per crate (design chapter 12 artifact policy);
  `exempt` lists none (`hbs_rpc`, the last pre-pivot exception, has one target `tests\hbs_rpc.rs`
  since FU-TOOL).
- `api`: the forbidden-API rules (next section). A rule may carry `testsFolder`: `scan` (as without
  it) or `skip`, which leaves each crate's `tests\` folder out of that rule (`invoke-path` and
  `one-text-doors`);
  any other value fails `layers`.
- `testBins.map`: `{ "crate": ["package with the bin or example"] }`, the packages whose executables
  a crate's tests run; before the tests the gate has the bins and examples of the listed packages
  built and checks that they were (section "Gate stages", "Executables for tests").
- `runReads.map`: `{ "crate": ["tree path"] }`, the files a crate's tests read when they run; core
  mode selects the crate when one of them changes (section "Gate stages", "Run-time reads"). The
  entry is optional.
- `appFolder`: `{ "ps1": "ops/build-app.ps1", "cmd": "ops/build-app.cmd", "manual": { "from":
  "docs/manual" }, "notices": { ... } }`. With it, `layers` checks in every mode that the two
  scripts lay out the app folder the code forms, the manual from the folder `manual.from` names and
  the notices the entry names (section "App folder"); without it (the self-tests' fixtures) the
  stage prints that it did not check. `manual.from` is the tree's folder, written with `/`, that
  holds the manual the app opens and the pictures it shows. `notices` has `folder` (the folder of
  `target\app\` that holds them, one name), `repository` (the repository's licenses), `sources` (each crate's `NOTICE.md`
  and the licenses it names for third-party code and values in its source), `assets` (a list of
  `{ "files": [...], "notices": [...] }`: the third-party files product source reads at compile
  time and the notices that cover them), `own` (the places whose files are the repository's
  own) and `thirdParty` (`{ "folder": "third-party", "borrowed": [...] }`: the tree's folder of
  the license texts of the linked packages, which both scripts copy whole below `notices\`, and
  the texts that packages without a license file carry; section "Third-party licenses"). In
  `files` and `own`, `*` stands for any characters inside one name, and a place that ends in `/`
  holds every path below it; letter case counts. A missing `manual`, `notices` or `thirdParty`, a
  missing or malformed key fails `layers`.

### Forbidden APIs, process spawning and device communication

Mechanism: a **source scan** (`lib\RustScan.cs`) for every rule, plus **clippy** lists resolved by type
for process spawning (every crate but `@spawn`) and for the pure rule (per-crate lists), plus the
**compiled-sources** check that the scan read every `.rs` file the compiler used.

The scan tokenizes Rust (comments, strings, raw strings, chars and lifetimes are recognised, so their text
never counts), expands every `use` tree (groups, `self`, renames, globs, `extern crate .. as ..`), and
checks every path, including paths after a range operator (`..std::x`), in macro bodies and macro
arguments, and inside functions with precise capturing (`impl Trait + use<>`): scanning resumes right
after each parsed use tree, never skipping to the next `;`, so a `use` that is not a declaration (`use<>`,
a `use` in a macro matcher) hides nothing. It runs on every `.rs` file of a crate: `src`, `tests`,
`examples`, `benches`, `build.rs`.
Each rule's roots are `std`, `core`, `alloc` and the first segment of each of its paths (`windows`,
`hbs_rpc`).

- **Module sources** (every crate): a `#[path = ".."]` value (also inside `cfg_attr`) and an
  `include!("..")` argument must be a string literal naming a `.rs` file inside the crate directory
  (taken from the file's directory; a module inside an inline module block resolves deeper, never
  higher). A computed value (`concat!`, a metavariable, an attribute key from a metavariable) is
  refused, and `std::include`/`core::include` may not be imported under another name. With the
  compiled-sources check this keeps every line of code a crate compiles inside the files its scans
  read. `include_str!` and `include_bytes!` read data and may name any file among the files the
  scans cover, inside the repository and not ignored by git (dep-info check).
- **pure** (`@pure`): forbidden paths `std::fs`, `std::net`, `std::process`, `std::thread`, `std::env`,
  `std::os`, `std::path`, `std::backtrace`, `std::arch`, `core::arch`, `std::time::{Instant, SystemTime,
  UNIX_EPOCH}`, `std::io::{stdin, stdout, stderr, Stdin, Stdout, Stderr, StdinLock, StdoutLock,
  StderrLock, _print, _eprint}`; macros `print`, `println`, `eprint`, `eprintln`, `dbg`, `include`, `asm`,
  `global_asm`, `naked_asm`, also as `std::<name>`/`core::<name>` paths, so `use std::include as inc;`
  is refused, and a macro invoked through a metavariable (`$m!(..)`, `$($m)*!(..)`) is refused;
  extern blocks, `#[link]`, `#[link_name]`, `#[path]` (also inside `cfg_attr`), attribute keys from
  metavariables (`#[$k = ".."]`). Mode `moduleImports: forbid`: importing a module that *contains* a
  forbidden item (`use std::time;`, `use std::io::{self, Write};`, `use std as s;`,
  `extern crate std as s;`) is itself a violation, and the words `std`, `core` and `alloc` may appear
  only as the start of a path to an allowed item: a path that ends at such a module, whatever follows
  it (`m!(std)`, `m!(std::time)`, `std::$x`, `alias!(std ! fs)`, `imp!(.std)`), is a violation, and so
  is any variable, field or argument named `std` or `core`. The finding tells the two apart: a lone
  word that is a member after an expression (`self.core`), or that stands anywhere outside a macro's
  token tree (`core: u8`, `let std = ..`, `f(core)`), is reported as "used as a name ...; rename it";
  inside a macro's token tree it may be a module path handed to the macro and is reported as a
  module path. (`alloc` as a name is not refused: no forbidden path starts with it.) Import the
  items you need:
  `use std::time::Duration;`, `use std::io::Write;`. Therefore no alias of `std`, `core` or such a
  module can exist, and every route to a forbidden item writes its full path somewhere. Globs from
  such modules (`use std::time::*;`) are refused. Pure crates cannot depend on external crates (so no
  proc macros).
- **spawn** (every crate except `@spawn` = `hbs_rpc`, `hbs_testkit`, and `@tool` = `hbs_gate`, the
  explicit exception of ADR 0069 to design 11 rule 3: the gate starts cargo, git, cargo-deny and the
  token helper by argv, never a `.cmd` file or a shell; since E-1 git, cargo, rustc and PowerShell
  for the catch clause rule): forbidden path
  `std::process::Command` and the Win32 process-creation identifiers (`CreateProcessW`,
  `ShellExecuteExW`, `WinExec`, ...). Like a crate of `@spawn`, `hbs_gate` carries
  `crates\hbs_gate\clippy.toml`, the root `clippy.toml` without the spawn-ban block, and the layers
  stage holds every crate of `@spawn` and `@tool` to that copy. Mode `resolve`: root-based imports become crate-wide aliases;
  a path is resolved both from its first segment and from any later segment that is an alias. So
  `use std::process; process::Command::new(..)`,
  `crate::process::Command`, `use std::{process::{self as p}}` and
  `mod sys { pub use std::process; } sys::process::Command` are caught (a crate module that happens
  to share an alias's name is treated as the alias).
- **ffi** (every crate except `@pure`, `@spawn`, `hbs_transport`): no extern blocks, `#[link]`,
  `#[link_name]`, `#[link_ordinal]`. Foreign declarations bypass every path list (the C runtime's
  `system`, a renamed `CreateProcessW`). Exporting functions (`extern "C" fn`, `#[unsafe(no_mangle)]`)
  and `extern "system" fn` pointer types stay allowed.
- **device** (every crate except `@pure`, `hbs_transport`, `hbs_testkit`; design 11 rule 3, second
  sentence): no `std::net`, no `windows::Win32::Devices` (serial, HID, setup API, ...),
  `windows::Win32::Networking`, `windows::Win32::System::LibraryLoader` (and the same under
  `windows_sys`), and the identifiers of DLL loading, serial configuration, HID and Winsock
  (`LoadLibraryW`, `GetProcAddress`, `SetCommState`, `HidD_GetAttributes`, `WSAStartup`, ...).
  `hbs_testkit` is excepted for TS-6: its peers listen on 127.0.0.1 for tests.
- **knowledge** (`hbs_knowledge_mcp`, design rule 7): no processes (`std::process`, and the launching
  API of `hbs_rpc`: `hbs_rpc::LaunchSpec`, `hbs_rpc::run`, `hbs_rpc::connect`; the server loop stays
  allowed), no `std::net`, no file writes (`std::fs::write`, `OpenOptions`, `File::create`,
  `create_dir*`, `remove_*`, `rename`, `copy`, `hard_link`, `soft_link`, `DirBuilder`, ...).
- **control-mcp** (`hbs_control_mcp`, design rule 8, ADR 0045): no processes (`std::process`, and the
  launching API of `hbs_rpc`: `LaunchSpec`, `run`, `connect`, `connect_device`,
  `connect_device_capturing_stderr`, `end_recorded`; its JSON-RPC message reading stays allowed) and no
  `std::net`. The crate's only way to the app is the conversation's named pipe; the general spawn, ffi
  and device rules apply too (so `windows::Win32::Networking` and extern blocks stay refused). File
  writes are not listed: the app's end of the channel writes nothing, and the review sees the server.
- **regex-only-in-calc** (every crate except `hbs_cmd_calc`, tests included; design rule 9, ADR 0059,
  `dependencies.md` regex row): no path of a regular expression crate (`regex`, `regex_lite`,
  `regex_automata`, `regex_syntax`, `fancy_regex`, `pcre2`, `onig`). The language's `matches` (a
  wildcard anchored at both ends) and the descriptor templates keep their own grammars. The one
  manifest that names a regex crate is `hbs_cmd_calc`'s (`regex` 1.13.1, package CALC-N2); the rule
  holds whatever manifest names one.
- **machine-store-app** (`hbs_workspace`, tests included; G plan OD-41 (a), first step): no path of
  `hbs_machine_store`. The one-segment path matches every path of the crate by prefix, as in
  `knowledge`. The edge `hbs_workspace` → `hbs_machine_store` reaches the store's whole surface
  (permits, device locks, the energize log, trust-record writes) from the GUI process. After
  contract 51 (S3-C1 g) gives the app its read-only surface, the lead narrows the rule (a policy
  adjustment). The rules have no allow-list form (S3-C Step 0 3.7): the narrowed rule lists the
  store's writing surface (its modules and types in `paths`, its method names in `idents`) and
  blocks only what it lists. The read-only surface and the `fixtures` writer pass because they
  are not listed, and so does a writing item added to the store later until it is added to the
  list; a method reached through a value, `Deref` or a trait escapes `paths` (see below), and
  `idents` covers only the names it lists.
- **invoke-path** (every crate except `hbs_link`, the crates that define the items and the
  receiving side of the device protocol; each crate's `tests\` folder is not read; design 16, the
  lead's tool job 3; `docs\interfaces\hbs_cli.md` 9; `quality-rules.md` HB-11; ADR 0032 N): the
  host's way to a device call lives only in `hbs_link`. Forbidden: `hbs_wire::device::Invoke` (the
  body of a `device.invoke` request), `hbs_wire::device::Method::DeviceInvoke` (its method) and the
  identifier `into_parts` (opening a `hbs_engine::CheckedCall`; no other crate uses the name).
  Excepted: `hbs_link`; `hbs_wire` and `hbs_engine`, which define them; `hbs_adapter`, the drivers
  and `hbs_simhost`, which receive and decode `device.invoke`. The conformance session's tunnel
  call (contract 34c) is a private type of `hbs_link` and needs no entry. The `tests\` folders are
  left out because `hbs_cli.md` 9 fixes the check for the sources and the documents do not decide
  test code that observes or drives the device protocol (policy decision 38). Not seen: the method
  name `device.invoke` as a string literal (`hbs_cli`'s own test `link` checks its sources for it,
  and for the connection and launch names).
- **no-window-control** (every crate, tests included; AGENTS 4, design 11; S3-C decisions 12 (11)):
  no identifier that brings a window forward, shows or hides it, finds a window, posts or sends it a
  message, or synthesises input (`SetForegroundWindow`, `ShowWindow`, `FindWindowW`, `PostMessageW`,
  `SendMessageW`, `SendInput`, `keybd_event`, ...). `Win32_UI_WindowsAndMessaging` is on for
  `hbs_cli` only for the power notifications; a message-only window for them stays possible.
- **inflate-in-files** (every crate except `hbs_files`, tests included; ADR 0060, package PKX,
  `docs\architecture\dependencies.md` 1): no path of `miniz_oxide`, the DEFLATE decoder of a pack
  archive, nor of the other decompression crates of `Cargo.lock` (`flate2`, `zune_inflate`,
  `fdeflate`, `zlib_rs`; F5 of the PKX security review). Each one-segment path matches every path
  of its crate by prefix, as in `knowledge`. `hbs_files::executable_pack::archive` is the one
  reader of a zip: it checks the stated SHA-256 first, reads the zip strictly and stages the pack
  for the folder install's checks, so every other crate reaches decompression only through it.
  Not seen here: a dependency renamed in a manifest (`x = { package = "flate2" }`) is named `x`
  in code, and the scan knows no manifest names; nor a dependency declared and never named. The
  gate has no other check of them (the `layers` stage reads the workspace dependencies of a
  manifest, not its external ones). The manifests are protected paths, and `hbs_files`'s test
  `no_other_manifest_declares_a_decompression_crate` reads every crate's `Cargo.toml` and the
  workspace table for a decompression crate under any key.
- **one-text-doors** (every crate except `hbs_schema` and `hbs_link`; each crate's `tests\` folder is
  not read; ADR 0070 B.3, `docs\spec\ux.md` 13.1, `docs\interfaces\hbs_schema.md` "UXR-C1", package
  UXR-L3): the one door that gives one text to both languages is `LocalizedText::raw`, for text
  from outside the product. Forbidden: the doors that go away,
  `hbs_schema::language::LocalizedText::same` and `hbs_schema::language::LocalizedText::from` (a
  named `From`); a path through an alias of the type (`use ... LocalizedText as Words;
  Words::same`) is resolved. Excepted: `hbs_schema`, which defines them, and `hbs_link`, the named
  limit whose prose the language package after stage 3's engine packages pairs; that package then
  deletes the doors and the exception. Not seen: an implicit `.into()` or `From::from` whose target
  type is `LocalizedText` (the type is not in the text); `hbs_cli`'s test
  `tests\language_sources\` counts the doors in product code. The `tests\` folders are left out
  because a test may build a hand-made text either way; the `#[cfg(test)]` items of `src` are read.
  Self-test case `api-one-text-doors`.
- **Clippy, spawn** (type-resolved, every crate except `@spawn`): the root `clippy.toml` has a
  `# BEGIN spawn-ban` ... `# END spawn-ban` block with `disallowed-methods`
  (`std::process::Command::{new, spawn, output, status}`) and `disallowed-types`
  (`std::process::Command`). It catches a `Command` obtained from a function that `hbs_rpc` re-exports
  and spawned elsewhere. Clippy reads only the nearest `clippy.toml`, so each `@spawn` crate has its own
  copy *without* the block (`crates\hbs_rpc\clippy.toml`). The gate fails when such a copy is missing or
  differs, when the block lists no entries, and when any other `clippy.toml` or `.clippy.toml` exists
  anywhere in the tree.
- **Clippy, pure** (design 11 rule 1, "per-crate clippy lists"): each pure crate carries
  `crates\<name>\clippy.toml` = `policy\clippy-pure.toml`: the root file with the spawn-ban block
  replaced by a `# BEGIN pure-ban` block that keeps every spawn-ban entry and adds the file-system,
  network, process, thread, environment, stdio, clock and path functions and types and the print,
  `dbg` and `asm` macros. The gate fails when a copy is missing or differs, when the template differs
  from the root outside the block, or when the block lacks a spawn-ban entry. Clippy bans items, not
  modules, and does not see `include!` (a builtin macro); the scan covers both. The lists are the
  second line: a route that the scan misses still meets a type-resolved ban on the item itself.
- **Tests are not exempt** from the API rules. The design gives no exemption: time-dependent cases are
  tested with an injected clock in the pure core (design 12), and process-level tests run under the
  bounded supervisor of `hbs_testkit`, which takes a program and arguments, not a `Command`. The rules
  that leave the `tests\` folders out are `invoke-path` (`testsFolder` `skip`, policy decision
  38) and `one-text-doors` (package UXR-L3).

What the scan still cannot see (each is backed as stated): a forbidden item reached through a type it
cannot name, for example a `File` obtained elsewhere and written with `std::io::Write` (knowledge rule;
no clippy list), a value whose type comes from an external crate's function (spawn: clippy; pure: no
external crates), a module of the crate that shares an alias's name (reported, a false positive), and
outside pure crates a macro that receives `include` as an argument and includes a non-`.rs` file
(clippy still sees that code for spawning; the device and knowledge rules do not).

### Fixture paths (S1-C plan C-2, OD-24)

A crate's hand-made fixtures live in `src\fixtures\`, declared behind the cargo feature `fixtures`
(`#[cfg(feature = "fixtures")] pub mod fixtures;`). They serve tests only, so in every workspace
crate the fixture module of any crate (`hbs_plan::fixtures`, the crate's own `crate::fixtures`, and
every other way to name it) may be named only in `.rs` files under the crate's `tests\` folder and
inside its `src\fixtures\` folder. Everywhere else (`src`, `#[cfg(test)]` modules in `src` included,
`examples`, `benches`, `build.rs`) the `layers` stage fails with the file and line
(`[fixtures] uses hbs_plan::fixtures::runnable_pass outside tests/ and src/fixtures/ ...`).

The scan (`lib\RustScan.cs`, `FixturePaths`) works on tokens, without knowing which crate a name
stands for, so it counts every module path through a segment named `fixtures`, wherever the path
starts:

- an import whose path has that segment: `use hbs_plan::fixtures as fx;`,
  `use hbs_plan::{fixtures::{self as f}};`, `use super::fixtures::*;`;
- a path in code in which `fixtures` is a module, followed by `::` and a name:
  `hbs_plan::fixtures::x`, `::hbs_plan::fixtures::x`, `crate::fixtures::x`, `self::` and `super::`
  forms, an alias (`use hbs_plan as p;` then `p::fixtures::x`, `use crate as c;` then
  `c::fixtures::x`), a macro metavariable (`$crate::fixtures::x`, `$c::fixtures::x`), and
  `fixtures::x` after a glob import (`use super::*;` in a test module of `lib.rs`);
- inside a macro's token tree, any path joined to `fixtures` by `::` (`m!(hbs_plan::fixtures)`).

Not counted: the word alone (a variable, field or argument named `fixtures`, `S { fixtures }`,
`s.fixtures`), the declaration `pub mod fixtures;`, the feature name in `#[cfg(feature = "fixtures")]`
(a string), comments, and outside macros a path that ends at `fixtures` (an item of that name:
`Self::fixtures()`). Not seen: a macro defined in `src\fixtures\` and invoked elsewhere (its call names
no fixture path); for code the executables compile, the build without features (above) fails on it.

## Scans (`policy\names.json`, `policy\wire-fields.txt`, `policy\wire-keys.txt`)

- **Text files.** Every tracked and untracked non-ignored file of the tree, in every folder, is
  classified by three rules (policy decision 27):
  - A file that starts with a byte order mark is text in that encoding: UTF-8, UTF-16 LE/BE or
    UTF-32 LE/BE (Windows PowerShell 5.1's `>` and `Out-File` write UTF-16 LE with one). If the rest
    is not valid in that encoding, the stage fails with the file's name.
  - A file without a byte order mark that holds a NUL byte anywhere is binary (fonts, images,
    archives, NUL-terminated string tables, captures) and is not read. UTF-16 without a byte order
    mark is not guessed as text: when it holds a NUL byte (every ASCII character in it does) it is
    binary; when it holds none (Hangul only, for example) the next rule reads it as UTF-8. Most such
    files are not valid UTF-8 and fail as `not valid UTF-8 and no byte order mark` (`5C D5 6D AD B4
    C5`, three syllables). Some are valid UTF-8 by chance and are read as that other text, so they
    pass and their real words are never seen (`C3 AC C3 AC C3 AC`, three U+ACC3 syllables, is read
    as three U+00EC characters).
  - Any other file must be valid UTF-8 text; if it is not (ANSI text from `Set-Content`, for example),
    the stage fails with its name. There is no exemption list: a fixture that needs such bytes keeps
    them as a byte array in code (`AGENTS.md` section 7).

  Text over 8 MB (a file over 8 MB that is not binary by these rules) fails the stage too. A failure
  prints the file and the reason (`text: <file>: ...`). The stage prints how many files were text,
  binary and not read, and unreadable.
- **Names.** Every such text file (and every file's path) is searched for the terms in `names.json`:
  the old runner's name in any letter case (stored
  hex-encoded, so the name is written nowhere in the tree), the old identifiers and CSV column name, the
  old assumption registry ids and document name, the old handover citation form (the Korean form and
  the English form used in code comments), and the old status and source labels of design chapter 12,
  stage 0. `names.json` is the only exempt file. A term is matched with every run of white space in the
  text (spaces, tabs, line breaks) read as one space, so a term of several words is found however its
  words are separated; the finding gives the line where the term starts. Findings print the file,
  line and the reason, never the term: a term in the file's path is printed as `?` characters.
- **Wire fields.** Design 11 rule 5: transmitted field names live only in `hbs_wire`. Two lists, both
  checked in every `.rs` file outside `crates\hbs_wire\`, in a crate or not; each refused literal is
  reported with its file and line:
  - `wire-fields.txt`: a Rust string literal that equals a listed name, or contains it quoted
    (`"name"` or `\"name\"`). For names that are no common word. Checked in every crate but
    `hbs_wire`.
  - `wire-keys.txt`: a name only as a JSON key, so the word itself stays free (`"id"` and `"type"`
    pass): a string literal that contains `"name"` or `\"name\"` followed by a colon (white space and
    the escapes `\n`, `\r`, `\t` between them allowed), such as a JSON object written by hand
    (`r#"{"id": 1}"#`, `"{\"id\":1}"`), or a string literal that is the name and is followed by the
    token `:`, a key in a macro (`serde_json::json!({"id": 1})`). A quoted word that no colon follows
    (`"say \"id\" here"`) passes. A name in both lists is checked as a `wire-fields.txt` name. Not
    checked in the crates that the list excepts with a line `except <crate>`: the files of that
    workspace crate (its directory, without the directories of crates nested in it). The list
    excepts `hbs_rpc`: the transport layer's JSON-RPC envelope and MCP fields (`id`, `code`,
    `message`, `name`, `version`) are its own vocabulary, and rule 5 is about the protocol shape in
    `hbs_wire` (the lead's decision). The scans line says which crates are excepted.

  One name per line, `#` starts a comment; a name with white space, a quote or a backslash could never
  match and fails the stage with the file and line, and so does an `except` line in `wire-keys.txt`
  that does not name one workspace crate (an `except` line in `wire-fields.txt` is not a name
  either). Fixture data files are not Rust literals and are not scanned. The contract package that
  adds a protocol bundle lists its distinctive names in `wire-fields.txt`; the lead lists the
  bundle's other field names, and any further exception, in `wire-keys.txt` after that contract is
  merged. Not seen: a key split from its colon across literals (`concat!("{\"id\"", ":1}")`).
- **Private paths.** A user-profile folder path (a `Users` folder followed by a name and a separator,
  except Public and Default; forward slashes and doubled backslashes included) and any path through an
  application-data folder. Every text file read as above (tracked and untracked non-ignored files,
  in every folder). Findings never print the matched text.
- **Stage-stub marker** `NotInThisStage` (in `names.json`): the identifier of the typed "not in this
  stage" error that skeleton code returns. Counted in every `.rs` file on every run;
  `-Mode full -StageEnd` fails while any remain. Define it as an error variant in the crate that needs it
  and remove the variant with the last stub.
- **Subset marker** `NotSupportedYet` (`subsetMarker` in `names.json`; S1-C plan C-7 and OD-45, S2-C
  plan C-7 and L-7): the one identifier of the subset boundary, which outlives a stage only where
  the plan keeps it. Counted like the stage-stub marker, in every `.rs` file on every run
  (`[gate] Subset marker NotSupportedYet found N time(s), M outside [] (refused at stage end)`).
  `-Mode full -StageEnd` fails at each one in a `.rs` file that does not belong to a crate of
  `stageEndCrates` (the crate whose directory holds the file; tests and comments count too), and
  at each one in a `.rs` file of no crate, with the file, line and crate (`stage-end:
  crates/x/src/a.rs:12: subset marker NotSupportedYet in crate x; after this stage no crate may
  hold it`; with crates on the list, `... after this stage only <crates> may hold it`). The list
  is the one for the end of the current stage, and it is empty: `hbs_plan`, the last crate on it
  (code commands, annex A 4.9), no longer holds the marker, so from the end of stage 7 the marker
  is refused in every crate (ACC-7.1, S3-C decisions 91.10). The lead changes the list for a
  later stage end. An entry that names no workspace crate, and a
  missing `name` or `stageEndCrates`, fail the scans stage on every run. Only the identifier is
  counted: the diagnostic spelling `not-supported-yet` is a string and is not checked.
- **Proof pack** (`proofPack` in `names.json`; `docs\interfaces\demo-pack.md` 5, S2-C plan L-7).
  The outside pack `demo` shows that the product is generic only while nothing in the product
  knows it: no text file under `crates/*/src/` outside `crates/*/src/fixtures/`, and none under
  `packs/` or `fixtures/s2/packs/std/` (the std pack's place after and before S2-CX), `templates/`
  or `conformance/` (the stage-3 data places of the descriptor templates and conformance vectors,
  S3-C decisions 4.8; a place that does not exist is simply empty), writes its id `demo`, its type `demo.fan`, its unit `rpm`, its
  dimension `demo.rotation` or its command `demo.spin_up` (group `spin_up`). Checked on every run,
  not only at stage end. The terms are the search of section 5 (`\bdemo\b|spin_up|\brpm\b|
  demo\.rotation|demo\.fan`), matched case-sensitively, with `\b` read as an ASCII word boundary:
  no ASCII letter, digit or `_` on that side, so `demo` next to Hangul counts and `demos` or
  `rpm2` does not; `spin_up` counts inside any word (`acme.spin_up` too). Places and exceptions are
  globs of the scope-file kind, matched as written (`src/Fixtures/` is not excepted). A finding
  gives the file, the line and each term on it, a term inside a longer one (`demo` in `demo.fan`)
  once: `pack: crates/x/src/a.rs:12: names the pack demo: 'demo.fan' (its type demo.fan); allowed
  only in test code and crates/*/src/fixtures/**`. A missing entry, a place that is not such a
  glob and a pack without terms fail the scans stage. The line `[gate] Proof pack demo: N text
  file(s) read in [...] outside [...]; K name(s) in test code allowed, M line(s) refused` gives the
  counts.
- **Test code** (where "tests may name it" ends). In a `.rs` file the pack's names may stand in
  test code, which the layers stage finds per crate on the tokens of `lib\RustScan.cs`
  (`TestModules`), starting from the crate's targets as `cargo metadata` lists them (lib, bins,
  tests, examples, benches, build script):
  - a module item with an outer attribute `#[cfg(test)]`, or `#[cfg(all(..))]` with `test` as one
    of the arguments of `all` (other attributes and `pub` may stand with it). An inline module is
    test code from its first attribute to its closing brace; text after the brace is not.
  - a whole file, when the targets reach it only through such declarations: directly
    (`#[cfg(test)] mod cases;` in `lib.rs`) or below one (`mod inner;` in `cases.rs`, a
    `mod deep;` inside `#[cfg(test)] mod tests { .. }`). `mod name;` is resolved as rustc
    resolves it: `name.rs` or `name/mod.rs` in the module's folder (a root, a `mod.rs` and a
    `#[path]` file own their folder; any other file `a.rs` owns `a/`), below the folders of the
    inline modules around the declaration, or the `#[path]` value (from the file's folder, or
    from the inline module's). A name that both forms find, or neither, reaches nothing. Paths are
    matched exactly, then without letter case if one file fits (Windows opens it). A file that a
    declaration without the attribute also reaches is product code.
  - not test code: a `#[cfg(test)]` function, impl or other item, `#[cfg(any(test, ..))]`,
    `#[cfg(not(test))]`, an inner `#![cfg(test)]`, a module written inside a macro's token tree,
    a file that no target reaches, and every file that is not Rust. A name there fails; move it
    into a test module, a test file or `src/fixtures/`.
  A crate's `.rs` file is searched in the text the layers stage found its test code in, so the
  ranges and the hits count the same characters.

## Build tokens (`cargo.ps1`, `lib\tokens.ps1`)

- **Where they hold.** `cargo.ps1` and `cargo.cmd` keep the rules below in the multi-worktree
  arrangement only. They tell it from the tree they lie in (the folder above `tools\`): only a tree with
  `.git` in it is a repository, and git is asked for nothing in any other; for a repository, `git
  rev-parse --path-format=absolute --git-common-dir` must name a folder called `.git`, the folder that
  holds it must be called `hbstudio`, and a folder `hbstudio-wt` must lie beside that one (names compared
  without letter case). A repository whose `.git` is there but git is not on PATH is a refusal: whether
  it is the arrangement cannot be told.
- **Anywhere else** (a clone in a folder of any name, on any branch, or a source bundle without `.git`)
  they print one line, `[cargo.ps1] not the multi-worktree arrangement (<why>): cargo runs as given, with
  no build slot, no disk check and cargo's own jobs` (`[cargo.cmd] ...` from cmd.exe), and run cargo with
  the arguments as given: no slot, no disk check, no `-j` inserted or refused, no `CARGO_BUILD_JOBS` or
  `CARGO_INCREMENTAL`; `cargo.cmd` builds no helper. They refuse only no arguments, a first argument
  `+toolchain` (the tree's `rust-toolchain.toml` selects the toolchain), and `CARGO_TARGET_DIR` or
  `RUSTUP_TOOLCHAIN` set, with `[cargo.ps1] REFUSED: <reason>` and exit 2; otherwise the exit code is
  cargo's. `cargo.ps1` refuses too when no cargo is on PATH. The why is `this tree has no .git`, `its
  common git folder <folder> is not a folder named .git`, `its main working tree <folder> is not a folder
  named hbstudio` or `no folder hbstudio-wt lies beside its main working tree <folder>`.
- **The gate** and the self-tests always hold a slot and pass `-j 4` (they need git anyway).

In the arrangement:

- Two slots shared by all worktrees: `<git common dir>\hbs-build-tokens\slot-1.lock`, `slot-2.lock`
  (`D:\hbstudio\.git\hbs-build-tokens`; every worktree resolves the same common directory).
- A slot is a file created with CreateNew and held open with DeleteOnClose while cargo runs; it records
  the owner's process id, process start time, worktree, time and command. When the owner ends for any
  reason Windows deletes the file. A slot whose owner process is gone, or whose process id now belongs to
  a process with another start time, is stale and removed. The holder shares Read only, so a live slot
  cannot be deleted by mistake.
- The slot file belongs to the PowerShell process that runs `gate.ps1` or `cargo.ps1`; the build runs
  in its children. When it first takes a slot, that process puts itself into a Windows job object
  (`lib\TokenNative.cs`) and stays in it until it ends; every process it starts from then on, in a
  build or not, is created in the job (cargo, rustc and the linker inherit it). While the process
  holds a slot, the job ends every process in it when the job's only handle, the holder's, closes. So
  a holder that ends without its process tree (a tool's time limit, `Stop-Process`) ends its build
  with it, and no build runs on after its slot file is gone. It also ends every other process it
  started since its first slot that still runs then (one started between two builds, or a server a
  build left running), unless that process explicitly asked to break away from the job. When the
  process releases its last slot the flag is cleared and taking a slot sets it again: only a holder
  that ends while it holds no slot ends nothing with it. Running `.\tools\cargo.ps1` in an
  interactive shell's own process (not through `powershell -File`) makes that shell such a holder: a
  program started from it afterwards ends with it if the shell is closed during a later build. If the
  job cannot be set up, the slot is released again and the step fails with the Windows error
  (`[cargo.ps1] REFUSED`, or `[gate] FAIL` in the stage that wanted the slot).
- Slot files are created and removed by other processes at any moment. A slot is looked at by opening
  its file once; a file that vanishes meanwhile, or that its holder has released while another
  process still reads it (delete pending), counts as free or busy for that round and never stops the
  wait with an error. A slot file without a readable owner record counts as busy while it is younger
  than 30 seconds (a holder may still be writing it) and stale after that.
- The `.ps1` side sorts a failed open of a slot file by the exception's type in one catch clause, and
  no try in `lib\tokens.ps1` has more than two catch clauses (the format stage holds every `.ps1`
  file under `tools\` and `ops\` to that; section "Gate stages"). Windows PowerShell 5.1 interprets a
  function for its first 32 calls and then runs a compiled form, built on another thread; that form
  runs an earlier clause of a try with three or more catch clauses for a match on the third or a later
  one. Until TOK the slot read had a clause per type, so once a process had looked at slots more than
  32 times (a wait looks at both every 2 s) a delete-pending slot counted as free (the create that
  followed failed, so the slot still counted as taken) and a locked one as being released; the
  self-test case `tokens-vanishing-slot-file-is-busy` failed in runs that had waited for a real slot.
- Waits up to 60 minutes, printing the holders when it starts waiting and every minute; then fails with
  the holders listed.
- Refuses before taking a slot when the drive that holds the worktree has less than **30 GB** free, and
  prints the free space (`$HbsTokenMinFreeGB` in `lib\tokens.ps1`; tests pass a threshold directly).
- Four jobs (ADR 0073; two until then): inserts `-j 4` after building subcommands (`build check test clippy run bench doc rustc
  rustdoc fix`), refuses any other `-j`/`--jobs` value and `+toolchain`, sets `CARGO_BUILD_JOBS=4` and
  `CARGO_INCREMENTAL=0`. `.cargo\config.toml` sets no jobs (until ONB-1 it set `[build] jobs = 2`), so a
  plain `cargo build` takes cargo's default for the PC; on the development PC cargo runs through these
  scripts only.
- Subcommands that never compile (`fmt metadata tree deny locate-project pkgid version help
  verify-project read-manifest generate-lockfile update fetch clean search config`) run without a slot.
- `cargo.ps1` prints `[cargo.ps1] REFUSED: <reason>` and exits 2 when it refuses; otherwise the exit code
  is cargo's.
- `-V`, `--version`, `-h`, `--help` and `--list` before any subcommand mean no subcommand (no slot); they
  are compared as written, so `-v` (`--verbose`) does not count and `cargo.ps1 -v build` takes a slot (until
  ENV-CMD it ran without one).
- The slot folder is found with `git rev-parse --path-format=absolute --git-common-dir`, read as UTF-8
  whatever the console's code page, so the `.ps1` tools and `cargo.cmd` name the same folder also when the
  repository's path is not ASCII.
- **Shared with cmd.exe.** `cargo.cmd` takes the same two slots by the same rules (next section): the same
  slot files, owner record, stale rules, wait and messages, the same job object (`lib\TokenNative.cs`), the
  same plan. A holder of either side counts against the two. The values (two slots, 30 GB, 60 minutes, four
  jobs, the two subcommand lists) are written in `lib\tokens.ps1` and in class `CargoCmd` of
  `lib\TokenNative.cs`; `test-gate.ps1` checks that they are equal and that both make the same plan for the
  same arguments. `CARGO_INCREMENTAL=0` and `CARGO_BUILD_JOBS=4` are set in `Invoke-HbsCargo` and in
  `cargo.cmd`; the self-tests see both values arrive at cargo from each side. `hbs-gate.exe` sets them for its
  `cargo fmt` (`crates\hbs_gate\src\format.rs`); the self-tests check that its number of jobs is the same.

## cmd.exe entries (`cargo.cmd`, `ops\env.cmd`, `ops\setup.cmd`, `ops\build-app.cmd`)

For a PC where PowerShell cannot run (execution policy, AppLocker, constrained language mode): preparing,
building, testing and running work from `cmd.exe` alone (ADR 0044). The gate moves to `gate.cmd` stage by
stage (ADR 0069; until every stage has moved, it ends with INCOMPLETE). The self-tests,
`ops\worktree.ps1` and the package procedure stay PowerShell (`docs\process\setup.md` section 11).

| Entry | What it does |
|---|---|
| `ops\setup.cmd` | Checks every prerequisite where the build looks for it and prints one line each (`ok`, `missing`, `unchecked`, `info`) with what to do; changes nothing. `ops\setup.cmd apply` first sets what the repository can set itself, then checks again. Exit 0 when everything is in place (the `info` lines do not count), 1 otherwise, 2 for a wrong argument (an empty one, `""`, is one, also after `apply`) |
| `ops\env.cmd` | The checks of `ops\env.ps1` in the same order and with the same OK line; on success the calling session keeps the cargo bin folder first on PATH, `GIT_TERMINAL_PROMPT=0` and `GCM_INTERACTIVE=never`. A failed check prints `[env.cmd] REFUSED: <reason>`, exits 1 and leaves the session as it was |
| `tools\cargo.cmd` | The rules of `cargo.ps1` for the tree (section "Build tokens"): in the multi-worktree arrangement on the same slots, elsewhere cargo as given; `[cargo.cmd] REFUSED: <reason>` and exit 2 when it refuses, otherwise cargo's exit code |
| `ops\build-app.cmd` | What `ops\build-app.ps1` does (section "App folder"), through `ops\env.cmd` and `tools\cargo.cmd`, with the same argument, the same layout and the same last lines and exit codes; the calling session keeps its folder and its environment |
| `ops\package-app.cmd` | What `ops\package-app.ps1` does (section "Portable ZIP"), through `ops\build-app.cmd` and the programs of `%SystemRoot%\System32` (`tar.exe`, `certutil.exe`, `fc.exe`), with the same files and the same last lines and exit codes; the calling session keeps its folder and its environment |
| `tools\gate.cmd` | The gate (ADR 0069): `ops\env.cmd`, `tools\cargo.cmd build -p hbs_gate --locked --manifest-path <tree>\Cargo.toml`, then `target\debug\hbs-gate.exe` of the tree with the arguments as given (those of `gate.ps1`). Its last line and exit code are the gate's (`PASS` 0, `FAIL` 1, `INCOMPLETE` 2; section "Gate stages"); when `ops\env.cmd` refuses or the build fails, `[gate.cmd] REFUSED: <reason>` below that step's messages and exit 3, and no `hbs-gate.exe` starts (not one an earlier build left) |

- **`cargo.cmd` and its helper.** cmd.exe has no job object and no file held open with delete-on-close, so
  the slot rules run in a helper: `lib\TokenNative.cs` compiled with `HBS_CARGO_EXE` by the C# compiler of
  the .NET Framework 4 that is part of Windows (`%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\csc.exe`,
  the compiler `Add-Type` also uses) into `target\hbs-tools\hbs-cargo.exe` of the tree. `cargo.cmd` builds it
  again whenever the source differs from the copy it was built from (`hbs-cargo.source.cs` beside it);
  a source that does not compile is a refusal with the compiler's messages. It first asks the helper
  (`check`) whether the arguments need a slot (refusals are decided there too). Without a slot `cargo.cmd`
  runs cargo itself with the arguments as given, so that no running helper keeps `cargo clean` from
  removing `target\`. With one, the helper (`run`) takes the slot, ties itself to the job object, runs
  cargo in the same console with the planned arguments (each quoted for the C runtime's rules, so spaces,
  Hangul and the arguments after `--` arrive unchanged) and returns cargo's exit code. The helper starts
  cargo at `%USERPROFILE%\.cargo\bin\cargo.exe` (the place `ops\env.cmd` checks) and finds `git.exe` in a
  folder of PATH. In the slot folder its owner record is the helper's process. An argument that holds a
  character cmd.exe treats specially (`& | < > ^`) must be quoted.
- **`ops\setup.cmd`.** It looks where the build looks: in a repository (`.git` in the tree) git in PATH,
  and in a tree without `.git` one `info` line instead that says git, the git settings and the hook are
  not checked; rustup in `%USERPROFILE%\.cargo\bin`; the pinned toolchain and rustfmt and clippy (`rustup
  toolchain list`, `rustup component list --installed`); the MSVC linker by letting rustc of the pinned
  toolchain link a test program (rustc finds `link.exe` and the Windows SDK libraries itself); `fxc.exe` as
  the build script of `gpui_windows` finds it for release builds (`GPUI_FXC_PATH` when it names something
  that exists, else `where.exe fxc.exe`, else `bin\<newest version>\x64\fxc.exe` below the Windows 10 SDK
  folder that the registry names); the C# compiler `cargo.cmd` needs; the active toolchain (`rustup show
  active-toolchain` in the tree's root names the pinned one; otherwise the line gives rustup's answer and
  what to undo); in a repository the four local git settings of `docs\process\setup.md` section 3; in the
  multi-worktree arrangement the hook (`<git common dir>\hooks\pre-commit` with the bytes of
  `ops\hooks\pre-commit`), and in another repository an `info` line that it is not needed and why;
  cargo-deny is only reported; then the PowerShell execution policy, reported only (four `info` lines,
  next item). rustup and rustc run with `RUSTUP_AUTO_INSTALL=0`, so none installs a toolchain by itself.
  The checks write only below `target\hbs-setup\`. `apply` does only this, and only for what is not in
  place: in a repository the git settings; in the arrangement copies the hook (the bytes `ops\worktree.ps1
  -Action Hook` copies); with rustup present `rustup toolchain install 1.98.1-x86_64-pc-windows-msvc
  --component rustfmt --component clippy --no-self-update`. It sets no rustup override (until ONB-1 it set
  one for the repository root): `rust-toolchain.toml` names the toolchain with its host. It never installs
  git, rustup, Visual Studio or a Windows SDK, never changes the machine's default toolchain or the
  execution policy, never updates rustup, downloads nothing itself (rustup fetches the toolchain) and never
  runs cargo.
- **The execution policy (`ops\setup.cmd`).** It reads, with `reg.exe query` only, what Windows PowerShell
  5.1 reads for each scope: group policy of the machine and of the user
  (`Software\Policies\Microsoft\Windows\PowerShell` under `HKLM` and `HKCU`: `EnableScripts` 0 is
  Restricted, 1 with `ExecutionPolicy` is that policy), then the `ExecutionPolicy` value of
  `Software\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell` under `HKCU` (CurrentUser) and `HKLM`
  (LocalMachine); a scope that holds none is Undefined. The policy a running PowerShell has from `-ExecutionPolicy` or its environment is its own
  and is not read. Lines: `execution policy` (the four values); `.ps1 entry points` (a script at a
  PowerShell prompt: the first scope in that order that holds a policy, else the Windows default,
  Restricted; without group policy a PowerShell started with `-ExecutionPolicy Bypass` runs them); `gate`
  (`powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1`: only group policy comes first);
  `cmd path` (always runs). Bypass, Unrestricted and RemoteSigned let the repository's scripts run (they
  are local files; for RemoteSigned the line adds that a script with the mark of the web, as from a
  downloaded ZIP, is refused until unblocked); AllSigned (the scripts are not signed), Restricted and
  Default refuse them; any other value is shown as read and not judged. When group policy refuses the
  gate, its line says so and ends `On this PC build, test and run go by the cmd path; run the gate on
  another PC` (J112 E). The self-tests run a copy of the script whose one `reg.exe` line names a stand-in
  that answers each case's values, so no registry is written, and compare the real reading with
  `Get-ExecutionPolicy -Scope`.
- **`gate.cmd` and `hbs-gate.exe`.** The gate is built before each run, in the tree that holds
  `gate.cmd`, under that tree's build rules (in the multi-worktree arrangement it takes a build slot); a
  run with nothing changed only checks that the build is current. The policy and the scanners are
  those of that tree; `-Tree` says which working tree to check, as for `gate.ps1`. Run it with the
  current folder inside the tree (`ops\env.cmd` refuses otherwise); a relative `-Scope` or `-Tree` is
  taken from that folder. Quote an argument that holds a space, parentheses or a character cmd.exe
  treats specially. Since E-1 `hbs-gate.exe` runs `inputs`, `toolchain`, `paths` and `format` and
  starts git, cargo, rustc and, for a changed `.ps1` under `tools\` or `ops\`, PowerShell by argv
  (section "Gate stages", "Where each stage runs"; layer `tool`, section "Layer policy"). On a PC
  whose group policy refuses PowerShell scripts that last case fails the `format` stage with its
  reason; every other run there starts no PowerShell. A wrong toolchain is refused by `ops\env.cmd`
  before the build: `ops\env.cmd` puts the cargo bin folder first on PATH, where rustup takes the
  tree's pinned toolchain, so the `toolchain` stage of `hbs-gate.exe` judges what `env.cmd` let
  through.
- **Bytes.** `.cmd` files are ASCII with CRLF line ends: cmd.exe finds labels wrongly in a batch file whose
  lines end in LF alone. Git changes no line ends here (`* -text`), so they are stored as CRLF. The format
  stage fails on a lone LF, a lone CR or a byte above 127 in any `.cmd` file.
- **Running them.** `AGENTS.md` section 4 and `quality-rules.md` WU-2 still forbid running `.cmd` and `.bat`
  files, for the product and for agents. The exception is these repository files: people run them, and the
  self-tests and their checks run them with `cmd.exe`.

## App folder (`ops\build-app.ps1`, `ops\build-app.cmd`)

There is no installer. These two scripts (one per shell, the same steps) build the product executables
in release and lay out the app folder `target\app\` of the tree they lie in, the way the programs find
one another (`docs\architecture\runtime.md` sections 6.2 and 6.3). Then a person starts
`target\app\hbstudio.exe`. People run them; the self-tests run them only in a fixture, with stand-ins.
They take no argument (a release build) or the one argument `dev`, in lower case (a dev build: cargo's
dev profile and `target\debug\` in place of `target\release\` below, for quick checks; IMP-013,
package ONB-2).

1. In the tree's root folder (whatever the current folder is), the checks of `ops\env.ps1` or
   `ops\env.cmd`. A failed check stops the script before anything is built.
2. `tools\cargo.ps1` or `tools\cargo.cmd` `build --release --locked` (dev: `build --locked`), with
   `-p <package>` and `--bin <bin>` for each executable, each debugger driver and each pack program: the rules of section
   "Build tokens" for the tree (in the multi-worktree arrangement one slot, four jobs, the 30 GB disk
   check; anywhere else, a source bundle without `.git` among them, cargo as given). No `-j`,
   `+toolchain` or `CARGO_TARGET_DIR` of their own.
3. Each executable, each debugger driver and each pack program must be in `target\release\` (dev:
   `target\debug\`), and each copied folder, each notice, the folder `third-party\`, the `pack.toml` of
   each debugger pack template, the `pack.toml` of each product pack with a program and the manual
   `docs\manual\README.md` in the tree.
4. Only then `target\app\` is removed (that folder only: a junction or symbolic link in it is removed as
   a link and not followed, by `Remove-Tree` in the `.ps1` and `rd /s` in the `.cmd`;
   `[IO.Directory]::Delete` with recursion fails on a junction inside the folder) and laid out anew:

| In `target\app\` | From | Where the code finds it |
|---|---|---|
| `hbstudio.exe` | bin `hbstudio` of package `hbstudio` | the app |
| `hbs.exe` | bin `hbs` of `hbs_cli` | beside the app: `hbs_files::engine_path` |
| `hbs-sim.exe` | bin `hbs-sim` of `hbs_simhost` | beside `hbs.exe`: `Install::sim_host` (`hbs_cli` `src/install.rs`) |
| `hbs-driver-std.exe` | bin `hbs-driver-std` of `hbs_driver_std` | beside `hbs.exe`: `Install::driver_std` |
| `hbs_knowledge_mcp.exe` | bin of `hbs_knowledge_mcp` | beside `hbs.exe`: `AppInputs::conversation_places` (`hbstudio` `src/inputs.rs`) |
| `hbs_control_mcp.exe` | bin of `hbs_control_mcp` | the same |
| `packs\` | a copy of the tree's `packs\`, and in the folder of each product pack with a program the program at the path its `pack.toml` lists: `calc\bin\hbs-cmd-calc.exe` (bin of `hbs_cmd_calc`) | `hbs_files::PRODUCT_PACKS` beside the app and beside `hbs.exe`; `hbs-driver-std.exe` reads `packs\<id>` for the ids of `hbs_files::PRODUCT_PACK_TABLE`; the engine checks the pack `calc` by its other files (`hbs_files::PRODUCT_PROGRAM_PACKS`) and starts its program from the pack's folder |
| `templates\` | a copy of the tree's `templates\`, and in the folder of each debugger pack template the debugger driver its `pack.toml` lists and runs: `rsp_debugger\hbs-driver-gdb.exe` (bin of `hbs_driver_gdb`), `t32_debugger\hbs-driver-t32.exe` (bin of `hbs_driver_t32`) | `Install::templates` forms that path; no product code reads it, the manual names it as the place of the driver template packs; a debugger driver runs only as a file of the pack in whose folder it runs |
| `manual\` | a copy of the tree's folder that the policy entry `appFolder.manual` names, `docs\manual\`: the manual `README.md` and the pictures it shows (`images\`) | `hbstudio` `MANUAL_IN_APP_FOLDER` and `manual_in` (`src/assembly_flow.rs`): **Help → Manual** opens `manual\README.md` in the folder of the engine as a tab; without that file the item is `쓸 수 없음(앱 폴더에 설명서 없음)` (no other place is tried) |
| `DEV-BUILD.txt` | a dev build only: three ASCII lines with CRLF, the first `dev build: this app folder was laid out from the dev profile of cargo, target\debug\` | no program reads it; it says which build the folder holds and that it is not for distribution |
| `notices\` | the files the policy entry `appFolder.notices` names, each copied to its path in the tree, and a copy of the tree's `third-party\` (`appFolder.notices.thirdParty`) | no program reads it; it is for the people who get the folder (`docs\architecture\dependencies.md` section 5: the notices go with the installation) |

- What `notices\` holds today (`tools\policy\layers.json`, `appFolder.notices`):

  | In `target\app\notices\` | What it is | What it covers |
  |---|---|---|
  | `LICENSE-MIT`, `LICENSE-APACHE` | the repository's licenses (ADR 0048) | the repository's code, documents and packs |
  | `crates\hbs_ui\NOTICE.md` | the kit's sources and notices | the third-party material of `hbs_ui`: the One colors, the Lucide icons, the GPUI adaptations, the fonts with their bytes and SHA-256 |
  | `crates\hbs_ui\assets\LICENSE-ONE-MIT` | MIT notice of One Dark and One Light | the color values in `hbs_ui` `src/theme.rs` |
  | `crates\hbs_ui\assets\LICENSE-GPUI-APACHE` | Apache-2.0 of GPUI | the GPUI API adaptations in `hbs_ui` |
  | `crates\hbs_ui\assets\fonts\OFL-IBM.txt` | SIL Open Font License 1.1, IBM | `IBMPlexSansKR-Regular.ttf`, `IBMPlexSansKR-SemiBold.ttf` (`hbs_ui` `src/fonts.rs`) |
  | `crates\hbs_ui\assets\fonts\OFL-D2Coding.txt` | SIL Open Font License 1.1, NAVER | `D2Coding.ttf` (`src/fonts.rs`) |
  | `crates\hbs_ui\assets\lucide\LICENSE` | ISC, with the MIT notice of Feather | every `assets\lucide\*.svg` (`src/icons.rs`) |
  | `crates\hbs_shell\NOTICE.md`, `crates\hbs_shell\LICENSE-GPUI-APACHE` | the shell's source attribution and Apache-2.0 of GPUI | the GPUI API adaptations in `hbs_shell` |
  | `third-party\README.md`, `third-party\texts\*.txt` | the list of the external packages the executables link, with version, source, license expression and license files, and each license text once (section "Third-party licenses") | the crates the executables link from crates.io and the Zed repository (`gpui`, `serde`, `windows` and their dependencies) |

  Each file keeps its path, so the links of a `NOTICE.md` name its license files there too, and
  those of `third-party\README.md` its texts. The license texts are files of the repository or of
  the package sources byte for byte; nothing is written anew.
- Not laid out: `hbs-sim-faults.exe`, `hbs-adapter-rig.exe` and `hbs-peer.exe` (tests only). The debugger
  drivers `hbs-driver-gdb.exe` and `hbs-driver-t32.exe` start only as a file listed by the debugger pack
  in whose folder they run (`hbs_files::executable_pack::Files::native_driver`), so a copy beside
  `hbs.exe` would never run: each goes into the folder of the template that lists it, which is then a
  whole debugger pack a person copies into a project's pack place, completes for the target and allows
  (the manual, "Debugger packs"). The lists are `$debuggerDrivers` of the `.ps1` (`Package`, `Bin`,
  `Template`) and `_hbs_debuggers` of the `.cmd` (`<package>:<bin>:<template>`). They are no product
  packs: the pack digest covers the driver's bytes, which differ from build to build, so the product
  pack table cannot hold them, and the driver of a product-place pack the table does not verify is not
  started; the target layout differs from target to target.
- The programs of product packs (`hbs_files::PRODUCT_PROGRAM_PACKS`, each `bin/<bin>.exe` of its pack;
  today `calc\bin\hbs-cmd-calc.exe`, the program of the calc commands) go into their packs' folders: a
  pack starts only the programs it lists, from its own folder. The build makes their bytes, so the
  product check reads the pack's other files (its declarations) and not the program; the pack digest,
  which the registry and the record name, holds the program's bytes. The lists are `$packPrograms` of
  the `.ps1` (`Package`, `Bin`, `Pack`) and `_hbs_pack_programs` of the `.cmd`
  (`<package>:<bin>:<pack>`).
- Output: one `[build-app] target\app\<name>` line per item, then `[build-app] OK: target\app\ is laid out;
  start target\app\hbstudio.exe` and exit 0 (dev: a `DEV-BUILD.txt` line, then `[build-app] OK:
  target\app\ is laid out from a dev build (not for distribution); start target\app\hbstudio.exe`). A
  failed shell check ends with `[build-app] REFUSED: ...; nothing was built.`, a failed build, a missing
  executable, debugger driver or pack program, a missing source folder, a missing notice, a missing
  `third-party\`, a missing template `pack.toml`, a missing `pack.toml` of a pack with a program or a
  missing manual with
  `[build-app] FAILED: ...; target\app\ was not changed.` (for a notice, a template, a pack or the
  manual: `this tree has no file <path>`; for a folder: `this tree has no folder <name>\`),
  a failure while laying out with `[build-app] FAILED: ...;
  target\app\ is incomplete.` (a program still running from `target\app\` keeps it from being removed);
  all exit 1. Another argument than `dev` (`DEV`, an empty one `""`, anything after `dev`) is refused
  with `[build-app] REFUSED: ops\build-app.<ps1|cmd> takes no argument (a release build) or the one
  argument dev (a dev build).` and exit 2 before anything runs. No setting or environment variable of
  their own, and no other output folder.
- The dev build is for checks on the PC that built it. `DEV-BUILD.txt` says so in the folder; a run
  without `dev` lays the folder out anew and leaves no such file, and the portable ZIP is always made
  from a release build (section "Portable ZIP").
- **Kept in step with the code** by the gate's `layers` stage, in core and full mode (policy entry
  `appFolder`): the layout is read from the lines of product source that form each name (the anchors
  in `Get-AppLayout` of `gate.ps1`: `engine_path` and `PRODUCT_PACKS` in `hbs_files` `src/places.rs`,
  `Install::beside` in `hbs_cli` `src/install.rs`, `conversation_places` in `hbstudio`
  `src/inputs.rs`, the product pack table and the table of product packs with programs in `hbs_files`
  `src/product.rs`, the product place of the
  tests in `hbs_files` `src/fixtures/mod.rs`, the places that use them in `hbs_workspace` and
  `hbs_driver_std`). An anchor that no longer matches once fails, so a change of that code fails the
  gate until the scripts and the check follow it. Each script's lists (`$executables` and `$folders`
  of the `.ps1`, `_hbs_bins`, `_hbs_packages` and `_hbs_folders` of the `.cmd`) must hold exactly the
  layout's names, each executable with the package whose bin target (`cargo metadata`) builds it,
  each folder copied from the tree's folder of the same name; every executable name that product
  source (`crates\*\src\`) forms with `with_file_name` must be in the layout; each product pack's
  `pack.toml` must be in the tree. Each script's list of pack programs (`$packPrograms`,
  `_hbs_pack_programs`) must hold exactly the programs of `PRODUCT_PROGRAM_PACKS`, each `bin/<bin>.exe`
  of a bin target and built with that target's package; the pack's `pack.toml` must be in the tree and
  name the program, and the program must not be in the tree (the scripts put it there from the
  build). The line `[gate] App folder: ...` names the layout and the programs of product packs. The
  self-tests (`app-folder-*`, `build-app-*`, section "Self-tests") check this check on copies of
  those files, and run both scripts with stand-ins against the same layout, which they take from
  `gate.ps1` (they define its functions from their text there, so the rule is written once).
- **Notices kept in step** by the same check (`Get-AppNotices` of `gate.ps1`, policy entry
  `appFolder.notices`, section "Layer policy"): each script names the notices folder (`$noticeFolder`
  of the `.ps1`, `_hbs_notice_folder` of the `.cmd`) and lists the notices (`$notices`, paths with
  `/`; `_hbs_notices`, paths with `\`), and the list must hold exactly the files the entry names;
  each of them must be in the tree; every `crates/*/NOTICE.md` must be among them. Every
  `include_str!`/`include_bytes!` of the `.rs` files under `crates/*/src/` (not `src/fixtures/`,
  which no product build compiles; the calls `Get-CompileReads` finds) must read a file of an
  `assets` entry or of an `own` place, and every `assets` file or pattern must match such a read.
  A call whose file the scan cannot name fails too: the gate cannot tell which notice it needs.
  So a notice taken out of a script, the tree or the entry, a third-party file more that the
  product reads, and an entry that covers nothing each fail `layers` until the scripts, the entry
  and the notices follow. The line `[gate] App folder: ...` also names the notices folder, how
  many notices it holds, and how many compile-time reads are of own places and of third-party files.
  What the check cannot see: third-party code or values copied into source (the One colors, the
  GPUI adaptations) are covered only because `sources` names their notices.
- **The license texts of the linked packages kept in step**: each script names the folder it
  copies whole below the notices folder (`$thirdParty` of the `.ps1`, `_hbs_third_party` of the
  `.cmd`), which must be the folder of `appFolder.notices.thirdParty`; no notice of the entry may
  lie in that folder. What the folder holds is checked as section "Third-party licenses" says.
- **The manual kept in step** by the same check (`Test-AppManual` of `gate.ps1`, policy entry
  `appFolder.manual`, package UXR-MAN): the code names the folder of the app folder and the file
  the app opens there (`MANUAL_IN_APP_FOLDER`, read in `Get-AppLayout` with the line of `manual_in`
  that takes it from the folder of the engine); the entry's `from` names the tree's folder that both
  scripts copy whole there (`docs/manual`). Each script names the three (`$manualFrom` with `/`,
  `$manualFolder` and `$manualFile` of the `.ps1`; `_hbs_manual_from` with `\`,
  `_hbs_manual_folder` and `_hbs_manual_file` of the `.cmd`), and they must be the entry's folder
  and the code's folder and file; `<from>/<file>` must be in the tree; the folder's name must not be
  that of another entry. The manual's links are read with the parser of the `links` stage: every
  picture it shows (an image link, or a link to a `.png`, `.jpg`, `.jpeg`, `.gif`, `.svg`, `.webp`
  or `.bmp` file) must lie below `from` and be in the tree, so the copy holds it. So a manual entry
  taken out of the policy, a script that does not copy the manual, a manual or picture the tree
  lacks and a picture outside the folder each fail `layers`. The line `[gate] App folder: ...` ends
  with the manual's folder, its tree's folder, how many pictures it shows and how many of its other
  links lead out of that folder: those do not resolve in the app folder (today the links to
  documents of `docs\interfaces\` and `docs\process\`), and the check counts them without failing.
- **Not read by the gate** (`gate.ps1` reads the lists above only): the debugger drivers and
  `DEV-BUILD.txt`. The self-tests check them (`build-app-debugger-*`, `build-app-*-dev-*`): both scripts
  name the same debugger drivers, each a bin target of its package whose template's `pack.toml` lists it
  in `files` and runs it (`run = { program = "<bin>.exe" }`), and every template that runs a bin target
  of the workspace is among them; the drivers link no external package that the root packages (those
  of the executables and of the pack programs) do not, so `notices\third-party\` covers them; a dev
  build lays out the same files from `target\debug\`
  with `DEV-BUILD.txt` of the same bytes in both shells, and a release build after it holds none.

## Portable ZIP (`ops\package-app.ps1`, `ops\package-app.cmd`)

The owner's decision C (judgment J112, IMP-013): the app folder goes to other PCs as one portable ZIP;
no installer and no signature. The two scripts (one per shell, the same steps, no argument) write only
below `target\` of the tree they lie in:

1. `ops\build-app.ps1` or `ops\build-app.cmd` with no argument: a release build laid out anew in
   `target\app\`. The ZIP never holds a dev build (its `DEV-BUILD.txt` folder is replaced). When it
   fails: `[package-app] FAILED: ops\build-app.<ps1|cmd> ended with exit <n> (the lines above say why);
   nothing was packed.`
2. The version: `version` in `[workspace.package]` of the tree's `Cargo.toml` (the first line
   `version = "<value>"` of that table), which every product executable reports as its own
   (`CARGO_PKG_VERSION`; each package takes `version.workspace = true`). Git is not asked, so a tree
   without git has one too. Only `A`-`Z`, `a`-`z`, `0`-`9`, `.`, `+` and `-` are taken; otherwise, and
   without such a line, a `FAILED` line names why.
3. `target\dist\hbstudio-<version>.zip`: the files of `target\app\` at their paths with `/`, no folder
   above them (the `.ps1` writes it with .NET's `System.IO.Compression`, entry by entry; the `.cmd` with
   `%SystemRoot%\System32\tar.exe -a -c`). `target\dist\hbstudio-<version>.zip.sha256`: the SHA-256 of
   the ZIP in 64 lowercase hex digits, two spaces and the ZIP's name, ASCII, no line end (the `.cmd`
   takes the digits from `certutil.exe -hashfile`). A file of either name that is there is replaced.
4. The check: `target\dist\check\` is removed (that folder only, a link as a link) and the ZIP unpacked
   into it anew; its files must be those of `target\app\`, the same relative paths and the same bytes
   (SHA-256; the `.cmd` compares with `fc.exe /b`); then no `.exe` or `.dll` of the copy may import a
   DLL of the VC++ runtime or the UCRT (REV-CRT; the C runtime is linked statically, section "Vendored
   sources"). The names are those starting with `vcruntime`, `msvcp1`, `msvcr1`, `concrt1`,
   `vccorlib1`, `ucrtbase` or `api-ms-win-crt-`, in any case. The `.ps1` reads each file's PE import
   table and delay-load import table (`Get-PeImports`, `Test-RuntimeDll`); a file it cannot read as a
   PE image fails the check. cmd.exe has no PE reader: the `.cmd` looks for those names anywhere in the
   bytes with `%SystemRoot%\System32\findstr.exe /i /l`, which finds every such import and also such a
   name elsewhere in the bytes. A failure: `[package-app] FAILED: <paths below the copy, joined with
   ", "> of target\dist\check\ import a DLL of the VC++ runtime or the UCRT (the C runtime is not linked
   statically); target\dist\check\ holds the unpacked copy.` (the `.ps1` prints a line before it for
   each file with the DLLs it imports). Then `target\dist\check\hbs.exe help`, started by its path with
   that folder as the current one, must end with exit 0 (the `.ps1` waits 60 s at most; cmd.exe has no
   bound). The folder stays: it is the copy that was checked.

Output: a line for the ZIP (`(<n> files of target\app\)`), one for the `.sha256` (the digits), one for
the unpacked copy, one for the C runtime (`(<n> executables, none imports a DLL of the VC++ runtime or
the UCRT)`) and one for `hbs.exe help (exit 0)`, then `[package-app] OK: target\dist\<zip> holds
the app folder of a release build, version <version>; its SHA-256 is in target\dist\<zip>.sha256` and
exit 0. A failure ends with `[package-app] FAILED: ...` and exit 1 (`hbs.exe help` that does not end with
exit 0: `... did not end with exit 0 (<why>); target\dist\check\ holds the unpacked copy.`); the `.cmd`
refuses with `[package-app] REFUSED: this PC has no <program> ...` and exit 1 when a program of Windows it
needs is missing; an argument is refused with exit 2. No setting or environment variable of their own.
The self-tests (`package-app-*`) run both in the cmd.exe fixture: after a dev build, each packs the
release folder (the cargo start is a release build, no `DEV-BUILD.txt` in the ZIP), the ZIP's files and
bytes are those of `target\app\`, its entry names use `/`, the `.sha256` holds the ZIP's digest and name,
the unpacked copy holds the same files and the stand-in `hbs.exe` was started once with `help` in it;
both shells pack the same files; another version names the ZIP by it, a version with other characters
and a tree without the line are refused, a failing build packs nothing, an `hbs.exe` that ends with exit
3 fails the check and keeps the copy, an executable that imports `VCRUNTIME140.dll` (`hbs-sim.exe`)
or delay-loads `api-ms-win-crt-runtime-l1-1-0.dll` (the gdb driver in its template's folder) fails
the check before `hbs.exe` starts, the `.ps1` fails on an executable that is no PE image, and an
argument (an empty one too) is refused. Every built executable there is the C# stand-in (it imports
`mscoree.dll` only); the images that fail are made by hand (`New-PeImage`). The `runtime-imports-*`
and `runtime-dll-names` cases check `Get-PeImports` and `Test-RuntimeDll` on hand-made PE32+ and PE32
images (both tables, relative and virtual delay-load names, none) and on files that are no such image.

The gate does not look at the executables' imports: no stage builds the release folder. It holds the
flag instead (the vendor stage compares `.cargo\config.toml` with the text that sets it), and
`ops\package-app.*` checks the bytes that go to other PCs.

## Vendored sources (`tools\vendor.ps1`, `vendor\`, `.cargo\config.toml`)

The owner asked (2026-12-01) that the repository carry the third-party sources, so that a PC that
cannot reach GitHub or crates.io builds from a clone (J98, ADR 0055). The toolchain and MSVC stay
outside (`docs\process\setup.md` 12).

- **What cargo reads.** `.cargo\config.toml` replaces crates.io and every git source of
  `Cargo.lock` with the directory source `vendor\` and sets `[net] offline = true`. Every cargo
  command (`tools\cargo.ps1`, `tools\cargo.cmd`, the gate, `ops\build-app.*`, the scripts here)
  takes the external packages from `vendor\`; a package missing there is cargo's error, never a
  download. `Cargo.lock` keeps the packages' own sources, and `cargo metadata` and `cargo tree`
  still name them (crates.io, the git URLs).
- **The C runtime (REV-CRT).** The same file links the C runtime statically for an MSVC target:
  `[target.'cfg(target_env = "msvc")'] rustflags = ["-C", "target-feature=+crt-static"]`. Every
  executable carries the parts of the VC++ runtime and the UCRT it uses and imports none of their
  DLLs (`VCRUNTIME140.dll`, `api-ms-win-crt-*.dll`), so the app folder and the portable ZIP run on a
  PC without the VC++ Redistributable. C code that the `cc` crate builds follows the flag (`/MT`).
  The text is `Format-VendorConfig`'s, so the vendor stage holds the flag; a `RUSTFLAGS` or
  `CARGO_ENCODED_RUSTFLAGS` in the environment replaces it for cargo, and the check of
  `ops\package-app.*` then fails (section "Portable ZIP").
- **What `vendor\` holds.** One folder `<name>-<version>` for each package of `Cargo.lock` that
  has a source, `.gitignore`, nothing else (when this was written: 636 packages, 598 from crates.io
  and 38 from six git repositories).
  - A package that a build of the workspace compiles for `x86_64-pc-windows-msvc` keeps every file
    `cargo vendor` copies, with its bytes (309 packages). That build is what
    `cargo tree --workspace --locked --offline --target x86_64-pc-windows-msvc -e normal,build,dev --all-features --prefix none --format {p}`
    names (`Get-VendorTreeCommand`); what the gate's `clippy` and `tests` stages and
    `ops\build-app.*` build is a part of it. `cargo vendor` writes a git package's `Cargo.toml` in
    the normalized form `cargo package` writes (the original inherits from its own workspace) and
    leaves out what `cargo package` leaves out. A file that is a symbolic link in a git source
    (mode 120000; cargo's checkout on Windows holds the link's text) holds the bytes of the file it
    names in the same commit: the Zed crates' `LICENSE-APACHE` are such links.
  - Any other package (for other operating systems, or behind features no build turns on; 327)
    keeps only its `Cargo.toml` and an empty file at the source path of each of its targets (1249
    such stand-ins). Cargo needs both: it resolves the whole `Cargo.lock`, reads every manifest,
    and finds the targets of a manifest published without target paths by the files there. So it
    reads the same package with the same targets, and none of its code is in the tree: the MPL-2.0
    packages of the lock (`cbindgen`, `dwrote`, `option-ext`) and those that offer GPL or LGPL
    among other licenses (`r-efi`, `self_cell`) are among them.
  - Each folder's `.cargo-checksum.json` is one line without spaces,
    `{"files":{...},"links":{...},"package":...}`: the SHA-256 of each other file of the folder in
    ordinal order of the paths; for the files that were links of git, the repository path of the
    file each names (`links`, only when there are any; cargo reads no such entry and passes over
    it; the third-party list says so in their rows); the package's checksum of `Cargo.lock` for a
    crates.io package, `null` for a git one. Cargo compares `package` with `Cargo.lock` and, when
    it builds a package, each file with its SHA-256.
  - `vendor\.gitignore` holds `!*`: no ignore rule of the repository applies below `vendor\` (the
    root `.gitignore` ignores every folder named `target`, and `cc` holds `src\target\`). A package
    that held its own `.gitignore` or `.gitattributes` would give git rules for the files beside
    it, so the script refuses one (none does today) and the gate fails on one.
- **Writing it** (`tools\vendor.ps1`, no argument). Run where cargo keeps the sources of the lock
  (its registry cache and git checkouts, as on the development PC). It runs the checks of
  `ops\env.ps1` in the tree's root, then:
  1. `cargo vendor --locked --offline --versioned-dirs` into `target\vendor-work\cargo\` (made
     anew). `cargo vendor` leaves the `[source]` entries of the configuration aside, so it reads
     cargo's cache, never `vendor\`; it says where it took each package from.
  2. `cargo metadata` and the `cargo tree` above with that folder in the place of `vendor\`
     (`--config`): each package's targets, and what the build compiles.
  3. Composes each folder as above; for a link of git it reads the commit in cargo's checkout and
     checks the bytes against the blob id git records. A problem stops it before anything changes.
  4. Makes `vendor\` hold exactly that (`Write-ThirdParty` of `tools\third-party.ps1`: writes each
     file whose bytes differ, removes every other file, refuses a link or a name in another letter
     case) and writes `.cargo\config.toml` (`Format-VendorConfig`).
  5. Checks the result as the gate's `vendor` stage does.

  Output: the counts and `[vendor] OK: N file(s) written, M removed below vendor\, ...` with exit 0;
  `[vendor] REFUSED: ...` (the shell check) or `[vendor] FAILED: ...` with the problems above it
  and exit 1; an argument is refused with exit 2. Two runs on the same inputs give the same bytes;
  the second writes nothing. It takes about a minute and a half here.
- **Changing a dependency.** Cargo resolves against `vendor\`, where a new package is not. The
  package that changes `Cargo.lock` takes the `[net]` and `[source...]` entries out of
  `.cargo\config.toml` while it changes the manifests and the lock and lets cargo fetch the new
  packages (the one step that uses the network), then runs `tools\vendor.ps1` (offline, from
  cargo's cache; it writes the configuration back), `tools\third-party.ps1` and the gate, and
  names `vendor/**`, `.cargo/config.toml` and `third-party/**` in its scope.
- **The gate** (`vendor` stage, every mode, after `links`). First without cargo
  (`Test-VendorFiles`): `Cargo.lock` against the folders, each `.cargo-checksum.json` in the one
  form and with the lock's package checksum, each file with the SHA-256 listed and none more or
  less, `vendor\.gitignore`, no link below `vendor\`, every file one git lists, and
  `.cargo\config.toml` the text the script writes. Then `cargo metadata --offline` (the metadata
  the later stages use) and the `cargo tree` above, reading `vendor\` (`Test-VendorShape`): cargo
  reads each package from its folder; a package the build does not compile holds only its manifest
  and empty stand-ins at its targets' source paths. Sentences, for example:
  `vendor/x-1.0.0/src/lib.rs does not have the bytes its .cargo-checksum.json lists (SHA-256 ..., listed ...)`,
  `vendor/x-1.0.0/ is missing: Cargo.lock names x 1.0.0 (crates.io); run tools\vendor.ps1`,
  `vendor/y-1.0.0/src/lib.rs is not empty: y 1.0.0 is not compiled by the build of the workspace for x86_64-pc-windows-msvc, ...`.
  The line `[gate] Vendored sources: ...` gives the packages by source, how many keep their
  sources, how many their manifest, the stand-ins, the files and the megabytes.
- **What the check cannot see.** Whether a file's bytes are those of the package's archive on
  crates.io or of the git commit: `Cargo.lock` holds the SHA-256 of the archive, and the tree holds
  the files, not the archive. One changed byte fails (the SHA-256 listed); a file changed together
  with its line in `.cargo-checksum.json` does not. `tools\vendor.ps1`, run where cargo keeps the
  sources, writes every file anew from them, and git shows what differs.
- **The rest of the gate.** `format`, `links`, the file checks of `layers`, `scans` and the
  compiled-sources check read every file of the tree but those below `vendor\` (no workspace crate
  may compile one). Core mode notes a change below `vendor\` as workspace-wide, like one of
  `Cargo.lock`. Scope: `vendor/` is protected as one folder (section "Scope file").

## Third-party licenses (`tools\third-party.ps1`, `third-party\`)

`docs\architecture\dependencies.md` section 5 says the notices go with the installation, the
licenses of the dependencies among them. The folder `third-party\` of the tree holds those, and
both app folder scripts copy it whole to `target\app\notices\third-party\`.

- **What it lists.** The external packages that a build of the roots compiles for
  `x86_64-pc-windows-msvc`: their normal dependencies, with the features that build turns on, at
  the versions of `Cargo.lock`. The roots are the packages whose bin targets make the app
  folder's executables and the programs of its product packs, read from the layout
  (`Get-ThirdPartyRoots` on `Get-AppLayout`: `hbs_cli`, `hbs_cmd_calc`, `hbs_control_mcp`,
  `hbs_driver_std`, `hbs_knowledge_mcp`, `hbs_simhost`, `hbstudio`). Workspace
  members are left out. Procedural macros and the packages they use are in: they are normal
  dependencies, though they run in the compiler. The list is what
  `cargo tree --locked --offline --target x86_64-pc-windows-msvc -e normal --prefix none --format {p} -p <root> ...`
  prints (`Get-ThirdPartyCommand`), each line matched to the package of `cargo metadata` of that
  name, version and source (`Read-LinkedPackages`). It is not the resolve of `cargo metadata`:
  that one also turns on the features dev-dependencies ask for (gpui's `test-support`, for
  example) and so names packages no product build compiles (382 against 263 when this was
  written).
- **`README.md`.** What the folder is, then one table row per package in ordinal order of name,
  version and source: the name, the version, the source (`crates.io`, or the git URL and its
  commit), the license expression of its manifest as written (`(none in the manifest)` when it
  has none) and its license files, each a link to its text.
- **`texts\<hex>.txt`.** Each text once, named by the first 16 hexadecimal digits of its SHA-256
  (two different texts with the same name are a problem), always with the extension `.txt`: an
  upstream `LICENSE.md` would otherwise be a Markdown file of the tree, whose links the `links`
  stage checks and nobody here can fix.
- **The license files of a package.** In the copy of its source that cargo reads, its folder
  below `vendor\` (the folder of its manifest; section "Vendored sources"): the files directly in
  that folder whose names start with `LICENSE`, `LICENCE`, `COPYING`, `COPYRIGHT`, `NOTICE` or
  `UNLICENSE` (any letter case), and the manifest's `license-file` (`Get-LicenseFiles`). A folder
  of such a name is a problem (its files are not read). The text is the file's bytes. A symbolic
  link of git in a git source (mode 120000; cargo checks it out on Windows as a file holding the
  path it names) holds there the bytes of the file it names in the same commit, and the folder's
  `.cargo-checksum.json` records that file's repository path (`tools\vendor.ps1` checks both
  against git when it writes the folder): the Zed crates' `LICENSE-APACHE` is a link to the Zed
  repository's root `LICENSE-APACHE`, and their rows say so.
- **No license file.** A package whose source holds none (some crates on crates.io ship none)
  carries the license files of another linked package as the policy declares:
  `appFolder.notices.thirdParty.borrowed`, entries
  `{ "packages": [...], "from": "<package>", "texts": [{ "file": "LICENSE-MIT", "license": "MIT" }] }`.
  Each `license` must be an identifier of both the borrower's and the lender's license expression
  (the words between spaces, parentheses and `/`, without `OR`, `AND` and `WITH <exception>`).
  Every linked package without a license file must be in an entry and none with one; the lender
  must be linked in one version, and each `file` must be one of its license files. The row says
  `none in the package source; borrowed:` and names the lender. Today 14 packages borrow from
  `serde`: its `LICENSE-MIT` names no copyright holder, so it credits no one wrongly, and its
  `LICENSE-APACHE` is the Apache-2.0 terms.
- **The gate** (`layers`, every mode, with the policy entry `appFolder.notices.thirdParty`) runs
  the `cargo tree` above (no build slot), derives what the script would write (`Get-ThirdParty`)
  and compares the tree's folder with it (`Test-ThirdParty`). It fails, naming the package with
  its version and source, when `Cargo.lock` links a package the list lacks, when the list names
  one the executables do not link, when the versions differ (`third-party/README.md lists x 1.0.0
  (crates.io); Cargo.lock has x 1.0.1 for the product executables`), when a license expression
  differs, when a row does not name a text of its package or names another, when a text is not in
  the tree or is not the bytes of the source, when a file is more, and on each problem of the
  rules above; when none of these names a difference and `README.md` still differs, it says so.
  It is not checked while the app layout has problems (the roots would be wrong). The line
  `[gate] Third-party licenses: ...` gives the roots, the packages by source, the texts and the
  borrowers.
- **Writing it** (`tools\third-party.ps1`; people run it, and the contract package that changes a
  dependency runs it with its `Cargo.lock` change, after `tools\vendor.ps1`, then the gate). It runs the checks of
  `ops\env.ps1` in the tree's root, then `cargo metadata --format-version 1 --all-features
  --locked --offline` and the `cargo tree` above, reads the app layout, derives the folder with
  the gate's own functions (it defines them from their text in `gate.ps1`) and makes
  `third-party\` hold exactly that (`Write-ThirdParty`): it writes each file whose bytes differ
  and removes every other file and the folders left empty; a link in the folder is refused before
  anything changes, and so is a name there that differs only in letter case from one it writes
  (`README.MD`, `Texts\`, `Third-Party\`): Windows opens the two names as one file, so the file
  would be taken for the one it writes and then removed as a file more
  (`[third-party] FAILED: writing third-party\ failed: third-party/README.MD differs only in letter
  case from third-party/README.md, a name it writes ...`). A problem stops it before it writes.
  Output: `[third-party] OK: N file(s) written, M removed; ...` and exit 0;
  `[third-party] REFUSED: ...` (the shell check) or `[third-party] FAILED: ...` with the problems
  above it and exit 1; an argument is refused with exit 2. Two runs on the same inputs give the
  same bytes; the second writes nothing.
- **Network.** None, for the script and for the gate. Cargo reads every package source from
  `vendor\` and runs offline (`.cargo\config.toml`, section "Vendored sources"), and each of their
  cargo commands also says `--offline`: `tools\third-party.ps1` reaches none, with its
  `cargo metadata` and `cargo tree` above; the gate's check runs the same `cargo tree --offline`,
  on the metadata of the `vendor` stage, whose
  `cargo metadata --format-version 1 --all-features --locked --offline` runs with `--offline`. A
  source missing from `vendor\` fails the gate's `vendor` stage and is never fetched.
  `tools\test-gate.ps1` checks that the commands named here are the ones the two scripts run.

## Worktrees and hook

Layout (fixed by the lead): `D:\hbstudio` is the integration tree (main only). Package worktrees live in
`D:\hbstudio-wt\`: `n<digits>` for crates without gpui (lane N, throwaway), `g<digits>` for gpui crates
(lane G, kept warm, at most two); they commit only on `pkg/<id>`. `D:\hbstudio-wt\coord` commits only on
`coord` (it is never built and has no toolchain override). The seven pre-pivot worktrees (`dev-a`..`dev-d`,
`review`, `review-2`, `review-3`) were removed at the end of stage 3 (2026-11-23); the worktrees now are
`coord`, `g1` and `g2`, and lane-N worktrees are made when a package needs one. A worktree never sits inside the integration tree: cargo merges
`.cargo` configuration from parent folders.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Add    -Lane n1 -Package S1-1 -Base <40-hex>
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Switch -Lane g1 -Package S2-1 -Base <40-hex>
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Remove -Lane n1
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Hook
# add -DryRun to any of them to print the steps without changing anything
```

- **Add** checks the lane name, package id, base commit, that `pkg/<id>` does not exist, the G-lane limit
  and the 30 GB free-space threshold; runs `git worktree add -b pkg/<id> <path> <base>`; sets the
  toolchain override; checks `rustc -vV` inside the new worktree.
- **Toolchain.** `rust-toolchain.toml` names the whole toolchain, `1.98.1-x86_64-pc-windows-msvc`, so
  rustup takes the MSVC host in every folder of the tree whatever the machine's default host is (rustup
  1.29.3 answers `rustup show active-toolchain` with `1.98.1-x86_64-pc-windows-msvc (overridden by
  '<folder>\rust-toolchain.toml')` there; with the version alone it took the default host, GNU on the
  development PC; `docs\process\setup.md` section 4). A clone or a bundle needs no override. In this
  arrangement **Add** still pins each lane with `rustup override set <channel of rust-toolchain.toml
  beside the script> --path <worktree>` (stored by absolute path in the rustup home, so it is redone for
  every new or moved worktree), because a lane may start at a base commit whose file named only the
  version; a channel that is not `<version>-x86_64-pc-windows-msvc` is refused before anything runs.
  `ops\env.ps1` and `ops\env.cmd` refuse to start rustc outside the tree, when `rustup toolchain list`
  (asked in the cargo bin folder) lacks the pinned toolchain, or when `rustup show active-toolchain`
  (asked with `RUSTUP_AUTO_INSTALL=0`) names another toolchain for the folder. rustup 1.29.3 answers a
  toolchain file whose channel names the host of a toolchain that is not installed with `error: target
  tuple in channel name '<name>'` and installs nothing, so a new PC installs it first (`ops\setup.cmd
  apply`, which runs the install in the cargo bin folder).
- **Switch** reuses a clean warm worktree: `git switch -c pkg/<id> <base>`, keeping `target\`.
- **Remove** requires a clean worktree, unsets the override, then `git worktree remove`; the branch stays.
- **Hook** copies `ops\hooks\pre-commit` into the shared hooks folder (`<git common dir>\hooks`) unless
  the installed copy is identical. Re-run it whenever the hook changes. From cmd.exe, `ops\setup.cmd apply`
  installs the same bytes (it compares bytes; `-Action Hook` compares the text).

Hook rules (`ops\hooks\pre-commit`). The hook first tells whether the repository is the multi-worktree
arrangement: the common git folder is a folder named `.git`, the folder holding it (the main working
tree) is named `hbstudio`, and a folder `hbstudio-wt` lies beside that one, names compared without
letter case. When it is not (a clone in a folder of another name, one named `hbstudio` with no
`hbstudio-wt` beside it, a repository whose git folder lies elsewhere), the hook prints nothing and
allows every commit, on any branch. In the arrangement: the integration tree commits only on `main`;
`coord` commits only on `coord`; `n<digits>` and `g<digits>` commit only on `pkg/<something>`; those
three must sit in the `hbstudio-wt` folder beside the integration tree (`<folder holding
hbstudio>\hbstudio-wt`, compared without letter case); the pre-pivot worktree names (`dev-a`..`dev-d`,
`review`, `review-<n>`; those worktrees were removed at the end of stage 3) and any other name are
refused; a detached HEAD is refused everywhere in it.

## Artifact policy (root `Cargo.toml`)

```toml
[profile.dev]
debug = "line-tables-only"
incremental = false

[profile.dev.package."*"]
debug = false
opt-level = 1
```

- Design chapter 12 measured a gpui worktree's `target` growing to 75-155 GB in three days. Most of it is
  debug info and incremental caches.
- Workspace crates keep line tables: panic locations and backtraces still name files and lines.
  Dependencies (gpui and its tree) carry no debug info.
- Incremental compilation is off for every build, not only gate builds: ad-hoc and gate builds then have
  the same fingerprints and share one set of artifacts (otherwise each switch rebuilds the workspace
  crates), and the incremental caches never accumulate. The gate and `cargo.ps1` also set
  `CARGO_INCREMENTAL=0`.
- Dependencies are built at opt-level 1 (package GATE-TEST): the drawing and layout of the gpui tests run
  in them. Workspace crates keep opt-level 0, and debug assertions and overflow checks stay on everywhere.
  Measured in one worktree with `-j 4`: the `hbstudio` tests took 47.2 and 44.7 s instead of 124.0 and
  144.3 s; rebuilding the dependencies alone took 252.1 s instead of 128.8 s.
- The `test` profile inherits from `dev`, including the package override.
- A change of these lines rebuilds what it covers once in every worktree (fingerprints changed): the
  opt-level of the dependencies rebuilds the dependencies and everything above them.
- The non-test pass of the clippy stage keeps its results in `target\clippy-non-test\` (section "Gate
  stages"): check metadata only, measured at 0.8 to 0.9 GB for the whole workspace in one worktree.
- Not done here: "clean at every stage merge" is the lead's step (`.\tools\cargo.ps1 clean` in the
  worktree, no slot needed).

## Adding a crate

The contract package that introduces a crate does all of this together. Its scope file lists the root
`Cargo.toml`, `Cargo.lock`, `tools/policy/layers.json` and the new crate's manifest and `clippy.toml` as
exact `protected` entries; only one such package runs at a time, and the lead accepts and merges it
(`docs\process\lead.md` section 4):

1. Make sure the crate has an entry in `policy\layers.json` → `crates` with the right layer and `deps`
   (every planned crate is already there; a new name needs a new entry and, for pure crates, a tier in
   `pureOrder`). For a view, also add it to `sets.views`.
2. Add the member to the root `Cargo.toml` and update `Cargo.lock`.
3. If the crate may spawn processes (only `@spawn`), add `crates\<name>\clippy.toml` = the root
   `clippy.toml` without the spawn-ban block. If the crate is pure, add `crates\<name>\clippy.toml` =
   a copy of `tools\policy\clippy-pure.toml`.
4. If its integration tests need executables (bins or examples) from other packages, add them to
   `testBins.map`.
5. Keep one integration test target per crate (`tests\<name>.rs` with modules), or list the crate under
   `integrationTests.exempt` with a reason.
6. Run the full gate.

## Self-tests (`test-gate.ps1`)

Recreates `target\gate-selftest\` and holds one real build slot while it runs. Fixtures are small cargo
workspaces (crates named after policy crates, no external dependencies, no gpui), each its own git
repository, so a fixture gate uses the fixture's policy and its own slot folder.

- **Fixture policy.** A fixture gets copies of the code under test (`gate.ps1`, `cargo.ps1`, `lib\`,
  the sources of `crates\hbs_gate`)
  and of `deny.toml`, `rustfmt.toml` and `.gitattributes`; its `.cargo\config.toml` is the text
  `tools\vendor.ps1` writes for a lock without git sources, written out by hand (the fixtures' locks
  name no external package, or crates.io ones from a hand-made `vendor\`). Its policy is hand-made by
  `test-gate.ps1` and never copied from the repository: `policy\layers.json` (the fixture crates and
  the API rule entries the cases use), `policy\names.json` (fixture terms), `policy\wire-fields.txt`,
  `policy\wire-keys.txt`, `policy\clippy-pure.toml` and the `clippy.toml` files that must match it.
  The scanner cases take their rules from the same hand-made layer policy. So whether the
  self-tests pass does not depend on the names the repository's lists hold, which the contract
  packages and the lead change as planned work; the repository's lists are checked by the gate
  itself on every run.
- **Other lists.** The list cases (paths, layers, API rules, clippy configuration files, scans and the
  stage-end marker; each fails before the `dependencies` stage) run a second time, on a template
  made from a stand-in source whose `policy\` lists differ from the repository's: names added to
  both wire lists, the `except` lines of `wire-keys.txt` taken out, and another `names.json` and
  `layers.json`. They must pass the same; their names end in `.other-lists`.

- **cmd.exe entries.** They run in `cmd.exe /d` with a PATH that holds no folder with `powershell.exe` or
  `pwsh.exe` and, first, a folder whose `powershell.exe` and `pwsh.exe` are stand-ins that record any start
  (none may happen); the `.cmd` files and the helper's source must not name either program (a `.cmd` file
  may name PowerShell in rem lines and quoted strings: `ops\setup.cmd` reports its execution policy). The
  fixture repository lies in a folder with a space and parentheses; it is named `hbstudio` with a folder
  `hbstudio-wt` beside it, so it is the multi-worktree arrangement, and a bundle without `.git` and a clone
  outside the arrangement are copies of it. reg.exe is a stand-in for the policy cases. cargo, rustup and
  rustc are stand-ins (a small
  C# program that records its arguments, environment and folder and answers from a reply file) in a
  fixture profile (`USERPROFILE`) wherever a case must not touch the real toolchain; the real ones run only
  for read-only rustup commands, `rustc -vV`, the linker probe and builds of the fixture workspace. rustup's
  overrides and toolchains are never set: `ops\setup.cmd apply` reaches only the stand-in there, and the
  git settings and the hook it changes are the fixture's. `ops\build-app.ps1` and `ops\package-app.ps1`
  run in their own `powershell.exe -File` with the same PATH and fixture profile; both app folder
  scripts find stand-in files for every bin target in the fixture's `target\release\` and
  `target\debug\`, so nothing is compiled. The portable ZIP cases put the stand-in program in place of
  `target\release\hbs.exe` (and once a program that ends with exit 3), so that the check's `hbs.exe help`
  starts a program of the fixture; the fixture's `Cargo.toml` names the version `7.8.9`. `gate.cmd`
  runs in a second tree of the arrangement below the same folder, with copies of `gate.cmd`,
  `ops\env.cmd`, `cargo.cmd`, the helper's source, `rustfmt.toml` and `crates\hbs_gate` in a workspace
  of that crate alone (hand-made `Cargo.toml` and `Cargo.lock`), where the real toolchain checks pass
  and the real cargo builds `hbs-gate.exe` on the fixture's slots: core and full mode run their stages
  there (a `[gate] START` line each, `rustc -vV`, `cargo fmt`) and end with the INCOMPLETE line of the
  seven stages from `links` on and exit 2, an argument error and a scope file with errors with
  `[gate] FAIL [inputs]` (the details above it) and exit 1, a changed `.ps1` under `tools\` with
  `[gate] FAIL [format]` and exit 1 both where PowerShell refuses the script (a stand-in that answers
  as on an AllSigned PC, found before the trap; it records the argv `-NoProfile -File
  <tree>\crates\hbs_gate\catch-clauses.ps1 tools/x.ps1`, no `-ExecutionPolicy`, and the tree as its folder) and
  where the real PowerShell counts its clauses, a refusal of `ops\env.cmd` and a source that does
  not compile with `[gate.cmd] REFUSED` and exit 3, and then no `[gate]` line (the `hbs-gate.exe` of
  the earlier build does not start; the source is put back afterwards). The gate cases of the four
  stages of `hbs-gate.exe` (inputs, scope file errors, an upper-case base, a `-Tree` below the top
  level, paths, format, the catch clauses) run their faulty fixture trees through this `gate.cmd`
  too (`-Tree`), and each must end with the same exit code 1, FAIL line and details as through
  `gate.ps1` (`<case>-through-gate-cmd`; a case whose details `gate.ps1` prints with `?` for a banned
  term compares the FAIL line only). The GNU host case runs this `hbs-gate.exe` from cmd.exe with the
  GNU toolchain first on PATH (through `gate.cmd`, `ops\env.cmd` puts the pinned toolchain first);
  those runs start no PowerShell but the catch clause case's, whose PATH finds the real one first.
  `gate.ps1` as the entry (`gate-ps1-*`): with `CARGO_TARGET_DIR` set and without cargo on PATH it
  ends with `[gate.ps1] REFUSED`, exit 3, the advice to run `.\ops\env.ps1`, and no `[gate]` line; a
  handoff file of its own name that is there before the run is deleted first (the run passes and
  leaves no handoff file); and a faulty copy of `hbs-gate.exe` (exit 0 with the file, exit 4
  without it, a file without its `end` record, a file without the stage records) ends in
  `FAIL [format]` without a later stage. A member in the policy's set `tool` must carry the
  clippy copy without the spawn-ban block (`clippy-config-tool-set`), and passes with it.
  In the gate fixtures `gate.ps1` builds the copied `crates\hbs_gate` (sources and
  `catch-clauses.ps1` copied, `Cargo.toml` with its own `[workspace]` table and `Cargo.lock` by hand,
  so the fixture's workspace and policy stay those of the fixture crates). `hbs-gate.exe`'s own
  cases are its unit tests (`cargo test -p hbs_gate`).

Git commands that commit or add worktrees run only inside those fixture repositories:
`GIT_CEILING_DIRECTORIES` keeps git from reaching the enclosing repository and every call first checks
the fixture's top level. `ops\worktree.ps1` is tested in `-DryRun` only (read-only git on the real
repository, and a copy in a fixture repository for its channel check); its real add and remove are the
lead's first use.

Covered: scope parse errors (no base, two bases, unknown keyword, bad globs, protected globs and
non-protected entries, unknown base), argument errors, GNU host refusal, paths (outside scope,
committed change, protected path without entry, glob over a protected path, a banned term in a file
name printed as `?`, two committed paths that differ only in letter case), layers (dependency
direction including `hbs_script -> hbs_catalog`, crate missing from the policy, reach rule, pure
external build and dev dependencies, a path package in the tree beside the crates and one beside
the tree), forbidden APIs through the gate (alias of `std::fs`, module import of `std::time`,
`Command` outside `hbs_rpc` directly and through a module alias, `std::net` outside
`hbs_transport`, an extern block), the six pure-crate bypass forms of the S0-4 review through the
gate, a `#[path]` to a file outside the repository (core and full stage-end), compiled sources
(data from outside the repository through a computed `include_str!` path in an unresolved reader,
a data file and a module file hidden by `.gitignore`), no folder exception (a CR byte in a source
file, a stray `clippy.toml`, a banned term and a wire field name under `legacy/` fail in `format`,
`layers` and `scans` with the same failure lines as under another folder), compile-time reads (with fixture crates `hbs_ui` and `hbs_shell` on a
base of their own: a change of `docs/spec/ux.md` alone selects the crates that read it, `hbs_ui` in
`src` and `tests`, `hbs_shell` in `tests`, `hbs_link` through `include_bytes!` in other letter case,
and runs their tests, while crates that read other files or nothing are not selected and a comment
or a string naming the file does not count; `std::include_str!`, a raw string, a `./` segment with a
trailing comma and a call in another macro's arguments resolve; a crate's own file makes it an
owner, not a reader, and another crate's file makes a reader; the five unresolved forms are printed
with file and line, their crates are selected for a change of a file other than a `.rs` file, not for
a change of `.rs` files only, and the compiled-sources check leaves them out; a renamed
`include_str!` and a macro of another crate fail the compiled-sources check; the counts on the
selection and compiled-sources lines), clippy configuration files (spawn copy and pure copy missing or
different, a stray file, a pure template without a spawn entry, an empty spawn-ban block), spawning
through a function re-exported from `hbs_rpc` (caught by clippy), in-source `allow` of the spawn ban
and of the unwrap family outside tests (refused, E0453; also through `cfg_attr`), the pure clippy
lists catching the clock, a thread, `println!` and a file read with the scan rule removed from the
fixture policy, a `clippy.toml` path that does not resolve (warning fails the stage), names (an
identifier, a name stored hex-encoded and written in another letter case, a citation form written
as a regex in a code comment), wire fields inside and outside
`hbs_wire`, wire keys (`except hbs_rpc` and `id`, `type`, `value` added to the fixture's
`wire-keys.txt`, counted on the scans line: the bare literals, a
quoted word without a colon and every literal inside `hbs_wire` and inside the excepted `hbs_rpc`
pass; a raw-string key, an escaped key and a key in a macro in another crate fail; a
`wire-fields.txt` name in `hbs_rpc` fails; a list entry with white space or quotes, an `except` of
no workspace crate or of two, and an `except` line in `wire-fields.txt` fail), fixture paths
(a product path, an alias, a `#[cfg(test)]` module under `src` with a glob import and a `crate::`
path fail with file and line; `tests\`, `src\fixtures\` calling the crate above, the module
declarations and a field, argument and variable named `fixtures` pass, and the same crates pass the
whole core gate with clippy and tests), the `fixtures` feature (default features reaching it directly,
through another feature and through a dependency, and a normal dependency asking for it fail; routes
through another crate's feature: a normal dependency asking for it, default features naming it
directly and through `x?/name`, an optional dependency asking for `fixtures` that the default
features switch on, and a bin requiring `fixtures`, each reported once; a dependency named by
another key (`txt`) printed with the package's name (`hbs_text/extras`) and, when optional, with
its key (`dep:txt`); a dev-dependency and an
optional dependency switched on only by the crate's own `fixtures` feature pass), the build with
default features in full mode (an executable that builds only with the `fixtures` feature, a bin
that cargo skips for its `required-features`, and, with the `layers` check taken out of the
fixture's gate, a dependency that turns another crate's `fixtures` on fail in `tests` and are never
reported as built, and the line before that build says nothing about `fixtures`; a passing run
builds a bin over crates that have fixture modules), ordinal path
comparison (a banned term in `tools/policy/na<U+00AD>mes.json`, a wire field under
`crates/hbs_wi<U+00AD>re/` and in `upper.RS` are caught; `notes.r<U+00AD>s` is not read as Rust),
private paths, findings never printing terms, text
files (UTF-16 LE written like `>`,
UTF-16 BE and UTF-8 with byte order marks read and scanned; a broken UTF-16 file, bytes that are not
UTF-8, UTF-16 without a byte order mark and without a NUL byte, and text over 8 MB failing by name;
UTF-16 without a byte order mark or NUL byte that is valid UTF-8 by chance read as text and passed;
binary files not read: a font and an image header and
UTF-16 without a byte order mark holding the same text, NUL bytes among ASCII text and at the end,
an odd length, a NUL byte only after 8000 bytes that are not UTF-8, and a NUL byte at the end of a
file over 8 MB), a term of two Hangul words split by two spaces, a tab and a line break and the
citation form split by a line break,
a banned term in a file name (printed as `?`), CRLF and rustfmt failures, a forbidden
license (from a vendored registry source), the stage-stub marker with and without `-StageEnd`, the
subset marker (at stage end another crate's and one in a `.rs` file of no crate fail with file,
line and crate, the stage-end crate's is not reported; with an empty `stageEndCrates` the marker in
that crate fails too; without `-StageEnd` one outside passes, and the same tree without it passes
a full stage-end run), the `names.json` entries of the subset
marker and the proof pack (a marker that is not one identifier, a stage-end crate that is no
workspace crate, a place with a leading slash, no terms; both entries missing), the proof pack
(its id, type, unit and command in product source, in a file under
`src/` that is not Rust, in `packs/std/` and `fixtures/s2/packs/std/`, in `src/Fixtures/`, in a
`#[cfg(any(test, ..))]` module and a `#[cfg(test)]` function fail with file and line, each hit
once, a term inside a longer one not again; an inline `#[cfg(test)]` module, a file declared
`#[cfg(test)]` and a file below it, `src/fixtures/`, `tests/`, `docs/`, the pack's own folder and
words that only contain a term pass, counted on the line; the core passing run holds names in
test code), a table of test-code cases (`TestModules`: whole files by `name.rs` below a root and
below a non-mod-rs file, below inline modules, by `name/mod.rs`, by `#[path]` from the file's
folder in a non-mod-rs file, below a test file, from a bin root, in other letter case, through
`cfg(all(test, windows))`; not a file also declared without the attribute, a name both forms
find, `cfg(any(..))`, `cfg(not(test))`, an undeclared file or a decoy beside the `#[path]`
target; inline ranges with `pub(crate)` and a second attribute, not a function, a plain module,
a module in a `macro_rules!` body or the text after the brace; the range bounds), one
passing run per mode (the core one with an `allow(clippy::unwrap_used)` test module and the
fixture's pure clippy lists resolving without warnings; the full one with the build with default
features), the list cases again from a source with other lists (and a check that those lists
differ from the repository's); a table of
fixture-path scanner cases (every counted form above, and the forms not counted); wire-key scanner
cases (line by line); a table of scanner cases (aliases, groups, globs, `extern crate`,
macro metavariables and arguments, qualified paths, comments, strings, raw strings, chars and
lifetimes, the review forms B1-B6, S1-S6 and K1-K4, the ffi, device and knowledge rules, `std` and
`core` used as names against module paths in macro calls, the name finding naming only its word,
`alloc` as a name not refused, negatives)
and of module-source cases; build tokens (two
slots, third waits and times out, release, stale owner by start time and by exited process, holder in
another process, killed holder frees its slot, a holder killed without its process tree ends its
stand-in build before its slot is free, the job set to end its processes only while a slot is held,
the holder staying in the job after its last slot and the next slot setting it again, a
slot file released while another process reads it (delete pending: busy, never an error, the same in
each of 40 looks in a row, past the 32 calls after which PowerShell runs the compiled form of the slot
read), slot files
without an owner record, disk threshold, the 30 GB and two-slot constants, `-j`
handling, no slot for `fmt` and `metadata`, the wrapper's refusal and its stderr, on a fixture laid out
as the multi-worktree arrangement so that they do not depend on where the repository lies); the hook (in the arrangement each worktree kind and
branch, detached HEAD, wrong folder, an `hbstudio-wt` folder that is not beside the integration tree
for `n`, `g` and `coord`, frozen and unknown names, and the arrangement told without letter case;
outside it every commit allowed, with no output: a clone named `hbstudio` with no `hbstudio-wt` beside
it on a feature branch, detached and in a worktree anywhere, a clone of another name, a lane-named
worktree in an `hbstudio-wt` folder beside a main tree not named `hbstudio`, and a repository named
`hbstudio` whose git folder lies elsewhere); the worktree script refusing a `rust-toolchain.toml`
channel without the host before anything runs (a fixture copy), and its dry run naming the channel as
the override; the toolchain file (the repository's names the pinned toolchain with its host and
rustfmt and clippy; the real rustup, asked read-only, takes it from a copy of the file alone in a folder
below this worktree's override, and rustc there says host msvc) and `.cargo\config.toml` without build
jobs, nor in what `Format-VendorConfig` writes; this repository's own `tools\cargo.ps1` telling the
arrangement as the self-tests tell it from git's common folder (on the development PC: the arrangement); the shell entries `ops\env.cmd` and `ops\env.ps1`, the
same cases for both (the OK line by the toolchain file, rustup asked for its toolchain list in the cargo
bin folder and once about the folder, with `RUSTUP_AUTO_INSTALL=0`, the cargo bin folder first once after two calls, the git variables kept; each
stop with its one reason and exit 1: no cargo.exe, no rustup.exe, `CARGO_TARGET_DIR`,
`RUSTUP_TOOLCHAIN`, a folder outside the tree whose path starts with the tree's (neither rustup nor rustc
started), the pinned toolchain not installed (rustup not asked about the folder, rustc not started),
rustup naming another toolchain and rustup failing (rustc not started), a wrong host, a
failing `rustc -vV`; for `env.cmd` the session as it was after a stop; the real toolchain); the
cmd.exe entries: the rule that a `.cmd` file names no PowerShell program (powershell.exe, pwsh, the
word outside rem lines and quoted strings; checked on cases), `tools\cargo.cmd` (spaces, Hangul, an embedded quote and the
arguments after `--` reach cargo unchanged with `-j 4` after the subcommand and `CARGO_BUILD_JOBS=4`,
`CARGO_INCREMENTAL=0`; cargo's exit code; `-v build` takes a slot; `fmt`, `metadata` and `clean` without a
slot and unchanged; the refusals of `-j 2`, `-j2`, `--jobs=3`, `+nightly`, no arguments, `CARGO_TARGET_DIR`
and `RUSTUP_TOOLCHAIN` without starting cargo; the helper built again after its source changes, and a
source that does not compile refused; no slot file left after a normal or a failed build; the real cargo
running a fixture program with those arguments, its tests, and `cargo clean` removing `target\`), the
helper's rules (its values and its plan equal `lib\tokens.ps1`'s for every listed subcommand and for flag,
`-j` and refusal cases; the number of jobs in `crates\hbs_gate\src\format.rs` too; its command-line quoting) and its slots in process (two slots, a third waiting and
timing out with the holder named, release, stale by start time and by an exited process, a slot file
released while read, owner records that are none, the disk threshold, each side reading the other's owner
record), sharing (a `.ps1` holder and a `cmd.exe` holder take the two slots; a third `.ps1` holder times out
naming both, a third `cmd.exe` build waits naming both and does not start until a slot frees; the helper
killed without its process tree ends its stand-in build before its slot is free; no slot left; `cargo.ps1`
giving cargo `-j 4`, `CARGO_BUILD_JOBS=4` and `CARGO_INCREMENTAL=0`, and releasing its slot when cargo fails), `ops\setup.cmd` (a wrong argument, and an empty one (`""`) alone
and after `apply`, refused with exit 2 before rustup or rustc runs, nothing changed; check only: one line per item in
order with what to do, nothing changed in the fixture, the hook or rustup, also with the real toolchain and
on this repository, where the exit code follows the lines, the active toolchain with the real toolchain
named by the fixture's `rust-toolchain.toml`; apply: the three missing git settings, the hook and the
toolchain install reach the fixture and the stand-in, and no override; apply again with the toolchain in
place: nothing is set, every rustup and rustc start has `RUSTUP_AUTO_INSTALL=0`, the linker probe uses
the pinned toolchain; rustup naming another toolchain for the root: the line with its answer and what
to undo, and no override touched; the hook bytes equal those `ops\worktree.ps1 -Action Hook` installs;
the execution policy: `reg.exe` named once and only queried, then on a copy whose `reg.exe` line names a
stand-in, ten sets of values with their four lines (nothing set, group policy AllSigned of the machine
and of the user before CurrentUser, `EnableScripts` 0, `EnableScripts` 1 without a value, LocalMachine
AllSigned for a prompt but not the gate, CurrentUser before LocalMachine, group policy Unrestricted
before CurrentUser, an unknown value shown and not judged, group policy RemoteSigned with the web mark
note), and the real registry read equal to `Get-ExecutionPolicy -Scope` for the four scopes), the trees
outside the arrangement, made from that fixture: a source bundle without `.git` and a clone named
`hbstudio` with no `hbstudio-wt` beside it (`ops\setup.cmd` in the bundle, check and apply: one line for
git and none for its settings or the hook, the active toolchain by the bundle's file, no git command,
nothing changed outside `target\`; in the clone the git settings checked and set and the hook not needed
nor installed; `tools\cargo.cmd` and `tools\cargo.ps1` in both: the one line that says why it is not the
arrangement, cargo with the arguments as given, another `-j` among them, no `CARGO_BUILD_JOBS` or
`CARGO_INCREMENTAL`, no slot folder, no helper, cargo's exit code, and the four refusals; in the bundle
the real toolchain through both env scripts, the real cargo testing and running the fixture program
through both cargo scripts, and both app folder scripts laying out the folder with `build --release
--locked` and no `-j 4`), the slot folder of a repository whose path is not ASCII named alike by both sides under
the OEM code page, the app folder scripts (the layout read from the code: every anchor once, no
executable name formed with `with_file_name` outside it; then for each shell, started from a folder
below the root over a left-over `target\app\` with a file, a folder and a junction to a folder outside:
exactly the names the code finds, each executable the bytes of its `target\release\` file, `packs\` and
`templates\` file for file the repository's with each debugger driver in its template's folder and
each program of a product pack in its pack's folder (the bytes of its built file), each product pack's
`pack.toml`, `manual\` file for file the repository's `docs\manual\` with the manual and each picture
it shows, `notices\` holding exactly
the notices of the repository's policy entry at their paths with the repository's bytes and
`notices\third-party\` file for file the repository's `third-party\`, one cargo start
`build -j 4 --release --locked` with the `-p` and `--bin` of each executable, debugger driver and pack program, the
OK line and exit 0, the junction removed and the folder outside kept; cmd.exe keeps the caller's
folder; both shells lay out the same files; with `dev`, the same from `target\debug\` with one cargo
start `build -j 4 --locked`, `DEV-BUILD.txt` of the expected bytes and the dev OK line, both shells the
same files, and a release build after it the release files without `DEV-BUILD.txt`; a failing build,
a missing executable, a missing debugger driver of a dev build, a template `pack.toml` the tree lacks,
a missing pack program of a dev build, the `pack.toml` of its pack the tree lacks, a notice the tree
lacks, a missing `third-party\`, a manual the tree lacks and a refused shell check
leave `target\app\` as it was with their last lines and exit 1, the refusal without a cargo start; an
argument, an empty one (`""`), `DEV`, `dev dev` and `dev ""` refused with exit 2 before any start, in
both shells; the debugger drivers named alike by both scripts and listed and run by their templates'
`pack.toml`, every template that runs a workspace bin among them, a template that does not run its
driver and a driver no script puts into its template reported, the drivers linking no external package
the roots do not; the programs of product packs read from the code, each script listing them and their
packages among the roots), the portable ZIP scripts (section "Portable ZIP"), the app
folder check of the gate (the repository passes; on copies of the files it reads, with the
repository's notices entry, a renamed executable in the code, a changed
source line, a new executable name formed with `with_file_name`, a `.ps1` lacking an executable, a
`.cmd` naming another package and one lacking a folder, a product pack not in the tree, a `.ps1`
lacking a pack program, a `.cmd` building it with another package into another pack, a program in the
code that no bin target builds and one that is not `bin/<bin>.exe`, the `pack.toml` of the program's
pack not in the tree and one that does not name it, the program in the tree, a notice taken
out of the `.ps1`, out of the `.cmd`, out of the tree, and an assets entry taken out of the policy entry
(its font is then read without a notice, and both scripts lay out a notice the entry no longer names),
a font more that product source reads, a read whose file the scan cannot name, an assets entry that
matches no read, a crate's `NOTICE.md` that is no notice, a `.cmd` with another notices folder, no
notices entry and a malformed one, a `.ps1` copying another third-party folder, a `.cmd` naming
none, no `thirdParty` entry and a notice inside the third-party folder fail with their sentences; an
icon more in the Lucide folder is covered by its entry and passes; through the gate, a fixture policy
with `appFolder` fails `layers` in core mode when the files and the notice are not there and says
that the third-party folder is not checked, an entry that does not name both scripts fails, and one
without `notices` fails), the third-party list (on what `cargo metadata` and `cargo tree` report for
this repository, offline: the repository's `third-party\` is what the script writes and every
package has a text; gpui's `LICENSE-APACHE`, a symbolic link in git, is read as the Zed root's file,
the bytes of `crates/hbs_ui/assets/LICENSE-GPUI-APACHE`; on copies of the folder, a row taken out, a
version and a license changed in a row, a text link taken out of a row, a text deleted, a text with
one byte more and a file more fail with their sentences; with the cargo tree lines changed, a
package less, a package more and another version of a package (its metadata copied with another
version) fail; with the policy entry changed, a package without a license file left out of
`borrowed`, a package with license files put in, a license neither manifest names and a lender
that is not linked fail; a missing and a malformed entry fail; `Write-ThirdParty` over a folder
with a stale file and folder writes what the check accepts, the repository's bytes, removes the two,
writes nothing the second time, and refuses untouched a junction in the folder and a name in another
letter case, naming both names: a file (`README.MD`), a folder below the folder (`Texts\`) and the
folder itself (`THIRD-PARTY\`); `tools\third-party.ps1` refuses an argument with exit 2; the commands
of the `Network` paragraph above are the ones the scripts run: the two cargo calls of
`tools\third-party.ps1` with `--offline`, the one `cargo metadata` of the gate with it, the
repository's `.cargo\config.toml` offline, and every cargo call of `tools\vendor.ps1` with
`--offline`), the
third-party list whole on a fixture tree (a gate case whose app folder layout has no problem and
whose members link no external
package: `tools\third-party.ps1` over a stale text writes `README.md` alone, naming the roots
`hbs_cli, hbstudio`, with its OK line; the core gate passes with its `[gate] App folder:` and
`[gate] Third-party licenses:` lines; a text more in the folder fails `layers` with its
`third-party:` sentence; the script stops before it writes, the folder unchanged, on a `borrowed`
entry that names packages not linked, on a layout problem, and on `README.MD` in place of `README.md`,
with exit 1 and the line that names both; with a path package outside the
workspace that builds `hbs.exe` and that only a member without an executable uses, the script
writes nothing, where a list of every member's graph or a layout of every package would fail),
the vendored sources (on hand-made texts: `Cargo.lock` and the sources read, `.cargo\config.toml`
and `.cargo-checksum.json` as the script writes them and every other form of the latter refused;
on a hand-made tree as the script leaves it: the check passes, and one changed byte, a package
missing, a folder more, a file more at the top of `vendor\`, a file not listed, a listed file
missing, another package checksum, another form, a link record of a crates.io package, a
`.gitattributes`, a file git does not list, no `vendor\.gitignore`, no or another
`.cargo\config.toml` and a junction each fail with their sentences; with what cargo metadata and
cargo tree report, a package the build does not compile with code, with a file more, without a
stand-in, and a package read from elsewhere fail; the script's composition on a hand-made
`cargo vendor` output keeps every file of a built package and only the manifest and empty
stand-ins of the other, the check accepts what `Write-ThirdParty` writes of it and a second
writing changes nothing; on a hand-made git repository a link of git gives the bytes of the file it
names and its path, and a link to no file is named; the repository's `vendor\` passes the check;
the script refuses an argument; through the gate on a fixture workspace with a crates.io package
built and one for unix only, the core gate passes with its `[gate] Vendored sources:` line, and one
changed byte, a package taken out, code in the unix-only package and another `.cargo\config.toml`
fail `vendor`, and a scope with `path **` but not `path vendor/**` fails `paths`),
the Markdown links (heading anchors against a table: punctuation,
symbols, code spans, links, emphasis, a number that is no decimal digit, Hangul; repeated, closed,
setext and fenced headings; the forms read and not read, with their lines; a tree whose links of
every kind pass, with the counts; a tree with each kind of broken link failing by file and line;
core mode checking the changed file and the links to changed paths only, full mode every link;
through the gate a broken anchor failing `links` in core mode, two broken links in full mode, and
the fixed tree passing), the `invoke-path` rule (a crate's `src` fails, its `tests\` folder and an
excepted crate do not; an unknown `testsFolder` value fails), two integration test targets in one
crate failing `layers`, the core build of the bins and examples of the `testBins.map` packages (a
test that needs another package's example passes when only its own crate is selected), the
executables the tests run (a test that runs another package's bin passes only with the one of these
sources and all features: in full mode after the default-feature build, from nothing and over an older
one; in core mode over an older one and from an empty `target`; a gate with the build taken out fails before any
test, in full mode over the default-feature one, in core mode over an older one that works and with
none; an example with `test = true` is built apart; no all-features build of the workspace's bins apart
from the tests), the results that the two clippy passes keep (a crate that did not change is checked in
neither pass, a changed one in both; a crate whose source did not change fails when a stricter
`clippy.toml` is put beside it), the
run-time reads of `runReads.map` (a change of a declared file alone selects its reader and runs
its test; an entry for a crate whose source does not write the path, for a file the tree does not
hold and for a crate that is no workspace crate each fail `layers`),
and the format stage on `.cmd` files (lone LF, lone CR, LF in one line, a Hangul byte,
`.CMD`, a `.cmd` under `tools/policy/`, a `.ps1` with CRLF; well-formed files pass), and the
PowerShell catch clause rule of the format stage (a table of hand-written scripts for
`Find-CrowdedTry`, each with exactly its problems: three clauses refused with file, line and count;
two clauses, one clause sorting with `-is` and two clauses naming four types accepted; tries nested
in a try block and in a catch block with two clauses each accepted, inner tries with four and three
clauses inside an outer one with one clause refused each at its own line in the order of the text,
an outer try with three clauses around an inner one with two refused alone; three clauses in a
script block in a function in a function refused; the words of such a try in comments, strings, a
here-string and arguments accepted; one and two parse errors failing with the first one's line and
the number of the others; the lines of `catch-clauses.ps1` run as `hbs-gate.exe` runs it, and no
last line for a script it cannot read; this repository's scripts under
`tools\` and `ops\` free of such tries; through the gate a fixture whose tools and ops scripts hold
three refused tries and a script that does not parse fails `format` with exactly those four lines,
and names neither its accepted script, nor a script with three clauses under a crate, nor the copies
of the gate's own scripts, which core mode does not count since they did not change). The paths the
rule covers and does not are unit tests of `hbs-gate.exe`.

## Policy decisions to confirm

Where the design is silent the stricter reading was chosen. Each is one edit in `policy\layers.json`
(or the named file) to relax.

1. Same-tier pure dependencies are forbidden (for example `hbs_engine -> hbs_record`,
   `hbs_engine -> hbs_sim`, `hbs_bench -> hbs_catalog`, `hbs_debug -> hbs_engine`). Likely needed ones
   can be granted per crate with `extraDeps`.
2. Dependency rules apply to every kind, including dev-dependencies (for example a view may not
   dev-depend on `hbs_shell`, a pure crate may not dev-depend on a same-tier crate).
3. Pure crates may have external dev-dependencies only from `pureDevExternal` = `proptest` (needed by the
   migrated property tests); the design says "no external crates" without separating dev-dependencies.
4. Pure crates may not use `std::path` (its methods touch the file system), `std::os`, `std::backtrace`,
   `std::arch`/`core::arch` (time-stamp counter), the stdio handles, the print macros or `dbg!` (it
   writes to stderr, so it is refused in pure tests too); tests, examples and benches of pure crates
   are scanned too (a timing benchmark of a pure crate would need its own crate or an exception).
   `env!`/`option_env!` (compile time), `include_str!`/`include_bytes!` (compile-time data) and
   `HashMap` (its default hasher is seeded from the OS) are not forbidden.
5. In pure crates, importing a std module that contains a forbidden item (`use std::io;`,
   `use std::time;`) is refused; items must be imported directly. The words `std` and `core` are
   reserved for paths to allowed items: no variable, field (`self.core`) or macro argument may use
   them, and a macro may not be invoked through a metavariable. Without this, a macro can assemble a
   path to `std::fs` from parts the scan cannot connect. `alloc` is not reserved: no forbidden path
   starts with it, so a variable, field or macro argument named `alloc` passes.
6. Only `hbs_rpc` and `hbs_testkit` may spawn processes; test code of other crates is not exempt and goes
   through `hbs_testkit`, whose supervisor must take a program and arguments rather than a `Command`.
7. `hbs_transport` is reachable only from `hbs_driver_*`; `hbs_adapter` may not depend on it (the design
   names only driver executables). If the adapter runtime should own transports, add it to the rule and
   to `hbs_adapter.deps`. The other half of rule 3 ("device communication lives only in
   `hbs_transport`") is the `device` API rule: network, serial, HID and DLL loading (`std::net`,
   `windows::Win32::{Devices, Networking, System::LibraryLoader}` and their function names) are
   refused in every crate but `hbs_transport`, `hbs_testkit` (TS-6 loopback peers) and pure crates
   (covered by `pure`). So a test of another crate that wants a TCP peer uses `hbs_testkit`. Not
   covered: opening a COM port by name through `std::fs` (`\\.\COM3`), which only the review and the
   planned private-value check (FX-5) can see; `CreateFileW` on a device path likewise.
8. Model crates may not depend on each other, on `hbs_rpc`, `hbs_link`, `hbs_adapter`, `hbs_transport`,
   `hbs_knowledge_mcp`, `hbs_engine` or `hbs_sim`. Allowed: pure data crates, `hbs_wire`, and per crate
   `hbs_files` (workspace, assist), `hbs_engine_client` (station, runs), `hbs_run_store` (runs),
   `hbs_agent` (assist), `hbs_control_mcp` (assist: the app's end of the AI operation channel, design
   rule 8).
9. Views may not depend on `hbs_engine` or `hbs_sim` (the design allows "pure crates"; rule 4 says the
   engine is reached through `hbs_engine_client`), nor on `hbs_shell`.
10. `hbs_shell` depends only on `hbs_ui`; `hbstudio` depends only on pure data, model and UI crates, not on
    IO crates.
11. `hbs_rpc` depends on no `hbs_` crate. IO crates other than `hbs_link` may not depend on `hbs_engine`
    or `hbs_sim`; `hbs_wire` and `hbs_files` depend only on pure data crates.
12. `hbs_cli` may not depend on `hbs_adapter`, `hbs_transport`, `hbs_engine_client`, `hbs_agent` or
    `hbs_knowledge_mcp`; `hbs_simhost` may not depend on `hbs_engine` or any driver; the driver crates
    get pure data crates, `hbs_wire`, `hbs_files`, `hbs_adapter` and `hbs_transport` only (not `hbs_rpc`
    directly, not `hbs_engine` or `hbs_sim`).
13. `hbs_sim` and `hbs_simhost` may not reach any driver crate, not only `hbs_driver_std`. Rule 6 also
    names "the technical-file parser"; its crate is not decided, so that part is not encoded yet.
14. `hbs_testkit` depends on no `hbs_` crate (rule 5: its peer answers without the codec, so at least not
    `hbs_wire`). Every product crate may dev-depend on it, pure crates included.
15. `hbs_knowledge_mcp` rule 7 is enforced as: no `std::process`, no launching API of `hbs_rpc`
    (`LaunchSpec`, `run`, `connect`; the names follow today's `hbs_rpc` and must follow its rework),
    no `std::net`, no listed file-write APIs (best effort: a write through a type the scan cannot see,
    for example a `File` obtained elsewhere and written with `std::io::Write`, is not caught; there is
    no clippy list for this crate), plus the general spawn, ffi and device rules. Reading environment
    variables is not forbidden there. `hbs_control_mcp` rule 8 is enforced as: the crate row's
    dependencies (`hbs_rpc`, `hbs_wire`, and `hbs_record` for tests), the `reach` rule above, and the
    api rule `control-mcp` (no `std::process`, no launching API of `hbs_rpc`, no `std::net`), plus the
    general spawn, ffi and device rules. Not encoded: that the server and the app's end only carry
    messages and judge nothing (the review sees it). `hbs_cmd_calc` rule 9 is enforced as: the crate
    row's dependencies (`hbs_text`, `hbs_schema`, `hbs_rpc`, `hbs_wire`, `hbs_adapter` for the stdio
    loop and its end at EOF), the `reach` rule above, the api rule `regex-only-in-calc` for every other
    crate, plus the general spawn, ffi and device rules. Not encoded: that the program computes from its
    arguments only and sends no host callbacks (the host refuses them, `hbs_wire.md` bundle D, P2-C).
16. The name scan matches the old identifiers as substrings (so a new identifier that merely starts with one would be
    flagged) and the old CSV column name as a whole word. The bare words for "stand-in", "mock" and "job"
    from the stage-0 list are not scanned: they have current meanings (the Windows job object in
    `hbs_rpc`, the documentation address range, the stand-in debugger DLL of `hbs_testkit`); the exact old
    labels are scanned instead.
17. The private-path scan covers untracked non-ignored files too, not only tracked ones (packages do not
    commit; their new files would otherwise escape).
18. The stage-stub marker is searched in `.rs` files only, so documentation may name it.
19. No folder is excepted from any stage (ACC-7.1): a file under any folder meets the same rules
    as a file anywhere else in `paths`, `format`, `layers`, `scans` and the compiled-sources check.
    The one exception since J98 (ADR 0055) is `vendor/`, the external package sources: only the
    `vendor` stage and cargo-deny read it, and `paths` authorizes it by its own entry
    (section "Vendored sources").
20. One integration test target per crate is enforced. `hbs_rpc` was exempt with three targets until
    FU-TOOL gathered them into `tests\hbs_rpc.rs` (the same tests, named by their module paths);
    no crate is exempt now.
21. Incremental compilation is off for all builds in the workspace (root profile and both scripts), not
    only for gate builds.
22. Clippy runs twice so that the unwrap family can be forbidden outside tests and allowed inside
    (exact cfg(test) boundary from the compiler, no token heuristics). Cost: the non-test targets of
    the crates that changed are checked twice per gate run, in two build folders (GATE-SLIM). `-F` on the `disallowed_*` lints makes any
    in-source allow of them an error everywhere, tests included (no current code allows them).
23. Every crate's module files are `.rs` files inside its own directory (`#[path]`, `include!`), and
    `include!` is used only under its own name. A shared source file between crates is refused.
24. Only workspace members may be path dependencies (also via `[patch]`). Local experiments with a
    vendored crate need a directory source replacing crates.io, which cargo-deny then sees as a
    crates.io package.
25. The extern-block ban (`ffi`) spares `hbs_rpc`, `hbs_testkit` and `hbs_transport`. A driver that
    needs a foreign declaration gets it from `hbs_transport`.
26. A clippy warning that `-D warnings` does not turn into an error (for example a `clippy.toml` path
    that no longer resolves after a toolchain update) fails the clippy stage.
27. Text files in the scans (the lead's rule for S0-4b): a file with a byte order mark is text in that
    encoding; a file without one that holds a NUL byte is binary and is not read (UTF-16 without a
    byte order mark is not guessed as text); any other file must be valid UTF-8. A file that is not
    valid in its encoding, and text over 8 MB, fail the scans stage with the file's name instead of
    being printed and passed (for example ANSI text from `Set-Content`). There is no exemption list:
    a fixture that needs such bytes keeps them as a byte array in code, and a binary format without
    any NUL byte would fail too. None is in the tree today.
28. A slot holder killed without its process tree ends its build (the build is not kept running with
    the slot still counted as taken). The build's result has no reader once its gate or `cargo.ps1`
    is gone, and the slot is free again at once.
29. Fixture paths (S1-T1, OD-24 (b)): every module path through a segment named `fixtures` counts,
    whatever it starts with, also a module of another name than the crate's fixture module and an
    external crate's (the token scan cannot tell which crate a glob import or an alias stands for).
    Outside `tests\` and `src\fixtures\`, a local module named `fixtures` must be renamed. `examples`,
    `benches` and `build.rs` are not exempt. Inside a macro's token tree a path that ends at `fixtures`
    counts too; elsewhere it is an item of that name and passes.
30. The build without fixture code runs only in full mode, before the builds for the tests, with default
    features (not `--no-default-features`), and only for `--bins`. Every bin target of the workspace
    must be built by it, also one whose `required-features` have nothing to do with fixtures (cargo
    would skip it, and the gate cannot say it builds without fixture code). Routes from default
    features, non-optional normal and build dependencies and bins' `required-features` to a
    workspace crate's `fixtures` fail `layers` in every mode; an `x?/name` entry counts as if `x`
    were switched on (cargo turns it on only then); an optional dependency's declaration counts only
    when a feature on the route switches the dependency on. An external crate's feature named
    `fixtures` is not checked.
31. Wire keys: the key form is a quoted name followed by a colon inside a literal, or a literal that is
    the name followed by the token `:` (a `json!` key); a colon in prose after a quoted name
    (`"missing \"id\": ..."`) counts as a key. Overlap with `wire-fields.txt` is allowed (that list
    wins), and a list entry with white space, a quote or a backslash fails the stage.
32. Paths are compared ordinally everywhere in `gate.ps1` and `lib\RustScan.cs`; `.rs` in any letter
    case, folder prefixes only as written (a case variant of `crates/hbs_wire/` is scanned). The
    comparison of a changed path with the scope's `protected` entries stays case-sensitive; the
    clippy configuration file names and the workspace-wide file note ignore letter case.
33. Wire-key exceptions (the lead's decision in S1-T1): `wire-keys.txt` may except workspace crates
    from the key check (`except <crate>`); it excepts `hbs_rpc`. An exception covers the key form of
    `wire-keys.txt` only: `wire-fields.txt` names stay refused in every crate but `hbs_wire`, and
    `hbs_wire` needs no line. An `except` line that names no workspace crate fails the stage
    instead of excepting nothing.
34. Compile-time reads (S1-T3): what counts is data compiled into a crate from a file, the
    `include_str!` and `include_bytes!` calls; configuration that cargo and clippy read (manifests,
    `clippy.toml`) is not, and the root files stay with the workspace-wide note. The scan reads the
    source, not dep-info, for the selection: dep-info exists only for crates already built in that
    worktree and may be old, and core mode selects before it builds. Dep-info checks the scan
    instead, for every crate clippy compiles. A call that the scan cannot resolve does not fail the
    gate (today `hbs_wire` has one); its crate is selected whenever a file other than a `.rs` file
    changes, the widest rule that follows from what the gate enforces, rather than never or by a
    guessed folder. Paths are matched without letter case (the file system opens either), and a
    backslash makes a call unresolved because the tokenizer keeps no mark of a raw string. The
    scan is in `gate.ps1` on the public tokenizer of `lib\RustScan.cs`.
35. Subset marker at stage end (S2-T, plan L-7): counted, like the stage-stub marker, in every
    `.rs` file of a crate outside `stageEndCrates`, tests and comments included, and in a `.rs`
    file of no crate. The diagnostic spelling `not-supported-yet` is not checked: the plan names
    one identifier for the end check, and the spelling is a string in the tests of several
    crates. A list entry that is no workspace crate fails every run instead of allowing nothing.
36. Proof pack (S2-T, plan L-7): checked on every run, in `crates/*/src/**`, `packs/**` and
    `fixtures/s2/packs/std/**` without `crates/*/src/fixtures/**`, the search of
    `demo-pack.md` 5 with `\b` as an ASCII word boundary (stricter than grep in a UTF-8 locale,
    where a Hangul letter is a word character) and `spin_up` in any word, as the search has it.
    "Tests may name it" is read as test code in the narrow sense above: a module or a file that
    compiles only under test. A `#[cfg(test)]` function, a file under `src/` that only a test
    target reaches and an inner `#![cfg(test)]` are product code for this scan (none names the
    pack today); a non-Rust file under `src/` has no test code.
37. Markdown links (FU-TOOL): what counts as a link and as a heading anchor is what GitHub renders
    (CommonMark, github-slugger), not what a reader may have meant, so a bracketed word followed by
    a parenthesis that forms a destination (``[x](`y`)``, `[x](y (z))`) is a link that must resolve.
    Letter case counts (GitHub compares it; Windows does not). The files are the tree's tracked and
    untracked, not ignored files, as in the scans. Core mode checks what a change can break (every
    link of a changed document, the links of other documents to a changed path), not every link of
    a document that links to a changed path; the full gate checks every link. The stage runs after
    `format` and before `layers`: it needs no cargo.
38. The `invoke-path` rule (FU-TOOL) forbids the three items the documents name for the invoke path
    (hbs_cli.md 9: the body, the method, the opening of a checked call); the connection and launch
    names of that list are used by other crates for their own protocols and stay with hbs_cli's own
    test. The receiving side of the device protocol (`hbs_adapter`, the drivers, `hbs_simhost`) is
    excepted: it decodes `device.invoke` and builds no call to a device. Each crate's `tests\` folder
    is left out (`testsFolder` `skip`): `hbs_cli`'s tests decode the calls they observe and one
    sends a raw call to the adapter rig, and the documents do not say whether such test code is the
    invoke path. This is less strict than every other API rule, which reads the tests too. A
    `#[cfg(test)]` module under `src/` is read. To read the tests too is one edit (`testsFolder`
    `scan`) once those tests change or the lead decides them.
39. The app folder check (FU-TOOL) runs in `layers` in every mode whenever the policy has `appFolder`,
    not only when a file it reads changes: it reads ten files and the manual and sweeps the `.rs`
    files under `crates/*/src/`, and a rule for when to run it would have to know every route to a change (a bin
    renamed in a manifest, a new `with_file_name` anywhere). Its source lines are named in
    `gate.ps1`, not in the policy, as they were in `test-gate.ps1`.
40. Core mode builds the bins and the examples of the `testBins.map` packages (FU-TOOL): building a
    package's examples also builds its dev-dependencies, which the bins alone do not need. In full mode
    `cargo test --workspace` builds every example before any test runs. Since GATE-SLIM a listed package
    that is under test itself is left to `cargo test`, where that builds its executables.
41. The notices of the app folder (FU3-TOOL, UIX judgment J8). What a file is under is declared in
    the policy, not read from its name: `assets` names each third-party file (or a pattern for a
    folder of one origin, the Lucide icons), `own` the places whose files are the repository's own.
    A compile-time read that is in neither fails, so a third-party file cannot come in unnoticed
    outside an own place; one put into an own place (`crates/*/src/`, `templates/`, ...) is not
    told from the repository's own files. The reads are those of every crate's `src/` (not
    `src/fixtures/`), not only of the crates the executables and the pack programs link: the same
    sweep as the `with_file_name` names, and wider than what is carried today (49 of the 53
    workspace packages are linked; the two debugger drivers, `hbs_keymap` and `hbs_testkit` are
    not), never narrower.
    Test modules under `src/` are read too (the scan does not tell them apart); their files are
    own. The notices keep their tree paths below `notices\` so that two files of one name
    (`LICENSE-GPUI-APACHE` of `hbs_ui` and of `hbs_shell`) do not meet and a `NOTICE.md`'s links
    still resolve. The licenses of the crates.io and Zed dependencies are in `third-party\`
    (decision 42), which the scripts copy whole.
42. The license texts of the linked packages (FU3-LIC, judgment J77). What is linked is what
    `cargo tree -e normal` reports for the roots, with the feature resolution of their build:
    procedural macros and their dependencies are in (they are normal dependencies; their code
    runs in the compiler, not in the programs), build dependencies and dev-dependencies are not.
    The resolve of `cargo metadata` is not used for the set: it turns on what dev-dependencies ask
    for. A license file is one of the names listed in section "Third-party licenses", directly in
    the package's folder, or the manifest's `license-file`; a text in a subfolder of a package
    (`LICENSES/MIT.txt`) is not read, and a folder of a license file's name fails so that it is
    seen. `AUTHORS` files are not license files. A git source's symbolic link is followed only as
    git records it (mode 120000), never guessed from the file's content. A package without a
    license file carries texts only as the policy declares, each with a license both manifests
    name; the gate cannot tell whether a text is really of that license (the declaration says so,
    the review sees it). Texts are kept once by their bytes, so two MIT files that differ only in
    their copyright line are two texts. The list is checked in every mode, like the app folder
    (decision 39): `cargo tree` takes a few seconds and needs no build.
43. Run-time reads (package UXR-FIN2, contract tidy UXR-C3 request 4). `hbs_cli`'s language sources
    test reads the glossary when it runs, so a package that changed only the glossary did not
    select it in core mode. A declaration in the policy (`runReads`) rather than a scan: a run-time
    read is a path built at run time (`crates_folder().join("..").join(...)`), which no token scan
    can resolve as `include_str!` can. The check that a crate's source writes each declared path
    keeps a declaration from outliving its read; a read without a declaration is not found (the
    full gate still tests every crate).
