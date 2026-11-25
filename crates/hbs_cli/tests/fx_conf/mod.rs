#![cfg(test)]
//! FX-CONF (judgment 99, FX-FMT requests 1-3; contract 35 32.3.1 and 32.5.1, `hbs_link.md`
//! "적합성 상대의 Modbus TCP와 레지스터", `hbs_cli.md` 22.9.1): `hbs pack test` of descriptor
//! files that use `modbus_tcp` and `reg` (the function `hbs.exe pack test` runs, with the
//! product driver `hbs-driver-std.exe` and the independent simulator `hbs-sim.exe` as real
//! processes over the conformance tunnel; no port, device or network is opened), copies with
//! wrong answers, the new product template, and the binding check of registers through the
//! whole decode of a real file.
use super::support;
use hbs_bench::{PackManifest, descriptor::decode_descriptor};
use hbs_cli::{Install, PackTestCode, PackTestRequest, pack_test};
use hbs_machine_store::read::StoreRoot;
use hbs_schema::UnitTable;
use std::{fs, path::Path};

const TEMPLATE_PACK: &str = include_str!("../../../../templates/modbus_tcp_supply/pack.toml");
const TEMPLATE: &str = include_str!("../../../../templates/modbus_tcp_supply/supply.driver.toml");
const DIGESTS: &str = include_str!("../../../../fixtures/s9/conformance/template.digests");

/// An install with the real product driver beside `hbs.exe` and the real simulator.
fn installed(root: &Path) -> Install {
    let executable = support::install(&root.join("installed"), support::Simulator::Real);
    fs::copy(
        support::built("hbs-driver-std.exe"),
        executable.with_file_name("hbs-driver-std.exe"),
    )
    .unwrap();
    Install::beside(&executable)
}

/// `hbs pack test <folder>` with a store of its own under the case folder: the code and the
/// stdout text the command gives.
fn test_pack(install: &Install, root: &Path, folder: &Path, label: &str) -> (PackTestCode, String) {
    let store = StoreRoot::new(root.join(format!("machine-{label}"))).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = pack_test(
        &PackTestRequest {
            folder: folder.to_path_buf(),
        },
        install,
        &store,
        &mut out,
        &mut err,
    );
    fs::write(root.join(format!("{label}.out.txt")), &out).unwrap();
    fs::write(root.join(format!("{label}.err.txt")), &err).unwrap();
    let output = String::from_utf8(out).unwrap();
    match result {
        Ok(code) => (code, output),
        Err(error) => panic!(
            "{label}: {error:?}; {}; {output}",
            String::from_utf8_lossy(&err)
        ),
    }
}

#[test]
fn the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver() {
    // Mutation: the byte peer leaves out the MBAP header or its transaction matching, the
    // runner opens without the TCP unit, the peer cannot spell a register, or the template
    // fails its own simulation: each fails a vector and the result is Failed.
    if support::supervised(
        "fx_conf::the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver",
    ) {
        return;
    }
    let root = support::case_folder();
    let install = installed(&root);
    for source in ["fixtures/s9/register/pack", "templates/modbus_tcp_supply"] {
        let label = source.rsplit('/').next().unwrap();
        let folder = root.join(label);
        support::copy_tree(&support::in_repository(source), &folder);
        let (code, output) = test_pack(&install, &root, &folder, label);
        let failures = output
            .lines()
            .filter(|line| line.contains("conformance_failed"))
            .collect::<Vec<_>>();
        assert_eq!(code, PackTestCode::Passed, "{source}: {failures:?}");
        assert!(output.contains("base: 자기 시뮬레이션과 일치"), "{output}");
        assert!(
            output.contains("safety_eof: 자기 시뮬레이션과 일치"),
            "{output}"
        );
        assert!(
            !output.contains("선언됨") && !output.contains("실장비 검증"),
            "{output}"
        );
    }
}

#[test]
fn modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause() {
    // Mutation: an exception reply, a wrong register value or a reply of another length is
    // taken as a pass, or the failure loses the refusal, the values or the received bytes.
    if support::supervised("fx_conf::modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause")
    {
        return;
    }
    let root = support::case_folder();
    let install = installed(&root);
    let voltage = "\"04 00 10 00 01\" = { reply_cases = { state = \"output_state\", values = { on = \"04 02 {v:reg(u16,msb_first,0.01 V)}\", off = \"04 02 00 00\" } } }";
    let setpoint = "\"03 00 00 00 02\" = { reply = \"03 04 {v:reg(u16,msb_first,0.01 V)} {limit:reg(u16,msb_first,0.001 A)}\" }";
    assert!(TEMPLATE.contains(voltage) && TEMPLATE.contains(setpoint));
    for (label, from, to, cause) in [
        (
            // MODBUS Application Protocol V1.1b3 7: the exception of 04, code 02.
            "exception",
            voltage,
            "\"04 00 10 00 01\" = { reply = \"84 02\" }",
            "the device refused the call (outcome rejected)",
        ),
        (
            "wrong_value",
            setpoint,
            "\"03 00 00 00 02\" = { reply = \"03 04 00 00 00 00\" }",
            "independent twin differs",
        ),
        (
            "short_reply",
            voltage,
            "\"04 00 10 00 01\" = { reply = \"04 02 00\" }",
            "reply does not match the whole declared template",
        ),
    ] {
        let folder = root.join(label);
        support::copy_tree(
            &support::in_repository("templates/modbus_tcp_supply"),
            &folder,
        );
        fs::write(
            folder.join("supply.driver.toml"),
            TEMPLATE.replace(from, to),
        )
        .unwrap();
        let (code, output) = test_pack(&install, &root, &folder, label);
        assert_eq!(code, PackTestCode::Failed, "{label}: {output}");
        assert!(
            output.lines().any(|line| line.contains("declared_base")
                && line.contains("conformance_failed")
                && line.contains(cause)
                && line.contains("received=0")),
            "{label}: {output}"
        );
        assert!(output.contains("base: 선언됨"), "{label}: {output}");
    }
}

fn manifest(text: &str) -> PackManifest {
    let tree = hbs_files::parse_toml(text.as_bytes()).unwrap();
    let decoded = hbs_bench::decode_manifest(&tree, None);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    decoded.value.unwrap()
}

fn std_registry() -> hbs_catalog::Registry {
    let places = hbs_files::PackPlaces {
        product: Some(hbs_files::fixtures::product_place()),
        user: None,
        project: None,
    };
    hbs_catalog::Registry::build(
        hbs_files::load_registry(&places, None, &[]),
        UnitTable::product(),
    )
}

/// The whole decode and the host's type check of a descriptor text for the template's pack.
fn checked(text: &str) -> Vec<(String, hbs_schema::Layer)> {
    let tree = hbs_files::parse_toml(text.as_bytes()).unwrap();
    let decoded = decode_descriptor(&tree, &UnitTable::product());
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let descriptor = decoded.value.unwrap();
    let manifest = manifest(TEMPLATE_PACK);
    let registry = std_registry();
    let driver = &manifest.drivers[0];
    let types = driver
        .implements
        .iter()
        .map(|id| registry.type_by_id(id).unwrap().clone())
        .collect::<Vec<_>>();
    hbs_plan::validate_descriptor(
        &descriptor,
        &types,
        &driver.groups,
        &manifest.id,
        &driver.id,
        registry.units(),
    )
    .diagnostics
    .into_iter()
    .map(|diagnostic| (diagnostic.kind.0.to_string(), diagnostic.layer))
    .collect()
}

#[test]
fn the_modbus_tcp_template_is_unverified_typed_and_its_digests_are_the_hand_ones() {
    // Mutation: the template loses its unverified marking, a field of it fails the host's
    // type check, or a file changes without its hand digest.
    assert!(TEMPLATE_PACK.contains("템플릿(미검증)") && TEMPLATE.contains("템플릿(미검증)"));
    for text in [TEMPLATE_PACK, TEMPLATE] {
        assert!(!text.as_bytes().contains(&b'\r') && text.ends_with('\n'));
    }
    let tree = hbs_files::parse_toml(TEMPLATE.as_bytes()).unwrap();
    assert!(
        decode_descriptor(&tree, &UnitTable::product())
            .value
            .unwrap()
            .unverified_template
    );
    assert_eq!(checked(TEMPLATE), []);
    let mut lines = DIGESTS.lines();
    assert_eq!(lines.next(), Some("hbs-template-digests 1"));
    let rows = lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('|').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let file = |path: &str| {
        rows.iter()
            .find(|row| row[0] == "file" && row[1] == path)
            .map(|row| row[2])
            .unwrap()
    };
    let listed = [
        ("pack.toml", TEMPLATE_PACK),
        ("supply.driver.toml", TEMPLATE),
    ]
    .map(|(path, text)| (path.to_owned(), hbs_files::digest(text.as_bytes())));
    for (path, digest) in &listed {
        assert_eq!(
            file(&format!("templates/modbus_tcp_supply/{path}")),
            digest.as_str()
        );
    }
    let pack = rows
        .iter()
        .find(|row| row[0] == "pack" && row[1] == "example.modbus_tcp_supply")
        .unwrap();
    assert_eq!(pack[2], hbs_files::pack_digest(&listed).as_str());
    assert_eq!(rows.len(), 3);
}

#[test]
fn a_register_written_for_another_kind_of_field_is_the_binding_layers_template_type() {
    // Mutation (FX-FMT request 3): a quantity register in the enum field `output` or an
    // integer register in the quantity field `voltage` passes the whole decode and type check,
    // or the diagnostic leaves the binding layer.
    for (from, to) in [
        (
            "reply = \"01 01 {output:hex(2)}\"\nmap = { \"00\" = \"off\", \"01\" = \"on\" }",
            "reply = \"01 02 {output:reg(u16,msb_first,1 V)}\"",
        ),
        (
            "reply = \"04 02 {voltage:reg(u16,msb_first,0.01 V)}\"",
            "reply = \"04 02 {voltage:reg(u16,msb_first)}\"",
        ),
    ] {
        assert!(TEMPLATE.contains(from), "{from}");
        let changed = TEMPLATE.replace(from, to);
        assert_eq!(
            checked(&changed),
            [("template-type".to_owned(), hbs_schema::Layer::Binding)],
            "{to}"
        );
    }
}
