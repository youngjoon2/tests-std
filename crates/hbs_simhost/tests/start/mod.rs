//! The start (`hbs_sim.md` sections 18, 19 and 24): every usage error of the argument vector
//! and every failure of the start order ends the host before it serves, with code 2, nothing
//! on stdout and a line on stderr. Each case gets the first request of a session on stdin, so
//! a host that served anyway would answer it; the control case with the same stdin shows that
//! it is answered when the start succeeds.
//!
//! The slip these catch: a host that serves from part of its inputs, from a file whose bytes
//! do not have the digest the argument gives, from inputs in another order or of another
//! kind, or that writes anything on stdout before it serves.

use hbs_bench::fixtures::{TEXT_DUT_BOARD_A, TEXT_SIM_BOARD_A, digest_dut_board_a};
use hbs_bench::{decode_dut_profile, decode_sim_model};
use hbs_catalog::decode_type;
use hbs_catalog::fixtures::TEXT_SUPPLY_V1;
use hbs_files::parse_toml;
use hbs_schema::{Digest, UnitTable};
use hbs_testkit::{Bounded, run_bounded};
use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;

use crate::support::{
    Input, PROGRAM, argument, board_a, case_folder, exchanges, masked_lines, program, reply_lines,
    request_lines, store, supervised, supply, transcript,
};

/// The first request of `pass` (`initialize`) as stdin, and its reply line.
fn initialize() -> (Vec<u8>, Vec<String>) {
    let all = exchanges("pass", transcript("pass"));
    (request_lines(&all[..1]), reply_lines(&all[..1]))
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

#[test]
fn every_usage_error_of_the_argument_vector_ends_with_code_2_before_serving() {
    if supervised("start::every_usage_error_of_the_argument_vector_ends_with_code_2_before_serving")
    {
        return;
    }
    let case = case_folder();
    let (stdin, replies) = initialize();
    let good = stored(&case, "inputs", &board_a());
    let [type_group, dut_group, sim_group] = [&good[0..4], &good[4..8], &good[8..12]];
    let digest = OsString::from(digest_dut_board_a().as_str());
    let path = good[7].clone();
    let words = |words: &[&str]| -> Vec<OsString> { words.iter().map(OsString::from).collect() };
    let join = |parts: &[&[OsString]]| -> Vec<OsString> { parts.concat() };
    // The control: the same inputs and stdin are answered.
    let run = run_bounded(program(), &good, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    assert_eq!(masked_lines(&run.stdout), replies);
    let upper = OsString::from(
        digest_dut_board_a()
            .as_str()
            .to_uppercase()
            .replacen("SHA256", "sha256", 1),
    );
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
            "two duts",
            join(&[type_group, dut_group, dut_group, sim_group]),
        ),
        (
            "two models",
            join(&[type_group, dut_group, sim_group, sim_group]),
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
    let mut args = stored(&case, "inputs", &board_a());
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
    let args = stored(&case, "inputs", &[supply(), no_model_profile()]);
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    assert_eq!(masked_lines(&run.stdout), replies);
}

/// `board_a` without its `sim` line.
fn no_model_profile() -> Input {
    Input::made(
        "dut",
        crate::support::changed(TEXT_DUT_BOARD_A, "sim = \"board_a.sim.toml\"\n", ""),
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
    let [supply_file, dut, sim] = <[Input; 3]>::try_from(board_a()).ok().unwrap();
    let fake = |digit: &str| Digest::new(&format!("sha256:{}", digit.repeat(64))).unwrap();
    let not_toml = |kind| Input::made(kind, "this is = = not toml\n");
    let supply_2 = Input::made(
        "type",
        crate::support::changed(TEXT_SUPPLY_V1, "type = \"supply@1\"", "type = \"supply@2\""),
    );
    let relay_profile = Input::made(
        "dut",
        crate::support::changed(TEXT_DUT_BOARD_A, "type = \"supply\"", "type = \"relay\""),
    );
    let aux_model = Input::made(
        "sim",
        crate::support::changed(TEXT_SIM_BOARD_A, "role = \"main\"", "role = \"aux\""),
    );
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
        // Step 3: the type files.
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
        // Step 5: the profile.
        (
            "the profile is not TOML",
            vec![supply_file.clone(), not_toml("dut"), sim.clone()],
        ),
        (
            "the profile is a type file",
            vec![supply_file.clone(), supply_file.as_kind("dut"), sim.clone()],
        ),
        // Step 6: the model.
        (
            "the profile names a model and none is given",
            vec![supply_file.clone(), dut.clone()],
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
