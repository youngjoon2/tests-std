//! The guard of stage 2 (description document, section 16.11, rows of 3.4.4): the identity of
//! the run (`identity_mismatch`, `identity_unreadable`, `identity_mismatch_after_unverifiable`,
//! F7, and the defaults of a condition's reading, F35), the regions (`region_unreadable`), the
//! groups an endpoint offered (`group_not_offered`), the ratings it reported (`rating_refused`)
//! and `allow_unguarded`, on the twins of `ecu_a`. Its `[identify]` reads
//! `probe.read32 addr=0x1FFF0000 == 0xEC0A0001`, which the model puts in the probe's memory.

use hbs_bench::UnguardedRef;
use hbs_engine::{CallReply, Input};
use hbs_plan::{ImageFact, ImageState};
use hbs_record::{
    ActionOutcome, EventBody, IdentityCause, IdentityNote, ImageCause, LimitRefusal, LineLimitNote,
    LineValue, RefusalError, RegionNote,
};
use hbs_schema::fixtures::{digest, name, volts};
use hbs_schema::{AddressRange, Nanos, Origin, Rating, TimeSpan, Value};

use super::{Case, assert_lines, between};
use crate::harness::{Hooked, detail, observed};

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
/// a mismatch that names neither value.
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
                last: 0x2000_0000,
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
