# S2-CG decisions (lead, 2026-11-21)

Answers to the open decisions of `plan.md` section 11 (G lane, stage 2). Where this file and the plan differ, this file is right. See also `packages\S2-C\decisions.md` (the N lane answers, which this lane follows where the two meet).

## 1. Accepted as recommended

OD-1 (a), OD-3 (closed: `hbs_plan::complete`), OD-4 (a), OD-5 (a), OD-6 (a), OD-7 (a), OD-8 (a), OD-9 (a, with N OD-35), OD-10 (a, LF), OD-11 (a), OD-12 (b), OD-13 (a), OD-14 (a), OD-15 (a), OD-16 (a), OD-17 (a, if check 3 holds), OD-18 (a), OD-19 (a), OD-20 (a, stages 2 and 3, with the stage-4 note), OD-21 (a), OD-22 (a), OD-23 (a), OD-24 (a), OD-25 (a), OD-26 (a), OD-27 (a), OD-28 (a), OD-29 (a), OD-30 (a), OD-31 (closed: `hbs_script::tokens`), OD-32 (a), OD-33 (a), OD-34 (a), OD-36 (closed), OD-37 (a), OD-38 (a), OD-42 (a), OD-43 (a), OD-44 (a), OD-45 (a, with N OD-70).

## 2. Decided differently or with a condition

- **OD-2 (numbers).** 48 = `hbs_shell` stage 2, 49 = the first runnable app (`hbs_view_explorer`, `hbs_view_settings`, `hbstudio`). The N lane's command-line and host contract is 50.
- **OD-35 and OD-39 (packs that are not enabled).** Follow N OD-4 (b): a pack without code contributes its declarations whatever its state, and every G surface that shows such a declaration shows the pack's state; a pack with code contributes nothing and the editor shows its registry problem. The fixed phrase for "not enabled" is `허용 안 됨` (added to `ux.md` 3 by the stage-2 document package).
- **OD-40 (severity words).** (a): a new axis "진단" in `ux.md` 3 with `문제`, `경고`, `힌트`, and the phrase `풀리지 않음` for unresolved. `오류` stays the verdict word only.
- **OD-41 (profile of a `duts` name).** N OD-69 (a): `<name>.dut.toml` in the folder of the run's profile, read with its `extends` chain, through one `hbs_files` function that the command line and the workspace both call.
- **OD-46.** Decided from S2-CGa row 1's measurement before row 2 merges: (a) if the foreground check stays under 1 ms at 50 000 rows, else (b).

## 3. `ux.md` 3 additions (stage-2 document package)

`허용 안 됨` (pack state), the axis "진단": `문제` / `경고` / `힌트`, `풀리지 않음`, and the explorer and analysis messages `찾는 중`, `저장된 내용 기준`, `태그를 읽지 못함` as messages (not state words) where the plan uses them. Each with its source (this file, the plan section).

## 4. Owner

Nothing blocks. The trust wording (OD-39 with N OD-4) is recorded by ADR 0028 and the owner is informed. The Hangul font stays the owner's after screen checklist 1 (licence). The owner starts the app; agents do not.

## 5. Inputs from the stage-1 stage-wide review fixes (S1-G5)

- The first stage-2 package that changes `hbs_ui` (contract package S2-CGa) gives `reason =` to the remaining `allow(clippy::unwrap_used)` of `examples/gallery/{main,modal,picker,table,tabs,tree}.rs` and the source head line (and `NOTICE.md` rows) to `tests/{picker,table,tree,modal,tabs,surface}`.
- Contract 28 decides what `EditorFrame` records while the viewport is zero (today it keeps the last painted frame; 46.12 says "rows painted in that frame").

## 6. S2-Z1 accepted (2026-11-21)

- The `[키맵]` rows of the new key tables (12.6, 13.7, 15.5, 16.6, 17.4) stay: they restate facts the merged sections 8.6, 8.8, 8.12, 9.2, 9.5, 9.9 already hold, with those sections and lines as their source.
- The six new key tables count as the reference's tables for the key-evidence tests of the G contracts; their source is the documentation site, which the tables say per row. `ux.md` 12 and design 10 gain that sentence in the next document pass.
- No package reads the pinned keymap for the keys the site does not give (next and previous diagnostic, closing the completion and code-action menus, `enter` in the project panel, keys inside the outline panel and the file finder, the in-app path picker). The G contracts mark those keys `[ours]` (G-12) and the owner's screen checklist covers them.
- Where Zed differs from the plan's answers, the answers stay and the difference is written in `ux.md` (`ux.md` 0: an unwritten difference is a defect): OD-7 (outline panel in the left region; Zed docks it right), OD-23 (dot folders not listed and press activates by the kit tree rule; Zed lists dot files and opens a preview on one press), the tree rule of `ux.md` 2.1 against the project and outline panels (14.3, 15.2), inline diagnostics (Zed's line-end text is off by default; underline and pointer tooltip are on). Document package S2-D2 writes them, together with the stale paragraphs S2-Z1 listed (`ux.md` 2.1 "no reference section yet", 7.1 `Ctrl-P` source, design 10's list of covered sections). ADR 0018 stays as approved; ADR 0028 already moved the timing.

## 7. Lock order between S2-C1 and S2-CGa (2026-11-21)

- S2-CGa (edges `serde`, `serde_json` of `hbs_shell` in `Cargo.lock`) runs beside S2-C1 (at most the `hbs_files` entry, row c). The two lock edits touch different package entries, far apart in the file. Each is merged at its reported commit with `--no-ff`; if git reports a conflict in `Cargo.lock`, the lead aborts the merge and the second package re-cuts its lock row on the new main (lead.md 10). The full gate after each merge runs `--locked`.
- The other lock-editing rows keep the plan's order (10.1): S2-CGb row a after S2-CGa, S2-CGc row c1 after both.

## 8. S2-CGa intake: answers to the report's requests (2026-11-21)

S2-CGa (rows 0 `9ff62fd`, 1 `dbde81f`, 2 `70ef201`) is accepted and merged as it is. Its requests:

- **OD-46: (b).** Row 1 measured `Tree::set_rows` with 50 000 rows at 22.4 to 27.3 ms (test profile, gpui test platform). That is about 22 times the 1 ms of PF-3, and an optimized build is not expected to close that gap. So the kit tree takes a row source that it asks for the visible rows only, as the editor does with its source. This is kit contract work and goes to the contract package **S2-CGa2**, before S2-G1 and S2-G5.
- **Syntax colours (row 1 request 1).** The six syntax tokens, their rows in `ux.md` 9 and the values with line numbers in the reference (§2.2, from the same `one.json` and the same pinned commit as the other rows) come in one commit, as `ux.md` 9 requires. That commit belongs to **S2-CGa2**, which may edit those two documents for this purpose only.
- **The stub text pinned outside S2-G1's scope (row 2 request 1).** Accepted as a defect of the contract: a wave package must be able to remove `EditorError::NotInThisStage` without touching `tests/fixture/**`, `src/fixtures/**` or `docs/**`. **S2-CGa2** removes the pin.
- **`version` and `tools/policy/wire-keys.txt` (row 2 request 2).** No policy change. The scan keeps wire key names in `hbs_wire`; layout text and UI state read their members through serde derives, so product code holds no such literal, and hand-written texts that contain the name live in fixture data files, which the scan does not read. S2-CGb row a does the same for the UI state text.
- **Readings.** Row 1's four readings (the trigger set's name characters are the kit's word characters; an empty menu is refused; next and previous menu items wrap; the quick-fix menu closes on a typed character) and row 2's nine readings (`hbs_shell.md` 48.19) are accepted. The plan differences listed by row 1 (1 to 11) and row 2 (1 to 8) are accepted.
- **Gallery titles `장식` and `완성 메뉴` (row 0 request 1)** are accepted.
- **`tests/support/tests.rs` source line (row 0 request 4)** goes to S2-CGa2: if the file adapts gpui example code it gets its own source line like the other test files; if not, the report says so.
- **Text for `ux.md`** (row 1 request 3, row 2 request 4) and **`interfaces.md` 4.4** (row 2 request 5) go to the document package S2-D2, with the items of section 6. The owner screen checklist of the stage end takes row 2's items (finder rows, close-window question, the real window's close button and system close).
- **Ledger.** `dependencies.md` rows for `serde` and `serde_json` name `hbs_shell` as a user (lead, with the merge).

## 9. Package ids of the later contract rows, and where stub tests live (2026-11-21)

- Ids: S2-CGb row a = **S2-CGb1**, row a2 = **S2-CGb2**, row b = **S2-CGb3**; S2-CGc row c1 = **S2-CGc1**, row c2 = **S2-CGc2**. Each is its own package on a main that holds the one before (10.1), merged at its reported commit.
- **Stub tests.** A test that sees a stage stub (`NotInThisStage`, its text, or a stub's "nothing changes") lives only in the test folder of the wave package that removes that stub (10.2 scope globs), never in `tests/surface/**`, `tests/fixture/**`, `src/fixtures/**` or a document's fixture list. This replaces the sentence of 4.6 and 5.5 that puts stub tests in `tests\surface\`: a wave package cannot edit those paths (S2-CGa row 2 request 1, section 8).

## 10. S2-CGa2 intake (2026-11-21)

S2-CGa2 (`8a7554d`) is accepted as reported. The report was saved by the lead from the agent's final message (the agent could not write it).

- The tree row source (`TreeSource`, `Tree::set_source`), the two new `TreeError` variants (`MissingRow`, `WrongParent`), the widened meaning of `DuplicateId`, faulty rows drawn in place with their fault and named to no one, and the owner's duty to release a previous source off the foreground are accepted (`hbs_ui.md` 46.18).
- The six syntax tokens are named after the One theme keys (`SyntaxKeyword`, `SyntaxVariable`, `SyntaxFunction`, `SyntaxNumber`, `SyntaxString`, `SyntaxComment`); the kind-to-token pairing is `hbs_ui.md` 28.4. Accepted. The theme test now compares the whole reference table §2.2 with the theme.
- Finding: the test platform paints a frame at the end of a notifying update, so the S2-CGa row-1 measurement of `set_rows` (22.4 to 27.3 ms) included one frame (about 3.5 ms). OD-46 (b) stands: the batch check was still about 19 ms.
- Requests: (1) plan 7.2 item 5 is replaced for S2-G5: the explorer builds its rows and the `position`/`parent` table in the background and gives a `TreeSource`; the previous source is released in the background (`hbs_ui.md` 46.18). (2) S2-D2 and the owner screen checklist 1 take the faulty tree row's look and the fact that `syntax.variable` equals `editor.foreground`; `ux.md` 2.1.3 may gain one line on the source. (3) The stage records of `hbs_ui.md` 28.1, 28.8, 28.16 are tidied by the document pass after S2-G1.

## 11. S2-CGb1 intake (2026-11-21)

S2-CGb1 (`30c44fa`, contract 27 row a) is accepted. The report was saved by the lead from the agent's final message.

- **`hbs_schema` in row a** (plan 9 put it in row b): accepted; row b (S2-CGb3) does not add it again.
- **Check 5:** no seam-free way to make the temporary file's removal fail; `leftover: Some` is stated as untested (`hbs_workspace.md` 27.3). Accepted.
- **Check 6 (links):** `std` cannot make a link without privileges on Rust 1.98.1 (`symlink_dir` needs admin or developer mode; `junction_point` is unstable). No junction helper is added to `hbs_testkit` in stage 2: S2-G3 tests the link rule on the crate's function that maps a directory entry to `EntryKind`, and the limit stays written (27.10). Tests do not rely on the privileges of this PC. Revisit at the stage-2 stage-wide review.
- **Surface differences** (`hbs_workspace.md` 27.13, 1 to 13) are accepted, among them `DocumentEvent::Reloaded`, `ContextEvent` with `WorkspaceContext::new` and `Navigator::new`, `UiStateFault`, `UiStateSaveFailure` in `SaveFailed`, and the public `ui_state_to_text` / `ui_state_from_text`.
- **`BrokenFile` equality always true**: accepted for row a only (the plan keeps the parser's message and, in row a, the position out of the comparison). Row a2 (S2-CGb2) compares the position, as plan 4.5 says for `set_cases()`.
- **Readings 1 to 10** (27.13) are accepted. On reading 1 (the disk version is a digest of the whole file, whatever its size): S2-G3 computes it off the foreground and without holding the whole file in memory.
- **Settings key names** (`claude_path`, `codex_node_path`, `codex_entry_path`, `copilot_path`, `theme_mode`, `ui_font_size`, `content_font_size`, `codex_cli_path`) are the contract's names; S2-D2 writes them into `quality-rules.md` 2 and `ux.md` 11.
- **Text for `ux.md`** (the `Target` folder is listed, reloading equal bytes, the refused oversized UI state file and the name `ui-state.rejected-<n>.json`) goes to S2-D2.
- **Ledger:** `serde`, `serde_json`, and the stage list of `hbs_workspace`'s dependencies (lead, with the merge).

## 12. S2-G1 intake (2026-11-21)

S2-G1 (`55c6f87`) is accepted and merged. The report was saved by the lead from the agent's final message.

- **A committed composition and the completion trigger (difference 1).** Contract 28.6 stands: a `Composition` request that commits one scalar asks for completions like `Typing` (`ux.md` 4.8 "받아들여진 입력"; Hangul users type names through the IME). S2-G1 could not do it because the stage-1 test `tests/editor/ime.rs` (`composing_steps_make_no_request_and_no_selection_event_and_a_commit_makes_one`) asserts the exact event list after a commit. The small contract-change package **S2-G1b** widens that assertion (the request and `SelectionChanged`, plus the completion request), makes the commit ask, and tests it.
- Differences 2 to 11 (event generations, the edit memory unit, empty-mark rule, undo replies that drop decorations, empty `label`, the menu while its anchor row is not painted, `menu()` as given, frame records, the private `segment_rows`, the bounded work in `render`) are accepted. S2-G1b writes them into `hbs_ui.md` 28.4 to 28.6 and removes the stage records of 28.1, 28.8 and 28.16 and the stale head comment of `tests/surface/contract28.rs` (S2-G1 request 2, S2-CGa2 request 3).
- The [출발점] list (underline, band, menu, help, pointer) goes to the owner screen checklist 1 (S2-D2). The gallery's own pairing of shapes and words (request 4) is accepted as a gallery choice.

## 13. S2-CGc1 intake (2026-11-21)

S2-CGc1 (rows 1 `1821688`, 2 `f0a7af2`, 3 `22c9615`) is accepted. The report was put together by the lead from the three closing agents' final messages (row 3 in front, rows 1 and 2 as appendices).

- **Checks.** 1: `gpui_platform` as a normal dependency of `hbstudio` passes `layers`. 3: a second window opens and is driven in `TestAppContext`, keys stay in their window, closing it leaves the main window; so **OD-17 is (a)** (the settings window is a second window).
- **Accepted as written:** row 1's `hbs_plan` as an optional normal dependency of `hbs_view_source` (feature `fixtures`); row 2's readings and [출발점] behaviour of the three views (`hbs_view_explorer.md` 49.1 to 49.13, `hbs_view_settings.md` 49.1 to 49.14, `hbs_view_source.md` 1 to 9), the settings view's keymap installed between the shell's and the text-input keymap; row 3's plan differences 1 to 9 (`Assembly` an entity, `StartError::Keymap`/`Registration`, `AssemblyEvent::WindowFailed`/`Quit`, `MENU` pairs, `NoticeLog` real in the contract, a refused `save` as a message notice) and readings 1 to 7 of `hbstudio.md` 49.19.
- **S2-GM** measures on the test platform's text system (OD-25 (a)); no `gpui_platform` dev dependency for a headless real-platform run.
- **One form for an unknown value** (FB-2, `ux.md` 3): `이 버전이 모르는 값 {값의 철자}` with a space and no colon; for a variant of another crate's `#[non_exhaustive]` enum the spelling is its `Debug` text. `hbstudio` and `hbs_view_settings` already use it; S2-G5 brings `hbs_view_explorer` (`쓸 수 없음(이 버전이 모르는 값: …)`) to it. S2-D2 writes the form into `ux.md` 3.
- **`저장 중` for a settings item** (row 2 request 7): the word widens to "a write of this value or document is running"; S2-D2 writes it in `ux.md` 3.
- **`-` and `+` of the font sizes** stay text buttons in stage 2 (no `plus` icon in the kit; OD-24, no asset order now).
- **NOTICE for `hbs_view_source`**: none needed; the harness is written against the gpui test API and copies no Zed source.
- **An evidence test for the tables of `hbs_view_settings.md`** goes to S2-G6 (its tests may read the document with `include_str!`).
- **To S2-CGb2 (row a2):** `FileKind`, `FileIndex`, `Tags`, `TestEntry`, `kind`, `index`, `unsaved` as `hbs_view_explorer.md` 49.3 reads them (with the re-export of plan 4.2); `Settings::set`/`reset`, `SettingsError`, the `BrokenFile` excerpt as `hbs_view_settings.md` 49.5 and 49.6 read them.
- **To S2-CGc2 (row c2):** `COMPLETION_ITEMS_MAX == MENU_ITEMS_MAX` in `surface/facts.rs`; `expected_commands_part2()` in its own fixture file; the part-1 stub tests that remain after S2-G2 go to `hbs_view_source/tests/part2/`; `src/fixtures/scenario.rs` with its `pub mod` line; `SourceNotice::CompletionUnavailable` and `FixRefused`.
- **To S2-D2:** the [출발점] texts of `hbstudio.md` 49.14 and of the three views, `외 {n}건`, `버린 알림 {d}건`, the settings words, the status items' icons and tones, `NOTICES_MAX = 100`, the message item's two new sources; the differences for `ux.md` 4.4 (find: one-scalar lowercasing, BOM left out; replace-all range) and 11 (`ctrl-,` inside the settings window not taken; text fields write on `Enter` and on focus out; an empty field equals `기본값으로`). The owner screen checklist 1 takes row 3 request 4.
- **Stage-4 contract note:** the settings window and the system path window are out of reach of the "safe state" key (`hbstudio.md` 49.13).

## 14. S2-G3 intake (2026-11-21)

S2-G3 (`d2f8184`) is accepted. The report was saved by the lead from the agent's final message.

- **The disk version** is a chain of `hbs_files::digest` over 64 KiB pieces, not one digest of the whole file. Accepted: its representation is private, equality and `of`/`missing`/`is_missing` are what callers see, and it reads the file without holding it (section 11). `hbs_workspace.md` 27.3 item 3 and 27.13 reading 1 are corrected to the chain by S2-G3b.
- **A document closed while it reloads** gets no answer after `Closed` (3.11 "`Closed` is last"). Accepted; S2-G3b writes it into 27.3 item 4.
- **Gaps that need a contract line (row a2, S2-CGb2):** (1) `ReloadFailed` has no variant for the buffer refusing the reload (`EditError::Exhausted`), so S2-G3 panics there; the variant comes with row a2 and S2-G3b replaces the panic (a panic is not an honest failure, even where it cannot be reached in practice). (2) The UI state's second causes (ER-4): why a rejected file could not be moved (`Rejected { kept_as: None }`), and the failing step with a leftover temporary file in `UiStateSaveFailure::Io`. (3) The comment of the settings fixture ("no test asks the disk about them") is corrected there.
- **The move-name race** (std has no rename that refuses to replace): accepted as a stated limit for stage 2; the name is `ui-state.rejected-<n>.json` in the app folder.
- **Readings 1 to 10** of the report are accepted. Those that reach the screen (a reload step can be undone; a UI state file that could not be moved stays and nothing is written in that process) go to S2-D2.
- **Document tidy** (request 1: `NotInThisStage` lines of 2 and 27.2, the table of 27.11, 27.13 item 3, the head state; the head comment of `tests/hbs_workspace.rs`): S2-G3b's scope includes `hbs_workspace.md` for its crate's stage lines (S2-C decisions 17 applies to the G lane); the test file's comment goes to row a2, which may edit `tests/hbs_workspace.rs`.

## 15. S2-G2 intake (2026-11-21)

S2-G2 (`17988ca`) is accepted. The report was saved by the lead from the agent's final message.

- **Revision order instead of remembered revisions** (`hbs_view_source.md` 3.3 item 2): a `Changed` at or below the revision the widget holds is one the widget already has or has passed, and does nothing. Accepted; row c2 (S2-CGc2) rewrites the sentence of 3.3 item 2 to this rule.
- **Cases not written in part 1:** the two reload branches (S2-G3 has since given `Documents::reload` its body) and the composition cases (a composition started over a multi-line selection, `reveal` during composition) go to S2-G9 (`tests/part2/`). Row c2 adds the composition helpers (`mark`, `commit`) to `tests/support/` in the form of the kit's harness, and corrects the head comment of `tests/hbs_view_source.rs`. A widget `RenderFailed` and the two `Reset` branches that an in-order service cannot produce stay untested, as the document says (8).
- **Readings of 3.4** that reach the screen (a find request of another generation gets no answer; a replace-all already stale when received is a `Rejected(Stale)` notice) go to S2-D2 with the `ux.md` 4.4 differences.
- **`source_options()` panics if the kit refuses its three constant options** (as `hbs_shell`'s `extent` and its tab check do). Accepted for constant inputs only: a surface test pins that the kit accepts them, so the panic cannot be reached by any input; it is not a pattern for values that come from outside.

## 16. S2-G4 intake (2026-11-21)

S2-G4 (`55fcfb9`) is accepted. The first agent ended before its gate finished and left the work uncommitted; a second agent finished it in the same worktree. The report was saved by the lead from the second agent's final message.

- The readings of `hbs_shell.md` 48.19 "S2-G4의 읽기" 1 to 6 are accepted, among them: a list that becomes `pending` again replaces the picker (the kit's picker returns to `찾는 중` only on a new query), not while the query field composes; the two last rows `shell.finder.more` and `shell.finder.incomplete` are never reported to the registrant; the pending close is a shell field confirmed in one place only.
- The corrections of 46.8 (two rows: "fewer or no active item (48.13)") and 46.13 (the stage-1 limit now fixed by S2-G4) are accepted: they keep the document true after 48.13.
- `PALETTE_WIDTH_REM` renamed `PICKER_BOX_WIDTH_REM` (same 32 rem) is accepted.
- Untested: the picker not replaced while the query composes, and `ShellNotice::RenderFailed` from the finder (and from the palette). Stated limits for stage 2; the stage-wide review may ask for them.

## 17. S2-G1b intake (2026-11-21)

S2-G1b (`56707c6`) is accepted: a committed composition asks for completions like typed text (28.6), the stage-1 IME test widened as its brief allowed, and `hbs_ui.md` 28 brought up to date (28.16 removed, number left free). The report was saved by the lead from the agent's final message.

- **A composition committed by focus loss or a focus move** also emits `CompletionRequested { typed: true }`; an owner that answers it would put a menu on an unfocused editor. Decision for stage 2: **(c)**, the owner answers a completion request only while the editor has focus; S2-G9 (the source view) does so and tests it. A kit-level guard (a menu shown only while the editor has focus) is a candidate for the stage-wide review.
- `hbs_view_source.md` line 132 (the kit's stage stubs "before S2-G1 merges") goes to S2-CGc2 with its other `hbs_view_source.md` lines. The syllable-by-syllable menu of a real Hangul IME goes to the owner screen checklist 1 (S2-D2).

## 18. S2-D2 intake (2026-11-21)

S2-D2 (`f9e1d61`) is accepted; its differences 1 to 7 (decision 17 carried as well, the keys of decision 6 on the checklist, more stale future-tense sentences corrected, `hbstudio.md` 49.19 readings 2 and 3 in `ux.md` 11, the settings key names as a separate table in `quality-rules.md` 2 so that the tests reading the first table stay true, no row added to the table of 7.1, the axis row "문서" left as tests read it) are accepted. The report was saved by the lead from the agent's final message.

- To the stage-2 end document pass: the Zed keys of the six stage-2 key tables that hbstudio does not take (`ctrl-shift-o`, `ctrl-shift-b`, `ctrl-shift-e`, `ctrl-shift-m`, `ctrl-r` and the rest) written as differences; the modal outline (reference 14.1) not offered; the project panel's default dock (reference 15.1 says `right`; `ux.md` 1 puts the explorer left) checked against the documentation and written as a difference; `interfaces.md` 4.3 (contract 28's kit guarantees) and 3.3, 3.5 (the timing sentences, S2-C decisions 7).

## 19. S2-GM intake (2026-11-21)

S2-GM (`4cb5f80`) is accepted. The report was saved by the lead from the agent's final message. Its one run (test profile, no optimization, 1920×1080 window, 200 samples, other builds running): 10 000 lines typing median 2.0 ms / scroll 1.1 ms; a document of `DOCUMENT_MAX_BYTES` typing 6.2 ms / scroll 1.1 ms; the same with one 1 MiB line typing 205 ms (p99 265 ms) / scroll 77 ms (p99 180 ms). The test platform's text system is not the Windows one.

- **GD-15 and GD-21 are not decided yet.** The targets R1 to R6 are for a release build; the lead runs `.\tools\cargo.ps1 run -p hbs_view_source --example measure --release` once in `g2` when no package needs the build slots, and decides from both runs. Until then the limits stay as they are (plan 12). The 1 MiB-line numbers already say that a very long line is far over a frame in an unoptimized build.
- The example's windowless test takes about 80 s in the gate (most of it the 1 MiB line). Accepted for now; if it slows the stage, a later package of `hbs_view_source` may let the test use fewer samples (the test checks the printed fields, not values).
- `hbs_workspace.md` lines 222 and 273 (`fixtures::doc_at_limit()` named as the measurement's document) are corrected by S2-CGb2: the example builds a document of the same size itself.

## 20. GD-15 and GD-21 decided from the release run (2026-11-21)

The lead ran the measurement example once with `--release` in `g2` (commit `4cb5f80`, test platform text system, CPU side, 1920×1080, 200 samples, only S2-C2 building beside it): 10 000 lines typing median 0.26 ms (p99 0.41) / scroll 0.10 ms; a document of `DOCUMENT_MAX_BYTES` typing 1.47 ms (p99 2.39) / scroll 0.10 ms; the same with one 1 MiB line typing 20.9 ms (p99 29.0) / scroll 1.8 ms (p99 2.4). Output kept at `D:\hbstudio-wt\g2\target\lead-measure-release.txt`.

- **GD-15: the 2 MiB document limit stays.** At the limit, typing and scrolling are far inside R1 and R2 on the test platform.
- **GD-21: a line-length limit for opening a document, `LINE_MAX_BYTES = 64 KiB`.** A very long line breaks R2 (16.7 ms): the cost grows with the line (about 20 µs per KiB on the test platform, more with the Windows text system). A file with a longer line is not opened; it is shown as its own open failure with the line number, its length and the limit, like `TooLarge` (honest refusal, no truncated display). `.hbt` and project TOML files have no such lines in practice. This changes ER-6 ("크기 때문에 열기가 실패하는 것은 … 뿐이다") and `ux.md` 4.7, so it is recorded by **ADR 0029** (drafted by S2-CGb2, approved by the lead at the merge).
- Work: S2-CGb2 (row a2) adds the constant, the `OpenError` variant and its document text, the ADR draft and the lines of ER-6 and `ux.md` 4.7; S2-G3b gives it its body (the check happens where the size check happens, before a document exists) and tests it at the limit and one byte over.
- The owner screen checklist 1 keeps "no stutter" (R6) on the real Windows window; if that shows otherwise, the limit is revisited.

## 21. S2-CGb2 intake (2026-11-21)

S2-CGb2 (`ba964de`, row a2 of contract 27) is accepted. The deviations 1 to 11 and the readings 1 to 11 of `hbs_workspace.md` 27.26 are accepted as written (among them: `kind` and `index` answer `Option`; `BrokenFile::excerpt` is `Option<&Excerpt>`; the UI-state second causes are accessors of the store; a reload the buffer refuses is `OpenError::Buffer`; a `test` line without a type is not in the index; the index reads with the open rules, line length included). The requests:

1. **App places (OD-43 (a) stays).** `hbs_files` gets the function that gives the roaming and the local `hbstudio\` folder (known-folder call) and the product pack place: a contract-23 change in **S2-C4**, with the known-folder features of `windows` in the `hbs_files` manifest (`dependencies.md` already names "file and known folder" for `hbs_files`). The G surface (`AppPlaces`, `app_places`, test module `places`) is added by **S2-G3b**, whose brief names it as a contract change.
2. **The open patch rules of `hbs_files.md` 21** (decided here; S2-C4 writes them into 21, S2-N8 implements them, S2-G3b adds `set_cases()` cases for (a) and (b)):
   - (a) Inserting into an empty document (the file is missing or has no bytes) gives `<key> = <value>` and LF.
   - (b) Inserting after a last line that has no line ending writes the document's line ending first and gives the new line no line ending: the file keeps "no final line ending". The document's line ending is that of its first line that has one, LF if none has.
   - (c) Deleting a last line that has no line ending also deletes the line ending before it, so the file still ends without one; deleting the only line leaves an empty document.
   - (d) The last line of the root table's body is its last key/value line (with a comment on the same line); a new root key goes right after it, and comments, blank lines and the first table header after it stay below. With no root key/value line the new key goes right before the first table header, or at the end of the document (rule b) when there is none.
3. **The app folder is made by the writer.** The settings write and the UI-state save create the `hbstudio` folder (one level, not its parents) before their temporary file when it is missing; a failure is that write's failing step with the system's text. Nothing is created at start or by reading. S2-G3b.
4. **Settings write, second cause (ER-4).** The same form as the UI-state store (an accessor of `Settings` with the failing step and a leftover temporary file); S2-G3b adds it as part of its contract change, S2-G6 shows it.
5. **Texts.** Cause words in the form of `ux.md` 1's "문서를 열지 못함": `OpenError::LineTooLong` is `줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트`; `OpenError::Buffer(EditError::Exhausted)` is `버퍼에 남은 번호가 없음`; another `EditError` keeps the FB-2 form. S2-G5 (explorer note) and S2-G7 (`open_error_text`, `reload_failed_text`, and the row of `ux.md` 1) carry them.
6. S2-G3b's scope: `tests/index/**`, `tests/settings_write/**`, `tests/lines/**`, `tests/places/**`.
7. ADR 0029 is approved by the lead at the merge, with the reason for 64 KiB and the options not taken (the draft says the record has none): at about 20 µs per KiB on the test platform a 64 KiB line costs about 1.3 ms per keystroke, which leaves room for a Windows text system several times slower inside 16.7 ms, while 1 MiB already measured 21 to 29 ms; not taken: no limit (breaks R2), showing a cut line (breaks I1), laying out only the visible part of a long line (a widget change beyond stage 2).
8. B-3 b (`settings.toml` has no `FileKind`): to the S2-CGb3 brief (row b).

## 22. S2-G3b stopped at its gate (2026-11-21)

S2-G3b's run committed `31d8773` with `gate=FAIL`: the measurement example of `hbs_view_source` (S2-GM, `examples/measure`) builds its third document with one 1 MiB line, and `Documents::open` now refuses it with `LineTooLong` (GD-21, section 20). Every other stage and test passed (`hbs_workspace` 12 + 216, `hbstudio` 40, rerun with `--no-fail-fast`). The lead missed this consequence when it decided GD-21.

- **The third document of the measurement** becomes a document of `DOCUMENT_MAX_BYTES` with one line of exactly `LINE_MAX_BYTES`: the worst case the editor accepts. S2-G3b's scope gains `crates/hbs_view_source/examples/measure/**` and its run finishes in the same worktree. The 1 MiB numbers of section 20 stay the record of why the limit exists.
- The readings 1 to 12 of `hbs_workspace.md` 27.27 are accepted (among them: a waiting write that is refused stands until the next read; nothing is written before a reload or after a read that found the file unusable; one foreground lookup for the entry of an unsaved document; a root whose canonical path cannot be found is `Failed`).
- **`FolderError::Unavailable`** carries which folder and the system's text, not only the code: S2-G3b widens it (part of its contract change; `hbs_files::AppFolderError::Call` already has both) and adapts the one line of `hbs_view_settings` and `hbstudio` that matches it; S2-G6 and S2-G7 show them.
- **`FolderError::NoCall`** (a system without the known-folder call): its text is `이 시스템에서 앱 폴더를 물을 수 없음`; S2-G6 (`no_folder_text`) and S2-G7 (`app_folders_text`).
- To the S2-G7 brief: `main` passes the `folders` of `app_places` to `AppInputs::new` and names the text shown when the executable's path cannot be found; `ux.md` gets two sentences: the app folder is made by the first write, and after a changed-on-disk file or an unusable file a write is not stored until the file is read again.
- (later the same day) The finishing run committed `e20a743` (measurement fixed, gate PASS) and `5c0f08f` (`FolderError::Unavailable { folder: KnownFolder, message }`, `NoCall` without a folder; accepted) with `gate=FAIL`: seven test files outside the scope build the old value (`hbs_view_settings/tests/support/tests.rs`, `tests/surface/text.rs`; `hbs_workspace/tests/settings/mod.rs`, `tests/ui_state/mod.rs`; `hbstudio/tests/surface/inputs.rs`, `status.rs`, `text.rs`). Way (a): the scope gains exactly those seven paths for the two new fields only, and the same worktree finishes. The test-profile numbers of the 64 KiB line (typing median 21.4 ms against 6.1 ms at the size limit) are noted; the lead runs `--release` once after the merge to record the real cost next to ADR 0029's estimate.

## 23. S2-G5 intake (2026-11-21)

S2-G5 (`1818b8a`, `hbs_view_explorer`) is accepted with the readings 1 to 9 of `hbs_view_explorer.md` 49.14. The requests:

1. **The text of `OpenError::Buffer(EditError::Exhausted)` in the explorer**: way (c). That error comes only from a reload, never from the index the explorer shows, so the explorer keeps the FB-2 form for it; no new dependency, no contract change. The assembly (S2-G7), which shows reload failures, gives it the text of section 21 item 5.
3. Stale sentences outside the scope: `ux.md` 2.1.3 (the colon form is now fixed) and 4.7 (the cause words are decided, section 21 item 5) go to S2-G7, which edits `ux.md`; `hbs_workspace.md` 27.18 item 6 goes to the stage-end document pass; the `allow(dead_code)` on `keys` in `hbs_view_explorer/tests/support` goes to the next contract package of that crate (S2-CGc2).
4. To the owner screen checklist 1: the explorer's layout and spacing (reading 8) and how a folder with a problem looks folded while filtering (reading 1).

## 24. The release run at the line limit (2026-11-21)

The lead ran the measurement example once more with `--release` in `g1` (commit `1818b8a`, after S2-G3b changed the third document to one line of exactly `LINE_MAX_BYTES`; test platform text system, CPU side, 1920×1080, 200 samples; S2-G6 and S2-C3 were building beside it). 10 000 lines: typing median 0.251 ms (p99 0.415), scroll 0.093 ms. A document of `DOCUMENT_MAX_BYTES`: typing 1.636 ms (p99 1.922), scroll 0.093 ms. The same size with one 64 KiB line: typing 2.343 ms (p99 2.968), scroll 0.198 ms (p99 0.310). The longest accepted line adds about 0.7 ms per keystroke against ADR 0029's estimate of about 1.3 ms; the limit holds R2 with a wide margin on the test platform. Output kept at `D:\hbstudio-wt\g1\target\lead-measure-release-64k.txt`. ADR 0029 (approved) is not edited; this section is the record.

## 25. S2-G6 intake (2026-11-21)

S2-G6 (`22a6d6b`, `hbs_view_settings`) is accepted with the readings 1 to 16 of `hbs_view_settings.md` 49.15 (among them: `escape` as the kit's text field does it; the app folder's folder and system text as the banner's second line; a path with a line break turns its control off and can be reset; the user's text in a focused field is kept against a new snapshot; the `Tab` order of 49.3 item 4). The requests:

2. The `ux.md` 11 text table gains: the cause `여기서는 고칠 수 없음`; the second-cause form (the form of `ux.md` 1); the banner's second line `{폴더}: {시스템의 글}`; the `NoCall` text; the `…` of a cut excerpt; `escape` inside a text field is the field's key. S2-G7, which edits `ux.md`, writes them.
3. The assembly shows the app folder's failure in the same form (`{폴더}: {시스템의 글}`, the `NoCall` text of section 22); no contract change and no public text function: the status item stays short and the settings window carries the detail.
4. The kit's `TextInputEvent::Rejected` and `RenderFailed` (the combo box's too) have no place to show in this view (49.15 item 16); a path for kit-level failures to reach a notice is a follow-up for the stage-wide review.
5. To the owner screen checklist 1: the [출발점] items of 49.15 (layout, how a disabled control shows why, the tone of the state labels, the `…` of an excerpt, the folder names).

## 26. S2-G7 intake: the first runnable app (2026-11-21)

S2-G7 (`2c521f0`, `hbstudio` assembly part 1; 83 tests in `tests\hbstudio.rs`) is accepted with the readings 1 to 18 of `hbstudio.md` 49.19, among them: the file finder's placeholder `파일 찾기` and empty text `일치하는 파일 없음` ([출발점], also in `ux.md` 2.1.2; no source gave a text and the finder cannot stand without one); a folder whose root could not be read; the status items drawn with the kit's `StatusLabel` cut at the kit's tooltip width under a kit `Tooltip` with the full text (G-9 named `TruncatedLabel`, whose tooltip is its own text); the settings window's title and size left [출발점]. Also accepted: the extra rows of `ux.md` 1 it brought in line with what the screen now shows (app folder unknown, UI-state file not taken, UI-state not saved, the `NoCall` sentence), so the document and the screen agree (`ux.md` 0); the public `app_folders_text` keeps its pinned text and the start notice adds ` · {폴더}: {시스템의 글}`; an executable that cannot find its own path writes `실행 파일의 경로를 알 수 없음: {오류의 글}` to standard error and exits non-zero (no window exists then); a tab whose save is running is closed at once and its document after the save ends (`CloseError::Saving`, reading 8).

- Stale comments in `crates/hbstudio/tests/support/mod.rs` and `tests/support/tests.rs` (and the `allow(dead_code)` on `AppHarness`) go to S2-CGc2.
- A way to test the theme mode (the mode carried in a kit or shell record) is a contract change; the stage-wide review takes it up with the kit-level failures of section 25 item 4.
- The owner screen checklist 1 can now be done on a real window: every part-1 item of `ux.md` 12 (stage 1's editor, caret, IME, find bar, tabs, close confirmation, palette; stage 2's explorer, file finder, settings window, status items, notices, the changed-on-disk question, session restore) plus sections 23 item 4 and 25 item 5. Part 2 (language help in the editor, outline) comes with S2-G9 and S2-G10.

## 27. S2-CGb3 intake (2026-11-21)

S2-CGb3 (`115bd71`, contract 27 row b: the `hbs_workspace` part-2 surface) is accepted. The agent could not write `report.md`; the lead saved it from the run's last message. Its requests:

1. **The 58 engine keyword texts** (`hbs_catalog.md` 25, S2-C decision 37): read against design 6.1 to 6.8 and accepted as written. Titles the design does not name (`늘 참`, `한 번도 아님`, `값 줄`, `값마다 반복`) say the design's meaning (`in` is the continuation line of `for each` values, design 6.8).
2. **Completion readings 96 to 100 of `hbs_plan.md` 15** (keywords before roles; keywords chosen by 19.1 and 19.3; roles only where a command line can stand, with the two `hbs_plan` tests changed in scope; `$name` after `$dut.` values; `$name` only in value positions): accepted.
3. **A TOML file without a name pattern** stays `FileKind::Other` without colour in stage 2; colour would be a contract-23 change.
4. **Completion items without their declaring pack** (B-5 (b)): `ItemPack::NotNamed` stays in stage 2 (honest: an item is not shown as allowed when its pack is not known); a later contract-25 widening may carry the pack.
5. **A size limit for `hbstudio.toml`**: none in the plan or contract 50; the stage-wide review takes it with the other input limits.
6. **The `hbs_files` function that finds the listed profiles** (OD-41 = N OD-69 (a)): written by S2-N16a in `hbs_files` (its scope gains that crate for the one function), so that the command line and S2-G11 use one rule. S2-G11 starts after S2-N16a.
7. **The name a TOML decoder expects** (`decode_bench`, `decode_dut_layer`): the file's name by the existing rule (`hbs_files::profile_name_of` for profiles, the same rule for bench files); S2-N16a writes it into `hbs_cli.md` 20.4.
8. **Completion `help` of file groups and procedures**: corrects S2-C decision 40 (which misread `hbs_plan.md` 15 item 73): in stage 2 they have no help (the body's `None`, shown as `제공 안 됨`).
9. To the stage-end document pass: `ux.md` 4.8 lines for a TOML file without a name pattern and for a completion item whose pack is `NotNamed`.

## 28. S2-G8 intake (2026-11-21)

S2-G8 (`4969df2`, `hbs_workspace` part 2: registry supply, analysis, quick fixes, completion) is accepted with the readings 1 to 16 of `hbs_workspace.md` 27.39 (1: `find_project` is given `<root>\hbstudio.toml`; 2: a project pack place that is not "none" is given; 6: while the registry layer is `NotInThisStage`, `key.registry` is still the generation the binding would use; 10: completion borrows the parse of a waiting analysis). Ten mutations were each caught. The agent could not write `report.md`; the lead saved it. Its requests:

1. **A build whose problems change but whose content does not** publishes nothing new (27.30 item 6), so a pack's manifest broken in a new way keeps showing the old problem. Decided: a build whose `problems()` differ publishes a new value (an honesty fix, a small contract-27 change). Given to S2-G11 (its scope holds `hbs_workspace.md` and `src`).
2. **The import table held per input generation** for completion: S2-G11 decides inside its scope whether the registry layer's closure shares it, and says so in the document.
3. To S2-G9: the registry layer of TOML documents is also `Unavailable(NotInThisStage)` until S2-G11; the source view shows that reason in the FB-2 form (`이 버전이 모르는 값 {철자}`, plan 10.2), never "no problems".

## 29. S2-CGc2 intake (2026-11-21)

S2-CGc2 (`74ecfb7`, row c2: the part-2 surface of `hbs_view_source` and `hbstudio`) is accepted. It names none of the stage variants S2-G8 and S2-G11 remove, so it compiles whichever merges first. The lead saved its report. Its requests:

1. **The [출발점] texts and values** (9.9's texts, `QUICK_FIX_TITLES`, the `Unresolved` shape, the three layer names, `팩: 알 수 없음`, command and panel ids, the part-2 notice levels) stay [출발점] in the two documents and go onto the owner's screen checklist 1; `ux.md` takes them at the stage-end document pass after the owner has seen them.
2. **The completion step that inserts a missing `uses` line** needs a DUT profile, which the app crates do not receive in stage 2. Way (b): the step moves to S2-G11 (completion with a profile is its share, 27.33 item 7) at workspace level; S2-G10's joined scenario leaves it out and says so; the app-level step joins the stage-3 G scenario.
3. The test seam `fixtures::widget::editor_of` is accepted (test-only, behind `fixtures`).
4. The joined scenario has no `hbstudio.toml` and no project pack: in stage 2 it covers the text layer and profile-less completion; joining the registry and bench layers at app level goes to the stage-3 G contract.
5. To the stage-end document pass: the `allow(dead_code)` in `hbs_view_explorer/tests/support` (decision 23 item 3).
6. To the S2-G9 brief: a hand-built analysis emits its event from the analysis entity's update, with the key and line ids of the opened document; the four stage-marker tests are in `tests/part2/`.

## 30. S2-G9 intake (2026-11-21)

S2-G9 (`dab2312`, `hbs_view_source` part 2: the analysis strip and decorations, completion menu, quick fixes, outline, test reveal) is accepted with the readings of `hbs_view_source.md` 9.14 (5: an empty completion list closes the earlier menu; 9: the caret's row is shown as the tree's selection). It names no `LayerReason::NotInThisStage` (G-16). The lead saved its report. Its requests:

1. **The strip sits at the top of the view** (reading 1) and **the [출발점] icons and tones** of the strip items, the `Hint` tone of zero counts and the outline's `낡음` and `쓸 수 없음` labels (readings 2, 9): onto the owner's screen checklist 1; `ux.md` 4.8 and 3 take them at the stage-end document pass after the owner has seen them.
2. Readings 5 and 9: accepted.
3. To S2-G10: the source view and the outline panel get the same analysis service through `with_analysis`; the outline's `Requested` is handled as in part 1 (open the document and reveal, 9.10); notice levels follow `hbstudio.md` 49's part-2 reading (`CompletionUnavailable` and `FixStale` are `Warning`, `FixRefused` is `Error`), where `source_notice` now shows every non-`Rejected` notice as `Error`.
4. A test means to order a registry build against a completion (to test the registry-generation check of completion lists): to the stage-3 G contract (a harness helper or a service seam).

## 31. S2-G10 intake (2026-11-21)

S2-G10 (`0e93188`, `hbstudio` assembly part 2: the outline panel, the four editor commands, the registries and analysis wired, the joined scenario without the `uses` step) is accepted with the readings of `hbstudio.md` 49.29. The real `main` passes the product pack place. The scenario was checked under scheduler seeds 0 to 39. The lead saved its report. Its requests:

1. The accessor `Assembly::outline()` is accepted as contract-49 surface (it is how a test sees the outline rows of the registered panel).
2. The refusal level of part-1 editor commands (`편집기: 찾기`, `편집기: 바꾸기`) stays `Error` in stage 2; the levels of all editor-command refusals are put before the owner with the screen checklist and aligned at the stage-end pass.
3. The [출발점] values (panel id `hbstudio.panel.outline`, the part-2 notice levels, the part-2 command refusal levels) and the list of acceptance item 4 (what can first be seen in a real window) go onto the owner's screen checklist 1 with decision 29 item 1.
4. A means to test `FixRefused` at assembly level goes to the stage-3 G contract.
5. **Scheduler seeds**: at the stage end the lead runs the `hbstudio` and `hbs_view_source` windowless tests once with `ITERATIONS=40` as a check (not a gate rule for now); a seed-dependent failure is a finding.

## 32. S2-G11 first run: gate FAIL on three earlier tests; widened (2026-11-21)

S2-G11's first run (`d70ab42`, `hbs_workspace` part 3: the derived plan, the registry and bench layers, files beside the document in one table, a build whose `problems()` change publishes, completion with a profile; fifteen mutations caught) fails its core gate on three tests of earlier packages that assume only the text layer has findings: `hbs_workspace/tests/analysis/text.rs` 98 and 193 (S2-G8) and `hbstudio/tests/scenario/commands.rs` 146 to 159 (S2-G10). Those assertions are the kind G-16 told the earlier packages not to make; this is the named exception to "a later package cannot edit an earlier folder". The scope gains those two files; S2-G11 changes them to compare the text layer only (and the diagnostic-command test to take every mark), with its reasons. The lead saved the first report. Its other requests:

1. Readings 1 to 14 of `hbs_workspace.md` 27.40 are accepted (2: every pack group file of the registry is given to the plan; 4: a profile whose procedure file cannot be used is not used; 5: `NotToml` comes before the registry's reason; 6: the folder name for a manifest, `None` for a bench file; 10: a changed reason alone reanalyses, held beside the key).
2. **Pack group files given to the plan** differ from the command line's (only the reached ones, `hbs_cli.md` 20.17 item 3), so the plan's `file` lines differ for a test that calls no pack group. One N-lane function that picks the reached files, used by both, goes to the stage-3 G contract (when a plan view first shows them); stated as a stage-2 limit.
3. **A procedure file that cannot be used** gets its own reason (`ProfileProblem::Procedures` with the input error), not a borrowed chain error: done in this continuation (a small contract-27 change inside the scope).
4. The bench file's name given to `decode_bench`, and an `import` line of a document whose path is not Unicode (now a false `import-missing`): to the stage-wide review.
5. `AnalysisKey` keeps its shape (the unbound reason stays beside the key, reading 10).

S2-G11 continued (`83b482b`, gate PASS; seven mutations caught): the three earlier tests compare the text layer only (the diagnostic-command test takes every mark, as the source view draws one per finding); an unusable procedure file is `ProfileProblem::Procedures(ProcedureProblem)` with `Input(InputError)` and `NotText { path, valid_up_to, excerpt }` (a new `#[non_exhaustive]` enum, because `InputError` has no place for non-UTF-8 bytes and a made-up `detail` would pass as system text): accepted, with the new sentences of 27.40. To the stage-end pass: the source view shows every `DutProfileNotLoaded(_)` as `DUT 프로필을 읽지 못함`, so chain and procedure failures read the same (a `ux.md` and source-view item); a trait test of `ProcedureProblem` in `tests/surface/contract27b`.

## 33. S2-GD (stage-end G tidy) accepted (2026-11-21)

S2-GD (`257eb18`, gate PASS): the `NotInThisStage` word of `hbstudio/tests/start/mod.rs` is gone, the reasonless `allow(dead_code)` of `hbs_view_explorer/tests/support` removed, a procedure-file failure reads `DUT 절차 파일을 읽지 못함` beside the chain's `DUT 프로필을 읽지 못함` (a [출발점] text in `hbs_view_source.md` 9.9, onto the owner's screen checklist 1), `ProcedureProblem`'s trait tests added, the stale `hbs_workspace.md` and test text fixed; mutations caught. `ProfileProblem::Findings` keeps `DUT 프로필을 읽지 못함` (the owner sees it with the checklist). The remaining four `NotInThisStage` words are S2-D3's.

S2-GD's intake core gate failed only because main's new demo-pack scan (S2-T, `df7c2fc`) ran against S2-GD's tree, which branched at `1b1b651` before S2-T fixed the `hbs_plan/src/node.rs` comment (a file outside S2-GD's scope). The lead merged without that stale-tree core gate and took the full gate on the merged tree as the acceptance. The same applies to S2-D3 (same base).

## 34. S2-RF-G (stage-wide review fixes, G) accepted (2026-11-21)

S2-RF-G (`44c09ab`, rows r1 `82cc678` and r2, each core gate PASS) closes the G share of `S2-R\decisions.md`: honesty-2 (a document whose path is not Unicode binds without its imports and says so, `들여올 파일을 읽지 못함: 경로가 유니코드가 아님`), honesty-3 (the settings window's field, search field and combo box pass the kit's `Rejected` and `RenderFailed` on as notices), ui-4 (a save that fails after its tab closed is a notice with the file and its cause), ui-5 and tests-2 (a pending finder list waits for the composition and says `찾는 중` when it ends unchanged), arch-6 (one temporary-file sequence), tests-1 (`ShellFrame` and `SettingsFrame` record the resolved `Theme` the render drew with; the assembly test sees both windows follow the mode), ui-2 (a list that arrives after the focus left gets no menu), ui-3 (the outline source is built off the foreground, the replaced one released there). Mutations caught for each. The report was saved by the lead from the agent's last messages (row r1's text appended).

Requests:
1. `편집기: 완성 보이기` run while the focus is outside the editor now shows nothing (`hbstudio.md` 49.30 the 5). Stage 2 keeps it (no false value is shown; it is named on the owner's screen checklist 1). Stage 3's G contract makes the command give the editor the focus first (49.21's change), the Zed behaviour of the palette returning the focus to the editor. On the inventory 5 G list.
2. `ux.md` lines (r1: the notice sources and two notice texts in 1, the composition sentence in 2.1.2, the diagnostics strip line in 4.8; r2: the focus condition in 4.8's "띄우는 때", the outline's first build under `찾는 중` in 3): the lead writes them with the stage-end `ux.md` pass. The three new [출발점] texts go onto the owner's screen checklist 1.
3. The settings window's font size has no test that it reaches the window: stage 3's G contract (inventory 5).
4. The N share of e2e-5 (`hbs_cli.md` 20.17 the 4) is in S2-RF-N's brief.

## 35. S2-UX accepted (2026-11-22)

S2-UX (`598588d`, gate PASS, `docs/spec/ux.md` only) writes the lines decision 34's 2 handed over, each copied from the merged contract (the report tables the contract section for each), and fills the owner's screen checklist 1 in 12 with every inventory 3 item marked missing or partial, plus the S2-RF-G and S2-GD texts, the outside-focus `편집기: 완성 보이기` limit and R6. It added only (seven crates' tests read `ux.md` with `contains`). Its requests: the `ux.md` items that wait for the owner's look (decisions 29's 1, 30's 1, 31's 2) stay in inventory 1 until the owner has seen checklist 1; the main checkout path `D:\hbstudio` in 12 is the documented project path (no user name), accepted.

## 36. S2-AG accepted (2026-11-22)

S2-AG (`c514971`, gate PASS) closes G6 of `S2-END\acc2-check.md` (S2-C decision 56's 2) with three assembly tests in `hbstudio/tests/start/status.rs`: the document item follows the active tab (switched by the shell keys, so no document event masks it), closing the active tab shows the tab that becomes active, and the last tab closed while its save runs empties the item at once. Six mutations caught (three "any open document" choices, no refresh on activation, no clear without an active tab, no refresh on tab close). No assembly code changed; `hbstudio.md` 49.16's case list is not extended (the tests are named in ACC-2.12's row instead).
