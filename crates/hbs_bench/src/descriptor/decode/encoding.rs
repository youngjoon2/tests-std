use super::*;
use crate::template::{TemplatePart, ValueFormat};
use hbs_schema::human_text;

impl Reader<'_> {
    pub(super) fn encoding(&mut self, descriptor: &Descriptor) {
        if let Some(transport) = descriptor
            .transport
            .as_ref()
            .filter(|t| t.kind.value.as_str() == "hid")
        {
            if descriptor.framing.kind != FramingKind::HexFrame {
                self.add(
                    DescriptorKind::KeyConflict,
                    descriptor.framing.range,
                    human_text!(
                        "HID reports require fixed-width hex framing",
                        "HID 보고에는 고정 폭 16진 프레이밍이 필요함"
                    ),
                );
            }
            for (key, min, max) in [
                ("input_id", 0, 255),
                ("output_id", 0, 255),
                ("input_bytes", 1, 65535),
                ("output_bytes", 1, 65535),
            ] {
                let constant = transport
                    .values
                    .iter()
                    .find(|(n, _)| n.value.as_str() == key);
                let setting = descriptor
                    .settings
                    .iter()
                    .find(|item| item.name.as_str() == key);
                match (constant, setting) {
                    (None, None) => self.add(
                        DescriptorKind::KeyMissing,
                        transport.kind.range,
                        human_text!("HID is missing {key}", "HID에 없는 키: `{key}`"),
                    ),
                    (None, Some(setting)) if setting.type_word.value != "int" => self.add(
                        DescriptorKind::ValueType,
                        setting.type_word.range,
                        human_text!(
                            "HID report settings require int",
                            "HID 보고 설정에 필요한 타입: `int`"
                        ),
                    ),
                    (Some((_, value)), _) if !matches!(&value.value,SettingAtom::Integer(n) if (min..=max).contains(n)) => {
                        self.add(
                            DescriptorKind::ValueOutOfRange,
                            value.range,
                            human_text!(
                                "HID {key} is outside {min}..{max}",
                                "HID `{key}` 값이 {min}..{max} 범위 밖임"
                            ),
                        )
                    }
                    _ => {}
                }
            }
        }
        let mut device_templates = Vec::new();
        if let IdentifyDecl::Query(identity) = &descriptor.identify {
            exchange(&mut device_templates, identity);
        }
        if let Some(health) = &descriptor.health {
            exchange(&mut device_templates, &health.exchange);
        }
        if let Some(open) = &descriptor.normal_open {
            exchange(&mut device_templates, open);
        }
        device_templates.extend(descriptor.kick.iter());
        for template in device_templates {
            if template.parts.iter().any(|part| matches!(&part.value, TemplatePart::Placeholder { name, .. } if name.as_str() == "channel")) {
                self.add(
                    DescriptorKind::TemplateType,
                    template.range,
                    human_text!(
                        "device-wide identify, health and kick cannot select a channel",
                        "장비 전체에 걸치는 `identify`, `health`, `kick` 키는 채널을 고를 수 없다"
                    ),
                );
            }
        }
        if descriptor.framing.kind != FramingKind::Slcan {
            for template in templates(descriptor) {
                if template.parts.iter().any(|part| {
                    matches!(
                        &part.value,
                        TemplatePart::Placeholder {
                            format: ValueFormat::SlcanAutoId
                                | ValueFormat::SlcanId { .. }
                                | ValueFormat::SlcanDlc
                                | ValueFormat::SlcanData
                                | ValueFormat::SlcanOctets,
                            ..
                        }
                    )
                }) {
                    self.add(
                        DescriptorKind::TemplateType,
                        template.range,
                        human_text!(
                            "SLCAN value format needs SLCAN framing",
                            "SLCAN 값 형식에는 SLCAN 프레이밍이 필요함"
                        ),
                    );
                }
            }
        }
        if matches!(
            descriptor.framing.kind,
            FramingKind::HexFrame | FramingKind::ModbusRtu | FramingKind::ModbusTcp
        ) {
            for template in templates(descriptor) {
                for part in &template.parts {
                    let valid = match &part.value {
                        TemplatePart::Literal(text) => text.split_ascii_whitespace().all(|byte| {
                            byte.len() == 2 && byte.bytes().all(|digit| digit.is_ascii_hexdigit())
                        }),
                        TemplatePart::Placeholder { format, .. } => matches!(
                            format,
                            ValueFormat::Hex { .. }
                                | ValueFormat::Decimal {
                                    register: Some(_),
                                    ..
                                }
                                | ValueFormat::Integer { .. }
                        ),
                    };
                    if !valid {
                        self.add(
                            DescriptorKind::TemplateSyntax,
                            template.range,
                            human_text!(
                                "hex framing needs two-digit byte literals and fixed-width hex or register placeholders",
                                "16진 프레이밍에는 두 자리 바이트 글자와 고정 폭 16진이나 레지스터 자리표시만 쓴다"
                            ),
                        );
                        break;
                    }
                }
            }
        } else {
            for template in templates(descriptor) {
                if template.parts.iter().any(|part| {
                    matches!(
                        &part.value,
                        TemplatePart::Placeholder {
                            format: ValueFormat::Decimal {
                                register: Some(_),
                                ..
                            } | ValueFormat::Integer { .. },
                            ..
                        }
                    )
                }) {
                    self.add(
                        DescriptorKind::TemplateType,
                        template.range,
                        human_text!(
                            "register format needs hex, modbus_rtu or modbus_tcp framing",
                            "레지스터 형식에는 `hex`, `modbus_rtu`, `modbus_tcp` 가운데 하나의 프레이밍이 필요함"
                        ),
                    );
                }
            }
        }
        if let Some(health) = &descriptor.health {
            if !health
                .exchange
                .map
                .iter()
                .any(|item| item.value.value == "healthy")
            {
                self.add(
                    DescriptorKind::TemplateType,
                    health.exchange.reply.range,
                    human_text!(
                        "health requires a nonempty map with at least one healthy response",
                        "`health` 표에는 `healthy` 답이 하나 이상인 비지 않은 `map` 표가 필요함"
                    ),
                );
            }
            let placeholders: Vec<_> = health
                .exchange
                .reply
                .parts
                .iter()
                .filter_map(|part| match &part.value {
                    TemplatePart::Placeholder { name, format } => Some((name, format)),
                    _ => None,
                })
                .collect();
            if !matches!(placeholders.as_slice(), [(name, ValueFormat::Natural | ValueFormat::Word)] if name.as_str() == "status")
            {
                self.add(
                    DescriptorKind::TemplateType,
                    health.exchange.reply.range,
                    human_text!(
                        "health reply requires one status word",
                        "`health`의 답에는 `status` 낱말 하나가 필요함"
                    ),
                );
            }
            for item in &health.exchange.map {
                if !matches!(item.value.value.as_str(), "healthy" | "unhealthy") {
                    self.add(
                        DescriptorKind::WordUnknown,
                        item.value.range,
                        human_text!("unknown health status word", "모르는 `health` 상태 낱말"),
                    );
                }
            }
        }
    }
}

fn templates(descriptor: &Descriptor) -> Vec<&Template> {
    let mut result = Vec::new();
    for verb in descriptor
        .verbs
        .iter()
        .chain(descriptor.vendor.iter().map(|vendor| &vendor.action))
    {
        result.push(&verb.send);
        result.extend(verb.reply.iter());
    }
    for reading in &descriptor.readings {
        exchange(&mut result, &reading.exchange);
    }
    if let IdentifyDecl::Query(value) = &descriptor.identify {
        exchange(&mut result, value);
    }
    if let Some(open) = &descriptor.normal_open {
        exchange(&mut result, open);
    }
    if let Some(safe) = &descriptor.safe {
        result.push(&safe.send);
    }
    result.extend(descriptor.kick.iter());
    if let Some(health) = &descriptor.health {
        exchange(&mut result, &health.exchange);
    }
    for stream in &descriptor.streams {
        if let Some((start, stop)) = &stream.commands {
            result.extend([start, stop]);
        }
        result.push(&stream.reply);
    }
    if let Some(sim) = &descriptor.sim {
        for rule in &sim.rules {
            result.push(&rule.request);
            result.extend(rule.reply.iter());
            if let Some(choices) = &rule.reply_cases {
                result.extend(choices.cases.iter().map(|(_, template)| template));
            }
        }
    }
    if let Some(drain) = &descriptor.framing.error_drain {
        exchange(&mut result, drain);
    }
    result
}

fn exchange<'a>(templates: &mut Vec<&'a Template>, value: &'a Exchange) {
    templates.extend([&value.query, &value.reply]);
}
