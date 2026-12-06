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
pub(super) const PICKER_BOX_WIDTH_REM: f32 = 620. / 14.;

/// One command of the palette as it was asked when the list was built: the order of the rows
/// is the order of an empty query (registered commands, then the shell's four).
#[derive(Clone, Debug)]
pub(super) struct PaletteRow {
    language: UiLanguage,
    pub(super) id: SharedString,
    pub(super) title: SharedString,
    /// The title in the other language than the window's, when the command has both (contract
    /// change UXR-C2, `ux.md` 2.1.2 「두 언어의 제목」): the query is matched against it too.
    pub(super) other_title: Option<SharedString>,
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

/// The separator between the window's title and the other language's on a row that matched
/// only the other one.
const OTHER_TITLE_SEPARATOR: &str = " · ";

/// The palette's rows for `query` in the order of `ux.md` 2.1.2 「팔레트 순서」 (contract change
/// UXR-C2, ADR 0071 decision 6): the query is matched against both titles of a command; a
/// command's grade is the better of the two (head, word head, part, scattered), and the rows
/// are ordered by grade, then a row whose window-language title gave that grade, then where its
/// first match starts (in scalars), then the registration order. A contiguous match anywhere
/// leaves out the scattered ones (ADR 0054). A row the window's title matched marks its match
/// there; a row only the other title matched shows that title after the window's, with the
/// match marked in it: why the row matched.
pub(super) fn palette_items(rows: &[PaletteRow], query: &str) -> Vec<PickerItem> {
    use hbs_ui::picker::MatchRank;
    if query.is_empty() {
        return rows.iter().map(|row| item(row, Vec::new(), None)).collect();
    }
    let mut found = Vec::new();
    for (order, row) in rows.iter().enumerate() {
        let own = match_label(query, &row.title);
        let other = row
            .other_title
            .as_ref()
            .and_then(|title| Some((title, match_label(query, title)?)));
        let best = match (&own, &other) {
            (Some(own), Some((_, other))) => own.rank.min(other.rank),
            (Some(own), None) => own.rank,
            (None, Some((_, other))) => other.rank,
            (None, None) => continue,
        };
        // The title that gave the grade: the window's on a tie.
        let (by_own, start) = match (&own, &other) {
            (Some(own), _) if own.rank == best => (true, scalars_before(&row.title, &own.ranges)),
            (_, Some((title, other))) => (false, scalars_before(title, &other.ranges)),
            (Some(own), None) => (true, scalars_before(&row.title, &own.ranges)),
            (None, None) => continue,
        };
        found.push(((best, !by_own, start, order), row, own, other));
    }
    let contiguous = found
        .iter()
        .any(|((rank, ..), ..)| *rank != MatchRank::Scattered);
    found.retain(|((rank, ..), ..)| !contiguous || *rank != MatchRank::Scattered);
    found.sort_by_key(|a| a.0);
    found
        .into_iter()
        .map(|(_, row, own, other)| match (own, other) {
            (Some(own), _) => item(row, own.ranges, None),
            (None, Some((title, other))) => item(row, other.ranges, Some(title.clone())),
            (None, None) => item(row, Vec::new(), None),
        })
        .collect()
}

/// How many scalars of `title` come before the first of `ranges` (byte ranges of it).
fn scalars_before(title: &str, ranges: &[std::ops::Range<usize>]) -> usize {
    ranges
        .first()
        .and_then(|range| title.get(..range.start))
        .map_or(0, |before| before.chars().count())
}

/// The item of `row`: its window-language title with `matches`, or, when `other` is given, that
/// title followed by the other language's title, `matches` being ranges of `other`.
fn item(
    row: &PaletteRow,
    matches: Vec<std::ops::Range<usize>>,
    other: Option<SharedString>,
) -> PickerItem {
    let (label, matches) = match other {
        None => (row.title.clone(), matches),
        Some(other) => {
            let offset = row.title.len() + OTHER_TITLE_SEPARATOR.len();
            (
                format!("{}{OTHER_TITLE_SEPARATOR}{other}", row.title).into(),
                matches
                    .into_iter()
                    .map(|range| range.start + offset..range.end + offset)
                    .collect(),
            )
        }
    };
    PickerItem {
        id: row.id.clone(),
        label,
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
    /// shown the key does nothing (46.6). A command that is not registered runs nothing and the
    /// key does nothing. A key action that is no command (`Registry::add_key_route`) runs the
    /// command its route names now. A command that cannot run now runs nothing and the key says
    /// why (contract change UXR-C2, `ux.md` 2.1.2: [`ShellNotice::KeyRefused`]); the palette
    /// lists such a command with the same reason.
    pub(super) fn command_key(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        // While the tab switcher is shown its two keys move its active row (package UXR-FIN2).
        if self.switcher_key(id, cx) {
            return;
        }
        if self.layer.is_some() {
            return;
        }
        let context = self.context();
        let routed = self
            .key_routes
            .iter()
            .find(|(route, _)| route.as_ref() == id)
            .map(|(_, route)| route(&context, cx));
        let id = routed.as_ref().map_or(id, |routed| routed.as_ref());
        match self.run_command(id, window, cx) {
            Ok(()) | Err(ShellError::UnknownCommand(_)) => {}
            Err(error @ ShellError::Unavailable { .. }) => {
                let titles = self.command_titles(id);
                cx.emit(crate::ShellNotice::KeyRefused { titles, error });
            }
            Err(other) => panic!("run_command has no other refusal: {other:?}"),
        }
    }

    /// Why the command `id` cannot run now, as the palette's row says it; `None` while it can or
    /// when no command has the id (package UXR-RUN: a panel's More menu entries).
    pub(super) fn command_reason(&self, id: &str, cx: &App) -> Option<OneLine> {
        match self.availability(self.find_command(id)?, cx) {
            Availability::Available => None,
            Availability::Unavailable(reason) => Some(reason),
        }
    }

    /// A More menu entry's command (package UXR-RUN): run as a key runs it. Every refusal is
    /// said as a key's (fix round 2: none is swallowed); an id no command has is the same as a
    /// key's, nothing.
    pub(super) fn menu_command(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        match self.run_command(id, window, cx) {
            Ok(()) | Err(ShellError::UnknownCommand(_)) => {}
            Err(error) => {
                let titles = self.command_titles(id);
                cx.emit(crate::ShellNotice::KeyRefused { titles, error });
            }
        }
    }

    /// The title of the command `id` in English and in Korean, as the palette shows it; the id
    /// itself for an id that is no command (shown as its value, never dropped).
    fn command_titles(&self, id: &str) -> [SharedString; 2] {
        match self.find_command(id) {
            Some(Target::Registered(index)) => {
                let command = &self.commands[index];
                command.titles.map_or_else(
                    || [command.title.clone(), command.title.clone()],
                    |(en, ko)| [en.into(), ko.into()],
                )
            }
            Some(Target::Shell(command)) => crate::SHELL_COMMANDS
                .iter()
                .find(|(known, _)| *known == command.id())
                .map_or_else(
                    || [command.id().into(), command.id().into()],
                    |(_, title)| [title.english.into(), title.korean.into()],
                ),
            None => [
                SharedString::from(id.to_owned()),
                SharedString::from(id.to_owned()),
            ],
        }
    }

    /// What the shell knows when a command is listed or run now: the context a command's
    /// availability is asked in (package UXR-RUN: the registrant words a key's refusal with it).
    pub fn command_context(&self) -> CommandContext {
        self.context()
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
            focused_area: self
                .area_focus
                .filter(|area| self.layout.regions[area.index()].is_some()),
            movable_panel: self
                .movable_focused_panel()
                .and_then(|id| self.panel_region(&id).map(|region| (id, region))),
            maximized_area: self.maximized_area,
            strip_entries: self.strip_len(),
            document_tabs: self.documents.len(),
        }
    }

    /// Why the command `id` cannot run now, in `lang`, as the palette's row says it (without
    /// `쓸 수 없음(…)` around it); `None` while it can. An id that is no command says so.
    pub fn command_refusal(
        &self,
        id: &str,
        lang: hbs_ui::UiLanguage,
        cx: &App,
    ) -> Option<SharedString> {
        match self
            .find_command(id)
            .map(|target| self.availability(target, cx))
        {
            Some(Availability::Available) => None,
            Some(Availability::Unavailable(reason)) => Some(reason.text_in(lang).to_owned().into()),
            None => Some(
                ShellError::UnknownCommand(id.to_owned().into())
                    .text_in(lang)
                    .into(),
            ),
        }
    }

    /// [`Self::command_refusal`] in both languages, `[English, Korean]`, from one check of the
    /// command: `None` while it can run (package UXR-FIN2: the run panel's head is given both).
    pub fn command_refusals(&self, id: &str, cx: &App) -> Option<[SharedString; 2]> {
        let reason = match self.find_command(id) {
            Some(target) => match self.availability(target, cx) {
                Availability::Available => return None,
                Availability::Unavailable(reason) => {
                    [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                        .map(|lang| SharedString::from(reason.text_in(lang).to_owned()))
                }
            },
            None => [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
                SharedString::from(ShellError::UnknownCommand(id.to_owned().into()).text_in(lang))
            }),
        };
        Some(reason)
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
    /// previous need two entries in the strip and an active one to move from.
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
    /// registration order, then the shell's four. The key of each row is the one the
    /// registered key table shows for its command in the main window (`hbs_shell.md` KEY-C 5),
    /// computed when the table came.
    fn palette_rows(&self, cx: &App) -> Vec<PaletteRow> {
        let language = self.appearance.read(cx).snapshot().language;
        let registered = self.commands.iter().enumerate().map(|(index, command)| {
            let reason = unavailable(self.availability(Target::Registered(index), cx));
            // The key shows also on a disabled row: the palette is where keys are learned
            // (`ux.md` 2.1.2, FR-UXA-27, FR-UXB-29).
            let hint = self.shown_keys.get(&command.id).cloned();
            PaletteRow {
                language,
                id: command.id.clone(),
                title: command.titles.map_or_else(
                    || command.title.clone(),
                    |(en, ko)| language.label(en, ko).into(),
                ),
                other_title: command
                    .titles
                    .map(|(en, ko)| SharedString::new_static(language.select(ko, en))),
                description: command.description.clone(),
                hint,
                reason,
            }
        });
        let shell = SHELL_ORDER
            .into_iter()
            .zip(SHELL_COMMANDS)
            .map(|(command, (id, title))| PaletteRow {
                language,
                id: SharedString::new_static(id),
                title: SharedString::new_static(title.text(language)),
                other_title: Some(SharedString::new_static(
                    language.select(title.korean, title.english),
                )),
                description: None,
                hint: self.shown_keys.get(id).cloned(),
                reason: unavailable(self.availability(Target::Shell(command), cx)),
            });
        registered.chain(shell).collect()
    }

    fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.palette_rows(cx);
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
        let rows = self.palette_rows(cx);
        let rows: std::collections::HashMap<_, _> =
            rows.iter().map(|r| (r.id.as_ref(), r)).collect();
        fn make_entry(
            item: &super::MenuItem,
            rows: &std::collections::HashMap<&str, &PaletteRow>,
        ) -> hbs_ui::menu::MenuEntry {
            let row = item.command.as_ref().and_then(|id| rows.get(id.as_ref()));
            let en = item.english.clone();
            let mut entry = hbs_ui::menu::MenuEntry::new(item.label.clone())
                .with_separator_after(item.separator_after)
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

    /// The palette's rows anew while it is shown (a new key table); nothing else.
    pub(super) fn rebuild_open_palette(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.rebuild_palette(window, cx)
    }

    fn rebuild_palette(&mut self, _window: &Window, cx: &mut Context<Self>) {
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
            other_title: None,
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
        for (command, (id, _)) in SHELL_ORDER.into_iter().zip(SHELL_COMMANDS) {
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

    /// Contract change UXR-C2 (`ux.md` 2.1.2 「팔레트 순서」): the head matches before the part
    /// matches, each in registration order at an equal start. Catches the order of before (the
    /// registration order of every contiguous match, a part match before a later head match).
    #[test]
    fn contiguous_matches_are_ordered_by_grade_and_scattered_matches_fill_an_empty_search() {
        let rows = [
            row("scattered", "R e s u l t n"),
            row("long", "Run: Start simulation run"),
            row("inner", "Rerun last"),
            row("short", "Run: Stop"),
        ];
        let items = palette_items(&rows, "run");
        assert_eq!(ids(&items), ["long", "short", "inner"]);
        assert_eq!(only_range(&items[0]), 0..3);
        assert_eq!(only_range(&items[1]), 0..3);
        assert_eq!(only_range(&items[2]), 2..5);
        let scattered = palette_items(&rows, "rsutn");
        assert_eq!(ids(&scattered), ["scattered", "long"]);
        assert!(scattered[0].matches.len() > 1);
        assert!(palette_items(&rows, "xyz").is_empty());
    }

    /// Contract change UXR-C2 (`ux.md` 2.1.2 「두 언어의 제목」, ACC-7.38): in a Korean window an
    /// English query finds the command by its English title, shown after the Korean one with the
    /// match marked there; the grade is the better title's, and at an equal grade the row the
    /// window's title matched comes first; a word-head match comes before a part match and an
    /// earlier first match before a later one. Catches matching the window's title only, a row of
    /// the other title with no title shown or marked, the other title's row taking a tie, and the
    /// start of the first match left out of the order.
    #[test]
    fn a_query_finds_a_command_by_either_languages_title_in_the_contracts_order() {
        let mut rerun = row("rerun", "실행: 마지막 실행 다시");
        rerun.other_title = Some("Run: Rerun last".into());
        let mut start = row("start", "실행: 실행 시작");
        start.other_title = Some("Run: Start run".into());
        let mut korean = row("korean", "Run 표");
        korean.other_title = Some("Grid".into());
        let mut late = row("late", "보기: 결과 보기");
        late.other_title = Some("View: Show results".into());
        let items = palette_items(&[rerun, start, korean, late.clone()], "run");
        // `Run 표` heads with the window's title; the two English heads tie, in registration
        // order after it.
        assert_eq!(ids(&items), ["korean", "rerun", "start"]);
        assert_eq!(items[0].label.as_ref(), "Run 표");
        assert_eq!(only_range(&items[0]), 0..3);
        assert_eq!(
            items[1].label.as_ref(),
            "실행: 마지막 실행 다시 · Run: Rerun last"
        );
        let range = only_range(&items[1]);
        assert_eq!(&items[1].label[range], "Run");
        // A word head (`Show` after a blank) before a part, an earlier start before a later.
        let mut shown = row("shown", "보기: 표시");
        shown.other_title = Some("View: Shows".into());
        let items = palette_items(&[late, shown], "show");
        assert_eq!(ids(&items), ["late", "shown"]);
        let mut early = row("early", "가: 나");
        early.other_title = Some("Ab show".into());
        let mut later = row("later", "다: 라");
        later.other_title = Some("Abcdef show".into());
        let items = palette_items(&[later, early], "show");
        assert_eq!(ids(&items), ["early", "later"]);
    }

    use super::super::CenterItem;
    use crate::{DocumentTab, LayoutState, Panel, PreparedLayout, Rect, Region, Registry, TabId};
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

    /// A shell with the two center panels `one` and `two` whose restored state names
    /// `active` as the active center panel.
    fn two_panels(
        cx: &mut TestAppContext,
        active: Option<&'static str>,
    ) -> (Entity<Shell>, VisualTestContext) {
        cx.update(|cx| {
            crate::keymap::bind_test_keys(cx);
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
                    .palette_rows(cx)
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
    fn restoring_a_missing_panel_selects_the_first_and_offers_both_tab_commands(
        cx: &mut TestAppContext,
    ) {
        let (shell, mut cx) = two_panels(cx, Some("missing"));
        assert_eq!(
            cx.update(|_, cx| shell.read(cx).active_item()),
            Some(super::super::CenterItem::Panel(0))
        );
        assert_eq!(
            cx.update(
                |_, cx| shell.read(cx).state().regions[Region::Center.index()]
                    .active_panel
                    .clone()
            ),
            Some("one".to_owned())
        );
        assert_eq!(cx.update(|_, cx| shell.read(cx).strip_len()), 2);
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
        // Opening a document still leaves both entries reachable.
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
