//! ACP v1 excerpts 4.1 / 5; prompt-turn usage/notices and agent-plan schema.
use super::*;
use crate::acp::display::*;
use hbs_wire::acp::names as acp_names;

fn list<'a>(raw: &'a RawValue, path: &str) -> Result<Vec<&'a RawValue>, Invalid> {
    serde_json::from_str(raw.get()).map_err(|_| invalid(path, InvalidKind::WrongType))
}
fn count(raw: &RawValue, path: &str) -> Result<u64, Invalid> {
    serde_json::from_str(raw.get()).map_err(|_| invalid(path, InvalidKind::WrongType))
}
fn block(raw: &RawValue, path: &str) -> Result<ContentBlock, Invalid> {
    let fields = object(raw, path)?;
    let kind = string(
        &fields,
        acp_names::TYPE,
        &acp_names::member(path, acp_names::TYPE),
    )?;
    Ok(if kind == acp_names::TEXT {
        ContentBlock::Text(string(
            &fields,
            acp_names::TEXT,
            &acp_names::member(path, acp_names::TEXT),
        )?)
    } else {
        ContentBlock::Other {
            kind,
            raw: raw.to_owned(),
        }
    })
}
fn tool_content(raw: &RawValue, path: &str) -> Result<ToolContent, Invalid> {
    let fields = object(raw, path)?;
    let kind = string(
        &fields,
        acp_names::TYPE,
        &acp_names::member(path, acp_names::TYPE),
    )?;
    Ok(match kind.as_str() {
        acp_names::CONTENT => ToolContent::Content(block(
            required(
                &fields,
                acp_names::CONTENT,
                &acp_names::member(path, acp_names::CONTENT),
            )?,
            &acp_names::member(path, acp_names::CONTENT),
        )?),
        acp_names::DIFF => {
            let old = required(
                &fields,
                acp_names::OLD_TEXT,
                &acp_names::member(path, acp_names::OLD_TEXT),
            )?;
            ToolContent::Diff {
                path: string(
                    &fields,
                    acp_names::PATH,
                    &acp_names::member(path, acp_names::PATH),
                )?,
                old_text: if old.get() == "null" {
                    OldText::NewFile
                } else {
                    OldText::Text(string(
                        &fields,
                        acp_names::OLD_TEXT,
                        &acp_names::member(path, acp_names::OLD_TEXT),
                    )?)
                },
                new_text: string(
                    &fields,
                    acp_names::NEW_TEXT,
                    &acp_names::member(path, acp_names::NEW_TEXT),
                )?,
            }
        }
        acp_names::TERMINAL => ToolContent::Terminal {
            id: string(
                &fields,
                acp_names::TERMINAL_ID,
                &acp_names::member(path, acp_names::TERMINAL_ID),
            )?,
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
        required(&params, acp_names::UPDATE, acp_names::PARAMS_UPDATE)?,
        acp_names::PARAMS_UPDATE,
    )?;
    let text = |key: &str| {
        string(
            &fields,
            key,
            &acp_names::member(acp_names::PARAMS_UPDATE, key),
        )
    };
    let optional = |key: &str| match fields.get(key) {
        Some(raw) if raw.get() != "null" => optional_string(
            &fields,
            key,
            &acp_names::member(acp_names::PARAMS_UPDATE, key),
        ),
        _ => Ok(None),
    };
    let required = |key: &str| {
        super::required(
            &fields,
            key,
            &acp_names::member(acp_names::PARAMS_UPDATE, key),
        )
    };
    Ok(match name.as_str() {
        acp_names::USER_MESSAGE_CHUNK
        | acp_names::AGENT_MESSAGE_CHUNK
        | acp_names::AGENT_THOUGHT_CHUNK => DisplayContent::Chunk(MessageChunk {
            speaker: match name.as_str() {
                acp_names::USER_MESSAGE_CHUNK => Speaker::User,
                acp_names::AGENT_THOUGHT_CHUNK => Speaker::Thought,
                _ => Speaker::Agent,
            },
            message_id: optional(acp_names::MESSAGE_ID)?,
            content: block(
                required(acp_names::CONTENT)?,
                acp_names::PARAMS_UPDATE_CONTENT,
            )?,
        }),
        acp_names::TOOL_CALL_PATH | acp_names::TOOL_CALL_UPDATE => {
            DisplayContent::ToolCall(ToolCall {
                id: text(acp_names::TOOL_CALL_ID)?,
                is_update: name == acp_names::TOOL_CALL_UPDATE,
                title: if name == acp_names::TOOL_CALL_PATH {
                    Some(text(acp_names::TITLE)?)
                } else {
                    optional(acp_names::TITLE)?
                },
                kind: optional(acp_names::KIND)?.map(|s| ToolKind::parse(&s)),
                status: optional(acp_names::STATUS)?.map(|v| match v.as_str() {
                    acp_names::PENDING => ToolStatus::Pending,
                    acp_names::IN_PROGRESS => ToolStatus::InProgress,
                    acp_names::COMPLETED => ToolStatus::Completed,
                    acp_names::FAILED => ToolStatus::Failed,
                    _ => ToolStatus::Unknown(v),
                }),
                content: fields
                    .get(acp_names::CONTENT)
                    .filter(|raw| raw.get() != "null")
                    .map(|raw| {
                        list(raw, acp_names::PARAMS_UPDATE_CONTENT)?
                            .into_iter()
                            .enumerate()
                            .map(|(i, raw)| {
                                tool_content(
                                    raw,
                                    &acp_names::indexed(
                                        acp_names::PARAMS_UPDATE,
                                        acp_names::CONTENT,
                                        i,
                                    ),
                                )
                            })
                            .collect()
                    })
                    .transpose()?,
                locations: fields
                    .get(acp_names::LOCATIONS)
                    .filter(|raw| raw.get() != "null")
                    .map(|raw| {
                        list(raw, acp_names::PARAMS_UPDATE_LOCATIONS)?
                            .into_iter()
                            .enumerate()
                            .map(|(i, raw)| {
                                let path = acp_names::indexed(
                                    acp_names::PARAMS_UPDATE,
                                    acp_names::LOCATIONS,
                                    i,
                                );
                                let fields = object(raw, &path)?;
                                Ok(ToolLocation {
                                    path: string(
                                        &fields,
                                        acp_names::PATH,
                                        &acp_names::member(&path, acp_names::PATH),
                                    )?,
                                    line: fields
                                        .get(acp_names::LINE)
                                        .filter(|raw| raw.get() != "null")
                                        .map(|v| {
                                            count(v, &acp_names::member(&path, acp_names::LINE))
                                        })
                                        .transpose()?,
                                })
                            })
                            .collect::<Result<_, Invalid>>()
                    })
                    .transpose()?,
            })
        }
        acp::config::UPDATE => {
            let raw = required(acp::config::OPTIONS)?;
            DisplayContent::Configuration(
                acp::config::decode(raw.get())
                    .map_err(|_| invalid(acp::config::OPTIONS, InvalidKind::InvalidValue))?,
            )
        }
        acp_names::PLAN => DisplayContent::Plan(
            list(
                required(acp_names::ENTRIES)?,
                acp_names::PARAMS_UPDATE_ENTRIES,
            )?
            .into_iter()
            .enumerate()
            .map(|(i, raw)| {
                let path = acp_names::indexed(acp_names::PARAMS_UPDATE, acp_names::ENTRIES, i);
                let fields = object(raw, &path)?;
                Ok(PlanEntry {
                    content: string(
                        &fields,
                        acp_names::CONTENT,
                        &acp_names::member(&path, acp_names::CONTENT),
                    )?,
                    priority: string(
                        &fields,
                        acp_names::PRIORITY,
                        &acp_names::member(&path, acp_names::PRIORITY),
                    )?,
                    status: string(
                        &fields,
                        acp_names::STATUS,
                        &acp_names::member(&path, acp_names::STATUS),
                    )?,
                })
            })
            .collect::<Result<_, Invalid>>()?,
        ),
        acp_names::USAGE_UPDATE => DisplayContent::Usage(Usage {
            used: count(required(acp_names::USED)?, acp_names::PARAMS_UPDATE_USED)?,
            size: count(required(acp_names::SIZE)?, acp_names::PARAMS_UPDATE_SIZE)?,
            cost: fields
                .get(acp_names::COST)
                .filter(|raw| raw.get() != "null")
                .map(|raw| {
                    let fields = object(raw, acp_names::PARAMS_UPDATE_COST)?;
                    let amount = super::required(
                        &fields,
                        acp_names::AMOUNT,
                        acp_names::PARAMS_UPDATE_COST_AMOUNT,
                    )?;
                    if !amount
                        .get()
                        .starts_with(|c: char| c == '-' || c.is_ascii_digit())
                    {
                        return Err(invalid(
                            acp_names::PARAMS_UPDATE_COST_AMOUNT,
                            InvalidKind::WrongType,
                        ));
                    }
                    Ok(Cost {
                        amount: amount.to_owned(),
                        currency: string(
                            &fields,
                            acp_names::CURRENCY,
                            acp_names::PARAMS_UPDATE_COST_CURRENCY,
                        )?,
                    })
                })
                .transpose()?,
        }),
        acp_names::NOTICE => {
            let title = text(acp_names::TITLE)?;
            if title.is_empty() {
                return Err(invalid(
                    acp_names::PARAMS_UPDATE_TITLE,
                    InvalidKind::InvalidValue,
                ));
            }
            DisplayContent::Notice(Notice {
                severity: match text(acp_names::SEVERITY)?.as_str() {
                    acp_names::INFO => Severity::Info,
                    acp_names::WARNING => Severity::Warning,
                    acp_names::ERROR => Severity::Error,
                    v => Severity::Unknown(v.into()),
                },
                title,
                description: match fields.get(acp_names::DESCRIPTION) {
                    Some(raw) if raw.get() != "null" => optional(acp_names::DESCRIPTION)?,
                    _ => None,
                },
            })
        }
        _ => DisplayContent::Raw(kind),
    })
}
