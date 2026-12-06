//! Package FU-LIM: a file of the context's DUT profile chain, or the procedure file the profile
//! names, over its input limit makes the bench layer unavailable with the limit as a value
//! (`InputError::Limit`), said in the window's language after the file and not called the
//! system's message; a file the system cannot read is still said with the system's words named
//! so (acceptance 1 and 3). The same limit in the finding on the `extends` of a profile document
//! whose farther layer is over it. The files are written here and read by the real analysis.

use std::path::{Path, PathBuf};

use gpui::TestAppContext;
use hbs_files::{ChainError, InputError, InputLimitExceeded};
use hbs_schema::language::Language::{self, English, Korean};
use hbs_workspace::{
    CheckLayer, DocumentAnalysis, LayerReason, LayerState, PROFILE_CHAIN_UNRESOLVED,
    ProcedureProblem, ProfileProblem, layer_reason_with_cause_in,
};

use super::{open, published, set_profile};
use crate::support::{Scratch, Services, product_place};

/// `prefix`, then comment lines of at most 1024 bytes up to `size` bytes in all: over the byte
/// limit, under the line limit.
fn over(prefix: &str, size: usize) -> Vec<u8> {
    let mut bytes = prefix.as_bytes().to_vec();
    while bytes.len() < size {
        bytes.push(if bytes.len() % 1024 == 1023 {
            b'\n'
        } else {
            b'#'
        });
    }
    bytes
}

/// The reason of the bench layer of `analysis`; the layer must not have run.
fn bench_reason(analysis: &DocumentAnalysis) -> LayerReason {
    match &analysis.layers[CheckLayer::Bench.index()] {
        LayerState::Unavailable(reason) => reason.clone(),
        LayerState::Done => panic!("the bench layer ran: {:?}", analysis.layers),
    }
}

/// The reason in both languages: English, then Korean.
fn said(reason: &LayerReason) -> [String; 2] {
    [English, Korean].map(|lang: Language| layer_reason_with_cause_in(reason, lang))
}

/// The files of the rig: the test, the profile `leaf` that extends `big` (2097153 bytes), the
/// profile `proc` whose procedure file `long.hbt` has a second line of 65537 bytes.
struct Rig {
    test: PathBuf,
    leaf: PathBuf,
    big: PathBuf,
    procedures: PathBuf,
    long: PathBuf,
}

fn rig(scratch: &Scratch) -> Rig {
    let write = |name: &str, bytes: &[u8]| scratch.write(&["리그 폴더", name], bytes);
    Rig {
        test: write("budget.hbt", b"test Budget\n  wait 1 ms\n"),
        leaf: write(
            "leaf.dut.toml",
            b"schema = 1\nname = \"leaf\"\nextends = \"big\"\n",
        ),
        big: write(
            "big.dut.toml",
            &over("schema = 1\nname = \"big\"\n", 2_097_153),
        ),
        procedures: write(
            "proc.dut.toml",
            b"schema = 1\nname = \"proc\"\nprocedures = \"long.hbt\"\n",
        ),
        long: write(
            "long.hbt",
            format!("group go\n#{}\n", "a".repeat(65_536)).as_bytes(),
        ),
    }
}

/// Acceptance 1 and 3: the bench layer's reason of each, against the words written by hand. The
/// limits are the values, with the file over them. Catches the limit in English in a Korean
/// window (the read's English words of before FU-LIM), the limit called `운영체제 원문` /
/// `OS raw text`, the file left out, the chain's and the procedure file's words swapped, and a
/// system's refusal no longer named the system's words.
#[gpui::test]
fn a_profile_chain_or_procedure_file_over_its_limit_is_said_in_the_windows_language(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("fu-lim-layers");
    let packs = product_place(&scratch);
    let rig = rig(&scratch);
    let missing = scratch.root().join("리그 폴더").join("missing.dut.toml");
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &rig.test, cx);

    set_profile(&services, Some(&rig.leaf), cx);
    let chain = bench_reason(&published(&services, id, cx));
    assert_eq!(
        chain,
        LayerReason::DutProfileNotLoaded(ProfileProblem::Chain(ChainError::Input(
            InputError::Limit {
                path: rig.big.clone(),
                exceeded: InputLimitExceeded::Bytes {
                    size: 2_097_153,
                    limit: 2_097_152,
                },
            }
        )))
    );
    let big = rig.big.display();
    assert_eq!(
        said(&chain),
        [
            format!(
                "could not read the DUT profile · {big} · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes"
            ),
            format!(
                "DUT 프로필을 읽지 못함 · {big} · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트"
            ),
        ]
    );

    set_profile(&services, Some(&rig.procedures), cx);
    let procedure = bench_reason(&published(&services, id, cx));
    assert_eq!(
        procedure,
        LayerReason::DutProfileNotLoaded(ProfileProblem::Procedures(ProcedureProblem::Input(
            InputError::Limit {
                path: rig.long.clone(),
                exceeded: InputLimitExceeded::Line {
                    line: 2,
                    size: 65_537,
                    limit: 65_536,
                },
            }
        )))
    );
    let long = rig.long.display();
    assert_eq!(
        said(&procedure),
        [
            format!(
                "could not read the DUT procedure file · {long} · Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes"
            ),
            format!(
                "DUT 절차 파일을 읽지 못함 · {long} · 쓸 수 없음(입력 한도): 2행 길이 65537바이트, 한도 65536바이트"
            ),
        ]
    );

    // Acceptance 3: the system's refusal of a file that is not there keeps its name.
    set_profile(&services, Some(&missing), cx);
    let unread = bench_reason(&published(&services, id, cx));
    let LayerReason::DutProfileNotLoaded(ProfileProblem::Chain(ChainError::Input(
        InputError::Read { path, detail },
    ))) = &unread
    else {
        panic!("not the system's refusal: {unread:?}");
    };
    assert_eq!(path, &missing);
    assert!(!detail.is_empty());
    let shown = missing.display();
    assert_eq!(
        said(&unread),
        [
            format!("could not read the DUT profile · {shown} · OS raw text: {detail}"),
            format!("DUT 프로필을 읽지 못함 · {shown} · 운영체제 원문: {detail}"),
        ]
    );
    scratch.finish();
}

/// The review's roots refuse a test file of the opened folder over its limit with the limit in
/// the caption's two languages and the file, its line and the sizes as the raw part, in no
/// language (`ReviewIssue`). Written by hand. Catches the limit's English words as the raw part
/// (the read's words of before FU-LIM), the caption of a file that cannot be read, and the
/// byte and line limits swapped.
#[gpui::test]
fn the_review_refuses_a_test_file_over_its_limit_with_the_limit_in_its_caption(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("fu-lim-review");
    let packs = product_place(&scratch);
    let long = scratch.write(
        &["줄 폴더", "long.hbt"],
        format!("test Long\n#{}\n", "a".repeat(65_536)).as_bytes(),
    );
    let big = scratch.write(
        &["크기 폴더", "big.hbt"],
        &over("test Big\n  wait 1 ms\n", 2_097_153),
    );
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let issue = |cx: &mut TestAppContext| {
        let context = services
            .analysis
            .read_with(cx, |analysis, cx| analysis.review_context(cx));
        let Ok(context) = context else {
            panic!("no review context");
        };
        match context.roots() {
            Ok(roots) => panic!("roots read: {}", roots.len()),
            Err(issue) => (issue.label.english, issue.label.korean, issue.raw),
        }
    };
    super::open_folder(&services, &scratch.root().join("줄 폴더"), cx);
    assert_eq!(
        issue(cx),
        (
            "Unavailable (input limit): line length",
            "쓸 수 없음(입력 한도): 줄 길이",
            format!("{}:2 · 65537 > 65536", long.display())
        )
    );
    super::open_folder(&services, &scratch.root().join("크기 폴더"), cx);
    assert_eq!(
        issue(cx),
        (
            "Unavailable (input limit): file size",
            "쓸 수 없음(입력 한도): 파일 크기",
            format!("{} · 2097153 > 2097152", big.display())
        )
    );
    scratch.finish();
}

/// The `profile-chain-unresolved` finding of the profile document at `path`, opened: its words
/// in English, then Korean.
fn unresolved(services: &Services, path: &Path, cx: &mut TestAppContext) -> Vec<[String; 2]> {
    let id = open(services, path, cx);
    published(services, id, cx)
        .findings
        .iter()
        .filter(|finding| finding.diagnostic.kind == PROFILE_CHAIN_UNRESOLVED)
        .map(|finding| [English, Korean].map(|lang| finding.diagnostic.message_in(lang).to_owned()))
        .collect()
}

/// The finding on the `extends` of the document `leaf`, whose farther layer `big` is over its
/// limit (FX-UI3's "a farther layer cannot be read"), says the limit after the file in each
/// language, written by hand. Catches the limit in English in the Korean words, and the limit
/// called the system's message.
#[gpui::test]
fn the_extends_of_a_profile_whose_farther_layer_is_over_its_limit_says_the_limit(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("fu-lim-extends");
    let packs = product_place(&scratch);
    let rig = rig(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let big = rig.big.display();
    assert_eq!(
        unresolved(&services, &rig.leaf, cx),
        [[
            format!(
                "The profile chain cannot be resolved: a farther layer cannot be read ({big} · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes)"
            ),
            format!(
                "프로필 사슬을 풀 수 없다: 먼 층을 읽지 못한다({big} · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트)"
            ),
        ]]
    );
    scratch.finish();
}
