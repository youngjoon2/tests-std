//! Contract 38 status words. Unknown protocol spellings remain visible to the user.
use super::{BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase, Known};
use std::borrow::Cow;

pub trait StatusWord {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str;
}
pub fn status_text_in<T: StatusWord>(
    lang: hbs_engine_client::BenchLabels,
    state: &Known<T>,
) -> Cow<'static, str> {
    match state {
        Known::Known(v) => Cow::Borrowed(v.word_in(lang)),
        Known::Unrecognized(raw) => Cow::Owned(format!(
            "{} {raw}",
            label(
                lang,
                hbs_schema::language::StatusWord::ValueUnknownToThisVersion
            )
        )),
    }
}

impl StatusWord for BenchPhase {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str {
        match self {
            Self::Disarmed => label(lang, hbs_schema::language::StatusWord::Disarmed),
            Self::Armed => label(lang, hbs_schema::language::StatusWord::Armed),
            Self::Running => label(lang, hbs_schema::language::StatusWord::Running),
            Self::Paused => label(lang, hbs_schema::language::StatusWord::Paused),
            Self::MakingSafe => label(lang, hbs_schema::language::StatusWord::MakingSafe),
            Self::SafeConfirmed => label(lang, hbs_schema::language::StatusWord::SafeConfirmed),
            Self::SafeCommanded => label(
                lang,
                hbs_schema::language::StatusWord::SafeStateCommandedUnverifiable,
            ),
            Self::SafeUnconfirmed => {
                label(lang, hbs_schema::language::StatusWord::SafetyUnconfirmed)
            }
        }
    }
}

impl StatusWord for DevicePhase {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str {
        match self {
            Self::Disconnected => label(lang, hbs_schema::language::StatusWord::Disconnected),
            Self::Connecting => label(lang, hbs_schema::language::StatusWord::Connecting),
            Self::Connected => label(lang, hbs_schema::language::StatusWord::Connected),
            Self::Mismatch => label(lang, hbs_schema::language::StatusWord::IdentityMismatch),
            Self::Unverified => label(lang, hbs_schema::language::StatusWord::IdentityUnverifiable),
            Self::NoResponse => label(lang, hbs_schema::language::StatusWord::NoResponse),
            Self::Unknown => label(lang, hbs_schema::language::StatusWord::StateUnknown),
        }
    }
}

impl StatusWord for DeviceIdentity {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str {
        match self {
            Self::Matched => label(lang, hbs_schema::language::StatusWord::Match),
            Self::Undeclared => label(lang, hbs_schema::language::StatusWord::NoDeclaration),
            Self::Unverifiable => label(lang, hbs_schema::language::StatusWord::CannotVerify),
            Self::Mismatched => label(lang, hbs_schema::language::StatusWord::Mismatch),
        }
    }
}

impl StatusWord for ChannelOutcome {
    fn word_in(&self, lang: hbs_engine_client::BenchLabels) -> &'static str {
        match self {
            Self::Confirmed => label(lang, hbs_schema::language::StatusWord::Confirmed),
            Self::Commanded => label(
                lang,
                hbs_schema::language::StatusWord::CommandedUnverifiable,
            ),
            Self::Failed => label(lang, hbs_schema::language::StatusWord::Failed),
            Self::Unknown => label(lang, hbs_schema::language::StatusWord::Unknown),
        }
    }
}

pub(super) fn label(
    lang: hbs_engine_client::BenchLabels,
    word: hbs_schema::language::StatusWord,
) -> &'static str {
    let phrase = word.phrase();
    lang(phrase.english, phrase.korean)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_axes_match_the_independent_display_vocabulary_and_preserve_unknown_values() {
        let fixture = include_str!("../../../fixtures/s4/bench/status-words.txt");
        let korean: hbs_engine_client::BenchLabels = |_, ko| ko;
        let expected = [
            ("bench", BenchPhase::ALL.map(|v| v.word_in(korean)).to_vec()),
            (
                "device",
                DevicePhase::ALL.map(|v| v.word_in(korean)).to_vec(),
            ),
            (
                "identity",
                DeviceIdentity::ALL.map(|v| v.word_in(korean)).to_vec(),
            ),
            (
                "channel",
                ChannelOutcome::ALL.map(|v| v.word_in(korean)).to_vec(),
            ),
        ];
        let mut lines = fixture.lines();
        assert_eq!(lines.next(), Some("hbs-bench-status 1"));
        for (axis, words) in expected {
            let mut fields = lines.next().unwrap().split('|');
            assert_eq!(fields.next(), Some(axis));
            assert_eq!(fields.collect::<Vec<_>>(), words);
        }
        assert_eq!(lines.next(), None);
        let value: Known<DevicePhase> = Known::Unrecognized("example-new-phase".into());
        assert_eq!(
            status_text_in(korean, &value),
            "이 버전이 모르는 값 example-new-phase"
        );
        assert_eq!(
            status_text_in(|en, _| en, &value),
            "Value unknown to this version example-new-phase"
        );
    }
}
