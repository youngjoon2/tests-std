//! Steps 0 to 6 of `hbs run` (`hbs_cli.md` 6.1): check the request, read every input file
//! itself, decode, digest, and build the plan.
//!
//! Nothing is created here. A failure writes the diagnostics of the files read so far
//! (`hbs_cli.md` 7.3) and then its message (8.2), and returns the error: no run folder and no
//! record exist after it (OD-26). The paths are the ones received; the record keeps them as the
//! texts they were received as, so a path that is not Unicode is refused rather than written as
//! another text.

use std::io::Write;
use std::path::{Path, PathBuf};

use hbs_bench::{DutProfile, decode_dut_profile, decode_sim_model};
use hbs_catalog::{Registry, decode_type};
use hbs_files::{
    InputError, InputFile, TomlError, parse_toml, profile_name_of, read_input, registry_digest,
    resolve_sibling, run_input_digest,
};
use hbs_plan::{DutInput, Plan, PlanInput, SourceFile};
use hbs_schema::{Decoded, Diagnostic, Digest, Severity, Tree, UnitTable};
use hbs_text::{TextDocument, TextError};

use crate::check;
use crate::command::{InputRef, RunRequest};
use crate::diagnostic::{Shown, place, utf8_place};
use crate::error::CliError;
use crate::install::Install;
use crate::text::{self, say};

/// One input file as read: the path it was read from, that path as the record's text, and its
/// bytes with their digest.
pub(crate) struct Input {
    pub text: String,
    pub file: InputFile,
}

/// Everything a run is made from, read and checked.
pub(crate) struct Loaded {
    /// `out` made absolute.
    pub out: PathBuf,
    pub test: Input,
    pub document: TextDocument,
    pub dut: Input,
    pub profile: DutProfile,
    pub model: Option<Input>,
    /// In load order.
    pub types: Vec<Input>,
    pub registry: Registry,
    pub registry_digest: Digest,
    pub input_digest: Digest,
    pub plan: Plan,
}

/// The reader of one request: the diagnostics so far and the error stream.
struct Reader<'a, 'b> {
    shown: Shown,
    err: &'a mut (dyn Write + 'b),
}

impl Reader<'_, '_> {
    /// Ends the load with `error`: the diagnostics of the files read so far, then `message`.
    fn fail(&mut self, message: &str, error: CliError) -> CliError {
        for line in self.shown.lines() {
            say(self.err, &line);
        }
        say(self.err, message);
        error
    }

    /// The path as the text the record keeps; a path that is not Unicode ends the load.
    fn text(&mut self, path: &Path) -> Result<String, CliError> {
        match path.to_str() {
            Some(text) => Ok(text.to_owned()),
            None => Err(self.fail(
                &text::not_unicode(path),
                CliError::NotUnicode {
                    path: path.to_path_buf(),
                },
            )),
        }
    }

    /// The bytes of an input, held against `expected` when it is given.
    fn read(&mut self, path: &Path, expected: Option<&Digest>) -> Result<InputFile, CliError> {
        read_input(path, expected)
            .map_err(|error| self.fail(&text::input(&error), CliError::Input(error)))
    }

    /// A TOML file as a tree, and its text for the positions of its diagnostics.
    fn toml(&mut self, file: &InputFile) -> Result<(Tree, TextDocument), CliError> {
        let path = &file.path;
        let tree = match parse_toml(&file.bytes) {
            Ok(tree) => tree,
            Err(error) => {
                let message = toml_message(path, &file.bytes, &error);
                return Err(self.fail(
                    &message,
                    CliError::Toml {
                        path: path.clone(),
                        error,
                    },
                ));
            }
        };
        match TextDocument::parse(&file.bytes) {
            Ok(document) => Ok((tree, document)),
            // `parse_toml` read the same bytes as UTF-8 first; were they not, this is the
            // error it would have given.
            Err(TextError::InvalidUtf8 { valid_up_to, .. }) => {
                let error = TomlError::InvalidUtf8 { valid_up_to };
                let message = toml_message(path, &file.bytes, &error);
                Err(self.fail(
                    &message,
                    CliError::Toml {
                        path: path.clone(),
                        error,
                    },
                ))
            }
        }
    }

    /// The value of a decoded file; its diagnostics are kept for the stream either way.
    fn decoded<T>(
        &mut self,
        path: &Path,
        document: TextDocument,
        decoded: Decoded<T>,
    ) -> Result<T, CliError> {
        let errors = count_errors(&decoded.diagnostics);
        self.shown.file(path, document, decoded.diagnostics);
        decoded.value.ok_or_else(|| {
            self.fail(
                &text::decode(path, errors),
                CliError::Decode {
                    path: path.to_path_buf(),
                },
            )
        })
    }
}

/// How many of `diagnostics` have severity `error`.
fn count_errors(diagnostics: &[Diagnostic]) -> usize {
    diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Error)
        .count()
}

/// The message of a TOML file that is not TOML (`hbs_cli.md` 8.2).
fn toml_message(path: &Path, bytes: &[u8], error: &TomlError) -> String {
    match error {
        TomlError::InvalidUtf8 { valid_up_to } => text::not_utf8(
            path,
            &utf8_place(bytes, *valid_up_to),
            &text::bytes_shown(bytes, *valid_up_to, None),
        ),
        TomlError::Syntax { range, detail, .. } => {
            // The range is the parser's: when it is no place in the text (none given, or not on
            // a character boundary), the message is the one without a place.
            let document = TextDocument::parse(bytes).ok();
            let at = range.zip(document.as_ref()).and_then(|(range, document)| {
                let position = document.position(range.start)?;
                let line = document
                    .lines()
                    .get(position.line.checked_sub(1)?)
                    .and_then(|line| document.text(line.content))
                    // The place is past the last line end: the line it starts is empty.
                    .unwrap_or_default();
                Some((position, line))
            });
            text::toml_syntax(
                path,
                at.as_ref().map(|(position, line)| (position, *line)),
                detail,
            )
        }
    }
}

/// Steps 0 to 6 of `hbs_cli.md` 6.1, with every diagnostic written to `err` at the end.
pub(crate) fn load(
    request: &RunRequest,
    install: &Install,
    err: &mut dyn Write,
) -> Result<Loaded, CliError> {
    let mut reader = Reader {
        shown: Shown::default(),
        err,
    };
    // 0: one test file, Unicode paths, an absolute `out`.
    let [test] = request.tests.as_slice() else {
        let count = request.tests.len();
        return Err(reader.fail(&text::test_count(count), CliError::TestCount { count }));
    };
    // The selection of contract 50 (`hbs_cli.md` 20.7, 20.11): this build runs every test of
    // the file, so a selection it was given would be dropped. It is the stage stub instead.
    if !request.selection.tests.is_empty() {
        return Err(check::stub(reader.err, "--test"));
    }
    if !request.selection.tags.is_empty() {
        return Err(check::stub(reader.err, "--tag"));
    }
    let test_text = reader.text(&test.path)?;
    let dut_text = reader.text(&request.dut.path)?;
    reader.text(&request.out)?;
    reader.text(install.sim_host())?;
    let type_texts = install
        .type_files()
        .iter()
        .map(|path| reader.text(path))
        .collect::<Result<Vec<_>, _>>()?;
    let out = std::path::absolute(&request.out).map_err(|error| {
        let detail = error.to_string();
        reader.fail(
            &text::out_path(&request.out, &detail),
            CliError::OutPath {
                path: request.out.clone(),
                detail,
            },
        )
    })?;

    // 1: the test file.
    let test_file = reader.read(&test.path, test.expected.as_ref())?;
    let document = match TextDocument::parse(&test_file.bytes) {
        Ok(document) => document,
        Err(error) => {
            let TextError::InvalidUtf8 {
                valid_up_to,
                error_len,
            } = error;
            let message = text::not_utf8(
                &test.path,
                &utf8_place(&test_file.bytes, valid_up_to),
                &text::bytes_shown(&test_file.bytes, valid_up_to, error_len),
            );
            return Err(reader.fail(
                &message,
                CliError::Text {
                    path: test.path.clone(),
                    error,
                },
            ));
        }
    };
    let script = hbs_script::parse(&document);
    reader.shown.test(
        &test.path,
        &test_file.digest,
        &document,
        &script.diagnostics,
    );
    let test = Input {
        text: test_text,
        file: test_file,
    };

    // 2: the DUT profile, named by its file.
    let (dut, profile, dut_document) = profile(&mut reader, &request.dut, dut_text)?;

    // 3: the model the profile names, beside it.
    let model = match &profile.sim {
        Some(sim) => Some(model(&mut reader, &request.dut.path, &dut_document, sim)?),
        None => None,
    };

    // 4: the type files of the install, in load order, and the registry.
    let units = UnitTable::product();
    let mut types = Vec::new();
    let mut kinds = Vec::new();
    for (path, text) in install.type_files().iter().zip(type_texts) {
        let file = reader.read(path, None)?;
        let (tree, document) = reader.toml(&file)?;
        let decoded = decode_type(&tree, &units);
        kinds.push(reader.decoded(path, document, decoded)?);
        types.push(Input { text, file });
    }
    let cited: Vec<_> = kinds
        .iter()
        .zip(&types)
        .map(|(kind, input)| (kind.id.clone(), input.file.digest.clone()))
        .collect();
    let registry = Registry::new(kinds, units).map_err(|error| {
        let hbs_catalog::RegistryError::DuplicateType(id) = &error;
        let message = text::duplicate_type(id);
        reader.fail(&message, CliError::Registry(error))
    })?;

    // 5: the digests.
    let registry_digest = registry_digest(&cited);
    let input_digest = run_input_digest(
        std::slice::from_ref(&test.file.digest),
        &dut.file.digest,
        model.as_ref().map(|model| &model.file.digest),
        &registry_digest,
    );

    // 6: the plan, and every diagnostic.
    let plan = hbs_plan::build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &test.file.digest)],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    });
    reader.shown.test(
        &test.file.path,
        &test.file.digest,
        &document,
        plan.diagnostics(),
    );
    for line in reader.shown.lines() {
        say(reader.err, &line);
    }
    Ok(Loaded {
        out,
        test,
        document,
        dut,
        profile,
        model,
        types,
        registry,
        registry_digest,
        input_digest,
        plan,
    })
}

/// Step 2: the DUT profile at `dut`, whose file name gives the name it must have.
fn profile(
    reader: &mut Reader<'_, '_>,
    dut: &InputRef,
    text: String,
) -> Result<(Input, DutProfile, TextDocument), CliError> {
    let name = profile_name_of(&dut.path)
        .map_err(|error| reader.fail(&text::input(&error), CliError::Input(error)))?;
    let file = reader.read(&dut.path, dut.expected.as_ref())?;
    let (tree, document) = reader.toml(&file)?;
    let decoded = decode_dut_profile(&tree, &UnitTable::product(), Some(&name));
    let profile = reader.decoded(&dut.path, document.clone(), decoded)?;
    Ok((Input { text, file }, profile, document))
}

/// Step 3: the model `sim` names, relative to the profile at `profile_path`.
fn model(
    reader: &mut Reader<'_, '_>,
    profile_path: &Path,
    profile: &TextDocument,
    sim: &hbs_schema::Spanned<String>,
) -> Result<Input, CliError> {
    let path = resolve_sibling(profile_path, &sim.value).map_err(|error| {
        let message = match &error {
            InputError::PathForm { text } => {
                text::model_path(profile_path, &place(profile, sim.range.start), text)
            }
            InputError::Read { .. } | InputError::DigestMismatch { .. } => text::input(&error),
        };
        reader.fail(&message, CliError::Input(error))
    })?;
    let text = reader.text(&path)?;
    let file = reader.read(&path, None)?;
    let (tree, document) = reader.toml(&file)?;
    let decoded = decode_sim_model(&tree, &UnitTable::product());
    reader.decoded(&path, document, decoded)?;
    Ok(Input { text, file })
}
