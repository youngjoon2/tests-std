use hbs_catalog::{Catalog, Command, Evidence, KbCard, Knowledge, Versions};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Query {
    Capabilities,
    Catalog,
    KbStatus,
    KbSearch {
        query: String,
        kind: String,
        /// Caller spelling is passed as one argv element, without numeric coercion.
        top_k: String,
    },
    KbGet {
        id: KbId,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KbId {
    pub(crate) value: String,
    pub(crate) assembled: bool,
}

impl KbId {
    pub fn supplied(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            assembled: false,
        }
    }

    /// Opt into the unverified command-to-card mapping; its evidence follows
    /// the query, errors and every supplied card field.
    pub fn for_command(name: &str) -> Self {
        crate::wire::command_id(name)
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractStatus {
    DocumentedUnverified,
    AssumedUnverified,
    ProposedUnverified,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Contract {
    pub id: &'static str,
    pub status: ContractStatus,
}

/// Exact JSON value token, retaining object order, numeric spelling and escapes.
/// Constructed only from validated JSON; no interpretation or normalization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawJson(pub(crate) String);

impl RawJson {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Surrogate {
    /// Absence of the marker is not evidence of a real installation.
    NotDeclared,
    Declared {
        scenario: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Capabilities {
    pub schema: RawJson,
    /// Exact names and raw values; map order is not feature precedence.
    pub features: BTreeMap<String, RawJson>,
    pub surrogate: Surrogate,
    pub evidence: Evidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogReply {
    pub schema: RawJson,
    pub tool: RawJson,
    pub(crate) commands: Vec<Command>,
    pub evidence: Evidence,
    pub(crate) source: crate::wire::CatalogSource,
}

impl CatalogReply {
    /// Base catalog fields only. Capability-gated semantics are available from
    /// KnowledgeSnapshot::catalog after snapshot validation succeeds.
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KbStatus {
    pub data: RawJson,
    pub evidence: Evidence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SearchCoverage {
    MoreUnknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchHit {
    pub id: String,
    /// Search excerpt only; never a KB card body.
    pub snippet: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KbSearch {
    pub results: Vec<SearchHit>,
    pub requested_top_k: String,
    pub coverage: SearchCoverage,
    pub evidence: Evidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Continuation {
    pub next_part: Option<RawJson>,
    pub next_offset: Option<RawJson>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KbGet {
    /// Body evidence is also here: KbCard itself has no body-evidence field.
    pub evidence: Evidence,
    pub card: KbCard,
    pub continuation: Continuation,
}

/// Request success only. This API has no TC judgment field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Reply {
    Capabilities(Capabilities),
    Catalog(CatalogReply),
    KbStatus(KbStatus),
    KbSearch(KbSearch),
    KbGet(KbGet),
}

/// Immutable knowledge plus the original opaque metadata. Requires a successful
/// catalog response; there is no missing-catalog or fallback constructor.
#[derive(Clone, Debug)]
pub struct KnowledgeSnapshot {
    catalog: Catalog,
    capabilities: Capabilities,
    catalog_schema: RawJson,
    catalog_tool: RawJson,
    catalog_evidence: Evidence,
    kb_status: KbStatus,
}

impl KnowledgeSnapshot {
    pub fn new(
        capabilities: Capabilities,
        mut catalog: CatalogReply,
        kb_status: KbStatus,
    ) -> Result<Self, crate::Error> {
        crate::wire::classify_catalog(&capabilities, &mut catalog)?;
        Ok(Self {
            catalog: Catalog::new(
                Versions {
                    runner: Knowledge::NotProvided,
                    catalog: Knowledge::NotProvided,
                    kb: Knowledge::NotProvided,
                },
                catalog.commands,
            ),
            capabilities,
            catalog_schema: catalog.schema,
            catalog_tool: catalog.tool,
            catalog_evidence: catalog.evidence,
            kb_status,
        })
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }
    pub fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }
    pub fn catalog_schema(&self) -> &RawJson {
        &self.catalog_schema
    }
    pub fn catalog_tool(&self) -> &RawJson {
        &self.catalog_tool
    }
    pub fn catalog_evidence(&self) -> &Evidence {
        &self.catalog_evidence
    }
    pub fn kb_status(&self) -> &KbStatus {
        &self.kb_status
    }
}
