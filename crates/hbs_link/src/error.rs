use std::fmt;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkErrorKind {
    EndpointLimit,
    DuplicateEndpoint,
    UnknownEndpoint,
    ProductUnverified,
    NotAllowed,
    Launch,
    Protocol,
    Transport,
    Deadline,
    Closed,
    QueueFull,
    InvalidVector,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkError {
    pub kind: LinkErrorKind,
    pub detail: String,
    /// This send was refused. The host has queued the loss or is observing its actual close.
    pub(crate) loss: Option<hbs_schema::Name>,
}

impl LinkError {
    pub fn new(kind: LinkErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
            loss: None,
        }
    }
    pub fn loss_endpoint(&self) -> Option<&hbs_schema::Name> {
        self.loss.as_ref()
    }
}

impl fmt::Display for LinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.detail)
    }
}

impl std::error::Error for LinkError {}
