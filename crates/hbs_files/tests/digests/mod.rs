//! `digest`, `registry_digest` and `run_input_digest` (plan 3.11). Every expected value was
//! computed with two independent tools (`sha256sum` and `Get-FileHash -Algorithm SHA256`) over
//! the text written in the comment above it; the description document lists the commands.

use hbs_files::{digest, registry_digest, run_input_digest};
use hbs_schema::Digest;
use hbs_schema::fixtures::{digest as fake, type_id};

fn expected(text: &str) -> Digest {
    Digest::new(text).unwrap_or_else(|| panic!("`{text}` is not a digest"))
}

/// The two SHA-256 examples everyone knows: no bytes, and `abc`.
#[test]
fn digest_is_sha256_of_exactly_the_bytes_in_lowercase_hex() {
    assert_eq!(
        digest(b""),
        expected("sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    );
    assert_eq!(
        digest(b"abc"),
        expected("sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
}

/// One byte more, one line ending other: another digest. Nothing is normalized.
#[test]
fn digest_sees_every_byte() {
    assert_ne!(digest(b"abc"), digest(b"abc\n"));
    assert_ne!(digest(b"a\n"), digest(b"a\r\n"));
    assert_ne!(digest(b"a"), digest("\u{feff}a".as_bytes()));
}

/// `type supply@1 sha256:<64 a>` and a line feed.
#[test]
fn registry_digest_of_one_type_is_the_digest_of_its_line() {
    assert_eq!(
        registry_digest(&[(type_id("supply", 1), fake('a'))]),
        expected("sha256:a850efb0982d1ef8831c5c25294dab4658846016f379bf543dd817758e1c7490")
    );
}

/// The lines, sorted by their bytes:
/// `type acme.load@1 sha256:<64 b>`, `type supply@10 sha256:<64 c>`,
/// `type supply@9 sha256:<64 d>`, each with a line feed. `supply@10` sorts before `supply@9`
/// by bytes, where the order of type ids would put it after.
#[test]
fn registry_digest_sorts_the_lines_by_their_bytes_whatever_the_order_given() {
    let three = expected("sha256:7d95332fc692f91816d2a8e493cea447b7b92dffef6d3f975742aaa5073c8c24");
    let load = (type_id("acme.load", 1), fake('b'));
    let ten = (type_id("supply", 10), fake('c'));
    let nine = (type_id("supply", 9), fake('d'));
    let orders = [
        [load.clone(), ten.clone(), nine.clone()],
        [nine.clone(), ten.clone(), load.clone()],
        [ten.clone(), load.clone(), nine.clone()],
    ];
    for types in orders {
        assert_eq!(registry_digest(&types), three);
    }
}

/// No type: the digest of no bytes.
#[test]
fn registry_digest_of_no_type_is_the_digest_of_no_bytes() {
    assert_eq!(registry_digest(&[]), digest(b""));
}

/// The file digest is part of the line: the same type with other bytes is another registry.
#[test]
fn registry_digest_changes_with_a_file_digest() {
    assert_ne!(
        registry_digest(&[(type_id("supply", 1), fake('a'))]),
        registry_digest(&[(type_id("supply", 1), fake('b'))])
    );
}

/// `test sha256:<64 a>`, `test sha256:<64 b>`, `dut sha256:<64 c>`, `sim sha256:<64 d>`,
/// `registry sha256:<64 e>`, each with a line feed.
#[test]
fn run_input_digest_is_the_digest_of_the_lines_in_this_order() {
    assert_eq!(
        run_input_digest(
            &[fake('a'), fake('b')],
            &fake('c'),
            Some(&fake('d')),
            &fake('e')
        ),
        expected("sha256:6767e96b6acbe52bd6771e1a9525536c8cd93d99c6d4ba4eb46e615d05cba870")
    );
}

/// Without a model there is no `sim` line (not an empty one).
#[test]
fn run_input_digest_without_a_model_has_no_sim_line() {
    assert_eq!(
        run_input_digest(&[fake('a'), fake('b')], &fake('c'), None, &fake('e')),
        expected("sha256:8b4d655674f53b247052da3b6c226ecb1d27df3243b76937c4cdc2c306630a4e")
    );
}

/// The test files are hashed in the order given (the command-line order), not sorted.
#[test]
fn run_input_digest_keeps_the_order_of_the_test_files() {
    assert_eq!(
        run_input_digest(
            &[fake('b'), fake('a')],
            &fake('c'),
            Some(&fake('d')),
            &fake('e')
        ),
        expected("sha256:040f41694db8a50b6ed394d9dd0cb09d6743daad605d6f1bad269d010c277f6b")
    );
}

/// `dut sha256:<64 c>`, `registry sha256:<64 e>`.
#[test]
fn run_input_digest_of_no_test_file_starts_at_the_dut_line() {
    assert_eq!(
        run_input_digest(&[], &fake('c'), None, &fake('e')),
        expected("sha256:3acd743f5732c349937459da53140bae7e2bd6e86268bdf327bf3397759dfa2a")
    );
}

/// Every input is part of the digest.
#[test]
fn run_input_digest_changes_with_each_input() {
    let base = run_input_digest(&[fake('a')], &fake('c'), Some(&fake('d')), &fake('e'));
    let changed = [
        run_input_digest(&[fake('f')], &fake('c'), Some(&fake('d')), &fake('e')),
        run_input_digest(&[fake('a')], &fake('f'), Some(&fake('d')), &fake('e')),
        run_input_digest(&[fake('a')], &fake('c'), Some(&fake('f')), &fake('e')),
        run_input_digest(&[fake('a')], &fake('c'), Some(&fake('d')), &fake('f')),
        run_input_digest(&[fake('a')], &fake('c'), None, &fake('e')),
        run_input_digest(
            &[fake('a'), fake('a')],
            &fake('c'),
            Some(&fake('d')),
            &fake('e'),
        ),
    ];
    for other in changed {
        assert_ne!(other, base);
    }
}
