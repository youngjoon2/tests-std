use super::*;
use crate::template::{TemplatePart, ValueFormat};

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
                    "HID reports require fixed-width hex framing",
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
                        &format!("HID is missing {key}"),
                    ),
                    (None, Some(setting)) if setting.type_word.value != "int" => self.add(
                        DescriptorKind::ValueType,
                        setting.type_word.range,
                        "HID report settings require int",
                    ),
                    (Some((_, value)), _) if !matches!(&value.value,SettingAtom::Integer(n) if (min..=max).contains(n)) => {
                        self.add(
                            DescriptorKind::ValueOutOfRange,
                            value.range,
                            &format!("HID {key} is outside {min}..{max}"),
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
                self.add(DescriptorKind::TemplateType, template.range, "device-wide identify, health and kick cannot select a channel");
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
                        "SLCAN value format needs SLCAN framing",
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
                        self.add(DescriptorKind::TemplateSyntax, template.range, "hex framing needs two-digit byte literals and fixed-width hex or register placeholders");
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
                        "register format needs hex, modbus_rtu or modbus_tcp framing",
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
                    "health requires a nonempty map with at least one healthy response",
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
                    "health reply requires one status word",
                );
            }
            for item in &health.exchange.map {
                if !matches!(item.value.value.as_str(), "healthy" | "unhealthy") {
                    self.add(
                        DescriptorKind::WordUnknown,
                        item.value.range,
                        "unknown health status word",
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
