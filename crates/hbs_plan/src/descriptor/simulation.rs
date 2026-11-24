use hbs_bench::{
    descriptor::{Descriptor, IdentifyDecl, SettingAtom},
    template::{Template, TemplateContext, TemplatePart},
};
use hbs_schema::ValueType;

use super::{check::Check, templates::Fields};

/// A request's fields come from the declaration whose byte pattern it matches, not from
/// guessing a type from a placeholder name. Different capture names do not change the bytes.
pub(super) fn check(check: &mut Check, descriptor: &Descriptor) {
    let Some(sim) = &descriptor.sim else {
        return;
    };
    let mut sends: Vec<&Template> = descriptor.verbs.iter().map(|verb| &verb.send).collect();
    sends.extend(
        descriptor
            .readings
            .iter()
            .map(|reading| &reading.exchange.query),
    );
    sends.extend(descriptor.vendor.iter().map(|vendor| &vendor.action.send));
    for stream in &descriptor.streams {
        if let Some((start, stop)) = &stream.commands {
            sends.extend([start, stop]);
        }
    }
    for (name, sample) in &sim.samples {
        if !descriptor
            .streams
            .iter()
            .any(|stream| stream.name.value == name.value && stream.commands.is_none())
            || sample.value.is_empty()
            || sample.value.contains(['\r', '\n'])
        {
            check.bad(
                sample.range,
                hbs_schema::human_text!(
                    "spontaneous sample needs a declared passive stream and a nonempty line body",
                    "자발 표본에는 선언된 수동 스트림과 비어 있지 않은 본문 줄이 필요함"
                ),
            );
        }
    }
    if let Some(open) = &descriptor.normal_open {
        sends.push(&open.query);
    }
    if let Some(kick) = &descriptor.kick {
        sends.push(kick);
    }
    if let Some(health) = &descriptor.health {
        sends.push(&health.exchange.query);
    }
    if let IdentifyDecl::Query(exchange) = &descriptor.identify {
        sends.push(&exchange.query);
    }
    if let Some(exchange) = &descriptor.framing.error_drain {
        sends.push(&exchange.query);
    }
    let state: Fields = sim
        .state
        .iter()
        .map(|(name, value)| {
            (
                name.value.clone(),
                match value.value {
                    SettingAtom::Text(_) => ValueType::Text,
                    SettingAtom::Integer(_) => ValueType::Int,
                    SettingAtom::Bool(_) => ValueType::Bool,
                },
            )
        })
        .collect();
    for rule in &sim.rules {
        let mut schemas = Vec::new();
        for send in &sends {
            if !same_shape(&rule.request, send) {
                continue;
            }
            let mut fields = Vec::new();
            for (request_part, send_part) in rule.request.parts.iter().zip(&send.parts) {
                if let TemplatePart::Placeholder { name, .. } = &request_part.value
                    && let Some(typed) = check.result.placeholders.iter().find(|typed| {
                        typed.context == TemplateContext::Send
                            && typed.template_range == send.range
                            && typed.local_range == send_part.range
                    })
                {
                    fields.push((name.clone(), typed.value_type.clone()));
                }
            }
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            fields.dedup();
            schemas.push(fields);
        }
        let fields = match schemas.first() {
            Some(first) if schemas.iter().all(|schema| schema == first) => first.clone(),
            Some(_) => {
                check.bad(
                    rule.request.range,
                    hbs_schema::human_text!(
                        "sim request matches incompatible parameter schemas",
                        "시뮬레이션 요청이 서로 다른 매개변수 스키마에 일치함"
                    ),
                );
                continue;
            }
            None => Vec::new(),
        };
        check.template(&rule.request, TemplateContext::SimRequest, &fields);
        for (target, capture) in &rule.captures {
            let destination = state
                .iter()
                .find(|(name, _)| name == &target.value)
                .map(|(_, kind)| kind);
            let source = fields
                .iter()
                .find(|(name, _)| name == &capture.value)
                .map(|(_, kind)| kind);
            // Text stores the exact captured token; no unit or enum meaning is inferred.
            if destination.is_none()
                || source.is_none()
                || (!matches!((destination, source), (Some(ValueType::Text), Some(_)))
                    && destination != source)
            {
                check.bad(
                    capture.range,
                    hbs_schema::human_text!(
                        "capture changes the declared sim state kind",
                        "캡처가 선언된 시뮬레이션 상태 종류를 바꿈"
                    ),
                );
            }
        }
        if let Some(reply) = &rule.reply {
            let mut fields = fields.clone();
            fields.extend(state.clone());
            check.template(reply, TemplateContext::SimReply, &fields);
            check.hex_map(reply, &fields, &rule.map, true);
            // The structural decoder checks the reverse word map and state names. Text
            // state is an explicitly open text domain, not an invented enumeration.
        }
        if let Some(choices) = &rule.reply_cases {
            let mut reply_fields = fields.clone();
            reply_fields.extend(state.clone());
            for (_, reply) in &choices.cases {
                check.template(reply, TemplateContext::SimReply, &reply_fields);
                check.hex_map(reply, &reply_fields, &[], true);
            }
        }
    }
}

fn same_shape(left: &Template, right: &Template) -> bool {
    left.parts.len() == right.parts.len()
        && left
            .parts
            .iter()
            .zip(&right.parts)
            .all(|(a, b)| match (&a.value, &b.value) {
                (TemplatePart::Literal(a), TemplatePart::Literal(b)) => a == b,
                (TemplatePart::Placeholder { .. }, TemplatePart::Placeholder { .. }) => true,
                _ => false,
            })
}
