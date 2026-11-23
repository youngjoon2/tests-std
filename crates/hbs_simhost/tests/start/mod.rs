//! The start (`hbs_sim.md` sections 18, 18.1, 19, 19.1 and 24): every usage error of the argument
//! vector and every failure of the start order ends the host before it serves, with code 2,
//! nothing on stdout and a line on stderr; the chain of the DUT profile and the units input start
//! a session. Each case gets the first requests of a session on stdin, so a host that served
//! anyway would answer them; the control cases with the same stdin show that they are answered
//! when the start succeeds. The inputs are those of the re-issued sessions (the stage-2
//! `supply.type.toml`, `board_a`, `hbs_wire.md` 21.1) and of the demo project (`rig_a`, the pack
//! type `demo.fan` and its units input, `hbs_wire.md` 20.1).
//!
//! The slip these catch: a host that serves from part of its inputs, from a file whose bytes
//! do not have the digest the argument gives, from inputs in another order or of another
//! kind, from a chain whose links do not hold or that is longer than a chain may be, from a
//! units input it cannot read, or that writes anything on stdout before it serves.

use hbs_bench::fixtures::{TEXT_DUT_BOARD_A, TEXT_SIM_BOARD_A, digest_dut_board_a};
use hbs_bench::{
    DutLayer, decode_dut_layer, decode_dut_profile, decode_sim_model, resolve_profile,
};
use hbs_catalog::decode_type;
use hbs_catalog::fixtures::{TEXT_STD_RELAY, TEXT_STD_SUPPLY, demo_snapshot, digest_std_relay};
use hbs_files::{PROFILE_CHAIN_MAX, TomlError, parse_toml};
use hbs_schema::{Digest, UnitTable};
use hbs_testkit::{Bounded, run_bounded};
use hbs_wire::device::{DeviceOpened, Method};
use hbs_wire::record::{decode_units, pack_unit_table};
use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;

use crate::support::sessions::{
    DEMO_FAN, DEMO_UNITS, blocks, demo_units, request_line, rig_a_with_units, written,
};
use crate::support::{
    Input, PROGRAM, argument, board_a_stage_two, case_folder, changed, exchanges, masked_lines,
    opening, program, reply_lines, request_lines, result, std_supply, store, supervised,
    transcript,
};

/// The first request of `a_pass` (`initialize`) as stdin, and its reply line.
fn initialize() -> (Vec<u8>, Vec<String>) {
    first_of_a_pass(1)
}

/// The first `count` requests of `a_pass` as stdin, and their reply lines.
fn first_of_a_pass(count: usize) -> (Vec<u8>, Vec<String>) {
    let all = exchanges("a_pass", transcript("a_pass"));
    (request_lines(&all[..count]), reply_lines(&all[..count]))
}

/// The first request of `demo_fan` (`initialize`, citing the type set of `rig_a`) as stdin, and
/// its reply line.
fn initialize_demo() -> (Vec<u8>, Vec<String>) {
    let all = blocks("demo_fan", DEMO_FAN);
    let first = &all[0];
    let mut stdin = first.host.raw().as_bytes().to_vec();
    stdin.push(b'\n');
    let replies = first
        .adapter
        .iter()
        .map(|(_, line)| line.raw().to_owned())
        .collect();
    (stdin, replies)
}

/// The host did not serve: code 2, no answer, a line on stderr.
fn assert_not_started(run: &Bounded, case: &str) {
    assert_eq!(run.exit_code, Some(2), "{case}: {}", stderr(run));
    assert!(
        run.stdout.is_empty(),
        "{case}: stdout {:?}",
        String::from_utf8_lossy(&run.stdout)
    );
    assert!(!run.stderr.is_empty(), "{case}: a line on stderr");
}

/// The host served: code 0 at the end of stdin, the expected replies, nothing on stderr.
fn assert_served(run: &Bounded, replies: &[String], case: &str, devices: &[&str]) {
    assert_eq!(run.exit_code, Some(0), "{case}: {}", stderr(run));
    assert_eq!(masked_lines(&run.stdout), replies, "{case}");
    assert_eq!(
        stderr(run),
        crate::support::eof_without_plans(devices),
        "{case}"
    );
}

fn stderr(run: &Bounded) -> String {
    String::from_utf8_lossy(&run.stderr).into_owned()
}

/// A text that is not Unicode on Windows: a lone surrogate.
fn not_unicode() -> OsString {
    OsString::from_wide(&[0xD800, u16::from(b'x')])
}

/// The groups of `inputs`, stored in a new folder.
fn stored(case: &Path, folder: &str, inputs: &[Input]) -> Vec<OsString> {
    store(&case.join(folder), inputs)
}

/// A layer of a DUT profile chain written by hand: the profile `name`, which extends
/// `extends` and declares nothing else (`hbs_bench.md` 17).
fn layer(name: &str, extends: &str) -> Input {
    Input::made(
        "dut",
        format!("schema = 1\nname = \"{name}\"\nextends = \"{extends}\"\n"),
    )
}

/// The layers `c1` to `c<count>`, each extending the next and the last extending `board_a`:
/// with `board_a` a chain of `count + 1` files, the leaf first.
fn layers_to_board_a(count: usize) -> Vec<Input> {
    (1..=count)
        .map(|n| {
            let extends = if n == count {
                "board_a".to_owned()
            } else {
                format!("c{}", n + 1)
            };
            layer(&format!("c{n}"), &extends)
        })
        .collect()
}

/// The profile `board_a` as a file of a chain.
fn board_a_profile() -> Input {
    Input::fixture("dut", TEXT_DUT_BOARD_A, digest_dut_board_a())
}

/// `board_a`'s model.
fn board_a_model() -> Input {
    board_a_stage_two().remove(2)
}

#[test]
fn every_usage_error_of_the_argument_vector_ends_with_code_2_before_serving() {
    if supervised("start::every_usage_error_of_the_argument_vector_ends_with_code_2_before_serving")
    {
        return;
    }
    let case = case_folder();
    let (stdin, replies) = initialize();
    let good = stored(&case, "inputs", &board_a_stage_two());
    let [type_group, dut_group, sim_group] = [&good[0..4], &good[4..8], &good[8..12]];
    let with_units = stored(
        &case,
        "with-units",
        &[
            std_supply(),
            demo_units(),
            board_a_profile(),
            board_a_model(),
        ],
    );
    let units_group = &with_units[4..8];
    let digest = OsString::from(digest_dut_board_a().as_str());
    let path = good[7].clone();
    let words = |words: &[&str]| -> Vec<OsString> { words.iter().map(OsString::from).collect() };
    let join = |parts: &[&[OsString]]| -> Vec<OsString> { parts.concat() };
    // The controls: the same inputs and stdin are answered, with and without a units input
    // (the selected packs may declare a unit no role of the run uses).
    let run = run_bounded(program(), &good, &case, &stdin, PROGRAM);
    assert_served(&run, &replies, "the inputs of a_pass", &[]);
    let run = run_bounded(program(), &with_units, &case, &stdin, PROGRAM);
    assert_served(
        &run,
        &replies,
        "the inputs of a_pass and a units input",
        &[],
    );
    let upper = OsString::from(
        digest_dut_board_a()
            .as_str()
            .to_uppercase()
            .replacen("SHA256", "sha256", 1),
    );
    // `PROFILE_CHAIN_MAX` layers before `board_a`: one file more than a chain holds.
    let chain_store = stored(&case, "chain", &layers_to_board_a(PROFILE_CHAIN_MAX));
    assert_eq!(chain_store.len(), 4 * PROFILE_CHAIN_MAX);
    let mut cases: Vec<(&str, Vec<OsString>)> = vec![
        ("empty", Vec::new()),
        ("only the word", words(&["--input"])),
        ("no digest", words(&["--input", "type"])),
        (
            "no path",
            vec![
                OsString::from("--input"),
                OsString::from("type"),
                digest.clone(),
            ],
        ),
        (
            "another word",
            join(&[
                &[
                    OsString::from("--inputs"),
                    OsString::from("type"),
                    digest.clone(),
                    path.clone(),
                ],
                dut_group,
                sim_group,
            ]),
        ),
        (
            "another kind",
            join(&[
                &[
                    OsString::from("--input"),
                    OsString::from("types"),
                    digest.clone(),
                    path.clone(),
                ],
                dut_group,
                sim_group,
            ]),
        ),
        (
            "the kind unit",
            join(&[
                type_group,
                &[
                    OsString::from("--input"),
                    OsString::from("unit"),
                    with_units[6].clone(),
                    with_units[7].clone(),
                ],
                dut_group,
                sim_group,
            ]),
        ),
        (
            "a digest in capitals",
            join(&[
                type_group,
                &[
                    OsString::from("--input"),
                    OsString::from("dut"),
                    upper,
                    path.clone(),
                ],
                sim_group,
            ]),
        ),
        (
            "a digest without its algorithm",
            join(&[
                type_group,
                &[
                    OsString::from("--input"),
                    OsString::from("dut"),
                    OsString::from(digest_dut_board_a().hex()),
                    path.clone(),
                ],
                sim_group,
            ]),
        ),
        (
            "an argument left over",
            join(&[type_group, dut_group, sim_group, &words(&["--input"])]),
        ),
        (
            "a stray argument at the end",
            join(&[type_group, dut_group, sim_group, &words(&["extra"])]),
        ),
        ("no type", join(&[dut_group, sim_group])),
        ("no dut", join(&[type_group])),
        ("no dut, a model", join(&[type_group, sim_group])),
        ("no dut, a units input", join(&[type_group, units_group])),
        ("dut before type", join(&[dut_group, type_group, sim_group])),
        (
            "model before dut",
            join(&[type_group, sim_group, dut_group]),
        ),
        (
            "type after dut",
            join(&[type_group, dut_group, type_group, sim_group]),
        ),
        (
            "dut after the model",
            join(&[type_group, dut_group, sim_group, dut_group]),
        ),
        (
            "two models",
            join(&[type_group, dut_group, sim_group, sim_group]),
        ),
        (
            "units before type",
            join(&[units_group, type_group, dut_group, sim_group]),
        ),
        (
            "type after units",
            join(&[type_group, units_group, type_group, dut_group, sim_group]),
        ),
        (
            "units after dut",
            join(&[type_group, dut_group, units_group, sim_group]),
        ),
        (
            "units after the model",
            join(&[type_group, dut_group, sim_group, units_group]),
        ),
        (
            "two units inputs",
            join(&[type_group, units_group, units_group, dut_group, sim_group]),
        ),
        (
            "one file more than a chain holds",
            join(&[type_group, &chain_store, dut_group, sim_group]),
        ),
    ];
    for place in 0..3 {
        let mut args = good.clone();
        args[4 + place] = not_unicode();
        cases.push(match place {
            0 => ("the word is not Unicode", args),
            1 => ("the kind is not Unicode", args),
            _ => ("the digest is not Unicode", args),
        });
    }
    for (name, args) in cases {
        let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
        assert_not_started(&run, name);
    }
}

/// The path is the operating system's text as given: a path that is not Unicode is read.
/// The slip: a host that requires the path to be UTF-8.
#[test]
fn a_path_that_is_not_unicode_is_read_as_given() {
    if supervised("start::a_path_that_is_not_unicode_is_read_as_given") {
        return;
    }
    let case = case_folder();
    let (stdin, replies) = initialize();
    let mut args = stored(&case, "inputs", &board_a_stage_two());
    let mut name = OsString::from("dut-");
    name.push(not_unicode());
    let odd = case.join(name);
    fs::write(&odd, TEXT_DUT_BOARD_A.as_bytes()).unwrap();
    args[7] = odd.into_os_string();
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    assert_eq!(masked_lines(&run.stdout), replies);
}

/// A profile without a model and no `--input sim` is a session too: the twins run without
/// rules. The control for the two cases of the model's presence below.
#[test]
fn a_profile_without_a_model_starts_without_one() {
    if supervised("start::a_profile_without_a_model_starts_without_one") {
        return;
    }
    let case = case_folder();
    let (stdin, replies) = initialize();
    let args = stored(&case, "inputs", &[std_supply(), no_model_profile()]);
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    assert_eq!(masked_lines(&run.stdout), replies);
}

/// `board_a` without its `sim` line.
fn no_model_profile() -> Input {
    Input::made(
        "dut",
        changed(TEXT_DUT_BOARD_A, "sim = \"board_a.sim.toml\"\n", ""),
    )
}

/// The model of `hbs_sim.md` 13.5 row 22: the rules do not settle at time 0, so there is no
/// world.
const UNSETTLED_MODEL: &str = "[initial.main]\noutput = \"on\"\n\n[[rule]]\nwhen = [\"main.current < 0.1 A\"]\nafter = \"0 ms\"\ndraw = { role = \"main\", current = \"250 mA\" }\n";

#[test]
fn every_failure_of_the_start_order_ends_with_code_2_before_serving() {
    if supervised("start::every_failure_of_the_start_order_ends_with_code_2_before_serving") {
        return;
    }
    let case = case_folder();
    let (stdin, _) = initialize();
    let [supply_file, dut, sim] = <[Input; 3]>::try_from(board_a_stage_two()).ok().unwrap();
    let fake = |digit: &str| Digest::new(&format!("sha256:{}", digit.repeat(64))).unwrap();
    let not_toml = |kind| Input::made(kind, "this is = = not toml\n");
    let supply_2 = Input::made(
        "type",
        changed(
            TEXT_STD_SUPPLY,
            "type = \"supply@1\"",
            "type = \"supply@2\"",
        ),
    );
    let relay_profile = Input::made(
        "dut",
        changed(TEXT_DUT_BOARD_A, "type = \"supply\"", "type = \"relay\""),
    );
    let aux_model = Input::made(
        "sim",
        changed(TEXT_SIM_BOARD_A, "role = \"main\"", "role = \"aux\""),
    );
    let child = layer("child", "board_a");
    // The changed files are files of their kind: each case fails at the step it names, not
    // earlier at decoding.
    let units = UnitTable::product();
    let tree = |input: &Input| parse_toml(&input.bytes).unwrap();
    assert!(decode_type(&tree(&supply_2), &units).value.is_some());
    assert!(
        decode_dut_profile(&tree(&relay_profile), &units, None)
            .value
            .is_some()
    );
    assert!(
        decode_dut_profile(&tree(&no_model_profile()), &units, None)
            .value
            .is_some()
    );
    assert!(decode_sim_model(&tree(&aux_model), &units).value.is_some());
    assert!(
        decode_dut_layer(&tree(&child), &units, None)
            .value
            .is_some()
    );
    let unsettled = Input::made("sim", UNSETTLED_MODEL);
    assert!(decode_sim_model(&tree(&unsettled), &units).value.is_some());
    let cases: Vec<(&str, Vec<Input>)> = vec![
        // Step 2: reading and the digest.
        (
            "the bytes of the profile have another digest",
            vec![
                supply_file.clone(),
                Input {
                    digest: fake("0"),
                    ..dut.clone()
                },
                sim.clone(),
            ],
        ),
        (
            "the bytes of the model have another digest",
            vec![
                supply_file.clone(),
                dut.clone(),
                Input {
                    digest: fake("1"),
                    ..sim.clone()
                },
            ],
        ),
        (
            "the bytes of the units input have another digest",
            vec![
                supply_file.clone(),
                Input {
                    digest: fake("2"),
                    ..demo_units()
                },
                dut.clone(),
                sim.clone(),
            ],
        ),
        // Step 3: the units input and the type files.
        (
            "the units input is not UTF-8",
            vec![
                supply_file.clone(),
                Input::made("units", b"[\xff]\n".to_vec()),
                dut.clone(),
                sim.clone(),
            ],
        ),
        (
            "the units input has no line end",
            vec![
                supply_file.clone(),
                Input::made("units", DEMO_UNITS.trim_end()),
                dut.clone(),
                sim.clone(),
            ],
        ),
        (
            "the units input is a declaration without its dimension and factor",
            vec![
                supply_file.clone(),
                Input::made("units", "[{\"pack\":\"demo\",\"symbol\":\"rpm\"}]\n"),
                dut.clone(),
                sim.clone(),
            ],
        ),
        (
            "the units input is a type file",
            vec![
                supply_file.clone(),
                supply_file.as_kind("units"),
                dut.clone(),
                sim.clone(),
            ],
        ),
        (
            "a type file is not TOML",
            vec![not_toml("type"), dut.clone(), sim.clone()],
        ),
        (
            "a type file is a profile",
            vec![dut.as_kind("type"), dut.clone(), sim.clone()],
        ),
        // Step 4: the registry.
        (
            "two type files have one id",
            vec![
                supply_file.clone(),
                supply_file.clone(),
                dut.clone(),
                sim.clone(),
            ],
        ),
        // Step 5: the profile chain, layer by layer and then resolved.
        (
            "the profile is not TOML",
            vec![supply_file.clone(), not_toml("dut"), sim.clone()],
        ),
        (
            "the profile is a type file",
            vec![supply_file.clone(), supply_file.as_kind("dut"), sim.clone()],
        ),
        (
            "two duts: the same profile twice, so the links of the chain do not hold",
            vec![supply_file.clone(), dut.clone(), dut.clone(), sim.clone()],
        ),
        (
            "a chain in the wrong order: the leaf does not extend the next file",
            vec![supply_file.clone(), dut.clone(), child.clone(), sim.clone()],
        ),
        (
            "a chain without the profile its last file extends",
            vec![supply_file.clone(), child.clone(), sim.clone()],
        ),
        (
            "a file of the chain after the leaf is not TOML",
            vec![
                supply_file.clone(),
                child.clone(),
                not_toml("dut"),
                sim.clone(),
            ],
        ),
        (
            "a file of the chain after the leaf is a type file",
            vec![
                supply_file.clone(),
                child.clone(),
                supply_file.as_kind("dut"),
                sim.clone(),
            ],
        ),
        // Step 6: the model, held against the resolved profile.
        (
            "the profile names a model and none is given",
            vec![supply_file.clone(), dut.clone()],
        ),
        (
            "the chain's last file names a model and none is given",
            vec![supply_file.clone(), child.clone(), dut.clone()],
        ),
        (
            "a model is given and the profile names none",
            vec![supply_file.clone(), no_model_profile(), sim.clone()],
        ),
        (
            "the model is not TOML",
            vec![supply_file.clone(), dut.clone(), not_toml("sim")],
        ),
        (
            "the model is a type file",
            vec![supply_file.clone(), dut.clone(), supply_file.as_kind("sim")],
        ),
        // Step 7: the type of each role.
        (
            "the role's type is in no type file",
            vec![supply_file.clone(), relay_profile, sim.clone()],
        ),
        (
            "the role's type has two majors",
            vec![supply_file.clone(), supply_2, dut.clone(), sim.clone()],
        ),
        // Step 8: the world.
        (
            "the model names a role the profile does not have",
            vec![supply_file.clone(), dut.clone(), aux_model],
        ),
        (
            "the rules do not settle at time 0",
            vec![supply_file.clone(), dut.clone(), unsettled],
        ),
    ];
    for (index, (name, inputs)) in cases.into_iter().enumerate() {
        let args = stored(&case, &format!("store-{index}"), &inputs);
        let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
        assert_not_started(&run, name);
    }
    // Step 2: a file that is not there.
    let mut args = stored(&case, "store-absent", &[supply_file, sim]);
    let absent = case.join("absent");
    let dut_group = argument("dut", &dut.digest, absent.into_os_string());
    args.splice(4..4, dut_group);
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_not_started(&run, "the profile is not there");
}

/// A chain of DUT profile files is resolved leaf first, up to `PROFILE_CHAIN_MAX` files
/// (`hbs_sim.md` 18.1, 19.1 step 5; one more is a usage error, above): the layers `c1` to `c7`
/// over `board_a` start the session of `a_pass`, whose role `main` and model come from the last
/// file, the nearest layer that names them; `initialize` and the open of `main` get the replies
/// of `a_pass`. The example project's `ecu_b`, which extends `ecu_a`, starts too, on the
/// `ecu_a` model: its handshake cites the type set of the five std types. A role a nearer layer
/// writes wins over the root's and reaches the session (`hbs_bench.md` 17; finding F3 of the
/// S2-N15 review): the root `r` makes `dev` and `keep` relays, the middle `m` makes `dev` a
/// supply, the leaf `l` adds the supply `extra`; the resolved profile (premise, with
/// `hbs_bench`) has `dev` from `m`, `keep` from `r` and `extra` from `l`, and the session opens
/// each with the endpoint of that type. The slips: a host that takes one file only (the leaf,
/// or the root: `dev` would be a relay and `extra` no role), lets the root win over a nearer
/// layer, reads the chain from the root, finds a file by the name `extends` gives, or bounds
/// the chain below `PROFILE_CHAIN_MAX`.
#[test]
fn a_profile_chain_up_to_its_bound_is_resolved_leaf_first() {
    if supervised("start::a_profile_chain_up_to_its_bound_is_resolved_leaf_first") {
        return;
    }
    let case = case_folder();
    let (stdin, replies) = first_of_a_pass(2);
    let mut chain = layers_to_board_a(PROFILE_CHAIN_MAX - 1);
    chain.push(board_a_profile());
    assert_eq!(chain.len(), PROFILE_CHAIN_MAX);
    let units = UnitTable::product();
    for file in &chain {
        let tree = parse_toml(&file.bytes).unwrap();
        assert!(decode_dut_layer(&tree, &units, None).value.is_some());
    }
    let mut inputs = vec![std_supply()];
    inputs.extend(chain);
    inputs.push(board_a_model());
    let args = stored(&case, "chain", &inputs);
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_served(
        &run,
        &replies,
        "a chain of PROFILE_CHAIN_MAX files",
        &["d1"],
    );

    // `ecu_b` over `ecu_a`: the first exchange of an `ecu_a` session cites the same type set.
    let ecu = crate::support::sessions::ecu_a();
    let (types, rest) = ecu.split_at(5);
    let [ecu_a, model] = <[Input; 2]>::try_from(rest.to_vec()).ok().unwrap();
    let ecu_b = Input::fixture(
        "dut",
        hbs_bench::fixtures::TEXT_DUT_ECU_B,
        hbs_bench::fixtures::digest_dut_ecu_b(),
    );
    let mut inputs = types.to_vec();
    inputs.extend([ecu_b, ecu_a, model]);
    let args = stored(&case, "ecu_b", &inputs);
    let sim_streams = blocks(
        "sim_streams",
        crate::support::sessions::session("sim_streams"),
    );
    let first = &sim_streams[0];
    let mut stdin = first.host.raw().as_bytes().to_vec();
    stdin.push(b'\n');
    let replies: Vec<String> = first
        .adapter
        .iter()
        .map(|(_, line)| line.raw().to_owned())
        .collect();
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_served(&run, &replies, "ecu_b over ecu_a", &[]);

    // Nearer layers win, and what they write reaches the session.
    let layered = [
        Input::made(
            "dut",
            "schema = 1\nname = \"l\"\nextends = \"m\"\n\n[role.extra]\ntype = \"supply\"\n",
        ),
        Input::made(
            "dut",
            "schema = 1\nname = \"m\"\nextends = \"r\"\n\n[role.dev]\ntype = \"supply\"\n",
        ),
        Input::made(
            "dut",
            "schema = 1\nname = \"r\"\n\n[role.dev]\ntype = \"relay\"\n\n[role.keep]\ntype = \"relay\"\n",
        ),
    ];
    let layers: Vec<DutLayer> = layered
        .iter()
        .map(|file| {
            let tree = parse_toml(&file.bytes).unwrap();
            decode_dut_layer(&tree, &units, None).value.unwrap()
        })
        .collect();
    let resolved = resolve_profile(&layers).value.unwrap();
    let mut roles: Vec<(&str, &str)> = resolved
        .roles
        .iter()
        .map(|role| (role.name.as_str(), role.type_name.as_str()))
        .collect();
    roles.sort_unstable();
    assert_eq!(
        roles,
        [("dev", "supply"), ("extra", "supply"), ("keep", "relay")]
    );
    let mut inputs = vec![
        std_supply(),
        Input::fixture("type", TEXT_STD_RELAY, digest_std_relay()),
    ];
    inputs.extend(layered);
    let args = stored(&case, "layered", &inputs);
    let stdin = ["dev", "keep", "extra"]
        .map(|role| request_line(Method::DeviceOpen, &opening(role)))
        .concat();
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    let types: Vec<String> = written(&run.stdout)
        .iter()
        .map(|reply| {
            let opened: DeviceOpened = result(reply);
            let [endpoint] = <[_; 1]>::try_from(opened.endpoints).ok().unwrap();
            endpoint.type_id
        })
        .collect();
    assert_eq!(types, ["supply@1", "relay@1", "supply@1"]);
    assert_eq!(
        stderr(&run),
        crate::support::eof_without_plans(&["d1", "d2", "d3"])
    );
}

/// The units input builds the simulator's unit table (`hbs_sim.md` 18.1, 19.1 step 3, H36 to
/// H38). Without the host: the demo project's units text, read by `decode_units`, is the list
/// the demo registry's `pack_units` gives, and `pack_unit_table` makes of it the registry's own
/// table; the host builds its table with those two functions. With the host: the demo project's
/// pack type starts with the units input and does not without it (its unit `rpm` is in no
/// product table); a `with_units` problem of another declaration does not stop the start
/// (`V` is a product symbol, so that declaration is left out) and the type set is the same; a
/// symbol declared twice is left out for both declarations, as in the registry, so the pack
/// type does not decode. The slips: a host that builds its table from the type files, ignores
/// the units input, stops at a `with_units` problem, or adds a declaration the registry leaves
/// out.
#[test]
fn the_units_input_builds_the_table_the_registry_builds() {
    if supervised("start::the_units_input_builds_the_table_the_registry_builds") {
        return;
    }
    let registry = demo_snapshot().registry;
    let declared = decode_units(DEMO_UNITS).unwrap();
    let pairs: Vec<_> = declared
        .iter()
        .map(|declared| (declared.pack.clone(), declared.unit.clone()))
        .collect();
    assert_eq!(pairs.as_slice(), registry.pack_units());
    let (table, problems) = pack_unit_table(&declared);
    assert!(problems.is_empty());
    assert_eq!(&table, registry.units());

    let case = case_folder();
    let (stdin, replies) = initialize_demo();
    let args = stored(&case, "with", &rig_a_with_units(Some(demo_units())));
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_served(&run, &replies, "the demo project with its units input", &[]);
    let args = stored(&case, "without", &rig_a_with_units(None));
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_not_started(&run, "the demo project without its units input");

    let refused_beside = changed(
        DEMO_UNITS,
        "}]",
        "},{\"pack\":\"demo\",\"symbol\":\"V\",\"dimension\":\"voltage\",\"factor\":\"1\"}]",
    );
    let (_, problems) = pack_unit_table(&decode_units(&refused_beside).unwrap());
    assert_eq!(problems.len(), 1, "{problems:?}");
    let args = stored(
        &case,
        "refused-beside",
        &rig_a_with_units(Some(Input::made("units", refused_beside))),
    );
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_served(
        &run,
        &replies,
        "a with_units problem beside the demo unit",
        &[],
    );

    let twice = changed(
        DEMO_UNITS,
        "}]",
        "},{\"pack\":\"demo\",\"symbol\":\"rpm\",\"dimension\":\"demo.rotation\",\"factor\":\"1\"}]",
    );
    let (table, problems) = pack_unit_table(&decode_units(&twice).unwrap());
    assert!(!problems.is_empty());
    assert!(table.lookup("rpm").is_none());
    let args = stored(
        &case,
        "twice",
        &rig_a_with_units(Some(Input::made("units", twice))),
    );
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_not_started(&run, "rpm declared twice");
}

/// `text` as the host writes it inside a stderr line: each line feed as U+240A and each
/// carriage return as U+240D (their Unicode control pictures), every other character as it is.
/// The notation is the host's (`LINE_FEED_SHOWN` and `CARRIAGE_RETURN_SHOWN` in its `text`
/// module).
fn on_one_line(text: &str) -> String {
    text.replace('\n', "\u{240A}").replace('\r', "\u{240D}")
}

/// The one line the host wrote on stderr, without its line end. Fails unless stderr is
/// exactly one line: one line feed, at the end, and no carriage return.
fn one_stderr_line(run: &Bounded, case: &str) -> String {
    let text = std::str::from_utf8(&run.stderr)
        .unwrap_or_else(|error| panic!("{case}: stderr is UTF-8: {error}"));
    let Some(line) = text.strip_suffix('\n') else {
        panic!("{case}: stderr ends with a line end: {text:?}");
    };
    assert!(
        !line.contains(['\n', '\r']),
        "{case}: exactly one line on stderr: {text:?}"
    );
    line.to_owned()
}

/// A start failure whose text holds line breaks still ends with exactly one stderr line
/// (sections 23 and 24), and the text is all there with each line break written in the line:
/// the TOML parser's message for an array that is not closed (review F1 of S1-14), and a path
/// on the argument vector with a carriage return and a line feed in it. The slip: writing such
/// a text as it is (two lines or more), or leaving out what follows its line break.
#[test]
fn a_start_failure_whose_text_holds_line_breaks_ends_with_one_stderr_line() {
    if supervised("start::a_start_failure_whose_text_holds_line_breaks_ends_with_one_stderr_line") {
        return;
    }
    let case = case_folder();
    let (stdin, _) = initialize();
    let [_, dut, sim] = <[Input; 3]>::try_from(board_a_stage_two()).ok().unwrap();

    let unclosed = Input::made("type", "[a]\nx = [1, 2\n");
    let Err(TomlError::Syntax { detail, .. }) = parse_toml(&unclosed.bytes) else {
        panic!("an array that is not closed is a TOML syntax error");
    };
    assert!(
        detail.contains('\n'),
        "the premise: the parser's message holds a line break: {detail:?}"
    );
    let args = stored(
        &case,
        "store-unclosed",
        &[unclosed, dut.clone(), sim.clone()],
    );
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_not_started(&run, "an array that is not closed");
    let line = one_stderr_line(&run, "an array that is not closed");
    assert!(
        line.contains(&on_one_line(&detail)),
        "the parser's whole message, {detail:?}, is on the line: {line:?}"
    );

    // Windows takes no line break in a file name, so the file cannot be read; the line names
    // the path.
    let mut args = stored(&case, "store-path", &[std_supply(), sim]);
    let broken = case.join("in\r\nputs");
    args.splice(
        4..4,
        argument("dut", &dut.digest, broken.clone().into_os_string()),
    );
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_not_started(&run, "a path with line breaks");
    let line = one_stderr_line(&run, "a path with line breaks");
    let path = broken.to_string_lossy();
    assert!(
        line.contains(&on_one_line(&path)),
        "the whole path, {path:?}, is on the line: {line:?}"
    );
}
