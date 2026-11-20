//! `pack_digest` (`hbs_files.md`, digests): SHA-256 of the sorted lines `file <path> <file
//! digest>`. Every expected value was computed with `sha256sum` and `Get-FileHash -Algorithm
//! SHA256` over the text in the comment above it (`<64 x>` is the letter `x` 64 times, every
//! line ends in LF).

use hbs_bench::fixtures::{digest_descriptor_relay8, digest_manifest_relay8};
use hbs_files::pack_digest;
use hbs_schema::Digest;
use hbs_schema::fixtures::digest as fake;

fn expected(text: &str) -> Digest {
    Digest::new(text).unwrap_or_else(|| panic!("`{text}` is not a digest"))
}

/// No file: the digest of no bytes.
#[test]
fn no_file_is_the_digest_of_no_bytes() {
    assert_eq!(
        pack_digest(&[]),
        expected("sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    );
}

/// `file pack.toml sha256:<64 a>`.
#[test]
fn one_file_is_one_line() {
    assert_eq!(
        pack_digest(&[("pack.toml".to_owned(), fake('a'))]),
        expected("sha256:d9e01cdb47368f1e61f1ad43694468a3786233d6ca4a14fe926ad065f3d4fc0b")
    );
}

/// `file pack.toml sha256:<64 a>`, `file types/x.type.toml sha256:<64 b>`: the lines are
/// sorted, so the order given does not matter.
#[test]
fn the_lines_are_sorted_by_their_bytes() {
    let digest =
        expected("sha256:026b3c541a6d734dee744f656ca6ae4f42c8894e1e5a6829a2dbf92dab18173b");
    let pack = ("pack.toml".to_owned(), fake('a'));
    let types = ("types/x.type.toml".to_owned(), fake('b'));
    assert_eq!(pack_digest(&[pack.clone(), types.clone()]), digest);
    assert_eq!(pack_digest(&[types, pack]), digest);
}

/// `file a b.txt sha256:<64 a>`, `file 한글/파일.txt sha256:<64 b>`: the path is written as
/// listed, spaces and Hangul included; the bytes of Hangul sort after ASCII.
#[test]
fn the_path_is_written_as_listed() {
    assert_eq!(
        pack_digest(&[
            ("한글/파일.txt".to_owned(), fake('b')),
            ("a b.txt".to_owned(), fake('a')),
        ]),
        expected("sha256:6adcc22ff8539d8cdc08f1e9115f7b4a8cf259cf278fc3dde27eade3bb73b96d")
    );
}

/// The pack `acme.relay8` of the example project: `file pack.toml <its digest>`, `file
/// relay8.driver.toml <its digest>` with the digests of `example.txt`.
#[test]
fn the_example_project_pack_has_its_hand_hashed_digest() {
    assert_eq!(
        pack_digest(&[
            ("relay8.driver.toml".to_owned(), digest_descriptor_relay8()),
            ("pack.toml".to_owned(), digest_manifest_relay8()),
        ]),
        expected("sha256:fb83c270307ec430c5da10dc8524d5acae4818cc004d8c4bf8d6e6c522563e05")
    );
}

/// An entry given twice is two lines.
#[test]
fn an_entry_given_twice_is_two_lines() {
    let once = pack_digest(&[("pack.toml".to_owned(), fake('a'))]);
    let twice = pack_digest(&[
        ("pack.toml".to_owned(), fake('a')),
        ("pack.toml".to_owned(), fake('a')),
    ]);
    assert_ne!(once, twice);
}
