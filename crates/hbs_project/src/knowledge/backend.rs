use super::{KnowledgeFailure, KnowledgeSource, LoadedKnowledge};
use hbs_hilbench::{Error, KnowledgeSnapshot, Query, Reply, Request, Surrogate};
use std::{future::Future, pin::Pin, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeQuery {
    Capabilities,
    Catalog,
    KbStatus,
}
impl KnowledgeQuery {
    pub const ALL: [Self; 3] = [Self::Capabilities, Self::Catalog, Self::KbStatus];
    pub fn label(self) -> &'static str {
        match self {
            Self::Capabilities => "capabilities",
            Self::Catalog => "catalog",
            Self::KbStatus => "KB status",
        }
    }
    fn query(self) -> Query {
        match self {
            Self::Capabilities => Query::Capabilities,
            Self::Catalog => Query::Catalog,
            Self::KbStatus => Query::KbStatus,
        }
    }
    /// Process-free adapter. All interpretation remains Query::finish in the
    /// hilbench boundary; this model never interprets JSON keys or tool names.
    pub fn decode(
        self,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        exit_code: Option<i64>,
    ) -> Result<QueryResponse, Error> {
        self.query()
            .finish(Ok(hbs_rpc::Output {
                stdout,
                stderr,
                exit: hbs_rpc::Exit { code: exit_code },
            }))
            .map(QueryResponse)
    }
}

pub struct QueryResponse(Reply);
pub type QueryFuture = Pin<Box<dyn Future<Output = Result<QueryResponse, Error>> + Send>>;
pub trait KnowledgeBackend: Send + Sync + 'static {
    /// Called and polled on the background executor, once per sequential query.
    fn query(&self, source: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture;

    /// Same serialized lane as the supply queries. Existing injected backends
    /// remain process-free unless they explicitly implement card requests.
    fn card(&self, _source: KnowledgeSource, _query: super::CardQuery) -> super::CardFuture {
        Box::pin(async { Err(super::CardFailure::BackendUnsupported) })
    }
}
pub(super) struct Installed;
impl KnowledgeBackend for Installed {
    fn query(&self, source: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture {
        Box::pin(async move {
            Request::new(Some(source.executable), source.root, query.query())?
                .execute()
                .await
                .map(QueryResponse)
        })
    }

    fn card(&self, source: KnowledgeSource, query: super::CardQuery) -> super::CardFuture {
        Box::pin(async move {
            let reply = Request::new(Some(source.executable), source.root, query.query())
                .map_err(super::CardFailure::from)?
                .execute()
                .await;
            query.finish_reply(reply)
        })
    }
}

fn failure(source: &KnowledgeSource, query: KnowledgeQuery, error: Error) -> KnowledgeFailure {
    let mut description = error.to_string();
    for (label, excerpt) in [
        ("stdout", &error.diagnostics.stdout),
        ("stderr", &error.diagnostics.stderr),
    ] {
        description.push_str(&format!("\n{label}: "));
        match excerpt {
            None => description.push_str("제공 안 됨"),
            Some(excerpt) => {
                match std::str::from_utf8(&excerpt.bytes) {
                    Ok(text) => description.push_str(text),
                    Err(_) => description.push_str(&format!("{:02x?}", excerpt.bytes)),
                }
                if excerpt.truncated {
                    description.push_str(" [발췌 잘림]");
                }
            }
        }
    }
    KnowledgeFailure {
        source: source.clone(),
        query,
        error: Some(Arc::new(error)),
        description,
    }
}

pub(super) async fn load(
    backend: Arc<dyn KnowledgeBackend>,
    source: KnowledgeSource,
) -> Result<Arc<LoadedKnowledge>, KnowledgeFailure> {
    let mut capabilities = None;
    let mut catalog = None;
    let mut kb_status = None;
    let mut contracts = Vec::new();
    for query in KnowledgeQuery::ALL {
        contracts.extend_from_slice(query.query().contracts());
        let reply = backend
            .query(source.clone(), query)
            .await
            .map_err(|error| failure(&source, query, error))?;
        match (query, reply.0) {
            (KnowledgeQuery::Capabilities, Reply::Capabilities(value)) => {
                capabilities = Some(value)
            }
            (KnowledgeQuery::Catalog, Reply::Catalog(value)) => catalog = Some(value),
            (KnowledgeQuery::KbStatus, Reply::KbStatus(value)) => kb_status = Some(value),
            _ => {
                return Err(KnowledgeFailure {
                    source,
                    query,
                    error: None,
                    description: "조회 백엔드가 다른 종류의 응답을 반환함".into(),
                });
            }
        }
    }
    let (Some(capabilities), Some(catalog), Some(kb_status)) = (capabilities, catalog, kb_status)
    else {
        return Err(KnowledgeFailure {
            source,
            query: KnowledgeQuery::KbStatus,
            error: None,
            description: "세 조회의 성공 응답이 모두 제공되지 않음".into(),
        });
    };
    let surrogate = match &capabilities.surrogate {
        Surrogate::Declared { scenario } => Some(scenario.clone()),
        Surrogate::NotDeclared => None,
    };
    let snapshot = Arc::new(
        KnowledgeSnapshot::new(capabilities, catalog, kb_status)
            .map_err(|error| failure(&source, KnowledgeQuery::Catalog, error))?,
    );
    let catalog = Arc::new(snapshot.catalog().clone());
    Ok(Arc::new(LoadedKnowledge {
        source,
        catalog,
        snapshot,
        surrogate,
        contracts,
    }))
}
