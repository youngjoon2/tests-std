//! Immutable read-only knowledge exported for one conversation (contract 41).
pub mod calculation;
pub mod mcp;
mod static_input;
pub use static_input::{Bindings, StaticInput};

use serde::{Deserialize, Serialize};
use std::fmt;

/// Contract 41 startup argument shared by Studio and the standalone server.
pub const SNAPSHOT_ARG: &str = "--snapshot";
pub const VERSION: u32 = 2;
pub const PAGE_ITEMS: usize = 64;
pub const SNAPSHOT_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub snapshot_version: u32,
    pub registry_generation: u64,
    pub registry_digest: String,
    pub selected_profile: Option<String>,
    pub entries: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub static_input: Option<StaticInput>,
}

/// Only the logical declarations needed to discuss a test cross this boundary.
/// The type of a binding is deliberately independent of any transport address.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Entry {
    DeviceType {
        id: String,
        title: Option<String>,
        help: Option<String>,
        groups: Vec<String>,
    },
    Command {
        id: String,
        category: String,
        title: Option<String>,
        help: Option<String>,
        parameters: Vec<Parameter>,
        outputs: Vec<Output>,
        needs_groups: Vec<String>,
        effects: Vec<String>,
        unresolved_effect_lines: Vec<u32>,
    },
    Role {
        name: String,
        device_type: String,
        needs: Vec<String>,
        bound: Option<bool>,
    },
    Limit {
        name: String,
        minimum: Option<String>,
        maximum: String,
    },
    Rail {
        name: String,
        nominal: String,
        minimum: String,
        maximum: String,
        max_current: String,
    },
    Feature {
        name: String,
    },
    Variable {
        name: String,
        value: DeclaredValue,
    },
}
impl Entry {
    pub fn name(&self) -> &str {
        match self {
            Self::DeviceType { id, .. } | Self::Command { id, .. } => id,
            Self::Role { name, .. }
            | Self::Limit { name, .. }
            | Self::Rail { name, .. }
            | Self::Feature { name }
            | Self::Variable { name, .. } => name,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: String,
    pub value_type: String,
    pub required: bool,
    pub primary: bool,
    pub limit: Option<String>,
    pub help: Option<String>,
    pub default: Option<DeclaredValue>,
    pub range: Option<[DeclaredValue; 2]>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    pub name: String,
    pub value_type: String,
    pub unit: Option<String>,
    pub origin: Option<String>,
    pub class: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum DeclaredValue {
    Text(String),
    Integer(String),
    Boolean(bool),
    Quantity(String),
    Word(String),
    Unit(String),
    Role(String),
    Bytes(Vec<u8>),
    Withheld,
}

#[derive(Debug)]
pub enum Error {
    Bytes { size: usize },
    Version(u32),
    Digest(String),
    Cursor { supplied: usize, total: usize },
    Json(String),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bytes { size } => {
                write!(f, "snapshot_bytes:{size}:{SNAPSHOT_BYTES}")
            }
            Self::Version(v) => write!(f, "snapshot_version:{v}"),
            Self::Digest(raw) => write!(f, "registry_digest:{raw}"),
            Self::Cursor { supplied, total } => {
                write!(f, "offset:{supplied}:{total}")
            }
            Self::Json(reason) => f.write_str(reason),
        }
    }
}
impl std::error::Error for Error {}

#[derive(Debug, Serialize)]
pub struct Page<'a> {
    pub snapshot_version: u32,
    pub registry_generation: u64,
    pub registry_digest: &'a str,
    pub selected_profile: Option<&'a str>,
    pub offset: usize,
    pub total: usize,
    pub next_offset: Option<usize>,
    pub entries: &'a [Entry],
}
fn json_shape(e: serde_json::Error) -> Error {
    Error::Json(format!("snapshot_shape:{}:{}", e.line(), e.column()))
}
impl Snapshot {
    fn validate(&self) -> Result<(), Error> {
        if self.snapshot_version != VERSION {
            return Err(Error::Version(self.snapshot_version));
        }
        if hbs_schema::Digest::new(&self.registry_digest).is_none() {
            return Err(Error::Digest(self.registry_digest.clone()));
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        self.validate()?;
        let bytes = serde_json::to_vec(self).map_err(|error| Error::Json(error.to_string()))?;
        if bytes.len() > SNAPSHOT_BYTES {
            return Err(Error::Bytes { size: bytes.len() });
        }
        Ok(bytes)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > SNAPSHOT_BYTES {
            return Err(Error::Bytes { size: bytes.len() });
        }
        let text = std::str::from_utf8(bytes)
            .map_err(|e| Error::Json(format!("invalid_utf8:{}", e.valid_up_to())))?;
        crate::json::read(text).map_err(|e| {
            Error::Json(match e {
                crate::WireError::DuplicateKey { key } => format!("duplicate_key:{key}"),
                _ => "invalid_object".into(),
            })
        })?;
        #[derive(Deserialize)]
        struct Version {
            snapshot_version: u32,
        }
        let version: Version = serde_json::from_str(text).map_err(json_shape)?;
        if version.snapshot_version != VERSION {
            return Err(Error::Version(version.snapshot_version));
        }
        let value: Self = serde_json::from_str(text).map_err(json_shape)?;
        value.validate()?;
        Ok(value)
    }
    pub fn page(&self, offset: usize) -> Result<Page<'_>, Error> {
        let total = self.entries.len();
        if offset > total {
            return Err(Error::Cursor {
                supplied: offset,
                total,
            });
        }
        let end = total.min(offset.saturating_add(PAGE_ITEMS));
        Ok(Page {
            snapshot_version: VERSION,
            registry_generation: self.registry_generation,
            registry_digest: &self.registry_digest,
            selected_profile: self.selected_profile.as_deref(),
            offset,
            total,
            next_offset: (end < total).then_some(end),
            entries: &self.entries[offset..end],
        })
    }
}

mod project;
pub use project::project;
