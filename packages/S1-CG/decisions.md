# S1-CG: lead decisions on the stage-1 G-lane contract plan

- Decided by the lead session on 2026-11-20, after the final plan (`plan.md`, after three critiques).
- `plan.md` marks every point the documents do not decide as **GD-n** and assumes its recommendation. This file settles them. Where this file and `plan.md` differ, this file wins. Where `plan.md` and `ux.md`, the design or the Zed reference differ on a point not listed here, stop and report.

## 1. Accepted as recommended

All open decisions of `plan.md` section 7.1 are accepted with the recommended option:

GD-1 (a), GD-2 (two packages), GD-3 (as 3.4 and 3.6), GD-4 (a), GD-5 (a, the seven keys), GD-6 (a), GD-7, GD-8 (a), GD-9 (the rule table as starting values; `home` to column 0), GD-10 (a), GD-11 (a), GD-12 (a), GD-13 (a), GD-14 (a and c), GD-15 (a, 2 MiB), GD-16, GD-17 (as written, reading (i)), GD-18 (a), GD-19 (1a, tooltip, paging control carries the mark, kit paging kept), GD-20 (a, with the stage-2 assembly contract), GD-21 (a), GD-22 (now, as generic kit rules), GD-23 (a, two contract packages), GD-24 (as 3.1), GD-25 (a), GD-26 (a), GD-27 (a), GD-28 (a), GD-29 (a, `저장 안 됨`), GD-30 (a).

## 2. Notes that bind the contract authors

1. **GD-27 is accepted explicitly.** The editor's edit path is the synchronous `EditorHost` with the widget's own generation. The coarse wording of contracts 45 and 46 in the N-lane plan (`packages\S1-C\plan.md` section 4) is replaced by this plan wherever they differ (also GD-13: no "saved revision" field).
2. **GD-11.** `TextBuffer::apply_merged` is added to contract 13 inside package S1-C before that package merges (the lead orders it there). S1-CGb builds on the merged contract 13.
3. **GD-6 and GD-5 change `ux.md` 7.1.** The lead has the rows written into `ux.md` (package S1-U1) before S1-CGa starts; S1-CGa's base holds them. The `Tab / Shift+Tab` row of `docs\interfaces\hbs_shell.md` gets the same exception in S1-CGa, because that document belongs to contract 4, which contract 46 widens.
4. **GD-29.** The state word for a document with unsaved edits is `저장 안 됨`. Package S1-U1 adds it to `ux.md` section 3 and the glossary and aligns ER-7.
5. **What stays undecided stays visible.** Rules accepted "as starting values" (GD-9, GD-16, GD-17, GD-24, GD-25) are written into `ux.md` as [출발점], go into the hand-written fixture cases, and go onto the owner's screen checklist of stage 2. They are not presented as Zed facts.
6. **Two contract packages.** S1-CGa (contract 46: `hbs_ui`, `hbs_shell`) starts when S1-U1 is merged. S1-CGb (contract 45: `hbs_workspace`) starts when S1-C is merged.

## 3. What the lead does around these packages

- `ux.md`, glossary, design chapters 10 and 12, `quality-rules.md` (ER-6, ER-7, PF-3) and a decision record: package S1-U1, from `plan.md` 7.2 and 3.8.
- Contract 13 addition (`apply_merged`): inside S1-C.
- `interfaces.md` states, the dependency ledger, the stage-2 reminders of `plan.md` 7.2: with the merges.

## 4. Corrections found by the review of S1-U1 (2026-11-20)

Binding for S1-CGa (and for whoever writes `hbs_ui.md` and `hbs_shell.md` from `plan.md` 3.8):

1. `plan.md` 3.8 says Zed shows minimap, sticky scroll and relative line numbers by default. The Zed reference says all three are off by default. `ux.md` 4.1 follows the reference and is right. Do not copy the 3.8 wording.
2. `plan.md` 3.8 misses the reference 9.9 bindings Save As (`ctrl-shift-s`), Save All (`ctrl-k s`), Save Without Format (`ctrl-k ctrl-shift-s`), Close Window (`ctrl-shift-w`), Quit (`ctrl-q`) and the second file finder key (`ctrl-e`). They are not taken in stage 1; `ux.md` lists them as differences (fix round of S1-U1).
3. The palette differences of `ux.md` 2.1.2 include `ctrl-alt-enter`, `shift-alt-enter`, `shift-pageup`, `shift-pagedown` and `home`/`end` without context. Use that list.
4. The dirty mark of a document tab is a named exception to "state labels are icon plus words": mark always, words in the tooltip; the words are always visible in the status bar item for the active document, which is a requirement of the stage-2 assembly (fix round of S1-U1, ADR 0025). Contract 46 documents state the exception with that wording.
5. `OpenError::TooLarge` gets its own byte test case in S1-CGb's fixtures and in S1-G3's acceptance (ER-6 names the limit).

## 5. Answers to the requests of S1-CGa rows 0 to 2 (2026-11-20)

Request numbers follow `packages\S1-CGa\report.md`.

Row 0
- Gallery page-strip key `ctrl-alt-p`: accepted (developer example only).
- Shell test support with the commands that call shell methods (`ShellSlot`, `shell_command`, added in row 2): accepted.

Row 1, editor (A1 to A4)
- A1.1 / 46.23 "empty-selection Tab": the request is `EditKind::Typing` and continues a typing run (it inserts one indent unit at the caret like typed spaces).
- A1.2: `MoveLinesUp/Down` sends one edit replacing the smallest byte range that covers the moved rows and the neighbour row.
- A1.3: double-click, `FindNext/Previous` and `SelectAll` give a forward selection (anchor at start, head at end).
- A1.4: `left`/`right` on a non-empty selection collapse to its start/end without moving further.
- A1.5: `up` on the first row goes to column 0 of that row; `down` on the last row goes to the end of that row; a page is the number of fully visible rows, at least 1.
- A1.6: an operation that changes nothing sends no edit request.
- A1.7: a row of only spaces and tabs is blank (comment toggle and indent skip it, as they skip empty rows).
- A1.8 / 46.23 "rejected edit": when the host refuses, text and selection stay, the widget emits `Rejected`, and the call reports the refusal as a value, not as an error.
- A1.9 / 46.23 "error variants": a find answer range that is out of the text, not on a character boundary or empty is one new variant `InvalidMatch { index }`; `Overlap` and `TooManyMatches` stay; any other position argument outside the text or off a character boundary is one variant `PositionOutOfRange`.
- A1.10: when an edit point equals a selection endpoint (comment toggle, outdent), the start stays before the inserted text and the end moves after it.
- A1.11: word deletion does not cross a line break unless the caret is at a row start or end; there it deletes only the line break.
- A1.12: `ctrl-h` fills the query by the same rule as `ctrl-f`.
- A1.13: an empty query shows no count and no status words.
- A2 (cases that go to S1-G1a's tests): accepted. A3 (generation 0, first caret, `EditorOptions` rules, `EditorError` wording, `tab_index` of the find fields): accepted. A4: done.

Row 1, kit (B1 to B5, C1)
- B1: after paging, focus stays on the paging control (plan 3.6). This changes a contract-3 behaviour on purpose; `hbs_ui.md` says so.
- B2: `Picker::new` keeps the placeholder argument; the document states it must be one line.
- B3: "where the first match starts" counts Unicode scalar values.
- B4: the overlay layer reports a press outside its content as an event, so the shell can close the palette (GD-17).
- B5: add the NOTICE line for `src/modal.rs`.
- C1: one `Evidence` type in `hbs_ui::fixtures`, used by both key tables.

Row 1 document (46.23)
- Row heights and margins of picker, table and tree: the kit's existing list row height and the theme spacing tokens.
- Table: a press selects a row; `enter` or a double press activates it; the wheel scrolls the virtualized rows like the kit list.
- Modal: `tab` and the arrow keys wrap from the last answer to the first and back.
- The four places where the document followed the skeleton (paging focus, comment prefix refusal, whitespace-only text counts as empty, the extra surfaces) are accepted.
- Missing `editor_cases()`: add cases for line move, double press, empty-selection `tab`, a stale `edit` (old generation) and an inconsistent `Replaced` pair. Composition cases stay with S1-G1a (A2).

Row 2, shell
- 1: `add_command` refuses a title that is empty, whitespace only or holds a line break (`RegistrationError::InvalidTitle`). The reason of `Unavailable` is a validated value type whose constructor refuses empty, whitespace-only or multi-line text (G-7). A tab title follows the same rule (`TabError::InvalidTitle` replaces `EmptyTitle`).
- 2: when the overlay closes, focus goes back to where it was if the active center item is still the one that was active when the overlay opened; otherwise it goes to the active item.
- 3: `Command` gets an optional one-line description; the palette row shows it when present.
- 4: accepted.

## 6. Answers to the requests of S1-CGa row 3 (2026-11-20)

Request numbers follow the `## 행 3 보완` section of `packages\S1-CGa\report.md`.

Request 1: the eleven readings are accepted as written.
- 1: a call that returns `Err` changes nothing and does not also emit `Rejected`. `Rejected` is for refused input.
- 2: only `edit` (called by the owner's code) reports the owner's refusal as a value (`Ok(false)` together with `Rejected(Refused)`). `perform` and `commit_composition` are input paths and keep `Result<(), _>`: a refusal there is reported by `Rejected` only.
- 3 to 11: accepted (position errors, a stale find answer is `Ok(false)` without range checks, an empty `edits` is `Ok(true)` with no effect, spacing tokens and row height, `OneLine`, `on_outside_press`, the `Step` shape, blank rows in comment toggle, the end row in line moves).

Request 2: the six open points.
- a. Comment toggle with an empty selection (a caret) at the insert point: the caret moves after the inserted text, with the content of the row. A1.10 stays for non-empty selections.
- b. `reveal` with a reversed range: an error, nothing scrolls. An empty range reveals that caret position. The document names the variant; no new variant is added for this.
- c. A second answer to a find request that was already answered: handled like a stale answer, `Ok(false)` and nothing changes.
- d. Line move where a selection ends at the start of a row that is not moved: that row stays, and the selection end moves with the block (it stays at the start of the row that now follows the block). The selection keeps its shape relative to the moved rows.
- e. A call that ended with `Err` leaves the widget as it was, including the typing run: typed characters after it continue the run.
- f. A tab tooltip's first line follows the same one-line rule as the tab title and is refused with the same error.

Request 3 (`ux.md` additions marked [출발점]): the lead's document package does it before stage 2 starts. Not this package.

Request 4 (`interfaces.md` 4.3 and 4.4): the lead updates them when contract 46 merges.

## 7. Answers to the requests of S1-CGa row "행 3 마무리" (2026-11-20)

These are final for stage 1. Where `hbs_ui.md` 46.23 or `hbs_shell.md` 46.15 still says a reading "needs confirmation", this section confirms it; the wave packages S1-G1a, S1-G1b and S1-G2 read this section with the documents.

- Reading 1: a reversed `reveal` range is `Err(Input(InvalidRange))`, checked after the two ends (`PositionOutOfRange` first). Accepted.
- Reading 2: a request counts as answered once an answer returned `Ok(true)`, also when that answer had `complete: false`; an answer refused with `Err` does not count, so the request still waits. Accepted.
- Reading 3: "a call that ended with `Err`" covers every call that can return `Err` (`edit`, `set_selection`, `set_source`, `reveal`, `set_find_matches`, `perform`). Accepted.
- Reading 4: the tab title and tooltip check is in `open_tab` and `set_tab_title`; `DocumentTab::tooltip` stays an infallible constructor. Accepted.
- Reading 5: section 6 summarised item 10 wrongly. Item 10 of the row-3 report ("outdent also trims rows of only spaces and tabs") is the accepted one; `hbs_ui.md` 46.7 stays as written.
- `hbs_shell.md` 46.15 reading 2 (`add_command` checks `EmptyName`, then `InvalidTitle`, then `DuplicateId`): accepted.
- The kit's `TabItem::tooltip` keeps accepting any text. The one-line rule is the shell's (the shell is where document titles and tooltips come from). No kit change.
- The `ux.md` [출발점] additions of the lead's document package also carry answers a, c, d and e of section 6.

## 8. Answers to the requests of S1-CGb (2026-11-20)

- 1: the undo and redo span reading is accepted: count the common prefix first, then the common suffix inside what is left, both stepping back to scalar boundaries; the redo span is the undo span with `old` and `new` swapped. The three cases that fix the value stay.
- 2: everything `hbs_workspace.md` section 10 settles beyond the plan is accepted (no `Display` on the error enums, `OpenRequest` never reused, an erroring call changes nothing and keeps the merge condition, no event at save start, save start and end change the snapshot and keep the revision, `ids()` in the order of the first `Opened`, snapshots are `Send + Sync`, the two expected-error constants and limit documents, the fixed id and path of `snapshot_lf`, `FILE_NAMES` as `[folder, file]`, `hold_target_open` sharing neither delete nor write). The order of two open errors for one file is left to S1-G3, which decides and reports.
- 3: noted (those ids live in `quality-rules.md`).
- 4: the lead updates `interfaces.md` and the dependency ledger at the merge.
- 5: the pointers to "contract 46" become pointers to `hbs_ui.md` and `hbs_shell.md` in the lead's document package; nothing changes in behaviour.

## 9. Answers to the requests of S1-G1b (2026-11-20)

- The nine readings of the report ("계약과 다른 점" 1 to 9) are accepted: the picker's `hint` is checked for line breaks with the other texts; a batch is checked before it is tested for lateness; a disabled picker takes no key and no press; a disabled item's reason is shown as given (the caller writes `쓸 수 없음(이유)`); table and tree `select` emit `Selected` on a change, a selection that disappears emits nothing, `set_row_count` is always `Ok(())`; the tree rules of item 6; frame records hold the border box; the modal choices of item 8 (a press on an answer chooses it, `focused` only while the box has focus, box width 24rem); no scroll bar on table and tree in stage 1, `pageup` and `pagedown` always taken.
- Item 10 (looks that need a window) goes to the owner's screen checklist of stage 2.
- Item 11 and the readings above go into `hbs_ui.md` in the lead's document package.
- Request 1: the lead adds the reported NOTICE lines after S1-G1a is merged (S1-G1a owns `NOTICE.md`).
- Request 3: the gallery's `Ctrl+W` on the tabs page (a key listener, gallery only) is accepted like `ctrl-alt-p`.

## 10. Answers to the requests of S1-G1a (2026-11-20)

- Request 1 (contract defect, accepted): `tests/surface/editor.rs`, test `a_new_editor_is_idle_at_generation_zero_with_the_caret_at_the_first_offset`, asserts an empty frame and no caret bounds after `Harness::new`, which draws a frame. No correct widget passes it. S1-G1a's fix round changes those two assertions so that they hold for a correct widget; "no candidate bounds before the first paint" stays tested (plan 1.3, IME group). This is a contract change carried by that fix round; its scope names the file.
- Request 2 (fixture defect, accepted): `src/fixtures/cases.rs`, case "paste: LF in the clipboard into a CRLF row": the inserted text ends at byte 8, so the expected selection and the selection of the request are `c(8)`, not `c(9)`. Changed in the same fix round; its scope names the file.
- Request 3: the ten readings are accepted. Reading 10 is a caller duty: while a find field has focus, an application binding on one of the bar's keys outside the protected set runs before the bar. Stage 1 has no such binding; the lead's document package writes the duty into `hbs_ui.md` 46.6.
- Request 4: the `constructed` wording (rows painted in the frame) and the 46.2 skeleton table go into the lead's document package.

## 11. Answers to the requests of S1-G3 (2026-11-20)

- 1: in stage 1 a failed save reports the error of the step that failed. If removing the temporary file fails too, that second cause is not on the surface; the temporary file name (`.hbs-save-<process>-<n>.tmp`) makes a leftover recognisable. Contract 27 decides whether `SaveError` carries it. Gap recorded on the board.
- 2: the order of two open errors (size first, so `TooLarge`) goes into `hbs_workspace.md` 4 and 10.10 in the lead's document package.
- 3: the service emits events and does not call `notify`. Whether views observe it with `cx.observe` is for contract 27 (stage 2).
- The untested branch (a write failure after the temporary file exists) is accepted for stage 1; no test means can make it without a full disk.

## 12. Answers to the requests of S1-G2 (2026-11-20)

- 1: a press on the tab that is already active does not move focus to its view in stage 1. The kit emits `TabSelected` only on a change (contract 3); making it emit on an unchanged pointer selection is a contract change for stage 2 (with the assembly, where it can be seen). It goes on the owner's screen checklist and the board.
- 2: the readings of decisions 3, 4, 5, 6, 8, 9, 10, 11, 12 and 15 are accepted, including 4 (the center slot of `ShellFrame::active_panels` is `None` while a document tab is active) and 15 (a document view comes before the restore error text). The lead's document package writes them into `hbs_shell.md`.
- 3: the palette query's `Rejected` and `RenderFailed` get a visible place in the stage-2 assembly (the status bar), not in stage 1, where nothing is shown to a person.
- 4: the stale `hbs_shell.md` lines go to the lead's document package.
- The rest of "남은 것" (4, 5) is accepted as stage-1 limits; the owner's screen checklist of stage 2 gets item 6.
