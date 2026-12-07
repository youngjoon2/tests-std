**English** | [한국어](README.ko.md)

# hbstudio documentation

The documents of hbstudio, folder by folder: what each folder holds, who reads it and where to start. For the project itself, see the [repository README](../README.md).

Most documents are written in Korean. The names of files and sections below are the documents' own, with an English gloss in parentheses where it helps.

## Start here

| You are | Start with | Then |
|---|---|---|
| **A user** of the app | The [user manual](manual/README.md): [처음 띄우기와 화면 언어](manual/README.md#처음-띄우기와-화면-언어) (first start and screen language), then [빠른 시작](manual/README.md#빠른-시작) (quick start) | The manual's chapters by task, [상태 낱말](manual/README.md#상태-낱말) (state words), [문제 해결](manual/README.md#문제-해결) (troubleshooting) and [지금 판의 한계](manual/README.md#지금-판의-한계) (limits of this version) |
| **A test author** | The manual's [명령을 치지 않고 쓰기](manual/README.md#명령을-치지-않고-쓰기) (writing without typing commands), [DUT 프로필과 상속](manual/README.md#dut-프로필과-상속) (DUT profiles), [멀티 프로필로 보드 계열 짜기](manual/README.md#멀티-프로필로-보드-계열-짜기) (board families), [판정 읽는 법](manual/README.md#판정-읽는-법) (reading verdicts) and [명령줄과 종료 코드](manual/README.md#명령줄과-종료-코드) (command line) | [Design chapter 6](design/06-script-format.md) (the `.hbt` format), [chapter 14](design/14-example.md) (a full example), the [glossary](spec/glossary.md) and the walkthrough [scenario-and-export.md](spec/scenario-and-export.md) |
| **A contributor** | [process/handover.md](process/handover.md) (what is done and open, first commands), [design/README.md](design/README.md), then design chapters [0](design/00-conclusion-and-decisions.md), [1](design/01-product-and-principles.md) and [2](design/02-domain-model.md) | [architecture/overview.md](architecture/overview.md), the code map [architecture/code-map/README.md](architecture/code-map/README.md), [architecture/runtime.md](architecture/runtime.md), [spec/functional-spec.md](spec/functional-spec.md), [architecture/quality-rules.md](architecture/quality-rules.md), the contract registry [architecture/interfaces.md](architecture/interfaces.md), [process/workflow.md](process/workflow.md) and [tools/README.md](../tools/README.md) |
| **An agent** (implementation or review) | [AGENTS.md](../AGENTS.md) and the package's `brief.md`: together they are the whole role document | The documents the brief names as required reading, and the code map [architecture/code-map/README.md](architecture/code-map/README.md) for where the code is. [process/handover.md](process/handover.md) says who reads what first. [CLAUDE.md](../CLAUDE.md) is for the lead session only |

## The seven folders

| Folder | What it holds | Who reads it | Start with |
|---|---|---|---|
| [`manual/`](#manual-user-manual) | The user manual | Users, test authors | [manual/README.md](manual/README.md) |
| [`design/`](#design-the-normative-design) | The design that implementation follows | Contributors, agents | [design/README.md](design/README.md) |
| [`adr/`](#adr-decision-records) | Decision records and their reasons | Anyone asking why | [adr/README.md](adr/README.md) |
| [`spec/`](#spec-requirements-and-screen-rules) | Requirements, acceptance checklist, screen rules, words, functional specification | Contributors, reviewers; test authors for the words | [spec/requirements.md](spec/requirements.md) |
| [`architecture/`](#architecture-layers-rules-and-contracts) | Layers, rules, allowed dependencies, contract registry, runtime structure, code map | Contributors, agents | [architecture/overview.md](architecture/overview.md) |
| [`interfaces/`](#interfaces-contracts) | The contract documents between crates | Contributors and agents working on a crate | [architecture/interfaces.md](architecture/interfaces.md) |
| [`process/`](#process-how-the-work-runs) | Taking over, how packages run, the lead session, this PC | Contributors, the lead session | [process/workflow.md](process/workflow.md) |

[`assets/`](assets) holds the images of the README files (the logo).

### `manual/`: user manual

Start with the [studio tour](manual/README.md#화면-둘러보기) for the title bar menus and panel switches. The [UX specification](spec/ux.md) describes the project tree, test views, bundled fonts and appearance settings.

- **Who:** users of the app and test authors.
- **What:** one Korean manual, [manual/README.md](manual/README.md), with its table of contents at the top. It explains every screen, button and key, the files for boards, benches and packs, the AI assistant, the command line and its exit codes, the state words, troubleshooting and the limits of this version. Behaviour that was not checked to the end is marked as such. The screenshots in [manual/images/](manual/images) are of main `6217106` in Korean, in the One Dark theme and a 1400×860 window. They are cut from pictures that the UI overhaul's scene tool took with an isolated sample project, `bench-demo` (`problems-demo` for the problems panel photo). The build copies this whole folder into the app folder as `manual\`, so it holds only the manual and its pictures, and the manual links to nothing outside the folder.
- **Start with:** [처음 띄우기와 화면 언어](manual/README.md#처음-띄우기와-화면-언어), then [빠른 시작](manual/README.md#빠른-시작), which runs the example without any device.

### `design/`: the normative design

- **Who:** contributors and agents; test authors for chapters 6 and 14.
- **What:** one file per chapter. Implementation and review follow this folder; where another document differs, the design is right.

| Chapter | Subject | Chapter | Subject |
|---|---|---|---|
| [0](design/00-conclusion-and-decisions.md) | Conclusion and decisions | [9](design/09-ai.md) | AI |
| [1](design/01-product-and-principles.md) | Product and principles | [10](design/10-ui.md) | UI |
| [2](design/02-domain-model.md) | Domain model | [11](design/11-modules.md) | Module map |
| [3](design/03-device-types.md) | Device types | [12](design/12-migration.md) | Migration plan and safety gate |
| [4](design/04-packs.md) | Packs | [13](design/13-risks-and-exclusions.md) | Risks and exclusions |
| [5](design/05-command-model.md) | Command model | [14](design/14-example.md) | Example |
| [6](design/06-script-format.md) | Script format (`.hbt`) | [15](design/15-owner-decisions.md) | Owner decisions |
| [7](design/07-engine.md) | Engine | [16](design/16-stages-3-to-7.md) | Stages 3 to 7 |
| [8](design/08-debugging.md) | Debugging | [A](design/appendix-a-reuse-map.md), [B](design/appendix-b-format-candidates.md), [C](design/appendix-c-critique-changes.md) | Appendices |

- **Start with:** [design/README.md](design/README.md) (the index and the owner decisions D1–D5), then chapters 0, 1 and 2, then the chapter your task points to.
- **Changes:** only the lead session changes this folder, and each change leaves a decision record in `adr/`.

### `adr/`: decision records

- **Who:** anyone who wants to know why something is the way it is.
- **What:** records 0016 onward, from the 2026-11-19 change to a generic bench studio ([ADR 0016](adr/0016-generic-bench-studio-pivot.md)) on. Records 0001–0015 come from before that change and are kept in the git tag `pre-pivot`.
- **Start with:** the index [adr/README.md](adr/README.md), with each record's summary, decider, date and state.

### `spec/`: requirements and screen rules

- **Who:** contributors and reviewers; test authors for the glossary and the walkthrough.

| File | What it holds |
|---|---|
| [requirements.md](spec/requirements.md) | Requirement IDs by area (PRD, TYP, PCK, CMD, DUT, HBT, ENG, SIM, EDT, CHK, EXE, DEB, AST, UI, QLT), what the first release leaves out (chapter 3), and the acceptance checklist with the state of every item (chapter 4) |
| [ux.md](spec/ux.md) | Screen rules: layout, the Zed model of each screen and the differences, the fixed state words (section 3), editor basics, keys, style tokens, machine checks |
| [glossary.md](spec/glossary.md) | The words: the Korean term, its English identifier, a one-line meaning and the design chapter |
| [scenario-and-export.md](spec/scenario-and-export.md) | A short walkthrough from writing a scenario to reading the exported record in CI |
| [zed-reference.md](spec/zed-reference.md) | What Zed does, with public sources: the basis of decision D5 |
| [functional-spec.md](spec/functional-spec.md) | The functional specification: every implemented feature (`FS-<area>-<number>`) with its entry points, rules and limits, verification level and crates; reference tables for the command line, file formats, settings and screens; what is missing and the limits |

- **Start with:** [requirements.md](spec/requirements.md); for any word on a screen, [ux.md](spec/ux.md) section 3.

### `architecture/`: layers, rules and contracts

- **Who:** contributors and agents.

| File | What it holds |
|---|---|
| [overview.md](architecture/overview.md) | The one path from text to device, the layers, the dependency rules DR-1 to DR-8 and the invariants I1 to I15 |
| [quality-rules.md](architecture/quality-rules.md) | The rules with IDs that every change follows and that reviews cite |
| [dependencies.md](architecture/dependencies.md) | The external crates that may be used, licenses, git sources, and what was rejected |
| [interfaces.md](architecture/interfaces.md) | The contract registry: number, crates, document and state of every contract, and when each protocol bundle froze |
| [runtime.md](architecture/runtime.md) | How the tree runs: processes and who starts them, the channels, threads, the main flows, state on disk, build and install layout, clocks |
| [code-map/README.md](architecture/code-map/README.md) | The code map's index: the root folders, the 54 crates, from features to code, and how to make common changes |
| [code-map/pure.md](architecture/code-map/pure.md), [io.md](architecture/code-map/io.md), [app.md](architecture/code-map/app.md) | The code map per crate, file by file: pure crates; IO crates, windowless executables, test tools and data folders; models, UI and the assembly |

- **Start with:** [overview.md](architecture/overview.md), then [code-map/README.md](architecture/code-map/README.md).

### `interfaces/`: contracts

- **Who:** contributors and agents working on a crate.
- **What:** the description document of each contract between crates, mostly one per crate (`hbs_<crate>.md`, `hbstudio.md`), and four more: [safety-gate.md](interfaces/safety-gate.md) (the stage 3 safety gate, item by item, with its tests), [conformance.md](interfaces/conformance.md) (conformance vectors and verdicts), [demo-pack.md](interfaces/demo-pack.md) (the outside pack used as a fixture) and [scenario-csv.md](interfaces/scenario-csv.md) (the CSV format of a test document).
- **Start with:** the registry [architecture/interfaces.md](architecture/interfaces.md), then the document of the crate.
- **Changes:** a merged contract changes only in a contract-change package ([AGENTS.md](../AGENTS.md) section 10).

### `process/`: how the work runs

- **Who:** contributors and the lead session.

| File | What it holds |
|---|---|
| [workflow.md](process/workflow.md) | A package's path from brief to merge, the file formats (`brief.md`, `scope.txt`, `report.md`, `review.md`, `fix.md`) and the gate |
| [lead.md](process/lead.md) | The lead session's procedure |
| [setup.md](process/setup.md) | The development PC: layout, state outside the repository, toolchain, commit hook, build slots, package worktrees, and a PC with only the Command Prompt |
| [handover.md](process/handover.md) | Taking over the repository: who reads what first, the state at a base commit with its evidence, the open work, and the first commands |

- **Start with:** [handover.md](process/handover.md) when you take over, otherwise [workflow.md](process/workflow.md).
- **Changes:** the lead session. For agents, `docs/process/`, `docs/design/` and `docs/adr/` are protected paths ([AGENTS.md](../AGENTS.md) section 7).

## Outside `docs/`

| File | What it holds |
|---|---|
| [AGENTS.md](../AGENTS.md) | The rules for implementation and review agents: honesty, device safety, what is forbidden, the layer map, git, the procedures |
| [CLAUDE.md](../CLAUDE.md) | What the lead session reads first |
| [tools/README.md](../tools/README.md) | The gate and its stages, the scope file, the build slots, the policies (English) |
| [fixtures/README.md](../fixtures/README.md) | The rules and owners of the hand-written test data |
| [crates/hbs_ui/NOTICE.md](../crates/hbs_ui/NOTICE.md), [crates/hbs_shell/NOTICE.md](../crates/hbs_shell/NOTICE.md) | Third-party sources and licenses (English) |
| [third-party/README.md](../third-party/README.md) | The external packages the programs of the app folder link, with their versions, sources and license texts (`texts/`). Written by `tools/third-party.ps1`, never by hand (English) |
