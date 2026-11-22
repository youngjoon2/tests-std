//! Keyed form replies and declaration metadata (contract 27 part 4).

use std::sync::Arc;

use hbs_catalog::{Effects, Param};
use hbs_text::LineId;

use crate::AnalysisKey;

/// Readiness of a projection consumer; an unavailable result retains its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DerivedState {
    Searching,
    Current,
    Stale,
    Unavailable(Arc<str>),
}

/// An analysis-service request number. No number is reused by one service.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FormRequest(u64);

impl FormRequest {
    #[cfg(feature = "fixtures")]
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

/// Metadata copied from the resolved declaration, never inferred from its name.
/// Streams have no declared effect classification and carry `effects: None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormHelp {
    pub title: Option<Arc<str>>,
    pub description: Option<Arc<str>>,
    pub parameters: Arc<[Param]>,
    pub effects: Option<Effects>,
}

/// One reply. Consumers require both the outstanding request and the whole key.
/// A later selection, revision, registry, input or context generation invalidates it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormAnswer {
    pub request: FormRequest,
    pub key: AnalysisKey,
    pub line: LineId,
    pub value: Result<hbs_plan::FormAnswer, hbs_plan::FormError>,
    /// The exact unit grammar of this registry generation, including pack units.
    pub units: Arc<hbs_schema::UnitTable>,
    /// `None`: no declaration metadata was supplied; not an empty description.
    pub help: Option<Arc<FormHelp>>,
}
