//! A startup failure still has one protocol reply. No device is constructed or opened.

use crate::AdapterError;
use futures::StreamExt;
use hbs_rpc::{Event, MessageKind, Outcome};
use hbs_wire::device::{Body, ErrorObject, Method};
use std::time::{Duration, Instant};

/// Answer the first initialize request with the supplied typed error, flush it and return.
/// This is also the product path for a descriptor that cannot be loaded. The same absolute
/// deadline bounds waiting for the request and writing the answer. EOF or any other first
/// message is an explicit failure. Never retries and never starts a Device.
pub fn reject_initialize(error: &ErrorObject, deadline: Instant) -> Result<(), AdapterError> {
    remaining(deadline)?;
    let body = error.encode().map_err(|error| AdapterError::Protocol {
        detail: format!("startup error encoding: {error:?}"),
    })?;
    let (server, mut events) = hbs_rpc::serve_stdio(crate::policy()).map_err(io)?;
    let event = hbs_rpc::wait_until(&mut events.next(), remaining(deadline)?)
        .map_err(|_| protocol("initialize deadline"))?;
    let Some(Event::Message(message)) = event else {
        return Err(protocol(&format!(
            "initialize input ended or failed: {event:?}"
        )));
    };
    let MessageKind::Request { id, method } = message.kind else {
        return Err(protocol("initialize request required"));
    };
    if Method::parse(&method) != Some(Method::Initialize) {
        return Err(protocol("initialize must be first"));
    }
    remaining(deadline)?;
    let mut receipt = server.respond(&id, Outcome::Error(&body)).map_err(io)?;
    hbs_rpc::wait_until(&mut receipt, remaining(deadline)?)
        .map_err(|_| protocol("initialize reply deadline"))?
        .map_err(io)?;
    server.close_output();
    Ok(())
}

fn protocol(detail: &str) -> AdapterError {
    AdapterError::Protocol {
        detail: detail.into(),
    }
}
fn io(error: hbs_rpc::Error) -> AdapterError {
    AdapterError::Io {
        detail: error.to_string(),
    }
}

fn remaining(deadline: Instant) -> Result<Duration, AdapterError> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(|| protocol("initialize deadline"))
}
