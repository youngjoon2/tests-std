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
pub struct RunInputFiles<'a, P = Option<&'a InputFile>> {
    pub tests: &'a [RunTestFiles<'a>],
    pub dut: &'a [InputFile],
    pub sim: Option<&'a InputFile>,
    /// The procedure files of the run's profile ([`ProcedureFiles`]): every one the run uses
    /// (judgment D-22, `hbs_cli.md` 20.4 A6, a `&[InputFile]`), or the one file of before, the
    /// nearest layer's (an `Option<&InputFile>`, what a caller that reads one file gives).
    pub procedure: P,
    pub listed: &'a [&'a [InputFile]],
    pub registry: &'a Digest,
}

/// The procedure files a [`RunInputFiles`] gives, in the order of the header's and the run
/// input digest's `procedure` lines.
pub trait ProcedureFiles {
    fn procedure_files(&self) -> &[InputFile];
}

/// Every procedure file of the run's profile (judgment D-22): the one of each layer of its
/// chain that writes `procedures`, nearest layer first, each followed by the files its imports
/// reach in closure order. Empty: the profile has none.
impl ProcedureFiles for &[InputFile] {
    fn procedure_files(&self) -> &[InputFile] {
        self
    }
}

/// One procedure file, or none, as a caller gives it that names one file or none (the input of
/// before judgment D-22; a test that builds an input without a procedure file). The same lines
/// as the list of that one file. The app gives the list since package FX-GEN-W2.
impl ProcedureFiles for Option<&InputFile> {
    fn procedure_files(&self) -> &[InputFile] {
        match self {
            Some(file) => std::slice::from_ref(*file),
            None => &[],
        }
    }
}

/// Owns the collected digests so that [`RunInputs`] can borrow them. Bytes are not cloned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunInputDigests {
    tests: Vec<Digest>,
    dut: Vec<Digest>,
    sim: Option<Digest>,
    imports: Vec<Digest>,
    procedures: Vec<Digest>,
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
            procedure: (!self.procedures.is_empty()).then_some(self.procedures.as_slice()),
            listed: &self.listed,
            registry: &self.registry,
        }
    }
}

/// Collects exactly the supplied file digests. Tests retain request order, imports retain
/// each test's closure order, and listed chains retain A8 order and each chain's leaf-first
/// order. A file in two lists remains in both; equal digests are not deduplicated. The caller
/// gives the registry content digest, not the type-set digest. No IO or parsing occurs.
pub fn collect_run_inputs<P: ProcedureFiles>(files: RunInputFiles<'_, P>) -> RunInputDigests {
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
        procedures: files
            .procedure
            .procedure_files()
            .iter()
            .map(|file| file.digest.clone())
            .collect(),
        listed: files
            .listed
            .iter()
            .flat_map(|chain| chain.iter().map(|file| file.digest.clone()))
            .collect(),
        registry: files.registry.clone(),
    }
}
