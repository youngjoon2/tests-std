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
        let mut rules = Vec::new();
        for entry in &table.entries {
            if matches!(entry.key.as_str(), "state" | "per_channel") {
                continue;
            }
            let request =
                self.template_text(&entry.key, entry.key_range, TemplateContext::SimRequest);
            let Some(table) = self.table(&entry.value) else {
                continue;
            };
            self.keys(table, &["set", "reply", "map"], &[]);
            if table.get("set").is_none() && table.get("reply").is_none() {
                self.add(
                    DescriptorKind::KeyMissing,
                    table.range,
                    "sim rule needs set or reply",
                );
            }
            let set = self.state(table.get("set"));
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
            let map = self.map(
                table.get("map"),
                reply.as_ref(),
                table.get("reply").is_some(),
            );
            if let (Some(request), Some(reply)) = (&request, &reply) {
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
                    reply,
                    map,
                });
            }
        }
        Some(SimTable {
            per_channel,
            state,
            rules,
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
