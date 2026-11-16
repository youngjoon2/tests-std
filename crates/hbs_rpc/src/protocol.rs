use crate::{Error, ErrorKind, RawValue};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Id {
    String(String),
    Number(String),
    Null,
}
impl Id {
    fn parse(raw: &RawValue) -> Result<Self, Error> {
        if raw.get().starts_with('"') {
            return serde_json::from_str(raw.get())
                .map(Self::String)
                .map_err(|e| Error::new(ErrorKind::InvalidMessage, "id", e));
        }
        if raw.get() == "null" {
            return Ok(Self::Null);
        }
        if raw
            .get()
            .starts_with(|c: char| c == '-' || c.is_ascii_digit())
        {
            return Ok(Self::Number(raw.get().into()));
        }
        Err(Error::new(
            ErrorKind::InvalidMessage,
            "id",
            "id must be a string, number or null",
        ))
    }
    pub(crate) fn raw(&self) -> Result<Box<RawValue>, Error> {
        let text = match self {
            Self::String(s) => serde_json::to_string(s)
                .map_err(|e| Error::new(ErrorKind::InvalidMessage, "serialize id", e))?,
            Self::Number(s) => {
                if !s.starts_with(|c: char| c == '-' || c.is_ascii_digit()) {
                    return Err(
                        Error::new(ErrorKind::InvalidMessage, "id", "invalid numeric id")
                            .bytes(s.as_bytes()),
                    );
                }
                s.clone()
            }
            Self::Null => "null".into(),
        };
        RawValue::from_string(text)
            .map_err(|e| Error::new(ErrorKind::InvalidMessage, "serialize id", e))
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MessageKind {
    Request { id: Id, method: String },
    Notification { method: String },
    Response { id: Id, is_error: bool },
}
#[derive(Clone, Debug)]
pub struct Message {
    pub kind: MessageKind,
    raw: String,
    fields: BTreeMap<String, Box<RawValue>>,
}
impl Message {
    pub fn raw(&self) -> &str {
        &self.raw
    }
    /// All fields, including unknown extensions, retain exact JSON number tokens.
    pub fn fields(&self) -> &BTreeMap<String, Box<RawValue>> {
        &self.fields
    }
    pub fn field(&self, name: &str) -> Option<&RawValue> {
        self.fields.get(name).map(|v| &**v)
    }
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let fail = |kind, detail: &str| Error::new(kind, "decode JSON-RPC", detail).bytes(bytes);
        if bytes.len() > crate::MAX_LINE_BYTES {
            return Err(fail(ErrorKind::LineLimit, "message exceeds frame limit"));
        }
        let raw =
            std::str::from_utf8(bytes).map_err(|e| fail(ErrorKind::InvalidUtf8, &e.to_string()))?;
        // RawValue avoids f64/u64 conversion for arbitrarily precise numbers.
        let value: Box<RawValue> =
            serde_json::from_str(raw).map_err(|e| fail(ErrorKind::InvalidJson, &e.to_string()))?;
        if value.get().starts_with('[') {
            return Err(fail(
                ErrorKind::BatchUnsupported,
                "batch messages are unsupported",
            ));
        }
        if !value.get().starts_with('{') {
            return Err(fail(ErrorKind::InvalidMessage, "object required"));
        }
        let fields: BTreeMap<String, Box<RawValue>> = crate::object_fields(&value)
            .map_err(|error| fail(ErrorKind::DuplicateKey, &format!("message: {error:?}")))?
            .into_iter()
            .map(|(key, value)| (key, value.to_owned()))
            .collect();
        let string = |name: &str| {
            fields
                .get(name)
                .and_then(|v| serde_json::from_str::<String>(v.get()).ok())
        };
        if string("jsonrpc").as_deref() != Some("2.0") {
            return Err(fail(ErrorKind::InvalidVersion, "jsonrpc must be 2.0"));
        }
        let id = fields
            .get("id")
            .map(|id| Id::parse(id).map_err(|e| e.bytes(bytes)))
            .transpose()?;
        let kind = if fields.contains_key("method") {
            let method = string("method")
                .ok_or_else(|| fail(ErrorKind::InvalidMessage, "method must be a string"))?;
            if fields.contains_key("result") || fields.contains_key("error") {
                return Err(fail(
                    ErrorKind::InvalidMessage,
                    "method combined with response fields",
                ));
            }
            if let Some(params) = fields.get("params")
                && !params.get().starts_with(['{', '['])
            {
                return Err(fail(
                    ErrorKind::InvalidMessage,
                    "params must be object or array",
                ));
            }
            match id {
                Some(id) => MessageKind::Request { id, method },
                None => MessageKind::Notification { method },
            }
        } else {
            let id = id.ok_or_else(|| fail(ErrorKind::InvalidResponse, "response requires id"))?;
            if fields.contains_key("result") == fields.contains_key("error") {
                return Err(fail(
                    ErrorKind::InvalidResponse,
                    "exactly one of result/error required",
                ));
            }
            if let Some(error) = fields.get("error") {
                let details = crate::object_fields(error).map_err(|error| match error {
                    crate::ObjectError::DuplicateKey { key } => fail(
                        ErrorKind::DuplicateKey,
                        &format!("error: duplicate key {key:?}"),
                    ),
                    crate::ObjectError::ExpectedObject => {
                        fail(ErrorKind::InvalidResponse, "error must be object")
                    }
                })?;
                let code = details.get("code").map(|v| v.get());
                let integer = code.is_some_and(|s| {
                    let digits = s.strip_prefix('-').unwrap_or(s);
                    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                });
                if !integer
                    || !details
                        .get("message")
                        .is_some_and(|v| serde_json::from_str::<String>(v.get()).is_ok())
                {
                    return Err(fail(
                        ErrorKind::InvalidResponse,
                        "error needs integer code and string message",
                    ));
                }
            }
            MessageKind::Response {
                id,
                is_error: fields.contains_key("error"),
            }
        };
        Ok(Self {
            kind,
            raw: raw.into(),
            fields,
        })
    }
}
pub enum Outcome<'a> {
    Result(&'a RawValue),
    Error(&'a RawValue),
}

pub(crate) fn encode(fields: BTreeMap<&str, &RawValue>) -> Result<Vec<u8>, Error> {
    if fields
        .values()
        .map(|value| value.get().len())
        .sum::<usize>()
        > crate::MAX_LINE_BYTES
    {
        return Err(Error::new(
            ErrorKind::LineLimit,
            "encode",
            "outbound fields exceed frame limit",
        ));
    }
    let mut bytes = serde_json::to_vec(&fields)
        .map_err(|e| Error::new(ErrorKind::InvalidMessage, "encode", e))?;
    if bytes.len() > crate::MAX_LINE_BYTES {
        return Err(Error::new(
            ErrorKind::LineLimit,
            "encode",
            "outbound frame exceeds limit",
        )
        .bytes(&bytes));
    }
    // Validate outbound shapes too. No silent conversion of malformed requests.
    Message::parse(&bytes)?;
    // RawValue preserves formatting, including literal newlines outside strings.
    // Remove only insignificant JSON whitespace; number lexemes and string
    // escapes are untouched. Each outbound message must occupy exactly one line.
    let mut quoted = false;
    let mut escaped = false;
    bytes.retain(|byte| {
        let keep = quoted || !byte.is_ascii_whitespace();
        if escaped {
            escaped = false;
        } else if quoted && *byte == b'\\' {
            escaped = true;
        } else if *byte == b'"' {
            quoted = !quoted;
        }
        keep
    });
    bytes.push(b'\n');
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    // LN-3: test assertions deliberately fail on invalid setup.
    #![allow(clippy::unwrap_used)]
    use super::*;
    #[test]
    fn duplicate_survey_rpc_rows_and_decoded_keys_are_rejected() {
        // T026 survey J1-J12 and C6: literal, independently chosen inputs.
        for (case, members, key) in [
            ("J1", r#""id":"rpc:1","id":"rpc:2","result":{}"#, "id"),
            ("J2", r#""id":"rpc:1","id":null,"result":{}"#, "id"),
            (
                "J3",
                r#""jsonrpc":"1.0","jsonrpc":"2.0","id":1,"result":{}"#,
                "jsonrpc",
            ),
            (
                "J4",
                r#""jsonrpc":"2.0","jsonrpc":"1.0","id":1,"result":{}"#,
                "jsonrpc",
            ),
            (
                "J5",
                r#""id":1,"result":{"a":1},"result":{"b":2}"#,
                "result",
            ),
            (
                "J6",
                r#""id":1,"error":"bad","error":{"code":-1,"message":"m"}"#,
                "error",
            ),
            (
                "J7",
                r#""id":1,"error":{"code":-1,"message":"m"},"error":"bad""#,
                "error",
            ),
            (
                "J8",
                r#""id":1,"error":{"code":"x","code":-1,"message":"m"}"#,
                "code",
            ),
            (
                "J9",
                r#""id":1,"error":{"code":-1,"code":"x","message":"m"}"#,
                "code",
            ),
            (
                "J10",
                r#""id":7,"method":"other","method":"ping""#,
                "method",
            ),
            (
                "J11",
                r#""id":7,"method":"ping","method":"other""#,
                "method",
            ),
            (
                "J12",
                r#""method":"ping","params":[],"params":{}"#,
                "params",
            ),
            (
                "C6",
                r#""id":1,"result":{"content":"bad"},"result":{"content":[]}"#,
                "result",
            ),
            ("escape", r#""id":1,"\u0069d":2,"result":{}"#, "id"),
            ("unknown", r#""method":"ping","extra":1,"extra":2"#, "extra"),
            (
                "error unknown",
                r#""id":1,"error":{"code":-1,"message":"m","x":1,"x":2}"#,
                "x",
            ),
        ] {
            let prefix = if key == "jsonrpc" {
                ""
            } else {
                r#""jsonrpc":"2.0","#
            };
            let source = format!("{{{prefix}{members}}}");
            let error = Message::parse(source.as_bytes()).unwrap_err();
            assert_eq!(error.kind, ErrorKind::DuplicateKey, "{case}");
            assert!(error.detail.contains(key), "{case}: {error:?}");
            assert_eq!(error.excerpt, source.as_bytes(), "{case}");
        }
        for key in ["id", "method", "params", "result", "error", "jsonrpc"] {
            for (left, right) in [("null", "{}"), ("{}", "null")] {
                let source = format!(r#"{{"{key}":{left},"{key}":{right}}}"#);
                assert_eq!(
                    Message::parse(source.as_bytes()).unwrap_err().kind,
                    ErrorKind::DuplicateKey
                );
            }
        }
    }

    #[test]
    fn opaque_rpc_values_keep_duplicate_keys_and_spelling() {
        let opaque = r#"{ "x":1, "\u0078":2, "n":1e-999 }"#;
        for members in [
            format!(r#""method":"ping","params":{opaque},"extension":{opaque}"#),
            format!(r#""id":1,"error":{{"code":-1,"message":"m","data":{opaque}}}"#),
        ] {
            let source = format!(r#"{{"jsonrpc":"2.0",{members}}}"#);
            let message = Message::parse(source.as_bytes()).unwrap();
            assert_eq!(message.raw(), source);
            if let Some(params) = message.field("params") {
                assert_eq!(params.get(), opaque);
            }
        }
    }
    #[test]
    fn pretty_payload_is_one_line_without_number_or_string_changes() {
        // AC8,10 / FB-2: do not round numbers while compacting RawValue.
        let version = RawValue::from_string("\"2.0\"".into()).unwrap();
        let method = RawValue::from_string("\"test\"".into()).unwrap();
        let params = RawValue::from_string(
            "{\n \"n\": 184467440737095516160,\n \"s\": \"a b\\n\\\"c\\\\d\"\n}".into(),
        )
        .unwrap();
        let bytes = encode(BTreeMap::from([
            ("jsonrpc", &*version),
            ("method", &*method),
            ("params", &*params),
        ]))
        .unwrap();
        assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
        let message = Message::parse(&bytes).unwrap();
        assert_eq!(
            message.field("params").unwrap().get(),
            r#"{"n":184467440737095516160,"s":"a b\n\"c\\d"}"#
        );
    }
    #[test]
    fn external_shapes_and_deep_values_never_panic() {
        // ER-5: invalid bytes/types and nested untrusted payloads have typed results.
        for byte in 0..=255 {
            let _ = Message::parse(&[byte]);
        }
        for text in [
            "null",
            "false",
            "123",
            "{}",
            r#"{"jsonrpc":"2.0","id":true,"result":null}"#,
            r#"{"jsonrpc":"2.0","id":1,"error":{"code":1.5,"message":"x"}}"#,
        ] {
            assert!(Message::parse(text.as_bytes()).is_err());
        }
        let text = format!(
            "{{\"jsonrpc\":\"2.0\",\"method\":\"deep\",\"params\":{}0{}}}",
            "[".repeat(512),
            "]".repeat(512)
        );
        let _ = Message::parse(text.as_bytes());
    }
}
