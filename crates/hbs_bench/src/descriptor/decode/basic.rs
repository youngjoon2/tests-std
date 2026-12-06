use super::*;
use hbs_schema::human_text;
use hbs_schema::{Dimension, Quantity, QuantityParseError};

impl Reader<'_> {
    pub(super) fn framing(&mut self, value: &TreeValue) -> Option<Framing> {
        let table = self.table(value)?;
        self.keys(
            table,
            &[
                "kind",
                "terminator",
                "reply_timeout",
                "command_interval",
                "opc",
                "error_drain",
                "checksum",
            ],
            &["kind", "reply_timeout"],
        );
        let kind = table.get("kind").and_then(|entry| {
            let text = self.text(&entry.value)?;
            let kind = match text {
                "ascii" => FramingKind::Ascii,
                "slcan" => FramingKind::Slcan,
                "scpi" => FramingKind::Scpi,
                "hex" => FramingKind::HexFrame,
                "modbus_rtu" => FramingKind::ModbusRtu,
                "modbus_tcp" => FramingKind::ModbusTcp,
                _ => {
                    self.add(
                        DescriptorKind::WordUnknown,
                        entry.value.range,
                        human_text!("unknown framing kind", "모르는 프레이밍 종류"),
                    );
                    return None;
                }
            };
            Some(kind)
        });
        let terminator = table.get("terminator").and_then(|entry| {
            let text = self.text(&entry.value)?;
            if text.is_empty() || text.len() > 8 || !text.is_ascii() {
                self.add(
                    DescriptorKind::ValueOutOfRange,
                    entry.value.range,
                    human_text!(
                        "terminator needs 1..8 ASCII bytes",
                        "`terminator` 값에는 ASCII 1..8바이트가 필요함"
                    ),
                );
                return None;
            }
            Some(Spanned {
                value: text.into(),
                range: entry.value.range,
            })
        });
        let reply_timeout = table
            .get("reply_timeout")
            .and_then(|entry| self.duration(&entry.value, true));
        let command_interval = table
            .get("command_interval")
            .and_then(|entry| self.duration(&entry.value, false));
        let opc = table.get("opc").and_then(|entry| self.bool(&entry.value)) == Some(true);
        let error_drain = table
            .get("error_drain")
            .and_then(|entry| self.exchange(&entry.value, false));
        if let Some(exchange) = &error_drain
            && exchange.reply.parts.iter().any(|part| {
                matches!(
                    part.value,
                    crate::template::TemplatePart::Placeholder { .. }
                )
            })
        {
            self.add(
                DescriptorKind::TemplateType,
                exchange.reply.range,
                human_text!(
                    "error-drain reply must be fixed text",
                    "`error_drain`의 답은 고정 글이어야 함"
                ),
            );
        }
        let checksum = table
            .get("checksum")
            .and_then(|entry| match self.text(&entry.value)? {
                "sum8" => Some(Checksum::Sum8),
                "xor8" => Some(Checksum::Xor8),
                "crc16_modbus" => Some(Checksum::Crc16Modbus),
                _ => {
                    self.add(
                        DescriptorKind::WordUnknown,
                        entry.value.range,
                        human_text!("unknown checksum", "모르는 체크섬"),
                    );
                    None
                }
            });
        if let Some(kind) = kind {
            let forbidden: &[&str] = match kind {
                FramingKind::Ascii => &["opc", "checksum"],
                FramingKind::Slcan => &["opc", "checksum", "error_drain"],
                FramingKind::Scpi => &["checksum"],
                FramingKind::HexFrame | FramingKind::ModbusRtu => {
                    &["terminator", "opc", "error_drain"]
                }
                // TCP carries the frame's integrity; the MBAP header has no checksum.
                FramingKind::ModbusTcp => &["terminator", "opc", "error_drain", "checksum"],
            };
            for key in forbidden {
                if let Some(entry) = table.get(key) {
                    self.add(
                        DescriptorKind::KeyConflict,
                        entry.key_range,
                        human_text!(
                            "key is not allowed for this framing",
                            "이 프레이밍에서 쓸 수 없는 키"
                        ),
                    );
                }
            }
            if matches!(
                kind,
                FramingKind::Ascii | FramingKind::Scpi | FramingKind::Slcan
            ) && table.get("terminator").is_none()
            {
                self.add(
                    DescriptorKind::KeyMissing,
                    table.range,
                    human_text!(
                        "line framing needs terminator",
                        "줄 프레이밍에는 `terminator` 키가 필요함"
                    ),
                );
            }
            if kind == FramingKind::Slcan
                && let Some(end) = &terminator
                && end.value != "\r"
            {
                self.add(
                    DescriptorKind::KeyConflict,
                    end.range,
                    human_text!(
                        "SLCAN requires a single CR terminator",
                        "SLCAN의 `terminator` 값은 CR 하나여야 함"
                    ),
                );
            }
            if kind == FramingKind::ModbusRtu
                && checksum.is_some_and(|value| value != Checksum::Crc16Modbus)
                && let Some(entry) = table.get("checksum")
            {
                self.add(
                    DescriptorKind::KeyConflict,
                    entry.key_range,
                    human_text!(
                        "Modbus RTU uses CRC16 Modbus",
                        "Modbus RTU에서 쓰는 체크섬: `crc16_modbus`"
                    ),
                );
            }
        }
        Some(Framing {
            range: table.range,
            kind: kind?,
            terminator,
            reply_timeout: reply_timeout?,
            command_interval,
            opc,
            error_drain,
            checksum,
        })
    }

    fn duration(&mut self, value: &TreeValue, positive: bool) -> Option<Spanned<Nanos>> {
        let text = self.text(value)?;
        let quantity = match Quantity::parse(text, self.units) {
            Ok(quantity) => quantity,
            Err(error) => {
                let kind = if matches!(error, QuantityParseError::UnitUnknown { .. }) {
                    DescriptorKind::WordUnknown
                } else {
                    DescriptorKind::ValueType
                };
                self.add(
                    kind,
                    value.range,
                    human_text!(
                        "expected a declared duration quantity",
                        "선언된 단위로 적은 시간의 양 필요"
                    ),
                );
                return None;
            }
        };
        if quantity.unit.dimension != Dimension::Duration {
            self.add(
                DescriptorKind::ValueType,
                value.range,
                human_text!("expected duration dimension", "시간 차원의 양 필요"),
            );
            return None;
        }
        match quantity.to_nanos() {
            Ok(nanos) if !positive || nanos.0 > 0 => Some(Spanned {
                value: nanos,
                range: value.range,
            }),
            _ => {
                self.add(
                    DescriptorKind::ValueOutOfRange,
                    value.range,
                    human_text!(
                        "duration must fit whole nonnegative nanoseconds; reply timeout must be positive",
                        "시간은 0 이상의 정수 나노초로 나타낼 수 있어야 한다. `reply_timeout` 값은 0보다 커야 한다"
                    ),
                );
                None
            }
        }
    }

    pub(super) fn channels(&mut self, value: &TreeValue) -> Option<Channels> {
        let table = self.table(value)?;
        self.keys(table, &["first", "count"], &["first", "count"]);
        let first = table.get("first").and_then(|entry| {
            self.number(&entry.value).map(|value| Spanned {
                value,
                range: entry.value.range,
            })
        });
        let count = table.get("count").and_then(|entry| {
            self.number(&entry.value).map(|value| Spanned {
                value,
                range: entry.value.range,
            })
        });
        let channels = Channels {
            first: first?,
            count: count?,
        };
        if channels.numbers().is_none() {
            self.add(
                DescriptorKind::ValueOutOfRange,
                channels.count.range,
                human_text!(
                    "channel count must be within the device limit and first + count must fit u32",
                    "채널 수는 장비당 한도 안이어야 하고 `first + count` 값은 `u32` 범위 안이어야 한다"
                ),
            );
        }
        Some(channels)
    }

    pub(super) fn transport(&mut self, value: &TreeValue) -> Option<TransportSettings> {
        let table = self.table(value)?;
        self.keys(
            table,
            &[
                "kind",
                "baud",
                "data_bits",
                "parity",
                "stop_bits",
                "flow",
                "dtr",
                "rts",
                "input_id",
                "output_id",
                "input_bytes",
                "output_bytes",
            ],
            &["kind"],
        );
        let kind = table.get("kind").and_then(|entry| {
            let text = self.text(&entry.value)?;
            if !matches!(text, "tcp" | "serial" | "hid") {
                self.add(
                    DescriptorKind::WordUnknown,
                    entry.value.range,
                    human_text!(
                        "transport must be tcp, serial or hid",
                        "전송은 `tcp`, `serial`, `hid` 가운데 하나여야 함"
                    ),
                );
                return None;
            }
            Name::new(text).map(|value| Spanned {
                value,
                range: entry.value.range,
            })
        });
        let mut values = Vec::new();
        for entry in &table.entries {
            if entry.key == "kind" {
                continue;
            }
            let correct = match entry.key.as_str() {
                "baud" | "data_bits" | "input_id" | "output_id" | "input_bytes"
                | "output_bytes" => matches!(entry.value.kind, TreeKind::Integer(_)),
                "parity" | "stop_bits" | "flow" => matches!(entry.value.kind, TreeKind::Text(_)),
                "dtr" | "rts" => matches!(entry.value.kind, TreeKind::Bool(_)),
                _ => continue,
            };
            if kind.as_ref().is_some_and(|kind| {
                let hid_key = matches!(
                    entry.key.as_str(),
                    "input_id" | "output_id" | "input_bytes" | "output_bytes"
                );
                kind.value.as_str() == "tcp" || (kind.value.as_str() == "hid") != hid_key
            }) {
                self.add(
                    DescriptorKind::KeyConflict,
                    entry.key_range,
                    human_text!(
                        "setting does not belong to the declared transport",
                        "선언한 전송에 속하지 않는 설정"
                    ),
                );
            }
            if !correct {
                self.add(
                    DescriptorKind::ValueType,
                    entry.value.range,
                    human_text!(
                        "transport constant has the wrong value type",
                        "전송 상수의 값 종류가 맞지 않음"
                    ),
                );
                continue;
            }
            let name = self.name(entry);
            let value = self.atom(&entry.value);
            if let (Some(name), Some(value)) = (name, value) {
                values.push((name, value));
            }
        }
        Some(TransportSettings {
            kind: kind?,
            values,
        })
    }

    pub(super) fn schemas(&mut self, entry: Option<&TreeEntry>) -> Vec<ParamSchema> {
        let Some(table) = entry.and_then(|entry| self.table(&entry.value)) else {
            return Vec::new();
        };
        let mut result = Vec::new();
        for entry in &table.entries {
            let name = self.name(entry);
            let Some(schema) = self.table(&entry.value) else {
                continue;
            };
            self.keys(schema, &["type", "range", "default"], &["type"]);
            let type_word = schema
                .get("type")
                .and_then(|entry| self.spanned_text(&entry.value));
            let range = schema
                .get("range")
                .and_then(|entry| self.spanned_text(&entry.value));
            let default = schema
                .get("default")
                .and_then(|entry| self.spanned_text(&entry.value));
            if let (Some(name), Some(type_word)) = (name, type_word) {
                result.push(ParamSchema {
                    name: name.value,
                    type_word,
                    range,
                    default,
                });
            }
        }
        result
    }

    fn spanned_text(&mut self, value: &TreeValue) -> Option<Spanned<String>> {
        self.text(value).map(|text| Spanned {
            value: text.into(),
            range: value.range,
        })
    }

    pub(super) fn open_effects(&mut self, entry: Option<&TreeEntry>) -> Vec<Spanned<OpenEffect>> {
        let Some(entry) = entry else {
            return Vec::new();
        };
        let TreeKind::Array(values) = &entry.value.kind else {
            self.add(
                DescriptorKind::ValueType,
                entry.value.range,
                human_text!(
                    "open effects needs an array",
                    "`open_effects` 키에는 배열이 필요함"
                ),
            );
            return Vec::new();
        };
        let mut result: Vec<Spanned<OpenEffect>> = Vec::new();
        for value in values {
            let Some(text) = self.text(value) else {
                continue;
            };
            let effect = match text {
                "control_lines" => OpenEffect::ControlLines,
                "bytes" => OpenEffect::Bytes,
                "bus_on" => OpenEffect::BusOn,
                "reset" => OpenEffect::Reset,
                _ => {
                    self.add(
                        DescriptorKind::WordUnknown,
                        value.range,
                        human_text!("unknown open effect", "모르는 열기 효과"),
                    );
                    continue;
                }
            };
            if result.iter().any(|held| held.value == effect) {
                self.add(
                    DescriptorKind::KeyConflict,
                    value.range,
                    human_text!("repeated open effect", "두 번 적은 열기 효과"),
                );
            }
            result.push(Spanned {
                value: effect,
                range: value.range,
            });
        }
        result
    }
}
