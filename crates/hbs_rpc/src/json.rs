//! Shallow object reading shared by protocol and domain clients.
use crate::RawValue;
use serde::de::{MapAccess, Visitor};
use std::{collections::BTreeMap, fmt};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ObjectError {
    ExpectedObject,
    DuplicateKey { key: String },
}

/// Read a validated JSON object's immediate keys without interpreting values.
/// Decoded keys must be unique, including unknown keys. Nested values retain
/// their exact tokens and are not checked for duplicate keys.
pub fn object_fields(raw: &RawValue) -> Result<BTreeMap<String, &RawValue>, ObjectError> {
    let mut duplicate = None;
    serde::Deserializer::deserialize_map(
        &mut serde_json::Deserializer::from_str(raw.get()),
        ObjectVisitor {
            duplicate: &mut duplicate,
        },
    )
    .map_err(|_| match duplicate {
        Some(key) => ObjectError::DuplicateKey { key },
        None => ObjectError::ExpectedObject,
    })
}

struct ObjectVisitor<'a> {
    duplicate: &'a mut Option<String>,
}
impl<'de> Visitor<'de> for ObjectVisitor<'_> {
    type Value = BTreeMap<String, &'de RawValue>;
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object with unique keys")
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut fields = BTreeMap::new();
        while let Some(key) = map.next_key::<String>()? {
            match fields.entry(key) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(map.next_value::<&'de RawValue>()?);
                }
                std::collections::btree_map::Entry::Occupied(entry) => {
                    *self.duplicate = Some(entry.key().clone());
                    return Err(serde::de::Error::custom("duplicate object key"));
                }
            }
        }
        Ok(fields)
    }
}
