//! Construct the run digest inputs from the saved files, in contract 50 A12 order.

use hbs_schema::Digest;

use crate::{InputFile, RunInputs};

/// One test, and its imported files in closure order (the root test excluded).
#[derive(Clone, Copy, Debug)]
pub struct RunTestFiles<'a> {
    pub test: &'a InputFile,
    pub imports: &'a [InputFile],
}

/// Files already read by the loader, never paths to read again. Test order is request order;
/// profile chains are leaf first, and listed chains are in the loader's A8 order.
#[derive(Clone, Copy, Debug)]
pub struct RunInputFiles<'a> {
    pub tests: &'a [RunTestFiles<'a>],
    pub dut: &'a [InputFile],
    pub sim: Option<&'a InputFile>,
    pub procedure: Option<&'a InputFile>,
    pub listed: &'a [&'a [InputFile]],
    pub registry: &'a Digest,
}

/// Owns the collected digests so that [`RunInputs`] can borrow them. Bytes are not cloned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunInputDigests {
    tests: Vec<Digest>,
    dut: Vec<Digest>,
    sim: Option<Digest>,
    imports: Vec<Digest>,
    procedure: Option<Digest>,
    listed: Vec<Digest>,
    registry: Digest,
}

impl RunInputDigests {
    pub fn as_inputs(&self) -> RunInputs<'_> {
        RunInputs {
            tests: &self.tests,
            dut: &self.dut,
            sim: self.sim.as_ref(),
            imports: &self.imports,
            procedure: self.procedure.as_ref(),
            listed: &self.listed,
            registry: &self.registry,
        }
    }
}

/// Collects exactly the supplied file digests. Tests retain request order, imports retain
/// each test's closure order, and listed chains retain A8 order and each chain's leaf-first
/// order. A file in two lists remains in both; equal digests are not deduplicated. The caller
/// gives the registry content digest, not the type-set digest. No IO or parsing occurs.
pub fn collect_run_inputs(files: RunInputFiles<'_>) -> RunInputDigests {
    RunInputDigests {
        tests: files
            .tests
            .iter()
            .map(|test| test.test.digest.clone())
            .collect(),
        dut: files.dut.iter().map(|file| file.digest.clone()).collect(),
        sim: files.sim.map(|file| file.digest.clone()),
        imports: files
            .tests
            .iter()
            .flat_map(|test| test.imports.iter().map(|file| file.digest.clone()))
            .collect(),
        procedure: files.procedure.map(|file| file.digest.clone()),
        listed: files
            .listed
            .iter()
            .flat_map(|chain| chain.iter().map(|file| file.digest.clone()))
            .collect(),
        registry: files.registry.clone(),
    }
}
