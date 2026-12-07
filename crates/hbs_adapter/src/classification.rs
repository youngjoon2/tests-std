use hbs_rpc::{DevicePolicy, Intake, Message, MessageKind};
use hbs_wire::device::Method;

/// Runtime dispatch priority after bounded RPC reception. Receive classes have no Kick
/// variant: they control overflow, whereas this order controls service (HB-18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DispatchPriority {
    Safe,
    Kick,
    Flow,
    /// A session's stop: after safety and flow, before every other ordinary request.
    SessionStop,
    Normal,
    Log,
}

pub fn intake(method: Method) -> Intake {
    match method {
        Method::DeviceSafe => Intake::Urgent,
        Method::Log => Intake::Lossy,
        Method::Initialize
        | Method::DeviceOpen
        | Method::DeviceSafePlan
        | Method::DeviceInvoke
        | Method::DeviceClose
        | Method::Shutdown
        | Method::SimAdvance
        | Method::DeviceSubscribe
        | Method::DeviceMark
        | Method::DeviceCredit
        | Method::DeviceEvent
        | Method::DeviceCancel
        | Method::DeviceKick
        | Method::DeviceHealth
        | Method::TunnelWrite
        | Method::TunnelRead
        | Method::DriverDiscover
        | Method::DeviceSessionStart
        | Method::DeviceSessionUpdate
        | Method::DeviceSessionRead
        | Method::DeviceSessionStop
        | Method::DeviceSessionEvent => Intake::Normal,
    }
}

pub fn priority(method: Method) -> DispatchPriority {
    match method {
        Method::DeviceSafe => DispatchPriority::Safe,
        Method::DeviceKick => DispatchPriority::Kick,
        Method::DeviceCredit | Method::DeviceCancel => DispatchPriority::Flow,
        Method::DeviceSessionStop => DispatchPriority::SessionStop,
        Method::Log => DispatchPriority::Log,
        Method::Initialize
        | Method::DeviceOpen
        | Method::DeviceSafePlan
        | Method::DeviceInvoke
        | Method::DeviceClose
        | Method::Shutdown
        | Method::SimAdvance
        | Method::DeviceSubscribe
        | Method::DeviceMark
        | Method::DeviceEvent
        | Method::DeviceHealth
        | Method::TunnelWrite
        | Method::TunnelRead
        | Method::DriverDiscover
        | Method::DeviceSessionStart
        | Method::DeviceSessionUpdate
        | Method::DeviceSessionRead
        | Method::DeviceSessionEvent => DispatchPriority::Normal,
    }
}

pub fn policy() -> DevicePolicy {
    DevicePolicy {
        classify,
        reserve: crate::RECEIVE_RESERVE,
    }
}

fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Request { method, .. } => match Method::parse(method) {
            Some(method) if method.kind() == hbs_wire::device::MessageKind::Request => {
                intake(method)
            }
            _ => Intake::Normal,
        },
        MessageKind::Notification { method } => match Method::parse(method) {
            // A safe notification is invalid and may not consume the urgent request slot.
            Some(Method::DeviceSafe) => Intake::Normal,
            Some(method) => intake(method),
            None => Intake::Lossy,
        },
        MessageKind::Response { .. } => Intake::Normal,
    }
}
