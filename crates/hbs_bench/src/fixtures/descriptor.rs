//! The unchanged design-14 bytes, read by hand. No descriptor or template parser is called.
use super::TEXT_DESCRIPTOR_RELAY8 as TEXT;
use crate::{
    descriptor::*,
    template::{Template, TemplatePart, ValueFormat},
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem as I, name};
use hbs_schema::{Name, Nanos, Spanned, Tree};
use hbs_text::ByteRange;

fn span<T>(value: T, start: usize, end: usize) -> Spanned<T> {
    Spanned {
        value,
        range: ByteRange { start, end },
    }
}

fn token(written: &str, occurrence: usize) -> ByteRange {
    match TEXT.match_indices(written).nth(occurrence) {
        Some((start, _)) => ByteRange {
            start,
            end: start + written.len(),
        },
        None => panic!("relay8 hand fixture token absent: {written} #{occurrence}"),
    }
}

fn word(value: &str, written: &str, occurrence: usize) -> Spanned<String> {
    Spanned {
        value: value.into(),
        range: token(written, occurrence),
    }
}

fn named(value: &str, start: usize, end: usize) -> Spanned<Name> {
    span(name(value), start, end)
}

fn template(prefix: &str, placeholder: &str, occurrence: usize) -> Template {
    let text = format!("{prefix}{{{placeholder}}}");
    let mut parts = Vec::new();
    if !prefix.is_empty() {
        parts.push(span(TemplatePart::Literal(prefix.into()), 0, prefix.len()));
    }
    parts.push(span(
        TemplatePart::Placeholder {
            name: name(placeholder),
            format: ValueFormat::Natural,
        },
        prefix.len(),
        text.len(),
    ));
    Template {
        range: token(&format!("\"{text}\""), occurrence),
        text,
        parts,
    }
}

/// Expected descriptor, with every absent optional declaration still absent.
pub fn descriptor_relay8() -> Descriptor {
    Descriptor {
        range: ByteRange { start: 0, end: 958 },
        framing: Framing {
            range: ByteRange {
                start: 67,
                end: 132,
            },
            kind: FramingKind::Ascii,
            terminator: Some(word("\r\n", "\"\\r\\n\"", 0)),
            reply_timeout: span(Nanos(200_000_000), 122, 130),
            command_interval: None,
            opc: false,
            error_drain: None,
            checksum: None,
        },
        channels: Some(Channels {
            first: span(1, 154, 155),
            count: span(8, 165, 166),
        }),
        transport: None,
        settings: Vec::new(),
        target: Vec::new(),
        unverified_template: false,
        normal_open: None,
        open_effects: vec![Spanned {
            value: OpenEffect::ControlLines,
            range: token("\"control_lines\"", 0),
        }],
        identify: IdentifyDecl::None {
            range: token("\"none\"", 0),
        },
        verbs: vec![
            VerbTemplate {
                name: named("close", 373, 378),
                send: template("relay on ", "channel", 0),
                reply: None,
                map: Vec::new(),
            },
            VerbTemplate {
                name: named("open", 414, 418),
                send: template("relay off ", "channel", 0),
                reply: None,
                map: Vec::new(),
            },
        ],
        readings: vec![ReadingTemplate {
            name: named("state", 458, 463),
            exchange: Exchange {
                query: template("relay read ", "channel", 0),
                reply: template("", "state", 0),
                map: vec![
                    WordMap {
                        written: span("on".into(), 524, 526),
                        value: word("closed", "\"closed\"", 0),
                    },
                    WordMap {
                        written: span("off".into(), 539, 542),
                        value: word("open", "\"open\"", 0),
                    },
                ],
            },
        }],
        safe: Some(SafeTemplate {
            send: template("relay off ", "channel", 1),
        }),
        kick: None,
        health: None,
        streams: Vec::new(),
        vendor: Vec::new(),
        sim: Some(SimTable {
            samples: Vec::new(),
            per_channel: true,
            state: vec![(
                named("relay", 745, 750),
                span(SettingAtom::Text("open".into()), 753, 759),
            )],
            rules: vec![
                SimRule {
                    request: template("relay on ", "channel", 1),
                    captures: Vec::new(),
                    reply_cases: None,
                    set: vec![(
                        named("relay", 797, 802),
                        span(SettingAtom::Text("closed".into()), 805, 813),
                    )],
                    reply: None,
                    map: Vec::new(),
                },
                SimRule {
                    request: template("relay off ", "channel", 2),
                    captures: Vec::new(),
                    reply_cases: None,
                    set: vec![(
                        named("relay", 853, 858),
                        span(SettingAtom::Text("open".into()), 861, 867),
                    )],
                    reply: None,
                    map: Vec::new(),
                },
                SimRule {
                    request: template("relay read ", "channel", 1),
                    captures: Vec::new(),
                    reply_cases: None,
                    set: Vec::new(),
                    reply: Some(template("", "relay", 0)),
                    map: vec![
                        WordMap {
                            written: span("closed".into(), 926, 932),
                            value: word("on", "\"on\"", 0),
                        },
                        WordMap {
                            written: span("open".into(), 941, 945),
                            value: word("off", "\"off\"", 0),
                        },
                    ],
                },
            ],
        }),
    }
}

/// All keys and values, declared explicitly. TreeBuilder refuses undeclared trailing text.
pub fn tree_descriptor_relay8() -> Tree {
    TreeBuilder::new("relay8.driver.toml", TEXT)
        .pair(
            "framing",
            I::inline(vec![
                ("kind", I::text("ascii")),
                ("terminator", I::text_as("\"\\r\\n\"", "\r\n")),
                ("reply_timeout", I::text("200 ms")),
            ]),
        )
        .pair(
            "channels",
            I::inline(vec![("first", I::integer(1)), ("count", I::integer(8))]),
        )
        .pair("open_effects", I::array(vec![I::text("control_lines")]))
        .pair("identify", I::text("none"))
        .header(&["verb", "close"])
        .pair("send", I::text("relay on {channel}"))
        .header(&["verb", "open"])
        .pair("send", I::text("relay off {channel}"))
        .header(&["reading", "state"])
        .pair("query", I::text("relay read {channel}"))
        .pair("reply", I::text("{state}"))
        .pair(
            "map",
            I::inline(vec![("on", I::text("closed")), ("off", I::text("open"))]),
        )
        .header(&["safe"])
        .pair("send", I::text("relay off {channel}"))
        .header(&["sim"])
        .pair("per_channel", I::boolean(true))
        .pair("state", I::inline(vec![("relay", I::text("open"))]))
        .pair(
            "\"relay on {channel}\"",
            I::inline(vec![("set", I::inline(vec![("relay", I::text("closed"))]))]),
        )
        .pair(
            "\"relay off {channel}\"",
            I::inline(vec![("set", I::inline(vec![("relay", I::text("open"))]))]),
        )
        .pair(
            "\"relay read {channel}\"",
            I::inline(vec![
                ("reply", I::text("{relay}")),
                (
                    "map",
                    I::inline(vec![("closed", I::text("on")), ("open", I::text("off"))]),
                ),
            ]),
        )
        .finish()
}
