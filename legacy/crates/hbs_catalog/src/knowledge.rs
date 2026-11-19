//! Evidence is supplied explicitly; this module cannot verify an installation.

use std::{borrow::Cow, fmt};

/// A register row ID, not a wire key or proof that the row exists or is verified.
/// Accepts exactly `HC-` followed by at least three ASCII digits, without a
/// numeric limit, trimming, case folding, or removal of leading zeroes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ContractId(Cow<'static, str>);

impl ContractId {
    /// Registered assumption in assumed-contract.md §14.1. Borrow the literal
    /// so producing each search result needs no allocation for this fixed ID.
    pub(crate) const ASCII_MATCHING: Self = Self(Cow::Borrowed("HC-188"));

    /// Validate only the spelling. The caller is responsible for selecting
    /// register rows and their status (assumed-contract.md §16–17).
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidContractId> {
        let value = value.into();
        if let Some(digits) = value.strip_prefix("HC-")
            && digits.len() >= 3
            && digits.bytes().all(|byte| byte.is_ascii_digit())
        {
            Ok(Self(Cow::Owned(value)))
        } else {
            Err(InvalidContractId { value })
        }
    }

    /// The exact supplied ID, including leading zeroes.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A rejected ID. The original input remains available for reporting errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidContractId {
    value: String,
}

impl InvalidContractId {
    pub fn as_str(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for InvalidContractId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid contract ID {:?}: expected HC- followed by at least three ASCII digits",
            self.value
        )
    }
}

impl std::error::Error for InvalidContractId {}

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

    pub fn contracts(&self) -> impl Iterator<Item = &ContractId> {
        std::iter::once(&self.first).chain(self.additional.iter())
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
