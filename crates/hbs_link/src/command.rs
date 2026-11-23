//! Intake on a trusted code-command connection. Endpoint connections have their own policy.
use hbs_rpc::{Id, Intake, Message, MessageKind};
use hbs_wire::{command::Method, device::Direction};

/// Callback requests need an answer, including a refusal for an unknown method.
/// A flood of log notifications cannot consume their receive reserve.
pub fn classify(message: &Message) -> Intake {
    match message.kind {
        MessageKind::Request { .. } => Intake::Normal,
        _ => Intake::Lossy,
    }
}

/// Only a request in the adapter-to-host direction can enter callback dispatch.
pub fn callback(message: &Message) -> Option<(&Id, Method)> {
    let MessageKind::Request { id, method } = &message.kind else {
        return None;
    };
    let method = Method::parse(method)?;
    (method.direction() == Direction::AdapterToHost).then_some((id, method))
}
