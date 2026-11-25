//! Package FX-UI3 (FR judgment 96 on the FX-GEN-W2 request 4): a profile document whose chain
//! cannot be resolved has one finding, `profile-chain-unresolved`, on its `extends` value with
//! the cause, in both languages: a farther layer cannot be read, it cannot be decoded, the chain
//! comes back to a name it holds, or it is longer than its limit. Before FX-UI3 such a document
//! had no finding at all. Over the regression project of the generality review
//! (`fixtures/s8/multi_profile`), with profile documents written by hand beside its own.

use std::path::{Path, PathBuf};

use gpui::TestAppContext;
use hbs_schema::Severity;
use hbs_schema::language::Language;
use hbs_workspace::{CheckLayer, PROFILE_CHAIN_UNRESOLVED};

use super::{open, open_folder, published, text_of};
use crate::support::{Scratch, Services, copy_folder, product_place};

/// What the finding says: its layer, severity, the line and the text of its range, and its words
/// in English and Korean.
type Said = (
    CheckLayer,
    Severity,
    Option<usize>,
    Option<String>,
    String,
    String,
);

/// The `profile-chain-unresolved` findings of the profile document at `path`, opened.
fn unresolved(services: &Services, path: &Path, cx: &mut TestAppContext) -> Vec<Said> {
    let id = open(services, path, cx);
    let analysis = published(services, id, cx);
    let text = text_of(services, id, cx);
    analysis
        .findings
        .iter()
        .filter(|finding| finding.diagnostic.kind == PROFILE_CHAIN_UNRESOLVED)
        .map(|finding| {
            let range = finding.diagnostic.range;
            (
                finding.layer,
                finding.diagnostic.severity,
                text.position(range.start).map(|at| at.line),
                text.text(range).map(str::to_owned),
                finding.diagnostic.message_in(Language::English).to_owned(),
                finding.diagnostic.message_in(Language::Korean).to_owned(),
            )
        })
        .collect()
}

/// A profile file `name` that extends `parent`, or none.
fn profile(name: &str, parent: Option<&str>) -> Vec<u8> {
    let mut text = format!("schema = 1\nname = \"{name}\"\n");
    if let Some(parent) = parent {
        text.push_str(&format!("extends = \"{parent}\"\n"));
    }
    text.into_bytes()
}

/// Acceptance 5: each cause has its finding on the leaf's `extends` value (line 3, the quoted
/// name), an error of the registry layer, with the cause in both languages. A chain that
/// resolves (nova_a over nova_base) has none. Catches the silence of before FX-UI3 (no finding
/// for any of these documents), a finding put elsewhere than the `extends` value, a cause said
/// in one language only or taken for another (a missing file said to be a cycle).
#[gpui::test]
fn a_profile_whose_chain_cannot_be_resolved_says_why_on_its_extends(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-ui3-chain");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s8/multi_profile");
    let project = copy_folder(&scratch, &fixture, "project");
    let write =
        |file: &str, bytes: &[u8]| -> PathBuf { scratch.write(&["project", "duts", file], bytes) };
    // A farther layer that is not there.
    let lone = write("lone.dut.toml", &profile("lone", Some("missing")));
    // A farther layer that is not TOML, and one the decoder does not take (no `name`).
    let torn = write("torn.dut.toml", &profile("torn", Some("not_toml")));
    write("not_toml.dut.toml", b"schema = \n");
    let nameless = write("nameless.dut.toml", &profile("nameless", Some("no_name")));
    write("no_name.dut.toml", b"schema = 1\n");
    // A chain that comes back to the leaf.
    let ring = write("ring_a.dut.toml", &profile("ring_a", Some("ring_b")));
    write("ring_b.dut.toml", &profile("ring_b", Some("ring_a")));
    // Nine layers: the leaf and eight it extends, one more than the limit of eight.
    let deep = write("deep_0.dut.toml", &profile("deep_0", Some("deep_1")));
    for k in 1..=8 {
        let next = format!("deep_{}", k + 1);
        let parent = (k < 8).then_some(next.as_str());
        write(
            &format!("deep_{k}.dut.toml"),
            &profile(&format!("deep_{k}"), parent),
        );
    }
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    open_folder(&services, &project, cx);
    for (path, value, english, korean) in [
        (
            &lone,
            "\"missing\"",
            "a farther layer cannot be read (",
            "먼 층을 읽지 못한다(",
        ),
        (
            &torn,
            "\"not_toml\"",
            "a farther layer cannot be decoded (",
            "먼 층을 복호하지 못한다(",
        ),
        (
            &nameless,
            "\"no_name\"",
            "a farther layer cannot be decoded (",
            "먼 층을 복호하지 못한다(",
        ),
        (
            &ring,
            "\"ring_b\"",
            "the chain comes back to a profile it holds (ring_a → ring_b → ring_a)",
            "사슬이 돈다(ring_a → ring_b → ring_a)",
        ),
        (
            &deep,
            "\"deep_1\"",
            "the chain is longer than its limit of 8 layers",
            "사슬이 길이 한도 8층을 넘는다",
        ),
    ] {
        let said = unresolved(&services, path, cx);
        let [(layer, severity, line, range, en, ko)] = said.as_slice() else {
            panic!("{}: one finding: {said:#?}", path.display());
        };
        assert_eq!(
            (*layer, *severity, *line, range.as_deref()),
            (CheckLayer::Registry, Severity::Error, Some(3), Some(value)),
            "{}",
            path.display()
        );
        assert!(
            en.starts_with("The profile chain cannot be resolved: ") && en.contains(english),
            "{en}"
        );
        assert!(
            ko.starts_with("프로필 사슬을 풀 수 없다: ") && ko.contains(korean),
            "{ko}"
        );
    }
    assert_eq!(
        unresolved(&services, &project.join("duts").join("nova_a.dut.toml"), cx),
        []
    );
    scratch.finish();
}
