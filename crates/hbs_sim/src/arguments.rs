//! Whether the arguments of a call fit what its member declares (description document,
//! section 5.2). An argument that does not fit is refused, never mended: no missing argument is
//! filled with a default, and a value is taken as it is given, unit and digits included.

use hbs_catalog::Verb;
use hbs_schema::{Name, Value, ValueType};

use crate::setup::{Expr, VerbSetup};

/// Why the arguments of a verb are refused, or `None` when they fit: every argument names a
/// parameter of the verb once and holds a value of its type, and every parameter that is
/// required or that the twin's `set` uses is given. The text is for people.
pub(crate) fn verb_refusal(
    verb: &Verb,
    entry: &VerbSetup,
    args: &[(Name, Value)],
) -> Option<String> {
    for (at, (arg, value)) in args.iter().enumerate() {
        let Some(param) = verb.params.iter().find(|param| param.name == *arg) else {
            return Some(format!(
                "`{}`는 `{}`의 인자가 아니다",
                arg.as_str(),
                verb.name.as_str()
            ));
        };
        if args.iter().take(at).any(|(earlier, _)| earlier == arg) {
            return Some(format!("인자 `{}`가 두 번 있다", arg.as_str()));
        }
        if !fits(&param.value_type, value) {
            return Some(format!(
                "인자 `{}`의 값이 선언된 타입에 맞지 않는다",
                arg.as_str()
            ));
        }
    }
    for param in &verb.params {
        let used = entry
            .set
            .iter()
            .any(|(_, expr)| matches!(expr, Expr::Param(used) if *used == param.name));
        let given = args.iter().any(|(arg, _)| *arg == param.name);
        if (param.required || used) && !given {
            return Some(format!("인자 `{}`가 없다", param.name.as_str()));
        }
    }
    None
}

/// Why the arguments of a reading are refused: a stage-1 reading takes none.
pub(crate) fn reading_refusal(reading: &Name, args: &[(Name, Value)]) -> Option<String> {
    args.first().map(|(arg, _)| {
        format!(
            "읽기 `{}`는 인자를 받지 않는다: `{}`",
            reading.as_str(),
            arg.as_str()
        )
    })
}

/// Whether a value is one of a parameter's type: a quantity of its dimension, a word of its
/// list, or an integer, a truth value or a text for those types.
fn fits(value_type: &ValueType, value: &Value) -> bool {
    match (value_type, value) {
        (ValueType::Quantity(dimension), Value::Quantity(quantity)) => {
            quantity.unit.dimension == *dimension
        }
        (ValueType::Enum(words), Value::Word(word)) => words.contains(word),
        (ValueType::Int, Value::Int(_))
        | (ValueType::Bool, Value::Bool(_))
        | (ValueType::Text, Value::Text(_)) => true,
        _ => false,
    }
}
