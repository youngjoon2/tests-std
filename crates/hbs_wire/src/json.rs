//! The JSON text of a body or a record line, read and written by this crate alone.
//!
//! The reader keeps every member in the order it was received, each with the exact text of
//! its value (so an opaque member and a number are what was sent, byte for byte), refuses an
//! object that holds a key twice at any depth (FB-9), and numbers the members in text order,
//! so that unknown members are reported in the order they were received. Nothing is turned
//! into a floating-point number.
//!
//! The writer writes members in the order it is given them, with no insignificant white space,
//! and escapes strings as `serde_json` does.

use std::collections::BTreeSet;
use std::fmt;

use serde::Deserializer as _;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;

use crate::common::{RawJson, WireError};

/// How deep objects and arrays may nest in a text this crate reads: the recursion limit
/// `serde_json` applies to its own values. A deeper text is not read (`NotObject`), so that no
/// text can exhaust the stack.
const MAX_DEPTH: usize = 128;

/// One JSON value of a text that was read, with the exact text it was read from.
pub(crate) struct Node<'a> {
    pub(crate) raw: &'a RawValue,
    pub(crate) kind: Kind<'a>,
}

/// What a value is. Numbers and strings keep only their text in [`Node::raw`].
pub(crate) enum Kind<'a> {
    Null,
    Bool(bool),
    Number,
    String,
    Array(Vec<Node<'a>>),
    Object(Vec<Member<'a>>),
}

/// One member of an object.
pub(crate) struct Member<'a> {
    pub(crate) key: String,
    /// The place of this member among all members of the text, in text order.
    pub(crate) order: usize,
    pub(crate) value: Node<'a>,
}

/// Reads one JSON object. White space around and inside it is accepted; anything after it
/// is not.
pub(crate) fn read(text: &str) -> Result<Node<'_>, WireError> {
    let raw: &RawValue = serde_json::from_str(text).map_err(|_| WireError::NotObject)?;
    if !raw.get().starts_with('{') {
        return Err(WireError::NotObject);
    }
    let mut order = 0;
    build(raw, 0, &mut order)
}

/// Reads one JSON value of any type, with the rules of [`read`] inside it: a text that is not
/// one JSON value, or that nests deeper than this crate reads, is [`WireError::NotObject`].
pub(crate) fn read_value(text: &str) -> Result<Node<'_>, WireError> {
    let raw: &RawValue = serde_json::from_str(text).map_err(|_| WireError::NotObject)?;
    let mut order = 0;
    build(raw, 0, &mut order)
}

fn build<'a>(raw: &'a RawValue, depth: usize, order: &mut usize) -> Result<Node<'a>, WireError> {
    let text = raw.get();
    let kind = match text.as_bytes().first() {
        Some(b'{' | b'[') if depth >= MAX_DEPTH => return Err(WireError::NotObject),
        Some(b'{') => Kind::Object(members(text, depth + 1, order)?),
        Some(b'[') => Kind::Array(items(text, depth + 1, order)?),
        Some(b'"') => Kind::String,
        Some(b't') => Kind::Bool(true),
        Some(b'f') => Kind::Bool(false),
        Some(b'n') => Kind::Null,
        _ => Kind::Number,
    };
    Ok(Node { raw, kind })
}

fn members<'a>(
    text: &'a str,
    depth: usize,
    order: &mut usize,
) -> Result<Vec<Member<'a>>, WireError> {
    let mut failure = None;
    let read = serde_json::Deserializer::from_str(text).deserialize_map(Members {
        depth,
        order,
        failure: &mut failure,
    });
    read.map_err(|_| failure.unwrap_or(WireError::NotObject))
}

fn items<'a>(text: &'a str, depth: usize, order: &mut usize) -> Result<Vec<Node<'a>>, WireError> {
    let mut failure = None;
    let read = serde_json::Deserializer::from_str(text).deserialize_seq(Items {
        depth,
        order,
        failure: &mut failure,
    });
    read.map_err(|_| failure.unwrap_or(WireError::NotObject))
}

/// Reads the members of one object, each value built before the next key is read, so that
/// members are numbered in text order and the first repeated key in the text is the one named.
struct Members<'o> {
    depth: usize,
    order: &'o mut usize,
    failure: &'o mut Option<WireError>,
}

impl<'de> Visitor<'de> for Members<'_> {
    type Value = Vec<Member<'de>>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut seen = BTreeSet::new();
        let mut members = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if !seen.insert(key.clone()) {
                *self.failure = Some(WireError::DuplicateKey { key });
                return Err(de::Error::custom("a key twice in one object"));
            }
            let raw: &'de RawValue = map.next_value()?;
            let order = *self.order;
            *self.order += 1;
            match build(raw, self.depth, self.order) {
                Ok(value) => members.push(Member { key, order, value }),
                Err(error) => {
                    *self.failure = Some(error);
                    return Err(de::Error::custom("a member that cannot be read"));
                }
            }
        }
        Ok(members)
    }
}

struct Items<'o> {
    depth: usize,
    order: &'o mut usize,
    failure: &'o mut Option<WireError>,
}

impl<'de> Visitor<'de> for Items<'_> {
    type Value = Vec<Node<'de>>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON array")
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Self::Value, S::Error> {
        let mut items = Vec::new();
        while let Some(raw) = seq.next_element::<&'de RawValue>()? {
            match build(raw, self.depth, self.order) {
                Ok(item) => items.push(item),
                Err(error) => {
                    *self.failure = Some(error);
                    return Err(de::Error::custom("an element that cannot be read"));
                }
            }
        }
        Ok(items)
    }
}

impl<'a> Node<'a> {
    /// The exact JSON text of this value.
    pub(crate) fn text(&self) -> &'a str {
        self.raw.get()
    }

    /// The value as opaque JSON: its text as received.
    pub(crate) fn raw_json(&self) -> RawJson {
        RawJson::new(self.raw.to_owned())
    }

    pub(crate) fn is_null(&self) -> bool {
        matches!(self.kind, Kind::Null)
    }

    /// `{}`, `[]` or `""`: what a record line must not write in place of nothing.
    pub(crate) fn is_empty(&self) -> bool {
        match &self.kind {
            Kind::Object(members) => members.is_empty(),
            Kind::Array(items) => items.is_empty(),
            Kind::String => self.text() == "\"\"",
            Kind::Null | Kind::Bool(_) | Kind::Number => false,
        }
    }

    /// A JSON string, unescaped.
    pub(crate) fn string(&self, field: &'static str) -> Result<String, WireError> {
        match self.kind {
            Kind::String => {
                serde_json::from_str(self.text()).map_err(|_| WireError::WrongType { field })
            }
            _ => Err(WireError::WrongType { field }),
        }
    }

    pub(crate) fn bool(&self, field: &'static str) -> Result<bool, WireError> {
        match self.kind {
            Kind::Bool(value) => Ok(value),
            _ => Err(WireError::WrongType { field }),
        }
    }

    /// A JSON integer that is not negative: digits only, so `1.0`, `1e3` and `-1` are not one.
    pub(crate) fn u64(&self, field: &'static str) -> Result<u64, WireError> {
        let text = self.text();
        match self.kind {
            Kind::Number if text.bytes().all(|byte| byte.is_ascii_digit()) => {
                text.parse().map_err(|_| WireError::WrongType { field })
            }
            _ => Err(WireError::WrongType { field }),
        }
    }

    pub(crate) fn u32(&self, field: &'static str) -> Result<u32, WireError> {
        u32::try_from(self.u64(field)?).map_err(|_| WireError::WrongType { field })
    }

    pub(crate) fn usize(&self, field: &'static str) -> Result<usize, WireError> {
        usize::try_from(self.u64(field)?).map_err(|_| WireError::WrongType { field })
    }

    /// A JSON integer with an optional minus sign: no fraction and no exponent.
    pub(crate) fn i64(&self, field: &'static str) -> Result<i64, WireError> {
        let text = self.text();
        let digits = text.strip_prefix('-').unwrap_or(text);
        match self.kind {
            Kind::Number if digits.bytes().all(|byte| byte.is_ascii_digit()) => {
                text.parse().map_err(|_| WireError::WrongType { field })
            }
            _ => Err(WireError::WrongType { field }),
        }
    }

    /// The elements of a JSON array.
    pub(crate) fn items(&self, field: &'static str) -> Result<&[Node<'a>], WireError> {
        match &self.kind {
            Kind::Array(items) => Ok(items),
            _ => Err(WireError::WrongType { field }),
        }
    }

    /// The members of a JSON object whose keys are names chosen by the sender (`args`,
    /// `values`).
    pub(crate) fn entries(&self, field: &'static str) -> Result<&[Member<'a>], WireError> {
        match &self.kind {
            Kind::Object(members) => Ok(members),
            _ => Err(WireError::WrongType { field }),
        }
    }
}

/// The members of one object being read: each member the reader takes is known, every other
/// one is reported by its path from the object that was read first (`hbs_wire.md` 5).
pub(crate) struct Fields<'n, 'a> {
    members: &'n [Member<'a>],
    taken: Vec<bool>,
    path: String,
    /// Unknown members of the objects read inside this one, with their places in the text.
    found: Vec<(usize, String)>,
}

impl<'n, 'a> Fields<'n, 'a> {
    /// The members of the object a whole text holds.
    pub(crate) fn root(node: &'n Node<'a>) -> Result<Fields<'n, 'a>, WireError> {
        match &node.kind {
            Kind::Object(members) => Ok(Fields::new(members, String::new())),
            _ => Err(WireError::NotObject),
        }
    }

    /// The members of `node`, an object read on its own (an element of an array a whole text
    /// holds): [`WireError::WrongType`] of `field` when it is no object.
    pub(crate) fn of(node: &'n Node<'a>, field: &'static str) -> Result<Fields<'n, 'a>, WireError> {
        match &node.kind {
            Kind::Object(members) => Ok(Fields::new(members, String::new())),
            _ => Err(WireError::WrongType { field }),
        }
    }

    fn new(members: &'n [Member<'a>], path: String) -> Fields<'n, 'a> {
        Fields {
            members,
            taken: vec![false; members.len()],
            path,
            found: Vec::new(),
        }
    }

    /// The path of a member of this object: `key`, or `<path>.<key>` inside another object.
    pub(crate) fn path_of(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.path)
        }
    }

    /// How many members the object has, known or not.
    pub(crate) fn len(&self) -> usize {
        self.members.len()
    }

    /// The member `key`, if the object has it. It is known from now on.
    pub(crate) fn opt(&mut self, key: &str) -> Option<&'n Node<'a>> {
        let members = self.members;
        let (at, member) = members
            .iter()
            .enumerate()
            .find(|(_, member)| member.key == key)?;
        if let Some(taken) = self.taken.get_mut(at) {
            *taken = true;
        }
        Some(&member.value)
    }

    /// The member `key`, which the object must have.
    pub(crate) fn req(&mut self, key: &'static str) -> Result<&'n Node<'a>, WireError> {
        self.opt(key).ok_or(WireError::Missing { field: key })
    }

    pub(crate) fn string(&mut self, key: &'static str) -> Result<String, WireError> {
        self.req(key)?.string(key)
    }

    pub(crate) fn opt_string(&mut self, key: &'static str) -> Result<Option<String>, WireError> {
        self.opt(key).map(|node| node.string(key)).transpose()
    }

    pub(crate) fn u64(&mut self, key: &'static str) -> Result<u64, WireError> {
        self.req(key)?.u64(key)
    }

    pub(crate) fn u32(&mut self, key: &'static str) -> Result<u32, WireError> {
        self.req(key)?.u32(key)
    }

    pub(crate) fn bool(&mut self, key: &'static str) -> Result<bool, WireError> {
        self.req(key)?.bool(key)
    }

    /// A string member read with `parse`, or [`WireError::WrongType`] when `parse` does not
    /// know the text.
    pub(crate) fn parsed<T>(
        &mut self,
        key: &'static str,
        parse: impl FnOnce(&str) -> Option<T>,
    ) -> Result<T, WireError> {
        parse(&self.string(key)?).ok_or(WireError::WrongType { field: key })
    }

    /// The array member `key` of strings.
    pub(crate) fn strings(&mut self, key: &'static str) -> Result<Vec<String>, WireError> {
        self.req(key)?
            .items(key)?
            .iter()
            .map(|item| item.string(key))
            .collect()
    }

    /// Reads the object member `key` with `read`.
    pub(crate) fn object<T>(
        &mut self,
        key: &'static str,
        read: impl FnOnce(&mut Fields<'n, 'a>) -> Result<T, WireError>,
    ) -> Result<T, WireError> {
        let node = self.req(key)?;
        let path = self.path_of(key);
        self.open(node, key, path, read)
    }

    /// Reads `node`, an object found at `path` inside this one, with `read`. `field` names the
    /// member that holds it, for the error when it is not an object.
    pub(crate) fn open<T>(
        &mut self,
        node: &'n Node<'a>,
        field: &'static str,
        path: String,
        read: impl FnOnce(&mut Fields<'n, 'a>) -> Result<T, WireError>,
    ) -> Result<T, WireError> {
        let Kind::Object(members) = &node.kind else {
            return Err(WireError::WrongType { field });
        };
        let mut inner = Fields::new(members, path);
        let value = read(&mut inner)?;
        let found = inner.into_found();
        self.found.extend(found);
        Ok(value)
    }

    /// Reads every element of the array member `key` with `read`, each an object at
    /// `<key>.<index>`.
    pub(crate) fn objects<T>(
        &mut self,
        key: &'static str,
        mut read: impl FnMut(&mut Fields<'n, 'a>) -> Result<T, WireError>,
    ) -> Result<Vec<T>, WireError> {
        let node = self.req(key)?;
        self.each(node, key, &mut read)
    }

    /// Reads every element of the array `node` (the member `key`) with `read`.
    pub(crate) fn each<T>(
        &mut self,
        node: &'n Node<'a>,
        key: &'static str,
        read: &mut impl FnMut(&mut Fields<'n, 'a>) -> Result<T, WireError>,
    ) -> Result<Vec<T>, WireError> {
        let path = self.path_of(key);
        let mut values = Vec::new();
        for (index, item) in node.items(key)?.iter().enumerate() {
            values.push(self.open(item, key, format!("{path}.{index}"), &mut *read)?);
        }
        Ok(values)
    }

    /// Reads every element of the array `node` (the member `key`) with `read`, each an object
    /// at `<key>.<index>` as [`Fields::each`] reads it, but keeps with each element what is its
    /// own: its text as received and the unknown members inside it. They are not this object's
    /// until [`Fields::adopt`] takes them.
    pub(crate) fn apart<T>(
        &mut self,
        node: &'n Node<'a>,
        key: &'static str,
        read: &mut impl FnMut(&mut Fields<'n, 'a>) -> Result<T, WireError>,
    ) -> Result<Vec<Apart<T>>, WireError> {
        let path = self.path_of(key);
        let mut values = Vec::new();
        for (index, item) in node.items(key)?.iter().enumerate() {
            let Kind::Object(members) = &item.kind else {
                return Err(WireError::WrongType { field: key });
            };
            let mut inner = Fields::new(members, format!("{path}.{index}"));
            let value = read(&mut inner)?;
            values.push(Apart {
                value,
                text: item.raw_json(),
                found: Found(inner.into_found()),
            });
        }
        Ok(values)
    }

    /// Takes the unknown members of an element read apart ([`Fields::apart`]) as members of
    /// this object, as [`Fields::each`] would have.
    pub(crate) fn adopt(&mut self, found: Found) {
        self.found.extend(found.0);
    }

    /// Reads every member of the object `node` (the member `key`, whose keys the sender
    /// names) with `read`, which is given the member's key. Each value is an object at
    /// `<key>.<name>`.
    pub(crate) fn named<T>(
        &mut self,
        node: &'n Node<'a>,
        key: &'static str,
        mut read: impl FnMut(&str, &mut Fields<'n, 'a>) -> Result<T, WireError>,
    ) -> Result<Vec<T>, WireError> {
        let path = self.path_of(key);
        let mut values = Vec::new();
        for member in node.entries(key)? {
            let at = format!("{path}.{}", member.key);
            values.push(self.open(&member.value, key, at, |inner| read(&member.key, inner))?);
        }
        Ok(values)
    }

    fn into_found(self) -> Vec<(usize, String)> {
        let mut found = self.found;
        for (member, taken) in self.members.iter().zip(&self.taken) {
            if !taken {
                let path = if self.path.is_empty() {
                    member.key.clone()
                } else {
                    format!("{}.{}", self.path, member.key)
                };
                found.push((member.order, path));
            }
        }
        found
    }

    /// The names of every unknown member of the text, in the order they were received.
    pub(crate) fn finish(self) -> Vec<String> {
        Found(self.into_found()).paths()
    }
}

/// The unknown members of an element read apart ([`Fields::apart`]), with their places in the
/// text.
pub(crate) struct Found(Vec<(usize, String)>);

impl Found {
    /// Their paths, in the order they were received.
    pub(crate) fn paths(self) -> Vec<String> {
        let mut found = self.0;
        found.sort_by_key(|(order, _)| *order);
        found.into_iter().map(|(_, path)| path).collect()
    }
}

/// One element of an array read with [`Fields::apart`]: what was read of it, its text as
/// received (without the white space around it), and the unknown members inside it.
pub(crate) struct Apart<T> {
    pub(crate) value: T,
    pub(crate) text: RawJson,
    pub(crate) found: Found,
}

/// Writes one JSON object: `fill` writes its members.
pub(crate) fn object(
    fill: impl FnOnce(&mut Object<'_>) -> Result<(), WireError>,
) -> Result<String, WireError> {
    let mut out = String::new();
    write_object(&mut out, fill)?;
    Ok(out)
}

/// Writes one JSON array: `fill` writes its elements.
pub(crate) fn array(
    fill: impl FnOnce(&mut Array<'_>) -> Result<(), WireError>,
) -> Result<String, WireError> {
    let mut out = String::new();
    write_array(&mut out, fill)?;
    Ok(out)
}

fn write_object(
    out: &mut String,
    fill: impl FnOnce(&mut Object<'_>) -> Result<(), WireError>,
) -> Result<(), WireError> {
    out.push('{');
    fill(&mut Object {
        out: &mut *out,
        empty: true,
    })?;
    out.push('}');
    Ok(())
}

fn write_array(
    out: &mut String,
    fill: impl FnOnce(&mut Array<'_>) -> Result<(), WireError>,
) -> Result<(), WireError> {
    out.push('[');
    fill(&mut Array {
        out: &mut *out,
        empty: true,
    })?;
    out.push(']');
    Ok(())
}

/// The members of an object being written, in the order they are given.
pub(crate) struct Object<'b> {
    out: &'b mut String,
    empty: bool,
}

impl Object<'_> {
    fn key(&mut self, key: &str) {
        if !self.empty {
            self.out.push(',');
        }
        self.empty = false;
        escape_into(self.out, key);
        self.out.push(':');
    }

    pub(crate) fn string(&mut self, key: &str, value: &str) {
        self.key(key);
        escape_into(self.out, value);
    }

    /// An integer member, in decimal.
    pub(crate) fn number(&mut self, key: &str, value: impl fmt::Display) {
        self.key(key);
        self.out.push_str(&value.to_string());
    }

    pub(crate) fn bool(&mut self, key: &str, value: bool) {
        self.key(key);
        self.out.push_str(if value { "true" } else { "false" });
    }

    pub(crate) fn null(&mut self, key: &str) {
        self.key(key);
        self.out.push_str("null");
    }

    /// A member whose value is JSON text that is written as it is.
    pub(crate) fn raw(&mut self, key: &str, json: &str) {
        self.key(key);
        self.out.push_str(json);
    }

    pub(crate) fn object(
        &mut self,
        key: &str,
        fill: impl FnOnce(&mut Object<'_>) -> Result<(), WireError>,
    ) -> Result<(), WireError> {
        self.key(key);
        write_object(self.out, fill)
    }

    pub(crate) fn array(
        &mut self,
        key: &str,
        fill: impl FnOnce(&mut Array<'_>) -> Result<(), WireError>,
    ) -> Result<(), WireError> {
        self.key(key);
        write_array(self.out, fill)
    }

    /// An array member of strings.
    pub(crate) fn strings(&mut self, key: &str, values: &[String]) {
        self.key(key);
        self.out.push('[');
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                self.out.push(',');
            }
            escape_into(self.out, value);
        }
        self.out.push(']');
    }
}

/// The elements of an array being written, in the order they are given.
pub(crate) struct Array<'b> {
    out: &'b mut String,
    empty: bool,
}

impl Array<'_> {
    fn next(&mut self) {
        if !self.empty {
            self.out.push(',');
        }
        self.empty = false;
    }

    pub(crate) fn number(&mut self, value: impl fmt::Display) {
        self.next();
        self.out.push_str(&value.to_string());
    }

    pub(crate) fn null(&mut self) {
        self.next();
        self.out.push_str("null");
    }

    pub(crate) fn string(&mut self, value: &str) {
        self.next();
        escape_into(self.out, value);
    }

    pub(crate) fn object(
        &mut self,
        fill: impl FnOnce(&mut Object<'_>) -> Result<(), WireError>,
    ) -> Result<(), WireError> {
        self.next();
        write_object(self.out, fill)
    }
}

/// `text` as a JSON string, escaped as `serde_json` writes strings: `"` and `\` with a
/// backslash, the control characters with their short escapes or `\u00xx`, everything else as
/// it is.
pub(crate) fn escape_into(out: &mut String, text: &str) {
    out.push('"');
    for letter in text.chars() {
        match letter {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if control < '\u{20}' => {
                out.push_str(&format!("\\u{:04x}", u32::from(control)));
            }
            other => out.push(other),
        }
    }
    out.push('"');
}

/// `text` as a JSON string.
pub(crate) fn escaped(text: &str) -> String {
    let mut out = String::new();
    escape_into(&mut out, text);
    out
}

/// The text as one JSON value held by a [`RawValue`].
pub(crate) fn raw_value(text: String) -> Result<Box<RawValue>, WireError> {
    RawValue::from_string(text).map_err(|error| WireError::Unencodable {
        detail: format!("not JSON: {error}"),
    })
}

/// Fails when two entries of a list that is written as one object share a key.
pub(crate) fn unique_keys<'k>(
    what: &str,
    keys: impl Iterator<Item = &'k str>,
) -> Result<(), WireError> {
    let mut seen = BTreeSet::new();
    for key in keys {
        if !seen.insert(key) {
            return Err(WireError::Unencodable {
                detail: format!("{what}: the name {key} twice"),
            });
        }
    }
    Ok(())
}
