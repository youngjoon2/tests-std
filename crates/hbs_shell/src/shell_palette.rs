//! The command palette: its list, availability, running commands, and the shell's four tab
//! commands (contract 46; `hbs_shell.md` 46.5, 46.8). Contract 48 adds the keys that run a
//! registrant's command and the notices of the query field (`hbs_shell.md` 48.5, 48.8, 48.10).
//!
//! A child module of `shell`, so it reads the shell's private fields. The list is built from
//! rows asked when the palette opens; the kit's picker shows what it is given.
//
// The picker and its matcher are kit parts (`hbs_ui.md` 46.16); the gpui calls are the
// subscription, focus and defer API of the Apache-2.0 sources listed in ../NOTICE.md. The
// list rules are original ([출발점] of `ux.md` 2.1.2).

use super::{Layer, LayerKind, Shell};
use crate::{
    Availability, COMMAND_TAB_CLOSE, COMMAND_TAB_NEXT, COMMAND_TAB_PREVIOUS, COMMAND_TAB_SAVE,
    CommandContext, OneLine, PALETTE_EMPTY, PALETTE_PLACEHOLDER, SHELL_COMMANDS, ShellError,
    ShellNotice, TabEvent, UNAVAILABLE_NO_DOCUMENT_TAB, UNAVAILABLE_NO_OTHER_TAB,
};
use gpui::{App, Context, Entity, Focusable, SharedString, Window, prelude::*};
use hbs_ui::picker::{Picker, PickerEvent, PickerItem, match_label};

/// The width of the palette's box (ours; where the palette is shown is on the owner's
/// screen checklist, `ux.md` 12). The layer narrows it in a narrower window.
pub(super) const PALETTE_WIDTH_REM: f32 = 32.;

/// One command of the palette as it was asked when the list was built: the order of the rows
/// is the order of an empty query (registered commands, then the shell's four).
#[derive(Clone, Debug)]
pub(super) struct PaletteRow {
    pub(super) id: SharedString,
    pub(super) title: SharedString,
    pub(super) description: Option<OneLine>,
    /// The key of a shell command; registered commands have none.
    pub(super) hint: Option<SharedString>,
    /// `Some` when the command's check answered `Unavailable(reason)`.
    pub(super) reason: Option<OneLine>,
}

/// The shell's four commands, which are also its tab keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShellCommand {
    Save,
    Close,
    Next,
    Previous,
}

/// The shell commands in the order of `SHELL_COMMANDS`.
const SHELL_ORDER: [ShellCommand; 4] = [
    ShellCommand::Save,
    ShellCommand::Close,
    ShellCommand::Next,
    ShellCommand::Previous,
];

impl ShellCommand {
    fn id(self) -> &'static str {
        match self {
            Self::Save => COMMAND_TAB_SAVE,
            Self::Close => COMMAND_TAB_CLOSE,
            Self::Next => COMMAND_TAB_NEXT,
            Self::Previous => COMMAND_TAB_PREVIOUS,
        }
    }
}

/// A command the shell can run: a registered one (its index) or one of the shell's.
#[derive(Clone, Copy, Debug)]
enum Target {
    Registered(usize),
    Shell(ShellCommand),
}

/// The list of the palette for `query` (`hbs_shell.md` 46.8). An empty query keeps the order
/// of `rows`. A query keeps the rows whose title `match_label` matches, ordered by rank, then
/// where the first match starts (Unicode scalars of the title, decision B3), then the title
/// length in scalars, then the order of `rows`; each item carries its match ranges. A row
/// that is unavailable is listed disabled with `쓸 수 없음(reason)` (`ux.md` 3).
pub(super) fn palette_items(rows: &[PaletteRow], query: &str) -> Vec<PickerItem> {
    if query.is_empty() {
        return rows.iter().map(|row| item(row, Vec::new())).collect();
    }
    let mut matched: Vec<_> = rows
        .iter()
        .enumerate()
        .filter_map(|(order, row)| {
            let found = match_label(query, &row.title)?;
            let start = found
                .ranges
                .first()
                .map_or(0, |range| row.title[..range.start].chars().count());
            let key = (found.rank, start, row.title.chars().count(), order);
            Some((key, found.ranges))
        })
        .collect();
    matched.sort_unstable_by_key(|(key, _)| *key);
    matched
        .into_iter()
        .map(|((_, _, _, order), ranges)| item(&rows[order], ranges))
        .collect()
}

fn item(row: &PaletteRow, matches: Vec<std::ops::Range<usize>>) -> PickerItem {
    PickerItem {
        id: row.id.clone(),
        label: row.title.clone(),
        detail: row.description.as_ref().map(OneLine::shared),
        hint: row.hint.clone(),
        matches,
        disabled_reason: row
            .reason
            .as_ref()
            .map(|reason| format!("쓸 수 없음({})", reason.as_str()).into()),
    }
}

/// Gives `picker` the items for `query`. A set is late (`Ok(false)`) when the field changed in
/// between; the field's next `QueryChanged` brings the answer for its new value. The rows are
/// checked one-line texts, so the picker has nothing to refuse.
fn offer(picker: &Entity<Picker>, query: &str, items: Vec<PickerItem>, cx: &mut App) {
    let answer = picker.update(cx, |picker, cx| picker.set_items(query, items, cx));
    if let Err(error) = answer {
        panic!("checked palette rows: {error}");
    }
}

impl Shell {
    /// Shows the command palette, or closes it when it is shown. A press outside the palette
    /// also closes it (the kit layer's `on_outside_press`). When the overlay closes, focus goes
    /// back to where it was if the active center item is still the one that was active when
    /// the overlay opened, else to the active item (the lead's answer to row 2, request 2).
    /// While the unsaved-changes confirmation is shown it is `OverlayOpen`.
    pub fn toggle_palette(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        match &self.layer {
            Some(Layer {
                kind: LayerKind::Confirm { .. },
                ..
            }) => Err(ShellError::OverlayOpen),
            Some(_) => {
                self.close_layer(window, cx);
                Ok(())
            }
            None => {
                self.open_palette(window, cx);
                Ok(())
            }
        }
    }

    /// Runs the command `id` as the palette does, without the palette: deferred, after the
    /// shell's update has ended, with the `CommandContext` of that moment. An unknown id is
    /// `UnknownCommand`; a command whose check answers `Unavailable` is `Unavailable` and does
    /// not run. A shell command does what its key does.
    pub fn run_command(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        let target = self
            .find_command(id)
            .ok_or_else(|| ShellError::UnknownCommand(SharedString::from(id.to_owned())))?;
        if let Availability::Unavailable(reason) = self.availability(target, cx) {
            return Err(ShellError::Unavailable {
                id: self.command_id(target),
                reason,
            });
        }
        self.schedule(target, window, cx);
        Ok(())
    }

    /// A key that runs the registrant's command `id` as `run_command` does (contract 48:
    /// `ctrl-p` with no overlay, `ctrl-,`; `hbs_shell.md` 48.5, 48.10). While an overlay is
    /// shown the key does nothing (46.6). A command that is not registered or cannot run now
    /// runs nothing and the key does nothing, as a tab key without a document tab (46.5);
    /// the palette lists such a command with its reason.
    pub(super) fn command_key(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.layer.is_some() {
            return;
        }
        match self.run_command(id, window, cx) {
            Ok(()) | Err(ShellError::UnknownCommand(_) | ShellError::Unavailable { .. }) => {}
            Err(other) => panic!("run_command has no other refusal: {other}"),
        }
    }

    /// What the shell knows when a command is listed or run.
    fn context(&self) -> CommandContext {
        CommandContext {
            active_tab: self.active_tab.clone(),
        }
    }

    fn find_command(&self, id: &str) -> Option<Target> {
        self.commands
            .iter()
            .position(|command| command.id == id)
            .map(Target::Registered)
            .or_else(|| {
                SHELL_ORDER
                    .into_iter()
                    .find(|command| command.id() == id)
                    .map(Target::Shell)
            })
    }

    fn command_id(&self, target: Target) -> SharedString {
        match target {
            Target::Registered(index) => self.commands[index].id.clone(),
            Target::Shell(command) => SharedString::new_static(command.id()),
        }
    }

    /// Asks whether `target` can run now. A registered check runs here, inside the shell's
    /// update, with the shell's context (G-6, synchronous); a command without a check is
    /// available. The shell's save and close need an active document tab, next and previous
    /// two entries in the strip (46.8).
    fn availability(&self, target: Target, cx: &App) -> Availability {
        match target {
            Target::Registered(index) => self.commands[index]
                .availability
                .as_ref()
                .map_or(Availability::Available, |check| check(&self.context(), cx)),
            Target::Shell(ShellCommand::Save | ShellCommand::Close) => {
                if self.active_tab.is_some() {
                    Availability::Available
                } else {
                    Availability::Unavailable(OneLine::fixed(UNAVAILABLE_NO_DOCUMENT_TAB))
                }
            }
            Target::Shell(ShellCommand::Next | ShellCommand::Previous) => {
                if self.strip_len() >= 2 {
                    Availability::Available
                } else {
                    Availability::Unavailable(OneLine::fixed(UNAVAILABLE_NO_OTHER_TAB))
                }
            }
        }
    }

    /// The rows of the palette, every check asked now: the registered commands in
    /// registration order, then the shell's four.
    fn palette_rows(&self, cx: &App) -> Vec<PaletteRow> {
        let registered = self
            .commands
            .iter()
            .enumerate()
            .map(|(index, command)| PaletteRow {
                id: command.id.clone(),
                title: command.title.clone(),
                description: command.description.clone(),
                hint: None,
                reason: unavailable(self.availability(Target::Registered(index), cx)),
            });
        let shell =
            SHELL_ORDER
                .into_iter()
                .zip(SHELL_COMMANDS)
                .map(|(command, (id, title, hint))| PaletteRow {
                    id: SharedString::new_static(id),
                    title: SharedString::new_static(title),
                    description: None,
                    hint: Some(SharedString::new_static(hint)),
                    reason: unavailable(self.availability(Target::Shell(command), cx)),
                });
        registered.chain(shell).collect()
    }

    fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.palette_rows(cx);
        let items = palette_items(&rows, "");
        let appearance = self.appearance.clone();
        let picker = cx.new(|cx| {
            Picker::new(
                appearance,
                PALETTE_PLACEHOLDER,
                PALETTE_EMPTY,
                0,
                window,
                cx,
            )
        });
        offer(&picker, "", items, cx);
        let events = cx.subscribe_in(&picker, window, Self::palette_event);
        let focus = picker.focus_handle(cx);
        self.open_layer(
            LayerKind::Palette { picker, rows },
            events,
            focus,
            window,
            cx,
        );
    }

    fn palette_event(
        &mut self,
        picker: &Entity<Picker>,
        event: &PickerEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let rows = match &self.layer {
            Some(Layer {
                kind:
                    LayerKind::Palette {
                        picker: shown,
                        rows,
                    },
                ..
            }) if shown == picker => rows,
            _ => return,
        };
        match event {
            PickerEvent::QueryChanged(query) => {
                let items = palette_items(rows, query);
                offer(picker, query, items, cx);
            }
            PickerEvent::Confirmed { id, .. } => {
                let id = id.clone();
                self.confirm_command(&id, window, cx);
            }
            PickerEvent::Dismissed => self.close_layer(window, cx),
            // The query field refused input (a pasted line break) or could not shape its text:
            // a notice for the registrant to show (contract 48, `hbs_shell.md` 48.8).
            PickerEvent::Rejected(error) => {
                cx.emit(ShellNotice::QueryRejected(error.to_string().into()))
            }
            PickerEvent::RenderFailed(text) => cx.emit(ShellNotice::RenderFailed(text.clone())),
        }
    }

    /// A command chosen in the palette: its check is asked again; if it can run, the palette
    /// closes, focus goes back, and the command runs after the shell's update. If it cannot,
    /// nothing runs and the list is built anew with every check asked again.
    fn confirm_command(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.find_command(id) else {
            return;
        };
        if let Availability::Unavailable(_) = self.availability(target, cx) {
            self.rebuild_palette(cx);
            return;
        }
        self.close_layer(window, cx);
        self.schedule(target, window, cx);
    }

    fn rebuild_palette(&mut self, cx: &mut Context<Self>) {
        let rows = self.palette_rows(cx);
        let Some(Layer {
            kind: LayerKind::Palette { picker, rows: kept },
            ..
        }) = &mut self.layer
        else {
            return;
        };
        *kept = rows;
        let picker = picker.clone();
        let query = picker.read(cx).input().read(cx).value().to_owned();
        let items = palette_items(kept, &query);
        offer(&picker, &query, items, cx);
    }

    /// Runs `target` after the shell's update has ended (G-6, deferred), so a registered
    /// command may call any method of the shell. Its context is the one of that moment. A
    /// released shell has no commands to run.
    fn schedule(&self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.weak_entity();
        match target {
            Target::Registered(index) => {
                let run = self.commands[index].run.clone();
                window.defer(cx, move |window, cx| {
                    if let Ok(context) = shell.read_with(cx, |shell, _| shell.context()) {
                        run(&context, window, cx);
                    }
                });
            }
            Target::Shell(command) => {
                window.defer(cx, move |window, cx| {
                    let _ = shell.update(cx, |shell, cx| shell.shell_command(command, window, cx));
                });
            }
        }
    }

    /// A tab key, or the shell command of the palette with the same result (46.5). While the
    /// palette or the confirmation is shown the tab keys do nothing (46.6).
    pub(super) fn shell_command(
        &mut self,
        command: ShellCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.layer.is_some() {
            return;
        }
        match command {
            ShellCommand::Save => {
                if let Some(id) = self.active_tab.clone() {
                    cx.emit(TabEvent::SaveRequested {
                        id,
                        then_close: false,
                    });
                }
            }
            ShellCommand::Close => {
                if let Some(index) = self.active_tab.as_ref().and_then(|id| self.position(id)) {
                    // No layer is shown (above), so the request cannot be `OverlayOpen`.
                    let _ = self.close_request(index, window, cx);
                }
            }
            ShellCommand::Next => self.step(true, window, cx),
            ShellCommand::Previous => self.step(false, window, cx),
        }
    }
}

fn unavailable(availability: Availability) -> Option<OneLine> {
    match availability {
        Availability::Available => None,
        Availability::Unavailable(reason) => Some(reason),
    }
}

#[cfg(test)]
// Assertions deliberately fail the test.
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    //! The list rules on hand-written rows (no fixture: the replay of `palette_cases()` is
    //! in the integration tests). These see what the public surface cannot: the order of
    //! disabled rows among themselves, the description, the key hint and the match ranges.
    use super::*;

    fn row(id: &'static str, title: &'static str) -> PaletteRow {
        PaletteRow {
            id: id.into(),
            title: title.into(),
            description: None,
            hint: None,
            reason: None,
        }
    }

    fn ids(items: &[PickerItem]) -> Vec<&str> {
        items.iter().map(|item| item.id.as_ref()).collect()
    }

    /// The one match range of `item`.
    fn only_range(item: &PickerItem) -> std::ops::Range<usize> {
        assert_eq!(item.matches.len(), 1, "{item:?}");
        item.matches[0].clone()
    }

    #[test]
    fn the_shell_order_follows_the_ids_of_shell_commands() {
        for (command, (id, _, _)) in SHELL_ORDER.into_iter().zip(SHELL_COMMANDS) {
            assert_eq!(command.id(), id);
        }
    }

    #[test]
    fn an_empty_query_keeps_the_rows_and_marks_nothing() {
        let mut save = row("s", "탭: 저장");
        save.hint = Some("Ctrl+S".into());
        save.reason = OneLine::new("열린 문서 탭 없음");
        let mut close = row("c", "탭: 닫기");
        close.reason = OneLine::new("열린 문서 탭 없음");
        let mut reload = row("r", "문서: 다시 읽기");
        reload.description = OneLine::new("디스크의 내용으로 다시 읽습니다");
        let items = palette_items(&[reload, save, close], "");
        assert_eq!(ids(&items), ["r", "s", "c"]);
        assert!(items.iter().all(|item| item.matches.is_empty()));
        assert_eq!(
            items[0].detail.as_deref(),
            Some("디스크의 내용으로 다시 읽습니다")
        );
        assert_eq!(items[0].disabled_reason, None);
        assert_eq!(items[1].hint.as_deref(), Some("Ctrl+S"));
        assert_eq!(items[2].hint, None);
        assert_eq!(
            items[1].disabled_reason.as_deref(),
            Some("쓸 수 없음(열린 문서 탭 없음)")
        );
        assert_eq!(items[2].detail, None);
    }

    #[test]
    fn equal_keys_keep_the_order_of_the_rows_also_for_disabled_rows() {
        // Both titles start with 탭 and have five scalars; the second row stays second.
        let mut save = row("s", "탭: 저장");
        save.reason = OneLine::new("열린 문서 탭 없음");
        let mut close = row("c", "탭: 닫기");
        close.reason = OneLine::new("열린 문서 탭 없음");
        assert_eq!(
            ids(&palette_items(&[save.clone(), close.clone()], "탭")),
            ["s", "c"]
        );
        assert_eq!(ids(&palette_items(&[close, save], "탭")), ["c", "s"]);
    }

    #[test]
    fn rank_comes_before_start_and_start_counts_scalars() {
        // "가나다 라마" (word start at scalar 4, byte 10) against "ab 라마xyz" (word start at
        // scalar 3, byte 3) and "라마 끝" (prefix): prefix first, then the smaller scalar start.
        let rows = [
            row("hangul", "가나다 라마"),
            row("latin", "ab 라마xyz"),
            row("prefix", "라마 끝"),
            row("inner", "가라마"),
        ];
        let items = palette_items(&rows, "라마");
        assert_eq!(ids(&items), ["prefix", "latin", "hangul", "inner"]);
        assert_eq!(only_range(&items[0]), 0..6);
        assert_eq!(only_range(&items[1]), 3..9);
        assert_eq!(only_range(&items[2]), 10..16);
        assert_eq!(only_range(&items[3]), 3..9);
    }

    #[test]
    fn the_start_counted_in_scalars_can_reverse_the_byte_order() {
        // "한글 저장": 저 at scalar 3, byte 7. "abcd 저장": 저 at scalar 5, byte 5.
        let rows = [row("latin", "abcd 저장"), row("hangul", "한글 저장")];
        assert_eq!(ids(&palette_items(&rows, "저장")), ["hangul", "latin"]);
    }

    #[test]
    fn a_title_length_decides_between_equal_starts_and_no_match_is_left_out() {
        let rows = [
            row("long", "보기: 아주 긴 제목"),
            row("short", "보기: 짧음"),
            row("none", "문서: 열기"),
        ];
        assert_eq!(ids(&palette_items(&rows, "보기")), ["short", "long"]);
        assert!(palette_items(&rows, "xyz").is_empty());
    }
}
