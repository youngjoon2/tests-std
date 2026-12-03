//! The hand data of contract change REV-DBG-C (ADR 0068; `fixtures/s14/debugger/`, `fixtures/
//! README.md`) read by the readers the product has today: the manifest decoder, the debugger
//! target layout, the vector decoder. The RSP virtual target itself is a skeleton until package
//! REV-DBG-N (`hbs_bench::descriptor::rsp`); these tests pin that the hand data is in the forms
//! the contract names and that every RSP frame in it carries the checksum of its transmitted
//! bytes, computed here apart from any product codec.

use hbs_bench::{
    DriverBody, decode_manifest,
    descriptor::{decode_descriptor, rsp::decode_rsp_peer},
};
use hbs_link::conformance::{Capability, VectorStep, decode_vectors};
use hbs_schema::UnitTable;

const PACK: &[u8] = include_bytes!("../../../../../fixtures/s14/debugger/pack/pack.toml");
const LAYOUT: &[u8] =
    include_bytes!("../../../../../fixtures/s14/debugger/pack/conformance-target.toml");
const EMPTY_LAYOUT: &[u8] = include_bytes!("../../../../../fixtures/s14/debugger/pack/target.toml");
const BYTES: &str = include_str!("../../../../../fixtures/s14/debugger/rsp-bytes.vectors");
const PEER: &str = include_str!("../../../../../fixtures/s14/debugger/rsp-peer.cases");
const SAFETY: &str = include_str!("../../../../../fixtures/s14/debugger/rsp-safety.cases");
const DECODE: &str = include_str!("../../../../../fixtures/s14/debugger/peer-decode.cases");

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

#[test]
fn the_rsp_peer_pack_is_a_run_driver_whose_virtual_target_waits_for_its_decoder() {
    // Mutation: the hand manifest stops being a run driver with a test_peer table (the form
    // REV-DBG-N gives the template), the RSP decoder answers a value nobody read, or the
    // descriptor decoder starts taking `framing.kind = "rsp"` as a byte framing.
    let tree = hbs_files::parse_toml(PACK).unwrap();
    let decoded = decode_manifest(&tree, Some("example.rsp_debugger"));
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let manifest = decoded.value.unwrap();
    let [driver] = manifest.drivers.as_slice() else {
        panic!("one driver")
    };
    assert!(matches!(driver.body, DriverBody::Run(_)));
    assert_eq!(driver.implements[0].to_string(), "debugger@1");
    let peer = driver.test_peer.as_ref().unwrap();
    let units = UnitTable::product();
    let rsp = decode_rsp_peer(peer, &units);
    assert_eq!(rsp.value, None);
    assert_eq!(rsp.diagnostics.len(), 1);
    assert_eq!(rsp.diagnostics[0].kind.0, "not-in-this-stage");
    assert_eq!(rsp.diagnostics[0].range, peer.root.range);
    let descriptor = decode_descriptor(peer, &units);
    assert_eq!(descriptor.value, None);
    assert!(
        descriptor
            .diagnostics
            .iter()
            .any(|finding| finding.kind.0 == "word-unknown"),
        "{:?}",
        descriptor.diagnostics
    );
}

#[test]
fn the_conformance_layout_describes_the_virtual_target_for_the_driver() {
    // Mutation: the driver's conformance layout stops being a readable layout of version 1, or
    // it drifts from the virtual target of the hand pack (register 2 writable data, register 7
    // the PC, writable data exactly 0x1000..0x1017, a hardware breakpoint of size 2, pyOCD).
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
}

#[test]
fn the_rsp_hand_byte_vector_belongs_to_the_rsp_template_and_its_frames_carry_checksums() {
    // Mutation: a hand frame whose checksum is not the sum of its transmitted bytes (or is
    // the sum of the unescaped payload), a byte outside a frame that is neither an ack nor the
    // interrupt, an empty or unsourced byte line, or a vector that is not Base of the RSP
    // template driver alone.
    let vectors = decode_vectors(BYTES).unwrap();
    let [vector] = vectors.as_slice() else {
        panic!("one vector")
    };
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

#[test]
fn each_decode_case_changes_the_hand_pack_once_and_stays_a_run_driver_with_a_peer() {
    // Mutation: a case whose replaced text is not in the hand pack or is there twice (it would
    // test another key than it names), a change that breaks the TOML or the manifest so that a
    // decoder of the peer never sees it, a finding kind outside the closed vocabulary or with
    // another layer than its kind has.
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
    for Case {
        name,
        change,
        findings,
    } in &cases
    {
        let text = match change {
            None => {
                assert!(findings.is_empty(), "{name}");
                pack.to_owned()
            }
            Some((from, to)) => {
                assert_eq!(pack.matches(from.as_str()).count(), 1, "{name}");
                assert!(!findings.is_empty(), "{name}");
                pack.replacen(from.as_str(), to, 1)
            }
        };
        let tree = hbs_files::parse_toml(text.as_bytes()).unwrap();
        let manifest = decode_manifest(&tree, Some("example.rsp_debugger"));
        assert!(manifest.diagnostics.is_empty(), "{name}");
        let manifest = manifest.value.unwrap();
        assert!(manifest.drivers[0].test_peer.is_some(), "{name}");
        for finding in findings {
            let [kind, layer, at] = finding.split('|').collect::<Vec<_>>()[..] else {
                panic!("{name}: {finding}")
            };
            let kind = kinds.iter().find(|k| k.as_str() == kind).unwrap();
            assert_eq!(kind.layer().as_str(), layer, "{name}");
            assert!(!at.is_empty(), "{name}");
        }
    }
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
