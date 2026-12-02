//! The runs and the checks of several profiles (judgment D-28, `hbs_cli.md` 20.3.1, 20.5.3,
//! 20.7.1): `hbs run … --simulated` and `hbs check` with `--dut` given more than once.
//!
//! Each profile is one ordinary run (or check) of its own, one after another in the order the
//! profiles were given: the engine, the record and its exports are those of one profile, and a
//! record never holds two. A run of profile `<name>` (its file name `<name>.dut.toml`) writes its
//! run folder under `<out>\<name>`. Before each profile a line on the error stream names it;
//! after the last, one summary row per profile on the output names the profile, its exit code,
//! the verdicts of its record and its run folder. The exit code is the worst of the profiles'
//! (20.7.1): 4, then 2, then 1, then 0, and 3 only when every profile ran nothing, as a run's
//! code is 3 only when none of its tests ran (`hbs_record.md` 7).
//!
//! A console or power signal ends the run it reaches as it ends a run of one profile; the
//! profiles after that run are not run, and their rows say why.

use std::io::Write;
use std::path::{Path, PathBuf};

use hbs_files::profile_name_of;
use hbs_record::{ExitCode, NotRunReason};
use hbs_schema::Source;

use crate::ConsoleSignal;
use crate::check::{CheckCode, Checked, check_one};
use crate::command::{CheckRequest, EachProfile, InputRef, RunRequest};
use crate::error::CliError;
use crate::install::Install;
use crate::limits::HostLimits;
use crate::output;
use crate::text::{self, say};

/// What one profile's run left for the summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Turn {
    /// The exit code of the run: the folded code, or the code of the error it stopped with.
    pub(crate) code: ExitCode,
    /// The run folder the run started, when it started one.
    pub(crate) folder: Option<PathBuf>,
    /// The first console or power signal the run was given: the profiles after it are not run.
    pub(crate) signal: Option<ConsoleSignal>,
}

/// One row of the summary of the runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    /// The profile was run.
    Ran { name: String, turn: Turn },
    /// A signal ended an earlier profile's run, and this profile was not run.
    NotRun { name: String, end: NotRunReason },
}

/// The name a profile goes by in the rows and its folder: the one its file name gives
/// (`profile_name_of`), or the path as given when the file name gives none (the run then stops
/// at A4 with the message of 8.2, before anything is made).
fn shown_name(dut: &InputRef) -> String {
    profile_name_of(&dut.path).unwrap_or_else(|_| dut.path.display().to_string())
}

/// The line on the error stream before the work of profile `at` (from 1) of `of`.
fn marker(at: usize, of: usize, dut: &InputRef) -> String {
    crate::console_format!(
        "hbs: DUT profile {at}/{of}: {}",
        "hbs: DUT 프로필 {at}/{of}: {}",
        dut.path.display()
    )
}

/// The end a console or power signal makes of a run (the engine's `SafetyInput::Console` and
/// `Suspend`): a person's stop for an interrupt or a break, "make safe" for a closed console, a
/// logoff or a shutdown, a suspend for a suspend.
fn end_of(signal: ConsoleSignal) -> NotRunReason {
    match signal {
        ConsoleSignal::Interrupt | ConsoleSignal::Break => NotRunReason::Stopped,
        ConsoleSignal::Close | ConsoleSignal::Logoff | ConsoleSignal::Shutdown => {
            NotRunReason::SafetyRequested
        }
        ConsoleSignal::Suspend => NotRunReason::Suspended,
    }
}

/// The turns of `request`: for each of its profiles, in order, `run` with the request of that
/// profile (its `dut`, and as `out` the folder `<out>\<name>` of 20.7.1), after the line of
/// [`marker`] on `err`. Once a turn reports a signal, every later profile is a row
/// [`Row::NotRun`] and is not run.
pub(crate) fn run_turns(
    request: &EachProfile<RunRequest>,
    out: &mut dyn Write,
    err: &mut dyn Write,
    run: &mut dyn FnMut(&RunRequest, &mut dyn Write, &mut dyn Write) -> Turn,
) -> Vec<Row> {
    let of = request.duts.len();
    let mut rows = Vec::with_capacity(of);
    let mut ended: Option<NotRunReason> = None;
    for (index, dut) in request.duts.iter().enumerate() {
        let name = shown_name(dut);
        if let Some(end) = ended {
            rows.push(Row::NotRun { name, end });
            continue;
        }
        say(err, &marker(index + 1, of, dut));
        let mut each = request.request.clone();
        each.dut = dut.clone();
        if let Ok(folder) = profile_name_of(&dut.path) {
            each.out = request.request.out.join(folder);
        }
        let turn = run(&each, out, err);
        ended = turn.signal.map(end_of);
        rows.push(Row::Ran { name, turn });
    }
    rows
}

/// Where an exit code stands in the order of 20.7.1, the worst first: 4, 2, 1, 0, 3. A profile
/// that ran nothing (3) does not hide another that ran: the whole is 3 only when every profile
/// ran nothing, as a run is 3 only when none of its tests ran (`hbs_record.md` 7).
fn badness(code: ExitCode) -> u8 {
    match code {
        ExitCode::Unconfirmed => 0,
        ExitCode::Errored => 1,
        ExitCode::Failed => 2,
        ExitCode::Clean => 3,
        ExitCode::NothingRan => 4,
    }
}

/// The worst of `codes` by [`badness`]; `None` when there is none.
pub(crate) fn worst(codes: impl IntoIterator<Item = ExitCode>) -> Option<ExitCode> {
    codes.into_iter().min_by_key(|code| badness(*code))
}

/// What a summary row says of a record that folded: its stage, the number of tests it speaks
/// of, and the count of each verdict word ([`output::verdict_counts`]).
pub(crate) struct Verdicts {
    pub(crate) source: Source,
    pub(crate) tests: usize,
    pub(crate) words: Vec<(String, usize)>,
}

/// The counts of the words: `, <word> <n>` for each.
fn counts(words: &[(String, usize)]) -> String {
    words
        .iter()
        .map(|(word, n)| format!(", {word} {n}"))
        .collect()
}

/// The summary row of a profile that was run (20.7.1): with the verdicts of its record when it
/// folded (`[<단계>] 요약 <이름>: 종료 <코드>, 테스트 <n>, <낱말> <k>…, 기록: <폴더>`), without them
/// when the run folder holds no record that folds (`요약 <이름>: 종료 <코드>, 기록: <폴더>`), and
/// `요약 <이름>: 종료 <코드>, 기록 없음` when the run made no folder. No verdict word stands
/// without its stage label (ux 3).
pub(crate) fn ran_row(
    name: &str,
    code: ExitCode,
    folder: Option<&Path>,
    verdicts: Option<&Verdicts>,
) -> String {
    let code = code as u8;
    match (folder, verdicts) {
        (Some(folder), Some(verdicts)) => {
            let stage = output::stage(verdicts.source);
            let counted = counts(&verdicts.words);
            crate::console_format!(
                "[{stage}] Summary {name}: exit {code}, tests {}{counted}, Record: {}",
                "[{stage}] 요약 {name}: 종료 {code}, 테스트 {}{counted}, 기록: {}",
                verdicts.tests,
                folder.display()
            )
        }
        (Some(folder), None) => crate::console_format!(
            "Summary {name}: exit {code}, Record: {}",
            "요약 {name}: 종료 {code}, 기록: {}",
            folder.display()
        ),
        (None, _) => crate::console_format!(
            "Summary {name}: exit {code}, No record",
            "요약 {name}: 종료 {code}, 기록 없음"
        ),
    }
}

/// The summary row of a profile that was not run because a signal ended an earlier run: 미평가
/// with that end's word (7.6), under the stage label of the runs (`source`).
pub(crate) fn not_run_row(name: &str, end: NotRunReason, source: Source) -> String {
    let stage = output::stage(source);
    crate::console_format!(
        "[{stage}] Summary {name}: Not evaluated ({})",
        "[{stage}] 요약 {name}: 미평가({})",
        output::not_run_word_in(crate::presentation::language(), end)
    )
}

/// The verdicts of the record in `folder`, read back and folded again: the record is the truth
/// of the row as it is of the result lines. `None` when it does not fold.
fn verdicts_of(folder: &Path) -> Option<Verdicts> {
    let read = hbs_run_store::fold_run(folder).ok()?;
    let (tests, words) = output::verdict_counts(&read.result);
    Some(Verdicts {
        source: read.result.source,
        tests,
        words,
    })
}

/// `hbs run … --simulated` with two or more `--dut` (judgment D-28, `hbs_cli.md` 20.7.1): each
/// profile is run as [`run_console`](crate::run_console) runs one (with the console and power
/// notifications of its run), its result lines on `out` and its messages on `err`; then a
/// summary row per profile on `out`, in the order given. The answer is the worst code of the
/// profiles ([`worst`]). When the rows cannot be written, the `Output` line of 8.5 goes to `err`
/// and the error carries that code.
pub fn run_profiles(
    request: &EachProfile<RunRequest>,
    install: &Install,
    limits: &HostLimits,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ExitCode, CliError> {
    let rows = run_turns(request, out, err, &mut |each, out, err| {
        let (result, bridge) =
            crate::stage_three::run_console_observed(each, install, limits, tool_version, out, err);
        Turn {
            code: result.unwrap_or_else(|error| error.exit_code()),
            folder: bridge
                .identity()
                .map(|started| PathBuf::from(started.directory)),
            signal: bridge.console_signal(),
        }
    });
    let source = request.request.target.source();
    let mut summary = String::new();
    for row in &rows {
        let line = match row {
            Row::Ran { name, turn } => {
                let verdicts = turn.folder.as_deref().and_then(verdicts_of);
                ran_row(name, turn.code, turn.folder.as_deref(), verdicts.as_ref())
            }
            Row::NotRun { name, end } => not_run_row(name, *end, source),
        };
        summary.push_str(&line);
        summary.push('\n');
    }
    let code = worst(rows.iter().filter_map(|row| match row {
        Row::Ran { turn, .. } => Some(turn.code),
        Row::NotRun { .. } => None,
    }))
    .unwrap_or(ExitCode::NothingRan);
    match out.write_all(summary.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => Ok(code),
        Err(error) => {
            let detail = error.to_string();
            say(err, &text::output(&detail));
            Err(CliError::Output { detail, code })
        }
    }
}

/// The summary row of one profile's check (20.5.3): `[정적 검사] 요약 <이름>: 종료 <코드>, 테스트
/// <n>, 건너뜀(<이유>) <k>…` when it checked, `요약 <이름>: 종료 <코드>` when it stopped at its load.
pub(crate) fn checked_row(name: &str, checked: Result<&Checked, &CliError>) -> String {
    match checked {
        Ok(checked) => {
            let stage = crate::presentation::label("Static check", "정적 검사");
            let code = checked.code as u8;
            let counted = counts(&checked.skipped);
            crate::console_format!(
                "[{stage}] Summary {name}: exit {code}, tests {}{counted}",
                "[{stage}] 요약 {name}: 종료 {code}, 테스트 {}{counted}",
                checked.tests
            )
        }
        Err(error) => {
            let code = error.exit_code() as u8;
            crate::console_format!("Summary {name}: exit {code}", "요약 {name}: 종료 {code}")
        }
    }
}

/// `hbs check` with two or more `--dut` (judgment D-28, `hbs_cli.md` 20.5.3): each profile is
/// checked as [`check`](crate::check) checks one, after the line of its turn on `err`, its output
/// beginning with the line that names the profile; then a summary row per profile on `out`. A
/// profile whose load stopped is the first such error (exit code 2) once every profile was
/// checked and the rows were written; otherwise `Findings` when one profile has findings.
pub fn check_profiles(
    request: &EachProfile<CheckRequest>,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    let of = request.duts.len();
    let mut results: Vec<(String, Result<Checked, CliError>)> = Vec::with_capacity(of);
    for (index, dut) in request.duts.iter().enumerate() {
        say(err, &marker(index + 1, of, dut));
        let mut each = request.request.clone();
        each.dut = dut.clone();
        results.push((shown_name(dut), check_one(&each, install, out, err, true)));
    }
    let mut summary = String::new();
    for (name, checked) in &results {
        summary.push_str(&checked_row(name, checked.as_ref()));
        summary.push('\n');
    }
    if let Err(error) = out.write_all(summary.as_bytes()).and_then(|()| out.flush()) {
        say(err, &text::output(&error.to_string()));
    }
    let mut code = CheckCode::Clean;
    for (_, checked) in results {
        match checked {
            Err(error) => return Err(error),
            Ok(checked) if checked.code == CheckCode::Findings => code = CheckCode::Findings,
            Ok(_) => {}
        }
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    //! The loop of the runs of several profiles without a process (20.7.1): the request each
    //! profile is run with, the stop after a signal, the worst code and the words of the rows.
    //! Each test names the slip it catches.

    use std::path::{Path, PathBuf};

    use hbs_engine::RunTarget;
    use hbs_record::{ExitCode, NotRunReason};
    use hbs_schema::Source;

    use super::{Row, Turn, Verdicts, not_run_row, ran_row, run_turns, worst};
    use crate::ConsoleSignal;
    use crate::command::{EachProfile, InputRef, RunRequest};

    fn given(path: &str) -> InputRef {
        InputRef {
            path: PathBuf::from(path),
            expected: None,
        }
    }

    fn request(duts: &[&str]) -> EachProfile<RunRequest> {
        EachProfile {
            request: RunRequest {
                tests: vec![given(r"tests\all.hbt")],
                dut: given(duts[0]),
                target: RunTarget::Simulated,
                out: PathBuf::from(r"C:\기록 폴더"),
                selection: Default::default(),
                images: Vec::new(),
                require: None,
                expected: None,
                suite: None,
            },
            duts: duts.iter().map(|dut| given(dut)).collect(),
        }
    }

    /// Each profile is run once, in the order given, with its own `dut` and its own folder
    /// `<out>\<name>`; a file name that gives no profile name keeps `out` (its load stops at
    /// A4); the line of each turn goes to the error stream first. Slips: one request for every
    /// profile, the first profile's folder for all, another order, a profile dropped, a file
    /// given twice run once, no line before a turn.
    #[test]
    fn each_profile_is_run_with_its_own_profile_and_folder_in_order() {
        crate::presentation::korean_transcript();
        let request = request(&[
            r"duts\nova_a.dut.toml",
            r"duts\orion.dut.toml",
            r"duts\nova_a.dut.toml",
            r"duts\board.toml",
        ]);
        let mut seen: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut err = Vec::new();
        let rows = run_turns(&request, &mut Vec::new(), &mut err, &mut |each, _, _| {
            seen.push((each.dut.path.clone(), each.out.clone()));
            Turn {
                code: ExitCode::Clean,
                folder: None,
                signal: None,
            }
        });
        assert_eq!(
            seen,
            [
                (r"duts\nova_a.dut.toml", r"C:\기록 폴더\nova_a"),
                (r"duts\orion.dut.toml", r"C:\기록 폴더\orion"),
                (r"duts\nova_a.dut.toml", r"C:\기록 폴더\nova_a"),
                (r"duts\board.toml", r"C:\기록 폴더"),
            ]
            .map(|(dut, out)| (PathBuf::from(dut), PathBuf::from(out)))
        );
        let names: Vec<&str> = rows
            .iter()
            .map(|row| match row {
                Row::Ran { name, .. } | Row::NotRun { name, .. } => name.as_str(),
            })
            .collect();
        assert_eq!(names, ["nova_a", "orion", "nova_a", r"duts\board.toml"]);
        assert_eq!(
            String::from_utf8(err).unwrap(),
            "hbs: DUT 프로필 1/4: duts\\nova_a.dut.toml\nhbs: DUT 프로필 2/4: duts\\orion.dut.toml\nhbs: DUT 프로필 3/4: duts\\nova_a.dut.toml\nhbs: DUT 프로필 4/4: duts\\board.toml\n"
        );
    }

    /// A console or power signal that reached a profile's run ends the turns: the later
    /// profiles are not run and their rows name the end the signal makes (정지, 안전 상태로,
    /// 절전). Slips: the next profile run after a Ctrl+C, the profile that took the signal
    /// dropped, another end word.
    #[test]
    fn a_signal_ends_the_turns_after_the_run_it_reached() {
        crate::presentation::korean_transcript();
        for (signal, end) in [
            (ConsoleSignal::Interrupt, NotRunReason::Stopped),
            (ConsoleSignal::Break, NotRunReason::Stopped),
            (ConsoleSignal::Close, NotRunReason::SafetyRequested),
            (ConsoleSignal::Logoff, NotRunReason::SafetyRequested),
            (ConsoleSignal::Shutdown, NotRunReason::SafetyRequested),
            (ConsoleSignal::Suspend, NotRunReason::Suspended),
        ] {
            let request = request(&["a.dut.toml", "b.dut.toml", "c.dut.toml"]);
            let mut runs = 0;
            let rows = run_turns(
                &request,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut |_, _, _| {
                    runs += 1;
                    Turn {
                        code: ExitCode::Errored,
                        folder: None,
                        signal: (runs == 2).then_some(signal),
                    }
                },
            );
            assert_eq!(runs, 2, "{signal:?}");
            assert_eq!(
                rows[2],
                Row::NotRun {
                    name: "c".to_owned(),
                    end
                },
                "{signal:?}"
            );
            assert!(matches!(rows[1], Row::Ran { .. }), "{signal:?}");
        }
        assert_eq!(
            not_run_row("c", NotRunReason::Stopped, Source::Simulated),
            "[시뮬레이션 실행] 요약 c: 미평가(정지)"
        );
    }

    /// The order of 20.7.1: 4, 2, 1, 0, then 3; 3 only when every profile is 3. Slips: the
    /// numeric maximum (3 over 1 and 2), a profile that ran nothing hiding one that passed, the
    /// first code taken.
    #[test]
    fn the_exit_code_is_the_worst_in_the_order_of_the_record() {
        use ExitCode::{Clean, Errored, Failed, NothingRan, Unconfirmed};
        assert_eq!(worst([Clean, NothingRan]), Some(Clean));
        assert_eq!(worst([NothingRan, NothingRan]), Some(NothingRan));
        assert_eq!(worst([NothingRan, Failed, Clean]), Some(Failed));
        assert_eq!(worst([Failed, Errored, NothingRan]), Some(Errored));
        assert_eq!(worst([Errored, Unconfirmed, Failed]), Some(Unconfirmed));
        assert_eq!(worst([Clean, Clean]), Some(Clean));
        assert_eq!(worst([]), None);
    }

    /// The words of a row: the stage label before the verdict counts, the record folder last,
    /// no stage label where no verdict stands. Slips: the counts without the stage, a missing
    /// folder said as a folder, the folder before the counts.
    #[test]
    fn a_row_says_the_profile_its_code_its_verdicts_and_its_folder() {
        crate::presentation::korean_transcript();
        let folder = Path::new(r"C:\기록 폴더\orion\20261126T010203Z-00000001");
        let verdicts = Verdicts {
            source: Source::Simulated,
            tests: 5,
            words: vec![
                ("통과".to_owned(), 4),
                ("건너뜀(필요한 기능 없음)".to_owned(), 1),
            ],
        };
        assert_eq!(
            ran_row("orion", ExitCode::Clean, Some(folder), Some(&verdicts)),
            "[시뮬레이션 실행] 요약 orion: 종료 0, 테스트 5, 통과 4, 건너뜀(필요한 기능 없음) 1, 기록: C:\\기록 폴더\\orion\\20261126T010203Z-00000001"
        );
        let refused = Verdicts {
            source: Source::Simulated,
            tests: 0,
            words: Vec::new(),
        };
        assert_eq!(
            ran_row("orion", ExitCode::Errored, Some(folder), Some(&refused)),
            "[시뮬레이션 실행] 요약 orion: 종료 2, 테스트 0, 기록: C:\\기록 폴더\\orion\\20261126T010203Z-00000001"
        );
        assert_eq!(
            ran_row("orion", ExitCode::Unconfirmed, Some(folder), None),
            "요약 orion: 종료 4, 기록: C:\\기록 폴더\\orion\\20261126T010203Z-00000001"
        );
        assert_eq!(
            ran_row("nova_x", ExitCode::Errored, None, None),
            "요약 nova_x: 종료 2, 기록 없음"
        );
    }
}
