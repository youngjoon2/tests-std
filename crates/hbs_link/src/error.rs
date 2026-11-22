use std::fmt;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkErrorKind {
    NotInThisStage,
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
}

impl LinkError {
    pub(crate) fn pending(part: &str) -> Self {
        Self {
            kind: LinkErrorKind::NotInThisStage,
            detail: part.to_owned(),
        }
    }
}

impl fmt::Display for LinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.detail)
    }
}

impl std::error::Error for LinkError {}
