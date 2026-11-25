//! FR-VER-4 (the static check's part): a model that names a role the profile does not have.

use std::fs;
use std::path::Path;

use super::{LANGS, folder_for, hbs, layout, os, text};
use crate::support::{self, case_folder, supervised};

/// The model of `project` with its draw on the role `role` instead of `main`.
fn model_on(project: &Path, role: &str) {
    let model = project.join("duts").join("board_a.sim.toml");
    let written = fs::read_to_string(&model).unwrap();
    let drawn = r#"draw = { role = "main", current = "250 mA" }"#;
    assert!(written.contains(drawn), "{written}");
    let changed = written.replace(
        drawn,
        &format!(r#"draw = {{ role = "{role}", current = "250 mA" }}"#),
    );
    fs::write(&model, changed).unwrap();
}

/// `hbs check` and `hbs plan` of `pass.hbt` with `board_a` of `project`.
fn checked(exe: &Path, project: &Path, command: &str, lang: Option<&str>) -> hbs_testkit::Bounded {
    let args = [
        os(command),
        project.join("tests").join("pass.hbt").into_os_string(),
        os("--dut"),
        project
            .join("duts")
            .join("board_a.dut.toml")
            .into_os_string(),
    ];
    hbs(exe, lang, &args, project)
}

/// `hbs check` and `hbs plan` show each role the model names that the profile does not have,
/// with the model file, on the line of a preflight refusal, in the chosen language, and end with
/// 1 (the rule of a refusal the check shows, `hbs_cli.md` 20.5 item 4). The same model with its
/// own role stays clean. Before the fix both were clean and ended with 0, and only `hbs run`
/// found the role, through the simulator's refusal.
#[test]
fn a_model_role_the_profile_does_not_have_is_shown_by_check_and_plan() {
    if supervised(
        "fx_cli2::check::a_model_role_the_profile_does_not_have_is_shown_by_check_and_plan",
    ) {
        return;
    }
    let case = case_folder();
    for lang in LANGS {
        let (exe, project) = layout(&folder_for(&case, lang));
        let mut diagnostics = Vec::new();
        for command in ["check", "plan"] {
            let clean = checked(&exe, &project, command, lang);
            assert_eq!(
                clean.exit_code,
                Some(0),
                "{lang:?} {command}: {}",
                text(&clean.stderr)
            );
            assert!(
                !text(&clean.stderr).contains("model-role-unknown"),
                "{lang:?} {command}: {}",
                text(&clean.stderr)
            );
            diagnostics.push(support::lines_of(&clean.stderr));
        }
        model_on(&project, "nope");
        let model = project.join("duts").join("board_a.sim.toml");
        let expected = if lang == Some("ko") {
            format!(
                "hbs: [사전 점검] model-role-unknown: nope (모델 {}에 쓰였으나 DUT 프로필에 없는 역할)",
                model.display()
            )
        } else {
            format!(
                "hbs: [Preflight] model-role-unknown: nope (named in the model {}; the DUT profile has no such role)",
                model.display()
            )
        };
        for (command, before) in ["check", "plan"].into_iter().zip(diagnostics) {
            let ran = checked(&exe, &project, command, lang);
            let lines = support::lines_of(&ran.stderr);
            assert_eq!(ran.exit_code, Some(1), "{lang:?} {command}: {lines:?}");
            // The diagnostics of the files as before, then the refusal (20.5 item 2).
            let mut wanted = before;
            wanted.push(expected.clone());
            assert_eq!(lines, wanted, "{lang:?} {command}");
            if command == "check" {
                assert!(ran.stdout.is_empty(), "{lang:?}: {}", text(&ran.stdout));
            } else {
                assert!(text(&ran.stdout).starts_with("hbs-plan 1"), "{lang:?}");
            }
        }
    }
}
