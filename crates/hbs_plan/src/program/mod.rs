//! Python and CSV tests (ADR 0076): the commands of a command set read from its source
//! ([`signature`]), the calls of a test held against them ([`calls`]), and the plan whose lines
//! a running test asks for ([`live`]).

pub mod calls;
pub mod live;
pub mod signature;
