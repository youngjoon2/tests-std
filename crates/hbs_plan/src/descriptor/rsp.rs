//! The host's binding check of an RSP virtual target (contract change REV-DBG-C, ADR 0068;
//! `hbs_bench.md` 36.3): the selected type, the `given` texts read with their declared types,
//! the names of `order` against the type's verbs and safe positions. Every finding is
//! `template-type` (binding) at the token or table it is about.

use hbs_bench::descriptor::{DescriptorKind, rsp::RspPeer};
use hbs_catalog::{DeviceType, SafeDecl};
use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Name, Severity, Spanned, TreeKind, TypeId,
    UnitTable, Value,
};
use hbs_text::ByteRange;

/// The one type an RSP virtual target answers (`conformance.md`, "RSP virtual target"): its
/// run states and safe positions are those of `debugger@1`.
const DEBUGGER: &str = "debugger@1";

/// The `given` values of an RSP virtual target read with their declared types: the open
/// inputs and the call inputs the conformance session puts first (`conformance.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RspBinding {
    /// `given.settings`, read with the peer's setting schemas, in file order.
    pub settings: Vec<(Name, Value)>,
    /// `given.target`, read with the peer's target schemas, in file order.
    pub target: Vec<(Name, Value)>,
    /// `given.inputs`, read with the parameter types of the selected type, in file order.
    pub inputs: Vec<GivenValue>,
}

/// One call input of `given.inputs` with its typed value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GivenValue {
    pub member: Name,
    pub parameter: Name,
    pub value: Value,
}

/// The binding check of 36.3 for a decoded RSP peer of a driver that implements `types` and
/// provides `groups`. With any finding there is no value.
pub fn validate_rsp_peer(
    peer: &RspPeer,
    types: &[DeviceType],
    groups: &[Name],
    units: &UnitTable,
) -> Decoded<RspBinding> {
    let mut check = Check {
        diagnostics: Vec::new(),
    };
    let value = check.peer(peer, types, groups, units);
    check.diagnostics.sort_by(|left, right| {
        (left.range.start, left.range.end).cmp(&(right.range.start, right.range.end))
    });
    Decoded {
        value: if check.diagnostics.is_empty() {
            value
        } else {
            None
        },
        diagnostics: check.diagnostics,
    }
}

struct Check {
    diagnostics: Vec<Diagnostic>,
}

impl Check {
    fn bad(&mut self, range: ByteRange, message: hbs_schema::language::LocalizedText) {
        let kind = DescriptorKind::TemplateType;
        self.diagnostics.push(Diagnostic {
            translation: Some((
                hbs_schema::language::Language::Korean,
                message.korean.into(),
            )),
            severity: Severity::Error,
            layer: kind.layer(),
            kind: DiagnosticKind(kind.as_str()),
            range,
            message: message.english,
            data: DiagnosticData::None,
        });
    }

    fn peer(
        &mut self,
        peer: &RspPeer,
        types: &[DeviceType],
        groups: &[Name],
        units: &UnitTable,
    ) -> Option<RspBinding> {
        let [kind] = types else {
            self.bad(
                peer.framing,
                hbs_schema::human_text!(
                    "an RSP virtual target answers a driver that implements debugger@1 alone",
                    "RSP 가상 타깃은 debugger@1 하나만 구현하는 드라이버에 답한다"
                ),
            );
            return None;
        };
        if TypeId::parse(DEBUGGER).is_none_or(|debugger| kind.id != debugger) {
            self.bad(
                peer.framing,
                hbs_schema::human_text!(
                    "an RSP virtual target answers a driver that implements debugger@1 alone, not {}",
                    "RSP 가상 타깃은 debugger@1 하나만 구현하는 드라이버에 답한다. 받지 않는 타입: {}",
                    kind.id
                ),
            );
            return None;
        }
        let provided = |group: Option<&Name>| group.is_none_or(|group| groups.contains(group));
        let settings = self.settings(&peer.given.settings, &peer.settings, units);
        let target = self.settings(&peer.given.target, &peer.target, units);
        let mut inputs = Vec::new();
        for input in &peer.given.inputs {
            let params = kind
                .verbs
                .iter()
                .find(|verb| verb.name == input.member && provided(verb.group.as_ref()))
                .map(|verb| &verb.params)
                .or_else(|| {
                    kind.readings
                        .iter()
                        .find(|reading| {
                            reading.name == input.member && provided(reading.group.as_ref())
                        })
                        .map(|reading| &reading.params)
                });
            let Some(param) =
                params.and_then(|params| params.iter().find(|param| param.name == input.parameter))
            else {
                self.bad(
                    input.range,
                    hbs_schema::human_text!(
                        "{}.{} is not a parameter of a provided verb or reading of {}",
                        "{}.{} 인자는 {}의 제공 동작이나 읽기의 매개변수가 아니다",
                        input.member.as_str(),
                        input.parameter.as_str(),
                        kind.id
                    ),
                );
                continue;
            };
            match hbs_catalog::read_typed_value(
                &TreeKind::Text(input.value.value.clone()),
                &param.value_type,
                units,
            ) {
                Ok(value) => inputs.push(GivenValue {
                    member: input.member.clone(),
                    parameter: input.parameter.clone(),
                    value,
                }),
                Err(fault) => self.bad(
                    input.value.range,
                    hbs_schema::human_text!(
                        "the given input is not a value of its parameter's type: {}",
                        "적합성 입력이 매개변수 타입의 값이 아니다: {}",
                        fault.as_str()
                    ),
                ),
            }
        }
        let verbs = kind
            .verbs
            .iter()
            .filter(|verb| provided(verb.group.as_ref()))
            .map(|verb| &verb.name)
            .collect::<Vec<_>>();
        self.verbs(&peer.order.declarations, &verbs, kind);
        if verbs.iter().any(|verb| {
            !peer
                .order
                .declarations
                .iter()
                .any(|name| &&name.value == verb)
        }) {
            self.bad(
                peer.order.declarations_range,
                hbs_schema::human_text!(
                    "the order leaves out a provided verb of {}",
                    "차례에 {}의 제공 동작이 빠졌다",
                    kind.id
                ),
            );
        }
        let positions = match &kind.safe {
            SafeDecl::ByRole { positions, .. } => positions
                .iter()
                .filter(|position| position.reach.is_some())
                .map(|position| &position.word)
                .collect::<Vec<_>>(),
            SafeDecl::Fixed(_) | SafeDecl::None => Vec::new(),
        };
        if positions.iter().any(|position| {
            !peer
                .order
                .prime
                .iter()
                .any(|(key, _)| &&key.value == position)
        }) {
            self.bad(
                peer.order.prime_range,
                hbs_schema::human_text!(
                    "prime leaves out a safe position with a verb of {}",
                    "prime에 {}의 동작 있는 안전 위치가 빠졌다",
                    kind.id
                ),
            );
        }
        for (position, names) in &peer.order.prime {
            if !positions.contains(&&position.value) {
                self.bad(
                    position.range,
                    hbs_schema::human_text!(
                        "{} is not a safe position with a verb of {}",
                        "{} 위치는 {}의 동작 있는 안전 위치가 아니다",
                        position.value.as_str(),
                        kind.id
                    ),
                );
            }
            self.verbs(names, &verbs, kind);
        }
        Some(RspBinding {
            settings,
            target,
            inputs,
        })
    }

    fn verbs(&mut self, names: &[Spanned<Name>], verbs: &[&Name], kind: &DeviceType) {
        for name in names {
            if !verbs.contains(&&name.value) {
                self.bad(
                    name.range,
                    hbs_schema::human_text!(
                        "{} is not a provided verb of {}",
                        "{} 동작은 {}의 제공 동작이 아니다",
                        name.value.as_str(),
                        kind.id
                    ),
                );
            }
        }
    }

    /// The given texts of settings or target keys read with the peer's schema of each key, as a
    /// schema's `default` is read (32.2, `hbs_catalog::read_setting_value`).
    fn settings(
        &mut self,
        given: &[(Spanned<Name>, Spanned<String>)],
        schemas: &[hbs_bench::ParamSchema],
        units: &UnitTable,
    ) -> Vec<(Name, Value)> {
        let mut values = Vec::new();
        for (key, text) in given {
            let Some(schema) = schemas.iter().find(|schema| schema.name == key.value) else {
                self.bad(
                    key.range,
                    hbs_schema::human_text!(
                        "{} has no declared schema",
                        "{}에 선언한 스키마가 없다",
                        key.value.as_str()
                    ),
                );
                continue;
            };
            let read = hbs_catalog::read_type_word(&schema.type_word.value, units).and_then(
                |value_type| {
                    hbs_catalog::read_setting_value(
                        &TreeKind::Text(text.value.clone()),
                        &value_type,
                        units,
                    )
                },
            );
            match read {
                Ok(value) => values.push((key.value.clone(), value)),
                Err(fault) => self.bad(
                    text.range,
                    hbs_schema::human_text!(
                        "the given value of {} is not a value of its schema: {}",
                        "{}의 적합성 값이 스키마의 값이 아니다: {}",
                        key.value.as_str(),
                        fault.as_str()
                    ),
                ),
            }
        }
        values
    }
}
