//! The identity state of an opened device: the identity clues the bench declares for it
//! (`expect`) held against what its open reply reported (contract change S3-CB; design 4,
//! lifecycle 5; TYP-9). The engine calls this rule (contract 32a); it also decides what each
//! state means for arming. The record spelling of the states is contract 53's.
//!
//! The comparison is fail-closed: only a report that carries every declared key once, with
//! exactly the declared bytes, is a match.

use hbs_schema::Name;

/// What the open reply of a device reported about its identity, as the caller (contract 32a)
/// gives it. The texts are kept as received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportedIdentity {
    /// The driver declares that it has no identity query (`identify = "none"`): nothing was
    /// asked.
    NoQuery,
    /// The reply carried no identity.
    Absent,
    /// The reply carried an identity the caller could not read as key and text pairs; `raw`
    /// is its original text.
    Unreadable { raw: String },
    /// The key and text pairs the reply reported, in the reported order.
    Fields(Vec<(String, String)>),
}

/// The identity state of one device (design 4: "일치 / 선언 없음 / 확인할 수 없음 /
/// 불일치").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdentityState {
    /// Every declared key is reported once with the declared text, byte for byte.
    Matched,
    /// The bench declares no `expect` for the device: nothing was held against a report. This
    /// is not a match.
    NotDeclared,
    /// The bench declares `expect` but the driver has no identity query.
    Unverifiable,
    /// The bench declares `expect` and the report does not show it; one gap per declared key
    /// that is not matched, in the order of `expect`.
    Mismatched { gaps: Vec<IdentityGap> },
}

/// Why one declared key of `expect` is not matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdentityGap {
    /// The report does not carry the key, or no report could be read.
    Missing { key: Name, expected: String },
    /// The report carries the key more than once: no one of them is picked.
    Repeated {
        key: Name,
        expected: String,
        reported: Vec<String>,
    },
    /// The reported text differs from the declared one in some byte (letter case and spaces
    /// count).
    Differs {
        key: Name,
        expected: String,
        reported: String,
    },
}

/// The identity state of a device whose bench declares `expect` (`Device::expect`) and whose
/// open reply reported `reported` (`hbs_bench.md` 31.3). Keys and texts are compared as bytes;
/// a reported key the bench does not declare is not looked at.
pub fn identity_state(expect: &[(Name, String)], reported: &ReportedIdentity) -> IdentityState {
    if expect.is_empty() {
        return IdentityState::NotDeclared;
    }
    let fields: &[(String, String)] = match reported {
        ReportedIdentity::NoQuery => return IdentityState::Unverifiable,
        ReportedIdentity::Absent | ReportedIdentity::Unreadable { .. } => &[],
        ReportedIdentity::Fields(fields) => fields,
    };
    let gaps: Vec<IdentityGap> = expect
        .iter()
        .filter_map(|(key, expected)| gap(fields, key, expected))
        .collect();
    if gaps.is_empty() {
        IdentityState::Matched
    } else {
        IdentityState::Mismatched { gaps }
    }
}

/// The gap of one declared key against the reported fields, or `None` when it is matched.
fn gap(fields: &[(String, String)], key: &Name, expected: &str) -> Option<IdentityGap> {
    let reported: Vec<&String> = fields
        .iter()
        .filter(|(reported, _)| reported.as_str() == key.as_str())
        .map(|(_, text)| text)
        .collect();
    match reported.as_slice() {
        [] => Some(IdentityGap::Missing {
            key: key.clone(),
            expected: expected.to_owned(),
        }),
        [one] if one.as_str() == expected => None,
        [one] => Some(IdentityGap::Differs {
            key: key.clone(),
            expected: expected.to_owned(),
            reported: (*one).clone(),
        }),
        _ => Some(IdentityGap::Repeated {
            key: key.clone(),
            expected: expected.to_owned(),
            reported: reported.into_iter().cloned().collect(),
        }),
    }
}
