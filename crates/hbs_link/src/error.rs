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
}

impl fmt::Display for LinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.detail)
    }
}

impl std::error::Error for LinkError {}
