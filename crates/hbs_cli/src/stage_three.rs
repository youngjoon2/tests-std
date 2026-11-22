//! Contract 52 surface. Parsers stay pinned until S3-N4e / S3-N6; no bench target here.

use std::{
    io::{BufRead, Write},
    path::PathBuf,
};

use hbs_engine::Input;
use hbs_machine_store::read::StoreRoot;
use hbs_rpc::{Events, Server};
use hbs_schema::{Digest, Name, Nanos};

use crate::{CliError, Install};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageOverride {
    pub name: Name,
    pub path: PathBuf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunRequirement {
    Verified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedInput {
    pub path: PathBuf,
    pub digest: Digest,
}

/// All files, leaf first. The loader must compare paths as well as content digests;
/// an extra/missing/reordered extends file cannot pass on the leaf digest alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunExpectations {
    pub profile_chain: Vec<ExpectedInput>,
    pub input_digest: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackTestRequest {
    pub folder: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackEnableRequest {
    pub folder: PathBuf,
    pub interpreter: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackListRequest {
    pub project: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeRequest {
    pub bench: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeRequest {
    pub bench: PathBuf,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineCode {
    Closed = 0,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackTestCode {
    Passed = 0,
    Failed = 1,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackEnableCode {
    Enabled = 0,
    IdMismatch = 1,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackListCode {
    Listed = 0,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeCode {
    Answered = 0,
    Unanswered = 1,
    Errored = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafeCode {
    Confirmed = 0,
    Errored = 2,
    Unconfirmed = 4,
}

/// OS signals are injected in tests. No synthesized console/window input is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleSignal {
    Interrupt,
    Break,
    Close,
    Logoff,
    Shutdown,
    Suspend,
}

pub fn console_input(_signal: ConsoleSignal, _now: Nanos) -> Result<Input, CliError> {
    Err(CliError::NotInThisStage {
        operation: "console control",
    })
}

pub fn safety_gate_text(option: &str) -> String {
    format!("hbs: {option}: 쓸 수 없음(안전 관문 전)")
}

pub(crate) fn pending(operation: &'static str, err: &mut dyn Write) -> CliError {
    crate::text::say(
        err,
        &format!("hbs: {operation}: 쓸 수 없음(이 단계에 없음)"),
    );
    CliError::NotInThisStage { operation }
}

/// Already owned stdio from rpc; no second reader or protocol writer is created.
pub fn engine(
    _install: &Install,
    _stdio: (Server, Events),
    _tool_version: &str,
    err: &mut dyn Write,
) -> Result<EngineCode, CliError> {
    Err(pending("engine", err))
}

pub fn pack_test(
    _request: &PackTestRequest,
    _install: &Install,
    _root: &StoreRoot,
    _out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackTestCode, CliError> {
    Err(pending("pack test", err))
}

pub fn pack_enable(
    _request: &PackEnableRequest,
    _install: &Install,
    _root: &StoreRoot,
    _input: &mut dyn BufRead,
    _out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackEnableCode, CliError> {
    Err(pending("pack enable", err))
}

pub fn pack_list(
    _request: &PackListRequest,
    _install: &Install,
    _root: &StoreRoot,
    _out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackListCode, CliError> {
    Err(pending("pack list", err))
}

pub fn probe(
    _request: &ProbeRequest,
    _install: &Install,
    _root: &StoreRoot,
    _out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ProbeCode, CliError> {
    Err(pending("probe", err))
}

pub fn safe(
    _request: &SafeRequest,
    _install: &Install,
    _root: &StoreRoot,
    _out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<SafeCode, CliError> {
    Err(pending("safe", err))
}
