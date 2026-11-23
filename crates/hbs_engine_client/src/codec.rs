//! Body codecs are owned by wire. This module only checks their reported unknowns.
use crate::{ClientError, ProtocolFault};
use hbs_rpc::{Message, MessageKind, RawValue};
use hbs_wire::{control, device::Body};

pub(crate) fn encode<T: Body>(value: &T) -> Result<Box<RawValue>, ClientError> {
    value.encode().map_err(|error| {
        ClientError::Protocol(ProtocolFault::Body {
            error,
            raw: String::new(), // No JSON exists when encoding was refused.
        })
    })
}

pub(crate) fn unexpected(message: &Message) -> ClientError {
    ClientError::Protocol(ProtocolFault::Unexpected {
        raw: message.raw().to_owned(),
    })
}

pub(crate) fn body<T: Body>(message: &Message, field: &str) -> Result<T, ClientError> {
    let Some(raw) = message.field(field) else {
        return Err(unexpected(message));
    };
    let received = T::decode(raw).map_err(|error| {
        ClientError::Protocol(ProtocolFault::Body {
            error,
            raw: message.raw().to_owned(),
        })
    })?;
    if !received.unknown_fields.is_empty() {
        return Err(ClientError::Protocol(ProtocolFault::UnknownMembers {
            fields: received.unknown_fields,
            raw: message.raw().to_owned(),
        }));
    }
    Ok(received.value)
}

pub(crate) fn reply<T: Body>(message: &Message) -> Result<T, ClientError> {
    match message.kind {
        MessageKind::Response {
            is_error: false, ..
        } => body(message, "result"),
        MessageKind::Response { is_error: true, .. } => {
            Err(ClientError::Remote(body::<control::ErrorObject>(
                message, "error",
            )?))
        }
        _ => Err(unexpected(message)),
    }
}
