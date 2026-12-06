//! ELF gABI sections 2, 3 and 5. Resolve defined object symbols of a fixed-address
//! executable. A relocatable or shared object's value needs a separate load bias.
use super::{ELF_MAGIC, ElfBytes, IMAGE_BYTES_MAX, ImageError, elf_fault};
use hbs_schema::language::Phrase;

const TRUNCATED: Phrase = Phrase::new("truncated numeric field", "수 필드가 잘렸다");
const HOST_INDEX: Phrase = Phrase::new(
    "offset exceeds the host index",
    "오프셋이 호스트의 인덱스 범위를 넘는다",
);
const SECTION_OUTSIDE: Phrase = Phrase::new("section exceeds the file", "섹션이 파일을 넘는다");
const CLASS: Phrase = Phrase::new("unsupported ELF class", "지원하지 않는 ELF 클래스");
const ORDER: Phrase = Phrase::new("unsupported byte order", "지원하지 않는 바이트 순서");
const IDENTIFICATION: Phrase = Phrase::new(
    "unsupported ELF identification or short header",
    "지원하지 않는 ELF 식별 정보이거나 헤더가 짧다",
);
const FIXED_ADDRESS: Phrase = Phrase::new(
    "symbol address requires a fixed-address executable of version one",
    "심볼 주소에는 버전 1의 고정 주소 실행 파일이 필요하다",
);
const SYMBOL_NAME: Phrase = Phrase::new("invalid symbol name", "잘못된 심볼 이름");
const EXTENDED_COUNT: Phrase = Phrase::new(
    "extended section count unsupported",
    "확장 섹션 개수는 지원하지 않는다",
);
const HEADERS_OUTSIDE: Phrase =
    Phrase::new("section headers outside file", "섹션 헤더가 파일 밖에 있다");
const NO_STRING_TABLE: Phrase = Phrase::new(
    "symbol table has no valid string table",
    "심볼 표에 올바른 문자열 표가 없다",
);
const ENTRY_WIDTH: Phrase = Phrase::new(
    "invalid symbol entry width or trailing data",
    "심볼 항목의 너비가 잘못되었거나 뒤에 남는 데이터가 있다",
);
const COUNT_OVERFLOW: Phrase = Phrase::new("symbol count overflow", "심볼 개수가 넘쳤다");
const COUNT_LIMIT: Phrase = Phrase::new("symbol count exceeds limit", "심볼 개수가 한도를 넘는다");
const NAME_OUTSIDE: Phrase = Phrase::new(
    "symbol name offset outside string table",
    "심볼 이름의 오프셋이 문자열 표 밖에 있다",
);
const OBJECT_SECTION: Phrase = Phrase::new(
    "object section is absent or uses extended indexing",
    "객체의 섹션이 없거나 확장 인덱스를 쓴다",
);
const OUTSIDE_SECTION: Phrase = Phrase::new(
    "symbol falls outside its allocated section",
    "심볼이 할당된 섹션 밖에 있다",
);
const CONFLICT: Phrase = Phrase::new("conflicting object definitions", "객체 정의가 서로 다르다");

/// The details of this reader's refusals, for [`ImageError::detail_in`].
pub(super) const WORDS: &[Phrase] = &[
    TRUNCATED,
    HOST_INDEX,
    SECTION_OUTSIDE,
    CLASS,
    ORDER,
    IDENTIFICATION,
    FIXED_ADDRESS,
    SYMBOL_NAME,
    EXTENDED_COUNT,
    HEADERS_OUTSIDE,
    NO_STRING_TABLE,
    ENTRY_WIDTH,
    COUNT_OVERFLOW,
    COUNT_LIMIT,
    NAME_OUTSIDE,
    OBJECT_SECTION,
    OUTSIDE_SECTION,
    CONFLICT,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElfObject {
    pub address: u64,
    pub size: u64,
    pub big_endian: bool,
    pub machine: u16,
}
#[derive(Clone, Copy)]
struct Layout {
    header: usize,
    shoff: usize,
    count_at: usize,
    entsize_at: usize,
    section_size: usize,
    width: usize,
    section_data: usize,
    section_link: usize,
    sym_size: usize,
    sym_info: usize,
    sym_section: usize,
    sym_value: usize,
}
const ELF32: Layout = Layout {
    header: 52,
    shoff: 32,
    count_at: 48,
    entsize_at: 46,
    section_size: 40,
    width: 4,
    section_data: 16,
    section_link: 24,
    sym_size: 16,
    sym_info: 12,
    sym_section: 14,
    sym_value: 4,
};
const ELF64: Layout = Layout {
    header: 64,
    shoff: 40,
    count_at: 60,
    entsize_at: 58,
    section_size: 64,
    width: 8,
    section_data: 24,
    section_link: 40,
    sym_size: 24,
    sym_info: 4,
    sym_section: 6,
    sym_value: 8,
};

impl ElfBytes<'_> {
    fn get(&self, at: usize, width: usize) -> Result<u64, ImageError> {
        self.number(at, width)
            .ok_or_else(|| elf_fault(at, TRUNCATED))
    }
    fn index(&self, at: usize, width: usize) -> Result<usize, ImageError> {
        usize::try_from(self.get(at, width)?).map_err(|_| elf_fault(at, HOST_INDEX))
    }
    fn section(&self, at: usize, layout: Layout) -> Result<&[u8], ImageError> {
        let begin = self.index(at + layout.section_data, layout.width)?;
        let size = self.index(at + layout.section_data + layout.width, layout.width)?;
        begin
            .checked_add(size)
            .and_then(|end| self.bytes.get(begin..end))
            .ok_or_else(|| elf_fault(at, SECTION_OUTSIDE))
    }
}
/// A single statically addressed, allocated STT_OBJECT of this exact name. A missing symbol
/// is None. Conflicting definitions, corrupt section offsets or unsupported addressing
/// return an error with the field offset.
pub fn elf_object(bytes: &[u8], wanted: &str) -> Result<Option<ElfObject>, ImageError> {
    if bytes.len() as u64 > IMAGE_BYTES_MAX {
        return Err(ImageError::TooLarge {
            limit: IMAGE_BYTES_MAX,
        });
    }
    if !bytes.starts_with(ELF_MAGIC) {
        return Err(ImageError::FormatUnknown);
    }
    let layout = match bytes.get(4) {
        Some(1) => ELF32,
        Some(2) => ELF64,
        _ => return Err(elf_fault(4, CLASS)),
    };
    let big = match bytes.get(5) {
        Some(1) => false,
        Some(2) => true,
        _ => return Err(elf_fault(5, ORDER)),
    };
    if bytes.get(6) != Some(&1) || bytes.len() < layout.header {
        return Err(elf_fault(6, IDENTIFICATION));
    }
    let file = ElfBytes { bytes, big };
    if file.get(16, 2)? != 2 || file.get(20, 4)? != 1 {
        return Err(elf_fault(16, FIXED_ADDRESS));
    }
    if wanted.is_empty() || wanted.contains(char::from(0)) {
        return Err(elf_fault(0, SYMBOL_NAME));
    }
    let machine = file.get(18, 2)? as u16;
    let base = file.index(layout.shoff, layout.width)?;
    let count = file.index(layout.count_at, 2)?;
    if count == 0 {
        return if base == 0 {
            Ok(None)
        } else {
            Err(elf_fault(layout.count_at, EXTENDED_COUNT))
        };
    }
    let stride = file.index(layout.entsize_at, 2)?;
    if base < layout.header
        || stride < layout.section_size
        || count
            .checked_mul(stride)
            .and_then(|size| base.checked_add(size))
            .is_none_or(|end| end > bytes.len())
    {
        return Err(elf_fault(layout.shoff, HEADERS_OUTSIDE));
    }
    let mut found = None;
    let mut scanned = 0usize;
    for i in 0..count {
        let sh = base + i * stride;
        if !matches!(file.get(sh + 4, 4)?, 2 | 11) {
            continue;
        }
        let link = file.index(sh + layout.section_link, 4)?;
        if link >= count || file.get(base + link * stride + 4, 4)? != 3 {
            return Err(elf_fault(sh + layout.section_link, NO_STRING_TABLE));
        }
        let names = file.section(base + link * stride, layout)?;
        let body = file.section(sh, layout)?;
        let entry = file.index(sh + layout.section_size - layout.width, layout.width)?;
        if entry < layout.sym_size || body.len() % entry != 0 {
            return Err(elf_fault(sh, ENTRY_WIDTH));
        }
        scanned = scanned
            .checked_add(body.len() / entry)
            .ok_or_else(|| elf_fault(sh, COUNT_OVERFLOW))?;
        if scanned > 1_000_000 {
            return Err(elf_fault(sh, COUNT_LIMIT));
        }
        let symbols = ElfBytes { bytes: body, big };
        for k in (0..body.len()).step_by(entry) {
            let info = symbols.get(k + layout.sym_info, 1)?;
            if info & 15 != 1 || !matches!(info >> 4, 1 | 2) {
                continue;
            }
            let owner = symbols.index(k + layout.sym_section, 2)?;
            if owner == 0 {
                continue;
            }
            let name = symbols.index(k, 4)?;
            let tail = names
                .get(name..)
                .ok_or_else(|| elf_fault(sh, NAME_OUTSIDE))?;
            if tail
                .strip_prefix(wanted.as_bytes())
                .and_then(|rest| rest.first())
                != Some(&0)
            {
                continue;
            }
            if owner >= count {
                return Err(elf_fault(sh, OBJECT_SECTION));
            }
            let section = base + owner * stride;
            if file.get(section + 8, layout.width)? & 2 == 0 {
                continue;
            }
            let start = file.get(section + 8 + layout.width, layout.width)?;
            let length = file.get(section + layout.section_data + layout.width, layout.width)?;
            let address = symbols.get(k + layout.sym_value, layout.width)?;
            let size = symbols.get(k + layout.sym_value + layout.width, layout.width)?;
            if address
                .checked_sub(start)
                .is_none_or(|off| off > length || size > length - off)
                || address.checked_add(size.saturating_sub(1)).is_none()
            {
                return Err(elf_fault(sh, OUTSIDE_SECTION));
            }
            let object = ElfObject {
                address,
                size,
                big_endian: big,
                machine,
            };
            if found.replace(object).is_some_and(|prior| prior != object) {
                return Err(elf_fault(sh, CONFLICT));
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Independent ELF32 layout with .data, a string table and two object entries.
    /// No production symbol writer is involved.
    fn example() -> Vec<u8> {
        let mut b = vec![0; 289];
        b[..7].copy_from_slice(b"\x7fELF\x01\x01\x01");
        fn half(b: &mut [u8], at: usize, n: u16) {
            b[at..at + 2].copy_from_slice(&n.to_le_bytes())
        }
        fn word(b: &mut [u8], at: usize, n: u32) {
            b[at..at + 4].copy_from_slice(&n.to_le_bytes())
        }
        half(&mut b, 16, 2);
        half(&mut b, 18, 40);
        word(&mut b, 20, 1);
        word(&mut b, 32, 52);
        half(&mut b, 40, 52);
        half(&mut b, 46, 40);
        half(&mut b, 48, 4);
        // Section one is allocated at 0x2000, sixteen bytes long.
        word(&mut b, 96, 1);
        word(&mut b, 100, 2);
        word(&mut b, 104, 0x2000);
        word(&mut b, 108, 212);
        word(&mut b, 112, 16);
        word(&mut b, 136, 3);
        word(&mut b, 148, 228);
        word(&mut b, 152, 13);
        word(&mut b, 176, 2);
        word(&mut b, 188, 241);
        word(&mut b, 192, 48);
        word(&mut b, 196, 2);
        word(&mut b, 208, 16);
        b[228..241].copy_from_slice(b"\0state\0other\0");
        for (at, name, addr) in [(257, 1, 0x2004), (273, 7, 0x2008)] {
            word(&mut b, at, name);
            word(&mut b, at + 4, addr);
            word(&mut b, at + 8, 4);
            b[at + 12] = 0x11;
            half(&mut b, at + 14, 1);
        }
        b
    }
    #[test]
    fn a_big_endian_elf64_object_uses_its_own_section_widths_and_info_offset() {
        let bytes = include_bytes!("../../../../fixtures/s5/debugger/state-be64.elf");
        assert_eq!(
            elf_object(bytes, "state").unwrap(),
            Some(ElfObject {
                address: 0x1000,
                size: 2,
                big_endian: true,
                machine: 40
            })
        );
        assert_eq!(elf_object(bytes, "missing").unwrap(), None);
    }
    #[test]
    fn only_a_single_allocated_object_within_the_declared_image_has_an_address() {
        let b = example();
        assert_eq!(
            elf_object(&b, "state").unwrap(),
            Some(ElfObject {
                address: 0x2004,
                size: 4,
                big_endian: false,
                machine: 40
            })
        );
        assert_eq!(elf_object(&b, "absent").unwrap(), None);
        let mut duplicate = b.clone();
        duplicate[273] = 1;
        assert!(elf_object(&duplicate, "state").is_err());
        let mut outside = b.clone();
        outside[261..265].copy_from_slice(&0x2010u32.to_le_bytes());
        assert!(elf_object(&outside, "state").is_err());
        let mut relative = b.clone();
        relative[16] = 1;
        assert!(elf_object(&relative, "state").is_err());
        for end in [0, 51, 211, 240, 288] {
            assert!(elf_object(&b[..end], "state").is_err());
        }
        let mut local = b.clone();
        local[269] = 1;
        assert_eq!(elf_object(&local, "state").unwrap(), None);
        let mut undef = b;
        undef[271] = 0;
        assert_eq!(elf_object(&undef, "state").unwrap(), None);
    }
}
