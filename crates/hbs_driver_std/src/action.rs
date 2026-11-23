//! Bind only the explicitly selected endpoint, member and declared data types.
use crate::{frame, load::Loaded, template};
use hbs_bench::{
    descriptor::{Exchange, WordMap},
    template::{Template, TemplatePart},
};
use hbs_catalog::{DeviceType, Param, ReadingClass, SafeDecl};
use hbs_schema::{Name, Origin, UnitTable, Value, ValueType};
use hbs_wire::device::{ArgValue, Invoke, SafePlanEntry};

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
) -> Result<Vec<(Name, Value)>, String> {
    let mut values = target.to_vec();
    if let Some(channels) = &loaded.descriptor.channels {
        let value = channel
            .ok_or("channel is required")?
            .parse::<u32>()
            .map_err(|_| "channel is not an integer")?;
        if value < channels.first.value || value - channels.first.value >= channels.count.value {
            return Err("channel is outside the declaration".into());
        }
        values.push((name("channel")?, Value::Int(i128::from(value))));
    } else if channel.is_some_and(|channel| !channel.starts_with("ep")) {
        return Err("no numbered channel is declared".into());
    }
    Ok(values)
}

pub fn name(text: &str) -> Result<Name, String> {
    Name::new(text).ok_or_else(|| format!("invalid declared name: {text}"))
}

fn arguments(
    raw: &[(String, ArgValue)],
    params: &[Param],
    units: &UnitTable,
) -> Result<Vec<(Name, Value)>, String> {
    if raw.iter().enumerate().any(|(index, (key, _))| {
        raw[..index].iter().any(|(prior, _)| prior == key)
            || !params.iter().any(|param| param.name.as_str() == key)
    }) {
        return Err("duplicate or undeclared argument".into());
    }
    params
        .iter()
        .filter_map(
            |param| match raw.iter().find(|(key, _)| key == param.name.as_str()) {
                Some((_, raw)) => Some(
                    hbs_wire::device::arg_from_wire(raw, &param.value_type, units)
                        .map(|value| (param.name.clone(), value))
                        .map_err(|e| format!("argument {}: {e:?}", param.name.as_str())),
                ),
                None => param
                    .default
                    .clone()
                    .map(|value| Ok((param.name.clone(), value)))
                    .or_else(|| {
                        param
                            .required
                            .then(|| Err(format!("missing argument {}", param.name.as_str())))
                    }),
            },
        )
        .collect()
}

pub fn endpoint<'a>(loaded: &'a Loaded, id: &str) -> Result<&'a DeviceType, String> {
    loaded
        .types
        .iter()
        .enumerate()
        .find(|(index, _)| id == format!("ep{}", index + 1))
        .map(|(_, kind)| kind)
        .ok_or_else(|| "unknown endpoint".into())
}

pub fn channel(loaded: &Loaded, endpoint: &str, channel: Option<&str>) -> Result<(), String> {
    if loaded.descriptor.channels.is_none() && channel.is_some_and(|channel| channel != endpoint) {
        return Err("channel does not belong to the endpoint".into());
    }
    Ok(())
}

pub fn prepare(
    loaded: &Loaded,
    call: &Invoke,
    target: &[(Name, Value)],
    unit: Option<u8>,
) -> Result<Action, String> {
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
                .ok_or("verb has no template")?;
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
                return Err("event reading requires subscribe".into());
            }
            let declared = loaded
                .descriptor
                .readings
                .iter()
                .find(|reading| reading.name.value == member)
                .ok_or("reading has no template")?;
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
            return Err("member is not declared on this endpoint".into());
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
) -> Result<Vec<u8>, String> {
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
) -> Result<Action, String> {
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
) -> Result<Action, String> {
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
) -> Result<Action, String> {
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
        return Err("safe target is not a declared safety verb".into());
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
        },
        target,
        unit,
    )
}

pub fn provided(loaded: &Loaded, group: Option<&Name>) -> Result<(), String> {
    if group.is_some_and(|group| !loaded.driver.groups.contains(group)) {
        Err("capability group is not provided".into())
    } else {
        Ok(())
    }
}
