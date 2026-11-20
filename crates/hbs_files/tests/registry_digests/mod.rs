//! The digests of contract 26 (`hbs_files.md` 29.2 to 29.4): the registry content digest and
//! the run input digest against hand-computed values (`sha256sum` and `Get-FileHash
//! -Algorithm SHA256` over the text in the comment, `<64 x>` the letter `x` 64 times, every
//! line ending in LF), and every block of `fixtures/s2/digests/registry.txt`: its value is the
//! digest of its hashed text, and the function of the block gives it from its inputs.

use hbs_bench::fixtures::{digest_descriptor_relay8, digest_manifest_relay8};
use hbs_catalog::fixtures::{
    TEXT_DIGESTS_REGISTRY, TEXT_DIGESTS_STD, digest_example_registry, digest_std_can,
    digest_std_console, digest_std_debugger, digest_std_manifest, digest_std_pack, digest_std_raw,
    digest_std_registry, digest_std_relay, digest_std_supply, std_pack_entry, std_snapshot,
};
use hbs_files::{
    RunInputs, digest, pack_digest, registry_content_digest, run_input_digest, run_inputs_digest,
};
use hbs_schema::fixtures::{digest as fake, type_name};
use hbs_schema::{Digest, TypeName};

fn expected(text: &str) -> Digest {
    Digest::new(text).unwrap_or_else(|| panic!("`{text}` is not a digest"))
}

fn pack(id: &str, version: &str, digest: Digest) -> (TypeName, String, Digest) {
    (type_name(id), version.to_owned(), digest)
}

/// `pack a 1.0.0 sha256:<64 a>`, `pack b 2.0.0 sha256:<64 b>`, `pin x 1`: the order given
/// does not matter.
#[test]
fn the_content_lines_are_sorted_by_their_bytes() {
    let value = expected("sha256:d8358115f0f69ebc339ed6da3fa946301b1803e5276adcdcda27cd0f16dbb8b4");
    let a = pack("a", "1.0.0", fake('a'));
    let b = pack("b", "2.0.0", fake('b'));
    let pin = (type_name("x"), 1);
    assert_eq!(
        registry_content_digest(&[a.clone(), b.clone()], std::slice::from_ref(&pin)),
        value
    );
    assert_eq!(registry_content_digest(&[b, a], &[pin]), value);
}

/// `pack b 2.0.0 sha256:<64 b>`, `pin x 10`, `pin x 9`: bytes, not numbers (`1` before `9`).
#[test]
fn pins_sort_by_bytes_not_by_number() {
    assert_eq!(
        registry_content_digest(
            &[pack("b", "2.0.0", fake('b'))],
            &[(type_name("x"), 9), (type_name("x"), 10)],
        ),
        expected("sha256:e9811be2ebaa39429e7c109fafdcbde4a2ea2de042a450c45183d11f6e08bd2e")
    );
}

#[test]
fn no_pack_and_no_pin_is_the_digest_of_no_bytes() {
    assert_eq!(
        registry_content_digest(&[], &[]),
        expected("sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    );
}

#[test]
fn a_pack_given_twice_is_two_lines() {
    let once = registry_content_digest(&[pack("a", "1.0.0", fake('a'))], &[]);
    let twice = registry_content_digest(
        &[pack("a", "1.0.0", fake('a')), pack("a", "1.0.0", fake('a'))],
        &[],
    );
    assert_ne!(once, twice);
}

/// The sample of `registry.txt` (`run sample`): two tests `<64 a>`, `<64 b>`; the chain
/// `<64 c>`, `<64 d>`; the model `<64 e>`; one import `<64 f>`; the procedure `<64 1>`; two
/// listed files `<64 2>`, `<64 3>`; the registry `<64 4>`.
fn sample() -> [Digest; 10] {
    ['a', 'b', 'c', 'd', 'e', 'f', '1', '2', '3', '4'].map(fake)
}

#[test]
fn the_run_input_lines_come_in_their_order_each_list_as_given() {
    let [a, b, c, d, e, f, one, two, three, four] = sample();
    let inputs = RunInputs {
        tests: &[a.clone(), b.clone()],
        dut: &[c.clone(), d.clone()],
        sim: Some(&e),
        imports: std::slice::from_ref(&f),
        procedure: Some(&one),
        listed: &[two.clone(), three.clone()],
        registry: &four,
    };
    assert_eq!(
        run_inputs_digest(&inputs),
        expected("sha256:a91d180c98c566ff1964d149606c5f69ed7acb19c762d8c02b5069308458d0fc")
    );
    let chain_swapped = RunInputs {
        dut: &[d, c],
        ..inputs
    };
    assert_ne!(
        run_inputs_digest(&chain_swapped),
        run_inputs_digest(&inputs)
    );
    let listed_swapped = RunInputs {
        listed: &[three, two],
        ..inputs
    };
    assert_ne!(
        run_inputs_digest(&listed_swapped),
        run_inputs_digest(&inputs)
    );
}

/// A stage-1 input (one profile file, nothing new) gives the stage-1 text: the values of
/// `hbs_files.md` 12 for `run_input_digest`, and `run_input_digest` is that special case.
#[test]
fn a_stage_one_input_gives_the_stage_one_digest() {
    let [a, b, c, d, e, ..] = sample();
    let with_model = RunInputs {
        tests: &[a.clone(), b.clone()],
        dut: std::slice::from_ref(&c),
        sim: Some(&d),
        imports: &[],
        procedure: None,
        listed: &[],
        registry: &e,
    };
    let value = expected("sha256:6767e96b6acbe52bd6771e1a9525536c8cd93d99c6d4ba4eb46e615d05cba870");
    assert_eq!(run_inputs_digest(&with_model), value);
    assert_eq!(
        run_input_digest(&[a.clone(), b.clone()], &c, Some(&d), &e),
        value
    );
    let without_model = RunInputs {
        sim: None,
        ..with_model
    };
    assert_eq!(
        run_inputs_digest(&without_model),
        expected("sha256:8b4d655674f53b247052da3b6c226ecb1d27df3243b76937c4cdc2c306630a4e")
    );
    assert_eq!(
        run_input_digest(&[a, b], &c, None, &e),
        run_inputs_digest(&without_model)
    );
}

/// One block of `registry.txt`: the digest, the label and the text that was hashed.
struct Block {
    digest: Digest,
    label: String,
    text: String,
}

/// Reads `registry.txt` (`hbs_files.md` 29.4): after the first line, a line `sha256:<hex>  <label>`
/// starts a block; each following line that starts with two spaces is one line of the hashed
/// text, without the two spaces and with a line feed.
fn blocks() -> Vec<Block> {
    let mut lines = TEXT_DIGESTS_REGISTRY.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let mut blocks: Vec<Block> = Vec::new();
    for line in lines {
        if let Some(hashed) = line.strip_prefix("  ") {
            let Some(block) = blocks.last_mut() else {
                panic!("a hashed line before any digest: `{line}`");
            };
            block.text.push_str(hashed);
            block.text.push('\n');
            continue;
        }
        let Some((value, label)) = line.split_once("  ") else {
            panic!("no two spaces in `{line}`");
        };
        blocks.push(Block {
            digest: expected(value),
            label: label.to_owned(),
            text: String::new(),
        });
    }
    blocks
}

#[test]
fn registry_txt_is_lf_text_whose_every_value_is_the_digest_of_its_text() {
    assert!(!TEXT_DIGESTS_REGISTRY.contains('\r'));
    assert!(TEXT_DIGESTS_REGISTRY.ends_with('\n'));
    let blocks = blocks();
    let labels: Vec<&str> = blocks.iter().map(|block| block.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "pack std 0.2.0",
            "pack acme.relay8 0.1.0",
            "registry std",
            "registry example",
            "run sample",
        ]
    );
    for block in &blocks {
        assert!(!block.text.is_empty(), "{}", block.label);
        assert_eq!(
            digest(block.text.as_bytes()),
            block.digest,
            "{}",
            block.label
        );
    }
}

fn block(label: &str) -> Block {
    blocks()
        .into_iter()
        .find(|block| block.label == label)
        .unwrap_or_else(|| panic!("no block `{label}`"))
}

/// The std pack: the seven listed files with the digests of `std.txt` and of the fixtures.
#[test]
fn the_std_pack_digest_is_pack_digest_over_the_seven_listed_files() {
    let files = [
        ("pack.toml", digest_std_manifest()),
        ("types/supply.type.toml", digest_std_supply()),
        ("types/relay.type.toml", digest_std_relay()),
        ("types/debugger.type.toml", digest_std_debugger()),
        ("types/console.type.toml", digest_std_console()),
        ("types/can.type.toml", digest_std_can()),
        ("types/raw.type.toml", digest_std_raw()),
    ]
    .map(|(path, digest)| (path.to_owned(), digest));
    for (path, file) in &files {
        let line = format!("{}  fixtures/s2/packs/std/{path}", file.as_str());
        assert!(
            TEXT_DIGESTS_STD.lines().any(|listed| listed == line),
            "{line}"
        );
    }
    let value = pack_digest(&files);
    assert_eq!(value, block("pack std 0.2.0").digest);
    assert_eq!(value, digest_std_pack());
    assert_eq!(std_pack_entry().digest, value);
}

#[test]
fn the_example_pack_digest_is_pack_digest_over_its_two_files() {
    let value = pack_digest(&[
        ("pack.toml".to_owned(), digest_manifest_relay8()),
        ("relay8.driver.toml".to_owned(), digest_descriptor_relay8()),
    ]);
    assert_eq!(value, block("pack acme.relay8 0.1.0").digest);
}

/// The registry of the std pack alone, and the registry of the example project (both packs
/// selected, the five `[type]` pins of its `hbstudio.toml`).
#[test]
fn the_registry_content_digests_are_registry_content_digest_of_their_packs_and_pins() {
    let std_pack = pack("std", "0.2.0", digest_std_pack());
    let only_std = registry_content_digest(std::slice::from_ref(&std_pack), &[]);
    assert_eq!(only_std, block("registry std").digest);
    assert_eq!(only_std, digest_std_registry());
    assert_eq!(std_snapshot().content, only_std);
    let relay8 = pack(
        "acme.relay8",
        "0.1.0",
        block("pack acme.relay8 0.1.0").digest,
    );
    let pins = ["supply", "relay", "debugger", "console", "can"].map(|name| (type_name(name), 1));
    let example = registry_content_digest(&[std_pack, relay8], &pins);
    assert_eq!(example, block("registry example").digest);
    assert_eq!(example, digest_example_registry());
}

#[test]
fn the_run_sample_is_run_inputs_digest_of_its_inputs() {
    let [a, b, c, d, e, f, one, two, three, four] = sample();
    let value = run_inputs_digest(&RunInputs {
        tests: &[a, b],
        dut: &[c, d],
        sim: Some(&e),
        imports: &[f],
        procedure: Some(&one),
        listed: &[two, three],
        registry: &four,
    });
    assert_eq!(value, block("run sample").digest);
}
