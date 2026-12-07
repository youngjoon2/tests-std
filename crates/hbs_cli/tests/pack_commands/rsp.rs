#![cfg(test)]
//! `hbs pack test` of the debugger templates (contract change REV-DBG-C, ADR 0068; `hbs_cli.md`,
//! "REV-DBG-C"): the RSP template, as the app folder lays it out with the `hbs-driver-gdb.exe`
//! cargo built, against its virtual target and the real independent simulator, over the
//! conformance tunnel only (no port, no address); a copy whose declared inputs leave the
//! virtual target's memory where the twin's is not; the TRACE32 template, refused before
//! anything starts.
use crate::support;
use hbs_cli::{
    Install, PackEnableCode, PackEnableRequest, PackTestCode, PackTestRequest, pack_enable,
    pack_test,
};
use hbs_machine_store::read::StoreRoot;
use std::{
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

/// The RSP template in a project's pack place with the built driver beside it, allowed by the
/// person: the folder of the pack.
fn allowed_template(root: &Path, install: &Install, store: &StoreRoot) -> PathBuf {
    let project = root.join("project");
    let folder = project.join(".hbstudio/packs/example.rsp_debugger");
    support::copy_tree(&support::in_repository("templates/rsp_debugger"), &folder);
    fs::copy(
        support::built("hbs-driver-gdb.exe"),
        folder.join("hbs-driver-gdb.exe"),
    )
    .unwrap();
    fs::write(
        project.join("hbstudio.toml"),
        "schema=1\n[pack]\n'example.rsp_debugger'='=1.0.0'\n",
    )
    .unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        pack_enable(
            &PackEnableRequest {
                folder: folder.clone(),
                interpreter: None
            },
            install,
            store,
            &mut Cursor::new(b"example.rsp_debugger\n"),
            &mut out,
            &mut err
        ),
        Ok(PackEnableCode::Enabled),
        "{}",
        String::from_utf8_lossy(&err)
    );
    folder
}

fn run(
    folder: &Path,
    install: &Install,
    store: &StoreRoot,
) -> (Result<PackTestCode, String>, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = pack_test(
        &PackTestRequest {
            folder: folder.to_path_buf(),
        },
        install,
        store,
        &mut out,
        &mut err,
    );
    let output = String::from_utf8(out).unwrap();
    (
        result.map_err(|_| String::from_utf8_lossy(&err).into_owned()),
        output,
    )
}

#[test]
fn the_rsp_template_matches_its_virtual_target_for_base_and_safety() {
    // Mutation: the driver refuses the conformance tunnel, a vector of the RSP peer fails a
    // driver that keeps the rules (the hand bytes, the declared order, a safety vector), or the
    // pass is reported as anything but "Matches own simulation".
    if support::supervised_alone(
        "ahead::rsp::the_rsp_template_matches_its_virtual_target_for_base_and_safety",
    ) {
        return;
    }
    let root = support::case_folder();
    let executable = support::install(&root.join("installed"), support::Simulator::Real);
    let install = Install::beside(&executable);
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let folder = allowed_template(&root, &install, &store);
    let (result, output) = run(&folder, &install, &store);
    fs::write(root.join("rsp.out.txt"), &output).unwrap();
    let failures = output
        .lines()
        .filter(|line| line.contains("conformance_failed") || line.contains("not_executed"))
        .collect::<Vec<_>>();
    assert_eq!(result, Ok(PackTestCode::Passed), "{failures:?}");
    for capability in ["base", "safety_eof"] {
        assert!(
            output.contains(&format!("{capability}: 자기 시뮬레이션과 일치")),
            "{output}"
        );
    }
    assert!(!output.contains("실장비 검증"), "{output}");
    for note in [
        // The given inputs, the RSP error cases and the model observation after EOF.
        "팩이 선언한 적합성 입력",
        "잘린 RSP 답: 원문과 함께 outcome_unknown이고 요청을 다시 쓰지 않았다",
        "합계가 틀린 RSP 답: 원문과 함께 outcome_unknown이고 확인 응답이 없다",
        "정지 답 없는 RSP 정지: 확인하지 않았다",
        "EOF state: 독립 쌍둥이 값이 가상 타깃의 실행 상태와 같다",
    ] {
        assert!(output.contains(note), "{note}: {output}");
    }
    // The template driver writes only packets of the virtual target's list.
    assert!(
        !output.contains("가상 타깃의 목록 밖 RSP 패킷에 빈 답을 했다"),
        "{output}"
    );
}

#[test]
fn a_copy_whose_given_write_overlaps_a_read_fails_the_independent_twin() {
    // Mutation: the runner compares a memory reading with the driver's own answer or the
    // virtual target's rather than the independent twin's, or the projection into the twin
    // follows the writes (the copy would pass on state the twin never had).
    if support::supervised_alone(
        "ahead::rsp::a_copy_whose_given_write_overlaps_a_read_fails_the_independent_twin",
    ) {
        return;
    }
    let root = support::case_folder();
    let executable = support::install(&root.join("installed"), support::Simulator::Real);
    let install = Install::beside(&executable);
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let folder = allowed_template(&root, &install, &store);
    // The copy writes write64 at 0x1000, where read16 reads after it: the target's memory
    // there is no longer the declared one the twin holds.
    let manifest = fs::read_to_string(folder.join("pack.toml")).unwrap();
    assert_eq!(manifest.matches("\"write64.addr\" = \"0x1010\"").count(), 1);
    fs::write(
        folder.join("pack.toml"),
        manifest.replace(
            "\"write64.addr\" = \"0x1010\"",
            "\"write64.addr\" = \"0x1000\"",
        ),
    )
    .unwrap();
    // The changed manifest needs the person's allowance again.
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        pack_enable(
            &PackEnableRequest {
                folder: folder.clone(),
                interpreter: None
            },
            &install,
            &store,
            &mut Cursor::new(b"example.rsp_debugger\n"),
            &mut out,
            &mut err
        ),
        Ok(PackEnableCode::Enabled)
    );
    let (result, output) = run(&folder, &install, &store);
    fs::write(root.join("wrong.out.txt"), &output).unwrap();
    assert_eq!(result, Ok(PackTestCode::Failed), "{output}");
    let failure = output
        .lines()
        .find(|line| line.contains("declared_base") && line.contains("conformance_failed"))
        .unwrap_or_else(|| panic!("{output}"));
    assert!(
        failure.contains("독립 쌍둥이와 다르다: 기대 read16=\"513\", 실제 read16=\"1\""),
        "{failure}"
    );
    assert!(output.contains("base: 선언됨"), "{output}");
}

#[test]
fn the_trace32_template_is_refused_with_the_result_of_having_no_peer() {
    // Mutation: the refusal loses its result (Declared, the person's approval, no unattended
    // permit), names a reason from the driver, starts anything or writes a record.
    // Not alone: refused before a driver starts, so none of the product's deadlines bears on the
    // verdict (`support::supervised_alone`).
    if support::supervised(
        "ahead::rsp::the_trace32_template_is_refused_with_the_result_of_having_no_peer",
    ) {
        return;
    }
    let root = support::case_folder();
    let executable = support::install(&root.join("installed"), support::Simulator::Real);
    let install = Install::beside(&executable);
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let folder = root.join("project/.hbstudio/packs/example.t32_debugger");
    support::copy_tree(&support::in_repository("templates/t32_debugger"), &folder);
    let result = pack_test(
        &PackTestRequest {
            folder: folder.clone(),
        },
        &install,
        &store,
        &mut Vec::new(),
        &mut Vec::new(),
    );
    let english = "example.t32_debugger: no independent conformance peer declared for the executable driver; its capabilities stay Declared: arming it on a bench needs a person's approval of unverified safety for the device, and no unattended permit takes it (HB-27)";
    let korean = "example.t32_debugger: 실행 드라이버의 독립 적합성 상대 선언 없음. 능력 수준은 선언됨이고, 벤치에서 무장하려면 장비마다 확인하지 않은 안전을 사람이 승인해야 하며 무인 실행 허가로는 무장되지 않는다(HB-27)";
    assert!(
        matches!(&result, Err(hbs_cli::CliError::Pack { detail, .. }) if detail.english == english && detail.korean == korean),
        "{result:?}"
    );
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
    assert!(String::from_utf8(run.stderr).unwrap().contains(korean));
    assert!(!store.as_path().exists());
}
