use super::*;

fn subject<'a>(folder: &'a Path, interpreters: &[&str]) -> Subject<'a> {
    Subject {
        folder,
        id: "example.relay",
        version: "1.2.3".into(),
        interpreters: interpreters.iter().map(|name| (*name).to_owned()).collect(),
    }
}

fn reason() -> LocalizedText {
    hbs_schema::human_text!("EXAMPLE reason", "EXAMPLE 이유")
}

/// A folder in no place: the user place's `<id>\<version>` and the known project's place, each
/// with its own `enable` command, the interpreter placeholder when the pack declares one, in both
/// languages; the reason stays first. Catches a hint that names another folder than the one an
/// install or a copy makes, drops the interpreter, or loses the reason.
#[test]
fn a_folder_in_no_place_names_both_places_and_their_commands() {
    let folder = Path::new(r"C:\EXAMPLE\source\relay");
    let user = Path::new(r"C:\EXAMPLE\user");
    let place = Path::new(r"C:\EXAMPLE\project\.hbstudio\packs");
    let text = outside_places(
        reason(),
        &subject(folder, &["python"]),
        Some(user),
        &Project::Place(place),
        Verb::Enable,
    );
    assert_eq!(
        text.korean,
        r"EXAMPLE 이유 · 다음 할 일: 사용자 팩 자리에 설치(hbs pack digest C:\EXAMPLE\source\relay, 그 값으로 hbs pack install C:\EXAMPLE\source\relay --expect <다이제스트>)한 뒤 hbs pack enable C:\EXAMPLE\user\example.relay\1.2.3 --interpreter <인터프리터 python의 절대 경로>, 또는 프로젝트 팩 자리 C:\EXAMPLE\project\.hbstudio\packs\example.relay에 복사한 뒤 hbs pack enable C:\EXAMPLE\project\.hbstudio\packs\example.relay --interpreter <인터프리터 python의 절대 경로>"
    );
    assert_eq!(
        text.english,
        r"EXAMPLE reason · Next step: install it in the user pack location (hbs pack digest C:\EXAMPLE\source\relay, then hbs pack install C:\EXAMPLE\source\relay --expect <that digest>) and run hbs pack enable C:\EXAMPLE\user\example.relay\1.2.3 --interpreter <absolute path of interpreter python>, or copy it to the project pack location C:\EXAMPLE\project\.hbstudio\packs\example.relay and run hbs pack enable C:\EXAMPLE\project\.hbstudio\packs\example.relay --interpreter <absolute path of interpreter python>"
    );
}

/// No project known: the project place by its form; no user place: only the copy; `dev`: only
/// the project's folder, whatever the user place. Catches a user place offered to `pack dev`,
/// which refuses it, and an invented project path.
#[test]
fn development_and_an_unknown_project_name_only_what_exists() {
    let folder = Path::new(r"C:\EXAMPLE\relay");
    let pack = subject(folder, &[]);
    let copy_only = |verb: Verb, user: Option<&Path>| {
        outside_places(reason(), &pack, user, &Project::Unknown, verb).english
    };
    assert_eq!(
        copy_only(Verb::Enable, None),
        r"EXAMPLE reason · Next step: copy it to the project pack location <project folder>\.hbstudio\packs\example.relay and run hbs pack enable <project folder>\.hbstudio\packs\example.relay"
    );
    assert_eq!(
        copy_only(Verb::Develop, Some(Path::new(r"C:\EXAMPLE\user"))),
        r"EXAMPLE reason · Next step: copy it to the project pack location <project folder>\.hbstudio\packs\example.relay and run hbs pack dev <project folder>\.hbstudio\packs\example.relay"
    );
    assert_eq!(
        outside_places(reason(), &pack, None, &Project::Unknown, Verb::Enable).korean,
        r"EXAMPLE 이유 · 다음 할 일: 프로젝트 팩 자리 <프로젝트 폴더>\.hbstudio\packs\example.relay에 복사한 뒤 hbs pack enable <프로젝트 폴더>\.hbstudio\packs\example.relay"
    );
    assert_eq!(
        development_needs_project(reason(), &pack, &Project::Unknown).korean,
        r"EXAMPLE 이유 · 다음 할 일: 이 폴더를 그대로 허용(hbs pack enable C:\EXAMPLE\relay)하거나, 프로젝트 팩 자리 <프로젝트 폴더>\.hbstudio\packs\example.relay에 복사한 뒤 hbs pack dev <프로젝트 폴더>\.hbstudio\packs\example.relay"
    );
}

/// The permission a conformance test needs: `enable`, then the test again; `dev` only for a
/// project's folder. A path with a space is one quoted argument. Catches a `dev` offered for a
/// user-place pack and a path split at its space.
#[test]
fn a_test_without_a_permission_says_how_to_record_one() {
    let folder = Path::new(r"C:\EXAMPLE dir\relay");
    let pack = subject(folder, &["python"]);
    assert_eq!(
        not_permitted(reason(), &pack, false).english,
        r#"EXAMPLE reason · Next step: record this PC's permission of the current files (hbs pack enable "C:\EXAMPLE dir\relay" --interpreter <absolute path of interpreter python>), then run hbs pack test "C:\EXAMPLE dir\relay" again"#
    );
    assert_eq!(
        not_permitted(reason(), &pack, true).korean,
        r#"EXAMPLE 이유 · 다음 할 일: 이 PC에 지금 파일의 허용을 기록(hbs pack enable "C:\EXAMPLE dir\relay" --interpreter <인터프리터 python의 절대 경로>)한 뒤 다시 hbs pack test "C:\EXAMPLE dir\relay"(파일을 고치는 동안에는 hbs pack dev "C:\EXAMPLE dir\relay" --interpreter <인터프리터 python의 절대 경로>)"#
    );
}

/// The interpreter hint follows the declaration, the confirmation hint names the id and the
/// installed hint the folder of that version. Catches a hint that asks for a path the pack
/// refuses, or the reverse.
#[test]
fn the_interpreter_confirmation_and_installed_hints_follow_the_pack() {
    let folder = Path::new(r"C:\EXAMPLE\relay");
    assert_eq!(
        interpreter(reason(), &subject(folder, &[]), Verb::Enable).english,
        r"EXAMPLE reason · Next step: the pack declares no interpreter: run hbs pack enable C:\EXAMPLE\relay without --interpreter"
    );
    assert_eq!(
        interpreter(reason(), &subject(folder, &["python"]), Verb::Develop).korean,
        r"EXAMPLE 이유 · 다음 할 일: 이 팩이 선언한 인터프리터: python. 그 절대 경로와 함께 hbs pack dev C:\EXAMPLE\relay --interpreter <인터프리터 python의 절대 경로>"
    );
    assert_eq!(
        confirmation(reason(), "example.relay").korean,
        "EXAMPLE 이유 · 다음 할 일: 팩 id를 그대로 입력: example.relay"
    );
    assert_eq!(
        installed(
            reason(),
            &subject(folder, &[]),
            Path::new(r"C:\EXAMPLE\user\example.relay\1.2.3")
        )
        .english,
        r"EXAMPLE reason · Next step: installed version: C:\EXAMPLE\user\example.relay\1.2.3; permit that folder (hbs pack enable C:\EXAMPLE\user\example.relay\1.2.3), or raise the version in pack.toml to install changed files"
    );
}

/// The interpreters of a manifest: each name once, drivers and code commands. Catches a pack
/// whose interpreter the hint leaves out (the reference adapter's `python`).
#[test]
fn the_reference_adapter_declares_python_once() {
    let bytes = include_bytes!("../../../../../templates/python_relay/pack.toml");
    let tree = hbs_files::parse_toml(bytes).unwrap();
    let manifest = hbs_bench::decode_manifest(&tree, None).value.unwrap();
    assert_eq!(interpreters(&manifest), ["python"]);
    let demo = include_bytes!("../../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml");
    let tree = hbs_files::parse_toml(demo).unwrap();
    let manifest = hbs_bench::decode_manifest(&tree, None).value.unwrap();
    assert!(interpreters(&manifest).is_empty());
}

/// The hand-written table of `hbs_schema` (package PKG-HINT-G) that the pack manager's tests
/// read too: `(name, english step, korean step)`.
fn table() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut lines = include_str!("../../../../hbs_schema/src/next_step/cases.txt")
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

/// Package PKG-HINT-G: each case of the table the pack manager is held to, given to the
/// command line's words as the command line and the engine give it (paths, the project place of
/// `hbs_files::project_pack_place`, the user place's `<id>\<version>`). The step after the reason
/// is the table's, in both languages, so a refusal names the same next step here and on the pack
/// manager's disabled button. Catches a place the command line forms otherwise than the manager
/// (another project place, another version folder) and a table the command line no longer meets.
#[test]
fn the_command_line_names_the_steps_of_the_table_the_pack_manager_shows() {
    let source = Path::new(r"C:\EXAMPLE\source\relay");
    let user = Path::new(r"C:\EXAMPLE\user");
    let installed = Path::new(r"C:\EXAMPLE\user\example.relay\1.2.3");
    let place = hbs_files::project_pack_place(Path::new(r"C:\EXAMPLE\project"));
    let in_project = place.join("example.relay");
    let known = Project::Place(&place);
    let python: &[&str] = &["python"];
    let cases = table();
    assert_eq!(cases.len(), 9, "the table's cases");
    for (name, english, korean) in cases {
        let text = match name {
            "outside-enable" => outside_places(
                reason(),
                &subject(source, python),
                Some(user),
                &known,
                Verb::Enable,
            ),
            "outside-enable-unknown-project" => outside_places(
                reason(),
                &subject(Path::new(r"C:\EXAMPLE dir\relay"), &[]),
                Some(user),
                &Project::Unknown,
                Verb::Enable,
            ),
            "outside-enable-no-user-place" => outside_places(
                reason(),
                &subject(source, python),
                None,
                &known,
                Verb::Enable,
            ),
            "outside-develop" => outside_places(
                reason(),
                &subject(source, python),
                Some(user),
                &Project::Unknown,
                Verb::Develop,
            ),
            "develop-user" => {
                development_needs_project(reason(), &subject(installed, python), &known)
            }
            "develop-user-unknown-project" => {
                development_needs_project(reason(), &subject(installed, &[]), &Project::Unknown)
            }
            "interpreter-missing" => {
                interpreter(reason(), &subject(installed, python), Verb::Enable)
            }
            "interpreter-extra" => interpreter(reason(), &subject(&in_project, &[]), Verb::Develop),
            "confirmation" => confirmation(reason(), "example.relay"),
            other => panic!("no situation for the case {other}"),
        };
        let english_step = text.english.split_once(" · Next step: ").unwrap();
        let korean_step = text.korean.split_once(" · 다음 할 일: ").unwrap();
        assert_eq!(
            (english_step, korean_step),
            (("EXAMPLE reason", english), ("EXAMPLE 이유", korean)),
            "{name}"
        );
    }
}
