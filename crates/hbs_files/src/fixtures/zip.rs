//! Zip bytes made by hand for the tests of a pack archive (ADR 0060): the records of the zip
//! format (PKWARE APPNOTE 4.3), written field by field, and DEFLATE streams written bit by bit
//! (RFC 1951: stored blocks and the fixed Huffman code). Nothing here reads a zip or calls the
//! archive reader; the CRC-32 is this module's own.

/// One entry as it is written: every field of its records is a value here, so a test can write
/// any combination the reader must refuse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZipEntry {
    pub name: Vec<u8>,
    /// The bytes after the local record: stored bytes or a DEFLATE stream.
    pub data: Vec<u8>,
    pub method: u16,
    pub flags: u16,
    pub crc: u32,
    /// The declared size of the content.
    pub size: u32,
    /// The high byte is the system that made the entry (3 is Unix, 0 is MS-DOS).
    pub made_by: u16,
    pub external: u32,
    /// Sizes and CRC after the data in a descriptor with its signature (flag bit 3), zero in the
    /// local record.
    pub descriptor: bool,
    /// The extra field of the central record, and of the local record.
    pub extra: Vec<u8>,
    pub local_extra: Vec<u8>,
}

impl ZipEntry {
    /// A stored file.
    pub fn stored(name: &str, content: &[u8]) -> Self {
        Self::file(name, content, 0, content.to_vec())
    }
    /// A DEFLATE file of stored blocks (BTYPE 00), at most 65535 bytes of content.
    pub fn deflated(name: &str, content: &[u8]) -> Self {
        Self::file(name, content, 8, stored_blocks(content))
    }
    /// A DEFLATE file in one block of the fixed Huffman code (BTYPE 01), literals only.
    pub fn fixed(name: &str, content: &[u8]) -> Self {
        Self::file(name, content, 8, fixed_literals(content))
    }
    /// A folder entry: the name ends with `/`, no data.
    pub fn folder(name: &str) -> Self {
        Self {
            name: name.as_bytes().to_vec(),
            data: Vec::new(),
            method: 0,
            flags: 0,
            crc: 0,
            size: 0,
            made_by: 20,
            external: 0x10,
            descriptor: false,
            extra: Vec::new(),
            local_extra: Vec::new(),
        }
    }
    fn file(name: &str, content: &[u8], method: u16, data: Vec<u8>) -> Self {
        Self {
            name: name.as_bytes().to_vec(),
            data,
            method,
            flags: 0,
            crc: crc32(content),
            size: content.len() as u32,
            made_by: 20,
            external: 0x20,
            descriptor: false,
            extra: Vec::new(),
            local_extra: Vec::new(),
        }
    }
}

/// The archive of `entries`: their local records and data in order, the central directory, and
/// the end record without a comment.
pub fn zip(entries: &[ZipEntry]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut offsets = Vec::new();
    for e in entries {
        offsets.push(out.len() as u32);
        let flags = e.flags | if e.descriptor { 0x0008 } else { 0 };
        put32(&mut out, 0x0403_4b50);
        put16(&mut out, 20);
        put16(&mut out, flags);
        put16(&mut out, e.method);
        put16(&mut out, 0);
        put16(&mut out, 0x0021);
        let (crc, compressed, size) = if e.descriptor {
            (0, 0, 0)
        } else {
            (e.crc, e.data.len() as u32, e.size)
        };
        put32(&mut out, crc);
        put32(&mut out, compressed);
        put32(&mut out, size);
        put16(&mut out, e.name.len() as u16);
        put16(&mut out, e.local_extra.len() as u16);
        out.extend_from_slice(&e.name);
        out.extend_from_slice(&e.local_extra);
        out.extend_from_slice(&e.data);
        if e.descriptor {
            put32(&mut out, 0x0807_4b50);
            put32(&mut out, e.crc);
            put32(&mut out, e.data.len() as u32);
            put32(&mut out, e.size);
        }
    }
    central(&mut out, entries, &offsets);
    out
}

/// The central directory of `entries` with the local offsets `offsets`, and the end record.
/// A test that needs records out of their place (overlap, gap) writes the local part itself
/// and calls this.
pub fn central(out: &mut Vec<u8>, entries: &[ZipEntry], offsets: &[u32]) {
    let start = out.len() as u32;
    for (e, offset) in entries.iter().zip(offsets) {
        let flags = e.flags | if e.descriptor { 0x0008 } else { 0 };
        put32(out, 0x0201_4b50);
        put16(out, e.made_by);
        put16(out, 20);
        put16(out, flags);
        put16(out, e.method);
        put16(out, 0);
        put16(out, 0x0021);
        put32(out, e.crc);
        put32(out, e.data.len() as u32);
        put32(out, e.size);
        put16(out, e.name.len() as u16);
        put16(out, e.extra.len() as u16);
        put16(out, 0);
        put16(out, 0);
        put16(out, 0);
        put32(out, e.external);
        put32(out, *offset);
        out.extend_from_slice(&e.name);
        out.extend_from_slice(&e.extra);
    }
    let size = out.len() as u32 - start;
    put32(out, 0x0605_4b50);
    put16(out, 0);
    put16(out, 0);
    put16(out, entries.len() as u16);
    put16(out, entries.len() as u16);
    put32(out, size);
    put32(out, start);
    put16(out, 0);
}

/// CRC-32 of zip, bit by bit (no table), so that it shares nothing with the reader's.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for b in bytes {
        c ^= u32::from(*b);
        for _ in 0..8 {
            c = if c & 1 == 1 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// A DEFLATE stream of stored blocks: one final block, or none but the final one when empty.
fn stored_blocks(content: &[u8]) -> Vec<u8> {
    let len = content.len() as u16;
    let mut out = vec![0x01];
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&(!len).to_le_bytes());
    out.extend_from_slice(content);
    out
}

/// Bits of a DEFLATE stream, least significant bit of each byte first.
struct Bits {
    out: Vec<u8>,
    used: u32,
}

impl Bits {
    fn new() -> Self {
        Self {
            out: Vec::new(),
            used: 0,
        }
    }
    /// `count` bits of `value`, its least significant bit first (header fields).
    fn value(&mut self, value: u32, count: u32) {
        for i in 0..count {
            self.bit((value >> i) & 1);
        }
    }
    /// A Huffman code of `count` bits, its most significant bit first (RFC 1951 3.1.1).
    fn code(&mut self, code: u32, count: u32) {
        for i in (0..count).rev() {
            self.bit((code >> i) & 1);
        }
    }
    fn bit(&mut self, bit: u32) {
        if self.used.is_multiple_of(8) {
            self.out.push(0);
        }
        if bit == 1
            && let Some(last) = self.out.last_mut()
        {
            *last |= 1 << (self.used % 8);
        }
        self.used += 1;
    }
}

/// The fixed code of a literal (RFC 1951 3.2.6).
fn literal(bits: &mut Bits, byte: u8) {
    if byte < 144 {
        bits.code(0x30 + u32::from(byte), 8);
    } else {
        bits.code(0x190 + u32::from(byte) - 144, 9);
    }
}

fn fixed_literals(content: &[u8]) -> Vec<u8> {
    let mut bits = Bits::new();
    bits.value(1, 1);
    bits.value(1, 2);
    for b in content {
        literal(&mut bits, *b);
    }
    bits.code(0, 7);
    bits.out
}

/// A DEFLATE stream of the fixed code that gives `1 + 258 * runs` bytes `a` from about
/// `runs + 2` bytes: the literal `a`, then `runs` copies of length 258 (code 285) at distance 1
/// (distance code 0). The content of [`bomb_content`].
pub fn bomb(runs: usize) -> Vec<u8> {
    let mut bits = Bits::new();
    bits.value(1, 1);
    bits.value(1, 2);
    literal(&mut bits, b'a');
    for _ in 0..runs {
        bits.code(0xC5, 8);
        bits.code(0, 5);
    }
    bits.code(0, 7);
    bits.out
}

/// What [`bomb`] gives.
pub fn bomb_content(runs: usize) -> Vec<u8> {
    vec![b'a'; 1 + 258 * runs]
}

fn put16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// The manifest of a pack `example` 1.0.0 that lists `files` after itself.
pub fn manifest(files: &[&str]) -> Vec<u8> {
    let mut listed = String::from("\"pack.toml\"");
    for f in files {
        listed.push_str(&format!(", \"{f}\""));
    }
    format!(
        "id = \"example\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [{listed}]\n"
    )
    .into_bytes()
}
