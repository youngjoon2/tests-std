//! ACP v1 session configuration. Only reported select values can be sent back.
//! https://agentclientprotocol.com/protocol/v1/session-config-options
use serde::Deserialize;
use serde_json::value::RawValue;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigOption {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    pub description: Option<String>,
    pub control: ConfigControl,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfigControl {
    Select {
        current: String,
        choices: Vec<ConfigChoice>,
    },
    Unknown {
        kind: String,
        raw: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
pub struct ConfigChoice {
    pub value: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(skip)]
    pub group: Option<String>,
}

#[derive(Deserialize)]
struct Header {
    id: String,
    name: String,
    category: Option<String>,
    description: Option<String>,
    #[serde(rename = "type")]
    kind: String,
}
#[derive(Deserialize)]
struct Select {
    #[serde(rename = "currentValue")]
    current: String,
    options: Vec<Box<RawValue>>,
}
#[derive(Deserialize)]
struct Group {
    group: String,
    name: String,
    options: Vec<ConfigChoice>,
}

impl ConfigOption {
    pub fn offers(&self, value: &str) -> bool {
        matches!(&self.control,ConfigControl::Select{choices,..} if choices.iter().any(|c|c.value==value))
    }
}

/// An unsupported control retains the original object. A malformed list yields
/// its cause as a whole so the UI cannot use part of an inconsistent selection.
pub fn decode(raw: &str) -> Result<Vec<ConfigOption>, String> {
    let options: Vec<Box<RawValue>> = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let mut ids = BTreeSet::new();
    let mut output = Vec::with_capacity(options.len());
    for raw in options {
        crate::json::read(raw.get()).map_err(|e| format!("{e:?}"))?;
        let Header {
            id,
            name,
            category,
            description,
            kind,
        } = serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
        if !ids.insert(id.clone()) {
            return Err(format!("Duplicate configuration option {id}"));
        }
        let control = if kind == "select" {
            let Select { current, options } =
                serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
            ConfigControl::Select {
                current,
                choices: read_choices(options)?,
            }
        } else {
            ConfigControl::Unknown {
                kind,
                raw: raw.get().to_owned(),
            }
        };
        output.push(ConfigOption {
            id,
            name,
            category,
            description,
            control,
        });
    }
    Ok(output)
}
fn read_choices(raw: Vec<Box<RawValue>>) -> Result<Vec<ConfigChoice>, String> {
    let mut choices = Vec::new();
    let mut groups = BTreeSet::new();
    let mut grouped = None;
    for entry in raw {
        let obj: serde_json::Value =
            serde_json::from_str(entry.get()).map_err(|e| e.to_string())?;
        let group = obj.get("group").is_some();
        if grouped.replace(group).is_some_and(|was| was != group) {
            return Err("Mixed configuration choices and groups".into());
        }
        if group {
            let g: Group = serde_json::from_str(entry.get()).map_err(|e| e.to_string())?;
            if !groups.insert(g.group.clone()) {
                return Err(format!("Duplicate configuration group {}", g.group));
            }
            choices.extend(g.options.into_iter().map(|mut c| {
                c.group = Some(g.name.clone());
                c
            }));
        } else {
            let choice: ConfigChoice =
                serde_json::from_str(entry.get()).map_err(|e| e.to_string())?;
            choices.push(choice);
        }
    }
    let mut ids = BTreeSet::new();
    for c in &choices {
        if !ids.insert(&c.value) {
            return Err(format!("Duplicate configuration value {}", c.value));
        }
    }
    Ok(choices)
}

pub const OPTIONS: &str = "configOptions";
pub const UPDATE: &str = super::names::CONFIG_OPTION_UPDATE;
pub const SET: &str = "session/set_config_option";
pub fn select(session: &str, config: &str, value: &str) -> serde_json::Value {
    serde_json::json!({"sessionId":session,"configId":config,"value":value})
}
