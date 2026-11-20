//! `read_profile_chain` (`hbs_files.md` 17): `ecu_b` to `ecu_a`, the expected digests, a cycle,
//! the depth bound (the eighth file's `extends`) and a cycle at the bound (`Cycle` first), a
//! missing file, a file that is not UTF-8, one that is not TOML, an `extends` that is not a
//! name, and a leaf whose file name gives no profile name. The ranges and excerpts are counted
//! by hand from the texts written here. The chains are written in scratch folders with Hangul
//! and spaces in their path (WU-4). The files of a chain decode layer by layer to the profile
//! fixtures, each finding a range of the file it is about, so its excerpt comes from that
//! file's bytes (`hbs_bench.md` 17).

use std::path::Path;

use hbs_bench::fixtures::{
    TEXT_DUT_ECU_A, TEXT_DUT_ECU_B, digest_dut_ecu_a, digest_dut_ecu_b, dut_ecu_a, dut_ecu_b,
};
use hbs_bench::{DutLayer, decode_dut_layer, resolve_profile};
use hbs_files::fixtures::example_project;
use hbs_files::{
    ChainError, InputError, PROFILE_CHAIN_MAX, ProfileChain, TomlError, excerpt, parse_toml,
    read_profile_chain,
};
use hbs_schema::fixtures::digest as fake;
use hbs_schema::{Digest, UnitTable};

use crate::support::{range, remove, scratch, shown, toml, write};

fn duts() -> std::path::PathBuf {
    example_project().join("duts")
}

fn chain_of(leaf: &Path, expected: &[Digest]) -> Result<ProfileChain, ChainError> {
    read_profile_chain(leaf, expected)
}

/// The layers of a chain, each decoded from its file with its name, and the resolved profile.
fn resolved(chain: &ProfileChain) -> hbs_schema::Decoded<hbs_bench::DutProfile> {
    let units = UnitTable::product();
    let layers: Vec<DutLayer> = chain
        .files
        .iter()
        .map(|file| {
            let Ok(name) = hbs_files::profile_name_of(&file.path) else {
                panic!("no profile name: {}", file.path.display());
            };
            let decoded = decode_dut_layer(&toml(&file.bytes), &units, Some(&name));
            match decoded.value {
                Some(layer) if decoded.diagnostics.is_empty() => layer,
                _ => panic!("{}: {:?}", file.path.display(), decoded.diagnostics),
            }
        })
        .collect();
    resolve_profile(&layers)
}

#[test]
fn ecu_b_reads_ecu_b_then_ecu_a_and_resolves_to_its_fixture() {
    let chain = chain_of(&duts().join("ecu_b.dut.toml"), &[]).unwrap();
    assert_eq!(chain.files.len(), 2);
    assert_eq!(chain.files[0].path, duts().join("ecu_b.dut.toml"));
    assert_eq!(chain.files[0].bytes, TEXT_DUT_ECU_B.as_bytes());
    assert_eq!(chain.files[0].digest, digest_dut_ecu_b());
    assert_eq!(chain.files[1].path, duts().join("ecu_a.dut.toml"));
    assert_eq!(chain.files[1].bytes, TEXT_DUT_ECU_A.as_bytes());
    assert_eq!(chain.files[1].digest, digest_dut_ecu_a());
    let profile = resolved(&chain);
    assert_eq!(profile.diagnostics, []);
    assert_eq!(profile.value, Some(dut_ecu_b()));

    let alone = chain_of(&duts().join("ecu_a.dut.toml"), &[]).unwrap();
    assert_eq!(alone.files.len(), 1);
    let profile = resolved(&alone);
    assert_eq!(
        (profile.value, profile.diagnostics),
        (Some(dut_ecu_a()), Vec::new())
    );
}

/// The expected digests are checked file by file, leaf first; their number must be the number
/// of files of the chain.
#[test]
fn the_expected_digests_are_checked_file_by_file() {
    let leaf = duts().join("ecu_b.dut.toml");
    let both = [digest_dut_ecu_b(), digest_dut_ecu_a()];
    assert_eq!(chain_of(&leaf, &both).unwrap().files.len(), 2);
    assert_eq!(
        chain_of(&leaf, &[digest_dut_ecu_b(), fake('a')]),
        Err(ChainError::Input(InputError::DigestMismatch {
            path: duts().join("ecu_a.dut.toml"),
            expected: fake('a'),
            actual: digest_dut_ecu_a(),
        }))
    );
    assert_eq!(
        chain_of(&leaf, &[fake('b'), digest_dut_ecu_a()]),
        Err(ChainError::Input(InputError::DigestMismatch {
            path: leaf.clone(),
            expected: fake('b'),
            actual: digest_dut_ecu_b(),
        }))
    );
    assert_eq!(
        chain_of(&leaf, &[digest_dut_ecu_b()]),
        Err(ChainError::LengthMismatch {
            expected: 1,
            read: 2
        })
    );
    assert_eq!(
        chain_of(
            &leaf,
            &[digest_dut_ecu_b(), digest_dut_ecu_a(), digest_dut_ecu_a()]
        ),
        Err(ChainError::LengthMismatch {
            expected: 3,
            read: 2
        })
    );
}

/// A profile that extends itself, and two that extend each other: the names in order with the
/// repeated one last, the file that names it again, the range of that `extends` value.
#[test]
fn a_name_that_comes_twice_is_a_cycle() {
    let (root, folder) = scratch("files-chain-cycle");
    // `schema = 1␊` 0..11, `name = "ecu_a"␊` 11..26, `extends = "ecu_a"` 26..43: the value
    // is 36..43, line 3, column 11.
    let own = "schema = 1\nname = \"ecu_a\"\nextends = \"ecu_a\"\n";
    write(&folder.join("ecu_a.dut.toml"), own);
    assert_eq!(
        chain_of(&folder.join("ecu_a.dut.toml"), &[]),
        Err(ChainError::Cycle {
            names: vec!["ecu_a".to_owned(), "ecu_a".to_owned()],
            path: folder.join("ecu_a.dut.toml"),
            range: range(36, 43),
            excerpt: shown(3, 11, "extends = \"ecu_a\""),
        })
    );
    // `extends = "b"` is 0..13: the value 10..13, line 1, column 11.
    write(&folder.join("a.dut.toml"), "extends = \"b\"\n");
    write(&folder.join("b.dut.toml"), "extends = \"a\"\n");
    assert_eq!(
        chain_of(&folder.join("a.dut.toml"), &[]),
        Err(ChainError::Cycle {
            names: vec!["a".to_owned(), "b".to_owned(), "a".to_owned()],
            path: folder.join("b.dut.toml"),
            range: range(10, 13),
            excerpt: shown(1, 11, "extends = \"a\""),
        })
    );
    remove(&root);
}

/// Eight files is the most a chain holds: the eighth file's `extends` that names a ninth is
/// `TooDeep` at that value; one that names a file already in the chain is `Cycle`.
#[test]
fn the_eighth_file_may_not_extend_a_ninth() {
    let (root, folder) = scratch("files-chain-deep");
    for index in 1..PROFILE_CHAIN_MAX {
        write(
            &folder.join(format!("p{index}.dut.toml")),
            format!("extends = \"p{}\"\n", index + 1),
        );
    }
    let last = folder.join("p8.dut.toml");
    write(&last, "schema = 1\n");
    let chain = chain_of(&folder.join("p1.dut.toml"), &[]).unwrap();
    assert_eq!(chain.files.len(), PROFILE_CHAIN_MAX);
    assert_eq!(chain.files[7].path, last);

    // `extends = "p9"`: the value 10..14, line 1, column 11.
    write(&last, "extends = \"p9\"\n");
    assert_eq!(
        chain_of(&folder.join("p1.dut.toml"), &[]),
        Err(ChainError::TooDeep {
            limit: 8,
            path: last.clone(),
            range: range(10, 14),
            excerpt: shown(1, 11, "extends = \"p9\""),
        })
    );
    write(&last, "extends = \"p1\"\n");
    let mut names: Vec<String> = (1..=8).map(|index| format!("p{index}")).collect();
    names.push("p1".to_owned());
    assert_eq!(
        chain_of(&folder.join("p1.dut.toml"), &[]),
        Err(ChainError::Cycle {
            names,
            path: last,
            range: range(10, 14),
            excerpt: shown(1, 11, "extends = \"p1\""),
        })
    );
    remove(&root);
}

/// A file of the chain that is not there, the leaf or an ancestor, is the read error of that
/// path.
#[test]
fn a_missing_file_is_the_read_error_of_its_path() {
    let (root, folder) = scratch("files-chain-missing");
    write(&folder.join("leaf.dut.toml"), "extends = \"gone\"\n");
    let missing = |error: Result<ProfileChain, ChainError>, path: &Path| match error {
        Err(ChainError::Input(InputError::Read { path: read, detail })) => {
            assert_eq!(read, path);
            assert!(!detail.is_empty());
        }
        other => panic!("not a read error: {other:?}"),
    };
    missing(
        chain_of(&folder.join("leaf.dut.toml"), &[]),
        &folder.join("gone.dut.toml"),
    );
    missing(
        chain_of(&folder.join("none.dut.toml"), &[]),
        &folder.join("none.dut.toml"),
    );
    remove(&root);
}

/// A file of the chain that is not UTF-8 is `NotText` at its first byte that is not, with the
/// excerpt there; one that is UTF-8 and not TOML is `Toml` with the parser's refusal of its
/// bytes, which carries its own excerpt.
#[test]
fn a_file_that_is_not_text_or_not_toml_names_its_place() {
    let (root, folder) = scratch("files-chain-text");
    // `schema = 1␊` 0..11, `name = "` 11..19, then the byte FF: line 2, column 9.
    let broken: &[u8] = b"schema = 1\nname = \"\xFF\"\n";
    write(&folder.join("leaf.dut.toml"), broken);
    assert_eq!(
        chain_of(&folder.join("leaf.dut.toml"), &[]),
        Err(ChainError::NotText {
            path: folder.join("leaf.dut.toml"),
            valid_up_to: 19,
            excerpt: shown(2, 9, r#"name = "\xFF""#),
        })
    );
    write(&folder.join("child.dut.toml"), "extends = \"leaf\"\n");
    assert!(matches!(
        chain_of(&folder.join("child.dut.toml"), &[]),
        Err(ChainError::NotText { path, valid_up_to: 19, .. }) if path == folder.join("leaf.dut.toml")
    ));

    let not_toml = "schema = 1\nname = \n";
    write(&folder.join("leaf.dut.toml"), not_toml);
    let Err(refusal @ TomlError::Syntax { .. }) = parse_toml(not_toml.as_bytes()) else {
        panic!("the text is TOML");
    };
    let TomlError::Syntax {
        excerpt: Some(at), ..
    } = &refusal
    else {
        panic!("the refusal has no excerpt: {refusal:?}");
    };
    assert_eq!((at.line, at.text.as_str()), (2, "name = "));
    assert_eq!(
        chain_of(&folder.join("child.dut.toml"), &[]),
        Err(ChainError::Toml {
            path: folder.join("leaf.dut.toml"),
            error: refusal,
        })
    );
    remove(&root);
}

/// A root `extends` that is not a string holding a name is `ExtendsForm` at its value; an
/// `extends` below the root is not the chain's.
#[test]
fn an_extends_that_is_not_a_name_is_refused_at_its_value() {
    let (root, folder) = scratch("files-chain-form");
    let leaf = folder.join("leaf.dut.toml");
    for (text, end, line) in [
        ("extends = 3\n", 11, "extends = 3"),
        ("extends = \"ecu a\"\n", 17, "extends = \"ecu a\""),
        ("extends = \"../ecu_a\"\n", 20, "extends = \"../ecu_a\""),
        (
            "extends = { name = \"x\" }\n",
            24,
            "extends = { name = \"x\" }",
        ),
        ("extends = [\"ecu_a\"]\n", 19, "extends = [\"ecu_a\"]"),
    ] {
        write(&leaf, text);
        assert_eq!(
            chain_of(&leaf, &[]),
            Err(ChainError::ExtendsForm {
                path: leaf.clone(),
                range: range(10, end),
                excerpt: shown(1, 11, line),
            }),
            "{text}"
        );
    }
    write(&leaf, "schema = 1\n\n[var]\nextends = \"ecu_a\"\n");
    assert_eq!(chain_of(&leaf, &[]).unwrap().files.len(), 1);
    remove(&root);
}

/// The names of a chain come from the file names: a leaf whose file name gives no profile name
/// is refused before anything is read.
#[test]
fn a_leaf_without_a_profile_name_is_refused_before_reading() {
    let leaf = example_project().join("hbstudio.toml");
    assert_eq!(
        chain_of(&leaf, &[]),
        Err(ChainError::Input(InputError::PathForm {
            text: leaf.to_string_lossy().into_owned()
        }))
    );
}

/// The layers of a chain decode one file at a time: a layer's finding is a range of its own
/// file, the resolution's a range of the leaf, so each excerpt is made from the bytes of the
/// file the chain gave for it.
#[test]
fn each_finding_of_a_chain_shows_in_its_own_file() {
    let (root, folder) = scratch("files-chain-findings");
    // The leaf: `[role.main]` (line 5) feeds a rail no layer has; `feeds = "kl30"` is line 7.
    let leaf = "schema = 1\nname = \"leaf_a\"\nextends = \"base_a\"\n\n[role.main]\ntype = \"supply\"\nfeeds = \"kl30\"\n";
    // The ancestor: a nominal value that is not a quantity, on line 5.
    let base = "schema = 1\nname = \"base_a\"\n\n[rail.vbat]\nnominal = \"x\"\nmin = \"6 V\"\nmax = \"16 V\"\nmax_current = \"2 A\"\n";
    write(&folder.join("leaf_a.dut.toml"), leaf);
    write(&folder.join("base_a.dut.toml"), base);
    let chain = chain_of(&folder.join("leaf_a.dut.toml"), &[]).unwrap();
    let units = UnitTable::product();
    let tree = |index: usize| parse_toml(&chain.files[index].bytes).unwrap();
    let ancestor = decode_dut_layer(&tree(1), &units, Some("base_a"));
    assert_eq!(ancestor.value, None);
    let at = ancestor.diagnostics[0].range;
    let in_ancestor = excerpt(&chain.files[1].bytes, at).unwrap();
    assert_eq!(
        (in_ancestor.line, in_ancestor.text.as_str()),
        (5, "nominal = \"x\"")
    );

    let fixed = base.replace("\"x\"", "\"12 V\"");
    write(&folder.join("base_a.dut.toml"), &fixed);
    let chain = chain_of(&folder.join("leaf_a.dut.toml"), &[]).unwrap();
    let layers: Vec<DutLayer> = chain
        .files
        .iter()
        .zip(["leaf_a", "base_a"])
        .map(|(file, name)| {
            decode_dut_layer(&parse_toml(&file.bytes).unwrap(), &units, Some(name))
                .value
                .unwrap()
        })
        .collect();
    let profile = resolve_profile(&layers);
    assert_eq!(profile.value, None);
    let Some(unknown) = profile
        .diagnostics
        .iter()
        .find(|found| found.kind == hbs_schema::DiagnosticKind("rail-unknown"))
    else {
        panic!("no rail-unknown: {:?}", profile.diagnostics);
    };
    let in_leaf = excerpt(&chain.files[0].bytes, unknown.range).unwrap();
    assert_eq!(
        (in_leaf.line, in_leaf.text.as_str()),
        (7, "feeds = \"kl30\"")
    );
    remove(&root);
}
