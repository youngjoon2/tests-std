//! The RSP virtual target of an executable driver's conformance peer (contract change
//! REV-DBG-C, ADR 0068; `hbs_bench.md` 36): a `[driver.test_peer]` table whose
//! `framing.kind` is the word `rsp`. It is not a byte descriptor: it has no templates and no
//! `[sim]`. It declares the open inputs the conformance session gives the driver, the order of
//! the calls a stateful target needs, and the virtual target's initial state, which the
//! conformance peer of `hbs_link` answers the GDB Remote Serial Protocol from and the
//! independent twin is given too.
//!
//! The decoder reads the keys and forms of 36.2 and gives their structure findings. It knows no
//! type and reads no file: the host's binding check (`hbs_plan`, 36.3) reads the `given` texts
//! with the declared types and checks the names of `order` against the selected type.

use hbs_schema::{
    Decoded, Diagnostic, Name, Spanned, Tree, TreeEntry, TreeKind, TreeTable, TreeValue, UnitTable,
    human_text, language::LocalizedText,
};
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
    /// The `given` table; the whole `test_peer` table when it has no `given`.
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
    /// The array `declarations` itself (brackets included): where a finding about the whole
    /// order stands (36.3, a verb of the capability missing from it).
    pub declarations_range: ByteRange,
    /// `prime = { <safe position> = [...] }`: for each declared safe position with a verb,
    /// the verbs that bring the virtual target away from it before a safety vector, in order.
    pub prime: Vec<(Spanned<Name>, Vec<Spanned<Name>>)>,
    /// The table `prime` itself: where a finding about a missing position stands (36.3).
    pub prime_range: ByteRange,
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

/// The keys of the `test_peer` table (36.2) and of its tables.
const ROOT: &[&str] = &[
    "framing",
    "identify",
    "order",
    "virtual_target",
    "settings",
    "target",
    "given",
];
const ROOT_REQUIRED: &[&str] = &["framing", "identify", "order", "virtual_target"];
/// The keys of a byte descriptor (32): an RSP peer has no templates and no `[sim]`.
const ROOT_CONFLICT: &[&str] = &[
    "channels",
    "transport",
    "open_effects",
    "open",
    "verb",
    "reading",
    "safe",
    "kick",
    "health",
    "stream",
    "sim",
    "template_status",
];
const FRAMING_CONFLICT: &[&str] = &[
    "reply_timeout",
    "terminator",
    "command_interval",
    "opc",
    "error_drain",
    "checksum",
];

/// Decodes a `[driver.test_peer]` table whose `framing.kind` is [`RSP_FRAMING`] (36.2). No
/// type lookup and no file read. Findings are in the order of their ranges; with any finding
/// there is no value.
pub fn decode_rsp_peer(tree: &Tree, units: &UnitTable) -> Decoded<RspPeer> {
    let mut reader = Reader {
        units,
        diagnostics: Vec::new(),
    };
    let value = reader.peer(&tree.root);
    reader.diagnostics.sort_by(|left, right| {
        (left.range.start, left.range.end, left.kind.0).cmp(&(
            right.range.start,
            right.range.end,
            right.kind.0,
        ))
    });
    Decoded {
        value: if reader.diagnostics.is_empty() {
            value
        } else {
            None
        },
        diagnostics: reader.diagnostics,
    }
}

/// The bytes of a `memory[n].bytes` text: two hexadecimal digits a byte (either case), one
/// space between them, no space before or after (the form of a vector's `bytes`,
/// `conformance.md` 4). `None` for any other form, the empty text included.
pub fn block_bytes(text: &str) -> Option<Vec<u8>> {
    if text.is_empty() {
        return None;
    }
    text.split(' ')
        .map(|pair| {
            (pair.len() == 2 && pair.bytes().all(|byte| byte.is_ascii_hexdigit()))
                .then(|| u8::from_str_radix(pair, 16).ok())
                .flatten()
        })
        .collect()
}

struct Reader<'a> {
    units: &'a UnitTable,
    diagnostics: Vec<Diagnostic>,
}

impl Reader<'_> {
    fn add(&mut self, kind: DescriptorKind, range: ByteRange, text: LocalizedText) {
        self.diagnostics.push(diagnostic(kind, range, text));
    }

    /// `key-unknown` for a key outside `allowed` and `conflicting`, `key-conflict` for a key
    /// in `conflicting` (both at the key), `key-missing` at the table for a missing required.
    fn keys(
        &mut self,
        table: &TreeTable,
        allowed: &[&str],
        conflicting: &[&str],
        required: &[&str],
    ) {
        for entry in &table.entries {
            if conflicting.contains(&entry.key.as_str()) {
                self.add(
                    DescriptorKind::KeyConflict,
                    entry.key_range,
                    human_text!(
                        "an RSP virtual target has no {}",
                        "RSP 가상 타깃에는 없는 키: `{}`",
                        entry.key
                    ),
                );
            } else if !allowed.contains(&entry.key.as_str()) {
                self.add(
                    DescriptorKind::KeyUnknown,
                    entry.key_range,
                    human_text!("unknown key: {}", "모르는 키: `{}`", entry.key),
                );
            }
        }
        for key in required {
            if table.get(key).is_none() {
                self.add(
                    DescriptorKind::KeyMissing,
                    table.range,
                    human_text!("missing key: {key}", "키 없음: `{key}`"),
                );
            }
        }
    }

    fn table<'t>(&mut self, value: &'t TreeValue) -> Option<&'t TreeTable> {
        match &value.kind {
            TreeKind::Table(table) => Some(table),
            _ => {
                self.add(
                    DescriptorKind::ValueType,
                    value.range,
                    human_text!("expected table", "표 필요"),
                );
                None
            }
        }
    }

    fn text<'t>(&mut self, value: &'t TreeValue) -> Option<&'t str> {
        match &value.kind {
            TreeKind::Text(text) => Some(text),
            _ => {
                self.add(
                    DescriptorKind::ValueType,
                    value.range,
                    human_text!("expected text", "글 필요"),
                );
                None
            }
        }
    }

    fn bool(&mut self, value: &TreeValue) -> Option<Spanned<bool>> {
        match value.kind {
            TreeKind::Bool(flag) => Some(Spanned {
                value: flag,
                range: value.range,
            }),
            _ => {
                self.add(
                    DescriptorKind::ValueType,
                    value.range,
                    human_text!("expected bool", "참·거짓 값 필요"),
                );
                None
            }
        }
    }

    /// A TOML integer within `low..=high`: `value-type` for another kind, `value-out-of-range`
    /// outside.
    fn integer(&mut self, value: &TreeValue, low: i128, high: i128) -> Option<i128> {
        let TreeKind::Integer(number) = value.kind else {
            self.add(
                DescriptorKind::ValueType,
                value.range,
                human_text!("expected integer", "정수 필요"),
            );
            return None;
        };
        if !(low..=high).contains(&number) {
            self.add(
                DescriptorKind::ValueOutOfRange,
                value.range,
                human_text!(
                    "integer outside {low}..={high}",
                    "정수가 {low}..={high} 범위 밖임"
                ),
            );
            return None;
        }
        Some(number)
    }

    /// An array of `low..=high` items: `value-type` for another kind, `value-out-of-range` for
    /// another count (the items are still read).
    fn array<'t>(
        &mut self,
        value: &'t TreeValue,
        high: usize,
        low: usize,
    ) -> Option<&'t [TreeValue]> {
        let TreeKind::Array(items) = &value.kind else {
            self.add(
                DescriptorKind::ValueType,
                value.range,
                human_text!("expected array", "배열 필요"),
            );
            return None;
        };
        if !(low..=high).contains(&items.len()) {
            self.add(
                DescriptorKind::ValueOutOfRange,
                value.range,
                human_text!(
                    "expected {low} to {high} items",
                    "항목 {low}..{high}개 필요"
                ),
            );
        }
        Some(items)
    }

    fn name_value(&mut self, value: &TreeValue) -> Option<Spanned<Name>> {
        let text = self.text(value)?;
        match Name::new(text) {
            Some(name) => Some(Spanned {
                value: name,
                range: value.range,
            }),
            None => {
                self.add(
                    DescriptorKind::ValueType,
                    value.range,
                    human_text!("expected one Name", "이름 하나의 꼴 필요"),
                );
                None
            }
        }
    }

    fn names(&mut self, value: &TreeValue, low: usize) -> (Vec<Spanned<Name>>, bool) {
        let Some(items) = self.array(value, MAX_ORDER, low) else {
            return (Vec::new(), false);
        };
        let mut whole = true;
        let mut names = Vec::new();
        for item in items {
            match self.name_value(item) {
                Some(name) => names.push(name),
                None => whole = false,
            }
        }
        (names, whole)
    }

    fn peer(&mut self, table: &TreeTable) -> Option<RspPeer> {
        self.keys(table, ROOT, ROOT_CONFLICT, ROOT_REQUIRED);
        let framing = table
            .get("framing")
            .and_then(|entry| self.framing(&entry.value));
        let identify = table.get("identify").and_then(|entry| self.identify(entry));
        let settings =
            super::decode::param_schemas(table.get("settings"), self.units, &mut self.diagnostics);
        let target =
            super::decode::param_schemas(table.get("target"), self.units, &mut self.diagnostics);
        let given = match table.get("given") {
            Some(entry) => self.given(&entry.value, &settings, &target),
            None => Some(Given {
                range: table.range,
                settings: Vec::new(),
                target: Vec::new(),
                inputs: Vec::new(),
            }),
        };
        let order = table
            .get("order")
            .and_then(|entry| self.order(&entry.value));
        let virtual_target = table
            .get("virtual_target")
            .and_then(|entry| self.virtual_target(&entry.value));
        Some(RspPeer {
            range: table.range,
            framing: framing?,
            identify: identify?,
            settings,
            target,
            given: given?,
            order: order?,
            virtual_target: virtual_target?,
        })
    }

    fn framing(&mut self, value: &TreeValue) -> Option<ByteRange> {
        let table = self.table(value)?;
        self.keys(table, &["kind"], FRAMING_CONFLICT, &["kind"]);
        let kind = table.get("kind")?;
        if self.text(&kind.value)? != RSP_FRAMING {
            self.add(
                DescriptorKind::WordUnknown,
                kind.value.range,
                human_text!(
                    "an RSP virtual target has framing kind rsp",
                    "RSP 가상 타깃의 프레이밍 종류는 `rsp` 하나뿐임"
                ),
            );
            return None;
        }
        Some(table.range)
    }

    fn identify(&mut self, entry: &TreeEntry) -> Option<ByteRange> {
        match &entry.value.kind {
            TreeKind::Text(text) if text == "none" => Some(entry.value.range),
            TreeKind::Text(_) => {
                self.add(
                    DescriptorKind::WordUnknown,
                    entry.value.range,
                    human_text!(
                        "an RSP virtual target takes identify none only",
                        "RSP 가상 타깃의 `identify` 키는 `none`만 받음"
                    ),
                );
                None
            }
            TreeKind::Table(_) => {
                self.add(
                    DescriptorKind::KeyConflict,
                    entry.key_range,
                    human_text!(
                        "an RSP virtual target has no identification query",
                        "RSP 가상 타깃에는 신원 질의가 없음"
                    ),
                );
                None
            }
            _ => {
                self.add(
                    DescriptorKind::ValueType,
                    entry.value.range,
                    human_text!("expected text", "글 필요"),
                );
                None
            }
        }
    }

    fn given(
        &mut self,
        value: &TreeValue,
        settings: &[ParamSchema],
        target: &[ParamSchema],
    ) -> Option<Given> {
        let table = self.table(value)?;
        self.keys(table, &["settings", "target", "inputs"], &[], &[]);
        let mut whole = true;
        let mut given = Given {
            range: table.range,
            settings: Vec::new(),
            target: Vec::new(),
            inputs: Vec::new(),
        };
        for (key, schemas) in [("settings", settings), ("target", target)] {
            let Some(entry) = table.get(key) else {
                continue;
            };
            let Some(values) = self.table(&entry.value) else {
                whole = false;
                continue;
            };
            for item in &values.entries {
                let Some(schema) = schemas
                    .iter()
                    .find(|schema| schema.name.as_str() == item.key)
                else {
                    self.add(
                        DescriptorKind::KeyUnknown,
                        item.key_range,
                        human_text!(
                            "{key}.{} is not declared in the peer's {key}",
                            "적합성 상대의 `{key}` 표에 선언되지 않은 키: `{key}.{}`",
                            item.key
                        ),
                    );
                    whole = false;
                    continue;
                };
                let Some(text) = self.text(&item.value) else {
                    whole = false;
                    continue;
                };
                let pair = (
                    Spanned {
                        value: schema.name.clone(),
                        range: item.key_range,
                    },
                    Spanned {
                        value: text.to_owned(),
                        range: item.value.range,
                    },
                );
                if key == "settings" {
                    given.settings.push(pair);
                } else {
                    given.target.push(pair);
                }
            }
        }
        if let Some(entry) = table.get("inputs") {
            match self.table(&entry.value) {
                None => whole = false,
                Some(inputs) => {
                    if inputs.entries.len() > MAX_GIVEN_INPUTS {
                        self.add(
                            DescriptorKind::ValueOutOfRange,
                            entry.value.range,
                            human_text!("more than 256 given inputs", "주어진 입력이 256개를 넘음"),
                        );
                        whole = false;
                    }
                    for item in &inputs.entries {
                        let parts = item.key.split('.').collect::<Vec<_>>();
                        let names = match parts.as_slice() {
                            [member, parameter] => Name::new(member).zip(Name::new(parameter)),
                            _ => None,
                        };
                        let Some((member, parameter)) = names else {
                            self.add(
                                DescriptorKind::KeyUnknown,
                                item.key_range,
                                human_text!(
                                    "a given input is \"<member>.<parameter>\"",
                                    "주어진 입력의 키는 `<member>.<parameter>` 꼴이어야 함"
                                ),
                            );
                            whole = false;
                            continue;
                        };
                        let Some(text) = self.text(&item.value) else {
                            whole = false;
                            continue;
                        };
                        given.inputs.push(GivenInput {
                            range: item.key_range,
                            member,
                            parameter,
                            value: Spanned {
                                value: text.to_owned(),
                                range: item.value.range,
                            },
                        });
                    }
                }
            }
        }
        whole.then_some(given)
    }

    fn order(&mut self, value: &TreeValue) -> Option<CallOrder> {
        let table = self.table(value)?;
        self.keys(
            table,
            &["declarations", "prime"],
            &[],
            &["declarations", "prime"],
        );
        let mut whole = true;
        let declarations = table.get("declarations").map(|entry| {
            let (names, complete) = self.names(&entry.value, 1);
            whole &= complete;
            (names, entry.value.range)
        });
        let prime = table.get("prime").and_then(|entry| {
            let positions = self.table(&entry.value)?;
            let mut prime = Vec::new();
            for item in &positions.entries {
                let Some(position) = Name::new(&item.key) else {
                    self.add(
                        DescriptorKind::ValueType,
                        item.key_range,
                        human_text!("expected one Name", "이름 하나의 꼴 필요"),
                    );
                    whole = false;
                    continue;
                };
                let (names, complete) = self.names(&item.value, 0);
                whole &= complete;
                prime.push((
                    Spanned {
                        value: position,
                        range: item.key_range,
                    },
                    names,
                ));
            }
            Some((prime, entry.value.range))
        });
        let (declarations, declarations_range) = declarations?;
        let (prime, prime_range) = prime?;
        whole.then_some(CallOrder {
            range: table.range,
            declarations,
            declarations_range,
            prime,
            prime_range,
        })
    }

    fn virtual_target(&mut self, value: &TreeValue) -> Option<VirtualTarget> {
        let table = self.table(value)?;
        self.keys(
            table,
            &["memory", "registers", "breakpoint", "reset"],
            &[],
            &["memory", "registers"],
        );
        let memory = table
            .get("memory")
            .and_then(|entry| self.memory(&entry.value));
        let registers = table
            .get("registers")
            .and_then(|entry| self.registers(&entry.value));
        let breakpoint = match table.get("breakpoint") {
            Some(entry) => Some(self.breakpoint(&entry.value)?),
            None => None,
        };
        let reset = match table.get("reset") {
            Some(entry) => {
                let server = match self.text(&entry.value)? {
                    "openocd" => ResetServer::OpenOcd,
                    "pyocd" => ResetServer::PyOcd,
                    "jlink" => ResetServer::JLink,
                    _ => {
                        self.add(
                            DescriptorKind::WordUnknown,
                            entry.value.range,
                            human_text!(
                                "reset is openocd, pyocd or jlink",
                                "`reset` 값은 `openocd`, `pyocd`, `jlink` 가운데 하나여야 함"
                            ),
                        );
                        return None;
                    }
                };
                Some(Spanned {
                    value: server,
                    range: entry.value.range,
                })
            }
            None => None,
        };
        Some(VirtualTarget {
            range: table.range,
            memory: memory?,
            registers: registers?,
            breakpoint,
            reset,
        })
    }

    fn memory(&mut self, value: &TreeValue) -> Option<Vec<MemoryBlock>> {
        let items = self.array(value, MAX_MEMORY_BLOCKS, 0)?;
        let mut whole = items.len() <= MAX_MEMORY_BLOCKS;
        let mut blocks: Vec<MemoryBlock> = Vec::new();
        for item in items {
            let Some(table) = self.table(item) else {
                whole = false;
                continue;
            };
            self.keys(
                table,
                &["first", "bytes", "writable"],
                &[],
                &["first", "bytes", "writable"],
            );
            let first = table.get("first").and_then(|entry| {
                self.integer(&entry.value, 0, i128::from(u64::MAX))
                    .and_then(|number| u64::try_from(number).ok())
                    .map(|number| Spanned {
                        value: number,
                        range: entry.value.range,
                    })
            });
            let bytes = table.get("bytes").and_then(|entry| {
                let text = self.text(&entry.value)?;
                let Some(bytes) = block_bytes(text) else {
                    self.add(
                        DescriptorKind::ValueType,
                        entry.value.range,
                        human_text!(
                            "bytes are two hexadecimal digits a byte, one space between",
                            "`bytes` 값은 바이트마다 16진수 두 자리이고 그 사이에 빈칸이 하나여야 함"
                        ),
                    );
                    return None;
                };
                if bytes.len() > MAX_BLOCK_BYTES {
                    self.add(
                        DescriptorKind::ValueOutOfRange,
                        entry.value.range,
                        human_text!(
                            "a memory block has at most 4096 bytes",
                            "메모리 블록 하나의 상한: 4096바이트"
                        ),
                    );
                    return None;
                }
                Some(Spanned {
                    value: bytes,
                    range: entry.value.range,
                })
            });
            let writable = table
                .get("writable")
                .and_then(|entry| self.bool(&entry.value));
            let (Some(first), Some(bytes), Some(writable)) = (first, bytes, writable) else {
                whole = false;
                continue;
            };
            let Some(last) = last_address(first.value, bytes.value.len()) else {
                self.add(
                    DescriptorKind::ValueOutOfRange,
                    first.range,
                    human_text!(
                        "the block's last address does not fit u64",
                        "블록의 마지막 주소가 `u64` 범위를 넘음"
                    ),
                );
                whole = false;
                continue;
            };
            if blocks.iter().any(|block| {
                last_address(block.first.value, block.bytes.value.len())
                    .is_some_and(|end| first.value <= end && block.first.value <= last)
            }) {
                self.add(
                    DescriptorKind::KeyConflict,
                    table.range,
                    human_text!(
                        "the block overlaps an earlier block",
                        "앞의 블록과 겹치는 블록"
                    ),
                );
                whole = false;
                continue;
            }
            blocks.push(MemoryBlock {
                range: table.range,
                first,
                bytes,
                writable,
            });
        }
        whole.then_some(blocks)
    }

    fn registers(&mut self, value: &TreeValue) -> Option<Vec<VirtualRegister>> {
        let items = self.array(value, MAX_REGISTERS, 0)?;
        let mut whole = items.len() <= MAX_REGISTERS;
        let mut registers: Vec<VirtualRegister> = Vec::new();
        for item in items {
            let Some(table) = self.table(item) else {
                whole = false;
                continue;
            };
            let keys = ["number", "bytes", "value", "writable", "expedite"];
            self.keys(table, &keys, &[], &keys);
            let number = table.get("number").and_then(|entry| {
                self.integer(&entry.value, 0, i128::from(u16::MAX))
                    .and_then(|number| u16::try_from(number).ok())
                    .map(|number| Spanned {
                        value: number,
                        range: entry.value.range,
                    })
            });
            let bytes = table.get("bytes").and_then(|entry| {
                let width = self.integer(&entry.value, 0, i128::MAX)?;
                if !matches!(width, 1 | 2 | 4 | 8) {
                    self.add(
                        DescriptorKind::ValueOutOfRange,
                        entry.value.range,
                        human_text!(
                            "a register has 1, 2, 4 or 8 bytes",
                            "레지스터의 바이트 수는 1, 2, 4, 8 가운데 하나여야 함"
                        ),
                    );
                    return None;
                }
                u8::try_from(width).ok().map(|width| Spanned {
                    value: width,
                    range: entry.value.range,
                })
            });
            let initial = table.get("value").and_then(|entry| {
                let high = match &bytes {
                    Some(width) => i128::from(u64::MAX >> (64 - u32::from(width.value) * 8)),
                    None => i128::from(u64::MAX),
                };
                self.integer(&entry.value, 0, high)
                    .and_then(|number| u64::try_from(number).ok())
                    .map(|number| Spanned {
                        value: number,
                        range: entry.value.range,
                    })
            });
            let writable = table
                .get("writable")
                .and_then(|entry| self.bool(&entry.value));
            let expedite = table
                .get("expedite")
                .and_then(|entry| self.bool(&entry.value));
            let (Some(number), Some(bytes), Some(initial), Some(writable), Some(expedite)) =
                (number, bytes, initial, writable, expedite)
            else {
                whole = false;
                continue;
            };
            if registers
                .iter()
                .any(|register| register.number.value == number.value)
            {
                self.add(
                    DescriptorKind::KeyConflict,
                    number.range,
                    human_text!(
                        "an earlier register has this number",
                        "앞의 레지스터가 같은 번호를 씀"
                    ),
                );
                whole = false;
                continue;
            }
            registers.push(VirtualRegister {
                range: table.range,
                number,
                bytes,
                value: initial,
                writable,
                expedite,
            });
        }
        whole.then_some(registers)
    }

    fn breakpoint(&mut self, value: &TreeValue) -> Option<VirtualBreakpoint> {
        let table = self.table(value)?;
        self.keys(table, &["kind", "size"], &[], &["kind", "size"]);
        let kind = table.get("kind").and_then(|entry| {
            let kind = match self.text(&entry.value)? {
                "software" => BreakpointKind::Software,
                "hardware" => BreakpointKind::Hardware,
                _ => {
                    self.add(
                        DescriptorKind::WordUnknown,
                        entry.value.range,
                        human_text!(
                            "breakpoint kind is software or hardware",
                            "중단점 종류는 `software`, `hardware` 가운데 하나여야 함"
                        ),
                    );
                    return None;
                }
            };
            Some(Spanned {
                value: kind,
                range: entry.value.range,
            })
        });
        let size = table.get("size").and_then(|entry| {
            self.integer(&entry.value, 1, 8)
                .and_then(|size| u8::try_from(size).ok())
                .map(|size| Spanned {
                    value: size,
                    range: entry.value.range,
                })
        });
        Some(VirtualBreakpoint {
            range: table.range,
            kind: kind?,
            size: size?,
        })
    }
}

/// The address of the last byte of `count` bytes from `first`; `None` past `u64` or for none.
fn last_address(first: u64, count: usize) -> Option<u64> {
    first.checked_add(u64::try_from(count.checked_sub(1)?).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: usize, end: usize) -> ByteRange {
        ByteRange { start, end }
    }

    fn value(kind: TreeKind, range: ByteRange) -> TreeValue {
        TreeValue { range, kind }
    }

    fn entry(key: &str, key_range: ByteRange, value: TreeValue) -> TreeEntry {
        TreeEntry {
            key: key.into(),
            key_range,
            value,
        }
    }

    /// The `bytes` form of a memory block (36.2): two hex digits a byte, one space between, no
    /// space at either end, either case. Catches a reader that takes a run of digits without
    /// spaces, a double space, a trailing space or an odd digit count as bytes.
    #[test]
    fn block_bytes_take_only_spaced_pairs_of_hex_digits() {
        assert_eq!(block_bytes("01 aB ff"), Some(vec![1, 0xab, 0xff]));
        for wrong in ["", "0102", "01  02", " 01", "01 ", "1 02", "0g", "01 2"] {
            assert_eq!(block_bytes(wrong), None, "{wrong:?}");
        }
    }

    /// A peer table written by hand: the descriptor keys and an unknown key beside a missing
    /// required table. Catches a decoder that takes a byte descriptor's `sim` as unknown rather
    /// than a conflict, misses a required key, or answers a value with a finding.
    #[test]
    fn descriptor_keys_conflict_and_missing_tables_are_found_without_a_value() {
        let framing = TreeTable {
            range: at(10, 30),
            entries: vec![entry(
                "kind",
                at(12, 16),
                value(TreeKind::Text("rsp".into()), at(19, 24)),
            )],
        };
        let tree = Tree {
            root: TreeTable {
                range: at(0, 100),
                entries: vec![
                    entry(
                        "framing",
                        at(2, 9),
                        value(TreeKind::Table(framing), at(10, 30)),
                    ),
                    entry(
                        "identify",
                        at(31, 39),
                        value(TreeKind::Text("none".into()), at(42, 48)),
                    ),
                    entry(
                        "sim",
                        at(50, 53),
                        value(
                            TreeKind::Table(TreeTable {
                                range: at(54, 60),
                                entries: Vec::new(),
                            }),
                            at(54, 60),
                        ),
                    ),
                    entry("extra", at(61, 66), value(TreeKind::Bool(true), at(69, 73))),
                ],
            },
        };
        let decoded = decode_rsp_peer(&tree, &UnitTable::product());
        assert_eq!(decoded.value, None);
        let found = decoded
            .diagnostics
            .iter()
            .map(|finding| (finding.kind.0, finding.range))
            .collect::<Vec<_>>();
        assert_eq!(
            found,
            [
                ("key-missing", at(0, 100)),
                ("key-missing", at(0, 100)),
                ("key-conflict", at(50, 53)),
                ("key-unknown", at(61, 66)),
            ]
        );
    }
}
