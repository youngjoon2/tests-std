//! The scenario texts of contract 29 and the test files of the demo project of contract 30,
//! embedded, with their digests and the hand-built documents and scripts (S2-C plan 1.2 and
//! 1.3, row g).
//!
//! - `fixtures/s2/example/tests/`: `suite.hbt` (the forms S1 to S3 do not hold),
//!   `stream_faults.hbt` (the input of the replay peer), `pair_a.hbt` and `pair_b.hbt` (the two
//!   files of one run). Their digests are `fixtures/s2/digests/scenarios.txt`.
//! - `fixtures/s2/demo/`: `tests/fan.hbt` (scenario `demo_fan`), `tests/fan_limit.hbt`
//!   (scenario `demo_fan_limit`) and the pack's command file `commands/fan.hbt` (the group
//!   `spin_up`). Their digests are lines of `fixtures/s2/digests/demo.txt`, whose text is
//!   `hbs_catalog::fixtures::TEXT_DIGESTS_DEMO`.
//!
//! The scripts are what `parse` must give once it reads the whole grammar (package S2-N4a).
//! The stage-1 parser does not give them: these files hold forms of contract 22. Line numbers
//! are the 1-based physical lines of the files; the builder checks every declared token
//! against the text. Row j1 of the package S2-C3 may amend the four scenario texts and then
//! re-issues these scripts and digests in the same commit (S2-C plan 7.1).

use hbs_schema::{Digest, TypeName};
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

use crate::fixtures::builder::{
    ScriptBuilder, bytes, compare, contains, dut, in_range, integer, number, occurs, quantity,
    reading, reference, text, word,
};
use crate::fixtures::stage2::{digest, plain, set_from_rail};
use crate::{CompareOp, Node, OnFail, ParamType, Radix, Script, WatchMode};

/// `fixtures/s2/example/tests/suite.hbt`: file setup and teardown and three tests.
pub const TEXT_SUITE: &str = include_str!("../../../../fixtures/s2/example/tests/suite.hbt");
/// `fixtures/s2/example/tests/stream_faults.hbt`: the test the replay peer answers.
pub const TEXT_STREAM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/example/tests/stream_faults.hbt");
/// `fixtures/s2/example/tests/pair_a.hbt`: the first file of the run `pair`.
pub const TEXT_PAIR_A: &str = include_str!("../../../../fixtures/s2/example/tests/pair_a.hbt");
/// `fixtures/s2/example/tests/pair_b.hbt`: the second file of the run `pair`.
pub const TEXT_PAIR_B: &str = include_str!("../../../../fixtures/s2/example/tests/pair_b.hbt");
/// `fixtures/s2/digests/scenarios.txt`: the digests of the four scenario texts.
pub const TEXT_DIGESTS_SCENARIOS: &str =
    include_str!("../../../../fixtures/s2/digests/scenarios.txt");

/// `fixtures/s2/demo/tests/fan.hbt`: the scenario `demo_fan`.
pub const TEXT_DEMO_FAN: &str = include_str!("../../../../fixtures/s2/demo/tests/fan.hbt");
/// `fixtures/s2/demo/tests/fan_limit.hbt`: the scenario `demo_fan_limit`.
pub const TEXT_DEMO_FAN_LIMIT: &str =
    include_str!("../../../../fixtures/s2/demo/tests/fan_limit.hbt");
/// `fixtures/s2/demo/.hbstudio/packs/demo/commands/fan.hbt`: the group `spin_up` of the pack
/// `demo` (the command `demo.spin_up@1`).
pub const TEXT_DEMO_SPIN_UP: &str =
    include_str!("../../../../fixtures/s2/demo/.hbstudio/packs/demo/commands/fan.hbt");

// Documents: LF text without byte order mark.

pub fn document_suite() -> TextDocument {
    document_lf(TEXT_SUITE)
}

pub fn document_stream_faults() -> TextDocument {
    document_lf(TEXT_STREAM_FAULTS)
}

pub fn document_pair_a() -> TextDocument {
    document_lf(TEXT_PAIR_A)
}

pub fn document_pair_b() -> TextDocument {
    document_lf(TEXT_PAIR_B)
}

pub fn document_demo_fan() -> TextDocument {
    document_lf(TEXT_DEMO_FAN)
}

pub fn document_demo_fan_limit() -> TextDocument {
    document_lf(TEXT_DEMO_FAN_LIMIT)
}

pub fn document_demo_spin_up() -> TextDocument {
    document_lf(TEXT_DEMO_SPIN_UP)
}

// Digests, as `scenarios.txt` and `demo.txt` list them.

pub fn digest_suite() -> Digest {
    digest(
        "digest_suite",
        "sha256:c5df6e40b9c880d5b10bc9723c612221bae45086bdbd5caf806008a3f2b1f5c2",
    )
}

pub fn digest_stream_faults() -> Digest {
    digest(
        "digest_stream_faults",
        "sha256:3a52b1fd6b566c4946ebaf78ae39bb71510b0449432113582e46b0bc2572bf44",
    )
}

pub fn digest_pair_a() -> Digest {
    digest(
        "digest_pair_a",
        "sha256:9367dc8abe6ea0f6f021ce346a5cb85bf368bbb4811553ffe17a64ba92d6c334",
    )
}

pub fn digest_pair_b() -> Digest {
    digest(
        "digest_pair_b",
        "sha256:c44ac829d242aaa060c48a655cfb0272a7b53fff669ad19caef47164e30dae0b",
    )
}

pub fn digest_demo_fan() -> Digest {
    digest(
        "digest_demo_fan",
        "sha256:d7ca76f95b9019311c44f92d360df475aa637dd4958530627b3f0a85329b060a",
    )
}

pub fn digest_demo_fan_limit() -> Digest {
    digest(
        "digest_demo_fan_limit",
        "sha256:05fc17af876d7d5e70676cadccee7f31a2951e28ac3af10aa74dff617a7cc0ca",
    )
}

pub fn digest_demo_spin_up() -> Digest {
    digest(
        "digest_demo_spin_up",
        "sha256:060eceaf8c046737744808c938d4b27c351295b58ecf08c2dafe2994944c0a25",
    )
}

/// `expect uart.line contains "<text>"`.
fn line_contains(b: &ScriptBuilder, line: usize, written: &str) -> Node {
    b.expect_judge(
        line,
        reading(&["uart", "line"], Vec::new()),
        contains(text(&format!("\"{written}\""), written)),
        None,
    )
}

/// `uart.send_line text="<text>"` with the lines under it.
fn send_line(b: &ScriptBuilder, line: usize, written: &str, children: Vec<Node>) -> Node {
    b.action(
        line,
        "uart",
        "send_line",
        vec![("text", text(&format!("\"{written}\""), written))],
        children,
    )
}

/// `expect main.voltage in <low> V .. <high> V`.
fn voltage_between(b: &ScriptBuilder, line: usize, low: i128, high: i128) -> Node {
    b.expect_judge(
        line,
        reading(&["main", "voltage"], Vec::new()),
        in_range(
            quantity(&format!("{low} V"), low, 0, "V"),
            quantity(&format!("{high} V"), high, 0, "V"),
        ),
        None,
    )
}

/// `expect <role>.state == <word>`.
fn state_is(b: &ScriptBuilder, line: usize, role: &str, value: &str) -> Node {
    b.expect_judge(
        line,
        reading(&[role, "state"], Vec::new()),
        compare(CompareOp::Eq, word(value)),
        None,
    )
}

/// `within 1 s`.
fn one_second(b: &ScriptBuilder, line: usize, children: Vec<Node>) -> Node {
    b.within(line, quantity("1 s", 1, 0, "s"), children)
}

/// `within 0 s .. 500 ms`: from the reply on, not from the send.
fn after_the_reply(b: &ScriptBuilder, line: usize, children: Vec<Node>) -> Node {
    b.within_forms(
        line,
        Some(quantity("0 s", 0, 0, "s")),
        quantity("500 ms", 500, 0, "ms"),
        false,
        children,
    )
}

/// The suite: file setup and teardown, the test `Boot windows` (a `let` out of and in a
/// window, two windows on one action, a delayed `full` window with `never`, `wait until` met, a
/// block window, `repeat`, a holding the engine releases), the test `Ignition glitch` (`on fail
/// continue`, `watch never` with a violation, `wait until` timed out) and the test `Second
/// profile only` (skipped by `duts`).
pub fn script_suite() -> Script {
    let document = document_suite();
    let b = ScriptBuilder::new("script_suite", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.uses(2, "relay", "ign", &[]),
        b.uses(3, "console", "uart", &[]),
        b.uses(4, "can", "bus", &[]),
        b.setup(
            6,
            vec![set_from_rail(&b, 7, "main"), plain(&b, 8, "main", "on")],
        ),
        b.teardown(10, vec![plain(&b, 11, "main", "off")]),
        b.test(
            13,
            "Boot windows",
            vec![
                b.about(
                    14,
                    "점화를 넣고 두 창으로 배너, 전류, 버스를 본다. 점화는 엔진이 놓는다",
                ),
                b.tags(15, &["suite"]),
                b.let_line(16, "idle", reading(&["main", "current"], Vec::new())),
                b.action(
                    17,
                    "ign",
                    "close",
                    Vec::new(),
                    vec![
                        b.within(
                            18,
                            quantity("3 s", 3, 0, "s"),
                            vec![
                                line_contains(&b, 19, "BOOT OK"),
                                b.let_line(20, "banner", reading(&["uart", "line"], Vec::new())),
                            ],
                        ),
                        b.within_forms(
                            21,
                            Some(quantity("200 ms", 200, 0, "ms")),
                            quantity("1 s", 1, 0, "s"),
                            true,
                            vec![
                                b.expect_judge(
                                    22,
                                    reading(&["main", "current"], Vec::new()),
                                    in_range(
                                        quantity("0.1 A", 1, 1, "A"),
                                        quantity("0.5 A", 5, 1, "A"),
                                    ),
                                    Some(quantity("200 ms", 200, 0, "ms")),
                                ),
                                b.never(
                                    23,
                                    reading(
                                        &["bus", "frame"],
                                        vec![("id", integer("0x7FF", 0x7FF, Radix::Hex))],
                                    ),
                                    occurs(),
                                    None,
                                ),
                            ],
                        ),
                    ],
                ),
                b.wait_until(
                    24,
                    reading(&["main", "current"], Vec::new()),
                    compare(CompareOp::Gt, quantity("0.1 A", 1, 1, "A")),
                    quantity("2 s", 2, 0, "s"),
                ),
                b.within(
                    25,
                    quantity("500 ms", 500, 0, "ms"),
                    vec![b.always_judge(
                        26,
                        reading(&["main", "voltage"], Vec::new()),
                        in_range(quantity("11 V", 11, 0, "V"), quantity("13 V", 13, 0, "V")),
                        None,
                    )],
                ),
                b.expect_judge(
                    27,
                    reading(&["main", "current"], Vec::new()),
                    compare(CompareOp::Gt, reference("$idle", "idle", None)),
                    None,
                ),
                b.repeat(
                    28,
                    number("3", 3, 0),
                    vec![
                        send_line(&b, 29, "status", Vec::new()),
                        state_is(&b, 30, "uart", "open"),
                    ],
                ),
            ],
        ),
        b.test(
            32,
            "Ignition glitch",
            vec![
                b.about(
                    33,
                    "점화를 다시 넣어도 다시 부팅하지 않아야 한다. 모델은 다시 부팅하므로 감시가 위반을 본다",
                ),
                b.tags(34, &["suite"]),
                b.on_fail(35, OnFail::Continue),
                b.watch(
                    36,
                    WatchMode::Never,
                    reading(&["uart", "line"], Vec::new()),
                    contains(text("\"BOOT OK\"", "BOOT OK")),
                ),
                b.step(
                    38,
                    Some("Current that never comes"),
                    vec![b.wait_until(
                        39,
                        reading(&["main", "current"], Vec::new()),
                        compare(CompareOp::Gt, quantity("1 A", 1, 0, "A")),
                        quantity("500 ms", 500, 0, "ms"),
                    )],
                ),
                b.step(
                    41,
                    Some("Glitch"),
                    vec![
                        plain(&b, 42, "ign", "close"),
                        b.wait(43, quantity("1 s", 1, 0, "s")),
                        b.expect_judge(
                            44,
                            reading(&["main", "current"], Vec::new()),
                            compare(CompareOp::Lt, quantity("0.1 A", 1, 1, "A")),
                            None,
                        ),
                    ],
                ),
                b.teardown(46, vec![plain(&b, 47, "ign", "open")]),
            ],
        ),
        b.test(
            49,
            "Second profile only",
            vec![
                b.about(50, "ecu_b에만 해당하므로 ecu_a의 실행에서는 건너뛴다"),
                b.tags(51, &["suite"]),
                b.duts(52, &["ecu_b"]),
                voltage_between(&b, 53, 23, 25),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// The test the replay peer answers: one step per stream fault, under `on fail continue`.
pub fn script_stream_faults() -> Script {
    let document = document_stream_faults();
    let b = ScriptBuilder::new("script_stream_faults", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.uses(2, "relay", "ign", &[]),
        b.uses(3, "console", "uart", &[]),
        b.uses(4, "can", "bus", &[]),
        b.test(
            6,
            "Stream faults",
            vec![
                b.about(
                    7,
                    "재생 상대가 실제 시뮬레이터가 내지 않는 스트림의 잘못을 차례로 낸다",
                ),
                b.on_fail(8, OnFail::Continue),
                b.step(
                    10,
                    Some("Item before the barrier"),
                    vec![b.action(
                        11,
                        "ign",
                        "close",
                        Vec::new(),
                        vec![one_second(&b, 12, vec![line_contains(&b, 13, "BOOT OK")])],
                    )],
                ),
                b.step(
                    15,
                    Some("Gap in the sequence"),
                    vec![send_line(
                        &b,
                        16,
                        "status",
                        vec![one_second(&b, 17, vec![line_contains(&b, 18, "OK")])],
                    )],
                ),
                b.step(
                    20,
                    Some("Foreign clock and items not understood"),
                    vec![b.action(
                        21,
                        "bus",
                        "send",
                        vec![
                            ("id", integer("0x100", 0x100, Radix::Hex)),
                            ("data", bytes("hex\"01\"", &[0x01])),
                        ],
                        vec![one_second(
                            &b,
                            22,
                            vec![b.expect_judge(
                                23,
                                reading(
                                    &["bus", "frame"],
                                    vec![("id", integer("0x123", 0x123, Radix::Hex))],
                                ),
                                occurs(),
                                None,
                            )],
                        )],
                    )],
                ),
                b.step(
                    25,
                    Some("Subscribe refused"),
                    vec![b.action(
                        26,
                        "main",
                        "set",
                        vec![
                            (
                                "voltage",
                                dut("$dut.rail.vbat.nominal", &["rail", "vbat", "nominal"]),
                            ),
                            ("limit", quantity("2A", 2, 0, "A")),
                        ],
                        vec![after_the_reply(
                            &b,
                            27,
                            vec![b.never(
                                28,
                                reading(&["main", "trip"], Vec::new()),
                                occurs(),
                                None,
                            )],
                        )],
                    )],
                ),
                b.step(
                    30,
                    Some("Mark refused"),
                    vec![send_line(
                        &b,
                        31,
                        "again",
                        vec![one_second(&b, 32, vec![line_contains(&b, 33, "AGAIN")])],
                    )],
                ),
                b.step(
                    35,
                    Some("Window end without a watermark"),
                    vec![send_line(
                        &b,
                        36,
                        "quiet",
                        vec![after_the_reply(
                            &b,
                            37,
                            vec![
                                b.never(
                                    38,
                                    reading(&["uart", "line"], Vec::new()),
                                    contains(text("\"PANIC\"", "PANIC")),
                                    None,
                                ),
                                line_contains(&b, 39, "QUIET"),
                            ],
                        )],
                    )],
                ),
                b.step(
                    41,
                    Some("Event without credit"),
                    vec![b.action(
                        42,
                        "ign",
                        "open",
                        Vec::new(),
                        vec![one_second(&b, 43, vec![line_contains(&b, 44, "BYE")])],
                    )],
                ),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// The first file of the run `pair`: file setup and teardown and one test tagged `pair`.
pub fn script_pair_a() -> Script {
    let document = document_pair_a();
    let b = ScriptBuilder::new("script_pair_a", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.setup(
            3,
            vec![set_from_rail(&b, 4, "main"), plain(&b, 5, "main", "on")],
        ),
        b.teardown(7, vec![plain(&b, 8, "main", "off")]),
        b.test(
            10,
            "Supply on",
            vec![
                b.about(11, "실행의 첫 파일. 파일 준비가 켠 출력의 전압을 본다"),
                b.tags(12, &["pair"]),
                voltage_between(&b, 13, 11, 13),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// The second file of the run `pair`: file setup and teardown, a test tagged `pair` that
/// fails, and a test the tag `pair` leaves out.
pub fn script_pair_b() -> Script {
    let document = document_pair_b();
    let b = ScriptBuilder::new("script_pair_b", &document);
    let nodes = vec![
        b.uses(1, "relay", "ign", &[]),
        b.uses(2, "console", "uart", &[]),
        b.setup(4, vec![plain(&b, 5, "ign", "close")]),
        b.teardown(7, vec![plain(&b, 8, "ign", "open")]),
        b.test(
            10,
            "Ignition still open",
            vec![
                b.about(
                    11,
                    "실행의 둘째 파일. 파일 준비가 닫은 점화를 열렸다고 기대하므로 실패하고, 실행의 종료 코드가 1이 된다",
                ),
                b.tags(12, &["pair"]),
                state_is(&b, 13, "ign", "open"),
            ],
        ),
        b.test(
            15,
            "Console open",
            vec![
                b.about(
                    16,
                    "태그가 pair가 아니므로 --tag pair인 실행은 이 테스트를 고르지 않는다",
                ),
                b.tags(17, &["manual"]),
                state_is(&b, 18, "uart", "open"),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// `call demo.spin_up fan=cooler speed=<written>`.
fn spin_up(
    b: &ScriptBuilder,
    line: usize,
    written: &str,
    value: i128,
    children: Vec<Node>,
) -> Node {
    b.call(
        line,
        "demo.spin_up",
        None,
        vec![
            ("fan", word("cooler")),
            ("speed", quantity(written, value, 0, "rpm")),
        ],
        children,
    )
}

/// The scenario `demo_fan`: a std role and a pack role, file setup and teardown, the pack
/// group called twice, a window on each call, a teardown per test.
pub fn script_demo_fan() -> Script {
    let document = document_demo_fan();
    let b = ScriptBuilder::new("script_demo_fan", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.uses(2, "demo.fan", "cooler", &[]),
        b.setup(
            4,
            vec![
                b.action(
                    5,
                    "main",
                    "set",
                    vec![
                        (
                            "voltage",
                            dut("$dut.rail.vbat.nominal", &["rail", "vbat", "nominal"]),
                        ),
                        ("limit", quantity("1A", 1, 0, "A")),
                    ],
                    Vec::new(),
                ),
                plain(&b, 6, "main", "on"),
            ],
        ),
        b.teardown(8, vec![plain(&b, 9, "main", "off")]),
        b.test(
            11,
            "Spin up",
            vec![
                b.about(
                    12,
                    "팩의 그룹으로 팬을 돌리고 속도를 보며 경보가 없는지 본다",
                ),
                spin_up(
                    &b,
                    13,
                    "1200rpm",
                    1200,
                    vec![one_second(
                        &b,
                        14,
                        vec![
                            b.expect_judge(
                                15,
                                reading(&["cooler", "speed"], Vec::new()),
                                in_range(
                                    quantity("1100 rpm", 1100, 0, "rpm"),
                                    quantity("1300 rpm", 1300, 0, "rpm"),
                                ),
                                Some(quantity("200 ms", 200, 0, "ms")),
                            ),
                            b.never(
                                16,
                                reading(&["cooler", "alarm"], Vec::new()),
                                occurs(),
                                None,
                            ),
                        ],
                    )],
                ),
                b.teardown(17, vec![plain(&b, 18, "cooler", "stop")]),
            ],
        ),
        b.test(
            20,
            "Alarm above 2800 rpm",
            vec![
                b.about(21, "2800 rpm 넘게 돌면 200 ms 뒤에 경보 7이 난다"),
                spin_up(
                    &b,
                    22,
                    "2900rpm",
                    2900,
                    vec![one_second(
                        &b,
                        23,
                        vec![b.expect_judge(
                            24,
                            reading(&["cooler", "alarm", "code"], Vec::new()),
                            compare(CompareOp::Eq, number("7", 7, 0)),
                            None,
                        )],
                    )],
                ),
                b.teardown(25, vec![plain(&b, 26, "cooler", "stop")]),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// The scenario `demo_fan_limit`: one action above the profile's named limit.
pub fn script_demo_fan_limit() -> Script {
    let document = document_demo_fan_limit();
    let b = ScriptBuilder::new("script_demo_fan_limit", &document);
    let nodes = vec![
        b.uses(1, "demo.fan", "cooler", &[]),
        b.test(
            3,
            "Speed above the profile limit",
            vec![
                b.about(
                    4,
                    "프로필의 한계 3000 rpm을 넘는 속도는 무엇도 돌기 전에 거부된다",
                ),
                b.action(
                    5,
                    "cooler",
                    "set_speed",
                    vec![("speed", quantity("3500rpm", 3500, 0, "rpm"))],
                    Vec::new(),
                ),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// The pack's command file: the group `spin_up` with its `about`, the role parameter `fan`,
/// the parameter `speed` of the pack dimension with a range and a default, and two lines.
pub fn script_demo_spin_up() -> Script {
    let document = document_demo_spin_up();
    let b = ScriptBuilder::new("script_demo_spin_up", &document);
    let nodes = vec![b.group(
        1,
        "spin_up",
        vec![
            b.about(2, "팬을 정한 속도로 돌린다"),
            b.param(
                3,
                "fan",
                ParamType::TypeName(dotted("demo.fan")),
                None,
                None,
                Vec::new(),
            ),
            b.param(
                4,
                "speed",
                ParamType::TypeName(dotted("demo.rotation")),
                Some((
                    quantity("0 rpm", 0, 0, "rpm"),
                    quantity("5000 rpm", 5000, 0, "rpm"),
                )),
                Some(quantity("1000 rpm", 1000, 0, "rpm")),
                Vec::new(),
            ),
            b.action(
                5,
                "fan",
                "set_speed",
                vec![("speed", reference("$speed", "speed", None))],
                Vec::new(),
            ),
            plain(&b, 6, "fan", "start"),
        ],
    )];
    b.finish(nodes, Some(2))
}

fn dotted(text: &str) -> TypeName {
    match TypeName::new(text) {
        Some(type_name) => type_name,
        None => panic!("hbs_script::fixtures::script_demo_spin_up: `{text}` is not a type name"),
    }
}
