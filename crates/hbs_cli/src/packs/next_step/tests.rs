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
