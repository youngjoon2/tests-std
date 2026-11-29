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
        // Package FU-LIM.
        InputError::Limit {
            path: path.clone(),
            exceeded: hbs_files::InputLimitExceeded::Bytes { size: 2, limit: 1 },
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
    plain::<hbs_files::FindProjectError>();
    copied::<hbs_files::FileKind>();
    copied::<hbs_files::ImageFormat>();
}

/// The errors about the content of a text file name the file and the place and carry the
/// excerpt there (`hbs_files.md` 16.1); every discovery problem names its place. The members
/// are written out in full, so a member that goes missing stops this module from compiling.
#[test]
fn the_content_errors_carry_their_place_and_excerpt() {
    use hbs_catalog::PackPlace;
    use hbs_files::{ChainError, DiscoveryProblem, Excerpt, ImageError, ImageFormat, ImportRead};

    let at = ByteRange { start: 10, end: 15 };
    let shown = Some(Box::new(Excerpt {
        line: 2,
        column: 11,
        text: "extends = \"ecu_a\"".to_owned(),
        cut_head: false,
        cut_tail: false,
    }));
    let chain = [
        ChainError::Toml {
            path: PathBuf::from("a.dut.toml"),
            error: TomlError::Syntax {
                range: Some(at),
                detail: "detail".to_owned(),
                excerpt: shown.clone(),
            },
        },
        ChainError::NotText {
            path: PathBuf::from("a.dut.toml"),
            valid_up_to: 3,
            excerpt: shown.clone(),
        },
        ChainError::Cycle {
            names: vec!["ecu_a".to_owned(), "ecu_a".to_owned()],
            path: PathBuf::from("ecu_a.dut.toml"),
            range: at,
            excerpt: shown.clone(),
        },
        ChainError::TooDeep {
            limit: hbs_files::PROFILE_CHAIN_MAX,
            path: PathBuf::from("p8.dut.toml"),
            range: at,
            excerpt: shown.clone(),
        },
        ChainError::ExtendsForm {
            path: PathBuf::from("a.dut.toml"),
            range: at,
            excerpt: shown.clone(),
        },
        ChainError::LengthMismatch {
            expected: 1,
            read: 2,
        },
    ];
    for (index, error) in chain.iter().enumerate() {
        for other in &chain[index + 1..] {
            assert_ne!(error, other);
        }
    }
    let ChainError::Cycle {
        names,
        path,
        range,
        excerpt,
    } = chain[2].clone()
    else {
        panic!("not a cycle: {:?}", chain[2]);
    };
    assert_eq!(
        (names.len(), path, range, excerpt),
        (2, PathBuf::from("ecu_a.dut.toml"), at, shown.clone())
    );
    let ChainError::TooDeep {
        limit,
        path,
        range,
        excerpt,
    } = chain[3].clone()
    else {
        panic!("not too deep: {:?}", chain[3]);
    };
    assert_eq!(
        (limit, path, range, excerpt),
        (8, PathBuf::from("p8.dut.toml"), at, shown.clone())
    );

    let not_text = ImportRead::NotText {
        path: PathBuf::from("power.hbt"),
        valid_up_to: 7,
        excerpt: shown.clone(),
    };
    let ImportRead::NotText {
        path,
        valid_up_to,
        excerpt,
    } = not_text
    else {
        panic!("not NotText");
    };
    assert_eq!(
        (path, valid_up_to, excerpt),
        (PathBuf::from("power.hbt"), 7, shown.clone())
    );

    let malformed = ImageError::Malformed {
        format: ImageFormat::IntelHex,
        at: 12,
        detail: "checksum".to_owned(),
        excerpt: shown.clone(),
    };
    let ImageError::Malformed {
        format,
        at: byte,
        detail,
        excerpt,
    } = malformed
    else {
        panic!("not Malformed");
    };
    assert_eq!(
        (format, byte, detail.as_str(), excerpt),
        (ImageFormat::IntelHex, 12, "checksum", shown)
    );

    let problems = [
        DiscoveryProblem::Unreadable {
            place: PackPlace::Product,
            path: PathBuf::from("packs"),
            detail: "detail".to_owned(),
        },
        DiscoveryProblem::ManifestMissing {
            place: PackPlace::Product,
            folder: PathBuf::from("std"),
        },
        DiscoveryProblem::TooMany {
            place: PackPlace::Project,
            limit: hbs_files::PLACE_PACKS_MAX,
        },
        DiscoveryProblem::TooLarge {
            place: PackPlace::Project,
            path: PathBuf::from("demo").join("pack.toml"),
            limit: hbs_files::MANIFEST_BYTES_MAX,
        },
        DiscoveryProblem::Linked {
            place: PackPlace::User,
            path: PathBuf::from("demo"),
        },
        DiscoveryProblem::NotPinned {
            place: PackPlace::User,
            path: PathBuf::from("demo").join("0.1.0"),
        },
        DiscoveryProblem::NotPinnedTooMany {
            place: PackPlace::User,
            limit: hbs_files::PLACE_PACKS_MAX,
        },
    ];
    for (index, problem) in problems.iter().enumerate() {
        for other in &problems[index + 1..] {
            assert_ne!(problem, other);
        }
    }
    // Every problem names its place: no path is read to tell it.
    let places: Vec<PackPlace> = problems
        .iter()
        .map(|problem| match problem {
            DiscoveryProblem::Unreadable { place, .. }
            | DiscoveryProblem::ManifestMissing { place, .. }
            | DiscoveryProblem::TooMany { place, .. }
            | DiscoveryProblem::TooLarge { place, .. }
            | DiscoveryProblem::Linked { place, .. }
            | DiscoveryProblem::NotPinned { place, .. }
            | DiscoveryProblem::NotPinnedTooMany { place, .. } => *place,
        })
        .collect();
    assert_eq!(
        places,
        [
            PackPlace::Product,
            PackPlace::Product,
            PackPlace::Project,
            PackPlace::Project,
            PackPlace::User,
            PackPlace::User,
            PackPlace::User
        ]
    );

    let refusals = [
        hbs_files::FindProjectError::NotAbsolute,
        hbs_files::FindProjectError::ParentSegment,
        hbs_files::FindProjectError::Read {
            path: PathBuf::from("hbstudio.toml"),
            detail: "detail".to_owned(),
        },
    ];
    for (index, refusal) in refusals.iter().enumerate() {
        for other in &refusals[index + 1..] {
            assert_ne!(refusal, other);
        }
    }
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
    let hbs_files::PackPlaces {
        product,
        user,
        project,
    } = hbs_files::PackPlaces {
        product: None,
        user: Some(PathBuf::from("u")),
        project: Some(PathBuf::from("p")),
    };
    assert_eq!(product, None);
    assert_eq!(user, Some(PathBuf::from("u")));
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
