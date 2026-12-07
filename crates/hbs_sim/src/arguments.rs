//! Whether the arguments of a call fit what its member declares (description document,
//! sections 5.2 and 5.5), and whether a verb's arguments are inside the twin's ratings. An
//! argument that does not fit is refused, never mended: no missing argument is filled with a
//! default, also when the type declares one, and a value is taken as it is given, unit and
//! digits included.

use std::cmp::Ordering;

use hbs_catalog::Param;
use hbs_schema::{Name, Rating, Value, ValueType, human_text, language::LocalizedText};

use crate::error::SimError;
use crate::expr::{Expr, is_of_type};
use crate::session::aggregate::ordering;
use crate::session::check::SessionSetup;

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
    refusal_by(member, params, uses, args, is_of_type)
}

/// Why the arguments of a start of the session `session` are refused, or `None` when they fit: a
/// member's arguments, except that the twin does not look at the value of a secret parameter,
/// only whether it is given (`hbs_sim.md`, "P3-C1").
pub(crate) fn session_refusal(
    session: &Name,
    params: &[Param],
    uses: &[Name],
    args: &[(Name, Value)],
) -> Option<LocalizedText> {
    refusal_by(session, params, uses, args, is_taken)
}

/// Whether a session takes a value for a parameter of this type.
fn is_taken(value: &Value, value_type: &ValueType) -> bool {
    *value_type == ValueType::Secret || is_of_type(value, value_type)
}

/// [`refusal`] with `fits` for whether a value is one of its parameter's type.
fn refusal_by(
    member: &Name,
    params: &[Param],
    uses: &[Name],
    args: &[(Name, Value)],
    fits: impl Fn(&Value, &ValueType) -> bool,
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
            return Some(given_twice(arg));
        }
        // The tables of sections 5.2 and 5.5: a quantity of its dimension, a word of its
        // list, or the value form of the type (an image is a path); a unit symbol has no value
        // in this world.
        if !fits(value, &param.value_type) {
            return Some(not_of_type(arg));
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

fn given_twice(arg: &Name) -> LocalizedText {
    human_text!(
        "the argument `{0}` is given twice",
        "`{0}` 인자를 두 번 주었다",
        arg.as_str()
    )
}

fn not_of_type(arg: &Name) -> LocalizedText {
    human_text!(
        "the value of the argument `{0}` does not fit its declared type",
        "`{0}` 인자의 값이 선언된 타입에 맞지 않는다",
        arg.as_str()
    )
}

/// Why the arguments of a start, an update or an aggregate reading are refused by the ranges their
/// parameters declare, or `None` when each is inside its own (`hbs_sim.md`, "P3-C1"). The ends
/// belong to a range. Values are compared by number; a value that cannot be compared with an end
/// (a quantity too large for the base unit) is refused too, for the twin cannot say it is inside.
pub(crate) fn range_refusal(params: &[Param], args: &[(Name, Value)]) -> Option<LocalizedText> {
    for (arg, value) in args {
        let Some((low, high)) = params
            .iter()
            .find(|param| param.name == *arg)
            .and_then(|param| param.range.as_ref())
        else {
            continue;
        };
        let (Ok(Some(to_low)), Ok(Some(to_high))) = (ordering(value, low), ordering(value, high))
        else {
            return Some(human_text!(
                "the argument `{0}` cannot be compared with its declared range",
                "`{0}` 인자를 선언된 범위와 견줄 수 없다",
                arg.as_str()
            ));
        };
        if to_low.is_lt() || to_high.is_gt() {
            return Some(human_text!(
                "the argument `{0}` is outside its declared range",
                "`{0}` 인자가 선언된 범위 밖에 있다",
                arg.as_str()
            ));
        }
    }
    None
}

/// Why the arguments of an update of a session are refused, or `None` when they are taken
/// (`hbs_sim.md`, "P3-C1"): every argument is one the session updates, given once, with a value
/// of its type ([`range_refusal`] holds the ranges), and not the time the session lasts: an update
/// has no meaning for the end, and one taken that left the old end would be answered falsely.
pub(crate) fn update_refusal(
    entry: &SessionSetup,
    args: &[(Name, Value)],
) -> Option<LocalizedText> {
    let declared = &entry.declared;
    for (at, (arg, value)) in args.iter().enumerate() {
        let param = declared
            .params
            .iter()
            .find(|param| param.name == *arg && declared.update.contains(arg));
        let Some(param) = param else {
            return Some(human_text!(
                "`{0}` is no argument that `{1}` updates",
                "`{0}` 인자는 `{1}` 세션이 갱신하는 인자가 아니다",
                arg.as_str(),
                declared.name.as_str()
            ));
        };
        if args.iter().take(at).any(|(earlier, _)| earlier == arg) {
            return Some(given_twice(arg));
        }
        if !is_taken(value, &param.value_type) {
            return Some(not_of_type(arg));
        }
        if matches!(&entry.lasts, Some(Expr::Param(lasts)) if lasts == arg) {
            return Some(human_text!(
                "the twin does not model an update of `{0}`, the time `{1}` lasts",
                "`{1}` 세션이 도는 시간인 `{0}` 인자의 갱신은 쌍둥이가 모형으로 갖지 않는다",
                arg.as_str(),
                declared.name.as_str()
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
