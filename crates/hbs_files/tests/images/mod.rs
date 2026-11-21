//! `image_segments` (`hbs_files.md` 22): byte cases of the three formats and their refusals,
//! and stage 3's rule of the declared format (a raw binary only where it is declared).
//! The ELF files are laid out here field by field from the ELF specification (32 and 64 bits,
//! both byte orders); the Intel HEX texts are written by hand with their checksums worked out
//! in the comments; the place of each refusal is counted by hand, with the excerpt of a HEX
//! text there. The two example images give `segments_elf_ecu()`.

use hbs_bench::ImageFormat as DeclaredFormat;
use hbs_files::fixtures::{ELF_ECU_A, ELF_ECU_B, segments_elf_ecu};
use hbs_files::{IMAGE_BYTES_MAX, ImageError, ImageFormat, ImageSegments, image_segments};
use hbs_schema::AddressRange;

use crate::support::shown;

fn segments(format: ImageFormat, ranges: &[(u64, u64)]) -> Result<ImageSegments, ImageError> {
    Ok(ImageSegments {
        format,
        segments: ranges
            .iter()
            .map(|&(first, last)| AddressRange { first, last })
            .collect(),
    })
}

/// The refusal's format, place and excerpt; its detail is the reader's own text, never empty.
fn refused(
    answer: Result<ImageSegments, ImageError>,
) -> (ImageFormat, u64, Option<hbs_files::Excerpt>) {
    match answer {
        Err(ImageError::Malformed {
            format,
            at,
            detail,
            excerpt,
        }) => {
            assert!(!detail.is_empty());
            (format, at, excerpt.map(|excerpt| *excerpt))
        }
        other => panic!("not malformed: {other:?}"),
    }
}

/// One program header: type, file offset, physical address, file size.
struct Header {
    kind: u64,
    offset: u64,
    physical: u64,
    size: u64,
}

const LOAD: u64 = 1;
const NOTE: u64 = 4;

/// An ELF file: class (`wide` is 64 bits), byte order, program headers right after the ELF
/// header, then `data`. The virtual address of each header is the physical one plus 0x1000 so
/// that a reader of the virtual address would give other segments.
fn elf(wide: bool, big: bool, headers: &[Header], data: &[u8]) -> Vec<u8> {
    let mut bytes = vec![
        0x7F,
        b'E',
        b'L',
        b'F',
        if wide { 2 } else { 1 },
        if big { 2 } else { 1 },
        1,
        0,
    ];
    bytes.extend([0; 8]);
    let put = |bytes: &mut Vec<u8>, value: u64, width: usize| {
        let mut field: Vec<u8> = (0..width)
            .map(|index| (value >> (8 * index)) as u8)
            .collect();
        if big {
            field.reverse();
        }
        bytes.extend(field);
    };
    let word = if wide { 8 } else { 4 };
    let (header_size, entry_size) = if wide { (64, 56) } else { (52, 32) };
    put(&mut bytes, 2, 2); // executable
    put(&mut bytes, 0x28, 2); // ARM
    put(&mut bytes, 1, 4); // version
    put(&mut bytes, 0x0800_0000, word); // entry
    put(&mut bytes, header_size, word); // program headers right after this header
    put(&mut bytes, 0, word); // no section headers
    put(&mut bytes, 0, 4); // flags
    put(&mut bytes, header_size, 2);
    put(&mut bytes, entry_size, 2);
    put(&mut bytes, headers.len() as u64, 2);
    put(&mut bytes, 0, 2);
    put(&mut bytes, 0, 2);
    put(&mut bytes, 0, 2);
    assert_eq!(bytes.len() as u64, header_size);
    for header in headers {
        put(&mut bytes, header.kind, 4);
        if wide {
            put(&mut bytes, 5, 4); // flags
        }
        put(&mut bytes, header.offset, word);
        put(&mut bytes, header.physical.wrapping_add(0x1000), word);
        put(&mut bytes, header.physical, word);
        put(&mut bytes, header.size, word);
        put(&mut bytes, header.size, word); // memory size
        if !wide {
            put(&mut bytes, 5, 4); // flags
        }
        put(&mut bytes, 4, word); // alignment
    }
    bytes.extend(data);
    bytes
}

#[test]
fn the_example_images_give_their_one_load_segment() {
    assert_eq!(
        image_segments(ELF_ECU_A, None, None),
        Ok(segments_elf_ecu())
    );
    assert_eq!(
        image_segments(ELF_ECU_B, None, None),
        Ok(segments_elf_ecu())
    );
    // A base is not used for ELF.
    assert_eq!(
        image_segments(ELF_ECU_A, None, Some(0x2000_0000)),
        Ok(segments_elf_ecu())
    );
}

/// Each class and byte order: a load segment per program header of type load with a file size
/// above zero, by physical address, sorted; a note and an empty load give none.
#[test]
fn every_class_and_byte_order_gives_the_load_segments_by_physical_address() {
    for (wide, big) in [(false, false), (false, true), (true, false), (true, true)] {
        let start = if wide { 64 + 4 * 56 } else { 52 + 4 * 32 };
        let headers = [
            Header {
                kind: LOAD,
                offset: start + 8,
                physical: 0x2000_0000,
                size: 4,
            },
            Header {
                kind: NOTE,
                offset: start,
                physical: 0x0,
                size: 8,
            },
            Header {
                kind: LOAD,
                offset: start,
                physical: 0x0800_0000,
                size: 8,
            },
            Header {
                kind: LOAD,
                offset: start,
                physical: 0x0900_0000,
                size: 0,
            },
        ];
        let bytes = elf(wide, big, &headers, &[0xAA; 12]);
        assert_eq!(
            image_segments(&bytes, None, None),
            segments(
                ImageFormat::Elf,
                &[(0x0800_0000, 0x0800_0007), (0x2000_0000, 0x2000_0003)]
            ),
            "wide {wide}, big {big}"
        );
    }
    let high = elf(
        true,
        false,
        &[Header {
            kind: LOAD,
            offset: 120,
            physical: 0xFFFF_0000_0000_0000,
            size: 2,
        }],
        &[1, 2],
    );
    assert_eq!(
        image_segments(&high, None, None),
        segments(
            ImageFormat::Elf,
            &[(0xFFFF_0000_0000_0000, 0xFFFF_0000_0000_0001)]
        )
    );
}

/// The refusals of ELF, at the byte where the fault is, without an excerpt.
#[test]
fn a_broken_elf_is_refused_at_its_fault() {
    // A short identification and a short header: at their end.
    assert_eq!(
        refused(image_segments(b"\x7FELF", None, None)),
        (ImageFormat::Elf, 4, None)
    );
    assert_eq!(
        refused(image_segments(&ELF_ECU_A[..40], None, None)),
        (ImageFormat::Elf, 40, None)
    );
    // A class or a byte order that is neither: at its byte.
    let mut class = ELF_ECU_A.to_vec();
    class[4] = 3;
    assert_eq!(
        refused(image_segments(&class, None, None)),
        (ImageFormat::Elf, 4, None)
    );
    let mut order = ELF_ECU_A.to_vec();
    order[5] = 0;
    assert_eq!(
        refused(image_segments(&order, None, None)),
        (ImageFormat::Elf, 5, None)
    );
    // The program header table outside the file: at `e_phoff` (byte 28 of ELF32).
    let mut table = ELF_ECU_A.to_vec();
    table[28] = 90;
    assert_eq!(
        refused(image_segments(&table, None, None)),
        (ImageFormat::Elf, 28, None)
    );
    // Program header entries shorter than a program header: at `e_phentsize` (42).
    let mut entry = ELF_ECU_A.to_vec();
    entry[42] = 16;
    assert_eq!(
        refused(image_segments(&entry, None, None)),
        (ImageFormat::Elf, 42, None)
    );
    // The count kept in a section header (0xFFFF): at `e_phnum` (44).
    let mut count = ELF_ECU_A.to_vec();
    count[44] = 0xFF;
    count[45] = 0xFF;
    assert_eq!(
        refused(image_segments(&count, None, None)),
        (ImageFormat::Elf, 44, None)
    );
    // The data of the load segment outside the file: at its `p_offset` (52 + 4).
    let mut data = ELF_ECU_A.to_vec();
    data[56] = 90;
    assert_eq!(
        refused(image_segments(&data, None, None)),
        (ImageFormat::Elf, 56, None)
    );
    // A segment that ends past the last address: at its `p_filesz` (64 + 32 of the first
    // program header of ELF64).
    let past = elf(
        true,
        false,
        &[Header {
            kind: LOAD,
            offset: 64,
            physical: u64::MAX - 1,
            size: 16,
        }],
        &[0; 16],
    );
    assert_eq!(
        refused(image_segments(&past, None, None)),
        (ImageFormat::Elf, 96, None)
    );
    // Two load segments that overlap: at the later program header (52 + 32).
    let overlap = elf(
        false,
        false,
        &[
            Header {
                kind: LOAD,
                offset: 116,
                physical: 0x100,
                size: 8,
            },
            Header {
                kind: LOAD,
                offset: 116,
                physical: 0x104,
                size: 8,
            },
        ],
        &[0; 8],
    );
    assert_eq!(
        refused(image_segments(&overlap, None, None)),
        (ImageFormat::Elf, 84, None)
    );
}

/// Intel HEX: data, the end record, the extended segment (02) and linear (04) addresses, the
/// start addresses (03, 05) dropped, contiguous data joined, the rest apart, sorted; blanks
/// around the records, CRLF and lower case hex digits.
#[test]
fn intel_hex_gives_its_data_joined_and_sorted() {
    // 04 00 00 00 01 02 03 04: sum 0E, checksum F2. 00 00 00 01: sum 01, checksum FF.
    let one = ":0400000001020304F2\n:00000001FF\n";
    assert_eq!(
        image_segments(one.as_bytes(), None, None),
        segments(ImageFormat::IntelHex, &[(0, 3)])
    );
    // A base is not used for Intel HEX.
    assert_eq!(
        image_segments(one.as_bytes(), None, Some(0x8000)),
        segments(ImageFormat::IntelHex, &[(0, 3)])
    );
    // 02 00 04 00 05 06: sum 11, checksum EF (contiguous with the first record);
    // 01 00 10 00 07: sum 18, checksum E8 (apart).
    let joined = "  \r\n:0100100007e8\r\n:0400000001020304f2\r\n:020004000506EF\r\n:00000001FF\r\n";
    assert_eq!(
        image_segments(joined.as_bytes(), None, None),
        segments(ImageFormat::IntelHex, &[(0, 5), (0x10, 0x10)])
    );
    // 02 00 00 04 08 00: sum 0E, checksum F2 (linear 0x0800_0000); 02 00 00 02 10 00: sum 14,
    // checksum EC (segment 0x1000, address 0x10000); 04 00 00 03 00 00 38 00: sum 3F,
    // checksum C1; 04 00 00 05 08 00 00 ED: sum FE, checksum 02; 01 00 00 00 AA: sum AB,
    // checksum 55.
    let based = ":020000040800F2\n:0100000000FF\n:020000021000EC\n:0400000300003800C1\n\
                 :04000005080000ED02\n:01000000AA55\n:00000001FF\n";
    assert_eq!(
        image_segments(based.as_bytes(), None, None),
        segments(
            ImageFormat::IntelHex,
            &[(0x1_0000, 0x1_0000), (0x0800_0000, 0x0800_0000)]
        )
    );
    // The end record may close the file without a line break.
    assert_eq!(
        image_segments(b":0400000001020304F2\n:00000001FF", None, None),
        segments(ImageFormat::IntelHex, &[(0, 3)])
    );
}

/// The refusals of Intel HEX, at the byte where the fault is, with the excerpt there.
#[test]
fn a_broken_intel_hex_is_refused_at_its_fault_with_the_excerpt() {
    let hex = |text: &[u8]| refused(image_segments(text, None, None));
    // No end record: at the end, line 2 column 1 of an empty line.
    assert_eq!(
        hex(b":0400000001020304F2\n"),
        (
            ImageFormat::IntelHex,
            20,
            shown(2, 1, "").map(|excerpt| *excerpt)
        )
    );
    // A wrong checksum: at its first digit (17), line 1 column 18.
    assert_eq!(
        hex(b":0400000001020304F3\n:00000001FF\n"),
        (
            ImageFormat::IntelHex,
            17,
            shown(1, 18, ":0400000001020304F3").map(|excerpt| *excerpt)
        )
    );
    // Record type 06 (checksum FA): at the type's first digit (7).
    assert_eq!(
        hex(b":00000006FA\n"),
        (
            ImageFormat::IntelHex,
            7,
            shown(1, 8, ":00000006FA").map(|excerpt| *excerpt)
        )
    );
    // A digit that is not hexadecimal, and a byte that is not UTF-8 (shown as \xFF).
    assert_eq!(
        hex(b":0G00000001\n"),
        (
            ImageFormat::IntelHex,
            2,
            shown(1, 3, ":0G00000001").map(|excerpt| *excerpt)
        )
    );
    assert_eq!(
        hex(b":04000000\xFF"),
        (
            ImageFormat::IntelHex,
            9,
            shown(1, 10, r":04000000\xFF").map(|excerpt| *excerpt)
        )
    );
    // A record longer and one shorter than its byte count gives.
    assert_eq!(
        hex(b":00000001FF00\n"),
        (
            ImageFormat::IntelHex,
            11,
            shown(1, 12, ":00000001FF00").map(|excerpt| *excerpt)
        )
    );
    assert_eq!(
        hex(b":0400000001\n"),
        (
            ImageFormat::IntelHex,
            11,
            shown(1, 12, ":0400000001").map(|excerpt| *excerpt)
        )
    );
    // Something else between records, and after the end record.
    assert_eq!(
        hex(b":0400000001020304F2\nxyz\n"),
        (
            ImageFormat::IntelHex,
            20,
            shown(2, 1, "xyz").map(|excerpt| *excerpt)
        )
    );
    assert_eq!(
        hex(b":00000001FF\n:00000001FF\n"),
        (
            ImageFormat::IntelHex,
            12,
            shown(2, 1, ":00000001FF").map(|excerpt| *excerpt)
        )
    );
    // An end record with data (01 00 00 01 AA: checksum 54) and an extended address with
    // one byte (01 00 00 04 08: checksum F3): at the byte count.
    assert_eq!(
        hex(b":01000001AA54\n"),
        (
            ImageFormat::IntelHex,
            1,
            shown(1, 2, ":01000001AA54").map(|excerpt| *excerpt)
        )
    );
    assert_eq!(
        hex(b":0100000408F3\n"),
        (
            ImageFormat::IntelHex,
            1,
            shown(1, 2, ":0100000408F3").map(|excerpt| *excerpt)
        )
    );
    // Two records that write one address (02 00 02 00 05 06: checksum F1): at the later one,
    // line 2.
    assert_eq!(
        hex(b":0400000001020304F2\n:020002000506F1\n:00000001FF\n"),
        (
            ImageFormat::IntelHex,
            20,
            shown(2, 1, ":020002000506F1").map(|excerpt| *excerpt)
        )
    );
}

/// A raw binary is read only where the profile declares it (`format = "binary"`, OD-34 (a)): then
/// it needs a base and is one segment over its length. Catches: a declared binary read without
/// its base, a segment of another length, an end past the last address taken.
#[test]
fn a_declared_raw_binary_is_one_segment_at_its_base() {
    let binary = Some(DeclaredFormat::Binary);
    assert_eq!(
        image_segments(b"\x00\x01\x02", binary, Some(0x0800_0000)),
        segments(ImageFormat::Binary, &[(0x0800_0000, 0x0800_0002)])
    );
    assert_eq!(
        image_segments(b"\x00\x01\x02", binary, None),
        Err(ImageError::BaseMissing)
    );
    // A text that does not start with `:` is no HEX file; an ELF magic later in the bytes is
    // no ELF file.
    assert_eq!(
        image_segments(b"x:00000001FF\n", binary, Some(0)),
        segments(ImageFormat::Binary, &[(0, 12)])
    );
    assert_eq!(
        image_segments(b" \x7FELF", binary, Some(0x10)),
        segments(ImageFormat::Binary, &[(0x10, 0x14)])
    );
    assert_eq!(
        image_segments(b"\x00", binary, Some(u64::MAX)),
        segments(ImageFormat::Binary, &[(u64::MAX, u64::MAX)])
    );
    assert_eq!(
        refused(image_segments(b"\x00\x01\x02", binary, Some(u64::MAX - 1))),
        (ImageFormat::Binary, 2, None)
    );
}

/// Without a declared format, bytes that are neither ELF nor Intel HEX are `FormatUnknown`,
/// with a base or not: a broken ELF (no magic) is never read as a raw binary (stage 3 gate item
/// I8, design 7). Catches: the stage-2 rule (a base makes anything a raw binary), a reason
/// given as another refusal.
#[test]
fn bytes_of_no_declared_format_that_are_neither_elf_nor_hex_are_refused() {
    for bytes in [
        &b"\x00\x01\x02"[..],
        &b"x:00000001FF\n"[..],
        &b" \x7FELF"[..],
        &ELF_ECU_A[1..],
    ] {
        assert_eq!(
            image_segments(bytes, None, None),
            Err(ImageError::FormatUnknown)
        );
        assert_eq!(
            image_segments(bytes, None, Some(0x0800_0000)),
            Err(ImageError::FormatUnknown)
        );
    }
}

/// A declared format is read when the content is that format and refused when it is another:
/// `elf` and `ihex` are read from their content (the base is not used), and a declared format
/// the content is not is `FormatMismatch` with what the content is. Catches: a declaration
/// not held against the content, a mismatch read as the content's format, `found` made up.
#[test]
fn a_declared_format_is_held_against_the_content() {
    let hex = ":0400000001020304F2\n:00000001FF\n";
    assert_eq!(
        image_segments(ELF_ECU_A, Some(DeclaredFormat::Elf), Some(0x10)),
        Ok(segments_elf_ecu())
    );
    assert_eq!(
        image_segments(hex.as_bytes(), Some(DeclaredFormat::IntelHex), None),
        segments(ImageFormat::IntelHex, &[(0, 3)])
    );
    let mismatch = |declared, found| Err(ImageError::FormatMismatch { declared, found });
    assert_eq!(
        image_segments(ELF_ECU_A, Some(DeclaredFormat::Binary), Some(0)),
        mismatch(ImageFormat::Binary, Some(ImageFormat::Elf))
    );
    assert_eq!(
        image_segments(hex.as_bytes(), Some(DeclaredFormat::Binary), Some(0)),
        mismatch(ImageFormat::Binary, Some(ImageFormat::IntelHex))
    );
    assert_eq!(
        image_segments(hex.as_bytes(), Some(DeclaredFormat::Elf), None),
        mismatch(ImageFormat::Elf, Some(ImageFormat::IntelHex))
    );
    assert_eq!(
        image_segments(ELF_ECU_A, Some(DeclaredFormat::IntelHex), None),
        mismatch(ImageFormat::IntelHex, Some(ImageFormat::Elf))
    );
    assert_eq!(
        image_segments(b"\x00\x01", Some(DeclaredFormat::Elf), Some(0)),
        mismatch(ImageFormat::Elf, None)
    );
    assert_eq!(
        image_segments(b"\x00\x01", Some(DeclaredFormat::IntelHex), Some(0)),
        mismatch(ImageFormat::IntelHex, None)
    );
    // A broken ELF declared `elf` is refused at its fault, not read otherwise.
    assert_eq!(
        refused(image_segments(
            &ELF_ECU_A[..40],
            Some(DeclaredFormat::Elf),
            None
        ))
        .0,
        ImageFormat::Elf
    );
}

/// No bytes is `Empty`, with or without a base or a format; more than `IMAGE_BYTES_MAX` is
/// `TooLarge`.
#[test]
fn empty_and_too_large_are_refused_before_the_format() {
    let binary = Some(DeclaredFormat::Binary);
    assert_eq!(image_segments(b"", None, None), Err(ImageError::Empty));
    assert_eq!(image_segments(b"", binary, Some(0)), Err(ImageError::Empty));
    let bound = usize::try_from(IMAGE_BYTES_MAX).unwrap();
    let mut bytes = vec![0u8; bound];
    assert_eq!(
        image_segments(&bytes, binary, Some(0)),
        segments(ImageFormat::Binary, &[(0, IMAGE_BYTES_MAX - 1)])
    );
    bytes.push(0);
    assert_eq!(
        image_segments(&bytes, binary, Some(0)),
        Err(ImageError::TooLarge {
            limit: IMAGE_BYTES_MAX
        })
    );
    assert_eq!(
        image_segments(&bytes, None, None),
        Err(ImageError::TooLarge {
            limit: IMAGE_BYTES_MAX
        })
    );
}
