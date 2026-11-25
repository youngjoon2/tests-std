//! Match whole responses against declared parts, retaining neither a guessed field nor
//! a successful prefix. More than one complete split is an explicit ambiguity.
use crate::format;
use hbs_bench::descriptor::WordMap;
use hbs_bench::template::{Register, Template, TemplatePart, ValueFormat};
use hbs_schema::{Name, UnitTable, Value, ValueType};

pub const MAX_BYTES: usize = 65_536;
const MATCH_STEPS: usize = 131_072;

pub fn send(
    template: &Template,
    values: &[(Name, Value)],
    binary: bool,
) -> Result<Vec<u8>, String> {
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
                    return Err("register format needs binary framing".into());
                }
                text.push_str(&format::spell(format::named(values, name)?, format)?)
            }
        }
        if text.len() > MAX_BYTES {
            return Err("expanded template exceeds byte bound".into());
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

fn parts(template: &Template, binary: bool) -> Result<Vec<Part>, String> {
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
                            return Err("register format needs binary framing".into());
                        }
                        Some(layout.width.bytes())
                    }
                    _ => None,
                };
                if binary && width.is_none() {
                    return Err("binary capture has no fixed width".into());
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

pub fn fixed_bytes(template: &Template) -> Result<usize, String> {
    parts(template, true)?
        .iter()
        .try_fold(0_usize, |count, part| {
            let size = match part {
                Part::Literal(bytes) => bytes.len(),
                Part::Field {
                    width: Some(width), ..
                } => *width,
                _ => return Err("binary reply length is not fixed".into()),
            };
            count
                .checked_add(size)
                .filter(|count| *count <= MAX_BYTES)
                .ok_or_else(|| "binary reply exceeds bound".into())
        })
}

pub fn reply(
    template: &Template,
    bytes: &[u8],
    fields: &[(Name, ValueType)],
    map: &[WordMap],
    units: &UnitTable,
    binary: bool,
) -> Result<Vec<(Name, Value)>, String> {
    if bytes.len() > MAX_BYTES {
        return Err("reply exceeds byte bound".into());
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
            "reply does not match the whole declared template"
        } else {
            "reply has more than one complete interpretation"
        }
        .into());
    }
    matcher
        .answers
        .pop()
        .ok_or_else(|| "reply match disappeared".into())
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
    ) -> Result<(), String> {
        self.steps += 1;
        if self.steps > MATCH_STEPS {
            return Err("reply matching exceeds bounded work".into());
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
                        return Err("empty capture delimiter".into());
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
                    return Err("two variable captures have no delimiter".into());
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
                        return Err(format!("reply field {} is undeclared", name.as_str()));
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
