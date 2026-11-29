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
    ShellNotice, TabEvent,
};
use gpui::{App, Context, Entity, Focusable, SharedString, Window, prelude::*};
use hbs_ui::UiLanguage;
use hbs_ui::picker::{Picker, PickerEvent, PickerItem, match_label};

/// The width of the box of a picker layer, the palette's and a finder's (ours; where the
/// palette is shown is on the owner's screen checklist, `ux.md` 12, and the finder is shown
/// as the palette is, `ux.md` 2.1.2). The layer narrows it in a narrower window.
pub(super) const PICKER_BOX_WIDTH_REM: f32 = 32.;

/// One command of the palette as it was asked when the list was built: the order of the rows
/// is the order of an empty query (registered commands, then the shell's four).
#[derive(Clone, Debug)]
pub(super) struct PaletteRow {
    language: UiLanguage,
    pub(super) id: SharedString,
    pub(super) title: SharedString,
    pub(super) description: Option<OneLine>,
    /// Shortcut in the context from which the user opened this palette.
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
        detail: row
            .description
            .as_ref()
            .map(|description| description.text_in(row.language).to_owned().into()),
        hint: row.hint.clone(),
        matches,
        disabled_reason: row.reason.as_ref().map(|reason| {
            format!(
                "{}({})",
                row.language.label("Unavailable ", "쓸 수 없음"),
                reason.text_in(row.language)
            )
            .into()
        }),
    }
}

/// Gives `picker` the items for `query`. A set is late (`Ok(false)`) when the field changed in
/// between; the field's next `QueryChanged` brings the answer for its new value. The rows of
/// the palette and of a finder are checked one-line texts with a reason on every disabled
/// row, so the picker has nothing to refuse.
pub(super) fn offer(picker: &Entity<Picker>, query: &str, items: Vec<PickerItem>, cx: &mut App) {
    let answer = picker.update(cx, |picker, cx| picker.set_items(query, items, cx));
    if let Err(error) = answer {
        panic!("checked picker rows: {error:?}");
    }
}

impl Shell {
    /// Shows the command palette, or closes it when it is shown. A press outside the palette
    /// also closes it (the kit layer's `on_outside_press`). When the overlay closes, focus goes
    /// back to where it was if the active center item is still the one that was active when
    /// the overlay opened, else to the active item (the lead's answer to row 2, request 2).
    /// While another overlay is shown it is `OverlayOpen`: the opening keys handle their own
    /// layer only (48.3).
    pub fn toggle_palette(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        match &self.layer {
            Some(Layer {
                kind: LayerKind::Palette { .. },
                ..
            }) => {
                self.close_layer(window, cx);
                Ok(())
            }
            Some(_) => Err(ShellError::OverlayOpen),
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
            Err(other) => panic!("run_command has no other refusal: {other:?}"),
        }
    }

    /// The shell's key `key`: runs the registered command bound to it (`Command::bound_to`,
    /// package FU-GB) as `command_key` does. A key no command is bound to does nothing, as a
    /// key whose command is not registered.
    pub(super) fn bound_key(
        &mut self,
        key: crate::CommandKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self
            .commands
            .iter()
            .find(|command| command.bound == Some(key))
            .map(|command| command.id.clone())
        else {
            return;
        };
        self.command_key(&id, window, cx)
    }

    /// What the shell knows when a command is listed or run.
    fn context(&self) -> CommandContext {
        CommandContext {
            active_subview: self.active_tab.as_ref().and_then(|tab| self.subview(tab)),
            focused_panel: self.focused_region.and_then(|region| {
                let i = region.index();
                if (i == crate::Region::Center.index() && self.active_tab.is_some())
                    || self.layout.regions[i].is_none()
                {
                    return None;
                }
                self.active[i]
                    .and_then(|p| self.panels[i].get(p))
                    .map(|p| p.id.clone())
            }),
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
    /// available. The shell's save and close need an active document tab (46.8); next and
    /// previous need two entries in the strip and an active one to move from, which a restored
    /// state that names a missing panel leaves without (48.13).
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
                    Availability::Unavailable(OneLine::no_tab())
                }
            }
            Target::Shell(ShellCommand::Next | ShellCommand::Previous) => {
                if self.strip_len() >= 2 && self.active_item().is_some() {
                    Availability::Available
                } else {
                    Availability::Unavailable(OneLine::no_other_tab())
                }
            }
        }
    }

    /// The rows of the palette, every check asked now: the registered commands in
    /// registration order, then the shell's four.
    fn palette_rows(&self, window: &Window, cx: &App) -> Vec<PaletteRow> {
        let language = self.appearance.read(cx).snapshot().language;
        let focus = match &self.layer {
            Some(layer) => layer.return_focus.clone(),
            None => window.focused(cx),
        };
        let registered = self.commands.iter().enumerate().map(|(index, command)| {
            let reason = unavailable(self.availability(Target::Registered(index), cx));
            // The key shows also on a disabled row: the palette is where keys are learned
            // (`ux.md` 2.1.2, FR-UXA-27, FR-UXB-29).
            let hint = command.key.clone().or_else(|| {
                focus
                    .as_ref()
                    .and_then(|f| bound_hint(&command.id, command.bound, f, window, cx))
            });
            PaletteRow {
                language,
                id: command.id.clone(),
                title: command.titles.map_or_else(
                    || command.title.clone(),
                    |(en, ko)| language.label(en, ko).into(),
                ),
                description: command.description.clone(),
                hint,
                reason,
            }
        });
        let shell =
            SHELL_ORDER
                .into_iter()
                .zip(SHELL_COMMANDS)
                .map(|(command, (id, title, hint))| PaletteRow {
                    language,
                    id: SharedString::new_static(id),
                    title: SharedString::new_static(title.text(language)),
                    description: None,
                    hint: Some(SharedString::new_static(hint)),
                    reason: unavailable(self.availability(Target::Shell(command), cx)),
                });
        registered.chain(shell).collect()
    }

    fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.palette_rows(window, cx);
        let items = palette_items(&rows, "");
        let appearance = self.appearance.clone();
        let language = appearance.read(cx).snapshot().language;
        let picker = cx.new(|cx| {
            Picker::new(
                appearance,
                language.label("Run command", PALETTE_PLACEHOLDER),
                language.label("No matching commands", PALETTE_EMPTY),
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
            Some(events),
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
            PickerEvent::Rejected(error) => cx.emit(ShellNotice::QueryRejected(*error)),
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
            self.rebuild_palette(window, cx);
            return;
        }
        self.close_layer(window, cx);
        self.schedule(target, window, cx);
    }

    /// Opens the same registered menu as its title-bar heading.
    pub fn open_menu_group(
        &mut self,
        group: hbs_ui::UiPhrase,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let index = self
            .menu
            .read(cx)
            .groups()
            .iter()
            .position(|(name, _)| *name == group);
        if let Some(index) = index {
            self.sync_menu(window, cx);
            self.menu
                .update(cx, |m, cx| m.select_group(index, window, cx));
        }
    }
    /// Both a title-bar menu and a panel header use its registrant's callback.
    pub fn choose_menu_entry(
        &self,
        index: usize,
        child: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self.menu_items.get(index) else {
            return;
        };
        let action = match (&item.action, child) {
            (super::MenuAction::Group(items), Some(i)) => items.get(i).map(|i| &i.action),
            (super::MenuAction::Choices { choose, .. }, Some(i)) => {
                let choose = choose.clone();
                window.defer(cx, move |w, cx| choose(i, w, cx));
                return;
            }
            (action, None) => Some(action),
            _ => None,
        };
        if let Some(super::MenuAction::Run(callback)) = action {
            let callback = callback.clone();
            window.defer(cx, move |w, cx| callback(w, cx));
        }
    }
    /// Shares the palette's live command checks and shortcut resolution, including
    /// the child's own refusal when a record export cannot run.
    pub(super) fn sync_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.refresh_menu(false, window, cx)
    }
    pub(super) fn sync_open_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.refresh_menu(true, window, cx)
    }
    fn refresh_menu(&mut self, newly_opened: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu_items.is_empty() {
            return;
        }
        let rows = self.palette_rows(window, cx);
        let rows: std::collections::HashMap<_, _> =
            rows.iter().map(|r| (r.id.as_ref(), r)).collect();
        fn make_entry(
            item: &super::MenuItem,
            rows: &std::collections::HashMap<&str, &PaletteRow>,
        ) -> hbs_ui::menu::MenuEntry {
            let row = item.command.as_ref().and_then(|id| rows.get(id.as_ref()));
            let en = item.english.clone();
            let mut entry = hbs_ui::menu::MenuEntry::new(item.label.clone())
                .with_english(en)
                .with_shortcut(row.and_then(|r| r.hint.clone()));
            if let Some(reason) = row.and_then(|r| r.reason.as_ref()) {
                let [en, ko] = [UiLanguage::English, UiLanguage::Korean].map(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Unavailable ({})",
                        "쓸 수 없음({})",
                        reason.text_in(lang)
                    )
                });
                entry = entry.clone().disabled_in(en, ko).unwrap_or(entry);
            }
            match &item.action {
                super::MenuAction::Group(items) => {
                    entry.with_children(items.iter().map(|i| make_entry(i, rows)).collect())
                }
                super::MenuAction::Choices { labels, .. } => entry.with_children(
                    labels()
                        .into_iter()
                        .map(hbs_ui::menu::MenuEntry::new)
                        .collect(),
                ),
                super::MenuAction::Run(_) => entry,
            }
        }
        let entries: Vec<_> = self
            .menu_items
            .iter()
            .map(|i| make_entry(i, &rows))
            .collect();
        if entries != self.menu.read(cx).entries() {
            self.menu.update(cx, |m, cx| {
                if newly_opened && m.is_open() {
                    m.refresh_open_entries(entries, cx)
                } else {
                    m.set_entries(entries, window, cx)
                }
            });
        }
    }

    /// `sync_menu` after the current update, for the calls that get no window.
    pub fn sync_menu_later(&self, cx: &mut Context<Self>) {
        let window = self.window;
        let shell = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                shell.update(cx, |shell, cx| shell.sync_menu(window, cx))
            });
        });
    }

    pub(super) fn relabel_palette(
        &mut self,
        language: UiLanguage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(picker) = self.palette() {
            picker.update(cx, |picker, cx| {
                picker.set_labels(
                    language.label("Run command", PALETTE_PLACEHOLDER),
                    language.label("No matching commands", PALETTE_EMPTY),
                    window,
                    cx,
                )
            });
            self.rebuild_palette(window, cx);
        }
    }

    fn rebuild_palette(&mut self, window: &Window, cx: &mut Context<Self>) {
        let rows = self.palette_rows(window, cx);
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

    /// A tab key, or the shell command of the palette with the same result (46.5). While an
    /// overlay is shown the tab keys do nothing (46.6, 48.3).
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

/// The key of a registrant's command that the shell's keymap runs (`KEYMAP`, the debugger's
/// keys, `TEST_FORMAT_KEY`), as it is bound from `focus`, the place the palette was opened
/// from: a key that does nothing there is not shown. The command is found by the key it is
/// bound to (`bound`, `Command::bound_to`), else by the id the shell fixes for a key.
fn bound_hint(
    id: &str,
    bound: Option<crate::CommandKey>,
    focus: &gpui::FocusHandle,
    window: &Window,
    cx: &App,
) -> Option<SharedString> {
    use crate::CommandKey;
    use crate::keymap::{
        DebugContinue, DebugIn, DebugOut, DebugOver, DebugPause, OpenReview, OpenSettings,
        RunRerun, RunStart, RunStop, ShowProblems, SwitchTestFormat, ToggleBreakpoint,
        ToggleFileFinder,
    };
    let debug: [&dyn gpui::Action; 6] = [
        &DebugContinue,
        &DebugPause,
        &ToggleBreakpoint,
        &DebugOver,
        &DebugIn,
        &DebugOut,
    ];
    let action: &dyn gpui::Action = match (bound, id) {
        (Some(CommandKey::OpenReview), _) => &OpenReview,
        (Some(CommandKey::SwitchTestFormat), _) => &SwitchTestFormat,
        (None, crate::SETTINGS_OPEN) => &OpenSettings,
        (None, crate::FILE_FINDER) => &ToggleFileFinder,
        (None, crate::RUN_START) => &RunStart,
        (None, crate::RUN_STOP) => &RunStop,
        (None, crate::RUN_RERUN) => &RunRerun,
        (None, crate::PROBLEMS_SHOW) => &ShowProblems,
        (None, _) => {
            let (_, action) = crate::DEBUG_COMMANDS
                .iter()
                .zip(debug)
                .find(|((_, command, _), _)| *command == id)?;
            action
        }
    };
    let binding = window.highest_precedence_binding_for_action_in(action, focus)?;
    let keys = binding
        .keystrokes()
        .iter()
        .map(|key| key.unparse(cx.platform_info().os))
        .collect::<Vec<_>>()
        .join(" ");
    Some(hbs_ui::key_label(&keys).into())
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
            language: UiLanguage::Korean,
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

    // --- next and previous with nothing active (`hbs_shell.md` 48.13) ----------------------

    use super::super::CenterItem;
    use crate::{
        DocumentTab, LayoutState, Panel, PreparedLayout, Rect, Region, Registry, TabId,
        install_keymap,
    };
    use gpui::{
        AppContext, Context, FocusHandle, IntoElement, Render, TestAppContext, VisualTestContext,
        div, px, size,
    };
    use hbs_ui::UiAppearance;

    struct Blank {
        focus: FocusHandle,
    }
    impl Render for Blank {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().track_focus(&self.focus).size_full()
        }
    }
    impl gpui::Focusable for Blank {
        fn focus_handle(&self, _: &App) -> gpui::FocusHandle {
            self.focus.clone()
        }
    }

    #[gpui::test]
    fn debug_shortcuts_follow_the_originating_focus_context(cx: &mut TestAppContext) {
        struct Fields([FocusHandle; 2]);
        impl Render for Fields {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(div().key_context("Shell").track_focus(&self.0[0]))
                    .child(div().key_context("Unrelated").track_focus(&self.0[1]))
            }
        }
        cx.update(crate::install_debug_keymap);
        let handle = cx.open_window(size(px(300.), px(300.)), |_, cx| {
            Fields([cx.focus_handle(), cx.focus_handle()])
        });
        let fields = handle.root(cx).unwrap();
        let mut visual = VisualTestContext::from_window(handle.into(), cx);
        visual.update(|window, cx| {
            window.draw(cx).clear(cx);
            let [shell, other] = &fields.read(cx).0;
            assert_eq!(
                bound_hint("shell.debug.out", None, shell, window, cx).as_deref(),
                Some("Shift+F11")
            );
            assert_eq!(bound_hint("shell.debug.out", None, other, window, cx), None);
            assert_eq!(
                bound_hint("example.panel.packs", None, shell, window, cx),
                None
            );
        });
    }

    /// Package FU-GB: the key of a command bound to a shell key is found by that key, whatever
    /// the command's id, as bound from the place the palette was opened from (`TEST_FORMAT_KEY`
    /// is bound in `Shell`), and the binding comes before the id. Catches a hint found by an id
    /// the shell holds (none matches `example.switch`), a hint shown where the key does nothing,
    /// and a debugger id's key shown for a command bound to another key.
    #[gpui::test]
    fn a_command_bound_to_a_shell_key_shows_that_key(cx: &mut TestAppContext) {
        struct Fields([FocusHandle; 2]);
        impl Render for Fields {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(div().key_context("Shell").track_focus(&self.0[0]))
                    .child(div().key_context("Unrelated").track_focus(&self.0[1]))
            }
        }
        cx.update(crate::install_debug_keymap);
        let handle = cx.open_window(size(px(300.), px(300.)), |_, cx| {
            Fields([cx.focus_handle(), cx.focus_handle()])
        });
        let fields = handle.root(cx).unwrap();
        let mut visual = VisualTestContext::from_window(handle.into(), cx);
        visual.update(|window, cx| {
            window.draw(cx).clear(cx);
            let [shell, other] = &fields.read(cx).0;
            let switch = Some(crate::CommandKey::SwitchTestFormat);
            assert_eq!(
                bound_hint("example.switch", switch, shell, window, cx).as_deref(),
                Some("Ctrl+Alt+V")
            );
            assert_eq!(
                bound_hint("example.switch", switch, other, window, cx),
                None
            );
            assert_eq!(
                bound_hint("shell.debug.out", switch, shell, window, cx).as_deref(),
                Some("Ctrl+Alt+V")
            );
            assert_eq!(bound_hint("example.switch", None, shell, window, cx), None);
        });
    }

    /// A shell with the two center panels `one` and `two` whose restored state names
    /// `active` as the active center panel.
    fn two_panels(
        cx: &mut TestAppContext,
        active: Option<&'static str>,
    ) -> (Entity<Shell>, VisualTestContext) {
        cx.update(|cx| {
            install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let mut state = LayoutState::default();
        state.regions[Region::Center.index()].active_panel = active.map(str::to_owned);
        let prepared =
            PreparedLayout::prepare(Some(state), &[Rect::new(0., 0., 1920., 1080.)]).unwrap();
        assert_eq!(prepared.rejected, None);
        let handle = cx.open_window(size(px(1280.), px(800.)), move |window, cx| {
            let appearance = cx.new(|cx| {
                let mut look = UiAppearance::defaults(window, cx);
                look.set_language(UiLanguage::Korean, cx);
                look
            });
            let mut registry = Registry::default();
            for (id, title) in [("one", "하나"), ("two", "둘")] {
                registry
                    .add_panel(Panel::new(id, title, Region::Center, |_, cx| {
                        cx.new(|cx| Blank {
                            focus: cx.focus_handle(),
                        })
                    }))
                    .unwrap();
            }
            Shell::new(registry, appearance, prepared, window, cx)
        });
        let shell = handle.root(cx).unwrap();
        let cx = VisualTestContext::from_window(handle.into(), cx);
        cx.run_until_parked();
        (shell, cx)
    }

    /// What the shell answers for next and previous, in this order.
    struct Answers {
        /// Their availability.
        availability: Vec<Availability>,
        /// The reasons of their palette rows.
        reasons: Vec<Option<String>>,
        /// `run_command` for each.
        runs: Vec<Result<(), ShellError>>,
    }

    fn next_and_previous(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Answers {
        cx.update(|window, cx| {
            shell.update(cx, |shell, cx| {
                let targets = [ShellCommand::Next, ShellCommand::Previous];
                let availability = targets
                    .map(|command| shell.availability(Target::Shell(command), cx))
                    .to_vec();
                let reasons = shell
                    .palette_rows(window, cx)
                    .into_iter()
                    .filter(|row| row.id == COMMAND_TAB_NEXT || row.id == COMMAND_TAB_PREVIOUS)
                    .map(|row| row.reason.map(|reason| reason.as_str().to_owned()))
                    .collect();
                let runs = [COMMAND_TAB_NEXT, COMMAND_TAB_PREVIOUS]
                    .map(|id| shell.run_command(id, window, cx))
                    .to_vec();
                Answers {
                    availability,
                    reasons,
                    runs,
                }
            })
        })
    }

    #[gpui::test]
    fn next_and_previous_cannot_run_while_a_restored_state_leaves_nothing_active(
        cx: &mut TestAppContext,
    ) {
        let (shell, mut cx) = two_panels(cx, Some("missing"));
        // Two entries in the strip and none active: there is nothing to move from.
        assert_eq!(cx.update(|_, cx| shell.read(cx).active_item()), None);
        assert_eq!(cx.update(|_, cx| shell.read(cx).strip_len()), 2);
        let no_other = Availability::Unavailable(OneLine::no_other_tab());
        let Answers {
            availability,
            reasons,
            runs,
        } = next_and_previous(&shell, &mut cx);
        assert_eq!(availability, [no_other.clone(), no_other]);
        assert_eq!(
            reasons,
            [
                Some("옮겨 갈 탭 없음".to_owned()),
                Some("옮겨 갈 탭 없음".to_owned())
            ]
        );
        for (run, id) in runs
            .into_iter()
            .zip([COMMAND_TAB_NEXT, COMMAND_TAB_PREVIOUS])
        {
            assert_eq!(
                run,
                Err(ShellError::Unavailable {
                    id: id.into(),
                    reason: OneLine::no_other_tab(),
                })
            );
        }
        // A document tab opened: it is active, so both can run again.
        cx.update(|window, cx| {
            let view = cx.new(|cx| Blank {
                focus: cx.focus_handle(),
            });
            let tab = DocumentTab::new(TabId::new("doc-a").unwrap(), "가.hbt", view, cx);
            shell
                .update(cx, |shell, cx| shell.open_tab(tab, window, cx))
                .unwrap();
        });
        cx.run_until_parked();
        let Answers {
            availability,
            reasons,
            runs,
        } = next_and_previous(&shell, &mut cx);
        assert_eq!(
            availability,
            [Availability::Available, Availability::Available]
        );
        assert_eq!(reasons, [None, None]);
        assert_eq!(runs, [Ok(()), Ok(())]);
    }

    #[gpui::test]
    fn next_and_previous_can_run_with_two_entries_and_one_active(cx: &mut TestAppContext) {
        // The state names a panel that exists: it is active.
        let (shell, mut cx) = two_panels(cx, Some("two"));
        assert_eq!(
            cx.update(|_, cx| shell.read(cx).active_item()),
            Some(CenterItem::Panel(1))
        );
        let Answers {
            availability,
            reasons,
            ..
        } = next_and_previous(&shell, &mut cx);
        assert_eq!(
            availability,
            [Availability::Available, Availability::Available]
        );
        assert_eq!(reasons, [None, None]);
    }
}
