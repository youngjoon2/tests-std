use super::types::*;
use hbs_rpc::{Message, MessageKind, ObjectError, RawValue, object_fields};
use hbs_wire::acp;
use hbs_wire::acp::names as acp_names;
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
    // ACP v1 initialization; ST-3 constants.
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
            return Err(option_error(acp_names::MCP_SERVERS_COMMAND));
        }
        let command = server
            .command
            .to_str()
            .ok_or_else(|| option_error(acp_names::MCP_SERVERS_COMMAND))?;
        let args = server
            .args
            .iter()
            .map(|arg| {
                arg.to_str()
                    .ok_or_else(|| option_error(acp_names::MCP_SERVERS_ARGS))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let env: Vec<_> = server
            .env
            .iter()
            .map(|(name, value)| acp::variable(name, value))
            .collect();
        servers.push(acp::server(&server.name, command, &args, &env));
    }
    acp::new_session(cwd, &servers, options.meta.as_deref())
        .map_err(|_| option_error(acp_names::SESSION_NEW))
}
pub(super) fn result(message: &Message, operation: Operation) -> Result<Fields<'_>, Error> {
    if matches!(message.kind, MessageKind::Response { is_error: true, .. }) {
        let authentication_required = message
            .field(acp_names::ERROR)
            .and_then(|e| object_fields(e).ok())
            .and_then(|f| f.get(acp_names::CODE).map(|v| v.get() == "-32000"))
            == Some(true);
        return Err(Error::new(ErrorKind::Rejected {
            operation,
            authentication_required,
        })
        .at(message));
    }
    let raw = message.field(acp_names::RESULT).ok_or_else(|| {
        Error::new(ErrorKind::Invalid(invalid(
            acp_names::RESULT,
            InvalidKind::MissingField,
        )))
        .at(message)
    })?;
    object(raw, acp_names::RESULT).map_err(|e| Error::new(ErrorKind::Invalid(e)).at(message))
}
pub(super) fn initialization(message: Message) -> Result<Initialization, Error> {
    let fields = result(&message, Operation::Initialize)?;
    let read = || -> Result<Initialization, Invalid> {
        let version = required(
            &fields,
            acp_names::PROTOCOL_VERSION,
            acp_names::RESULT_PROTOCOL_VERSION,
        )?;
        if !integer(version.get()) {
            return Err(invalid(
                acp_names::RESULT_PROTOCOL_VERSION,
                InvalidKind::WrongType,
            ));
        }
        // Mismatch is handled below without converting or dropping its raw token.
        if version.get() != "1" {
            return Err(invalid(
                acp_names::RESULT_PROTOCOL_VERSION,
                InvalidKind::InvalidValue,
            ));
        }
        let capabilities = match fields.get(acp_names::AGENT_CAPABILITIES) {
            Some(raw) if raw.get().starts_with('{') => (*raw).to_owned(),
            Some(_) => {
                return Err(invalid(
                    acp_names::RESULT_AGENT_CAPABILITIES,
                    InvalidKind::WrongType,
                ));
            }
            None => serde_json::value::to_raw_value(&serde_json::json!({})).map_err(|_| {
                invalid(
                    acp_names::RESULT_AGENT_CAPABILITIES,
                    InvalidKind::InvalidValue,
                )
            })?,
        };
        Ok(Initialization {
            response: message.clone(),
            capabilities,
            agent_info: fields.get(acp_names::AGENT_INFO).map(|v| (*v).to_owned()),
            auth_methods: fields.get(acp_names::AUTH_METHODS).map(|v| (*v).to_owned()),
        })
    };
    if let Some(version) = fields.get(acp_names::PROTOCOL_VERSION)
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
    let id = string(&fields, acp_names::SESSION_ID, acp_names::RESULT_SESSION_ID)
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
    let name = string(
        &fields,
        acp_names::STOP_REASON,
        acp_names::RESULT_STOP_REASON,
    )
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
            let fields = object(block, acp_names::PROMPT_ELEMENTS)?;
            match string(&fields, acp_names::TYPE, acp_names::PROMPT_TYPE)?.as_str() {
                acp_names::TEXT => {
                    string(&fields, acp_names::TEXT, acp_names::PROMPT_TEXT)?;
                }
                acp_names::RESOURCE_LINK => {
                    string(&fields, acp_names::URI, acp_names::PROMPT_URI)?;
                    string(&fields, acp_names::NAME, acp_names::PROMPT_NAME)?;
                }
                _ => return Err(invalid(acp_names::PROMPT_TYPE, InvalidKind::InvalidValue)),
            }
            Ok(())
        };
        check().map_err(|problem| Error::new(ErrorKind::InvalidPrompt { index, problem }))?;
    }
    acp::prompt(session, blocks).map_err(|_| {
        Error::new(ErrorKind::Invalid(invalid(
            acp_names::PROMPT,
            InvalidKind::InvalidValue,
        )))
    })
}
pub(super) fn params(message: &Message) -> Result<Fields<'_>, Invalid> {
    let raw = message
        .field(acp_names::PARAMS)
        .ok_or_else(|| invalid(acp_names::PARAMS, InvalidKind::MissingField))?;
    object(raw, acp_names::PARAMS)
}
pub(super) fn session_id(message: &Message) -> Result<String, Invalid> {
    string(
        &params(message)?,
        acp_names::SESSION_ID,
        acp_names::PARAMS_SESSION_ID,
    )
}
pub(super) fn update(message: &Message) -> Result<UpdateKind, Invalid> {
    let fields = params(message)?;
    let update = object(
        required(&fields, acp_names::UPDATE, acp_names::PARAMS_UPDATE)?,
        acp_names::PARAMS_UPDATE,
    )?;
    let name = string(
        &update,
        acp_names::SESSION_UPDATE_PATH,
        acp_names::PARAMS_UPDATE_SESSION_UPDATE,
    )?;
    // ACP v1 prompt-turn, excerpt 4.1: fourteen known variants; future variants stay raw.
    Ok(
        if matches!(
            name.as_str(),
            acp_names::USER_MESSAGE_CHUNK
                | acp_names::AGENT_MESSAGE_CHUNK
                | acp_names::AGENT_THOUGHT_CHUNK
                | acp_names::TOOL_CALL_PATH
                | acp_names::TOOL_CALL_UPDATE
                | acp_names::PLAN
                | acp_names::AVAILABLE_COMMANDS_UPDATE
                | acp_names::CURRENT_MODE_UPDATE
                | acp_names::CONFIG_OPTION_UPDATE
                | acp_names::SESSION_INFO_UPDATE
                | acp_names::USAGE_UPDATE
                | acp_names::NOTICE
                | acp_names::COMPACTION_UPDATE
                | acp_names::COMPACTION_SUMMARY_CHUNK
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
        required(&fields, acp_names::TOOL_CALL, acp_names::PARAMS_TOOL_CALL)?,
        acp_names::PARAMS_TOOL_CALL,
    )?;
    let (
        tool_call_id,
        super::policy::Scope {
            kind,
            title,
            locations,
        },
    ) = scope(&tool)?;
    let list: Vec<&RawValue> = serde_json::from_str(
        required(&fields, acp_names::OPTIONS, acp_names::PARAMS_OPTIONS)?.get(),
    )
    .map_err(|_| invalid(acp_names::PARAMS_OPTIONS, InvalidKind::WrongType))?;
    let mut ids = BTreeSet::new();
    let options = list
        .into_iter()
        .map(|raw| {
            let option = object(raw, acp_names::PARAMS_OPTIONS_ELEMENTS)?;
            let id = string(
                &option,
                acp_names::OPTION_ID,
                acp_names::PARAMS_OPTIONS_OPTION_ID,
            )?;
            if !ids.insert(id.clone()) {
                return Err(invalid(
                    acp_names::PARAMS_OPTIONS_OPTION_ID,
                    InvalidKind::InvalidValue,
                ));
            }
            let name = string(&option, acp_names::NAME, acp_names::PARAMS_OPTIONS_NAME)?;
            let kind =
                match string(&option, acp_names::KIND, acp_names::PARAMS_OPTIONS_KIND)?.as_str() {
                    acp_names::ALLOW_ONCE => OptionKind::AllowOnce,
                    acp_names::REJECT_ONCE => OptionKind::RejectOnce,
                    acp_names::ALLOW_ALWAYS => OptionKind::AllowAlways,
                    acp_names::REJECT_ALWAYS => OptionKind::RejectAlways,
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
    let tool_call_id = string(
        tool,
        acp_names::TOOL_CALL_ID,
        acp_names::PARAMS_TOOL_CALL_TOOL_CALL_ID,
    )?;
    let kind = optional_string(tool, acp_names::KIND, acp_names::PARAMS_TOOL_CALL_KIND)?;
    let title = optional_string(tool, acp_names::TITLE, acp_names::PARAMS_TOOL_CALL_TITLE)?;
    let locations = tool
        .get(acp_names::LOCATIONS)
        .map(|raw| -> Result<Vec<String>, Invalid> {
            let list: Vec<&RawValue> = serde_json::from_str(raw.get()).map_err(|_| {
                invalid(
                    acp_names::PARAMS_TOOL_CALL_LOCATIONS,
                    InvalidKind::WrongType,
                )
            })?;
            list.into_iter()
                .map(|raw| {
                    let location = object(raw, acp_names::PARAMS_TOOL_CALL_LOCATIONS_ELEMENTS)?;
                    string(
                        &location,
                        acp_names::PATH,
                        acp_names::PARAMS_TOOL_CALL_LOCATIONS_PATH,
                    )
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
        required(&fields, acp_names::UPDATE, acp_names::PARAMS_UPDATE)?,
        acp_names::PARAMS_UPDATE,
    )?;
    scope(&update)
}
