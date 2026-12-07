//! The view's buttons as actions the palette can ask for (FR-GAP-17): each one's reason for not
//! running now is the reason its button is drawn off with, and running it is what a press does.
use super::playback::Walk;
use super::*;
use crate::RecordAction;
use hbs_runs::debug::{DebugCommand, RecordedPosition};
use hbs_ui::UiPhrase;

/// No record is selected: there is nothing to delete or walk.
pub(super) const NO_RECORD: UiPhrase = UiPhrase::new("no record selected", "고른 기록 없음");
/// The selected record has no position to walk from (no record walk was read).
pub(super) const NO_POSITION: UiPhrase =
    UiPhrase::new("no record position selected", "고른 기록 위치 없음");
/// A walk step is being worked out off the foreground.
pub(super) const MOVING: UiPhrase =
    UiPhrase::new("locating record position", "기록 위치를 찾는 중");
/// The walk stands at the record's end.
const AT_END: UiPhrase = UiPhrase::new("end of record", "기록 끝");
/// The walk stands at the record's start (FX-RES).
pub(super) const AT_START: UiPhrase = UiPhrase::new("start of record", "기록 처음");
/// The position is no source line (the run's start or end, the safe sequence).
const NO_SOURCE_LINE: UiPhrase = UiPhrase::new(
    "no source line at the selected record position",
    "고른 기록 위치에 원본 줄 없음",
);
/// A deletion's confirmation is being made or is open.
const CONFIRMING: UiPhrase = UiPhrase::new("awaiting deletion confirmation", "삭제 확인 중");
/// The chosen record's rows are still being made (a message, ux 3).
pub(super) const SEARCHING: UiPhrase = UiPhrase::new("searching", "찾는 중");
/// An export of a record is under way (FX-RES).
const EXPORTING: UiPhrase = UiPhrase::new("exporting a record", "기록을 내보내는 중");

impl RecordAction {
    /// The walk's command of a walk action; `None` for the others.
    pub(super) fn command(self) -> Option<DebugCommand> {
        Some(match self {
            Self::Continue => DebugCommand::Continue,
            Self::StepOver => DebugCommand::StepOver,
            Self::StepIn => DebugCommand::StepIn,
            Self::StepOut => DebugCommand::StepOut,
            Self::End => DebugCommand::Stop,
            _ => return None,
        })
    }
    /// The place of the action's button focus among the view's ([`RecordAction::ALL`]).
    pub(super) fn slot(self) -> usize {
        Self::ALL
            .iter()
            .position(|action| *action == self)
            .unwrap_or_default()
    }
}

impl ResultsView {
    /// Why `action` cannot run now, in both languages; `None` while it can. The palette's row
    /// and the action's button give the same reason (FR-GAP-17, `ux.md` 3: off, with why).
    pub fn action_reason(&self, action: RecordAction) -> Option<UiPhrase> {
        match action {
            RecordAction::Remove => return self.removal_reason(),
            RecordAction::FailuresOnly
            | RecordAction::PreviousFailure
            | RecordAction::NextFailure => {
                if self.record.is_none() {
                    return Some(NO_RECORD);
                }
                if self.rows_data.shown.is_none() {
                    return Some(SEARCHING);
                }
                return match action {
                    RecordAction::NextFailure => self.failure_target(true).err(),
                    RecordAction::PreviousFailure => self.failure_target(false).err(),
                    _ => None,
                };
            }
            RecordAction::ExportJunit | RecordAction::ExportCsv | RecordAction::ExportLines => {
                return self.export_reason(self.wanted.as_ref().and(self.record.as_deref()));
            }
            _ => {}
        }
        let Some(position) = self.frame.position.as_ref() else {
            return Some(if self.record.is_none() {
                NO_RECORD
            } else {
                NO_POSITION
            });
        };
        if self.moving {
            return Some(MOVING);
        }
        match action {
            RecordAction::SourceLine => position.step.is_none().then_some(NO_SOURCE_LINE),
            RecordAction::Start | RecordAction::StepBack => self
                .cursor
                .as_ref()
                .is_none_or(|walk| walk.index() == 0)
                .then_some(AT_START),
            _ => (position.position == RecordedPosition::End).then_some(AT_END),
        }
    }
    /// Why an export of `record` cannot run now, in both languages; `None` while it can. The one
    /// judgment of the view's three exports (FX-RES, FX-MEAS2), given the record to export: the
    /// buttons give it the selected record, and the AI operation `export_record` the record it
    /// names (contract 59, J7), whatever record is selected. No record: `고른 기록 없음`. While an
    /// export of this view is under way (its warning, path window, writing or replace question):
    /// `기록을 내보내는 중`. A record that did not end is exported, and its export says so
    /// (BB-FG): it is no reason.
    pub fn export_reason(&self, record: Option<&RunResults>) -> Option<UiPhrase> {
        if record.is_none() {
            return Some(NO_RECORD);
        }
        self.export.is_some().then_some(EXPORTING)
    }
    /// Why the deletion cannot run now: the marked records' when rows are marked, else the
    /// selected record's.
    fn removal_reason(&self) -> Option<UiPhrase> {
        if self.selecting_removal || self.removal.is_some() || self.removals.is_some() {
            return Some(CONFIRMING);
        }
        if self.marked.is_empty() && self.wanted.is_none() {
            return Some(NO_RECORD);
        }
        None
    }
    /// Does what the button of `action` does. While it cannot run, nothing happens and the
    /// error says why, as the palette's row does.
    pub fn perform(
        &mut self,
        action: RecordAction,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        if let Some(reason) = self.action_reason(action) {
            return Err(ResultsViewError::Unavailable(crate::said(|lang| {
                reason.text(lang).to_owned()
            })));
        }
        if let Some(command) = action.command() {
            return self.record_command(command, cx);
        }
        match action {
            RecordAction::SourceLine => self.follow_position(cx),
            RecordAction::Start => self.walk_record(Walk::Start, cx),
            RecordAction::StepBack => self.walk_record(Walk::Back, cx),
            RecordAction::FailuresOnly => {
                self.toggle_failures_only(cx);
                Ok(())
            }
            RecordAction::NextFailure => self.go_to_failure(true, cx),
            RecordAction::PreviousFailure => self.go_to_failure(false, cx),
            RecordAction::ExportJunit => self.ask_export(hbs_runs::ExportFormat::Junit, cx),
            RecordAction::ExportCsv => self.ask_export(hbs_runs::ExportFormat::Csv, cx),
            RecordAction::ExportLines => self.ask_export(hbs_runs::ExportKind::Lines, cx),
            _ => self.ask_removal(cx),
        }
    }
    /// The reason of [`Self::action_reason`] as the off button shows it, in the view's language.
    pub(super) fn button_reason(&self, action: RecordAction) -> Option<gpui::SharedString> {
        let lang = self.language;
        self.action_reason(action).map(|reason| {
            let reason = reason.text(lang);
            hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})").into()
        })
    }
    /// The button of `action` with `label` and `id`, drawn off with its reason, doing what
    /// [`Self::perform`] does.
    pub(super) fn action_button(
        &self,
        action: RecordAction,
        id: &'static str,
        label: impl Into<gpui::SharedString>,
        cx: &mut Context<Self>,
    ) -> hbs_ui::Button {
        let view = cx.weak_entity();
        let generation = self.generation;
        hbs_ui::Button::new(
            id,
            label,
            &self.actions[action.slot()],
            self.appearance.clone(),
        )
        .disabled_reason(self.button_reason(action))
        .on_activate(move |_, cx| {
            let _ = view.update(cx, |v, cx| {
                if v.generation == generation
                    && let Err(e) = v.perform(action, cx)
                {
                    v.notice(|lang| e.text_in(lang), cx);
                }
            });
        })
    }
}

/// The items of a history row's context menu (package UXR-TEST, `ux.md` 2.1.3 [출발점]): the
/// record's selection, then the actions the panel already has for the selected record, the
/// three exports and the deletion (its confirmation as ever).
const HISTORY_MENU: [Option<RecordAction>; 5] = [
    None,
    Some(RecordAction::ExportJunit),
    Some(RecordAction::ExportCsv),
    Some(RecordAction::ExportLines),
    Some(RecordAction::Remove),
];

impl ResultsView {
    /// The labels of a history row's context menu in the window's language, with the reason of
    /// each item that is off now: the reasons of the panel's own buttons.
    pub fn history_menu_labels(&self) -> Vec<(gpui::SharedString, Option<gpui::SharedString>)> {
        let lang = self.language;
        HISTORY_MENU
            .iter()
            .map(|action| match action {
                None => (lang.label("Select record", "기록 고르기").into(), None),
                Some(RecordAction::Remove) => (
                    self.removal_label(),
                    self.button_reason(RecordAction::Remove),
                ),
                Some(action) => {
                    let label = self
                        .more_actions()
                        .into_iter()
                        .find(|(a, _)| a == action)
                        .map(|(_, label)| label)
                        .unwrap_or_default();
                    (label, self.button_reason(*action))
                }
            })
            .collect()
    }

    /// Opens the context menu of the history row a person asked it for (the tree selected it,
    /// which opens its record as a press does).
    pub(super) fn open_history_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entries = self
            .history_menu_labels()
            .into_iter()
            .map(|(label, off)| {
                let entry = hbs_ui::menu::MenuEntry::new(label);
                match off {
                    Some(reason) => entry.clone().disabled(reason).unwrap_or(entry),
                    None => entry,
                }
            })
            .collect();
        self.history
            .update(cx, |tree, cx| tree.open_menu(entries, window, cx));
    }

    /// The item `index` of a history row's menu: what its button does, when it can now.
    pub fn history_menu_chosen(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(Some(action)) = HISTORY_MENU.get(index).copied() else {
            return;
        };
        if let Err(error) = self.perform(action, cx) {
            self.notice(|lang| error.text_in(lang), cx);
        }
    }
}

/// The words of `여기서 기록 걷기` (contract change UXR-C4, `ux.md` 7.2, glossary 9).
pub(crate) const WALK_FROM_HERE: UiPhrase =
    UiPhrase::new("Walk the record from here", "여기서 기록 걷기");

impl ResultsView {
    /// The labels of a record row's context menu in the window's language, with the reason of
    /// each item that is off now (package UXR-W3K, `ux.md` 7.2 「판정 행에서 연다」): `여기서 기록
    /// 걷기`, off with why the selected row cannot open the walk.
    pub fn row_menu_labels(&self) -> Vec<(gpui::SharedString, Option<gpui::SharedString>)> {
        let lang = self.language;
        let off = self.walk_from_reason().map(|reason| {
            let reason = reason.text(lang);
            hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})").into()
        });
        vec![(WALK_FROM_HERE.text(lang).into(), off)]
    }

    /// Opens the context menu of the record row a person asked it for (the tree selected it).
    pub(super) fn open_row_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entries = self
            .row_menu_labels()
            .into_iter()
            .map(|(label, off)| {
                let entry = hbs_ui::menu::MenuEntry::new(label);
                match off {
                    Some(reason) => entry.clone().disabled(reason).unwrap_or(entry),
                    None => entry,
                }
            })
            .collect();
        self.rows
            .update(cx, |tree, cx| tree.open_menu(entries, window, cx));
    }

    /// The item `index` of a record row's menu: `여기서 기록 걷기` when it can now.
    pub fn row_menu_chosen(&mut self, index: usize, cx: &mut Context<Self>) {
        if index != 0 {
            return;
        }
        if let Err(error) = self.walk_from_selected(cx) {
            self.notice(|lang| error.text_in(lang), cx);
        }
    }
}
