//! TOML codec with byte ranges, input files and the input digests (contract 16), and the
//! file work of the full TOML schemas (contract 23): excerpts, profile chains, the project
//! root, pack discovery, pack digests, range patches, image segments, imports and file kinds;
//! and the loader of the registry parts with the registry content digest and the stage-2 lines
//! of the run input digest (contract 26); the places of the app (contract 23, changed by S2-C4
//! and S3-CS); and the check of the product packs (contract change S3-CS).
//!
//! The description document is `docs/interfaces/hbs_files.md`. The crate reads a TOML
//! document into a ranged tree, reads the input files of a run as exact bytes with their
//! digest, applies the path rules (a path relative to the file it is written in, the name a
//! DUT profile file gives, the project folder of a file) and computes the digests. It saves a
//! file through the shared compare, temporary-file and replace operation (S3-CX b), and reads
//! no environment variable or setting; the app's folders come from the Windows
//! known-folder call. It reads the chain of a DUT profile file, finds the packs of the product,
//! the user and the project place, reads the files their manifests list into the parts of a registry,
//! reads the segments of an image and the file one import names, and makes range patches of a
//! TOML document; every refusal is a value that names its file, its place and the excerpt
//! there.
//!
//! This is the only crate that computes a digest (`docs/architecture/quality-rules.md` RS-8).
//! The pure crates receive `Digest` values and trees.

pub mod bench_layers;
mod chain;
mod codec;
pub mod debugger_layout;
mod decode_chain;
mod digests;
mod discover;
mod driver_descriptors;
mod excerpt;
pub mod executable_pack;
mod held_path;
pub use held_path::{HeldPath, HeldPathError};
mod image;
mod import;
mod input;
mod kind;
mod limits;
mod load;
mod patch;
mod places;
mod product;
mod project;
#[cfg(windows)]
mod rename;
#[cfg(windows)]
pub use rename::rename_handle_no_replace;
mod run_inputs;
mod save;
mod save_version;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use chain::{ChainError, PROFILE_CHAIN_MAX, ProfileChain, read_profile_chain};
pub use codec::{TomlError, parse_toml};
pub use decode_chain::{
    DecodedProfileChain, ProfileDecodeError, ProfileLayerFindings, decode_profile_chain,
};
pub use digests::{
    RunInputs, digest, pack_digest, registry_content_digest, registry_digest, run_inputs_digest,
    suite_run_inputs_digest,
};
pub use discover::{
    Discovery, DiscoveryProblem, FoundPack, MANIFEST_BYTES_MAX, PLACE_PACKS_MAX, PackPlaces,
    discover_packs,
};
pub use driver_descriptors::{LoadedDescriptor, LoadedRegistry, ProgramDriver};
pub use excerpt::{EXCERPT_WIDTH, Excerpt, excerpt, excerpt_at};
pub use image::{
    ElfObject, IMAGE_BYTES_MAX, ImageError, ImageFormat, ImageSegments, elf_object, image_segments,
};
pub use import::{ImportRead, import_source, read_import, read_import_in};
pub use input::{
    InputError, InputFile, profile_beside, profile_name_of, read_input, resolve_sibling,
};
pub use kind::{FileKind, kind_of};
pub use limits::{
    INPUT_LIMITS, InputClass, InputLimitExceeded, InputLimits, PACK_PAYLOAD_LIMITS,
    TEXT_INPUT_BYTES_MAX, TEXT_INPUT_LINE_MAX, check_input_limits, read_input_limited,
    read_limited_exact, read_limited_file,
};
pub use load::{
    load_pack_test, load_registry, load_registry_with_drivers, load_registry_with_drivers_in,
    read_pack_files, read_pack_files_in,
};
pub use patch::{
    PatchError, TomlScalar, basic_string, patch_append_row, patch_append_table, patch_insert_key,
    patch_remove_key, patch_remove_row, patch_set_row_value, patch_set_value,
};
pub use places::{
    APP_FOLDER, AppFolderError, AppFolders, AppPlaces, KnownFolder, PRODUCT_PACKS,
    PRODUCT_TEMPLATES, USER_PACKS, app_places, engine_path,
};
pub use product::{
    ExpectedPack, ExpectedProgramPack, PRODUCT_PACK_TABLE, PRODUCT_PROGRAM_PACKS, product_digest,
    product_state,
};
pub use project::{
    FindProjectError, PROJECT_FILE, find_project, project_pack_place, relative_in, run_folder_place,
};
pub use run_inputs::{RunInputDigests, RunInputFiles, RunTestFiles, collect_run_inputs};
#[cfg(windows)]
pub use save::delete_on_close;
pub use save::{
    MissingFile, SaveBaseline, SaveFailure, SaveIoFailure, SaveLeftover, SaveStep, SaveTarget,
    SelectedBaseline, prepare_save, save_file, save_selected,
};
pub use save_version::SaveVersion;
