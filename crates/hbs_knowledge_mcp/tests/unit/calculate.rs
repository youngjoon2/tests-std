//! The plan of `check` and `plan` (`src/calculate.rs`), looked at where the reply carries no
//! sentence: a unit test of that module, here because fixture code serves tests only.
use super::*;
use hbs_schema::language::Language;

/// FX-CLEAN (FR judgment 96 on the FX-CLI5 request 2): a profile a `duts` line names that the
/// snapshot does not hold is `dut-profile-unreadable` on its name, and its reason is in each
/// language in the sentence of that language. The reply of `check` and `plan` carries no
/// sentence (contract 41), so the plan is looked at here. Catches the one text
/// `profile_outside_snapshot` of before FX-CLEAN in the sentences of both languages.
#[test]
fn a_profile_outside_the_snapshot_is_said_in_each_language() {
    let bindings = Bindings {
        registry: hbs_catalog::fixtures::std_registry(),
        profile: Some(hbs_bench::fixtures::dut_ecu_a()),
        unavailable: Vec::new(),
    };
    let doc =
        TextDocument::parse(b"uses supply main\ntest Family\n  duts ecu_a ecu_b\n  main.off\n")
            .unwrap();
    let script = hbs_script::parse(&doc);
    let source = hbs_files::digest(doc.as_bytes());
    let plan = plan_of(&bindings, &SourceFile::new(&doc, &script, &source));
    let [found] = plan.diagnostics() else {
        panic!("{:?}", plan.diagnostics());
    };
    assert_eq!(found.kind.0, "dut-profile-unreadable");
    assert_eq!(doc.text(found.range), Some("ecu_b"));
    assert_eq!(
        found.message_in(Language::English),
        "DUT profile ecu_b: could not read it: the snapshot holds only the selected profile. The test runs on the other profiles of this line."
    );
    assert_eq!(
        found.message_in(Language::Korean),
        "DUT 프로필 `ecu_b` 파일을 읽지 못했다: 스냅샷에는 고른 프로필만 있다. 이 테스트는 이 줄의 다른 프로필로 돈다."
    );
}
