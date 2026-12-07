//! Bind only the explicitly selected endpoint, member and declared data types.
use crate::{frame, load::Loaded, template};
use hbs_bench::{
    descriptor::{Exchange, WordMap},
    template::{Template, TemplatePart},
};
use hbs_catalog::{DeviceType, Param, ReadingClass, SafeDecl};
use hbs_schema::{Name, Origin, UnitTable, Value, ValueType, human_text, language::LocalizedText};
use hbs_wire::device::{Invoke, SafePlanEntry, ValueFault};
use hbs_wire::session::ArgSlot;

#[derive(Clone)]
pub struct Reply {
    pub template: Template,
    pub fields: Vec<(Name, ValueType)>,
    pub map: Vec<WordMap>,
    pub origin: Origin,
}

#[derive(Clone)]
pub struct Action {
    pub bytes: Vec<u8>,
    pub reply: Option<Reply>,
    pub auxiliaries: bool,
}

pub fn common(
    loaded: &Loaded,
    target: &[(Name, Value)],
    channel: Option<&str>,
) -> Result<Vec<(Name, Value)>, LocalizedText> {
    let mut values = target.to_vec();
    if let Some(channels) = &loaded.descriptor.channels {
        let value = channel
            .ok_or_else(|| human_text!("channel is required", "채널이 필요함"))?
            .parse::<u32>()
            .map_err(|_| human_text!("channel is not an integer", "채널이 정수가 아님"))?;
        if value < channels.first.value || value - channels.first.value >= channels.count.value {
            return Err(human_text!(
                "channel is outside the declaration",
                "채널이 선언한 범위 밖"
            ));
        }
        values.push((name("channel")?, Value::Int(i128::from(value))));
    } else if channel.is_some_and(|channel| !channel.starts_with("ep")) {
        return Err(human_text!(
            "no numbered channel is declared",
            "번호 있는 채널을 선언하지 않음"
        ));
    }
    Ok(values)
}

pub fn name(text: &str) -> Result<Name, LocalizedText> {
    Name::new(text).ok_or_else(|| {
        human_text!(
            "invalid declared name: {text}",
            "이름 형식이 아닌 선언: {text}"
        )
    })
}

/// Why an argument value does not fit its declared type, in Korean; the English half keeps
/// the fault's `Debug` form that records hold.
fn value_fault_korean(fault: &ValueFault) -> String {
    match fault {
        ValueFault::NotOfType { raw } => format!("선언한 타입의 값이 아님: {raw}"),
        ValueFault::UnitUnknown { symbol } => format!("모르거나 차원이 다른 단위: {symbol}"),
        ValueFault::UnitMissing => "단위가 없는 양".to_owned(),
    }
}

fn arguments(
    raw: &[(String, ArgSlot)],
    params: &[Param],
    units: &UnitTable,
) -> Result<Vec<(Name, Value)>, LocalizedText> {
    if raw.iter().enumerate().any(|(index, (key, _))| {
        raw[..index].iter().any(|(prior, _)| prior == key)
            || !params.iter().any(|param| param.name.as_str() == key)
    }) {
        return Err(human_text!(
            "duplicate or undeclared argument",
            "겹치거나 선언하지 않은 인자"
        ));
    }
    params
        .iter()
        .filter_map(
            |param| match raw.iter().find(|(key, _)| key == param.name.as_str()) {
                Some((_, ArgSlot::Marker(_))) => {
                    let name = param.name.as_str();
                    Some(Err(human_text!(
                        "argument {name}: a secret's marker, not a value",
                        "인자 {name}: 값이 아니라 비밀의 표지"
                    )))
                }
                Some((_, ArgSlot::Value(raw))) => Some(
                    hbs_wire::device::arg_from_wire(raw, &param.value_type, units)
                        .map(|value| (param.name.clone(), value))
                        .map_err(|e| LocalizedText {
                            english: format!("argument {}: {e:?}", param.name.as_str()),
                            korean: format!(
                                "인자 {}: {}",
                                param.name.as_str(),
                                value_fault_korean(&e)
                            ),
                        }),
                ),
                None => param
                    .default
                    .clone()
                    .map(|value| Ok((param.name.clone(), value)))
                    .or_else(|| {
                        param.required.then(|| {
                            let missing = param.name.as_str();
                            Err(human_text!(
                                "missing argument {missing}",
                                "인자 없음: {missing}"
                            ))
                        })
                    }),
            },
        )
        .collect()
}

pub fn endpoint<'a>(loaded: &'a Loaded, id: &str) -> Result<&'a DeviceType, LocalizedText> {
    loaded
        .types
        .iter()
        .enumerate()
        .find(|(index, _)| id == format!("ep{}", index + 1))
        .map(|(_, kind)| kind)
        .ok_or_else(|| human_text!("unknown endpoint", "모르는 끝점"))
}

pub fn channel(
    loaded: &Loaded,
    endpoint: &str,
    channel: Option<&str>,
) -> Result<(), LocalizedText> {
    if loaded.descriptor.channels.is_none() && channel.is_some_and(|channel| channel != endpoint) {
        return Err(human_text!(
            "channel does not belong to the endpoint",
            "끝점에 속하지 않는 채널"
        ));
    }
    Ok(())
}

pub fn prepare(
    loaded: &Loaded,
    call: &Invoke,
    target: &[(Name, Value)],
    unit: Option<u8>,
) -> Result<Action, LocalizedText> {
    let kind = endpoint(loaded, &call.endpoint)?;
    channel(loaded, &call.endpoint, call.channel.as_deref())?;
    let mut values = common(loaded, target, call.channel.as_deref())?;
    let member = name(&call.verb)?;
    let (send, reply, params, fields, origin, map, auxiliary) =
        if let Some(verb) = kind.verb(&member) {
            provided(loaded, verb.group.as_ref())?;
            let declared = loaded
                .descriptor
                .verbs
                .iter()
                .find(|verb| verb.name.value == member)
                .ok_or_else(|| human_text!("verb has no template", "템플릿이 없는 동작"))?;
            (
                &declared.send,
                declared.reply.as_ref(),
                &verb.params,
                &verb.outputs,
                Origin::Acknowledged,
                &declared.map,
                true,
            )
        } else if let Some(reading) = kind.reading(&member) {
            provided(loaded, reading.group.as_ref())?;
            if reading.class != ReadingClass::Level {
                return Err(human_text!(
                    "event reading requires subscribe",
                    "사건 읽기는 구독으로만 읽음"
                ));
            }
            let declared = loaded
                .descriptor
                .readings
                .iter()
                .find(|reading| reading.name.value == member)
                .ok_or_else(|| human_text!("reading has no template", "템플릿이 없는 읽기"))?;
            (
                &declared.exchange.query,
                Some(&declared.exchange.reply),
                &reading.params,
                &reading.fields,
                reading.origin,
                &declared.exchange.map,
                false,
            )
        } else {
            return Err(human_text!(
                "member is not declared on this endpoint",
                "이 끝점에 선언하지 않은 멤버"
            ));
        };
    values.extend(arguments(&call.args, params, &loaded.units)?);
    let reply = reply.map(|template| Reply {
        template: template.clone(),
        fields: fields
            .iter()
            .map(|field| (field.name.clone(), field.value_type.clone()))
            .collect(),
        map: map.clone(),
        origin,
    });
    Ok(Action {
        bytes: bytes(loaded, send, &values, unit)?,
        reply,
        auxiliaries: auxiliary,
    })
}

pub fn bytes(
    loaded: &Loaded,
    send: &Template,
    values: &[(Name, Value)],
    unit: Option<u8>,
) -> Result<Vec<u8>, LocalizedText> {
    frame::wrap(
        template::send(send, values, frame::binary(&loaded.descriptor.framing))?,
        &loaded.descriptor.framing,
        unit,
    )
}

pub fn exchange(
    loaded: &Loaded,
    exchange: &Exchange,
    values: &[(Name, Value)],
    fields: Vec<(Name, ValueType)>,
    unit: Option<u8>,
    origin: Origin,
) -> Result<Action, LocalizedText> {
    Ok(Action {
        bytes: bytes(loaded, &exchange.query, values, unit)?,
        reply: Some(Reply {
            template: exchange.reply.clone(),
            fields,
            map: exchange.map.clone(),
            origin,
        }),
        auxiliaries: false,
    })
}

pub fn identify(
    loaded: &Loaded,
    exchange_decl: &Exchange,
    target: &[(Name, Value)],
    unit: Option<u8>,
) -> Result<Action, LocalizedText> {
    let mut fields = Vec::new();
    for part in &exchange_decl.reply.parts {
        if let TemplatePart::Placeholder { name, .. } = &part.value
            && !fields.iter().any(|(held, _)| held == name)
        {
            fields.push((name.clone(), ValueType::Text));
        }
    }
    exchange(
        loaded,
        exchange_decl,
        target,
        fields,
        unit,
        Origin::Acknowledged,
    )
}

pub fn safe(
    loaded: &Loaded,
    item: &SafePlanEntry,
    device: &str,
    target: &[(Name, Value)],
    unit: Option<u8>,
) -> Result<Action, LocalizedText> {
    let kind = endpoint(loaded, &item.endpoint)?;
    let allowed = match &kind.safe {
        SafeDecl::Fixed(state) => state.verb.as_str() == item.target,
        SafeDecl::ByRole { positions, .. } => positions.iter().any(|position| {
            position
                .reach
                .as_ref()
                .is_some_and(|state| state.verb.as_str() == item.target)
        }),
        SafeDecl::None => false,
    };
    if !allowed {
        return Err(human_text!(
            "safe target is not a declared safety verb",
            "안전 목표가 선언한 안전 동작이 아님"
        ));
    }
    prepare(
        loaded,
        &Invoke {
            device: device.into(),
            endpoint: item.endpoint.clone(),
            call: String::new(),
            verb: item.target.clone(),
            channel: Some(item.channel.clone()),
            args: Vec::new(),
            deadline_ms: 0,
            artifact_dir: None,
        },
        target,
        unit,
    )
}

pub fn provided(loaded: &Loaded, group: Option<&Name>) -> Result<(), LocalizedText> {
    if group.is_some_and(|group| !loaded.driver.groups.contains(group)) {
        Err(human_text!(
            "capability group is not provided",
            "드라이버가 제공하지 않는 능력 그룹"
        ))
    } else {
        Ok(())
    }
}
