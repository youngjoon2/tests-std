use super::{Selection, peer_text};
use crate::ReadingDeclaration;
use crate::conformance::Said;
use hbs_bench::{
    descriptor::SettingAtom,
    template::{Template, TemplatePart, ValueFormat},
};
use hbs_rpc::{Message, MessageKind};
use hbs_schema::{ClockName, Name, Origin, TimeInterval, TreeKind, UnitTable, Value};
use hbs_wire::{
    Known, RawJson,
    device::{self, Body, ErrorKind, ErrorObject, Invoked, Outcome},
};
use std::cmp::Ordering;

pub(super) fn result<T: Body>(message: &Message) -> Result<T, Said> {
    if !matches!(
        message.kind,
        MessageKind::Response {
            is_error: false,
            ..
        }
    ) {
        return Err(human!(
            "expected successful response: {}",
            "성공 응답이어야 한다: {}",
            message.raw()
        ));
    }
    let raw = message
        .field("result")
        .ok_or_else(|| human!("response lacks result", "응답에 result가 없다"))?;
    // The codec's words of the fault (`WireError::message_in`), not its `Debug` form (FU3-ENG E4).
    let value = T::decode(raw).map_err(|error| {
        Said::render(|lang| format!("{}: {}", error.message_in(lang), raw.get()))
    })?;
    if !value.unknown_fields.is_empty() {
        return Err(human!(
            "unrecognized response fields ({}): {}",
            "응답에 모르는 필드({})가 있다: {}",
            value.unknown_fields.join(", "),
            raw.get()
        ));
    }
    Ok(value.value)
}

/// A call's result. The conformance calls ask for no aggregate and no artifact, so a result that
/// answers one is refused as a result with a member of no known meaning is.
pub(super) fn invoked(message: &Message) -> Result<Invoked, Said> {
    let body: Invoked = result(message)?;
    if body.basis.is_some() || body.artifacts.is_some() {
        return Err(human!(
            "a basis or artifacts that were not asked for: {}",
            "묻지 않은 근거나 아티팩트가 있다: {}",
            message.raw()
        ));
    }
    Ok(body)
}

/// The result of `device.safe`, whose stored plan names no session here.
pub(super) fn safe_done(message: &Message) -> Result<device::SafeDone, Said> {
    let body: device::SafeDone = result(message)?;
    if body.sessions.is_some() {
        return Err(human!(
            "sessions that the stored plan does not hold: {}",
            "저장한 계획에 없는 세션이 있다: {}",
            message.raw()
        ));
    }
    Ok(body)
}

pub(super) fn error(message: &Message) -> Result<ErrorKind, Said> {
    if !matches!(message.kind, MessageKind::Response { is_error: true, .. }) {
        return Err(human!(
            "expected error response: {}",
            "오류 응답이어야 한다: {}",
            message.raw()
        ));
    }
    let raw = message
        .field("error")
        .ok_or_else(|| human!("response lacks error", "응답에 error가 없다"))?;
    let value = ErrorObject::decode(raw).map_err(|error| {
        Said::render(|lang| format!("{}: {}", error.message_in(lang), raw.get()))
    })?;
    if !value.unknown_fields.is_empty() {
        return Err(human!(
            "unrecognized error fields",
            "오류에 모르는 필드가 있다"
        ));
    }
    match value.value.data.kind {
        Known::Known(kind) => Ok(kind),
        Known::Unrecognized(kind) => Err(human!(
            "unknown error kind: {kind}",
            "모르는 오류 종류: {kind}"
        )),
    }
}

/// Whether a value the adapter reported stands as its declaration allows: its origin not above
/// the declared one (`Origin::at_most`: the computed origin, off the ladder, only under a
/// computed declaration, ADR 0059), the clock the case expects, and an interval whose start is
/// not after its end. The one check of an output and of a stream item.
pub(super) fn as_declared(
    origin: Origin,
    declared: &Origin,
    clock: &Known<ClockName>,
    expected: ClockName,
    t: &TimeInterval,
) -> bool {
    origin.at_most(declared)
        && *clock == Known::Known(expected)
        && t.earliest.is_none_or(|earliest| earliest <= t.latest)
}

pub(super) fn values(
    message: &Message,
    declaration: &ReadingDeclaration,
    clock: ClockName,
    units: &UnitTable,
) -> Result<Vec<(Name, Value)>, Said> {
    let body = invoked(message)?;
    // A device's explicit refusal (a Modbus exception reply, an SLCAN BEL) is named apart.
    if body.outcome == Known::Known(Outcome::Rejected) {
        return Err(human!(
            "the device refused the call (outcome rejected): {}",
            "장비가 호출을 거부했다(outcome rejected): {}",
            message.raw()
        ));
    }
    if body.outcome != Known::Known(Outcome::Done) || body.values.len() != declaration.fields.len()
    {
        return Err(human!(
            "invoke outcome or fields differ: {}",
            "invoke의 outcome이나 필드가 다르다: {}",
            message.raw()
        ));
    }
    let mut values = Vec::new();
    for field in &declaration.fields {
        let mut matches = body
            .values
            .iter()
            .filter(|(name, _)| name == field.name.as_str());
        let (_, raw) = matches
            .next()
            .ok_or_else(|| human!("declared output field absent", "선언한 출력 필드가 없다"))?;
        if matches.next().is_some() {
            return Err(human!("duplicate output field", "출력 필드가 겹쳤다"));
        }
        let Known::Known(origin) = raw.origin else {
            return Err(human!("unknown output origin", "출력의 출처를 모른다"));
        };
        if !as_declared(origin, &declaration.origin, &raw.clock, clock, &raw.t) {
            return Err(human!(
                "output origin, clock or interval differs: {}",
                "출력의 출처, 시계나 구간이 다르다: {}",
                message.raw()
            ));
        }
        let value = device::value_from_wire(raw, &field.value_type, units).map_err(|error| {
            Said::render(|lang| {
                format!(
                    "{}: {}",
                    crate::words::value_fault_in(&error, lang),
                    message.raw()
                )
            })
        })?;
        values.push((field.name.clone(), value));
    }
    Ok(values)
}

pub(super) fn equal(left: &[(Name, Value)], right: &[(Name, Value)]) -> bool {
    left.len() == right.len()
        && left.iter().all(|(name, value)| {
            right.iter().any(|(other, expected)| {
                name == other
                    && match (value, expected) {
                        (Value::Quantity(value), Value::Quantity(expected)) => {
                            value.compare(expected) == Ok(Ordering::Equal)
                        }
                        _ => value == expected,
                    }
            })
        })
}

pub(super) fn settings(values: &[Selection]) -> Result<RawJson, Said> {
    let values = values
        .iter()
        .map(|selection| {
            let value = match &selection.value {
                Value::Int(value) => TreeKind::Integer(*value),
                Value::Bool(value) => TreeKind::Bool(*value),
                Value::Text(value) => TreeKind::Text(value.clone()),
                // A path in its written form `'…'` (`hbs_catalog::read_setting_value`), as a
                // schema's default writes it: the debugger pack's target layout file (ADR 0068).
                Value::Path(value) => TreeKind::Text(format!("'{value}'")),
                Value::Word(value) => TreeKind::Text(value.as_str().into()),
                Value::Quantity(value) => TreeKind::Text(value.to_string()),
                Value::Address(value) => TreeKind::Integer(i128::from(*value)),
                _ => {
                    return Err(human!(
                        "declared setting is not a scalar",
                        "선언한 설정이 하나의 값이 아니다"
                    ));
                }
            };
            Ok((selection.name.as_str().to_owned(), value))
        })
        .collect::<Result<Vec<_>, Said>>()?;
    device::settings_to_wire(&values)
        .map_err(|error| human!(|lang| "settings: {}", "설정: {}", error.message_in(lang)))
}

/// An independent expected query/body spelling used after EOF, when no driver reply is
/// possible. Every value comes from a chosen declared input or from the independent twin.
pub(super) fn template(
    template: &Template,
    values: &[(Name, Value)],
    binary: bool,
) -> Result<String, Said> {
    let mut output = String::new();
    for part in &template.parts {
        let mut one = template.clone();
        one.parts = vec![part.clone()];
        let state = if let TemplatePart::Placeholder { name, format } = &part.value {
            let value = &values
                .iter()
                .find(|(key, _)| key == name)
                .ok_or_else(|| {
                    human!(
                        "expected template input {} absent",
                        "기대 템플릿의 입력 {}가 없다",
                        name.as_str()
                    )
                })?
                .1;
            let atom = match (value, format) {
                // The peer's own register spelling of the count (32.3.1), as a token.
                (
                    Value::Quantity(value),
                    ValueFormat::Decimal {
                        unit,
                        register: Some(register),
                        ..
                    },
                ) => SettingAtom::Text(super::peer_frame::hex(&super::peer_register::bytes(
                    super::peer_register::count(value, unit, register)?,
                    &register.layout,
                )?)),
                (Value::Quantity(value), ValueFormat::Decimal { unit, .. }) => SettingAtom::Text(
                    value
                        .convert(unit)
                        .map_err(|error| {
                            human!(
                                |lang| "expected quantity: {}",
                                "기대한 양: {}",
                                crate::words::quantity_fault_in(&error, lang)
                            )
                        })?
                        .value
                        .to_string(),
                ),
                (Value::Int(value), _) => SettingAtom::Integer(*value),
                (Value::Address(value), _) => SettingAtom::Integer(i128::from(*value)),
                (Value::Bool(value), _) => SettingAtom::Bool(*value),
                (Value::Word(value), _) => SettingAtom::Text(value.as_str().into()),
                (Value::Text(value), _) => SettingAtom::Text(value.clone()),
                (
                    Value::Bytes(value),
                    ValueFormat::Hex { .. } | ValueFormat::SlcanOctets | ValueFormat::SlcanData,
                ) => SettingAtom::Text(super::peer_frame::hex(value)),
                _ => {
                    return Err(human!(
                        "expected template input has no declared spelling",
                        "기대 템플릿의 입력에 선언한 철자가 없다"
                    ));
                }
            };
            vec![(name.clone(), atom)]
        } else {
            Vec::new()
        };
        output.push_str(&peer_text::render(&one, &state, &[], binary)?);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    //! The check of a reported value against its declaration (`as_declared`, review F2): the
    //! origin ceiling holds the computed origin off the ladder (ADR 0059). Mutations caught: the
    //! ceiling compared by `rank` (a computed value then passes under any declared origin, its
    //! rank `None` being below every rank), the clock or the interval left unchecked.

    use hbs_schema::{ClockName, Nanos, Origin, TimeInterval};
    use hbs_wire::Known;

    use super::{as_declared, invoked, safe_done};

    /// Package P3-N3W: the hand answers of bundle E a conformance call does not ask for: a basis,
    /// artifacts, and the sessions of a safe. Catches a driver that passes a vector while saying
    /// what the vector did not look at.
    #[test]
    fn an_answer_of_bundle_e_that_no_vector_asks_for_is_refused() {
        let lines = include_str!("../../../../fixtures/s15/bundle_e/session.transcript")
            .lines()
            .chain(include_str!("../../../../fixtures/s15/bundle_e/bench.transcript").lines());
        let (mut plain, mut basis, mut artifacts, mut sessions) = (0, 0, 0, 0);
        for line in lines.filter_map(|line| line.strip_prefix("< ")) {
            let message = hbs_rpc::Message::parse(line.as_bytes()).unwrap();
            if let Ok(body) = super::result::<hbs_wire::device::Invoked>(&message) {
                let asked = body.basis.is_none() && body.artifacts.is_none();
                assert_eq!(invoked(&message).is_ok(), asked, "{line}");
                basis += usize::from(body.basis.is_some());
                artifacts += usize::from(body.artifacts.is_some());
                plain += usize::from(asked);
            }
            if super::result::<hbs_wire::device::SafeDone>(&message).is_ok() {
                assert!(safe_done(&message).is_err(), "{line}");
                sessions += 1;
            }
        }
        assert_eq!((plain, basis, artifacts, sessions), (3, 2, 1, 2));
    }

    const AT: TimeInterval = TimeInterval {
        earliest: Some(Nanos(1)),
        latest: Nanos(2),
    };

    fn holds(origin: Origin, declared: Origin) -> bool {
        as_declared(
            origin,
            &declared,
            &Known::Known(ClockName::Adapter),
            ClockName::Adapter,
            &AT,
        )
    }

    #[test]
    fn a_reported_value_stands_under_its_declared_origin_clock_and_interval() {
        assert!(holds(Origin::Measured, Origin::Measured));
        assert!(holds(Origin::Commanded, Origin::Measured));
        assert!(!holds(Origin::Measured, Origin::Commanded));
        assert!(!holds(Origin::Computed, Origin::Measured));
        assert!(!holds(Origin::Computed, Origin::Unknown));
        assert!(!holds(Origin::Measured, Origin::Computed));
        assert!(holds(Origin::Computed, Origin::Computed));
        assert!(!as_declared(
            Origin::Measured,
            &Origin::Measured,
            &Known::Known(ClockName::Virtual),
            ClockName::Adapter,
            &AT,
        ));
        let backwards = TimeInterval {
            earliest: Some(Nanos(3)),
            latest: Nanos(2),
        };
        assert!(!as_declared(
            Origin::Measured,
            &Origin::Measured,
            &Known::Known(ClockName::Adapter),
            ClockName::Adapter,
            &backwards,
        ));
    }
}
