//! `hbs run`: load, check, run under the simulator, record, fold and show (`hbs_cli.md`
//! section 6).

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_record::{
    DutRef, Event, EventBody, ExitCode, Header, InputKind, InputRef, RECORD_VERSION, RefusalStage,
    Refused, RefusedAbout, RefusedDiagnostic, RoleRef, RunSelection, Tool, exit_code, fold,
};
use hbs_run_store::{RunStore, StoreError, create_run, read_run};
use hbs_schema::{Diagnostic, DiagnosticData, Digest, Severity, Source};
use hbs_text::TextDocument;

use crate::command::RunRequest;
use crate::diagnostic::place;
use crate::error::CliError;
use crate::install::Install;
use crate::limits::HostLimits;
use crate::load::{self, Input, Loaded};
use crate::output;
use crate::session::{self, Host, Launch};
use crate::text::{self, RECORD_FILE, say};
use crate::utc;

/// How many run ids are tried in one `out` (`hbs_cli.md` 6.1). The folder name holds the
/// second the run started, so only runs started in the same second in the same `out` meet; the
/// last `Exists` is the error.
const RUN_ID_TRIES: u32 = 16;

/// `tool.name` of the header (`hbs_record.md` 4.2).
const TOOL_NAME: &str = "hbs";

/// What a simulation run checks (design 7): `checked` of the header.
const CHECKED: [&str; 3] = ["test", "plan", "engine"];

/// Runs one request in the order of `hbs_cli.md` 6.1: reads and checks the inputs, builds
/// the plan, writes the run folder and its record, drives the engine against `hbs-sim.exe`,
/// reads the record back, folds it, writes the result lines to `out` and returns the folded
/// exit code. When `out` fails, the error [`CliError::Output`] carries that same folded code:
/// the exit code is the record's either way. Diagnostics and every error message go to `err`
/// (`hbs_cli.md` 7 and 8).
///
/// `tool_version` is the version of `hbs.exe` that the record header and the `initialize`
/// request carry.
pub fn run(
    request: &RunRequest,
    install: &Install,
    limits: &HostLimits,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ExitCode, CliError> {
    // 0 to 6.
    let Loaded {
        out: parent,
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
    } = load::load(request, install, err)?;

    // 7: the run folder, the inputs, the header.
    let source = request.target.source();
    let started_utc = utc::now();
    let mut store = match create_folder(&parent, &started_utc, source) {
        Ok(store) => store,
        Err((error, tried)) => {
            say(err, &text::store(&error, &tried.join(RECORD_FILE)));
            return Err(CliError::Store(error));
        }
    };
    let folder = store.folder().to_path_buf();
    let mut stored = Vec::new();
    let inputs = std::iter::once((&test, InputKind::Test))
        .chain(std::iter::once((&dut, InputKind::Dut)))
        .chain(model.iter().map(|model| (model, InputKind::Sim)))
        .chain(types.iter().map(|input| (input, InputKind::Type)));
    for (input, kind) in inputs {
        match store.store_input(&input.file.bytes, &input.file.digest) {
            Ok(path) => stored.push((input, kind, path)),
            Err(error) => return Err(stop(err, &folder, error)),
        }
    }
    let header = Header {
        record: RECORD_VERSION,
        protocol: hbs_wire::PROTOCOL,
        tool: Tool {
            name: TOOL_NAME.to_owned(),
            version: tool_version.to_owned(),
        },
        run: store.run().to_owned(),
        started_utc,
        target: source,
        clock: request.target.clock(),
        checked: CHECKED.iter().map(|word| (*word).to_owned()).collect(),
        dut: DutRef {
            name: profile.name.clone(),
            input: dut.file.digest.clone(),
        },
        sim_model: model.as_ref().map(|model| model.file.digest.clone()),
        registry: registry_digest.clone(),
        input_digest,
        inputs: stored
            .iter()
            .map(|(input, kind, _)| InputRef {
                kind: *kind,
                path: input.text.clone(),
                input: input.file.digest.clone(),
            })
            .collect(),
        roles: plan
            .roles()
            .iter()
            .map(|role| RoleRef {
                role: role.role.clone(),
                type_id: role.type_id.clone(),
                source,
                driver: None,
            })
            .collect(),
        flags: Vec::new(),
        // The pack list and the unit declarations of contract 29c: the loader of stage 2
        // (S2-N16a, S2-N16b) fills them; this run loads the stage-1 type file list.
        packs: Vec::new(),
        units: Vec::new(),
        // The selection and the image hashes of contract 29c: contract 50 (S2-N16b) fills
        // them; this run takes no selection and loads no image.
        selection: RunSelection::default(),
        images: Vec::new(),
    };
    if let Err(error) = store.append(&EventBody::Header(header)) {
        return Err(stop(err, &folder, error));
    }
    let args = arguments(&stored);

    let mut host = Host {
        store,
        err,
        limits: *limits,
    };
    match plan.into_runnable() {
        // 8: preflight refused the plan.
        Err(plan) => {
            let diagnostics: Vec<RefusedDiagnostic> = plan
                .diagnostics()
                .iter()
                .filter(|diagnostic| {
                    matches!(diagnostic.severity, Severity::Error | Severity::Unresolved)
                })
                .map(|diagnostic| refused(&test.file.digest, &document, diagnostic))
                .collect();
            let count = diagnostics.len();
            host.append(&EventBody::Refused(Refused {
                stage: RefusalStage::Preflight,
                diagnostics,
                // Stage 1 runs no preflight (contract 50, S2-N16b).
                preflight: Vec::new(),
            }))
            .map_err(|error| host.store_failed(error))?;
            host.tail()?;
            say(host.err, &text::refused(count));
        }
        // 9: nothing to run.
        Ok(runnable) if runnable.plan().tests().is_empty() => {
            host.tail()?;
            say(host.err, text::no_tests());
        }
        // 10 to 13.
        Ok(runnable) => {
            let launch = Launch {
                target: request.target,
                sim_host: install.sim_host(),
                args,
                manifest: registry_digest.hex(),
                tool_version,
            };
            session::run(
                &mut host,
                launch,
                runnable,
                Arc::new(registry),
                Arc::new(profile),
            )?;
        }
    }
    let Host { store, err, .. } = host;
    drop(store);
    // 14.
    show(&folder, out, err)
}

/// One diagnostic that refused the plan, as the `refused` line holds it (`hbs_record.md` 4.2,
/// 19.2): the file, the place, the severity, the layer, the kind and the diagnostic's data.
/// The limit note comes from `Limit` and from the limit of `Profile` (a limit of a listed
/// profile, HB-12); the profile of `Profile`, the profile and the name of `SafeOrder` and the
/// earlier file of `File` go to `about` (S2-C decisions 39 item 2, `fix.md` C3). Nothing of the
/// data is dropped: until S2-N12 writes those members, a line that holds them is refused by
/// the writer (`hbs_wire.md` 8) and the run stops with that store error.
fn refused(input: &Digest, document: &TextDocument, diagnostic: &Diagnostic) -> RefusedDiagnostic {
    let (exceeded, about) = match &diagnostic.data {
        DiagnosticData::None => (None, None),
        DiagnosticData::Limit(note) => (Some(note.clone().into()), None),
        DiagnosticData::Profile { profile, limit } => (
            limit.clone().map(Into::into),
            Some(RefusedAbout::Profile(profile.clone())),
        ),
        DiagnosticData::SafeOrder { profile, role } => (
            None,
            Some(RefusedAbout::SafeOrder {
                profile: profile.clone(),
                name: role.clone(),
            }),
        ),
        DiagnosticData::File { input } => (None, Some(RefusedAbout::File(input.clone()))),
        // `DiagnosticData` is `#[non_exhaustive]`. The contract that adds a data arm adds its
        // `RefusedAbout` arm and this match arm with it (`hbs_record.md` 19.2).
        _ => (None, None),
    };
    RefusedDiagnostic {
        input: input.clone(),
        position: place(document, diagnostic.range.start),
        range: diagnostic.range,
        severity: diagnostic.severity,
        layer: diagnostic.layer,
        kind: diagnostic.kind.0.to_owned(),
        exceeded,
        about,
    }
}

/// A store error once the run folder exists, before the record says anything: its message,
/// the line that says the record is incomplete, the error.
fn stop(err: &mut dyn Write, folder: &Path, error: StoreError) -> CliError {
    say(err, &text::store(&error, &folder.join(RECORD_FILE)));
    say(err, &text::incomplete(folder));
    CliError::Store(error)
}

/// The run folder in `parent`: run ids from `00000001` up, the next on `Exists`, at most
/// [`RUN_ID_TRIES`]. `Err` holds the folder that was tried last.
fn create_folder(
    parent: &Path,
    started_utc: &str,
    source: Source,
) -> Result<RunStore, (StoreError, PathBuf)> {
    let mut attempt = 1;
    loop {
        let run = format!("{attempt:08x}");
        let tried = parent.join(format!("{started_utc}-{run}"));
        match create_run(parent, started_utc, &run, source) {
            Ok(store) => return Ok(store),
            Err(StoreError::Exists { .. }) if attempt < RUN_ID_TRIES => attempt += 1,
            Err(error) => return Err((error, tried)),
        }
    }
}

/// The arguments of `hbs-sim.exe` (`hbs_cli.md` 6.4, `hbs_sim.md` 18): per type file in load
/// order, then the profile, then the model when there is one, `--input <kind> <digest>
/// <path in the input store>`. The simulator reads the bytes the host digested.
fn arguments(stored: &[(&Input, InputKind, PathBuf)]) -> Vec<OsString> {
    let group = |wanted: InputKind, word: &'static str| {
        stored
            .iter()
            .filter(move |(_, kind, _)| *kind == wanted)
            .flat_map(move |(input, _, path)| argument(word, &input.file.digest, path))
    };
    group(InputKind::Type, "type")
        .chain(group(InputKind::Dut, "dut"))
        .chain(group(InputKind::Sim, "sim"))
        .collect()
}

/// One input group of the arguments.
fn argument(kind: &str, digest: &Digest, path: &Path) -> [OsString; 4] {
    [
        OsString::from("--input"),
        OsString::from(kind),
        OsString::from(digest.as_str()),
        path.as_os_str().to_os_string(),
    ]
}

/// Step 14: the record read back and folded, the result lines on `out`, the folded exit code
/// (`hbs_cli.md` 6.1, 6.2, 7.1).
fn show(folder: &Path, out: &mut dyn Write, err: &mut dyn Write) -> Result<ExitCode, CliError> {
    let record = folder.join(RECORD_FILE);
    let read = read_run(folder).map_err(|error| stop(err, folder, error))?;
    let result = fold(&read.events).map_err(|error| {
        say(err, &text::fold(&error, &record));
        CliError::Fold(error)
    })?;
    let torn = read.trailing.is_some();
    let code = if torn {
        ExitCode::Unconfirmed
    } else {
        exit_code(&result)
    };
    let model = match read.events.first() {
        Some(Event {
            body: EventBody::Header(header),
            ..
        }) => header.sim_model.is_some(),
        _ => unreachable!("fold takes no record whose first line is no header"),
    };
    let mut text = String::new();
    for line in output::lines(&result, model, folder) {
        text.push_str(&line);
        text.push('\n');
    }
    let written = out.write_all(text.as_bytes()).and_then(|()| out.flush());
    if torn {
        say(err, &text::torn(&record));
    }
    match written {
        Ok(()) => Ok(code),
        Err(error) => {
            let detail = error.to_string();
            say(err, &text::output(&detail));
            Err(CliError::Output { detail, code })
        }
    }
}

#[cfg(test)]
mod tests {
    //! The run folder's id (`hbs_cli.md` 6.1, step 7): `00000001` first, the next on `Exists`,
    //! 16 tries. The slips these catch: ids that are not 8 hex digits, a first id other than 1,
    //! one try too many or too few, and an existing folder that is reused.

    use std::fs;

    use hbs_record::RefusedAbout;
    use hbs_run_store::StoreError;
    use hbs_schema::{
        Diagnostic, DiagnosticData, DiagnosticKind, Digest, Layer, LimitNote, Name, Quantity,
        Severity, Source, UnitTable,
    };
    use hbs_testkit::scratch_dir;
    use hbs_text::{ByteRange, Position, TextDocument};

    use super::{create_folder, refused};

    const STARTED: &str = "20261120T010203Z";

    // Slips (`fix.md` C3, HB-12): the limit note of a finding against a listed profile
    // (`Profile` with a limit) dropped from the `refused` line, a note made up for data that
    // holds none, another place than the start of the range; the profile of `Profile`, the
    // profile or the name of `SafeOrder` (or the two swapped), the file of `File` dropped or
    // put in another arm, an `about` made up for `None` and `Limit`.
    #[test]
    fn a_refused_line_keeps_the_data_of_its_diagnostic() {
        let units = UnitTable::product();
        let note = LimitNote {
            limit: "rail.vbat.max".to_owned(),
            limit_kind: Name::new("voltage").unwrap(),
            bound: Quantity::parse("16 V", &units).unwrap(),
            got: Quantity::parse("20V", &units).unwrap(),
            from: "arg:voltage".to_owned(),
        };
        // Line 2 starts at byte 17; `20V` starts at byte 34, its column 18.
        let document = TextDocument::parse(b"uses supply main\nmain.set voltage=20V\n").unwrap();
        let input = Digest::new(&format!("sha256:{}", "c".repeat(64))).unwrap();
        let finding = |data: DiagnosticData| Diagnostic {
            severity: Severity::Error,
            layer: Layer::Binding,
            kind: DiagnosticKind("limit-exceeded"),
            range: ByteRange { start: 34, end: 37 },
            message: "the message".to_owned(),
            data,
        };
        let ecu_b = Name::new("ecu_b").unwrap();
        let listed = refused(
            &input,
            &document,
            &finding(DiagnosticData::Profile {
                profile: ecu_b.clone(),
                limit: Some(note.clone()),
            }),
        );
        assert_eq!(listed.exceeded, Some(note.clone().into()));
        assert_eq!(listed.input, input);
        assert_eq!(
            listed.position,
            Position {
                line: 2,
                column: 18
            }
        );
        assert_eq!(listed.kind, "limit-exceeded");
        assert_eq!(listed.about, Some(RefusedAbout::Profile(ecu_b.clone())));
        let run = refused(
            &input,
            &document,
            &finding(DiagnosticData::Limit(note.clone())),
        );
        assert_eq!(run.exceeded, Some(note.into()));
        assert_eq!(run.about, None);
        let earlier = Digest::new(&format!("sha256:{}", "d".repeat(64))).unwrap();
        let fan = Name::new("fan").unwrap();
        for (data, about) in [
            (DiagnosticData::None, None),
            (
                DiagnosticData::Profile {
                    profile: ecu_b.clone(),
                    limit: None,
                },
                Some(RefusedAbout::Profile(ecu_b.clone())),
            ),
            (
                DiagnosticData::SafeOrder {
                    profile: ecu_b.clone(),
                    role: fan.clone(),
                },
                Some(RefusedAbout::SafeOrder {
                    profile: ecu_b,
                    name: fan,
                }),
            ),
            (
                DiagnosticData::File {
                    input: earlier.clone(),
                },
                Some(RefusedAbout::File(earlier)),
            ),
        ] {
            let line = refused(&input, &document, &finding(data.clone()));
            assert_eq!(line.exceeded, None, "{data:?}");
            assert_eq!(line.about, about, "{data:?}");
            // The finding's own file stays the line's `in`.
            assert_eq!(line.input, input, "{data:?}");
        }
    }

    #[test]
    fn the_run_id_is_the_first_of_sixteen_that_is_free() {
        let parent = scratch_dir("cli-run-id");
        let first = create_folder(&parent, STARTED, Source::Simulated).unwrap();
        assert_eq!(first.run(), "00000001");
        for id in 2..=15 {
            fs::create_dir(parent.join(format!("{STARTED}-{id:08x}"))).unwrap();
        }
        let last = create_folder(&parent, STARTED, Source::Simulated).unwrap();
        assert_eq!(last.run(), "00000010");
        assert_eq!(last.folder(), parent.join(format!("{STARTED}-00000010")));
        // Sixteen taken: the last try's `Exists` is the error, and it names that folder.
        let (error, tried) = create_folder(&parent, STARTED, Source::Simulated).unwrap_err();
        let folder = parent.join(format!("{STARTED}-00000010"));
        assert_eq!(
            error,
            StoreError::Exists {
                path: folder.clone()
            }
        );
        assert_eq!(tried, folder);
        // The existing folders were not written: they are still empty but for the runs made.
        assert!(
            fs::read_dir(parent.join(format!("{STARTED}-00000002")))
                .unwrap()
                .next()
                .is_none()
        );
        drop((first, last));
        fs::remove_dir_all(&parent).unwrap();
    }
}
