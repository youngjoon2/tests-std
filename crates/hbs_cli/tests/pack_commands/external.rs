#![cfg(test)]
use super::*;
use hbs_cli::{PackTestCode, PackTestRequest, pack_test};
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
    if support::supervised(
        "pack_commands::external::explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance",
    ) {
        return;
    }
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
    assert!(pack_test(&req, &install, &store, &mut out, &mut err).is_err());
    assert!(
        String::from_utf8_lossy(&err).contains("허용 기록"),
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
    for (after, expected, detail) in [
        (rejected, PackTestCode::Passed, "응답 유실 벡터 통과"),
        (
            retry,
            PackTestCode::Failed,
            "another device invocation after lost reply",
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
        assert!(outcome.contains(detail), "{outcome}");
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
    fs::write(
        folder.join("pack.toml"),
        format!("{MANIFEST}\n# digest changed\n"),
    )
    .unwrap();
    let before = fs::read(&journal).unwrap();
    err.clear();
    assert!(pack_test(&req, &install, &store, &mut out, &mut err).is_err());
    assert!(String::from_utf8_lossy(&err).contains("허용 기록"));
    assert_eq!(before, fs::read(journal).unwrap());
}
