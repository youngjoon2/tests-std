//! What a running test asks for, between the wire and the engine (ADR 0076). A text the engine
//! does not take is refused with why; nothing is guessed.
use hbs_engine::program::{
    Answer, Ask, End, LiveCondition, LiveLine, LiveReading, LiveValue, ObserveMode,
};
use hbs_schema::{Detail, Value};
use hbs_wire::{
    Known,
    program::{Answered, Condition, Ended, Given, Reading, Test, Want},
};

/// The bytes of two hexadecimal digits each.
fn bytes(text: &str) -> Option<Vec<u8>> {
    let digits = text.as_bytes();
    let digit = |at: u8| char::from(at).to_digit(16);
    digits
        .len()
        .is_multiple_of(2)
        .then(|| {
            digits
                .chunks(2)
                .map(|pair| match pair {
                    [high, low] => u8::try_from(digit(*high)? * 16 + digit(*low)?).ok(),
                    _ => None,
                })
                .collect()
        })
        .flatten()
}

fn value(given: Given) -> Result<LiveValue, String> {
    Ok(match given {
        Given::Int(text) => LiveValue::Int(text.parse().map_err(|_| "invalid_value")?),
        Given::Number(text) => LiveValue::Number(text),
        Given::Bool(value) => LiveValue::Bool(value),
        Given::Text(text) => LiveValue::Text(text),
        Given::Bytes(text) => LiveValue::Bytes(bytes(&text).ok_or("invalid_value")?),
        Given::Quantity { number, unit } => LiveValue::Text(format!("{number} {unit}")),
    })
}

fn values(args: Vec<(String, Given)>) -> Result<Vec<(String, LiveValue)>, String> {
    args.into_iter()
        .map(|(name, given)| Ok((name, value(given)?)))
        .collect()
}

fn reading(reading: Reading) -> Result<LiveReading, String> {
    Ok(LiveReading {
        role: reading.role,
        reading: reading.reading,
        field: reading.field,
        args: values(reading.args)?,
    })
}

fn condition(condition: Condition) -> Result<LiveCondition, String> {
    let Known::Known(test) = condition.test else {
        return Err("unknown_test".to_owned());
    };
    let mut operands = condition.values.into_iter().map(value);
    let mut next = || {
        operands
            .next()
            .unwrap_or_else(|| Err("invalid_test".to_owned()))
    };
    Ok(match test {
        Test::Occurs => LiveCondition::Occurs,
        Test::Equals => LiveCondition::Equals(next()?),
        Test::Differs => LiveCondition::Differs(next()?),
        Test::AtLeast => LiveCondition::AtLeast(next()?),
        Test::AtMost => LiveCondition::AtMost(next()?),
        Test::Between => LiveCondition::Between(next()?, next()?),
        Test::Near => LiveCondition::Near(next()?, next()?),
        Test::Contains => LiveCondition::Contains(next()?),
    })
}

/// What the test asks the engine for.
pub fn bind_ask(want: Want) -> Result<Ask, String> {
    Ok(Ask::Line(match want {
        Want::Leave => return Ok(Ask::Leave),
        Want::Note { label, text } => return Ok(Ask::Note { label, text }),
        Want::Do { role, verb, args } => LiveLine::Do {
            role,
            verb,
            args: values(args)?,
        },
        Want::Wait { length_ns } => LiveLine::Wait(length_ns),
        Want::Read(read) => LiveLine::Read(reading(read)?),
        Want::Receive {
            reading: read,
            within_ns,
        } => LiveLine::Receive(reading(read)?, within_ns),
        Want::Expect {
            never,
            reading: read,
            condition: test,
            within_ns,
        } => LiveLine::Expect {
            mode: if never {
                ObserveMode::Never
            } else {
                ObserveMode::Expect
            },
            reading: reading(read)?,
            condition: condition(test)?,
            within: within_ns,
        },
        Want::Call(title) => LiveLine::Call(title),
        Want::Slot { title, length_ns } => LiveLine::Slot(title, length_ns),
    }))
}

/// The engine's answer as the test gets it. A word, a name and a
/// path are their texts.
pub fn answered(answer: &Answer) -> Answered {
    Answered {
        verdict: answer
            .verdict
            .map(|verdict| verdict.kind().as_str().to_owned()),
        value: answer.value.as_ref().map(|value| match value {
            Value::Int(value) => Given::Int(value.to_string()),
            Value::Address(value) => Given::Int(value.to_string()),
            Value::Bool(value) => Given::Bool(*value),
            Value::Bytes(value) => {
                Given::Bytes(value.iter().map(|byte| format!("{byte:02x}")).collect())
            }
            Value::Quantity(value) => Given::Quantity {
                number: value.value.to_string(),
                unit: value.unit.symbol.clone(),
            },
            Value::Text(value) => Given::Text(value.clone()),
            Value::Word(value) => Given::Text(value.as_str().to_owned()),
            Value::Path(value) => Given::Text(value.clone()),
            Value::Role(value) => Given::Text(value.as_str().to_owned()),
            Value::Unit(value) => Given::Text(value.symbol.clone()),
            other => Given::Text(format!("{other:?}")),
        }),
    }
}

/// How the test's code ended.
pub fn ended(ended: Ended) -> End {
    match ended {
        Ended::Returned => End::Returned,
        Ended::Asserted { line, text } => End::Asserted { line, text },
        Ended::Raised { line, text } => End::Failed {
            line,
            why: Detail {
                kind: "test_raised".to_owned(),
                text: Some(text),
            },
        },
    }
}
