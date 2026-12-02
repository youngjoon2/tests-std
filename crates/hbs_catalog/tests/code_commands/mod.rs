//! The widened code command declaration (contract change P2-C, ADR 0059; `hbs_catalog.md`,
//! "넓힌 코드 명령"), row by row of its tables: the parameter words `quantity` and
//! `like:<parameter>`, the four kinds of an output, the origin `computed` and its rules, and the
//! three kinds of finding it adds, each on its range. The declarations are written here by hand
//! with a distinct range for every token, so a finding's range names the token it is on. Each
//! test names its slip.

use hbs_catalog::{
    CodeDeclaration, CodeOutput, CodeOutputKind, CodeParameter, CommandDef, CommandLookup,
    ManifestPart, PackPart, PackPlace, PackState, PartProblem, PinFit, Registry, RegistryParts,
    RegistryProblem, is_computed,
};
use hbs_schema::fixtures::{digest, name, type_name, unit};
use hbs_schema::{
    DiagnosticKind, Dimension, EffectClass, Layer, Name, Origin, Spanned, UnitTable, ValueType,
};
use hbs_text::ByteRange;

/// A token at `start`, its range as long as its text.
fn at(text: &str, start: usize) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: ByteRange {
            start,
            end: start + text.len(),
        },
    }
}

/// The id of the declarations, at 0.
const ID: &str = "lab.calc@1";

fn param(name_text: &str, word: &str, start: usize) -> CodeParameter {
    CodeParameter {
        name: name(name_text),
        declared: at(word, start),
        range: None,
        default: None,
    }
}

fn output(kind: Option<CodeOutputKind>, origin: Origin) -> CodeOutput {
    CodeOutput {
        name: name("value"),
        kind,
        origin,
        class: at("level", 900),
    }
}

fn like(followed: &str, start: usize) -> Option<CodeOutputKind> {
    Some(CodeOutputKind::Like(Spanned {
        value: name(followed),
        range: ByteRange {
            start,
            end: start + followed.len(),
        },
    }))
}

fn like_unit(followed: &str, start: usize) -> Option<CodeOutputKind> {
    Some(CodeOutputKind::LikeUnit(Spanned {
        value: name(followed),
        range: ByteRange {
            start,
            end: start + followed.len(),
        },
    }))
}

fn declaration(params: Vec<CodeParameter>, outputs: Vec<CodeOutput>) -> CodeDeclaration {
    CodeDeclaration {
        id: at(ID, 0),
        roles: Vec::new(),
        params,
        outputs,
        effects: Vec::new(),
        host_only: true,
        source: "hand-written declaration".into(),
    }
}

/// The registry of one enabled pack `lab` holding `declaration`.
fn registry(declaration: CodeDeclaration) -> Registry {
    let pack = PackPart {
        place: PackPlace::Project,
        folder: "lab".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("lab"),
            version: "1.0.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: vec![declaration],
            drivers: Vec::new(),
        }),
        state: PackState::Enabled,
        digest: Some(digest('c')),
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    };
    Registry::build(
        RegistryParts {
            packs: vec![pack],
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    )
}

/// The definition the declaration binds to; its registry has no problem.
fn bound(declaration: CodeDeclaration) -> CommandDef {
    let registry = registry(declaration);
    assert_eq!(registry.problems(), [], "no problem");
    match registry.command(&type_name("lab.calc")) {
        CommandLookup::Found(def) => def.clone(),
        other => panic!("not bound: {other:?}"),
    }
}

/// The one finding of the declaration: its kind, layer and range; no definition is made.
fn refused(declaration: CodeDeclaration) -> (&'static str, Layer, ByteRange) {
    let registry = registry(declaration);
    assert!(
        matches!(
            registry.command(&type_name("lab.calc")),
            CommandLookup::Missing
        ),
        "a refused declaration makes no definition"
    );
    match registry.problems() {
        [
            RegistryProblem::Pack {
                problem: PartProblem::Manifest { diagnostics, .. },
                ..
            },
        ] => match diagnostics.as_slice() {
            [found] => {
                let DiagnosticKind(kind) = found.kind;
                (kind, found.layer, found.range)
            }
            other => panic!("not one finding: {other:?}"),
        },
        other => panic!("not one problem of the manifest: {other:?}"),
    }
}

fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

fn types(def: &CommandDef) -> Vec<(Name, ValueType)> {
    def.params
        .iter()
        .map(|param| (param.name.clone(), param.value_type.clone()))
        .collect()
}

/// `quantity` takes a quantity of any dimension, `like:<a>` follows `a`, which may itself
/// follow or be of a fixed dimension; neither has a range or a default, both are required. The
/// slips: a following parameter given some dimension, `like:` read as a type word of 27.
#[test]
fn the_parameter_words_quantity_and_like_bind_to_their_types() {
    let def = bound(declaration(
        vec![
            param("a", "quantity", 100),
            param("b", "like:a", 120),
            param("c", "like:b", 140),
            param("v", "voltage", 160),
            param("w", "like:v", 180),
        ],
        vec![output(like("a", 300), Origin::Computed)],
    ));
    assert_eq!(
        types(&def),
        [
            (name("a"), ValueType::AnyQuantity),
            (name("b"), ValueType::Like(name("a"))),
            (name("c"), ValueType::Like(name("b"))),
            (name("v"), ValueType::Quantity(Dimension::Voltage)),
            (name("w"), ValueType::Like(name("v"))),
        ]
    );
    assert!(
        def.params
            .iter()
            .all(|param| param.required && param.default.is_none() && param.range.is_none())
    );
}

/// `like-unknown` on the type value of a `like:` that follows no quantity parameter of the
/// command: a name no parameter has, a text parameter, itself, a ring of two, a word that is no
/// name. The slips: a follow of nothing taken (the call would have no dimension to give), a
/// ring the binding would walk forever.
#[test]
fn a_like_that_follows_no_quantity_parameter_is_like_unknown() {
    for (params, finding) in [
        (
            vec![param("a", "quantity", 100), param("b", "like:c", 120)],
            range(120, 126),
        ),
        (
            vec![param("t", "text", 100), param("b", "like:t", 120)],
            range(120, 126),
        ),
        (vec![param("b", "like:b", 120)], range(120, 126)),
        (
            vec![param("a", "like:b", 100), param("b", "like:a", 120)],
            range(100, 106),
        ),
        (vec![param("b", "like:1x", 120)], range(120, 127)),
    ] {
        assert_eq!(
            refused(declaration(params, Vec::new())),
            ("like-unknown", Layer::Binding, finding)
        );
    }
}

/// A following parameter has no dimension before the call, so a range or a default of it is
/// `value-type` on that value. The slip: a default that fixes a dimension the call cannot
/// change.
#[test]
fn a_following_parameter_takes_no_range_and_no_default() {
    let mut ranged = param("a", "quantity", 100);
    ranged.range = Some(at("0 V .. 1 V", 200));
    let mut defaulted = param("b", "like:a", 120);
    defaulted.default = Some(at("0 V", 220));
    assert_eq!(
        refused(declaration(vec![ranged], Vec::new())),
        ("value-type", Layer::Binding, range(200, 210))
    );
    assert_eq!(
        refused(declaration(
            vec![param("a", "quantity", 100), defaulted],
            Vec::new()
        )),
        ("value-type", Layer::Binding, range(220, 223))
    );
}

/// The four kinds of an output, row by row: `unit` (as before: the unit and its dimension),
/// `type` (`int`, `bool`, `text`, an enumeration; nothing else), `like` (the followed
/// parameter's dimension, no unit), `like_unit` (the unit of a `unit` parameter); none of them
/// is `unit-missing` on the id. The slips: a typed output given a unit, `type` taking a
/// dimension word, a `like` output given a fixed unit.
#[test]
fn each_kind_of_output_gives_its_type() {
    let typed = |kind: Option<CodeOutputKind>, params: Vec<CodeParameter>| {
        let def = bound(declaration(params, vec![output(kind, Origin::Computed)]));
        let [out] = def.outputs.as_slice() else {
            panic!("one output");
        };
        (out.value_type.clone(), out.unit.clone(), out.origin)
    };
    let word = |text: &str| Some(CodeOutputKind::Type(at(text, 300)));
    assert_eq!(
        typed(Some(CodeOutputKind::Unit("W".to_owned())), Vec::new()),
        (
            ValueType::Quantity(Dimension::Power),
            Some(unit("W")),
            Some(Origin::Computed)
        )
    );
    assert_eq!(typed(word("int"), Vec::new()).0, ValueType::Int);
    assert_eq!(typed(word("bool"), Vec::new()).0, ValueType::Bool);
    assert_eq!(typed(word("text"), Vec::new()).0, ValueType::Text);
    assert_eq!(
        typed(word("(dec|hex)"), Vec::new()),
        (
            ValueType::Enum(vec![name("dec"), name("hex")]),
            None,
            Some(Origin::Computed)
        )
    );
    assert_eq!(
        typed(like("a", 300), vec![param("a", "quantity", 100)]),
        (ValueType::Like(name("a")), None, Some(Origin::Computed))
    );
    assert_eq!(
        typed(like_unit("u", 300), vec![param("u", "unit", 100)]),
        (ValueType::LikeUnit(name("u")), None, Some(Origin::Computed))
    );
    for other in ["float", "voltage", "quantity"] {
        assert_eq!(
            refused(declaration(
                Vec::new(),
                vec![output(word(other), Origin::Computed)]
            )),
            ("value-type", Layer::Binding, range(300, 300 + other.len())),
            "{other}"
        );
    }
    assert_eq!(
        refused(declaration(
            Vec::new(),
            vec![output(None, Origin::Computed)]
        )),
        ("unit-missing", Layer::Binding, range(0, ID.len()))
    );
}

/// `like` follows a quantity parameter and `like_unit` a `unit` parameter of the command; any
/// other is `like-unknown` on the output's value. The slips: an output that follows a text, a
/// `like_unit` of a quantity (its unit is not the call's to give).
#[test]
fn an_output_that_follows_no_fitting_parameter_is_like_unknown() {
    for (params, kind) in [
        (vec![param("t", "text", 100)], like("t", 300)),
        (Vec::new(), like("a", 300)),
        (vec![param("a", "quantity", 100)], like_unit("a", 300)),
        (vec![param("u", "unit", 100)], like("u", 300)),
    ] {
        assert_eq!(
            refused(declaration(params, vec![output(kind, Origin::Computed)])),
            ("like-unknown", Layer::Binding, range(300, 301))
        );
    }
}

/// The outputs of a command are all computed or none is (`computed-mixed` on the id), and a
/// computed command declares no role and no effect (`computed-reaches-device` on the id); a
/// command of device origins keeps its roles and effects. The slips: a computed value beside a
/// measured one of the same call, a computed command with a way to a device.
#[test]
fn a_computed_command_is_computed_throughout_and_reaches_no_device() {
    let mixed = declaration(
        vec![param("a", "quantity", 100)],
        vec![
            output(like("a", 300), Origin::Computed),
            CodeOutput {
                name: name("raw"),
                kind: Some(CodeOutputKind::Unit("V".to_owned())),
                origin: Origin::Measured,
                class: at("level", 950),
            },
        ],
    );
    assert_eq!(
        refused(mixed),
        ("computed-mixed", Layer::Binding, range(0, ID.len()))
    );
    let computed = || {
        declaration(
            vec![param("a", "quantity", 100)],
            vec![output(like("a", 300), Origin::Computed)],
        )
    };
    let mut with_role = computed();
    with_role.roles = vec![(name("psu"), type_name("supply"))];
    let mut with_effect = computed();
    with_effect.effects = vec![EffectClass::Observe];
    for reaching in [with_role, with_effect] {
        assert_eq!(
            refused(reaching),
            (
                "computed-reaches-device",
                Layer::Binding,
                range(0, ID.len())
            )
        );
    }
    let def = bound(computed());
    assert!(is_computed(&def));
    let mut measured = declaration(
        Vec::new(),
        vec![output(
            Some(CodeOutputKind::Unit("V".to_owned())),
            Origin::Measured,
        )],
    );
    measured.effects = vec![EffectClass::Observe];
    let def = bound(measured);
    assert!(!is_computed(&def));
    assert_eq!(def.outputs[0].origin, Some(Origin::Measured));
}
