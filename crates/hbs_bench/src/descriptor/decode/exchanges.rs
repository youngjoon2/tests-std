use super::*;
use crate::template::{TemplatePart, ValueFormat};
use hbs_schema::human_text;

impl Reader<'_> {
    pub(super) fn identify(&mut self, value: &TreeValue) -> Option<IdentifyDecl> {
        if let TreeKind::Text(text) = &value.kind {
            if text == "none" {
                return Some(IdentifyDecl::None { range: value.range });
            }
            self.add(
                DescriptorKind::WordUnknown,
                value.range,
                human_text!(
                    "identify text must be none",
                    "`identify` 글은 `none`만 받음"
                ),
            );
            return None;
        }
        self.exchange(value, true).map(IdentifyDecl::Query)
    }

    pub(super) fn exchange(&mut self, value: &TreeValue, allow_map: bool) -> Option<Exchange> {
        let table = self.table(value)?;
        let allowed: &[&str] = if allow_map {
            &["query", "reply", "map"]
        } else {
            &["query", "reply"]
        };
        self.keys(table, allowed, &["query", "reply"]);
        let query = table
            .get("query")
            .and_then(|entry| self.template(&entry.value, TemplateContext::Send));
        let reply = table
            .get("reply")
            .and_then(|entry| self.template(&entry.value, TemplateContext::Reply));
        let map = if allow_map {
            self.map(
                table.get("map"),
                reply.as_ref(),
                table.get("reply").is_some(),
            )
        } else {
            Vec::new()
        };
        Some(Exchange {
            query: query?,
            reply: reply?,
            map,
        })
    }

    pub(super) fn send_only(&mut self, value: &TreeValue) -> Option<Template> {
        let table = self.table(value)?;
        self.keys(table, &["send"], &["send"]);
        table
            .get("send")
            .and_then(|entry| self.template(&entry.value, TemplateContext::Send))
    }

    pub(super) fn verbs(
        &mut self,
        entry: Option<&TreeEntry>,
    ) -> (Vec<VerbTemplate>, Vec<VendorVerb>) {
        let Some(table) = entry.and_then(|entry| self.table(&entry.value)) else {
            return (Vec::new(), Vec::new());
        };
        let mut verbs = Vec::new();
        let mut vendor = Vec::new();
        for entry in &table.entries {
            let name = self.name(entry);
            let Some(table) = self.table(&entry.value) else {
                continue;
            };
            if vendor_table(table) {
                for action in &table.entries {
                    let action_name = self.name(action);
                    let Some(body) = self.table(&action.value) else {
                        continue;
                    };
                    let action = self.verb(action_name, body, true);
                    let params = self.schemas(body.get("params"));
                    if let (Some(vendor_name), Some(action)) = (&name, action) {
                        vendor.push(VendorVerb {
                            vendor: vendor_name.clone(),
                            action,
                            params,
                        });
                    }
                }
            } else if let Some(verb) = self.verb(name, table, false) {
                verbs.push(verb);
            }
        }
        (verbs, vendor)
    }

    fn verb(
        &mut self,
        name: Option<Spanned<Name>>,
        table: &TreeTable,
        vendor: bool,
    ) -> Option<VerbTemplate> {
        let allowed: &[&str] = if vendor {
            &["send", "reply", "map", "params"]
        } else {
            &["send", "reply", "map"]
        };
        self.keys(table, allowed, &["send"]);
        if self.framing_kind == Some(FramingKind::ModbusTcp) && table.get("reply").is_none() {
            // Every Modbus TCP request is answered; an undeclared reply would stay unread
            // and the next exchange would meet it as late bytes.
            self.add(
                DescriptorKind::KeyMissing,
                table.range,
                human_text!(
                    "Modbus TCP answers every request; declare this verb's reply",
                    "Modbus TCP 장비는 모든 요청에 답한다. 이 동작의 `reply` 키를 선언한다"
                ),
            );
        }
        let send = table
            .get("send")
            .and_then(|entry| self.template(&entry.value, TemplateContext::Send));
        let reply = table
            .get("reply")
            .and_then(|entry| self.template(&entry.value, TemplateContext::Reply));
        let map = self.map(
            table.get("map"),
            reply.as_ref(),
            table.get("reply").is_some(),
        );
        Some(VerbTemplate {
            name: name?,
            send: send?,
            reply,
            map,
        })
    }

    pub(super) fn readings(&mut self, entry: Option<&TreeEntry>) -> Vec<ReadingTemplate> {
        let Some(table) = entry.and_then(|entry| self.table(&entry.value)) else {
            return Vec::new();
        };
        let mut readings = Vec::new();
        for entry in &table.entries {
            let name = self.name(entry);
            let exchange = self.exchange(&entry.value, true);
            if let (Some(name), Some(exchange)) = (name, exchange) {
                readings.push(ReadingTemplate { name, exchange });
            }
        }
        readings
    }

    pub(super) fn streams(&mut self, entry: Option<&TreeEntry>) -> Vec<StreamTemplate> {
        let Some(table) = entry.and_then(|entry| self.table(&entry.value)) else {
            return Vec::new();
        };
        let mut streams = Vec::new();
        for entry in &table.entries {
            let name = self.name(entry);
            let Some(table) = self.table(&entry.value) else {
                continue;
            };
            let passive = table
                .get("passive")
                .and_then(|entry| self.bool(&entry.value))
                == Some(true);
            let commands = if passive {
                self.keys(table, &["passive", "reply", "map"], &["reply"]);
                None
            } else {
                self.keys(
                    table,
                    &["passive", "start", "stop", "reply", "map"],
                    &["start", "stop", "reply"],
                );
                let start = table
                    .get("start")
                    .and_then(|entry| self.template(&entry.value, TemplateContext::Send));
                let stop = table
                    .get("stop")
                    .and_then(|entry| self.template(&entry.value, TemplateContext::Send));
                start.zip(stop)
            };
            let reply = table
                .get("reply")
                .and_then(|entry| self.template(&entry.value, TemplateContext::Reply));
            let map = self.map(
                table.get("map"),
                reply.as_ref(),
                table.get("reply").is_some(),
            );
            if let (Some(name), Some(reply)) = (name, reply)
                && (passive || commands.is_some())
            {
                streams.push(StreamTemplate {
                    name,
                    commands,
                    reply,
                    map,
                });
            }
        }
        streams
    }

    pub(super) fn health_exchange(&mut self, value: &TreeValue) -> Option<Exchange> {
        let table = self.table(value)?;
        self.keys(table, &["query", "reply", "map"], &["query", "reply"]);
        let query = table
            .get("query")
            .and_then(|entry| self.template(&entry.value, TemplateContext::Send));
        let reply = table
            .get("reply")
            .and_then(|entry| self.template(&entry.value, TemplateContext::Reply));
        let map = self.map_with(
            table.get("map"),
            reply.as_ref(),
            table.get("reply").is_some(),
            false,
        );
        Some(Exchange {
            query: query?,
            reply: reply?,
            map,
        })
    }

    pub(super) fn map(
        &mut self,
        entry: Option<&TreeEntry>,
        reply: Option<&Template>,
        reply_declared: bool,
    ) -> Vec<WordMap> {
        self.map_with(entry, reply, reply_declared, true)
    }
    fn map_with(
        &mut self,
        entry: Option<&TreeEntry>,
        reply: Option<&Template>,
        reply_declared: bool,
        unique_values: bool,
    ) -> Vec<WordMap> {
        let Some(entry) = entry else {
            return Vec::new();
        };
        let Some(table) = self.table(&entry.value) else {
            return Vec::new();
        };
        if let Some(reply) = reply {
            let mut names = Vec::new();
            let mut word_formats = true;
            for part in &reply.parts {
                if let TemplatePart::Placeholder { name, format } = &part.value {
                    if !names.contains(name) {
                        names.push(name.clone());
                    }
                    word_formats &= matches!(
                        format,
                        ValueFormat::Natural | ValueFormat::Word | ValueFormat::Hex { .. }
                    );
                }
            }
            if names.len() != 1 || !word_formats {
                self.add(
                    DescriptorKind::TemplateType,
                    reply.range,
                    human_text!(
                        "map needs one word/enum capture",
                        "`map` 키에는 낱말이나 열거 값의 캡처 하나가 필요함"
                    ),
                );
            }
        } else if !reply_declared {
            // A malformed reply already has its own diagnosis. Missing reply is a key conflict.
            self.add(
                DescriptorKind::KeyConflict,
                entry.key_range,
                human_text!(
                    "map requires a readable reply template",
                    "`map` 키에는 읽을 수 있는 답 템플릿이 필요함"
                ),
            );
        }
        let mut result: Vec<WordMap> = Vec::new();
        for entry in &table.entries {
            let Some(value) = self.text(&entry.value) else {
                continue;
            };
            if result.iter().any(|map| {
                map.written.value == entry.key || (unique_values && map.value.value == value)
            }) {
                self.add(
                    DescriptorKind::KeyConflict,
                    entry.key_range,
                    human_text!(
                        "map keys and values must each be unique",
                        "`map`의 키와 값은 각각 한 번만 쓸 수 있음"
                    ),
                );
            }
            result.push(WordMap {
                written: Spanned {
                    value: entry.key.clone(),
                    range: entry.key_range,
                },
                value: Spanned {
                    value: value.into(),
                    range: entry.value.range,
                },
            });
        }
        result
    }
}
