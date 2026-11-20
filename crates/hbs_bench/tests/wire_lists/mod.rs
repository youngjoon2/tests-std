//! `wires_for` (`hbs_bench.md`, wiring): the common wires, then the wires of the profile,
//! each in file order; nothing overrides and nothing is dropped. Real at contract time.

use hbs_bench::fixtures::bench_desk3;
use hbs_bench::{Bench, DutWiring, Wire, WireTarget, wires_for};
use hbs_schema::Spanned;
use hbs_schema::fixtures::name;
use hbs_text::ByteRange;

fn wire(role: &str, device: &str) -> Wire {
    Wire {
        role: name(role),
        target: Spanned {
            value: WireTarget {
                device: name(device),
                rest: Vec::new(),
            },
            range: ByteRange { start: 0, end: 0 },
        },
    }
}

fn roles(wires: &[Wire]) -> Vec<(String, String)> {
    wires
        .iter()
        .map(|wire| {
            let target = &wire.target.value;
            let mut written = target.device.as_str().to_owned();
            for segment in &target.rest {
                written.push('.');
                written.push_str(segment);
            }
            (wire.role.as_str().to_owned(), written)
        })
        .collect()
}

#[test]
fn desk3_gives_the_common_wires_then_the_wires_of_the_profile() {
    let bench = bench_desk3();
    let pairs = |profile: &str| roles(&wires_for(&bench, &name(profile)));
    let owned = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter()
            .map(|(role, target)| ((*role).to_owned(), (*target).to_owned()))
            .collect()
    };
    assert_eq!(
        pairs("ecu_a"),
        owned(&[
            ("probe", "t32"),
            ("uart", "con1"),
            ("bus", "can1"),
            ("main", "psu1.ch1"),
            ("ign", "relay1.2"),
        ])
    );
    assert_eq!(
        pairs("ecu_b"),
        owned(&[
            ("probe", "t32"),
            ("uart", "con1"),
            ("bus", "can1"),
            ("main", "psu1.ch2"),
            ("ign", "relay1.3"),
        ])
    );
    // A profile the bench does not name gets the common wires only.
    assert_eq!(
        pairs("rig_a"),
        owned(&[("probe", "t32"), ("uart", "con1"), ("bus", "can1")])
    );
}

/// A wire written twice stays twice (`resolve_wiring` reports it), and two tables for one
/// profile are both read, in file order.
#[test]
fn nothing_overrides_and_nothing_is_dropped() {
    let bench = Bench {
        name: name("desk"),
        devices: Vec::new(),
        wiring: vec![wire("main", "psu1")],
        dut_wiring: vec![
            DutWiring {
                dut: name("board"),
                wires: vec![wire("main", "psu2")],
            },
            DutWiring {
                dut: name("other"),
                wires: vec![wire("ign", "relay9")],
            },
            DutWiring {
                dut: name("board"),
                wires: vec![wire("ign", "relay1")],
            },
        ],
    };
    assert_eq!(
        wires_for(&bench, &name("board")),
        [
            wire("main", "psu1"),
            wire("main", "psu2"),
            wire("ign", "relay1")
        ]
    );
}
