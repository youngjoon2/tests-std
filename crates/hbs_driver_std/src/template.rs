//! Match whole responses against declared parts, retaining neither a guessed field nor
//! a successful prefix. More than one complete split is an explicit ambiguity.
use crate::format;
use hbs_bench::descriptor::WordMap;
use hbs_bench::template::{Register, Template, TemplatePart, ValueFormat};
use hbs_schema::{Name, UnitTable, Value, ValueType, human_text, language::LocalizedText};

pub const MAX_BYTES: usize = 65_536;
const MATCH_STEPS: usize = 131_072;

fn register_needs_binary() -> LocalizedText {
    human_text!(
        "register format needs binary framing",
        "레지스터 형식은 이진 프레이밍이 필요함"
    )
}

pub fn send(
    template: &Template,
    values: &[(Name, Value)],
    binary: bool,
) -> Result<Vec<u8>, LocalizedText> {
    let mut text = String::new();
    for part in &template.parts {
        match &part.value {
            TemplatePart::Literal(literal) => text.push_str(literal),
            TemplatePart::Placeholder { name, format } => {
                if !binary
                    && matches!(
                        format,
                        ValueFormat::Decimal {
                            register: Some(_),
                            ..
                        } | ValueFormat::Integer { .. }
                    )
                {
                    return Err(register_needs_binary());
                }
                text.push_str(&format::spell(format::named(values, name)?, format)?)
            }
        }
        if text.len() > MAX_BYTES {
            return Err(human_text!(
                "expanded template exceeds byte bound",
                "펼친 템플릿이 바이트 한도를 넘음"
            ));
        }
    }
    if binary {
        format::unhex(&text)
    } else {
        Ok(text.into_bytes())
    }
}

#[derive(Clone)]
enum Part {
    Literal(Vec<u8>),
    Field {
        name: Name,
        format: ValueFormat,
        width: Option<usize>,
    },
}

fn parts(template: &Template, binary: bool) -> Result<Vec<Part>, LocalizedText> {
    template
        .parts
        .iter()
        .map(|part| match &part.value {
            TemplatePart::Literal(text) => Ok(Part::Literal(if binary {
                format::unhex(text)?
            } else {
                text.as_bytes().to_vec()
            })),
            TemplatePart::Placeholder { name, format } => {
                let width = match format {
                    ValueFormat::Hex { width } => {
                        Some(usize::from(*width) / if binary { 2 } else { 1 })
                    }
                    ValueFormat::Decimal {
                        register: Some(Register { layout, .. }),
                        ..
                    }
                    | ValueFormat::Integer { layout } => {
                        if !binary {
                            return Err(register_needs_binary());
                        }
                        Some(layout.width.bytes())
                    }
                    _ => None,
                };
                if binary && width.is_none() {
                    return Err(human_text!(
                        "binary capture has no fixed width",
                        "이진 필드의 폭이 정해지지 않음"
                    ));
                }
                Ok(Part::Field {
                    name: name.clone(),
                    format: format.clone(),
                    width,
                })
            }
        })
        .collect()
}

pub fn fixed_bytes(template: &Template) -> Result<usize, LocalizedText> {
    parts(template, true)?
        .iter()
        .try_fold(0_usize, |count, part| {
            let size = match part {
                Part::Literal(bytes) => bytes.len(),
                Part::Field {
                    width: Some(width), ..
                } => *width,
                _ => {
                    return Err(human_text!(
                        "binary reply length is not fixed",
                        "이진 응답의 길이가 정해지지 않음"
                    ));
                }
            };
            count
                .checked_add(size)
                .filter(|count| *count <= MAX_BYTES)
                .ok_or_else(|| human_text!("binary reply exceeds bound", "이진 응답이 한도를 넘음"))
        })
}

pub fn reply(
    template: &Template,
    bytes: &[u8],
    fields: &[(Name, ValueType)],
    map: &[WordMap],
    units: &UnitTable,
    binary: bool,
) -> Result<Vec<(Name, Value)>, LocalizedText> {
    if bytes.len() > MAX_BYTES {
        return Err(human_text!(
            "reply exceeds byte bound",
            "응답이 바이트 한도를 넘음"
        ));
    }
    let parts = parts(template, binary)?;
    let mut matcher = Matcher {
        parts: &parts,
        bytes,
        fields,
        map,
        units,
        binary,
        steps: 0,
        answers: Vec::new(),
    };
    matcher.walk(0, 0, Vec::new())?;
    if matcher.answers.len() != 1 {
        return Err(if matcher.answers.is_empty() {
            human_text!(
                "reply does not match the whole declared template",
                "응답이 선언한 템플릿 전체와 맞지 않음"
            )
        } else {
            human_text!(
                "reply has more than one complete interpretation",
                "응답을 온전히 읽는 길이 둘 이상"
            )
        });
    }
    matcher
        .answers
        .pop()
        .ok_or_else(|| human_text!("reply match disappeared", "응답의 맞춤 결과가 사라짐"))
}

struct Matcher<'a> {
    parts: &'a [Part],
    bytes: &'a [u8],
    fields: &'a [(Name, ValueType)],
    map: &'a [WordMap],
    units: &'a UnitTable,
    binary: bool,
    steps: usize,
    answers: Vec<Vec<(Name, Value)>>,
}

impl Matcher<'_> {
    fn walk(
        &mut self,
        index: usize,
        position: usize,
        values: Vec<(Name, Value)>,
    ) -> Result<(), LocalizedText> {
        self.steps += 1;
        if self.steps > MATCH_STEPS {
            return Err(human_text!(
                "reply matching exceeds bounded work",
                "응답 맞추기가 일의 한도를 넘음"
            ));
        }
        if self.answers.len() > 1 {
            return Ok(());
        }
        let Some(part) = self.parts.get(index) else {
            if position == self.bytes.len() {
                self.answers.push(values);
            }
            return Ok(());
        };
        match part {
            Part::Literal(literal) => {
                if self.bytes[position..].starts_with(literal) {
                    self.walk(index + 1, position + literal.len(), values)?;
                }
            }
            Part::Field {
                name,
                format,
                width,
            } => {
                let name = name.clone();
                let format = format.clone();
                let dynamic_width = match format {
                    ValueFormat::SlcanAutoId => {
                        let Some(width) = crate::slcan::id_width(self.bytes.get(position)) else {
                            return Ok(());
                        };
                        Some(width)
                    }
                    ValueFormat::SlcanId { extended } => Some(if extended { 9 } else { 4 }),
                    ValueFormat::SlcanDlc => Some(1),
                    _ => *width,
                };
                let ends = if let Some(width) = dynamic_width.as_ref() {
                    vec![position.saturating_add(*width)]
                } else if let Some(Part::Literal(delimiter)) = self.parts.get(index + 1) {
                    if delimiter.is_empty() {
                        return Err(human_text!(
                            "empty capture delimiter",
                            "필드 구분자가 비어 있음"
                        ));
                    }
                    self.bytes[position..]
                        .windows(delimiter.len())
                        .enumerate()
                        .filter_map(|(offset, bytes)| {
                            (bytes == delimiter).then_some(position + offset)
                        })
                        .collect()
                } else if index + 1 == self.parts.len() {
                    vec![self.bytes.len()]
                } else {
                    return Err(human_text!(
                        "two variable captures have no delimiter",
                        "길이가 바뀌는 두 필드 사이에 구분자가 없음"
                    ));
                };
                for end in ends {
                    if end > self.bytes.len() {
                        continue;
                    }
                    let raw = if self.binary {
                        format::hex(&self.bytes[position..end])
                    } else {
                        match std::str::from_utf8(&self.bytes[position..end]) {
                            Ok(text) => text.into(),
                            Err(_) => continue,
                        }
                    };
                    let Some((_, kind)) = self.fields.iter().find(|(held, _)| held == &name) else {
                        let field = name.as_str();
                        return Err(human_text!(
                            "reply field {field} is undeclared",
                            "선언하지 않은 응답 필드: {field}"
                        ));
                    };
                    let Ok(value) = format::parse(&raw, &format, kind, self.map, self.units) else {
                        continue;
                    };
                    let mut extended = values.clone();
                    if let Some((_, prior)) = extended.iter().find(|(held, _)| held == &name) {
                        if *prior != value {
                            continue;
                        }
                    } else {
                        extended.push((name.clone(), value));
                    }
                    self.walk(index + 1, end, extended)?;
                    if self.answers.len() > 1 {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}
