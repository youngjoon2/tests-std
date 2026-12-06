use hbs_bench::{
    descriptor::{Descriptor, DescriptorKind, IdentifyDecl},
    template::TemplateContext,
};
use hbs_catalog::{DeviceType, Param, ReadingClass, ReadingField, SafeDecl, VendorDeclaration};
use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Name, Severity, TypeName, UnitTable,
    ValueType,
};
use hbs_text::ByteRange;

use super::{
    DescriptorValidation,
    templates::{self, Fields},
};

pub(super) struct Check {
    pub(super) result: DescriptorValidation,
    diagnostics: Vec<Diagnostic>,
}

impl Check {
    pub(super) fn bad(&mut self, range: ByteRange, message: hbs_schema::language::LocalizedText) {
        self.add(DescriptorKind::TemplateType, range, message);
    }

    fn add(
        &mut self,
        kind: DescriptorKind,
        range: ByteRange,
        message: hbs_schema::language::LocalizedText,
    ) {
        self.diagnostics.push(Diagnostic::paired(
            Severity::Error,
            kind.layer(),
            DiagnosticKind(kind.as_str()),
            range,
            message,
            DiagnosticData::None,
        ));
    }

    fn member(
        &mut self,
        at: ByteRange,
        candidates: Vec<Member<'_>>,
        groups: &[Name],
    ) -> Option<(Vec<Param>, Fields)> {
        let Some(first) = candidates.first() else {
            self.bad(
                at,
                hbs_schema::human_text!(
                    "member is not declared by an implemented type",
                    "구현한 타입에 선언되지 않은 멤버"
                ),
            );
            return None;
        };
        if candidates
            .iter()
            .any(|member| member.group.is_some_and(|group| !groups.contains(group)))
        {
            self.bad(
                at,
                hbs_schema::human_text!(
                    "member belongs to a group the driver does not provide",
                    "멤버가 드라이버가 제공하지 않는 그룹에 속함"
                ),
            );
            return None;
        }
        if candidates
            .iter()
            .any(|member| member.params != first.params || member.fields != first.fields)
        {
            self.bad(
                at,
                hbs_schema::human_text!(
                    "implemented types have incompatible member schemas",
                    "구현한 타입의 멤버 스키마가 서로 다름"
                ),
            );
            return None;
        }
        Some((first.params.to_vec(), templates::outputs(first.fields)))
    }
}

struct Member<'a> {
    group: Option<&'a Name>,
    params: &'a [Param],
    fields: &'a [ReadingField],
}

pub(super) fn validate(
    descriptor: &Descriptor,
    types: &[DeviceType],
    groups: &[Name],
    pack: &TypeName,
    driver: &TypeName,
    units: &UnitTable,
) -> Decoded<DescriptorValidation> {
    let mut check = Check {
        result: DescriptorValidation {
            placeholders: Vec::new(),
            safety: Vec::new(),
            vendor: Vec::new(),
        },
        diagnostics: Vec::new(),
    };
    check.parameters(&descriptor.settings, units, true);
    let target = check.parameters(&descriptor.target, units, true);
    let mut common = templates::params(&target);
    if descriptor.channels.is_some() {
        match Name::new("channel") {
            Some(name) => common.push((name, ValueType::Int)),
            None => check.bad(
                descriptor.range,
                hbs_schema::human_text!("channel name is invalid", "채널 이름 형식 오류"),
            ),
        }
    }
    for group in groups {
        if !types.iter().any(|kind| kind.groups.contains(group)) {
            check.bad(
                descriptor.range,
                hbs_schema::human_text!(
                    "unknown provided group {}",
                    "선언에서 찾을 수 없는 제공 그룹 {}",
                    group.as_str()
                ),
            );
        }
    }
    for verb in &descriptor.verbs {
        let members = types
            .iter()
            .filter_map(|kind| kind.verb(&verb.name.value))
            .map(|member| Member {
                group: member.group.as_ref(),
                params: &member.params,
                fields: &member.outputs,
            })
            .collect();
        if let Some((params, fields)) = check.member(verb.name.range, members, groups) {
            check.send(&verb.send, &common, &params);
            match &verb.reply {
                Some(reply) => check.reply(reply, &fields, &verb.map),
                None if !fields.is_empty() => check.bad(
                    verb.send.range,
                    hbs_schema::human_text!(
                        "declared outputs have no reply template",
                        "선언한 출력에 응답 템플릿이 없음"
                    ),
                ),
                None => {}
            }
        }
    }
    for reading in &descriptor.readings {
        let members = types
            .iter()
            .filter_map(|kind| kind.reading(&reading.name.value))
            .map(|member| Member {
                group: member.group.as_ref(),
                params: &member.params,
                fields: &member.fields,
            })
            .collect();
        if let Some((params, fields)) = check.member(reading.name.range, members, groups) {
            check.send(&reading.exchange.query, &common, &params);
            check.reply(&reading.exchange.reply, &fields, &reading.exchange.map);
        }
    }
    for stream in &descriptor.streams {
        let mut members = Vec::new();
        for kind in types {
            if let Some(reading) = kind.reading(&stream.name.value)
                && reading.class == ReadingClass::Event
            {
                members.push(Member {
                    group: reading.group.as_ref(),
                    params: &reading.params,
                    fields: &reading.fields,
                });
            }
            if let Some(member) = kind.stream(&stream.name.value) {
                let fields = member.records.as_ref().and_then(|name| kind.reading(name));
                if let Some(fields) = fields {
                    members.push(Member {
                        group: member.group.as_ref(),
                        params: &member.params,
                        fields: &fields.fields,
                    });
                } else {
                    check.bad(
                        stream.name.range,
                        hbs_schema::human_text!(
                            "stream has no declared record reading",
                            "스트림에 선언된 기록 읽기가 없음"
                        ),
                    );
                }
            }
        }
        if let Some((params, fields)) = check.member(stream.name.range, members, groups) {
            if let Some((start, stop)) = &stream.commands {
                check.send(start, &common, &params);
                let mut stop_fields = common.clone();
                stop_fields.extend(templates::params(&params));
                check.template(stop, TemplateContext::Send, &stop_fields);
            } else if params.iter().any(|p| p.required) {
                check.bad(
                    stream.name.range,
                    hbs_schema::human_text!(
                        "passive subscription cannot supply required command parameters",
                        "수동 구독은 필수 명령 매개변수를 제공할 수 없음"
                    ),
                );
            }
            check.reply(&stream.reply, &fields, &stream.map);
        }
    }
    for vendor in &descriptor.vendor {
        if pack.as_str().split('.').next() != Some(vendor.vendor.value.as_str()) {
            check.bad(
                vendor.vendor.range,
                hbs_schema::human_text!(
                    "vendor is not the first segment of the pack id",
                    "벤더가 팩 ID의 첫 구간과 다름"
                ),
            );
        }
        let params = check.parameters(&vendor.params, units, false);
        check.send(&vendor.action.send, &common, &params);
        if let Some(reply) = &vendor.action.reply {
            // Vendor parameters declare inputs only; no output schema is implicit.
            check.reply(reply, &Vec::new(), &vendor.action.map);
        }
        for kind in types {
            check.result.vendor.push(VendorDeclaration {
                device_type: kind.id.clone(),
                vendor: vendor.vendor.value.clone(),
                action: vendor.action.name.value.clone(),
                pack: pack.clone(),
                driver: driver.clone(),
                params: params.clone(),
            });
        }
    }
    let device_common = templates::params(&target);
    if let IdentifyDecl::Query(exchange) = &descriptor.identify {
        check.send(&exchange.query, &device_common, &[]);
        let mut fields: Fields = templates::names(&exchange.reply)
            .into_iter()
            .map(|name| (name.clone(), ValueType::Text))
            .collect();
        fields.sort_by(|a, b| a.0.cmp(&b.0));
        fields.dedup();
        check.reply(&exchange.reply, &fields, &exchange.map);
    }
    if let Some(open) = &descriptor.normal_open {
        check.send(&open.query, &device_common, &[]);
        check.reply(&open.reply, &Vec::new(), &open.map);
    }
    if let Some(kick) = &descriptor.kick {
        check.send(kick, &device_common, &[]);
    }
    if let Some(health) = &descriptor.health {
        check.send(&health.exchange.query, &device_common, &[]);
        let status = Name::new("status");
        let words: Option<Vec<_>> = ["healthy", "unhealthy"]
            .into_iter()
            .map(Name::new)
            .collect();
        if let (Some(status), Some(words)) = (status, words) {
            check.reply(
                &health.exchange.reply,
                &vec![(status, ValueType::Enum(words))],
                &health.exchange.map,
            );
        } else {
            check.bad(
                descriptor.range,
                hbs_schema::human_text!("health vocabulary is invalid", "상태 어휘가 잘못됨"),
            );
        }
    }
    if let Some(exchange) = &descriptor.framing.error_drain {
        check.send(&exchange.query, &common, &[]);
        check.reply(&exchange.reply, &Vec::new(), &exchange.map);
    }
    super::simulation::check(&mut check, descriptor);
    safety(&mut check, descriptor, types);
    // The optional consistency assertion has exactly the selected safe verb's input schema.
    if let Some(safe) = &descriptor.safe
        && let Some(verb) = descriptor
            .verbs
            .iter()
            .find(|verb| verb.send.text == safe.send.text)
    {
        let fields: Fields = check
            .result
            .placeholders
            .iter()
            .filter(|part| {
                part.template_range == verb.send.range && part.context == TemplateContext::Send
            })
            .map(|part| (part.name.clone(), part.value_type.clone()))
            .collect();
        let mut fields = fields;
        fields.sort_by(|a, b| a.0.cmp(&b.0));
        fields.dedup();
        check.template(&safe.send, TemplateContext::Send, &fields);
    }
    check.diagnostics.sort_by(|a, b| {
        (a.range.start, a.range.end, a.kind.0).cmp(&(b.range.start, b.range.end, b.kind.0))
    });
    // One bad token can violate several rules; keep one diagnostic with all reasons.
    check.diagnostics.dedup_by(|later, earlier| {
        if later.range == earlier.range && later.kind == earlier.kind {
            if later.words() != earlier.words() {
                // Both languages: the reasons joined in each (package UXR-FIN2; the Korean was
                // left with the first reason only when the words were fields).
                let (first, then) = (earlier.words(), later.words());
                let joined = hbs_schema::language::LocalizedText {
                    english: format!("{}; {}", first.english, then.english),
                    korean: format!("{}; {}", first.korean, then.korean),
                };
                earlier.reword(joined);
            }
            true
        } else {
            false
        }
    });
    Decoded {
        value: check.diagnostics.is_empty().then_some(check.result),
        diagnostics: check.diagnostics,
    }
}

fn safety(check: &mut Check, descriptor: &Descriptor, types: &[DeviceType]) {
    for kind in types {
        let states: Vec<_> = match &kind.safe {
            SafeDecl::None => Vec::new(),
            SafeDecl::Fixed(state) => vec![state],
            SafeDecl::ByRole { positions, .. } => positions
                .iter()
                .filter_map(|position| position.reach.as_ref())
                .collect(),
        };
        for state in states {
            check
                .result
                .safety
                .push((kind.id.clone(), state.verb.clone()));
        }
    }
    check.result.safety.sort();
    check.result.safety.dedup();
    let missing: Vec<_> = check
        .result
        .safety
        .iter()
        .filter(|(_, name)| !descriptor.verbs.iter().any(|verb| verb.name.value == *name))
        .map(|(kind, name)| format!("{kind}.{}", name.as_str()))
        .collect();
    if !missing.is_empty() {
        check.add(
            DescriptorKind::SafeVerbMissing,
            descriptor.range,
            hbs_schema::human_text!(
                "missing safety verbs: {}",
                "안전 명령이 빠짐: {}",
                missing.join(", ")
            ),
        );
    } else if let Some(safe) = &descriptor.safe {
        let matches = check.result.safety.iter().any(|(_, name)| {
            descriptor.verbs.iter().any(|verb| {
                verb.name.value == *name && verb.send.text.as_bytes() == safe.send.text.as_bytes()
            })
        });
        if !matches {
            check.add(
                DescriptorKind::SafeSendMismatch,
                safe.send.range,
                hbs_schema::human_text!(
                    "safe.send does not equal a type-declared safety verb send",
                    "safe.send가 타입이 선언한 안전 명령의 송신과 다름"
                ),
            );
        }
    }
}
