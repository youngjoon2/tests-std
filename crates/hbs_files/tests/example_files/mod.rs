//! The data files of contract 23 (`fixtures/s2/example/`): the digest of the exact bytes of
//! each equals its line in `fixtures/s2/digests/example.txt` and the owner's digest fixture;
//! the TOML files are LF text without a byte order mark that `parse_toml` reads; the two
//! images are the hand-made ELF files the description document lists, byte by byte.

use hbs_bench::fixtures::{
    TEXT_BENCH_DESK3, TEXT_DESCRIPTOR_RELAY8, TEXT_DIGESTS_EXAMPLE, TEXT_DUT_ECU_A, TEXT_DUT_ECU_B,
    TEXT_MANIFEST_RELAY8, TEXT_PROJECT_EXAMPLE, digest_bench_desk3, digest_descriptor_relay8,
    digest_dut_ecu_a, digest_dut_ecu_b, digest_manifest_relay8, digest_project_example,
};
use hbs_files::fixtures::{
    ELF_ECU_A, ELF_ECU_B, digest_elf_ecu_a, digest_elf_ecu_b, segments_elf_ecu,
};
use hbs_files::{ImageFormat, digest, parse_toml};
use hbs_schema::{AddressRange, Digest};

/// The eight files of the digest file, in its order: path, bytes, the owner's digest fixture.
fn files() -> Vec<(&'static str, &'static [u8], Digest)> {
    vec![
        (
            "fixtures/s2/example/hbstudio.toml",
            TEXT_PROJECT_EXAMPLE.as_bytes(),
            digest_project_example(),
        ),
        (
            "fixtures/s2/example/duts/ecu_a.dut.toml",
            TEXT_DUT_ECU_A.as_bytes(),
            digest_dut_ecu_a(),
        ),
        (
            "fixtures/s2/example/duts/ecu_b.dut.toml",
            TEXT_DUT_ECU_B.as_bytes(),
            digest_dut_ecu_b(),
        ),
        (
            "fixtures/s2/example/benches/desk3.bench.toml",
            TEXT_BENCH_DESK3.as_bytes(),
            digest_bench_desk3(),
        ),
        (
            "fixtures/s2/example/.hbstudio/packs/acme.relay8/pack.toml",
            TEXT_MANIFEST_RELAY8.as_bytes(),
            digest_manifest_relay8(),
        ),
        (
            "fixtures/s2/example/.hbstudio/packs/acme.relay8/relay8.driver.toml",
            TEXT_DESCRIPTOR_RELAY8.as_bytes(),
            digest_descriptor_relay8(),
        ),
        (
            "fixtures/s2/example/build/ecu_a/app.elf",
            ELF_ECU_A,
            digest_elf_ecu_a(),
        ),
        (
            "fixtures/s2/example/build/ecu_b/app.elf",
            ELF_ECU_B,
            digest_elf_ecu_b(),
        ),
    ]
}

#[test]
fn every_file_of_the_example_has_the_digest_of_example_txt() {
    let mut lines = TEXT_DIGESTS_EXAMPLE.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let listed: Vec<&str> = lines.collect();
    let files = files();
    assert_eq!(listed.len(), files.len());
    for (line, (path, bytes, fixture)) in listed.iter().zip(&files) {
        let Some((written, listed_path)) = line.split_once("  ") else {
            panic!("no two spaces in `{line}`");
        };
        assert_eq!(listed_path, *path);
        let written = Digest::new(written).unwrap_or_else(|| panic!("not a digest: `{line}`"));
        assert_eq!(digest(bytes), written, "{path}");
        assert_eq!(*fixture, written, "{path}");
    }
    assert!(TEXT_DIGESTS_EXAMPLE.ends_with('\n'));
}

/// The TOML files: LF only, no byte order mark, one line feed at the end, and TOML.
#[test]
fn the_toml_files_are_lf_text_that_parse_toml_reads() {
    for (path, bytes, _) in &files()[..6] {
        assert!(
            !bytes.starts_with(b"\xEF\xBB\xBF"),
            "{path}: a byte order mark"
        );
        assert!(!bytes.contains(&b'\r'), "{path}: a CR");
        assert!(
            bytes.ends_with(b"\n") && !bytes.ends_with(b"\n\n"),
            "{path}"
        );
        assert!(parse_toml(bytes).is_ok(), "{path}: {:?}", parse_toml(bytes));
    }
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Each image is 100 bytes: the ELF32 little-endian header (52 bytes), one program header of
/// type load (32 bytes) at offset 52 that loads the 16 bytes at offset 84 to the physical
/// address `0x08000000`, and those 16 bytes. Read by hand here, not by the image reader.
#[test]
fn the_images_are_the_listed_elf32_files() {
    for (image, name_byte) in [(ELF_ECU_A, b'A'), (ELF_ECU_B, b'B')] {
        assert_eq!(image.len(), 100);
        assert_eq!(&image[..4], b"\x7FELF");
        // Class 32 bits, little endian, version 1, no OS ABI, padding.
        assert_eq!(&image[4..16], &[1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(u16_at(image, 16), 2, "executable");
        assert_eq!(u16_at(image, 18), 0x28, "ARM");
        assert_eq!(u32_at(image, 20), 1, "version");
        assert_eq!(u32_at(image, 24), 0x0800_0000, "entry");
        assert_eq!(u32_at(image, 28), 52, "program header offset");
        assert_eq!(u32_at(image, 32), 0, "no section headers");
        assert_eq!(u16_at(image, 40), 52, "header size");
        assert_eq!(u16_at(image, 42), 32, "program header size");
        assert_eq!(u16_at(image, 44), 1, "one program header");
        assert_eq!(u16_at(image, 48), 0, "no section headers");
        // The program header.
        assert_eq!(u32_at(image, 52), 1, "load");
        assert_eq!(u32_at(image, 56), 84, "file offset");
        assert_eq!(u32_at(image, 60), 0x0800_0000, "virtual address");
        assert_eq!(u32_at(image, 64), 0x0800_0000, "physical address");
        assert_eq!(u32_at(image, 68), 16, "file size");
        assert_eq!(u32_at(image, 72), 16, "memory size");
        assert_eq!(u32_at(image, 76), 5, "read and execute");
        assert_eq!(u32_at(image, 80), 4, "alignment");
        assert_eq!(
            &image[84..],
            &[
                0x00, 0x80, 0x00, 0x20, 0x41, 0x00, 0x00, 0x08, 0x45, 0x43, 0x55, 0x5F, name_byte,
                0x00, 0x00, 0x00,
            ]
        );
    }
    let differing: Vec<usize> = (0..100)
        .filter(|at| ELF_ECU_A[*at] != ELF_ECU_B[*at])
        .collect();
    assert_eq!(differing, [96]);
}

/// The segment fixture is the physical address and the file size of the one load segment.
#[test]
fn the_segment_fixture_is_the_load_segment_of_the_bytes() {
    let first = u64::from(u32_at(ELF_ECU_A, 64));
    let length = u64::from(u32_at(ELF_ECU_A, 68));
    let expected = segments_elf_ecu();
    assert_eq!(expected.format, ImageFormat::Elf);
    assert_eq!(
        expected.segments,
        [AddressRange {
            first,
            last: first + length - 1,
        }]
    );
}
