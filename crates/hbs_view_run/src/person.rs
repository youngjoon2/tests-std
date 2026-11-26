//! FX-ASK2 (ADR 0043, design 6.6): the person line the engine of the run asks its person, in the
//! run panel. The question or the instruction as the run shows it, its file and line, the time
//! left of its limit in real time, and the answers the person gives (`예`, `아니오` to an `ask`,
//! `확인` to an `operator`). Only the person's press answers; the runs model answers `timeout`
//! at the limit by itself.
use crate::{ActionState, RunPanel, RunPanelError, launch::error, panel::button_text};
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div};
use hbs_runs::{Known, PersonLine, PersonReply, PersonWait, RunId, RunView};
use hbs_ui::{Button, icons::Icon};
use std::{sync::Arc, time::Duration};

/// What the run panel shows of the person line asked now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonFrame {
    pub id: RunId,
    /// The asking the panel drew: its press answers this asking alone.
    pub token: u64,
    /// `사람의 답을 기다림 · 질문` / `Awaiting operator answer · Question`.
    pub heading: SharedString,
    /// The question or the instruction as the run shows it.
    pub text: SharedString,
    /// `<file> · 줄 <n>` / `<file> · Line <n>`.
    pub place: SharedString,
    /// What is left of the limit in real time, made from the model's clock.
    pub remaining: SharedString,
    /// The answers, each with its words and whether it can be pressed now.
    pub answers: Arc<[(PersonReply, SharedString, ActionState)]>,
}

/// The heading of the question: the panel's label for a person's answer awaited, and the kind of
/// the line. A line kind this version does not know keeps its spelling.
fn heading(lang: hbs_ui::UiLanguage, wait: &PersonWait) -> String {
    let kind = match &wait.asked.line {
        Known::Known(PersonLine::Ask) => lang.label("Question", "질문").to_owned(),
        Known::Known(PersonLine::Operator) => lang.label("Instruction", "지시").to_owned(),
        Known::Unrecognized(spelling) => format!(
            "{} {spelling}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
    };
    hbs_ui::ui_format!(
        lang,
        "Awaiting operator answer · {kind}",
        "사람의 답을 기다림 · {kind}"
    )
}

/// The time left of a person's wait, in whole seconds rounded up, measured in real time.
pub(crate) fn remaining(lang: hbs_ui::UiLanguage, left: Duration) -> SharedString {
    let seconds = left.as_secs() + u64::from(left.subsec_nanos() != 0);
    hbs_ui::ui_format!(
        lang,
        "About {seconds} s left · Real time",
        "남은 시간 약 {seconds}초 · 실제 시간"
    )
    .into()
}

pub(crate) fn frame(
    lang: hbs_ui::UiLanguage,
    run: &RunView,
    now: std::time::Instant,
) -> Option<PersonFrame> {
    let wait = run.person.as_ref()?;
    let answers = wait
        .answers()
        .iter()
        .map(|answer| {
            let words = hbs_runs::person_answer_text_in(crate::model_language(lang), *answer);
            let state = if wait.answering.is_some() {
                ActionState::Unavailable(crate::panel::AWAITING_ENGINE.text(lang).into())
            } else {
                ActionState::Enabled
            };
            (*answer, SharedString::from(words), state)
        })
        .collect();
    Some(PersonFrame {
        id: run.id,
        token: wait.asked.token,
        heading: heading(lang, wait).into(),
        text: wait.asked.text.clone().into(),
        place: crate::line_place(lang, &run.request, &wait.asked.step).into(),
        remaining: remaining(lang, wait.left(now)),
        answers,
    })
}

/// The id of the button of an answer.
fn button_id(answer: PersonReply) -> &'static str {
    match answer {
        PersonReply::Yes => "person-yes",
        PersonReply::No => "person-no",
        PersonReply::Confirmed => "person-confirm",
        PersonReply::NoOperator => "person-none",
        PersonReply::Timeout => "person-timeout",
    }
}

impl RunPanel {
    /// The person line asked now, as the panel shows it; `None` when the run asks none.
    pub fn person(&self) -> Option<PersonFrame> {
        self.person.clone()
    }

    /// The person's answer to the asking the panel shows, as its button sends it.
    pub fn answer_person(
        &mut self,
        answer: PersonReply,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let frame = self.person.as_ref().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("No question awaits an answer", "답을 기다리는 물음 없음")
            }))
        })?;
        let (id, token) = (frame.id, frame.token);
        match frame.answers.iter().find(|(a, _, _)| *a == answer) {
            Some((_, _, ActionState::Enabled)) => {}
            Some((_, _, ActionState::Unavailable(reason))) => {
                return Err(error(hbs_schema::language::LocalizedText::same(
                    reason.to_string(),
                )));
            }
            None => {
                return Err(error(crate::words(|lang| {
                    lang.label("The line does not take this answer", "이 줄이 받지 않는 답")
                })));
            }
        }
        self.services
            .runs()
            .update(cx, |runs, cx| runs.answer_person(id, token, answer, cx))
            .map_err(|e| {
                error(crate::words(|lang| {
                    e.reason_in(crate::model_language(lang))
                }))
            })
    }

    /// The time left of the question, made again now on the model's clock, and the next
    /// refresh in at most a second while time is left.
    pub(super) fn refresh_person(&mut self, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        self.person_tick = None;
        let Some(wait) = self
            .snapshot
            .current
            .as_ref()
            .and_then(|r| r.person.clone())
        else {
            return;
        };
        let now = cx.background_executor().now();
        let left = wait.left(now);
        if let Some(frame) = &mut self.person {
            frame.remaining = remaining(lang, left);
        }
        let delay = left.min(Duration::from_secs(1));
        if !delay.is_zero() {
            self.person_tick = Some(cx.spawn(async move |view, cx| {
                cx.background_executor().timer(delay).await;
                let _ = view.update(cx, |v, cx| {
                    v.refresh_person(cx);
                    cx.notify();
                });
            }));
        }
    }

    pub(super) fn person_area(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let lang = self.appearance.read(cx).snapshot().language;
        let frame = self.person.as_ref()?;
        let mut buttons = div().flex().flex_wrap();
        for (i, (answer, words, state)) in frame.answers.iter().enumerate() {
            let answer = *answer;
            let this = cx.weak_entity();
            buttons = buttons.child(
                Button::new(
                    button_id(answer),
                    button_text(lang, words, Some(state)),
                    &self.person_focus[i.min(self.person_focus.len() - 1)],
                    self.appearance.clone(),
                )
                .disabled(state != &ActionState::Enabled)
                .on_activate(move |_, cx| {
                    let _ = this.update(cx, |v, cx| {
                        if let Err(e) = v.answer_person(answer, cx) {
                            v.notice(crate::words(|lang| e.text(lang)), cx);
                        }
                    });
                }),
            );
        }
        Some(
            div()
                .flex()
                .flex_col()
                // Awaiting a person is a state of the run: icon and words (ux.md 3).
                .child(crate::label(
                    lang,
                    frame.heading.clone(),
                    Icon::Warning,
                    &self.appearance,
                ))
                .child(frame.text.clone())
                .child(frame.place.clone())
                .child(crate::label(
                    lang,
                    frame.remaining.clone(),
                    Icon::Info,
                    &self.appearance,
                ))
                .child(buttons)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_time_left_is_whole_seconds_rounded_up_in_real_time() {
        use hbs_ui::UiLanguage::{English, Korean};
        assert_eq!(
            remaining(Korean, Duration::from_millis(59_001)),
            "남은 시간 약 60초 · 실제 시간"
        );
        assert_eq!(
            remaining(English, Duration::from_secs(60)),
            "About 60 s left · Real time"
        );
        assert_eq!(
            remaining(Korean, Duration::ZERO),
            "남은 시간 약 0초 · 실제 시간"
        );
    }
}
