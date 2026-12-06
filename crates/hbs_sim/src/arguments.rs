//! Whether the arguments of a call fit what its member declares (description document,
//! sections 5.2 and 5.5), and whether a verb's arguments are inside the twin's ratings. An
//! argument that does not fit is refused, never mended: no missing argument is filled with a
//! default, also when the type declares one, and a value is taken as it is given, unit and
//! digits included.

use std::cmp::Ordering;

use hbs_catalog::Param;
use hbs_schema::{Name, Rating, Value, human_text, language::LocalizedText};

use crate::error::SimError;
use crate::expr::is_of_type;

/// Why the arguments of a call of the verb or reading `member` are refused, or `None` when they
/// fit (section 5.5, item 1): every argument names a parameter of the member once and holds a
/// value of its type, and every parameter that is required or that the twin entry uses (`uses`)
/// is given. A reading without parameters therefore takes no argument. The text is for people,
/// in English and Korean (`ux.md` 13.1, UXR-L1), each whole in its language (FR-FNA-28); the host
/// carries the English on the wire (`hbs_sim.md` 24).
pub(crate) fn refusal(
    member: &Name,
    params: &[Param],
    uses: &[Name],
    args: &[(Name, Value)],
) -> Option<LocalizedText> {
    for (at, (arg, value)) in args.iter().enumerate() {
        let Some(param) = params.iter().find(|param| param.name == *arg) else {
            return Some(human_text!(
                "`{0}` is not a parameter of `{1}`",
                "`{0}` 인자는 `{1}`의 매개변수가 아니다",
                arg.as_str(),
                member.as_str()
            ));
        };
        if args.iter().take(at).any(|(earlier, _)| earlier == arg) {
            return Some(human_text!(
                "the argument `{0}` is given twice",
                "`{0}` 인자를 두 번 주었다",
                arg.as_str()
            ));
        }
        // The tables of sections 5.2 and 5.5: a quantity of its dimension, a word of its
        // list, or the value form of the type (an image is a path); a unit symbol has no value
        // in this world.
        if !is_of_type(value, &param.value_type) {
            return Some(human_text!(
                "the value of the argument `{0}` does not fit its declared type",
                "`{0}` 인자의 값이 선언된 타입에 맞지 않는다",
                arg.as_str()
            ));
        }
    }
    for param in params {
        let needed = param.required || uses.contains(&param.name);
        if needed && args.iter().all(|(arg, _)| *arg != param.name) {
            return Some(human_text!(
                "the argument `{0}` is missing",
                "`{0}` 인자가 없다",
                param.name.as_str()
            ));
        }
    }
    None
}

/// Why a verb's arguments are refused by the twin's own ratings, or `None` when every argument
/// held against a limit kind the twin rates is inside its rating (section 5.5, item 2). The
/// ends belong to the rating. Values are compared by number (`30001 mV` is above `30 V`); a
/// comparison that has no result is the error. Of two ratings of one kind the first counts. The
/// arguments fit their parameters already, so a rated argument is a quantity.
pub(crate) fn rating_refusal(
    ratings: &[Rating],
    params: &[Param],
    args: &[(Name, Value)],
) -> Result<Option<LocalizedText>, SimError> {
    for (arg, value) in args {
        let Some(kind) = params
            .iter()
            .find(|param| param.name == *arg)
            .and_then(|param| param.limit.as_ref())
        else {
            continue;
        };
        let Some(rating) = ratings.iter().find(|rating| rating.kind == *kind) else {
            continue;
        };
        let Value::Quantity(quantity) = value else {
            continue;
        };
        let above = quantity.compare(&rating.max).map_err(SimError::Value)? == Ordering::Greater;
        let below = match &rating.min {
            Some(min) => quantity.compare(min).map_err(SimError::Value)? == Ordering::Less,
            None => false,
        };
        if above || below {
            return Ok(Some(human_text!(
                "the argument `{0}` is outside the twin's rating `{1}`",
                "`{0}` 인자가 쌍둥이의 정격 `{1}` 밖에 있다",
                arg.as_str(),
                kind.as_str()
            )));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use hbs_catalog::Param;
    use hbs_schema::{Name, Value, ValueType};

    use super::refusal;

    fn name(text: &str) -> Name {
        match Name::new(text) {
            Some(name) => name,
            None => panic!("{text} is a name"),
        }
    }

    /// FR-FNA-28 and `ux.md` 13.1: each of the twin's refusals is a pair whose English half (the
    /// one the host carries on the wire) holds no Korean and whose Korean half holds no English
    /// sentence; the names stay in backticks in both.
    /// Catches: a refusal text in another language than its half, such as a Korean template
    /// reverted to the English sentence.
    #[test]
    fn the_refusals_of_the_arguments_are_english() {
        let param = |required: bool| Param {
            name: name("level"),
            value_type: ValueType::Int,
            limit: None,
            required,
            default: None,
            primary: false,
            range: None,
            filter: None,
            help: None,
        };
        let member = name("set");
        let texts = [
            refusal(
                &member,
                &[param(true)],
                &[],
                &[(name("other"), Value::Int(1))],
            ),
            refusal(
                &member,
                &[param(true)],
                &[],
                &[
                    (name("level"), Value::Int(1)),
                    (name("level"), Value::Int(2)),
                ],
            ),
            refusal(
                &member,
                &[param(true)],
                &[],
                &[(name("level"), Value::Bool(true))],
            ),
            refusal(&member, &[param(true)], &[], &[]),
        ];
        for text in texts {
            let Some(text) = text else {
                panic!("every case is refused");
            };
            assert!(text.english.is_ascii(), "{}", text.english);
            assert!(text.english.contains('`'), "{}", text.english);
            assert!(text.korean.contains('`'), "{}", text.korean);
            let outside_backticks: String = text
                .korean
                .split('`')
                .step_by(2)
                .collect::<Vec<_>>()
                .concat();
            assert!(
                !outside_backticks.chars().any(|c| c.is_ascii_alphabetic()),
                "{}",
                text.korean
            );
        }
        assert_eq!(refusal(&member, &[param(false)], &[], &[]), None);
    }
}
