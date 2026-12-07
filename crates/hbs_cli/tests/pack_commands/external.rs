#![cfg(test)]
use crate::support;
use hbs_cli::{
    Install, PackEnableCode, PackEnableRequest, PackTestCode, PackTestRequest, pack_enable,
    pack_test,
};
use hbs_machine_store::read::StoreRoot;
use std::{fs, io::Cursor};
const MANIFEST: &str = r#"id="sample"
version="1.0.0"
host_api="^1"
license="MIT"
files=["pack.toml","command.exe"]
[[command]]
id="sample.voltage@1"
run={program="command.exe"}
params={}
outputs={voltage={unit="V",origin="measured",class="level"}}
roles={rail="supply"}
effects=["observe"]
sim="host_only"
"#;
const TRANSCRIPT: &str = include_str!("../../../../fixtures/s5/control/pack-test.transcript");
#[test]
fn explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance() {
    if support::supervised_alone(
        "ahead::external::explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance",
    ) {
        return;
    }
    memory_vectors_in(hbs_schema::language::Language::Korean);
}

/// FU3-ENG E3: the same vectors with English selected (`hbs --lang en pack test`): the reason
/// of the failed vector is the English one. With the Korean case above, the slips it catches: a
/// reason in one language whatever the console's (English before), or in the other language.
#[test]
fn the_reason_of_a_failed_memory_vector_is_in_the_console_language() {
    if support::turn_alone(
        "ahead::external::the_reason_of_a_failed_memory_vector_is_in_the_console_language",
    ) {
        return;
    }
    // This worker runs alone in a process of its own: `--lang en` of `hbs.exe`.
    let english = hbs_schema::language::Language::English;
    assert_eq!(hbs_cli::presentation::select(english), Ok(()));
    memory_vectors_in(english);
}

/// The vectors of the sample command, with their results' words in `language`, the console
/// language of this process.
fn memory_vectors_in(language: hbs_schema::language::Language) {
    let words = |english: &'static str, korean: &'static str| match language {
        hbs_schema::language::Language::English => (english, korean),
        hbs_schema::language::Language::Korean => (korean, english),
    };
    let root = support::case_folder();
    let project = root.join("project");
    let folder = project.join(".hbstudio/packs/sample");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        project.join("hbstudio.toml"),
        "schema=1\n[pack]\nsample='=1.0.0'\n",
    )
    .unwrap();
    fs::write(folder.join("pack.toml"), MANIFEST).unwrap();
    let exe = folder.join("command.exe");
    fs::copy(support::built("hbs-peer.exe"), &exe).unwrap();
    let digest = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(MANIFEST.as_bytes())),
        (
            "command.exe".into(),
            hbs_files::digest(&fs::read(&exe).unwrap()),
        ),
    ]);
    let layout = root.join("install");
    support::product_packs(&layout);
    let install = Install::beside(&layout.join("hbs.exe"));
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let req = PackTestRequest {
        folder: folder.clone(),
    };
    let journal = hbs_testkit::peer::journal_path(&exe);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let (record, _) = words("permission record", "허용 기록");
    assert!(pack_test(&req, &install, &store, &mut out, &mut err).is_err());
    assert!(
        String::from_utf8_lossy(&err).contains(record),
        "{}",
        String::from_utf8_lossy(&err)
    );
    assert!(!journal.exists());
    assert_eq!(
        pack_enable(
            &PackEnableRequest {
                folder: folder.clone(),
                interpreter: None
            },
            &install,
            &store,
            &mut Cursor::new(b"sample\n"),
            &mut out,
            &mut err
        )
        .unwrap(),
        PackEnableCode::Enabled
    );
    let rejected = support::command_sample("rejected");
    let retry = support::command_sample("retry");
    for (after, expected, (detail, other)) in [
        (
            rejected,
            PackTestCode::Passed,
            words("lost-reply vector Passed", "응답 유실 벡터 통과"),
        ),
        (
            retry,
            PackTestCode::Failed,
            words(
                "failed · another device invocation after lost reply",
                "failed · 응답 유실 뒤에 다른 장비 호출이 왔다",
            ),
        ),
    ] {
        if expected == PackTestCode::Failed {
            fs::rename(&journal, folder.join("normal.journal")).unwrap();
        }
        fs::write(
            hbs_testkit::peer::script_path(&exe),
            TRANSCRIPT
                .replace("@HASH@", digest.hex())
                .replace("@AFTER@", after),
        )
        .unwrap();
        out.clear();
        err.clear();
        let got = pack_test(&req, &install, &store, &mut out, &mut err);
        let outcome = String::from_utf8_lossy(&out);
        assert_eq!(
            got,
            Ok(expected),
            "{outcome} {}",
            String::from_utf8_lossy(&err)
        );
        assert!(
            outcome.contains(detail) && !outcome.contains(other),
            "{outcome}"
        );
        let log = fs::read_to_string(&journal).unwrap();
        assert_eq!(
            log.matches(support::command_sample("run")).count(),
            2,
            "{log}"
        );
        assert!(
            log.contains(support::command_sample("volts"))
                && log.contains(support::command_sample("measured"))
                && log.contains(support::command_sample("unknown")),
            "{log}"
        );
    }
    // Review C-F10: a vector whose command answers its run with an error ends without a result.
    // Its line says so in the host's words of the end in the console language, the command's
    // answer as received, and no `Debug` form (the line of before: `command completion:
    // Remote(Rejected, "...")`, in English whatever the console's language).
    fs::rename(&journal, folder.join("retry.journal")).unwrap();
    let opening: String = TRANSCRIPT
        .lines()
        .take(4)
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(opening.ends_with("> normal\n"), "{opening}");
    // The hand error answer of the samples, to the run request `rpc:2` (the samples' is to `rpc:3`).
    let rejected = support::command_sample("rejected");
    assert_eq!(rejected.matches("rpc:3").count(), 1, "{rejected}");
    let answer = rejected.replace("rpc:3", "rpc:2");
    fs::write(
        hbs_testkit::peer::script_path(&exe),
        format!("{opening}< {answer}\n").replace("@HASH@", digest.hex()),
    )
    .unwrap();
    out.clear();
    err.clear();
    let got = pack_test(&req, &install, &store, &mut out, &mut err);
    let outcome = String::from_utf8_lossy(&out);
    assert_eq!(
        got,
        Ok(PackTestCode::Failed),
        "{outcome} {}",
        String::from_utf8_lossy(&err)
    );
    let english = format!(
        "sample.voltage@1 {} failed · command completion: the command answered with the error rejected: {answer}\n",
        digest.as_str()
    );
    let korean = format!(
        "sample.voltage@1 {} failed · 명령의 끝: 명령이 오류 rejected로 답했다: {answer}\n",
        digest.as_str()
    );
    let (ended, other) = match language {
        hbs_schema::language::Language::English => (&english, &korean),
        hbs_schema::language::Language::Korean => (&korean, &english),
    };
    assert!(
        outcome.contains(ended.as_str()) && !outcome.contains(other.as_str()),
        "{outcome}"
    );
    assert!(!outcome.contains("Remote"), "{outcome}");
    fs::write(
        folder.join("pack.toml"),
        format!("{MANIFEST}\n# digest changed\n"),
    )
    .unwrap();
    let before = fs::read(&journal).unwrap();
    err.clear();
    assert!(pack_test(&req, &install, &store, &mut out, &mut err).is_err());
    assert!(String::from_utf8_lossy(&err).contains(record));
    assert_eq!(before, fs::read(journal).unwrap());
}

#[test]
fn the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector() {
    if support::supervised_alone(
        "ahead::external::the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector",
    ) {
        return;
    }
    let root = support::case_folder();
    let project = root.join("project");
    let folder = project.join(".hbstudio/packs/example.python_relay");
    fs::create_dir_all(&folder).unwrap();
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
    support::copy_tree(&support::in_repository("templates/python_relay"), &folder);
    let mut names = fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(names, ["adapter.py", "pack.toml"]);
    let src = fs::read_to_string(folder.join("adapter.py")).unwrap();
    // Resolve every qualified standard-library module used by this two-file template
    // without running a Python interpreter or importing the adapter.
    let imports: std::collections::HashSet<_> = src
        .lines()
        .filter_map(|line| line.strip_prefix("import "))
        .collect();
    for module in [
        "hashlib",
        "ipaddress",
        "json",
        "os",
        "queue",
        "select",
        "socket",
        "sys",
        "threading",
        "time",
    ] {
        assert!(
            src.contains(&format!("{module}.")),
            "missing reference to {module}"
        );
        assert!(imports.contains(module), "unbound template module {module}");
    }
    let bytes = fs::read(folder.join("pack.toml")).unwrap();
    assert_eq!(
        bytes.as_slice(),
        include_bytes!("../../../../fixtures/s5/debugger/python-relay-manifest.toml")
    );
    fs::write(
        project.join("hbstudio.toml"),
        "schema=1\n[pack]\n'example.python_relay'='=1.0.0'\n",
    )
    .unwrap();
    let layout = root.join("install");
    support::product_packs(&layout);
    let install = Install::beside(&layout.join("hbs.exe"));
    fs::copy(support::built("hbs-sim.exe"), install.sim_host()).unwrap();
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let exe = root.join("fixture interpreter.exe");
    fs::copy(support::built("hbs-peer.exe"), &exe).unwrap();
    let journal = hbs_testkit::peer::journal_path(&exe);
    let request = PackTestRequest {
        folder: folder.clone(),
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert!(pack_test(&request, &install, &store, &mut out, &mut err).is_err());
    assert!(!journal.exists());
    let enable = PackEnableRequest {
        folder: folder.clone(),
        interpreter: Some(exe.clone()),
    };
    let mut user = std::io::Cursor::new(b"example.python_relay\n");
    assert_eq!(
        pack_enable(&enable, &install, &store, &mut user, &mut out, &mut err),
        Ok(PackEnableCode::Enabled)
    );
    let hash = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(&bytes)),
        ("adapter.py".into(), hbs_files::digest(src.as_bytes())),
    ]);
    let script = include_str!("../../../../fixtures/s5/debugger/python-open-refused.transcript")
        .replace("@HASH@", hash.hex());
    fs::write(hbs_testkit::peer::script_path(&exe), script).unwrap();
    let result = pack_test(&request, &install, &store, &mut out, &mut err);
    let text = String::from_utf8_lossy(&out);
    assert_eq!(
        result,
        Ok(PackTestCode::Failed),
        "{text} {}",
        String::from_utf8_lossy(&err)
    );
    assert!(
        text.contains("failed") && text.contains("declared_base") && !text.contains("실장비 검증"),
        "{text}"
    );
    let log = fs::read_to_string(&journal).unwrap();
    let mut lines = log.lines();
    for arg in ["-X", "utf8", "-u", "-B"] {
        assert_eq!(
            lines
                .next()
                .unwrap()
                .strip_prefix(hbs_testkit::peer::JOURNAL_ARG_PREFIX),
            Some(arg)
        );
    }
    let script = std::path::Path::new(
        lines
            .next()
            .unwrap()
            .strip_prefix(hbs_testkit::peer::JOURNAL_ARG_PREFIX)
            .unwrap(),
    );
    assert!(script.is_absolute());
    assert_eq!(script, folder.join("adapter.py"));
    assert!(
        lines
            .next()
            .unwrap()
            .contains(hbs_wire::device::Method::Initialize.as_str())
    );
    assert!(
        lines
            .next()
            .unwrap()
            .contains(hbs_wire::device::Method::DeviceOpen.as_str())
    );
    fs::write(folder.join("adapter.py"), format!("{src}\n# changed\n")).unwrap();
    assert!(pack_test(&request, &install, &store, &mut Vec::new(), &mut Vec::new()).is_err());
    assert_eq!(log, fs::read_to_string(journal).unwrap());
}
