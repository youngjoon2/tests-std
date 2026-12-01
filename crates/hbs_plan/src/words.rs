//! The plan's words on the screens (package FU3-PLAN; `hbs_plan.md` 「계획의 낱말」): the length
//! of a part, an interval from its anchor, a window from the line it stands under and the hatched
//! part from an action's command to its response, each in the chunks a line may break between.
//!
//! The steps view and the diagram draw these chunks as they are. They do not cut a text of the
//! plan back into pieces by its commas or its unit words (`spec/ux.md` 6: a number with its unit
//! and a state with its reason break as one). This is the one place these words are made
//! (package FU3-KIT K1): the run view and the assembly take [`POSITION`] and [`RELATIVE`] from
//! here too, through `hbs_workspace::plan_words`.

use hbs_schema::language::{Language, Phrase, StatusWord};

use crate::node::WindowAnchor;
use crate::projection::{Length, LengthUnknown};

/// Words in the chunks a line may break between. A line breaks between two chunks and never
/// inside one; a separator (` ·`) and a mark (`,`, `:`) end the chunk before them, so that no
/// line starts with one. The text is the chunks with one space between them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    chunks: Vec<String>,
}

impl Words {
    pub fn new() -> Self {
        Self::default()
    }
    /// These words and `chunk`, one piece a line does not break (a length, a state with its
    /// reason, a name).
    pub fn word(mut self, chunk: impl Into<String>) -> Self {
        self.chunks.push(chunk.into());
        self
    }
    /// These words and the words of the literal `phrase`: a line may break at each of its
    /// spaces. A phrase holds no number with its unit and no state with its reason.
    pub fn phrase(mut self, phrase: &'static str) -> Self {
        self.chunks.extend(
            phrase
                .split(' ')
                .filter(|w| !w.is_empty())
                .map(str::to_owned),
        );
        self
    }
    /// These words with `mark` after their last chunk, in it.
    pub fn mark(mut self, mark: &'static str) -> Self {
        if let Some(last) = self.chunks.last_mut() {
            last.push_str(mark);
        }
        self
    }
    /// These words with the separator ` ·` after their last chunk.
    pub fn then(self) -> Self {
        self.mark(" ·")
    }
    /// These words, the separator and `other`; `other` alone when these are empty.
    pub fn and(self, other: Words) -> Self {
        let mut words = self.then();
        words.chunks.extend(other.chunks);
        words
    }
    pub fn chunks(&self) -> &[String] {
        &self.chunks
    }
    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }
    /// The chunks with one space between them.
    pub fn text(&self) -> String {
        self.chunks.join(" ")
    }
}

/// The position word of every plan interval, `계획` / `Plan`: the declared pair of `ux.md` 3
/// (decision 51).
pub const POSITION: StatusWord = StatusWord::Plan;
/// The clock name of every plan interval, counted from its anchor (`ux.md` 3, decision 51).
pub const RELATIVE: Phrase = Phrase::new("Relative", "상대");
/// The part of a window under an action from the command to the response, which the plan does
/// not know (design 6.5): the words of its hatching.
pub const COMMAND_TO_RESPONSE: Phrase = Phrase::new("Command to response", "지령부터 응답까지");
/// The name of the hatching that draws [`COMMAND_TO_RESPONSE`].
pub const HATCHED: Phrase = Phrase::new("Hatched", "빗금");

/// The plan's words for a length: a known length in its largest whole unit, an unknown one as
/// `모름(이유)`. It is never zero for an unknown length.
pub fn length(value: Length, lang: Language) -> String {
    match value {
        Length::Known(n) => {
            if n.0 == 0 {
                return "0 ms".into();
            }
            for (unit, divisor) in [("s", 1_000_000_000), ("ms", 1_000_000), ("us", 1_000)] {
                if n.0.is_multiple_of(divisor) {
                    return format!("{} {unit}", n.0 / divisor);
                }
            }
            format!("{} ns", n.0)
        }
        Length::Unknown(LengthUnknown::Action) => lang
            .label("Unknown (device action)", "모름(장비 동작)")
            .into(),
        Length::Unknown(LengthUnknown::Until) => lang
            .label("Unknown (condition wait)", "모름(조건 대기)")
            .into(),
        Length::Unknown(LengthUnknown::Slot(slot)) => slot_unknown(slot, lang),
        // FX-ASK2: a person line ends when the person answers; the plan does not know when.
        Length::Unknown(LengthUnknown::Person) => lang
            .label("Unknown (person's answer)", "모름(사람의 답)")
            .into(),
    }
}

/// `모름(슬롯 n)` / `Unknown (slot n)`: a length, a count or a value the plan does not know because
/// slot `n` gives it at run time. The steps view's `repeat` count and slot values say it in
/// these words too (BB3-UI F6).
pub fn slot_unknown(slot: crate::SlotId, lang: Language) -> String {
    hbs_schema::human_format!(lang, "Unknown (slot {})", "모름(슬롯 {})", slot.0)
}

/// `상대 · <length>` / `Relative · <length>`: a length on the plan's clock, counted from its
/// anchor. The head of the steps view's Timeline says the axis's span in these words; the
/// clock name is [`RELATIVE`], as everywhere (BB3-UI F6: not a view's own lower-case word).
pub fn relative_length(value: Length, lang: Language) -> Words {
    Words::new()
        .word(lang.text(RELATIVE))
        .then()
        .word(length(value, lang))
}

/// `계획 · 상대 · 기준 <anchor> · 길이 <value>`: a plan interval counted from `anchor` (one of the
/// anchor words of `ux.md` 3: `동작 지령`, `앞 줄 끝`, `call 끝`, `조건 성립`, `창 시작`).
pub fn interval(anchor: StatusWord, value: Length, lang: Language) -> Words {
    head(anchor, lang)
        .word(lang.label("Length", "길이"))
        .word(length(value, lang))
}

/// `계획 · 상대 · 기준 <anchor>`: the head of every plan interval, which a view goes on from
/// (the diagram's resource lane: `… · 기준 동작 지령 (start) · 슬롯 n`).
pub fn anchored(anchor: StatusWord, lang: Language) -> Words {
    Words::new()
        .word(POSITION.text(lang))
        .then()
        .word(lang.text(RELATIVE))
        .then()
        .word(lang.label("Anchor", "기준"))
        .phrase(anchor.text(lang))
}

/// `계획 · 상대 · 기준 <anchor>`, with the separator after it.
fn head(anchor: StatusWord, lang: Language) -> Words {
    anchored(anchor, lang).then()
}

/// The anchor word of a window's anchor (`ux.md` 3).
pub fn window_anchor(anchor: WindowAnchor) -> StatusWord {
    match anchor {
        WindowAnchor::Action => StatusWord::ActionCommand,
        WindowAnchor::Call => StatusWord::EndOfCall,
        WindowAnchor::Block => StatusWord::WindowStart,
    }
}

/// The words of a window `within [delay ..] end [full]` under its anchor (design 6.5, `ux.md`
/// 3 「계획 구간의 기준」).
///
/// Under an action the judging interval is [s, d + T], or [d + D, d + T] with a delay, where s
/// is the command and d the response: the words say that the end (and the delay) count from
/// the response and that the command to the response is a time the plan does not know:
/// `계획 · 상대 · 기준 동작 지령 · 응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)`, and with a
/// delay `… · 응답 뒤 200 ms부터 1 s까지 · …`. Under a `call` and at a block place the anchor is
/// itself the start: `계획 · 상대 · 기준 call 끝 · 길이 1 s · 시작 200 ms`. `full` ends both.
pub fn window(
    anchor: WindowAnchor,
    delay: Option<Length>,
    end: Length,
    full: bool,
    lang: Language,
) -> Words {
    let words = match anchor {
        WindowAnchor::Action => {
            let head = head(StatusWord::ActionCommand, lang);
            let span = match (lang, delay) {
                (Language::English, None) => Words::new()
                    .word("Until")
                    .word(length(end, lang))
                    .phrase("after the response"),
                (Language::English, Some(delay)) => Words::new()
                    .word("From")
                    .word(length(delay, lang))
                    .word("to")
                    .word(length(end, lang))
                    .phrase("after the response"),
                (Language::Korean, None) => Words::new()
                    .phrase("응답 뒤")
                    .word(format!("{}까지", length(end, lang))),
                (Language::Korean, Some(delay)) => Words::new()
                    .phrase("응답 뒤")
                    .word(format!("{}부터", length(delay, lang)))
                    .word(format!("{}까지", length(end, lang))),
            };
            Words {
                chunks: head.chunks.into_iter().chain(span.chunks).collect(),
            }
            .and(command_to_response(lang))
        }
        WindowAnchor::Call | WindowAnchor::Block => {
            let words = interval(window_anchor(anchor), end, lang);
            match delay {
                Some(delay) => words
                    .then()
                    .word(lang.label("Start", "시작"))
                    .word(length(delay, lang)),
                None => words,
            }
        }
    };
    if full {
        words.then().word("full")
    } else {
        words
    }
}

/// `지령부터 응답까지, 모름(장비 동작)`: the part of a window under an action from the command to
/// the response, whose length the plan does not know (the window's words, the diagram's legend).
pub fn command_to_response(lang: Language) -> Words {
    Words::new()
        .phrase(lang.text(COMMAND_TO_RESPONSE))
        .mark(",")
        .word(length(Length::Unknown(LengthUnknown::Action), lang))
}

/// `빗금: 지령부터 응답까지, 모름(장비 동작)`: the words of the hatching where a view draws it (an
/// axis with a lead, a lane that starts at the command).
pub fn hatched(lang: Language) -> Words {
    let lead = command_to_response(lang);
    Words {
        chunks: std::iter::once(format!("{}:", lang.text(HATCHED)))
            .chain(lead.chunks)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::Nanos;

    const S: Length = Length::Known(Nanos(1_000_000_000));
    const MS: Length = Length::Known(Nanos(1_000_000));

    /// The window words in both languages for each anchor, with and without a delay and `full`.
    /// Catches an action window whose end reads as the time from the command to the response
    /// (BB2 「계획 창의 길이와 응답」), a delay that is not from the response, a window of another
    /// anchor whose words change, and a line that starts with a separator.
    #[test]
    fn a_window_s_words_say_where_its_end_and_delay_count_from() {
        let three = Length::Known(Nanos(3_000_000_000));
        let delay = Some(Length::Known(Nanos(200_000_000)));
        for (anchor, delay, full, english, korean) in [
            (
                WindowAnchor::Action,
                None,
                false,
                "Plan · Relative · Anchor Action command · Until 3 s after the response · Command to response, Unknown (device action)",
                "계획 · 상대 · 기준 동작 지령 · 응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)",
            ),
            (
                WindowAnchor::Action,
                delay,
                true,
                "Plan · Relative · Anchor Action command · From 200 ms to 3 s after the response · Command to response, Unknown (device action) · full",
                "계획 · 상대 · 기준 동작 지령 · 응답 뒤 200 ms부터 3 s까지 · 지령부터 응답까지, 모름(장비 동작) · full",
            ),
            (
                WindowAnchor::Call,
                delay,
                true,
                "Plan · Relative · Anchor End of call · Length 3 s · Start 200 ms · full",
                "계획 · 상대 · 기준 call 끝 · 길이 3 s · 시작 200 ms · full",
            ),
            (
                WindowAnchor::Block,
                None,
                false,
                "Plan · Relative · Anchor Window start · Length 3 s",
                "계획 · 상대 · 기준 창 시작 · 길이 3 s",
            ),
        ] {
            for (lang, expected) in [(Language::English, english), (Language::Korean, korean)] {
                let words = window(anchor, delay, three, full, lang);
                assert_eq!(words.text(), expected);
                assert!(
                    words
                        .chunks()
                        .iter()
                        .all(|c| !c.starts_with(['·', ',', ':']))
                );
            }
        }
    }

    /// Catches a length cut in two (`3` and `s`), a reason cut from its state (`모름(장비` and
    /// `동작)`), and a separator that starts a chunk.
    #[test]
    fn a_length_and_a_state_with_its_reason_are_one_chunk() {
        let words = window(WindowAnchor::Action, Some(MS), S, false, Language::Korean);
        assert!(words.chunks().iter().any(|c| c == "1 ms부터"));
        assert!(words.chunks().iter().any(|c| c == "1 s까지 ·"));
        assert!(words.chunks().iter().any(|c| c == "모름(장비 동작)"));
        let english = interval(StatusWord::EndOfPreviousLine, S, Language::English);
        assert_eq!(
            english.chunks(),
            [
                "Plan ·",
                "Relative ·",
                "Anchor",
                "End",
                "of",
                "previous",
                "line ·",
                "Length",
                "1 s"
            ]
        );
        assert_eq!(
            hatched(Language::English).chunks(),
            [
                "Hatched:",
                "Command",
                "to",
                "response,",
                "Unknown (device action)"
            ]
        );
        assert_eq!(
            hatched(Language::Korean).text(),
            "빗금: 지령부터 응답까지, 모름(장비 동작)"
        );
    }

    /// Package FU3-KIT K1: the head every screen goes on from, in both languages, from the one
    /// position word and clock name. Catches a head whose position or clock word is written
    /// apart from [`POSITION`] and [`RELATIVE`], and a head that ends in a separator.
    #[test]
    fn the_head_of_a_plan_interval_is_its_position_clock_and_anchor() {
        for (lang, expected) in [
            (Language::English, "Plan · Relative · Anchor Action command"),
            (Language::Korean, "계획 · 상대 · 기준 동작 지령"),
        ] {
            let words = anchored(StatusWord::ActionCommand, lang);
            assert_eq!(words.text(), expected);
            assert_eq!(
                words.chunks()[..2],
                [
                    format!("{} ·", POSITION.text(lang)),
                    format!("{} ·", lang.text(RELATIVE))
                ]
            );
            assert!(
                interval(StatusWord::ActionCommand, S, lang)
                    .text()
                    .starts_with(&format!("{expected} · "))
            );
        }
    }

    /// FX-ASK2 fix round 1, item 3 (moved here from `hbs_workspace` with the words, package
    /// FU3-KIT K1): the length of a person line has its own words, in the form of the other
    /// unknown lengths, in both languages. The slips: the length written as `0 ms`, as the
    /// device's action or a condition's wait, or in one language only.
    #[test]
    fn a_person_line_s_interval_is_the_unknown_of_the_person_s_answer() {
        let person = Length::Unknown(LengthUnknown::Person);
        assert_eq!(
            interval(StatusWord::EndOfPreviousLine, person, Language::Korean).text(),
            "계획 · 상대 · 기준 앞 줄 끝 · 길이 모름(사람의 답)"
        );
        assert_eq!(
            interval(StatusWord::EndOfPreviousLine, person, Language::English).text(),
            "Plan · Relative · Anchor End of previous line · Length Unknown (person's answer)"
        );
    }

    /// BB3-UI F6: the Timeline head's words are the clock name [`RELATIVE`] and the axis's span
    /// in both languages (`Relative · 3 s`, with its capital as the fixed word), and a slot's
    /// unknown is one chunk in the words of the unknown lengths. Catches the steps view's own
    /// lower-case `relative · 3 s` and `Repeat unknown (slot 3)` back, and a span cut from its
    /// unit.
    #[test]
    fn a_relative_span_and_a_slot_s_unknown_are_the_plan_s_words() {
        let three = Length::Known(Nanos(3_000_000_000));
        for (lang, span, slot) in [
            (Language::English, "Relative · 3 s", "Unknown (slot 3)"),
            (Language::Korean, "상대 · 3 s", "모름(슬롯 3)"),
        ] {
            let words = relative_length(three, lang);
            assert_eq!(words.text(), span);
            assert_eq!(words.chunks().len(), 2);
            assert_eq!(words.chunks()[0], format!("{} ·", lang.text(RELATIVE)));
            assert_eq!(slot_unknown(crate::SlotId(3), lang), slot);
            assert_eq!(
                length(Length::Unknown(LengthUnknown::Slot(crate::SlotId(3))), lang),
                slot
            );
        }
    }

    /// Catches an unknown length drawn as zero and a known one in the wrong unit.
    #[test]
    fn lengths_are_in_their_largest_whole_unit_and_unknown_stays_unknown() {
        for (value, english, korean) in [
            (Length::Known(Nanos(0)), "0 ms", "0 ms"),
            (S, "1 s", "1 s"),
            (Length::Known(Nanos(1_500_000)), "1500 us", "1500 us"),
            (Length::Known(Nanos(7)), "7 ns", "7 ns"),
            (
                Length::Unknown(LengthUnknown::Action),
                "Unknown (device action)",
                "모름(장비 동작)",
            ),
            (
                Length::Unknown(LengthUnknown::Until),
                "Unknown (condition wait)",
                "모름(조건 대기)",
            ),
            (
                Length::Unknown(LengthUnknown::Slot(crate::SlotId(3))),
                "Unknown (slot 3)",
                "모름(슬롯 3)",
            ),
            (
                Length::Unknown(LengthUnknown::Person),
                "Unknown (person's answer)",
                "모름(사람의 답)",
            ),
        ] {
            assert_eq!(length(value, Language::English), english);
            assert_eq!(length(value, Language::Korean), korean);
        }
    }
}
