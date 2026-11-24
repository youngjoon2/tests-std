//! `preflight` (description document, 6.2; annex A 4.6 item 7): every kind of
//! `PreflightKind` from hand-built inputs, a plan with an unresolved line or a code command
//! not reaching it (it takes a `RunnablePlan`), and nothing skipped silently: what is not
//! known (no image fact, an undeclared driver) is a refusal, never a pass.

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
        hbs_plan::identity_refusals(&planned.plan, &registry, &profile),
        answer.refusals
    );
    assert_eq!(PreflightKind::IdentifyUnbound.as_str(), "identify-unbound");

    let quiet = Planned::of(
        "uses supply main\nuses debugger probe\ntest T\n  main.set voltage=12V limit=2A\n  probe.connect\n",
        &profile,
    );
    let answer = simulated(&quiet.runnable(), &registry, &profile, None, &[]);
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);
    assert!(hbs_plan::identity_refusals(&quiet.plan, &registry, &profile).is_empty());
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
                    unit: Some("V".into()),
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
        assert!(
            refusals
                .iter()
                .any(|(k, id, source)| *k == PreflightKind::CannotSimulate
                    && *id == "acme.sample@1"
                    && source.as_deref().is_some_and(|s| s.trim() == line.trim())),
            "{refusals:?}"
        );
    }
}
