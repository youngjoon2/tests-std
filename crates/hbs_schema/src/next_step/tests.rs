use super::*;

/// The hand-written table the command line's and the pack manager's tests read too:
/// `(name, english step, korean step)` in the file's order.
fn table() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut lines = include_str!("cases.txt")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let mut cases = Vec::new();
    while let Some(name) = lines.next() {
        let name = name.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        let english = lines.next().unwrap().strip_prefix("en: ").unwrap();
        let korean = lines.next().unwrap().strip_prefix("ko: ").unwrap();
        cases.push((name, english, korean));
    }
    cases
}

fn reason() -> LocalizedText {
    crate::human_text!("EXAMPLE reason", "EXAMPLE 이유")
}

fn pack(folder: &str, python: bool) -> Pack {
    Pack {
        folder: folder.to_owned(),
        id: "example.relay".to_owned(),
        interpreters: if python {
            vec![INTERPRETER.to_owned()]
        } else {
            vec![]
        },
    }
}

const SOURCE: &str = r"C:\EXAMPLE\source\relay";
const USER_FOLDER: &str = r"C:\EXAMPLE\user\example.relay\1.2.3";
const PROJECT_FOLDER: &str = r"C:\EXAMPLE\project\.hbstudio\packs\example.relay";

/// The words of this module for the situation each case of the table names.
fn words(name: &str) -> LocalizedText {
    let known = || Project::Folder(PROJECT_FOLDER.to_owned());
    match name {
        "outside-enable" => outside_places(
            reason(),
            &pack(SOURCE, true),
            Some(USER_FOLDER),
            &known(),
            Verb::Enable,
        ),
        "outside-enable-unknown-project" => outside_places(
            reason(),
            &pack(r"C:\EXAMPLE dir\relay", false),
            Some(USER_FOLDER),
            &Project::Unknown,
            Verb::Enable,
        ),
        "outside-enable-no-user-place" => {
            outside_places(reason(), &pack(SOURCE, true), None, &known(), Verb::Enable)
        }
        "outside-develop" => outside_places(
            reason(),
            &pack(SOURCE, true),
            Some(USER_FOLDER),
            &Project::Unknown,
            Verb::Develop,
        ),
        "develop-user" => development_needs_project(reason(), &pack(USER_FOLDER, true), &known()),
        "develop-user-unknown-project" => {
            development_needs_project(reason(), &pack(USER_FOLDER, false), &Project::Unknown)
        }
        "interpreter-missing" => interpreter(reason(), &pack(USER_FOLDER, true), Verb::Enable),
        "interpreter-extra" => interpreter(reason(), &pack(PROJECT_FOLDER, false), Verb::Develop),
        "confirmation" => confirmation(reason(), "example.relay"),
        other => panic!("no situation for the case {other}"),
    }
}

/// Each case of the shared table, in both languages: the reason first and unchanged, then the
/// step of the table. Catches a step's words changed here and not in the table the command line
/// and the pack manager are held to, a place quoted or left unquoted wrongly, the user place
/// offered to `dev`, and a lost reason.
#[test]
fn each_case_of_the_shared_table_is_the_step_after_the_reason() {
    let cases = table();
    assert_eq!(cases.len(), 9, "the table's cases");
    for (name, english, korean) in cases {
        let text = words(name);
        assert_eq!(
            text.english,
            format!("EXAMPLE reason · Next step: {english}"),
            "{name}"
        );
        assert_eq!(
            text.korean,
            format!("EXAMPLE 이유 · 다음 할 일: {korean}"),
            "{name}"
        );
    }
}

/// The steps only the command line names (a test without a permission, a version installed
/// again): `enable` then the test again, `dev` only for a project's folder, a path with a space
/// as one quoted argument, the installed folder. Catches a `dev` offered for a user-place pack
/// and a path split at its space.
#[test]
fn the_command_line_s_own_steps_name_the_folder_as_one_argument() {
    let spaced = pack(r"C:\EXAMPLE dir\relay", true);
    assert_eq!(
        not_permitted(reason(), &spaced, false).english,
        r#"EXAMPLE reason · Next step: record this PC's permission of the current files (hbs pack enable "C:\EXAMPLE dir\relay" --interpreter <absolute path of interpreter python>), then run hbs pack test "C:\EXAMPLE dir\relay" again"#
    );
    assert_eq!(
        not_permitted(reason(), &spaced, true).korean,
        r#"EXAMPLE 이유 · 다음 할 일: 이 PC에 지금 파일의 허용을 기록(hbs pack enable "C:\EXAMPLE dir\relay" --interpreter <인터프리터 python의 절대 경로>)한 뒤 다시 hbs pack test "C:\EXAMPLE dir\relay"(파일을 고치는 동안에는 hbs pack dev "C:\EXAMPLE dir\relay" --interpreter <인터프리터 python의 절대 경로>)"#
    );
    assert_eq!(
        installed(reason(), &pack(SOURCE, false), USER_FOLDER).english,
        r"EXAMPLE reason · Next step: installed version: C:\EXAMPLE\user\example.relay\1.2.3; permit that folder (hbs pack enable C:\EXAMPLE\user\example.relay\1.2.3), or raise the version in pack.toml to install changed files"
    );
}
