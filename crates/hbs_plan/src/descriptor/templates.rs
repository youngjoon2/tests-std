use hbs_bench::{
    descriptor::WordMap,
    template::{Template, TemplateContext, TemplatePart, ValueFormat},
};
use hbs_catalog::{Param, ReadingField};
use hbs_schema::{Name, ValueType};

use super::{TypedPlaceholder, check::Check};

pub(super) type Fields = Vec<(Name, ValueType)>;

pub(super) fn params(params: &[Param]) -> Fields {
    params
        .iter()
        .map(|param| (param.name.clone(), param.value_type.clone()))
        .collect()
}

pub(super) fn outputs(fields: &[ReadingField]) -> Fields {
    fields
        .iter()
        .map(|field| (field.name.clone(), field.value_type.clone()))
        .collect()
}

pub(super) fn names(template: &Template) -> Vec<&Name> {
    template
        .parts
        .iter()
        .filter_map(|part| match &part.value {
            TemplatePart::Placeholder { name, .. } => Some(name),
            TemplatePart::Literal(_) => None,
        })
        .collect()
}

impl Check {
    pub(super) fn send(&mut self, template: &Template, common: &Fields, parameters: &[Param]) {
        let mut fields = common.clone();
        fields.extend(params(parameters));
        self.template(template, TemplateContext::Send, &fields);
        let names = names(template);
        for param in parameters.iter().filter(|param| param.required) {
            if !names.contains(&&param.name) {
                self.bad(
                    template.range,
                    hbs_schema::human_text!(
                        "required argument {} is not sent",
                        "보내지 않은 필수 인자: {}",
                        param.name.as_str()
                    ),
                );
            }
        }
    }

    pub(super) fn reply(&mut self, template: &Template, fields: &Fields, map: &[WordMap]) {
        self.template(template, TemplateContext::Reply, fields);
        self.hex_map(template, fields, map, false);
        let names = names(template);
        for (name, _) in fields {
            if !names.contains(&name) {
                self.bad(
                    template.range,
                    hbs_schema::human_text!(
                        "output {} is not captured",
                        "출력 {}의 캡처가 없음",
                        name.as_str()
                    ),
                );
            }
        }
        self.map(template, fields, map, false);
    }

    /// A binary enum has no numeric meaning until an explicit map supplies it.
    pub(super) fn hex_map(
        &mut self,
        template: &Template,
        fields: &Fields,
        map: &[WordMap],
        reverse: bool,
    ) {
        for part in &template.parts {
            let TemplatePart::Placeholder {
                name,
                format: ValueFormat::Hex { width },
            } = &part.value
            else {
                continue;
            };
            if !fields.iter().any(|(key, kind)| {
                key == name && matches!(kind, ValueType::Enum(_) | ValueType::Text)
            }) {
                continue;
            }
            if map.is_empty() {
                self.bad(
                    template.range,
                    hbs_schema::human_text!(
                        "hex word requires an explicit map",
                        "16진 낱말에 명시한 대응이 필요함"
                    ),
                );
                continue;
            }
            let mut seen = Vec::new();
            for entry in map {
                let token = if reverse {
                    &entry.value
                } else {
                    &entry.written
                };
                let normalized = token.value.to_ascii_lowercase();
                if token.value.len() != usize::from(*width)
                    || !token.value.bytes().all(|byte| byte.is_ascii_hexdigit())
                    || seen.contains(&normalized)
                {
                    self.bad(
                        token.range,
                        hbs_schema::human_text!(
                            "hex map needs distinct fixed-width byte spellings",
                            "16진 대응에는 서로 다른 고정 너비 바이트 철자가 필요함"
                        ),
                    );
                }
                seen.push(normalized);
            }
        }
    }

    pub(super) fn map(
        &mut self,
        template: &Template,
        fields: &Fields,
        map: &[WordMap],
        reverse: bool,
    ) {
        if map.is_empty() {
            return;
        }
        let mut captures = names(template);
        captures.sort();
        captures.dedup();
        let words = if captures.len() == 1 {
            fields
                .iter()
                .find(|(name, _)| name == captures[0])
                .and_then(|(_, kind)| {
                    if let ValueType::Enum(words) = kind {
                        Some(words)
                    } else {
                        None
                    }
                })
        } else {
            None
        };
        let Some(words) = words else {
            self.bad(
                template.range,
                hbs_schema::human_text!(
                    "map requires one declared enumeration capture",
                    "대응에는 선언된 열거값 캡처 하나가 필요함"
                ),
            );
            return;
        };
        for entry in map {
            let mapped = if reverse {
                &entry.written
            } else {
                &entry.value
            };
            if !words.iter().any(|word| word.as_str() == mapped.value) {
                self.bad(
                    template.range,
                    hbs_schema::human_text!(
                        "map names a word outside the declared enumeration",
                        "대응에 선언한 열거값 밖의 낱말이 있음"
                    ),
                );
            }
        }
    }

    pub(super) fn template(
        &mut self,
        template: &Template,
        context: TemplateContext,
        fields: &Fields,
    ) {
        for (index, (name, _)) in fields.iter().enumerate() {
            if fields[..index].iter().any(|(earlier, _)| earlier == name) {
                self.bad(
                    template.range,
                    hbs_schema::human_text!(
                        "ambiguous source for {}",
                        "{}의 원천이 둘 이상",
                        name.as_str()
                    ),
                );
            }
        }
        for part in &template.parts {
            let TemplatePart::Placeholder { name, format } = &part.value else {
                continue;
            };
            let Some((_, value_type)) = fields.iter().find(|(field, _)| field == name) else {
                self.bad(
                    template.range,
                    hbs_schema::human_text!(
                        "undeclared placeholder {}",
                        "선언되지 않은 자리표시자 {}",
                        name.as_str()
                    ),
                );
                continue;
            };
            let compatible = match (format, value_type) {
                (
                    ValueFormat::SlcanAutoId | ValueFormat::SlcanId { .. } | ValueFormat::SlcanDlc,
                    ValueType::Int,
                )
                | (ValueFormat::SlcanData | ValueFormat::SlcanOctets, ValueType::Bytes) => true,
                (ValueFormat::SlcanData | ValueFormat::SlcanOctets, ValueType::Text)
                    if context == TemplateContext::SimReply =>
                {
                    true
                }
                (ValueFormat::Hex { .. }, ValueType::Enum(_))
                    if context == TemplateContext::Reply =>
                {
                    true
                }
                // A sim reply's text state is the exact token a request captured: it writes the
                // fixed-width bytes back as they came, without a unit or a count (32.3.1).
                (
                    ValueFormat::Hex { .. }
                    | ValueFormat::Decimal {
                        register: Some(_), ..
                    }
                    | ValueFormat::Integer { .. },
                    ValueType::Text,
                ) if context == TemplateContext::SimReply => true,
                (ValueFormat::Decimal { unit, .. }, ValueType::Quantity(dimension)) => {
                    unit.dimension == *dimension
                }
                // An integer register carries an int only: no quantity (no step), no enum
                // (a binary word takes `hex` and a map), no bytes or address.
                (ValueFormat::Integer { .. }, ValueType::Int) => true,
                (
                    ValueFormat::Natural,
                    ValueType::Int | ValueType::Bool | ValueType::Text | ValueType::Enum(_),
                )
                | (ValueFormat::Word, ValueType::Text | ValueType::Enum(_))
                | (
                    ValueFormat::Hex { .. },
                    ValueType::Int | ValueType::Bytes | ValueType::Address,
                ) => true,
                _ => false,
            };
            if !compatible {
                let text = match (format, value_type) {
                    (ValueFormat::Integer { .. }, ValueType::Quantity(_)) => {
                        hbs_schema::human_text!(
                            "register without a step does not accept the quantity {}",
                            "배율 없는 레지스터가 받지 않는 양: {}",
                            name.as_str()
                        )
                    }
                    (
                        ValueFormat::Decimal {
                            register: Some(_), ..
                        },
                        kind,
                    ) if !matches!(kind, ValueType::Quantity(_)) => hbs_schema::human_text!(
                        "register with a step carries a quantity, not {}",
                        "배율 있는 레지스터는 양만 실음. 받지 않는 값: {}",
                        name.as_str()
                    ),
                    _ => hbs_schema::human_text!(
                        "format does not accept {}",
                        "형식이 {} 값을 받지 않음",
                        name.as_str()
                    ),
                };
                self.bad(template.range, text);
                continue;
            }
            self.result.placeholders.push(TypedPlaceholder {
                template_range: template.range,
                local_range: part.range,
                context,
                name: name.clone(),
                value_type: value_type.clone(),
            });
        }
    }
}
