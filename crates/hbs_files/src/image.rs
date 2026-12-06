//! Reading the segments an image file loads: ELF, Intel HEX, or a raw binary at a given base
//! (design 7: "읽지 못하는 형식은 거부한다", and stage 3's rule of the image format, OD-34 (a)).
//!
//! The content tells ELF and Intel HEX, never the file name: bytes that start with the ELF
//! magic are ELF, a text whose first byte that is not blank is `:` is Intel HEX. A raw binary is
//! read only where the profile's `[image]` entry declares it (`format = "binary"`) with a base:
//! other bytes of no declared format are refused (`FormatUnknown`), and a declared format the
//! content is not is refused too (`FormatMismatch`). Each reader refuses what it cannot read
//! with the byte where the fault is; none guesses.

use hbs_bench::ImageFormat as DeclaredFormat;
use hbs_schema::AddressRange;
use hbs_schema::language::{Language, Phrase};
use hbs_text::ByteRange;

use crate::excerpt::{Excerpt, excerpt};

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
    /// A raw binary was declared and no base address was given.
    BaseMissing,
    /// The file has more than `limit` bytes.
    TooLarge { limit: u64 },
    /// The profile declares no format and the bytes are neither ELF nor Intel HEX: a raw
    /// binary is read only where it is declared (design 7, the reason `format_unknown`). No
    /// segment is given.
    FormatUnknown,
    /// The profile declares the format `declared` and the content is another: `found` is what
    /// the content is, `None` when it is neither ELF nor Intel HEX. No segment is given.
    FormatMismatch {
        declared: ImageFormat,
        found: Option<ImageFormat>,
    },
}

mod symbols;
pub use symbols::{ElfObject, elf_object};

impl ImageError {
    /// The `detail` of a malformed image in `lang` (`ux.md` 13.1, package UXR-L1): each detail
    /// the readers of this crate write is one of a fixed set of pairs, and `detail` holds its
    /// English words, as before. `None` for the other refusals, whose words the showing crate
    /// writes from the value. A detail that is none of these pairs (a value a test made) is said
    /// as it was made.
    pub fn detail_in(&self, lang: Language) -> Option<&str> {
        let Self::Malformed { detail, .. } = self else {
            return None;
        };
        Some(
            words::ALL
                .iter()
                .chain(symbols::WORDS)
                .find(|pair| pair.english == detail.as_str())
                .map_or(detail.as_str(), |pair| lang.text(*pair)),
        )
    }
}

/// The details of a malformed image (`ImageError::Malformed`), in both languages.
mod words {
    use hbs_schema::language::Phrase;

    pub(super) const BASE_PAST_END: Phrase = Phrase::new(
        "the image at this base ends past the last address",
        "이 base에서 이미지가 마지막 주소를 넘어 끝난다",
    );
    pub(super) const ELF_SHORT: Phrase = Phrase::new("the ELF header is short", "ELF 헤더가 짧다");
    pub(super) const ELF_CLASS: Phrase = Phrase::new(
        "the class is neither 32 nor 64 bits",
        "클래스가 32비트도 64비트도 아니다",
    );
    pub(super) const ELF_ORDER: Phrase = Phrase::new(
        "the byte order is neither little nor big endian",
        "바이트 순서가 리틀 엔디언도 빅 엔디언도 아니다",
    );
    pub(super) const PN_XNUM: Phrase = Phrase::new(
        "the program header count is kept in a section header (PN_XNUM), which is not read",
        "프로그램 헤더의 개수가 섹션 헤더에 있다(PN_XNUM). 그 개수는 읽지 않는다",
    );
    pub(super) const ENTRY_SHORT: Phrase = Phrase::new(
        "a program header entry is shorter than a program header",
        "프로그램 헤더 항목이 프로그램 헤더보다 짧다",
    );
    pub(super) const TABLE_OUTSIDE: Phrase = Phrase::new(
        "the program header table lies outside the file",
        "프로그램 헤더 표가 파일 밖에 있다",
    );
    pub(super) const DATA_OUTSIDE: Phrase = Phrase::new(
        "the data of a load segment lies outside the file",
        "적재 세그먼트의 데이터가 파일 밖에 있다",
    );
    pub(super) const SEGMENT_PAST_END: Phrase = Phrase::new(
        "a load segment ends past the last address",
        "적재 세그먼트가 마지막 주소를 넘어 끝난다",
    );
    pub(super) const SEGMENTS_OVERLAP: Phrase = Phrase::new(
        "two load segments overlap; this program header declares the later one",
        "적재 세그먼트 둘이 겹친다. 이 프로그램 헤더가 뒤의 것을 선언한다",
    );
    pub(super) const NOT_HEX_DIGIT: Phrase =
        Phrase::new("not a hexadecimal digit", "16진 숫자가 아니다");
    pub(super) const RECORD_ENDS_EARLY: Phrase = Phrase::new(
        "the record ends before the length its byte count gives",
        "레코드가 바이트 수가 정한 길이보다 먼저 끝난다",
    );
    pub(super) const RECORD_GOES_ON: Phrase = Phrase::new(
        "the record goes on past the length its byte count gives",
        "레코드가 바이트 수가 정한 길이를 넘어 이어진다",
    );
    pub(super) const CHECKSUM: Phrase =
        Phrase::new("the checksum does not match", "체크섬이 맞지 않는다");
    pub(super) const NO_END_RECORD: Phrase = Phrase::new(
        "the end-of-file record (type 01) is missing",
        "파일 끝 레코드(타입 01)가 없다",
    );
    pub(super) const NO_COLON: Phrase = Phrase::new(
        "a record does not start with ':'",
        "레코드의 첫 글자가 ':' 문자가 아니다",
    );
    pub(super) const AFTER_END: Phrase = Phrase::new(
        "something follows the end-of-file record",
        "파일 끝 레코드 뒤에 다른 것이 있다",
    );
    pub(super) const COUNT_NONE: Phrase = Phrase::new(
        "a record of this type has no data bytes",
        "이 타입의 레코드에는 데이터 바이트가 없다",
    );
    pub(super) const COUNT_TWO: Phrase = Phrase::new(
        "a record of this type has two data bytes",
        "이 타입의 레코드에는 데이터 바이트가 2개다",
    );
    pub(super) const COUNT_FOUR: Phrase = Phrase::new(
        "a record of this type has four data bytes",
        "이 타입의 레코드에는 데이터 바이트가 4개다",
    );
    pub(super) const RECORD_TYPE: Phrase = Phrase::new(
        "a record type other than 00 to 05 is not read",
        "00부터 05까지가 아닌 레코드 타입은 읽지 않는다",
    );
    pub(super) const HEX_OVERLAP: Phrase = Phrase::new(
        "this data record writes addresses another record writes",
        "이 데이터 레코드가 다른 레코드가 쓰는 주소를 쓴다",
    );

    /// Every detail above, for [`super::ImageError::detail_in`].
    pub(super) const ALL: &[Phrase] = &[
        BASE_PAST_END,
        ELF_SHORT,
        ELF_CLASS,
        ELF_ORDER,
        PN_XNUM,
        ENTRY_SHORT,
        TABLE_OUTSIDE,
        DATA_OUTSIDE,
        SEGMENT_PAST_END,
        SEGMENTS_OVERLAP,
        NOT_HEX_DIGIT,
        RECORD_ENDS_EARLY,
        RECORD_GOES_ON,
        CHECKSUM,
        NO_END_RECORD,
        NO_COLON,
        AFTER_END,
        COUNT_NONE,
        COUNT_TWO,
        COUNT_FOUR,
        RECORD_TYPE,
        HEX_OVERLAP,
    ];
}

/// The first four bytes of an ELF file.
const ELF_MAGIC: &[u8] = b"\x7FELF";

/// The program header type of a loadable segment.
const PT_LOAD: u64 = 1;

/// The program header count that says the count is kept in the first section header.
const PN_XNUM: u64 = 0xFFFF;

/// The segments of the image `bytes`, whose profile entry declares the format `declared`
/// (`hbs_bench::Image::format`; `None` when it declares none) and the base `base` (the load
/// address of a raw binary; not used for ELF or Intel HEX, `hbs_files.md` 22).
///
/// - Without a declared format, ELF and Intel HEX are told by the content; other bytes are
///   `FormatUnknown`, whatever the base.
/// - A declared `elf` or `ihex` is read when the content is that format, and is
///   `FormatMismatch` otherwise. A declared `binary` is read as a raw binary when the content
///   is neither ELF nor Intel HEX (`BaseMissing` without a base), and is `FormatMismatch` when
///   it is one of them.
///
/// - ELF (32 and 64 bits, either byte order): one segment per program header of type load
///   with a file size above zero, from its physical address to that address plus the file size
///   less one. A short header, a program header table or segment data outside the file, a
///   segment that ends past the last address and a program header count kept in a section
///   header are refused.
/// - Intel HEX: record types 00, 01, 02 and 04 are read, 03 and 05 are read and dropped, every
///   checksum is checked and contiguous data is joined into one segment. A missing end record,
///   another record type, a record of another length than its byte count gives and anything
///   but blanks between records or after the end record are refused.
/// - A raw binary: one segment from `base` over its length.
///
/// The segments are sorted by address; overlapping segments are refused.
pub fn image_segments(
    bytes: &[u8],
    declared: Option<DeclaredFormat>,
    base: Option<u64>,
) -> Result<ImageSegments, ImageError> {
    if bytes.is_empty() {
        return Err(ImageError::Empty);
    }
    let length = offset(bytes.len());
    if length > IMAGE_BYTES_MAX {
        return Err(ImageError::TooLarge {
            limit: IMAGE_BYTES_MAX,
        });
    }
    let found = if bytes.starts_with(ELF_MAGIC) {
        Some(ImageFormat::Elf)
    } else if bytes.iter().find(|byte| !byte.is_ascii_whitespace()) == Some(&b':') {
        Some(ImageFormat::IntelHex)
    } else {
        None
    };
    match (declared, found) {
        (None | Some(DeclaredFormat::Elf), Some(ImageFormat::Elf)) => elf(bytes),
        (None | Some(DeclaredFormat::IntelHex), Some(ImageFormat::IntelHex)) => intel_hex(bytes),
        (None, _) => Err(ImageError::FormatUnknown),
        (Some(DeclaredFormat::Binary), None) => binary(length, base),
        (Some(declared), found) => Err(ImageError::FormatMismatch {
            declared: match declared {
                DeclaredFormat::Elf => ImageFormat::Elf,
                DeclaredFormat::IntelHex => ImageFormat::IntelHex,
                DeclaredFormat::Binary => ImageFormat::Binary,
            },
            found,
        }),
    }
}

/// A declared raw binary of `length` bytes (one or more): one segment from `base` over its
/// length.
fn binary(length: u64, base: Option<u64>) -> Result<ImageSegments, ImageError> {
    let Some(base) = base else {
        return Err(ImageError::BaseMissing);
    };
    match base.checked_add(length - 1) {
        Some(last) => Ok(ImageSegments {
            format: ImageFormat::Binary,
            segments: vec![AddressRange { first: base, last }],
        }),
        None => Err(ImageError::Malformed {
            format: ImageFormat::Binary,
            // The first byte that would lie past the last address.
            at: (u64::MAX - base) + 1,
            detail: words::BASE_PAST_END.english.to_owned(),
            excerpt: None,
        }),
    }
}

/// A byte offset as the error carries it.
fn offset(at: usize) -> u64 {
    u64::try_from(at).unwrap_or(u64::MAX)
}

/// A refusal of an ELF file at byte `at`: an ELF file is not a text and has no excerpt.
fn elf_fault(at: usize, detail: Phrase) -> ImageError {
    ImageError::Malformed {
        format: ImageFormat::Elf,
        at: offset(at),
        detail: detail.english.to_owned(),
        excerpt: None,
    }
}

/// The fields of an ELF file in its byte order.
struct ElfBytes<'b> {
    bytes: &'b [u8],
    big: bool,
}

impl ElfBytes<'_> {
    /// The unsigned number of `width` bytes at `at`, or `None` when the file ends before it.
    fn number(&self, at: usize, width: usize) -> Option<u64> {
        let field = self.bytes.get(at..at.checked_add(width)?)?;
        let fold = |value: u64, byte: &u8| (value << 8) | u64::from(*byte);
        Some(if self.big {
            field.iter().fold(0, fold)
        } else {
            field.iter().rev().fold(0, fold)
        })
    }
}

/// Where the fields of the ELF header and of a program header are, and their widths, for one
/// class.
struct ElfLayout {
    header: usize,
    phoff: (usize, usize),
    phentsize: usize,
    phnum: usize,
    program_header: usize,
    p_offset: (usize, usize),
    p_paddr: (usize, usize),
    p_filesz: (usize, usize),
}

const ELF32: ElfLayout = ElfLayout {
    header: 52,
    phoff: (28, 4),
    phentsize: 42,
    phnum: 44,
    program_header: 32,
    p_offset: (4, 4),
    p_paddr: (12, 4),
    p_filesz: (16, 4),
};

const ELF64: ElfLayout = ElfLayout {
    header: 64,
    phoff: (32, 8),
    phentsize: 54,
    phnum: 56,
    program_header: 56,
    p_offset: (8, 8),
    p_paddr: (24, 8),
    p_filesz: (32, 8),
};

fn elf(bytes: &[u8]) -> Result<ImageSegments, ImageError> {
    let short = || elf_fault(bytes.len(), words::ELF_SHORT);
    let layout = match bytes.get(4) {
        Some(1) => &ELF32,
        Some(2) => &ELF64,
        Some(_) => return Err(elf_fault(4, words::ELF_CLASS)),
        None => return Err(short()),
    };
    let big = match bytes.get(5) {
        Some(1) => false,
        Some(2) => true,
        Some(_) => {
            return Err(elf_fault(5, words::ELF_ORDER));
        }
        None => return Err(short()),
    };
    if bytes.len() < layout.header {
        return Err(short());
    }
    let file = ElfBytes { bytes, big };
    let read = |(at, width): (usize, usize)| file.number(at, width).ok_or_else(short);
    let phoff = read(layout.phoff)?;
    let entry_size = read((layout.phentsize, 2))?;
    let count = read((layout.phnum, 2))?;
    if count == PN_XNUM {
        return Err(elf_fault(layout.phnum, words::PN_XNUM));
    }
    if count > 0 && entry_size < offset(layout.program_header) {
        return Err(elf_fault(layout.phentsize, words::ENTRY_SHORT));
    }
    let outside = || elf_fault(layout.phoff.0, words::TABLE_OUTSIDE);
    let table_end = entry_size
        .checked_mul(count)
        .and_then(|size| phoff.checked_add(size));
    if table_end.is_none_or(|end| end > offset(bytes.len())) {
        return Err(outside());
    }
    let mut segments = Vec::new();
    for index in 0..count {
        // Inside the file, as the whole table is.
        let at = usize::try_from(phoff + index * entry_size).map_err(|_| outside())?;
        let within = |(field_at, width): (usize, usize)| (at + field_at, width);
        if read((at, 4))? != PT_LOAD {
            continue;
        }
        let size = read(within(layout.p_filesz))?;
        if size == 0 {
            continue;
        }
        let data = read(within(layout.p_offset))?;
        if data
            .checked_add(size)
            .is_none_or(|end| end > offset(bytes.len()))
        {
            return Err(elf_fault(within(layout.p_offset).0, words::DATA_OUTSIDE));
        }
        let first = read(within(layout.p_paddr))?;
        let Some(last) = first.checked_add(size - 1) else {
            return Err(elf_fault(
                within(layout.p_filesz).0,
                words::SEGMENT_PAST_END,
            ));
        };
        segments.push((AddressRange { first, last }, at));
    }
    let segments = sorted(segments).map_err(|at| elf_fault(at, words::SEGMENTS_OVERLAP))?;
    Ok(ImageSegments {
        format: ImageFormat::Elf,
        segments,
    })
}

/// The segments sorted by address, or the place that declares the later (in the file) of two
/// overlapping segments.
fn sorted(mut segments: Vec<(AddressRange, usize)>) -> Result<Vec<AddressRange>, usize> {
    segments.sort_by_key(|(range, at)| (range.first, range.last, *at));
    for pair in segments.windows(2) {
        if let [(before, at_before), (after, at_after)] = pair
            && after.first <= before.last
        {
            return Err((*at_before).max(*at_after));
        }
    }
    Ok(segments.into_iter().map(|(range, _)| range).collect())
}

/// A refusal of an Intel HEX file at byte `at`, with the excerpt there: the file is a text.
fn hex_fault(bytes: &[u8], at: usize, detail: Phrase) -> ImageError {
    ImageError::Malformed {
        format: ImageFormat::IntelHex,
        at: offset(at),
        detail: detail.english.to_owned(),
        excerpt: excerpt(bytes, ByteRange { start: at, end: at }).map(Box::new),
    }
}

/// The byte written as two hexadecimal digits at `at`, or the place of the first digit that is
/// not one.
fn hex_byte(bytes: &[u8], at: usize) -> Result<u8, usize> {
    let digit = |place: usize| -> Result<u8, usize> {
        match bytes.get(place) {
            Some(byte @ b'0'..=b'9') => Ok(byte - b'0'),
            Some(byte @ b'A'..=b'F') => Ok(byte - b'A' + 10),
            Some(byte @ b'a'..=b'f') => Ok(byte - b'a' + 10),
            _ => Err(place),
        }
    };
    Ok((digit(at)? << 4) | digit(at + 1)?)
}

/// The bytes of the record whose `:` is at `start`: the byte count, the two address bytes, the
/// type, the data and the checksum, with the checksum checked.
fn record(bytes: &[u8], start: usize) -> Result<Vec<u8>, ImageError> {
    let fault = |at: usize| {
        let detail = match bytes.get(at) {
            Some(byte) if !byte.is_ascii_whitespace() => words::NOT_HEX_DIGIT,
            _ => words::RECORD_ENDS_EARLY,
        };
        hex_fault(bytes, at, detail)
    };
    let count = hex_byte(bytes, start + 1).map_err(fault)?;
    let length = 5 + usize::from(count);
    let mut values = Vec::with_capacity(length);
    for index in 0..length {
        values.push(hex_byte(bytes, start + 1 + 2 * index).map_err(fault)?);
    }
    let end = start + 1 + 2 * length;
    if bytes
        .get(end)
        .is_some_and(|byte| !byte.is_ascii_whitespace())
    {
        return Err(hex_fault(bytes, end, words::RECORD_GOES_ON));
    }
    if values
        .iter()
        .fold(0u8, |sum, value| sum.wrapping_add(*value))
        != 0
    {
        return Err(hex_fault(bytes, end - 2, words::CHECKSUM));
    }
    Ok(values)
}

fn intel_hex(bytes: &[u8]) -> Result<ImageSegments, ImageError> {
    let skip_blanks = |mut at: usize| {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        at
    };
    let mut at = 0;
    // The upper bits of the address: the segment of type 02 or the linear address of type 04.
    let mut base: u64 = 0;
    let mut data: Vec<(AddressRange, usize)> = Vec::new();
    loop {
        at = skip_blanks(at);
        let Some(&first_byte) = bytes.get(at) else {
            return Err(hex_fault(bytes, at, words::NO_END_RECORD));
        };
        if first_byte != b':' {
            return Err(hex_fault(bytes, at, words::NO_COLON));
        }
        let start = at;
        let values = record(bytes, start)?;
        at = start + 1 + 2 * values.len();
        let count = values.len() - 5;
        let address = (u64::from(values[1]) << 8) | u64::from(values[2]);
        let payload = &values[4..4 + count];
        let wrong_count = |wanted: Phrase| hex_fault(bytes, start + 1, wanted);
        match (values[3], payload) {
            (0x00, []) => {}
            (0x00, _) => {
                let first = base + address;
                let last = first + offset(count) - 1;
                data.push((AddressRange { first, last }, start));
            }
            (0x01, []) => {
                let after = skip_blanks(at);
                if after < bytes.len() {
                    return Err(hex_fault(bytes, after, words::AFTER_END));
                }
                break;
            }
            (0x01, _) => return Err(wrong_count(words::COUNT_NONE)),
            (0x02, [high, low]) => base = ((u64::from(*high) << 8) | u64::from(*low)) << 4,
            (0x04, [high, low]) => base = ((u64::from(*high) << 8) | u64::from(*low)) << 16,
            (0x02 | 0x04, _) => return Err(wrong_count(words::COUNT_TWO)),
            // A start address: read and dropped.
            (0x03 | 0x05, [_, _, _, _]) => {}
            (0x03 | 0x05, _) => return Err(wrong_count(words::COUNT_FOUR)),
            _ => {
                return Err(hex_fault(bytes, start + 7, words::RECORD_TYPE));
            }
        }
    }
    let segments = joined(data).map_err(|at| hex_fault(bytes, at, words::HEX_OVERLAP))?;
    Ok(ImageSegments {
        format: ImageFormat::IntelHex,
        segments,
    })
}

/// The data ranges sorted by address with contiguous ones joined, or the place of the later (in
/// the file) of two overlapping records.
fn joined(mut data: Vec<(AddressRange, usize)>) -> Result<Vec<AddressRange>, usize> {
    data.sort_by_key(|(range, at)| (range.first, range.last, *at));
    // Each segment with the place of the record that wrote its last address.
    let mut segments: Vec<(AddressRange, usize)> = Vec::new();
    for (range, at) in data {
        match segments.last_mut() {
            Some((last, at_last)) if range.first <= last.last => {
                return Err((*at_last).max(at));
            }
            Some((last, at_last)) if range.first == last.last + 1 => {
                last.last = range.last;
                *at_last = at;
            }
            _ => segments.push((range, at)),
        }
    }
    Ok(segments.into_iter().map(|(range, _)| range).collect())
}
