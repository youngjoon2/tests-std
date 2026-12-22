//! `safety_fingerprint_text` (`hbs_bench.md` 22): the text of `ecu_a` on `desk3`, written by
//! hand from the line table; what changes it and what does not; the order; the quoting and
//! the refusal of a control character.

use hbs_bench::fixtures::{bench_desk3, dut_ecu_a, dut_ecu_b, dut_rig_a, opened_desk3, rail};
use hbs_bench::{
    DutProfile, FingerprintError, IdentityNote, ImageFormat, ResolvedRole, RoleLimit, RoleType,
    UnguardedRef, Var, VarValue, resolve_wiring, safety_fingerprint_text,
};
use hbs_schema::fixtures::{amps, millis, name, type_id, type_name, volts};
use hbs_schema::{AddressRange, Spanned};
use hbs_text::ByteRange;

fn wiring_ecu_a() -> Vec<ResolvedRole> {
    let types: Vec<RoleType> = [
        ("main", "supply"),
        ("ign", "relay"),
        ("probe", "debugger"),
        ("uart", "console"),
        ("bus", "can"),
    ]
    .into_iter()
    .map(|(role, type_of)| RoleType {
        role: name(role),
        type_id: type_id(type_of, 1),
    })
    .collect();
    let wiring = resolve_wiring(&bench_desk3(), &dut_ecu_a(), &types, &opened_desk3());
    assert!(wiring.problems.is_empty(), "{:?}", wiring.problems);
    wiring.roles
}

fn notes() -> Vec<IdentityNote> {
    vec![
        IdentityNote {
            device: name("relay1"),
            state: "none declared".to_owned(),
            reported: None,
        },
        IdentityNote {
            device: name("psu1"),
            state: "match".to_owned(),
            reported: Some("RIGOL \"DP832\" \\ EXAMPLE0001".to_owned()),
        },
    ]
}

fn text_of(profile: &DutProfile, wiring: &[ResolvedRole], notes: &[IdentityNote]) -> String {
    safety_fingerprint_text(profile, wiring, notes)
        .unwrap_or_else(|error| panic!("no text: {error:?}"))
}

/// The whole text, line by line from the table of 22, sorted by bytes.
#[test]
fn the_text_of_ecu_a_on_desk3_is_the_table_of_lines_sorted() {
    let expected = concat!(
        "hbs-safety 1\n",
        "allow_unguarded -\n",
        "identity psu1 state=\"match\" reported=\"RIGOL \\\"DP832\\\" \\\\ EXAMPLE0001\"\n",
        "identity relay1 state=\"none declared\" reported=-\n",
        "idle_limit -\n",
        "pause_limit 10min\n",
        "rail vbat nominal=12V min=6V max=16V max_current=3A\n",
        "role bus type=can needs=- feeds=- switches=- safe=- limits=- flash_regions=-\n",
        "role ign type=relay needs=- feeds=- switches=vbat safe=open limits=- flash_regions=-\n",
        "role main type=supply needs=protection feeds=vbat switches=- safe=- limits=- flash_regions=-\n",
        "role probe type=debugger needs=flash,symbols feeds=- switches=- safe=leave limits=- flash_regions=0x0000000008000000..0x00000000080FFFFF\n",
        "role uart type=console needs=- feeds=- switches=- safe=- limits=- flash_regions=-\n",
        "safe_order ign,main\n",
        "wire bus can1 can -\n",
        "wire ign relay1 relays 2\n",
        "wire main psu1 out ch1\n",
        "wire probe t32 debug -\n",
        "wire uart con1 serial -\n",
    );
    assert_eq!(text_of(&dut_ecu_a(), &wiring_ecu_a(), &notes()), expected);
}

/// A limit a role binds with `limits` is a line; the role names its binding; a pack unit is
/// spelled with its symbol.
#[test]
fn a_named_limit_bound_by_a_role_is_a_line() {
    let expected = concat!(
        "hbs-safety 1\n",
        "allow_unguarded -\n",
        "idle_limit -\n",
        "limit fan_speed min=- max=3000rpm\n",
        "pause_limit -\n",
        "rail vbat nominal=12V min=11V max=13V max_current=2A\n",
        "role cooler type=demo.fan needs=- feeds=- switches=- safe=- limits=speed:fan_speed flash_regions=-\n",
        "role main type=supply needs=- feeds=vbat switches=- safe=- limits=- flash_regions=-\n",
        "safe_order cooler,main\n",
    );
    assert_eq!(text_of(&dut_rig_a(), &[], &[]), expected);
}

/// What is not in the list leaves the text as it is: variables, images, features, the model,
/// procedures, the identity check, a role's target, the name and `extends`, and a rail or a
/// limit that no role uses.
#[test]
fn what_the_list_leaves_out_does_not_change_the_text() {
    let base = dut_ecu_a();
    let text = text_of(&base, &wiring_ecu_a(), &notes());
    let at = ByteRange { start: 0, end: 0 };
    let mut changed = Vec::new();
    changed.push(DutProfile {
        vars: vec![Var {
            name: name("boot_banner"),
            value: VarValue::Text("OTHER".to_owned()),
        }],
        ..base.clone()
    });
    changed.push(DutProfile {
        images: Vec::new(),
        features: vec![name("other")],
        sim: None,
        procedures: Some(Spanned {
            value: "dut.hbt".to_owned(),
            range: at,
        }),
        command_sets: Vec::new(),
        identify: Vec::new(),
        name: name("renamed"),
        extends: Some(Spanned {
            value: name("base"),
            range: at,
        }),
        ..base.clone()
    });
    let mut without_target = base.clone();
    without_target.roles[2].target = None;
    changed.push(without_target);
    let mut unused = base.clone();
    unused.rails.push(rail(
        name("vaux"),
        volts(5, 0),
        volts(4, 0),
        volts(6, 0),
        amps(1, 0),
    ));
    unused.limits.push(hbs_bench::Limit {
        name: name("spare"),
        min: None,
        max: volts(1, 0),
    });
    changed.push(unused);
    changed.push(dut_ecu_b_without_rail(&base));
    for profile in changed {
        assert_eq!(text_of(&profile, &wiring_ecu_a(), &notes()), text);
    }
}

/// `ecu_b`'s resolved profile with `ecu_a`'s rail: only the leaf's name, `extends`, images,
/// variables and `inherited` differ, none of which is in the text.
fn dut_ecu_b_without_rail(ecu_a: &DutProfile) -> DutProfile {
    DutProfile {
        rails: ecu_a.rails.clone(),
        ..dut_ecu_b()
    }
}

/// Each item of the list changes the text: a rail value, a role's type, groups, rails, safe
/// word, bindings and flash regions, `safe_order` (its order too), `allow_unguarded`, the two
/// limits, a wire, an identity note.
#[test]
fn every_item_of_the_list_changes_the_text() {
    let base = dut_ecu_a();
    let wiring = wiring_ecu_a();
    let text = text_of(&base, &wiring, &notes());
    let mut profiles = Vec::new();
    let mut edit = |change: &dyn Fn(&mut DutProfile)| {
        let mut profile = base.clone();
        change(&mut profile);
        profiles.push(profile);
    };
    edit(&|p| p.rails[0].max = volts(17, 0));
    edit(&|p| p.rails[0].nominal = volts(120, 1));
    edit(&|p| p.roles[0].type_name = type_name("acme.supply"));
    edit(&|p| p.roles[0].needs.push(name("trim")));
    edit(&|p| p.roles[0].feeds = None);
    edit(&|p| p.roles[1].switches = None);
    edit(&|p| p.roles[1].safe = None);
    edit(&|p| {
        p.roles[3].limits.push(RoleLimit {
            kind: name("baud"),
            limit: name("fast"),
        })
    });
    edit(&|p| {
        p.roles[2].flash_regions[0] = AddressRange {
            first: 0x0800_0000,
            last: 0x0807_FFFF,
        }
    });
    edit(&|p| p.safe_order = Some(vec![name("main"), name("ign")]));
    edit(&|p| p.safe_order = None);
    edit(&|p| {
        p.allow_unguarded.push(UnguardedRef {
            role: name("probe"),
            vendor: Some(name("lauterbach")),
            verb: name("practice"),
        })
    });
    edit(&|p| p.pause_limit = None);
    edit(&|p| p.idle_limit = Some(millis(500, 0)));
    for profile in &profiles {
        assert_ne!(text_of(profile, &wiring, &notes()), text, "{profile:?}");
    }
    let mut moved = wiring.clone();
    moved[0].channel = Some("ch2".to_owned());
    assert_ne!(text_of(&base, &moved, &notes()), text);
    let mut fewer = wiring.clone();
    fewer.pop();
    assert_ne!(text_of(&base, &fewer, &notes()), text);
    let mut mismatch = notes();
    mismatch[0].state = "mismatch".to_owned();
    assert_ne!(text_of(&base, &wiring, &mismatch), text);
    assert_ne!(text_of(&base, &wiring, &notes()[..1]), text);
}

/// The lines are sorted, so the order of the roles, wires and notes given does not change the
/// text; the order inside a list is written as given.
#[test]
fn the_order_of_the_input_is_not_in_the_text() {
    let base = dut_ecu_a();
    let wiring = wiring_ecu_a();
    let text = text_of(&base, &wiring, &notes());
    let mut reversed = base.clone();
    reversed.roles.reverse();
    let mut wires = wiring.clone();
    wires.reverse();
    let mut identities = notes();
    identities.reverse();
    assert_eq!(text_of(&reversed, &wires, &identities), text);
    let mut needs = base.clone();
    needs.roles[2].needs.reverse();
    assert_ne!(text_of(&needs, &wiring, &notes()), text);
}

/// A text a device gave with a control character cannot stand on one line: the note's or the
/// wire's text is refused, naming the device or the role.
#[test]
fn a_control_character_in_a_given_text_is_refused() {
    let base = dut_ecu_a();
    let wiring = wiring_ecu_a();
    let mut state = notes();
    state[1].state = "match\nrole main type=supply".to_owned();
    assert_eq!(
        safety_fingerprint_text(&base, &wiring, &state),
        Err(FingerprintError::ControlCharacter {
            item: "psu1".to_owned(),
        })
    );
    let mut reported = notes();
    reported[1].reported = Some("DP832\t1".to_owned());
    assert_eq!(
        safety_fingerprint_text(&base, &wiring, &reported),
        Err(FingerprintError::ControlCharacter {
            item: "psu1".to_owned(),
        })
    );
    let mut channel = wiring.clone();
    channel[0].channel = Some("ch1\u{7}".to_owned());
    assert_eq!(
        safety_fingerprint_text(&base, &channel, &notes()),
        Err(FingerprintError::ControlCharacter {
            item: "main".to_owned(),
        })
    );
}

/// The declared format of an image is not in the text: `image` is not (22, 31.5), so
/// declaring a format, another one or none leaves the text as it was.
#[test]
fn an_image_format_does_not_change_the_text() {
    let base = dut_ecu_a();
    let text = text_of(&base, &wiring_ecu_a(), &notes());
    for format in [
        Some(ImageFormat::Elf),
        Some(ImageFormat::IntelHex),
        Some(ImageFormat::Binary),
    ] {
        let mut declared = base.clone();
        for image in &mut declared.images {
            image.format = format;
            image.base = Some(0x0800_0000);
        }
        assert_ne!(declared, base);
        assert_eq!(text_of(&declared, &wiring_ecu_a(), &notes()), text);
    }
}
