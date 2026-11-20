//! Reading the segments an image file loads: ELF, Intel HEX, or a raw binary at a given base
//! (design 7: "읽지 못하는 형식은 거부한다").

use hbs_schema::AddressRange;

use crate::excerpt::Excerpt;

/// The most bytes an image file may have.
pub const IMAGE_BYTES_MAX: u64 = 64 << 20;

/// The format of an image, recognised by its content only, never by its file name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    Elf,
    IntelHex,
    Binary,
}

/// The segments of one image, sorted by address, none overlapping, both ends included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageSegments {
    pub format: ImageFormat,
    pub segments: Vec<AddressRange>,
}

/// Why an image gave no segments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageError {
    /// The file has no bytes: it loads nothing that a range could name.
    Empty,
    /// The bytes are of `format` and break it at byte `at`: a short header, a bad checksum,
    /// a missing end record, overlapping segments. `excerpt` is the excerpt at byte `at` of an
    /// Intel HEX file, a text; an ELF file is not a text and has none.
    Malformed {
        format: ImageFormat,
        at: u64,
        detail: String,
        excerpt: Option<Box<Excerpt>>,
    },
    /// A raw binary and no base address was given.
    BaseMissing,
    /// The file has more than `limit` bytes.
    TooLarge { limit: u64 },
    /// Not in this stage's skeleton. The wave package of `hbs_files` removes it.
    NotInThisStage,
}

/// The segments of the image `bytes`. `base` is the load address of a raw binary; it is not
/// used for ELF or Intel HEX (`hbs_files.md`, image segments).
///
/// Stage stub: `Err(ImageError::NotInThisStage)`.
pub fn image_segments(bytes: &[u8], base: Option<u64>) -> Result<ImageSegments, ImageError> {
    let _ = (bytes, base);
    Err(ImageError::NotInThisStage)
}
