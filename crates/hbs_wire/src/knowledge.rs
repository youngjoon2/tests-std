//! Immutable read-only knowledge exported for one conversation (contract 41).
pub mod calculation;
pub mod mcp;
mod static_input;
pub use static_input::{Bindings, StaticInput};

use serde::{Deserialize, Serialize};
use std::fmt;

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
                write!(f, "스냅샷 크기 {size}바이트 · 한도 {SNAPSHOT_BYTES}바이트")
            }
            Self::Version(v) => write!(f, "이 버전이 모르는 판 {v}"),
            Self::Digest(raw) => write!(f, "레지스트리 다이제스트 형식 오류 · {raw}"),
            Self::Cursor { supplied, total } => {
                write!(f, "스냅샷 위치 {supplied} · 항목 수 {total}")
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
        let text = std::str::from_utf8(bytes).map_err(|error| Error::Json(error.to_string()))?;
        crate::json::read(text).map_err(|error| Error::Json(error.to_string()))?;
        let value: Self =
            serde_json::from_str(text).map_err(|error| Error::Json(error.to_string()))?;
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
