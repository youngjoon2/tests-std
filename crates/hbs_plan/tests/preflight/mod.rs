//! `preflight` (description document, 6.2; annex A 4.6 item 7): every kind of
//! `PreflightKind` from hand-built inputs, a plan with an unresolved line or a code command
//! not reaching it (it takes a `RunnablePlan`), and nothing skipped silently: what is not
//! known (no image fact, an undeclared driver) is a refusal, never a pass.

mod fx_eng3;
mod fx_std7;

use hbs_bench::fixtures::{bench_desk3, dut_ecu_a, rule, sim_model};
use hbs_bench::{Bench, DutProfile, SimModel};
use hbs_catalog::fixtures::std_registry;
use hbs_catalog::{
    DeviceType, DriverSummary, ManifestPart, PackPart, PackPlace, PackState, PinFit, Registry,
    RegistryParts,
};
use hbs_plan::fixtures::dut_check_roles;
use hbs_plan::{
    DutInput, ImageFact, ImageState, Plan, PlanInput, Preflight, PreflightInput, PreflightKind,
    PreflightTarget, Refusal, RunnablePlan, Selection, SourceFile, build, preflight,
};
use hbs_schema::fixtures::{digest, name, type_id, type_name};
use hbs_schema::{AddressRange, Digest, Nanos, UnitTable};
use hbs_script::parse;
use hbs_text::TextDocument;

/// A test file, its plan and its runnable plan with the std pack and `profile`.
struct Planned {
    document: TextDocument,
    plan: Plan,
}

impl Planned {
    fn of(text: &str, profile: &DutProfile) -> Planned {
        Self::with_registry(text, profile, &std_registry())
    }
    fn with_registry(text: &str, profile: &DutProfile, registry: &Registry) -> Planned {
        let document = match TextDocument::parse(text.as_bytes()) {
            Ok(document) => document,
            Err(error) => panic!("{error:?}"),
        };
        let script = parse(&document);
        let file = digest('c');
        let plan = build(&PlanInput {
            files: &[SourceFile::new(&document, &script, &file)],
            pack_groups: &[],
            registry,
            dut: Some(DutInput {
                profile,
                procedures: None,
            }),
            listed: &[],
        });
        Planned { document, plan }
    }

    fn runnable(&self) -> RunnablePlan {
        match self.plan.clone().into_runnable() {
            Ok(runnable) => runnable,
            Err(plan) => panic!("the case does not run: {:?}", plan.diagnostics()),
        }
    }

    /// `(kind, subject, the text of the line it is about)` of each refusal.
    fn said<'r>(&self, refusals: &'r [Refusal]) -> Vec<(PreflightKind, &'r str, Option<String>)> {
        refusals
            .iter()
            .map(|refusal| {
                let line = refusal.source.map(|source| {
                    self.document
                        .text(source.range)
                        .unwrap_or("<outside>")
                        .to_owned()
                });
                (refusal.kind, refusal.subject.as_str(), line)
            })
            .collect()
    }
}

/// `preflight` on a simulated target with `model`, the facts `images` and no selection.
fn simulated(
    runnable: &RunnablePlan,
    registry: &Registry,
    profile: &DutProfile,
    model: Option<&SimModel>,
    images: &[ImageFact],
) -> Preflight {
    let selection = Selection::default();
    preflight(
        runnable,
        &PreflightInput {
            target: PreflightTarget::Simulated { model },
            registry,
            dut: profile,
            images,
            selection: &selection,
        },
    )
}

/// The profile's image `app` read, with one segment at `first ..= last`.
fn present(first: u64, last: u64, digest: Digest) -> ImageFact {
    ImageFact {
        name: name("app"),
        state: ImageState::Present {
            digest,
            segments: vec![AddressRange { first, last }],
        },
    }
}

/// A flash test: the supply on, the image loaded, the target run, a variable waited for.
const FLASH: &str = "uses supply main\nuses debugger probe\ntest Flash\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n  probe.connect\n  probe.load image=$dut.image.app\n  probe.go\n  wait until probe.var name=\"boot_state\" == 3 timeout 1 s\n  teardown\n    main.off\n";

/// A plan every member of which has a twin entry, its image read inside the flash region:
/// nothing refuses, and a profile without a simulation model is the note `DutModelMissing`.
/// Catches: a refusal where every entry is there, the note missing or made a refusal.
#[test]
fn a_plan_the_twins_serve_is_not_refused_and_a_missing_model_is_a_note() {
    let profile = dut_ecu_a();
    let planned = Planned::of(FLASH, &profile);
    let images = [present(0x0800_0000, 0x0800_1000, digest('1'))];
    let answer = simulated(
        &planned.runnable(),
        &std_registry(),
        &profile,
        None,
        &images,
    );
    assert_eq!(
        answer,
        Preflight {
            refusals: Vec::new(),
            notes: vec![Refusal {
                kind: PreflightKind::DutModelMissing,
                source: None,
                subject: "ecu_a".to_owned(),
            }],
            selected: vec![0],
        }
    );
    let model = sim_model(Vec::new(), Vec::new());
    let answer = simulated(
        &planned.runnable(),
        &std_registry(),
        &profile,
        Some(&model),
        &images,
    );
    assert!(answer.refusals.is_empty() && answer.notes.is_empty());
}

/// `CannotSimulate` (design 7: no partly simulated run): a role whose type has no twin (on the
/// role, no line); a member a line uses without a twin entry (on the member and the line).
/// Catches: a type without a twin taken, a missing verb entry passed, the line left out.
#[test]
fn a_type_without_a_twin_and_a_member_without_an_entry_cannot_simulate() {
    let profile = dut_check_roles();
    let planned = Planned::of(
        "uses raw link\ntest T\n  link.send data=hex\"01\"\n",
        &profile,
    );
    let answer = simulated(&planned.runnable(), &std_registry(), &profile, None, &[]);
    assert_eq!(
        planned.said(&answer.refusals),
        [(PreflightKind::CannotSimulate, "link", None)]
    );

    let profile = dut_ecu_a();
    let planned = Planned::of(
        "uses debugger probe\ntest T\n  probe.connect\n  probe.step\n  probe.step\n",
        &profile,
    );
    let answer = simulated(&planned.runnable(), &std_registry(), &profile, None, &[]);
    assert_eq!(
        planned.said(&answer.refusals),
        [(
            PreflightKind::CannotSimulate,
            "probe.step",
            Some("probe.step".to_owned())
        )]
    );
}

/// The std pack with `supply@1`'s twin lacking its entry of `output`, the reading that confirms
/// the safe state and `on`.
fn registry_without_output_entry() -> Registry {
    let types: Vec<DeviceType> = std_registry()
        .types()
        .iter()
        .cloned()
        .map(|mut kind| {
            if kind.id == type_id("supply", 1)
                && let Some(twin) = &mut kind.twin
            {
                twin.readings
                    .retain(|entry| entry.reading.as_str() != "output");
            }
            kind
        })
        .collect();
    match Registry::new(types, UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("{error:?}"),
    }
}

/// What the engine calls for a role by itself needs an entry too (6.2): the reading that
/// confirms the safe state (and `on`), without a line of the test naming it.
/// Catches: only the members the lines name looked at.
#[test]
fn a_reading_the_engine_reads_by_itself_without_an_entry_cannot_simulate() {
    let profile = dut_ecu_a();
    let planned = Planned::of(
        "uses supply main\ntest T\n  main.set voltage=12V limit=2A\n",
        &profile,
    );
    let registry = registry_without_output_entry();
    let answer = simulated(&planned.runnable(), &registry, &profile, None, &[]);
    assert_eq!(
        planned.said(&answer.refusals),
        [(PreflightKind::CannotSimulate, "main.output", None)]
    );
}

/// Package SLOT-N1: the lines under a step's `slot` are lines that read (ADR 0067). An end read
/// of a reading whose twin entry is missing (`supply.current`, which the engine does not read by
/// itself) cannot simulate, on that line. Catches the slot's lines left out of the members the
/// lines use.
#[test]
fn a_reading_under_a_slot_without_an_entry_cannot_simulate() {
    let profile = dut_ecu_a();
    let planned = Planned::of(
        "uses supply main\ntest T\n  main.set voltage=12V limit=2A\n  step s\n    slot 10 ms\n      expect main.current < 1 A at end\n    main.on\n",
        &profile,
    );
    let types: Vec<DeviceType> = std_registry()
        .types()
        .iter()
        .cloned()
        .map(|mut kind| {
            if kind.id == type_id("supply", 1)
                && let Some(twin) = &mut kind.twin
            {
                twin.readings
                    .retain(|entry| entry.reading.as_str() != "current");
            }
            kind
        })
        .collect();
    let registry =
        Registry::new(types, UnitTable::product()).unwrap_or_else(|error| panic!("{error:?}"));
    let runnable = planned
        .plan
        .clone()
        .into_runnable()
        .unwrap_or_else(|plan| panic!("{:?}", plan.diagnostics()));
    let answer = simulated(&runnable, &registry, &profile, None, &[]);
    assert_eq!(
        planned.said(&answer.refusals),
        [(
            PreflightKind::CannotSimulate,
            "main.current",
            Some("expect main.current < 1 A at end".to_owned())
        )]
    );
}

/// S2-C decisions 31 item 1: a condition of the simulation model that reads an event is a
/// refusal of preflight (the world takes level conditions only), on `role.reading`.
/// Catches: the model's conditions not looked at, a level condition refused.
#[test]
fn a_model_condition_that_reads_an_event_cannot_simulate() {
    let profile = dut_ecu_a();
    let planned = Planned::of(
        "uses supply main\nuses console uart\ntest T\n  main.set voltage=12V limit=2A\n",
        &profile,
    );
    let condition = |text: &str| match hbs_script::parse_condition(text) {
        Ok(condition) => condition,
        Err(error) => panic!("{text}: {error:?}"),
    };
    let model = sim_model(
        Vec::new(),
        vec![
            rule(vec![condition("main.output == on")], Nanos(0), Vec::new()),
            rule(
                vec![condition("uart.line contains \"BOOT\"")],
                Nanos(0),
                Vec::new(),
            ),
        ],
    );
    let answer = simulated(
        &planned.runnable(),
        &std_registry(),
        &profile,
        Some(&model),
        &[],
    );
    assert_eq!(
        planned.said(&answer.refusals),
        [(PreflightKind::CannotSimulate, "uart.line", None)]
    );
    assert!(answer.notes.is_empty());
}

/// The image a line loads (6.2): `Present`, with the digest the profile pins and segments in
/// the role's `flash_regions`. A missing file, an unreadable one, a fact not given, another
/// digest, a segment outside; an image written as a path has no fact of the profile.
/// Catches: a missing fact taken as present, the pin or the regions not looked at, the path
/// form passed.
#[test]
fn every_image_a_line_loads_has_a_present_fact_that_fits_the_profile() {
    let mut profile = dut_ecu_a();
    let planned = Planned::of(FLASH, &profile);
    let runnable = planned.runnable();
    let registry = std_registry();
    let one = |images: &[ImageFact], profile: &DutProfile| {
        let answer = simulated(&runnable, &registry, profile, None, images);
        planned
            .said(&answer.refusals)
            .into_iter()
            .map(|(kind, subject, line)| (kind, subject.to_owned(), line))
            .collect::<Vec<_>>()
    };
    let app = |kind| vec![(kind, "app".to_owned(), None)];
    let missing = ImageFact {
        name: name("app"),
        state: ImageState::Missing,
    };
    assert_eq!(one(&[missing], &profile), app(PreflightKind::ImageMissing));
    let unreadable = ImageFact {
        name: name("app"),
        state: ImageState::Unreadable {
            detail: "denied".to_owned(),
        },
    };
    assert_eq!(
        one(&[unreadable], &profile),
        app(PreflightKind::ImageUnreadable)
    );
    assert_eq!(one(&[], &profile), app(PreflightKind::ImageUnreadable));
    assert_eq!(
        one(&[present(0x2000_0000, 0x2000_0100, digest('1'))], &profile),
        app(PreflightKind::ImageOutsideRegions)
    );
    profile.images[0].sha256 = Some(digest('9'));
    assert_eq!(
        one(&[present(0x0800_0000, 0x0800_1000, digest('1'))], &profile),
        app(PreflightKind::ImageDigestMismatch)
    );
    assert!(one(&[present(0x0800_0000, 0x0800_1000, digest('9'))], &profile).is_empty());

    let profile = dut_ecu_a();
    let written = Planned::of(
        "uses debugger probe\ntest T\n  probe.connect\n  probe.load image='build/app.elf'\n",
        &profile,
    );
    let answer = simulated(&written.runnable(), &registry, &profile, None, &[]);
    assert_eq!(
        written.said(&answer.refusals),
        [(
            PreflightKind::ImageUnreadable,
            "build/app.elf",
            Some("probe.load image='build/app.elf'".to_owned())
        )]
    );
}

/// A pack part that declares descriptor drivers and no type, in state `state`.
fn driver_pack(id: &str, state: PackState, drivers: Vec<DriverSummary>) -> PackPart {
    PackPart {
        place: PackPlace::Project,
        folder: id.to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name(id),
            version: "0.1.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: Vec::new(),
            drivers,
        }),
        state,
        digest: Some(digest('d')),
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    }
}

fn driver(id: &str, implements: &str, groups: &[&str]) -> DriverSummary {
    DriverSummary {
        id: type_name(id),
        implements: vec![type_id(implements, 1)],
        groups: groups.iter().map(|group| name(group)).collect(),
        transports: vec![name("tcp")],
    }
}

/// The drivers of `desk3.bench.toml` as packs declare them here: `rigol.dp800` (a supply
/// without `protection`) in an enabled pack, `acme.relay8` in a pack not enabled,
/// `std.console` declared as a `can` driver, `std.can`; `lauterbach.trace32` is declared by
/// no pack.
fn bench_registry() -> Registry {
    Registry::build(
        RegistryParts {
            packs: vec![
                driver_pack(
                    "acme.relay8",
                    PackState::NotEnabled,
                    vec![driver("acme.relay8", "relay", &["readback"])],
                ),
                driver_pack(
                    "lab",
                    PackState::Enabled,
                    vec![
                        driver("rigol.dp800", "supply", &[]),
                        driver("std.console", "can", &[]),
                        driver("std.can", "can", &[]),
                    ],
                ),
            ],
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    )
}

fn on_bench(runnable: &RunnablePlan, bench: &Bench, profile: &DutProfile) -> Preflight {
    let registry = bench_registry();
    let selection = Selection::default();
    preflight(
        runnable,
        &PreflightInput {
            target: PreflightTarget::Bench(bench),
            registry: &registry,
            dut: profile,
            images: &[],
            selection: &selection,
        },
    )
}

/// A bench (6.2, plan OD-36 (a)): each role wired to a device of the bench whose driver a
/// selected pack declares, implements the role's type, offers the groups the role needs and
/// belongs to an enabled pack. Nothing is opened: ratings and identity are not looked at.
/// Catches: a role without a wire passed, an undeclared driver passed, the type, the groups or
/// the pack's state not looked at.
#[test]
fn a_bench_wires_every_role_to_an_enabled_driver_of_its_type_and_groups() {
    let profile = dut_ecu_a();
    let planned = Planned::of(
        "uses supply main\nuses relay ign\nuses debugger probe\nuses console uart\nuses can bus\ntest T\n  main.off\n",
        &profile,
    );
    let mut bench = bench_desk3();
    bench.wiring.retain(|wire| wire.role.as_str() != "bus");
    let answer = on_bench(&planned.runnable(), &bench, &profile);
    assert_eq!(
        planned.said(&answer.refusals),
        [
            (PreflightKind::GroupNotOffered, "main.protection", None),
            (PreflightKind::DriverNotEnabled, "acme.relay8", None),
            (PreflightKind::DriverTypeMismatch, "probe", None),
            (PreflightKind::DriverTypeMismatch, "uart", None),
            (PreflightKind::RoleNotWired, "bus", None),
        ]
    );
    assert!(answer.notes.is_empty());
    assert_eq!(answer.selected, [0]);
}

/// A plan that starts a session is refused on every bench, on the line that starts it, before
/// anything is opened (package P3-SES). Catches a bench run that would start a session.
#[test]
fn a_bench_refuses_a_plan_that_starts_a_session() {
    let roles = vec![hbs_bench::fixtures::role(
        name("bus"),
        type_name("rig.bus"),
        vec![name("cyclic")],
    )];
    let profile = hbs_bench::fixtures::dut_profile(name("rig"), Vec::new(), roles);
    let start = "start bus.burst id=1 period=5ms length=1s as b";
    let planned = Planned::with_registry(
        &format!(
            "uses rig.bus bus
test T
  {start}
  stop b
"
        ),
        &profile,
        &hbs_catalog::fixtures::registry_rig_bus(),
    );
    let answer = on_bench(&planned.runnable(), &bench_desk3(), &profile);
    assert_eq!(
        planned.said(&answer.refusals).first(),
        Some(&(
            PreflightKind::NotInThisStage,
            "bus.burst",
            Some(start.to_owned())
        ))
    );
}

/// A plan with an unresolved line or a code command does not reach preflight: `preflight`
/// takes a `RunnablePlan`, and such a plan is held back by `into_runnable` with its
/// diagnostics. So `CodeHostUnavailable` has no plan of this stage to say it of (4.9).
#[test]
fn an_unresolved_member_or_a_call_without_a_declared_output_cannot_run() {
    let profile = dut_ecu_a();
    for (text, kind) in [
        (
            "uses supply main\ntest T\n  expect call checksum == 3\n",
            "call-output-unavailable",
        ),
        ("uses supply main\ntest T\n  main.boost\n", "unresolved"),
    ] {
        let planned = Planned::of(text, &profile);
        let kinds: Vec<&str> = planned
            .plan
            .diagnostics()
            .iter()
            .map(|found| found.kind.0)
            .collect();
        assert_eq!(kinds, [kind]);
        assert!(planned.plan.clone().into_runnable().is_err(), "{kind}");
    }
}

/// `selected` (6.2, row j0): the tests whose title or `id` the selection names (any when it
/// names none) and that carry one of its tags (any when it names none), in plan order,
/// skipped tests included.
/// Catches: a skipped test left out, `id` not matched, the tags read as all-of, an order
/// other than the plan's.
#[test]
fn the_selection_chooses_by_title_or_id_and_by_tag_with_skipped_tests() {
    let profile = dut_ecu_a();
    let planned = Planned::of(
        "uses supply main\ntest First\n  id one\n  tags smoke\n  main.off\ntest Second\n  tags slow\n  main.off\ntest Other board\n  tags smoke\n  needs deep_sleep\n  main.off\n",
        &profile,
    );
    let runnable = planned.runnable();
    let registry = std_registry();
    let chosen = |tests: &[&str], tags: &[&str]| {
        let selection = Selection {
            tests: tests.iter().map(|test| (*test).to_owned()).collect(),
            tags: tags.iter().map(|tag| name(tag)).collect(),
        };
        preflight(
            &runnable,
            &PreflightInput {
                target: PreflightTarget::Simulated { model: None },
                registry: &registry,
                dut: &profile,
                images: &[],
                selection: &selection,
            },
        )
        .selected
    };
    assert_eq!(chosen(&[], &[]), [0, 1, 2]);
    assert_eq!(chosen(&[], &["smoke"]), [0, 2]);
    assert_eq!(chosen(&["one", "Second"], &[]), [0, 1]);
    assert_eq!(chosen(&["First"], &["slow"]), Vec::<usize>::new());
    assert_eq!(chosen(&["Nothing"], &[]), Vec::<usize>::new());
}

/// The profile's image `app` read with no segment (an Intel HEX of an end record only, an ELF
/// without a loadable segment of file size above zero).
fn no_segments() -> ImageFact {
    ImageFact {
        name: name("app"),
        state: ImageState::Present {
            digest: digest('1'),
            segments: Vec::new(),
        },
    }
}

/// Safety-1 of the stage-wide review (6.2, `hbs_engine.md` 16.11 step 5): an image the plan
/// loads that was read and has no segment is `ImageNoSegments` about the image, on a role with
/// flash regions and on one without: the region check does not pass by having nothing to look
/// at (fail-closed). A role without regions and an image with a segment is
/// `ImageOutsideRegions`. Mutations caught: the region check over the segments taken alone
/// (`all` of none is true), the empty image named outside the regions.
#[test]
fn an_image_without_a_segment_does_not_pass_the_region_check() {
    let profile = dut_ecu_a();
    let planned = Planned::of(FLASH, &profile);
    let runnable = planned.runnable();
    let registry = std_registry();
    let said = |images: &[ImageFact], profile: &DutProfile| {
        let answer = simulated(&runnable, &registry, profile, None, images);
        planned
            .said(&answer.refusals)
            .into_iter()
            .map(|(kind, subject, line)| (kind, subject.to_owned(), line))
            .collect::<Vec<_>>()
    };
    let app = |kind| vec![(kind, "app".to_owned(), None)];
    assert_eq!(
        said(&[no_segments()], &profile),
        app(PreflightKind::ImageNoSegments)
    );
    let mut regionless = dut_ecu_a();
    for role in &mut regionless.roles {
        role.flash_regions.clear();
    }
    assert_eq!(
        said(&[no_segments()], &regionless),
        app(PreflightKind::ImageNoSegments)
    );
    assert_eq!(
        said(
            &[present(0x0800_0000, 0x0800_1000, digest('1'))],
            &regionless
        ),
        app(PreflightKind::ImageOutsideRegions)
    );
    assert_eq!(PreflightKind::ImageNoSegments.as_str(), "image-no-segments");
}

fn condition(text: &str) -> hbs_script::Condition {
    match hbs_script::parse_condition(text) {
        Ok(condition) => condition,
        Err(error) => panic!("{text}: {error:?}"),
    }
}

/// E2e-1 of the stage-wide review (6.2; `hbs_engine.md` 16.11 "조건의 묶음"): when a line makes
/// a call the guard reads the identity before (`probe.load`, `destructive`), every condition
/// of `[identify]` binds by the engine's rule, else `IdentifyUnbound` about its place
/// `identify.check[<n>]`, without a line, in the profile's order: a parameter the reading does
/// not declare (`adr`), an event reading (`main.trip == ocp`), a role the plan does not bind
/// (`uart`), a value of another type than the field's (`3` for the state word). The condition
/// that binds is not refused, and `identity_refusals` on the plan gives the same refusals. A
/// plan without such a call refuses none, as the engine binds none then. Mutations caught: no
/// binding in preflight (the refusals missing), the conditions bound whether or not a call
/// needs them, a parameter, a class or a role not looked at, a place counted from 0.
#[test]
fn every_identify_condition_binds_when_a_call_needs_the_identity() {
    let mut profile = dut_ecu_a();
    profile.identify = vec![
        condition("probe.read32 adr=0x1FFF0000 == 0xEC0A0001"),
        condition("probe.read32 addr=0x1FFF0000 == 0xEC0A0001"),
        condition("main.trip == ocp"),
        condition("uart.state == open"),
        condition("probe.state == 3"),
    ];
    let planned = Planned::of(FLASH, &profile);
    let images = [present(0x0800_0000, 0x0800_1000, digest('1'))];
    let registry = std_registry();
    let answer = simulated(&planned.runnable(), &registry, &profile, None, &images);
    let unbound = |places: &[usize]| {
        places
            .iter()
            .map(|place| {
                (
                    PreflightKind::IdentifyUnbound,
                    format!("identify.check[{place}]"),
                    None,
                )
            })
            .collect::<Vec<_>>()
    };
    let said: Vec<_> = planned
        .said(&answer.refusals)
        .into_iter()
        .map(|(kind, subject, line)| (kind, subject.to_owned(), line))
        .collect();
    assert_eq!(said, unbound(&[1, 3, 4, 5]));
    assert_eq!(
        hbs_plan::identity_refusals(
            &planned.plan,
            &registry,
            &profile,
            &hbs_plan::Selection::default()
        ),
        answer.refusals
    );
    assert_eq!(PreflightKind::IdentifyUnbound.as_str(), "identify-unbound");

    let quiet = Planned::of(
        "uses supply main\nuses debugger probe\ntest T\n  main.set voltage=12V limit=2A\n  probe.connect\n",
        &profile,
    );
    let answer = simulated(&quiet.runnable(), &registry, &profile, None, &[]);
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);
    assert!(
        hbs_plan::identity_refusals(&quiet.plan, &registry, &profile, &Default::default())
            .is_empty()
    );
}

/// `std` with `edit` applied to every type.
fn std_edited(edit: impl Fn(&mut DeviceType)) -> Registry {
    let types: Vec<DeviceType> = std_registry()
        .types()
        .iter()
        .cloned()
        .map(|mut kind| {
            edit(&mut kind);
            kind
        })
        .collect();
    match Registry::new(types, UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("{error:?}"),
    }
}

/// E2e-4 of the stage-wide review (6.2, `hbs_engine.md` 16.29): preflight needs the twin
/// entries of what the engine calls and of nothing else. A verb's `confirmed_by` reading is not
/// read by the engine (the debugger's `state` for `connect`, the twin without its entry: no
/// refusal). The readings of `[identify]` are read only before a call that needs the identity
/// (the twin without `read32`: no refusal for `probe.connect`, `cannot-simulate probe.read32`
/// once the plan loads an image). A role's safe verb that reads a reading before it is called
/// (`off` reading `current`, made so here) is called by the scope's end to release the holding
/// `on` takes: its reading needs an entry then, not when nothing takes the holding. Mutations
/// caught: `confirmed_by` required again, the identity readings required whatever the plan
/// calls, the release's `requires_fresh` not looked at, or looked at for a verb that takes no
/// holding.
#[test]
fn preflight_needs_the_entries_of_what_the_engine_calls_and_no_other() {
    let profile = dut_ecu_a();
    let without = |kind_name: &'static str, reading: &'static str| {
        std_edited(move |kind| {
            if kind.id.name.as_str() == kind_name
                && let Some(twin) = &mut kind.twin
            {
                twin.readings
                    .retain(|entry| entry.reading.as_str() != reading);
            }
        })
    };
    let connect = Planned::of("uses debugger probe\ntest T\n  probe.connect\n", &profile);
    let answer = simulated(
        &connect.runnable(),
        &without("debugger", "state"),
        &profile,
        None,
        &[],
    );
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);

    let no_read32 = without("debugger", "read32");
    let answer = simulated(&connect.runnable(), &no_read32, &profile, None, &[]);
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);
    let flash = Planned::of(FLASH, &profile);
    let images = [present(0x0800_0000, 0x0800_1000, digest('1'))];
    let answer = simulated(&flash.runnable(), &no_read32, &profile, None, &images);
    assert_eq!(
        flash.said(&answer.refusals),
        [(PreflightKind::CannotSimulate, "probe.read32", None)]
    );

    let fresh_off = std_edited(|kind| {
        if kind.id.name.as_str() != "supply" {
            return;
        }
        for verb in &mut kind.verbs {
            if verb.name.as_str() == "off" {
                verb.requires_fresh = vec![name("current")];
            }
        }
        if let Some(twin) = &mut kind.twin {
            twin.readings
                .retain(|entry| entry.reading.as_str() != "current");
        }
    });
    let held = Planned::of(
        "uses supply main\ntest T\n  main.set voltage=12V limit=2A\n  main.on\n",
        &profile,
    );
    let answer = simulated(&held.runnable(), &fresh_off, &profile, None, &[]);
    assert_eq!(
        held.said(&answer.refusals),
        [(PreflightKind::CannotSimulate, "main.current", None)]
    );
    let set = Planned::of(
        "uses supply main\ntest T\n  main.set voltage=12V limit=2A\n",
        &profile,
    );
    let answer = simulated(&set.runnable(), &fresh_off, &profile, None, &[]);
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);
}

/// A code command line keeps its target refusal at the line that binds it. Judgment D-8
/// (FX-ENG3): on a simulated target a command without `host_only` is `cannot-simulate`; a
/// `host_only` one may run there, and the plain simulated target admits no code host, so it is
/// `code-host-unavailable` at that line (`fx_eng3` holds the admitted target).
/// Catches: the refusal without its line, `cannot-simulate` for a `host_only` command (the
/// answer before FX-ENG3).
#[test]
fn an_external_callback_command_keeps_a_target_refusal_at_the_bound_line() {
    use hbs_catalog::{CodeDeclaration, CodeOutput};
    use hbs_schema::{Origin, Spanned};
    use hbs_text::ByteRange;
    let profile = dut_ecu_a();
    let token = |s: &str| Spanned {
        value: s.to_owned(),
        range: ByteRange {
            start: 0,
            end: s.len(),
        },
    };
    for host_only in [false, true] {
        let mut project = driver_pack("acme", PackState::Enabled, Vec::new());
        project
            .manifest
            .as_mut()
            .unwrap()
            .code_commands
            .push(CodeDeclaration {
                id: token("acme.sample@1"),
                roles: vec![],
                params: vec![],
                outputs: vec![CodeOutput {
                    name: name("value"),
                    kind: Some(hbs_catalog::CodeOutputKind::Unit("V".into())),
                    origin: Origin::Measured,
                    class: token("level"),
                }],
                effects: vec![],
                host_only,
                source: "independent test declaration".into(),
            });
        let registry = Registry::build(
            RegistryParts {
                packs: vec![project],
                vendor: vec![],
                type_pins: vec![],
                unmatched_pins: vec![],
                not_read: vec![],
                problems: vec![],
            },
            UnitTable::product(),
        );
        let line = "  expect call acme.sample in 1 V .. 2 V";
        let planned =
            Planned::with_registry(&format!("test Output\n{line}\n"), &profile, &registry);
        assert_eq!(planned.plan.tests().len(), 1);
        assert_eq!(planned.plan.tests()[0].body.len(), 1);
        let result = simulated(&planned.runnable(), &registry, &profile, None, &[]);
        let refusals = planned.said(&result.refusals);
        let kind = if host_only {
            PreflightKind::CodeHostUnavailable
        } else {
            PreflightKind::CannotSimulate
        };
        assert!(
            refusals.iter().any(|(k, id, source)| *k == kind
                && *id == "acme.sample@1"
                && source.as_deref().is_some_and(|s| s.trim() == line.trim())),
            "{refusals:?}"
        );
    }
}

/// FR-ALL-01, D-16 (static part): a test's title that is another test's `id` in the same file
/// is `test-name-ambiguous` on the later of the two, and the plan does not run. Before, the
/// check was clean and `--test Banner` ran both tests. A test whose title is its own `id`, and
/// distinct names, stay clean.
/// Catches: the check missing, put on the earlier line, or taken for one test's own id.
#[test]
fn a_title_that_is_the_id_of_another_test_is_test_name_ambiguous() {
    let profile = dut_ecu_a();
    for (text, line) in [
        (
            "uses supply main\ntest Banner\n  id first\n  main.off\ntest Other\n  id Banner\n  main.off\n",
            "Banner",
        ),
        (
            "uses supply main\ntest First\n  id Banner\n  main.off\ntest Banner\n  main.off\n",
            "Banner",
        ),
    ] {
        let planned = Planned::of(text, &profile);
        let found: Vec<(&str, &str)> = planned
            .plan
            .diagnostics()
            .iter()
            .map(|diagnostic| {
                (
                    diagnostic.kind.0,
                    planned
                        .document
                        .text(diagnostic.range)
                        .unwrap_or("<outside>"),
                )
            })
            .collect();
        assert_eq!(found, [("test-name-ambiguous", line)], "{text}");
        let at = planned.plan.diagnostics()[0].range.start;
        let later = text.rfind("Banner").unwrap_or(0);
        assert_eq!(at, later, "{text}");
        assert!(planned.plan.clone().into_runnable().is_err(), "{text}");
    }
    for text in [
        "uses supply main\ntest Banner\n  id Banner\n  main.off\ntest Other\n  id other\n  main.off\n",
        "uses supply main\ntest Banner\n  main.off\ntest Other\n  id first\n  main.off\n",
    ] {
        let planned = Planned::of(text, &profile);
        assert!(
            planned.plan.diagnostics().is_empty(),
            "{text}: {:?}",
            planned.plan.diagnostics()
        );
    }
}

/// FR-ALL-01, D-16 (run part): over the files of one run, a name of `--test` that is the
/// title of one test and the `id` of another is refused with that name as the reason
/// (`test-name-ambiguous`), and no first match is taken. A name of one test is not refused.
/// Before, preflight chose both tests and the run ran the other test's body too.
/// Catches: a refusal missing, given for a name of one test, or given once per test.
#[test]
fn a_selection_name_of_two_tests_is_refused_with_its_name() {
    let profile = dut_ecu_a();
    let registry = std_registry();
    let first = TextDocument::parse(b"uses supply main\ntest Banner\n  id first\n  main.off\n")
        .unwrap_or_else(|error| panic!("{error:?}"));
    let second = TextDocument::parse(b"uses supply main\ntest Other\n  id Banner\n  main.off\n")
        .unwrap_or_else(|error| panic!("{error:?}"));
    let (one, two) = (parse(&first), parse(&second));
    let (a, b) = (digest('a'), digest('b'));
    let files_a = [SourceFile::new(&first, &one, &a)];
    let files_b = [SourceFile::new(&second, &two, &b)];
    let inputs = [&files_a[..], &files_b[..]].map(|files| PlanInput {
        files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    });
    let plan = hbs_plan::build_run(&inputs);
    let runnable = match plan.into_runnable() {
        Ok(runnable) => runnable,
        Err(plan) => panic!("{:?}", plan.diagnostics()),
    };
    let checked = |tests: &[&str]| {
        let selection = Selection {
            tests: tests.iter().map(|test| (*test).to_owned()).collect(),
            tags: Vec::new(),
        };
        preflight(
            &runnable,
            &PreflightInput {
                target: PreflightTarget::Simulated { model: None },
                registry: &registry,
                dut: &profile,
                images: &[],
                selection: &selection,
            },
        )
    };
    let refused = checked(&["Banner", "Banner"]);
    let said: Vec<(PreflightKind, &str, bool)> = refused
        .refusals
        .iter()
        .map(|refusal| {
            (
                refusal.kind,
                refusal.subject.as_str(),
                refusal.source.is_none(),
            )
        })
        .collect();
    assert_eq!(said, [(PreflightKind::TestNameAmbiguous, "Banner", true)]);
    assert_eq!(
        hbs_plan::ambiguous_names(
            runnable.plan(),
            &Selection {
                tests: vec!["Banner".to_owned()],
                tags: Vec::new(),
            }
        ),
        ["Banner"]
    );
    for clear in [&["first"][..], &["Other"], &["Other", "first"], &[]] {
        let answer = checked(clear);
        assert!(
            answer.refusals.is_empty(),
            "{clear:?}: {:?}",
            answer.refusals
        );
    }
    assert_eq!(checked(&["Other"]).selected, [1]);
}

/// FR-FNA-22 (`hbs_engine.md` 17.14, SIM-5): the scope's end calls the verb that releases what
/// a verb turns on (`released_by`) by itself, so a twin without that verb cannot simulate the
/// plan, without a line. Before, preflight passed and the run failed when the engine called
/// `power_off`. With the entry, nothing refuses.
/// Catches: the released verb not looked at, or looked at for a line that turns nothing on.
#[test]
fn the_verb_that_releases_a_line_needs_its_twin_entry() {
    let mut profile = dut_ecu_a();
    for role in &mut profile.roles {
        if role.name.as_str() == "probe" {
            role.needs.push(name("target_power"));
            role.feeds = Some(name("vbat"));
        }
    }
    // The std twin of `debugger@1` serves neither verb of `target_power`: these registries add
    // the entries the case needs.
    let with_twin_verbs = |verbs: &'static [&'static str]| {
        std_edited(move |kind| {
            if let Some(twin) = &mut kind.twin
                && kind.id.name.as_str() == "debugger"
            {
                for verb in verbs {
                    twin.verbs.push(hbs_catalog::TwinVerb {
                        verb: name(verb),
                        set: Vec::new(),
                        put: Vec::new(),
                        emit: Vec::new(),
                        later: Vec::new(),
                    });
                }
            }
        })
    };
    let no_power_off = with_twin_verbs(&["power_on"]);
    let both = with_twin_verbs(&["power_on", "power_off"]);
    let connect = Planned::of("uses debugger probe\ntest T\n  probe.connect\n", &profile);
    let answer = simulated(&connect.runnable(), &no_power_off, &profile, None, &[]);
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);
    let on_only = Planned::of(
        "uses debugger probe\ntest T\n  probe.power_on voltage=3.3V\n",
        &profile,
    );
    let answer = simulated(&on_only.runnable(), &no_power_off, &profile, None, &[]);
    assert_eq!(
        on_only.said(&answer.refusals),
        [(PreflightKind::CannotSimulate, "probe.power_off", None)]
    );
    let answer = simulated(&on_only.runnable(), &both, &profile, None, &[]);
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);
}

/// FR-VER-4: a simulation model that names a role the profile does not have is refused by
/// preflight with that role (`model-role-unknown`), before the simulator is started, and
/// `model_refusals` gives the same answer without a plan. Before, nothing looked at it: the
/// check was clean and the run ended in a failed handshake without its cause. A model whose
/// roles are the profile's is not refused.
/// Catches: a model's role not held against the profile, or a refusal given twice.
#[test]
fn a_model_role_the_profile_does_not_have_is_refused_with_the_role() {
    use hbs_bench::{Rule, RuleEffect};
    let profile = dut_ecu_a();
    let emit = |role: &str| RuleEffect::Emit {
        role: name(role),
        reading: name("line"),
        fields: Vec::new(),
    };
    let model = SimModel {
        initial: Vec::new(),
        rules: vec![Rule {
            when: Vec::new(),
            after: Nanos(0),
            effects: vec![emit("nope"), emit("uart"), emit("nope")],
        }],
    };
    let planned = Planned::of("uses supply main\ntest T\n  main.off\n", &profile);
    let answer = simulated(
        &planned.runnable(),
        &std_registry(),
        &profile,
        Some(&model),
        &[],
    );
    assert_eq!(
        planned.said(&answer.refusals),
        [(PreflightKind::ModelRoleUnknown, "nope", None)]
    );
    assert_eq!(hbs_plan::model_refusals(&profile, &model), answer.refusals);
    let fine = SimModel {
        initial: Vec::new(),
        rules: vec![Rule {
            when: Vec::new(),
            after: Nanos(0),
            effects: vec![emit("uart")],
        }],
    };
    assert!(hbs_plan::model_refusals(&profile, &fine).is_empty());
}

/// FR-FNA-21 (design 3: a group the type does not have is an error, TYP-2): a group the
/// profile's role needs that the role's type does not declare is refused for a simulated
/// target too (`GroupNotOffered`, `role.group`), as for a bench. Before, a typo in `needs`
/// passed the check and the simulated run; only a bench refused it.
/// Catches: the profile's `needs` not held against the type on a simulated target.
#[test]
fn a_group_the_profile_role_needs_and_the_type_lacks_is_not_offered_in_simulation() {
    let mut profile = dut_ecu_a();
    for role in &mut profile.roles {
        if role.name.as_str() == "main" {
            role.needs.push(name("protecton"));
        }
    }
    let planned = Planned::of("uses supply main\ntest T\n  main.off\n", &profile);
    let answer = simulated(&planned.runnable(), &std_registry(), &profile, None, &[]);
    assert_eq!(
        planned.said(&answer.refusals),
        [(PreflightKind::GroupNotOffered, "main.protecton", None)]
    );
    let clean = dut_ecu_a();
    let planned = Planned::of("uses supply main\ntest T\n  main.off\n", &clean);
    let answer = simulated(&planned.runnable(), &std_registry(), &clean, None, &[]);
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);
}
