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
        excerpt: None,
    };
    assert_ne!(syntax, TomlError::InvalidUtf8 { valid_up_to: 0 });
    assert_ne!(
        syntax,
        TomlError::Syntax {
            range: None,
            detail: "detail".to_owned(),
            excerpt: None,
        }
    );
}

/// The types of contract 23 are plain data too; the enums of file kinds and image formats
/// are copied.
#[test]
fn the_types_of_contract_23_are_plain_data() {
    fn copied<T: Copy>() {}
    plain::<hbs_files::Excerpt>();
    plain::<hbs_files::ProfileChain>();
    plain::<hbs_files::ChainError>();
    plain::<hbs_files::PackPlaces>();
    plain::<hbs_files::FoundPack>();
    plain::<hbs_files::DiscoveryProblem>();
    plain::<hbs_files::Discovery>();
    plain::<hbs_files::TomlScalar>();
    plain::<hbs_files::PatchError>();
    plain::<hbs_files::ImageFormat>();
    plain::<hbs_files::ImageSegments>();
    plain::<hbs_files::ImageError>();
    plain::<hbs_files::ImportRead>();
    plain::<hbs_files::FileKind>();
    copied::<hbs_files::FileKind>();
    copied::<hbs_files::ImageFormat>();
}

/// The fields of the records of contract 23 are public: callers build and take apart every
/// value.
#[test]
fn the_fields_of_contract_23_are_public() {
    let hbs_files::Excerpt {
        line,
        column,
        text,
        cut_head,
        cut_tail,
    } = hbs_files::Excerpt {
        line: 1,
        column: 2,
        text: "x".to_owned(),
        cut_head: false,
        cut_tail: true,
    };
    assert_eq!(
        (line, column, text.as_str(), cut_head, cut_tail),
        (1, 2, "x", false, true)
    );
    let hbs_files::PackPlaces { product, project } = hbs_files::PackPlaces {
        product: None,
        project: Some(PathBuf::from("p")),
    };
    assert_eq!(product, None);
    assert_eq!(project, Some(PathBuf::from("p")));
    let file = InputFile {
        path: PathBuf::from("pack.toml"),
        bytes: Vec::new(),
        digest: fake('a'),
    };
    let hbs_files::FoundPack { folder, manifest } = hbs_files::FoundPack {
        folder: PathBuf::from("std"),
        manifest: file.clone(),
    };
    assert_eq!((folder, manifest), (PathBuf::from("std"), file.clone()));
    let hbs_files::ProfileChain { files } = hbs_files::ProfileChain {
        files: vec![file.clone()],
    };
    assert_eq!(files, [file]);
    let hbs_files::ImageSegments { format, segments } = hbs_files::ImageSegments {
        format: hbs_files::ImageFormat::Binary,
        segments: Vec::new(),
    };
    assert_eq!(format, hbs_files::ImageFormat::Binary);
    assert!(segments.is_empty());
    // The limits are code constants.
    assert_eq!(hbs_files::PROFILE_CHAIN_MAX, 8);
    assert_eq!(hbs_files::PLACE_PACKS_MAX, 256);
    assert_eq!(hbs_files::MANIFEST_BYTES_MAX, 1 << 20);
    assert_eq!(hbs_files::IMAGE_BYTES_MAX, 64 << 20);
    assert_eq!(hbs_files::PROJECT_FILE, "hbstudio.toml");
}
