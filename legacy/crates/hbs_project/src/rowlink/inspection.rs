use super::*;
use hbs_hilbench::{
    InspectDiagnostic, InspectOutcome, InspectResponse, Inspection, SourceLocatorData,
};

pub struct InspectionLinkRequest {
    /// Saved bytes captured when this inspection was requested, not current editor bytes.
    pub saved_bytes: Arc<[u8]>,
    pub response: InspectResponse,
    pub availability: Option<SourceLocatorAvailability>,
    pub current: Option<Arc<Document>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectionLinkStatus {
    Read,
    ResponseFailed,
    ResponseMissing,
}

#[derive(Clone, Debug)]
pub struct InspectionLinks {
    pub original: InspectResponse,
    /// Use this outcome: P4 validation may reject the original legacy outcome.
    pub outcome: InspectOutcome,
    pub locator: Option<SourceLocatorData>,
    pub status: InspectionLinkStatus,
    /// One per diagnostic when status=Read, otherwise empty (error is in outcome).
    pub links: Vec<RowLink>,
    pub source: LinkSource,
    pub route: LinkRoute,
    pub availability: Option<SourceLocatorAvailability>,
    pub hash: HashStatus,
    pub contracts: Vec<LinkContract>,
}

impl InspectionLinks {
    pub fn integration_notice(&self) -> &'static str {
        INTEGRATION_NOTICE
    }
}

pub fn link_inspection(
    executor: &BackgroundExecutor,
    request: InspectionLinkRequest,
) -> Task<InspectionLinks> {
    executor.spawn(async move { compute(request) })
}

pub(super) fn compute(request: InspectionLinkRequest) -> InspectionLinks {
    let InspectionLinkRequest {
        saved_bytes,
        response,
        availability,
        current,
    } = request;
    let route = LinkRoute::choose(availability.as_ref(), SourceLocatorPlace::Inspect);
    let source = LinkSource::prepare(saved_bytes, current, &route);
    let mut contracts = source_contracts(&route, availability.as_ref());
    add_contracts(&mut contracts, response.contracts);
    let (outcome, locator) = match (&response.response, &availability) {
        (Some(message), Some(availability)) => {
            let read = availability.read_inspection(message);
            add_contracts(&mut contracts, &read.contracts);
            (read.outcome, read.source)
        }
        (Some(message), None) => (Inspection::decode(message), None),
        (None, _) => (response.outcome.clone(), None),
    };
    let hash = if matches!(route, LinkRoute::SourceLocator) {
        compare_hash(
            &source,
            locator
                .as_ref()
                .and_then(|locator| locator.script_sha256.as_ref()),
        )
    } else {
        HashStatus::NotUsed
    };
    let status = if response.response.is_none() {
        InspectionLinkStatus::ResponseMissing
    } else if matches!(outcome, InspectOutcome::Inspection(_)) {
        InspectionLinkStatus::Read
    } else {
        InspectionLinkStatus::ResponseFailed
    };
    let index = matches!(route, LinkRoute::Lookup(_)).then(|| {
        source
            .document
            .as_ref()
            .map(|document| document.lookup_index())
    });
    let mut links = Vec::new();
    if status == InspectionLinkStatus::Read
        && let InspectOutcome::Inspection(inspection) = &outcome
    {
        for (position, diagnostic) in inspection.errors.iter().enumerate() {
            links.push(match diagnostic {
                InspectDiagnostic::Text(_) => RowLink::Unlinked(Unlinked::TextDiagnostic),
                InspectDiagnostic::Location(location) => {
                    let (tc, sequence, command) = location.row_reference();
                    match &index {
                        Some(index) => link_reference(
                            index,
                            tc.zip(sequence).map(|(tc, sequence)| ExternalReference {
                                tc,
                                sequence,
                                command,
                            }),
                        ),
                        None => link_line(
                            &source,
                            &hash,
                            locator
                                .as_ref()
                                .and_then(|locator| locator.source_lines.get(position))
                                .and_then(Option::as_ref),
                            [tc, sequence, command],
                        ),
                    }
                }
            });
        }
    }
    drop(index);
    InspectionLinks {
        original: response,
        outcome,
        locator,
        status,
        links,
        source,
        route,
        availability,
        hash,
        contracts,
    }
}
