//! The plan's part of package FX-CLEAN (FR judgment 96 on the FX-CLI5 request 2): the reason of
//! a listed profile that could not be used (`Listed::NotLoaded`) is in both languages, so a
//! plan input put together by hand says it in each language as one `assemble` put together
//! does. Each test names the change it catches.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{
    DutInput, Listed, ListedSource, PlanInput, ProfileProcedures, Selection, assemble,
    build_assembled, build_with,
};
use hbs_schema::fixtures::name;
use hbs_schema::language::{Language, LocalizedText};

use super::support::written;

/// A plan input put together by hand (as `hbs_knowledge_mcp` and the workspace's form do) with
/// a listed profile that could not be read: the sentence of each language holds the reason of
/// that language, word for word the sentences of the same input put together by `assemble`.
/// Catches the one English text of before FX-CLEAN inside the Korean sentence of a hand input
/// (`head.rs` saying `reason.english` in both), and a plan that says one language's reason in
/// both.
#[test]
fn a_hand_input_says_the_reason_of_an_unreadable_listed_profile_in_each_language() {
    let file = written(
        "uses supply main\ntest Family\n  duts ecu_a ecu_b\n  main.off\n",
        'c',
    );
    let registry = std_registry();
    let run = dut_ecu_a();
    let reason = LocalizedText {
        english: "the snapshot holds only the selected profile".to_owned(),
        korean: "스냅샷에는 고른 프로필만 있다".to_owned(),
    };
    let listed = [Listed::NotLoaded {
        name: name("ecu_b"),
        reason: reason.clone(),
    }];
    let by_hand = build_with(
        &PlanInput {
            files: &[file.source()],
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &run,
                procedures: None,
            }),
            listed: &listed,
        },
        Default::default(),
    );
    let [found] = by_hand.diagnostics() else {
        panic!("{:?}", by_hand.diagnostics());
    };
    assert_eq!(found.kind.0, "dut-profile-unreadable");
    assert_eq!(
        found.message_in(Language::English),
        "DUT profile ecu_b: could not read it: the snapshot holds only the selected profile. The test runs on the other profiles of this line."
    );
    assert_eq!(
        found.message_in(Language::Korean),
        "DUT 프로필 `ecu_b` 파일을 읽지 못했다: 스냅샷에는 고른 프로필만 있다. 이 테스트는 이 줄의 다른 프로필로 돈다."
    );
    let assembled = assemble(
        &[file.source()],
        Some(ProfileProcedures {
            profile: &run,
            layers: &[],
        }),
        |_| ListedSource::Unreadable(&reason),
        &registry,
        &[],
        |_| unreachable!("no group is offered"),
    )
    .unwrap();
    let plan = build_assembled(&[assembled], &Selection::default());
    let [assembled_found] = plan.diagnostics() else {
        panic!("{:?}", plan.diagnostics());
    };
    for language in [Language::English, Language::Korean] {
        assert_eq!(
            assembled_found.message_in(language),
            found.message_in(language),
            "{language:?}"
        );
    }
}
