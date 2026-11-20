# S2-CG: stage-2 contract plan, G lane (contracts 27, 28, 48, 49)

- Author role: planning agent, launched by the lead session. Status: draft for the lead, assembled from `part-g.md` (in this folder; the three N-lane parts are in `..\S2-C\`) and made to agree with the three N-lane parts (`part-lang.md`: contracts 22 and 25; `part-data.md`: contracts 23, 24, 26, 30; `part-proto.md`: contract 29). Nothing was built or run; every statement about cargo, the gate and gpui comes from reading the documents and sources named below. Section 9 ends with the statements that must be verified and names the unit that verifies each.
- Read: design 00, 01, 02, 05, 6.2, 6.9, 6.10, 10, 11, 12, 13, appendix A; `docs\architecture\interfaces.md` (3.3, 3.4, 4.3, 4.4), `quality-rules.md`, `dependencies.md`, `overview.md` (invariants); `tools\policy\layers.json`, `tools\README.md`; `docs\process\lead.md` 3 to 6, `workflow.md`; ADR 0024 to 0027; `docs\spec\ux.md`, `requirements.md` (EDT, UI, ACC-2), `zed-reference.md`; `docs\interfaces\hbs_workspace.md`, `hbs_shell.md`, `hbs_ui.md`; the stage-1 plans `packages\S1-CG\plan.md`, `packages\S1-C\plan.md` and both `decisions.md`; the public surface of `crates\hbs_ui`, `hbs_shell`, `hbs_workspace`, `hbs_schema` (`Diagnostic`, `Severity`, `Layer`), `hbs_files`; the three N-lane parts.
- Not opened: any GPL Zed source.
- **Inputs re-read for this revision.** `part-data.md` is now complete (D-4 to D-11 were missing in the first reading) and the N lane has an assembled plan, `S2-C-plan.md`, cited as **[N 8]** (its section 8 answers the requests of part G). Sections 2.4, 3, 4 and 11 are rewritten against both. The N plan renamed the N packages; this text uses its names: S2-N3 (`hbs_text`), S2-N4a and S2-N4b (`hbs_script`), S2-N6 (`hbs_catalog`), S2-N7 (`hbs_bench`), S2-N8 (`hbs_files`), S2-N9 or N9a and N9b (`hbs_plan`), S2-CX (cutover of the std pack path). "N part 1, 2, 3" are the three merges of the N contract package ([N 7.1]: rows a to c, d to g, h to j).
- **This is the revision after three critiques** (honesty and safety, architecture, work cut). Section 14 lists every finding with the decision and the place that changed.
- Marks: **[ux 4.4]** = `ux.md` section; **[Z 9.4]** = Zed reference section; **[D 12]** = design chapter; **[CG 11.1]** = `packages\S1-CG\decisions.md` section 11 item 1; **[LANG 3.1]**, **[Data D-2.3]**, **[Proto 0.3]** = sections of the N-lane parts (annexes A, B, C of the N plan); **[N 8]**, **[N OD-4]** = a section or an open decision of the assembled N plan `target\s2-plan\S2-C-plan.md`; **[kit]** = fixed by a merged contract (3, 4, 45, 46); **[ours]** = our own starting value where the documents are silent ([ux 0]: such a value is [출발점]). A bare section number (7.4, 10.2) is a section of this plan.
- Every point the design, `ux.md` and the Zed reference do not decide is an open decision **OD-n** (section 11) with options, impact, a recommendation and the unit it blocks. The rest of the text assumes the recommendation. No value is presented as a Zed fact unless the reference states it.
- Contract numbers 48 and 49 are working numbers of this plan (OD-2). **They clash:** the N plan proposes 48 for the command line of `hbs_cli` [N 4, N OD-7]. The lead assigns the final numbers; if N keeps 48, read "48" and "49" of this plan as the next two free numbers.

## 0. Conventions

Conventions used by every contract of this plan. Kept from stage 1 without change: C-1 to C-7 (`S1-C\plan.md` 0) and G-1, G-2, G-3, G-5, G-6, G-7 (`S1-CG\plan.md` 0). Changed: G-4 ("Units") described the units of the stage-1 contract packages; section 10.1 replaces it. In short, the kept rules are: skeleton bodies return the part's `NotInThisStage`, a skeleton `render` draws the `Display` text of that variant, entity constructors do not fail, fixtures live in `src\fixtures\` behind the cargo feature `fixtures` and are used only from the crate's one integration target `tests\<crate>.rs`, fixed tables and strings are checked twice (copy test and evidence test), tests need no window.

Added for stage 2:

- **G-8 View crates.** A view crate (`hbs_view_*`) exposes: one `pub fn create…` per panel or document view, the view type with plain methods the assembly may call, a `frame()` record, and constants for its visible strings. It registers nothing, names no `hbs_shell` item and no other view (`layers.json`: `hbs_ui`, `@model`, `@pure_data`). It talks to other views only through the model entities of `hbs_workspace` (`interfaces.md` 4.4).
- **G-9 The assembly is glue.** `hbstudio` holds: construction order, registrations, subscriptions that map a model event to a shell call or a view method, and the small `Render` entities of status items built from kit parts only. A rule (what counts as dirty, how a match ranks, what a click opens, which files a finder lists) never lives in the assembly; it lives in the model, the shell or a view and is tested there. One exception is written down: the presentation state of the assembly's own status items (the notice log of 7.4 item 7) is a pure value type in `hbstudio`, with its rule in `hbstudio.md` and a table test.
- **G-10 Model entities.** Each service of `hbs_workspace` is a gpui entity that hands out immutable `Arc` snapshots and emits events. It never calls `notify` (OD-15). IO runs on the background executor, state changes on the foreground (PF-3). A late background result that no longer matches the current state is dropped and never applied as current (I3).
- **G-11 Derived values carry their key.** Anything derived (analysis, index, completion list) carries what it was made from: the revision, the registry generation, the workspace input generation (it rises on every `Saved` of any document, on every rescan and on a folder change; 4.3 item 9) and the context generation. "Not computed" and "not computed yet" are values with a reason, never an empty list (AGENTS 2.6, FB-5). When an input of a published value changes, its owner emits an event that says so; a consumer never has to poll to learn that what it draws became stale (I3).
- **G-13 Widening keeps main green** (the rule W-1 of [N 0], applied to the G crates). The contract commit of a widened crate (`hbs_ui`, `hbs_shell`, `hbs_workspace`) keeps every stage-1 behaviour and every stage-1 test of that crate and of its consumers; the full gate passes after each contract row merges. A new function is a stub. The existing lines a contract row changes are named here and nowhere else:
  - S2-CGa row 1 (`TabSelected` gains `changed`): `crates\hbs_shell\src\shell.rs:321` and `shell_tabs.rs:354` (destructuring without `..`), `crates\hbs_ui\tests\tabs\mod.rs:195, 299, 309` and `crates\hbs_ui\tests\surface\kit.rs:541` (struct literals). Row 1 adapts all six places; that is why row 1 lists `crates/hbs_shell/src/shell.rs` and `shell_tabs.rs` and runs before row 2.
  - S2-CGa row 1 (`EditRequest` gains `line_move`, OD-9 a): the struct literals at `crates\hbs_ui\src\editor\mod.rs:1170`, `src\fixtures\cases.rs:260`, `tests\editor\ime.rs:262` and `tests\fixture\editor.rs:327`.
  - S2-CGa row 2: the shell test that asserts ten keymap rows (twelve).
  - S2-CGb row a: the stage-1 tests of contract 45 that match `SaveError::Io` (one field added), `SaveError::ChangedOnDisk` (a payload added) and `ChangeCause` exhaustively.
  - A G crate never destructures an N enum or struct without `..` and reads N values through their accessors where they exist, so that an additive N change (a new field of `TomlError::Syntax`, a new `Severity`) cannot break a G crate from a worktree that does not build gpui.
- **G-14 A contract row over an implemented part.** `hbs_workspace`, `hbs_view_source` and `hbstudio` get their surface in more than one contract row, the later ones after a wave package implemented the earlier part (10.1). A later row adds types, functions as stubs, accessors, fixtures and document text; it does not change the behaviour of the implemented part, and it never runs at the same time as a wave package on the same crate. Types that a later row extends have private fields, a constructor and accessors, so that the extension is additive (no struct literal of a consumer breaks).
- **G-12 Where the documents are silent on a Zed behaviour** (completion, diagnostics display, outline, project panel, file finder), the lead's reference package writes the section first: all six sections of 12 item 1 are on main before S2-CGa starts, so no key table or pinned rule is written ahead of its source. What a section leaves as "확인하지 못함" the contract writes as a starting value marked [ours]; the lead's document package records it in `ux.md` as [출발점] and puts it on the owner's screen checklist 1.
- **G-15 Contract fixtures are cross-crate only** (ADR 0026 decision 3). A contract row hand-writes a fixture only when two crates read it (a value one crate produces and another consumes, a stage scenario) or when it is a fixed table with a copy test and an evidence test (keys, commands, strings). Cases that close inside one crate are written by that crate's wave package as tests, from the **case list** of the contract document: the document names every case class that must be covered and the expected outcome in words; the wave package writes the bytes. A wrong case is then fixed by the wave package, not by a contract change.
- **G-16 An earlier part asserts only what still holds at the end of the stage.** Where several wave packages implement one crate in turn (10.2), a test of an earlier package never pins a stub answer, an absent feature or an exact list that a later package extends; it asserts what its own part guarantees for good. Each later package's brief names the earlier test folders as read-only context. The pairs and what is not asserted are listed in 10.2.

## 1. The stage-2 G slice

### 1.1 What exists at the end of stage 2

| Crate | New in stage 2 | Contract |
|---|---|---|
| `hbs_workspace` (widens 45) | documents: create, reload, overwrite, second save cause; `Project` (folder scan, test index, input generation); `Registries` (registry supply); `Analysis` (tokens, outline, diagnostics by layer, completion, derived plan); `Navigator` (shared selection, go to position); `WorkspaceContext` (DUT profile, bench, target); `Settings`; `UiStateStore`; the app places passed on from `hbs_files` | 27 |
| `hbs_ui` (widens 3 and 46) | `DocumentEditor`: decorations over byte ranges (token colours, diagnostic marks), completion and quick-fix menu, diagnostic keys, an options setter, line-move rows on the request; theme tokens for the six token colours; `TabBar` reports an unchanged pointer selection; two gallery entries | 28 (kit share), 48 |
| `hbs_view_source` (new) | part 1: the adapter between `Documents` and the editor, background find, replace; part 2: colours, diagnostics, completion, quick fixes, outline panel | 28 (view share) |
| `hbs_shell` (widens 4 and 46) | finder overlay (file finder), window-close confirmation, notices, two keys, focus on re-press of the active tab | 48 (new number, OD-2) |
| `hbs_view_explorer` (new) | project tree with tests and tag filter | 49 (new number, OD-2) |
| `hbs_view_settings` (new) | settings window content | 49 |
| `hbstudio` (new, executable) | the assembly: first runnable app, status items, command and menu registration, session restore | 49 |

After the wave-2 assembly package merges, a GUI can be started (ADR 0024 D). Agents never start it (AGENTS 4); the owner does, with screen checklist 1 at the end of the stage.

### 1.2 Acceptance cells of design 12 (stage 2, lane G) and the tests that close them

| Cell [D 12] | ACC | Test group (target) | Uses | Package |
|---|---|---|---|---|
| wave 1: "여러 줄 선택과 들여쓰기, 여러 줄 붙여넣기의 바이트 시험" | 2.10 | **source view bytes**: for each case of the case list of `hbs_view_source.md` (5.4; written as tests by S2-G2, G-15): write the initial bytes to a scratch folder, open through the real `Documents`, build a `SourceView`, replay the key script (multi-line selection, `tab`, `shift-tab`, cut, copy, paste of a multi-line clipboard text with CRLF and LF, comment toggle, line move, duplicate, undo, redo), save, read the file back and compare with hand-written bytes; the same with BOM, CRLF, mixed endings, no final newline, Hangul, and a file path with Hangul and a space; every `.hbt` case is indented by two spaces (5.3 item 3) and a line move is asserted by its bytes (line ids: S2-G9, OD-9); a change made through `Documents::edit` from outside reaches the widget as `SourceChange::Replaced` and keeps the caret; typed text is in the widget's source before any background result (event order, R3) (`tests\hbs_view_source.rs`, module `part1`) | real `hbs_workspace`, `hbs_testkit::scratch_dir`, the gpui test clipboard | S2-G2 |
| | | **find in the background**: the search runs on the background executor; the bar shows `찾는 중` until the answer; an answer for an older generation changes nothing; the case folding rule of 5.3 item 4; more than `FIND_MATCHES_MAX` matches give `complete: false`; replace one and replace all are one history step each and give the expected bytes | the case list of 5.4 | S2-G2 |
| wave 2: "앱이 뜨고 폴더와 문서를 연다(창 없는 시험)" | 2.7 | **assembly start**: `Assembly` built in `TestAppContext` over scratch app folders and `PROJECT_FILES` of contract 27 written to scratch: the shell frame is drawn while the project is `Scanning` and the explorer then shows `찾는 중`, not `열린 폴더 없음` (PF-5); `open_folder` fills the explorer frame with the hand-written rows; `enter` on a file row opens a tab (`Shell::tabs()`), the source view frame shows the first rows; asking for the same file by another spelling activates that tab and opens no second one; typing sets the tab's dirty flag and the status item shows `저장 안 됨`; `ctrl-s` shows `저장 중` then neither; the file bytes equal the expectation; a failed save keeps `저장 안 됨` and shows the cause; the changed-on-disk question and each of its answers; closing the window with dirty tabs asks once and each answer has its outcome, in particular: `모두 저장` with one tab whose save is refused (`ChangedOnDisk`, or `Err(InProgress)`) ends the pending close before any question opens, and neither `다시 읽기` nor `취소` closes the window or loses the edit; the app quits only after the UI-state write reported its result; a restart over the same app folders restores folder, tabs and layout and no unsaved text; a layout text the shell rejects is still in the file after the next quit (`tests\hbstudio.rs`). That no process is started is held by the spawn ban of `layers.json`, not by a test | `PROJECT_FILES`, `expected_explorer_after_open()` | S2-G7 |
| wave 2: "파일 찾기가 폴더의 파일을 연다(창 없는 시험)" | 2.11 | **file finder**: `ctrl-p` opens the finder overlay; typing through the input handler filters and ranks by the rule of 6.3; `enter` opens the file in a tab and focuses its view; a second `ctrl-p` on an already open file activates its tab instead of opening a second one; `escape` restores focus; while the folder is being scanned the finder says `찾는 중`; more results than `FINDER_RESULTS_MAX` show the incomplete line; with no folder the command is listed disabled with its reason (shell part in `tests\hbs_shell.rs` module `finder`, joined part in `tests\hbstudio.rs`) | the case list of 6.4 | S2-G4, S2-G7 |
| wave 3: "시나리오: 예제 열기, 줄 입력, 레지스트리에서 완성, 진단이 나타났다 사라짐, 저장한 바이트가 정확" | 2.7 | **editor scenario**: open `tests/boot.hbt` of the example project (`fixtures/s2/example/`, [N 8] N-6) with the staged std pack; a reveal of a test asked before the first analysis lands on that test when the analysis arrives, and is never reported as gone before it; type `main.` character by character: the completion menu lists exactly the labels that contract 25's completion table gives for that position (one table, OD-3); accept one: the bytes hold the inserted text; choose a role whose `uses` line is missing: one history step inserts both; type a line with a known text-layer error of the 6.9 corpus: after the analysis settles a mark with that kind name is in the frame, the diagnostics record holds it, and before it settles the previous marks are recorded as stale; correct the line: the mark is gone; apply a quick fix: the bytes equal the expectation; outline rows equal the hand-written rows and `enter` on a row moves the caret; a moved line keeps its `LineId` (OD-9 a); save: file bytes equal the expected bytes. This scenario asserts the `Text` layer only; what the `Registry` and `Bench` layers show is asserted by S2-G11 and, for the view, over hand-built analyses (OD-45) (`tests\hbs_view_source.rs`, module `part2`; a short joined run in `tests\hbstudio.rs`, which also asserts that the window frame exists before the registry is `Ready`) | `scenario_cases()`, real `hbs_workspace`, registry from the staged std pack files, the completion table of `hbs_plan` | S2-G9, S2-G10 |

Cells that design 12 does not list but the contracts need (their packages are in 10; see OD-1):

| Need | Test group | Package |
|---|---|---|
| contract 27, part 1 | **workspace 1**: project scan (order, truncation and depth bound with small `ScanLimits`, an unreadable folder and a link as visible entries, a link is not followed, the `Scanning` state, one scan in flight), create by request and event, reload as one history step, overwrite only of the disk version that was seen, a created document over a file that appeared is `ChangedOnDisk`, settings read (broken, unreadable and oversized files as states, values then `Unknown`, unknown keys kept, an invalid appearance value with its raw text), UI state round trip, serialized writes with a result event, a rejected file kept aside, selection and navigation events (`tests\hbs_workspace.rs`, modules `project`, `documents2`, `settings`, `ui_state`, `navigate`) | S2-G3 |
| contract 27, part 1b | **workspace 1b**: test index from saved bytes (titles, ids, tags, unknown tags; rebuilt on `Saved` and on `rescan`; an unreadable file is a value; files with unsaved edits are marked); file kinds; settings `set` and `reset` give exactly the bytes of `set_cases()`, writes keep their order, a file changed on disk since the last read is not written and the key says so, a broken file is not overwritten, a failed write stays visible per key; `move_lines` keeps ids; the app places (modules `index`, `settings_write`, `places`) | S2-G3b |
| contract 27, part 2 | **workspace 2**: registry supply from the staged std pack and a project pack (a broken manifest disables that pack only; a project file that does not decode is a state, and nothing is bound against unpinned versions; a new generation only when the content digest changes; a rebuild on `Saved` of a pack file); analysis keyed by revision; one analysis in flight and one pending per document; a result for an older revision is not published; `Stale` when an input changes; the per-layer freshness table; fixes per finding; completion equals contract 25's table for the same input (modules `registry`, `analysis`) | S2-G8 |
| contract 27, part 3 | **workspace 3**: derived plan and the registry and bench layers of diagnostics; every profile a `duts` line names is supplied or the layer says which is missing; a context change makes those layers stale and then current again; a layer without its inputs is `Unavailable(reason)` (module `derived`) | S2-G11 |
| contract 28, kit share | **decorations and menu frames**: the frame's visited-span counter stays within a constant of the painted rows for 50 000 spans, including a mark that starts above the viewport and is longer than it; token colours and mark styles recorded; a stale generation refused; decorations shifted after an edit and after `Replaced`; `set_options` keeps caret, scroll and composition; menu anchored below the caret inside the window; menu keys; composition blocks the menu keys; a line-move request names its rows; copy and evidence tests of `COMPLETION_KEYMAP` (`tests\hbs_ui.rs`, modules `decorations`, `completion`) | S2-G1 |

The requests of the G lane to the N-lane contracts are section 3.

## 2. Cross-crate vocabulary and boundaries

### 2.1 Who owns what in stage 2

| Thing | Owner | Not the owner |
|---|---|---|
| text, history, revision, file IO of documents | `hbs_workspace::Documents` [kit] | views, shell |
| which folder is open, its entries, the test index | `hbs_workspace::Project` | `hbs_view_explorer` (draws a snapshot), the assembly |
| the registry snapshot | `hbs_workspace::Registries` (discovery, reading and loading through `hbs_files::load_registry`, the snapshot type of contract 26) | views; `hbs_workspace` re-models no pack or type |
| parsing, tokens, outline, diagnostics, completion candidates, derived plan | pure crates compute; `hbs_workspace::Analysis` schedules them on the background executor and publishes keyed snapshots | `hbs_view_source` (no parsing in a view, PF-1), `hbs_ui` (knows no language) |
| caret, scroll, composing string, find bar state, menu state | `hbs_ui::DocumentEditor` [kit] | the workspace |
| the selection that panels share, "go to position" | `hbs_workspace::Navigator` (`overview.md`: one place in the model layer) | any view |
| colours of token kinds, how a mark and a menu are drawn | `hbs_ui` | `hbs_view_source` (gives kinds and ranges) |
| which token class maps to which colour kind, which diagnostic severity maps to which mark style and which word | `hbs_view_source` | `hbs_ui` |
| open tabs, their order, the active tab, overlays, window-close flow, filtering and ranking of a finder | `hbs_shell` | the assembly |
| which paths were open, recent folders (persisted) | `hbs_workspace::UiStateStore`, fed by the assembly | `hbs_shell` (its layout state stays version 1, OD-18) |
| settings values, their validation, the settings file | `hbs_workspace::Settings` | `hbs_view_settings` (draws and asks), `hbs_ui` (appearance is applied by the assembly) |
| every call into `hbs_shell`; mapping `TabId` to document and view | the assembly `hbstudio` [CG GD-26] | views |

### 2.2 Data flow of one keystroke (stage 2)

1. Key → `DocumentEditor` → `EditorHost::edit` (synchronous) → `SourceView`'s host calls `Documents::edit(id, base, patches, merge)` → new snapshot → returned to the widget as the next `EditorSource`. The typed character is in the widget before anything else runs [kit, GD-27].
2. The widget keeps the decorations it holds and remembers the edit span; it maps only the spans it paints through the remembered spans and draws marks as stale (5.2 item 5). `SourceView` shifts nothing: the shift has one owner, the widget (OD-5).
3. `Documents` emits `Changed`. `Analysis` (subscribed) emits `Stale` for that document and schedules an analysis of that revision: at most one runs per document and one waits; a newer revision replaces the waiting one (4.3 item 18). The published analysis stays and compares as `Stale` (G-11).
4. The analysis result arrives on the foreground. If the document's revision is still the one analysed, `Analysis` publishes it and emits `Updated`; else it is dropped and the waiting run starts.
5. `SourceView` builds `Decorations` from the published tokens and findings on the background executor (the mapping tables and the kit's span check, 5.2) and calls `set_decorations` with the result if the widget's generation is still the one it was built for.

Target R3: step 5 within 150 ms; before it the derived parts say `낡음` where they show a label.

### 2.3 One name per concept

| Name | Means | Owner | Not to be confused with |
|---|---|---|---|
| `Diagnostic` | `hbs_schema::Diagnostic` (severity, layer, kind, range, message, data), as merged in stage 1 and widened by contracts 22 and 25 | `hbs_schema` | no G crate defines a diagnostic type. `hbs_workspace::Finding` is a `Diagnostic` plus its fix patches (OD-32) |
| `hbs_schema::Layer` | what kind of rule produced a diagnostic: `syntax`, `structure`, `binding` | `hbs_schema` | `hbs_workspace::CheckLayer` |
| `CheckLayer` | which check pass of design 6.10 and CHK-1 ran: `Text`, `Registry`, `Bench`. Part G called it `Layer`; renamed because two enums named `Layer` with different members would meet in `hbs_view_source` | `hbs_workspace` | `hbs_schema::Layer` |
| `TokenClass`, `SourceToken` | what a byte range of the text is in the language. `hbs_script::TokenClass` is contract 22's closed enum [N 4]; `hbs_workspace::TokenClass` wraps it beside the TOML classes; `SourceToken { range, class }` is what `Analysis` publishes | contract 22 for `.hbt`; `hbs_workspace` for TOML | `hbs_ui::TokenKind` |
| `TokenKind`, `TokenSpan` | one of the six colours of [ux 4] and a range to paint with it. Part G used `TokenSpan` in both crates; `hbs_workspace` cannot name an `hbs_ui` type (`layers.json`) and must not hold colours | `hbs_ui` | `TokenClass`. The table class to kind is `hbs_view_source::token_kind` |
| `Mark`, `MarkStyle` | a painted diagnostic and how it is drawn. `MarkStyle` is a presentation style (the status tokens `error`, `warning`, `info`, `hint`); the kit knows no severity. The table severity to style is `hbs_view_source::mark_style`, the words are `SEVERITY_LABELS` (OD-40) | `hbs_ui` | `Diagnostic`, `hbs_schema::Severity` |
| folder, `Project` | the folder the user opened and its scan. A folder need not hold `hbstudio.toml` | `hbs_workspace::Project` | "project file": `hbstudio.toml` found by `hbs_files::find_project` [Data D-2.3]; `hbs_bench`'s decoded `Project` value. In `hbs_workspace` code the decoded value is always written with its crate path |
| generation | five different counters, never compared with each other: the editor widget's source generation [kit]; `ProjectSnapshot::generation` (scan); the workspace input generation `Project::inputs` (saves and rescans, G-11); the registry generation, assigned by `Registries` to contract 26's snapshot [Data D-4.2]; `ContextSnapshot::generation` | each its owner | `Revision` (the document's text version, contract 13) |
| `Freshness` | `Current` or `Stale` of a derived value against its `AnalysisKey`; shown with the words `현재` / `낡음` of [ux 3] | `hbs_workspace` | `Decorations::stale` (what the widget was told to draw) |
| finder | the shell overlay that filters and ranks items a registrant gives (`open_finder`) | `hbs_shell` | "file finder": the assembly's use of it with the folder's files. "find": the editor's find bar [kit] |
| notice | a refusal or failure that must be shown and is not a state: `ShellNotice`, `SourceViewEvent::Notice`, open and create failures, UI-state outcomes. All are kept in the assembly's `NoticeLog` and drawn by the status item `STATUS_MESSAGE` | emitters own the value, `hbstudio` owns the place | a state label ([ux 3] words); the lasting settings state, which has its own item `STATUS_SETTINGS` |
| `TabId` | the shell's key of a document tab, made by the assembly from the `DocumentId`; one document has one tab whatever spelling asked for it | the assembly (it makes it), the shell (it keys by it) | a path. Nothing persists a `TabId` or a `DocumentId`; the session stores `DocumentSnapshot::path` |
| `PackPlaceInputs` | the two pack folders the app knows without a folder: product and user, both from the one function of OD-43 | `hbs_workspace` (the value), `hbs_files` (the rule) | `hbs_files::PackPlaces` (the three places of one load, built by `Registries`) |
| part 1, 1b, 2, 3 | the four wave packages of `hbs_workspace` (S2-G3, S2-G3b, S2-G8, S2-G11); part 1 and part 2 of `hbs_view_source` and of `hbstudio` | section 10.2 | the rows of a contract package (10.1): a, a2, b of S2-CGb; c1, c2 of S2-CGc. "N part 1, 2, 3" are the merges of the N contract package |
| `FileKind` | what kind of project file a path is, by its name: `hbs_files::FileKind` from `kind_of` [N 4 contract 23] | `hbs_files` | part G's `DocumentKind` and `classify_path`, which are gone: a G crate holds no file-name pattern |

### 2.4 Where the parts disagreed and what this plan chose

| # | Point | Part G said | N part says | Chosen, and why |
|---|---|---|---|---|
| C-1 | diagnostic shape | "the shape of B-1": a new value with layer, severity, kind, range, message and fixes | `hbs_schema::Diagnostic` exists since stage 1; fixes are a function `quick_fix(document, script, diagnostic)` [LANG 3.1, OD-L-5 a] | the N shape. No second diagnostic type; `Finding` pairs a diagnostic with its patches, computed with the analysis. `Mark.fixes: u8` becomes `has_fix: bool` (how many fixes a diagnostic has: C-14) |
| C-2 | tokens | contract 22 gives tokens with a class | first "adds no surface" [LANG 3]; the assembled N plan adds `tokens`, `TokenClass`, `outline` [N 4 contract 22] | settled by the N plan: OD-31 is closed. The workspace adds byte ranges and test keys to the outline (4.3 item 21) |
| C-3 | completion | a pure function in contract 25 | first absent [LANG 4.1]; now `hbs_plan::complete` [N 4 contract 25, N OD-34] | settled by the N plan: OD-3 is closed as (a); contract 25 owns the order and the one reference table |
| C-4 | registry loading | `hbs_workspace` reads the files and hands bytes to a pure loader of `hbs_catalog`; one place `<install>\packs` | `hbs_files::load_registry(places, project, states)` does discovery, reading and loading over three places; `Registry::build`; `RegistrySnapshot` [Data D-2.3, D-4] | the N surface. `InstallLayout` becomes `PackPlaceInputs { product, user }`. `states` is empty in stage 2 and a pack's state is shown (4.3 item 16; OD-35 closed, OD-39 open) |
| C-5 | name `Layer` | `hbs_workspace::Layer { Text, Registry, Bench }` | `hbs_schema::Layer { Syntax, Structure, Binding }` | both kept, the workspace one renamed `CheckLayer` (2.3) |
| C-6 | fixture folder | `fixtures\s2\...` with five files | `fixtures/s2/example/` [N 2 item 3] | the N plan fixed the one name. The G lane's own project fixture is `PROJECT_FILES` of contract 27; the N folder is used from row b on |
| C-7 | settings write | part 1 of `hbs_workspace` in wave 1, "to verify" | the range patch functions enter with contract 23 (N part 2) and are stubs until S2-N8 [Data D-2.3, D-2.5] | split: read in row a and S2-G3, write in row a2 and S2-G3b after S2-N8 (OD-33) |
| C-8 | test index | part 1 in wave 1, "through the parser of contract 22" | `tags` and `id` lines are typed by contract 22 and implemented by S2-N4a (N wave 1) | the index types enter in row a2 and are closed by S2-G3b after S2-N4a. The explorer (S2-G5) waits for S2-G3b |
| C-9 | `Navigator` | row b of the contract package, implemented in part 2 (wave 3) | no N dependency | moved to row a and part 1: the explorer and the assembly of wave 2 call it |
| C-10 | `MarkKind::Hint` | four kinds | three severities, and `Hint` as [N OD-21] | the kit has four presentation styles and no severity (`MarkStyle`); the view maps whatever severities contract 14 has (OD-36 closed) |
| C-11 | when `hbs_view_source` part 1 starts | after S2-CGc, which waits for all N contracts | design 12: wave 1 | S2-CGc is cut in two rows and S2-CGb in three; the part-1 surface needs only S2-CGa and row a of S2-CGb (OD-37) |
| C-12 | package names | S2-L1, S2-D1 to S2-D3, S2-L3 of the parts | S2-N3 to S2-N9, S2-CX [N 7.2] | the N plan's names throughout |
| C-13 | contract number 48 | the shell's stage-2 contract (this plan) | the command line of `hbs_cli` [N OD-7] | not chosen here: the lead numbers both (OD-2) |
| C-14 | fixes per diagnostic | one fix, `Finding::fix` | `quick_fix -> Result<Vec<Fix>, FixRefusal>` [N 4 contract 22] | `Finding::fixes`; the quick-fix menu has one row per fix (5.3 item 10) |

## 3. Boundary with the N lane

What the G lane takes from the N-lane contracts of stage 2, by the names of the assembled N plan ([N 4], [N 8]; the detail is in the annexes [LANG], [Data], [Proto]). "Agreed" means the N plan holds it. "Asked" means the N plan does not hold it yet: the lead takes it into that contract's surface, or answers otherwise, before the named G unit starts (12 item 6).

### 3.1 By contract

| # | Contract | The G lane takes | State | Still asked | Used by |
|---|---|---|---|---|---|
| B-1 | 22 (`hbs_script`), 14 (`hbs_schema`) | `parse` with `Script::diagnostics` (`syntax`, `structure`) and `Script::indent_unit`; the typed tree with `LineId`, ranges, titles, `Id`, `Tags`; `tokens(document, script) -> Vec<Token>` with the closed `TokenClass`; `outline(script) -> Vec<OutlineItem>`; `quick_fix(document, script, diagnostic) -> Result<Vec<Fix>, FixRefusal>`; `EditOp::InsertUses` | agreed [N 4 contract 22, N 8 N-1]. Part G's token request is taken, so OD-31 is closed; skeleton from N part 1, bodies S2-N4a (tokens, outline, diagnostics) and S2-N4b (fixes) | (a) whether the tree lets a caller tell a test without a `tags` line from a test whose `tags` line is broken (4.3 item 12); if not, the index marks every test that holds a broken line as "tags unknown" | `Analysis`, the test index, `hbs_view_source` |
| B-2 | 13 (`hbs_text`) | one function on `TextBuffer` that moves a run of lines and keeps their ids | agreed if the lead answers [N OD-35] with (a) (= OD-9 a): N row a, S2-N3 | - | `Documents::move_lines` (row a2), `hbs_view_source` part 2 |
| B-3 | 23 (`hbs_files`, `hbs_bench`) | `parse_toml` with `Excerpt`; `patch_set_value`, `patch_insert_key`, `patch_remove_key`; `find_project`; `read_profile_chain`; `read_test_closure`; `kind_of` with `FileKind`; the decoders | agreed [N 4 contract 23, Data D-2.3]: part G's pattern table request is `hbs_files::kind_of`. Skeleton N part 2, bodies S2-N7 and S2-N8 | (a) whether the TOML tree gives comment ranges (TOML comment colour); (b) `FileKind` has no member for a `.toml` file of no named pattern (`settings.toml` opened as a document): without one such a file is `Other` and is drawn uncoloured; (c) **the app places**: one function of `hbs_files` that gives, for an executable path, the roaming and local `hbstudio\` folders (known-folder call) and the product and user pack places, in N part 2 and not only inside `hbs_cli` in wave 5 (OD-43); (d) the rule that finds the profile file of a name in a `duts` line, as one function both loaders call (OD-41) | `Settings`, `Project`, `Registries`, `Analysis` |
| B-4 | 26 (`hbs_catalog`, loader in `hbs_files`) | `RegistrySnapshot { generation, content, registry }`; `load_registry(places, project, states) -> RegistryParts`; `Registry::build(parts, product_units)`; `Registry::problems()`, `PackPart::problems`, `packs()` with `PackEntry::state`; `pack_of_type`; `CommandDef::help` | agreed and now read in full [Data D-4.1 to D-4.4, N 4 contract 26]. The workspace is the supplier of generations [Data D-4.2, N OD-49]. Static declarations of a pack are in the registry whatever its state [Data OD-D-34 a = N OD-4 a] | (a) where a caller that is not `hbs_cli` gets `product_units` (the workspace copies no table); (b) the state of a pack that `states` does not name: the document must say `Product` for the product place and `NotEnabled` for the others, never `Enabled`; (c) the decoder that turns `hbstudio.toml` into the `hbs_bench::Project` argument and its problem value | `Registries`, pack notes in the editor |
| B-5 | 25 (`hbs_plan`) | `build(&PlanInput { files, registry, dut, listed })` with `diagnostics()` and the source map; `complete(&CompletionInput) -> Vec<Candidate>` with `dut: Option<&DutProfile>`; the order of candidates and its reference table | agreed [N 4 contract 25, N OD-34 a]: OD-3 is closed as (a) and contract 25 owns the order and the one table (cut-10); body S2-N9a | (a) whether `build` runs without a DUT profile and what it then reports (OD-45); (b) a `Candidate` names the pack (or the type id) its member comes from, so that the menu can show a pack that is not enabled (OD-39); (c) the cut of [N OD-34] ("the last element says how many were left out") as a count beside the list, not as an element shaped like a candidate | `Analysis` parts 2 and 3 |
| B-6 | corpus of 22, 23, 24 | the example project `fixtures/s2/example/` (`hbstudio.toml`, `tests/boot.hbt`, `tests/s3_cycle.hbt` with tags, two profiles, the model, the project pack `acme.relay8`); the std pack, staged at `fixtures/s2/packs/std/` until S2-CX moves it to `packs/std/` [N 2 item 2]; the text-error file `fixtures/s2/errors/boot.hbt` | agreed; the folder name is settled (C-6) | - | the editor scenario, the registry tests |
| B-7 | 24 (`std` pack) | the `supply@1` type file through the registry | agreed. The G lane writes no completion table of its own (B-5) | - | - |
| B-8 | 29 (bundle B), 30 (`demo` pack) | nothing. No G crate of stage 2 starts an engine, reads a record or names a wire field | agreed [Proto 0.3] | - | - |

### 3.2 By time

| G unit | Needs merged on main |
|---|---|
| S2-CGa, S2-CGb row a, S2-CGc row c1 | nothing of the N lane beyond stage 1 (verified against the stage-1 exports of `hbs_files`: `parse_toml`, `TomlError`, the digests, `read_input`, `resolve_sibling`, `profile_name_of`; row a names no other N item) |
| S2-CGb row a2 | N part 1 and part 2 (contract 13 widened, 22, 23, 24, 26 as skeletons); S2-G3 (G-14); the answers to B-3 (b), (c) |
| S2-CGb row b | N part 3 (contract 25); S2-G3b (G-14); the answers to OD-32, 34, 39, 41, 45 and B-4 (a) to (c), B-5 (b), (c) |
| S2-CGc row c2 | S2-CGb row b; S2-G2 and S2-G7 (G-14) |
| S2-G1, S2-G2, S2-G3, S2-G4 | no N wave package |
| S2-G3b | row a2; S2-N3 (line move), S2-N4a (test index), S2-N8 (range patches, app places) |
| S2-G5, S2-G6 | S2-G3b |
| S2-G7 | S2-G2 to S2-G6; no N package of its own |
| S2-G8 | row b; S2-N4a, S2-N4b, S2-N6, S2-N7, S2-N8, S2-N9a (`complete`) |
| S2-G11 | S2-N9 (N9b) |

Design 12 puts `hbs_files` and the three G packages of wave 2 in the same wave. With C-7 and C-8 wave 2 gets an inner order: S2-N8, then S2-G3b, then S2-G5 and S2-G6, then S2-G7. S2-G4 is not held up; S2-G7 merges last.

### 3.3 What the N lane may assume of the G lane

- `hbs_workspace` builds `PlanInput::files` for the editor from `hbs_files::read_test_closure` [N 2 item 15] and the bytes OD-34 chooses; it adds no second resolution rule.
- No G crate defines a diagnostic kind, a keyword spelling, a unit, a type member, a file-name pattern, a pack place or the order of completion candidates. A G crate that shows one shows the N value's own text.
- G wave packages do not edit `fixtures/`, `packs/` or any N crate. A defect found in an N contract is a request in the report (AGENTS 10).
- G tests include N fixture files by literal path (8.2). S2-CX, which moves the std pack, adapts those include lists [N 7.2: "every crate whose fixtures embed a moved path"].

## 4. Contract 27: the whole workspace service (`hbs_workspace`, widens 45)

### 4.1 What it covers

Design 11: "문서, 판, 선택, 파일 IO, 파생 계획, 레지스트리 공급, 설정". `hbs_workspace.md` section 6 lists what contract 45 left to this contract; 13 maps every row. Dependencies the layer policy already allows and this contract starts to use: `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_files`; external: `serde`, `serde_json` (UI state file). Not used: `hbs_wire`, `hbs_record`, `hbs_debug`, and no `windows` call of its own (the known-folder call is `hbs_files`', OD-43). Every bound is a code constant of this crate (RS-5); the list is in 4.2.

### 4.2 Public surface (sketch; names are the contract author's to fix)

The surface enters in three rows (10.1): **row a** needs nothing of the N lane, **row a2** needs N part 2, **row b** needs N part 3. Each item below is marked with its row. Unless marked, every `Result`-returning function is a stub that returns its error enum's `NotInThisStage` in the skeleton. Value types, constructors with their own error variants, constants and the pure function `freshness` are real in the skeleton. Bodies without an error channel show the stub through their value (G-1): `Registries::state` returns `Unavailable { cause: RegistryUnavailable::NotInThisStage }`, `Analysis::snapshot` returns `None`, `ProjectSnapshot::index` returns `NotIndexed`.

```rust
// ---- documents (row a; widens contract 45; existing functions unchanged and working) ----
pub struct DiskVersion(/* the digest of the bytes found on disk, or "no file" */);        // real
pub enum SaveMode { IfUnchanged, Overwrite { seen: DiskVersion } }             // OD-13
pub struct Leftover { pub path: Arc<Path>, pub failure: IoFailure }           // OD-14
pub enum SaveError { UnknownDocument, InProgress, ChangedOnDisk { disk: DiskVersion },    // payload added
    Io { step: SaveStep, failure: IoFailure, leftover: Option<Leftover> } }    // one field added
pub struct CreateRequest(u64);
pub enum CreateError { NotAbsolute, NotInThisStage }                           // what can be refused without IO
pub enum CreateFailure { Exists, ParentMissing, AlreadyOpen(DocumentId), Io(IoFailure) }
pub enum ReloadError { UnknownDocument, Saving, NotInThisStage }
pub enum ChangeCause { Edit, Undo, Redo, Reload }                              // Reload added
pub enum DocumentEvent { /* as contract 45 */ Created { request: CreateRequest, id: DocumentId },
    CreateFailed { request: CreateRequest, path: Arc<Path>, failure: CreateFailure }, ReloadFailed { id: DocumentId, error: OpenError } }
impl Documents {
    pub fn create(&mut self, path: &Path, cx: &mut Context<Self>) -> Result<CreateRequest, CreateError>;   // answers by event, as `open` does (OD-12)
    pub fn save_with(&mut self, id: DocumentId, mode: SaveMode, cx: &mut Context<Self>) -> Result<Revision, SaveError>;
    pub fn reload(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<(), ReloadError>;
    pub fn writes_running(&self) -> usize;                                     // real; for the quit order (7.4 item 6)
    // row a2 (OD-9 a): the id-keeping move of contract 13, passed on; same refusals and events as `edit`
    pub fn move_lines(&mut self, id: DocumentId, base: Revision, lines: Range<u32>, by: i32, cx: &mut Context<Self>) -> /* as `edit` */;
}
// There is no `find(path)`: whether a path is an open document is known only after the background
// canonicalize of `open` (hbs_workspace.md 3.2); `open` answers `Opened` with the existing id.

// ---- project (row a) ----
pub struct ScanLimits { pub entries: usize, pub depth: u16 }
impl ScanLimits { pub const PRODUCT: ScanLimits = ScanLimits { entries: 50_000, depth: 64 }; }   // [ours], OD-23; code constants, not settings
pub enum EntryKind { Folder, File, Link }                                       // Link: a reparse point (junction, symbolic link); listed, never followed
pub enum EntryIssue { Unreadable(IoFailure), TooDeep { limit: u16 } }           // the entry stays in the list
pub struct ProjectEntry { pub path: Arc<Path> /* relative */, pub depth: u16, pub kind: EntryKind, pub issue: Option<EntryIssue> }
pub enum ScanState { Complete, Truncated { limit: usize } }
pub struct FileListItem { pub entry: u32, pub name: Arc<str>, pub folder: Arc<str> /* relative, `/` separators, may be empty */ }
pub enum SnapshotError { Order { index: usize }, Depth { index: usize }, TooMany }
pub struct ProjectSnapshot { /* private fields (G-14) */ }
impl ProjectSnapshot {
    pub fn new(root: Arc<Path>, generation: u64, entries: Vec<ProjectEntry>, scan: ScanState) -> Result<ProjectSnapshot, SnapshotError>;  // real: checks the contract order
    pub fn root(&self) -> &Arc<Path>;  pub fn generation(&self) -> u64;  pub fn entries(&self) -> &[ProjectEntry];  pub fn scan(&self) -> ScanState;
    pub fn files(&self) -> &Arc<[FileListItem]>;                                // every `File` entry, in entry order; built once per snapshot, off the foreground
    // row a2:
    pub fn kind(&self, entry: u32) -> FileKind;                                 // FileKind = re-export of hbs_files::FileKind; `Other` for folders and links
    pub fn index(&self, entry: u32) -> &FileIndex;
    pub fn unsaved(&self) -> &[u32];                                            // entries that are open documents with unsaved edits
}
pub enum ProjectState { NoFolder, Scanning { root: Arc<Path>, previous: Option<Arc<ProjectSnapshot>> },
    Ready(Arc<ProjectSnapshot>), Failed { root: Arc<Path>, failure: IoFailure } }
pub enum ProjectError { NotAbsolute, NoFolder, NotInThisStage }
pub enum ProjectEvent { Changed(Arc<ProjectState>), InputsChanged(u64) }
impl Project {
    pub fn new(documents: Entity<Documents>, limits: ScanLimits, cx: &mut Context<Self>) -> Self;   // the assembly passes ScanLimits::PRODUCT
    pub fn state(&self) -> Arc<ProjectState>;
    pub fn inputs(&self) -> u64;                                                // the workspace input generation (G-11)
    pub fn open_folder(&mut self, root: &Path, cx: &mut Context<Self>) -> Result<(), ProjectError>;
    pub fn rescan(&mut self, cx: &mut Context<Self>) -> Result<(), ProjectError>;
    pub fn close(&mut self, cx: &mut Context<Self>);
}
pub enum TestKey { Id(Arc<str>), Title(Arc<str>) }                              // row a; how design 6.7 names a test inside its file
// row a2: the test index
pub enum Tags { Known(Arc<[Arc<str>]>), Unknown }                               // Unknown: the tags could not be read (B-1 a); never shown as "no tags"
pub struct TestEntry { pub key: TestKey, pub title: Arc<str>, pub tags: Tags }
pub enum FileIndex { NotATest, NotIndexed, Tests(Arc<[TestEntry]>), Unreadable(OpenError) }   // made from the saved bytes (OD-30)

// ---- registry supply (row b) ----
pub struct PackPlaceInputs { pub product: Arc<Path>, pub user: Arc<Path> }      // from the one function of B-3 c; the project place comes from the open folder
pub enum ProjectFileProblem { Io(IoFailure), Decode(/* the findings of contract 23's decoder, with excerpt; not re-modelled */) }
pub enum ProjectFileState { NoFolder, NotFound, Read { path: Arc<Path> }, Problem { path: Arc<Path>, problem: ProjectFileProblem } }
pub enum RegistryUnavailable { Io(IoFailure), NotInThisStage }
pub enum RegistryState { Loading { previous: Option<hbs_catalog::RegistrySnapshot> },
    Ready { snapshot: hbs_catalog::RegistrySnapshot, project_file: ProjectFileState },
    Unavailable { cause: RegistryUnavailable } }
pub enum RegistryEvent { Changed(Arc<RegistryState>) }
impl Registries {
    pub fn new(places: PackPlaceInputs, project: Entity<Project>, documents: Entity<Documents>, cx: &mut Context<Self>) -> Self;
    pub fn state(&self) -> Arc<RegistryState>;  pub fn reload(&mut self, cx: &mut Context<Self>);
}
// Pack and load problems are read from `snapshot.registry.problems()` and `packs()` [Data D-4.1]; this crate defines no issue type of its own.

// ---- context (row a; design 2: "작업공간 상태") ----
pub enum Target { Simulation, Bench }
pub struct ContextSnapshot { pub generation: u64, pub dut: Option<Arc<Path>>, pub bench: Option<Arc<Path>>, pub target: Option<Target> }
impl WorkspaceContext { pub fn snapshot(&self) -> Arc<ContextSnapshot>;
    pub fn set(&mut self, dut: Option<Arc<Path>>, bench: Option<Arc<Path>>, target: Option<Target>, cx: &mut Context<Self>); }

// ---- analysis (row b) ----
pub struct AnalysisKey { pub document: DocumentId, pub revision: Revision,
    pub registry: Option<hbs_catalog::Generation>, pub inputs: u64, pub context: u64 }
pub struct Now { pub revision: Revision, pub registry: Option<hbs_catalog::Generation>, pub inputs: u64, pub context: u64 }
pub enum CheckLayer { Text, Registry, Bench }                                  // the three passes of design 6.10 and CHK-1; not `hbs_schema::Layer` (2.3)
#[non_exhaustive] pub enum LayerReason { NotThisKind, NoRegistry, RegistryLoading, ProjectFile /* it has a problem: RegistryState says which */,
    NoDutProfile, ProfileNotLoaded { name: Arc<str>, cause: /* value */ }, Failed(/* value */),
    NotInThisStage /* the Registry and Bench layers until S2-G11, which removes the variant */ }
pub enum LayerState { Done, Unavailable(LayerReason) }
pub enum TokenClass { Script(hbs_script::TokenClass), Toml(TomlTokenClass) }
pub enum TomlTokenClass { TableHeader, Key, Text, Number, Bool, Comment /* only if the tree gives comment ranges, B-3 a */ }
pub struct SourceToken { pub range: ByteRange, pub class: TokenClass }          // a language class, never a colour (2.3)
pub enum OutlineKind { Script(hbs_script::OutlineKind), Table }
pub struct OutlineEntry { pub kind: OutlineKind, pub title: Option<Arc<str>>, pub line: LineId,
    pub range: ByteRange /* of that line in key.revision; entries ascend by it */, pub depth: u16, pub test: Option<TestKey> }
pub struct Finding { pub diagnostic: hbs_schema::Diagnostic, pub fixes: Arc<[hbs_script::Fix]> /* against key.revision */,
    pub refusal: Option<hbs_script::FixRefusal> /* any refusal other than "no fix": shown, never dropped */ }
pub struct AnalysisInput { pub path: Arc<Path>, pub digest: /* file digest */ }  // a file read beside the document (OD-34)
pub struct PackNote { pub pack: Arc<str>, pub state: hbs_catalog::PackState }   // a selected pack whose state is not Product or Enabled and whose declarations this document uses
pub struct DocumentAnalysis { pub key: AnalysisKey, pub kind: FileKind,
    pub script: Option<Arc<hbs_script::Script>> /* the parse the forms of stage 3 patch against (PF-1) */,
    pub tokens: Arc<[SourceToken]>, pub outline: Arc<[OutlineEntry]>, pub indent_unit: Option<usize>,
    pub findings: Arc<[Finding]>, pub layers: [LayerState; 3] /* indexed by CheckLayer */,
    pub inputs: Arc<[AnalysisInput]>, pub pack_notes: Arc<[PackNote]>, pub plan: Option<Arc<hbs_plan::Plan>> }
pub enum Freshness { Current, Stale }                                          // 현재 / 낡음
pub fn freshness(of: &AnalysisKey, now: &Now) -> [Freshness; 3];               // real; per CheckLayer (4.3 item 19)
pub struct CompletionRequest(u64);
pub struct CompletionItem { pub label: Arc<str>, pub detail: Option<Arc<str>>, pub help: Option<Arc<str>>, pub kind: hbs_plan::CandidateKind,
    pub pack: Option<PackNote> /* set when the member's pack is not enabled; B-5 b */, pub patches: Arc<[Patch]> /* against `revision` */ }
pub struct CompletionList { pub request: CompletionRequest, pub revision: Revision, pub registry: Option<hbs_catalog::Generation>,
    pub replace: ByteRange, pub items: Arc<[CompletionItem]>, pub left_out: usize }
pub const COMPLETION_ITEMS_MAX: usize = 200;                                   // [ours]
pub const ANALYSES_RUNNING_MAX: usize = 2;                                     // [ours]; background analyses at one time, all documents together
pub enum AnalysisError { UnknownDocument, StaleBase { base: Revision, current: Revision }, Unavailable(LayerReason), NotInThisStage }
pub enum AnalysisEvent { Updated { id: DocumentId, analysis: Arc<DocumentAnalysis> }, Stale { id: DocumentId },
    UnsavedInputs { id: DocumentId, paths: Arc<[Arc<Path>]> }, Completions(Arc<CompletionList>) }
impl Analysis {
    pub fn new(documents: Entity<Documents>, project: Entity<Project>, registries: Entity<Registries>, context: Entity<WorkspaceContext>, cx: &mut Context<Self>) -> Self;
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentAnalysis>>;   // None: not analysed yet (not "nothing found")
    pub fn now(&self, id: DocumentId) -> Option<Now>;                            // what `freshness` compares against
    pub fn unsaved_inputs(&self, id: DocumentId) -> Arc<[Arc<Path>]>;            // inputs of the published analysis that are open with unsaved edits
    pub fn complete(&mut self, id: DocumentId, base: Revision, offset: usize, cx: &mut Context<Self>) -> Result<CompletionRequest, AnalysisError>;
}

// ---- shared selection and navigation (row a) ----
pub struct ViewTag(u32);                                                        // issued by Navigator::new_tag, never chosen by a view
pub struct SelectionSnapshot { pub document: DocumentId, pub line: LineId, pub range: Option<ByteRange>, pub revision: Revision, pub by: ViewTag }
pub enum NavTarget { Start, Line(LineId), Range { range: ByteRange, revision: Option<Revision> }, Test(TestKey) }
pub struct NavRequest { pub path: Arc<Path>, pub target: NavTarget }
pub enum NavigatorEvent { SelectionChanged(Arc<SelectionSnapshot>), Requested(NavRequest) }
impl Navigator { pub fn new_tag(&mut self) -> ViewTag;  pub fn selection(&self) -> Option<Arc<SelectionSnapshot>>;
    pub fn select(&mut self, selection: SelectionSnapshot, cx: &mut Context<Self>);
    pub fn go_to(&mut self, request: NavRequest, cx: &mut Context<Self>); }

// ---- settings (row a: read; row a2: write) ----
pub struct AppFolders { pub roaming: Arc<Path>, pub local: Arc<Path> }          // the `hbstudio\` folders of ST-6; a plain value (tests give scratch folders)
pub enum FolderError { Unavailable { os_code: i32 } }
// row a2: pub struct AppPlaces { pub folders: Result<AppFolders, FolderError>, pub packs: PackPlaceInputs }
//         pub fn app_places(executable: &Path) -> AppPlaces;   // a pass-through of the one hbs_files function (B-3 c, OD-43); no second known-folder call
pub const SETTINGS_FILE: &str = "settings.toml";  pub const UI_STATE_FILE: &str = "ui-state.json";   // OD-16
pub const SETTINGS_MAX_BYTES: usize = 1 << 20;  pub const UI_STATE_MAX_BYTES: usize = 1 << 20;  pub const SESSION_TABS_MAX: usize = 64;   // [ours]
pub enum SettingKey { ClaudePath, CodexNodePath, CodexEntryPath, CopilotPath, ThemeMode, UiFontSize, ContentFontSize, CodexCliPath } // rows 2 to 9
pub const SETTING_KEYS: [(SettingKey, &str /* file key */, u8 /* row of quality-rules 2 */); 8];
pub const UI_FONT_DEFAULT: u32 = 16; pub const CONTENT_FONT_DEFAULT: u32 = 15; pub const FONT_PX_MIN: u32; pub const FONT_PX_MAX: u32; // = the kit's FontSize range
pub enum ThemeModeSetting { System, Light, Dark }
pub enum SettingValue { Mode(ThemeModeSetting), Px(u32), Path(Arc<str>) }
pub enum SettingFault { WrongType, OutOfRange { min: u32, max: u32 }, UnknownWord, NotAbsolutePath }
pub enum SettingState { Unset, Set(SettingValue), Invalid { raw: Arc<str>, fault: SettingFault },
    Unknown /* the file was not read yet, or could not be read or decoded: what the user wrote is not known */ }
pub enum WriteRefusal { Io(IoFailure), ChangedOnDisk, Patch(/* hbs_files::PatchError; row a2 */) }
pub enum Stored { Yes, Writing, No(WriteRefusal) }                              // per key: is the shown value the file's
pub enum PathReason { Empty, Missing, NotAFile, Io(IoFailure), SettingError }
pub enum PathUse { NotAPathKey, NotChecked, Usable, Unavailable(PathReason) }
pub struct BrokenFile { /* private. row a: range() -> Option<ByteRange>, detail() -> &str (the parser's text, outside equality). row a2: excerpt() -> Option<(u32 line, u32 column, &str text)> by contract 23's rule */ }
pub enum SettingsFile { NoFolder(FolderError), NotRead, Missing, Read, Broken(BrokenFile), Unreadable(IoFailure), TooLarge { size: u64, limit: u64 } }
pub struct UnknownSetting { pub key: Arc<str>, pub raw: Arc<str> }
pub struct SettingsSnapshot { pub file: SettingsFile, pub changed_on_disk: bool, pub values: [SettingState; 8], pub stored: [Stored; 8],
    pub paths: [PathUse; 8], pub unknown: Arc<[UnknownSetting]> }
pub enum SettingsEvent { Changed(Arc<SettingsSnapshot>) }
impl Settings { pub fn new(folders: Result<AppFolders, FolderError>, cx: &mut Context<Self>) -> Self;  pub fn snapshot(&self) -> Arc<SettingsSnapshot>;
    pub fn reload(&mut self, cx: &mut Context<Self>); }
// row a2:
pub enum SettingsError { FileNotUsable, Invalid(SettingFault), WrongKind, NotInThisStage }
impl Settings { pub fn set(&mut self, key: SettingKey, value: SettingValue, cx: &mut Context<Self>) -> Result<(), SettingsError>;
    pub fn reset(&mut self, key: SettingKey, cx: &mut Context<Self>) -> Result<(), SettingsError>; }

// ---- UI state (row a) ----
pub const UI_STATE_VERSION: u32 = 1;  pub const RECENT_FOLDERS_MAX: usize = 10;  // [ours]
pub struct SessionState { pub folder: Arc<Path>, pub open: Vec<Arc<Path>> /* at most SESSION_TABS_MAX */, pub active: Option<Arc<Path>> }
pub struct UiState { pub layout: Option<String /* the shell's own text, opaque here */>, pub layout_rejected: Option<String> /* a text the shell refused, kept (item 36) */,
    pub recent_folders: Vec<Arc<Path>>, pub session: Option<SessionState> }
pub enum UiStateLoad { NoFolder(FolderError), Missing, Loaded(UiState), Rejected { kept_as: Option<Arc<Path>>, reason: UiStateFault }, Unreadable(IoFailure) }
pub enum UiStateEvent { Loaded(Arc<UiStateLoad>), Saved, SaveFailed(IoFailure), SaveRefused /* nothing is written in this process (item 35) */ }
impl UiStateStore {                                                             // a gpui entity (G-10), EventEmitter<UiStateEvent>
    pub fn new(folders: Result<AppFolders, FolderError>, cx: &mut Context<Self>) -> Self;
    pub fn load(&mut self, cx: &mut Context<Self>);                             // once at start; reads on the background executor; answers `Loaded`
    pub fn save(&mut self, state: UiState, cx: &mut Context<Self>);             // one write at a time, the newest state waits; each write answers Saved, SaveFailed or SaveRefused
    pub fn idle(&self) -> bool;                                                 // no write runs and none waits
}
```

### 4.3 Behaviour the description document must state

**Documents (additions).**

1. `create(path)`: refused at once only when the path is not absolute. Everything that needs the disk (the parent folder exists, no file is there, no open document is the same file under the canonicalize rule of contract 45) is checked on the background executor, and the answer is `Created` or `CreateFailed` (PF-3). The result is an open document with empty text bound to that path. Nothing is written. It is `dirty` until its first successful save, because no bytes were ever read from or written to the file (the rule of [ux 3] read for a file that does not exist; the document states this reading). A created document has **no baseline**: at its first save any file found at the path is `ChangedOnDisk`, also an empty one; with no file the save writes it anew. [OD-12]
2. `save(id)` keeps its meaning (`IfUnchanged`). A save refused because the disk differs answers `ChangedOnDisk { disk }` with the version it found. `save_with(id, Overwrite { seen })` replaces the file only if the disk still holds `seen`, the version the user was asked about; if the disk changed again it refuses with `ChangedOnDisk` and the new version, and the question is asked again. Nothing is ever replaced that the user was not shown ([ux 4.7]: "조용히 덮어쓰지 않는다"). It is called only after the user chose `덮어쓰기` (7.4).
3. `reload(id)`: reads the file on the background executor under the open rules (size limit first, then UTF-8). On success the buffer becomes those bytes as **one history step** with cause `Reload`: the user can undo back to the text from before for as long as the document stays open. The document is then not dirty. On failure `ReloadFailed` is emitted and nothing changes. Refused while a save runs. A reload is never a save: a caller that waits for "saved" must not read "not dirty" as its answer (6.3 item 6). [OD-13]
4. A failed save that also fails to remove its temporary file reports both causes: `Io { step, failure, leftover: Some(Leftover { path, failure }) }`. `leftover` is `None` when the temporary file was removed or never created. Tests: `leftover: None` is asserted for each failing step. Whether a windowless test can make the removal fail without a seam in the service is probed by row a (9 check 5); if it cannot, the document says that `Some` is not covered by a test and why, as stage 1 did for the full disk [CG 11]. [OD-14, CG 11.1]
5. Still true and restated: no file watching, no re-reading without a request, no hidden save (I9); a save writes the document's bytes unchanged. `writes_running()` counts saves whose result event has not been emitted yet.
6. `move_lines` (row a2, OD-9 a) passes the id-keeping move of contract 13 on: one history step, the moved lines keep their `LineId`s, the bytes equal those of the same move made as a plain edit.

**Project.**

7. `open_folder` replaces the open project; the state becomes `Scanning` at once and `Ready` or `Failed` when the scan ends. The walk and the building of the snapshot (order, file list) run on the background executor; only the finished `Arc` is set on the foreground. One scan runs at a time: a second `open_folder` or `rescan` sets a cancel flag that the walk checks at every entry and starts after the first has stopped; requests made meanwhile collapse into one. While `Scanning`, `previous` is the last snapshot of the same root (a rescan), else `None`; a consumer shows `찾는 중`, never "no folder" or "no match" (FB-5). Entries are in one fixed order: depth first, in each folder the folders first, then links, then files, each group ordered by name compared as lower-cased Unicode scalar values, ties by the original bytes [ours].
8. Which entries are listed: every folder, link and file under the root, except folders whose name starts with `.` and the folders named `target` and `runs` at any depth [ours, OD-23]. A reparse point (junction, symbolic link) is listed as `Link` and never followed, so a link to an ancestor cannot repeat a subtree and a link to another drive scans nothing outside the folder; opening a `Link` entry that is a file is the document service's business. The walk is iterative (no recursion on the thread's stack); a folder deeper than `limits.depth` is listed with `TooDeep` and not entered. A folder that cannot be listed stays in the snapshot with `Unreadable`; it is not dropped (AGENTS 2.2).
9. The **workspace input generation** `inputs()` rises on every `DocumentEvent::Saved` of any document, at the end of every scan and when the folder changes or closes; `InputsChanged` is emitted. It is what derived values use to notice that a file they read from disk may have changed (G-11). It is a counter, never compared with another counter.
10. More than `limits.entries` entries: the scan stops, `scan = Truncated { limit }`, and every consumer shows that the list is incomplete. It is never shown as the whole project.
11. File kinds (row a2): `kind(entry)` is `hbs_files::kind_of` of the entry's path and nothing else. This crate holds no pattern of its own; nothing is inferred from other parts of a name (AGENTS 2.1).
12. The test index (row a2) is made from the **saved bytes** of each `Test` file through the parser of contract 22: title, key and tags of each test. A file over `DOCUMENT_MAX_BYTES` or not UTF-8 is `Unreadable(error)`; a file that is not a test is `NotATest`; a test file not read yet is `NotIndexed`. Syntax errors do not make a file unreadable: tests the parser can still name are listed, and a test whose tags could not be read has `Tags::Unknown` (B-1 a decides how that is recognised). The index of a file is rebuilt when `Documents` reports `Saved` for it and on `rescan`; only that file's entry is rebuilt, on the background executor. [OD-30]
13. There is no file watching (`dependencies.md` 4). A change made by another program appears after `rescan` (the command `프로젝트: 새로 고침`). The service rescans by itself after `Created` and after the first save of a created document.
14. `files()` is the list a finder shows: every `File` entry with its name and its folder, in entry order (which entries a finder lists is this rule, not the assembly's). `unsaved()` (row a2) names the entries that are open documents with unsaved edits; it changes when a document's dirty flag flips, and index rows of such a file are rows of the saved bytes, which a consumer must say (7.2 item 2).

**Registry supply (row b).**

15. Inputs: the three pack places of [Data D-2.3]. Product and user come from `PackPlaceInputs`. The project place is `<P>\.hbstudio\packs`, where `P` is the folder `hbs_files::find_project(root)` returns for the open root: it may be an ancestor of the root. `hbstudio.toml` of `P` is decoded by contract 23's decoder into the `hbs_bench::Project` that `load_registry` takes. Discovery, reading, digests and loading are `hbs_files::load_registry`, then `Registry::build(parts, product_units)` (B-4 a), all on the background executor; one load runs at a time and requests made meanwhile collapse into one. `hbs_workspace` adds no rule of its own to what a pack or a type is. No process is started and no pack code runs (PF-5).
16. **Pack states.** Stage 2 has no trust record (`hbs_machine_store` is stage 3), so the workspace passes an empty `states`. By [Data D-4.2] and [N OD-4] a selected pack contributes its types, units and group commands whatever its state, and the state is carried. A pack that `states` does not name is `Product` in the product place and `NotEnabled` elsewhere (B-4 b); it is never shown or treated as `Enabled`. Every surface that shows a declaration of a pack whose state is not `Product` or `Enabled` shows that state beside it: completion items (`CompletionItem::pack`), the diagnostics strip of the source view (`DocumentAnalysis::pack_notes`). That design 6.9 words `unresolved` as "허용된 팩 가운데 … 주는 것이 없다" while such a line resolves here is OD-39.
17. **Problems and the project file.** A pack whose manifest or type file fails to load is in `registry.problems()` and `PackPart::problems` with file, position and excerpt (ER-2); the other packs still load; names only that pack provides stay unresolved lines (I4). `project_file` says what was found: `NoFolder`, `NotFound` (a value, not an error: the registry then holds the product and user places only), `Read`, or `Problem` when `hbstudio.toml` exists but cannot be read or decoded. With `Problem` the registry is built from the product and user places only, **and no document of that folder is bound against it**: its `Registry` and `Bench` layers are `Unavailable(ProjectFile)` and completion answers `Unavailable(ProjectFile)`, because binding against unpinned versions would tie tests to whatever is found (design 4, I6). The registry is rebuilt on `reload`, when a folder is opened, closed or rescanned, and on `Saved` of `hbstudio.toml` or of a file under a pack place. A rebuild gets a **new generation only when its content digest differs** from the published one ([Data D-4.4] `registry_content_digest`) or `project_file` changed; a rescan that finds the same packs publishes nothing.

**Analysis (row b).**

18. **Scheduling and bounds.** For each open document the service keeps at most one published `DocumentAnalysis`, at most one analysis running and one waiting; a newer key replaces the waiting one. At most `ANALYSES_RUNNING_MAX` analyses run at a time over all documents; the others wait, the document changed last first. gpui does not stop a running closure, so the bound is on what is started, not on what is dropped. The files beside the document (item 22) are read when `inputs` changes, not on every keystroke: a keystroke re-parses and re-binds from bytes the service already holds. `complete` uses the parse of its base revision that is published or running; it starts no second parse of the same revision.
19. **Key, publication, freshness.** A result is published only if the document's revision at that moment equals `key.revision`; otherwise it is dropped. `freshness(key, now)` answers per layer: `Text` (tokens, outline, text findings, fixes) is `Current` when the revision matches; `Registry` also needs the registry generation and `inputs` to match; `Bench` also the context generation. So a rescan or a context change does not mute the text marks. Whenever something a published key depends on changes (the revision, the registry generation, `inputs`, the context), the service emits `Stale { id }` at once, before any recomputation and also when the recomputation later fails; `now(id)` gives the values to compare. `snapshot(id)` is `None` until the first analysis of the document was published: "not analysed yet", which a consumer shows as `찾는 중`, never as an empty outline or "no problems".
20. `layers[i]` says whether that layer ran. `Unavailable(reason)` means no finding of that layer is in `findings`; a consumer must show the reason and must not show "no problems" for it (AGENTS 2.6). Reasons: `NotThisKind` (a TOML file has no registry layer), `NoRegistry`, `RegistryLoading`, `ProjectFile` (item 17), `NoDutProfile` (the bench layer needs a DUT profile in the context; stage 2 has no picker, so in the app this layer is `Unavailable(NoDutProfile)` unless a test sets the context), `ProfileNotLoaded` (item 22), and `NotInThisStage` for the `Registry` and `Bench` layers until S2-G11 (G-1: the stub is visible as the reason, it is not dressed as another one).
21. By kind: `Test` -> `hbs_script::parse` gives the `Text` pass (diagnostics of `hbs_schema::Layer` `syntax` and `structure`), `script`, `indent_unit`; `hbs_script::tokens` gives the tokens; `hbs_script::outline` gives the outline, to which the service adds each line's byte range (one pass with a map from `LineId`, on the background) and the `TestKey` of test entries (`Id` if the test has one, else its title, as written); contract 25's `build` gives the `Registry` and `Bench` passes and the plan (part 3; OD-45). TOML kinds -> `hbs_files::parse_toml` and the decoder of that kind (contract 23); tokens from the tree's ranges; outline = tables. `Other` -> tokens empty, all layers `Unavailable(NotThisKind)`. `Finding::fixes` is filled on the background by asking `hbs_script::quick_fix` for each diagnostic of the `Text` pass: `FixRefusal::NoFix` gives no fix and no refusal; any other refusal (`NotOfThisDocument`, a later variant) is kept in `refusal` and shown by the consumer as a notice, because it is an internal mismatch and not "no fix" (ER-4). Diagnostics of other passes have no fix function in stage 2.
22. **Files beside the document** (part 3). The import closure comes from `hbs_files::read_test_closure`, the profile chain of the context's DUT profile from `read_profile_chain`, the procedure file from `read_input`: the saved bytes on disk (OD-34 a). `inputs` of the analysis lists each file read with its digest. `PlanInput::listed` holds **every** profile a `duts` line names, found by the rule of OD-41; a listed profile that could not be found or read makes the `Bench` layer `Unavailable(ProfileNotLoaded { name, cause })`, never `Done` and never a `dut-profile-unknown` finding against the user's test. When an input file is an open document with unsaved edits, the analysis was made from bytes the user no longer sees: `unsaved_inputs(id)` names those files, `UnsavedInputs` is emitted when the set changes, and the consumer shows it (5.3 item 8). The limit is shown, not only documented.
23. `complete(id, base, offset)`: `base` must be the current revision (`StaleBase` otherwise); with no usable registry it answers `Unavailable(reason)`. The candidates are those of `hbs_plan::complete` for the document, its parse, the offset, the registry and the context's resolved profile (or none), **in that function's order**: contract 25 owns the rule and its one reference table (B-5); this crate reorders and filters nothing. So where roles come from is contract 25's rule too: `uses` lines and the resolved profile, never a type name (AGENTS 2.1; with no profile only `uses` roles). The service maps each candidate to a `CompletionItem` (help `None` = "제공 안 됨"; `pack` from B-5 b), keeps the first `COMPLETION_ITEMS_MAX`, and reports the rest as `left_out` together with what contract 25 itself cut (B-5 c). The list arrives as `Completions` with its `revision` and registry generation; a consumer drops a list whose revision or registry generation is not the current one. A candidate that needs a `uses` line carries that patch; the consumer applies all patches as one history step.
24. `plan` is `Some` only when all three layers ran. A plan is never published for a document with an unresolved line as runnable; that distinction is contract 25's (`Plan` vs `RunnablePlan`), not repeated here.

**Shared selection and navigation.**

25. `Navigator` holds one selection for the whole workspace: document, line (by `LineId`, stable across edits, I2), optional byte range with the revision it was measured in, and the tag of the view that set it. Tags come from `new_tag`, one per view instance, so two views of one kind never ignore each other's selection. A view that receives `SelectionChanged` with its own tag ignores it. A consumer that finds `revision` older than its text uses only the `LineId`.
26. `go_to` emits `Requested`. The assembly opens or activates the document and calls the view's reveal method (5.3). `Start`, `Line` and `Range` need no analysis (`Range` with a revision that is not the view's current one reveals the line of its start if the view can map it, else reports it; the problems and results views of stage 3 use it). `Test(key)` is resolved by the view against a **current** analysis, because (file, title or id) is how design 6.7 names a test and it survives unsaved edits; until one exists the reveal waits (5.3 item 12). The document always opens.
27. Caret after undo and redo stays as [ux 4.2] (GD-12 a): the shared selection is not stored with history steps. Named here so that the stage-1 note "can replace then" is closed: not replaced in stage 2.

**Context.**

28. `WorkspaceContext` holds the chosen DUT profile, bench and target, each optional ("not chosen" is a value, not a default). Every `set` raises the generation. Stage 2 has no screen that sets it (the pickers are stage 4, [ux 2.1]); tests set it.

**Settings.**

29. One text file `settings.toml` in the roaming folder [OD-16], one layer (defaults and the user's file, ST table). It is read on the background executor at start and on `reload` (when the settings screen opens, and after the file was saved as a document); never polled (PF-4). Until the first read ends, `file = NotRead` and every value is `Unknown`. A file over `SETTINGS_MAX_BYTES` is `TooLarge` and is not parsed.
30. **A file that cannot be used.** `Broken` (TOML syntax error, duplicate key; with range and, from row a2, line, column and excerpt by contract 23's rule; the parser's message is shown and is outside equality), `Unreadable(failure)` (the file exists and cannot be read: locked, no permission), `TooLarge`, `NoFolder` (the known-folder call failed). In all four every value is `Unknown`, not `Unset`: what the user wrote is not known, so no default is presented as the user's choice, and a path key is `Unavailable(SettingError)`, never `Unavailable(Empty)` (ST-6, FB-5). `set` and `reset` return `FileNotUsable` and write nothing until a `reload` reads a well-formed file. `Missing` is only "the folder was listed and holds no such file".
31. A value of the wrong type, an unknown mode word, a font size outside the range: `Invalid { raw, fault }`. For the three appearance keys the consumer draws with the default of the ST table and keeps showing raw value, reason and that the default is in use (the one written exception of FB), in the settings screen and in the status bar, until it is fixed. For a path key the use is `Unavailable(SettingError)`. An invalid value is never rewritten by the service on its own.
32. A key that is not one of the eight is kept and listed in `unknown` (shown as `이 버전이 모르는 설정`).
33. `paths[k]`: `NotAPathKey` for the appearance keys; for a path key `NotChecked` until its one metadata query (made on the background executor after each read and after `set`, not polled) has answered, then `Unavailable(Empty)` when unset, `Missing`, `NotAFile` or `Io`, else `Usable`. Nothing is searched on PATH and nothing is started (ST table). Whether the file is the right program is unknown and not claimed.
34. **Writes (row a2).** `set` and `reset` change exactly the bytes of that key's value (or add or remove that one line) through `patch_set_value`, `patch_insert_key` and `patch_remove_key` of contract 23; comments, order and unknown keys keep their bytes (I1). The snapshot shows the new value at once with `stored[k] = Writing`. One writer per file: one write runs at a time and the others wait **in call order**, so an older value never lands after a newer one. Each write, on the background executor: read the file; if its bytes differ from the bytes this service last read or wrote, write nothing, set `changed_on_disk` and `stored[k] = No(ChangedOnDisk)` for this and every waiting write (the user reloads; the screen offers it); else apply the patch to those bytes and write with the temporary-file and replace steps of contract 45's `disk.rs` (a crash leaves the old file or the new one, never a cut one), then `stored[k] = Yes`. A failed write is `stored[k] = No(Io(..))`; the snapshot keeps the value and the screen says it is not stored. A later successful write of another key does not clear it: "not stored" is per key. A `PatchError` (a key written in a construct the functions do not rewrite) is `No(Patch(..))` and nothing is written. So neither the settings screen nor the same file edited as a document replaces bytes it did not read (ST-6, [ux 4.7]; OD-38). While another value of the file is `Invalid`, a write of a different key leaves the invalid bytes untouched; that this is not "overwriting the file" in the sense of [ux 11] is the reading of OD-42.

**UI state.**

35. One JSON file `ui-state.json` in the local folder with a `version` member, decoded into typed structs that refuse unknown and repeated members (9 check 9), at most `UI_STATE_MAX_BYTES`. Holds: the shell's layout text (opaque), recent folders (most recent first, at most `RECENT_FOLDERS_MAX`, a folder once), and the session (folder, open document paths in tab order, at most `SESSION_TABS_MAX`, active path). Never unsaved text ([ux 2.1.1]). `load` reads on the background executor and answers `Loaded`. A file with an unknown version, repeated members, a wrong shape or too many bytes is not loaded and not overwritten in place: it is renamed to `ui-state.rejected-<n>.json` beside it and the answer is `Rejected { kept_as, reason }`; if the rename fails, `kept_as` is `None`. A file that cannot be read is `Unreadable`. After `Rejected` without `kept_as`, after `Unreadable` and after `NoFolder`, `save` writes nothing in this process and answers `SaveRefused` (the original stays). Otherwise writes are serialized (one at a time, the newest state waits and replaces an older waiting one), use the temporary-file and replace steps, and each answers `Saved` or `SaveFailed`. The assembly shows every outcome other than `Missing`, `Loaded` and `Saved` as a notice. [ours, part of OD-18]
36. `layout_rejected`: when the shell refuses the layout text of a loaded file (6.3 item 11), the assembly puts that text here unchanged and it is written back with every save. The refused text is thereby kept, not replaced by the default layout that the app then uses ([hbs_shell.md] layout section: "실패한 입력을 버린 것으로 다루지 않는다"). It is shown once, at the start that refused it.

### 4.4 What callers must not assume

- That an entity calls `notify`: `cx.observe` on a service never fires (OD-15). Subscribe to its events.
- That `Project` or `Documents` notices changes made by other programs.
- That empty `findings` means a clean document: read `layers`. That `Analysis::snapshot` returning `None` means "nothing found": it means "not analysed yet".
- That a `CompletionList`, an `AnalysisEvent` or a `SelectionSnapshot` is about the current revision: compare. That an analysis is current because no `Updated` came: listen to `Stale`.
- That `ProjectSnapshot::entries` is the whole folder: read `scan`. That `NoFolder` and `Scanning` are the same. That a `Link` was followed.
- That a path given to `open` or `create` is the path of the document, or that two spellings give two documents: the id decides.
- That a `Usable` path is a working agent; that `Unset` and `Unknown` are the same; that a shown value is in the file: read `stored`.
- That `create` wrote a file, that `reload` discards history or counts as a save, that `Overwrite` replaces a version nobody was asked about.
- That a pack in the registry is enabled, or that a registry built while the project file has a problem may be bound against.
- That the session's paths still exist at the next start.
- That `AppFolders` values may be logged or put into fixtures (they are private values, AGENTS 4).

### 4.5 Fixtures and case lists

Contract fixtures (hand-made, `crates\hbs_workspace\src\fixtures\`), kept because another crate reads them (G-15):

| Module | Row | Content | Read by |
|---|---|---|---|
| `project.rs` | a | `PROJECT_FILES: [(&str /* relative path */, &[u8])]` for a small invented project (Hangul and a space in one folder name, a dot folder, a `target` folder, an empty folder, two `.hbt` files, one of them with `id` and `tags` lines); `snapshot_small()` built with `ProjectSnapshot::new` | `hbs_workspace`, `hbs_view_explorer`, `hbstudio` |
| `settings.rs` | a | settings texts as byte strings (all eight keys; comments and an unknown key; invalid mode word; font size out of range; duplicate key; syntax error), each with its hand-written `SettingsSnapshot` in which the parser's message and, in row a, the position are outside the comparison | `hbs_workspace`, `hbs_view_settings`, `hbstudio` |
| `settings.rs` | a2 | `set_cases()`: (text before, key, value, text after) with the exact bytes after, written from the patch rules of `hbs_files.md` (value token, where a new line goes, the file's line break, whole-line removal, string escapes), CRLF and no-final-newline cases included; the expected line, column and excerpt of the two broken texts | `hbs_workspace`, `hbs_view_settings` |
| `analysis.rs` | b | `analysis_example()`: hand-built `DocumentAnalysis` values for the stage-2 example test (tokens, outline with ranges and test keys, two findings, one with a fix), in four variants: all layers done; `Registry` and `Bench` unavailable with each reason; a pack note; unsaved inputs | `hbs_workspace`, `hbs_view_source` |

There is no completion table here (contract 25 owns it) and no registry fixture (the registry tests read the N lane's pack files and `hbs_catalog::fixtures`).

Case lists that `hbs_workspace.md` must carry, written as tests by the wave packages (G-15). Each names the input class and the outcome in words:

- **Project scan (S2-G3):** the order rule with Hangul, a space, upper and lower case and a tie; dot, `target` and `runs` folders; an empty folder; an unreadable folder; a link to an ancestor and a link to a file (not followed; test means 9 check 6); the entry bound and the depth bound with small `ScanLimits`; a second request while one scan runs; the `Scanning` state with and without `previous`.
- **Documents (S2-G3):** create (each `CreateFailure`; dirty until saved; a file that appears before the first save); reload (bytes, dirty flag, undo back, refused while saving, failure); `ChangedOnDisk` with its version; overwrite of the seen version; overwrite refused when the disk changed again; each failing save step with `leftover: None`; a path with Hangul and a space; BOM, CRLF, mixed endings, no final newline, a non-UTF-8 file, a file of `DOCUMENT_MAX_BYTES + 1` bytes described by length.
- **Settings read (S2-G3), UI state (S2-G3):** every `SettingsFile` state with its values; the three JSON texts (valid version 1, unknown version, repeated member) and an oversized one; two quick saves end with the later state on disk; `SaveRefused`.
- **Index and writes (S2-G3b):** tests with `id`, with tags, without tags, with unreadable tags; a file with a syntax error; a file that is not UTF-8; a tab at a line head, full-width spaces and curly quotes, merge-conflict markers, comments (TS-3); `set_cases()`; two `set` calls in a row; a file changed between read and write; a failed write followed by a successful write of another key.
- **Registry and analysis (S2-G8, S2-G11):** the staged std pack alone; with the example project's pack; a broken manifest; a project file that does not decode; a folder opened below the project folder; an unchanged rescan; the freshness table (every single input changed, per layer); an older result dropped; `Stale` on each kind of input change; a listed profile that is missing.

Byte properties (BOM, CRLF, the non-UTF-8 file) have their own tests (TS-8). No fixture holds a real path, user name or folder of this PC.

### 4.6 Tests of the contract package

Skeleton compiles with and without `fixtures`; every real function and constant is tested (`freshness` by a table written in the test, `ProjectSnapshot::new` refusals, `SETTING_KEYS` against the table of `quality-rules.md` 2 read with `include_str!`: eight rows, numbers 2 to 9, defaults 16 and 15); every fixture is checked for its stated properties; every stub returns `NotInThisStage` (`tests\surface\`); the stage-1 tests of contract 45 pass unchanged except the ones G-13 names.

### 4.7 What the wave packages close

S2-G3 (part 1, row a): documents additions, `Project` scan, `WorkspaceContext`, `Navigator`, `Settings` read, `UiStateStore`. S2-G3b (part 1b, row a2): file kinds, the test index, `unsaved`, `Settings::set` and `reset`, `move_lines`, `app_places`. S2-G8 (part 2, row b): `Registries`, `Analysis` with the `Text` pass, fixes and completion; the `Registry` and `Bench` layers answer `Unavailable(NotInThisStage)`. S2-G11 (part 3): the `Registry` and `Bench` passes, `plan`, the files beside the document; it removes `LayerReason::NotInThisStage`. Each removes the stub variants of the enums it closes; the last one leaves no marker in the crate.

## 5. Contract 28: the rest of the editor minimum (`hbs_ui`, `hbs_view_source`)

### 5.1 What it covers

[ux 4] group "언어 도움": completion, inline diagnostics with quick fixes, outline; the six token colours ([ux 4], [ux 10]); the items `hbs_ui.md` 46.15 assigns to this contract (decorations over byte ranges, the place of the completion list, outline); the view that joins the document service and the widget (stage-2 wave 1); the default line break ([ux 10], GD-7). It also carries the document unit "Zed reference: completion" (12).

Read-only mode (46.15) has no consumer in stage 2 and is not built (OD-29).

### 5.2 Kit share: `hbs_ui` (sketch)

```rust
// theme: six token colours (values from the One themes, MIT; lead adds them to ux.md 9, 12)
pub enum Token { /* existing */ SyntaxKeyword, SyntaxName, SyntaxCommand, SyntaxLiteral, SyntaxText, SyntaxComment }   // OD-4

// editor::decorations
pub enum TokenKind { Keyword, Name, Command, Literal, Text, Comment }          // exactly six ([ux 4])
pub struct TokenSpan { pub range: Range<usize>, pub kind: TokenKind }
pub enum MarkStyle { Error, Warning, Info, Hint }                              // presentation styles = the status tokens of ux 9; the kit knows no severity (interfaces.md 4.3)
pub struct Mark { pub range: Range<usize>, pub style: MarkStyle, pub label: SharedString /* the owner's word for this mark, shown with the icon */,
    pub message: SharedString /* may hold line breaks */, pub has_fix: bool }   // C-1
pub const DECORATION_SPANS_MAX: usize = 1 << 20;                                // [ours]; more is an error, not a cut
pub const DECORATION_PENDING_EDITS_MAX: usize = 256;                            // [ours]; edits remembered between two sets (item 5)
pub const MARK_MESSAGE_LINES_MAX: usize = 4;                                    // [ours]; lines of one message the strip shows (item 3)
pub struct Decorations { /* private: token spans, marks, marks split into per-row segments, stale */ }
impl Decorations {                                                             // real and pure: no gpui, callable on the background executor
    pub fn new(text: &str, tokens: Vec<TokenSpan>, marks: Vec<Mark>, stale: bool) -> Result<Decorations, EditorError>;
}
pub const MENU_ITEMS_MAX: usize = 200;                                          // [ours]; the kit's own bound, refused above it
pub struct MenuItem { pub label: SharedString, pub detail: Option<SharedString>, pub help: Option<SharedString>, pub note: Option<SharedString> /* a state the owner must show, e.g. a pack state */ }
pub enum MenuPurpose { Completion, QuickFix }
pub struct EditorMenu { pub purpose: MenuPurpose, pub anchor: usize /* byte offset */, pub items: Arc<[MenuItem]>, pub left_out: usize }
pub enum EditorAction { /* existing */ ShowCompletions, ShowQuickFixes, NextDiagnostic, PreviousDiagnostic }
pub const COMPLETION_KEYMAP: [(&str, MenuAction); N];                           // rows from the reference section, G-3 tests
pub enum MenuAction { Next, Previous, PageDown, PageUp, Accept, Dismiss }
pub struct LineMove { pub rows: Range<u32> /* the rows that move, before the edit */, pub by: i32 /* -1 up, +1 down */ }
// EditRequest gains `line_move: Option<LineMove>`: Some exactly for EditKind::MoveLines (OD-9 a)
pub enum EditorEvent { /* existing */
    CompletionRequested { generation: u64, offset: usize, typed: bool },
    QuickFixRequested { generation: u64, mark: usize },
    MenuAccepted { generation: u64, purpose: MenuPurpose, index: usize },
    MenuDismissed }
pub enum EditorError { /* existing */ InvalidSpan { index: usize }, TooManySpans, TooManyItems, MenuAnchor, NotInThisStage }
impl DocumentEditor {
    pub fn set_options(&mut self, options: EditorOptions, cx: &mut Context<Self>);     // keeps caret, scroll, composition and the typing group
    pub fn set_decorations(&mut self, generation: u64, decorations: Decorations, cx: &mut Context<Self>) -> Result<bool, EditorError>;
    pub fn set_menu(&mut self, generation: u64, menu: Option<EditorMenu>, window: &mut Window, cx: &mut Context<Self>) -> Result<bool, EditorError>;
    pub fn menu(&self) -> Option<&EditorMenu>;
}
// EditorFrame gains: tokens: Vec<(Range<usize>, Token)> (painted rows only), marks: Vec<EditorMarkFrame { mark: usize, range, style, stale }> (one per painted segment),
//                    decorations: DecorationsFrame { present: bool, stale: bool, visited: usize /* spans and segments looked at for this frame */ },
//                    menu: Option<EditorMenuFrame { bounds, rows, active, help: Option<Bounds>, left_out }>,
//                    mark_message: Option<MarkMessageFrame { bounds, label, lines_shown, lines_total, stale }>
```

Behaviour the document (`hbs_ui.md`, new section "계약 28") must state:

1. **Decorations are the owner's.** The widget draws what it was given for its current generation and never derives a colour or a mark from the text. `set_decorations` checks only the generation: `Ok(false)` and no change for another generation (the rule of find answers [kit]). The checks are in `Decorations::new`, which the owner runs off the foreground: token spans ascending, not overlapping, not empty, on scalar boundaries, inside the text; marks ascending by start, on scalar boundaries, inside the text, and they **may overlap and nest**; at most `DECORATION_SPANS_MAX` of each; a violation is `InvalidSpan { index }` or `TooManySpans`. `new` also splits every mark at row ends into per-row segments that keep the mark's index; within a row, segments are kept in an order that the paint path can cut by position.
2. **Cost.** One frame looks at the token spans and mark segments of the painted rows only: the existing rule of the find matches (`partition_point` over ranges that ascend and do not overlap, `editor\element.rs`) holds for token spans as given and for mark segments because of the split, also when a mark starts far above the viewport and is longer than it. `frame().decorations.visited` records how many were looked at; the test bounds it by a constant times the painted rows for 50 000 spans (PF-2). Nothing proportional to the document runs in `set_decorations` or in paint.
3. **Drawing.** A token span colours the text with its theme token; text outside spans is `editor.foreground`. A mark is an underline in the status token of its style; colour is never the only signal: the mark under the caret is shown as text in a strip at the bottom of the widget with the icon of its style and its `label` (kit `StatusLabel`), followed by its message. A message with line breaks is shown line by line, up to `MARK_MESSAGE_LINES_MAX` lines; when it has more, the last shown line is followed by `외 {n}줄` and `mark_message` records both counts. The message is never cut without that mark, and the full text is in the frame's diagnostics record (design 6.9 prints the fix hint on a second line). [OD-6]
4. **Stale decorations.** With `stale` (given, or set by the widget after an edit, item 5) marks are underlined in `text.muted`, **and the strip of item 3 carries the word `낡음` with its icon** before the label, so that the old message is not read as a current finding and colour is not the only signal ([ux 3]). `frame().decorations.stale` and each mark frame record it. Token colours are drawn as given. [OD-5]
5. **After an edit, the widget owns the shift.** The widget keeps the arrays it was given and remembers the span of each edit since the last `set_decorations` (its own edits and `set_source(Replaced { old, new })` alike). When painting, it maps only the spans and segments of the painted rows through the remembered spans; a span that an edit touches is cut to the untouched part or not drawn; marks are drawn stale. No array is rebuilt on a key. With more than `DECORATION_PENDING_EDITS_MAX` remembered edits, or after `set_source(Reset)`, the decorations are dropped: `decorations.present` is false and the text is drawn uncoloured and unmarked until the owner's next set (the owner's strip still says `낡음`, 5.3 item 8). The owner never shifts anything.
6. **Menu.** `set_menu(Some)` shows a list anchored at the caret place `anchor` (below the row, above it when there is no room, always inside the window; `MenuAnchor` when `anchor` is not a caret place; `TooManyItems` above `MENU_ITEMS_MAX`). While it is shown the keys of `COMPLETION_KEYMAP` go to the menu before `EDITOR_KEYMAP`; every other key acts as without a menu. Typing does not accept an item ("글자를 치는 것만으로 항목을 고르지 않는다" [kit]). `Accept` emits `MenuAccepted` and closes the menu; the owner makes the edit with `DocumentEditor::edit` (one request, so a `uses` line and the insertion are one history step). An item's `note` is drawn in its row with the warning icon. The help text of the active item is drawn beside the list ("완성 메뉴와 옆 도움말", [D 10]). The list is virtualized; `left_out > 0` shows a last line `더 있음` that cannot be chosen.
7. **When the widget asks.** `CompletionRequested { typed: true }` after an accepted typing request whose inserted text is one scalar of the trigger set (name characters, `.`, `=`, `$`) [OD-8, from the reference section]; `typed: false` for `ShowCompletions`. A composing string never triggers; keys the input method consumes reach neither menu nor key table (WU-6, [ux 4]). Any selection change that is not typing, any edit of another kind, blur, and `Dismiss` close the menu and emit `MenuDismissed`.
8. **Diagnostic keys.** `NextDiagnostic` and `PreviousDiagnostic` move the caret to the start of the next or previous mark and wrap; with no marks nothing happens. `ShowQuickFixes` emits `QuickFixRequested` for the first mark under the caret that has `has_fix`; with none it emits `Rejected` with a reason. The keys are the rows of the reference section (12 item 1, on main before this row).
9. **Options.** `set_options` replaces the options given at `new` (indent width, comment prefix, default line break) from the next action on; it changes no text and keeps caret, scroll, composition and the open typing group.
10. **Line moves.** A `MoveLines` request names the rows that move and the direction in `line_move`, besides its byte edits, so that a host can make the move with a call that keeps line identities without guessing rows from a replacement text (equal lines would be ambiguous; AGENTS 2.1). A host may ignore the field and apply the edits.
11. **Must not assume:** that the widget filters or orders menu items; that a mark's `message` or `label` is checked for meaning; that decorations survive `Reset` or more than the bounded number of edits; that `MenuAccepted` changed the text.

`TabBar` (contract 48 uses it, defined here because it is the same crate): a pointer press on the already selected tab emits `TabSelected` with `cause: Pointer` and a new field `changed: false` [CG 12.1]. Keyboard, paging and program selection keep emitting only on a change. The six stage-1 places that name the struct's fields are adapted by row 1 (G-13).

Whether the menu can live inside the editor element without a change outside `editor\**` (overlay layer, `modal.rs`, `list.rs`, `scrollbar.rs`) is answered by a **probe in row 1** (9 check 4), not by the wave package; row 1 names in `hbs_ui.md` the kit files the menu uses and, if one outside `editor\**` must change, makes that change itself.

Gallery: two new entries `decorations.rs` (coloured text with marks of all four styles, toggled stale) and `completion.rs` (a menu over invented items); `main.rs` gains the two pages (contract unit).

### 5.3 View share: `hbs_view_source` (new crate, sketch)

```rust
// row c1 (part 1)
pub const SOURCE_INDENT_DEFAULT: u8 = 2;                 // design 6.2: "도구는 2칸을 쓴다"
pub const SOURCE_COMMENT_PREFIX: &str = "#";             // `.hbt` (6.2) and TOML
pub const SOURCE_DEFAULT_LINE_BREAK: LineBreak = LineBreak::Lf;   // OD-10
pub struct SourceServices { /* private; */ }             // G-14
impl SourceServices { pub fn new(documents: Entity<Documents>, navigator: Entity<Navigator>) -> Self;
    pub fn with_analysis(self, analysis: Entity<Analysis>) -> Self; }     // row c2
pub enum SourceViewError { UnknownDocument, Editor(EditorError), NotInThisStage }
pub enum SourceNotice { Rejected(EditorError), TargetGone, TargetNotInThisStage /* a `Test` target before part 2; removed by S2-G9 */,
    CompletionUnavailable(/* reason */), FixRefused(/* value */) }
pub enum SourceViewEvent { Notice(SourceNotice) }
impl SourceView {                                         // Render + Focusable + EventEmitter<SourceViewEvent>
    pub fn new(services: SourceServices, id: DocumentId, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn document(&self) -> DocumentId;
    pub fn perform(&mut self, action: EditorAction, window: &mut Window, cx: &mut Context<Self>) -> Result<(), SourceViewError>;
    pub fn reveal(&mut self, target: &NavTarget, window: &mut Window, cx: &mut Context<Self>) -> Result<(), SourceViewError>;
    pub fn frame(&self, cx: &App) -> SourceViewFrame;    // the editor's frame plus (part 2): layers, counts by severity, freshness per layer, pending reveal, notes
}
// row c2 (part 2)
pub fn token_kind(class: &hbs_workspace::TokenClass) -> Option<TokenKind>;                  // real, table
pub fn mark_style(severity: hbs_schema::Severity) -> MarkStyle;                              // real, table
pub const SEVERITY_LABELS: [(hbs_schema::Severity, &str); N];                                // OD-40; copy test against ux 3
pub const QUICK_FIX_TITLES: [(&str /* diagnostic kind spelling */, &str /* title */); N];     // OD-32
impl OutlineView {                                        // a panel: Render + Focusable
    pub fn new(services: SourceServices, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn frame(&self, cx: &App) -> OutlineFrame;
}
pub const OUTLINE_TITLE: &str = "개요";  pub const OUTLINE_EMPTY: &str = "개요 없음";  pub const OUTLINE_NO_DOCUMENT: &str = "열린 문서 없음";
pub const OUTLINE_PENDING: &str = "찾는 중";
```

Behaviour the document (`hbs_view_source.md`, new) must state.

**Part 1 (wave 1).**

1. The view owns no text. Its `EditorSource` is a thin wrapper over `Arc<TextDocument>`; `line_at` does not scan (binary search over the line table). Its `EditorHost` turns a request into `Documents::edit(id, base, patches, merge)` with `merge = WithPrevious` exactly when the request has `continues` [kit, GD-11]; a refusal of the service is a refusal to the widget; `history` maps to `undo`/`redo` and `HistoryReply.changed` is `DocumentChange.span.new`. The widget calls the host while the `SourceView` entity is being updated (`perform`, `MenuAccepted`), and gpui panics on a re-entrant update (`hbs_workspace.md` 5 item 9): the host's state (the revisions it produced itself) lives in a shared cell that the host and the view both hold, never in the `SourceView` entity.
2. A `DocumentEvent::Changed` whose revision the host did not produce itself (a form edit, a reload, a completion made elsewhere) is given to the widget as `set_source(Replaced { old, new })` from `ChangeSpan`; a reload with a span that covers the whole text is `Reset`.
3. Options given to the widget in part 1: indent width `SOURCE_INDENT_DEFAULT`, comment prefix `#`, line break for a text without any = `SOURCE_DEFAULT_LINE_BREAK` [OD-10]. Part 1 has no analysis and does not parse (PF-1), so it cannot know a file's own unit; every part-1 case is a two-space file. In part 2 the view calls `set_options` with `DocumentAnalysis::indent_unit` when the first analysis of the document arrives and whenever the unit changes (design 6.2: the first indented line decides); TOML files keep `SOURCE_INDENT_DEFAULT` [ours, OD-11].
4. Find: on `FindRequested` the search runs on the background executor over the snapshot of that generation and answers with `set_find_matches`. Matching is by Unicode scalar values (WU-7): case-insensitive search compares each scalar after single-scalar lower-casing (a scalar whose lower case is more than one scalar compares as itself) [ours]; matches do not overlap and are found left to right; at most `FIND_MATCHES_MAX`, else `complete: false`. On `ReplaceRequested` the view builds one edit request (`Replace` or `ReplaceAll`) for the generation of the request; a stale one is refused by the widget [kit].
5. Refusals (`EditorEvent::Rejected`, `RenderFailed`) are re-emitted as `SourceViewEvent::Notice`; the assembly shows them in the message status item (7.4 item 7). Nothing is swallowed (ER-4).
6. Line move: in part 1 the host applies a `MoveLines` request as its byte edits. In part 2 (OD-9 a) the host sends a request that carries `line_move` through `Documents::move_lines`, so the moved lines keep their `LineId`s; the bytes are the same either way, which is all part 1 asserts (G-16). With OD-9 (b) part 2 changes nothing and the document says that moved lines get new ids.
7. `reveal` in part 1: `Start`, `Line(id)` (caret to the first non-blank column of that line, revealed) and `Range` work. A line or range that is not in the text: notice `TargetGone`, caret unchanged. `Test(key)` needs the analysis: part 1 reveals `Start` and emits `TargetNotInThisStage`, which the assembly shows as a notice (the stub is visible, G-1); S2-G9 replaces it with item 12.

**Part 2 (wave 3).**

8. **Decorations and the strip.** On `AnalysisEvent::Updated` for its document the view builds `Decorations` on the background executor (tables `token_kind`, `mark_style`; `Mark::label` from `SEVERITY_LABELS`; `Decorations::new`) and sets them if the widget's generation is still the one they were built for; a build error is a notice. On `Stale` it marks its strip at once. It does no parsing and no sorting in `render` (PF-1). A strip above the mark message shows: the count of findings per severity with icon and the fixed label of `SEVERITY_LABELS` (`풀리지 않음` for unresolved lines; the other labels are OD-40; a verdict word such as `오류` is never used for a count); for each layer that did not run its reason as `쓸 수 없음(이유)` (a reason the view's table has no row for is shown with the fixed phrase `이 버전이 모르는 값` and the value's spelling, FB-2; the view names no stage-stub reason, 10.2); `낡음` for each layer whose freshness is `Stale`; `찾는 중` while there is no analysis yet; one note per `PackNote` (the pack id and its state word); and, when `unsaved_inputs` is not empty, a note that names the files whose saved bytes were read. Zero counts are shown only for layers that ran.
9. Completion: `CompletionRequested` → `Analysis::complete`; the answer for the widget's current revision and the current registry generation becomes `set_menu` (`note` from `CompletionItem::pack`, `left_out` passed on); `MenuAccepted` → one `edit` with the item's patches (`EditKind::Program`) and the caret after the inserted text. A late or stale list is dropped. If completion is `Unavailable(reason)`, an explicit `ShowCompletions` produces the notice `CompletionUnavailable(reason)`; typed triggers stay silent.
10. Quick fixes: `QuickFixRequested` -> a menu with one item per `Fix` of that finding: the title of `QUICK_FIX_TITLES` for the fix's kind, or, for a kind without a row, the kind's own spelling (an unknown kind stays visible as its value) -> `MenuAccepted` -> one `edit` with that fix's patches. A fix belongs to the revision of its analysis; when the `Text` layer is stale the request gives a notice and applies nothing. A finding with a `refusal` produces the notice `FixRefused(value)` when its fix is asked for. [OD-32]
11. Outline panel: rows from `DocumentAnalysis::outline` of the document the shared selection names (kit `Tree`, virtualized); `enter` or a double press calls `Navigator::go_to(Line(id))`; the row that holds the caret is marked, found by a binary search of the caret's byte offset over the entries' ranges when the caret changes line (never a scan of the line table per entry). No document: `OUTLINE_NO_DOCUMENT`; no analysis yet: `OUTLINE_PENDING`; an analysis whose kind has no outline or whose outline is empty: `OUTLINE_EMPTY`; stale outline: label `낡음`. [OD-7]
12. `reveal(Test(key))`: with a current analysis of the `Text` layer, the entry with that key is revealed, or `TargetGone` if there is none. Without one (no analysis yet, or a stale one) the view holds **one pending reveal** (a newer reveal replaces it), records it in its frame, and resolves it when the next current analysis of its document arrives. `TargetGone` is reported only against a current analysis; "not analysed yet" is never reported as gone.
13. The view reports the caret's line to `Navigator::select` with its own tag (from `Navigator::new_tag`) when the caret moves to another line (not on every column change).

Must not assume: that `SourceView` saves or closes anything (the assembly does, through `Documents`); that a notice is shown by the view; that the outline follows the tab (it follows the shared selection).

### 5.4 Fixtures and case lists

Contract fixtures (G-15: cross-crate values and fixed tables only):

| Crate | Module | Row | Content |
|---|---|---|---|
| `hbs_ui` | `fixtures::keys` | S2-CGa row 1 | `expected_completion_keymap()` with evidence rows (reference section and row, or `Ours`) |
| `hbs_view_source` | `fixtures::scenario` | c2 | `scenario_cases()` (1.2 wave 3; read by `hbs_view_source` and `hbstudio`): steps and expected labels (taken from contract 25's table by reference, not copied), marks (kind names of 6.9, from `hbs_script.md`), outline rows, final bytes, `Text` layer only; `expected_token_table()`, `expected_mark_table()`, `expected_severity_labels()` and `expected_quick_fix_titles()` as second copies of the four tables |

Case lists the documents must carry, written as tests by the wave packages:

- **`hbs_ui.md`, decorations (S2-G1):** token spans and marks over a viewport; nested and overlapping marks; a mark that starts above the viewport and is longer than it; a mark over several rows; each invalid input with its error index; shift after an insertion before, inside and after a span; shift after `Replaced`; drop after `Reset` and above the edit bound; a multi-line message with more lines than the strip shows; stale. **Menu (S2-G1):** key script with expected active index and events; composition; anchor at the window's edge; `left_out`; too many items; a note.
- **`hbs_view_source.md`, part 1 (S2-G2):** the key scripts of 1.2 wave 1, each over LF, CRLF, mixed endings, BOM, no final newline, Hangul; a tab at a line head; full-width spaces and curly quotes; merge-conflict markers; a broken line; comment lines; a path with Hangul and a space; multi-line clipboard text with CRLF and with LF. **Find (S2-G2):** text, query, case option, expected ranges, including Hangul, `İ` and a character outside the basic plane.
- **Part 2 (S2-G9):** each `analysis_example()` variant gives its strip (reasons, `낡음`, `찾는 중`, pack note, unsaved inputs); the pending reveal; indent unit 4 applied after the first analysis; a moved line keeps its id.

### 5.5 Tests of the contract package and what the wave packages close

Contract package: skeleton compiles; the new theme tokens equal the table of `ux.md` 9 (the existing theme test, after the lead added the rows); copy and evidence tests of `COMPLETION_KEYMAP` (the evidence test reads the reference section); `Decorations::new` is real and tested for each refusal and for the split; `token_kind`, `mark_style`, `SEVERITY_LABELS` and `QUICK_FIX_TITLES` equal their fixture copies, `token_kind` has exactly six kinds in its image, every label of `SEVERITY_LABELS` is found in `ux.md` 3 read with `include_str!`, and none of them is a label of the 판정 axis; stubs return `NotInThisStage`; gallery pages draw at three font sizes in both themes.

S2-G1 closes the kit share (frames, keys, menu, shift, options, tab change) and removes `EditorError::NotInThisStage`. S2-G2 closes part 1, S2-G9 part 2 (removes `SourceViewError::NotInThisStage`, `SourceNotice::TargetNotInThisStage` and the outline stub render).

## 6. Contract 48 (proposed number): the shell side of the first app (`hbs_shell`, widens 4 and 46)

### 6.1 What it covers

Design 12 wave 2 names "셸 쪽" without a contract number; `hbs_shell.md` 46.13 lists what stage 2 owes: the file finder, the confirmation when a window with dirty tabs closes, a visible place for the palette's failures, focus on a re-press of the active tab, the keys for file finder and settings, and the decision on the Zed keys not taken in stage 1. Adding a key to the fixed keymap is a contract change (`interfaces.md` 4.4), so this must be a contract (OD-2).

### 6.2 Public surface (sketch)

```rust
// keymap: twelve rows. New: ("ctrl-p", ToggleFileFinder), ("ctrl-,", OpenSettings)     // OD-27
pub enum ShellAction { /* existing */ ToggleFileFinder, OpenSettings }
pub const KEYMAP: [(&str, ShellAction); 12];

// finder: a picker overlay whose items the registrant gives and the shell filters, ranks and caps
pub struct FinderId(SharedString);
pub struct FinderItem { pub id: SharedString, pub label: SharedString /* matched first */, pub detail: SharedString /* matched second, may be empty */ }
pub struct FinderSpec { pub id: FinderId, pub placeholder: OneLine, pub empty: OneLine,
    pub items: Arc<[FinderItem]>, pub pending: bool /* the registrant's list is not known yet: the finder says `찾는 중`, not "no match" */,
    pub incomplete: Option<OneLine> /* shown as a last line when the registrant's list is cut */ }
pub const FINDER_RESULTS_MAX: usize = 200;          // [ours]; rows handed to the picker for one query; more is shown as `더 있음`
pub const FINDER_FOREGROUND_MAX: usize = 2_000;     // [ours]; more items: filter and rank on the background executor
pub const FILE_FINDER: &str = "shell.finder.file";
pub enum ShellOverlay { Palette, UnsavedConfirm { tab: TabId }, Finder { id: FinderId }, CloseWindowConfirm, Prompt { id: SharedString } }
pub enum FinderEvent { Confirmed { finder: FinderId, item: SharedString }, Dismissed { finder: FinderId } }
impl Shell {
    pub fn open_finder(&mut self, spec: FinderSpec, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    pub fn set_finder_items(&mut self, id: &FinderId, items: Arc<[FinderItem]>, pending: bool, incomplete: Option<OneLine>, cx: &mut Context<Self>) -> Result<(), ShellError>;  // the list arrived or changed while the finder is open
    pub fn finder(&self) -> Option<Entity<Picker>>;
    // a registrant's own three-answer question on the overlay layer (changed-on-disk, 7.4)
    pub fn open_prompt(&mut self, id: impl Into<SharedString>, spec: ModalSpec, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
}
pub enum PromptEvent { Answered { id: SharedString, choice: usize } }

// window close
pub const CLOSE_WINDOW_TITLE: &str = "저장 안 된 변경";
pub const CLOSE_WINDOW_CHOICES: [&str; 3] = ["모두 저장", "저장 안 함", "취소"];   pub const CLOSE_WINDOW_CANCEL: usize = 2;
pub const CLOSE_WINDOW_NAMES_MAX: usize = 8;        // titles listed; the rest as "외 {n}개" [ours]
pub fn close_window_message(titles: &[&str]) -> String;                           // real
pub enum WindowEvent { CloseRequested, CloseConfirmed, CloseCancelled { reason: CloseCancel } }
pub enum CloseCancel { Answered, SaveFailed { tab: TabId }, Edited { tab: TabId } }
impl Shell {
    pub fn request_close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;
    // the registrant's two duties during a pending close: exactly one of them for every SaveRequested it was sent
    pub fn report_saved(&mut self, id: &TabId, cx: &mut Context<Self>) -> Result<(), TabError>;         // the tab's bytes were written
    pub fn report_save_failed(&mut self, id: &TabId, cx: &mut Context<Self>) -> Result<(), TabError>;   // anything else
}

// notices: what the shell refused or could not draw, for the registrant to show
pub enum ShellNotice { QueryRejected(SharedString), RenderFailed(SharedString) }
impl EventEmitter<ShellNotice> for Shell {}  impl EventEmitter<FinderEvent> for Shell {}
impl EventEmitter<WindowEvent> for Shell {}  impl EventEmitter<PromptEvent> for Shell {}
pub enum ShellError { /* existing */ NotInThisStage }
// layout text (OD-18)
pub enum LayoutTextError { Malformed { excerpt: SharedString /* the place that does not decode, cut by a code constant */ },
    Version { found: SharedString }, NotInThisStage }
pub fn layout_to_text(state: &LayoutState) -> String;
pub fn layout_from_text(text: &str) -> Result<LayoutState, LayoutTextError>;      // decoding only; the decoded value still goes through PreparedLayout::prepare
```

### 6.3 Behaviour the document must state

1. **Finder.** One overlay at a time [kit 46.6]; the finder uses the kit `Picker` and the overlay rules of the palette (opens over the content, focus in the query, `escape`, the opening key and a press outside close it, focus returns by the rule of [ux 2.1.1] "층이 닫힐 때의 포커스"). The shell knows labelled items, not files (`interfaces.md` 4.4: no domain type).
2. **Ranking** [OD-22, from the reference section]: the four grades of `match_label` [ux 2.1.2] applied to `label`; an item whose label does not match is tried against `detail` and ranks after every label match. Order: grade, where the first match starts, label length, the registrant's order. An empty query lists the items in the registrant's order. The first enabled item is active after every new list; typing alone confirms nothing.
3. **Cost and bounds.** The picker never gets more than `FINDER_RESULTS_MAX` rows for one query, an empty query included; when more items match, a last line `더 있음` that cannot be chosen says so (the kit picker neither filters nor caps, `hbs_ui.md` 46.16, so the shell does). Up to `FINDER_FOREGROUND_MAX` items are filtered in the query handler; above it filtering, ranking, capping and the building of the rows run on the background executor, one run at a time with the newest query waiting, and the picker shows `찾는 중` until the batch for the current query arrives; a batch for an older query is dropped (the picker's late-batch rule [kit 46.16]). With `pending` the finder shows `찾는 중` and no "no match" line whatever the query. The list is virtualized.
4. **Confirm.** `enter` or a press on an item closes the finder, returns focus, then emits `Confirmed` (deferred, G-6), so the registrant may call the shell.
5. **File finder key.** `ctrl-p` with no overlay emits `ShellAction::ToggleFileFinder` to the registrant as the command `FILE_FINDER` would; the registrant (assembly) answers by calling `open_finder` with the list it holds for the project (7.4 item 14). With the finder open, `ctrl-p` closes it. The command `파일: 파일 찾기` is registered by the assembly and is `쓸 수 없음(열린 폴더 없음)` without a folder.
6. **Window close.** The shell registers the window's should-close callback. With no dirty tab the close is confirmed at once (`CloseConfirmed`). With dirty tabs the close is refused for now and the overlay `CloseWindowConfirm` opens: title `저장 안 된 변경`, a text that lists up to `CLOSE_WINDOW_NAMES_MAX` titles of dirty tabs in strip order and "외 {n}개" for the rest, answers `모두 저장` / `저장 안 함` / `취소`, initial focus and `escape` on `취소` (the same reasons as GD-3). [OD-21]
   - `저장 안 함`: `CloseConfirmed`; the tabs are not removed by the shell (the window goes away); the registrant closes the documents.
   - `모두 저장`: the shell remembers the set of tabs that are dirty at the answer, emits `SaveRequested { id, then_close: false }` for each and enters "close pending". The pending close is **confirmed only when the registrant has called `report_saved` for every tab of that set and none of them is dirty**. It **ends with `CloseCancelled`**, and the window stays, as soon as: the registrant calls `report_save_failed(id)` (`SaveFailed { tab }`); or any tab becomes dirty by an edit (`Edited { tab }`). A tab of the set that stops being dirty without `report_saved` (a reload, an undo back to the saved text) confirms nothing: **no `CloseConfirmed` ever follows a save that did not write**. The pending close therefore always ends: the registrant owes one of the two reports for every `SaveRequested`.
   - The registrant's duty (7.4 item 4): any outcome other than `Saved` (a `SaveFailed` of any kind, `ChangedOnDisk` included, and any `Err` returned by `save`, such as `InProgress`) is reported with `report_save_failed` **before** any question is opened, so that the question about a changed file is asked with no close pending and none of its answers can close the window.
   - `취소`: `CloseCancelled { Answered }`.
   - The registrant closes the window after `CloseConfirmed` (7.4 item 6). The menu entry `종료` runs the same flow. While a close is pending no second confirmation opens; because a pending close always ends, the window can always be asked to close again.
   - Stage 4 adds the question for a connected real bench ([ux 1]: "안전 상태로 만들고 닫기 / 취소"); the document says that this flow is where it will hook in, and defines nothing for it.
7. **Prompt.** `open_prompt` shows a kit `Modal` from a validated `ModalSpec` on the overlay layer and reports the answer with the registrant's id. It exists so that a registrant's question obeys the one-overlay rule and never blocks a root-level key binding [kit 46.6].
8. **Notices.** A refused palette or finder query and a render failure of an overlay are emitted as `ShellNotice` (they were unobservable in stage 1, [CG 12.3]). The shell draws nothing for them.
9. **Re-press of the active tab.** With the kit change of 5.2 a pointer press on the active document tab moves focus to its view [CG 12.1].
10. **Settings key.** `ctrl-,` runs the registrant's command `설정: 설정 열기` (id constant `shell.settings.open`, registered by the assembly). The shell owns the key, not the screen.
11. **Layout text.** `layout_to_text` and `layout_from_text` give the version-1 `LayoutState` a text form (JSON with the `version` member, decoded into typed structs that refuse unknown and repeated members, 9 check 9) so that the registrant can persist it without knowing its fields. Two different failures, two types: text that does not decode (malformed, a repeated member, a wrong shape, another version) is `LayoutTextError` with an excerpt and has no `LayoutState`; a decoded value that is not valid is refused by `PreparedLayout::prepare` with the existing `RejectedState { original, reason }`. In both cases the registrant still holds the text it passed in and must keep it (4.3 item 36); the shell's document repeats: "실패한 입력을 버린 것으로 다루지 않는다". `LayoutState` stays version 1 and still holds no document tab [OD-18].
12. **Zed keys not taken** (to be written as differences in [ux 2.1.1] by the lead, OD-27): save as, save all, save without format (moot: a save never formats), close window, quit, the second file finder key `ctrl-e`, open (`ctrl-o`, `ctrl-k ctrl-o`), new file (`ctrl-n`). Each of these functions that exists in stage 2 is a palette command and a menu entry without a key.
13. Stage-1 limits kept as they are and named: with a restored state that points at a missing panel id, `탭: 다음 탭` and `탭: 이전 탭` look available and do nothing (46.13). Recommendation: S2-G4 fixes it inside the existing surface (availability counts activatable items); it needs no contract text beyond one sentence.

Must not assume: that the shell opens files, knows which finder item is a file, saves anything, or closes the window itself; that `CloseConfirmed` follows every `CloseRequested`; that a tab that is no longer dirty was saved.

### 6.4 Fixtures and tests

`hbs_shell::fixtures` (fixed tables and cross-crate values only, G-15): `expected_keymap()` with twelve rows and evidence (`ctrl-p`: reference 9.9 `file_finder::Toggle`; `ctrl-,`: reference 3.2 key table; the evidence reader is widened to that table); `expected_close_window()`: the strings and the message for one, eight and eleven titles; `layout_text_v1()`: a hand-written JSON text and its `LayoutState` (read by `hbs_shell` and by the assembly's restart test). Contract tests: copy and evidence tests, `close_window_message`, layout text round trip against the hand-written text (not against its own output), stubs. The existing test that asserts ten keymap rows becomes twelve.

Case list of `hbs_shell.md` for S2-G4 (written as tests, modules `finder`, `window`, `prompt` of `tests\hbs_shell.rs`): **finder**: items, query, expected order and active item by rule 2; empty query; more matches than `FINDER_RESULTS_MAX`; above `FINDER_FOREGROUND_MAX` a late batch is dropped; `pending` then items; **window**: each answer; `모두 저장` confirmed only after `report_saved` for every tab; `report_save_failed` cancels; an edit cancels; a tab that becomes clean without a report confirms nothing; a second close request after a cancelled one asks again; **layout text**: malformed, repeated member, unknown version, a decoded but invalid value. Existing shell tests pass unchanged apart from the places G-13 names.

## 7. Contract 49 (proposed number): the first runnable app (`hbs_view_explorer`, `hbs_view_settings`, `hbstudio`)

### 7.1 What it covers

The three crates design 12 wave 2 builds and no listed contract introduces (crates enter only through a contract commit, `interfaces.md` 3.2). One description document per crate: `hbs_view_explorer.md`, `hbs_view_settings.md`, `hbstudio.md`.

### 7.2 `hbs_view_explorer` (sketch and behaviour)

```rust
pub const EXPLORER_TITLE: &str = "탐색";  pub const EXPLORER_NO_FOLDER: &str = "열린 폴더 없음";  pub const EXPLORER_SCANNING: &str = "찾는 중";
pub const EXPLORER_TRUNCATED: &str = "항목이 너무 많아 일부만 보입니다";   pub const EXPLORER_FILTER_PLACEHOLDER: &str = "태그로 거르기";
pub const EXPLORER_TAGS_UNKNOWN: &str = "태그를 읽지 못함";  pub const EXPLORER_SAVED_BYTES: &str = "저장된 내용 기준";
pub struct ExplorerServices { pub project: Entity<Project>, pub navigator: Entity<Navigator> }
pub enum ExplorerRowKind { Folder { expanded: bool }, File(FileKind), Link, Test, Issue }
pub struct ExplorerRow { pub entry: u32, pub test: Option<u32>, pub depth: u16, pub label: SharedString, pub kind: ExplorerRowKind, pub note: Option<SharedString> }
impl ExplorerView { pub fn new(services: ExplorerServices, appearance: Entity<UiAppearance>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn set_tag_filter(&mut self, tags: &str, cx: &mut Context<Self>);   pub fn frame(&self, cx: &App) -> ExplorerFrame; }   // the frame records state, rows, and how many rows the last build made
pub fn visible_rows(snapshot: &ProjectSnapshot, expanded: &ExpandedSet, filter: &TagFilter) -> Vec<ExplorerRow>;   // real, pure, tested by table
```

1. Model: the Zed project panel tree ([D 10], [ux 2.1], reference section of 12 item 1); difference stated by the design: filtering by the tests' `tags`. Further differences this contract writes (OD-23): no file operations (new, rename, delete, cut, copy, paste, drag), no preview tab, no git or diagnostics decoration, no automatic refresh (no file watching), no "reveal active file".
2. Rows: folders, links and files of the snapshot in its order; a `Test` file can be expanded to its tests (title, tags as a note). By project state: `NoFolder` → `EXPLORER_NO_FOLDER`; `Scanning` without `previous` → `EXPLORER_SCANNING` and no rows; `Scanning` with `previous` → the previous rows and `EXPLORER_SCANNING`; `Failed` → `쓸 수 없음(이유)` with the root. A folder with `EntryIssue`, a file with `FileIndex::Unreadable` and a `Link` show their state with icon and words and stay in the tree. `ScanState::Truncated` shows `EXPLORER_TRUNCATED` as a first row. A test file in `unsaved()` carries `저장 안 됨` on its row and `EXPLORER_SAVED_BYTES` on its test rows: the index is what is on disk, not what the tab shows (OD-30).
3. Keys and pointer are the kit `Tree` rules ([ux 2.1] [출발점]): press selects, the chevron toggles, `enter` or a double press activates. Activation: folder → toggle; file → `Navigator::go_to { path, Start }`; test → `go_to { path, Test(key) }`. The view opens nothing itself.
4. Tag filter (EDT-7): a kit `TextInput`; names separated by spaces; a test matches when it carries **all** named tags [ours]; with a non-empty filter the tree shows matching tests, their files and ancestor folders, expanded. **What is not known is not hidden**: under a filter, test files that are `NotIndexed` or `Unreadable` stay, and tests with `Tags::Unknown` stay with the note `EXPLORER_TAGS_UNKNOWN`; they are neither matches nor non-matches. Tag names are compared exactly (design 6.2: names are case-sensitive).
5. **Cost.** `visible_rows` and the kit rows made from it are built on the background executor when the snapshot, the expansion or the filter changes; a result for an older snapshot generation, expansion or filter is dropped; only the finished batch is given to the kit tree on the foreground, never anything in `render` (PF-1, PF-3). Tree row ids are made from the entry index, the test index and the snapshot generation, never from a path text, so two entries cannot collide and a batch cannot be refused for `DuplicateId`. The kit tree takes the whole batch and checks it on the foreground (`hbs_ui.md` 46.18); whether that check stays under 1 ms at `ScanLimits::PRODUCT.entries` rows is measured by S2-CGa row 1 (9 check 7), and OD-46 says what follows if it does not. Expansion state is not persisted (ST-1 does not list it).
6. Case list for S2-G5 (written as tests, G-15): rows of `PROJECT_FILES` under three expansion sets and two filters; activation events on a recording `Navigator`; each project state; truncated, unreadable, link, unknown-tags and unsaved rows; a snapshot of 50 000 entries made with `ProjectSnapshot::new` (no disk): the frame's build count shows one build per change and none per frame, and a stale build is dropped.

### 7.3 `hbs_view_settings` (sketch and behaviour)

```rust
pub struct SettingsServices { pub settings: Entity<Settings> }
impl SettingsView { pub fn new(services: SettingsServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn frame(&self, cx: &App) -> SettingsFrame; }   // categories, items, each item's control kind, state words, banner
pub enum SettingsViewEvent { CloseRequested, OpenFileRequested }
pub const SETTINGS_CATEGORIES: [&str; 2] = ["모양", "에이전트"];   pub const SETTINGS_ITEMS: [(SettingKey, &str /* label */, &str /* note */); 8];
pub const SETTINGS_SEARCH_KEYMAP: [(&str, SettingsAction); 3];   // ctrl-f search, escape and ctrl-w close (reference 3.2)
```

1. [ux 11] is the specification; the contract adds only what it leaves open. The view is the content of a second window that the assembly opens (reading R-1 in OD-17: [ux 11] "설정 창", reference 3.2 "별도 창", appendix A "둘째 창의 틀").
2. Left: the two categories; right: the items of the chosen category; a search field (`ctrl-f`) that filters items by `match_label` on label and note. Controls: theme mode = kit combo box with three words; font sizes = a numeric `TextInput` with minus and plus buttons; paths = `TextInput`. Each item has `기본값으로`.
3. A change calls `Settings::set` at once; there is no save button (ST-6). The view never applies appearance itself; it draws the snapshot it gets back. A typed value the model refuses stays in the field with the reason beside it and nothing is stored. Each item shows its `Stored` state when it is not `Yes`: `저장 중` while `Writing`; for `No(reason)` the message `저장하지 못함: {원인}` stays at that item until a later write of that key succeeds or the file is read again.
4. Path items show: the path in use, its `PathUse` as `쓸 수 없음(이유)`, `찾는 중` while `NotChecked`, or nothing when usable, what happens when empty, and the note `다음에 띄우는 에이전트부터 적용` (ST table). In stage 2 no agent exists; the note stays true.
5. A file that cannot be used (`Broken`, `Unreadable`, `TooLarge`, `NoFolder`): a banner with the reason (for `Broken`: line, column and excerpt from row a2 on, and the parser's message), every control disabled with `쓸 수 없음(설정 파일 오류)` and showing no value (the values are `Unknown`; no default is shown as the user's), and, for a file that exists, a button `설정 파일 열기` that emits `OpenFileRequested` (the assembly opens `settings.toml` as a document in the main window, where it can be repaired; after that document is saved the assembly calls `Settings::reload`). `NotRead`: `찾는 중`, controls disabled. `changed_on_disk`: a banner `디스크의 설정 파일이 바뀌었습니다` with the button `다시 읽기` (`Settings::reload`); nothing is written until then. Invalid appearance value: raw value, reason and "기본값으로 그리는 중" at the item until fixed. Unknown keys: a list `이 버전이 모르는 설정` with key and raw value.
6. Not followed (written differences, [ux 11]): user and project file switch, keymap editor, font pickers, theme picker.
7. Case list for S2-G6 (written as tests, G-15): the frame for each fixture snapshot of contract 27 (`settings.rs`; the parser's message is compared for being non-empty only), key cases, a `set` reaches a real `Settings` over a scratch folder and the file bytes equal the "after" text of `set_cases()`, each unusable-file frame, the changed-on-disk banner, a `No(..)` item, search.

### 7.4 `hbstudio`: the assembly (sketch and behaviour)

```rust
// crates\hbstudio: src\main.rs (a few lines: Application, the places of the running executable, run) and src\lib.rs
pub struct AppInputs { /* private (G-14) */ }
impl AppInputs { pub fn new(folders: Result<AppFolders, FolderError>) -> AppInputs;        // row c1; tests give scratch folders
    pub fn with_pack_places(self, places: PackPlaceInputs) -> AppInputs; }                 // row c2
pub enum StartError { Window(/* gpui's error text */), NotInThisStage }
pub struct Assembly { /* handles to the model entities, the shell and its window */ }
impl Assembly {
    pub fn start(inputs: AppInputs, cx: &mut App) -> Result<Assembly, StartError>;      // opens the main window
    pub fn shell(&self) -> Entity<Shell>;   pub fn models(&self) -> &Models;              // for tests; Models has accessors, row c2 adds registries() and analysis()
    pub fn open_folder(&self, root: &Path, cx: &mut App) -> Result<(), ProjectError>;
    pub fn open_document(&self, path: &Path, target: NavTarget, cx: &mut App);
}
pub const COMMANDS: [(&str /* id */, &str /* title */); N];   pub const MENU: [&str; M];   pub const STATUS_ITEMS: [&str; 3];
pub const COMMANDS_PART2: [(&str, &str); 4];                                               // row c2, its own file; registered by S2-G10
pub const STATUS_DOCUMENT: &str = "hbstudio.status.document";  pub const STATUS_SETTINGS: &str = "hbstudio.status.settings";
pub const STATUS_MESSAGE: &str = "hbstudio.status.message";
pub const NOTICES_MAX: usize = 100;                                                        // [ours]
pub struct NoticeLog { /* a bounded list of notices with a seen mark; pure, table-tested (G-9) */ }
```

Registrant duties (from `hbs_shell.md` 46.10 and `S1-CG\plan.md` 2.1, 2.5, 7.2; this list is the contract text of `hbstudio.md`):

1. **Order and start.** `install_keymap`, then `install_text_input_keymap`; registry (panels: `탐색` left, and from part 2 `개요` left, [OD-7]; status items; commands; menu); the model entities; `UiStateStore::load` (background); on `UiStateEvent::Loaded`: `layout_from_text`, `PreparedLayout`, the window, `Shell::new`, then session restore (rule 9). The window therefore waits for one small bounded read (`UI_STATE_MAX_BYTES`) and for nothing else: not for the scan, the registry, the settings file or any document, and no process is started (PF-5, R4). **Start problems are shown in the window, not on a console the executable does not have:** a failed known-folder call (`AppInputs` with `Err`), an unreadable or rejected UI-state file and a refused layout text each open the window with the default layout and a notice, and the settings status item says that settings are `쓸 수 없음(이유)`; none of them ends the process. The one start error that cannot be shown is the window itself failing to open (`StartError::Window`): `main` then exits with a non-zero code; `hbstudio.md` names this as the only silent failure.
2. **Tabs.** The tab map is keyed by `DocumentId`, and a `TabId` is made from the document id (it is never persisted; the session stores `DocumentSnapshot::path`). On `NavigatorEvent::Requested`: `Documents::open(path)`; on `Opened { id }`: if the map has a tab for `id` (the same file by any spelling or case), `activate_tab`, then `reveal`; else create a `SourceView`, `open_tab` with title = file name and tooltip = full path, then `reveal`. No path is compared in the assembly. `OpenFailed` is shown as a notice with path and cause (ER-2, ER-6: `TooLarge` names size and limit) and opens no tab. In part 1 a `Test` target reveals the start and the view's `TargetNotInThisStage` notice is shown; from S2-G10 on the view resolves it (5.3 item 12).
3. **Dirty and title.** On every `DocumentEvent::Changed`, `Saved`, `SaveFailed` for a document with a tab: `set_tab_dirty(id, snapshot.dirty)`.
4. **Save.** `TabEvent::SaveRequested { id, then_close }` → `Documents::save`.
   - `Saved`: `report_saved` if a close is pending; with `then_close`, `request_close_tab` again [kit 46.10].
   - **Anything else is a failed save, first:** a `SaveFailed` event of any kind (`ChangedOnDisk` included) and an `Err` returned by `save` itself (`InProgress`, `UnknownDocument`) → `report_save_failed` and the cause in the status item. Only after that, for `ChangedOnDisk { disk }`: `Shell::open_prompt` with the changed-on-disk question (strings below) → `다시 읽기`: `Documents::reload`; `덮어쓰기`: `save_with(Overwrite { seen: disk })`, and if that answers `ChangedOnDisk` again the question is asked again; `취소`: nothing. Because the pending close has already ended, no answer closes the window, and after `다시 읽기` the document stays open with its history, so the promise of the question's text holds. [OD-13]
5. **Close.** `TabEvent::Closed { id }` → remove the tab from the map, then `Documents::close`, also while a write runs [kit 46.10]. One document has one tab (rule 2), so closing a tab never discards text another tab shows.
6. **Window and quit order.** On `WindowEvent::CloseConfirmed`: (i) wait until `Documents::writes_running()` is 0 (their result events), also after `저장 안 함`, so that a save started earlier is not cut off; (ii) if a tab became dirty meanwhile, stop: the window stays; (iii) `UiStateStore::save` (layout text, `layout_rejected`, recent folders, session) and wait for its answer; (iv) on `Saved` or `SaveRefused` (already shown at start): close the documents, close the windows, quit when it was the last. On `SaveFailed`: the window stays and the notice `화면 상태를 저장하지 못함: {원인}` is shown; the next confirmed close does not try again and quits (the notice has said that the state was not stored). The waits end on events of the writes themselves; there is no timer and no sleep. The settings window is closed with the main window; a settings write that is still `Writing` is waited for in step (i) as well.
7. **Status items** (G-9: `Render` entities in `hbstudio` built from kit `StatusLabel` and `TruncatedLabel` only) [OD-24], registered in this order after the shell's own buttons [ours; [ux 10] "자리" is closed by this]:
   - `STATUS_DOCUMENT` for the active document tab: `저장 안 됨` when `dirty`, `저장 중` when `saving` is `Some`, both when both, nothing when neither or when no document tab is active; each with icon and words ([ux 3]; this is the item that carries the named exception of the tab strip, ADR 0025 B7). When `save_error` is `Some`: additionally the message `저장하지 못함: {원인}` (a message, not a state label), full text in the tooltip, with `leftover` named when present.
   - `STATUS_SETTINGS`: shown for as long as the settings snapshot holds a file that cannot be used, an `Invalid` value, `changed_on_disk` or a key with `Stored::No`; it names the first of these in that order with icon and words (`설정 파일 오류`, `잘못된 설정: {키}`, `설정이 저장되지 않음`) and how many more there are. Nothing clears it but the snapshot ([ux 11]: "오류가 풀릴 때까지 설정 화면과 상태 표시줄에 보인다"); activating it opens the settings window.
   - `STATUS_MESSAGE`: notices (shell notices [CG 12.3], source view notices, open and create failures, UI-state outcomes, start problems). Notices are kept in a `NoticeLog` of at most `NOTICES_MAX`; the item shows the newest unseen notice as one line with the error or warning icon and, when more are unseen, `외 {n}건`; full text in the tooltip. Activating the item marks the shown notice seen and shows the next unseen one; the item is empty when none is unseen. When the log is full the oldest notice is dropped and the item says how many were dropped. So three failed files at session restore are three notices, not one, and a notice is never only logged (ER-4). The rule is `NoticeLog`'s and is tested by a table in `tests\hbstudio.rs`.
8. **Appearance.** On `SettingsEvent::Changed`: `UiAppearance::set_mode` and `set_fonts` on every window, with the defaults of the ST table for `Unset`, `Unknown` and `Invalid` values. A test in `tests\hbstudio.rs` asserts that the model's `FONT_PX_MIN/MAX` and defaults equal the kit's `FontSize` range and defaults, and that `COMPLETION_ITEMS_MAX` equals the kit's `MENU_ITEMS_MAX` (two crates, one fact).
9. **Session restore** [OD-19]: after the window opened, if the UI state has a session: `open_folder(folder)`, then open its documents in order (at most `SESSION_TABS_MAX`) and activate the stored one. A folder or file that fails is one notice each with its path and cause and is left out; unsaved text is never restored. No session: no folder, explorer shows `열린 폴더 없음`, center shows `패널 없음` (the welcome page is stage 4).
10. **Commands** (only functions that exist; a command that cannot run now is listed disabled with its reason [ux 2.1.2]). Part 1 (`COMMANDS`, S2-G7): `프로젝트: 폴더 열기`, `프로젝트: 새로 고침`, `파일: 파일 찾기`, `파일: 새 문서`, `설정: 설정 열기`, `설정: 설정 파일 열기`, `편집기: 찾기`, `편집기: 바꾸기`, `창: 닫기`. Part 2 (`COMMANDS_PART2`, S2-G10): `편집기: 완성 보이기`, `편집기: 빠른 수정`, `편집기: 다음 진단`, `편집기: 이전 진단`. Editor commands call `SourceView::perform` on the active tab's view and are `쓸 수 없음(열린 문서 탭 없음)` otherwise [GD-26]. S2-G7's tests assert that every row of `COMMANDS` is registered with its title (not that nothing else is, G-16); S2-G10 asserts the union.
11. **Menu** [OD-26]: a flat list of working entries: `폴더 열기`, `새 문서`, `저장`, `설정`, `종료`.
12. **Folder and new-file paths** come from the system path dialog of gpui (`prompt_for_paths`, `prompt_for_new_path`) [OD-20]; the functions behind them (`open_folder`, `Documents::create`) are what tests call. `CreateFailed` is a notice.
13. **Title.** `Shell::set_title(folder name, active file name)`.
14. **File finder list.** The assembly keeps one `Arc<[FinderItem]>` per `ProjectSnapshot` generation, made on the background executor from `ProjectSnapshot::files()` field by field (id = the entry's relative path, label = `name`, detail = `folder`); it decides nothing about which entries are listed. `ctrl-p` passes that list; while the project is `Scanning` it passes `pending: true` and calls `set_finder_items` when the snapshot arrives; `Truncated` is passed as `incomplete`.
15. **Second window and the safety key** [OD-17]: the settings window has text fields that the main window's root bindings do not reach. Before stage 4 no key of [ux 2.2] exists; `hbstudio.md` records that the stage-4 contract must make the "안전 상태로" key work from every window and system dialog or change where settings live (the same note as OD-20).

Strings of the changed-on-disk question (constants in `hbstudio`, copied in its fixture): title `디스크의 파일이 바뀌었습니다`; text `'{title}'이(가) 다른 프로그램에서 바뀌었습니다.`; detail `다시 읽으면 지금 편집은 이 문서를 닫기 전까지 되돌리기로 되찾을 수 있습니다. 덮어쓰면 디스크의 변경이 사라집니다.`; answers `다시 읽기` / `덮어쓰기` / `취소`, initial focus and `escape` on `취소`.

Must not assume (for later stages that extend the assembly): that a view may be reached except through the tab map; that the assembly holds rules; that `hbstudio.exe` reads a command line or an environment variable (ST-4): it has neither; that a path identifies a tab.

Fixtures (`crates\hbstudio\src\fixtures\`, G-15: fixed tables and the joined expectations): row c1: `expected_commands()`, `expected_menu()`, `expected_status_items()`, the changed-on-disk and status strings, `expected_explorer_after_open()` (the first rows of `PROJECT_FILES`, hand-written; it does not depend on any N file); row c2, in its own file: `expected_commands_part2()`. Tests of the contract package: copy tests of those tables; `Assembly::start` is a stub. The case list of `hbstudio.md` (1.2 wave 2, the status combinations, the `NoticeLog` table) is written as tests by S2-G7; S2-G10 adds the part-2 wiring and the joined scenario.

## 8. Fixtures and test means

### 8.1 Fixtures: one owner per file, cross-crate only

All fixtures are hand-made values (AGENTS 12). By ADR 0026 decision 3 a contract row writes a fixture only when more than one crate reads it or when it is a fixed table with its copy and evidence tests (G-15). Each file is written by exactly one contract row and is never edited by a wave package; a row that adds to a crate another row already wrote adds a new file. Everything else is a case list in the contract document, written as tests by the wave package of that crate (4.5, 5.4, 6.4, 7.2, 7.3, 7.4).

| Fixture | Lives in | Written by | Read by |
|---|---|---|---|
| `project.rs` (`PROJECT_FILES`, `snapshot_small()`), `settings.rs` (texts and snapshots) | `crates\hbs_workspace\src\fixtures\` | S2-CGb row a | S2-G3, S2-G3b, S2-G5, S2-G6, S2-G7 |
| `settings_write.rs` (`set_cases()`, the expected excerpts of the broken texts) | same | S2-CGb row a2 | S2-G3b, S2-G6 |
| `analysis.rs` (`analysis_example()` and its variants) | same | S2-CGb row b | S2-G8, S2-G9, S2-G11 |
| `expected_completion_keymap()` | `crates\hbs_ui\src\fixtures\` | S2-CGa row 1 | S2-G1 |
| `expected_keymap()` (twelve rows), `expected_close_window()`, `layout_text_v1()` | `crates\hbs_shell\src\fixtures\` | S2-CGa row 2 | S2-G4, S2-G7 |
| `scenario` (`scenario_cases()`, the four table copies) | `crates\hbs_view_source\src\fixtures\` | S2-CGc row c2 | S2-G9, S2-G10 |
| `expected_commands()`, `expected_menu()`, `expected_status_items()`, the strings, `expected_explorer_after_open()` | `crates\hbstudio\src\fixtures\` | S2-CGc row c1 | S2-G7, S2-G10 |
| `expected_commands_part2()` | `crates\hbstudio\src\fixtures\` (its own file) | S2-CGc row c2 | S2-G10 |
| the example project `fixtures/s2/example/`, the staged std pack `fixtures/s2/packs/std/`, `fixtures/s2/errors/boot.hbt`, the completion table of contract 25 | N lane (B-5, B-6) | N contract package | copied to scratch by G tests; never written by a G package |

`hbs_view_explorer` and `hbs_view_settings` have no contract fixture: their expectations are case lists over the fixtures of contract 27. The line with a 6.9 text error that the editor scenario types is written in `scenario_cases()` with its expected kind spelling taken from `hbs_script.md`, not from the parser's output. Texts the parser makes (a TOML error message) are compared for being non-empty only; no fixture copies one (the stage-1 rule of `crates\hbs_files\tests\refusals`).

### 8.2 Test means

- `TestAppContext` and the harness shapes of `crates\hbs_ui\tests\support` and `crates\hbs_shell\tests\support` (public surface only, `hbs_ui.md` 46.21); each new crate gets its own `tests\support\` written by the contract unit.
- Files: `hbs_testkit::scratch_dir` under the worktree's `target\`; folders are removed on success (TS-12). App folders in tests are scratch folders; the one test of `app_places` checks that the results are absolute paths and prints nothing.
- **N-lane files in G tests.** `fixtures\README.md` rule 1 shares data by `include_str!`/`include_bytes!` with literal paths, one per file. The lists (`EXAMPLE_PROJECT_FILES`, `STD_PACK_FILES`: relative path and bytes) are written once by the contract rows in `tests\support\` of the crates that need them (row b for `hbs_workspace`, row c2 for `hbs_view_source` and `hbstudio`), after the N corpus of that part is merged; a test writes them to scratch. A wave package never edits these lists. When the N corpus gains or moves a file (S2-CX moves the std pack), the N package that does it adapts the lists [N 7.2 S2-CX], or the lead cuts a contract change.
- For `hbs_workspace` parts 1 and 1b and for the assembly's start test the project is written from `fixtures::project::PROJECT_FILES`.
- Large inputs without the disk: a 50 000-entry `ProjectSnapshot` is made with `ProjectSnapshot::new`; scan bounds are tested with small `ScanLimits` (4.2). No test writes tens of thousands of files.
- The system path dialog and the real window are not covered by tests; they go to the owner's screen checklist (12).
- No sleep: tests advance with `run_until_parked` and assert event order (TS-6, TS-14). Where the order of quitting matters (7.4 item 6) the test asserts that the quit step has not happened before the write's result event, which `run_until_parked` alone would not show.

## 9. Manifest and policy changes

| File | Change | Unit |
|---|---|---|
| root `Cargo.toml` | `members`: add `crates/hbs_view_source`, `crates/hbs_view_explorer`, `crates/hbs_view_settings`, `crates/hbstudio`. `[workspace.dependencies]`: add those four and `hbs_ui`, `hbs_shell` (path entries) | S2-CGc row c1 |
| `Cargo.lock` | package entries of the four crates (c1); the new edges of `hbs_workspace` (rows a, a2, b); the `serde` edges of `hbs_shell` (S2-CGa). Method of the stage-1 scaffold: `cargo metadata` without `--locked`, no `update`; if cargo changes more than the named edges, stop and report | S2-CGa, S2-CGb, S2-CGc |
| `crates\hbs_workspace\Cargo.toml` | row a: `hbs_files`, `serde`, `serde_json`. Row a2: `hbs_script`. Row b: `hbs_schema`, `hbs_catalog`, `hbs_bench`, `hbs_plan`; `fixtures` forwards to the `fixtures` features of the pure crates it builds values from. No `windows` dependency: the known-folder call is in `hbs_files` (OD-43 a); with OD-43 (b) row a2 adds it with the three features of the first plan | S2-CGb |
| `crates\hbs_shell\Cargo.toml` | `serde.workspace = true`, `serde_json.workspace = true` for the layout text (OD-18) | S2-CGa |
| `crates\hbs_ui\Cargo.toml` | none | - |
| `crates\hbs_view_source\Cargo.toml` (new) | deps: `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`; dev: `gpui` test-support, `hbs_workspace` and `hbs_ui` with `fixtures`, `hbs_plan` with `fixtures` (the completion table), `hbs_testkit`; `[features] fixtures`; one integration target; `[lints] workspace = true`. Every edge part 2 needs is declared here, so row c2 edits no manifest and no lock | S2-CGc row c1 |
| `crates\hbs_view_explorer\Cargo.toml`, `crates\hbs_view_settings\Cargo.toml` (new) | deps: `gpui`, `hbs_ui`, `hbs_workspace`; dev as above | S2-CGc row c1 |
| `crates\hbstudio\Cargo.toml` (new) | `[lib]` and `[[bin]] name = "hbstudio"`; deps: `gpui`, `gpui_platform`, `hbs_ui`, `hbs_shell`, `hbs_workspace`, the three views, `hbs_text`; dev: test-support, fixtures features, `hbs_testkit` | S2-CGc row c1 |
| `tools\policy\layers.json` | none expected: the four crates, their layers, deps and gpui kinds are listed; `sets.views` holds the three views; `hbstudio` may depend on `@pure_data`, `@model`, `@ui` (and not on `hbs_files`, which is why the app places reach it through `hbs_workspace`) | S2-CGc (verify) |
| `clippy.toml` copies | none (no crate is pure or a spawner) | - |
| dependency ledger (lead) | no new external crate. New users: `gpui` (four crates), `gpui_platform` (`hbstudio` normal dependency), `serde`/`serde_json` (`hbs_workspace`, `hbs_shell`); `windows` known folders in `hbs_files` (N lane, OD-43) | lead |
| `crates\hbs_ui\NOTICE.md` | One theme syntax colour values (MIT) if not already covered; a line per file adapted from a gpui example | S2-CGa, S2-G1 |

To verify, and who verifies. Each is a question about whether a contract surface can be built, so each is answered by a **contract row** with a probe test, before any wave package depends on it (lead.md 4); if one does not hold, the row stops and reports.

1. `gpui_platform` as a normal dependency of a `layer: exe, gpui: all` crate passes the `layers` stage: S2-CGc row c1.
2. The test platform runs `std::fs` work given to the background executor at `run_until_parked` (holds for contract 45): S2-CGb row a.
3. A second window can be opened and driven in `TestAppContext`: S2-CGc row c1; if not, OD-17 falls back to option (b).
4. The completion menu can be hosted inside the editor element: S2-CGa row 1 builds a probe (a list over the editor at a caret place, inside the window). Row 1 names the kit files the menu uses; if a file outside `editor\**` must change (`modal.rs`, `list.rs`, `scrollbar.rs`, `lib.rs`), row 1 changes it and S2-G1's scope names it.
5. A windowless test can make a save step fail and the removal of the temporary file fail as well, without a seam in the service: S2-CGb row a; if not, `leftover: Some` is stated as untested (4.3 item 4).
6. A test can create a link entry (junction or directory symbolic link) under a scratch folder without administrator rights and without a `.cmd` (AGENTS 4): S2-CGb row a. If only through a small helper, the row asks for it in `hbs_testkit`; if not at all, the link rule is tested on the pure function that maps a directory entry's attributes to `EntryKind`, and the limit is stated.
7. `Tree::set_rows` with 50 000 rows on the test platform: S2-CGa row 1 measures and reports the time (OD-46).
8. gpui's window should-close callback can be answered "no" and the window closed later by the app: S2-CGa row 2.
9. A JSON text decoded with `serde_json` into derived structs with `deny_unknown_fields` is refused when a member is repeated and when a member is unknown: S2-CGa row 2 (layout text) and S2-CGb row a (UI state), each with a test over a hand-written text. This is what lets both crates do without a third private duplicate-refusing reader beside `hbs_wire` and `hbs_rpc` (AGENTS 10); if it does not hold, the row stops and the lead decides between a shared reader and an explicit exception.
10. The stage-1 `hbs_files::parse_toml` tree gives the value and the byte range of a root key and refuses duplicate keys (settings read without contract 23): S2-CGb row a.

(The first plan asked whether the test clipboard carries multi-line text; `crates\hbs_ui\tests\editor\cases.rs` already replays such text, so the question is closed.)

## 10. The work cut

### 10.1 Contract packages

| Package | Contracts | Base needs | Touches | Rows |
|---|---|---|---|---|
| S2-CGa | 28 kit share, 48 | main after stage 1; the lead's answers to OD-2, 4, 5, 6, 8, 9, 18, 21, 22, 27, 46; **all six** reference sections of 12 item 1 on main (so that no fixed keymap or pinned rule is written before its source); the `ux.md` 7.1 and 9 rows on main | `crates/hbs_ui/src/**`, `tests/**`, `examples/**`, `NOTICE.md`; `crates/hbs_shell/src/**`, `tests/**`; `docs/interfaces/hbs_ui.md`, `hbs_shell.md`; `protected crates/hbs_shell/Cargo.toml`, `protected Cargo.lock` | 0 scaffold (modules, fixture files, test modules, gallery pages); 1 editor additions (`Decorations::new`, options, line-move rows, menu, the probes of 9 checks 4 and 7) and the tab change with the six adapted places of G-13, fixture and document; 2 shell additions with fixtures and document. One writer, rows in order: row 1 edits two files of `hbs_shell` |
| S2-CGb | 27 | **row a**: main after S2-CGa (lock order); answers to OD-12 to 16, 18, 23, 30, 33, 38, 42. **Row a2**: N part 1 and part 2 merged, S2-G3 merged (G-14); answers to OD-9, 43 and B-3 (b), (c). **Row b**: N part 3 merged, S2-G3b merged (G-14); answers to OD-32, 34, 39, 41, 45 and B-4 (a) to (c), B-5 (b), (c) | `crates/hbs_workspace/src/**`, `tests/**`; `docs/interfaces/hbs_workspace.md`; `protected crates/hbs_workspace/Cargo.toml`, `protected Cargo.lock` | a: documents additions, project scan, context, navigator, settings read, UI state. a2: file kinds, test index, `unsaved`, settings write with `set_cases()`, the excerpt accessor, `move_lines`, `app_places`. b: registries, analysis, completion, `analysis_example()`, the N include lists |
| S2-CGc | 28 view share, 49 | **row c1**: S2-CGa and S2-CGb row a merged; answers to OD-7, 10, 11, 17, 19, 20, 24, 26, 37, 44. **Row c2**: S2-CGb row b merged, S2-G2 and S2-G7 merged (G-14); answer to OD-40 | the four new crate folders; `docs/interfaces/hbs_view_source.md`, `hbs_view_explorer.md`, `hbs_view_settings.md`, `hbstudio.md`; `protected Cargo.toml`, `Cargo.lock`, the four new `Cargo.toml` (all manifest and lock edits in c1; c2 edits none) | c1: the four crates enter the workspace; `hbs_view_source` part-1 surface, `hbs_view_explorer`, `hbs_view_settings`, `hbstudio` part 1, their fixtures, harnesses and documents; the probes of 9 checks 1 and 3; the `[[example]]` entry of S2-GM. c2: `hbs_view_source` part-2 surface (`SourceServices::with_analysis`, the four tables, `OutlineView`), `scenario` fixtures, `hbstudio` part 2 (`AppInputs::with_pack_places`, the `Models` accessors, `COMMANDS_PART2`), the include lists, the part-2 sections of both documents |

**Lock order.** Only one package that edits the root manifest or the lock file runs at a time, across both lanes (`lead.md` 4). The G rows that do, in their order: S2-CGa, S2-CGb row a, S2-CGc row c1, S2-CGb row a2, S2-CGb row b. They run **one after the other**, each on a main that holds the one before, and the lead places the lock-editing rows of the N contract package ([N 7.1] row c) between them. No row is rebased and no lock change is merged by hand: a row is merged with `--no-ff` at its reported commit, and a conflict means abort and cut the row again on the new main (`lead.md` 10). Merged rows before the package ends are the stage-1 pattern (ADR 0026, `S1-C\decisions.md` 8).

Acceptance of each: the skeleton compiles; every real function and every fixture has its test; tables pass the G-3 tests; the probes of section 9 are answered; documents state guarantees, "must not assume", caller duties, case lists and sources; no later scope needs a manifest, lock, policy, fixture, harness or document edit; the full gate passes.

### 10.2 Wave packages

Common (as stage 1): `base` = the main commit with the contract; no protected entry; no entry for `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/<crate>.rs`, `examples/gallery/main.rs`, `docs/**`. Reviews: none of these crates is on the ADR 0026 list, so core gate plus the lead's intake check.

| Id | Wave | Crate, content | Scope globs | Extra `crate` | Reads | Acceptance |
|---|---|---|---|---|---|---|
| S2-G1 | 1 | `hbs_ui`: decorations, options, line-move rows, menu, diagnostic actions, tab re-press | `crates/hbs_ui/src/editor/**`, `crates/hbs_ui/src/tabs.rs`, `crates/hbs_ui/src/theme.rs`, any kit file row 1 named (9 check 4), `crates/hbs_ui/tests/decorations/**`, `tests/completion/**`, `tests/tabs/**`, `examples/gallery/decorations.rs`, `examples/gallery/completion.rs`, `crates/hbs_ui/NOTICE.md` | `hbs_shell` | `hbs_ui.md` (46.3 to 46.15, section 28 with its case lists), reference completion and diagnostics sections, [ux 4], [ux 9] | 1.2 "contract 28, kit share"; the stage-1 editor and tab tests pass unchanged; stub variant removed |
| S2-G2 | 1 | `hbs_view_source` part 1 | `crates/hbs_view_source/src/*.rs`, `crates/hbs_view_source/tests/part1/**` | none | `hbs_view_source.md` part 1, `hbs_workspace.md`, `hbs_ui.md` 46.3 to 46.13, [ux 4.2 to 4.7] | 1.2 wave 1 (ACC-2.10) |
| S2-G3 | 1 | `hbs_workspace` part 1 | `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/project/**`, `tests/documents2/**`, `tests/settings/**`, `tests/ui_state/**`, `tests/navigate/**` | none (no other G crate uses it yet) | `hbs_workspace.md`, `hbs_files.md` (stage-1 sections), `quality-rules.md` 2 | 1.2 "contract 27, part 1"; the stage-1 document tests pass |
| S2-G3b | 2 (first) | `hbs_workspace` part 1b | `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/index/**`, `tests/settings_write/**`, `tests/places/**` | `hbs_view_source`, `hbs_view_explorer`, `hbs_view_settings`, `hbstudio` (those merged) | `hbs_workspace.md`, `hbs_script.md` (tests, `id`, `tags`), `hbs_files.md` (range patches, kinds, places), `hbs_text.md` (line move) | 1.2 "contract 27, part 1b"; needs row a2, S2-N3, S2-N4a, S2-N8; the stubs of row a2 removed |
| S2-G4 | 2 | `hbs_shell`: finder, window close, prompt, notices, keys, layout text | `crates/hbs_shell/src/*.rs`, `crates/hbs_shell/tests/finder/**`, `tests/window/**`, `tests/prompt/**` | none | `hbs_shell.md` with its case list, `hbs_ui.md` (picker, modal, tabs), reference 9, 10 and the file finder section | 6.4; needs S2-G1 merged (tab change) |
| S2-G5 | 2 | `hbs_view_explorer` | `crates/hbs_view_explorer/src/*.rs`, `crates/hbs_view_explorer/tests/explorer/**` | none | `hbs_view_explorer.md`, `hbs_workspace.md` (project, navigator), `hbs_ui.md` 46.18, reference project panel section | 7.2 item 6; needs S2-G3b |
| S2-G6 | 2 | `hbs_view_settings` | `crates/hbs_view_settings/src/*.rs`, `crates/hbs_view_settings/tests/settings/**` | none | `hbs_view_settings.md`, `hbs_workspace.md` (settings), [ux 11], reference 3.2, 3.5 | 7.3 item 7; needs S2-G3b |
| S2-G7 | 2 (last) | `hbstudio`: assembly part 1 | `crates/hbstudio/src/*.rs`, `crates/hbstudio/tests/start/**`, `tests/finder/**` | none | `hbstudio.md`, `hbs_shell.md` 46.10 and section 48, the three view documents | 1.2 wave 2 (ACC-2.7 first half, ACC-2.11); needs S2-G2 to S2-G6. After its merge a GUI can be started (ADR 0024 D) |
| S2-G8 | 3 (first) | `hbs_workspace` part 2 | `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/registry/**`, `tests/analysis/**` | the three views, `hbstudio` | `hbs_workspace.md`, `hbs_script.md`, `hbs_catalog.md`, `hbs_files.md`, `hbs_plan.md` (completion), design 5, 6.9, 6.10 | 1.2 "contract 27, part 2"; needs row b, S2-N4a, S2-N4b, S2-N6, S2-N7, S2-N8, S2-N9a |
| S2-G9 | 3 | `hbs_view_source` part 2 | `crates/hbs_view_source/src/*.rs`, `crates/hbs_view_source/tests/part2/**` | `hbstudio` | `hbs_view_source.md` part 2, `hbs_ui.md` section 28, design 5, 6.9, 6.10 | 1.2 wave 3 (ACC-2.7 second half); needs S2-G1, S2-G8, row c2 |
| S2-G10 | 3 (last) | `hbstudio`: assembly part 2 (outline panel, four editor commands, registries and analysis wired, joined scenario) | `crates/hbstudio/src/*.rs`, `crates/hbstudio/tests/scenario/**` | none | `hbstudio.md` | the joined run of 1.2 wave 3; no stub marker left in `hbstudio` |
| S2-G11 | 4 | `hbs_workspace` part 3 (plan, registry and bench layers, files beside the document) | `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/derived/**` | `hbs_view_source`, `hbstudio` | `hbs_workspace.md`, `hbs_plan.md`, `hbs_files.md` (closure, profile chain) | 1.2 "contract 27, part 3"; needs S2-N9 (N9b); `LayerReason::NotInThisStage` and the last stub marker of the crate removed |
| S2-GM | after S2-G2 | measurement example (not an acceptance by time) | `crates/hbs_view_source/examples/measure/**` (the `[[example]]` entry is written by S2-CGc) | none | `quality-rules.md` 1, [ux 4.6], [ux 4.7] | the example runs without a window under the build token and prints, as `quality-rules.md` 1 requires of a report: the build (profile and commit), **the window size in rows and columns it laid out**, the sample count, median, p95, p99, maximum, and **whether load was controlled** (what else was building, stated by the runner) for: one typed character, one frame of scrolling, in a 10 000-line document and in a document of `DOCUMENT_MAX_BYTES` (with one very long line variant); its windowless test checks that every one of these fields is printed. The report states that the test platform's text system is not the Windows one. The lead decides GD-15 and GD-21 from it (OD-25) |

**One crate, several packages (G-16).** S2-G3, S2-G3b, S2-G8 and S2-G11 share `crates/hbs_workspace/src/*.rs` and run one after the other, each on a base that holds the one before; S2-G2 and S2-G9, and S2-G7 and S2-G10, likewise. The test folders of one crate are split by module name, and a later package cannot edit an earlier folder. So the earlier package asserts nothing that the later one changes:

| Earlier → later | The earlier package's tests do not assert |
|---|---|
| S2-G3 → S2-G3b | anything about `kind`, `index`, `unsaved`, `set`, `reset`, `move_lines` (they are not in its surface: row a2 adds them after it) |
| S2-G8 → S2-G11 | `plan`, `inputs`, `unsaved_inputs`, or the state of the `Registry` and `Bench` layers; they assert the `Text` layer, the key, the scheduling and completion |
| S2-G2 → S2-G9 | that there are no decorations; the `TargetNotInThisStage` notice; line ids after a move; an indent width other than with two-space files |
| S2-G7 → S2-G10 | that `COMMANDS` and the panel `탐색` are everything registered (they assert that each is registered); anything about a `Test` target beyond "the document opens" |
| S2-G9 ∥ S2-G11 | `hbs_view_source` never names `LayerReason::NotInThisStage`: a reason its table has no row for is shown with the fixed phrase `이 버전이 모르는 값` and the value's spelling (FB-2), so S2-G11 can remove the variant whichever merges first |

No two packages that are in flight at the same time share a path. Within wave 2, S2-G5 and S2-G6 touch different crates and can run together.

### 10.3 Order and worktrees

The G lane has two warm worktrees (`g1`, `g2`; `lead.md` 6). The build slots are two for the N and the G lane together: when both G worktrees build, no N package builds, and waiting for a slot is normal (AGENTS 6). The table is the order of starts; "needs" are merges on main.

| Step | Worktree `g1` | Worktree `g2` | Needs |
|---|---|---|---|
| 1 | S2-CGa (rows 0, 1, 2) | - | the answers and the six reference sections (12 item 1) on main |
| 2 | S2-G1 (wave 1) | S2-CGb row a | S2-CGa (for row a: the lock order) |
| 3 | S2-CGc row c1 | S2-G3 (wave 1) | S2-CGa and row a |
| 4 | S2-G2 (wave 1), then S2-GM | S2-G4 (wave 2) | c1; S2-G1 for S2-G4 |
| 5 | - | S2-CGb row a2 | S2-G3; N part 1 and part 2 |
| 6 | - | S2-G3b (wave 2, first) | row a2; S2-N3, S2-N4a, S2-N8 |
| 7 | S2-G5 (wave 2) | S2-G6 (wave 2) | S2-G3b, c1 |
| 8 | S2-G7 (wave 2, last) | S2-CGb row b | S2-G2, S2-G4, S2-G5, S2-G6 for S2-G7; S2-G3b and N part 3 for row b |
| 9 | S2-CGc row c2 | S2-G8 (wave 3, first) | row b, S2-G2, S2-G7 for c2; row b, S2-N4a, S2-N4b, S2-N6, S2-N7, S2-N8, S2-N9a for S2-G8 |
| 10 | S2-G9 (wave 3) | S2-G11 (wave 4) | S2-G1, S2-G8, c2 for S2-G9; S2-G8 and S2-N9 for S2-G11 |
| 11 | S2-G10 (wave 3, last) | - | S2-G7, S2-G9 |

- If the N contracts are late, steps 1 to 4 still run: wave 1 of the G lane, the shell package and the first three contract rows need nothing from stage 2 of the N lane (3.2). The first runnable app (S2-G7) needs N part 2 and three N wave packages (through S2-G3b), nothing of N part 3: row b is deliberately after S2-G3b and not before it.
- Packages that run side by side have disjoint scopes. Each is merged with `--no-ff` at its reported commit and the lead runs the full gate after the merge (`lead.md` 10). Where a package lists another G crate as an extra crate (S2-G8: `hbstudio`; S2-G11: `hbs_view_source`), the table of 10.2 is what keeps the other crate's tests true whichever merges first; if the full gate fails after the second merge, the lead cuts a fix package. Nobody rebases a reported commit (AGENTS 7).
- The last G merge of the stage leaves no stub marker in the seven crates and the gallery; the lead runs `-Mode full -StageEnd` after the last merge of both lanes.
- After S2-G7 merges a GUI can be started (ADR 0024 D). Agents never start it (AGENTS 4).

## 11. Open decisions

"Blocks" names the unit that cannot write its skeleton, fixture or document without an answer; "can build" = a constant, string or table row that a small contract change can replace.

| # | Question | Options and impact | Recommendation | Blocks |
|---|---|---|---|---|
| OD-1 | Design 12's stage-2 table has no package that implements contract 27 in `hbs_workspace` and none for the `hbs_ui` share of contract 28, though `interfaces.md` 3.3 lists both crates | (a) add S2-G1, S2-G3, S2-G3b, S2-G8, S2-G11 (and S2-G10) to the table as in 10.2: wave 3 gets an inner order (workspace part 2 before source view part 2), G gets a wave-4 package; (b) put the work into the view packages: breaks "one crate directory per package" and the kit boundary (`interfaces.md` 4.3) | (a). Design 12 change by the lead with an ADR line | the cut (10) |
| OD-2 | No contract number covers the shell's stage-2 additions and the three new crates | (a) two new numbers, one for `hbs_shell` stage 2 and one for the first runnable app, as ADR 0024 E did with 43 to 47; (b) fold the shell into 28 and the crates into 27: one document then describes unrelated crates | (a); the lead assigns the numbers. **Clash:** this plan uses 48 and 49 as working numbers and the N plan proposes 48 for the command line of `hbs_cli` [N OD-7]; one of the two moves | S2-CGa row 2, S2-CGc |
| OD-3 | Where completion candidates are computed (design 5 names the source, no crate) | (a) a pure function in `hbs_plan` (contract 25); (b) a module of `hbs_workspace`; (c) in the view | **closed by the N plan as (a)**: `hbs_plan::complete` [N 4 contract 25, N OD-34], body S2-N9a, with the order and the one reference table owned by contract 25. The lead confirms it by answering N OD-34. Still asked of that contract: B-5 (b) and (c) | S2-CGb row b, S2-G8 (through N OD-34) |
| OD-4 | The six token colours ([ux 4] says six, [ux 10] leaves them open) | (a) keyword, name (role, argument name, handle), command (`role.command`, group name), literal (numbers with unit, enum words, booleans), text (titles, quoted text, paths), comment; everything else in `editor.foreground`; colours from the One syntax values (keyword, variable, function, number, string, comment); TOML: table header → keyword, key → name, values → literal or text; (b) another six | (a) [ours]. Needs six theme tokens in `ux.md` 9 and the reference (12) | S2-CGa row 1, the `ux.md` 9 rows |
| OD-5 | What is drawn between an edit and the next analysis | (a) keep decorations shifted by the edit, marks drawn muted and recorded stale; (b) drop all at once (as find matches): the text flickers to one colour on every key; (c) keep and draw as current: shows a stale diagnostic as current (breaks I3) | (a). Token colour is presentation and claims nothing; a mark is a claim, so it is marked stale | S2-CGa row 1 |
| OD-6 | How an inline diagnostic is shown, and the keys for next/previous diagnostic and quick fix. The reference has no section | (a) underline plus the message of the mark under the caret in a strip of the widget (keyboard-reachable, icon and words); keys from the reference section once written; (b) message at the end of the row; (c) hover popover only: pointer-only, fails UI-10 | (a) [ours] until the reference section exists; on the checklist | S2-CGa row 1 (keys: can build) |
| OD-7 | Where the outline is (design 10: "outline 패널"; contract 28 puts it in `hbs_view_source`) | (a) a panel `개요` in the left region, exported by `hbs_view_source` as a second view (one crate, two views: a stated exception to "패널 하나에 뷰 크레이트 하나", forced by the contract list); (b) a finder overlay over the outline rows (Zed also has such a picker); (c) both | (a); (b) can be added later through `open_finder` at no contract cost | S2-CGc, [ux 1] list |
| OD-8 | What triggers completion and which keys accept | (a) triggers: name characters, `.`, `=`, `$`, and the explicit key; accept and menu keys from the reference section; (b) explicit key only | (a) [ours]; the key rows wait for the reference section | S2-CGa row 1 (can build) |
| OD-9 | Does a line move keep the `LineId`s of the moved lines (`S1-C\decisions.md` 6 item 4 deferred this to contract 28 as a widening of 13) | (a) yes: contract 13 gains an id-keeping move [N "Contract 13, widened", N OD-35: row a, S2-N3]; the kit's move request names its rows (`LineMove`, S2-CGa row 1); `Documents::move_lines` passes it on (row a2, S2-G3b); the source view uses it from part 2 (S2-G9). I2 then holds for moves, and stage-3 selection and stage-5 breakpoints follow a moved line; (b) no: moved lines get new ids; the N row and S2-N3 do not exist, `LineMove` and `move_lines` are not written, and `hbs_view_source.md` states the limit | (a); one answer for OD-9 and N OD-35. Part 1 of the view asserts bytes only, so wave 1 does not wait for S2-N3 | S2-CGa row 1 (the field), S2-CGb row a2, N row a |
| OD-10 | Line break for a text without any (GD-7, [ux 10]) | (a) LF; (b) CRLF (what Zed uses on Windows, [Z 8.11]) | (a) [ours]: the format's examples and tools write LF and git does not convert; on the checklist | S2-CGc (a constant) |
| OD-11 | Indent width for TOML files | (a) 2, as the tools' width for `.hbt` (6.2); (b) 4 | (a) [ours] | can build |
| OD-12 | New document and "save as" ([ux 2.1.1] puts file open and new document in the stage-2 assembly; save as was left to this contract) | (a) untitled documents and save as: `DocumentSnapshot.path` becomes optional (breaks the stage-1 surface and its fixtures), needs a path dialog at save; (b) a new document is created with its path chosen first (`Documents::create`), dirty until first saved; save as is not taken and is a written difference; (c) neither in stage 2 ([ux 2.1.1] amended) | (b): no acceptance needs more, the surface of 45 stays | S2-CGb row a |
| OD-13 | Saving over a file changed on disk (GD-14 left reload and overwrite here) | (a) a three-answer question `다시 읽기` / `덮어쓰기` / `취소`; reload is one undoable history step; (b) reload clears history: the user's edits are gone for good; (c) keep refusing only | (a) | S2-CGb row a, S2-CGc (`hbstudio` strings) |
| OD-14 | Second cause of a failed save [CG 11.1] | (a) `SaveError::Io` carries `leftover`; (b) keep the stage-1 shape | (a): a hidden leftover file is a swallowed error (ER-4) | S2-CGb row a |
| OD-15 | `notify` and `cx.observe` on model entities [CG 11.3] | (a) events only, in every service; (b) events and `notify` | (a): one way to learn of a change, and the event says which thing changed | S2-CGb |
| OD-16 | Settings file format and names | (a) TOML `settings.toml`, edited by range patches of `hbs_files` (comments and unknown keys keep their bytes; duplicate keys already refused), UI state as JSON `ui-state.json` decoded into typed structs (9 check 9); (b) JSON for both (Zed's format): no comments, rewriting moves bytes | (a). Reading works on the stage-1 `parse_toml` (9 check 10). Writing needs the range patches of contract 23: OD-33 | S2-CGb row a |
| OD-17 | Where the settings screen lives | (a) a second window (reading R-1 of [ux 11] and reference 3.2). Its text fields are outside the main window's root bindings, so the stage-4 contract must make the "안전 상태로" key of [ux 2.2] reach it or move the screen (the same note as OD-20; recorded in `hbstudio.md`, 7.4 item 15); (b) a tab in the center strip: `escape` as a close key then conflicts with tab rules | (a), if 9 check 3 holds | S2-CGc |
| OD-18 | Saving the layout with the open tabs (GD-18) | (a) `LayoutState` stays version 1; the shell gains a text form; open paths and recent folders live in the workspace's UI state; a rejected UI-state file is kept aside under another name; (b) `LayoutState` version 2 with tab ids: the shell would persist the registrant's ids and a saved state could name tabs the next start cannot open | (a) | S2-CGa row 2, S2-CGb row a |
| OD-19 | Start behaviour | (a) reopen the last folder and its tabs (never unsaved text); (b) start empty with a recent list only | (a): [ux 1] lists open tabs as auto-saved UI state | S2-CGc |
| OD-20 | How a folder and a new file path are chosen | (a) the system path dialog (gpui); not driven by tests; it takes the window's keys while open, which is harmless before stage 4 and must be revisited by the stage-4 contract (a connected real bench, [ux 2.2]); (b) an in-app path picker now: no system dialog ever, at the cost of a new screen | (a) for stages 2 and 3, with the stage-4 note | S2-CGc |
| OD-21 | The confirmation when a window with dirty tabs closes (GD-20) | (a) one question listing the titles, answers `모두 저장` / `저장 안 함` / `취소`, flow of 6.3 item 6; (b) one question per tab | (a) | S2-CGa row 2 |
| OD-22 | Ranking in the file finder (the reference section of 12 item 1 (v) comes first; what it leaves unconfirmed is [ours]) | (a) rule of 6.3 item 2 (file name first, then relative path); (b) match on the whole relative path only | (a) [ours]; on the checklist | S2-CGa row 2 (can build) |
| OD-23 | Explorer rules beyond what the reference section of 12 item 1 (iv) confirms: what is listed, what a press opens, file operations, refresh | (a) as 4.3 items 7, 8 and 10 and 7.2: dot folders, `target` and `runs` not listed; links listed and not followed; kit tree activation; tests as children; no file operations; manual refresh; (b) list everything; (c) file operations now | (a) [ours]; each line a written difference in [ux 2.1] | S2-CGb row a, S2-CGc |
| OD-24 | Where the status item views live and what they show | (a) in `hbstudio`, kit parts only (7.4 item 7), plus a message item; (b) the shell draws the document state from `set_tab_dirty` and a new `set_tab_saving` (contradicts `hbs_shell.md` 46.10 "셸은 그 항목을 만들지 않는다"); (c) a view crate | (a). Icons from the kit's present set; if none fits, the package reports and the lead orders the asset | S2-CGc |
| OD-25 | How the stage-2 measurement runs (GD-15, GD-21) | (a) a windowless example run by the lead (CPU-side time, test platform text system, labelled as such) and, optionally, the same example with a real window run by the owner; (b) owner-run only | (a) | S2-GM |
| OD-26 | App menu content ([ux 10]) | (a) a flat list of the five working entries; groups when there are more; (b) the four groups now | (a) | S2-CGc (can build) |
| OD-27 | Keys added to the shell's fixed keymap | (a) `ctrl-p` and `ctrl-,` (both already in [ux 7.1]); everything else of [Z 9.9] not taken (6.3 item 12); (b) also `ctrl-n`, `ctrl-o`, `ctrl-shift-w`, `ctrl-q` | (a) | S2-CGa row 2, the `ux.md` 2.1.1 differences |
| OD-28 | Hard links as one document, and keeping attributes on save (GD-14 d) | (a) not in stage 2 (no user file needs it yet); they stay open and named in `hbs_workspace.md`; (b) now, with Win32 calls | (a) | nothing |
| OD-29 | Read-only mode of the editor (46.15) | (a) not in stage 2; the stage that first needs it (run in progress, armed DUT profile) widens the kit; (b) now, without a consumer | (a) | nothing |
| OD-30 | The explorer's test index: saved bytes or the open buffer | (a) saved bytes, rebuilt on save and rescan (matches I9: what would run), with rows of a file that has unsaved edits labelled as rows of the saved bytes (7.2 item 2); (b) the buffer when the file is open | (a) | S2-CGb row a2 |
| OD-31 | Where the token classes of a `.hbt` text come from (C-2) | (a) contract 22 adds a pure function from document and script to ranges with a closed class enum; (b) `hbs_workspace` derives ranges from the tree; (c) the view does it | **closed by the N plan as (a)**: `hbs_script::tokens` and `TokenClass` [N 4 contract 22], bodies S2-N4a. The class list against the six colour kinds is fixed by the contract-22 author and reported [N OD-33]; `token_kind` (row c2) is written from that list | `token_kind` in S2-CGc row c2 (through the N row) |
| OD-32 | Shape and title of a quick fix (C-1) | (a) one fix per diagnostic through `hbs_script::quick_fix` [LANG OD-L-5 a]; `Analysis` attaches the patches to the finding; the menu title comes from a table in `hbs_view_source` keyed by the kind's spelling, with a copy test and a test that every kind [LANG 3.2 item 10] lists has a row; (b) contract 22 also gives a title per kind: one more reference text in the N corpus; (c) no menu, the key applies the fix at once: no chance to see what will change | (a) [ours]; titles go on the checklist | S2-CGb row b, S2-CGc row c2 |
| OD-33 | Settings writes need `hbs_files` range patches that enter with contract 23 and have bodies only after S2-N8 (C-7) | (a) split: settings read in row a and S2-G3 (wave 1), settings write in row a2 and S2-G3b after S2-N8; `hbs_view_settings` (S2-G6) waits for S2-G3b; (b) `Settings` writes with its own small patch code: a second TOML writer beside `hbs_files` (AGENTS 10: no duplicate implementation); (c) the settings file becomes JSON written whole: comments and unknown keys lose their bytes (I1) | (a). Design 12 wave 2 gets the inner order of 3.2 | S2-CGb rows a and a2, S2-G3b, S2-G6 |
| OD-34 | Which bytes the derived plan uses for files other than the edited document (imports, the DUT profile chain, the procedure file) | (a) the saved bytes on disk, read through `hbs_files` when the workspace input generation changes; the key holds that generation, the analysis lists each file read with its digest, every `Saved` and every rescan makes the `Registry` and `Bench` layers stale at once, and a file read from disk while it is open with unsaved edits is named on screen (4.3 items 9, 19, 22); (b) the open buffer when the file is open, else disk: the key must hold other documents' revisions and every edit of a group file re-analyses its importers | (a): it is what a run would read (I9), and it keeps one analysis per document. The limit is shown in the strip, not only stated in `hbs_workspace.md` | S2-CGb row b, S2-G11 |
| OD-35 | Which packs the editor's registry offers in stage 2: the `states` argument of `load_registry` (C-4) | (a) every selected pack contributes its static declarations whatever its state; the state is carried and shown; (b) only product packs until stage 3; (c) read the per-PC store now | **closed by the source as (a)**: [Data D-4.2, OD-D-34 a] and [N OD-4 a] say so for contract 26. The workspace passes an empty `states`; a pack not named there is never `Enabled` (B-4 b); the state is shown wherever a declaration of such a pack is (4.3 item 16). What remains for the lead is the design wording and the word: OD-39 | S2-CGb row b (through N OD-4) |
| OD-36 | A hint mark | (a) kit mark kinds follow `hbs_schema::Severity`; (b) `MarkKind::Hint` now, without a producer | **closed otherwise**: the kit has four presentation styles (`MarkStyle`), which the gallery page uses, and no severity; the view's table maps the severities of contract 14, `Hint` included if [N OD-21] adds it. No G row waits for that answer | nothing |
| OD-37 | When the G rows that need no N contract start (C-11) | (a) S2-CGc in two rows and S2-CGb in three: c1 (four crates, part-1 surfaces) on S2-CGa and row a; row a2 after N part 2; row b after N part 3; c2 after row b. Types that a later row extends have private fields and accessors (G-14); (b) one row per package after all N contracts: `hbs_view_source` part 1, the wave-1 package of design 12, starts only when contracts 22 to 26 are merged; (c) the later types are declared early as opaque placeholders: types that change at once | (a) | S2-CGb, S2-CGc, S2-G2, S2-G3 |
| OD-38 | `settings.toml` has two writers: the settings window (`Settings::set`) and the same file opened as a document (`설정 파일 열기`) | (a) both writers compare before they replace: a settings write reads the file first and writes nothing when it differs from what the service last read (4.3 item 34), a document save already refuses `ChangedOnDisk`; after the document is saved the assembly calls `Settings::reload`; an open, clean document of the file is not re-read by itself (I9) and meets the question at its next save; (b) `Settings::set` is refused while the file is an open document: the model must then know the document service, and a clean open tab blocks the settings window; (c) the settings window edits through `Documents` when the file is open: two code paths for one write | (a): neither side can replace bytes it did not read, with one rule each | S2-CGb row a (the state `changed_on_disk`), row a2 |
| OD-39 | A pack that is found but not enabled on this PC resolves lines in the editor ([Data OD-D-34 a], [N OD-4 a]), while design 6.9 defines `unresolved` as "허용된 팩 가운데 … 주는 것이 없다" and design 4 speaks of trust | (a) follow contract 26: the line resolves, and every G surface that shows a declaration of such a pack shows the pack's state (4.3 item 16); the lead adds a fixed phrase for "not enabled" to [ux 3] (proposal `허용 안 됨`; `개발 중` and `허용 뒤 바뀜` exist) and amends the 6.9 sentence by the same ADR that records N OD-4; (b) the workspace hides such packs from the editor's registry: contradicts contract 26, makes the example project's own pack unresolved until stage 3, and puts a second admission rule in a model crate | (a). It narrows a sentence of design 4, so the lead decides with N OD-4 whether the owner is asked (`lead.md` 13) | S2-CGb row b, S2-CGc row c2 (the phrase), S2-G9 |
| OD-40 | The words of the three (with [N OD-21]: four) diagnostic severities in counts and on marks. `오류` is a fixed verdict word of [ux 3] and may not be used for another meaning | (a) `풀리지 않음` for unresolved (the fixed phrase), and a new axis "진단" in [ux 3] with `문제` (error), `경고` (warning), `힌트` (hint), added by the lead; (b) [ux 3] is amended so that `오류` may also label an error diagnostic: one word, two meanings; (c) icons and numbers only: breaks "아이콘 + 문구" | (a) [ours]; `SEVERITY_LABELS` carries them and a copy test checks each against [ux 3] and against the 판정 labels | S2-CGc row c2 (can build), the `ux.md` 3 rows |
| OD-41 | Which file is the profile of a name in a `duts` line (CHK-6 needs every listed profile; the context holds one path) | (a) the rule the command line uses when it loads a test, as one function of `hbs_files` that both loaders call (B-3 d); (b) the sibling rule of `extends`: `<name>.dut.toml` beside the context's profile (`resolve_sibling`); (c) only the context's profile is checked and the `Bench` layer says that the others were not: honest but weaker than CHK-6 | (a); until it exists, (c) is what stage 2 can build without inventing a rule. Never a `dut-profile-unknown` finding for a profile the editor did not look for | S2-CGb row b, S2-G11 |
| OD-42 | [ux 11]: "잘못된 값과 깨진 파일은 … 고치기 전에는 파일을 덮어쓰지 않는다". May another key be written while one value of the file is invalid? | (a) yes: a range patch leaves the invalid bytes as they are, so the invalid value is not overwritten; the reading is written into `hbs_workspace.md` and [ux 11]; (b) no write at all while any value is invalid: the user must fix the file by hand before the font size can be changed from the screen | (a) | S2-CGb row a (document), row a2 |
| OD-43 | The places of the app (roaming and local folder, product and user pack place) are needed by `hbs_cli` and by `hbstudio`; `layers.json` lets neither reach the other's crate, and the first plan wrote the rule in three places | (a) one function in `hbs_files` (contract 23, N part 2), which `hbs_cli` calls and `hbs_workspace` passes on to the assembly (B-3 c); `dependencies.md` already lists the known-folder use for `hbs_files`; (b) `hbs_workspace` makes its own known-folder call and builds the pack places itself: two copies of one rule, and the input digests of GUI and engine agree only while the copies do (HB-20) | (a), as a request to the N plan: today it has the call inside the command-line contract, bodies in wave 5 [N 4 contract 48] | S2-CGb row a2, S2-G3b, S2-G7 (the real `main`) |
| OD-44 | Where notices that were not seen yet are kept (a status item showing only the latest loses the others) | (a) a pure `NoticeLog` in `hbstudio`, the one written exception to G-9, with a table test; (b) a `Notices` entity in `hbs_workspace`: the model would hold presentation state of one window | (a) [ours]; the look is on the checklist | S2-CGc row c1 |
| OD-45 | What the `Registry` layer needs: can `hbs_plan::build` run with a registry and without a DUT profile (B-5 a)? And what the two layers say between S2-G8 and S2-G11 | (a) `build` runs without a profile and reports the registry-layer findings; the `Bench` layer is then `Unavailable(NoDutProfile)`; (b) it cannot: both layers are `Unavailable(NoDutProfile)` in the app of stage 2 (no picker), and the editor shows binding findings only in tests. Either way the layers are `Unavailable(NotInThisStage)` until S2-G11, and the scenario fixture asserts the `Text` layer only, so it does not depend on the answer | the answer is contract 25's; (a) is what CHK-1 describes | S2-CGb row b (document text), S2-G11 |
| OD-46 | The kit tree takes every expanded row in one batch and checks it on the foreground (`hbs_ui.md` 46.18); the explorer may hold 50 000 rows | (a) build the batch on the background executor and accept the foreground check, if the measurement of 9 check 7 is under 1 ms (PF-3); (b) S2-CGa row 1 widens the kit tree to take a row source that it asks for visible rows only (as `EditorSource`): more kit work in the contract and in S2-G1; (c) lower `ScanLimits::PRODUCT.entries` | (a) if the number allows, else (b); the lead decides from row 1's report before row 2 is merged | S2-CGa row 1, S2-G5 |

## 12. Follow-ups for the lead

Documents the contract authors do not edit, in the order they are needed.

1. **Zed reference (document package before S2-CGa, like S1-Z1).** New sections, from behaviour and public documents only: (i) completion: menu, aside documentation, what triggers it, accept and dismiss keys, the "Windows 기본 키" table; (ii) diagnostics in the editor: underline, inline text, popover, next/previous and code-action keys; (iii) outline: panel and picker, default dock; (iv) project panel tree: what a press, double press, `enter` and `space` do, what is hidden by default, file operations and their keys; (v) file finder: matching, order with an empty query, keys; (vi) what the documents say on restoring a session and on system versus in-app path prompts. **All six are on main before S2-CGa starts** (10.1): S2-CGa fixes keymaps and the finder rule, and c1 the explorer rules; a section that arrived later could only be applied by a contract change. Every "확인하지 못함" stays one, and the contract marks its own value [ours] there (G-12).
2. **`ux.md`** (package after the answers): 7.1 (nothing new if OD-27 a; the note that `ctrl-p` and `ctrl-,` are now shell keys); 9 (six syntax tokens, OD-4); 2.1 and 2.1.1 (differences of OD-12, 20, 21, 23, 27; window close; restore); 2.1.2 (finder rules, the result bound); 4 and 4.1 (completion, diagnostics, outline rules as [출발점]; stale marks); 4.7 (overwrite only of the version that was shown); 10 (close the rows: token colours, default line break, window-close confirmation, open tabs, status item place, menu); 11 (second window, broken-file button, the changed-on-disk banner, the reading of OD-42); 1 (the panel `개요` and the three status items); **3: new words are needed** (the first plan said none): the diagnostic severity labels (OD-40), the phrase for a pack that is not enabled (OD-39), and the messages `찾는 중` (now also for a scan and for an analysis that has not arrived), `저장된 내용 기준`, `태그를 읽지 못함` as messages of the explorer.
3. **Design 12**: the stage-2 table gains the packages of OD-1; the sentence on reference sections moves project panel and file finder before stage 2 wave 2 (as [ux 12] already says) and adds diagnostics and outline. **Design 10**: the same timing sentence. An ADR (stage-2 screen decisions) records the answers.
4. **`interfaces.md`**: numbers and rows for OD-2; 4.3 and 4.4 gain the stage-2 guarantees after the merges (keymap twelve rows; finder; window close).
5. **Dependency ledger**: the new users of 9.
6. **Cross-lane requests to the N plan** (section 3, column "still asked"): B-1 (a) (a broken `tags` line); B-3 (a) TOML comment ranges, (b) a `FileKind` for other `.toml` files, (c) the app places in `hbs_files` in N part 2 (OD-43), (d) the lookup of a listed profile (OD-41); B-4 (a) `product_units` for a caller that is not `hbs_cli`, (b) the state of a pack `states` does not name, (c) the project-file decoder and its problem value; B-5 (a) `build` without a profile (OD-45), (b) the pack of a candidate (OD-39), (c) the cut as a count. One answer for OD-9 and N OD-35, for OD-3 and N OD-34, for OD-39 and N OD-4. [Data D-4.2] still says "the order of the completion list is contract 28's": it is contract 25's (cut-10); the Data annex is corrected with the N plan. The contract numbers (OD-2). The N package that moves the std pack (S2-CX) adapts the G include lists (8.2). Design 12's stage-2 table also needs S2-G3b and the inner order of wave 2 (3.2).
7. **Owner's screen checklist 1** (end of stage 2) gains: completion menu place and help text; marks and the message strip; stale look; the six colours in both themes; outline; explorer rows, tag filter, truncated and unreadable rows; file finder order; window-close question; changed-on-disk question; settings window (controls, banner); the system path dialog; session restore; status items; the items already listed in [ux 12].
8. **Needs the owner:** nothing blocks. One point may be the owner's: OD-39 with N OD-4 narrows what design 4 says about trust (a pack that is found but not enabled contributes declarations to the editor and to a simulated run); the lead decides whether that is a clarification it records by ADR or a question for the owner (`lead.md` 13). O1 to O9 are untouched by this part (O7 Korean UI is assumed for every string above). The Hangul font decision stays after checklist 1 (a bundled font's licence may fall outside the allowed list: owner). The owner starts the app; agents do not.

## 13. Ledger of deferred stage-1 items

Searched: `S1-CG\decisions.md` (sections 2 to 12), `S1-C\decisions.md` (the items that name contract 27, contract 28 or a G crate), `hbs_workspace.md` 6, `hbs_shell.md` 46.13, `hbs_ui.md` 46.15, [ux 10], [ux 12]. Items of `S1-C\decisions.md` that name contracts 22 to 26, 29 and 30 are in the ledgers of the N parts ([LANG 11.3], [Proto 7]).

| Item (source) | Lands in |
|---|---|
| Registrant duties of the assembly (`S1-CG\plan.md` 7.2, `hbs_shell.md` 46.10) | 49, 7.4 |
| Default line break (GD-7) | 28, OD-10 |
| Closing the window with dirty tabs (GD-20) | 48, OD-21 |
| Layout with open tabs (GD-18) | 27 and 48, OD-18 |
| Measurement at `DOCUMENT_MAX_BYTES`, long-line limit (GD-15, GD-21) | S2-GM, OD-25; the limits stay as they are until the lead decides from the numbers |
| Status item for the active document (GD-19, ADR 0025 B7) | 49, 7.4 item 7 |
| Press on the active tab does not focus its view [CG 12.1] | 28 kit share and 48, 5.2, 6.3 item 9 |
| Palette `Rejected` and `RenderFailed` have no visible place [CG 12.3] | 48 `ShellNotice`, 49 message item |
| Second cause of a failed save [CG 11.1] | 27, OD-14; whether `leftover: Some` can be tested is 9 check 5 |
| `notify` and `observe` [CG 11.3] | 27, OD-15 |
| Caret after undo, selection with history (GD-12) | 27, 4.3 item 27: not changed |
| Reload and overwrite (GD-14) | 27, OD-13 |
| Attributes on save (GD-14 d), hard links (`hbs_workspace.md` 6) | still open, OD-28 |
| What a press opens in tree and picker (GD-22) | 49 explorer and 48 finder, OD-22, OD-23 |
| Decorations, completion place, outline (`hbs_ui.md` 46.15) | 28 |
| Read-only mode (46.15) | still open, OD-29 |
| Triple press, dragging a selection (46.15) | no contract; unchanged |
| Line move that keeps ids (`S1-C\decisions.md` 6 item 4) | 28 (kit request, view part 2), 27 (`Documents::move_lines`), with the widening of 13 in the N plan [N OD-35]; OD-9 |
| Derived script, plan, checks; registry supply; selection; workspace state; settings; folder scan (`hbs_workspace.md` 6) | 27, 4 |
| New document, save as (`hbs_workspace.md` 6, `hbs_shell.md` 46.13) | 27 and 49, OD-12 |
| User-visible error texts (`hbs_workspace.md` 6) | 49: the assembly's message strings; the model keeps giving values without `Display` |
| File open, file finder, restore of tabs, the Zed keys not taken (`hbs_shell.md` 46.13) | 48 and 49, OD-19, OD-27 |
| Stage-1 limits of the shell (46.13 last item) | 6.3 item 13 |
| [출발점] rules accepted in stage 1 (GD-9, 16, 17, 24, 25) and S1-G1b item 10 | owner's screen checklist 1, 12 item 7 |
| Six token colours, status item place, menu, icons of state labels ([ux 10]) | OD-4, 7.4 item 7, OD-26; icons: the first package that draws a label picks from the kit set and reports (OD-24) |
| Font (Hangul glyphs, control pictures) ([ux 10]) | after checklist 1; owner if a licence outside the list is needed |
| Owner's screen checklist items of stage 1: S1-G1b item 10 (looks that need a window) [CG 9], S1-G2 item 6 and the re-press of the active tab [CG 12] | checklist 1, 12 item 7; the re-press itself is built (6.3 item 9) |
| Caller duty: an application binding on a find-bar key outside the protected set runs before the bar (S1-G1a reading 10) [CG 10] | 49: `hbstudio.md` states that the assembly binds no such key; `ctrl-p` and `ctrl-,` are checked against `FIND_BAR_KEYMAP` by a test of the contract row |
| Pointers to "contract 46" in `hbs_workspace.md` [CG 8.5]; stale `hbs_shell.md` lines [CG 12.4] | lead's document package, done before S2-CGa (12 item 2); not a contract of this plan |
| DUT role `needs` in the plan (`S1-C\decisions.md`, S1-11 notes) | N lane, contract 25; no G share |

## 14. CRITIQUE HANDLING

Three critics read the first complete plan: **H** (honesty, safety, fidelity; `honesty-n`), **A** (Rust and Zed architecture; `arch-n`), **C** (work cut and testability; `cut-n`). Each finding was checked against the passage and the source it cites: the stage-1 sources (`hbs_files` exports, `TabSelected` users, `EditorOptions`, `RejectedState`, `element.rs`, `document.rs`), part Data D-4 (now present), ADR 0026, and the assembled N plan, which answered several requests while the critiques were written.

### Blockers and majors

| Finding | Verdict | What changed |
|---|---|---|
| honesty-1, arch-1 (blocker): `모두 저장` with a `ChangedOnDisk` tab; a reload confirms the close and loses the edits; `취소` or `InProgress` leaves the close pending for good | accepted | 6.2 `report_saved`, `CloseCancel::Edited`; 6.3 item 6: confirmed only after `report_saved` for every tab, any other outcome ends the pending close before a question opens, "no `CloseConfirmed` follows a save that did not write"; 7.4 item 4; the detail string promises undo only while the document is open; 4.3 item 3; tests in 1.2 wave 2 and the case list of 6.4 |
| honesty-2 (blocker), arch-3 (major): settings writes patch old bytes, are unordered, and one error field hides an unstored value; no atomic write | accepted | 4.3 item 34: read and compare before every write, one writer in call order, the save steps of `disk.rs`, `Stored` per key, `changed_on_disk`; 7.3 items 3 and 5; `STATUS_SETTINGS`; the two-writer question is OD-38 |
| cut-1 (blocker): row a named N items that do not exist in stage 1 and fixtures that cannot be written by hand | accepted | S2-CGb has three rows (10.1): row a names only stage-1 `hbs_files` items (3.2 states the check); `set`/`reset`, `set_cases()`, the excerpt, file kinds, the index and `move_lines` are row a2 after N part 2; `classify_path` is gone (`hbs_files::kind_of`); G-13 forbids destructuring N types, so an additive N change cannot break a G crate; 10.3 redone; OD-37 |
| honesty-3: an unreadable settings file has no state; a broken file gives `Unset` and `Empty` | accepted | `SettingsFile::{NoFolder, NotRead, Unreadable, TooLarge}`, `SettingState::Unknown`; 4.3 items 29, 30, 33; 7.3 item 5 |
| honesty-4, arch-18: the lasting settings error shares a slot that a notice or a click clears; earlier notices are lost | accepted | 7.4 item 7: a third item `STATUS_SETTINGS` that only the snapshot clears; `NoticeLog` with unseen count and dropped count, table-tested; G-9 exception; OD-44 |
| honesty-5, arch-4: the key does not see saved imports, profiles, pack files; no event when a published analysis becomes stale; no `Project` handle | accepted | G-11; `AnalysisKey::inputs` (4.3 item 9), `freshness(key, now)` per layer, `AnalysisEvent::Stale`, `Analysis::new` takes `Project`; registry rebuilt on `Saved` of pack and project files (item 17); unsaved inputs are shown (item 22, 5.3 item 8); OD-34 rewritten |
| honesty-6: a project file that does not decode has no state; the project pack place ignored `find_project`'s ancestor | accepted | `ProjectFileState`; 4.3 items 15 and 17: with a problem nothing is bound (`Unavailable(ProjectFile)`); the place is `<P>\.hbstudio\packs` |
| honesty-7, cut-6: D-4 exists; OD-35 left open; a missing state undefined; no G surface carries the pack state | accepted | header, B-4 and 4.2 rewritten against D-4 (`RegistrySnapshot`, problems read from the registry, `build` with `product_units`, the workspace assigns generations); OD-35 decided by the source; 4.3 item 16 (missing = never `Enabled`; asked of contract 26 as B-4 b); `PackNote`, `CompletionItem::pack`, `MenuItem::note`; the 6.9 wording is OD-39 |
| honesty-8, arch-14, cut-20: a test target before the first analysis is reported as gone; the outline says "none" before it exists; `reveal` is a stub in the first app | accepted | `OutlineEntry` with range and `TestKey`; 5.3 item 12 (one pending reveal, `TargetGone` only against a current analysis), item 11 (`OUTLINE_PENDING`, binary search for the caret row), item 7 (`Start`, `Line`, `Range` in part 1; a visible stub notice for `Test`); 7.4 item 2 |
| honesty-9: unknown tags hidden under a filter; saved-byte rows unlabeled; no scanning state | accepted | `Tags::Unknown`, `FileIndex::NotATest`, `ProjectState::Scanning`, `unsaved()`; 4.3 items 7, 12, 14; 7.2 items 2 and 4; `FinderSpec::pending` |
| honesty-10: no words fixed for severities; `오류` would be reused | accepted | `SEVERITY_LABELS` with a copy test against [ux 3] and against the 판정 labels (5.5); `Mark::label`; OD-40; 12 item 2 no longer says no new word is needed |
| honesty-11: `Overwrite` replaces a version nobody saw; created document over an appeared file | accepted | `DiskVersion`, `Overwrite { seen }`, `ChangedOnDisk { disk }`; 4.3 items 1 and 2 |
| honesty-12: only the context profile is supplied, so `duts` lines give false errors or a false `Done` | accepted; the lookup rule is open | 4.3 item 22, `LayerReason::ProfileNotLoaded`; OD-41; B-3 (d) |
| honesty-13: a layout text the shell rejects is overwritten at close | accepted | `UiState::layout_rejected` (4.3 item 36), 6.3 item 11, a test in 1.2 wave 2 |
| honesty-14, cut-14: contract rows hand-write in-crate cases against ADR 0026 decision 3 | accepted | G-15; 4.5, 5.4, 6.4, 7.2 item 6, 7.3 item 7, 7.4 and 8.1 rewritten: fixtures only for cross-crate values and fixed tables, case lists in the documents, cases written by the wave packages |
| arch-2: tabs keyed by the path as given; `find` on the foreground; one document, two tabs | accepted | `Documents::find` removed; 7.4 items 2 and 5; 2.3 `TabId`; a spelling test in 1.2 wave 2 |
| arch-3: `UiStateStore` cannot emit; quit races the write | accepted, one point changed | the store is an entity with result events and serialized writes (4.2, 4.3 item 35); the quit order of 7.4 item 6. Not taken: "within a code-constant bound". The wait ends on the write's own result event; a timer would be a clock in the path and a silent drop when it fires (AGENTS 4 fallback, TS-6) |
| arch-5: overlapping marks break the partition rule of the paint path | accepted | 5.2 items 1 and 2: `Decorations::new` splits marks per row, the frame records segments with the mark index and a visited counter; the long-mark case is in the case list |
| arch-6: foreground IO behind synchronous results; "not yet known" shown as known | accepted | `create` answers by event; `UiStateStore::load` answers by event and the window opens after it (7.4 item 1); `SettingsFile::NotRead`, `PathUse::NotChecked` and `NotAPathKey` |
| arch-7: no bound on background work | accepted | 4.3 items 7 (one scan, cancel flag), 15 (one load), 18 (`ANALYSES_RUNNING_MAX`, one running and one waiting per document, inputs read on `inputs` change, `complete` reuses the parse); 6.3 item 3 |
| arch-8: two owners of the shift; arrays rebuilt per key; `Replaced` uncovered; validation on the foreground | accepted | 2.2 steps 2 and 5; 5.2 items 1 and 5 (`Decorations::new` pure, lazy shift in the widget, `DECORATION_PENDING_EDITS_MAX`); 5.3 item 8 |
| arch-9, cut-19: explorer rows rebuilt on the foreground; lossy ids; 50 000-entry tests need the disk | accepted; the kit alternative left to a measurement | 7.2 item 5 (background build, ids from indices); `ProjectSnapshot::new`, `ScanLimits`, 8.2; whether the kit's batch check is acceptable is 9 check 7 and OD-46 |
| arch-10: the finder gets every item; the list is built in the assembly | accepted | `FINDER_RESULTS_MAX`, 6.3 item 3; `ProjectSnapshot::files()` (4.3 item 14); 7.4 item 14 |
| arch-11: links followed; recursion; no depth bound | accepted | `EntryKind::Link`, `EntryIssue::TooDeep`, 4.3 item 8; the test means is 9 check 6 |
| arch-12: the app and pack places written three times across crates that cannot share | accepted as a cross-lane request | B-3 (c), OD-43; `AppFolders` is a plain value, `from_system` and the `windows` dependency left `hbs_workspace` (section 9); `kind_of` replaces the pattern table |
| arch-13: stage 3 needs the parse and a range target | accepted | `DocumentAnalysis::script`, `NavTarget::Range` (4.3 item 26) |
| arch-15, cut-7: the indent width cannot be changed after `new`; part 1 has no analysis | accepted | `DocumentEditor::set_options` (5.2 item 9); 5.3 item 3; part-1 cases are two-space files |
| arch-16, cut-9: an id-keeping move needs rows the request does not carry, and N units nobody listed | accepted | `LineMove` on the request (5.2 item 10; the four literals in G-13); the N plan now holds the unit and S2-N3 [N OD-35]; `Documents::move_lines` in row a2; part 1 asserts bytes, part 2 ids (5.3 item 6); OD-9 |
| arch-17: `RejectedState` cannot describe text that does not decode | accepted | `LayoutTextError` (6.2, 6.3 item 11) |
| cut-2: later packages break earlier tests they may not edit | accepted | G-16 and the table of 10.2 |
| cut-3: two lock-editing rows at once; "rebase" | accepted | 10.1 "Lock order", 10.3; the wording is merge `--no-ff`, abort and recut |
| cut-4: no honest layer reason between S2-G8 and S2-G11; the scenario fixture pins states that change | accepted | `LayerReason::NotInThisStage` (removed by S2-G11); the scenario asserts the `Text` layer only; OD-45; the S2-G9 ∥ S2-G11 row of 10.2 |
| cut-5: c1 hand-writes explorer rows of an N folder that does not exist yet | accepted | the start test and `expected_explorer_after_open()` use `PROJECT_FILES` of contract 27; the N project is used from row c2 on |
| cut-8: a `Hint` severity has no kit kind and no row can add one | accepted with another remedy | `MarkStyle` is a presentation enum with four styles from row 1 (arch-19), so nothing waits for [N OD-21]; OD-36 closed |
| cut-10: three owners and two base orders of the completion list | accepted | contract 25 owns the order and the one table [N OD-34]; 4.3 item 23 (pass-through), no G table (4.5, 5.4); OD-3; the Data sentence "the order is contract 28's" is in 12 item 6 |
| cut-11: the four part-2 commands in a c1 table | accepted | `COMMANDS_PART2` in its own file (row c2), registered by S2-G10; 7.4 item 10 |
| cut-12: `leftover: Some` has no test means | accepted | 4.3 item 4 and 9 check 5: probed by row a, else stated as untested |
| cut-13: no failure channel and no quit order for the UI state | accepted | as arch-3 |
| cut-15: feasibility probes left to wave packages | accepted | section 9: every check is a contract row's; the menu probe is row 1's; the clipboard question is dropped as answered |

### Accepted minors

- honesty-15: the reading of [ux 11] for writes beside an invalid value is OD-42 and is stated in 4.3 item 34.
- honesty-16: the second window and the safety key: 7.4 item 15, OD-17.
- honesty-17: quitting waits for document writes and the UI-state write; writes serialized: 7.4 item 6, 4.3 item 35.
- honesty-18: start problems are shown in the window; an unreadable UI-state file is treated like a rejected one: 7.4 item 1, `UiStateLoad::Unreadable`.
- honesty-19: the mark strip carries `낡음`: 5.2 item 4.
- honesty-20: a multi-line message is shown by lines and never cut without a mark: 5.2 item 3.
- honesty-21: where roles come from: 4.3 item 23 (contract 25's rule, never a type name).
- honesty-22: a refusal other than `NoFix` is a value and a notice: `Finding::refusal`, 5.3 item 10.
- honesty-23, and the same point for the measurement: window size and load control in the output: S2-GM.
- arch-19: kit mark kinds are styles: `MarkStyle`, `mark_style`.
- arch-20, cut-16: the six places that break on `TabSelected::changed`: G-13; row 1 before row 2.
- arch-21, cut-24: `hbs_view_source` declares `hbs_schema` and every part-2 edge in c1: section 9.
- arch-22: per-layer freshness; a new registry generation only on a changed digest: 4.3 items 17 and 19.
- arch-23: the host's state lives outside the entity: 5.3 item 1.
- arch-24: `MENU_ITEMS_MAX` in the kit, equality test in the assembly: 5.2, 7.4 item 8.
- arch-25: `SESSION_TABS_MAX`, `UI_STATE_MAX_BYTES`, `SETTINGS_MAX_BYTES`.
- arch-26: `Navigator::new_tag`.
- arch-27: `CompletionList::registry`.
- cut-17: parser messages are compared for being non-empty only: 4.5, 7.3 item 7, 8.1.
- cut-18: the visited counter; the spawn ban cited instead of a test; the registry-order assertion moved to S2-G10: 1.2, 5.2 item 2.
- cut-21: the include lists are written by contract rows; S2-CX adapts them: 8.2, 3.3.
- cut-22: S2-G3b runs before row b: 10.3 steps 5 to 8.
- cut-23: all six reference sections before S2-CGa: 10.1, 12 item 1.
- cut-25: row c2 adds the part-2 members of the assembly's skeleton: 7.4 sketch, 10.1.
- cut-27: the missing byte cases are in the case lists: 4.5, 5.4.

### Accepted in part, or with another remedy

| Finding | Verdict | Reason |
|---|---|---|
| arch-3, one point: the assembly quits "within a code-constant bound" | not taken | the waits of 7.4 item 6 end on result events of the writes; a time bound needs a clock and would drop a write without a result (AGENTS 4: no fallback; AGENTS 12: no sleep). A failed write keeps the window open and is shown |
| arch-9, second alternative: widen the kit tree to a row source now | left to a measurement | it is more kit contract and S2-G1 work; row 1 measures the existing batch check first (9 check 7) and OD-46 gives the lead both options before row 2 merges |
| arch-12: "decide: one function in `hbs_files`" | accepted as a request, not decided here | the function belongs to an N contract and the N plan places the known-folder call in the command-line contract; the G plan cannot change that surface. OD-43, with what the G rows do under each answer |
| cut-8: "S2-CGa row 1 waits for OD-L-4" | other remedy | with styles instead of severities in the kit (arch-19) the row needs no answer; the wait would have held wave 1 for an N decision |
| cut-26: name a shared duplicate-refusing JSON reader or accept a third | other remedy | typed decoding with `deny_unknown_fields` refuses a repeated member without any reader of our own; this is checked by a probe test in each row (9 check 9). If the probe fails the lead decides between the two options the critic named |
| honesty-7, one point: "the conflict with 6.9 becomes an open decision" and cut-6 "(a) is answered by D-4.2" | both hold | what the registry contains is decided by contract 26 (OD-35 closed); what the design sentence should say, and the word shown, is the lead's (OD-39) |
| honesty-12: "the workspace locates and supplies every listed profile" | accepted, rule open | no document read states how a listed name maps to a file; inventing one would break AGENTS 2.1. OD-41, with the honest state `ProfileNotLoaded` meanwhile |

No finding was rejected outright. Two things the critiques did not ask for changed with them: the plan now follows the assembled N plan's names and answers (section 3; OD-3, OD-31 and OD-35 are closed by it), and the clash of the working contract number 48 with the N plan is stated (header, OD-2).
