use crate::{AdapterError, DeviceError};
use hbs_rpc::{Message, RawValue};
use hbs_wire::{
    Known,
    device::{Body, ErrorData, ErrorKind, ErrorObject},
};

pub(crate) fn error(kind: ErrorKind, detail: impl Into<String>) -> DeviceError {
    DeviceError {
        kind,
        detail: Some(detail.into()),
        received: None,
    }
}

pub(crate) fn adapter(error: AdapterError) -> DeviceError {
    match error {
        AdapterError::Device(error) => error,
        other => self::error(ErrorKind::Io, format!("{other:?}")),
    }
}

pub(crate) fn encode(value: &impl Body) -> Result<Box<RawValue>, DeviceError> {
    value
        .encode()
        .map_err(|fault| error(ErrorKind::Io, format!("response encoding: {fault:?}")))
}

pub(crate) fn decode<T: Body>(message: &Message) -> Result<T, DeviceError> {
    let raw = message
        .field("params")
        .ok_or_else(|| error(ErrorKind::Rejected, "request has no body"))?;
    let received = T::decode(raw)
        .map_err(|fault| error(ErrorKind::Rejected, format!("request body: {fault:?}")))?;
    if !received.unknown_fields.is_empty() {
        return Err(error(
            ErrorKind::Unsupported,
            format!("unknown body members: {:?}", received.unknown_fields),
        ));
    }
    Ok(received.value)
}

pub(crate) fn render(error: &DeviceError) -> Result<ErrorObject, DeviceError> {
    let mut detail = error.detail.clone();
    if let Some(bytes) = &error.received {
        if bytes.len() > crate::MAX_REPLY_BYTES {
            return Err(self::error(
                ErrorKind::Io,
                format!(
                    "device error retained {} bytes, maximum is {}",
                    bytes.len(),
                    crate::MAX_REPLY_BYTES
                ),
            ));
        }
        let mut text = detail
            .take()
            .map_or_else(String::new, |text| format!("{text}; "));
        text.push_str("received_hex=");
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for byte in bytes {
            text.push(HEX[(byte >> 4) as usize] as char);
            text.push(HEX[(byte & 15) as usize] as char);
        }
        detail = Some(text);
    }
    Ok(ErrorObject {
        code: error.kind.code(),
        message: error.spelling().into(),
        data: ErrorData {
            kind: Known::Known(error.kind),
            detail,
        },
    })
}

pub(crate) fn clean(text: &str) -> String {
    text.replace('\r', "\u{240d}").replace('\n', "\u{240a}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn received_bytes_keep_absent_empty_and_invalid_utf8_distinct_and_refuse_overflow() {
        let mut error = DeviceError {
            kind: ErrorKind::OutcomeUnknown,
            detail: None,
            received: None,
        };
        assert_eq!(render(&error).unwrap().data.detail, None);
        error.received = Some(Vec::new());
        assert_eq!(
            render(&error).unwrap().data.detail.as_deref(),
            Some("received_hex=")
        );
        error.detail = Some("unparsed".into());
        error.received = Some(vec![0, 255, 128, 13, 10]);
        assert_eq!(
            render(&error).unwrap().data.detail.as_deref(),
            Some("unparsed; received_hex=00ff800d0a")
        );
        error.received = Some(vec![1; crate::MAX_REPLY_BYTES + 1]);
        assert!(render(&error).is_err());
        assert_eq!(clean("EXAMPLE\r\nnext"), "EXAMPLE␍␊next");
    }
}
