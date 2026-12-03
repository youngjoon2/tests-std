//! Structural descriptor decoding. Type/pack binding remains the host's separate check.

mod basic;
mod encoding;
mod exchanges;
mod limits;
mod simulation;

use super::*;
use crate::template::{TemplateContext, parse_template};
use hbs_schema::{TreeEntry, TreeKind, TreeTable, TreeValue};

pub(super) fn decode(tree: &Tree, units: &UnitTable) -> Decoded<Descriptor> {
    if let Some(range) = limits::excess(&tree.root) {
        return Decoded {
            value: None,
            diagnostics: vec![diagnostic(
                DescriptorKind::TemplateLimit,
                range,
                "descriptor exceeds 256 templates",
            )],
        };
    }
    let mut reader = Reader {
        units,
        framing_kind: None,
        diagnostics: Vec::new(),
    };
    let value = reader.descriptor(&tree.root);
    reader.diagnostics.sort_by(|left, right| {
        (left.range.start, left.range.end, left.kind.0).cmp(&(
            right.range.start,
            right.range.end,
            right.kind.0,
        ))
    });
    Decoded {
        value: if reader.diagnostics.is_empty() {
            value
        } else {
            None
        },
        diagnostics: reader.diagnostics,
    }
}

/// The `settings` or `target` schemas of a table (32.2), read as a descriptor reads them, with
/// their findings: the RSP virtual target's schemas are the same schemas (36.2).
pub(super) fn param_schemas(
    entry: Option<&TreeEntry>,
    units: &UnitTable,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<ParamSchema> {
    let mut reader = Reader {
        units,
        framing_kind: None,
        diagnostics: Vec::new(),
    };
    let schemas = reader.schemas(entry);
    diagnostics.append(&mut reader.diagnostics);
    schemas
}

struct Reader<'a> {
    units: &'a UnitTable,
    /// The framing kind once `framing` is read; the tables after it are read under it.
    framing_kind: Option<FramingKind>,
    diagnostics: Vec<Diagnostic>,
}

fn vendor_table(table: &TreeTable) -> bool {
    !table.entries.is_empty()
        && table
            .entries
            .iter()
            .all(|entry| matches!(entry.value.kind, TreeKind::Table(_)))
}

impl Reader<'_> {
    fn descriptor(&mut self, table: &TreeTable) -> Option<Descriptor> {
        self.keys(
            table,
            &[
                "framing",
                "channels",
                "transport",
                "settings",
                "target",
                "template_status",
                "open_effects",
                "open",
                "identify",
                "verb",
                "reading",
                "safe",
                "kick",
                "health",
                "stream",
                "sim",
            ],
            &["framing", "identify"],
        );
        let framing = table
            .get("framing")
            .and_then(|entry| self.framing(&entry.value));
        self.framing_kind = framing.as_ref().map(|framing| framing.kind);
        let channels = table
            .get("channels")
            .and_then(|entry| self.channels(&entry.value));
        let transport = table
            .get("transport")
            .and_then(|entry| self.transport(&entry.value));
        let settings = self.schemas(table.get("settings"));
        let target = self.schemas(table.get("target"));
        let kind = self.framing_kind;
        if let Some(unit) = target.iter().find(|entry| entry.name.as_str() == "unit") {
            match kind {
                Some(FramingKind::ModbusRtu) => self.add(
                    DescriptorKind::KeyConflict,
                    unit.type_word.range,
                    "RTU forbids target.unit; declare unit on the device in the bench file",
                ),
                Some(FramingKind::ModbusTcp) => self.add(
                    DescriptorKind::KeyConflict,
                    unit.type_word.range,
                    "Modbus TCP forbids target.unit; declare unit on the device in the bench file",
                ),
                _ => {}
            }
        }
        if kind == Some(FramingKind::ModbusTcp) {
            if let Some(declared) = &transport
                && declared.kind.value.as_str() != "tcp"
            {
                self.add(
                    DescriptorKind::KeyConflict,
                    declared.kind.range,
                    "Modbus TCP framing runs over the tcp transport only",
                );
            }
            // Every Modbus TCP request is answered: a write-only kick leaves a reply unread.
            if let Some(kick) = table.get("kick") {
                self.add(
                    DescriptorKind::KeyConflict,
                    kick.key_range,
                    "Modbus TCP answers every request; a write-only kick would leave its reply unread",
                );
            }
        }
        let mut unverified_template = false;
        if let Some(entry) = table.get("template_status")
            && let Some(word) = self.text(&entry.value)
        {
            if word == "unverified" {
                unverified_template = true;
            } else {
                self.add(
                    DescriptorKind::WordUnknown,
                    entry.value.range,
                    "unknown template status",
                );
            }
        }
        let open_effects = self.open_effects(table.get("open_effects"));
        let identify = table
            .get("identify")
            .and_then(|entry| self.identify(&entry.value));
        let normal_open = table
            .get("open")
            .and_then(|entry| self.exchange(&entry.value, false));
        if let Some(open) = &normal_open
            && open.query.text.is_empty()
        {
            self.add(
                DescriptorKind::ValueOutOfRange,
                open.query.range,
                "normal open requires a nonempty request",
            );
        }
        let bus_on = open_effects
            .iter()
            .any(|effect| effect.value == OpenEffect::BusOn);
        if normal_open.is_some() != bus_on
            || (bus_on
                && (!open_effects
                    .iter()
                    .any(|effect| effect.value == OpenEffect::Bytes)
                    || !framing
                        .as_ref()
                        .is_some_and(|f| f.kind == FramingKind::Slcan)))
        {
            self.add(
                DescriptorKind::KeyConflict,
                table.range,
                "SLCAN normal open requires open, bytes and bus_on together",
            );
        }
        let (verbs, vendor) = self.verbs(table.get("verb"));
        let readings = self.readings(table.get("reading"));
        let safe = table
            .get("safe")
            .and_then(|entry| self.send_only(&entry.value))
            .map(|send| SafeTemplate { send });
        let kick = table
            .get("kick")
            .and_then(|entry| self.send_only(&entry.value));
        let health = table
            .get("health")
            .and_then(|entry| self.health_exchange(&entry.value))
            .map(|exchange| HealthTemplate { exchange });
        let streams = self.streams(table.get("stream"));
        let sim = table
            .get("sim")
            .and_then(|entry| self.simulation(&entry.value));
        if let (Some(transport), Some(settings_table)) = (&transport, table.get("settings"))
            && let TreeKind::Table(settings_table) = &settings_table.value.kind
        {
            for setting in &settings_table.entries {
                if transport
                    .values
                    .iter()
                    .any(|(key, _)| key.value.as_str() == setting.key)
                {
                    self.add(
                        DescriptorKind::KeyConflict,
                        setting.key_range,
                        "setting duplicates a transport constant",
                    );
                }
            }
        }
        if let Some(framing) = &framing
            && matches!(
                framing.kind,
                FramingKind::HexFrame | FramingKind::ModbusRtu | FramingKind::ModbusTcp
            )
            && let Some(streams) = table.get("stream")
        {
            self.add(
                DescriptorKind::KeyConflict,
                streams.key_range,
                "stream requires line framing",
            );
        }
        let descriptor = Descriptor {
            range: table.range,
            framing: framing?,
            channels,
            transport,
            settings,
            target,
            unverified_template,
            open_effects,
            identify: identify?,
            normal_open,
            verbs,
            readings,
            safe,
            kick,
            health,
            streams,
            vendor,
            sim,
        };
        self.encoding(&descriptor);
        Some(descriptor)
    }

    fn add(&mut self, kind: DescriptorKind, range: ByteRange, detail: &str) {
        self.diagnostics.push(diagnostic(kind, range, detail));
    }
    fn keys(&mut self, table: &TreeTable, allowed: &[&str], required: &[&str]) {
        for entry in &table.entries {
            if !allowed.contains(&entry.key.as_str()) {
                self.add(
                    DescriptorKind::KeyUnknown,
                    entry.key_range,
                    &format!("unknown key: {}", entry.key),
                );
            }
        }
        for key in required {
            if table.get(key).is_none() {
                self.add(
                    DescriptorKind::KeyMissing,
                    table.range,
                    &format!("missing key: {key}"),
                );
            }
        }
    }
    fn table<'t>(&mut self, value: &'t TreeValue) -> Option<&'t TreeTable> {
        match &value.kind {
            TreeKind::Table(table) => Some(table),
            _ => {
                self.add(DescriptorKind::ValueType, value.range, "expected table");
                None
            }
        }
    }
    fn text<'t>(&mut self, value: &'t TreeValue) -> Option<&'t str> {
        match &value.kind {
            TreeKind::Text(text) => Some(text),
            _ => {
                self.add(DescriptorKind::ValueType, value.range, "expected text");
                None
            }
        }
    }
    fn bool(&mut self, value: &TreeValue) -> Option<bool> {
        match value.kind {
            TreeKind::Bool(value) => Some(value),
            _ => {
                self.add(DescriptorKind::ValueType, value.range, "expected bool");
                None
            }
        }
    }
    fn number(&mut self, value: &TreeValue) -> Option<u32> {
        let TreeKind::Integer(number) = value.kind else {
            self.add(DescriptorKind::ValueType, value.range, "expected integer");
            return None;
        };
        match u32::try_from(number) {
            Ok(number) => Some(number),
            Err(_) => {
                self.add(
                    DescriptorKind::ValueOutOfRange,
                    value.range,
                    "integer does not fit u32",
                );
                None
            }
        }
    }
    fn name(&mut self, entry: &TreeEntry) -> Option<Spanned<Name>> {
        match Name::new(&entry.key) {
            Some(value) => Some(Spanned {
                value,
                range: entry.key_range,
            }),
            None => {
                self.add(
                    DescriptorKind::WordUnknown,
                    entry.key_range,
                    "key is not one Name",
                );
                None
            }
        }
    }
    fn atom(&mut self, value: &TreeValue) -> Option<Spanned<SettingAtom>> {
        let atom = match &value.kind {
            TreeKind::Text(text) => SettingAtom::Text(text.clone()),
            TreeKind::Integer(number) => SettingAtom::Integer(*number),
            TreeKind::Bool(value) => SettingAtom::Bool(*value),
            _ => {
                self.add(
                    DescriptorKind::ValueType,
                    value.range,
                    "expected text, integer or bool",
                );
                return None;
            }
        };
        Some(Spanned {
            value: atom,
            range: value.range,
        })
    }
    fn template(&mut self, value: &TreeValue, context: TemplateContext) -> Option<Template> {
        let text = self.text(value)?;
        self.template_text(text, value.range, context)
    }
    fn template_text(
        &mut self,
        text: &str,
        range: ByteRange,
        context: TemplateContext,
    ) -> Option<Template> {
        let parsed = parse_template(text, range, context, self.units);
        self.diagnostics.extend(parsed.diagnostics);
        parsed.value
    }
}
