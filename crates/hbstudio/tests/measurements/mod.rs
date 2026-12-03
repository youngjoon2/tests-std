//! CPU-side measurements using the same assembly and the in-memory GPUI platform as the Studio tests.
use gpui::{
    EntityInputHandler, Focusable, InputEvent, Keystroke, Modifiers, ScrollDelta, ScrollEvent,
    TestAppContext, TouchPhase, VisualTestContext, point, px, size,
};
use hbs_testkit::measurement::Stats;
use hbs_workspace::{AppFolders, NavTarget, PackPlaceInputs};
use hbstudio::{
    AppInputs, Assembly, COMMAND_VIEW_DIAGRAM, COMMAND_VIEW_SOURCE, COMMAND_VIEW_STEPS,
};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

pub fn measure(samples: usize) -> Result<String, String> {
    let scratch = hbs_testkit::scratch_dir("studio-measure");
    let result = measure_in(&scratch, samples);
    fs::remove_dir_all(&scratch).map_err(|e| e.to_string())?;
    result
}
fn measure_in(root: &Path, samples: usize) -> Result<String, String> {
    let project = root.join("project");
    let dirs = [
        root.join("roaming"),
        root.join("local"),
        project.clone(),
        root.join("packs"),
    ];
    for dir in &dirs {
        fs::create_dir(dir).map_err(|e| e.to_string())?;
    }
    let path = project.join("measure.hbt");
    let dut = project.join("example.dut.toml");
    fs::write(&dut, "schema = 1\nname = 'example'\n").map_err(|e| e.to_string())?;
    let mut source = String::from("# measured document\ntest Measurement\n");
    for i in 0..4_999 {
        source.push_str(&format!("  step Item {i}\n    wait 1 ms\n"));
    }
    fs::write(&path, &source).map_err(|e| e.to_string())?;
    let sizes = [size(px(1280.), px(800.)), size(px(1120.), px(720.))];
    let warmup = samples.min(10);
    let mut times = BTreeMap::<&str, Vec<Duration>>::new();
    let app = TestAppContext::single();
    let inputs = AppInputs::new(Ok(AppFolders {
        roaming: Arc::from(dirs[0].as_path()),
        local: Arc::from(dirs[1].as_path()),
    }))
    .with_pack_places(PackPlaceInputs::new(Arc::from(
        hbs_workspace::fixtures::product_place().as_path(),
    )));
    let first = Instant::now();
    let assembly = app
        .update(|cx| Assembly::start(inputs, cx))
        .map_err(|e| format!("{e:?}"))?;
    app.run_until_parked();
    let handle = assembly
        .read_with(&app, |a, _| a.main_window())
        .ok_or("Main window absent")?;
    let mut visual = VisualTestContext::from_window(handle, &app);
    visual.update(|w, cx| w.draw(cx).clear(cx));
    times.insert(
        "R4 start to first submitted studio frame",
        vec![first.elapsed()],
    );
    visual.simulate_resize(sizes[0]);
    app.update(|cx| assembly.update(cx, |a, cx| a.open_folder(&project, cx)))
        .map_err(|e| format!("{e:?}"))?;
    app.run_until_parked();
    app.update(|cx| {
        assembly.update(cx, |a, cx| {
            a.models().context().update(cx, |c, cx| {
                c.set(
                    Some(dut.as_path().into()),
                    None,
                    Some(hbs_workspace::Target::Simulation),
                    cx,
                )
            })
        })
    });
    let started = Instant::now();
    app.update(|cx| assembly.update(cx, |a, cx| a.open_document(&path, NavTarget::Start, cx)));
    app.run_until_parked();
    let (doc, analysis, documents, shell) = assembly.read_with(&app, |a, cx| {
        let documents = a.models().documents().clone();
        Ok::<_, String>((
            *documents
                .read(cx)
                .ids()
                .first()
                .ok_or("Document did not open")?,
            a.models().analysis().ok_or("Analysis unavailable")?.clone(),
            documents,
            a.shell().ok_or("Shell absent")?,
        ))
    })?;
    let current = || analysis.read_with(&app, |a, _| a.snapshot(doc));
    let initial = current().ok_or("Missing initial analysis")?;
    if initial.plan.as_ref().is_none_or(|p| p.tests().len() != 1) {
        return Err("Measurement document did not produce its test plan".into());
    }
    times.insert(
        "R4 open to current parsed and planned document",
        vec![started.elapsed()],
    );
    let tab = assembly
        .read_with(&app, |a, _| a.tab_of(doc))
        .ok_or("Tab absent")?;
    for (command, label) in [
        (COMMAND_VIEW_SOURCE, "R1 source scroll"),
        (COMMAND_VIEW_DIAGRAM, "R1 diagram scroll"),
        (COMMAND_VIEW_STEPS, "R1 step cards scroll"),
    ] {
        visual
            .update(|w, cx| shell.update(cx, |s, cx| s.run_command(command, w, cx)))
            .map_err(|e| format!("{e:?}"))?;
        visual.run_until_parked();
        if command == COMMAND_VIEW_DIAGRAM
            && !assembly.read_with(&app, |a, cx| {
                a.diagram_view(&tab)
                    .is_some_and(|v| v.read(cx).frame(cx).chain.is_some())
            })
        {
            return Err("Diagram projection absent".into());
        }
        if command == COMMAND_VIEW_STEPS
            && !assembly.read_with(&app, |a, cx| {
                a.steps_view(&tab)
                    .is_some_and(|v| !v.read(cx).frame(cx).cards.is_empty())
            })
        {
            return Err("Card projection absent".into());
        }
        let viewport = || {
            let from_rows = |rows: &[hbs_ui::tree::TreeRowFrame]| {
                Some((
                    rows.first()?.index as i64,
                    rows.get(rows.len() / 2)?.bounds.center(),
                ))
            };
            assembly.read_with(&app, |a, cx| match command {
                COMMAND_VIEW_SOURCE => a.source_view(&tab).and_then(|v| {
                    let frame = v.read(cx).frame(cx);
                    let editor = frame.editor();
                    Some((f32::from(editor.scroll.y) as i64, editor.text?.center()))
                }),
                COMMAND_VIEW_STEPS => a.steps_view(&tab).and_then(|v| {
                    let rows = v.read(cx).painted_slots();
                    Some((
                        rows.first()?.index as i64,
                        rows.get(rows.len() / 2)?.bounds.center(),
                    ))
                }),
                _ => a
                    .diagram_view(&tab)
                    .and_then(|v| from_rows(&v.read(cx).frame(cx).painted)),
            })
        };
        let focus = assembly
            .read_with(&app, |a, cx| match command {
                COMMAND_VIEW_SOURCE => a.source_view(&tab).map(|v| {
                    hbs_view_source::fixtures::widget::editor_of(v.read(cx))
                        .read(cx)
                        .focus_handle(cx)
                }),
                COMMAND_VIEW_STEPS => a.steps_view(&tab).map(|v| v.read(cx).focus_handle(cx)),
                _ => a.diagram_view(&tab).map(|v| v.read(cx).focus_handle(cx)),
            })
            .ok_or("Missing focus target")?;
        visual.update(|w, cx| {
            w.focus(&focus, cx);
            w.draw(cx).clear(cx)
        });
        let selection = || {
            assembly.read_with(&app, |a, cx| match command {
                COMMAND_VIEW_SOURCE => a.source_view(&tab).and_then(|v| {
                    let f = v.read(cx).frame(cx);
                    f.editor().caret.map(|_| f.selection().head)
                }),
                COMMAND_VIEW_STEPS => a.steps_view(&tab).and_then(|v| {
                    v.read(cx)
                        .painted_slots()
                        .iter()
                        .find(|r| r.selected)
                        .map(|r| r.index)
                }),
                _ => a.diagram_view(&tab).and_then(|v| {
                    v.read(cx)
                        .frame(cx)
                        .painted
                        .iter()
                        .find(|r| r.selected)
                        .map(|r| r.index)
                }),
            })
        };
        let (frame_label, input_label) = match command {
            COMMAND_VIEW_SOURCE => ("R1 source keyboard frame", "R2 source navigation to frame"),
            COMMAND_VIEW_STEPS => (
                "R1 step cards keyboard frame",
                "R2 step cards navigation to frame",
            ),
            _ => (
                "R1 diagram keyboard frame",
                "R2 diagram navigation to frame",
            ),
        };
        for i in 0..warmup + samples {
            let before = selection();
            let key = Keystroke::parse(if i < 2 || i % 2 == 1 { "down" } else { "up" })
                .map_err(|e| e.to_string())?;
            let (cpu, latency) = visual.update(|w, cx| {
                let start = Instant::now();
                w.dispatch_keystroke(key, cx);
                let frame = Instant::now();
                w.draw(cx).clear(cx);
                (frame.elapsed(), start.elapsed())
            });
            if selection().is_none() || selection() == before {
                return Err(format!(
                    "{input_label}: key did not move the painted selection ({before:?} → {:?})",
                    selection()
                ));
            }
            if i >= warmup {
                times.entry(frame_label).or_default().push(cpu);
                times.entry(input_label).or_default().push(latency);
            }
            visual.run_until_parked();
        }
        let mut moved = false;
        for i in 0..warmup + samples {
            let (before, position) =
                viewport().ok_or_else(|| format!("{label}: no painted viewport"))?;
            let start = Instant::now();
            visual.update(|w, cx| {
                w.dispatch_event(
                    ScrollEvent {
                        position,
                        delta: ScrollDelta::Pixels(point(
                            px(0.),
                            px(if i % 2 == 0 { -240. } else { 240. }),
                        )),
                        modifiers: Modifiers::none(),
                        touch_phase: TouchPhase::Moved,
                        source: gpui::ScrollSource::default(),
                    }
                    .to_platform_input(),
                    cx,
                );
                w.draw(cx).clear(cx);
            });
            if i >= warmup {
                times.entry(label).or_default().push(start.elapsed());
            }
            visual.run_until_parked();
            moved |= viewport().is_some_and(|(after, _)| after != before);
            let start = Instant::now();
            visual.simulate_resize(sizes[i % 2]);
            visual.update(|w, cx| w.draw(cx).clear(cx));
            if i >= warmup {
                times
                    .entry("R5 resize and submit frame")
                    .or_default()
                    .push(start.elapsed());
            }
        }
        if !moved {
            return Err(format!("{label}: visible position did not change"));
        }
    }
    visual
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command(COMMAND_VIEW_SOURCE, w, cx)))
        .map_err(|e| format!("{e:?}"))?;
    visual.run_until_parked();
    let part = assembly
        .read_with(&app, |a, _| a.source_view(&tab))
        .ok_or("Source view absent")?;
    let editor = part.read_with(&app, |v, _| hbs_view_source::fixtures::widget::editor_of(v));
    visual.update(|w, cx| {
        let target = NavTarget::Range {
            range: hbs_text::ByteRange { start: 2, end: 2 },
            revision: None,
        };
        part.update(cx, |v, cx| v.reveal(&target, w, cx))
            .map_err(|e| format!("{e:?}"))?;
        w.focus(&editor.read(cx).focus_handle(cx), cx);
        Ok::<_, String>(())
    })?;
    visual.run_until_parked();
    // Plan and diagnostics are published atomically by Analysis. The two views
    // finish their own background projections and notify independently.
    let published = std::rc::Rc::new(std::cell::RefCell::new(BTreeMap::new()));
    let (diagram, steps) = assembly.read_with(&app, |a, _| {
        Ok::<_, String>((
            a.diagram_view(&tab).ok_or("Diagram absent")?,
            a.steps_view(&tab).ok_or("Steps absent")?,
        ))
    })?;
    let _observers = app.update(|cx| {
        let a = published.clone();
        let plan = cx.subscribe(
            &analysis,
            move |_, event: &hbs_workspace::AnalysisEvent, _| {
                if let hbs_workspace::AnalysisEvent::Updated { id, analysis } = event
                    && *id == doc
                {
                    let now = Instant::now();
                    a.borrow_mut()
                        .insert("R3 edit to current check", (analysis.key.revision, now));
                    if analysis.plan.is_some() {
                        a.borrow_mut()
                            .insert("R3 edit to current plan", (analysis.key.revision, now));
                    }
                }
            },
        );
        let d = published.clone();
        let diagram = cx.observe(&diagram, move |v, cx| {
            let f = v.read(cx).frame(cx);
            if f.state == hbs_workspace::DerivedState::Current
                && let Some(k) = f.key
            {
                let mut times = d.borrow_mut();
                let v = times
                    .entry("R3 edit to current diagram")
                    .or_insert((k.revision, Instant::now()));
                if v.0 != k.revision {
                    *v = (k.revision, Instant::now());
                }
            }
        });
        let c = published.clone();
        let cards = cx.observe(&steps, move |v, cx| {
            let f = v.read(cx).frame(cx);
            if f.state == hbs_workspace::DerivedState::Current
                && let Some(k) = f.key
            {
                let mut times = c.borrow_mut();
                let v = times
                    .entry("R3 edit to current step cards")
                    .or_insert((k.revision, Instant::now()));
                if v.0 != k.revision {
                    *v = (k.revision, Instant::now());
                }
            }
        });
        (plan, diagram, cards)
    });
    for i in 0..warmup + samples {
        published.borrow_mut().clear();
        let before = documents
            .read_with(&app, |d, _| d.snapshot(doc))
            .ok_or("Document absent")?;
        let started = Instant::now();
        visual.update(|w, cx| {
            w.dispatch_keystroke(Keystroke::parse("x").map_err(|e| e.to_string())?, cx);
            w.draw(cx).clear(cx);
            Ok::<_, String>(())
        })?;
        let typed = started.elapsed();
        let after = documents
            .read_with(&app, |d, _| d.snapshot(doc))
            .ok_or("Edited document absent")?;
        if after.text.as_bytes().len() != before.text.as_bytes().len() + 1 {
            return Err("Key did not edit the measured document".into());
        }
        visual.run_until_parked();
        if current().is_none_or(|a| a.key.revision != after.revision || a.plan.is_none()) {
            return Err("Analysis did not reach the edited revision".into());
        }
        if i >= warmup {
            times
                .entry("R2 key to submitted frame")
                .or_default()
                .push(typed);
            for label in [
                "R3 edit to current plan",
                "R3 edit to current check",
                "R3 edit to current diagram",
                "R3 edit to current step cards",
            ] {
                let stamps = published.borrow();
                let (_, at) = stamps
                    .get(label)
                    .filter(|(r, _)| *r == after.revision)
                    .ok_or_else(|| format!("{label}: edited revision not published"))?;
                times
                    .entry(label)
                    .or_default()
                    .push(at.duration_since(started));
            }
        }
        let started = Instant::now();
        visual.update(|w, cx| {
            editor.update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, "한", Some(1..1), w, cx)
            });
            w.draw(cx).clear(cx);
        });
        let elapsed = started.elapsed();
        if !editor.read_with(&app, |e, _| e.composition().is_some()) {
            return Err("Composition was not active in submitted frame".into());
        }
        if i >= warmup {
            times
                .entry("R2 Korean composition to submitted frame")
                .or_default()
                .push(elapsed);
        }
        visual.update(|w, cx| editor.update(cx, |e, cx| e.unmark_text(w, cx)));
        visual.run_until_parked();
    }
    // Measure successful conversions on a second, representable 10k-line input.
    // Source editing timings above use their original document and editor.
    use hbs_workspace::scenario_file::{Format, convert};
    let mut csv = String::from(hbs_plan::scenario_csv::HEADER);
    let mut hbt = String::from("test 1\n  on fail continue\n");
    for i in 1..=4_999 {
        csv.push_str(&format!("\n1,{i},Wait,waitTime=1,0,"));
        hbt.push_str(&format!("  step {i}\n    wait 1 ms\n"));
    }
    csv.push('\n');
    let cd = hbs_text::TextDocument::parse(csv.as_bytes()).map_err(|e| format!("{e:?}"))?;
    let hd = hbs_text::TextDocument::parse(hbt.as_bytes()).map_err(|e| format!("{e:?}"))?;
    let reg = assembly
        .read_with(&app, |a, cx| {
            match &*a.models().registries()?.read(cx).state() {
                hbs_workspace::RegistryState::Ready(r) => Some(r.snapshot().clone()),
                _ => None,
            }
        })
        .ok_or("No selected pack registry")?;
    for (d, from, expected, label) in [
        (&cd, Format::Csv, &hbt, "ACC-7.7 CSV to HBT"),
        (&hd, Format::Hbt, &csv, "ACC-7.7 HBT to CSV"),
    ] {
        for i in 0..warmup + samples {
            let start = Instant::now();
            let converted =
                convert(d, from, &reg.registry).map_err(|e| format!("{:?}", e.first()))?;
            let elapsed = start.elapsed();
            if converted != *expected {
                return Err(format!("Changed test document in {label}"));
            }
            if i >= warmup {
                times.entry(label).or_default().push(elapsed)
            }
        }
    }
    let csv_path = project.join("format.csv");
    fs::write(&csv_path, csv.as_bytes()).map_err(|e| e.to_string())?;
    app.update(|cx| assembly.update(cx, |a, cx| a.open_document(&csv_path, NavTarget::Start, cx)));
    app.run_until_parked();
    let csv_tab = assembly
        .read_with(&app, |a, cx| {
            let d = documents.read(cx);
            let id = d
                .ids()
                .into_iter()
                .find(|id| d.snapshot(*id).is_some_and(|s| s.path.as_ref() == csv_path))?;
            a.tab_of(id)
        })
        .ok_or("CSV tab did not open")?;
    for i in 0..warmup + samples {
        for (label, expected) in [
            ("ACC-7.7 converted HBT view", "hbstudio.view.test-format"),
            ("ACC-7.7 original CSV view", hbstudio::SUBVIEW_SOURCE),
        ] {
            let start = Instant::now();
            visual
                .update(|w, cx| {
                    shell.update(cx, |s, cx| {
                        s.run_command("hbstudio.test.switch-format", w, cx)
                    })
                })
                .map_err(|e| format!("{e:?}"))?;
            visual.run_until_parked();
            visual.update(|w, cx| w.draw(cx).clear(cx));
            visual.run_until_parked();
            visual.update(|w, cx| w.draw(cx).clear(cx));
            let elapsed = start.elapsed();
            if !shell.read_with(&app, |s, _| {
                s.subview(&csv_tab).is_some_and(|v| v.as_str() == expected)
            }) {
                return Err(format!("Expected {expected} after switching the CSV tab"));
            }
            if i >= warmup {
                times.entry(label).or_default().push(elapsed)
            }
        }
    }
    drop(visual);
    app.quit();
    let mut report = format!(
        "Build {} · commit {}\n10000 lines, {} bytes · 1280x800 and 1120x720 · 4999 CSV slots (both directions and views) · CPU-side wall time, GPUI test platform, consecutive frames, {samples} samples after {warmup} warmups per repeated measurement. Other machine load uncontrolled; no concurrent cargo or gate in this worktree.\n",
        if cfg!(debug_assertions) {
            "development, debug assertions on"
        } else {
            "release, optimized"
        },
        hbs_testkit::measurement::commit()?,
        source.len()
    );
    for (name, values) in times {
        let s = Stats::of(values);
        report.push_str(&format!(
            "{name}: n={} median={:.3} ms p95={:.3} ms p99={:.3} ms max={:.3} ms\n",
            s.samples,
            s.median.as_secs_f64() * 1000.,
            s.p95.as_secs_f64() * 1000.,
            s.p99.as_secs_f64() * 1000.,
            s.max.as_secs_f64() * 1000.
        ));
    }
    Ok(report)
}
