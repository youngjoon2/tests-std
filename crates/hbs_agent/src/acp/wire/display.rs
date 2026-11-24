//! ACP v1 excerpts 4.1 / 5; prompt-turn usage/notices and agent-plan schema.
use super::*;
use crate::acp::display::*;

fn list<'a>(raw: &'a RawValue, path: &str) -> Result<Vec<&'a RawValue>, Invalid> {
    serde_json::from_str(raw.get()).map_err(|_| invalid(path, InvalidKind::WrongType))
}
fn count(raw: &RawValue, path: &str) -> Result<u64, Invalid> {
    serde_json::from_str(raw.get()).map_err(|_| invalid(path, InvalidKind::WrongType))
}
fn block(raw: &RawValue, path: &str) -> Result<ContentBlock, Invalid> {
    let fields = object(raw, path)?;
    let kind = string(&fields, "type", &format!("{path}.type"))?;
    Ok(if kind == "text" {
        ContentBlock::Text(string(&fields, "text", &format!("{path}.text"))?)
    } else {
        ContentBlock::Other {
            kind,
            raw: raw.to_owned(),
        }
    })
}
fn tool_content(raw: &RawValue, path: &str) -> Result<ToolContent, Invalid> {
    let fields = object(raw, path)?;
    let kind = string(&fields, "type", &format!("{path}.type"))?;
    Ok(match kind.as_str() {
        "content" => ToolContent::Content(block(
            required(&fields, "content", &format!("{path}.content"))?,
            &format!("{path}.content"),
        )?),
        "diff" => {
            let old = required(&fields, "oldText", &format!("{path}.oldText"))?;
            ToolContent::Diff {
                path: string(&fields, "path", &format!("{path}.path"))?,
                old_text: if old.get() == "null" {
                    OldText::NewFile
                } else {
                    OldText::Text(string(&fields, "oldText", &format!("{path}.oldText"))?)
                },
                new_text: string(&fields, "newText", &format!("{path}.newText"))?,
            }
        }
        "terminal" => ToolContent::Terminal {
            id: string(&fields, "terminalId", &format!("{path}.terminalId"))?,
        },
        _ => ToolContent::Unknown {
            kind,
            raw: raw.to_owned(),
        },
    })
}
pub(in crate::acp) fn display(message: &Message) -> Result<DisplayContent, Invalid> {
    let kind = update(message)?;
    let UpdateKind::Known(name) = &kind else {
        return Ok(DisplayContent::Raw(kind));
    };
    let params = params(message)?;
    let fields = object(
        required(&params, "update", "params.update")?,
        "params.update",
    )?;
    let text = |key: &str| string(&fields, key, &format!("params.update.{key}"));
    let optional = |key: &str| match fields.get(key) {
        Some(raw) if raw.get() != "null" => {
            optional_string(&fields, key, &format!("params.update.{key}"))
        }
        _ => Ok(None),
    };
    let required = |key: &str| super::required(&fields, key, &format!("params.update.{key}"));
    Ok(match name.as_str() {
        "user_message_chunk" | "agent_message_chunk" | "agent_thought_chunk" => {
            DisplayContent::Chunk(MessageChunk {
                speaker: match name.as_str() {
                    "user_message_chunk" => Speaker::User,
                    "agent_thought_chunk" => Speaker::Thought,
                    _ => Speaker::Agent,
                },
                message_id: optional("messageId")?,
                content: block(required("content")?, "params.update.content")?,
            })
        }
        "tool_call" | "tool_call_update" => DisplayContent::ToolCall(ToolCall {
            id: text("toolCallId")?,
            is_update: name == "tool_call_update",
            title: if name == "tool_call" {
                Some(text("title")?)
            } else {
                optional("title")?
            },
            kind: optional("kind")?.map(|v| match v.as_str() {
                "read" => ToolKind::Read,
                "edit" => ToolKind::Edit,
                "delete" => ToolKind::Delete,
                "move" => ToolKind::Move,
                "search" => ToolKind::Search,
                "execute" => ToolKind::Execute,
                "think" => ToolKind::Think,
                "fetch" => ToolKind::Fetch,
                "switch_mode" => ToolKind::SwitchMode,
                "other" => ToolKind::Other,
                _ => ToolKind::Unknown(v),
            }),
            status: optional("status")?.map(|v| match v.as_str() {
                "pending" => ToolStatus::Pending,
                "in_progress" => ToolStatus::InProgress,
                "completed" => ToolStatus::Completed,
                "failed" => ToolStatus::Failed,
                _ => ToolStatus::Unknown(v),
            }),
            content: fields
                .get("content")
                .filter(|raw| raw.get() != "null")
                .map(|raw| {
                    list(raw, "params.update.content")?
                        .into_iter()
                        .enumerate()
                        .map(|(i, raw)| tool_content(raw, &format!("params.update.content[{i}]")))
                        .collect()
                })
                .transpose()?,
            locations: fields
                .get("locations")
                .filter(|raw| raw.get() != "null")
                .map(|raw| {
                    list(raw, "params.update.locations")?
                        .into_iter()
                        .enumerate()
                        .map(|(i, raw)| {
                            let path = format!("params.update.locations[{i}]");
                            let fields = object(raw, &path)?;
                            Ok(ToolLocation {
                                path: string(&fields, "path", &format!("{path}.path"))?,
                                line: fields
                                    .get("line")
                                    .filter(|raw| raw.get() != "null")
                                    .map(|v| count(v, &format!("{path}.line")))
                                    .transpose()?,
                            })
                        })
                        .collect::<Result<_, Invalid>>()
                })
                .transpose()?,
        }),
        acp::config::UPDATE => {
            let raw = required(acp::config::OPTIONS)?;
            DisplayContent::Configuration(
                acp::config::decode(raw.get())
                    .map_err(|_| invalid(acp::config::OPTIONS, InvalidKind::InvalidValue))?,
            )
        }
        "plan" => DisplayContent::Plan(
            list(required("entries")?, "params.update.entries")?
                .into_iter()
                .enumerate()
                .map(|(i, raw)| {
                    let path = format!("params.update.entries[{i}]");
                    let fields = object(raw, &path)?;
                    Ok(PlanEntry {
                        content: string(&fields, "content", &format!("{path}.content"))?,
                        priority: string(&fields, "priority", &format!("{path}.priority"))?,
                        status: string(&fields, "status", &format!("{path}.status"))?,
                    })
                })
                .collect::<Result<_, Invalid>>()?,
        ),
        "usage_update" => DisplayContent::Usage(Usage {
            used: count(required("used")?, "params.update.used")?,
            size: count(required("size")?, "params.update.size")?,
            cost: fields
                .get("cost")
                .filter(|raw| raw.get() != "null")
                .map(|raw| {
                    let fields = object(raw, "params.update.cost")?;
                    let amount = super::required(&fields, "amount", "params.update.cost.amount")?;
                    if !amount
                        .get()
                        .starts_with(|c: char| c == '-' || c.is_ascii_digit())
                    {
                        return Err(invalid("params.update.cost.amount", InvalidKind::WrongType));
                    }
                    Ok(Cost {
                        amount: amount.to_owned(),
                        currency: string(&fields, "currency", "params.update.cost.currency")?,
                    })
                })
                .transpose()?,
        }),
        "notice" => {
            let title = text("title")?;
            if title.is_empty() {
                return Err(invalid("params.update.title", InvalidKind::InvalidValue));
            }
            DisplayContent::Notice(Notice {
                severity: match text("severity")?.as_str() {
                    "info" => Severity::Info,
                    "warning" => Severity::Warning,
                    "error" => Severity::Error,
                    v => Severity::Unknown(v.into()),
                },
                title,
                description: match fields.get("description") {
                    Some(raw) if raw.get() != "null" => optional("description")?,
                    _ => None,
                },
            })
        }
        _ => DisplayContent::Raw(kind),
    })
}
