//! The traits the contract lists for each public type. A derive that goes missing stops this
//! module from compiling.

use std::fmt::Debug;
use std::path::PathBuf;

use hbs_files::{InputError, InputFile, TomlError};
use hbs_schema::fixtures::digest as fake;
use hbs_text::ByteRange;

fn plain<T: Clone + Debug + PartialEq + Eq>() {}

#[test]
fn every_type_is_plain_data() {
    plain::<TomlError>();
    plain::<InputFile>();
    plain::<InputError>();
}

/// The fields and variants are public: callers build and take apart every value.
#[test]
fn every_field_is_public() {
    let file = InputFile {
        path: PathBuf::from("board_a.dut.toml"),
        bytes: b"schema = 1\n".to_vec(),
        digest: fake('a'),
    };
    let InputFile {
        path,
        bytes,
        digest,
    } = file.clone();
    assert_eq!(path, PathBuf::from("board_a.dut.toml"));
    assert_eq!(bytes, b"schema = 1\n");
    assert_eq!(digest, fake('a'));

    let errors = [
        InputError::Read {
            path: path.clone(),
            detail: "detail".to_owned(),
        },
        InputError::DigestMismatch {
            path,
            expected: fake('a'),
            actual: fake('b'),
        },
        InputError::PathForm {
            text: "C:\\x".to_owned(),
        },
    ];
    for (index, error) in errors.iter().enumerate() {
        for other in &errors[index + 1..] {
            assert_ne!(error, other);
        }
    }

    let syntax = TomlError::Syntax {
        range: Some(ByteRange { start: 12, end: 13 }),
        detail: "detail".to_owned(),
    };
    assert_ne!(syntax, TomlError::InvalidUtf8 { valid_up_to: 0 });
    assert_ne!(
        syntax,
        TomlError::Syntax {
            range: None,
            detail: "detail".to_owned(),
        }
    );
}
