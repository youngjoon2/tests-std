# S1-CG: stage-1 contract plan, G lane (contracts 45 and 46)

- Author role: contract architect, G lane (launched by the lead session). Status: final plan, after three critiques (section 8 lists how each finding was handled).
- Input read: design chapters 00, 01, 10, 11, 12 (and 6.2, 6.10, 13 for the editor rules); `docs\spec\ux.md`; `docs\spec\zed-reference.md` as merged on main (sections 0, 1, 2.4, 6.1, 8 to 11, with the "Windows 기본 키" tables 8.12, 9.9 and 10.7); ADR 0018, 0022; `docs\architecture\overview.md`, `interfaces.md`, `quality-rules.md`, `dependencies.md`; `docs\process\lead.md`, `workflow.md`; `AGENTS.md`; `tools\README.md` (with the fixture path rule of S1-T1, now merged), `tools\policy\layers.json`, `names.json`; `docs\interfaces\hbs_ui.md`, `hbs_shell.md`; sources and tests of `crates\hbs_ui` and `crates\hbs_shell`; `requirements.md` EDT-*, UI-*, ACC-1.7; the N-lane plan `packages\S1-C\plan.md` (0, 3.1, 3.2, contracts 13, 45, 46, 5, 6, 7, 8) with `decisions.md`; the `hbs_text` skeleton as committed on branch `pkg/S1-C`; the Apache-2.0 `gpui` and `gpui_windows` sources of the pinned commit, for API names and call order only.
- Not opened: any GPL Zed source, the Zed keymap files (the keys come from the reference's tables), `legacy\`.
- Nothing in this plan was built or run. Statements about cargo, the gate and gpui come from reading the documents and sources named above; section 5 ends with the ones that must be verified and names the unit that verifies each.
- Every point that the design, `ux.md` and the Zed reference do not decide is marked **[GD-n]** and listed in section 7.1 with options and a recommendation. The rest of the text assumes the recommendation. GD-1 and GD-2 are the two halves of OD-30 of the N-lane plan.
- Marks used for evidence: **[Z 8.12]** = Zed reference section 8.12; **[ux 4]** = `ux.md` section 4; **[kit]** = already fixed by the merged contract 3 or 4 (`hbs_ui.md`, `hbs_shell.md`, or the code they describe); **[ours]** = our own rule where the Zed documents are silent or mark the point "확인하지 못함" (`ux.md` 0: such a value is a starting value, [출발점]).

## 0. Conventions

The N-lane conventions C-1 to C-7 (`packages\S1-C\plan.md` section 0) hold here unless this section says otherwise.

**G-1 Skeleton bodies of gpui parts.** C-1 covers functions with an error channel. gpui parts also have bodies without one. The rule for each kind:

| Kind | Skeleton body |
|---|---|
| plain data, constructors, validation that has its own error variants, accessors, constant tables, fixed strings, `Display` of error enums | real, with a test in the contract unit |
| a method that returns `Result` | `Err(<Part>Error::NotInThisStage)` |
| `Render::render` of a new entity | exactly one child: the `Display` text of `<Part>Error::NotInThisStage` (`이 단계에 없음`). The marker is then in the body, so `gate.ps1 -Mode full -StageEnd` fails while a skeleton `render` is left |
| `EntityInputHandler` of the editor | query methods return `None`; `replace_text_in_range` and `replace_and_mark_text_in_range` emit `EditorEvent::Rejected(EditorError::NotInThisStage)` |
| a gallery entry (`examples\gallery\<entry>.rs`) | `build` returns a view that draws the `Display` text of the entry's part error `NotInThisStage`, so a gallery entry that was not filled also fails the stage-end check |
| functions of the merged contracts 3 and 4 | unchanged and working. A widening breaks no existing test, with three exceptions this plan names: the test that counts three `KEYMAP` rows (3.6), the gallery's file path (1.4), and the new field of `TabSelected` (3.5; no existing test builds that value) |

Stub-carrying enums and who removes the variant: `EditorError` (S1-G1a); `PickerError`, `TableError`, `TreeError`, `ModalError`, `TabItemError` (S1-G1b); `TabError`, `ShellError` (S1-G2); `OpenError`, `EditFailure`, `SaveError`, `CloseError` (S1-G3).

**G-2 Fixtures.** Each of the three crates gets the cargo feature `fixtures` and the directory `src\fixtures\` (C-2). The gate's `layers` stage allows a fixture path only in `.rs` files under a crate's `tests\` folder and inside its `src\fixtures\` folder; a `#[cfg(test)]` module in `src\` and an example are refused (`tools\README.md`, "Fixture paths"). Consequences:

- Every test that uses a fixture lives in the crate's one integration test target `tests\<crate>.rs` (modules are folders with `mod.rs`, as in `hbs_text`). `hbs_ui` and `hbs_shell` have no integration target today; each gets one. The target starts with the `compile_error!` guard for a build without the feature (precedent: `crates\hbs_text\tests\hbs_text.rs`).
- The in-source test modules of the existing parts stay where they are and use no fixture.
- The gallery example cannot call `hbs_ui::fixtures`; it carries its own small demonstration text store (section 1.4).
- Wave packages get no scope entry for `src\fixtures\**`, `tests\support\**`, `tests\<crate>.rs`, `tests\surface\**`, `tests\fixture\**` or `docs\interfaces\**`, so the `paths` stage refuses a wave package that edits what it is tested against.

**G-3 Fixed tables and strings are checked twice.** Every key table (`EDITOR_KEYMAP`, `FIND_BAR_KEYMAP`, `PICKER_KEYMAP`, `KEYMAP`) and every user-visible string of a new part is a `pub const` in product code and is written a second time by hand in the fixture module. Two tests guard them:

1. *Copy test.* The product constant equals the fixture copy. A wave package can change the product constant but not the copy, so a silent change of a key or a word fails its own gate.
2. *Evidence test.* Each row of a fixture key table names its evidence: the Zed action and context of a row of the reference's "Windows 기본 키" tables, or `Ours`. A test reads `docs\spec\zed-reference.md` (8.12, 9.9, 10.7) with `include_str!`, as the theme test reads `ux.md` 9 today, and fails when a row that claims Zed evidence is not in the table with that key, action and context. The shell's key test reads the table of `ux.md` 7.1 the same way and fails when a `KEYMAP` key is not in it. This closes the check "키가 7.1절과 참고서의 표와 같다" ([ux 12]) by machine.

**G-4 Units.**

- *Offset*: a UTF-8 byte offset into the whole source text. *Row*: 0-based index of a physical line. UTF-16 code units appear only in the `EntityInputHandler` methods (WU-5). Diagnostics columns (Unicode scalar count, [ux 4]) are not a widget concern in stage 1.
- Caret, selection and deletion move by Unicode scalar value, as in the existing inputs ([kit]: "커서·선택·삭제 단위는 Unicode scalar다"). No claim of full grapheme handling is added.
- UI strings are Korean (O7). Rust names and document structure are English.

**G-5 Tests need no window.** Everything is driven through `gpui::TestAppContext` and the part's own `frame()` record. A statement that needs eyes goes to the owner's screen checklist at the end of stage 2 and is not an acceptance criterion ([ux 12], TS-17). The test platform gives every glyph the same advance, so a frame expectation is computed from the rules of section 3, never taken as the real Windows picture.

**G-6 Caller callbacks and the entity being updated.** gpui panics when an entity is read or updated while it is being updated ("cannot update ... while it is already being updated"). A part that calls a caller's closure states which case holds:

- *Deferred.* The closure runs after the part's own update has ended (`Window::defer`). It may read and update the part. `Command::run` of the shell is of this kind.
- *Synchronous.* The closure runs inside the part's update and must not read or update that part; it gets what it needs as arguments. `EditorHost` and the availability check of a `Command` are of this kind.

**G-7 Entity constructors do not fail.** gpui builds an entity from a closure that returns the value (`cx.new(|cx| T)`), so a constructor that returned `Result` could only be used with a panic inside that closure. Validation therefore lives in a plain value type with a fallible constructor (`EditorOptions::new`, `ModalSpec::new`, `TableColumns::new`), and the entity constructor takes the validated value (precedent: `SplitExtent::new` and `Splitter::new`).

## 1. The stage-1 G slice

### 1.1 What exists at the end of stage 1

| Crate | New in stage 1 | State of the rest |
|---|---|---|
| `hbs_ui` (contract 46, widens 3) | `DocumentEditor` with its find-and-replace bar; `Picker` and the label matcher; `Table`; `Tree`; `Modal` **[GD-1]**; `TabBar` widened with a dirty mark, a close request, the cause of a selection and a selection that takes no focus; gallery entries for all of them | unchanged |
| `hbs_shell` (contract 46, widens 4) | document tabs in the center strip; the command palette; the unsaved-changes confirmation; seven keys added to the fixed keymap | regions, panels, status items, menu, layout state version 1: unchanged |
| `hbs_workspace` (contract 45, new crate) | the entity `Documents`: open, edit, undo, redo, save, close; snapshots; events | nothing else of the workspace service (contract 27) |

Nothing joins the three crates in stage 1. No crate depends on two of them, and there is no executable (design 12: no GUI can be started before the assembly package of stage 2 wave 2). Each crate is proven alone, without a window.

### 1.2 The editor minimum of `ux.md` 4: the widget's share

| 묶음 ([ux 4]) | The widget does in stage 1 | The owner of the text does | Later |
|---|---|---|---|
| 캐럿과 선택: 자유 캐럿, 여러 줄 선택 | everything: keyboard and mouse, one selection (no multi-cursor) | nothing | a selection shared between panels: contract 27 |
| 줄 편집: 블록 들여쓰기와 내어쓰기, 주석 켜고 끄기, 줄 옮기기와 복제 | computes the byte edits and the selection afterwards | gives the indent width and the comment prefix; applies the edits | structure-aware moves and `reparented` (design 6.10): `hbs_script`, contracts 22 and 28 |
| 클립보드: 잘라내기, 복사, 붙여넣기(여러 줄 포함) | everything, through the gpui clipboard | applies the edits | |
| 찾기: 찾기와 바꾸기 | the bar, its keys, the marks of the matches, the active match, the replace intents | runs the search (it can exceed 1 ms) and makes the replace edits | the search over workspace snapshots on the background executor: `hbs_view_source`, stage 2 wave 1 |
| 이력: 되돌리기 | the keys and the caret afterwards | owns the history (`hbs_text` through `hbs_workspace`) | |
| 입력: IME 조합 | everything, on the kit's one input core (2.7; WU-5, WU-6) | nothing | |
| 언어 도움: 완성, 줄 안 진단과 빠른 수정, outline | nothing | | contract 28, stage 2 |

Other lines of [ux 4] and where they land: "친 글자는 백그라운드 재해석보다 먼저 보인다" is met by the synchronous edit path of 2.2; "토큰 색은 여섯 가지다" is contract 28; "저장하지 않은 편집이 있으면 탭에 드러난다" is the dirty mark of the shell tab fed by `DocumentSnapshot::dirty`; "숨은 자동 저장은 없다" is a guarantee of contract 45.

### 1.3 Acceptance cells of design 12 (stage 1, lane G) and the tests that close them

| Cell (design 12) | Kind | Test group (target) | Uses | Package |
|---|---|---|---|---|
| wave 1: "`frame()` 기록 시험" | frame record test | **editor frame**: a source of 50 000 lines paints only the rows of the viewport and constructs at most that many plus a small constant; caret, selection, composition and match rectangles lie inside the text viewport; the gutter shows the row numbers of the painted rows; the active row and the tokens of section 3.1 are the ones recorded; the caret is revealed after a move (vertical margin, horizontal margin); a row with a tab places the caret at the next tab stop and a row with a lone carriage return gives it a place of its own (3.1 "Drawing"); the horizontal extent grows with the widest row shaped and does not shrink; the last row can be scrolled to the top; `frame().matches` holds painted matches only; UI and content font 12, 16, 24 and both themes (`tests\hbs_ui.rs`, module `editor`) | `fixtures::PlainText`, harness | S1-G1a |
| | frame record test | **picker, table, tree, modal, tabs frames**: rows built are bounded by the viewport for 50 000 items; active, disabled, selected, expanded, dirty and close marks are recorded; a dirty tab keeps its mark while the pointer is over it; a dirty tab on a page that is not shown marks the paging control; a modal traps focus (modules `picker`, `table`, `tree`, `modal`, `tabs`) | row and item fixtures | S1-G1b |
| wave 1: "IME 사례" | key, pointer and IME cases | **editor cases**: every entry of `fixtures::editor_cases()` is replayed against the widget with the recording host; the requests, the resulting bytes and the selection must equal the hand-written expectation. The IME group: Hangul steps `ㅎ`, `하`, `한` create no request and no selection event; commit creates exactly one request; result followed by the next syllable; a composition over a selection inside one row, and over a selection that spans rows; blur and window deactivation commit once; keys during composition go the native way and reach neither the widget nor a shell action; `tab` during composition commits and stays in the editor; a refused commit and a refused deletion before a composition; an astral character before the caret (UTF-16 offsets); a range that splits a surrogate pair is rejected; candidate bounds are `None` before the first paint and inside the viewport after it; composition handed over between the editor and the find input; paste during composition is refused; `set_source` during composition (kept when the change is elsewhere, dropped when it touches). The pointer group: click, shift-click, drag, double click | `editor_cases()`, harness IME and pointer helpers | S1-G1a |
| | table test | **one input core**: the entries of `fixtures::utf16_reject_cases()` are run against `TextInput` and against `DocumentEditor`; both reject the same ranges with the same `InputError` and change nothing | `utf16_reject_cases()` | S1-G1a |
| | key test | **key tables**: each row of `EDITOR_KEYMAP` and `FIND_BAR_KEYMAP` performs its action; the copy test and the evidence test of G-3; a key that is not in the tables is not consumed and reaches an application binding; no `EDITOR_KEYMAP` row acts while a find field has focus | `expected_editor_keymap()`, `expected_find_bar_keymap()` | S1-G1a |
| | key test | **picker, tree, table, modal keys** (with the G-3 tests for `PICKER_KEYMAP`), `tab` in the picker with and without a composition, and the matcher table (`match_cases()`, `order_cases()`) | fixtures | S1-G1b |
| wave 1: "gallery" | windowless example test | the gallery builds and draws every entry at font 12, 16, 24 in both themes (one loop in `main.rs`); each entry records its events (tests in the entry's own file) | the gallery's own text store | S1-G1a, S1-G1b |
| wave 2: "창 없는 탭 열기, 닫기, 저장 안 됨 확인" | key and frame record test | **tabs**: open, activate, title and dirty changes appear in `Shell::frame()` and `Shell::tabs()`; a click on a tab focuses its view, arrow keys in the strip keep the strip focused, paging keeps the paging control focused; `ctrl-pagedown` and `ctrl-pageup` switch from inside a focused view; closing a clean tab; closing a dirty tab opens the confirmation and each of the three answers has its outcome; after `저장`, a second close request closes a tab that is clean and asks again for a tab that is dirty again; `ctrl-w`, `ctrl-f4` and `ctrl-s` as key events; the tab activated after a close is the previously active one; focus is never left on a removed view; registered center panels still work beside document tabs; layout state version 1 round trip, in which no document tab id appears (`tests\hbs_shell.rs`, module `tabs`) | harness with a focusable test view, `fixtures::expected_unsaved_confirm()` | S1-G2 |
| | key and frame record test | **palette**: `ctrl-shift-p` and `f1` open and close it; typing through the input handler filters; `enter` runs after the palette is closed and focus is back; a command that calls a `Shell` method runs without a panic; an unavailable command is shown with its reason and does not run; the availability check gets the active tab; Hangul composition in the query blocks the keys; the G-3 tests for `KEYMAP` (module `palette`) | `fixtures::palette_cases()`, `expected_keymap()` | S1-G2 |
| wave 3: "창 없는 열기, 편집, 되돌리기, 저장의 바이트 시험" | byte test of saved files | **documents**: for each `fixtures::edit_cases()` entry: write the initial bytes to a scratch folder, open, compare the snapshot bytes, apply the patches, compare bytes and change span, undo (initial bytes), redo, save, read the file back and compare with the expected bytes; a path with Hangul and spaces; byte order mark, CRLF, mixed endings and no final newline survive; a save that fails before a temporary file exists and one that fails at the replace step both leave the target bytes and the dirty flag and no temporary file; non-UTF-8 bytes are an open error with the offset; a late save result does not clear a newer edit; one document per file for another letter case and another spelling of the path (`tests\hbs_workspace.rs`) | `edit_cases()`, byte documents, `hbs_testkit::scratch_dir` | S1-G3 |

Together these close ACC-1.7.

### 1.4 Gallery entries

The gallery moves from `examples\gallery.rs` to `examples\gallery\main.rs` with one module per entry, so that the two `hbs_ui` wave packages touch different files and neither touches `main.rs`.

- **Pages.** `main.rs` shows one page at a time, chosen by a kit `TabBar` at the top: the page `기본` (the gallery as it is today, unchanged, so its layout tests keep their geometry) and one page per entry.
- **Entry interface, fixed by the contract.** Each entry file has `pub(crate) const TITLE: &str` and `pub(crate) fn build(appearance: Entity<UiAppearance>, tab_base: isize, window: &mut Window, cx: &mut App) -> AnyView`. `main.rs` calls all six `build` functions when the gallery is created and gives each entry its own range of one hundred tab indices starting at `tab_base`. So no entry function is dead code in the non-test build (clippy pass 1, `-D warnings`), and a wave package fills only the body in its own file.
- **Tests.** The loop "every page draws at font 12, 16, 24 in both themes" lives in `main.rs` and is written by the contract. The event tests of an entry live in a `#[cfg(test)]` module of the entry's file and are written by the wave package.
- **Leaving the editor.** `tab` stays inside the editor (**[GD-6]**), so `main.rs` binds one key of its own, with a context, that moves focus from a page back to the page strip. This shows the caller duty stated in 3.1.

| Entry (file) | Shows |
|---|---|
| 문서 편집기 (`editor.rs`) | a `DocumentEditor` over the gallery's own in-memory text (a few `.hbt`-like lines with Hangul, a tab, a long line, 2 000 generated lines); beside it the selection, the last request kind and the undo depth as text; the find bar with a plain substring search written in the example |
| 고르기 목록 (`picker.rs`) | a `Picker` over invented command titles filtered with `match_label` |
| 표 (`table.rs`) | a `Table` of 50 000 invented rows with three columns |
| 트리 (`tree.rs`) | a `Tree` of invented folders and files with expand and collapse |
| 확인 창 (`modal.rs`) | a button that opens a `Modal`; the chosen answer as text |
| 탭 (`tabs.rs`) | a `TabBar` with dirty and closable items; the close mark and a key bound by the entry both remove the item |

All names and counts are invented ([kit]). The example is opened only by the owner (screen checklist); agents run its windowless tests.

## 2. Boundaries

### 2.1 Who owns what in stage 1

| Thing | Owner | Not the owner |
|---|---|---|
| the text of a document, its line ids, its history, its revision | `hbs_text::TextBuffer`, held by `hbs_workspace::Documents` | `hbs_ui` (holds a read-only snapshot handle), `hbs_shell` (holds a title and a flag) |
| reading and writing document files | `hbs_workspace` (design 11: "문서, 판, 선택, 파일 IO") | `hbs_files` gets nothing for this; `hbs_ui` and `hbs_shell` do no IO ([kit]) |
| caret, selection, scroll position, the composing string, the find bar state | `hbs_ui::DocumentEditor` | the workspace (a shared selection arrives with contract 27) |
| which byte edits a key means (indent, comment, line move, paste) | `hbs_ui::DocumentEditor` | the owner of the text applies them unchanged |
| searching the text | the owner of the text (`hbs_view_source` in stage 2) | the widget |
| which tabs are open, their order, which one is active, the close flow and its confirmation | `hbs_shell` | the registrant of the tab |
| whether a tab is dirty, saving, what a tab shows | the registrant of the tab: the assembly (the executable `hbstudio`, stage 2 wave 2) | `hbs_shell`; a view crate (it cannot name `hbs_shell`) |
| which commands exist | the registrant (`Registry::add_command`), plus four shell commands for tabs | the picker (it only lists what it is given); a view crate |
| filtering and ranking in the palette | `hbs_shell`, with `hbs_ui::picker::match_label` | the `Picker` part |

**What stage 2 joins, and where** (written here so that the stage-1 surfaces are checked against it; `tools\policy\layers.json`: a view depends on `hbs_ui`, model crates and pure data crates, never on `hbs_shell`; the shell offers panels no way to reach it, [kit]):

- `hbs_view_source` (view): the adapter between `DocumentSnapshot` and `EditorSource`; the `EditorHost` that calls `Documents`; running the search; completion, diagnostics, outline, token colours (contract 28). It exposes plain methods the assembly can call, for example "perform this `EditorAction`" and "which document is this".
- The assembly (`hbstudio`): every call into `hbs_shell`. It opens tabs, keeps the map from `TabId` to the view it created, feeds `set_tab_dirty` and `set_tab_title` from `DocumentEvent`s, answers `TabEvent`s, and registers the commands. A command that acts on the editor is registered by the assembly; its `run` gets the active tab id and calls the view's method. No view registers a command and no command type moves out of `hbs_shell` **[GD-26]**.

### 2.2 The text and its history: what the editor widget takes and gives

`hbs_ui` may not depend on an `hbs_` crate, so it cannot name `TextDocument`, `Patch` or `Revision`. The widget is a **controlled part without a text model of its own**:

- **It takes** a read-only source: `Rc<dyn EditorSource>`, a trait of the kit with four functions (length, line count, line by index, line of an offset). A line is given as its start offset, its text without ending and its ending bytes. This mirrors `hbs_text::Line` one to one, so the adapter of stage 2 copies nothing.
- **It gives** edits through a synchronous handler: `EditorHost::edit(&EditRequest) -> Option<Rc<dyn EditorSource>>`. The request holds ascending, non-overlapping byte replacements for the source the widget holds (the precondition of `TextBuffer::apply`) and the selection the widget will take afterwards. The host applies them to the document and returns the next source in the same call. `None` means refused; the widget then changes nothing.
- **Undo and redo** go the same way: `EditorHost::history(step) -> Option<HistoryReply>`; the reply carries the next source and the changed range, where the caret goes **[GD-12]**.
- **Changes from elsewhere** (a form edit, an accepted proposal, later stages) reach the widget through `set_source(source, SourceChange::Replaced { old, new })`. The owner can always give a new source; the widget never keeps showing a text the owner has replaced (3.1 "Source changes").
- **Notifications** that need no answer are gpui events (`EditorEvent`): selection changed, find requested, replace requested, rejected input.
- **The widget numbers its sources.** `generation()` rises with every source the widget takes (the reply of an edit, the reply of undo or redo, `set_source`). It is the widget's own count, not a document revision: the kit cannot name `Revision`, and an owner-defined number in the source would be a second thing to keep in step. Find answers and owner-made edits name the generation they were computed for, and a stale one is refused.

Why a synchronous handler and not "edit event out, new text in later" **[GD-27]** (the coarse contract 46 of the N-lane plan words it as events and a revision number in the source; this is the one place where this plan departs from that wording):

1. *No text in between.* With an event the widget would hold, from the key until the owner answers, a selection that belongs to a text it does not have yet, and it would need a way back when the owner refuses. With a call the new source is there when `edit` returns, and a refusal is a return value. Two widget actions inside one update (a test, a caller that drives the widget from its own update) see each other's result. On Windows the result string and the next composing string of one IME message arrive as two separate handler calls (`gpui_windows\src\events.rs`, Apache-2.0), each in its own update, so both shapes would work there; the call also holds where the two are grouped.
2. "친 글자는 백그라운드 재해석보다 먼저 보인다" ([ux 4], R3) then holds by construction: the next frame is drawn from the source the handler returned.
3. The existing kit already calls caller closures synchronously (the row renderer of `VirtualList` during its render, `Button::on_activate` from its event handler).

The cost is one rule for the host (G-6, synchronous): the handler runs inside the widget's own update; it must not read or update the widget entity. It gets everything it needs in the request.

**How `hbs_view_source` connects it without a second source of truth** (stage 2; the surface is checked against this sketch):

```text
struct SnapshotSource(Arc<DocumentSnapshot>)          impl EditorSource  (reads snapshot.text.lines())
struct DocumentHost { documents: Entity<Documents>, id: DocumentId, shown: Rc<RefCell<Arc<DocumentSnapshot>>> }
impl EditorHost for DocumentHost:
  edit(request)   -> patches = request.edits as hbs_text::Patch; merge = WithPrevious when request.continues, else NewStep
                     documents.update(|d, cx| d.edit(id, shown.revision, &patches, merge, cx))
                     Ok(snapshot) -> shown = snapshot; Some(source of snapshot);   Err(_) -> None
  history(step)   -> documents.update(|d, cx| d.undo(id, cx) | d.redo(id, cx))
                     Ok(snapshot) -> shown = snapshot; Some(HistoryReply { source of snapshot, changed: snapshot.last_change.span.new });   Err(_) -> None
view, on DocumentEvent::Changed { id, snapshot } (each event carries the snapshot of its own revision):
  snapshot.revision <= shown.revision            -> nothing (the widget already holds it: its own edit)
  snapshot.last_change.before == shown.revision  -> shown = snapshot; editor.set_source(source, Replaced { old: span.old, new: span.new })
  otherwise                                      -> shown = snapshot; editor.set_source(source, Reset)
```

The widget holds one `Rc` to the current immutable snapshot plus view state. The `base` revision passed to `Documents::edit` makes a request against an outdated source an error instead of a wrong edit. Events arrive in revision order and each carries its own snapshot, so the middle line is the ordinary case for a change made elsewhere and the last line is only the defined answer for a gap.

### 2.3 File IO for documents

`hbs_workspace` reads and writes document files itself with `std::fs`, on the gpui background executor; results are applied on the foreground (overview 5, PF-3). Nothing is added to `hbs_files`, so the N-lane contract 16 is not touched. The `windows` crate is not needed in stage 1 (the ledger allows it for this crate later). The kit and the shell stay without IO.

### 2.4 How the shell's tabs stay document-agnostic

The shell knows a tab as: an id chosen by the registrant (`TabId`, opaque text), a title, an optional tooltip, a dirty flag set by the registrant, and an opaque focusable view. It knows no path, no document id, no revision. It never saves. "Save" and "close" are requests it reports (`TabEvent`); the registrant answers by calling `set_tab_dirty`, `request_close_tab` and `discard_tab`.

The center strip lists the registered center panels first (as today: fixed, not closable, never dirty) and then the document tabs in the order they were opened **[GD-18]**. So the merged surface of contract 4 keeps working and the existing shell tests stay valid.

**Sub-views of a document** ([ux 2.1]: "문서마다 원문 / 단계 / 다이어그램 하위 보기가 있다"; EDT-8, S1 to S3) are not built in stage 1: only the source view exists until stage 3, and [ux 10] leaves the switching control to the stage-3 package. A stage-1 tab holds one view. `DocumentTab` is a builder with private fields, so "more views in one tab" is an addition to it, not a rewrite; because views may not name each other or the shell, the switcher will live in the shell or in the assembly. Callers must not assume that a tab has one view for good.

### 2.5 The unsaved-changes confirmation (OD-30) **[GD-1]**

The shell owns the flow and draws the confirmation with a kit part:

1. A close is requested (`ctrl-w`, `ctrl-f4`, the close mark of the tab, `Shell::request_close_tab`).
2. A clean tab closes at once; the shell emits `TabEvent::Closed`.
3. A dirty tab stays, and the shell shows the kit's `Modal` in its overlay layer with three answers **[GD-3]**: `저장`, `저장 안 함`, `취소`.
4. `저장` closes the confirmation, returns focus to where it was and emits `TabEvent::SaveRequested { id, then_close: true }`. The tab stays open. The registrant saves. When the result arrives it sets the dirty flag from the document (`set_tab_dirty(id, snapshot.dirty)`). After a successful save it calls `request_close_tab(id)` again: a clean tab closes; a tab that was edited while the file was being written is dirty again, so the confirmation is shown again. After a failed save it leaves the tab, which is still dirty (ER-7).
5. `저장 안 함` closes the tab and emits `Closed`. `취소` (also `escape`) does nothing.

So a save that was asked for never closes a tab by itself, and newer edits cannot be dropped on the way: a dirty tab disappears only through the answer `저장 안 함` or through `Shell::discard_tab`, whose name says what it does. A close request that comes while a save is running is an ordinary close request: the tab is dirty until the registrant says otherwise, so the confirmation is shown; `저장` asks the registrant again, its document service answers `InProgress`, and the one pending close-after-save stays.

The modal is drawn by the application and not by the system, although the Zed default is the system dialog ([Z 9.4], `use_system_prompts` true). Reason: a system dialog blocks the window's own key handling, and [ux 2.2] requires that no modal can swallow the "안전 상태로" key (ACC-4.1). The same overlay layer hosts the palette. This adds `Modal` to the stage-1 kit list of design 12 (which names editor widget, picker, table, tree); design 11 already lists "모달" among the kit's additions.

### 2.6 Keys

- **Where the keys come from.** The base is the reference's "Windows 기본 키" tables ([Z 8.12], [Z 9.9], [Z 10.7]), read from the pinned Windows keymap. Every key row of this plan names the Zed binding it follows, or says [ours]. The evidence test of G-3 keeps that claim true. Zed bindings of the same area that hbstudio does not take are listed in 3.8 and are written differences for `ux.md` (section 7.2).
- **Editor keys** belong to the kit (contract 3, widened by 46). They are one constant table `EDITOR_KEYMAP` in `hbs_ui`, single keystrokes only (no key chords). The widget handles them itself with key listeners, as the existing inputs do. The text element carries the key contexts `HbsTextInput HbsEditor` (and `composing` while composing or while a focus handover is pending), so the 24 keys the kit already protects with `NoAction` are protected in the editor too, and `install_text_input_keymap` adds `NoAction` in `HbsEditor` for the other rows. An application binding cannot take an editor key while the text has focus. The caller's duty is unchanged: bind everything with a context, then call `install_text_input_keymap` once ([kit]).
- **`tab` is a conflict between two [요구] lines.** [ux 7.1] and the fixed-key table of `hbs_shell.md` say "Tab / Shift+Tab: 현재 영역 안의 순환"; the head sentence of [ux 7.1] says the keys equal Zed's Windows defaults, and there `tab` and `shift-tab` are `editor::Tab` and `editor::Backtab` in every editor ([Z 8.12], keymap 65 and 66). The plan follows Zed inside the document editor and nowhere else **[GD-6]**; the lead amends the two rows.
- **Shell keys** belong to contract 4, and interfaces.md 4.4 says adding one is a contract change. Contract 46 is that change: `KEYMAP` grows from three to ten entries **[GD-5]**. The seven new keys are all rows of [Z 9.9] and [Z 10.7]: `ctrl-shift-p` and `f1` (palette), `ctrl-s` (save), `ctrl-w` and `ctrl-f4` (close the active tab), `ctrl-pagedown` and `ctrl-pageup` (next and previous tab). The reserved keys stay reserved. The last two are what lets the keyboard change documents while `tab` stays in the editor.
- **Order of the two documents.** The lead adds the accepted keys to [ux 7.1] before S1-CGa starts (section 6.1), because the shell's key test reads that table.

### 2.7 The one input core

Contract 3 guarantees one text-editing core (interfaces.md 4.3; `hbs_ui.md`: conversion and validation live only in `input_buffer.rs`). The editor is the third front on that core, beside `TextInput` and `TextArea`. What is shared, and what is not:

| Part of the core | The editor |
|---|---|
| `input_buffer.rs`: UTF-16 to UTF-8 conversion, range validation, the composition overlay (the composing string shown in place, the text under it kept) | uses the same `InputBuffer`, loaded with the text of one row: the row of the selection head. Every `EntityInputHandler` range and the composing string go through it. The package S1-G1a may add to this file (a way to load a row's text as it is, including a lone carriage return, and the byte target of a range) but changes no existing function; the tests of the two existing inputs pass unchanged |
| `InputError` | `EditorError::Input(InputError)` wraps it; the editor defines no range or composition error of its own |
| `input_focus.rs`: the per-window composition handover (`CompositionInput`, `after_composition`) | the editor registers like the two inputs, so a click into another input and `tab` in a region take the same path |
| `input_keymap.rs`: `NoAction` protection and the composing context | 2.6 |
| the value: `TextInput` and `TextArea` own their text | not shared: the editor owns no text (2.2). The buffer holds one row for the time of a query or a composition and is never the source of committed text |
| line endings: `TextArea` turns CRLF and a lone CR into LF | not shared: the editor keeps every byte of the source (I1, WU-7). Text that arrives through the input handler with a CR or LF in it is refused with `InputError::Multiline`, as in `TextInput`; line breaks come only from `InsertLineBreak` and `Paste` |

## 3. Surfaces

Legend: `// S` = the skeleton body is the stage stub (G-1); `// real` = delivered working by the contract unit with its test; no mark = plain data. Derives are `Clone, Debug, PartialEq, Eq` unless a type holds a closure, an entity or a trait object. Constructors of entities are real and do not fail (G-7): they build an idle value.

### 3.1 `hbs_ui::editor` (contract 46)

Files: `crates\hbs_ui\src\editor\mod.rs` (public surface) and further files of the wave package's choice in that directory.

```rust
pub const EDITOR_CONTEXT: &str = "HbsEditor";            // key context, set beside TEXT_INPUT_CONTEXT
pub const EDITOR_GUTTER_MIN_DIGITS: usize = 4;           // [Z 8.9] gutter.min_line_number_digits
pub const EDITOR_SCROLL_MARGIN_ROWS: usize = 3;          // [Z 8.10] vertical_scroll_margin
pub const EDITOR_HSCROLL_MARGIN_COLUMNS: usize = 5;      // [Z 8.10] horizontal_scroll_margin
pub const EDITOR_TAB_COLUMNS: usize = 4;                 // [Z 8.3] tab_size; how a tab character is drawn [GD-25]
pub const EDITOR_INDENT_MAX: u8 = 8;                     // ST-3: an indent step wider than this is refused
pub const FIND_MATCHES_MAX: usize = 10_000;              // [ours] most match ranges one answer may hold [GD-16]

/// One physical line of the source.
pub struct SourceLine<'a> {
    pub start: usize,     // offset of the first content byte (after a byte order mark on the first line)
    pub text: &'a str,    // the line without its ending and without a byte order mark
    pub ending: &'a str,  // "", "\n" or "\r\n"
}
pub trait EditorSource {
    fn len(&self) -> usize;                                   // bytes of the whole text
    fn line_count(&self) -> usize;                            // physical lines; an empty text has none
    fn line(&self, index: usize) -> Option<SourceLine<'_>>;
    fn line_at(&self, offset: usize) -> Option<usize>;        // see "Rows and offsets"; must not scan the text
}

#[derive(Copy)] pub struct Selection { pub anchor: usize, pub head: usize }     // head is the caret
impl Selection { pub fn caret(at: usize) -> Selection; pub fn range(&self) -> Range<usize>; pub fn is_empty(&self) -> bool; }   // real

pub struct TextEdit { pub range: Range<usize>, pub text: SharedString }
#[derive(Copy)] pub enum EditKind { Typing, Composition, Delete, LineBreak, Paste, Cut, Indent, Outdent, ToggleComment,
    MoveLines, DuplicateLines, Replace, ReplaceAll, Program }
pub struct EditRequest {
    pub edits: Vec<TextEdit>,          // ascending, not overlapping, ranges in the source the widget holds
    pub kind: EditKind,
    pub continues: bool,               // this request continues the previous one as one history step [GD-11]
    pub selection_after: Selection,    // in the text after the edits
}
#[derive(Copy)] pub enum HistoryStep { Undo, Redo }
pub struct HistoryReply { pub source: Rc<dyn EditorSource>, pub changed: Range<usize> }   // range in the new text
pub trait EditorHost {
    fn edit(&self, request: &EditRequest, window: &mut Window, cx: &mut App) -> Option<Rc<dyn EditorSource>>;
    fn history(&self, step: HistoryStep, window: &mut Window, cx: &mut App) -> Option<HistoryReply>;
}

#[derive(Copy)] pub enum LineBreak { Lf, CrLf }
pub struct EditorOptions { /* private: indent_width, comment_prefix, line_break */ }
impl EditorOptions {
    pub fn new(indent_width: u8, comment_prefix: Option<SharedString>, line_break: LineBreak) -> Result<EditorOptions, EditorError>;   // real
    pub fn indent_width(&self) -> u8; pub fn comment_prefix(&self) -> Option<&str>; pub fn line_break(&self) -> LineBreak;
}
pub enum SourceChange { Reset, Replaced { old: Range<usize>, new: Range<usize> } }

#[derive(Copy)] pub enum Motion { Left, Right, Up, Down, PreviousWordStart, NextWordEnd, LineStart, LineEnd,
    PageUp, PageDown, DocumentStart, DocumentEnd }
#[derive(Copy)] pub enum EditorAction {
    Move(Motion), Select(Motion), SelectAll,
    DeleteBackward, DeleteForward, DeleteToPreviousWordStart, DeleteToNextWordEnd,
    InsertLineBreak, Tab, Backtab, Indent, Outdent, ToggleComment,
    MoveLinesUp, MoveLinesDown, DuplicateLinesUp, DuplicateLinesDown,
    Cut, Copy, Paste, Undo, Redo,
    OpenFind, OpenReplace, ToggleReplace, FindNext, FindPrevious, ToggleFindCase, ReplaceActive, ReplaceAll, FocusText, CloseFind,
}
#[derive(Copy)] pub enum FindField { Query, Replacement }
pub const EDITOR_KEYMAP: [(&str, EditorAction); 56] = [ /* the first table below */ ];
pub const FIND_BAR_KEYMAP: [(&str, Option<FindField>, EditorAction); 12] = [ /* the second table below; None = either field */ ];

pub struct FindRequest { pub generation: u64, pub query: SharedString, pub case_sensitive: bool }
pub struct FindMatches { pub ranges: Vec<Range<usize>>, pub complete: bool }   // complete == false: the text may hold more matches
pub enum ReplaceScope { Active(Range<usize>), All }
pub struct ReplaceRequest { pub find: FindRequest, pub replacement: SharedString, pub scope: ReplaceScope }
#[derive(Copy, Default)] pub enum FindStatus { #[default] Hidden, EmptyQuery, Searching, NoMatch,
    Matches { active: usize, total: usize, complete: bool } }   // active is an index into the ranges; it is shown as active + 1

#[derive(Copy)] pub enum EditorError { Input(InputError), Overlap, Stale, Options, NoCommentPrefix, Refused, SourceChanged,
    TooManyMatches, ClipboardNul, NotInThisStage }       // + Display, real
pub enum EditorEvent { SelectionChanged(Selection), FindRequested(FindRequest), FindClosed,
    ReplaceRequested(ReplaceRequest), Rejected(EditorError), RenderFailed(SharedString) }

pub struct EditorRowFrame { pub row: usize, pub bounds: Bounds<Pixels>, pub number: usize, pub number_token: Token, pub active: bool }
pub struct EditorMatchFrame { pub range: Range<usize>, pub bounds: Bounds<Pixels>, pub active: bool }
#[derive(Default)] pub struct EditorFrame {
    pub bounds: Option<Bounds<Pixels>>, pub gutter: Option<Bounds<Pixels>>, pub text: Option<Bounds<Pixels>>,   // text = the text viewport
    pub find_bar: Option<Bounds<Pixels>>, pub find_status: FindStatus,
    pub total_rows: usize, pub constructed: usize, pub rows: Vec<EditorRowFrame>,
    pub scroll: Point<Pixels>, pub content_width: Pixels, pub row_height: Pixels, pub font_size: Pixels,
    pub caret: Option<Bounds<Pixels>>, pub selection: Vec<Bounds<Pixels>>, pub composition: Vec<Bounds<Pixels>>,
    pub matches: Vec<EditorMatchFrame>,          // the matches painted in this frame, not all matches
    pub focused: bool,
}

pub struct DocumentEditor { /* private */ }
impl EventEmitter<EditorEvent> for DocumentEditor {}
impl Focusable for DocumentEditor { /* real */ }
impl EntityInputHandler for DocumentEditor { /* G-1 */ }
impl Render for DocumentEditor { /* S (G-1) */ }
impl DocumentEditor {
    pub fn new(appearance: Entity<UiAppearance>, options: EditorOptions, source: Rc<dyn EditorSource>,
        host: Rc<dyn EditorHost>, tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn source(&self) -> Rc<dyn EditorSource>;                                             // real
    pub fn generation(&self) -> u64;                                                          // real; rises with every new source
    pub fn selection(&self) -> Selection;                                                     // real
    pub fn composition(&self) -> Option<&str>;                                                // real
    pub fn find_inputs(&self) -> [Entity<TextInput>; 2];                                      // real; query, replacement
    pub fn frame(&self) -> &EditorFrame;                                                      // real
    pub fn caret_bounds(&self, offset: usize) -> Option<Bounds<Pixels>>;                      // real; from the last paint, None for a row that was not painted
    pub fn set_source(&mut self, source: Rc<dyn EditorSource>, change: SourceChange, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;   // S
    pub fn set_selection(&mut self, selection: Selection, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;   // S
    pub fn reveal(&mut self, range: Range<usize>, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;             // S
    pub fn perform(&mut self, action: EditorAction, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;           // S
    pub fn edit(&mut self, generation: u64, edits: Vec<TextEdit>, kind: EditKind, selection_after: Option<Selection>,
        window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;                                                        // S
    pub fn commit_composition(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), EditorError>;                       // S
    pub fn set_find_matches(&mut self, request: &FindRequest, matches: FindMatches, cx: &mut Context<Self>) -> Result<bool, EditorError>;   // S
}
```

**Rows and offsets.**

- The widget shows `line_count()` rows, plus one *end row* when the text is empty or its last line has an ending. The end row is numbered like a line and holds only the caret. (`hbs_text`: "an empty text has no line"; a text that ends with a line ending has no empty last line.)
- `line_at(offset)`: the index of the line whose content, ending or byte order mark holds the offset; for `offset == len()` it is the last line when that line has no ending, else `line_count()` (the end row). `None` above `len()`.
- A caret offset lies between `line(0).start` (0 for an empty text) and `len()`, on a scalar boundary, and never between the two bytes of a `"\r\n"` ending. So a byte order mark can be neither selected nor deleted (WU-7). A lone carriage return is content (N-lane OD-19) and is shown as content ("Drawing").
- *Touched rows* of a selection: the rows from the row of its start to the row of its end; when the selection is not empty and ends at the content start of a row, that last row is not touched. With an empty selection it is the caret row. The end row is never touched.
- *Classes of characters* for word rules: white space (`char::is_whitespace`), word characters (`char::is_alphanumeric` or `_`), and all others ([Z 8.2]: "낱말 이동은 공백과 문장 부호의 경계에서 멈춘다"; Zed takes the word characters from the language, which hbstudio does not have).

**Key table 1: the text has focus** (`EDITOR_KEYMAP`, 56 rows). A row is handled only while the text itself has focus, not while a find field has it. The last column is the Zed binding the row follows: action, and the line of the Windows keymap as [Z 8.12] gives it. The context is `Editor` unless noted.

| Key | Action | Zed binding ([Z 8.12]) |
|---|---|---|
| `left` `right` `up` `down` | `Move(Left, Right, Up, Down)` | `editor::MoveLeft` 92, `MoveRight` 93, `MoveUp` 80, `MoveDown` 87 |
| `ctrl-left` `ctrl-right` | `Move(PreviousWordStart, NextWordEnd)` | `editor::MoveToPreviousWordStart` 94, `MoveToNextWordEnd` 95 |
| `home` `end` | `Move(LineStart, LineEnd)` | `editor::MoveToBeginningOfLine` 86, `MoveToEndOfLine` 91 (their arguments: [GD-9]) |
| `pageup` `pagedown` | `Move(PageUp, PageDown)` | `editor::MovePageUp` 83, `MovePageDown` 88 |
| `ctrl-home` `ctrl-end` | `Move(DocumentStart, DocumentEnd)` | `editor::MoveToBeginning` 96, `MoveToEnd` 97 |
| `shift-` + each of the twelve keys above | `Select(...)` of the same motion | the twelve `editor::Select...` bindings, 98 to 105, 110, 111, 85, 90 |
| `ctrl-a` | `SelectAll` | `editor::SelectAll` 106 |
| `backspace` `shift-backspace` | `DeleteBackward` | `editor::Backspace` 63, 62 |
| `delete` | `DeleteForward` | `editor::Delete` 64 |
| `ctrl-backspace` `ctrl-delete` | `DeleteToPreviousWordStart`, `DeleteToNextWordEnd` | the bindings of the same names, 69, 70 |
| `enter` `shift-enter` | `InsertLineBreak` | `editor::Newline` 132, 131 (context `Editor && mode == full`) |
| `tab` `shift-tab` | `Tab`, `Backtab` | `editor::Tab` 65, `editor::Backtab` 66 **[GD-6]** |
| `ctrl-]` `ctrl-[` | `Indent`, `Outdent` | `editor::Indent` 543, `editor::Outdent` 542 |
| `ctrl-/` | `ToggleComment` | `editor::ToggleComments` 562 |
| `alt-up` `alt-down` | `MoveLinesUp`, `MoveLinesDown` | `editor::MoveLineUp` 547, `MoveLineDown` 548 |
| `shift-alt-up` `shift-alt-down` | `DuplicateLinesUp`, `DuplicateLinesDown` | `editor::DuplicateLineUp` 549, `DuplicateLineDown` 550 |
| `ctrl-x` `shift-delete` | `Cut` | `editor::Cut` 72, 71 |
| `ctrl-c` `ctrl-insert` | `Copy` | `editor::Copy` 74, 73 |
| `ctrl-v` `shift-insert` | `Paste` | `editor::Paste` 76, 75 |
| `ctrl-z` | `Undo` | `editor::Undo` 77 |
| `ctrl-y` `ctrl-shift-z` | `Redo` | `editor::Redo` 78, 79 |
| `ctrl-f` | `OpenFind` | `buffer_search::Deploy` 137 (`Editor && mode == full`) |
| `ctrl-h` | `OpenReplace` | `buffer_search::DeployReplace` 138 (`Editor && mode == full`) |
| `f3` `shift-f3` | `FindNext`, `FindPrevious` | `search::SelectNextMatch` 522, `SelectPreviousMatch` 523 (context `Pane`) |
| `alt-c` | `ToggleFindCase` | `search::ToggleCaseSensitive` 528 (context `Pane`) |
| `escape` | `CloseFind` | [ours]. Zed binds `escape` in `Editor` to `editor::Cancel` (61), and what that cancels is "확인하지 못함" |

`f3`, `shift-f3`, `alt-c` and `escape` act only while the bar is shown; otherwise the widget does not consume them. `escape` still cannot reach an application action while the text has focus, because it is in the kit's protected list. No row uses a key of `RESERVED_KEYS`, `F4`, a shell key of 3.6 or a key of [ux 8.1].

**Key table 2: a find field has focus** (`FIND_BAR_KEYMAP`, 12 rows). The context in Zed is `BufferSearchBar` unless noted.

| Key | Field | Action | Zed binding ([Z 8.12]) |
|---|---|---|---|
| `enter` | query | `FindNext` | `search::SelectNextMatch` 414 |
| `enter` | replacement | `ReplaceActive` | `search::ReplaceNext` 428 (context with `in_replace`; when that property is true is "확인하지 못함", we read it as "the replacement field has focus") |
| `ctrl-enter` | replacement | `ReplaceAll` | `search::ReplaceAll` 429 (same context) |
| `shift-enter` | either | `FindPrevious` | `search::SelectPreviousMatch` 415 |
| `f3` `shift-f3` | either | `FindNext`, `FindPrevious` | 522, 523 (context `Pane`) |
| `alt-c` | either | `ToggleFindCase` | 528 (context `Pane`) |
| `ctrl-f` | either | `OpenFind` (focus goes to the query) | `search::FocusSearch` 418 |
| `ctrl-h` | either | `ToggleReplace` | `search::ToggleReplace` 419 |
| `tab` | either | `FocusText` | `buffer_search::FocusEditor` 413 **[GD-28]** |
| `shift-tab` | either | `FocusText` | [ours] **[GD-28]** |
| `escape` | either | `CloseFind` | `buffer_search::Dismiss` 412 |

- The find fields are kit `TextInput`s, and a `TextInput` consumes `enter` with and without shift alike. So the bar takes its keys in a capture-phase listener on the bar element, before the field sees them. The listener does nothing while the field is composing or a focus handover is pending (`blocks_composite_keys`), so a composition in the query is never cut by a bar key.
- Keys the table does not hold are left to the field (caret keys, clipboard keys) and then to the application, as with any kit input. In particular `ctrl-z` in the query does not undo the document.
- The buttons of the bar (previous, next, case, replace, replace all, close) are pointer targets without a tab stop. Each has a key in the table, so the bar is fully usable from the keyboard; this is the rule the kit's `Scrollbar` already follows ([kit]).

**Editing rules.** Where the Zed documents are silent ([Z 6.1] lists the open points of 8.2 to 8.8) these rules are [ours] **[GD-9]**. Each has cases in `editor_cases()`.

| Action | Rule |
|---|---|
| typed text, IME commit | replaces the selection. No closing bracket is added, nothing is wrapped ([ux 4]: "화면이 사용자가 친 글자의 표기, 공백, 인용을 고치지 않는다") |
| line break of the document | the ending of the row that holds the insertion offset; when that row has none, the ending of the row above; when there is none either, `EditorOptions::line_break` **[GD-7]** |
| `InsertLineBreak` | replaces the selection with the line break of the document followed by the spaces and tabs that start the row of the selection start, as far as they lie before that start **[GD-8]** |
| `Paste` | replaces the selection with the clipboard text; every `"\r\n"` and every `"\n"` in it becomes the line break of the document at the insertion offset; a lone `"\r"` and every other character stay as they are; no re-indentation **[GD-7]** |
| `Cut`, `Copy` | the text of the selection, endings included; with an empty selection nothing happens and the clipboard is not written **[GD-10]**. A selection that holds U+0000 is refused with `Rejected(ClipboardNul)` and nothing is cut or written: the Windows clipboard cannot carry that character (gpui writes a space in its place), and the widget does not hand over text that would come back changed |
| `DeleteBackward`, `DeleteForward` | the selection, else one scalar; at a row boundary the whole ending |
| `Move(PreviousWordStart)`, `Move(NextWordEnd)` | to the previous word start: skip white space to the left, then one run of characters of one class, and stop at its start. To the next word end: skip white space to the right, then one run of one class, and stop at its end. A line ending counts as white space ([Z 8.2]: the two action names and the boundary sentence) |
| `DeleteToPreviousWordStart`, `DeleteToNextWordEnd` | deletes from the caret to the place the motion of the same name would reach, with two limits: when two or more white-space characters lie next to the caret in that direction, only that run is deleted ([Z 8.2]); at a row boundary only the ending is deleted ([ours]; the arguments of the Zed binding are "확인하지 못함") |
| `Tab` with an empty selection | inserts spaces from the caret up to the next multiple of the indent width, counted in scalars from the content start of the row. Never a tab character ([Z 8.3] `hard_tabs` false; design 6.2: "들여쓰기는 공백이다"). When `editor::Tab` inserts and when it indents is "확인하지 못함"; this split is [ours] |
| `Tab` with a selection | the same as `Indent` |
| `Indent` | inserts one indent width of spaces at the content start of every touched row that is not blank; one request |
| `Backtab`, `Outdent` | remove from every touched row up to one indent width of leading spaces, or one leading tab character; rows without leading white space stay; one request. The two actions do the same |
| `ToggleComment` | needs a comment prefix, else `NoCommentPrefix`. Blank touched rows are ignored and unchanged. When every other touched row starts, after its leading white space, with the prefix: remove the prefix and one following space if there is one. Otherwise insert the prefix and one space in every such row at the smallest leading-white-space width among them. One request. With an empty selection the caret row is the touched row ([Z 8.4]) |
| `MoveLinesUp`, `MoveLinesDown` | the contents of the touched rows change places with the content of the row above or below. The order of the line endings of the text does not change, so a last line without ending stays without ending. Nothing happens at the first or last line. The selection moves with the rows |
| `DuplicateLinesUp`, `DuplicateLinesDown` | inserts a copy of the touched rows, with their endings, above or below them. When the last touched row has no ending, the line break of the document separates the two blocks and the last row of the result has no ending. The selection ends on the copy in the direction of the action |
| `Move(Up, Down, PageUp, PageDown)` | keeps the horizontal position over successive moves, as the multi-line input does ([kit]); a page is the number of whole rows in the viewport, at least one ([kit] list rule) |
| `Move(LineStart)` | the content start of the row (column 0). The Zed binding carries `stop_at_indent: true`, whose meaning is "확인하지 못함"; stopping at the indentation first is the other option of [GD-9] |
| `Undo`, `Redo` | `EditorHost::history`; on a reply the caret is collapsed at `changed.end` and revealed **[GD-12]**. On `None` (nothing to undo, or refused) the widget stays as it was and emits nothing |
| `continues` | true when a `Typing` or `Composition` request inserts at the end of the previous such request's insertion, or a one-scalar `Delete` request follows one in the same direction, and since then there was no caret move, no other request, no line break, no `set_source` and no loss of focus. Also true for the `Composition` request that follows the widget's own deletion before a composition (see "IME") **[GD-11]** |

Selection after an edit: an end inside changed text follows the rule of the action; an end before it stays; an end after it shifts. For `Indent`, an end exactly at the content start of a touched row stays there.

**Mouse.** Click places the caret; shift-click extends the selection ([kit] input rule; Zed: "확인하지 못함"); dragging selects; a double click selects the run of one class under the pointer ([Z 8.2]: a double click selects the whole word). The wheel and the kit `Scrollbar` on both axes scroll. A click near the edge does not scroll ([Z 8.2] `autoscroll_on_clicks` false). A drag that leaves the viewport scrolls only when a mouse-move event arrives; there is no timer (PF-4). Not in stage 1: triple click, dragging a selection to move it, alt-click (multi-cursor, excluded by [ux 4]).

**Source changes.** The owner can always give a new source.

- `set_source(_, Reset)`: another text. Caret to the first offset, scroll to the top and the left, `generation` rises.
- `set_source(_, Replaced { old, new })`: the same text edited elsewhere; `old` is a range of the source the widget holds, `new` the range that took its place. A selection end before `old` stays, an end after it shifts by the length difference, an end inside it moves to `new.end`. The scroll position is kept. `generation` rises. A pair that does not fit (a range outside its text or off a scalar boundary, or lengths that do not add up to the new length) is refused with `Input(InvalidRange)` and the widget keeps the old source; the owner then gives `Reset`.
- A composition and a new source: with `Reset`, and with a `Replaced` whose `old` touches or overlaps the place of the composition, the composing string is dropped and `Rejected(SourceChanged)` is emitted. With a `Replaced` that lies wholly before or after that place, the composition goes on at its shifted place. (The composing string is display state; on Windows the input method sends the whole string again with its next message.)
- Whenever `generation` rises, the matches of the find bar are dropped at once (see "Find and replace").
- While composing, `edit`, `set_selection` and `perform` return `Err(Input(Composing))` and change nothing. The owner calls `commit_composition` first when it must go on. `reveal` and `set_find_matches` are allowed.
- `edit(generation, edits, kind, selection_after)`: the owner's way to change the text through the widget (replace, later completion). `generation` is the one the edits were computed for; when it is not the current one the call is `Err(Stale)` and nothing is sent. Otherwise it goes through `EditorHost::edit` like a key does. `selection_after: None` collapses the caret at the end of the last edit.

**IME** (WU-5, WU-6, [ux 4], [kit] "값·조합·범위") **[GD-24]**.

- The composing string is display state of the widget. It is not in the source, creates no request and no `SelectionChanged`.
- Scope. The ranges of `EntityInputHandler` are UTF-16 code units **counted from the content start of the row that holds the selection head**, over that row's text with the composing string in place. They are converted and validated by the kit's `InputBuffer` (2.7). A range that leaves the row, is reversed or splits a surrogate pair is rejected (`Rejected(Input(..))`) and changes nothing. The reported selection is the part of the selection inside that row. (The two inputs count from the start of their whole value; a document is too large for that.)
- A composition that starts over a selection inside one row follows the kit rule: the composing string is shown in place of the selected text and the source is not touched. The commit is one `Composition` request that replaces the selected range. If the composition ends empty (an empty composing string, or an empty commit), the selected text is deleted with one `Delete` request; the kit's inputs lose the selection in the same case.
- A composition that starts over a selection that spans rows: the widget first deletes the selection through the host (one `Delete` request) and then composes at the caret. The commit that follows has `continues` set, so deletion and commit are one history step. If the host refuses the deletion, no composition starts, nothing is shown as composing and `Rejected(Refused)` is emitted.
- `replace_text_in_range(None, text)` during a composition commits it: one `Composition` request. An empty text ends a composition that replaced no selection without a request. Without a composition it is typed text: one `Typing` request (nothing when the text and the selection are both empty).
- A refused commit ends the composition: the composing string is dropped, nothing is inserted, and `Rejected(Refused)` is emitted. The widget is then ready for the next message of the input method; it never stays composing over a source it cannot change.
- `unmark_text`, loss of focus, window deactivation and `commit_composition` commit the composing string once. A repeated call adds nothing. The known limit of the single-line input stays (a late native result after deactivation can repeat a syllable; [kit] "알려진 한계"); no test fixes that outcome as expected.
- While composing, the keys of both key tables are not handled by the widget, and application bindings are blocked by the existing composing context. The widget does not call `stop_propagation` to handle a composition key ([kit]).
- `tab` and `shift-tab` during a composition: the widget hands the key to the kit's handover path (`after_composition`: the handler stays for one paint without accepting input, which asks the input method to finish, then the rest is committed locally) with an action that does nothing more, and consumes the key. So the composition is committed, focus stays in the editor and nothing is indented; the next `tab` indents. This is the path the enclosing `FocusRegion` takes today for the same key, with "move focus" as its action; the editor must take the key first, or focus would leave it.
- `bounds_for_range` answers from the last paint: `None` before it, inside the text viewport after it.
- The composition handover between inputs (a click into another input, into a find field, or back) uses the kit's one per-window path.

**Find and replace.**

- The bar is part of the widget, drawn above the text inside the widget's bounds; two rows when replacing. Its two fields are kit `TextInput`s (`find_inputs()`). Where Zed puts the bar and its controls is "확인하지 못함" ([Z 8.7]); the layout is [ours].
- `OpenFind` from the text shows the bar and focuses the query. The query is seeded with the selection when it is not empty and lies in one row, else with the run of word characters at the caret, else it keeps its text ([Z 8.7] `seed_search_query_from_cursor` `always`). `OpenFind` from a find field only focuses the query.
- `OpenReplace` shows the bar with the replacement row; focus goes to the query when the bar was hidden, else to the replacement field. `ToggleReplace` shows or hides the replacement row; showing it focuses the replacement field, hiding it focuses the query. `FocusText` returns focus to the text and leaves the bar shown. The focus rules of these three are [ours] **[GD-28]**.
- The search is literal text. Case is ignored unless the option is on ([Z 8.7] `search.case_sensitive` false). No regular expressions (the ledger rejects a regex engine), no whole-word option in stage 1 **[GD-16]**. Matching is the owner's work and is by characters (WU-7); the widget only checks that no range splits one.
- **Requests.** Whenever the bar is shown and the query is not empty, a change of query, case option or `generation` drops the matches at once, sets the status `Searching` and emits `FindRequested`. So marks and counts of an older text are never shown as current (I3).
- **Answers.** The owner answers with `set_find_matches(&request, matches)`: `Ok(true)` when the request is still the current one (same generation, query and option), `Ok(false)` when it is late and was ignored (the pattern of `ComboBox::set_candidates`, [kit]). Ranges must be ascending, not overlapping, not empty and on scalar boundaries, else the whole answer is refused; more than `FIND_MATCHES_MAX` ranges is `TooManyMatches` (the owner sends the first ones with `complete: false`). Checking costs time in proportion to the number of ranges, which is why there is a limit.
- **Status.** No range and `complete`: `NoMatch`. No range and not `complete`: still `Searching` (nothing is known yet). Ranges: `Matches`; when not `complete` the count is shown as a lower bound.
- **Active match.** When matches arrive, the active one is the first that starts at or after the selection start, else the first ([Z 8.7] `search_wrap` true; the choice of the first active match is [ours]). `FindNext` and `FindPrevious` move it with wrap, select it and reveal it. Matches are painted with `search.match_background`, the active one with `search.active_match_background` ([ux 9]).
- **Replace.** `ReplaceActive` and the 바꾸기 button emit `ReplaceRequested` with `Active(range)`; `ReplaceAll` and the 모두 바꾸기 button emit it with `All`. Both are refused while the status is not `Matches` (nothing is emitted). The owner makes the edit with `edit(request.find.generation, .., EditKind::Replace | ReplaceAll, None)`; a request that became stale on the way is refused there. All replacements of `All` are one request, so one history step **[GD-16]**.
- `CloseFind` hides the bar, drops the matches, returns focus to the text and emits `FindClosed`.
- Fixed strings ([ours], G-3; the words not yet in `ux.md` 3 are **[GD-29]**): placeholders `찾기`, `바꾸기`; status `찾는 중`, `일치 없음`, `{n}/{total}`, `{n}/{total} 이상` when `complete` is false; tooltips `이전 일치`, `다음 일치`, `대소문자 구분`, `닫기`; buttons `바꾸기`, `모두 바꾸기`. A button that cannot act is shown disabled with its reason (FB-3), in the form of [ux 3]: `쓸 수 없음(검색어 없음)`, `쓸 수 없음(찾는 중)`, `쓸 수 없음(일치 없음)`. "Not known yet" is never shown as "none".

**Drawing.**

- No soft wrap ([Z 8.10] `soft_wrap` `none`): one row per line. Rows have one fixed height: content font size × 1.5 ([kit] multi-line input). Only the rows of the viewport are shaped and painted (PF-2). Shaping happens when the source, the composition, the appearance or the viewport changes, not in `render` (PF-1).
- **Display text of a row [GD-25].** A row is drawn from a display text with a map between source offsets and display positions; caret, selection, match rectangles, candidate bounds and pointer hits all go through that map. Two kinds of characters are not drawn as the font draws them:
  - A tab character is white space up to the next tab stop. Tab stops lie every `EDITOR_TAB_COLUMNS` advances of a space in the content font, counted from the start of the text area of the row.
  - Every other C0 control character and U+007F (a lone carriage return and U+0000 among them) is drawn as its Unicode control picture (U+2400 plus the code, U+2421 for U+007F) in `text.muted`. So a character that would otherwise be invisible has a place of its own, and the caret can be seen on either side of it.
  - Other white space (U+00A0, U+3000) is drawn as the font draws it; marking it is the work of the diagnostics of contract 28.
- **Vertical extent.** The last row can be scrolled up to the top of the viewport ([Z 8.10] `scroll_beyond_last_line` `one_page`). A keyboard move keeps `EDITOR_SCROLL_MARGIN_ROWS` rows between the caret and the upper or lower edge where the text allows it.
- **Horizontal extent [GD-21].** The widget does not know the widest line of the text without shaping every line. The content width is the largest right edge among the rows shaped since the last `Reset` or change of appearance, plus the horizontal margin; it grows when a wider row is shaped and does not shrink in between. Revealing the caret keeps `EDITOR_HSCROLL_MARGIN_COLUMNS` space advances between the caret and the left or right edge where the text allows it. `EditorFrame::content_width` records the value. So the horizontal scrollbar shows the widest row seen so far.
- Gutter with line numbers, at least `EDITOR_GUTTER_MIN_DIGITS` wide ([Z 8.9]); the active row has `editor.active_line.background` and `editor.active_line_number` ([Z 8.9] `current_line_highlight` `all`), the number of the row under the pointer `editor.hover_line_number`, the others `editor.line_number` ([ux 9]). Background `editor.background`, text `editor.foreground`, gutter `editor.gutter.background`, caret and selection `players[0].cursor` and `players[0].selection`, composition underline `text.accent` ([kit]), find bar `toolbar.background`.
- The caret does not blink ([ux 1]: "애니메이션은 넣지 않는다"; PF-4). The scrollbars are the kit's: shown whenever the content overflows ([kit]).
- Positions are `f32` pixels, as in gpui and the kit `Scrollbar`. Row positions are exact while the content height stays below 2^24 pixels (about 460 000 rows at content font 24); above that they are rounded to the `f32` grid **[GD-21]**.

**Caller duties.** Bind every application key with a context and install the kit protection last ([kit]). Give a key that moves focus out of the editor, because `tab` does not (the shell's region keys do it; the gallery binds its own). Run the search and answer `FindRequested`. Show `Rejected` errors (a refused edit is otherwise silent). Do not touch the editor entity from inside `EditorHost` (G-6).

**The description document guarantees:** the widget never changes text by itself: every change is a request to the host or a source given by the owner; a request holds valid, ascending, non-overlapping ranges on scalar boundaries; a byte order mark and the parts of a `"\r\n"` are never split; the composing string is never in a request before it is committed; all UTF-16 conversion goes through the kit's one input core; work per frame is proportional to the rows shown, not to the text; a refused request leaves source, selection and scroll as they were and emits `Rejected(Refused)`; marks and counts of an older source are never shown as current.

**Callers must not assume:** the widget searches, saves, remembers history or knows a file type; a request was applied before the host returned a source; `tab` leaves the widget; `edit` or `set_selection` work during a composition; `generation` equals a document revision; offsets are valid for another source; the horizontal scrollbar shows the widest line of the whole text; a very long line is cheap (**[GD-21]**); the windowless frame equals the real Windows picture; the temporary font ([kit] `FONT_FAMILY`) has fixed-width glyphs or a glyph for every control picture.

**Left for contract 28 (stage 2):** decorations over byte ranges (six token colours, inline diagnostics, marks for odd white space), completion popup anchoring (`caret_bounds` is there for it), outline; gutter marks (breakpoints, stage 5); a read-only mode. The find marks are drawn through one internal range-decoration path so that these are additions.

### 3.2 `hbs_ui::picker` (contract 46)

```rust
pub const PICKER_MAX_ROWS: usize = 12;                       // [ours] rows shown before the list scrolls
pub struct PickerItem { pub id: SharedString, pub label: SharedString, pub detail: Option<SharedString>, pub hint: Option<SharedString>,
    pub matches: Vec<Range<usize>>, pub disabled_reason: Option<SharedString> }
impl PickerItem { pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> PickerItem; }      // real
#[derive(Copy)] pub enum PickerItemFault { Multiline, MissingDisabledReason, ReversedRange, OutsideLabel, CharacterBoundary, RangeOrder }
#[derive(Copy)] pub enum PickerError { Item { index: usize, fault: PickerItemFault }, NotInThisStage }     // + Display
#[derive(Copy)] pub enum PickerAction { Next, Previous, PageDown, PageUp, Confirm, Dismiss }
pub const PICKER_KEYMAP: [(&str, PickerAction); 6] = [("down", Next), ("up", Previous), ("pagedown", PageDown), ("pageup", PageUp),
    ("enter", Confirm), ("escape", Dismiss)];
pub enum PickerEvent { QueryChanged(SharedString), Confirmed { index: usize, id: SharedString }, Dismissed,
    Rejected(InputError), RenderFailed(SharedString) }
#[derive(Copy)] pub enum PickerContent { Searching, Empty, Items }
pub struct PickerRowFrame { pub index: usize, pub bounds: Bounds<Pixels>, pub active: bool, pub disabled: bool }
pub struct PickerFrame { pub content: PickerContent, pub constructed: usize, pub rows: Vec<PickerRowFrame>,
    pub bounds: Option<Bounds<Pixels>>, pub viewport: Option<Bounds<Pixels>> }
pub struct Picker { /* private */ }
impl EventEmitter<PickerEvent> for Picker {}  impl Focusable for Picker {}  impl Render for Picker { /* S */ }
impl Picker {
    pub fn new(appearance: Entity<UiAppearance>, placeholder: impl Into<SharedString>, empty_label: impl Into<SharedString>,
        tab_index: isize, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn input(&self) -> Entity<TextInput>;                                                              // real
    pub fn active_index(&self) -> Option<usize>;                                                           // real
    pub fn frame(&self) -> PickerFrame;                                                                    // real
    pub fn set_items(&mut self, query: &str, items: Vec<PickerItem>, cx: &mut Context<Self>) -> Result<bool, PickerError>;   // S
}
#[derive(Copy, PartialOrd, Ord)] pub enum MatchRank { Prefix, WordStart, Substring, Scattered }
pub struct LabelMatch { pub ranges: Vec<Range<usize>>, pub rank: MatchRank }
pub fn match_label(query: &str, label: &str) -> Option<LabelMatch>;                                        // real
```

- A query field above a virtualized list. Focus stays in the field; the highlight in the list is not a focus position ([kit] combo box).
- `set_items(query, items)`: accepted (`Ok(true)`) when `query` equals the field's current confirmed value, else `Ok(false)`. Until items for the current value arrive the list shows `찾는 중`; an accepted empty set shows the caller's `empty_label`. The picker neither filters nor sorts ([kit]).
- After every accepted set the first enabled item is active, so `enter` runs the best match ([Z 10.2]: "몇 글자를 치면 명령이 걸러지고 Enter로 실행한다"; where Zed puts the selection when the list changes is "확인하지 못함", [Z 10.6]). This differs from the combo box, which starts without a highlight **[GD-17]**.
- Keys (`PICKER_KEYMAP`). `down` and `up` move over enabled items and stop at the ends (`menu::SelectNext` and `SelectPrevious` in context `Picker > Editor`, [Z 10.7] 1258, 1257; whether Zed wraps is "확인하지 못함"). `enter` emits `Confirmed` for the active item, nothing when there is none (`menu::Confirm`, 18). `escape` emits `Dismissed` (`menu::Cancel`, 1256). `pagedown` and `pageup` move by the rows shown, as in the kit's combo box and list ([kit]); Zed's context-free bindings of these keys go to the last and first item, and which binding runs inside the query field is "확인하지 못함" ([Z 10.6]) **[GD-17]**. `home` and `end` stay caret keys of the field. A click on an enabled row confirms it.
- `tab` and `shift-tab` are consumed and do nothing: a picker is shown as an overlay and focus stays in its field (in Zed `tab` in the query is `picker::ConfirmCompletion`, 1259, and what that does in the palette is "확인하지 못함") **[GD-17]**. During a composition the picker hands `tab` to the kit's handover path with an action that does nothing, and consumes it: the composition is committed and focus stays, as in the editor **[GD-24]**. No other key of the picker acts during a composition ([kit]).
- A row shows label (with `matches` marked by colour and weight, [kit]), detail, the hint at the right edge (a key in the palette; the place is [ours], [Z 10.3] has none) and the reason of a disabled item.
- `match_label` **[GD-17]**: characters are compared as Unicode scalars after `char::to_lowercase` (first scalar). `Prefix`: the label starts with the query. `WordStart`: the query is a contiguous part of the label that starts after a space or `:`. `Substring`: contiguous elsewhere. `Scattered`: the query's characters appear in order; each is matched at the earliest possible place. `None` otherwise. An empty query matches with no range and rank `Prefix`. Callers that rank a non-empty query order by rank, then by the start of the first range, then by label length in scalars, then by their own order; with an empty query a caller keeps its own order and does not call the matcher.

**Guarantees:** rows built per frame are bounded by the viewport; an item is never run by typing alone; late items are not shown. **Callers must not assume:** the picker ranks; `Confirmed` closes anything (the host does); `tab` leaves the picker; the matcher is the catalog search of stage 2 (that one lives in a pure crate and searches domain data).

### 3.3 `hbs_ui::table` and `hbs_ui::tree` (contract 46)

```rust
pub enum ColumnWidth { Rem(f32), Flex }                                         // PartialEq only
pub struct TableColumn { pub id: SharedString, pub title: SharedString, pub width: ColumnWidth }
pub struct TableColumns { /* private: checked columns */ }
impl TableColumns { pub fn new(columns: Vec<TableColumn>) -> Result<TableColumns, TableError>; pub fn as_slice(&self) -> &[TableColumn]; }   // real
#[derive(Copy)] pub enum TableError { NoColumns, EmptyTitle { index: usize }, DuplicateColumn { index: usize }, Width { index: usize },
    RowOutOfRange { row: usize, count: usize }, NotInThisStage }
pub enum TableEvent { Selected { row: usize }, Activated { row: usize } }
pub struct TableFrame { pub constructed_rows: usize, pub header: Option<Bounds<Pixels>>, pub columns: Vec<Bounds<Pixels>>,
    pub rows: Vec<(usize, Bounds<Pixels>)>, pub selected: Option<usize>, pub viewport: Option<Bounds<Pixels>>, pub empty: bool }
pub struct Table { /* private */ }
impl Table {
    pub fn new(columns: TableColumns, row_count: usize, empty_label: impl Into<SharedString>, appearance: Entity<UiAppearance>, tab_index: isize,
        cell: impl Fn(usize, usize, UiStyle, &mut Window, &mut App) -> AnyElement + 'static, cx: &mut Context<Self>) -> Self;
    pub fn row_count(&self) -> usize; pub fn selected(&self) -> Option<usize>; pub fn frame(&self) -> TableFrame;   // real
    pub fn set_row_count(&mut self, count: usize, cx: &mut Context<Self>) -> Result<(), TableError>;      // S
    pub fn select(&mut self, row: usize, cx: &mut Context<Self>) -> Result<(), TableError>;               // S
}

pub struct TreeRow { pub id: SharedString, pub depth: u16, pub label: SharedString, pub detail: Option<SharedString>,
    pub icon: Option<Icon>, pub expanded: Option<bool> }          // expanded: None = a leaf
#[derive(Copy)] pub enum TreeError { DuplicateId { index: usize }, DepthJump { index: usize }, EmptyLabel { index: usize }, UnknownId, NotInThisStage }
pub enum TreeEvent { Selected { id: SharedString }, ToggleRequested { id: SharedString, expand: bool }, Activated { id: SharedString } }
pub struct TreeRowFrame { pub index: usize, pub bounds: Bounds<Pixels>, pub depth: u16, pub expanded: Option<bool>, pub selected: bool }
pub struct TreeFrame { pub constructed: usize, pub rows: Vec<TreeRowFrame>, pub viewport: Option<Bounds<Pixels>>, pub empty: bool }
pub struct Tree { /* private */ }
impl Tree {
    pub fn new(empty_label: impl Into<SharedString>, appearance: Entity<UiAppearance>, tab_index: isize, cx: &mut Context<Self>) -> Self;
    pub fn selected(&self) -> Option<SharedString>; pub fn frame(&self) -> TreeFrame;                     // real
    pub fn set_rows(&mut self, rows: Vec<TreeRow>, cx: &mut Context<Self>) -> Result<(), TreeError>;      // S
    pub fn select(&mut self, id: &str, cx: &mut Context<Self>) -> Result<(), TreeError>;                  // S
}
```

- Both are fixed-height, virtualized lists with one keyboard selection, built like `VirtualList` ([kit]): the caller's data is not copied, the callback is called for visible rows only, a selection that disappears becomes `None`, an empty set shows the caller's label. The frames record the selected row, and the tree's frame the expanded state, so a test sees them without reading colours; an expandable row shows a chevron whose shape tells the state.
- **Table**: a fixed header row, columns of a rem width or sharing the rest; the columns are a checked value (G-7); cell content comes from the caller's callback; long text is cut with the kit's `TruncatedLabel`. Keys as the list (`up` `down` `home` `end` `pageup` `pagedown`), `enter` emits `Activated`. No sorting, no column resizing, no horizontal scrolling, no cell editing in stage 1. It is the part for the problem list and the profile tables of later stages, not a "표 보기" of tests (excluded, design 13).
- **Tree**: the caller gives the *visible* rows in order with their depth; the part owns neither the hierarchy nor the expansion state. `set_rows` refuses a first row deeper than 0, a row more than one level deeper than the row before, a repeated id and an empty label. The selection survives `set_rows` by id. Keys: the list keys; `right` on a collapsed row emits `ToggleRequested { expand: true }`, on an expanded row moves to the first child; `left` on an expanded row emits `ToggleRequested { expand: false }`, otherwise moves to the parent; `enter` and `space` emit `ToggleRequested` on a row that can expand and `Activated` on a leaf. A click selects; a click on the chevron requests the toggle; a double click emits `Activated`. Indentation is 1 rem per depth.
- The Zed reference has no section for the project panel tree and for pickers other than the palette; `ux.md` 12 dates them before the explorer and before stage 4, and design 12 builds the kit parts first. These rules are the kit's generic ones **[GD-22]**. The part only reports events; what a click or `space` opens (Zed's project panel opens a preview on a single click and on `space`, [Z 9.5]) is decided by the explorer with its own reference section.

### 3.4 `hbs_ui::modal` (contract 46) **[GD-1]**

```rust
pub const MODAL_CHOICES_MAX: usize = 3;
pub struct ModalSpec { /* private: title, message, detail, choices, initial, cancel */ }
impl ModalSpec {
    pub fn new(title: SharedString, message: SharedString, detail: Option<SharedString>, choices: Vec<SharedString>,
        initial: usize, cancel: usize) -> Result<ModalSpec, ModalError>;                                   // real
    pub fn title(&self) -> &str; pub fn message(&self) -> &str; pub fn detail(&self) -> Option<&str>;
    pub fn choices(&self) -> &[SharedString]; pub fn initial(&self) -> usize; pub fn cancel(&self) -> usize;
}
#[derive(Copy)] pub enum ModalError { NoChoices, TooManyChoices, EmptyText, IndexOutOfRange, NotInThisStage }
pub struct ModalChosen { pub index: usize }
pub struct ModalFrame { pub bounds: Option<Bounds<Pixels>>, pub choices: Vec<Bounds<Pixels>>, pub focused: Option<usize> }
pub struct Modal { /* private */ }
impl EventEmitter<ModalChosen> for Modal {}  impl Focusable for Modal {}  impl Render for Modal { /* S */ }
impl Modal {
    pub fn new(spec: ModalSpec, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn spec(&self) -> &ModalSpec; pub fn frame(&self) -> ModalFrame;                                   // real
}
pub fn overlay_layer(style: UiStyle, content: impl IntoElement) -> impl IntoElement;                       // real
```

- A box with a title, a message, an optional detail line and one to three buttons. The content is a checked value (G-7). `initial` is the button focused when it is shown; `cancel` is the one `escape` chooses. `tab`, `shift-tab`, `left`, `right` move between the buttons and never leave the box; `enter` and `space` choose the focused one. A click outside chooses nothing. These rules are [ours] ([Z 9.4] says only that a confirmation exists) **[GD-3]**.
- `overlay_layer` is the full-size, occluding layer a host puts over its content; it places its child at the top centre. The host shows and hides it and restores focus. Tokens: `elevated_surface.background`, `border` ([ux 9]). The layer does not take the host's root key bindings away; this is what keeps a root-level key reachable under a modal ([ux 2.2]).
- Stage 1 has text content only. Custom content (the arming dialog of stage 4) is a later addition.

### 3.5 `hbs_ui::tabs` widened (contract 46)

```rust
pub struct TabItem { pub label: SharedString, pub tooltip: Option<SharedString>, pub dirty: bool, pub closable: bool }
impl TabItem { pub fn new(label: impl Into<SharedString>) -> TabItem; }       // real: not dirty, not closable, no tooltip
#[derive(Copy)] pub enum TabSelectCause { Pointer, Keyboard, Paging, Program }
pub struct TabSelected { pub index: usize, pub cause: TabSelectCause }        // widened: `cause` is new
pub struct TabCloseRequested { pub index: usize }
pub struct TabFrame { pub index: usize, pub bounds: Bounds<Pixels>, pub selected: bool,
    pub dirty_mark: Option<Bounds<Pixels>>, pub close_mark: Option<Bounds<Pixels>> }     // Some = painted in this frame
pub struct TabStripFrame { pub tabs: Vec<TabFrame>, pub dirty_before: bool, pub dirty_after: bool }
#[derive(Copy)] pub enum TabItemError { EmptyLabel { index: usize }, NotInThisStage }
pub const TAB_DIRTY_TOOLTIP: &str = "저장 안 됨";                              // [GD-29]
pub const TAB_CLOSE_TOOLTIP: &str = "닫기";
impl EventEmitter<TabCloseRequested> for TabBar {}
impl TabBar {
    pub fn items(&self) -> &[TabItem];                                                                       // real
    pub fn frame(&self) -> TabStripFrame;                                                                    // real
    pub fn set_selected(&mut self, index: usize, cx: &mut Context<Self>) -> Result<(), TabIndexError>;       // real
    pub fn set_items(&mut self, items: Vec<TabItem>, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabItemError>;   // S
}
```

- `TabBar::new` and `set_tabs` keep their signatures; their labels are items that are neither dirty nor closable and are drawn as today. Selection, paging, keys and focus are as today ([kit]).
- **Cause of a selection.** A host must be able to tell why the selection changed, because only a pointer click should move focus into the content. `Pointer`: a click on a tab. `Keyboard`: `left`, `right`, `home`, `end` in the strip. `Paging`: a paging control, by click or by key. `Program`: `select`, which keeps its behaviour (it focuses the strip). `set_selected` changes the selection without taking focus and without an event; a host uses it to keep the strip in step with what it activated itself.
- **Marks of an item given by `set_items` [GD-19].** Two places are always reserved, so a tab does not change width:
  - the dirty mark at the left of the label: shown whenever the item is dirty, also while it is selected and while the pointer is over it;
  - the close mark at the right of the label ([Z 9.2] `tabs.close_position` `right`): shown while the pointer is over a closable tab ([Z 9.2] `tabs.show_close_button` `hover`). A click on it emits `TabCloseRequested` and does not select.
- The dirty mark is a filled circle drawn by the kit in the `icon` token, not a new icon file, so `Icon::ALL` keeps its length. The frame records both marks, so a test does not depend on colour.
- **One tooltip per tab.** Its first line is `TabItem::tooltip` when given, else the whole label; a dirty item adds the line `저장 안 됨`. While the pointer is over the close mark the tooltip is `닫기`. The label of such a tab shows no tooltip of its own.
- **Dirty tabs on another page.** When a dirty item lies before or after the visible page, the paging control of that side shows the dirty mark and its tooltip gains the same line (`dirty_before`, `dirty_after`). This is worked out when the items or the page change, not by walking all items in a frame.
- No key closes a tab inside the kit. Giving one is the host's duty, as with the kit's scrollbar (the shell binds `ctrl-w` and `ctrl-f4`; the gallery entry binds its own).
- Kept from the kit and now also true for documents: a paging control selects the first tab of the page it shows ([kit]). Whether looking at another page should activate another document is part of **[GD-19]** and goes on the owner's checklist.

### 3.6 `hbs_shell` (contract 46, widens 4)

The crate keeps its flat layout: every source file sits directly in `src\`, the fixtures in `src\fixtures\`.

```rust
// keymap
pub enum ShellAction { NextRegion, PreviousRegion, OpenMenu, TogglePalette, SaveTab, CloseTab, NextTab, PreviousTab }
pub const KEYMAP: [(&str, ShellAction); 10] = [ ("ctrl-alt-right", NextRegion), ("ctrl-alt-left", PreviousRegion), ("ctrl-alt-m", OpenMenu),
    ("ctrl-shift-p", TogglePalette), ("f1", TogglePalette), ("ctrl-s", SaveTab), ("ctrl-w", CloseTab), ("ctrl-f4", CloseTab),
    ("ctrl-pagedown", NextTab), ("ctrl-pageup", PreviousTab) ];      // RESERVED_KEYS unchanged

// commands
pub struct CommandContext { pub active_tab: Option<TabId> }          // what the shell knows when a command is listed or run
pub enum Availability { Available, Unavailable(SharedString) }       // shown as 쓸 수 없음(이유)
pub struct Command { /* private: id, title, run, availability */ }
impl Command {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>,
        run: impl Fn(&CommandContext, &mut Window, &mut App) + 'static) -> Command;                           // real
    pub fn available_when(self, check: impl Fn(&CommandContext, &App) -> Availability + 'static) -> Command;   // real
}
impl Registry { pub fn add_command(&mut self, command: Command) -> Result<(), RegistrationError>; }   // real: EmptyName, DuplicateId
pub const COMMAND_TAB_SAVE: &str = "shell.tab.save";   pub const COMMAND_TAB_CLOSE: &str = "shell.tab.close";
pub const COMMAND_TAB_NEXT: &str = "shell.tab.next";   pub const COMMAND_TAB_PREVIOUS: &str = "shell.tab.previous";

// document tabs
#[derive(Hash)] pub struct TabId(SharedString);
impl TabId { pub fn new(text: impl Into<SharedString>) -> Option<TabId>; pub fn as_str(&self) -> &str; }      // real; None for blank text
pub struct DocumentTab { /* private: id, title, tooltip, dirty, view, focus */ }
impl DocumentTab {
    pub fn new<V: Render + Focusable>(id: TabId, title: impl Into<SharedString>, view: Entity<V>, cx: &App) -> DocumentTab;   // real
    pub fn tooltip(self, text: impl Into<SharedString>) -> DocumentTab; pub fn dirty(self, dirty: bool) -> DocumentTab;       // real
}
pub struct TabInfo { pub id: TabId, pub title: SharedString, pub dirty: bool }
pub enum TabError { UnknownTab(TabId), DuplicateId(TabId), EmptyTitle, OverlayOpen, NotInThisStage }           // + Display
pub enum TabEvent { Opened { id: TabId }, Activated { id: TabId }, SaveRequested { id: TabId, then_close: bool }, Closed { id: TabId } }
pub enum ShellOverlay { Palette, UnsavedConfirm { tab: TabId } }
pub enum ShellError { OverlayOpen, UnknownCommand(SharedString), Unavailable { id: SharedString, reason: SharedString }, NotInThisStage }
impl EventEmitter<TabEvent> for Shell {}
impl Shell {
    pub fn tabs(&self) -> Arc<[TabInfo]>; pub fn active_tab(&self) -> Option<TabId>; pub fn overlay(&self) -> Option<ShellOverlay>;   // real
    pub fn palette(&self) -> Option<Entity<Picker>>; pub fn confirmation(&self) -> Option<Entity<Modal>>;                           // real
    pub fn open_tab(&mut self, tab: DocumentTab, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;              // S
    pub fn activate_tab(&mut self, id: &TabId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;                // S
    pub fn set_tab_title(&mut self, id: &TabId, title: SharedString, tooltip: Option<SharedString>, cx: &mut Context<Self>) -> Result<(), TabError>;   // S
    pub fn set_tab_dirty(&mut self, id: &TabId, dirty: bool, cx: &mut Context<Self>) -> Result<(), TabError>;                       // S
    pub fn request_close_tab(&mut self, id: &TabId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;           // S
    pub fn discard_tab(&mut self, id: &TabId, window: &mut Window, cx: &mut Context<Self>) -> Result<(), TabError>;                 // S
    pub fn toggle_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;                        // S
    pub fn run_command(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> Result<(), ShellError>;                 // S
}
// ShellFrame gains: pub tabs: Arc<[TabInfo]>, pub active_tab: Option<TabId>, pub overlay: Option<Rect>
```

**Document tabs.**

- The center strip: registered center panels in registration order, then document tabs in opening order **[GD-18]** (where Zed puts a new tab is "확인하지 못함", [Z 9.6]). `open_tab` appends, activates and focuses the tab's view, and emits `Opened` then `Activated`. An id that is already open is `DuplicateId`; the caller activates the existing tab itself. There is no tab limit ([Z 9.2] `max_tabs` null); a long strip pages as today.
- The list of tabs is prepared when it changes (open, close, title, dirty) and handed out as one shared slice; the frame record of a render clones the handle, so `render` allocates nothing in proportion to the open tabs (PF-1).
- **Layout state.** `LayoutState` stays at version 1 and holds no document tab: `regions[Center].active_panel` keeps the id of the registered center panel that was active last, also while a document tab is active. So a start with a saved state shows that panel, as today, and never `패널 없음` because of a tab id it cannot find. Saving and restoring the open tabs ([ux 1] lists them as saved UI state) comes with the layout-saving contract of stage 2 **[GD-18]**.
- **Closing.** `request_close_tab`: section 2.5. `discard_tab` closes without asking, also a dirty tab. After the active tab closes, the tab or panel that was active before it becomes active ([Z 9.2] `tabs.activate_on_close` `history`); with none left the center shows `패널 없음`.
- **Focus when the active entry changes.**

  | How | Focus afterwards |
  |---|---|
  | a click on a tab of the strip (`TabSelectCause::Pointer`) | the view of a document tab; for a registered panel as today (the strip) |
  | arrow keys, `home`, `end` in the strip (`Keyboard`) | stays on the strip, so the next key goes on |
  | a paging control (`Paging`) | stays on the paging control |
  | `open_tab`, `activate_tab`, `ctrl-pagedown`, `ctrl-pageup`, the entry that becomes active after a close | the view of a document tab; for a registered panel the center region, because a panel gives the shell no focus handle |

  Focus is never left on a view that is no longer drawn ([kit] `restore_hidden_focus`).
- **Tab keys.** They act on the center strip whatever region has focus (in Zed `workspace::Save` is bound in context `Workspace` and closing the active item in `Pane` and `Workspace`, [Z 9.9] 656, 508, 730; next and previous are bound in `Pane`, 504 and 503, and hbstudio has one pane) **[GD-5]**. `SaveTab` (`ctrl-s`, `shell.tab.save`) emits `SaveRequested { id: active, then_close: false }` when a document tab is active and does nothing otherwise; the shell does not look at the dirty flag for it. `CloseTab` (`ctrl-w`, `ctrl-f4`, `shell.tab.close`) is `request_close_tab(active)` when a document tab is active and does nothing otherwise. `NextTab` and `PreviousTab` activate the entry after or before the active one and stop at the ends, as the strip's arrow keys do ([kit]; whether Zed wraps is not in the reference).
- **While an overlay (palette or confirmation) is shown:** the tab keys, the region keys and the menu key do nothing. `request_close_tab` for a dirty tab returns `TabError::OverlayOpen`, so there is one confirmation at a time; for a clean tab it closes it, because that needs no question. `open_tab`, `activate_tab`, `discard_tab`, `set_tab_title` and `set_tab_dirty` still work, because a save or an open can finish at any moment, but they do not take focus out of the overlay; when the overlay closes, focus goes to the active entry. Closing the tab a confirmation asks about also closes the confirmation.
- The shell shows no "saving" state on a tab in stage 1; `DocumentSnapshot::saving` is there for a status item or a view of stage 2.

**The confirmation** **[GD-3]** (strings fixed, G-3): title `저장 안 된 변경` (**[GD-29]**); message `'{title}'의 변경 내용을 저장할까요?`; detail `저장하지 않으면 변경 내용이 사라집니다.`; choices `저장`, `저장 안 함`, `취소`; `initial` and `cancel` are both `취소`. A close request for a tab that is not the active one does not activate it; the message names the tab.

**The command palette.**

- `toggle_palette` (`ctrl-shift-p` and `f1`: `command_palette::Toggle` in context `Workspace`, [Z 10.7] 697, 696; [ux 7.1]) shows a `Picker` in the overlay layer with the placeholder `명령 실행` and the empty label `일치하는 명령 없음`, and focuses its field. `escape` closes it (`menu::Cancel`, [Z 10.7] 1256); the two opening keys and a click outside close it too ([ours]; [Z 10.4]: "확인하지 못함") **[GD-17]**. Closing returns focus to where it was. With the confirmation shown `toggle_palette` returns `ShellError::OverlayOpen`.
- **The list.** With an empty query: the registered commands in registration order, then the four shell commands. With a query: the commands whose title matches, ordered as 3.2 says (rank, start of the first range, title length, the order above), with their match ranges. Titles follow the form `이름공간: 동작` ([Z 10.3]), in Korean (O7). The shell commands: `탭: 저장` (hint `Ctrl+S`), `탭: 닫기` (`Ctrl+W`), `탭: 다음 탭` (`Ctrl+PageDown`), `탭: 이전 탭` (`Ctrl+PageUp`); the first two are unavailable with the reason `열린 문서 탭 없음` when no document tab is active, the last two with `옮겨 갈 탭 없음` when the strip has fewer than two entries.
- **Availability.** A check gets a `CommandContext` and the application state (G-6, synchronous: it runs inside the shell's update and must not read or update the shell; the context carries what it may need from the shell). The shell asks every check when the palette opens and asks the chosen command's check again right before running it. A command whose check says `Unavailable(reason)` is listed disabled with `쓸 수 없음(reason)` and cannot be run (FB-3, [ux 3]). A command for something that does not exist yet is never registered ([ux 2.1]: "목록에는 실제로 동작하는 것만 넣는다"; [kit] menu rule) **[GD-17]**.
- **Running.** `enter` on an enabled item: the palette closes, focus returns, and `run` is called after the shell's update has ended (G-6, deferred), with the `CommandContext` of that moment. So a command may call any method of the shell, for example open a tab. `run_command(id)` does the same without the palette; an unknown id and an unavailable command are errors, returned at once. If the check before running says `Unavailable`, nothing runs and the palette stays open with its list built anew.
- No history ranking, no aliases, no key-binding buttons in stage 1 ([Z 10.2], [Z 10.3]).

**Menu callbacks.** The callbacks of `Registry::add_menu` (contract 4) are called inside the shell's update today, which is the same hazard for a menu entry that calls the shell. Contract 46 defers them in the same way as commands; the surface does not change **[GD-30]**.

**Guarantees:** the shell knows no document type (interfaces 4.4); a dirty tab never disappears without one of: the answer `저장 안 함`, or `discard_tab` called by the registrant; every close ends in exactly one `Closed`; the keymap is the one constant table; region, panel and layout behaviour of contract 4 is unchanged; a command callback never runs while the shell is being updated. **Callers must not assume:** the shell saves; `SaveRequested` means saved; a tab closes by itself after `then_close` (the registrant asks again, 2.5); a `TabId` is a path; open tabs are restored; a tab has one view for good (2.4); closing the window asks about dirty tabs (stage 2, **[GD-20]**); a command key can be registered from outside (keys are added by contract change only); an availability check may look at the shell.

### 3.7 `hbs_workspace` (contract 45, new crate)

The skeleton is flat: every source file sits directly in `src\`, the fixtures in `src\fixtures\`.

```rust
#[derive(Copy, Hash)] pub struct DocumentId(u64);            // no public constructor; never reused in one Documents
#[derive(Copy, Hash)] pub struct OpenRequest(u64);
pub const DOCUMENT_MAX_BYTES: u64 = 2 * 1024 * 1024;         // [GD-15]

pub struct IoFailure { pub kind: std::io::ErrorKind, pub os_code: Option<i32>, pub message: String }
#[non_exhaustive] pub enum OpenError { NotAbsolute, Io(IoFailure), InvalidUtf8 { valid_up_to: usize, error_len: Option<usize> },
    TooLarge { bytes: u64, limit: u64 }, NotInThisStage }
#[non_exhaustive] pub enum EditFailure { UnknownDocument, StaleBase { base: Revision, current: Revision }, Text(hbs_text::EditError),
    NothingToUndo, NothingToRedo, NotInThisStage }
#[derive(Copy)] pub enum SaveStep { Compare, WriteTemporary, Replace }
#[non_exhaustive] pub enum SaveError { UnknownDocument, InProgress, ChangedOnDisk, Io { step: SaveStep, failure: IoFailure }, NotInThisStage }
#[non_exhaustive] pub enum CloseError { UnknownDocument, Saving, NotInThisStage }

#[derive(Copy)] pub enum EditMerge { NewStep, WithPrevious }                           // [GD-11]
#[derive(Copy)] pub enum ChangeCause { Edit, Undo, Redo }
#[derive(Copy)] pub struct ChangeSpan { pub old: ByteRange, pub new: ByteRange }
#[derive(Copy)] pub struct DocumentChange { pub before: Revision, pub after: Revision, pub cause: ChangeCause, pub span: ChangeSpan }

pub struct DocumentSnapshot {
    pub id: DocumentId,
    pub path: Arc<Path>,                       // as given at the first open
    pub text: Arc<TextDocument>,
    pub revision: Revision,
    pub dirty: bool,                           // [GD-13]
    pub can_undo: bool, pub can_redo: bool,
    pub last_change: Option<DocumentChange>,   // the change that produced this revision
    pub saving: Option<Revision>,              // a write of that revision is running
    pub save_error: Option<SaveError>,         // of the last finished save; cleared when a save starts
}
pub enum DocumentEvent {
    Opened { request: OpenRequest, id: DocumentId },
    OpenFailed { request: OpenRequest, path: Arc<Path>, error: OpenError },
    Changed { id: DocumentId, snapshot: Arc<DocumentSnapshot> },     // the snapshot this change produced; snapshot.last_change says what changed
    Saved { id: DocumentId, revision: Revision },
    SaveFailed { id: DocumentId, revision: Revision, error: SaveError },
    Closed { id: DocumentId },
}
pub struct Documents { /* private */ }
impl EventEmitter<DocumentEvent> for Documents {}
impl Documents {
    pub fn new(cx: &mut Context<Self>) -> Self;
    pub fn ids(&self) -> Vec<DocumentId>;                                         // real; opening order
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentSnapshot>>;      // real
    pub fn open(&mut self, path: &Path, cx: &mut Context<Self>) -> Result<OpenRequest, OpenError>;                                    // S
    pub fn edit(&mut self, id: DocumentId, base: Revision, patches: &[Patch], merge: EditMerge, cx: &mut Context<Self>) -> Result<Arc<DocumentSnapshot>, EditFailure>;   // S
    pub fn undo(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<Arc<DocumentSnapshot>, EditFailure>;                     // S
    pub fn redo(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<Arc<DocumentSnapshot>, EditFailure>;                     // S
    pub fn save(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<Revision, SaveError>;                                    // S
    pub fn close(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<(), CloseError>;                                        // S
}
```

**Behaviour the document states.**

- **Open.** A relative path is `NotAbsolute` at once. Otherwise the call returns a request number; the file is read and parsed on the background executor, and exactly one of `Opened` and `OpenFailed` follows on the foreground. Nothing is observable before the executor has run. The bytes become a `TextDocument` unchanged (I1). The only content error is non-UTF-8 (ER-6); a file that cannot be read is `Io` with the cause (WU-10); a file above `DOCUMENT_MAX_BYTES` is `TooLarge` **[GD-15]**. A syntax problem is never an open error: the document part does not parse the language.
- **One document per file.** Two paths that the file system resolves to the same path resolve to one `DocumentId`; the second request answers `Opened` with the existing id and reads nothing again. The comparison uses `std::fs::canonicalize`, called during the background read. This covers another letter case and another spelling (`.` and `..` segments), and both are tested. Two hard links to one file have two canonical paths and are two documents in stage 1; telling them apart needs the file identity from Win32, which comes with the `windows` crate when contract 27 needs it. Links are not tested in stage 1 (creating one needs a privilege a test run may not have).
- **Edit.** `edit` applies the patches as `TextBuffer::apply` does: all patches of one call are one history step. `base` must be the current revision, else `StaleBase`. A call that changes no byte returns the unchanged snapshot and emits nothing (contract 13, guarantee 4). `WithPrevious` joins the change to the newest history step when that step was an edit of this document and no undo, redo or save start came after it; otherwise it is a new step **[GD-11]**. Every kind of edit (raw, form, accepted proposal) uses this one function, so the history is one ([ux 4]).
- **Undo, redo.** One history step; `NothingToUndo` and `NothingToRedo` when there is none.
- **Change report.** Every change of the text emits `Changed` once, carrying the snapshot it produced; the change is in `snapshot.last_change`. `span` names one replacement that turns the old text into the new one: the text before `old.start` and after `old.end` is unchanged. For an edit it runs from the start of the first patch to the end of the last one. For undo and redo it is the smallest such replacement, found by comparing the two texts from both ends and stopping at scalar boundaries.
- **Dirty** **[GD-13]**: true exactly when the current bytes differ from the bytes this service last read from or wrote to the file. Undoing back to the saved text makes the document clean again.
- **Save.** Returns the revision being written; exactly one of `Saved` and `SaveFailed` follows. Steps on the background executor: (1) if the file exists and its bytes are not the ones this service last read or wrote: `ChangedOnDisk`, nothing is written **[GD-14]**; (2) the bytes are written to a new file in the same folder, created exclusively, and flushed; (3) that file replaces the target. On a failure the temporary file, if one was made, is removed, the target keeps its bytes, the document stays dirty and `save_error` holds the cause with its step (ER-7). The written bytes are exactly `text.as_bytes()` of the saved revision: no final newline is added, no trailing white space removed, no line ending or byte order mark changed ([ux 4]; this differs from the Zed defaults of [Z 8.11]). A second `save` while one runs is `InProgress`. A save that finishes after further edits records what was written; the document is then still dirty. So after `Saved` a caller that wants to close reads `snapshot(id).dirty` first (2.5).
- **Close.** Removes the document and emits `Closed`. It does not ask and does not save. `Saving` while a write runs; the caller closes when the write has ended.
- **No hidden saving** (I9): the service writes only in `save`. It does not watch files and does not reload.
- **Snapshots** are immutable; `snapshot(id)` returns the same `Arc` until the document changes (RS-1). State changes on the foreground only.
- **Event order per document:** `Opened` first, `Closed` last, `Changed` in revision order.
- **Cost on the foreground.** In stage 1 one edit costs time in proportion to the size of the document, not of the change: contract 13 builds a new snapshot (text and line table) for every change. The service adds, per change, one comparison for the dirty flag (first whether the snapshot is the saved one, then the lengths, and the bytes only when the lengths are equal) and, for undo and redo, the comparison from both ends for the span. `DOCUMENT_MAX_BYTES` bounds all of this; the document says so, and the stage-2 measurement example checks R2 with a document at the limit **[GD-15]**.

**Callers must not assume:** `revision` is a content hash, or equal revisions across documents mean anything; `dirty == false` means the file on disk still has these bytes (another program may have changed it); `Saved` means checked (ER-8: "저장됨은 검사가 아니고") or that the document is clean now; a snapshot is current after a later event; `path` is canonical; two hard links are one document; file attributes and access rights survive a save (they are those of a new file in stage 1, **[GD-14]**); the service knows a file type, a project folder or a selection; an edit is cheap for a large document.

**Not in the document part (contract 27):** derived script, plan and checks; registry supply; selection and "위치로 이동"; workspace state (DUT profile, bench, target); settings; project folder scanning; new unnamed documents and "save as"; reload. The crate does not depend on `hbs_ui` or `hbs_shell`.

**Dependency on contract 13.** `EditMerge::WithPrevious` needs a way to join a change to the newest history step of `TextBuffer`. The skeleton of contract 13 on branch `pkg/S1-C` has `apply`, `undo` and `redo` only **[GD-11]**. Without the addition the service ignores the flag and every request is one of at most `HISTORY_LIMIT` (200) steps, so 200 typed characters use up the history.

### 3.8 Zed model and differences, per part

`ux.md` 0 says that a difference from Zed that is not written down is a defect. The plan proposes two things for the lead (section 7.2): one sentence each in `ux.md` 4 and 2.1, "Zed의 기능 가운데 최소 기능 표가 이름 붙이지 않은 것은 만들지 않는다", which covers what lies outside the minimum; and the list below, which is everything inside the stage-1 parts where hbstudio does not do what the Zed default does.

| Part | Follows its Zed model in | Differs or is left out (to be written in `ux.md` by the lead unless a source is given) |
|---|---|---|
| editor widget, keys ([Z 8.12]) | all 56 rows of `EDITOR_KEYMAP` but one, and 11 of the 12 rows of `FIND_BAR_KEYMAP` | bound in Zed, not taken: sub-word motions and deletions (`ctrl-alt-left`, `ctrl-alt-right` are the shell's region keys, [ux 7.1]); `ctrl-up`, `ctrl-down` (what they do beside `up` and `down` is "확인하지 못함"); `ctrl-l` (select line), the syntax-node and enclosing-bracket keys, `ctrl-u` (undo selection); all multi-cursor keys ([ux 4]); the second comment key `ctrl-k ctrl-c` and every other chord (the table holds single keys); block comments; `ctrl-shift-k` (delete line), `ctrl-shift-j` (join lines), `ctrl-enter` and `ctrl-shift-enter` (new line below, above); `ctrl-;`, `alt-pageup`, `alt-pagedown`, the soft-wrap and format keys. In the find bar: `alt-w`, `alt-r`, `ctrl-l` and `alt-l`, `alt-enter`, `up` and `down` (search history), `ctrl-alt-f`. [ours]: `escape` with focus in the text closes the bar; `shift-tab` in a find field |
| editor widget, behaviour ([Z 8.2] to [Z 8.11]) | word motion to the previous word start and the next word end; double click selects a word; no scroll on a click near the edge; spaces for indentation; comment by line prefix on the current line or the selection; line move and duplicate; clipboard; search bar with options off, wrap, seeding from the cursor; undo and redo; line numbers with four digits, current line highlighted in gutter and text; no soft wrap; vertical scroll margin 3; scrolling one page beyond the last line; horizontal margin 5; tab size 4; existing line endings are kept | `.hbt` and TOML only; no multi-cursor, language extension, LSP, vim mode ([ux 4], [Z 5]). Not done although Zed does it by default: the caret does not blink ([ux 1]); other occurrences of the selected text are not highlighted (`selection_highlight`); white space is not drawn inside a selection (`show_whitespaces` `selection`; control characters are shown instead, [GD-25]); no indent guides (the One theme has no token for them, [ux 9]); the pointer is not hidden while typing; a selection cannot be dragged, no triple click; no closing of brackets, no surround, no comment continuation; indentation after `enter` is copied from the row, not derived from syntax (`auto_indent` `syntax_aware`, [GD-8]); a paste is not re-indented; nothing is cleaned on save (`ensure_final_newline_on_save`, `remove_trailing_whitespace_on_save`; [ux 4] gives the reason); no regular-expression, whole-word or in-selection search and no search history (ledger; [GD-16]); matches are not marked in the scrollbar; the scrollbars are always shown when the content overflows ([kit], Zed `auto`); no fold, bookmark, run or git marks in the gutter (breakpoints: stage 5); no minimap, sticky scroll, relative numbers; no cursor-position button (a status item is the registrant's). [ours] because Zed's documents are silent: the IME rules ([Z 8.11]), the rules of [GD-9], the layout of the find bar |
| document tabs ([Z 9]) | a tab per open item; close mark at the right on hover; the previous tab after a close; no tab limit; `ctrl-s` saves, `ctrl-w` and `ctrl-f4` close, `ctrl-pagedown` and `ctrl-pageup` switch; no autosave; a confirmation exists; tab colours ([Z 9.8]) | no split and no pane keys ([ux 1], [ux 2.1]). To be written: the confirmation is drawn by the application, not the system ([Z 9.4]; reason [ux 2.2]); unsaved text is not kept across a restart and closing the window will ask (**[GD-20]**; Zed `restore_unsaved_buffers` true); no preview tabs ([Z 9.5]); no tab switcher (`ctrl-tab`), no activation by number (`alt-1` to `alt-9`, `alt-0`), no back and forward ([Z 9.3]); no reordering, pinning or reopening a closed tab ([Z 9.6]); no "close others, left, right, clean, all" ([Z 9.2]); no tab menu, no history, new, split or zoom buttons in the tab bar; a file removed on disk is not marked (no file watching, ledger); an empty centre shows `패널 없음` until the welcome page of stage 4; the next and previous keys act window-wide and stop at the ends. Not in stage 1 but not a difference: opening files and new documents (stage 2 assembly), restoring tabs (stage 2). [ours]: the dirty mark ([Z 9.4]: "확인하지 못함"), the place of a new tab, the paging of a long strip ([kit]; [Z 9.8]: "확인하지 못함") |
| command palette ([Z 10]) | `ctrl-shift-p` and `f1` toggle; type to filter, `enter` runs, `escape` closes; `up` and `down`; `이름공간: 동작` titles; a key shown in the row | only commands that work ([ux 2.1]). To be written: no history ranking, aliases or key-binding buttons ([Z 10.2], [Z 10.3]; no keymap editor, [ux 7.1]); no "reopen last picker" (`ctrl-k ctrl-p`); `ctrl-n`, `ctrl-p`, `ctrl-c`, `ctrl-enter`, `alt-enter`, `shift-backspace` do nothing in the list (`ctrl-p` is the file finder of stage 2, [ux 7.1]). [ours]: the matching rule ([Z 10.2] says only "Fuzzy"), the order for an empty query, the first item being active, `tab`, `pageup` and `pagedown`, closing by the opening key and by a click outside (all "확인하지 못함" in [Z 10.4] and [Z 10.6]) |
| picker, table, tree | the palette's use of the picker ([Z 10.6]); no reference section for trees and other pickers yet | kit rules of 3.2 and 3.3 **[GD-22]** |
| modal | none; [Z 9.4] only says a confirmation exists | [ours] |
| document service | [Z 8.11], [Z 9.4]: autosave off, existing line endings kept | no save-time changes of the text; no file watching (the ledger rejects it: "파일 감시는 설계에 없는 기능이다"); a size limit for opening ([GD-15]) |

## 4. Fixtures and test means

### 4.1 Hand-made fixtures (contract units write them; wave packages cannot edit them)

All are Rust values in `src\fixtures\` behind `fixtures` (G-2). No fixture file with special bytes is added to the repository: documents with a byte order mark, CRLF or bytes that are not UTF-8 are byte literals in the fixture code (decisions.md section 3; `AGENTS.md` 7), and tests write them into scratch folders.

| Crate, module | Fixture | Content |
|---|---|---|
| `hbs_ui::fixtures::text` | `PlainText` | an `EditorSource` built from a list of `(content, ending)` pairs and a byte-order-mark flag; `bytes()` gives the whole text. Expected texts are written this way, by hand |
| | `split_lines(bytes) -> PlainText` | the fixture's own small line splitter (LF and CRLF are endings, a lone CR is content, a byte order mark is kept apart). It is fixture logic, named here because the recording host needs it to build the next source; it calls no widget code and has its own table test in the `fixture` test module |
| | `RecordingHost` | an `EditorHost` over a `PlainText`: records every `EditRequest` and `HistoryStep`, applies a request by plain byte replacement and `split_lines`, keeps earlier texts for undo, honours `continues`; `requests()`, `bytes()`; `refuse_next()` to answer `None` once |
| `hbs_ui::fixtures::cases` | `editor_cases() -> Vec<EditorCase>` | `EditorCase { name, lines, bom, options, selection, steps, requests, bytes, selection_after, rejected }`. `steps` are `Key(&str)`, `Commit(&str)`, `Mark { text, caret }`, `Unmark`, `Blur`, `Deactivate`, `Clipboard(&str)`, `Perform(EditorAction)`, `Click { offset, shift }`, `DoubleClick { offset }`, `Drag { from, to }`, `RefuseNext`, `SetSource { lines, change }`; the harness draws one frame after each step and finds the point of an offset with `caret_bounds`. `requests`, `bytes`, `selection_after` and `rejected` (the `Rejected` errors in order) are written by hand from the rules of 3.1. Groups: caret and selection motions (Hangul, an astral character, CRLF, byte order mark, end row, a tab, a lone CR); typing; line break (LF, CRLF, mixed, text without ending, indentation kept); deletion (joining rows, CRLF as one, astral); word motion and deletion (`foo bar`, punctuation, two spaces, a row boundary); `Tab`, `Backtab`, `Indent`, `Outdent` (several rows, a selection ending at a row start, blank rows, a leading tab); comment toggle (comment, uncomment, mixed, blank, indented, no prefix, empty selection); line move and duplicate (edges, last line without ending, several rows); clipboard (cut, copy, the second keys, multi-line paste with CRLF into an LF text and the reverse, empty selection, a selection with U+0000); undo and redo caret, and an empty history; `continues` runs; the IME group and the pointer group of 1.3; source changes (`Replaced` before, after and across the selection, a pair that does not fit, `Reset`); find and replace intents (matches dropped when the source changes, replace refused without matches, a stale `edit`) |
| | `utf16_reject_cases()` | text, UTF-16 range, expected `InputError`: reversed, outside, inside a surrogate pair; for the table test that runs them against `TextInput` and `DocumentEditor` |
| `hbs_ui::fixtures::keys` | `expected_editor_keymap()`, `expected_find_bar_keymap()`, `expected_editor_strings()` | the hand-written copies for G-3. A key row is `(key, action, evidence)`; evidence is `Zed { action, context }` (a row of [Z 8.12]) or `Ours` |
| `hbs_ui::fixtures::picker` | `expected_picker_keymap()`, `match_cases()`, `order_cases()` | the picker's key rows with their evidence ([Z 10.7] or `Ours`); query, label, expected ranges and rank; query, labels, expected order (Latin, Hangul, mixed case, a query with a space, no match, an empty query) |
| `hbs_ui::fixtures::rows` | `tree_rows_valid()`, `tree_rows_invalid()`, `table_columns_valid()`, `table_columns_invalid()`, `modal_specs_invalid()`, `tab_items()`, `expected_kit_strings()` | value sets with the expected error for each invalid one; tab items with dirty and closable ones spread over more than one page; the fixed strings of the tab strip and the picker |
| `hbs_shell::fixtures` | `expected_keymap()`, `expected_unsaved_confirm(title)`, `palette_cases()`, `expected_strings()` | the ten key rows with their evidence (rows of [Z 9.9] and [Z 10.7]; the three keys of contract 4 are `Ours`); the confirmation as plain parts (title, message, detail, three choices, initial and cancel index) to compare with `Shell::confirmation()`; registered titles, a query, the expected order of ids including the four shell commands, with and without an active tab, with an empty query; the fixed strings of the palette and the shell commands |
| `hbs_workspace::fixtures` | byte documents | `DOC_LF`, `DOC_CRLF_BOM`, `DOC_MIXED_NO_FINAL_NEWLINE`, `DOC_ODDITIES` (a leading tab, a full-width space, curly quotes, merge-conflict marks, a broken line, comments, a Hangul title: the list of TS-3), `NOT_UTF8`; each with a self-test of its byte property (TS-8) |
| | `edit_cases() -> Vec<EditCase>` | `EditCase { name, initial, patches: (start, end, text), edited, edit_span, undo_span }` with bytes and spans written by hand |
| | `snapshot_lf(text) -> Arc<DocumentSnapshot>` | a clean snapshot built with `hbs_text::fixtures::document_lf`, for view tests of stage 2 that need no file |
| | `FILE_NAMES` | relative names with Hangul and spaces (`한글 폴더`, `벤치 시험 1.hbt`) for WU-4 |

Expected frames are not stored as data. A frame expectation is computed in the test from `UiMetrics`, the constants of section 3 (row height, gutter digits, margins, tab columns) and the advance the test platform gives a glyph, as the existing kit tests do.

### 4.2 Windowless test means that exist in `crates\hbs_ui` and `crates\hbs_shell`

They are private to the in-source test modules; the names are the ones a wave author will look for.

| Need | Existing means |
|---|---|
| application and window | `TestAppContext::single()`, `#[gpui::test]`, `cx.open_window(size, build)`, `VisualTestContext::from_window`, `window.activate_window()` |
| one frame | per-module `Fixture::draw()`: `window.draw(cx).clear(cx)` and `run_until_parked()`; `window.simulate_next_frame(cx)` |
| keys | `Fixture::key()` and `raw_key()` (`window.dispatch_event(PlatformInput::KeyDown(..))`, returns whether the key propagated), `cx.simulate_keystrokes` |
| IME | calling the `EntityInputHandler` methods on the entity: `Fixture::mark()` (`replace_and_mark_text_in_range`), `replace()` (`replace_text_in_range`), `unmark_text`, `set_selected_text_range`; `Fixture::state()` reads value, composition and UTF-16 selection |
| pointer | `simulate_click`, `simulate_mouse_down`, `simulate_mouse_move`, `simulate_mouse_up`, `Fixture::wheel()` (`ScrollEvent`) |
| clipboard | `cx.write_to_clipboard(ClipboardItem::new_string(..))`, `cx.read_from_clipboard()` on the test platform |
| what was painted | the `frame()` records (`InputFrame`, `TextAreaFrame`, `ListFrame`, `ComboBoxFrame`, `ScrollbarFrame`, `SplitFrame`, `ShellFrame`), `window.painted_quads()`, `cx.debug_bounds(selector)` with `.debug_selector(..)`, the helper `within(inner, outer)` |
| size, fonts, theme, activation | `cx.simulate_resize`, `UiAppearance::set_fonts`, `set_mode`, `cx.deactivate_window()` |
| key protection | an outer action bound in the `Shell` context and counted (`OuterAction` in the multi-line input tests) |
| values of a specification table | the test in `theme.rs` that reads the table of [ux 9] with `include_str!` |

### 4.3 What the contract package adds

- `crates\hbs_ui\tests\hbs_ui.rs` with the modules `support`, `surface`, `fixture`, `editor`, `picker`, `table`, `tree`, `modal`, `tabs`. `tests\support\mod.rs` is a public-surface harness that wraps the means above for any part (`Harness::new(build)`, `draw`, `key`, `keys`, `mark`, `commit`, `unmark` for any `Entity<T: EntityInputHandler>`, `click`, `double_click`, `drag`, `wheel`, `clipboard`, `resize`, `fonts`, `mode`, `deactivate`, an outer-action counter, an event recorder, a reader for a table of a specification document). The harness uses only public API, so `hbs_view_source` can copy the pattern in stage 2.
- `crates\hbs_shell\tests\hbs_shell.rs` with the modules `support`, `surface`, `fixture`, `tabs`, `palette`; the support module has a focusable test view, a `TabEvent` recorder and a command that calls a `Shell` method.
- `crates\hbs_workspace\tests\hbs_workspace.rs` with the modules `support`, `surface`, `fixture`, `documents`; the support module has a scratch folder from `hbs_testkit::scratch_dir` (removed on success, TS-12), an event recorder and two helpers that make a save fail without waiting: `remove_target_folder` (the save fails at `WriteTemporary`; no temporary file ever exists) and `hold_target_open` (the test keeps the target open for reading without sharing it for deletion, so the comparison and the temporary file succeed and the save fails at `Replace`; this is the case that proves the temporary file is removed). Tests assert the `SaveStep` of the error.
- So that two writers never share a file, `surface` and `fixture` of `hbs_ui` are folders with one file per writer: `tests\surface\editor.rs` and `tests\fixture\editor.rs` (row 1a), `tests\surface\kit.rs` and `tests\fixture\kit.rs` (row 1b). Row 0 creates every `mod.rs`, the harness and the empty module files.
- At contract time: the module `surface` holds a test per `real` function, the module `fixture` a test per fixture property (and the two tests of G-3), and each part module one test per `S` function that it answers with the stage stub. A wave package has only the part modules in its scope and replaces the stub tests there; `surface`, `fixture` and `support` stay as they are.

## 5. Policy and manifest changes

| File | Change | Unit |
|---|---|---|
| `crates\hbs_ui\Cargo.toml` | `[features] fixtures = []`. Dependencies and dev-dependencies unchanged. The `[[example]]` entry stays (`name = "gallery"`, `test = true`); cargo finds `examples\gallery\main.rs` | 46 |
| `crates\hbs_shell\Cargo.toml` | `[features] fixtures = []` (its fixture code calls no kit fixture, so nothing is forwarded). Dev-dependencies unchanged | 46 |
| root `Cargo.toml` | `members`: add `crates/hbs_workspace`; `[workspace.dependencies]`: `hbs_workspace = { path = "crates/hbs_workspace" }` | 45 |
| `crates\hbs_workspace\Cargo.toml` (new) | `[dependencies] gpui.workspace = true`, `hbs_text.workspace = true`; `[features] fixtures = ["hbs_text/fixtures"]`; `[dev-dependencies] gpui = { workspace = true, features = ["test-support"] }`, `hbs_text = { workspace = true, features = ["fixtures"] }`, `hbs_testkit.workspace = true`; `[lints] workspace = true`; one integration test target | 45 |
| `Cargo.lock` | the unit of 45 adds the package entry of `hbs_workspace`, with the method the N-lane scaffold used (`cargo metadata` without `--locked`, no `update`). The unit of 46 must leave the lock file unchanged: features and test targets are not in it. If cargo changes it, stop and report | 45 |
| `tools\policy\layers.json` | none. `hbs_workspace` is listed (`model`, deps `@pure_data`, `hbs_wire`, `hbs_files`; gpui without `gpui_platform`); `hbs_text` is in `@pure_data`; `hbs_testkit` is dev-only for every crate; one integration target per crate holds for all three. No view depends on `hbs_shell` in this plan (2.1) | - |
| other policy files | none (`names.json`, the wire-field lists, `clippy.toml` copies: `hbs_workspace` is neither pure nor a spawner) | - |
| dependency ledger (lead) | no new external crate. The `gpui` row gains `hbs_workspace` as a user. `hbs_workspace` uses `std::fs`; the `windows` crate is not introduced for it in stage 1. No `hbs_files`, `hbs_wire`, `serde`, `futures` in `hbs_workspace` in stage 1; contract 27 adds what it needs through its own contract package | - |
| `crates\hbs_ui\NOTICE.md` | a line per new file that adapts a gpui example (LC-3), written by the wave package that adds it; no new asset | waves |

To verify (each is a statement of this plan that was read, not run), and who verifies it:

| # | Statement | Verified by |
|---|---|---|
| 1 | An integration test target with `#[gpui::test]` builds for `hbs_ui` and `hbs_shell` with their present dev-dependencies | S1-CGa row 0 |
| 2 | The gate's two clippy passes and the test step accept an example in a directory with modules, and the `layers` stage passes with the layout of G-2 | S1-CGa row 0 |
| 3 | `Cargo.lock` is unchanged by the unit of contract 46 | S1-CGa row 0 |
| 4 | A capture-phase key listener on an element around a `TextInput` sees `enter` before the field does | S1-CGa row 1a, with a small probe test |
| 5 | The editor can use the kit `Scrollbar` on both axes without a change to `scrollbar.rs` or `list.rs` | S1-G1a, at its start |
| 6 | The test platform runs a `std::fs` closure given to the background executor when the test calls `run_until_parked` | S1-CGb |
| 7 | `std::fs::canonicalize` gives one path for two spellings and two letter cases of an existing file on the build machine | S1-CGb |

If one of them does not hold, the unit stops and reports; it does not widen its scope.

## 6. The work cut

### 6.1 Producing the contract package

The two contracts have different needs, so the plan cuts S1-CG into two packages **[GD-23]**:

| Package | Contract | Base | Touches | Needs |
|---|---|---|---|---|
| S1-CGa | 46 (`hbs_ui`, `hbs_shell`) | main with the Zed reference sections and the fixture path rule (both merged), with the lead's answers to the decisions that block its rows (7.1), and with the accepted keys written into `ux.md` 7.1 | only the two crates and their two documents; no root manifest, no lock file | nothing from the N lane |
| S1-CGb | 45 (`hbs_workspace`) | main with S1-C merged (contract 13 and `hbs_text::fixtures`), and with the answer to **[GD-11]** in contract 13 | root `Cargo.toml`, `Cargo.lock`, the new crate, its document | only one package that edits the root manifest runs at a time (lead.md 4) |

S1-CGa can start before S1-C is merged; the wave packages S1-G1a, S1-G1b and S1-G2 need only S1-CGa. If the lead keeps one package, its base is main after S1-C and the rows below run in the same order.

**S1-CGa, one G worktree, one branch, one commit per row.** A gpui build is slow, so writers iterate with `cargo.ps1 check --all-features --all-targets -p hbs_ui -p hbs_shell` (no linking) and the row closer alone runs the test build and the core gate, once per row. Only one cargo runs in the worktree at a time (`AGENTS.md` 6).

| Row | Unit | Paths | Closes with |
|---|---|---|---|
| 0 | scaffold. The two manifests. In both crates `src\fixtures\mod.rs` with every fixture module declared and an empty file for each. `tests\hbs_ui.rs` and `tests\hbs_shell.rs` with the guard, every test module declared, the support harness written, and the `mod.rs` and empty files of 4.3. The gallery moved to `examples\gallery\main.rs`: the page strip, the page `기본` with the present content, the six entry files with `TITLE` and a `build` that returns a placeholder view, all six called from `main.rs`, the key that returns to the page strip, the loop test over the pages. Module declarations in both `lib.rs` and an empty file for each new module (`editor\mod.rs`, `picker.rs`, `table.rs`, `tree.rs`, `modal.rs`) | `crates/hbs_ui/Cargo.toml`, `crates/hbs_shell/Cargo.toml` (protected), `crates/hbs_ui/src/lib.rs`, the new module files, `crates/hbs_ui/src/fixtures/**`, `crates/hbs_ui/tests/**`, `crates/hbs_ui/examples/**`, `crates/hbs_shell/src/lib.rs`, `crates/hbs_shell/src/fixtures/**`, `crates/hbs_shell/tests/**` | check, core gate (the existing gallery tests pass at their new path), the lock file unchanged, the statements 1 to 3 of section 5 verified |
| 1 | two writers at once, each on its own files. **1a** the editor surface, `fixtures::{text, cases, keys}` (editor and find bar tables), the editor tests, `tests\surface\editor.rs`, `tests\fixture\editor.rs`, the editor's gallery entry drawing its stub. **1b** picker with the working matcher, table, tree, modal, the tab widening, `fixtures::{picker, rows}`, their tests, `tests\surface\kit.rs`, `tests\fixture\kit.rs`, the five other gallery entries drawing their stubs. Then `docs\interfaces\hbs_ui.md`, one writer at a time: 1a's sections first, then 1b's | 1a: `crates/hbs_ui/src/editor/**`, `src/fixtures/{text,cases,keys}.rs`, `tests/editor/**`, `tests/surface/editor.rs`, `tests/fixture/editor.rs`, `examples/gallery/editor.rs`. 1b: `src/{picker,table,tree,modal,tabs}.rs`, `src/fixtures/{picker,rows}.rs`, `tests/{picker,table,tree,modal,tabs}/**`, `tests/surface/kit.rs`, `tests/fixture/kit.rs`, the five gallery entry files | core gate; `NotInThisStage` only where section 3 says |
| 2 | the shell surface, `hbs_shell::fixtures`, the tests, `docs\interfaces\hbs_shell.md`; the handler of `TabSelected` reads the new field; the existing test that asserts three keymap rows is changed to ten (the one existing test this contract changes) | `crates/hbs_shell/src/**`, `crates/hbs_shell/tests/**` | core gate, report |

Sentences of the two frozen documents that the document tasks must amend, because the new parts contradict them as written:

- `hbs_ui.md`: "Ctrl·Alt·플랫폼 키 등이 붙은 조합은 위젯 단축키로 소비하지 않는다" (the editor and its find bar consume the keys of their two tables); "이번 표면은 탭 닫기를 제공하지 않는다" (a close request exists); the surface table; the sentence that conversion and validation live in `input_buffer.rs` gains the editor as a third user (2.7); the gallery path.
- `hbs_shell.md`: the fixed-key table (the seven new keys; the `Tab / Shift+Tab` row gains "문서 편집기 안에서는 들여쓰기", **[GD-6]**); the surface table; the layout state section (document tabs are not in the state); "셸 entity나 다른 등록 패널을 찾는 통로는 제공하지 않는다" stays true and gains the sentence that tabs and commands are the assembly's (2.1); the "must not assume" list.

Scope of S1-CGa: `path crates/hbs_ui/src/**`, `path crates/hbs_ui/tests/**`, `path crates/hbs_ui/examples/**`, `path crates/hbs_ui/NOTICE.md`, `path crates/hbs_shell/src/**`, `path crates/hbs_shell/tests/**`, `path docs/interfaces/hbs_ui.md`, `path docs/interfaces/hbs_shell.md`, `protected crates/hbs_ui/Cargo.toml`, `protected crates/hbs_shell/Cargo.toml`.

The largest piece of hand work is `editor_cases()`: the rules of 3.1 turned into bytes. The lead should give row 1a to the agent with the most context of 3.1 and have the reviewer recompute a sample of cases from the rules alone.

**S1-CGb, one unit.** The manifest and lock entries (section 5), the flat skeleton of 3.7, `hbs_workspace::fixtures`, the tests of 4.3, `docs\interfaces\hbs_workspace.md`. Scope: `path crates/hbs_workspace/src/**`, `path crates/hbs_workspace/tests/**`, `path docs/interfaces/hbs_workspace.md`, `protected Cargo.toml`, `protected Cargo.lock`, `protected crates/hbs_workspace/Cargo.toml`. Acceptance adds: the full gate passes with the new member; the statements 6 and 7 of section 5 verified.

Acceptance of both: the skeleton compiles; every `real` function and every fixture has its test; the tables pass the two tests of G-3; the description documents state the guarantees, the "must not assume" lists, the caller duties and the Zed and `ux.md` sources of section 3; no scope of a later package needs a manifest, lock, policy, fixture, harness or document edit.

### 6.2 Wave packages

Common: `base` is the main commit that holds the contract the package reads. No protected entry. No entry for `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/<crate>.rs`, `examples/gallery/main.rs`, `docs/**`. A `*` in a scope glob stays inside one path segment, so `src/*.rs` covers a flat crate and not its fixtures.

| Id | Wave (design 12) | Crate, content | Scope globs | Extra `crate` | Reads | Acceptance |
|---|---|---|---|---|---|---|
| S1-G1a | 1 | `hbs_ui`: editor widget with find bar | `crates/hbs_ui/src/editor/**`, `crates/hbs_ui/src/input_keymap.rs`, `crates/hbs_ui/src/input_buffer.rs`, `crates/hbs_ui/src/input_focus.rs`, `crates/hbs_ui/tests/editor/**`, `crates/hbs_ui/examples/gallery/editor.rs`, `crates/hbs_ui/NOTICE.md` | `hbs_shell` | `hbs_ui.md` (editor section and the two input sections), Zed reference 8 and 11, [ux 4], [ux 9] | the editor rows of 1.3: frame records, all `editor_cases()`, the one-core table, key tables, the gallery entry; `input_buffer.rs` and `input_focus.rs` gain additions only and the existing input tests pass unchanged; `EditorError::NotInThisStage` removed |
| S1-G1b | 1 | `hbs_ui`: picker, table, tree, modal, tab widening | `crates/hbs_ui/src/picker.rs`, `table.rs`, `tree.rs`, `modal.rs`, `tabs.rs` (each as its own `path` line), `crates/hbs_ui/tests/picker/**`, `tests/table/**`, `tests/tree/**`, `tests/modal/**`, `tests/tabs/**`, the five gallery entry files | `hbs_shell` | `hbs_ui.md` (those sections, the list and combo box sections), Zed reference 9.2 and 10 | the rows of 1.3 for these parts; the existing tab tests still pass; their five stub variants removed |
| S1-G2 | 2 | `hbs_shell`: document tabs, palette, confirmation | `crates/hbs_shell/src/*.rs`, `crates/hbs_shell/tests/tabs/**`, `crates/hbs_shell/tests/palette/**` | none | `hbs_shell.md`, `hbs_ui.md` (picker, modal, tabs), Zed reference 9 and 10, [ux 2.1], [ux 7.1] | the wave-2 rows of 1.3; the existing shell tests still pass; `TabError` and `ShellError` stubs removed |
| S1-G3 | 3 | `hbs_workspace`: documents | `crates/hbs_workspace/src/*.rs`, `crates/hbs_workspace/tests/documents/**` | none | `hbs_workspace.md`, `hbs_text.md` | the wave-3 row of 1.3; the four stub variants removed |

If NOTICE.md is needed by both `hbs_ui` packages, the lead gives it to S1-G1a only and S1-G1b reports its lines for the lead to add.

**Order and the two G worktrees.**

| Step | Worktree A | Worktree B | Condition |
|---|---|---|---|
| 1 | S1-CGa | free (or S1-CGb when S1-C is merged) | the answers and the `ux.md` 7.1 rows of 6.1 are on main |
| 2 | S1-G1a | S1-G1b | S1-CGa merged. Different files of one crate; either can merge first |
| 3 | S1-G1a (the larger one, if still running) | S1-G2 | S1-G1b merged (the shell tests need the working picker, modal and tab bar) |
| any | S1-G3 in whichever worktree is free | | S1-CGb merged and the `hbs_text` wave package S1-1 merged |

S1-G3 shares no file and no upstream with the other three, so it can run beside any of them. At most two G packages build at a time, and the two build slots are shared with the N lane (lead.md 6). Each merge is followed by the full gate (lead.md 10); the last G merge of the stage must leave no stub marker in the three crates and in the gallery.

**[GD-2]** One package for `hbs_ui` is possible (the union of the two scopes); the split costs nothing in the skeleton because the modules, the test folders and the gallery entries are already separate files.

## 7. Open decisions and follow-ups

### 7.1 Open decisions

"Blocks" names the unit that cannot write its skeleton, fixture or document without an answer. "Can build on the recommendation" = the value is a constant, a string or a table row that a small contract change can replace before stage 2. The decisions that block a row of S1-CGa are GD-1, 4, 5, 6, 9, 17, 18, 19, 24, 25, 26, 27 and 28; those that block S1-CGb are GD-11, 13 and 14.

| # | Question | Options | Recommendation and reason | Blocks |
|---|---|---|---|---|
| GD-1 (OD-30) | Who draws the unsaved-changes confirmation in stage 1 | (a) a kit `Modal`, shown and driven by the shell; (b) the gpui system prompt, the Zed default ([Z 9.4]); (c) the shell only reports "close requested" and the registrant shows something later | (a). A system prompt takes the window's keys, and [ux 2.2] and ACC-4.1 require a root key that no modal swallows; (c) leaves stage 1 without the confirmation its acceptance names and moves the same work, plus a host in the shell, to stage 2. Cost: `Modal` joins the stage-1 kit list of design 12 | S1-CGa rows 1b and 2 |
| GD-2 (OD-30) | One or two wave-1 packages for `hbs_ui` | one; two (editor with find bar / picker, table, tree, modal, tabs) | two. The editor is the largest UI risk (design 13) and should not hold back the parts the shell needs | nothing (the cut only) |
| GD-3 | The confirmation and the modal, where [Z 9.4] is "확인하지 못함": words, order, initial focus; a click outside; whether a close request for a tab that is not active activates it first | as 3.4 and 3.6; or initial focus on `저장`; or a click outside cancels; or activate first | as 3.4 and 3.6: `저장` / `저장 안 함` / `취소`, `escape` and initial focus on `취소`, the one answer that changes nothing (the arming dialog has the same default, [ux 2.1]); a click outside chooses nothing; the tab is not activated, the message names it | can build on the recommendation |
| GD-4 | Which Zed bindings of [Z 8.12] the editor takes | (a) the rows of 3.1: every binding that serves a function of the [ux 4] minimum and is one keystroke, plus two rows of ours; the rest are written differences (3.8); (b) also bindings outside the minimum that are cheap (select line, delete line, join lines, new line above and below); (c) also key chords, for the second comment key `ctrl-k ctrl-c` | (a). [ux 4] says the editor is not widened; every further action needs rules and cases; a chord needs a pending-key state in a part that reads keys itself. What the reference leaves unchecked (another keymap file that may override, and which of two overlapping bindings wins, [Z 6.1]) is the reference's open point; the evidence test of G-3 follows the table as it stands | S1-CGa row 1a (the table and its copy) |
| GD-5 | Shell keys added by contract 46 | (a) the seven of 3.6; (b) without the second keys `f1` and `ctrl-f4`; (c) also the tab switcher, activation by number, reopen | (a). All seven are rows of [Z 9.9] and [Z 10.7], and the head sentence of [ux 7.1] asks for Zed's keys. Next and previous tab are needed once `tab` stays in the editor (GD-6): without them the keyboard leaves a document only through the region keys and the strip. Ours within (a): the tab keys act window-wide, and next and previous stop at the ends. (c) are screens and functions `ux.md` does not list | S1-CGa row 2; the `ux.md` 7.1 rows |
| GD-6 | `tab` in the document editor. Two [요구] lines disagree: the `Tab / Shift+Tab` row of [ux 7.1] and of `hbs_shell.md` (cycle inside the region), and the head sentence of [ux 7.1] (Zed's keys; there `tab` is `editor::Tab`, [Z 8.12] 65) | (a) `tab` and `shift-tab` indent and outdent inside the document editor; the two rows gain that exception; focus leaves with the region keys and documents change with `ctrl-pagedown` and `ctrl-pageup`; (b) `tab` moves focus as in the other inputs and indentation has only `ctrl-]` and `ctrl-[` | (a). Indentation is structure in `.hbt` (design 6.2) and this is the Zed key. UI-10 holds through the region keys. It changes a [요구] row, so it is the lead's decision, and it goes on the owner's screen checklist. `TextArea` keeps its `tab` | S1-CGa row 1a (table, cases) and the two document rows |
| GD-7 | Which line break `enter` and paste insert | as 3.1: the ending at the insertion point, pasted breaks converted to it. For a text without any ending the owner gives the value in `EditorOptions` | as 3.1. The value for a text without endings is a stage-2 decision of the view (Zed uses CRLF on Windows, [Z 8.11]; the design names none); the kit only carries it. The gallery passes LF | can build on the recommendation |
| GD-8 | `enter` keeps the indentation of the current row | (a) yes (the meaning of Zed's `preserve_indent`; the Zed default is `syntax_aware`, [Z 8.3]); (b) line break only | (a). Without it every line of an indented block starts at column 0, which is an error in `.hbt`. It is the defined result of a command, not a rewrite of typed text. Syntax-aware indentation needs the language and is not a kit matter | can build on the recommendation |
| GD-9 | Editing rules where the Zed documents are silent ([Z 6.1], items of 8.2 to 8.6): `Tab` with and without a selection; blank rows; outdent of a tab character; comment toggle with mixed rows, its column, blank rows; line move and duplicate with several rows and at the last line; word deletion at a row boundary; `home` | the rule table of 3.1; or decide each with the owner. For `home`: column 0, or first the end of the indentation and then column 0 (what the binding's argument `stop_at_indent` may mean; its meaning is "확인하지 못함") | the table as [출발점], `home` to column 0 (the kit rule; nothing is read into an argument name). Stage 2 has byte tests for exactly these (ACC-2.10), so they must be fixed before the wave package, and the fixture cases make each rule visible | S1-CGa row 1a (the cases) |
| GD-10 | Cut and copy with an empty selection ([Z 8.6]: "확인하지 못함") | (a) nothing; (b) the whole row | (a): what the kit's inputs do today | can build on the recommendation |
| GD-11 | Undo granularity of typing, and the support it needs in `hbs_text` | (a) contract 13 gains `TextBuffer::apply_merged(&mut self, patches) -> Result<EditOutcome, EditError>` ("like `apply`, but the change joins the newest history step; with no step to join it is `apply`"), the widget marks runs with `continues`, the service passes it on; (b) every request is one step and `HISTORY_LIMIT` is raised; (c) every request is one step, limit 200 | (a). With (c) 200 typed characters use up the history; with (b) each step still keeps a snapshot, so the byte bound cuts in early. The skeleton of contract 13 is committed on `pkg/S1-C` without the function and that branch is not merged, so (a) is one addition inside S1-C if it is decided now; after the merge it is a contract-change package. The run rule of 3.1 has no clock | S1-CGb (`EditMerge`). Does not block S1-CGa |
| GD-12 | Caret after undo and redo ([Z 8.8] silent) | (a) collapsed at the end of the changed range; (b) the selection from before the edit | (a) in stage 1. (b) needs the selection stored with each history step, which belongs to the shared selection of contract 27; it can replace (a) then | can build on the recommendation |
| GD-13 | When is a document dirty | (a) when its bytes differ from the bytes last read or written; (b) when its revision differs from the saved revision | (a). Revisions also rise on undo (contract 13), so (b) shows unsaved changes after an undo back to the saved text. Consequence: the snapshot has no "saved revision" field, which the coarse contract 45 of the N-lane plan lists; it would invite the wrong comparison. Cost: 3.7 "Cost on the foreground" | S1-CGb |
| GD-14 | Saving over a file that another program changed since it was read; what a save preserves | (a) refuse with `ChangedOnDisk`, nothing written; a missing file is written anew; (b) overwrite. Attributes and access rights: (c) those of a new file (std rename) in stage 1; (d) preserved with a Win32 replace call (`windows` crate) | (a) and (c). A silent overwrite is data loss, which the rules rank as blocking. "Reload" and "overwrite anyway" need UI and come with contract 27. (d) when a user file needs it; the ledger already allows the crate here | S1-CGb (`SaveError`); can build on the recommendation |
| GD-15 | A size limit for opening, given that one edit costs time in proportion to the document (contract 13 copies the text; PF-3 puts work over 1 ms on the background) | (a) `DOCUMENT_MAX_BYTES` = 2 MiB and `OpenError::TooLarge`, the cost stated in both documents, checked by the stage-2 measurement example with a document at the limit; (b) 16 MiB and a written exception to PF-3 for synchronous text edits; (c) no limit (ER-6 names only IO and non-UTF-8) | (a). The targets R1 to R6 are set for a 10 000-line file, a fraction of 2 MiB; a copy of 2 MiB with its line table is around a millisecond by estimate (not measured), and at 16 MiB the history bound of contract 13 (64 MiB) would hold four steps. The value is a code constant behind a `#[non_exhaustive]` error. The lead adds the case to ER-6 | can build on the recommendation |
| GD-16 | Find and replace in stage 1, where [Z 8.7] is silent or we leave options out | as 3.1: literal text, the case option, no regular expressions, no whole word; a search on every change of the query; the first active match; "replace all" is one history step; at most `FIND_MATCHES_MAX` (10 000) ranges in an answer; `ctrl-h` with focus in the text while the bar is shown | as 3.1. The ledger rejects a regex engine; whole word can be added later without a break. The limit keeps the check of an answer bounded; an owner with more matches says so with `complete: false` | can build on the recommendation |
| GD-17 | Palette and picker, where [Z 10.2] to [Z 10.6] are "확인하지 못함": the matching rule and order; the order for an empty query; the first item active after a new list; `tab`; `pageup` and `pagedown`; closing by the opening key and by a click outside; which shell actions are commands. And the reading of [ux 2.1] "목록에는 실제로 동작하는 것만 넣는다" | as 3.2 and 3.6. For [ux 2.1]: (i) only commands that exist and work are registered, and one that cannot run now is listed disabled with its reason; (ii) a command that cannot run now is left out (what Zed does in its one documented case, and how [Z 6.1] reads the line) | as written, with reading (i): FB-3 forbids taking an action out of a menu because it cannot run now, and [ux 3] asks for "숨기지 않고 이유와 함께 꺼 둔다". The order rule is deterministic so that the fixture can state it. `tab` does nothing because the binding that would run in Zed has no documented effect in the palette; paging follows the kit's combo box | S1-CGa rows 1b and 2 (the fixtures) |
| GD-18 | The center strip and the layout state | (a) registered center panels, then document tabs, in one strip; `LayoutState` version 1 with no tab id in it; open tabs not persisted in stage 1; new tabs at the end ([Z 9.6]: place "확인하지 못함"); (b) a second strip for documents; (c) layout state version 2 with the tab list now | (a). The merged contract-4 surface and its tests stay valid, and a saved state can never name a tab the next start does not have. Restoring tabs needs the workspace and the assembly, which are stage 2 (design 11: "배치 저장"; [ux 1] asks for it) | S1-CGa row 2 |
| GD-19 | The dirty mark of a tab ([Z 9.4]: "확인하지 못함"). Four points: (1) place and form; (2) where the words of the state can be read; (3) dirty tabs on a page that is not shown; (4) a paging control activates a document | (1) (a) an own place at the left, always shown, a kit-drawn dot, the close mark at the right on hover; (b) one place, the dot replaced by the close mark on hover; (c) an icon from Lucide; (d) a mark in the title text. (2) the tooltip of the tab (pointer only, as every kit tooltip); or also a place the keyboard reaches. (3) the paging control carries the mark; or nothing. (4) keep the kit rule; or page without selecting | (1) (a): with (b) the state is hidden exactly while the pointer is on the tab, the moment before a close click. (2) the tooltip in stage 1; if the lead counts the mark as a state label of [ux 3] (icon and words always together), the words also belong in a status item for the active document, which is the assembly's in stage 2. (3) yes: [ux 4] asks that unsaved edits show on the tab without an exception for paging. (4) keep in stage 1 and put it on the checklist: changing it means a strip whose page does not follow its selection | S1-CGa row 1b for (1) and (3) (frame fields); the rest can build on the recommendation; on the screen checklist |
| GD-20 | Closing the window with dirty tabs | (a) ask once, listing them; (b) ask per tab; (c) do not ask and keep unsaved text across restarts (the Zed default, [Z 9.4]) | (a), decided with the assembly contract of stage 2. (c) needs a store of unsaved text outside the files, which no design chapter describes; I9 rules out hidden saving of the files themselves. The stage-1 surface (`tabs()`, `discard_tab`, the overlay) is enough for (a) and (b) | stage 2, not S1-CG |
| GD-21 | Extents the widget cannot know cheaply: very long lines; the widest line; very many rows | long lines: (a) shape whole visible lines in stage 1 and decide a limit with the stage-2 measurement; (b) a limit and a marker now. Width: the rule of 3.1 (the widest row shaped so far); or an estimate from the longest line, which needs a scan of the text; or a fixed cap. Rows: `f32` pixels with the exactness bound of 3.1; or a row-anchored scroll position behind the kit's `ScrollSource`, which means a change to `scrollbar.rs` | (a), the rule of 3.1, and `f32` pixels. [Z 8.10] says Zed wraps lines that are "too long" without a number. With `DOCUMENT_MAX_BYTES` (GD-15) a file passes the exactness bound only when its lines average under five bytes; the document states the bound. The row-anchored model is the remedy if the measurement or the checklist shows a need | can build on the recommendation; measured in stage 2 |
| GD-22 | Tree, table and picker rules without a Zed section | the kit rules of 3.2 and 3.3 now; or order the project-panel section before row 1b | now, as generic kit rules: design 12 builds the kit parts in stage 1 and the explorer in stage 2. The parts only report events; what a click opens is decided with the explorer's section before stage 2 wave 2 | can build on the recommendation |
| GD-23 | One contract package or two | (a) S1-CGa (46) now and S1-CGb (45) after S1-C; (b) one package after S1-C | (a). Contract 46 touches no shared manifest and needs nothing from the N lane, so three of the four G packages need not wait for S1-C | the schedule |
| GD-24 | IME in the editor, where the kit's rules do not reach: (1) the text the UTF-16 ranges count over; (2) a composition that starts over a selection; (3) `tab` during a composition, in the editor and in the picker; (4) a commit or a deletion the host refuses; (5) a new source during a composition | (1) the row of the caret; or the whole text, as the two inputs do (every query then costs time in proportion to the document). (2) inside one row the kit overlay, across rows a deletion first that joins the commit as one history step; or always delete first; or an overlay over several rows (rows would have to disappear from the display). (3) (a) commit, stay, no indentation; (b) commit and indent; (c) the kit default: commit and move focus on. (4) the composition ends and the error is reported; or it stays. (5) kept when the change is elsewhere, dropped when it touches; or `set_source` refused while composing | as 3.1. (3)(a) is how the kit treats `enter` during a composition: the key only commits (WU-6, [ux 8.1]); with (c) focus would leave the editor, and in the palette it would go behind the overlay. (4) a composition that stays over a source the host will not change cannot be ended. (5) a controlled part must always take the owner's text. What the real input method does is on the owner's checklist | S1-CGa row 1a (the cases) |
| GD-25 | How a tab character and control characters are drawn; what the token `editor.hover_line_number` is for | (a) a tab reaches the next stop, stops every four columns ([Z 8.3] `tab_size` 4); C0 control characters as control pictures in `text.muted`; other white space as the font draws it; the hover token for the line number under the pointer; (b) tab stops at the indent width of the file; (c) also marks for white space inside a selection, as Zed's default, with glyphs of our own (Zed's are not documented); (d) everything as the font draws it | (a). A lone carriage return or a U+0000 that draws as nothing would be an invisible difference in a format where the diagnostics name it ([ux 4]: "원문 그대로 보인다"). The rule is needed before the cases: caret, selection and pointer positions depend on it. Whether the final font has the control pictures is open with the font itself ([ux 10]); on the checklist | S1-CGa row 1a (frame cases) |
| GD-26 | Who registers a command that acts on a view, given that a view may not depend on `hbs_shell` | (a) the assembly: it registers every command and calls a plain method of the view; `Command` stays in `hbs_shell`; (b) the command description becomes kit data in `hbs_ui`, a view exports its commands and the assembly passes them on | (a). It needs no new surface, matches interfaces.md 4.4 ("패널은 실행 파일이 등록한다") and keeps views free of shell concepts. Under (b) `Command` would be defined in the kit, so the answer is needed before row 2 writes it | S1-CGa row 2 |
| GD-27 | The shape of the editor's edit path. The coarse contract 46 of the N-lane plan says "reports intents as events" and gives the source a revision number | (a) the synchronous `EditorHost` and the widget's own `generation` (2.2); (b) events out, a new source in, a revision in the source | (a), for the reasons of 2.2: no text in between, refusal as a return value, typed text first by construction. The lead accepts the departure from the coarse wording explicitly | S1-CGa row 1a |
| GD-28 | Focus inside the find bar | (a) Zed's key: `tab` in a find field returns to the text ([Z 8.12] 413); the buttons are no tab stops, every one has a key; `ctrl-f` and `ctrl-h` reach the two fields; `shift-tab` does the same as `tab` (ours); (b) the kit's habit: `tab` cycles through the fields and buttons of the bar, a written difference from Zed | (a): [ux 7.1] asks for Zed's keys, and the bar stays fully usable from the keyboard. The cost is that going from the query to the replacement field is `ctrl-h` twice when the row is already shown. On the checklist | S1-CGa row 1a (the table) |
| GD-29 | Words this plan pins as constants that are in neither `ux.md` 3 nor the glossary: `저장 안 됨` (tab), `저장 안 된 변경` (confirmation title), the strings of the find bar, the palette and the reasons | (a) the lead adds the word for a document with unsaved edits to `ux.md` 3 and the glossary (`저장 안 됨` is proposed; ER-7 says `미저장`) and confirms the others as messages, not state labels; (b) other words | (a) with `저장 안 됨`, the plain opposite of the stage label `저장됨`. A changed word is one constant and its copy | can build on the recommendation; best answered before row 1b pins the copy |
| GD-30 | The callbacks of `Registry::add_menu` run inside the shell's update today, so a menu entry that calls the shell would panic like a command would (G-6) | (a) contract 46 defers them as it defers commands; no surface changes; (b) leave contract 4 as it is and say so in the document | (a). Stage 2 will register menu entries that open and save. The existing menu test must still pass | can build on the recommendation (row 2) |

### 7.2 Follow-ups for the lead (documents the contract authors do not edit)

- `ux.md` 7.1, before S1-CGa starts: rows for `Ctrl-S`, `Ctrl-W` and `Ctrl-F4`, `Ctrl-PageDown` and `Ctrl-PageUp`, `F1` beside `Ctrl-Shift-P` (GD-5); the exception in the `Tab / Shift+Tab` row (GD-6); one sentence that the keys of the document editor are the tables of `hbs_ui.md`, checked against reference 8.12. The shell's key test reads this table, comparing keys without regard to letter case and to `+` or `-`.
- `ux.md` 4 and 2.1: the sentence of 3.8 for what lies outside the minimum, and the differences 3.8 lists ([ux 0]: "적혀 있지 않은 차이는 결함이다"); the confirmation (GD-3); the dirty mark (GD-19); the editing, IME and drawing rules (GD-7 to GD-9, GD-24, GD-25); the find bar (GD-16, GD-28); the palette rules (GD-17).
- `ux.md` 3 and the glossary: the word of GD-29.
- Design 12: the stage-1 kit list gains the modal (GD-1); the two `hbs_ui` packages (GD-2); the two contract packages (GD-23).
- Contract 13 (`hbs_text.md`, skeleton): `apply_merged` (GD-11), inside S1-C before it merges, or by a contract-change package after.
- `quality-rules.md`: ER-6 gains the size limit (GD-15); PF-3 gains a note that a text edit is synchronous and bounded by that limit.
- `interfaces.md`: contracts 45 and 46 to "골격 병합" after the merges; 4.4 keeps its sentence, the key list of contract 4 is now ten. The N-lane plan's coarse wording of 45 and 46 is replaced by this plan where they differ (GD-13, GD-27).
- Dependency ledger: `hbs_workspace` as a user of `gpui`.
- For the stage-2 contracts (so that nothing of this plan is lost): the registrant duties of the assembly (2.1, 2.5; close the document after `TabEvent::Closed`, also when a write is still running); the default line break (GD-7); closing the window (GD-20); saving the layout with the open tabs (GD-18); the measurement example with a document at `DOCUMENT_MAX_BYTES` (GD-15); a status item for the dirty and saving state of the active document (GD-19).
- The owner's screen checklist at the end of stage 2 gets: the editor (caret, IME with the real input method, `tab` during a composition, the temporary font, control pictures, a drag past the edge); the dirty mark and the paging of a long strip; the confirmation; the palette position; the find bar from the keyboard; leaving the editor and changing documents by keyboard.

## 8. CRITIQUE HANDLING

Three critics read the first complete plan: **D** (downstream packages), **U** (screen rules), **G** (gpui). Each finding was checked against the passage it cites. The Zed reference changed between the first plan and this one: its key tables now come from the pinned Windows keymap, which settles most key questions by evidence.

### Blockers and majors

| Finding | Verdict | What changed |
|---|---|---|
| D blocker; G major: no wave package can mount its gallery entry (`main.rs` is in no wave scope; an entry nobody calls is dead code under clippy pass 1) | accepted | 1.4 fixes one entry interface (`TITLE`, `build`) and pages; `main.rs` calls all six and holds the loop test; row 0 of 6.1 writes it; a wave fills only its file; G-1 gives the entry a stub that the stage-end check sees |
| D major; G major: `Command::run` and the availability check run while the shell is being updated, so a command that touches the shell panics | accepted | G-6; `run` is deferred with `Window::defer`; checks get a `CommandContext` and may not touch the shell; a test with a command that calls a shell method (1.3, 4.3); the same hazard of the existing menu is GD-30 |
| D major; G major: `Table::new` and `Modal::new` return `Result` from an entity constructor | accepted | G-7; `ModalSpec::new` and `TableColumns::new` are the fallible value constructors, the entity constructors take the checked value (3.3, 3.4) |
| D major; U major; G major: focus when a tab is activated from the strip is undefined and conflicts with strip navigation; the kit event does not tell the cause | accepted | `TabSelected` gains `cause`, `TabBar` gains `set_selected` (3.5); the focus table of 3.6; tests per cause (1.3) |
| U major (GD-5 with GD-6): with `tab` kept in the editor there is no practical key to change documents | accepted | `ctrl-pagedown` and `ctrl-pageup` join `KEYMAP` from [Z 9.9] (2.6, 3.6, GD-5) |
| D major; U major: current matches after a source change are undefined; a stale range can replace wrong bytes; "not known" is shown as "none" | accepted | matches are dropped whenever `generation` rises, status `Searching`; replace is refused without matches; `edit` takes the generation and refuses a stale one; a reason string per disabled cause; `active` is an index shown plus one; status for an incomplete empty answer (3.1 "Find and replace") |
| D major; G minor: a commit or a pre-composition deletion the host refuses has no defined outcome and can lock the widget | accepted | 3.1 "IME": a refused commit ends the composition and reports it; a refused deletion starts none; `set_source` is always possible; cases for each (4.1); GD-24 |
| D major: "one document per file" cannot be met or tested for links with `std::fs` | accepted | the guarantee is what `std::fs::canonicalize` resolves, tested for letter case and spelling; hard links are two documents in stage 1 and that is stated (3.7). The suggestion to bring in the `windows` crate now is not taken: nothing in stage 1 needs it |
| D major; U major: save-then-close drops edits made while the file is written | accepted | 2.5: after a save the registrant asks to close again and the shell decides by the dirty flag; `close_tab` ("closes without asking") is gone, `discard_tab` says what it does; a close request during a running save is defined; a test (1.3); `Saved` does not mean clean (3.7) |
| D major; G major: the stage-2 join of 2.1 breaks the layer policy (a view cannot name `Command`, `Registry` or the shell) | accepted | 2.1 names the assembly as the only registrant and caller of the shell; views expose plain methods; GD-26 holds the alternative |
| U major; G major: `tab` rows contradict a [요구] row of `ux.md` 7.1 and the fixed-key table of `hbs_shell.md`; GD-6 was marked as buildable | accepted | 2.6 states the conflict; GD-6 names both rows and blocks row 1a and the documents; the amendments are in 6.1 and 7.2 |
| U major; G major: `tab` during a composition is undefined and, with the kit as it is, would move focus out of the editor and behind the palette | accepted | 3.1 "IME" and 3.2: the key goes through the kit's handover path with an action that does nothing, and is consumed; GD-24 (3) with the three options; cases |
| U major; G major: the keys were invented or their evidence was out of date; the table test compared a constant with its own copy | accepted | all key tables are rebuilt from [Z 8.12], [Z 9.9], [Z 10.7] with action and keymap line (3.1, 3.2, 3.6); G-3 adds the evidence test against the reference tables and `ux.md` 7.1; the second keys of cut, copy, paste, redo, backspace and new line are in; GD-4 and GD-5 are cut anew around what is still open |
| U major: the dirty mark shares its place with the close mark, so the state is hidden under the pointer; tooltip precedence; dirty tabs on other pages | accepted | 3.5: two places, the dirty mark always shown; one tooltip per tab with a fixed order; the paging control carries the mark; the frame records both marks; GD-19 is reopened with four points. That the words of the state are pointer-only stays a kit rule and is point (2) of GD-19 |
| U major; G major: how a tab character, a lone CR and other invisible characters are drawn is undefined, so caret and selection rectangles cannot be computed | accepted | 3.1 "Drawing": a display text with a map, tab stops, control pictures; frame cases (1.3); GD-25 |
| U major: the word rule was our own and did not match the Zed actions it cited | accepted | `Motion::PreviousWordStart` and `NextWordEnd` with the rule of [Z 8.2] (3.1); the character classes are stated as ours where Zed uses the language |
| U major: decisions made in running text without a mark | accepted | each is now marked or has evidence: composition over a selection and the range scope (GD-24); palette closing, first item, `tab` (GD-17); modal and inactive tab (GD-3); window-wide tab keys ([Z 9.9] contexts, GD-5); `enter` in the replacement field ([Z 8.12] 428); which keys act in a find field (3.1, none of table 1); shift-click ([kit]); `home` (GD-9); the first active match (GD-16) |
| U major: the list of differences from Zed was partial | accepted | 3.8 proposes one sentence for what lies outside the minimum and lists the differences inside the stage-1 parts, per part, from [Z 8] to [Z 10]; two Zed defaults are now followed instead of listed (scrolling beyond the last line, the horizontal margin) |
| G major: the plan never said that the editor uses the kit's one editing core; the core cannot hold an editor row as it is | accepted | 2.7; `EditorError::Input(InputError)`; a table test that runs the same rejections against `TextInput` and the editor (1.3, 4.1). The additions to `input_buffer.rs` are left to S1-G1a as additions only (it is not a cross-crate surface), with "existing input tests unchanged" as acceptance |
| G major: the horizontal content width is undefined although the kit scrollbar needs it | accepted | 3.1 "Drawing": the widest row shaped so far, recorded in the frame; GD-21 |
| G major: every keystroke costs time in proportion to the document; 16 MiB breaks PF-3 | accepted | `DOCUMENT_MAX_BYTES` is 2 MiB; the cost is stated in 3.7 and bounds the dirty check and the span; GD-15 gives the lead the alternative of a written PF-3 exception |

### Accepted minors

- D: the stage-2 sketch mapped the selection with one span. `Changed` now carries its snapshot; the sketch uses `Replaced` only for the next revision; an inconsistent `Replaced` is refused (2.2, 3.1, 3.7).
- D: neither planned save failure reached the replace step. Two helpers, one per step, and the step is asserted (4.3).
- D: contract 13 is already committed without `apply_merged`. GD-11 says what that means for the order.
- D: the two writers of row 1 shared files. Row 0 declares every module and writes the harness; `surface` and `fixture` have one file per writer; the picker's key copy sits in the picker's fixture file (4.1, 4.3, 6.1).
- D; G: second keys the kit already protects were missing. They are in table 1.
- D: the range base differs from the two inputs. Stated and reasoned in 3.1 "IME" and 2.7.
- D; U; G: `shift-enter` cannot be told from `enter` through the field, and editor keys could act from the query. The bar takes its keys in a capture-phase listener; table 1 acts only while the text has focus (3.1).
- D: no pointer cases and no deactivation step. `Click`, `DoubleClick`, `Drag`, `Deactivate` steps and `caret_bounds` (3.1, 4.1).
- D: `src/*.rs` does not reach sub-folders. Both crates are stated flat (3.6, 3.7, 6.2).
- D: the recording host needs a line splitter. `split_lines` is named as fixture logic with its own test (4.1).
- D: two passes over the text per edit. 3.7 "Cost on the foreground"; the dirty check looks at identity and length first; the span of an edit comes from the patches.
- D: a `None` from `history`. The widget stays as it was and emits nothing (3.1).
- D: an unknown tab id in the layout state shows `패널 없음`. No tab id enters `LayoutState` (3.6, GD-18).
- D: the frame's tab list was built in `render`. A shared slice prepared on change (3.6).
- D; G: the synchronous host departs from the coarse contract and its first reason overstated the Windows path. 2.2 is corrected; GD-27 asks for the explicit acceptance.
- U: find-bar keys contradicted each other and two had no row. Table 2 has a field column and every action.
- U: the order for an empty query. The shell keeps registration order and does not call the matcher (3.2, 3.6).
- U; G: words outside the fixed vocabulary; the palette showed a bare reason. GD-29; reasons are shown as `쓸 수 없음(이유)`; the two readings of [ux 2.1] are in GD-17.
- U: the sub-views of a document were not mentioned. 2.4.
- U: no key closes a tab in the kit; table and tree frames recorded no selection. Stated as a host duty; the frames record selection and expansion (3.3, 3.5).
- U: rationales that overstated their source. GD-20 no longer says "contradicts I9"; GD-7 no longer argues with the gate's LF rule; the hint's place and shift-click are marked as ours and [kit]; GD-22 states the order design 12 gives.
- G: `escape` cannot reach an application binding. The row says so (3.1).
- G: sentences of the frozen documents that the new parts contradict. Listed in 6.1.
- G: a drag past the edge needs a timer. It scrolls on mouse-move events only (3.1).
- G: U+0000 does not survive the Windows clipboard. Cut and copy of such a selection are refused with a reason (3.1).
- G: no cap on match ranges. `FIND_MATCHES_MAX`; the frame holds painted matches only (3.1).
- G: focus on a panel entry and `CloseTab` with a panel active. The focus table and the tab-key rule of 3.6.

### Accepted in part, or rejected

| Finding | Verdict | Reason |
|---|---|---|
| G major (keys), two of its rows: in the picker `tab` is `picker::ConfirmCompletion` and `pageup`, `pagedown`, `home`, `end` go to the first and last item | not taken as facts | [Z 10.6] and [Z 6.1] say that which binding runs inside the query field, and what `ConfirmCompletion` does in the palette, are "확인하지 못함"; ADR 0018 forbids raising such a point to a fact. The picker keeps `home` and `end` for the field, pages as the kit's combo box does and lets `tab` do nothing; all three are named in GD-17 |
| G major (keys), one row: `home` has `stop_at_indent` | not taken as a fact | the meaning of that argument is "확인하지 못함" ([Z 6.1]). `home` goes to column 0; the other reading is an option of GD-9 |
| G minor: `f32` scroll positions break near the document limit; add a row constant or a row-anchored model | accepted with another remedy | the limit is 2 MiB (GD-15) and the exactness bound is stated (3.1); a row-anchored model needs a change to `scrollbar.rs`, outside every stage-1 scope, and is kept as the remedy in GD-21 |
| U major (keys), one point: present GD-4 as "the lead orders a reference update first" | overtaken | the reference was updated and merged before this plan was written; the tables are its sections 8.12, 9.9 and 10.7 |
| U major (dirty mark), one point: the state must be readable by keyboard | left open | kit tooltips are pointer-only by contract 3; whether the mark is a state label of [ux 3], and where its words then go, is point (2) of GD-19 |
