//! Descriptor settings/target dictionaries: exact integer, text and boolean scalars.
//! The enclosing protocol keeps other adapters' values opaque. Only a descriptor driver
//! opts into this schema, and declaration/type interpretation stays outside this codec.
use crate::{RawJson, WireError, json};
use hbs_schema::TreeKind;

pub fn settings_from_wire(raw: &RawJson) -> Result<Vec<(String, TreeKind)>, WireError> {
    let node = json::read(raw.get())?;
    node.entries("settings")?
        .iter()
        .map(|member| {
            let value = match &member.value.kind {
                json::Kind::String => TreeKind::Text(member.value.string("setting")?),
                json::Kind::Bool(value) => TreeKind::Bool(*value),
                json::Kind::Number => {
                    TreeKind::Integer(member.value.raw.get().parse::<i128>().map_err(|_| {
                        WireError::WrongType {
                            field: "setting integer",
                        }
                    })?)
                }
                _ => {
                    return Err(WireError::WrongType {
                        field: "setting scalar",
                    });
                }
            };
            Ok((member.key.clone(), value))
        })
        .collect()
}

pub fn settings_to_wire(values: &[(String, TreeKind)]) -> Result<RawJson, WireError> {
    let mut keys = std::collections::BTreeSet::new();
    let text = json::object(|out| {
        for (name, value) in values {
            if !keys.insert(name) {
                return Err(WireError::DuplicateKey { key: name.clone() });
            }
            match value {
                TreeKind::Text(value) => out.string(name, value),
                TreeKind::Integer(value) => out.number(name, value),
                TreeKind::Bool(value) => out.bool(name, *value),
                _ => {
                    return Err(WireError::Unencodable {
                        detail: "descriptor setting is not a scalar".into(),
                    });
                }
            }
        }
        Ok(())
    })?;
    serde_json::value::RawValue::from_string(text)
        .map(RawJson::new)
        .map_err(|error| WireError::Unencodable {
            detail: error.to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn raw(text: &str) -> RawJson {
        RawJson::new(serde_json::value::RawValue::from_string(text.into()).unwrap())
    }
    #[test]
    fn exact_scalars_do_not_coerce_or_lose_integer_digits() {
        let text = r#"{"baud":9600,"flag":false,"address":"COM99","large":170141183460469231731687303715884105727}"#;
        let values = settings_from_wire(&raw(text)).unwrap();
        assert_eq!(values[0].1, TreeKind::Integer(9600));
        assert_eq!(values[1].1, TreeKind::Bool(false));
        assert_eq!(values[2].1, TreeKind::Text("COM99".into()));
        assert_eq!(values[3].1, TreeKind::Integer(i128::MAX));
        assert_eq!(settings_to_wire(&values).unwrap().get(), text);
        for text in [
            r#"{"x":null}"#,
            r#"{"x":[]}"#,
            r#"{"x":{}}"#,
            r#"{"x":1.0}"#,
            r#"{"x":1,"x":2}"#,
            r#"{"x":170141183460469231731687303715884105728}"#,
        ] {
            assert!(settings_from_wire(&raw(text)).is_err(), "{text}");
        }
        assert!(
            settings_to_wire(&[
                ("x".into(), TreeKind::Bool(false)),
                ("x".into(), TreeKind::Bool(true))
            ])
            .is_err()
        );
    }
}
