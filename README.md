**English** | [한국어](README.ko.md)

<p align="center">
  <img src="docs/assets/hbstudio-logo.svg" width="112" height="112" alt="hbstudio logo: a pulse that ends in a check mark">
</p>

<h1 align="center">hbstudio</h1>

<p align="center">
  <strong>A Windows studio for writing, checking, running and debugging bench tests for embedded boards.</strong><br>
  Tests call roles, packs bring the devices, and every device type has a simulation twin that runs on a virtual clock.
</p>

<p align="center">
  <img alt="Platform: Windows" src="https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square">
  <img alt="Rust 1.98.1" src="https://img.shields.io/badge/Rust-1.98.1-B7410E?style=flat-square">
  <img alt="UI: gpui" src="https://img.shields.io/badge/UI-gpui-5B5BD6?style=flat-square">
  <img alt="UI languages: English and Korean" src="https://img.shields.io/badge/UI-English%20%7C%20%ED%95%9C%EA%B5%AD%EC%96%B4-555555?style=flat-square">
  <img alt="Real hardware: not verified" src="https://img.shields.io/badge/real%20hardware-not%20verified-E67E22?style=flat-square">
  <a href="#license"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-0366D6?style=flat-square"></a>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#a-first-test">A first test</a> ·
  <a href="#command-line">Command line</a> ·
  <a href="#status">Status</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="#documentation">Documentation</a>
</p>

---

hbstudio runs your tests itself. There is one path from text to hardware: a plain-text test (`.hbt`) → a typed registry → a plan → the windowless engine `hbs.exe` → a driver process → the device. Nothing outside the product interprets a test, and the app, the command line and CI all go through the same engine.

> [!IMPORTANT]
> **A passing simulation is not a hardware verification.** This repository is built and checked without lab equipment. The bench path (serial and HID communication, the debugger drivers, the first armed run) passes its automated tests against loopback and in-memory peers, but it is **not verified on real hardware** yet. See [Status](#status).

<p align="center">
  <img src="docs/manual/images/welcome.png" width="49%" alt="The Welcome tab before a folder is open: the four Start actions (open the example on the simulated bench, new project, set up my bench, open a folder) and one recent folder">
  <img src="docs/manual/images/example-source.png" width="49%" alt="The sample project bench-demo open: the project panel on the left, boot.hbt in the source view, the command help for expect on the right, a simulated run paused at the breakpoint on line 25 below">
</p>
<p align="center"><sub>The Welcome tab, and a sample project (<code>bench-demo</code>, not the app's example) with <code>boot.hbt</code> in the source view and a simulated run paused at a breakpoint. Korean UI of main <code>6217106</code> in the One Dark theme and a 1400×860 window, from the <a href="docs/manual/README.md">user manual</a>.</sub></p>

## Features

- **Plain text is the source.** Tests (`.hbt`), DUT profiles, bench files and packs are line-based text that diffs in git. Cards, forms and diagrams are views of that text, and an edit changes only the bytes it touches.
- **Tests call roles, not ports.** A test names roles (`uses supply main`). A DUT profile gives one board type its roles, rails and limits; a bench file binds the real devices and the wiring. One run has exactly one DUT profile, and one test file can serve a family of boards through several profiles.
- **Devices come from packs.** Device types, drivers and commands are data in packs. The product ships the `std` pack with the types `supply`, `relay`, `debugger`, `console` and `can` and a `raw` endpoint; your own packs use the same manifest, protocol and conformance tests.
- **No hardware needed to start.** Every type declares a simulation twin, and `hbs-sim.exe` runs the twins on a virtual clock. The welcome example runs with no device and no bench file, and its results stay labelled as a simulation run.
- **The engine protects the board.** A call beyond a limit is refused, never clipped. Turning power on needs a person to arm the bench. Every way a run can end goes through the safety plan. Software is not an emergency stop, and the screens say so. While a bench is connected, <kbd>Ctrl+Shift+F12</kbd> asks it to go to its safe state, even with a dialog open or the focus in a text field.
- **Results say what they know.** Verdicts are words: `Passed`, `Failed`, `Indeterminate (…)`, `Not evaluated (…)`, `Error`, `Skipped (…)`, `Aborted`, `No verdict`. An unknown value stays unknown, and nothing missing turns into 0 or a pass. Every run leaves a record (`run.jsonl`) that exports to JUnit XML, CSV and per-line CSV.
- **A debugger for tests.** <kbd>F5</kbd> debugs and <kbd>Ctrl+F5</kbd> runs the open test on the simulation. Breakpoints that stay with the project, Step Over, Step In and Step Out, pause with a time limit, plan replay, a walk through a finished record, and the names, values and stop cause where a run stopped.
- **Editing a test.** Open a test or a declared group in the Project panel. Switch between `.hbt`, CSV, Steps and Diagram in the same tab. The source editor offers completion, quick fixes, go to declaration, find references and project search. Steps shows the selected slot’s timeline, and Diagram shows its declared timing alongside the chain. The Problems panel links diagnostics back to source.
- **Bench tools.** A wizard that sets up a bench or adds a device to one, a bench panel with the connection check and arming, a monitor with manual operation, a pack manager with conformance tests, and unattended-run permits that a person issues, lists and revokes for command-line bench runs.
- **An AI assistant you review.** Talk to Claude, Codex or Copilot over ACP. The agent works on copies and proposes changes that you accept piece by piece. It can also operate the app through the same commands, availability checks and guards a person uses, with your approval. Confirming arming and each AI-started bench run, accepting changes, installing packs and issuing permits stay with people.
- **Finding your way around.** File, Edit, View, Run, Debug, Bench and Help share commands and shortcuts with the palette. Use the status bar icons to switch panels. The studio opens in English with One Dark. File → Settings changes the language, light or dark appearance, font sizes and button depth. On the command line, use `hbs.exe --lang ko` for Korean.

## How it works

```mermaid
flowchart LR
    hbt["Tests<br/>*.hbt"]
    dut["DUT profiles<br/>*.dut.toml"]
    bench["Bench files<br/>*.bench.toml"]
    pack["Packs<br/>types · drivers · commands"]
    reg["Registry<br/>types · actions · commands · units"]
    plan["Plan<br/>test + registry + DUT profile + wiring"]
    app["hbstudio.exe<br/>editor · runs · debugger"]
    cli["hbs run · check · plan"]
    eng["Engine hbs.exe<br/>guard · verdicts · arming · safety plan"]
    sim["hbs-sim.exe<br/>twins on a virtual clock"]
    drv["Adapter processes<br/>one per connection point"]
    dev["Devices<br/>TCP · serial · HID · vendor DLL"]
    rec["Run record<br/>run.jsonl"]

    pack --> reg
    hbt & dut & bench & reg --> plan --> eng
    app -- "stdio control channel" --> eng
    cli --> eng
    eng -- "simulation run" --> sim
    eng -- "bench run" --> drv --> dev
    eng --> rec
```

- The app never touches a device. It drives the engine `hbs.exe engine` over a stdio control channel, for each simulation run and while a bench is connected. A simulation run in the app has the same exit codes and record meanings as `hbs run --simulated`.
- Device types are data, and so are their twins, so a type that a pack defines is simulated too.
- Each driver shows a verification level per capability: declared, matches its own simulation, reads verified on this device, actions and safety verified on this device. This version records only the first two, so `hbs run --require verified` is always refused at preflight.
- The app hands AI agents two MCP servers: a read-only knowledge server (`hbs_knowledge_mcp`) and the operation server (`hbs_control_mcp`), which reaches the app over the conversation's named pipe. An operation is not a new path: the app runs it as the command a person would run.
- The code is 54 Rust crates in layers: pure (no IO, clock or threads), IO, windowless executables, models (gpui without drawing), UI, a dev-only test kit, and the native gate tool. The gate checks the layer rules.

## A first test

The Welcome tab's **Open example on the simulated bench** writes a small project into a new folder `hbstudio-example` and opens it. Its files come from [`templates/welcome/`](templates/welcome). The test, as in [`templates/welcome/welcome.hbt`](templates/welcome/welcome.hbt):

```text
uses console uart

test Welcome banner
  within 1 s
    expect uart.line contains "READY"
```

| Line | Meaning |
|---|---|
| `uses console uart` | Use a device of type `console` under the role name `uart` |
| `test Welcome banner` | A test titled `Welcome banner` |
| `within 1 s` | Watch the expectation below it for 1 second |
| `expect uart.line contains "READY"` | Expect a line from `uart` that contains `READY` |

The test names only the role. The DUT profile [`board.dut.toml`](templates/welcome/board.dut.toml) says that `uart` is a `console` and names the simulation model:

```toml
schema = 1
name = "board"
sim = "board.sim.toml"

[role.uart]
type = "console"
```

The model [`board.sim.toml`](templates/welcome/board.sim.toml) has `uart` say `READY` 300 ms after the start:

```toml
schema = 1

[[rule]]
when = []
after = "300 ms"
emit = { role = "uart", line = "READY" }
```

In the app, <kbd>Ctrl+F5</kbd> runs the open test on the simulation; <kbd>F4</kbd> opens the run setup instead. From the command line, in the example folder (the forms follow the usage lines of `hbs.exe help`):

```bat
hbs.exe check welcome.hbt --dut board.dut.toml
hbs.exe run welcome.hbt --dut board.dut.toml --simulated --out D:\example\runs
```

The result lines of `hbs run` have this shape, and the exit code is 0:

```text
[Simulation run] DUT profile: board
[Simulation run] Passed: Welcome banner
Record: D:\example\runs\<start UTC>-<number>
```

A full bench example (a supply, an ignition relay, a debugger, a console and a CAN bus; a group command; two board profiles; a bench file with wiring) is [design chapter 14](docs/design/14-example.md), with its files under [`fixtures/s2/example/`](fixtures/s2/example). One test file for a family of boards is under [`fixtures/s8/multi_profile/`](fixtures/s8/multi_profile).

## Command line

`hbs.exe` is the windowless engine. Results go to standard output, diagnostics and errors to standard error.

| Command | What it does |
|---|---|
| `hbs run` | Runs tests on the simulator (`--simulated`) or on the bench (`--bench <file> --arm <permit id>`) and leaves a run record |
| `hbs check` | Static check: loads the tests with each DUT profile and builds the plan, without running or writing anything. `hbs check --bench <file>` checks one bench file without opening devices |
| `hbs plan` | Writes the plan text of one test file |
| `hbs fmt` | Formats `.hbt` files; `--check` only reports the files that would change |
| `hbs export` | Exports a saved run record as JUnit XML, CSV or per-line CSV |
| `hbs pack` | `pack test` runs a pack's conformance tests, `pack enable` enables a pack on this PC, `pack list` shows the pack places and states |
| `hbs probe`, `hbs safe` | Open the bench's real devices: `probe` shows the bytes sent, the raw answers and the identity; `safe` sends the stored safe actions and reads them back |
| `hbs permit list` | Lists this PC's unattended-run permits |
| `hbs engine` | The engine mode the app uses; not a command for people |

Exit codes of `hbs run`: **0** nothing failed, **1** a test failed or is indeterminate, **2** refused, error, aborted or stopped, **3** no test ran, **4** incomplete record or a bench channel whose end state is not confirmed. Exit code 0 does not mean every test passed: a test with no verdict line also ends 0.

> [!WARNING]
> `hbs run --bench`, `hbs probe` and `hbs safe` open the real devices of a bench file, and `run --bench` arms with a permit and may turn power on. Use them only with the instruments' own watchdogs and over-voltage and over-current protection in place.

<details>
<summary><code>hbs.exe help</code></summary>

```text
Usage: hbs [--lang en|ko] <command>
Commands: run, fmt, check, plan, export, engine, pack, probe, safe, permit, help
Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--test <id or title>]... [--tag <tag>]... [--image <name>=<path>]... [--require verified]
Usage: hbs fmt <file.hbt>... [--check]
Usage: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id or title>]... [--tag <tag>]... | --bench <file>
Usage: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id or title>]... [--tag <tag>]...
Usage: hbs export <run-folder> --format junit|csv|csv-lines
Usage: hbs engine
Usage: hbs pack test <folder> | enable <folder> [--interpreter <absolute path>] | list [<project folder>]
Usage: hbs probe --bench <file> [--redacted]
Usage: hbs safe --bench <file>
Usage: hbs permit list [--format csv]
```

</details>

`hbs.exe --lang ko help` prints the same 12 lines in Korean. The full reference, with every result line and error text in both languages, is the manual's chapter [명령줄과 종료 코드](docs/manual/README.md#명령줄과-종료-코드) (command line and exit codes).

## Status

From the acceptance checklist, [`docs/spec/requirements.md` chapter 4](docs/spec/requirements.md#4-수용-체크리스트). Its states are *confirmed by automated tests*, *owner confirmation needed*, *not verified on real hardware* and *not checked yet*. A run on the simulator proves nothing about a driver.

| Area | State | Items |
|---|---|---|
| Workspace, gate, name scan, removal of the old code | Confirmed by automated tests (ACC-0.4 confirmed by the owner) | ACC-0.1–0.5, ACC-7.1 |
| Language, files, plan, record, simulation, engine, and the first app screens (windowless tests) | Confirmed by automated tests | ACC-1.1–1.7, ACC-1.9, ACC-1.10, ACC-2.1–2.5, ACC-2.7, ACC-2.10–2.12 |
| Protocol bundles A, B, C and D frozen | Confirmed by automated tests | ACC-1.8, ACC-2.8, ACC-3.13, ACC-5.5 |
| Safety gate: faults at every action point, limits, end of the control channel and heartbeat, killed engine, stuck adapter, orphan recovery, items I1–I13 | Confirmed by automated tests, on twins and fault devices; this does not count as a hardware verification | ACC-3.1–3.7, ACC-3.16–3.30 |
| Real `hbs.exe` and `hbs-sim.exe` behind the app, forms, debugger tables, arming dialog, welcome example | Confirmed by automated tests | ACC-3.8–3.12, ACC-4.1, ACC-4.2, ACC-5.1 |
| Real-device connection and arming switched on after the gate | Confirmed by automated tests | ACC-3.13 |
| Serial and HID communication | Not verified on real hardware (the automated part runs against loopback and in-memory peers) | ACC-4.3 |
| Debugger drivers (GDB RSP, TRACE32) | Automated part with a loopback RSP peer and a test DLL; a real GDB server and the vendor DLL are not verified on real hardware; neither driver supports flashing | ACC-5.2 |
| Outside packs, conformance of the shipped descriptor files, code commands, reference adapter | Confirmed by automated tests (TCP over loopback only); a run on a real board and a real Python run need owner confirmation | ACC-2.6, ACC-3.9, ACC-5.3, ACC-5.4 |
| Read-only probe, first armed run, the owner's hardware checklist, public protocol stability | Owner confirmation needed (no hardware) | ACC-3.15, ACC-4.4, ACC-7.3, ACC-7.4 |
| AI conversation and review | Confirmed by automated tests with a scripted ACP peer; real Claude, Codex and Copilot (login, MCP) need owner confirmation | ACC-6.1–6.5 |
| AI operating the app | Confirmed by automated tests (windowless, replay peers); a round trip with a real agent and the real windows need owner confirmation | ACC-7.8–7.16 |
| UI languages, writing tests without typing, CSV format, exports, performance R1–R5 | Confirmed by automated tests; the real screens, GPU and IME need owner confirmation | ACC-7.2, ACC-7.5–7.7 |
| User key file, screen text in both languages, and the UI/UX review (starting runs, navigation, results, workbench, first bench, record walk, breakpoints, review and conversation, pack flow) | Confirmed by automated tests (windowless, replay peers), except the prose of the engine side (ACC-7.29: not checked yet); the real screens need owner confirmation (ACC-7.22, ACC-7.39, ACC-7.51) | ACC-7.17–7.51 |
| Owner screen checklists for stages 2 to 6 | Owner confirmation needed; stage 6: not checked yet | ACC-2.9, ACC-3.14, ACC-4.5, ACC-5.6, ACC-6.6 |

## Getting started

### Requirements

- Windows 10 or 11, x64.
- rustup in `%USERPROFILE%\.cargo\bin`, and git for a clone. A source bundle without `.git` (for example from a ZIP of the tree) needs no git.
- Visual Studio 2022 Build Tools with *Desktop development with C++* (MSVC and the Windows SDK). Release builds of the app also use the SDK's `fxc.exe` for gpui's shaders.
- The toolchain is pinned: Rust 1.98.1 with the MSVC host. [`rust-toolchain.toml`](rust-toolchain.toml) names the whole toolchain, host included, so rustup picks it in every folder of the tree whatever the machine's default host is; no rustup override is needed.
- No lab equipment.

### Prepare once (Command Prompt)

```bat
git clone -c core.autocrlf=false <repository-url> hbstudio
cd hbstudio
ops\setup.cmd
ops\setup.cmd apply
```

Any folder name and any branch work. `ops\setup.cmd` checks every prerequisite and changes nothing. `ops\setup.cmd apply` sets the local git settings (in a repository) and has rustup install the pinned toolchain with rustfmt and clippy; it installs the commit hook only in the multi-worktree arrangement of the development PC, and sets no override. It never installs git, rustup, Visual Studio or a Windows SDK. In a tree without `.git` it says so in one line and checks the rest. Its last lines read the PowerShell execution policy (group policy included) and say whether the `.ps1` entry points, the gate and the Command Prompt path run on this PC; it changes nothing there. Where group policy is AllSigned, build, test and run go by the Command Prompt path, and the gate runs on another PC.

### Build and test

PowerShell:

```powershell
.\ops\env.ps1
.\tools\cargo.ps1 build --release -p hbstudio
.\tools\cargo.ps1 test -p hbs_text --all-features
```

Command Prompt:

```bat
ops\env.cmd
tools\cargo.cmd build --release -p hbstudio
tools\cargo.cmd test -p hbs_text --all-features
```

- `env` checks the shell first (the current folder inside the tree, the toolchain rustup picks there, Rust 1.98.1 with the MSVC host) and stops with the reason when something is off.
- The build needs no network. The sources of the external packages are in the repository's `vendor\` folder, and cargo reads only that folder, offline (`.cargo\config.toml`, [ADR 0055](docs/adr/0055-vendored-dependencies.md)); a package missing there is cargo's error, never a download. The toolchain, MSVC, the Windows SDK and git are not in the repository: a PC without network installs them as [`docs/process/setup.md`](docs/process/setup.md#12-네트워크-없는-pc) section 12 says.
- In a clone or a bundle, `cargo build` works as is and takes cargo's default number of jobs for the PC; `tools\cargo.ps1` and `tools\cargo.cmd` say in one line that the tree is not the multi-worktree arrangement and run cargo as given.
- In the multi-worktree arrangement of the development PC (`hbstudio` with `hbstudio-wt` beside it) run cargo only through `tools\cargo.ps1` or `tools\cargo.cmd`: all worktrees share two build slots with four jobs each, and a build is refused when the drive has less than 30 GB free ([`docs/process/setup.md`](docs/process/setup.md#0-어디서-시작하는가) section 0).
- From a PowerShell prompt, quote cargo's separator: `.\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings`.

The gate runs from PowerShell only. Its last line is `[gate] PASS (…)` or `[gate] FAIL [<stage>]: <reason>`:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full
powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1
```

### Running a build

There is no installer in this repository. One command builds the product executables in release and lays out the app folder `target\app\` of your worktree; with the argument `dev` it builds them in cargo's dev profile instead, faster, for checks on your PC:

```powershell
.\ops\build-app.ps1
.\ops\build-app.ps1 dev
```

```bat
ops\build-app.cmd
ops\build-app.cmd dev
```

Then start `target\app\hbstudio.exe`. The programs find one another by place, never through PATH, and the folder holds what they look for: `hbstudio.exe` starts the `hbs.exe` in its own folder; `hbs.exe` uses the `hbs-sim.exe`, the `hbs-driver-std.exe` and the product pack folder `packs\` (a copy of this repository's [`packs/`](packs)) beside it; the AI assistant needs `hbs_knowledge_mcp.exe` there, and AI operation `hbs_control_mcp.exe`. `templates\` is a copy of [`templates/`](templates), the driver template packs to copy from; the two debugger pack templates there carry their driver (`templates\rsp_debugger\hbs-driver-gdb.exe` for a GDB server, `templates\t32_debugger\hbs-driver-t32.exe` for TRACE32). `manual\` is a copy of [`docs/manual/`](docs/manual), the manual that Help → Manual opens. `notices\` holds the licenses: the repository's two, the notices of the third-party code, values and files the executables carry (the `NOTICE.md` files with the font, icon, color and GPUI licenses they name, each at its path in the tree), and `notices\third-party\`, a copy of [`third-party/`](third-party/README.md): the list of the external packages the executables link, with their license texts. No program reads that folder; it is for the people who get the folder. `.\tools\cargo.ps1 build --release -p hbstudio` alone builds only `hbstudio.exe`.

- The script checks the shell first, as `env` does, and builds through `tools\cargo.ps1` or `tools\cargo.cmd` (`build --release --locked`; in the multi-worktree arrangement, the same build slots). It works in a source bundle without `.git` too.
- Each run lays out `target\app\` anew and removes nothing outside it. When the build fails, or the tree lacks a notice or `third-party\`, the folder is left as it was; the last line says why, and the exit code is not 0.
- A dev build's folder holds `DEV-BUILD.txt`, which says so: it is not for distribution. A run without `dev` lays the folder out anew, without that file.
- The debugger drivers `hbs-driver-gdb.exe` and `hbs-driver-t32.exe` are not beside `hbs.exe`: they run only from the folder of a debugger pack that lists them. Each comes in its pack template; copy that folder into a project's `.hbstudio\packs\`, declare the target in its `target.toml` and allow it in the pack manager (the manual's [디버거 팩](docs/manual/README.md#디버거-팩), debugger packs).
- To take the app to another PC, `.\ops\package-app.ps1` (`ops\package-app.cmd`) lays out a release build and packs it into `target\dist\hbstudio-<version>.zip` with its SHA-256 in `hbstudio-<version>.zip.sha256`; the version is that of `[workspace.package]` in `Cargo.toml`. It unpacks the ZIP into an empty folder and checks the files, that no executable imports a DLL of the VC++ runtime, and `hbs.exe help` there. The executables link the C runtime statically (`.cargo\config.toml`), so the receiving PC needs no VC++ Redistributable. There is no installer and no signature ([`tools/README.md`](tools/README.md), Portable ZIP).

From there, the manual's [빠른 시작](docs/manual/README.md#빠른-시작) (quick start) walks through the first run; from the command line, `target\app\hbs.exe` runs the example of [A first test](#a-first-test).

## Documentation

Most documents are written in Korean. [`tools/README.md`](tools/README.md) and the `NOTICE.md` files are in English. The map of every folder, with who reads what, is [`docs/README.md`](docs/README.md).

| You want to | Start with |
|---|---|
| Use the app | The user manual [`docs/manual/README.md`](docs/manual/README.md): [처음 띄우기와 화면 언어](docs/manual/README.md#처음-띄우기와-화면-언어) (first start and screen language), then [빠른 시작](docs/manual/README.md#빠른-시작) (quick start) |
| Write tests | The manual's chapters on writing, profiles and verdicts, and [design chapter 6](docs/design/06-script-format.md), the `.hbt` format |
| Understand the design | [`docs/design/README.md`](docs/design/README.md), then chapters 0, 1 and 2 |
| Know why something is so | The decision records, [`docs/adr/README.md`](docs/adr/README.md) |
| Change the code | [`docs/architecture/overview.md`](docs/architecture/overview.md), [`docs/process/workflow.md`](docs/process/workflow.md), [`tools/README.md`](tools/README.md) and [`AGENTS.md`](AGENTS.md) |
| Know what the app does now | The functional specification [`docs/spec/functional-spec.md`](docs/spec/functional-spec.md): every implemented feature with its entry points, limits and verification level |
| Find where the code is | The code map [`docs/architecture/code-map/README.md`](docs/architecture/code-map/README.md) (crates, features to code, how to make common changes) and the runtime structure [`docs/architecture/runtime.md`](docs/architecture/runtime.md) (processes, channels, threads, flows) |
| Take over the work | [`docs/process/handover.md`](docs/process/handover.md): who reads what first, what is done and open at a base commit, the first commands |

## Repository layout

```text
crates/        54 Rust crates (hbs_*): pure, IO, executables, models, UI, the dev-only testkit, and the gate tool
packs/std/     the product pack: types supply, relay, debugger, console, can, and the raw endpoint
templates/     the welcome example and the driver template packs
conformance/   conformance test vectors per device type
fixtures/      hand-written test data, by stage
third-party/   the license texts of the external packages the executables link (written by tools\third-party.ps1)
vendor/        the sources of the external packages, which cargo builds from offline (written by tools\vendor.ps1)
docs/          design, decisions, contracts, rules, specifications, process, user manual
ops/           shell checks, first-time setup, package worktrees, the commit hook
tools/         the gate, the cargo wrappers with build slots, layer and scan policies
```

## How it is built

The design comes first and is written down: [`docs/design/`](docs/design) is the normative design, and each change of it has a decision record in [`docs/adr/`](docs/adr). The work goes in packages: contracts (documents, compiling skeletons, hand-written fixtures) merge before their implementations, an implementation agent works in its own worktree within a scope file, and every package passes the gate before it merges ([`docs/process/workflow.md`](docs/process/workflow.md)). [`AGENTS.md`](AGENTS.md) is the rule sheet for those agents.

## License

`MIT OR Apache-2.0`. hbstudio is licensed under either of

- the Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE)), or
- the MIT license ([`LICENSE-MIT`](LICENSE-MIT)),

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this repository by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

The third-party material below keeps its own license.

## Acknowledgements

From the repository's `NOTICE.md` files ([`crates/hbs_ui/NOTICE.md`](crates/hbs_ui/NOTICE.md), [`crates/hbs_shell/NOTICE.md`](crates/hbs_shell/NOTICE.md)):

- **[gpui](https://github.com/zed-industries/zed)** from the Zed repository, pinned to commit `e8bc16acee5ae1937600d571d441c4b5d7b0d288` (v1.28.1), Apache-2.0. The UI framework; the GPUI API adaptations are listed file by file in the notices.
- **Bundled typefaces.** The interface uses IBM Plex Sans KR and the source editor uses D2Coding. Both ship under the SIL Open Font License 1.1. [Font sources and licenses](crates/hbs_ui/NOTICE.md)
- **One Dark and One Light** color values, transcribed from Zed's `assets/themes/one/one.json` at the same commit. MIT, Copyright (c) 2014 GitHub Inc.
- **[Lucide](https://github.com/lucide-icons/lucide/releases/tag/0.577.0) 0.577.0** icons, unchanged SVG files. ISC, with the MIT notice for the portions derived from Feather, Copyright (c) 2013-present Cole Bemis.
- The look, layout, keys and interaction follow **Zed** as their reference (decision D5, [`docs/spec/zed-reference.md`](docs/spec/zed-reference.md)).
- The external packages the executables link, from crates.io and the Zed repository, keep their own licenses: [`third-party/README.md`](third-party/README.md) lists each with its version, source, license expression and license texts.
