//! Whether the arguments of a call fit what its member declares (description document,
//! sections 5.2 and 5.5), and whether a verb's arguments are inside the twin's ratings. An
//! argument that does not fit is refused, never mended: no missing argument is filled with a
//! default, also when the type declares one, and a value is taken as it is given, unit and
//! digits included.

use std::cmp::Ordering;

use hbs_catalog::Param;
use hbs_schema::{Name, Rating, Value};

use crate::error::SimError;
use crate::expr::is_of_type;

/// Why the arguments of a call of the verb or reading `member` are refused, or `None` when they
/// fit (section 5.5, item 1): every argument names a parameter of the member once and holds a
/// value of its type, and every parameter that is required or that the twin entry uses (`uses`)
/// is given. A reading without parameters therefore takes no argument. The text is for people;
/// it is in English, the language of the details the host carries on the wire (`hbs_sim.md`
/// 24: the words a person reads are `hbs.exe`'s), not one language inside another (FR-FNA-28).
pub(crate) fn refusal(
    member: &Name,
    params: &[Param],
    uses: &[Name],
    args: &[(Name, Value)],
) -> Option<String> {
    for (at, (arg, value)) in args.iter().enumerate() {
        let Some(param) = params.iter().find(|param| param.name == *arg) else {
            return Some(format!(
                "`{}` is not a parameter of `{}`",
                arg.as_str(),
                member.as_str()
            ));
        };
        if args.iter().take(at).any(|(earlier, _)| earlier == arg) {
            return Some(format!("the argument `{}` is given twice", arg.as_str()));
        }
        // The tables of sections 5.2 and 5.5: a quantity of its dimension, a word of its
        // list, or the value form of the type (an image is a path); a unit symbol has no value
        // in this world.
        if !is_of_type(value, &param.value_type) {
            return Some(format!(
                "the value of the argument `{}` does not fit its declared type",
                arg.as_str()
            ));
        }
    }
    for param in params {
        let needed = param.required || uses.contains(&param.name);
        if needed && args.iter().all(|(arg, _)| *arg != param.name) {
            return Some(format!("the argument `{}` is missing", param.name.as_str()));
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
) -> Result<Option<String>, SimError> {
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
            return Ok(Some(format!(
                "the argument `{}` is outside the twin's rating `{}`",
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

    /// FR-FNA-28: the twin's refusals are in one language, the English of the details the host
    /// carries on the wire, with no Korean inside them. Before, each was Korean only and the
    /// host put it inside its English `detail`.
    /// Catches: a refusal text in another language than the host's detail.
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
            assert!(text.is_ascii(), "{text}");
            assert!(text.contains('`'), "{text}");
        }
        assert_eq!(refusal(&member, &[param(false)], &[], &[]), None);
    }
}
