//! The editor's existing opaque disk version, moved to the owner of file saving (CX-b).
//! Chunks have fixed boundaries regardless of how the reader splits its reads.

use hbs_schema::Digest;

use crate::digest;

pub(crate) const VERSION_PIECE: usize = 64 * 1024;

/// The version of all bytes of a file, or absence. This is not an input digest.
/// The chain is the same as `hbs_workspace`'s DiskVersion (contract 27): start with the
/// digest of no bytes, then hash the preceding digest text followed by each 64 KiB piece.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SaveVersion(Option<Digest>);

impl SaveVersion {
    pub fn of(bytes: &[u8]) -> Self {
        let mut chain = VersionChain::new();
        chain.feed(bytes);
        chain.finish()
    }

    pub fn missing() -> Self {
        Self(None)
    }

    pub fn is_missing(&self) -> bool {
        self.0.is_none()
    }
}

pub(crate) struct VersionChain {
    link: Digest,
    input: Vec<u8>,
}

impl VersionChain {
    pub(crate) fn new() -> Self {
        let link = digest(b"");
        let input = Self::input_after(&link);
        Self { link, input }
    }

    pub(crate) fn feed(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            let room = VERSION_PIECE - self.piece_len();
            let (now, later) = bytes.split_at(room.min(bytes.len()));
            self.input.extend_from_slice(now);
            bytes = later;
            if self.piece_len() == VERSION_PIECE {
                self.close_piece();
            }
        }
    }

    pub(crate) fn finish(mut self) -> SaveVersion {
        if self.piece_len() > 0 {
            self.close_piece();
        }
        SaveVersion(Some(self.link))
    }

    fn piece_len(&self) -> usize {
        self.input.len() - self.link.as_str().len()
    }

    fn close_piece(&mut self) {
        self.link = digest(&self.input);
        self.input = Self::input_after(&self.link);
    }

    fn input_after(link: &Digest) -> Vec<u8> {
        let mut input = Vec::with_capacity(link.as_str().len() + VERSION_PIECE);
        input.extend_from_slice(link.as_str().as_bytes());
        input
    }
}

#[cfg(test)]
mod tests {
    use super::{SaveVersion, VERSION_PIECE, VersionChain};
    use crate::digest;

    fn bytes(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i % 251) as u8).collect()
    }

    #[test]
    fn version_chain_preserves_the_editor_contract_across_read_boundaries() {
        let bytes = bytes(VERSION_PIECE * 2 + 17);
        // An independent chain over the contract's 64 KiB pieces, including the short tail.
        let mut expected = digest(b"");
        for piece in bytes.chunks(65_536) {
            let mut input = expected.as_str().as_bytes().to_vec();
            input.extend_from_slice(piece);
            expected = digest(&input);
        }
        let whole = SaveVersion::of(&bytes);
        assert_eq!(whole, SaveVersion(Some(expected)));
        for width in [1, 7, 65_535, 65_536, 65_537, 3 * VERSION_PIECE] {
            let mut chain = VersionChain::new();
            chain.feed(&[]);
            for piece in bytes.chunks(width) {
                chain.feed(piece);
            }
            chain.feed(&[]);
            assert_eq!(chain.finish(), whole, "parts of {width}");
        }
    }

    #[test]
    fn bytes_that_differ_at_the_piece_bounds_are_other_versions() {
        let full = bytes(VERSION_PIECE);
        let one_more = bytes(VERSION_PIECE + 1);
        let two = bytes(2 * VERSION_PIECE);
        assert_ne!(SaveVersion::of(&full), SaveVersion::of(&one_more));
        assert_ne!(SaveVersion::of(&full), SaveVersion::of(&two));
        assert_ne!(
            SaveVersion::of(&full[..VERSION_PIECE - 1]),
            SaveVersion::of(&full)
        );
        let mut changed = two.clone();
        changed[VERSION_PIECE + 5] ^= 1;
        assert_ne!(SaveVersion::of(&two), SaveVersion::of(&changed));
        assert_ne!(SaveVersion::of(b""), SaveVersion::of(&[0]));
        assert_ne!(SaveVersion::of(b""), SaveVersion::missing());
        assert!(!SaveVersion::of(b"").is_missing());
    }

    #[test]
    fn a_version_is_the_chain_its_comment_defines() {
        let empty = digest(b"");
        assert_eq!(SaveVersion::of(b""), SaveVersion(Some(empty.clone())));
        let mut first = empty.as_str().as_bytes().to_vec();
        first.extend_from_slice(b"abc");
        assert_eq!(SaveVersion::of(b"abc"), SaveVersion(Some(digest(&first))));
    }
}
