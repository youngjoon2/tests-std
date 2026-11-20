//! A bench file (`*.bench.toml`): the device instances of one desk and the wiring of roles to
//! them, common and per DUT profile (design 2, design 14).

use hbs_schema::{Decoded, Name, Spanned, Tree, TreeTable, TypeName};

use crate::read;

/// One bench file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bench {
    pub name: Name,
    /// `[device.<name>]`, in file order.
    pub devices: Vec<Device>,
    /// `[wiring]`: the wires every DUT profile shares, in file order.
    pub wiring: Vec<Wire>,
    /// `[dut.<profile>.wiring]`, in file order.
    pub dut_wiring: Vec<DutWiring>,
}

/// One device instance of a bench.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub name: Name,
    /// The driver id as written (`rigol.dp800`). Whether a pack declares it is the registry's
    /// question.
    pub driver: Spanned<TypeName>,
    pub address: Spanned<Address>,
    /// The station number of an instance on a shared bus. `None` when not written.
    pub unit: Option<u32>,
    /// `expect`: identity clues the device should report, in file order, as written.
    pub expect: Vec<(Name, String)>,
    /// `settings` as written: checked against the driver's settings schema when the device
    /// opens (contract 32), never here.
    pub settings: Option<TreeTable>,
}

/// A device address: the transport and the rest as written (`tcp:192.0.2.10:5555` is
/// transport `tcp`, rest `192.0.2.10:5555`). The form of the rest per transport is contract
/// 32's; it is not read here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub transport: Name,
    pub rest: String,
}

/// One wire: a role to `instance[.endpoint][.channel]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wire {
    pub role: Name,
    pub target: Spanned<WireTarget>,
}

/// The target of a wire: the device and zero, one or two more segments, as written (`ch1`,
/// `2`). Which segment is an endpoint and which a channel is decided by
/// [`resolve_wiring`](crate::resolve_wiring) against what the opened device reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireTarget {
    pub device: Name,
    pub rest: Vec<String>,
}

/// The wires of one DUT profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutWiring {
    pub dut: Name,
    pub wires: Vec<Wire>,
}

/// Decodes the tree of a `*.bench.toml`. `expected_name` is the file name without
/// `.bench.toml`, or `None` when the caller does not check the name rule.
///
/// Stage stub: one finding `not-in-this-stage` on the root table, no value. The wave package
/// of `hbs_bench` gives the body (`hbs_bench.md`).
pub fn decode_bench(tree: &Tree, expected_name: Option<&str>) -> Decoded<Bench> {
    let _ = expected_name;
    read::not_in_this_stage(tree.root.range, "bench")
}

/// The wires of profile `dut`: the common wires of `[wiring]`, then the wires of
/// `[dut.<dut>.wiring]`, each in file order. A wire written in both places is in the list
/// twice: [`resolve_wiring`](crate::resolve_wiring) reports it, nothing here overrides.
pub fn wires_for(bench: &Bench, dut: &Name) -> Vec<Wire> {
    let mut wires = bench.wiring.clone();
    for profile in bench
        .dut_wiring
        .iter()
        .filter(|profile| profile.dut == *dut)
    {
        wires.extend(profile.wires.iter().cloned());
    }
    wires
}
