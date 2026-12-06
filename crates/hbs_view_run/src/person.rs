//! FX-ASK2 (ADR 0043, design 6.6): the person line the engine of the run asks its person, in the
//! run panel. The question or the instruction as the run shows it, its file and line, the time
//! left of its limit in real time, and the answers the person gives (`예`, `아니요` to an `ask`,
//! `확인` to an `operator`). Only the person's press answers; the runs model answers `timeout`
//! at the limit by itself.
//!
//! FX-ASK3: once the engine no longer asks, a line that ended without the person's answer shows
//! how it ended (`질문 · 운영자 응답 시간 넘김`) until the engine asks again or the run ends.
use crate::{ActionState, RunPanel, RunPanelError, launch::error, panel::button_text};
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div};
use hbs_runs::{
    Known, PersonAsked, PersonEnd, PersonLine, PersonReply, PersonWait, RunId, RunView,
};
use hbs_schema::ClockName;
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
    /// `<file> · <n>줄` / `<file> · Line <n>`.
    pub place: SharedString,
    /// What is left of the limit in real time, made from the model's clock.
    pub remaining: SharedString,
    /// The answers, each with its words and whether it can be pressed now.
    pub answers: Arc<[(PersonReply, SharedString, ActionState)]>,
}

/// FX-ASK3: a line of the run that ended without the person's answer, as the panel shows it while
/// the engine asks nothing: the kind of the line and how it ended, its text and its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonEndFrame {
    pub id: RunId,
    pub token: u64,
    /// `질문 · 운영자 응답 시간 넘김` / `Question · Operator did not answer in time`.
    pub heading: SharedString,
    pub text: SharedString,
    /// `<file> · <n>줄` / `<file> · Line <n>`.
    pub place: SharedString,
}

/// The kind of a person line: a screen label. A line kind this version does not know keeps its
/// spelling.
fn kind(lang: hbs_ui::UiLanguage, asked: &PersonAsked) -> String {
    match &asked.line {
        Known::Known(PersonLine::Ask) => lang.label("Question", "질문").to_owned(),
        Known::Known(PersonLine::Operator) => lang.label("Instruction", "지시").to_owned(),
        Known::Unrecognized(spelling) => format!(
            "{} {spelling}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
    }
}

/// The heading of the question: the panel's label for a person's answer awaited, and the kind of
/// the line.
fn heading(lang: hbs_ui::UiLanguage, wait: &PersonWait) -> String {
    let kind = kind(lang, &wait.asked);
    hbs_ui::ui_format!(
        lang,
        "Awaiting operator answer · {kind}",
        "사람의 답을 기다림 · {kind}"
    )
}

/// The time left of a person's wait, in whole seconds rounded up, measured in real time on the
/// model's clock: the PC's monotonic counter, whose clock name is the engine's (ux 3: `엔진`, the
/// clock a bench run's engine runs on; a simulated run's virtual clock stands while a person
/// answers). `None`: the model measures no limit (FX-ASK3 F3), and the line says so.
pub(crate) fn remaining(lang: hbs_ui::UiLanguage, left: Option<Duration>) -> SharedString {
    let clock = crate::debug_controls::clock_text(lang, &Known::Known(ClockName::Engine));
    match left {
        Some(left) => {
            let seconds = left.as_secs() + u64::from(left.subsec_nanos() != 0);
            hbs_ui::ui_format!(
                lang,
                "About {seconds} s left · {clock} clock",
                "남은 시간 약 {seconds}초 · {clock} 시계"
            )
        }
        None => lang
            .label(
                "Time left · Unavailable (limit cannot be measured)",
                "남은 시간 · 쓸 수 없음(한계를 잴 수 없음)",
            )
            .to_owned(),
    }
    .into()
}

/// The end of the line that ended without the person's answer, while no question stands.
pub(crate) fn end_frame(lang: hbs_ui::UiLanguage, run: &RunView) -> Option<PersonEndFrame> {
    if run.person.is_some() {
        return None;
    }
    let end: &PersonEnd = run.person_end.as_ref()?;
    let how = match &end.answer {
        Known::Known(answer) => {
            hbs_runs::person_answer_text_in(crate::model_language(lang), *answer).to_owned()
        }
        Known::Unrecognized(spelling) => format!(
            "{} {spelling}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
    };
    Some(PersonEndFrame {
        id: run.id,
        token: end.asked.token,
        heading: format!("{} · {how}", kind(lang, &end.asked)).into(),
        text: end.asked.text.clone().into(),
        place: crate::line_place(lang, &run.request, &end.asked.step).into(),
    })
}

/// Why an answer is off: the answer sent awaits the engine's reply. [`frame`] gives no other
/// reason, and the panel's refusal of an answer says this one in both languages.
const ANSWER_OFF: hbs_ui::UiPhrase = crate::panel::AWAITING_ENGINE;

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
                ActionState::Unavailable(ANSWER_OFF.text(lang).into())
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

    /// FX-ASK3: how the last line ended without the person's answer, as the panel shows it while
    /// the run asks nothing; `None` when no such end stands.
    pub fn person_end(&self) -> Option<PersonEndFrame> {
        self.person_end.clone()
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
            // The one reason [`frame`] gives an answer that is off, in both languages.
            Some((_, _, ActionState::Unavailable(_))) => {
                return Err(error(crate::words(|lang| ANSWER_OFF.text(lang))));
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
        // No limit measured, no refresh: the line says so and stays.
        let delay = left.map_or(Duration::ZERO, |left| left.min(Duration::from_secs(1)));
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
        let Some(frame) = self.person.as_ref() else {
            // The line's end without the person's answer: the fixed word of how it ended (ux 3,
            // `운영자 응답 시간 넘김`), its text and its place, without answers.
            let end = self.person_end.as_ref()?;
            return Some(
                div()
                    .flex()
                    .flex_col()
                    .child(crate::label(
                        lang,
                        end.heading.clone(),
                        Icon::Warning,
                        &self.appearance,
                    ))
                    .child(end.text.clone())
                    .child(end.place.clone())
                    .into_any_element(),
            );
        };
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
                // `사람의 답을 기다림` is a screen label of the panel, not a state word: the run's
                // state is `실행 중` (FX-ASK2 fix round, FX-ASK3 C3). An info icon beside it.
                .child(crate::label(
                    lang,
                    frame.heading.clone(),
                    Icon::Info,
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
    /// The time left in whole seconds rounded up, with ux 3's name of the clock it is measured
    /// on (FX-ASK3 C3), and the line of a limit not measured (F3). The slips: a rounding down
    /// (`59초`), a clock name outside ux 3 (`실제 시간`), a limit not measured shown as `0초`.
    #[test]
    fn the_time_left_is_whole_seconds_rounded_up_on_the_engine_clock() {
        use hbs_ui::UiLanguage::{English, Korean};
        assert_eq!(
            remaining(Korean, Some(Duration::from_millis(59_001))),
            "남은 시간 약 60초 · 엔진 시계"
        );
        assert_eq!(
            remaining(English, Some(Duration::from_secs(60))),
            "About 60 s left · Engine clock"
        );
        assert_eq!(
            remaining(Korean, Some(Duration::ZERO)),
            "남은 시간 약 0초 · 엔진 시계"
        );
        assert_eq!(
            remaining(Korean, None),
            "남은 시간 · 쓸 수 없음(한계를 잴 수 없음)"
        );
        assert_eq!(
            remaining(English, None),
            "Time left · Unavailable (limit cannot be measured)"
        );
    }
}
