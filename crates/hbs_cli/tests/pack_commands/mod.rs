#![cfg(test)]
mod external;
mod hint;
mod pkx;
mod rsp;
use super::support;
use hbs_cli::{
    Install, PackEnableCode, PackEnableRequest, PackListCode, PackListRequest, pack_enable,
    pack_list,
};
use hbs_machine_store::read::{StoreRoot, TrustReader};
use std::{fs, io::Cursor};

#[test]
fn exact_confirmation_records_the_digest_and_a_changed_file_loses_admission() {
    hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
    let root = hbs_testkit::scratch_dir("n6-pack-trust");
    let project = root.join("project");
    support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
    let installed = root.join("installed");
    support::product_packs(&installed);
    let install =
        Install::beside(&installed.join("hbs.exe")).with_user_packs(root.join("user-packs"));
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let request = PackEnableRequest {
        folder: project.join(".hbstudio/packs/demo"),
        interpreter: None,
    };
    for text in [b"wrong\n".as_slice(), b"demo".as_slice(), b"".as_slice()] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(
            pack_enable(
                &request,
                &install,
                &store,
                &mut Cursor::new(text),
                &mut out,
                &mut err
            )
            .unwrap(),
            PackEnableCode::IdMismatch
        );
        assert!(!store.as_path().exists());
    }
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        pack_enable(
            &request,
            &install,
            &store,
            &mut Cursor::new(b"demo\r\n"),
            &mut out,
            &mut err
        )
        .unwrap(),
        PackEnableCode::Enabled
    );
    let trust = TrustReader::open(store.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    assert_eq!(trust.entries.len(), 1);
    assert_eq!(trust.entries[0].pack.as_str(), "demo");
    let listing = PackListRequest {
        project: Some(project.clone()),
    };
    out.clear();
    assert_eq!(
        pack_list(&listing, &install, &store, &mut out, &mut err).unwrap(),
        PackListCode::Listed
    );
    let text = String::from_utf8(out.clone()).unwrap();
    assert!(
        text.contains("명시 허용") && text.contains("제품 자리(확인됨)"),
        "{text}"
    );
    let file = request.folder.join("fan.driver.toml");
    let mut bytes = fs::read(&file).unwrap();
    bytes.extend_from_slice(b"\n# changed\n");
    fs::write(&file, bytes).unwrap();
    out.clear();
    pack_list(&listing, &install, &store, &mut out, &mut err).unwrap();
    assert!(String::from_utf8(out).unwrap().contains("허용 뒤 바뀜"));
}

#[test]
fn list_reads_versions_of_the_pinned_user_id_and_reports_each_place_without_writing() {
    hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
    let root = hbs_testkit::scratch_dir("n6-pack-places");
    let installed = root.join("installed");
    support::product_packs(&installed);
    let user = root.join("user");
    support::copy_tree(&support::in_repository("fixtures/s3/user/packs"), &user);
    let project = root.join("project");
    support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
    let install = Install::beside(&installed.join("hbs.exe")).with_user_packs(user);
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        pack_list(
            &PackListRequest {
                project: Some(project)
            },
            &install,
            &store,
            &mut out,
            &mut err
        )
        .unwrap(),
        PackListCode::Listed
    );
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("user demo 0.2.0 허용 안 됨"), "{text}");
    assert!(text.contains("project demo 0.2.0 허용 안 됨"), "{text}");
    assert!(text.contains("제품 자리(확인됨)"), "{text}");
    assert!(text.contains("user demo 0.1.0 허용 안 됨"), "{text}");
    assert!(!store.as_path().exists());
}

/// FN-F8 of BB3 (`hbs_cli.md` 22.6: a place not read is no empty success): `pack list` of a
/// folder that is not there, inside a project or outside one, and of a file is refused with
/// `폴더 없음` and lists nothing; a folder outside every project is still `프로젝트 파일 없음`,
/// and the project's own folder lists its packs. Nothing is written to the store. Catches the
/// missing folder inside a project listing that project's packs (before the fix), a refusal
/// without its cause, and a refusal of a folder that is there.
#[test]
fn list_of_a_folder_that_is_not_there_is_refused_and_lists_nothing() {
    hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
    let root = hbs_testkit::scratch_dir("bb3-pack-list");
    let installed = root.join("installed");
    support::product_packs(&installed);
    let project = root.join("project");
    support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
    let outside = root.join("outside");
    fs::create_dir_all(&outside).unwrap();
    let file = root.join("file.txt");
    fs::write(&file, b"EXAMPLE").unwrap();
    let install =
        Install::beside(&installed.join("hbs.exe")).with_user_packs(root.join("user-packs"));
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let list = |folder: &std::path::Path| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = pack_list(
            &PackListRequest {
                project: Some(folder.to_path_buf()),
            },
            &install,
            &store,
            &mut out,
            &mut err,
        );
        (
            result.is_ok(),
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    };
    for missing in [
        project.join("tests").join("없는 폴더"),
        root.join("없는 폴더"),
        file.clone(),
    ] {
        let (listed, out, err) = list(&missing);
        assert!(!listed, "{}", missing.display());
        assert!(out.is_empty(), "{out}");
        assert_eq!(
            err,
            format!("hbs: 팩 {}: 쓸 수 없음(폴더 없음)\n", missing.display())
        );
    }
    let (listed, out, err) = list(&outside);
    assert!(!listed);
    assert!(out.is_empty(), "{out}");
    assert_eq!(
        err,
        format!(
            "hbs: 팩 {}: 쓸 수 없음(프로젝트 파일 없음)\n",
            outside.display()
        )
    );
    let (listed, out, _) = list(&project);
    assert!(listed);
    assert!(out.contains("project demo"), "{out}");
    assert!(!store.as_path().exists());
}

#[test]
fn shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator() {
    hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
    if support::supervised_alone(
        "pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator",
    ) {
        return;
    }
    let root = support::case_folder();
    let executable = support::install(&root.join("installed"), support::Simulator::Real);
    fs::copy(
        support::built("hbs-driver-std.exe"),
        executable.with_file_name("hbs-driver-std.exe"),
    )
    .unwrap();
    let install = Install::beside(&executable);
    let store = StoreRoot::new(root.join("machine")).unwrap();
    for source in [
        "templates/scpi_supply",
        "templates/modbus_relay",
        "templates/ascii_relay",
        "templates/hex_relay",
        "templates/slcan_can",
        "templates/scpi_serial_supply",
        "templates/hid_relay",
        "fixtures/s4/transport/asymmetric_hid",
        "fixtures/s3/demo/.hbstudio/packs/demo",
    ] {
        let label = source.rsplit('/').next().unwrap();
        let folder = root.join(label);
        support::copy_tree(&support::in_repository(source), &folder);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = hbs_cli::pack_test(
            &hbs_cli::PackTestRequest { folder },
            &install,
            &store,
            &mut out,
            &mut err,
        );
        fs::write(root.join(format!("{label}.out.txt")), &out).unwrap();
        fs::write(root.join(format!("{label}.err.txt")), &err).unwrap();
        let output = String::from_utf8(out).unwrap();
        let failures = output
            .lines()
            .filter(|line| line.contains("conformance_failed") || line.contains("선언됨"))
            .collect::<Vec<_>>();
        assert_eq!(
            result,
            Ok(hbs_cli::PackTestCode::Passed),
            "{source}: {failures:?}; {}",
            String::from_utf8_lossy(&err)
        );
        assert!(output.contains("자기 시뮬레이션과 일치"));
        assert!(!output.contains("실장비 검증"));
    }
}

#[test]
fn bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start() {
    hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
    if support::supervised_alone(
        "pack_commands::bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start",
    ) {
        return;
    }
    let root = support::case_folder();
    let executable = support::install(&root.join("installed"), support::Simulator::Real);
    fs::copy(
        support::built("hbs-driver-std.exe"),
        executable.with_file_name("hbs-driver-std.exe"),
    )
    .unwrap();
    let install = Install::beside(&executable);
    let project = root.join("confirmation-project");
    support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
    let run = hbs_testkit::run_bounded(
        &executable,
        &[
            "--lang".into(),
            "ko".into(),
            "pack".into(),
            "enable".into(),
            project.join(".hbstudio/packs/demo").into_os_string(),
        ],
        &root,
        b"wrong\n",
        support::PROGRAM,
    );
    assert_eq!(run.exit_code, Some(1));
    assert!(
        String::from_utf8(run.stdout)
            .unwrap()
            .contains("허용할 팩 id를 그대로 입력: demo")
    );
    for label in ["malformed", "wrong_sim", "code_adapter"] {
        let folder = support::in_repository(&format!("fixtures/s3/conformance/{label}"));
        let store = StoreRoot::new(root.join(label)).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = hbs_cli::pack_test(
            &hbs_cli::PackTestRequest {
                folder: folder.clone(),
            },
            &install,
            &store,
            &mut out,
            &mut err,
        );
        let text = String::from_utf8(out).unwrap();
        let errors = String::from_utf8(err).unwrap();
        match label {
            "malformed" => {
                assert!(result.is_err());
                assert!(errors.contains("template-syntax"), "{errors}");
                assert!(!store.as_path().exists());
            }
            "wrong_sim" => {
                assert_eq!(result, Ok(hbs_cli::PackTestCode::Failed));
                assert!(
                    text.contains("declared_base")
                        && text.contains("sent=")
                        && text.contains("received="),
                    "{text}"
                );
            }
            _ => {
                assert!(matches!(
                    result,
                    Err(hbs_cli::CliError::Pack { ref detail,.. }) if detail.korean.contains("독립 적합성 상대 선언 없음") && detail.english.contains("no independent conformance peer declared")
                ));
                assert!(!store.as_path().exists());
                let run = hbs_testkit::run_bounded(
                    &executable,
                    &[
                        "--lang".into(),
                        "ko".into(),
                        "pack".into(),
                        "test".into(),
                        folder.into_os_string(),
                    ],
                    &root,
                    b"",
                    support::PROGRAM,
                );
                assert_eq!(run.exit_code, Some(2));
                assert!(
                    String::from_utf8(run.stderr)
                        .unwrap()
                        .contains("독립 적합성 상대 선언 없음")
                );
            }
        }
    }
}
