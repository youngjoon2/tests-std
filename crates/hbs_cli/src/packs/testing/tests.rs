//! The hand data of contract change REV-DBG-C (ADR 0068; `fixtures/s14/debugger/`, `fixtures/
//! README.md`) and the RSP template's hand byte vector (`conformance/debugger@1.vectors`), read
//! by the product's readers: the manifest decoder, the RSP peer decoder and the host's binding
//! check of `hbs pack test`, the debugger target layout, the vector decoder and the projection
//! of the virtual target into the independent twin. Every RSP frame in the hand data carries
//! the checksum of its transmitted bytes, computed here apart from any product codec.

use hbs_bench::{
    DriverBody, decode_manifest,
    descriptor::{decode_descriptor, rsp::decode_rsp_peer},
};
use hbs_link::conformance::{Capability, VectorStep, decode_vectors};
use hbs_schema::{Diagnostic, Tree, TreeKind, TreeTable, UnitTable};
use hbs_text::ByteRange;

const PACK: &[u8] = include_bytes!("../../../../../fixtures/s14/debugger/pack/pack.toml");
const TEMPLATE: &[u8] = include_bytes!("../../../../../templates/rsp_debugger/pack.toml");
const LAYOUT: &[u8] =
    include_bytes!("../../../../../fixtures/s14/debugger/pack/conformance-target.toml");
const EMPTY_LAYOUT: &[u8] = include_bytes!("../../../../../fixtures/s14/debugger/pack/target.toml");
const VECTORS: &str = include_str!("../../../../../conformance/debugger@1.vectors");
const PEER: &str = include_str!("../../../../../fixtures/s14/debugger/rsp-peer.cases");
const SAFETY: &str = include_str!("../../../../../fixtures/s14/debugger/rsp-safety.cases");
const DECODE: &str = include_str!("../../../../../fixtures/s14/debugger/peer-decode.cases");
const TWIN_MODEL: &str = include_str!("../../../../../fixtures/s14/debugger/twin-memory.sim.toml");
const DEBUGGER_TYPE: &[u8] = include_bytes!("../../../../../packs/std/types/debugger.type.toml");
const RELAY_TYPE: &[u8] = include_bytes!("../../../../../packs/std/types/relay.type.toml");

fn unhex(field: &str) -> Vec<u8> {
    if field.is_empty() {
        return Vec::new();
    }
    field
        .split(' ')
        .map(|pair| {
            assert_eq!(pair.len(), 2, "{field}");
            u8::from_str_radix(pair, 16).unwrap()
        })
        .collect()
}

/// Whether every `$…#hh` frame in `bytes` carries the modulo-256 sum of its transmitted payload
/// (GDB manual, "Remote Protocol", "Overview"), and every byte outside a frame is an
/// acknowledgment (`+`, `-`) or the interrupt (0x03). An unfinished frame is not valid.
fn frames_valid(bytes: &[u8]) -> bool {
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'+' | b'-' | 3 => at += 1,
            b'$' => {
                let Some(end) = bytes[at..].iter().position(|byte| *byte == b'#') else {
                    return false;
                };
                let end = at + end;
                let Some(digits) = bytes.get(end + 1..end + 3) else {
                    return false;
                };
                let Ok(written) = u8::from_str_radix(std::str::from_utf8(digits).unwrap(), 16)
                else {
                    return false;
                };
                let sum = bytes[at + 1..end]
                    .iter()
                    .fold(0u8, |sum, byte| sum.wrapping_add(*byte));
                if sum != written {
                    return false;
                }
                at = end + 3;
            }
            _ => return false,
        }
    }
    true
}

fn peer_tree(pack: &[u8]) -> (hbs_bench::PackManifest, Tree) {
    let tree = hbs_files::parse_toml(pack).unwrap();
    let decoded = decode_manifest(&tree, Some("example.rsp_debugger"));
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let manifest = decoded.value.unwrap();
    let peer = manifest.drivers[0].test_peer.clone().unwrap();
    (manifest, peer)
}

fn std_type(bytes: &[u8]) -> hbs_catalog::DeviceType {
    let tree = hbs_files::parse_toml(bytes).unwrap();
    hbs_catalog::decode_type(&tree, &UnitTable::product())
        .value
        .unwrap()
}

#[test]
fn the_rsp_peer_pack_decodes_and_binds_to_debugger_and_the_template_carries_it() {
    // Mutation: the decoder drops or reorders a given input, an order name or a block, reads
    // the bytes or a register wrongly, keeps the descriptor reading of `framing.kind = "rsp"`,
    // or the binding check reads the given texts with other types (a quoted text kept with its
    // quotes, an address read as an integer); the template's peer drifts from the hand pack.
    let (manifest, tree) = peer_tree(PACK);
    let [driver] = manifest.drivers.as_slice() else {
        panic!("one driver")
    };
    assert!(matches!(driver.body, DriverBody::Run(_)));
    let units = UnitTable::product();
    let decoded = decode_rsp_peer(&tree, &units);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let peer = decoded.value.unwrap();
    assert_eq!(
        peer.order
            .declarations
            .iter()
            .map(|name| name.value.as_str())
            .collect::<Vec<_>>(),
        [
            "connect",
            "disconnect",
            "connect",
            "reset",
            "halt",
            "write8",
            "write16",
            "write32",
            "write64",
            "write_reg",
            "break_set",
            "break_clear",
            "go",
            "halt",
            "step",
            "wait_halt"
        ]
    );
    let prime = peer
        .order
        .prime
        .iter()
        .map(|(position, names)| {
            (
                position.value.as_str(),
                names
                    .iter()
                    .map(|name| name.value.as_str())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        prime,
        [
            ("halt", vec!["connect", "go"]),
            ("disconnect", vec!["connect"])
        ]
    );
    let [block] = peer.virtual_target.memory.as_slice() else {
        panic!("one block")
    };
    assert_eq!(block.first.value, 0x1000);
    let mut bytes = vec![1, 2, 3, 4, 5, 6, 7, 8];
    bytes.resize(24, 0);
    assert_eq!(block.bytes.value, bytes);
    let registers = peer
        .virtual_target
        .registers
        .iter()
        .map(|r| {
            (
                r.number.value,
                r.bytes.value,
                r.value.value,
                r.writable.value,
                r.expedite.value,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        registers,
        [(2, 2, 0x0102, true, false), (7, 4, 0x1000, false, true)]
    );
    let binding =
        hbs_plan::validate_rsp_peer(&peer, &[std_type(DEBUGGER_TYPE)], &driver.groups, &units);
    assert!(binding.diagnostics.is_empty(), "{:?}", binding.diagnostics);
    let binding = binding.value.unwrap();
    use hbs_schema::Value;
    assert_eq!(
        binding.settings,
        [
            (
                hbs_schema::Name::new("byte_order").unwrap(),
                Value::Word(hbs_schema::Name::new("little").unwrap())
            ),
            (
                hbs_schema::Name::new("target_layout").unwrap(),
                Value::Path("conformance-target.toml".into())
            ),
        ]
    );
    assert_eq!(binding.inputs.len(), 12);
    assert_eq!(binding.inputs[0].value, Value::Address(0x1000));
    assert_eq!(binding.inputs[4].value, Value::Text("counter".into()));
    // The descriptor decoder still refuses the RSP framing (36.1).
    assert!(
        decode_descriptor(&tree, &units)
            .diagnostics
            .iter()
            .any(|finding| finding.kind.0 == "word-unknown")
    );
    // The template carries the hand pack's peer as it is.
    let tail = |bytes: &[u8]| {
        let text = std::str::from_utf8(bytes).unwrap();
        text[text.find("\n[driver.test_peer]\n").unwrap()..].to_owned()
    };
    assert_eq!(tail(TEMPLATE), tail(PACK));
}

#[test]
fn the_conformance_layout_describes_the_virtual_target_for_the_driver() {
    // Mutation: the driver's conformance layout stops being a readable layout of version 1, or
    // it drifts from the virtual target of the hand pack (register 2 writable data, register 7
    // the PC, writable data exactly 0x1000..0x1017, a hardware breakpoint of size 2, pyOCD), or
    // the template's copy drifts from the hand one.
    let layout = hbs_files::debugger_layout::Layout::read(LAYOUT).unwrap();
    let registers = layout
        .registers()
        .iter()
        .map(|r| (r.name.as_str(), r.number, r.bytes, r.writable, r.pc))
        .collect::<Vec<_>>();
    assert_eq!(
        registers,
        [
            ("counter", 2, 2, true, false),
            ("position", 7, 4, false, true)
        ]
    );
    assert!(layout.data_word(0x1000, 8, false).is_some());
    assert!(layout.data_word(0x1010, 8, false).is_some());
    assert!(layout.data_word(0x1011, 8, false).is_none());
    assert!(layout.data_word(0x0fff, 1, false).is_none());
    assert_eq!(layout.breakpoint, Some((1, 2)));
    assert_eq!(
        layout.reset,
        Some(hbs_files::debugger_layout::Server::PyOcd)
    );
    let empty = hbs_files::debugger_layout::Layout::read(EMPTY_LAYOUT).unwrap();
    assert!(empty.registers().is_empty() && empty.breakpoint.is_none() && empty.reset.is_none());
    let body = |bytes: &[u8]| {
        let text = std::str::from_utf8(bytes).unwrap();
        text[text.find("version = 1").unwrap()..].to_owned()
    };
    assert_eq!(
        body(include_bytes!(
            "../../../../../templates/rsp_debugger/conformance-target.toml"
        )),
        body(LAYOUT)
    );
}

#[test]
fn the_rsp_hand_byte_vector_belongs_to_the_rsp_template_and_its_frames_carry_checksums() {
    // Mutation: a hand frame whose checksum is not the sum of its transmitted bytes (or is
    // the sum of the unescaped payload), a byte outside a frame that is neither an ack nor the
    // interrupt, an empty or unsourced byte line, or a vector that is not Base of the RSP
    // template driver alone; the vector file loses debugger_state.
    let vectors = decode_vectors(VECTORS).unwrap();
    let [state, vector] = vectors.as_slice() else {
        panic!("two vectors")
    };
    assert_eq!(state.id.as_str(), "debugger_state");
    assert_eq!(state.template, None);
    assert_eq!(vector.id.as_str(), "rsp_hand_bytes");
    assert_eq!(vector.kind.to_string(), "debugger@1");
    assert_eq!(vector.capability, Capability::Base);
    assert_eq!(
        vector.template.as_ref().map(|driver| driver.as_str()),
        Some("example.rsp_debugger")
    );
    let mut checked = 0;
    for step in &vector.steps {
        if let VectorStep::ExpectBytes { bytes, source } = step {
            assert!(!bytes.is_empty() && source.starts_with("RSP "), "{source}");
            assert!(frames_valid(bytes), "{source}");
            checked += 1;
        }
    }
    assert_eq!(checked, 12);
}

#[test]
fn the_virtual_target_cases_carry_checksums_except_their_checksum_refusals() {
    // Mutation: a hand exchange whose frame has a wrong checksum, a checksum refusal whose
    // frame is in fact right (it would refuse a right driver), a block that does not start
    // from a fresh target, a run state or a model observation outside the closed lists.
    let mut lines = PEER.lines();
    assert_eq!(lines.next(), Some("hbs-rsp-peer-cases 1"));
    let mut fresh = false;
    let (mut exchanges, mut notes, mut refusals) = (0, 0, 0);
    for line in lines.filter(|line| !line.starts_with('#')) {
        let fields = line.split('|').collect::<Vec<_>>();
        match fields.as_slice() {
            ["fresh"] => fresh = true,
            [kind @ ("exchange" | "note"), received, sent, state, _source] => {
                assert!(fresh, "{line}");
                assert!(frames_valid(&unhex(received)), "{line}");
                assert!(frames_valid(&unhex(sent)), "{line}");
                assert!(["halted", "running", "detached"].contains(state), "{line}");
                if *kind == "note" {
                    assert!(unhex(sent).ends_with(b"$#00"), "{line}");
                    notes += 1;
                } else {
                    exchanges += 1;
                }
            }
            ["refused", received, cause] => {
                assert!(fresh, "{line}");
                // Only a wrong checksum or a stray byte breaks the framing; the other refusals
                // are well-framed packets the target refuses for its state or their content.
                assert_eq!(
                    ["checksum", "outside"].contains(cause),
                    !frames_valid(&unhex(received)),
                    "{line}"
                );
                assert!(
                    [
                        "checksum",
                        "run-length",
                        "outside",
                        "running",
                        "acknowledgment",
                        "detached"
                    ]
                    .contains(cause),
                    "{line}"
                );
                refusals += 1;
                fresh = false;
            }
            ["observe", state, word] => {
                assert!(
                    [
                        ("halted", "halted"),
                        ("running", "running"),
                        ("detached", "disconnected")
                    ]
                    .contains(&(*state, *word)),
                    "{line}"
                );
            }
            _ => panic!("{line}"),
        }
    }
    assert_eq!((exchanges, notes, refusals), (72, 2, 7));
}

/// The ranges a path of `peer-decode.cases` names under the `test_peer` table: `.` is the
/// table, `[n]` an element of an array, and a key its key range or its value range. A key with
/// a dot in it (a given input) is one key.
fn ranges_at(table: &TreeTable, path: &str) -> Vec<ByteRange> {
    if path == "." {
        return vec![table.range];
    }
    let tokens = path.split('.').collect::<Vec<_>>();
    let mut table = table;
    let mut at = 0;
    loop {
        let (entry, used) = (1..=tokens.len() - at)
            .find_map(|count| {
                let key = tokens[at..at + count].join(".");
                let bare = key.split('[').next().unwrap().to_owned();
                table.get(&bare).map(|entry| (entry, count))
            })
            .unwrap_or_else(|| panic!("{path}"));
        at += used;
        let last = tokens[at - 1];
        let mut value = &entry.value;
        let mut element = false;
        if let Some(index) = last.split_once('[') {
            let index = index.1.trim_end_matches(']').parse::<usize>().unwrap();
            let TreeKind::Array(items) = &value.kind else {
                panic!("{path}")
            };
            value = &items[index];
            element = true;
        }
        if at == tokens.len() {
            return if element {
                vec![value.range]
            } else {
                vec![entry.key_range, value.range]
            };
        }
        let TreeKind::Table(next) = &value.kind else {
            panic!("{path}")
        };
        table = next;
    }
}

/// The findings of `hbs pack test` for the hand pack changed by one case: the RSP peer
/// decoder's, or when it reads a value, the binding check's with the types the driver names.
fn findings(text: &str) -> (Vec<Diagnostic>, Tree) {
    let (manifest, tree) = peer_tree(text.as_bytes());
    let units = UnitTable::product();
    let decoded = decode_rsp_peer(&tree, &units);
    let Some(peer) = decoded.value else {
        return (decoded.diagnostics, tree);
    };
    let driver = &manifest.drivers[0];
    let types = driver
        .implements
        .iter()
        .map(|id| match id.to_string().as_str() {
            "debugger@1" => std_type(DEBUGGER_TYPE),
            "relay@1" => std_type(RELAY_TYPE),
            other => panic!("{other}"),
        })
        .collect::<Vec<_>>();
    let checked = hbs_plan::validate_rsp_peer(&peer, &types, &driver.groups, &units);
    assert_eq!(checked.value.is_some(), checked.diagnostics.is_empty());
    (checked.diagnostics, tree)
}

#[test]
fn each_decode_case_has_exactly_its_hand_findings_in_order() {
    // Mutation: a structure finding of another kind, layer or place (a key conflict reported
    // as unknown, a missing writable at the bytes, an overlap at the first block), a finding
    // missing or extra, the binding check accepting a verb outside the type, an order that
    // leaves out step, a prime position the type has not, an input of an undeclared member,
    // a given value its type does not read, or a type other than debugger@1.
    use hbs_bench::descriptor::DescriptorKind as K;
    let kinds = [
        K::KeyUnknown,
        K::KeyMissing,
        K::ValueType,
        K::WordUnknown,
        K::ValueOutOfRange,
        K::KeyConflict,
        K::TemplateSyntax,
        K::TemplateLimit,
        K::TemplateType,
        K::SafeVerbMissing,
        K::SafeSendMismatch,
    ];
    let pack = std::str::from_utf8(PACK).unwrap();
    let mut lines = DECODE.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(lines.next(), Some("hbs-rsp-peer-decode 1"));
    /// One case of the file: its name, the replaced text and its replacement, the findings.
    struct Case {
        name: String,
        change: Option<(String, String)>,
        findings: Vec<String>,
    }
    let mut cases: Vec<Case> = Vec::new();
    for line in lines {
        let (tag, rest) = line.split_once('|').unwrap();
        let rest = rest.replace("\\n", "\n");
        match tag {
            "case" => cases.push(Case {
                name: rest,
                change: None,
                findings: Vec::new(),
            }),
            "from" => cases.last_mut().unwrap().change = Some((rest, String::new())),
            "to" => cases.last_mut().unwrap().change.as_mut().unwrap().1 = rest,
            "finding" => cases.last_mut().unwrap().findings.push(rest),
            _ => panic!("{line}"),
        }
    }
    assert_eq!(cases.len(), 24);
    let (mut structure, mut binding) = (0, 0);
    for Case {
        name,
        change,
        findings: expected,
    } in &cases
    {
        let text = match change {
            None => pack.to_owned(),
            Some((from, to)) => {
                assert_eq!(pack.matches(from.as_str()).count(), 1, "{name}");
                pack.replacen(from.as_str(), to, 1)
            }
        };
        let (actual, tree) = findings(&text);
        assert_eq!(actual.len(), expected.len(), "{name}: {actual:?}");
        for (finding, expected) in actual.iter().zip(expected) {
            let [kind, layer, at] = expected.split('|').collect::<Vec<_>>()[..] else {
                panic!("{name}: {expected}")
            };
            let declared = kinds.iter().find(|k| k.as_str() == kind).unwrap();
            assert_eq!(declared.layer().as_str(), layer, "{name}");
            assert_eq!(finding.kind.0, kind, "{name}: {finding:?}");
            assert_eq!(finding.layer.as_str(), layer, "{name}");
            assert!(
                ranges_at(&tree.root, at).contains(&finding.range),
                "{name}: {at} {:?}",
                finding.range
            );
            if layer == "binding" {
                binding += 1;
            } else {
                structure += 1;
            }
        }
    }
    assert_eq!((structure, binding), (17, 8));
}

#[test]
fn the_safety_cases_name_each_safety_vector_for_both_positions_with_a_verb() {
    // Mutation: a SafetyEof vector or a safe position with a verb left out, a written frame
    // with a wrong checksum, an explicit safe that does not acknowledge the target's answer.
    let mut lines = SAFETY.lines();
    assert_eq!(lines.next(), Some("hbs-rsp-safety-cases 1"));
    let mut seen = Vec::new();
    for line in lines.filter(|line| !line.starts_with('#')) {
        let [vector, position, _prime, _blocked, written, end, word] =
            line.split('|').collect::<Vec<_>>()[..]
        else {
            panic!("{line}")
        };
        let written = unhex(written);
        assert!(!written.is_empty() && frames_valid(&written), "{line}");
        assert_eq!(vector == "safe_explicit", written.ends_with(b"+"), "{line}");
        assert!(
            [("halted", "halted"), ("detached", "disconnected")].contains(&(end, word)),
            "{line}"
        );
        seen.push((vector, position));
    }
    let mut expected = Vec::new();
    for vector in [
        "safe_explicit",
        "safe_eof_idle",
        "safe_eof_blocked",
        "safe_eof_noninterruptible",
    ] {
        for position in ["halt", "disconnect"] {
            expected.push((vector, position));
        }
    }
    assert_eq!(seen, expected);
}

#[test]
fn the_twin_model_of_the_virtual_target_is_the_hand_one() {
    // Mutation: the projection reads the bytes highest first, crosses the end of a block, puts
    // fewer or more addresses, leaves the twin's start state out (the twin would start
    // disconnected while the virtual target is halted) or names another role.
    let (_, tree) = peer_tree(PACK);
    let peer = decode_rsp_peer(&tree, &UnitTable::product()).value.unwrap();
    let units = UnitTable::product();
    let debugger = std_type(DEBUGGER_TYPE);
    let kind = super::projection::kind(&debugger, &[], 1, 0, &units).unwrap();
    let model = super::projection::rsp_model(&peer.virtual_target, &[kind]).unwrap();
    let hand = TWIN_MODEL
        .lines()
        .skip_while(|line| line.starts_with('#'))
        .map(|line| format!("{line}\n"))
        .collect::<String>();
    assert_eq!(String::from_utf8(model).unwrap(), hand);
    // The model is one the simulation model decoder takes.
    let tree = hbs_files::parse_toml(TWIN_MODEL.as_bytes()).unwrap();
    let decoded = hbs_bench::decode_sim_model(&tree, &units);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    assert_eq!(decoded.value.unwrap().rules.len(), 24);
}
