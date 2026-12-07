//! Bundle C uses the same ordered writer and unknown-member reader as bundles A and B.

use super::*;
use crate::device::{
    Cancel, ControlLines, Health, HealthDone, HealthStatus, Kick, SafeReason, SafeReasonKind,
    TunnelAddress, TunnelRead, TunnelWrite,
};

bodies!(Cancel, Kick, Health, HealthDone, TunnelRead, TunnelWrite);

impl Shape for Cancel {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("call", &self.call);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            call: fields.string("call")?,
        })
    }
}

macro_rules! device_body {
    ($body:ty) => {
        impl Shape for $body {
            fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
                out.string("device", &self.device);
                Ok(())
            }
            fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
                Ok(Self {
                    device: fields.string("device")?,
                })
            }
        }
    };
}
device_body!(Kick);
device_body!(Health);

impl Shape for HealthDone {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "status",
            spelling(
                "status",
                &self.status,
                HealthStatus::as_str,
                HealthStatus::parse,
            )?,
        );
        if let Some(detail) = &self.detail {
            out.string("detail", detail);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            status: known(fields, "status", HealthStatus::parse)?,
            detail: fields.opt_string("detail")?,
        })
    }
}

impl Shape for ControlLines {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.bool("cts", self.cts);
        out.bool("dsr", self.dsr);
        out.bool("ring", self.ring);
        out.bool("carrier", self.carrier);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            cts: fields.bool("cts")?,
            dsr: fields.bool("dsr")?,
            ring: fields.bool("ring")?,
            carrier: fields.bool("carrier")?,
        })
    }
}

impl Shape for SafeReason {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "kind",
            spelling(
                "kind",
                &self.kind,
                SafeReasonKind::as_str,
                SafeReasonKind::parse,
            )?,
        );
        if let Some(detail) = self.detail.as_deref().filter(|text| !text.is_empty()) {
            out.string("detail", detail);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            kind: known(fields, "kind", SafeReasonKind::parse)?,
            detail: fields.opt_string("detail")?,
        })
    }
}

pub(super) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    text
}

fn unhex(text: &str) -> Result<Vec<u8>, WireError> {
    unhex_in(text, "bytes")
}

/// The bytes that the member `field` spells in lowercase hex, two digits per byte.
pub(super) fn unhex_in(text: &str, field: &'static str) -> Result<Vec<u8>, WireError> {
    if !text.len().is_multiple_of(2)
        || !text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(WireError::WrongType { field });
    }
    let digit = |byte: u8| {
        if byte.is_ascii_digit() {
            byte - b'0'
        } else {
            byte - b'a' + 10
        }
    };
    Ok(text
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| digit(pair[0]) * 16 + digit(pair[1]))
        .collect())
}

macro_rules! tunnel_body {
    ($body:ty) => {
        impl Shape for $body {
            fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
                out.string("tunnel", self.tunnel.as_str());
                out.string("bytes", &hex(&self.bytes));
                Ok(())
            }
            fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
                Ok(Self {
                    tunnel: fields.parsed("tunnel", TunnelAddress::parse)?,
                    bytes: unhex(&fields.string("bytes")?)?,
                })
            }
        }
    };
}
tunnel_body!(TunnelRead);
tunnel_body!(TunnelWrite);
