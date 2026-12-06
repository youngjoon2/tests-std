//! UXR-L1 (`ux.md` 13.1): the findings of the descriptor decoder, the RSP peer decoder and the
//! template parser are pairs. Broken descriptors, peers and templates written here by hand drive
//! the failure paths; every finding must give its old English in English and a Korean sentence
//! without English prose in Korean.

use hbs_bench::{
    descriptor::{decode_descriptor, rsp::decode_rsp_peer},
    template::{TemplateContext, parse_template},
};
use hbs_schema::{
    Diagnostic, Tree, TreeEntry, TreeKind, TreeTable, TreeValue, UnitTable, language::Language,
};
use hbs_text::ByteRange;

/// Two ASCII words that are one proper name in both languages.
const NAMES: &[&str] = &["Modbus TCP", "Modbus RTU"];

fn at() -> ByteRange {
    ByteRange { start: 0, end: 0 }
}

fn value(kind: TreeKind) -> TreeValue {
    TreeValue { range: at(), kind }
}

fn text(written: &str) -> TreeValue {
    value(TreeKind::Text(written.to_owned()))
}

fn int(number: i128) -> TreeValue {
    value(TreeKind::Integer(number))
}

fn flag(set: bool) -> TreeValue {
    value(TreeKind::Bool(set))
}

fn list(items: Vec<TreeValue>) -> TreeValue {
    value(TreeKind::Array(items))
}

fn table_of(entries: Vec<(String, TreeValue)>) -> TreeTable {
    TreeTable {
        range: at(),
        entries: entries
            .into_iter()
            .map(|(key, value)| TreeEntry {
                key,
                key_range: at(),
                value,
            })
            .collect(),
    }
}

fn named(entries: Vec<(&str, TreeValue)>) -> Vec<(String, TreeValue)> {
    entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}

fn table(entries: Vec<(&str, TreeValue)>) -> TreeValue {
    value(TreeKind::Table(table_of(named(entries))))
}

fn root(entries: Vec<(&str, TreeValue)>) -> Tree {
    Tree {
        root: table_of(named(entries)),
    }
}

/// The text without what may stay as written: backticked and quoted spans, and the part after
/// a raw marker.
fn without_spellings(korean: &str) -> String {
    let mut kept = String::new();
    let mut inside: Option<char> = None;
    for character in korean.chars() {
        match inside {
            Some(close) if character == close => inside = None,
            Some(_) => {}
            None if character == '`' || character == '"' => inside = Some(character),
            None => kept.push(character),
        }
    }
    match kept.split_once("원문:") {
        Some((head, _)) => head.to_owned(),
        None => kept,
    }
}

/// The first two ASCII words of two letters or more with one space between, outside spellings
/// and the proper names of [`NAMES`].
fn english_prose(korean: &str) -> Option<String> {
    let kept = without_spellings(korean);
    let pieces: Vec<&str> = kept.split(' ').collect();
    pieces.windows(2).find_map(|pair| {
        // ASCII letters are one byte each, so the counts are byte lengths.
        let tail = pair[0]
            .chars()
            .rev()
            .take_while(char::is_ascii_alphabetic)
            .count();
        let head = pair[1]
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .count();
        let words = format!("{} {}", &pair[0][pair[0].len() - tail..], &pair[1][..head]);
        (tail >= 2 && head >= 2 && !NAMES.contains(&words.as_str())).then_some(words)
    })
}

fn hangul(text: &str) -> bool {
    text.chars()
        .any(|character| ('가'..='힣').contains(&character))
}

/// Every finding is a pair: its English is `message`, its Korean is Korean without English
/// prose and is not the English.
fn check_pair(finding: &Diagnostic) {
    let english = finding.message_in(Language::English);
    let korean = finding.message_in(Language::Korean);
    assert_eq!(english, finding.message, "{finding:?}");
    assert!(!hangul(english), "Korean in the English: {english}");
    assert_ne!(korean, english, "one text for both languages: {english}");
    assert!(hangul(korean), "no Korean words: {korean} ({english})");
    assert_eq!(
        english_prose(korean),
        None,
        "English prose in the Korean: {korean} ({english})"
    );
}

/// Every finding is a pair, and each old English sentence is among the findings.
fn check_all(findings: &[Diagnostic], expected: &[&str], case: &str) {
    for finding in findings {
        check_pair(finding);
    }
    let english: Vec<&str> = findings
        .iter()
        .map(|finding| finding.message_in(Language::English))
        .collect();
    for sentence in expected {
        assert!(
            english.contains(sentence),
            "{case}: `{sentence}` is not among {english:?}"
        );
    }
}

#[test]
fn the_checker_finds_english_prose_and_keeps_spellings_and_names() {
    // Mutation: the checker passes a Korean text that is the English sentence, or refuses a
    // backticked spelling or a proper name of two words.
    assert_eq!(
        english_prose("expected table").as_deref(),
        Some("expected table")
    );
    assert_eq!(english_prose("키 없음: `missing key`"), None);
    assert_eq!(english_prose("Modbus TCP 장비는 모든 요청에 답한다"), None);
    assert_eq!(
        english_prose("장비 원문: device busy"),
        None,
        "the raw text after the marker stays as written"
    );
    assert_eq!(
        english_prose("이 줄은 unknown key: 이다").as_deref(),
        Some("unknown key")
    );
}

#[test]
fn descriptor_findings_are_pairs_that_keep_their_english() {
    // Mutation: a Korean template of the descriptor decoder reverted to its English sentence,
    // `diagnostic` back to `translation: None`, or an English sentence changed.
    let units = UnitTable::product();
    let mut many_verbs = Vec::new();
    for index in 0..257 {
        many_verbs.push((format!("v{index}"), table(vec![("send", text("x"))])));
    }
    let cases: Vec<(&str, Tree, Vec<&str>)> = vec![
        (
            "unknown words and wrong value kinds",
            root(vec![
                (
                    "framing",
                    table(vec![
                        ("kind", text("morse")),
                        ("terminator", text("")),
                        ("reply_timeout", text("0 ms")),
                        ("checksum", text("md5")),
                        ("opc", int(1)),
                    ]),
                ),
                (
                    "channels",
                    table(vec![("first", int(-1)), ("count", text("two"))]),
                ),
                (
                    "transport",
                    table(vec![("kind", text("usb")), ("baud", text("fast"))]),
                ),
                ("settings", text("x")),
                ("template_status", text("verified")),
                (
                    "open_effects",
                    list(vec![text("laser"), text("bytes"), text("bytes")]),
                ),
                ("identify", text("always")),
                (
                    "stream",
                    table(vec![(
                        "s",
                        table(vec![("passive", flag(true)), ("reply", int(5))]),
                    )]),
                ),
                ("extra", flag(true)),
            ]),
            vec![
                "unknown framing kind",
                "terminator needs 1..8 ASCII bytes",
                "duration must fit whole nonnegative nanoseconds; reply timeout must be positive",
                "unknown checksum",
                "expected bool",
                "integer does not fit u32",
                "expected integer",
                "transport must be tcp, serial or hid",
                "transport constant has the wrong value type",
                "expected table",
                "unknown template status",
                "unknown open effect",
                "repeated open effect",
                "identify text must be none",
                "expected text",
                "unknown key: extra",
            ],
        ),
        (
            "Modbus TCP",
            root(vec![
                (
                    "framing",
                    table(vec![
                        ("kind", text("modbus_tcp")),
                        ("reply_timeout", text("1 s")),
                        ("terminator", text("\n")),
                    ]),
                ),
                ("transport", table(vec![("kind", text("serial"))])),
                (
                    "target",
                    table(vec![("unit", table(vec![("type", text("int"))]))]),
                ),
                ("identify", text("none")),
                ("kick", table(vec![("send", text("01 02"))])),
                (
                    "verb",
                    table(vec![("close", table(vec![("send", text("01 05"))]))]),
                ),
                (
                    "stream",
                    table(vec![(
                        "s",
                        table(vec![("passive", flag(true)), ("reply", text("01"))]),
                    )]),
                ),
            ]),
            vec![
                "key is not allowed for this framing",
                "Modbus TCP framing runs over the tcp transport only",
                "Modbus TCP forbids target.unit; declare unit on the device in the bench file",
                "Modbus TCP answers every request; a write-only kick would leave its reply unread",
                "Modbus TCP answers every request; declare this verb's reply",
                "stream requires line framing",
            ],
        ),
        (
            "Modbus RTU and HID",
            root(vec![
                (
                    "framing",
                    table(vec![
                        ("kind", text("modbus_rtu")),
                        ("reply_timeout", text("1 s")),
                        ("checksum", text("sum8")),
                    ]),
                ),
                (
                    "target",
                    table(vec![("unit", table(vec![("type", text("int"))]))]),
                ),
                (
                    "transport",
                    table(vec![("kind", text("hid")), ("input_id", int(300))]),
                ),
                (
                    "settings",
                    table(vec![("output_id", table(vec![("type", text("text"))]))]),
                ),
                ("identify", text("none")),
                (
                    "verb",
                    table(vec![("on", table(vec![("send", text("{v:dec(1,V)}"))]))]),
                ),
            ]),
            vec![
                "Modbus RTU uses CRC16 Modbus",
                "RTU forbids target.unit; declare unit on the device in the bench file",
                "HID reports require fixed-width hex framing",
                "HID input_id is outside 0..255",
                "HID report settings require int",
                "HID is missing input_bytes",
                "HID is missing output_bytes",
                "hex framing needs two-digit byte literals and fixed-width hex or register placeholders",
            ],
        ),
        (
            "line framing, maps, health and sim",
            root(vec![
                (
                    "framing",
                    table(vec![
                        ("kind", text("ascii")),
                        ("reply_timeout", text("1 s")),
                        (
                            "error_drain",
                            table(vec![("query", text("ERR?")), ("reply", text("{code}"))]),
                        ),
                    ]),
                ),
                (
                    "transport",
                    table(vec![("kind", text("serial")), ("baud", int(9600))]),
                ),
                (
                    "settings",
                    table(vec![("baud", table(vec![("type", text("int"))]))]),
                ),
                ("identify", text("none")),
                ("open_effects", list(vec![text("bus_on")])),
                (
                    "open",
                    table(vec![("query", text("")), ("reply", text("ok"))]),
                ),
                ("kick", table(vec![("send", text("kick {channel}"))])),
                (
                    "verb",
                    table(vec![
                        (
                            "set",
                            table(vec![
                                ("send", text("SET {v:slcan_dlc}")),
                                ("reply", text("{a}")),
                                ("map", table(vec![("on", text("x")), ("off", text("x"))])),
                            ]),
                        ),
                        (
                            "get",
                            table(vec![
                                ("send", text("G")),
                                ("map", table(vec![("a", text("b"))])),
                            ]),
                        ),
                        (
                            "two",
                            table(vec![
                                ("send", text("T")),
                                ("reply", text("{a} {b}")),
                                ("map", table(vec![("k", text("w"))])),
                            ]),
                        ),
                    ]),
                ),
                (
                    "reading",
                    table(vec![(
                        "r",
                        table(vec![("query", text("R?")), ("reply", text("{x:reg(u8)}"))]),
                    )]),
                ),
                (
                    "health",
                    table(vec![
                        ("query", text("H?")),
                        ("reply", text("{a} {b}")),
                        ("map", table(vec![("good", text("fine"))])),
                    ]),
                ),
                (
                    "sim",
                    table(vec![
                        (
                            "state",
                            table(vec![("mode", text("off")), ("level", int(1))]),
                        ),
                        (
                            "REQ {n}",
                            table(vec![
                                (
                                    "set",
                                    table(vec![
                                        ("mode", int(5)),
                                        ("ghost", text("x")),
                                        ("nope", table(vec![("capture", text("n"))])),
                                        ("level", table(vec![("capture", text("m"))])),
                                        ("bad", table(vec![("capture", text("1x"))])),
                                        ("arr", list(vec![int(1)])),
                                    ]),
                                ),
                                ("reply", text("{zzz}")),
                            ]),
                        ),
                        ("ASK {mode}", table(vec![("reply", text("{mode}"))])),
                        ("NOTHING", table(vec![])),
                        (
                            "CASE",
                            table(vec![
                                ("reply", text("x")),
                                (
                                    "reply_cases",
                                    table(vec![
                                        ("state", text("level")),
                                        ("values", table(vec![])),
                                    ]),
                                ),
                            ]),
                        ),
                        (
                            "CASE2",
                            table(vec![(
                                "reply_cases",
                                table(vec![
                                    ("state", text("Not a name")),
                                    ("values", table(vec![("a", text("b"))])),
                                ]),
                            )]),
                        ),
                    ]),
                ),
            ]),
            vec![
                "line framing needs terminator",
                "error-drain reply must be fixed text",
                "setting duplicates a transport constant",
                "normal open requires a nonempty request",
                "SLCAN normal open requires open, bytes and bus_on together",
                "device-wide identify, health and kick cannot select a channel",
                "SLCAN value format needs SLCAN framing",
                "map keys and values must each be unique",
                "map requires a readable reply template",
                "map needs one word/enum capture",
                "register format needs hex, modbus_rtu or modbus_tcp framing",
                "health requires a nonempty map with at least one healthy response",
                "health reply requires one status word",
                "unknown health status word",
                "capture needs a name",
                "expected text, integer or bool",
                "capture sets undeclared sim state",
                "capture is absent from this request",
                "set changes the declared state value kind",
                "set names an undeclared sim state",
                "sim reply needs a declared state or request capture",
                "sim reply name has two sources",
                "sim rule needs set or reply",
                "reply_cases selects declared text state",
                "reply_cases needs branches",
                "reply_cases excludes reply and map",
                "reply_cases state needs a name",
            ],
        ),
        (
            "durations, channels and names",
            root(vec![
                (
                    "framing",
                    table(vec![
                        ("kind", text("slcan")),
                        ("reply_timeout", text("1 V")),
                        ("terminator", text("\n")),
                        ("command_interval", text("5 zz")),
                    ]),
                ),
                (
                    "channels",
                    table(vec![
                        ("first", int(i128::from(u32::MAX))),
                        ("count", int(2)),
                    ]),
                ),
                (
                    "transport",
                    table(vec![("kind", text("tcp")), ("baud", int(9600))]),
                ),
                ("open_effects", text("bytes")),
                (
                    "verb",
                    table(vec![("Bad Name", table(vec![("send", text("x"))]))]),
                ),
                ("sim", table(vec![("X", table(vec![("reply", text("a"))]))])),
            ]),
            vec![
                "expected duration dimension",
                "expected a declared duration quantity",
                "SLCAN requires a single CR terminator",
                "channel count must be within the device limit and first + count must fit u32",
                "setting does not belong to the declared transport",
                "open effects needs an array",
                "key is not one Name",
                "sim needs state",
                "missing key: identify",
            ],
        ),
        (
            "too many templates",
            Tree {
                root: table_of(vec![
                    (
                        "verb".to_owned(),
                        value(TreeKind::Table(table_of(many_verbs))),
                    ),
                    ("identify".to_owned(), text("none")),
                ]),
            },
            vec!["descriptor exceeds 256 templates"],
        ),
    ];
    for (case, tree, expected) in &cases {
        let decoded = decode_descriptor(tree, &units);
        assert!(decoded.value.is_none(), "{case}");
        check_all(&decoded.diagnostics, expected, case);
    }
}

#[test]
fn rsp_peer_findings_are_pairs_that_keep_their_english() {
    // Mutation: a Korean template of the RSP peer decoder reverted to its English sentence,
    // its reader's `add` back to one text, or an English sentence changed.
    let units = UnitTable::product();
    let block = |first: i128, bytes: &str, writable: TreeValue| {
        table(vec![
            ("first", int(first)),
            ("bytes", text(bytes)),
            ("writable", writable),
        ])
    };
    let register = |number: i128, bytes: i128| {
        table(vec![
            ("number", int(number)),
            ("bytes", int(bytes)),
            ("value", int(0)),
            ("writable", flag(true)),
            ("expedite", flag(false)),
        ])
    };
    let wide = vec!["00"; 4097].join(" ");
    let mut inputs = Vec::new();
    for index in 0..257 {
        inputs.push((format!("m.p{index}"), text("1")));
    }
    let cases: Vec<(&str, Tree, Vec<&str>)> = vec![
        (
            "framing, identify, given and memory",
            root(vec![
                (
                    "framing",
                    table(vec![("kind", text("gdb")), ("reply_timeout", text("1 s"))]),
                ),
                ("identify", text("always")),
                ("verb", table(vec![])),
                ("extra", int(1)),
                (
                    "given",
                    table(vec![
                        ("settings", table(vec![("speed", text("1"))])),
                        ("inputs", table(vec![("bad", text("x"))])),
                    ]),
                ),
                (
                    "virtual_target",
                    table(vec![
                        (
                            "memory",
                            list(vec![
                                block(0, "0102", flag(true)),
                                block(-5, "01", int(1)),
                                block(0, "01 02", flag(true)),
                                block(1, "01", flag(true)),
                            ]),
                        ),
                        ("registers", text("r")),
                        (
                            "breakpoint",
                            table(vec![("kind", text("laser")), ("size", int(9))]),
                        ),
                    ]),
                ),
            ]),
            vec![
                "an RSP virtual target has no reply_timeout",
                "an RSP virtual target has framing kind rsp",
                "an RSP virtual target takes identify none only",
                "an RSP virtual target has no verb",
                "unknown key: extra",
                "missing key: order",
                "settings.speed is not declared in the peer's settings",
                "a given input is \"<member>.<parameter>\"",
                "bytes are two hexadecimal digits a byte, one space between",
                "integer outside 0..=18446744073709551615",
                "expected bool",
                "the block overlaps an earlier block",
                "expected array",
                "breakpoint kind is software or hardware",
                "integer outside 1..=8",
            ],
        ),
        (
            "order, registers, reset and limits",
            root(vec![
                ("framing", table(vec![("kind", text("rsp"))])),
                ("identify", table(vec![("query", text("x"))])),
                (
                    "order",
                    table(vec![
                        ("declarations", list(vec![])),
                        (
                            "prime",
                            table(vec![
                                ("1st", list(vec![text("a")])),
                                ("p", list(vec![int(5)])),
                            ]),
                        ),
                    ]),
                ),
                (
                    "given",
                    table(vec![("inputs", value(TreeKind::Table(table_of(inputs))))]),
                ),
                (
                    "virtual_target",
                    table(vec![
                        (
                            "memory",
                            list(vec![
                                block(0, wide.as_str(), flag(true)),
                                block(i128::from(u64::MAX), "01 02", flag(true)),
                            ]),
                        ),
                        (
                            "registers",
                            list(vec![register(1, 3), register(2, 1), register(2, 1)]),
                        ),
                        ("reset", text("jtag")),
                    ]),
                ),
            ]),
            vec![
                "an RSP virtual target has no identification query",
                "expected 1 to 64 items",
                "expected one Name",
                "expected text",
                "more than 256 given inputs",
                "a memory block has at most 4096 bytes",
                "the block's last address does not fit u64",
                "a register has 1, 2, 4 or 8 bytes",
                "an earlier register has this number",
                "reset is openocd, pyocd or jlink",
            ],
        ),
    ];
    for (case, tree, expected) in &cases {
        let decoded = decode_rsp_peer(tree, &units);
        assert!(decoded.value.is_none(), "{case}");
        check_all(&decoded.diagnostics, expected, case);
    }
}

#[test]
fn template_findings_are_pairs_that_keep_their_english() {
    // Mutation: a Korean template of the template parser reverted to its English sentence, its
    // failure type back to one text, or an English sentence changed.
    let units = UnitTable::product();
    let long = "x".repeat(4097);
    let crowded = "{a} ".repeat(65);
    let cases: Vec<(&str, TemplateContext, &str)> = vec![
        (
            long.as_str(),
            TemplateContext::Send,
            "template exceeds 4096 UTF-8 bytes",
        ),
        (
            crowded.as_str(),
            TemplateContext::Send,
            "template exceeds 64 placeholders",
        ),
        (
            "abc {x",
            TemplateContext::Send,
            "placeholder has no closing brace",
        ),
        (
            "{Not Name}",
            TemplateContext::Send,
            "placeholder name is not one Name",
        ),
        ("a } b", TemplateContext::Send, "unpaired closing brace"),
        (
            "{a}{b}",
            TemplateContext::Reply,
            "variable captures need a nonempty literal separator",
        ),
        (
            "{v:dec(2)}",
            TemplateContext::Send,
            "dec needs precision and unit",
        ),
        (
            "{v:dec(10,V)}",
            TemplateContext::Send,
            "decimal precision must be 0..9",
        ),
        (
            "{v:dec(1,zz)}",
            TemplateContext::Send,
            "unknown decimal unit",
        ),
        (
            "{v:hex(3)}",
            TemplateContext::Send,
            "hex width must be even and 2..16",
        ),
        (
            "{v:fancy}",
            TemplateContext::Send,
            "unknown template format",
        ),
        (
            "{v:reg(u16,,msb_first)}",
            TemplateContext::Send,
            "register arguments are comma-separated and not empty",
        ),
        (
            "{v:reg(u12,msb_first)}",
            TemplateContext::Send,
            "unknown register type",
        ),
        (
            "{v:reg(u16,sideways)}",
            TemplateContext::Send,
            "unknown register argument",
        ),
        (
            "{v:reg(u32,msw_first,msb_first)}",
            TemplateContext::Send,
            "register arguments are the type, then byte order, word order and step, each once",
        ),
        (
            "{v:reg(u8,msb_first)}",
            TemplateContext::Send,
            "an 8-bit register has no byte order",
        ),
        (
            "{v:reg(u16,msb_first,msw_first)}",
            TemplateContext::Send,
            "a register of one word has no word order",
        ),
        (
            "{v:reg(u16)}",
            TemplateContext::Send,
            "a register of 16 bits or more needs a byte order",
        ),
        (
            "{v:reg(u32,msb_first)}",
            TemplateContext::Send,
            "a register of two or four words needs a word order",
        ),
        (
            "{v:reg(u16,msb_first,1 zz)}",
            TemplateContext::Send,
            "unknown register step unit",
        ),
        (
            "{v:reg(u16,msb_first,1.2.3 V)}",
            TemplateContext::Send,
            "register step needs a decimal number and a declared unit",
        ),
        (
            "{v:reg(u16,msb_first,0 V)}",
            TemplateContext::Send,
            "register step must be above zero",
        ),
        (
            "{v:hex(02)}",
            TemplateContext::Send,
            "format number needs decimal digits without a sign or leading zero",
        ),
        (
            "{v:hex(99999999999999999999999)}",
            TemplateContext::Send,
            "format number is out of range",
        ),
    ];
    for (written, context, english) in cases {
        let parsed = parse_template(written, at(), context, &units);
        assert!(parsed.value.is_none(), "{written}");
        let [finding] = &parsed.diagnostics[..] else {
            panic!("{written}: one finding, got {:?}", parsed.diagnostics)
        };
        assert_eq!(finding.message_in(Language::English), english, "{written}");
        check_pair(finding);
    }
}
