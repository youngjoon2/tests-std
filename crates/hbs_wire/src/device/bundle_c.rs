//! Contract 33b. Spellings and shapes are live; codecs belong to S3-N4w.

use super::Body;
use crate::{Known, Received, WireError};
use serde_json::value::RawValue;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cancel {
    pub call: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kick {
    pub device: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Health {
    pub device: String,
}

/// The adapter's report, not the host's permission to arm (contract 32a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    Unhealthy,
    Unknown,
}

impl HealthStatus {
    pub const ALL: [Self; 3] = [Self::Healthy, Self::Unhealthy, Self::Unknown];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::Unhealthy => "unhealthy",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.as_str() == text)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthDone {
    pub status: Known<HealthStatus>,
    pub detail: Option<String>,
}

/// Why a saved safety command was not sent. Independent from JSON-RPC error codes:
/// device rejection and a pure simulated-world error must not be called transport IO.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafeReasonKind {
    Unsupported,
    Rejected,
    DeviceRejected,
    Io,
    WorldError,
}

impl SafeReasonKind {
    pub const ALL: [Self; 5] = [
        Self::Unsupported,
        Self::Rejected,
        Self::DeviceRejected,
        Self::Io,
        Self::WorldError,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::Rejected => "rejected",
            Self::DeviceRejected => "device_rejected",
            Self::Io => "io",
            Self::WorldError => "world_error",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == text)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeReason {
    pub kind: Known<SafeReasonKind>,
    pub detail: Option<String>,
}

/// Serial input signals read by the adapter, not inferred from requested DTR/RTS settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlLines {
    pub cts: bool,
    pub dsr: bool,
    pub ring: bool,
    pub carrier: bool,
}

/// An isolated conformance endpoint; never a bench address or an OS resource.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TunnelAddress(String);

impl TunnelAddress {
    /// Exactly `tunnel:` and 1..=64 ASCII letters, digits, underscores or hyphens.
    pub fn parse(text: &str) -> Option<Self> {
        let id = text.strip_prefix("tunnel:")?;
        (!id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')))
        .then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Adapter-to-host bytes; one write, represented by lowercase hex on the wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TunnelWrite {
    pub tunnel: TunnelAddress,
    pub bytes: Vec<u8>,
}

/// Host-to-adapter bytes, in arrival order. Both directions are lossless normal traffic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TunnelRead {
    pub tunnel: TunnelAddress,
    pub bytes: Vec<u8>,
}

macro_rules! pending_bodies {
    ($($body:ty),+ $(,)?) => {$ (
        impl Body for $body {
            fn encode(&self) -> Result<Box<RawValue>, WireError> {
                Err(WireError::NotInThisStage)
            }

            fn decode(_raw: &RawValue) -> Result<Received<Self>, WireError> {
                Err(WireError::NotInThisStage)
            }
        }
    )+};
}

pending_bodies!(Cancel, Kick, Health, HealthDone, TunnelWrite, TunnelRead);
