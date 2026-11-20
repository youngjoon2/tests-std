//! What a save found on disk, and how a save may treat it (contract 27; S2-CG plan 4.3 items
//! 1 and 2, OD-13).

use hbs_schema::Digest;

/// The bytes of the file that one link of a version's chain covers. A code constant (RS-5): it
/// bounds the memory a version takes, whatever the size of the file (S2-CG decisions 11).
const PIECE: usize = 64 * 1024;

/// The version of a file as a save found it: a digest of all its bytes, or "no file".
///
/// Two versions are equal when they are both "no file" or both made from the same bytes. The
/// version never holds the bytes, and a file is never named by its path, size or time here.
///
/// The digest is a chain of `hbs_files::digest` (SHA-256) over the bytes in pieces of `PIECE`
/// bytes, so that a file of any size gets its version with one piece in memory, never the
/// whole file (S2-CG decisions 11; `hbs_files` has no digest of a stream). The chain starts at
/// the digest of no bytes; each piece makes the next link, the digest of the text of the link
/// before followed by the piece. Every piece but the last is full, so two versions are equal
/// only for equal bytes, as far as SHA-256 has no collision.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DiskVersion(Option<Digest>);

impl DiskVersion {
    /// The version of a file that holds `bytes`.
    pub fn of(bytes: &[u8]) -> DiskVersion {
        let mut chain = VersionChain::new();
        chain.feed(bytes);
        chain.finish()
    }

    /// The version "no file is at the path".
    pub fn missing() -> DiskVersion {
        DiskVersion(None)
    }

    /// No file was at the path.
    pub fn is_missing(&self) -> bool {
        self.0.is_none()
    }
}

/// The version of bytes that come in parts, as a save reads a file one buffer at a time.
pub(crate) struct VersionChain {
    /// The newest link.
    link: Digest,
    /// The text of `link`, then the bytes of the piece being filled: the input of the next link.
    input: Vec<u8>,
}

impl VersionChain {
    /// A chain before any byte: its newest link is the digest of no bytes.
    pub(crate) fn new() -> VersionChain {
        let link = hbs_files::digest(b"");
        let input = Self::input_after(&link);
        VersionChain { link, input }
    }

    /// Takes the next bytes.
    pub(crate) fn feed(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            let room = PIECE - self.piece_len();
            let (now, later) = bytes.split_at(room.min(bytes.len()));
            self.input.extend_from_slice(now);
            bytes = later;
            if self.piece_len() == PIECE {
                self.close_piece();
            }
        }
    }

    /// The version of all the bytes fed.
    pub(crate) fn finish(mut self) -> DiskVersion {
        if self.piece_len() > 0 {
            self.close_piece();
        }
        DiskVersion(Some(self.link))
    }

    fn piece_len(&self) -> usize {
        self.input.len() - self.link.as_str().len()
    }

    fn close_piece(&mut self) {
        self.link = hbs_files::digest(&self.input);
        self.input = Self::input_after(&self.link);
    }

    fn input_after(link: &Digest) -> Vec<u8> {
        let mut input = Vec::with_capacity(link.as_str().len() + PIECE);
        input.extend_from_slice(link.as_str().as_bytes());
        input
    }
}

/// How `Documents::save_with` treats the file at the target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveMode {
    /// What `save` does: write only when the file still holds the bytes this service last read
    /// from or wrote to it (or no file is there).
    IfUnchanged,
    /// Write only when the file is still the version `seen`, the one the user was asked about
    /// and chose to overwrite (`덮어쓰기`). Any other version is `ChangedOnDisk` with it.
    Overwrite { seen: DiskVersion },
}

#[cfg(test)]
mod tests {
    use super::{DiskVersion, PIECE, VersionChain};

    /// `len` bytes that differ from piece to piece.
    fn bytes(len: usize) -> Vec<u8> {
        (0..len).map(|index| (index % 251) as u8).collect()
    }

    /// The version does not depend on how the bytes are cut when they are fed: one call, small
    /// parts, parts that end at or cross the piece bounds, empty parts.
    #[test]
    fn the_version_of_bytes_fed_in_parts_is_the_version_of_the_bytes() {
        let all = bytes(2 * PIECE + 17);
        let whole = DiskVersion::of(&all);
        for cut in [1, 7, PIECE - 1, PIECE, PIECE + 1, 3 * PIECE] {
            let mut chain = VersionChain::new();
            for part in all.chunks(cut) {
                chain.feed(part);
            }
            assert_eq!(chain.finish(), whole, "parts of {cut}");
        }
        let mut chain = VersionChain::new();
        chain.feed(&[]);
        chain.feed(&all);
        chain.feed(&[]);
        assert_eq!(chain.finish(), whole);
    }

    /// Bytes that differ in their length at a piece bound, or in one byte of a later piece,
    /// are other versions; no bytes are a version and not "no file".
    #[test]
    fn bytes_that_differ_at_the_piece_bounds_are_other_versions() {
        let full = bytes(PIECE);
        let one_more = bytes(PIECE + 1);
        let two = bytes(2 * PIECE);
        assert_ne!(DiskVersion::of(&full), DiskVersion::of(&one_more));
        assert_ne!(DiskVersion::of(&full), DiskVersion::of(&two));
        assert_ne!(DiskVersion::of(&full[..PIECE - 1]), DiskVersion::of(&full));
        let mut changed = two.clone();
        changed[PIECE + 5] ^= 1;
        assert_ne!(DiskVersion::of(&two), DiskVersion::of(&changed));
        assert_ne!(DiskVersion::of(b""), DiskVersion::of(&[0]));
        assert!(!DiskVersion::of(b"").is_missing());
    }

    /// The chain as its comment defines it: no bytes are the digest of no bytes, and one short
    /// piece is the digest of that digest's text followed by the piece.
    #[test]
    fn a_version_is_the_chain_its_comment_defines() {
        let empty = hbs_files::digest(b"");
        assert_eq!(DiskVersion::of(b""), DiskVersion(Some(empty.clone())));
        let mut first = empty.as_str().as_bytes().to_vec();
        first.extend_from_slice(b"abc");
        assert_eq!(
            DiskVersion::of(b"abc"),
            DiskVersion(Some(hbs_files::digest(&first)))
        );
    }
}
