//! The RSP virtual target of an executable driver's conformance peer (contract change
//! REV-DBG-C, ADR 0068; `hbs_bench.md` 36): a `[driver.test_peer]` table whose
//! `framing.kind` is the word `rsp`. It is not a byte descriptor: it has no templates and no
//! `[sim]`. It declares the open inputs the conformance session gives the driver, the order of
//! the calls a stateful target needs, and the virtual target's initial state, which the
//! conformance peer of `hbs_link` answers the GDB Remote Serial Protocol from and the
//! independent twin is given too.
//!
//! The types are real. The decoder is a skeleton: it answers the one finding
//! `not-in-this-stage` with the range of the given table and no value, until package
//! REV-DBG-N fills it and removes the marker.

use hbs_schema::{Decoded, Name, Spanned, Tree, UnitTable};
use hbs_text::ByteRange;

use super::{DescriptorKind, diagnostic};
use crate::ParamSchema;

/// The word of `framing.kind` that makes a `[driver.test_peer]` table an RSP virtual target.
pub const RSP_FRAMING: &str = "rsp";
/// At most this many memory blocks in `virtual_target.memory`.
pub const MAX_MEMORY_BLOCKS: usize = 16;
/// At most this many bytes in one memory block.
pub const MAX_BLOCK_BYTES: usize = 4096;
/// At most this many registers in `virtual_target.registers`.
pub const MAX_REGISTERS: usize = 64;
/// At most this many names in `order.declarations` and in each list of `order.prime`.
pub const MAX_ORDER: usize = 64;
/// At most this many explicit inputs in `given.inputs`.
pub const MAX_GIVEN_INPUTS: usize = 256;

/// One decoded `[driver.test_peer]` table with `framing = { kind = "rsp" }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RspPeer {
    /// The whole `test_peer` table.
    pub range: ByteRange,
    /// The `framing` table; its only key is `kind = "rsp"`.
    pub framing: ByteRange,
    /// `identify = "none"`, the only value an RSP peer takes.
    pub identify: ByteRange,
    /// `settings.<key>`: the same schemas as the driver's `[driver.settings]` (the host checks
    /// that they are equal, as for every `test_peer`).
    pub settings: Vec<ParamSchema>,
    /// `target.<key>`: the same schemas as the driver's `[driver.target]`.
    pub target: Vec<ParamSchema>,
    /// `[given]`: the explicit open inputs and call inputs of the conformance session.
    pub given: Given,
    /// `[order]`: the order of the calls of `declarations` and of the safety priming.
    pub order: CallOrder,
    /// `[virtual_target]`: the virtual target's initial state.
    pub virtual_target: VirtualTarget,
}

/// `[driver.test_peer.given]`. Every value is a text in the grammar of a schema's `default`
/// (`hbs_bench.md` 32.2), read with the declared type of its setting or parameter by the
/// host's binding check; this crate keeps the text and its range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    pub range: ByteRange,
    /// `settings = { <key> = "<value>" }`: the values of declared settings the session opens
    /// the driver with, before the selection rule of `conformance.md` 7.
    pub settings: Vec<(Spanned<Name>, Spanned<String>)>,
    /// `target = { <key> = "<value>" }`: the same for declared target keys.
    pub target: Vec<(Spanned<Name>, Spanned<String>)>,
    /// `inputs = { "<member>.<parameter>" = "<value>" }`, in file order.
    pub inputs: Vec<GivenInput>,
}

/// One explicit call input: a parameter of a declared verb or reading of the selected type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GivenInput {
    /// The whole key `"<member>.<parameter>"`.
    pub range: ByteRange,
    pub member: Name,
    pub parameter: Name,
    pub value: Spanned<String>,
}

/// `[driver.test_peer.order]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallOrder {
    pub range: ByteRange,
    /// `declarations = [...]`: declared verbs of the selected type in the order `declarations`
    /// invokes them. A name may repeat; every verb of the capability appears at least once.
    pub declarations: Vec<Spanned<Name>>,
    /// `prime = { <safe position> = [...] }`: for each declared safe position with a verb,
    /// the verbs that bring the virtual target away from it before a safety vector, in order.
    pub prime: Vec<(Spanned<Name>, Vec<Spanned<Name>>)>,
}

/// `[driver.test_peer.virtual_target]`. The virtual target is little-endian and byte
/// addressed; its numbers are invented values of a test target, never a device's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtualTarget {
    pub range: ByteRange,
    /// `memory = [{ first, bytes, writable }]`, in file order, not overlapping.
    pub memory: Vec<MemoryBlock>,
    /// `registers = [{ number, bytes, value, writable, expedite }]`, in file order.
    pub registers: Vec<VirtualRegister>,
    /// `breakpoint = { kind, size }`: the one kind of `Z`/`z` packet the target takes.
    pub breakpoint: Option<VirtualBreakpoint>,
    /// `reset = "<server>"`: the server whose fixed reset monitor commands the target takes.
    pub reset: Option<Spanned<ResetServer>>,
}

/// One block of target memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryBlock {
    pub range: ByteRange,
    /// The address of the first byte.
    pub first: Spanned<u64>,
    /// `bytes = "01 02 …"`: two hexadecimal digits a byte, separated by one space.
    pub bytes: Spanned<Vec<u8>>,
    /// Whether an `M` packet may write it.
    pub writable: Spanned<bool>,
}

/// One target register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtualRegister {
    pub range: ByteRange,
    /// The RSP register number.
    pub number: Spanned<u16>,
    /// 1, 2, 4 or 8.
    pub bytes: Spanned<u8>,
    /// The initial value; it fits in `bytes`.
    pub value: Spanned<u64>,
    /// Whether a `P` packet may write it.
    pub writable: Spanned<bool>,
    /// Whether the target's stop replies carry it (`T` form).
    pub expedite: Spanned<bool>,
}

/// The breakpoint kind the target takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtualBreakpoint {
    pub range: ByteRange,
    pub kind: Spanned<BreakpointKind>,
    /// The `kind` field of a `Z`/`z` packet the target takes (1 to 8).
    pub size: Spanned<u8>,
}

/// `software` (`Z0`) or `hardware` (`Z1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakpointKind {
    Software,
    Hardware,
}

/// The GDB servers whose fixed reset monitor commands the virtual target takes. The same
/// closed list as the driver's target layout (`hbs_driver_gdb.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResetServer {
    OpenOcd,
    PyOcd,
    JLink,
}

/// Decodes a `[driver.test_peer]` table whose `framing.kind` is [`RSP_FRAMING`]. No type
/// lookup and no file read: the host's binding check reads the `given` texts with the declared
/// types and checks the names of `order` against the selected type. Skeleton: the finding
/// `not-in-this-stage` with the range of the table and no value.
pub fn decode_rsp_peer(tree: &Tree, units: &UnitTable) -> Decoded<RspPeer> {
    let _ = units;
    Decoded {
        value: None,
        diagnostics: vec![diagnostic(
            DescriptorKind::NotInThisStage,
            tree.root.range,
            "the RSP virtual target of a conformance peer is not read in this stage",
        )],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::TreeTable;

    /// The decoder is a skeleton: it answers `not-in-this-stage` at the table and no value.
    /// Catches a skeleton that gives a peer nobody read (a made up virtual target would let a
    /// conformance run pass on state the pack never declared); package REV-DBG-N replaces this
    /// test with the cases of `fixtures/s14/debugger/peer-decode.cases`.
    #[test]
    fn the_rsp_peer_decoder_is_a_skeleton() {
        let range = ByteRange { start: 7, end: 42 };
        let tree = Tree {
            root: TreeTable {
                range,
                entries: Vec::new(),
            },
        };
        let decoded = decode_rsp_peer(&tree, &UnitTable::product());
        assert_eq!(decoded.value, None);
        assert_eq!(decoded.diagnostics.len(), 1);
        assert_eq!(decoded.diagnostics[0].kind.0, "not-in-this-stage");
        assert_eq!(decoded.diagnostics[0].range, range);
    }
}
