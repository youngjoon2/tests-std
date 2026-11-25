//! Descriptor values written independently of the decoder. Each part and format is explicit.
use super::demo_v2::{TEXT_DESCRIPTOR_DEMO_FAN as TEXT, token};
use crate::{
    ParamSchema,
    descriptor::*,
    template::{Template, TemplatePart, ValueFormat},
};
use hbs_schema::fixtures::{decimal, name, type_name};
use hbs_schema::{Dimension, Name, Nanos, Spanned, Unit};
use hbs_text::ByteRange;

fn at<T>(value: T, written: &str, occurrence: usize) -> Spanned<T> {
    Spanned {
        value,
        range: token(TEXT, written, occurrence),
    }
}
fn text(value: &str, occurrence: usize) -> Spanned<String> {
    at(value.into(), &format!("\"{value}\""), occurrence)
}
fn key(value: &str, written: &str, occurrence: usize, offset: usize) -> Spanned<Name> {
    let start = token(TEXT, written, occurrence).start + offset;
    Spanned {
        value: name(value),
        range: ByteRange {
            start,
            end: start + value.len(),
        },
    }
}
fn member(section: &str, value: &str) -> Spanned<Name> {
    key(value, &format!("[{section}.{value}]"), 0, section.len() + 2)
}
fn literal(value: &str) -> (&str, TemplatePart) {
    (value, TemplatePart::Literal(value.into()))
}
fn capture<'a>(written: &'a str, value: &str, format: ValueFormat) -> (&'a str, TemplatePart) {
    (
        written,
        TemplatePart::Placeholder {
            name: name(value),
            format,
        },
    )
}
fn template(occurrence: usize, pieces: Vec<(&str, TemplatePart)>) -> Template {
    let mut value = String::new();
    let mut parts = Vec::new();
    for (written, part) in pieces {
        let start = value.len();
        value.push_str(written);
        parts.push(Spanned {
            value: part,
            range: ByteRange {
                start,
                end: value.len(),
            },
        });
    }
    Template {
        range: token(TEXT, &format!("\"{value}\""), occurrence),
        text: value,
        parts,
    }
}
fn line(value: &str, occurrence: usize) -> Template {
    template(occurrence, vec![literal(value)])
}
fn rpm() -> ValueFormat {
    ValueFormat::Decimal {
        precision: 0,
        unit: Unit {
            symbol: "rpm".into(),
            dimension: Dimension::Pack(type_name("demo.rotation")),
            factor: decimal(1, 0),
        },
        register: None,
    }
}
fn map(written: &str, value: &str, occurrence: usize, value_occurrence: usize) -> WordMap {
    WordMap {
        written: {
            let pair = format!("{written} = \"{value}\"");
            let start = token(TEXT, &pair, occurrence).start;
            Spanned {
                value: written.into(),
                range: ByteRange {
                    start,
                    end: start + written.len(),
                },
            }
        },
        value: text(value, value_occurrence),
    }
}
fn state(value: &str, atom: SettingAtom, spelling: &str) -> (Spanned<Name>, Spanned<SettingAtom>) {
    let pair = format!("{value} = {spelling}");
    let start = token(TEXT, &pair, 0).start + value.len() + 3;
    (
        key(value, &pair, 0, 0),
        Spanned {
            value: atom,
            range: ByteRange {
                start,
                end: start + spelling.len(),
            },
        },
    )
}
fn rule(request: Template) -> SimRule {
    SimRule {
        request,
        set: Vec::new(),
        captures: Vec::new(),
        reply: None,
        reply_cases: None,
        map: Vec::new(),
    }
}

pub fn descriptor_demo_fan() -> Descriptor {
    let framing_text = "{ kind = \"ascii\", terminator = \"\\n\", reply_timeout = \"200 ms\" }";
    let mut speed = rule(template(
        0,
        vec![
            literal("SPEED "),
            capture("{requested:dec(0,rpm)}", "requested", rpm()),
        ],
    ));
    speed.captures.push((
        key("target", "target = { capture", 0, 0),
        at(name("requested"), "\"requested\"", 0),
    ));
    let mut start = rule(line("START", 1));
    start.set.push((
        key("mode", "mode = \"running\"", 0, 0),
        at(SettingAtom::Text("running".into()), "\"running\"", 1),
    ));
    let mut stop = rule(line("STOP", 2));
    stop.set.push((
        key("mode", "mode = \"stopped\"", 1, 0),
        at(SettingAtom::Text("stopped".into()), "\"stopped\"", 2),
    ));
    let mut speed_read = rule(line("SPEED?", 1));
    speed_read.reply_cases = Some(SimReplies {
        state: at(name("mode"), "\"mode\"", 0),
        cases: vec![
            (
                key("stopped", "stopped = \"0\"", 0, 0).map_string(),
                line("0", 1),
            ),
            (
                key("running", "running = \"{target}\"", 0, 0).map_string(),
                template(0, vec![capture("{target}", "target", ValueFormat::Natural)]),
            ),
        ],
    });
    let mut state_read = rule(line("STATE?", 1));
    state_read.reply = Some(template(
        0,
        vec![capture("{mode:word}", "mode", ValueFormat::Word)],
    ));
    state_read.map = vec![
        map("stopped", "STOPPED", 0, 0),
        map("running", "RUNNING", 0, 0),
    ];
    let mut led = rule(template(
        0,
        vec![
            literal("LED "),
            capture("{requested}", "requested", ValueFormat::Natural),
        ],
    ));
    led.captures.push((
        key("lamp", "lamp = { capture", 0, 0),
        at(name("requested"), "\"requested\"", 1),
    ));
    let mut alarm_on = rule(line("ALARM ON", 1));
    alarm_on
        .set
        .push(state("subscribed", SettingAtom::Bool(true), "true"));
    alarm_on.reply = Some(line("ALARM 7 overspeed", 0));
    let mut alarm_off = rule(line("ALARM OFF", 1));
    let pair = "subscribed = false";
    let false_start = token(TEXT, pair, 1).start;
    alarm_off.set.push((
        key("subscribed", pair, 1, 0),
        Spanned {
            value: SettingAtom::Bool(false),
            range: ByteRange {
                start: false_start + 13,
                end: false_start + 18,
            },
        },
    ));
    Descriptor {
        range: ByteRange {
            start: 0,
            end: TEXT.len(),
        },
        framing: Framing {
            range: token(TEXT, framing_text, 0),
            kind: FramingKind::Ascii,
            terminator: Some(at("\n".into(), "\"\\n\"", 0)),
            reply_timeout: at(Nanos(200_000_000), "\"200 ms\"", 0),
            command_interval: None,
            opc: false,
            error_drain: None,
            checksum: None,
        },
        channels: None,
        transport: Some(TransportSettings {
            kind: at(name("serial"), "\"serial\"", 0),
            values: vec![
                state("baud", SettingAtom::Integer(9600), "9600"),
                state("data_bits", SettingAtom::Integer(8), "8"),
                state("parity", SettingAtom::Text("none".into()), "\"none\""),
                state("stop_bits", SettingAtom::Text("one".into()), "\"one\""),
                state("flow", SettingAtom::Text("none".into()), "\"none\""),
                state("dtr", SettingAtom::Bool(false), "false"),
                state("rts", SettingAtom::Bool(false), "false"),
            ],
        }),
        settings: Vec::new(),
        target: Vec::new(),
        unverified_template: false,
        normal_open: None,
        open_effects: vec![at(OpenEffect::ControlLines, "\"control_lines\"", 0)],
        identify: IdentifyDecl::Query(Exchange {
            query: line("ID?", 0),
            reply: template(
                0,
                vec![
                    literal("DEMO,"),
                    capture("{serial}", "serial", ValueFormat::Natural),
                ],
            ),
            map: Vec::new(),
        }),
        verbs: vec![
            VerbTemplate {
                name: member("verb", "set_speed"),
                send: template(
                    0,
                    vec![
                        literal("SPEED "),
                        capture("{speed:dec(0,rpm)}", "speed", rpm()),
                    ],
                ),
                reply: None,
                map: Vec::new(),
            },
            VerbTemplate {
                name: member("verb", "start"),
                send: line("START", 0),
                reply: None,
                map: Vec::new(),
            },
            VerbTemplate {
                name: member("verb", "stop"),
                send: line("STOP", 0),
                reply: None,
                map: Vec::new(),
            },
        ],
        readings: vec![
            ReadingTemplate {
                name: member("reading", "speed"),
                exchange: Exchange {
                    query: line("SPEED?", 0),
                    reply: template(0, vec![capture("{speed:dec(0,rpm)}", "speed", rpm())]),
                    map: Vec::new(),
                },
            },
            ReadingTemplate {
                name: member("reading", "state"),
                exchange: Exchange {
                    query: line("STATE?", 0),
                    reply: template(0, vec![capture("{state:word}", "state", ValueFormat::Word)]),
                    map: vec![
                        map("STOPPED", "stopped", 0, 0),
                        map("RUNNING", "running", 0, 0),
                    ],
                },
            },
        ],
        safe: Some(SafeTemplate {
            send: line("STOP", 1),
        }),
        kick: None,
        health: None,
        streams: vec![StreamTemplate {
            name: member("stream", "alarm"),
            commands: Some((line("ALARM ON", 0), line("ALARM OFF", 0))),
            reply: template(
                0,
                vec![
                    literal("ALARM "),
                    capture("{code}", "code", ValueFormat::Natural),
                    literal(" "),
                    capture("{text}", "text", ValueFormat::Natural),
                ],
            ),
            map: Vec::new(),
        }],
        vendor: vec![VendorVerb {
            vendor: key("demo", "[verb.demo.indicator]", 0, 6),
            action: VerbTemplate {
                name: member("verb.demo", "indicator"),
                send: template(
                    0,
                    vec![
                        literal("LED "),
                        capture("{level}", "level", ValueFormat::Natural),
                    ],
                ),
                reply: None,
                map: Vec::new(),
            },
            params: vec![ParamSchema {
                name: name("level"),
                type_word: text("int", 0),
                range: Some(text("0 .. 3", 0)),
                default: Some(text("1", 0)),
            }],
        }],
        sim: Some(SimTable {
            samples: Vec::new(),
            per_channel: false,
            state: vec![
                state("target", SettingAtom::Text("0".into()), "\"0\""),
                state("mode", SettingAtom::Text("stopped".into()), "\"stopped\""),
                state("lamp", SettingAtom::Integer(0), "0"),
                state("subscribed", SettingAtom::Bool(false), "false"),
            ],
            rules: vec![
                SimRule {
                    reply: Some(line("DEMO,EXAMPLE0001", 0)),
                    ..rule(line("ID?", 1))
                },
                speed,
                start,
                stop,
                speed_read,
                state_read,
                led,
                alarm_on,
                alarm_off,
            ],
        }),
    }
}

trait WrittenName {
    fn map_string(self) -> Spanned<String>;
}
impl WrittenName for Spanned<Name> {
    fn map_string(self) -> Spanned<String> {
        Spanned {
            value: self.value.as_str().into(),
            range: self.range,
        }
    }
}
