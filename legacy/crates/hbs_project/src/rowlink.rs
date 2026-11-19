//! RESULT/inspection links into independently parsed recorded bytes. Entry points
//! schedule all parsing, hashing, indexing and byte comparison on the background executor.
//! No IO, navigation, verdict interpretation, or fallback between linking routes.

mod inspection;
mod results;
pub use inspection::*;
pub use results::*;

use gpui::{BackgroundExecutor, Task};
use hbs_doc::{
    Column, Document, ExternalReference, IndexedLookup, LineKind, ParseError, RowId, RowLookupIndex,
};
use hbs_hilbench::{
    Contract, ContractStatus, ScriptSha256, SourceLine, SourceLocatorAvailability,
    SourceLocatorPlace, SourceLocatorUnavailable,
};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::Arc};

const IDENTITY_COLUMNS: [Column; 3] = [Column::Tc, Column::Sequence, Column::Command];

pub const INTEGRATION_NOTICE: &str = "연동 미검증";
pub const LOOKUP_LIMITATION: &str = "hilbench가 같은 바이트를 읽었는지 확인할 수 없다(P4 없음)";

#[derive(Clone, Debug)]
pub enum LocatorUnavailable {
    CapabilitiesNotProvided,
    Reported(SourceLocatorUnavailable),
}

#[derive(Clone, Debug)]
pub enum LinkRoute {
    SourceLocator,
    Lookup(LocatorUnavailable),
}

impl LinkRoute {
    fn choose(availability: Option<&SourceLocatorAvailability>, place: SourceLocatorPlace) -> Self {
        match availability {
            None => Self::Lookup(LocatorUnavailable::CapabilitiesNotProvided),
            Some(value) => match value.at(place) {
                Ok(()) => Self::SourceLocator,
                Err(reason) => Self::Lookup(LocatorUnavailable::Reported(reason)),
            },
        }
    }

    pub fn limitation(&self) -> &'static str {
        match self {
            Self::SourceLocator => "hilbench가 해시와 줄 번호를 알렸음: 연동 미검증",
            Self::Lookup(_) => LOOKUP_LIMITATION,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrentDocument {
    NotProvided,
    SameBytes,
    DifferentBytes,
}

impl CurrentDocument {
    pub fn notice(self) -> &'static str {
        match self {
            Self::NotProvided => "지금 문서 제공 안 됨: 실행 당시 행만",
            Self::SameBytes => "제공한 지금 문서와 바이트 같음",
            Self::DifferentBytes => "지금 문서와 다름: 실행 당시 행만",
        }
    }
}

/// Owns the identity space of all returned RowIds, including partial lookup errors.
/// Current IDs belong only to the supplied current snapshot, never a later editor revision.
#[derive(Clone, Debug)]
pub struct LinkSource {
    pub bytes: Arc<[u8]>,
    pub document: Result<Arc<Document>, ParseError>,
    pub local_sha256: Option<String>,
    pub current_state: CurrentDocument,
    current: Option<Arc<Document>>,
    // Prepared once: even a wide malformed source row must not be scanned for
    // every P4 reference. Exact source strings are copied only once per source row.
    identities: Arc<HashMap<RowId, [Option<String>; 3]>>,
}

#[derive(Clone, Debug)]
pub struct LinkedRow<'a> {
    pub row: RowId,
    pub physical_line: usize,
    pub raw: &'a str,
    pub current_row: Option<RowId>,
}

impl LinkSource {
    fn prepare(bytes: Arc<[u8]>, current: Option<Arc<Document>>, route: &LinkRoute) -> Self {
        let current_state = match &current {
            None => CurrentDocument::NotProvided,
            Some(current) if current.as_bytes() == bytes.as_ref() => CurrentDocument::SameBytes,
            Some(_) => CurrentDocument::DifferentBytes,
        };
        let local_sha256 = matches!(route, LinkRoute::SourceLocator).then(|| sha256(&bytes));
        let document = Document::parse(&bytes).map(Arc::new);
        let mut identities = HashMap::new();
        if matches!(route, LinkRoute::SourceLocator)
            && let Ok(document) = &document
        {
            for row in document.rows() {
                identities.insert(
                    row.id,
                    IDENTITY_COLUMNS.map(|column| {
                        row.cell(column)
                            .and_then(|cell| cell.decoded().ok())
                            .map(str::to_owned)
                    }),
                );
            }
        }
        Self {
            bytes,
            document,
            local_sha256,
            current_state,
            current,
            identities: Arc::new(identities),
        }
    }

    pub fn row(&self, id: RowId) -> Option<LinkedRow<'_>> {
        let document = self.document.as_ref().ok()?;
        let row = document.row(id)?;
        let line = document.lines().get(row.line - 1)?;
        let current_row = if self.current_state == CurrentDocument::SameBytes {
            self.current
                .as_ref()
                .and_then(|current| current.lines().get(row.line - 1))
                .and_then(|line| match line.kind {
                    LineKind::Data(id) | LineKind::Unresolved { row: id, .. } => Some(id),
                    _ => None,
                })
        } else {
            None
        };
        Some(LinkedRow {
            row: id,
            physical_line: row.line,
            raw: document.text(line.span)?,
            current_row,
        })
    }
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashMissing {
    NotProvided,
    SummaryAbsent,
    SummaryUnavailable,
    SummaryResponseMissing,
    SummaryJobMissing,
    SummaryInvalidMessage,
    SummaryFailed,
}

#[derive(Clone, Debug)]
pub enum HashStatus {
    NotUsed,
    Same(ScriptSha256),
    Different(ScriptSha256),
    Missing(HashMissing),
}

fn compare_hash(source: &LinkSource, hash: Option<&ScriptSha256>) -> HashStatus {
    match hash {
        None => HashStatus::Missing(HashMissing::NotProvided),
        Some(hash) if source.local_sha256.as_deref() == Some(hash.as_str()) => {
            HashStatus::Same(hash.clone())
        }
        Some(hash) => HashStatus::Different(hash.clone()),
    }
}

#[derive(Clone, Debug)]
pub enum Unlinked {
    InvalidSource(ParseError),
    HashMissing(HashMissing),
    HashMismatch,
    HashNotAssessed,
    SourceLineMissing,
    InvalidSourceLine,
    SourceLineOutOfRange,
    SourceLineNotData(LineKind),
    LocationMissing,
    TextDiagnostic,
    ResultShapeErrors,
    ResultNonRow(hbs_hilbench::ResultLineKind),
}

#[derive(Clone, Debug)]
pub enum RowLink {
    Lookup(IndexedLookup),
    /// Exact by physical line, even when identity text disagrees. Both originals
    /// remain in the result/diagnostic and LinkSource::row; neither is rewritten.
    SourceLine {
        row: RowId,
        different: Vec<Column>,
        unavailable: Vec<Column>,
    },
    Unlinked(Unlinked),
}

fn link_reference(
    index: &Result<RowLookupIndex<'_>, &ParseError>,
    reference: Option<ExternalReference<'_>>,
) -> RowLink {
    match (index, reference) {
        (_, None) => RowLink::Unlinked(Unlinked::LocationMissing),
        (Err(error), _) => RowLink::Unlinked(Unlinked::InvalidSource((*error).clone())),
        (Ok(index), Some(reference)) => RowLink::Lookup(index.lookup(reference)),
    }
}

fn link_line(
    source: &LinkSource,
    hash: &HashStatus,
    line: Option<&SourceLine>,
    identity: [Option<&str>; 3],
) -> RowLink {
    match hash {
        HashStatus::Missing(reason) => return RowLink::Unlinked(Unlinked::HashMissing(*reason)),
        HashStatus::Different(_) => return RowLink::Unlinked(Unlinked::HashMismatch),
        HashStatus::NotUsed => return RowLink::Unlinked(Unlinked::HashNotAssessed),
        HashStatus::Same(_) => {}
    }
    let Some(line) = line else {
        return RowLink::Unlinked(Unlinked::SourceLineMissing);
    };
    let document = match &source.document {
        Ok(document) => document,
        Err(error) => return RowLink::Unlinked(Unlinked::InvalidSource(error.clone())),
    };
    // SourceLine retains unlimited decimal text. Overflow is outside this in-memory
    // document, never truncation, wraparound, or a new identity convention.
    let physical = line
        .as_str()
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1));
    let Some(line) = physical.and_then(|n| document.lines().get(n)) else {
        return RowLink::Unlinked(Unlinked::SourceLineOutOfRange);
    };
    let LineKind::Data(row) = line.kind else {
        return RowLink::Unlinked(Unlinked::SourceLineNotData(line.kind));
    };
    let mut different = Vec::new();
    let mut unavailable = Vec::new();
    for (position, (column, reported)) in IDENTITY_COLUMNS.into_iter().zip(identity).enumerate() {
        if let Some(reported) = reported {
            match source
                .identities
                .get(&row)
                .and_then(|values| values[position].as_deref())
            {
                Some(original) if original != reported => different.push(column),
                None => unavailable.push(column),
                _ => {}
            }
        }
    }
    RowLink::SourceLine {
        row,
        different,
        unavailable,
    }
}

#[derive(Clone, Debug)]
pub struct LinkContract {
    pub id: String,
    pub status: ContractStatus,
}

fn add_contract(evidence: &mut Vec<LinkContract>, id: &str, status: ContractStatus) {
    if let Some(existing) = evidence.iter_mut().find(|row| row.id == id) {
        if status == ContractStatus::ProposedUnverified {
            existing.status = status;
        }
    } else {
        evidence.push(LinkContract {
            id: id.to_owned(),
            status,
        });
    }
}

fn add_contracts(evidence: &mut Vec<LinkContract>, contracts: &[Contract]) {
    for contract in contracts {
        add_contract(evidence, contract.id, contract.status);
    }
}

fn source_contracts(
    route: &LinkRoute,
    availability: Option<&SourceLocatorAvailability>,
) -> Vec<LinkContract> {
    let mut contracts = Vec::new();
    add_contract(
        &mut contracts,
        "HC-123",
        ContractStatus::DocumentedUnverified,
    );
    for id in ["HC-146", "HC-147", "HC-186"] {
        add_contract(&mut contracts, id, ContractStatus::AssumedUnverified);
    }
    if matches!(route, LinkRoute::Lookup(_)) {
        for id in hbs_doc::ROW_LOOKUP_ASSUMPTIONS {
            add_contract(&mut contracts, id, ContractStatus::AssumedUnverified);
        }
    }
    if let Some(availability) = availability {
        add_contracts(&mut contracts, &availability.contracts());
    }
    contracts
}

#[cfg(test)]
mod tests;
