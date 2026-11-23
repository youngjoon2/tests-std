use super::{Capability, Vector, VectorStep};
use crate::{LinkError, LinkErrorKind};
use hbs_engine::CallKind;
use hbs_record::SafePlanLine;
use hbs_schema::{Name, Quantity, TypeId, TypeName, UnitTable, Value};

// Product data is small. These bounds also apply to a caller-provided vector file.
pub const MAX_VECTOR_BYTES: usize = 256 * 1024;
pub const MAX_VECTORS: usize = 128;
pub const MAX_VECTOR_STEPS: usize = 512;

fn bad(line: usize, detail: impl std::fmt::Display) -> LinkError {
    LinkError {
        kind: LinkErrorKind::InvalidVector,
        loss: None,
        detail: format!("vector line {line}: {detail}"),
    }
}

fn name(text: &str, line: usize) -> Result<Name, LinkError> {
    Name::new(text).ok_or_else(|| bad(line, format!("invalid name {text}")))
}

fn number(text: &str, line: usize) -> Result<u64, LinkError> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad(line, "expected unsigned decimal"));
    }
    text.parse().map_err(|_| bad(line, "integer overflow"))
}

fn bytes(text: &str, line: usize) -> Result<Vec<u8>, LinkError> {
    if text.is_empty() {
        return Err(bad(line, "empty byte expectation"));
    }
    text.split(' ')
        .map(|byte| {
            if byte.len() != 2 || !byte.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(bad(
                    line,
                    "expected pairs of hex digits separated by one space",
                ));
            }
            u8::from_str_radix(byte, 16).map_err(|_| bad(line, "invalid hex byte"))
        })
        .collect()
}

fn value(kind: &str, text: &str, line: usize) -> Result<Value, LinkError> {
    match kind {
        "quantity" => Quantity::parse(text, &UnitTable::product())
            .map(Value::Quantity)
            .map_err(|e| bad(line, format!("{e:?}"))),
        "int" => text
            .parse()
            .map(Value::Int)
            .map_err(|_| bad(line, "invalid int")),
        "bool" => match text {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => Err(bad(line, "invalid bool")),
        },
        "word" => name(text, line).map(Value::Word),
        "text" => Ok(Value::Text(text.into())),
        "bytes" => bytes(text, line).map(Value::Bytes),
        "address" => number(text, line).map(Value::Address),
        _ => Err(bad(line, format!("unsupported value type {kind}"))),
    }
}

/// UTF-8, LF, a version line, then pipe-delimited records. No quoting or implicit defaults.
pub fn decode_vectors(text: &str) -> Result<Vec<Vector>, LinkError> {
    if text.len() > MAX_VECTOR_BYTES || text.contains('\r') || !text.ends_with('\n') {
        return Err(bad(1, "requires bounded LF text ending with LF"));
    }
    let mut lines = text.lines();
    if lines.next() != Some("hbs-vectors 1") {
        return Err(bad(1, "unsupported or missing version"));
    }
    let mut result: Vec<Vector> = Vec::new();
    let mut current: Option<Vector> = None;
    for (index, line) in lines.enumerate() {
        let line_no = index + 2;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields = line.split('|').collect::<Vec<_>>();
        if let ["vector", id, kind, capability, template] = fields.as_slice() {
            if current.is_some() || result.len() == MAX_VECTORS {
                return Err(bad(line_no, "nested vector or vector bound"));
            }
            let id = name(id, line_no)?;
            if result.iter().any(|vector| vector.id == id) {
                return Err(bad(line_no, "duplicate vector"));
            }
            current = Some(Vector {
                id,
                kind: TypeId::parse(kind).ok_or_else(|| bad(line_no, "invalid type id"))?,
                capability: match *capability {
                    "base" => Capability::Base,
                    "safety_eof" => Capability::SafetyEof,
                    other => Capability::Group(name(
                        other
                            .strip_prefix("group:")
                            .ok_or_else(|| bad(line_no, "invalid capability"))?,
                        line_no,
                    )?),
                },
                template: if *template == "*" {
                    None
                } else {
                    Some(
                        TypeName::new(template)
                            .ok_or_else(|| bad(line_no, "invalid template driver"))?,
                    )
                },
                steps: Vec::new(),
            });
            continue;
        }
        if fields == ["end"] {
            let vector = current
                .take()
                .ok_or_else(|| bad(line_no, "end outside vector"))?;
            if vector.steps.is_empty() {
                return Err(bad(line_no, "empty vector"));
            }
            result.push(vector);
            continue;
        }
        let vector = current
            .as_mut()
            .ok_or_else(|| bad(line_no, "step outside vector"))?;
        if let ["arg", key, kind, text] = fields.as_slice() {
            let Some(VectorStep::Invoke { args, .. }) = vector.steps.last_mut() else {
                return Err(bad(line_no, "argument must follow invoke"));
            };
            let key = name(key, line_no)?;
            if args.iter().any(|(held, _)| held == &key) {
                return Err(bad(line_no, "duplicate argument"));
            }
            args.push((key, value(kind, text, line_no)?));
            continue;
        }
        if let ["entry", channel, target, delay, grace] = fields.as_slice() {
            let Some(VectorStep::StoreSafePlan { entries, .. }) = vector.steps.last_mut() else {
                return Err(bad(line_no, "entry must follow safe-plan"));
            };
            if channel.is_empty() || entries.iter().any(|held| held.channel == *channel) {
                return Err(bad(line_no, "empty or duplicate channel"));
            }
            entries.push(SafePlanLine {
                channel: (*channel).into(),
                target: name(target, line_no)?,
                delay_ms: number(delay, line_no)?,
                grace_ms: number(grace, line_no)?,
            });
            continue;
        }
        if vector.steps.len() == MAX_VECTOR_STEPS {
            return Err(bad(line_no, "step bound"));
        }
        let step = match fields.as_slice() {
            ["declarations"] => VectorStep::Declarations,
            ["handshake", version] => VectorStep::Handshake(
                u32::try_from(number(version, line_no)?)
                    .map_err(|_| bad(line_no, "protocol overflow"))?,
            ),
            ["open"] => VectorStep::Open,
            ["check-open"] => VectorStep::CheckOpen,
            ["invoke", kind, member] => VectorStep::Invoke {
                kind: match *kind {
                    "verb" => CallKind::Verb,
                    "reading" => CallKind::Reading,
                    _ => return Err(bad(line_no, "invalid call kind")),
                },
                member: name(member, line_no)?,
                args: Vec::new(),
            },
            ["safe-plan", revision] => VectorStep::StoreSafePlan {
                revision: number(revision, line_no)?,
                entries: Vec::new(),
            },
            ["safe-declared", revision] => VectorStep::DeclaredSafePlan(number(revision, line_no)?),
            ["safe"] => VectorStep::Safe,
            ["cancel"] => VectorStep::Cancel,
            ["kick"] => VectorStep::Kick,
            ["health"] => VectorStep::Health,
            ["subscribe", member] => VectorStep::Subscribe {
                member: name(member, line_no)?,
            },
            ["credit"] => VectorStep::Credit,
            ["mark"] => VectorStep::Mark,
            ["eof-idle"] => VectorStep::EofIdle,
            ["eof-blocked"] => VectorStep::EofBlocked,
            ["eof-noninterruptible"] => VectorStep::EofNonInterruptible,
            ["bytes", hex, source] if !source.is_empty() => VectorStep::ExpectBytes {
                bytes: bytes(hex, line_no)?,
                source: (*source).into(),
            },
            ["reply", text] if !text.is_empty() => VectorStep::ExpectReply((*text).into()),
            ["twin"] => VectorStep::ExpectTwin,
            ["format", reason] if !reason.is_empty() => VectorStep::ExpectFormat((*reason).into()),
            ["error", kind]
                if matches!(
                    *kind,
                    "not_sent"
                        | "rejected"
                        | "outcome_unknown"
                        | "io"
                        | "unsupported"
                        | "out_of_range"
                ) =>
            {
                VectorStep::ExpectError((*kind).into())
            }
            ["close"] => VectorStep::Close,
            _ => return Err(bad(line_no, format!("unknown record: {line}"))),
        };
        vector.steps.push(step);
    }
    if current.is_some() || result.is_empty() {
        return Err(bad(text.lines().count(), "unfinished or absent vector"));
    }
    Ok(result)
}

/// The type-independent declarations/safety suite also covers external pack types. The
/// concrete type is substituted only at the documented type-id token, never in commands.
pub fn builtin_vectors(kind: &TypeId) -> Result<Vec<Vector>, LinkError> {
    let common =
        include_str!("../../../../conformance/common.vectors").replace("@TYPE@", &kind.to_string());
    let mut vectors = decode_vectors(&common)?;
    let extra: &[&str] = match kind.to_string().as_str() {
        "debugger@1" => &[include_str!("../../../../conformance/debugger@1.vectors")],
        "can@1" => &[include_str!("../../../../conformance/can@1.vectors")],
        "supply@1" => &[
            include_str!("../../../../conformance/supply@1.vectors"),
            include_str!("../../../../conformance/supply-serial@1.vectors"),
        ],
        "relay@1" => &[
            include_str!("../../../../conformance/relay@1.vectors"),
            include_str!("../../../../conformance/relay-hid@1.vectors"),
        ],
        _ => &[],
    };
    for text in extra {
        vectors.extend(decode_vectors(text)?);
    }
    Ok(vectors)
}
