use super::types::*;
use hbs_rpc::{Message, MessageKind, ObjectError, RawValue, object_fields};
use hbs_wire::acp;
use std::collections::{BTreeMap, BTreeSet};
mod display;
mod replay;
pub(super) use display::display;
pub use replay::ReplayDecoder;

type Fields<'a> = BTreeMap<String, &'a RawValue>;
pub(super) fn invalid(field: &str, kind: InvalidKind) -> Invalid {
    Invalid {
        field: field.into(),
        kind,
    }
}
pub(super) fn object<'a>(value: &'a RawValue, field: &str) -> Result<Fields<'a>, Invalid> {
    object_fields(value).map_err(|error| {
        invalid(
            field,
            match error {
                ObjectError::DuplicateKey { key } => InvalidKind::DuplicateKey { key },
                _ => InvalidKind::WrongType,
            },
        )
    })
}
fn required<'a>(fields: &Fields<'a>, key: &str, path: &str) -> Result<&'a RawValue, Invalid> {
    fields
        .get(key)
        .copied()
        .ok_or_else(|| invalid(path, InvalidKind::MissingField))
}
fn string(fields: &Fields<'_>, key: &str, path: &str) -> Result<String, Invalid> {
    serde_json::from_str(required(fields, key, path)?.get())
        .map_err(|_| invalid(path, InvalidKind::WrongType))
}
fn optional_string(fields: &Fields<'_>, key: &str, path: &str) -> Result<Option<String>, Invalid> {
    fields
        .get(key)
        .map(|_| string(fields, key, path))
        .transpose()
}
pub(super) fn value(value: serde_json::Value) -> Result<Box<RawValue>, Error> {
    serde_json::value::to_raw_value(&value).map_err(|_| {
        Error::new(ErrorKind::Invalid(invalid(
            "outgoing JSON",
            InvalidKind::InvalidValue,
        )))
    })
}
pub(super) fn initialize_params() -> Result<Box<RawValue>, Error> {
    // ACP v1 initialization; T032 decisions 1, 6. ST-3 constants.
    value(acp::initialize())
}
pub(super) fn session_params(cwd: &str, options: &SessionOptions) -> Result<Box<RawValue>, Error> {
    let option_error = |field: &str| {
        Error::new(ErrorKind::InvalidSessionOptions(invalid(
            field,
            InvalidKind::InvalidValue,
        )))
    };
    let mut servers = Vec::new();
    for server in &options.mcp_servers {
        if !server.command.is_absolute() {
            return Err(option_error("mcpServers[].command"));
        }
        let command = server
            .command
            .to_str()
            .ok_or_else(|| option_error("mcpServers[].command"))?;
        let args = server
            .args
            .iter()
            .map(|arg| {
                arg.to_str()
                    .ok_or_else(|| option_error("mcpServers[].args[]"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let env: Vec<_> = server
            .env
            .iter()
            .map(|(name, value)| acp::variable(name, value))
            .collect();
        servers.push(acp::server(&server.name, command, &args, &env));
    }
    let cwd = serde_json::to_string(cwd).map_err(|_| option_error("cwd"))?;
    let servers = serde_json::to_string(&servers).map_err(|_| option_error("mcpServers"))?;
    let meta = options
        .meta
        .as_ref()
        .map(|m| format!(r#", "_meta":{}"#, m.get()))
        .unwrap_or_default();
    RawValue::from_string(format!(r#"{{"cwd":{cwd},"mcpServers":{servers}{meta}}}"#))
        .map_err(|_| option_error("session/new"))
}
pub(super) fn result(message: &Message, operation: Operation) -> Result<Fields<'_>, Error> {
    if matches!(message.kind, MessageKind::Response { is_error: true, .. }) {
        let authentication_required = message
            .field("error")
            .and_then(|e| object_fields(e).ok())
            .and_then(|f| f.get("code").map(|v| v.get() == "-32000"))
            == Some(true);
        return Err(Error::new(ErrorKind::Rejected {
            operation,
            authentication_required,
        })
        .at(message));
    }
    let raw = message.field("result").ok_or_else(|| {
        Error::new(ErrorKind::Invalid(invalid(
            "result",
            InvalidKind::MissingField,
        )))
        .at(message)
    })?;
    object(raw, "result").map_err(|e| Error::new(ErrorKind::Invalid(e)).at(message))
}
pub(super) fn initialization(message: Message) -> Result<Initialization, Error> {
    let fields = result(&message, Operation::Initialize)?;
    let read = || -> Result<Initialization, Invalid> {
        let version = required(&fields, "protocolVersion", "result.protocolVersion")?;
        if !integer(version.get()) {
            return Err(invalid("result.protocolVersion", InvalidKind::WrongType));
        }
        // Mismatch is handled below without converting or dropping its raw token.
        if version.get() != "1" {
            return Err(invalid("result.protocolVersion", InvalidKind::InvalidValue));
        }
        let capabilities = required(&fields, "agentCapabilities", "result.agentCapabilities")?;
        if !capabilities.get().starts_with('{') {
            return Err(invalid("result.agentCapabilities", InvalidKind::WrongType));
        }
        Ok(Initialization {
            response: message.clone(),
            capabilities: capabilities.to_owned(),
            agent_info: fields.get("agentInfo").map(|v| (*v).to_owned()),
            auth_methods: fields.get("authMethods").map(|v| (*v).to_owned()),
        })
    };
    if let Some(version) = fields.get("protocolVersion")
        && integer(version.get())
        && version.get() != "1"
    {
        return Err(Error::new(ErrorKind::VersionMismatch {
            received: (*version).to_owned(),
        })
        .at(&message));
    }
    read().map_err(|e| Error::new(ErrorKind::Invalid(e)).at(&message))
}
fn integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}
pub(super) fn session(message: Message) -> Result<SessionInfo, Error> {
    let fields = result(&message, Operation::NewSession)?;
    let id = string(&fields, "sessionId", "result.sessionId")
        .map_err(|e| Error::new(ErrorKind::Invalid(e)).at(&message))?;
    let config = fields
        .get(acp::config::OPTIONS)
        .map(|raw| {
            acp::config::decode(raw.get()).map_err(|_| {
                Error::new(ErrorKind::Invalid(invalid(
                    acp::config::OPTIONS,
                    InvalidKind::InvalidValue,
                )))
                .at(&message)
            })
        })
        .transpose()?;
    Ok(SessionInfo {
        config,
        id,
        response: message,
    })
}
pub(super) fn turn(message: Message) -> Result<TurnResult, Error> {
    let fields = result(&message, Operation::Prompt)?;
    let name = string(&fields, "stopReason", "result.stopReason")
        .map_err(|e| Error::new(ErrorKind::Invalid(e)).at(&message))?;
    let stop_reason = acp::stop_reason(name);
    Ok(TurnResult {
        stop_reason,
        response: message,
    })
}
pub(super) fn prompt(blocks: &[Box<RawValue>], session: &str) -> Result<Box<RawValue>, Error> {
    for (index, block) in blocks.iter().enumerate() {
        let check = || -> Result<(), Invalid> {
            let fields = object(block, "prompt[]")?;
            match string(&fields, "type", "prompt[].type")?.as_str() {
                "text" => {
                    string(&fields, "text", "prompt[].text")?;
                }
                "resource_link" => {
                    string(&fields, "uri", "prompt[].uri")?;
                    string(&fields, "name", "prompt[].name")?;
                }
                _ => return Err(invalid("prompt[].type", InvalidKind::InvalidValue)),
            }
            Ok(())
        };
        check().map_err(|problem| Error::new(ErrorKind::InvalidPrompt { index, problem }))?;
    }
    // RawValue serialization preserves opaque fields, number spelling and duplicates within them.
    let id =
        serde_json::to_string(session).map_err(|_| Error::new(ErrorKind::WorkspaceNotUnicode))?;
    let body = blocks.iter().map(|b| b.get()).collect::<Vec<_>>().join(",");
    RawValue::from_string(format!(r#"{{"sessionId":{id},"prompt":[{body}]}}"#)).map_err(|_| {
        Error::new(ErrorKind::Invalid(invalid(
            "prompt",
            InvalidKind::InvalidValue,
        )))
    })
}
pub(super) fn params(message: &Message) -> Result<Fields<'_>, Invalid> {
    let raw = message
        .field("params")
        .ok_or_else(|| invalid("params", InvalidKind::MissingField))?;
    object(raw, "params")
}
pub(super) fn session_id(message: &Message) -> Result<String, Invalid> {
    string(&params(message)?, "sessionId", "params.sessionId")
}
pub(super) fn update(message: &Message) -> Result<UpdateKind, Invalid> {
    let fields = params(message)?;
    let update = object(
        required(&fields, "update", "params.update")?,
        "params.update",
    )?;
    let name = string(&update, "sessionUpdate", "params.update.sessionUpdate")?;
    // ACP v1 prompt-turn, excerpt 4.1: fourteen known variants; future variants stay raw.
    Ok(
        if matches!(
            name.as_str(),
            "user_message_chunk"
                | "agent_message_chunk"
                | "agent_thought_chunk"
                | "tool_call"
                | "tool_call_update"
                | "plan"
                | "available_commands_update"
                | "current_mode_update"
                | "config_option_update"
                | "session_info_update"
                | "usage_update"
                | "notice"
                | "compaction_update"
                | "compaction_summary_chunk"
        ) {
            UpdateKind::Known(name)
        } else {
            UpdateKind::Unknown(name)
        },
    )
}
pub(super) fn update_event(message: Message, expected: Option<String>) -> Event {
    match session_id(&message).and_then(|id| update(&message).map(|kind| (id, kind))) {
        Err(problem) => Event::InvalidMessage {
            problem,
            message,
            reply: None,
        },
        Ok((received, kind)) if expected.as_ref() == Some(&received) => {
            Event::Update { kind, message }
        }
        Ok((received, _)) => Event::ForeignSession {
            expected,
            received,
            message,
        },
    }
}
pub(super) fn permission(message: &Message, token: PermissionToken) -> Result<Permission, Invalid> {
    let fields = params(message)?;
    let tool = object(
        required(&fields, "toolCall", "params.toolCall")?,
        "params.toolCall",
    )?;
    let (
        tool_call_id,
        super::policy::Scope {
            kind,
            title,
            locations,
        },
    ) = scope(&tool)?;
    let list: Vec<&RawValue> =
        serde_json::from_str(required(&fields, "options", "params.options")?.get())
            .map_err(|_| invalid("params.options", InvalidKind::WrongType))?;
    let mut ids = BTreeSet::new();
    let options = list
        .into_iter()
        .map(|raw| {
            let option = object(raw, "params.options[]")?;
            let id = string(&option, "optionId", "params.options[].optionId")?;
            if !ids.insert(id.clone()) {
                return Err(invalid(
                    "params.options[].optionId",
                    InvalidKind::InvalidValue,
                ));
            }
            let name = string(&option, "name", "params.options[].name")?;
            let kind = match string(&option, "kind", "params.options[].kind")?.as_str() {
                "allow_once" => OptionKind::AllowOnce,
                "reject_once" => OptionKind::RejectOnce,
                "allow_always" => OptionKind::AllowAlways,
                "reject_always" => OptionKind::RejectAlways,
                other => OptionKind::Unknown(other.into()),
            };
            Ok(PermissionOption { id, name, kind })
        })
        .collect::<Result<_, _>>()?;
    Ok(Permission {
        token,
        request: message.clone(),
        tool_call_id,
        kind,
        title,
        locations,
        options,
    })
}

fn scope(tool: &Fields<'_>) -> Result<(String, super::policy::Scope), Invalid> {
    let tool_call_id = string(tool, "toolCallId", "params.toolCall.toolCallId")?;
    let kind = optional_string(tool, "kind", "params.toolCall.kind")?;
    let title = optional_string(tool, "title", "params.toolCall.title")?;
    let locations = tool
        .get("locations")
        .map(|raw| -> Result<Vec<String>, Invalid> {
            let list: Vec<&RawValue> = serde_json::from_str(raw.get())
                .map_err(|_| invalid("params.toolCall.locations", InvalidKind::WrongType))?;
            list.into_iter()
                .map(|raw| {
                    let location = object(raw, "params.toolCall.locations[]")?;
                    string(&location, "path", "params.toolCall.locations[].path")
                })
                .collect()
        })
        .transpose()?;
    Ok((
        tool_call_id,
        super::policy::Scope {
            kind,
            title,
            locations,
        },
    ))
}
pub(super) fn update_scope(message: &Message) -> Result<(String, super::policy::Scope), Invalid> {
    let fields = params(message)?;
    let update = object(
        required(&fields, "update", "params.update")?,
        "params.update",
    )?;
    scope(&update)
}
