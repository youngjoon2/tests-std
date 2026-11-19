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
