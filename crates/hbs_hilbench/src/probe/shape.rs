use serde_json::{Value, json, value::RawValue};
use std::{
    collections::BTreeSet,
    hash::{DefaultHasher, Hash, Hasher},
};

// ST-3: a human-reviewable structural sample, independent of RPC capture limits.
pub const MAX_DEPTH: usize = 16;
pub const MAX_VARIANTS: usize = 16;
const MAX_NODES: usize = 2048;
const MAX_NAMES: usize = 8192;
const MAX_NAME_BYTES: usize = 256;

fn fingerprint(text: &str) -> u64 {
    let mut hash = DefaultHasher::new();
    text.hash(&mut hash);
    hash.finish()
}

/// Hash collisions only suppress additional names; hashes are never exported.
/// Saturation suppresses *all* names rather than forgetting a private value.
#[derive(Default)]
pub(super) struct Privacy {
    values: BTreeSet<u64>,
    private: BTreeSet<u64>,
    saturated: bool,
    incomplete: bool,
}

impl Privacy {
    pub fn observe(&mut self, raw: &str, allowed_tokens: &[&str]) {
        let allowed: BTreeSet<usize> = allowed_tokens.iter().map(|s| s.as_ptr() as usize).collect();
        let mut pos = 0;
        while pos < raw.len() {
            if raw.as_bytes()[pos] != b'"' {
                pos += 1;
                continue;
            }
            let end = string_end(raw, pos);
            let token = &raw[pos..end];
            let tail = raw[end..].trim_start();
            if !tail.starts_with(':')
                && let Ok(value) = serde_json::from_str::<String>(token)
            {
                let hash = fingerprint(&value);
                self.values.insert(hash);
                if !allowed.contains(&(token.as_ptr() as usize)) {
                    self.private.insert(hash);
                }
                if self.values.len() >= MAX_NAMES {
                    self.saturated = true;
                }
            }
            pos = end;
            if self.saturated {
                break;
            }
        }
    }

    pub fn name(&self, name: &str, key: bool) -> Value {
        if self.incomplete {
            json!({"redacted": "IncompleteObservation"})
        } else if self.saturated {
            json!({"redacted": "PrivacyLimit"})
        } else if name.len() > MAX_NAME_BYTES {
            json!({"redacted": "NameBytes"})
        } else if (if key { &self.values } else { &self.private }).contains(&fingerprint(name)) {
            json!({"redacted": "StringValue"})
        } else {
            json!({"literal": name})
        }
    }

    pub fn saturated(&self) -> bool {
        self.saturated || self.incomplete
    }
    pub fn suppress(&mut self) {
        self.incomplete = true;
    }
}

// Input is validated as one RawValue before these scanners are used. They only
// split tokens: serde_json owns syntax/UTF-8/escape validation and number grammar.
fn string_end(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    let mut pos = start + 1;
    while pos < bytes.len() {
        match bytes[pos] {
            b'\\' => pos += 2,
            b'"' => return pos + 1,
            _ => pos += 1,
        }
    }
    bytes.len()
}

fn value_end(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    let mut pos = start;
    let mut depth = 0;
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' => {
                pos = string_end(text, pos);
                if depth == 0 {
                    return pos;
                }
                continue;
            }
            b'[' | b'{' => depth += 1,
            b']' | b'}' => {
                if depth == 0 {
                    return pos;
                }
                depth -= 1;
                if depth == 0 {
                    return pos + 1;
                }
            }
            b',' | b' ' | b'\n' | b'\r' | b'\t' if depth == 0 => return pos,
            _ => (),
        }
        pos += 1;
    }
    pos
}

/// Ordered, duplicate-preserving children of a validated object/array.
pub(super) fn children(raw: &str) -> impl Iterator<Item = (Option<String>, &str)> {
    let object = raw.starts_with('{');
    let mut pos = 1;
    std::iter::from_fn(move || {
        while pos < raw.len()
            && (raw.as_bytes()[pos].is_ascii_whitespace() || raw.as_bytes()[pos] == b',')
        {
            pos += 1;
        }
        if pos >= raw.len() || matches!(raw.as_bytes()[pos], b'}' | b']') {
            return None;
        }
        let key = if object {
            let end = string_end(raw, pos);
            let key = serde_json::from_str::<String>(&raw[pos..end]).ok()?;
            pos = end;
            while pos < raw.len()
                && (raw.as_bytes()[pos].is_ascii_whitespace() || raw.as_bytes()[pos] == b':')
            {
                pos += 1;
            }
            Some(key)
        } else {
            None
        };
        let end = value_end(raw, pos);
        let value = &raw[pos..end];
        pos = end;
        Some((key, value))
    })
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Shape {
    Atom(&'static str),
    Limited(&'static str),
    Object(Vec<(String, bool, Shape)>, usize),
    Array {
        count: usize,
        variants: Vec<(Shape, usize)>,
        omitted: usize,
    },
}

impl Shape {
    pub fn read(raw: &RawValue, privacy: &Privacy) -> Self {
        let mut budget = MAX_NODES;
        Self::parse(raw.get(), 0, &mut budget, privacy)
    }

    fn parse(raw: &str, depth: usize, budget: &mut usize, privacy: &Privacy) -> Self {
        if *budget == 0 {
            return Self::Limited("Nodes");
        }
        *budget -= 1;
        let kind = match raw.as_bytes()[0] {
            b'n' => "null",
            b't' | b'f' => "boolean",
            b'"' => "string",
            b'[' => "array",
            b'{' => "object",
            _ if raw.contains(['.', 'e', 'E']) => "number",
            _ => "integer",
        };
        if !matches!(kind, "array" | "object") {
            return Self::Atom(kind);
        }
        if depth >= MAX_DEPTH {
            return Self::Limited("Depth");
        }
        if kind == "object" {
            let mut fields = Vec::new();
            let mut seen = BTreeSet::new();
            let mut omitted = 0;
            for (key, value) in children(raw) {
                if *budget == 0 {
                    omitted += 1;
                    continue;
                }
                if let Some(key) = key {
                    let duplicate = !seen.insert(key.clone());
                    fields.push((
                        key,
                        duplicate,
                        Self::parse(value, depth + 1, budget, privacy),
                    ));
                }
            }
            Self::Object(fields, omitted)
        } else {
            let mut count = 0;
            let mut variants: Vec<(Self, usize)> = Vec::new();
            let mut omitted = 0;
            for (_, value) in children(raw) {
                count += 1;
                if *budget == 0 {
                    omitted += 1;
                    continue;
                }
                let shape = Self::parse(value, depth + 1, budget, privacy);
                let rendered = shape.render(privacy);
                if let Some((_, n)) = variants
                    .iter_mut()
                    .find(|(s, _)| s.render(privacy) == rendered)
                {
                    *n += 1;
                } else if variants.len() < MAX_VARIANTS {
                    variants.push((shape, 1));
                } else {
                    omitted += 1;
                }
            }
            Self::Array {
                count,
                variants,
                omitted,
            }
        }
    }

    pub fn render(&self, privacy: &Privacy) -> Value {
        match self {
            Self::Atom(kind) => json!({"type": kind}),
            Self::Limited(reason) => json!({"omitted": reason}),
            Self::Object(fields, omitted) => {
                json!({"type":"object", "fields": fields.iter().map(|(name, duplicate, value)| json!({"key":privacy.name(name, true), "duplicate": duplicate, "shape":value.render(privacy)})).collect::<Vec<_>>(), "omitted_fields":omitted})
            }
            Self::Array {
                count,
                variants,
                omitted,
            } => {
                // Later responses may redact more names, making two previously
                // distinct shapes identical. Regroup the visible shapes then.
                let mut groups: Vec<(Value, usize)> = Vec::new();
                for (shape, n) in variants {
                    let rendered = shape.render(privacy);
                    if let Some((_, total)) = groups.iter_mut().find(|(s, _)| s == &rendered) {
                        *total += n;
                    } else {
                        groups.push((rendered, *n));
                    }
                }
                json!({"type":"array", "count":count, "variants":groups.into_iter().map(|(shape, count)|json!({"shape":shape,"count":count})).collect::<Vec<_>>(),"omitted_elements":omitted})
            }
        }
    }
}

pub(super) fn names(value: &Value, output: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(name)) = map.get("literal") {
                output.insert(name.clone());
            }
            for value in map.values() {
                names(value, output);
            }
        }
        Value::Array(items) => {
            for value in items {
                names(value, output);
            }
        }
        _ => (),
    }
}
