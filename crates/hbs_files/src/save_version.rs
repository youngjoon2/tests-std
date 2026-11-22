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

    #[test]
    fn version_chain_preserves_the_editor_contract_across_read_boundaries() {
        let bytes: Vec<u8> = (0..VERSION_PIECE * 2 + 17)
            .map(|at| (at % 251) as u8)
            .collect();
        let mut expected = digest(b"");
        for piece in bytes.chunks(65_536) {
            let mut input = expected.as_str().as_bytes().to_vec();
            input.extend_from_slice(piece);
            expected = digest(&input);
        }
        for width in [1, 7, 65_535, 65_536, 65_537, bytes.len()] {
            let mut chain = VersionChain::new();
            for piece in bytes.chunks(width) {
                chain.feed(piece);
            }
            assert_eq!(chain.finish(), SaveVersion(Some(expected.clone())));
        }
        assert_ne!(SaveVersion::of(b""), SaveVersion::missing());
        let mut changed = bytes.clone();
        changed[65_541] ^= 1;
        assert_ne!(SaveVersion::of(&changed), SaveVersion::of(&bytes));
        assert_ne!(
            SaveVersion::of(&bytes[..65_536]),
            SaveVersion::of(&bytes[..65_537])
        );
    }
}
