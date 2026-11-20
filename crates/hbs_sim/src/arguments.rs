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
/// is given. A reading without parameters therefore takes no argument. The text is for people.
pub(crate) fn refusal(
    member: &Name,
    params: &[Param],
    uses: &[Name],
    args: &[(Name, Value)],
) -> Option<String> {
    for (at, (arg, value)) in args.iter().enumerate() {
        let Some(param) = params.iter().find(|param| param.name == *arg) else {
            return Some(format!(
                "`{}`는 `{}`의 인자가 아니다",
                arg.as_str(),
                member.as_str()
            ));
        };
        if args.iter().take(at).any(|(earlier, _)| earlier == arg) {
            return Some(format!("인자 `{}`가 두 번 있다", arg.as_str()));
        }
        // The tables of sections 5.2 and 5.5: a quantity of its dimension, a word of its
        // list, or the value form of the type (an image is a path); a unit symbol has no value
        // in this world.
        if !is_of_type(value, &param.value_type) {
            return Some(format!(
                "인자 `{}`의 값이 선언된 타입에 맞지 않는다",
                arg.as_str()
            ));
        }
    }
    for param in params {
        let needed = param.required || uses.contains(&param.name);
        if needed && args.iter().all(|(arg, _)| *arg != param.name) {
            return Some(format!("인자 `{}`가 없다", param.name.as_str()));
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
                "인자 `{}`가 쌍둥이의 정격 `{}` 밖이다",
                arg.as_str(),
                kind.as_str()
            )));
        }
    }
    Ok(None)
}
