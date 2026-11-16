//! Evidence is supplied explicitly; this module cannot verify an installation.

/// Contract references relevant to this interface. These are not wire keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContractId {
    Hc007,
    Hc008,
    Hc009,
    Hc010,
    Hc011,
    Hc012,
    Hc154,
    Hc157,
    Hc158,
    Hc159,
    Hc160,
    Hc161,
    Hc162,
    /// ASCII-only case folding: T008 manager decision, pending register entry.
    Hc188,
}

impl ContractId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hc007 => "HC-007",
            Self::Hc008 => "HC-008",
            Self::Hc009 => "HC-009",
            Self::Hc010 => "HC-010",
            Self::Hc011 => "HC-011",
            Self::Hc012 => "HC-012",
            Self::Hc154 => "HC-154",
            Self::Hc157 => "HC-157",
            Self::Hc158 => "HC-158",
            Self::Hc159 => "HC-159",
            Self::Hc160 => "HC-160",
            Self::Hc161 => "HC-161",
            Self::Hc162 => "HC-162",
            Self::Hc188 => "HC-188",
        }
    }
}

/// At least one unverified contract. Additional references retain caller order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnverifiedBasis {
    first: ContractId,
    additional: Vec<ContractId>,
}

impl UnverifiedBasis {
    pub fn new(first: ContractId, additional: Vec<ContractId>) -> Self {
        Self { first, additional }
    }

    pub fn contracts(&self) -> impl Iterator<Item = ContractId> + '_ {
        std::iter::once(self.first).chain(self.additional.iter().copied())
    }
}

/// Verification status of a supplied value, not its presence or completeness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// Caller has verification evidence per assumed-contract.md §16.
    Confirmed,
    /// Display "연동 미검증"; documentation and assumptions are both unverified.
    Unverified(UnverifiedBasis),
}

impl Evidence {
    pub fn unverified(contract: ContractId) -> Self {
        Self::Unverified(UnverifiedBasis::new(contract, Vec::new()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeStatus {
    Known,
    NotProvided,
    Unverified,
}

/// A provided empty list/string is different from absent information (FB-5).
/// There is no implicit conversion from absence to a value or from unverified
/// evidence to confirmed evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Knowledge<T> {
    NotProvided,
    Provided { value: T, evidence: Evidence },
}

impl<T> Knowledge<T> {
    pub fn known(value: T) -> Self {
        Self::Provided {
            value,
            evidence: Evidence::Confirmed,
        }
    }

    pub fn unverified(value: T, contract: ContractId) -> Self {
        Self::Provided {
            value,
            evidence: Evidence::unverified(contract),
        }
    }

    pub fn status(&self) -> KnowledgeStatus {
        match self {
            Self::NotProvided => KnowledgeStatus::NotProvided,
            Self::Provided {
                evidence: Evidence::Confirmed,
                ..
            } => KnowledgeStatus::Known,
            Self::Provided {
                evidence: Evidence::Unverified(_),
                ..
            } => KnowledgeStatus::Unverified,
        }
    }

    /// Read the supplied value, including unverified values. Inspect `status`
    /// and `evidence` before presenting or deriving facts from it.
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::NotProvided => None,
            Self::Provided { value, .. } => Some(value),
        }
    }

    pub fn evidence(&self) -> Option<&Evidence> {
        match self {
            Self::NotProvided => None,
            Self::Provided { evidence, .. } => Some(evidence),
        }
    }
}
