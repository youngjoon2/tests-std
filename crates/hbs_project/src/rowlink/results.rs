use super::*;
use crate::run::{ResultState, RunRecord};
use hbs_hilbench::{
    ResultFile, ResultHeader, ResultLineProblem, ResultPart, SourceLocatorRead, SummaryOutcome,
};
use hbs_rpc::Message;

pub struct ResultLinkRequest {
    pub result_bytes: Arc<[u8]>,
    pub run: Arc<RunRecord>,
    /// Must describe the executable which supplied this run's responses.
    pub availability: Option<SourceLocatorAvailability>,
    pub current: Option<Arc<Document>>,
}

#[derive(Clone, Debug)]
pub enum SummaryReadError {
    Missing(HashMissing),
    InvalidMessage(hbs_rpc::Error),
}

#[derive(Clone, Debug)]
pub struct ResultLinks {
    /// Caller associates these RESULT bytes with this run; Studio has not verified it.
    pub run: Arc<RunRecord>,
    pub file: ResultFile,
    /// Same length/order as file.parts. BOM/undecoded parts have None; every line
    /// has a link or explicit non-link reason. Original problems stay in file.
    pub links: Vec<Option<RowLink>>,
    pub source: LinkSource,
    pub route: LinkRoute,
    pub availability: Option<SourceLocatorAvailability>,
    pub hash: HashStatus,
    pub summary: Option<Result<SourceLocatorRead<SummaryOutcome>, SummaryReadError>>,
    pub contracts: Vec<LinkContract>,
}

impl ResultLinks {
    pub fn association_notice(&self) -> &'static str {
        "호출자가 이 RESULT를 이 실행의 것으로 제공함: 동일 실행 여부 확인 안 됨"
    }
    pub fn integration_notice(&self) -> &'static str {
        INTEGRATION_NOTICE
    }
}

pub fn link_results(
    executor: &BackgroundExecutor,
    request: ResultLinkRequest,
) -> Task<Result<ResultLinks, hbs_catalog::InvalidContractId>> {
    executor.spawn(async move { compute(request) })
}

fn read_summary(
    run: &RunRecord,
    availability: &SourceLocatorAvailability,
) -> Result<SourceLocatorRead<SummaryOutcome>, SummaryReadError> {
    let Some(raw) = &run.summary_evidence.response else {
        let reason = match &run.result {
            ResultState::BeforeSummary | ResultState::Requested | ResultState::PreviousAttempt => {
                HashMissing::SummaryAbsent
            }
            ResultState::Unavailable(_) => HashMissing::SummaryUnavailable,
            ResultState::Received(outcome) => match outcome.as_ref() {
                SummaryOutcome::Summary(_) => HashMissing::SummaryResponseMissing,
                _ => HashMissing::SummaryFailed,
            },
        };
        return Err(SummaryReadError::Missing(reason));
    };
    let message = Message::parse(raw.as_bytes()).map_err(SummaryReadError::InvalidMessage)?;
    let job = run
        .snapshot
        .as_ref()
        .ok_or(SummaryReadError::Missing(HashMissing::SummaryJobMissing))?;
    Ok(availability.read_summary(&message, job))
}

pub(super) fn compute(
    request: ResultLinkRequest,
) -> Result<ResultLinks, hbs_catalog::InvalidContractId> {
    let ResultLinkRequest {
        result_bytes,
        run,
        availability,
        current,
    } = request;
    let route = LinkRoute::choose(availability.as_ref(), SourceLocatorPlace::Results);
    let header = availability
        .as_ref()
        .map(ResultHeader::from_availability)
        .unwrap_or(ResultHeader::Original);
    let file = ResultFile::parse(&result_bytes, header)?;
    let source = LinkSource::prepare(run.source.bytes.clone(), current, &route);
    let mut contracts = source_contracts(&route, availability.as_ref());
    add_contract(
        &mut contracts,
        "HC-122",
        ContractStatus::DocumentedUnverified,
    );
    add_contract(&mut contracts, "HC-177", ContractStatus::AssumedUnverified);
    for contract in file.evidence.contracts.iter() {
        add_contract(&mut contracts, contract.id.as_str(), contract.status);
    }
    let summary = availability
        .as_ref()
        .filter(|_| matches!(route, LinkRoute::SourceLocator))
        .map(|availability| read_summary(&run, availability));
    let hash = match &summary {
        None => HashStatus::NotUsed,
        Some(Err(SummaryReadError::Missing(reason))) => HashStatus::Missing(*reason),
        Some(Err(SummaryReadError::InvalidMessage(_))) => {
            HashStatus::Missing(HashMissing::SummaryInvalidMessage)
        }
        Some(Ok(read)) => {
            add_contracts(&mut contracts, &read.contracts);
            match &read.outcome {
                SummaryOutcome::Summary(_) => compare_hash(
                    &source,
                    read.source
                        .as_ref()
                        .and_then(|source| source.script_sha256.as_ref()),
                ),
                _ => HashStatus::Missing(HashMissing::SummaryFailed),
            }
        }
    };
    // Build once, only on the lookup route. Never attempt lookup after P4 failure.
    let index = matches!(route, LinkRoute::Lookup(_)).then(|| {
        source
            .document
            .as_ref()
            .map(|document| document.lookup_index())
    });
    let links = file
        .parts
        .iter()
        .map(|part| {
            let ResultPart::Line(line) = part else {
                return None;
            };
            let Some(values) = line.values() else {
                return Some(RowLink::Unlinked(Unlinked::ResultNonRow(line.kind)));
            };
            if !file.shape_errors.is_empty() {
                return Some(RowLink::Unlinked(Unlinked::ResultShapeErrors));
            }
            Some(match &index {
                Some(index) => link_reference(
                    index,
                    Some(ExternalReference {
                        tc: values.tc,
                        sequence: values.sequence,
                        command: Some(values.command),
                    }),
                ),
                None if matches!(hash, HashStatus::Same(_))
                    && line.problems.iter().any(|problem| {
                        matches!(problem, ResultLineProblem::InvalidSourceLine { .. })
                    }) =>
                {
                    RowLink::Unlinked(Unlinked::InvalidSourceLine)
                }
                None => link_line(
                    &source,
                    &hash,
                    line.source_line.as_ref(),
                    [Some(values.tc), Some(values.sequence), Some(values.command)],
                ),
            })
        })
        .collect();
    drop(index);
    Ok(ResultLinks {
        run,
        file,
        links,
        source,
        route,
        availability,
        hash,
        summary,
        contracts,
    })
}
