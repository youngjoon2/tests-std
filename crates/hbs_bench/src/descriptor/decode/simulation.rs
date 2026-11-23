use super::*;
use crate::template::TemplatePart;

impl Reader<'_> {
    pub(super) fn simulation(&mut self, value: &TreeValue) -> Option<SimTable> {
        let table = self.table(value)?;
        // Other keys here are request templates, not an open-ended extension dictionary.
        if table.get("state").is_none() {
            self.add(DescriptorKind::KeyMissing, table.range, "sim needs state");
        }
        let per_channel = table
            .get("per_channel")
            .and_then(|entry| self.bool(&entry.value))
            == Some(true);
        let state = self.state(table.get("state"));
        let mut samples = Vec::new();
        if let Some(table) = table
            .get("samples")
            .and_then(|entry| self.table(&entry.value))
        {
            for entry in &table.entries {
                let name = self.name(entry);
                if let (Some(name), Some(text)) = (name, self.text(&entry.value)) {
                    samples.push((
                        name,
                        Spanned {
                            value: text.to_owned(),
                            range: entry.value.range,
                        },
                    ));
                }
            }
        }
        let mut rules = Vec::new();
        for entry in &table.entries {
            if matches!(entry.key.as_str(), "state" | "per_channel" | "samples") {
                continue;
            }
            let request =
                self.template_text(&entry.key, entry.key_range, TemplateContext::SimRequest);
            let Some(table) = self.table(&entry.value) else {
                continue;
            };
            self.keys(table, &["set", "reply", "reply_cases", "map"], &[]);
            if table.get("set").is_none()
                && table.get("reply").is_none()
                && table.get("reply_cases").is_none()
            {
                self.add(
                    DescriptorKind::KeyMissing,
                    table.range,
                    "sim rule needs set or reply",
                );
            }
            let mut set = Vec::new();
            let mut captures = Vec::new();
            if let Some(assignments) = table.get("set").and_then(|entry| self.table(&entry.value)) {
                for entry in &assignments.entries {
                    let key = self.name(entry);
                    if let TreeKind::Table(capture) = &entry.value.kind {
                        self.keys(capture, &["capture"], &["capture"]);
                        if let Some(source) = capture.get("capture")
                            && let Some(text) = self.text(&source.value)
                            && let Some(key) = key
                        {
                            if let Some(value) = Name::new(text) {
                                captures.push((
                                    key,
                                    Spanned {
                                        value,
                                        range: source.value.range,
                                    },
                                ));
                            } else {
                                self.add(
                                    DescriptorKind::ValueType,
                                    source.value.range,
                                    "capture needs a name",
                                );
                            }
                        }
                    } else if let (Some(key), Some(value)) = (key, self.atom(&entry.value)) {
                        set.push((key, value));
                    }
                }
            }
            for (key, capture) in &captures {
                if !state.iter().any(|(held, _)| held.value == key.value) {
                    self.add(
                        DescriptorKind::KeyUnknown,
                        key.range,
                        "capture sets undeclared sim state",
                    );
                }
                if request.as_ref().is_some_and(|request| !request.parts.iter().any(|part| matches!(&part.value, TemplatePart::Placeholder { name, .. } if name == &capture.value))) {
                    self.add(DescriptorKind::TemplateType, capture.range, "capture is absent from this request");
                }
            }
            for (key, value) in &set {
                match state.iter().find(|(held, _)| held.value == key.value) {
                    None => self.add(
                        DescriptorKind::KeyUnknown,
                        key.range,
                        "set names an undeclared sim state",
                    ),
                    Some((_, held))
                        if std::mem::discriminant(&held.value)
                            != std::mem::discriminant(&value.value) =>
                    {
                        self.add(
                            DescriptorKind::ValueType,
                            value.range,
                            "set changes the declared state value kind",
                        )
                    }
                    _ => {}
                }
            }
            let reply = table
                .get("reply")
                .and_then(|entry| self.template(&entry.value, TemplateContext::SimReply));
            let reply_cases = table
                .get("reply_cases")
                .and_then(|entry| self.reply_cases(&entry.value, &state));
            if reply_cases.is_some() && (reply.is_some() || table.get("map").is_some()) {
                self.add(
                    DescriptorKind::KeyConflict,
                    table.range,
                    "reply_cases excludes reply and map",
                );
            }
            let map = self.map(
                table.get("map"),
                reply.as_ref(),
                table.get("reply").is_some(),
            );
            for reply in reply.iter().chain(
                reply_cases
                    .as_ref()
                    .into_iter()
                    .flat_map(|choices| choices.cases.iter().map(|(_, reply)| reply)),
            ) {
                let Some(request) = &request else {
                    continue;
                };
                for part in &reply.parts {
                    if let TemplatePart::Placeholder { name, .. } = &part.value {
                        let in_state = state.iter().any(|(key, _)| key.value == *name);
                        let in_request = request.parts.iter().any(|part| matches!(&part.value, TemplatePart::Placeholder { name: key, .. } if key == name));
                        if !in_state && !in_request {
                            self.add(
                                DescriptorKind::TemplateType,
                                reply.range,
                                "sim reply needs a declared state or request capture",
                            );
                        } else if in_state && in_request {
                            self.add(
                                DescriptorKind::TemplateType,
                                reply.range,
                                "sim reply name has two sources",
                            );
                        }
                    }
                }
            }
            if let Some(request) = request {
                rules.push(SimRule {
                    request,
                    set,
                    captures,
                    reply,
                    reply_cases,
                    map,
                });
            }
        }
        Some(SimTable {
            samples,
            per_channel,
            state,
            rules,
        })
    }

    fn reply_cases(
        &mut self,
        value: &TreeValue,
        state: &[(Spanned<Name>, Spanned<SettingAtom>)],
    ) -> Option<SimReplies> {
        let table = self.table(value)?;
        self.keys(table, &["state", "values"], &["state", "values"]);
        let entry = table.get("state")?;
        let text = self.text(&entry.value)?;
        let Some(name) = Name::new(text) else {
            self.add(
                DescriptorKind::ValueType,
                entry.value.range,
                "reply_cases state needs a name",
            );
            return None;
        };
        if !state
            .iter()
            .any(|(key, value)| key.value == name && matches!(value.value, SettingAtom::Text(_)))
        {
            self.add(
                DescriptorKind::TemplateType,
                entry.value.range,
                "reply_cases selects declared text state",
            );
        }
        let values = self.table(&table.get("values")?.value)?;
        if values.entries.is_empty() {
            self.add(
                DescriptorKind::KeyMissing,
                values.range,
                "reply_cases needs branches",
            );
        }
        let mut cases = Vec::new();
        for entry in &values.entries {
            if let Some(template) = self.template(&entry.value, TemplateContext::SimReply) {
                cases.push((
                    Spanned {
                        value: entry.key.clone(),
                        range: entry.key_range,
                    },
                    template,
                ));
            }
        }
        Some(SimReplies {
            state: Spanned {
                value: name,
                range: entry.value.range,
            },
            cases,
        })
    }

    fn state(&mut self, entry: Option<&TreeEntry>) -> Vec<(Spanned<Name>, Spanned<SettingAtom>)> {
        let Some(table) = entry.and_then(|entry| self.table(&entry.value)) else {
            return Vec::new();
        };
        let mut values = Vec::new();
        for entry in &table.entries {
            let name = self.name(entry);
            let value = self.atom(&entry.value);
            if let (Some(name), Some(value)) = (name, value) {
                values.push((name, value));
            }
        }
        values
    }
}
