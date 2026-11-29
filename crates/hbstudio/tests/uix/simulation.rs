//! Only in-memory observations and recorded inputs. No engine, ACP peer or transport is started.
type Result<T> = std::result::Result<T, String>;
use gpui::{App, Entity};
use hbs_runs::{Known, RunInputFile};
use hbs_schema::{ClockName, Nanos, Origin, Source, TimeInterval};
use hbs_station::monitor::{
    MonitorReading, MonitorSession, MonitorShown, MonitorSnapshot, MonitorUpdate, RunMonitor,
};
use hbs_workspace::{AnalysisInput, DocumentSnapshot, RunInputsState};
use hbstudio::Assembly;
use std::{path::Path, sync::Arc};

fn document(app: &Assembly, cx: &App) -> Result<Arc<DocumentSnapshot>> {
    let docs = app.models().documents().read(cx);
    docs.ids()
        .first()
        .and_then(|id| docs.snapshot(*id))
        .ok_or_else(|| "Missing scene document".into())
}

fn input(file: &AnalysisInput) -> RunInputFile {
    RunInputFile {
        path: file.path.clone(),
        digest: file.digest.clone(),
    }
}

pub fn halt(app: &Entity<Assembly>, project: &Path, cx: &mut App) -> Result<()> {
    let models = app.read(cx).models();
    let runs = models.runs().cloned().ok_or("Runs missing")?;
    let station = models.station().cloned().ok_or("Station missing")?;
    let doc = document(app.read(cx), cx)?;
    let inputs = models
        .analysis()
        .ok_or("Analysis missing")?
        .read(cx)
        .run_inputs(doc.id);
    let RunInputsState::Ready(saved) = inputs else {
        return Err(format!("Simulation scene needs saved inputs: {inputs:?}"));
    };
    let mut snapshot = hbs_runs::fixtures::paused_debug(false);
    let run = Arc::make_mut(snapshot.current.as_mut().ok_or("No fixture run")?);
    let req = Arc::make_mut(&mut run.request);
    req.file = input(&saved.test);
    req.input_digest = saved.digest.clone();
    req.inputs = saved.files.iter().map(input).collect();
    req.profile_chain = saved.profile_chain.iter().map(input).collect();
    req.out = project.join(".hbstudio/runs").into();
    run.folder = Some(req.out.join("20260102T000000Z-debug").into());
    snapshot.last = Some(run.request.clone());
    let debug = Arc::make_mut(run.debug.as_mut().ok_or("No fixture halt")?);
    let line_number = |prefix: &str| -> Result<u32> {
        doc.text
            .as_str()
            .lines()
            .position(|s| s.trim_start().starts_with(prefix))
            .and_then(|i| u32::try_from(i + 1).ok())
            .ok_or_else(|| format!("Fixture line missing: {prefix}"))
    };
    let make_step = |line, path| hbs_schema::StepRef {
        input: saved.test.digest.clone(),
        line,
        path,
    };
    use hbs_schema::ScopeSeg::{File, Step, Test};
    let at_test = make_step(
        line_number("test Boot banner and current")?,
        vec![File, Test(1)],
    );
    let at_step = make_step(
        line_number("step Start the target")?,
        vec![File, Test(1), Step(1)],
    );
    let at_assert = make_step(line_number("expect uart.line")?, at_step.path.clone());
    debug.step = Some(at_assert.clone());
    debug.frames = vec![
        hbs_runs::Frame {
            kind: Known::Known(hbs_runs::FrameKind::Test),
            title: "Boot banner and current".into(),
            step: at_test,
            iteration: vec![],
        },
        hbs_runs::Frame {
            kind: Known::Known(hbs_runs::FrameKind::Step),
            title: "Start the target".into(),
            step: at_step,
            iteration: vec![],
        },
    ];
    run.frames = debug.frames.clone().into();
    debug.inspection = Some(hbs_runs::Inspection {
        held: vec![],
        held_omitted: 0,
        targets: vec![hbs_runs::TargetEntry {
            role: "probe".into(),
            outcome: None,
            state: None,
        }],
        targets_omitted: 0,
        observers: vec![hbs_runs::ObserverEntry {
            mode: Known::Known(hbs_runs::ObserverMode::Expect),
            role: "uart".into(),
            reading: "line".into(),
            step: at_assert,
            from: Some(Nanos(800_000_000)),
        }],
        observers_omitted: 0,
    });
    let generation = run.generation;
    let name = run.engine_run.clone().ok_or("No fixture run identifier")?;
    let session = MonitorSession::Run(name.to_string());
    let now = Nanos(840_000_000);
    let reading = |role: &str, name: &str, field: &str, value| MonitorReading {
        role: role.into(),
        reading: name.into(),
        field: field.into(),
        value: Some(value),
        origin: Known::Known(Origin::Measured),
        source: Known::Known(Source::Simulated),
        clock: Known::Known(ClockName::Virtual),
        interval: Some(TimeInterval {
            earliest: Some(Nanos(800_000_000)),
            latest: now,
        }),
    };
    let batch = MonitorUpdate {
        session: session.clone(),
        sequence: 1,
        at: now,
        clock: Known::Known(ClockName::Virtual),
        readings: vec![
            reading(
                "uart",
                "line",
                "text",
                hbs_station::EvidenceValue::Text("BOOT ecu_a".into()),
            ),
            reading(
                "main",
                "current",
                "value",
                hbs_station::EvidenceValue::Quantity {
                    value: hbs_schema::Decimal::parse("0.21").map_err(|e| format!("{e:?}"))?,
                    unit: "A".into(),
                },
            ),
        ],
        device: None,
        console: vec![],
        issues: vec![],
        lost: 0,
    };
    debug.at = Some((Known::Known(ClockName::Virtual), now));
    station.update(cx, |s, cx| {
        let mut state = (*s.snapshot()).clone();
        state.generation = generation;
        state.monitor_shown = MonitorShown::Run;
        state.run_monitor = Some(Arc::new(RunMonitor {
            generation,
            run: name,
            monitor: Arc::new(MonitorSnapshot {
                session: Some(session),
                batches: [Arc::new(batch)].into(),
                ..Default::default()
            }),
        }));
        hbs_station::fixtures::publish(s, state, cx);
    });
    runs.update(cx, |r, cx| hbs_runs::fixtures::publish(r, snapshot, cx));
    Ok(())
}

pub fn conversation(app: &Entity<Assembly>, project: &Path, cx: &mut App) -> Result<()> {
    use hbs_assist::{
        Agent, AgentInputs, AttachmentId, Proposal, ReviewFile, ReviewSnapshot, acp,
        proposal::{Assessment, ReviewKind, ReviewRefusal, ReviewedDocument},
    };
    let a = app.read(cx);
    let doc = document(a, cx)?;
    let assist = a.models().assist().clone();
    let context = a
        .models()
        .analysis()
        .ok_or("No analysis")?
        .read(cx)
        .review_context(cx)
        .map_err(|e| format!("{e:?}"))?;
    let bytes = doc.text.as_str().replacen("within 3 s", "within 5 s", 1);
    let target = hbs_text::TextDocument::parse(bytes.as_bytes()).map_err(|e| format!("{e:?}"))?;
    let id = AttachmentId(1);
    let proposal = Proposal {
        id,
        base_revision: doc.revision,
        base: doc.text.clone(),
        target: Arc::new(target),
    };
    let comparison = ReviewedDocument::prepare(proposal, ReviewKind::Script, |edit| {
        context
            .compare_inputs(&doc.path, &doc.text, &doc.path, &doc.text, edit)
            .map(|(impact, _)| Assessment::from_plan(impact))
            .map_err(|why| {
                ReviewRefusal::Explained(
                    hbs_assist::Caption::new("Analysis", "분석"),
                    format!("{why:?}"),
                )
            })
    });
    let review = ReviewSnapshot::prepare(vec![ReviewFile {
        id,
        name: "tests/boot.hbt".into(),
        comparison,
    }]);
    // Only the presentation model sees this line. It is never passed to a peer or executed.
    let line = Agent::Claude
        .resolve(AgentInputs {
            claude: Ok(project.join("example-adapter.exe")),
            copilot: Err(()),
            codex: Err(()),
            local_app_data: Err(()),
        })
        .map_err(|e| format!("{e:?}"))?;
    let mut replay = acp::ReplayDecoder::new("example".into());
    let permission = replay
        .event(include_str!(
            "../../../../fixtures/s6/acp/titled-permission.json"
        ))
        .map_err(|e| format!("{e:?}"))?;
    assist.update(cx, |model, cx| {
        let ticket = model.ask_to_launch(line, cx).ok_or("Missing preview")?;
        model
            .accept_launch(&ticket, cx)
            .ok_or("Missing preview ticket")?;
        if !model.opened(&ticket, cx) {
            return Err("Session model refused the fixture".into());
        }
        let turn = model
            .begin_prompt("Change the boot timeout to 5 s.".into(), cx)
            .ok_or("Missing turn")?;
        if !model.observe_turn(&turn, &acp::DisplayEvent::decode(Arc::new(permission)), cx) {
            return Err("Turn model refused the fixture".into());
        }
        if !model.publish_review(&model.review(), review, cx) {
            return Err("Review changed before publication".into());
        }
        Ok(())
    })
}
