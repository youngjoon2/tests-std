//! File kinds and version spelling, owned by the machine store's JSON schema, not hbs_wire.

pub const FORMAT_REVISION: u32 = 1;
pub const VERSION_MEMBER: &str = "store_revision";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Trust,
    Conformance,
    Permits,
    Locks,
    Energize,
}

impl FileKind {
    pub const ALL: [Self; 5] = [
        Self::Trust,
        Self::Conformance,
        Self::Permits,
        Self::Locks,
        Self::Energize,
    ];

    pub const fn filename(self) -> &'static str {
        match self {
            Self::Trust => "trust.json",
            Self::Conformance => "conformance.json",
            Self::Permits => "permits.json",
            Self::Locks => "locks.json",
            Self::Energize => "energize.json",
        }
    }
}
