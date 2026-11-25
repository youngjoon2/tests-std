//! The guard of stage 2 (description document, section 16.11, rows of 3.4.4): the identity of
//! the run (`identity_mismatch`, `identity_unreadable`, `identity_mismatch_after_unverifiable`,
//! F7, and the defaults of a condition's reading, F35) and the roles it opens (decision 47's
//! C4), the regions (`region_unreadable`, and decision 47's F1 and F10), the groups an endpoint
//! offered (`group_not_offered`, of calls and of subscriptions: decision 47's C5), the ratings
//! it reported (`rating_refused`) and `allow_unguarded`, on the twins of `ecu_a`. Its
//! `[identify]` reads `probe.read32 addr=0x1FFF0000 == 0xEC0A0001`, which the model puts in the
//! probe's memory.

use hbs_bench::UnguardedRef;
use hbs_catalog::fixtures::std_registry;
use hbs_catalog::{DeviceType, EffectDecl, Param, Registry};
use hbs_engine::{CallReply, EngineError, Input, UnsupportedCause, roles_to_open};
use hbs_plan::{ImageFact, ImageState, Selection};
use hbs_record::{
    ActionOutcome, EventBody, IdentityCause, IdentityNote, ImageCause, LimitRefusal, LineLimitNote,
    LineOutcome, LineValue, RefusalError, RegionNote, StreamRef, SubscribeEvent, UnfitArg,
};
use hbs_schema::fixtures::{digest, name, volts};
use hbs_schema::{AddressRange, EffectClass, Nanos, Origin, Rating, TimeSpan, Value, ValueType};

use super::{Case, assert_lines, between};
use crate::harness::{Asked, Hooked, detail, observed};

/// The std registry with its types changed by `edit`.
pub fn std_with(edit: impl FnOnce(&mut Vec<DeviceType>)) -> Registry {
    let product = std_registry();
    let mut types = product.types().to_vec();
    edit(&mut types);
    match Registry::new(types, product.units().clone()) {
        Ok(registry) => registry,
        Err(error) => panic!("the changed std types: {error:?}"),
    }
}

/// The parameter `param` of the verb `verb` of the std type named `kind`.
pub fn param_of<'t>(
    types: &'t mut [DeviceType],
    kind: &str,
    verb: &str,
    param: &str,
) -> &'t mut Param {
    let found = types
        .iter_mut()
        .filter(|declared| declared.id.name.as_str() == kind)
        .flat_map(|declared| declared.verbs.iter_mut())
        .filter(|declared| declared.name.as_str() == verb)
        .flat_map(|declared| declared.params.iter_mut())
        .find(|declared| declared.name.as_str() == param);
    match found {
        Some(found) => found,
        None => panic!("the std type {kind} has no {verb} {param}"),
    }
}

const FLASH: &str = "\
uses supply main
uses debugger probe

test Flash
  setup
    main.set voltage=12V limit=2A
    main.on
    probe.connect
  probe.load image=$dut.image.app
  teardown
    probe.halt
    main.off
";

/// The image `app` of `ecu_a` as the run's fact: present, one segment inside the flash region.
fn present() -> Vec<ImageFact> {
    vec![ImageFact {
        name: name("app"),
        state: ImageState::Present {
            digest: digest('a'),
            segments: vec![AddressRange {
                first: 0x0800_0000,
                last: 0x0800_0fff,
            }],
        },
    }]
}

fn flash() -> Case {
    Case::ecu(&[FLASH]).images(present())
}

/// The refusal of the first refused action of a run.
fn refusal(lines: &[EventBody]) -> Option<RefusalError> {
    lines.iter().find_map(|line| match line {
        EventBody::Action(action) => match &action.outcome {
            ActionOutcome::Refused(error) => Some(error.clone()),
            ActionOutcome::Issued(_) => None,
        },
        _ => None,
    })
}

/// The answer of every read of `member` replaced by `reply`.
fn answer_read(
    member: &'static str,
    reply: impl Fn(Nanos) -> CallReply + 'static,
) -> impl FnMut(&hbs_engine::CallParts, Nanos) -> Hooked {
    move |call, now| {
        if call.member.as_str() == member {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: reply(now),
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    }
}

fn int(field: &'static str, value: i128, origin: Origin) -> impl Fn(Nanos) -> CallReply {
    move |now| CallReply::Done {
        values: vec![observed(field, Value::Int(value), origin, now)],
    }
}

/// F35 and section 16.11 step 7, the identity verified: before the first `destructive` call
/// the guard reads every `[identify]` condition (cause `identity`, the action's step, before
/// the action line) with the arguments the condition wrote and then the reading's declared
/// defaults (`mask`); the call follows with its own defaults (`verify`). Catches: an identity
/// read without `mask` (the twin would refuse it), a destructive call refused while
/// `[identify]` exists, the binding's default left out of the action line.
#[test]
fn a_verified_identity_lets_the_destructive_call_through() {
    let lines = flash().lines();
    let part = between(&lines, "read probe.read32", "action probe.load");
    let expected = [
        "read probe.read32(addr=0x1FFF0000,mask=4294967295) identity @0 read32=3960078337 done",
        "action probe.load(image='../build/ecu_a/app.elf',verify=true) file/test:1 done @0",
    ];
    assert_lines(&part, &expected);
}

/// The identity is read once a run: a second `destructive` call after a verified identity
/// reads no condition again. Catches: an identity read before every destructive call.
#[test]
fn a_verified_identity_is_not_read_again() {
    let text = FLASH.replace(
        "  probe.load image=$dut.image.app\n",
        "  probe.load image=$dut.image.app\n  probe.load image=$dut.image.app\n",
    );
    let lines = Case::ecu(&[&text]).images(present()).lines();
    let reads = lines
        .iter()
        .filter(|line| line.contains(" identity "))
        .count();
    assert_eq!(reads, 1, "{lines:#?}");
}

/// `identity_mismatch` (section 16.11 step 7): a condition that reads the declared origin and
/// does not hold refuses the call with both values, writes the fault `identity_mismatch`,
/// leaves the open scopes `stopped_on_error`, and goes to the end safing: no teardown, nothing
/// else to the board. Catches: a mismatch that runs the teardown, a mismatch without the fault,
/// a mismatch that names neither value. FX-END: the mismatch is the run's end, said by its
/// `run_end` line at the refused call before the scopes are left (a mismatch that cut the last
/// test was in no line of the record that the fold reads as the cut).
#[test]
fn a_mismatched_identity_stops_the_run() {
    let run = flash()
        .hook(answer_read(
            "read32",
            int("read32", 0xDEAD, Origin::Measured),
        ))
        .run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let part = between(&lines, "read probe.read32", "safe main");
    let expected = [
        "read probe.read32(addr=0x1FFF0000,mask=4294967295) identity @0 read32=57005 done",
        "action probe.load(image='../build/ecu_a/app.elf',verify=true) file/test:1 refused:identity_mismatch",
        "fault identity_mismatch",
        "run_end identity_mismatch file/test:1 @0",
        "leave test file/test:1 stopped_on_error @0",
        "safe main done",
    ];
    assert_lines(&part, &expected);
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::IdentityMismatch(Box::new(IdentityNote {
            check: 1,
            field: name("read32"),
            expected: vec![LineValue::Known(Value::Int(0xEC0A_0001))],
            got: LineValue::Known(Value::Int(0xDEAD)),
        })))
    );
}

/// FX-ENG4 (the FX-ENG2 request 1, FR judgment D-1 widened): a mismatch that stops the run
/// before a later selected test leaves that test unrun for the mismatch (`not_run`, reason
/// `identity_mismatch`), after the scopes it left; the record folds and exits 2. Before FX-ENG4
/// the later test was not in the record at all.
#[test]
fn a_mismatched_identity_leaves_the_later_tests_unrun() {
    let text = format!("{FLASH}\ntest Later\n  expect main.output == off\n");
    let run = Case::ecu(&[&text])
        .images(present())
        .hook(answer_read(
            "read32",
            int("read32", 0xDEAD, Origin::Measured),
        ))
        .run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let unrun: Vec<_> = run
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NotRun(test) => Some((test.step.line, test.title.as_str(), test.reason)),
            _ => None,
        })
        .collect();
    assert_eq!(
        unrun,
        [(14, "Later", hbs_record::NotRunReason::IdentityMismatch)],
        "{lines:#?}"
    );
    let left = run
        .lines
        .iter()
        .position(|line| matches!(line, EventBody::Leave(_)));
    let said = run
        .lines
        .iter()
        .position(|line| matches!(line, EventBody::NotRun(_)));
    assert!(left < said, "{lines:#?}");
    let result = crate::lines::folded(&run.lines);
    assert_eq!(result.not_run.len(), 1);
    assert_eq!(
        hbs_record::exit_code(&result),
        hbs_record::ExitCode::Errored
    );
}

/// An answer a hook gives for a read at an instant.
type Answer = Box<dyn Fn(Nanos) -> CallReply>;

/// `identity_unreadable`: a read that does not end `done`, a field missing, a "not known" word
/// and a weak origin each refuse the call with `identity_unverified` and its cause; nothing
/// destructive is sent and the run goes on by its context (the body stops on the refusal, the
/// teardown runs). Catches: an unverifiable identity taken as verified or as a mismatch.
#[test]
fn an_identity_that_cannot_be_shown_refuses_the_call() {
    let state = |text: &str| match hbs_script::parse_condition(text) {
        Ok(condition) => condition,
        Err(error) => panic!("the condition {text:?}: {error:?}"),
    };
    let word = |value: &'static str, origin| {
        move |now| CallReply::Done {
            values: vec![observed("state", Value::Word(name(value)), origin, now)],
        }
    };
    let failed = |_| CallReply::Failed {
        detail: detail("failed", None),
    };
    let missing = |_| CallReply::Done { values: Vec::new() };
    let cases: Vec<(Answer, IdentityCause)> = vec![
        (Box::new(failed), IdentityCause::ReadFailed),
        (Box::new(missing), IdentityCause::FieldMissing),
        (
            Box::new(word("unknown", Origin::Measured)),
            IdentityCause::NotKnown,
        ),
        (
            Box::new(word("halted", Origin::CommandedUnconfirmed)),
            IdentityCause::OriginWeak,
        ),
    ];
    for (reply, cause) in cases {
        let run = flash()
            .dut(|dut| dut.identify = vec![state("probe.state == halted")])
            .hook(answer_read("state", reply))
            .run();
        assert_eq!(
            refusal(&run.lines),
            Some(RefusalError::IdentityUnverified { check: 1, cause }),
            "{cause:?}"
        );
        let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
        assert!(
            lines.contains(&"leave test file/test:1 stopped_on_error @0".to_owned())
                && lines
                    .iter()
                    .any(|line| line.starts_with("action probe.halt")),
            "{cause:?}: {lines:#?}"
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.starts_with("action probe.load(") || line.contains("refused")),
            "{lines:#?}"
        );
    }
}

/// An identity that could not be shown is read again by the next `destructive` call (the
/// teardown's here). Catches: an unverified identity remembered as verified, or as refused.
#[test]
fn an_unverified_identity_is_read_again() {
    let text = FLASH.replace(
        "    probe.halt\n",
        "    probe.halt\n    probe.load image=$dut.image.app\n",
    );
    let mut first = true;
    let hook = move |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "read32" && first {
            first = false;
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Failed {
                    detail: detail("failed", None),
                },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    };
    let lines = Case::ecu(&[&text]).images(present()).hook(hook).lines();
    let reads = lines
        .iter()
        .filter(|line| line.contains(" identity "))
        .count();
    assert_eq!(reads, 2, "{lines:#?}");
    assert!(
        lines.contains(
            &"action probe.load(image='../build/ecu_a/app.elf',verify=true) file/test:1/teardown done @0"
                .to_owned()
        ),
        "{lines:#?}"
    );
}

/// `identity_mismatch_after_unverifiable` (F7): every condition is read, then sorted: one known
/// wrong condition makes a mismatch even after one that could not show a match. Catches: the
/// first condition that does not pass deciding the answer (an unverified identity here).
#[test]
fn a_mismatch_after_an_unverifiable_condition_is_a_mismatch() {
    let condition = |text: &str| match hbs_script::parse_condition(text) {
        Ok(condition) => condition,
        Err(error) => panic!("the condition {text:?}: {error:?}"),
    };
    let unknown = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "state" {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Unknown {
                    cause: hbs_engine::UnknownCause::Deadline,
                    detail: detail("deadline", None),
                },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    };
    let run = flash()
        .dut(|dut| {
            dut.identify = vec![
                condition("probe.state == running"),
                condition("probe.read32 addr=0x1FFF0000 == 0xEC0A0002"),
            ];
        })
        .hook(unknown)
        .run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::IdentityMismatch(Box::new(IdentityNote {
            check: 2,
            field: name("read32"),
            expected: vec![LineValue::Known(Value::Int(0xEC0A_0002))],
            got: LineValue::Known(Value::Int(0xEC0A_0001)),
        })))
    );
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    assert!(
        lines.contains(&"fault identity_mismatch".to_owned()),
        "{lines:#?}"
    );
}

/// Without `[identify]` a `destructive` call is refused `effect_refused`, as in stage 1, and
/// nothing is read. Catches: a destructive call let through without an identity check.
#[test]
fn without_identify_a_destructive_call_is_refused() {
    let run = flash().dut(|dut| dut.identify.clear()).run();
    assert!(matches!(
        refusal(&run.lines),
        Some(RefusalError::EffectRefused { .. })
    ));
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    assert!(
        lines.iter().all(|line| !line.contains(" identity ")),
        "{lines:#?}"
    );
}

/// `region_unreadable` (section 16.11 step 5): a load whose image fact is not present, a load
/// of a path no `[image]` entry writes, and a write to an address outside the flash regions are
/// refused before anything is read or sent. Catches: a region check after the identity read, a
/// missing fact taken as inside, an address outside let through.
#[test]
fn a_region_that_cannot_be_shown_refuses_the_call() {
    let missing = vec![ImageFact {
        name: name("app"),
        state: ImageState::Missing,
    }];
    let run = Case::ecu(&[FLASH]).images(missing).run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::ImageUnavailable {
            from: "arg:image".to_owned(),
            image: Some(name("app")),
            cause: ImageCause::Missing,
        })
    );
    let other = FLASH.replace("image=$dut.image.app", "image='other.elf'");
    let run = Case::ecu(&[&other]).images(present()).run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::ImageUnavailable {
            from: "arg:image".to_owned(),
            image: None,
            cause: ImageCause::NoEntry,
        })
    );
    let write = FLASH.replace(
        "probe.load image=$dut.image.app",
        "probe.write32 addr=0x20000000 value=1",
    );
    let run = Case::ecu(&[&write]).run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::OutsideRegion(vec![RegionNote {
            from: "arg:addr".to_owned(),
            range: AddressRange {
                first: 0x2000_0000,
                last: 0x2000_0003,
            },
        }]))
    );
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    assert!(
        lines.iter().all(|line| !line.contains(" identity ")),
        "{lines:#?}"
    );
}

/// `group_not_offered` (section 16.11 step 2, "읽기의 거부"): a member of a group the opened
/// endpoint did not report is refused when it is called: a verb with `group_not_offered` and
/// no call; a reading with a refused `read` line and an erring check. Catches: a group check
/// left to the planner, a refused read that is sent or written as the device's refusal.
#[test]
fn a_member_of_a_group_not_offered_is_refused() {
    let run = flash()
        .opened(|opened| {
            if opened.role.as_str() == "probe" {
                opened.groups.retain(|group| group.as_str() != "flash");
            }
        })
        .run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::GroupNotOffered {
            group: name("flash"),
        })
    );
    assert!(run.calls.iter().all(|call| call.member.as_str() != "load"));
    let text = "uses debugger probe\n\ntest Symbol\n  expect probe.var name=\"boot_state\" == 3\n";
    let lines = Case::ecu(&[text])
        .opened(|opened| opened.groups.clear())
        .lines();
    let part = between(&lines, "read probe.var", "leave test");
    let expected = [
        "read probe.var(name=\"boot_state\") line @- refused:group_not_offered",
        "verdict expect file/test:1 error samples=0",
        "leave test file/test:1 stopped_on_error @0",
    ];
    assert_lines(&part, &expected);
}

/// `rating_refused` (section 16.11 step 4): the effective limit of an argument is the binding
/// narrowed by the rating the endpoint reported; a value between the rating and the binding is
/// refused `above_max` with the limit `rating` and the rating's maximum, and nothing is called.
/// Catches: a rating ignored, a refusal that names the profile's limit.
#[test]
fn a_value_above_the_rating_is_refused() {
    let text = "uses supply main\n\ntest Rated\n  main.set voltage=15V limit=2A\n";
    let run = Case::ecu(&[text])
        .opened(|opened| {
            if opened.role.as_str() == "main" {
                opened.ratings = vec![Rating {
                    kind: name("voltage"),
                    min: None,
                    max: volts(14, 0),
                }];
            }
        })
        .run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::LimitRefused(vec![LimitRefusal::AboveMax(
            LineLimitNote::from(hbs_schema::LimitNote {
                limit: "rating".to_owned(),
                limit_kind: name("voltage"),
                bound: volts(14, 0),
                got: volts(15, 0),
                from: "arg:voltage".to_owned(),
            })
        )]))
    );
    assert!(run.calls.iter().all(|call| call.member.as_str() != "set"));
    // Under the rating's maximum the profile's limit holds: 15 V of a 30 V twin passes.
    let run = Case::ecu(&[text]).run();
    assert_eq!(refusal(&run.lines), None);
}

/// F2: catches treating the instrument's minimum as an allowed DUT-minimum warning.
#[test]
fn instrument_minimum_refuses_but_dut_minimum_is_only_noted() {
    let text = "uses supply main\n\ntest Rated\n  main.set voltage=4V limit=2A\n";
    for (minimum, refused) in [(5, true), (4, false), (3, false)] {
        let run = Case::ecu(&[text])
            .opened(move |opened| {
                if opened.role.as_str() == "main" {
                    opened.ratings = vec![Rating {
                        kind: name("voltage"),
                        min: Some(volts(minimum, 0)),
                        max: volts(30, 0),
                    }];
                }
            })
            .run();
        if refused {
            assert_eq!(
                refusal(&run.lines),
                Some(RefusalError::LimitRefused(vec![
                    LimitRefusal::BelowRatingMin(
                        hbs_schema::LimitNote {
                            limit: "rating".to_owned(),
                            limit_kind: name("voltage"),
                            bound: volts(5, 0),
                            got: volts(4, 0),
                            from: "arg:voltage".to_owned(),
                        }
                        .into()
                    ),
                ]))
            );
            assert!(!called(&run, "set"));
        } else {
            assert_eq!(refusal(&run.lines), None);
            assert!(called(&run, "set"));
            assert!(
                run.lines
                    .iter()
                    .any(|body| matches!(body, EventBody::Action(action)
                if action.verb == name("set") && !action.below_min.is_empty()))
            );
        }
    }
}

/// F3: catches checking the first address alone, treating absent width as one byte, and
/// saturating overflow. Adjacent regions cannot be joined into a larger permitted write.
#[test]
fn address_writes_require_a_known_whole_span_inside_one_region() {
    use hbs_record::WriteSpanCause;
    for (address, width, expected) in [
        (0x0800_0000, Some(4), None),
        (0x0800_0001, Some(4), None),
        (0x0800_0000, None, Some(WriteSpanCause::Missing)),
        (0x0800_0000, Some(0), Some(WriteSpanCause::Zero)),
        (u64::MAX, Some(4), Some(WriteSpanCause::Overflow)),
    ] {
        let text = FLASH.replace(
            "probe.load image=$dut.image.app",
            &format!("probe.write32 addr=0x{address:x} value=1"),
        );
        let mut case = Case::ecu(&[&text]).engine_dut(|dut| {
            for role in &mut dut.roles {
                if role.name == name("probe") {
                    role.flash_regions = vec![
                        AddressRange {
                            first: 0x0800_0000,
                            last: 0x0800_0003,
                        },
                        AddressRange {
                            first: 0x0800_0004,
                            last: 0x0800_0007,
                        },
                    ];
                }
            }
        });
        case.registry = std_with(|types| {
            for kind in types {
                for verb in &mut kind.verbs {
                    if kind.id.name.as_str() == "debugger" && verb.name == name("write32") {
                        verb.spans = width
                            .map(|bytes| hbs_catalog::WriteSpan {
                                param: name("addr"),
                                bytes,
                            })
                            .into_iter()
                            .collect();
                    }
                }
            }
        });
        let run = case
            .hook(|call, now| {
                if call.member == name("write32") {
                    Hooked::Instead(Input::Reply {
                        serial: call.serial,
                        reply: CallReply::Done { values: Vec::new() },
                        at: TimeSpan {
                            start: now,
                            end: now,
                        },
                    })
                } else {
                    Hooked::Twin
                }
            })
            .run();
        if let Some(cause) = expected {
            assert_eq!(
                refusal(&run.lines),
                Some(RefusalError::SpanUnavailable {
                    from: "arg:addr".to_owned(),
                    got: Box::new(Value::Address(address).into()),
                    cause
                })
            );
        } else if address == 0x0800_0001 {
            assert_eq!(
                refusal(&run.lines),
                Some(RefusalError::OutsideRegion(vec![RegionNote {
                    from: "arg:addr".to_owned(),
                    range: AddressRange {
                        first: address,
                        last: address + 3
                    }
                }]))
            );
        } else {
            assert_eq!(refusal(&run.lines), None);
        }
        assert_eq!(
            called(&run, "write32"),
            expected.is_none() && address == 0x0800_0000
        );
    }
}

/// `ecu_a`'s probe needs the group `script` as well (the planner sees the group a line uses).
fn needs_script(dut: &mut hbs_bench::DutProfile) {
    for role in &mut dut.roles {
        if role.name.as_str() == "probe" {
            role.needs.push(name("script"));
        }
    }
}

/// `allow_unguarded` (section 16.11 step 1): an `unguarded` verb passes only when the engine's
/// profile names it for that role; another role's entry leaves it `effect_refused`, whatever
/// the profile the plan was built against allowed. Catches:
/// an allowance that is ignored, one read by the verb's name alone.
#[test]
fn allow_unguarded_lets_the_named_call_through() {
    let text = "uses debugger probe\n\ntest Script\n  probe.run text=\"go\"\n";
    let done = |call: &hbs_engine::CallParts, now: Nanos| {
        if call.member.as_str() == "run" {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done { values: Vec::new() },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    };
    let allowed = |role: &str| UnguardedRef {
        role: name(role),
        vendor: None,
        verb: name("run"),
    };
    let script = |opened: &mut hbs_engine::OpenedRole| opened.groups.push(name("script"));
    let run = Case::ecu(&[text])
        .dut(|dut| {
            dut.allow_unguarded = vec![allowed("probe")];
            needs_script(dut);
        })
        .opened(script)
        .hook(done)
        .run();
    assert_eq!(refusal(&run.lines), None);
    assert!(run.calls.iter().any(|call| call.member.as_str() == "run"));
    // The plan is built against the profile that allows it; the engine is given one whose
    // entry names another role.
    let run = Case::ecu(&[text])
        .dut(|dut| {
            dut.allow_unguarded = vec![allowed("probe")];
            needs_script(dut);
        })
        .engine_dut(|dut| dut.allow_unguarded = vec![allowed("main")])
        .opened(script)
        .run();
    assert!(matches!(
        refusal(&run.lines),
        Some(RefusalError::EffectRefused { .. })
    ));
}

/// Whether the run made a call of `member`.
fn called(run: &crate::harness::Ran, member: &str) -> bool {
    run.calls.iter().any(|call| call.member.as_str() == member)
}

/// F1 of decision 47 (section 16.11 steps 4 and 5, section 3): a plan built against another
/// declaration of the same type id holds a value of another type than the engine's declaration
/// gives an `address` or an `image` argument (an integer address, a text image). The guard holds
/// every value against the engine's declaration, so the call is refused `arg_unfit` with that
/// value before any region, identity read or call, fail-closed as a limit's `incomparable` is.
/// Catches: an address or image argument whose value is not an address or a path let past the
/// region check (an open arm), a type taken from the plan, the identity read or the call made.
#[test]
fn an_address_or_image_argument_of_another_type_is_refused() {
    let write = FLASH.replace(
        "probe.load image=$dut.image.app",
        "probe.write32 addr=0x20000000 value=1",
    );
    let int_address = std_with(|types| {
        param_of(types, "debugger", "write32", "addr").value_type = ValueType::Int;
    });
    let run = Case::ecu(&[&write]).plan_registry(int_address).run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::ArgUnfit(vec![UnfitArg {
            from: "arg:addr".to_owned(),
            got: LineValue::Known(Value::Int(0x2000_0000)),
        }]))
    );
    assert!(
        !called(&run, "write32") && !called(&run, "read32"),
        "{:?}",
        run.members()
    );
    let load = FLASH.replace("image=$dut.image.app", "image='../build/ecu_a/app.elf'");
    let text_image = std_with(|types| {
        param_of(types, "debugger", "load", "image").value_type = ValueType::Text;
    });
    let run = Case::ecu(&[&load])
        .images(present())
        .plan_registry(text_image)
        .run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::ArgUnfit(vec![UnfitArg {
            from: "arg:image".to_owned(),
            got: LineValue::Known(Value::Text("../build/ecu_a/app.elf".to_owned())),
        }]))
    );
    assert!(
        !called(&run, "load") && !called(&run, "read32"),
        "{:?}",
        run.members()
    );
}

/// F10 of decision 47 (section 16.11 step 5): every segment of the image must lie wholly inside
/// a flash region: an image with one segment inside and one across the region's end is refused
/// `outside_region` with the segment across, and an image the reader could not read is refused
/// `image_unavailable` with the cause `unreadable`; neither reads the identity or loads.
/// Catches: the segments not checked, only the first segment checked, a segment held by its
/// first address alone, an unreadable image taken as missing or as present.
#[test]
fn an_image_across_a_region_or_unreadable_is_refused() {
    let across = AddressRange {
        first: 0x080F_F000,
        last: 0x0810_0FFF,
    };
    let present_across = vec![ImageFact {
        name: name("app"),
        state: ImageState::Present {
            digest: digest('a'),
            segments: vec![
                AddressRange {
                    first: 0x0800_0000,
                    last: 0x0800_0FFF,
                },
                across,
            ],
        },
    }];
    let run = Case::ecu(&[FLASH]).images(present_across).run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::OutsideRegion(vec![RegionNote {
            from: "arg:image".to_owned(),
            range: across,
        }]))
    );
    assert!(
        !called(&run, "load") && !called(&run, "read32"),
        "{:?}",
        run.members()
    );
    let unreadable = vec![ImageFact {
        name: name("app"),
        state: ImageState::Unreadable {
            detail: "not an image file".to_owned(),
        },
    }];
    let run = Case::ecu(&[FLASH]).images(unreadable).run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::ImageUnavailable {
            from: "arg:image".to_owned(),
            image: Some(name("app")),
            cause: ImageCause::Unreadable,
        })
    );
    assert!(!called(&run, "load"), "{:?}", run.members());
}

/// C5 of decision 47 (section 16.11 "읽기 호출"): a subscription passes the group check as a
/// call does. The event reading `main.trip` of the group `protection`, which the opened
/// endpoint did not report, is not subscribed: nothing is asked of the host, its `subscribe`
/// line has no time, the outcome `not_sent` and the detail `group_not_offered` with the group,
/// and the line that observes it is inconclusive (observation gap, E2). A `start` of a stream of
/// a group not reported fails with that detail (H3). Catches: a subscription that skips the
/// group check, a refused subscription asked for anyway, recorded as another's refusal or not
/// at all, an observer armed on it.
#[test]
fn a_subscription_of_a_group_not_offered_is_not_asked_for() {
    let text = "\
uses supply main

test Trip
  main.set voltage=12V limit=2A
  main.on
    within 1 s
      never main.trip
  main.off
";
    let run = Case::ecu(&[text])
        .opened(|opened| {
            if opened.role.as_str() == "main" {
                opened.groups.clear();
            }
        })
        .run();
    assert!(
        run.asked
            .iter()
            .all(|asked| !matches!(asked, Asked::Subscribe(..) | Asked::Mark(_))),
        "{:?}",
        run.asked
    );
    let subscribed: Vec<&SubscribeEvent> = run
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Subscribe(line) => Some(line),
            _ => None,
        })
        .collect();
    assert_eq!(
        subscribed,
        [&SubscribeEvent {
            stream: StreamRef(1),
            role: name("main"),
            reading: name("trip"),
            t: None,
            clock: None,
            outcome: LineOutcome::NotSent,
            detail: Some(detail("group_not_offered", Some("protection"))),
        }]
    );
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    assert!(
        lines.iter().any(|line| line
            .starts_with("verdict never file/test:1 inconclusive:observation_gap [0,1000]")),
        "{lines:#?}"
    );
    let started = "uses supply main\n\ntest Telemetry\n  start main.telemetry as t\n  stop t\n";
    let run = Case::ecu(&[started])
        .dut(|dut| {
            for role in &mut dut.roles {
                if role.name.as_str() == "main" {
                    role.needs.push(name("telemetry"));
                }
            }
        })
        .run();
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let part = between(&lines, "subscribe s1", "resource stop");
    assert_lines(
        &part,
        &[
            "subscribe s1 main.telemetry not_sent",
            "resource start t failed file/test:1",
            "resource stop t not_started file/test:1",
        ],
    );
    let resource = run.lines.iter().find_map(|line| match line {
        EventBody::Resource(line) => line.detail.clone(),
        _ => None,
    });
    assert_eq!(
        resource,
        Some(detail("group_not_offered", Some("telemetry")))
    );
    assert!(
        run.asked
            .iter()
            .all(|asked| !matches!(asked, Asked::Subscribe(..))),
        "{:?}",
        run.asked
    );
}

/// C4 of decision 47 (section 16.9): when a part the run runs holds a `destructive` call, the
/// roles the profile's `[identify]` conditions read are opened, also one only a test the
/// selection leaves out uses, and the identity is read on it before that call. A run that
/// holds no destructive call does not open them for the identity. Catches: roles to open that
/// leave the identity's role closed (its read then names a role the run did not open), identity
/// roles opened for a run without a destructive call.
#[test]
fn a_destructive_call_opens_the_roles_its_identity_reads() {
    let text = "\
uses relay ign
uses debugger probe
uses supply main

test Flash
  probe.write32 addr=0x08000000 value=1

test Relay
  ign.close

test Power
  main.off
";
    let identify = |dut: &mut hbs_bench::DutProfile| {
        dut.identify = vec![match hbs_script::parse_condition("ign.state == open") {
            Ok(condition) => condition,
            Err(error) => panic!("the condition: {error:?}"),
        }];
    };
    let flash = Case::ecu(&[text]).dut(identify).selected(vec![0]);
    assert_eq!(
        roles_to_open(&flash.plan(), &flash.registry, &flash.dut),
        Ok(vec![name("ign"), name("probe")])
    );
    let power = Case::ecu(&[text]).dut(identify).selected(vec![2]);
    assert_eq!(
        roles_to_open(&power.plan(), &power.registry, &power.dut),
        Ok(vec![name("main")])
    );
    let state = |now| CallReply::Done {
        values: vec![observed(
            "state",
            Value::Word(name("open")),
            Origin::Measured,
            now,
        )],
    };
    let lines = flash.hook(answer_read("state", state)).lines();
    let part = between(&lines, "read ign.state", "action probe.write32");
    assert_eq!(part.len(), 2, "{lines:#?}");
    assert_eq!(part[0], "read ign.state identity @0 state=open done");
    assert!(
        part[1].starts_with("action probe.write32(addr=0x8000000,value=1) file/test:1 "),
        "{lines:#?}"
    );
}

/// The image `app` of `ecu_a` as the run's fact: read, with no segment (an Intel HEX of an end
/// record only, an ELF without a loadable segment of file size above zero).
fn without_segments() -> Vec<ImageFact> {
    vec![ImageFact {
        name: name("app"),
        state: ImageState::Present {
            digest: digest('a'),
            segments: Vec::new(),
        },
    }]
}

/// The engine's profile with no flash region on any role (the plan was built with them).
fn regionless(dut: &mut hbs_bench::DutProfile) {
    for role in &mut dut.roles {
        role.flash_regions.clear();
    }
}

/// Safety-1 of the stage-wide review (section 16.11 step 5): an image that was read and has no
/// segment does not pass the region check by having nothing to hold. Its load is refused
/// `image_unavailable` with the cause `no_segments`, on a role with flash regions and on one
/// without, before the identity is read; on a role without regions an image with a segment is
/// `outside_region`. Mutations caught: the segments' loop over none taken as inside (the load
/// sent after the identity read), the refusal after the identity read, a role without regions
/// let through.
#[test]
fn an_image_without_a_segment_is_refused_whatever_the_regions() {
    let no_segments = Some(RefusalError::ImageUnavailable {
        from: "arg:image".to_owned(),
        image: Some(name("app")),
        cause: ImageCause::NoSegments,
    });
    let run = Case::ecu(&[FLASH]).images(without_segments()).run();
    assert_eq!(refusal(&run.lines), no_segments);
    assert!(
        !called(&run, "load") && !called(&run, "read32"),
        "{:?}",
        run.members()
    );
    let run = Case::ecu(&[FLASH])
        .images(without_segments())
        .engine_dut(regionless)
        .run();
    assert_eq!(refusal(&run.lines), no_segments);
    assert!(
        !called(&run, "load") && !called(&run, "read32"),
        "{:?}",
        run.members()
    );
    let run = Case::ecu(&[FLASH])
        .images(present())
        .engine_dut(regionless)
        .run();
    assert_eq!(
        refusal(&run.lines),
        Some(RefusalError::OutsideRegion(vec![RegionNote {
            from: "arg:image".to_owned(),
            range: AddressRange {
                first: 0x0800_0000,
                last: 0x0800_0fff,
            },
        }]))
    );
    assert!(!called(&run, "load"), "{:?}", run.members());
}

/// The std registry with `supply@1`'s safe verb `off` made `destructive`, built by hand: since
/// the rule of the safe verb (contract change S3-CS, `hbs_catalog.md` 26.1, gate item I3) no
/// type of a pack place may declare that, and the std pack does not.
fn destructive_off() -> Registry {
    std_with(|types| {
        for kind in types
            .iter_mut()
            .filter(|kind| kind.id.name.as_str() == "supply")
        {
            for verb in kind
                .verbs
                .iter_mut()
                .filter(|verb| verb.name.as_str() == "off")
            {
                verb.effect = EffectDecl::Always(EffectClass::Destructive);
            }
        }
    })
}

/// A test whose only `destructive` call would be the release of the holding `main.on` takes:
/// no line of the plan is `destructive`.
const POWER: &str = "\
uses supply main
uses debugger probe

test Power
  main.set voltage=12V limit=2A
  main.on
";

/// `POWER` with `off` destructive.
fn power(text: &str) -> Case {
    let mut case = Case::ecu(&[text]);
    case.registry = destructive_off();
    case
}

/// The refusal of a type whose safe verb is `destructive` (S3-C decisions 14, R1): it breaks
/// the rule of the safe verb (`hbs_catalog.md` 26.1), so the engine runs no plan with it.
fn destructive_safe_verb() -> EngineError {
    EngineError::Unsupported {
        role: name("main"),
        member: name("off"),
        cause: UnsupportedCause::SafeVerbRule,
    }
}

/// Safety-2 of the stage-wide review asked a release whose safe verb is `destructive` to read
/// the identity first (section 16.11 step 7, H2, HB-21). Since the rule of the safe verb
/// (contract change S3-CS, gate item I3, S3-C decisions 14 R1) such a type is not run at all:
/// `Engine::new` refuses it `Unsupported` with the role, the safe verb and `SafeVerbRule`,
/// whether or not a test the selection left out uses another role, so nothing of the plan is
/// run and no identity is read. Mutations caught: the type let through because no line of the
/// plan is `destructive` (the release then called), the refusal only for a selected test.
/// (Named for what it holds since the fix round of S3-CS, review F8.)
#[test]
fn a_type_with_a_destructive_safe_verb_is_refused_by_engine_new() {
    let case = power(POWER);
    assert_eq!(
        super::answer(case.plan(), case.registry.clone(), case.dut.clone()),
        Err(destructive_safe_verb())
    );
    let text = format!("{POWER}\ntest Halt\n  probe.halt\n");
    let selected = power(&text).selected(vec![1]);
    assert_eq!(
        super::answer(
            selected.plan(),
            selected.registry.clone(),
            selected.dut.clone()
        ),
        Err(destructive_safe_verb())
    );
}

/// Safety-2 of the stage-wide review asked an identity mismatch read before a `destructive`
/// release to stop the run (section 16.11 step 7). Since the rule of the safe verb (S3-C
/// decisions 14 R1) the type is refused before anything is opened: `roles_to_open` gives the
/// same refusal as `Engine::new`, so the host opens no role, reads no identity and calls no safe
/// verb. Mutations caught: `roles_to_open` answering roles to open for a type `Engine::new`
/// refuses (the host would open the device and then stop as an internal fault). (Named for
/// what it holds since the fix round of S3-CS, review F8.)
#[test]
fn roles_to_open_refuses_a_destructive_safe_verb_before_opening_a_role() {
    let case = power(POWER);
    assert_eq!(
        roles_to_open(&case.plan(), &case.registry, &case.dut),
        Err(destructive_safe_verb())
    );
}

/// E2e-1 of the stage-wide review (section 16.11 "조건의 묶음"): `Engine::new` binds the
/// conditions of `[identify]` by the planner's rule, so a condition preflight refuses
/// (`hbs_plan::identity_refusals`) is the one the engine does not take, and one preflight
/// passes the engine takes: a parameter the reading does not declare, an event reading, a role
/// the plan does not bind. Mutations caught: the engine binding by another rule than
/// preflight's (a condition preflight passes refused, or the reverse).
#[test]
fn the_engine_binds_the_identity_by_the_rule_preflight_holds() {
    let cases = [
        ("probe.read32 adr=0x1FFF0000 == 0xEC0A0001", Some("probe")),
        ("main.trip == ocp", Some("main")),
        ("uart.state == open", Some("uart")),
        ("probe.read32 addr=0x1FFF0000 == 0xEC0A0001", None),
    ];
    for (text, refused) in cases {
        let condition = match hbs_script::parse_condition(text) {
            Ok(condition) => condition,
            Err(error) => panic!("{text}: {error:?}"),
        };
        let case = flash().dut(|dut| dut.identify = vec![condition]);
        let plan = case.plan();
        // No selection: every test of the plan applies, as in the plan the engine is given.
        let preflight = hbs_plan::identity_refusals(
            plan.plan(),
            &case.registry,
            &case.dut,
            &Selection::default(),
        );
        let engine = super::answer(plan, case.registry.clone(), case.dut.clone());
        match refused {
            Some(role) => {
                assert_eq!(preflight.len(), 1, "{text}");
                assert_eq!(
                    engine,
                    Err(hbs_engine::EngineError::ContextMismatch { role: name(role) }),
                    "{text}"
                );
            }
            None => {
                assert!(preflight.is_empty(), "{text}: {preflight:?}");
                assert_eq!(engine, Ok(()), "{text}");
            }
        }
    }
}
