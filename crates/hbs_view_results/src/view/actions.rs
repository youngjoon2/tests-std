//! The view's buttons as actions the palette can ask for (FR-GAP-17): each one's reason for not
//! running now is the reason its button is drawn off with, and running it is what a press does.
use super::*;
use crate::RecordAction;
use hbs_runs::debug::{DebugCommand, RecordedPosition};
use hbs_ui::UiPhrase;

/// No record is selected: there is nothing to delete or walk.
const NO_RECORD: UiPhrase = UiPhrase::new("No record selected", "고른 기록 없음");
/// The selected record has no position to walk from (no record walk was read).
const NO_POSITION: UiPhrase = UiPhrase::new("No record position selected", "고른 기록 위치 없음");
/// A walk step is being worked out off the foreground.
const MOVING: UiPhrase = UiPhrase::new("Locating record position", "기록 위치를 찾는 중");
/// The walk stands at the record's end.
const AT_END: UiPhrase = UiPhrase::new("End of record", "기록 끝");
/// The position is no source line (the run's start or end, the safe sequence).
const NO_SOURCE_LINE: UiPhrase = UiPhrase::new(
    "No source line at the selected record position",
    "고른 기록 위치에 원본 줄 없음",
);
/// A deletion's confirmation is being made or is open.
const CONFIRMING: UiPhrase = UiPhrase::new("Awaiting deletion confirmation", "삭제 확인 중");

impl RecordAction {
    /// The walk's command of a walk action; `None` for the deletion and the source line.
    pub(super) fn command(self) -> Option<DebugCommand> {
        Some(match self {
            Self::Continue => DebugCommand::Continue,
            Self::StepOver => DebugCommand::StepOver,
            Self::StepIn => DebugCommand::StepIn,
            Self::StepOut => DebugCommand::StepOut,
            Self::End => DebugCommand::Stop,
            Self::Remove | Self::SourceLine => return None,
        })
    }
}

impl ResultsView {
    /// Why `action` cannot run now, in both languages; `None` while it can. The palette's row
    /// and the action's button give the same reason (FR-GAP-17, `ux.md` 3: off, with why).
    pub fn action_reason(&self, action: RecordAction) -> Option<UiPhrase> {
        if action == RecordAction::Remove {
            if self.wanted.is_none() {
                return Some(NO_RECORD);
            }
            return (self.selecting_removal || self.removal.is_some()).then_some(CONFIRMING);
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
        if action == RecordAction::SourceLine {
            return position.step.is_none().then_some(NO_SOURCE_LINE);
        }
        (position.position == RecordedPosition::End).then_some(AT_END)
    }
    /// Does what the button of `action` does. While it cannot run, nothing happens and the
    /// error says why, as the palette's row does.
    pub fn perform(
        &mut self,
        action: RecordAction,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        if let Some(reason) = self.action_reason(action) {
            return Err(ResultsViewError::Unavailable(
                reason.text(self.language).into(),
            ));
        }
        match (action, action.command()) {
            (_, Some(command)) => self.record_command(command, cx),
            (RecordAction::SourceLine, None) => self.follow_position(cx),
            (_, None) => self.ask_removal(cx),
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
}
