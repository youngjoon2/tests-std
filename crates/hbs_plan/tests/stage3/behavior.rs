use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::*;
use hbs_schema::fixtures::{digest, name};
use hbs_text::fixtures::document_lf;
use proptest::prelude::*;

fn answer(text: &str, line: usize) -> FormAnswer {
    let document = document_lf(text);
    let script = hbs_script::parse(&document);
    let digest = digest('c');
    let registry = std_registry();
    let profile = dut_ecu_a();
    let files = [SourceFile::new(&document, &script, &digest)];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    };
    match form(
        &input,
        hbs_plan::ProcedureLayers::default(),
        0,
        document.lines()[line - 1].id,
    ) {
        Ok(answer) => answer,
        Err(error) => panic!("{error:?}"),
    }
}
fn resolved(answer: FormAnswer) -> Form {
    match answer {
        FormAnswer::Resolved(form) => form,
        other => panic!("{other:?}"),
    }
}

#[test]
fn forms_keep_duplicates_unknown_roles_unnamed_values_and_group_limits() {
    let form = resolved(answer(
        "uses supply main\ntest T\n  main.set voltage=12V limit=2A limit=1A\n",
        3,
    ));
    assert_eq!(
        form.fields[1]
            .written
            .as_ref()
            .expect("first value")
            .value
            .value,
        "2A"
    );
    assert_eq!(form.extra[0].value.value, "1A");
    let form = resolved(answer("uses supply main\ntest T\n  main.off 12V\n", 3));
    assert!(form.fields.is_empty());
    assert_eq!(form.extra.len(), 1);
    assert!(form.extra[0].name.is_none());
    assert_eq!(form.extra[0].value.value, "12V");
    assert!(
        matches!(answer("uses supply aux\ntest T\n  aux.off\n", 3), FormAnswer::Unresolved { arguments, .. } if arguments.is_empty())
    );
    let form = resolved(answer(
        "group g\n  param psu supply\n  psu.set voltage=12V limit=2A\n",
        3,
    ));
    assert!(
        form.fields
            .iter()
            .all(|field| matches!(field.limit, Some(FieldLimit::AtCall { .. })))
    );
    assert!(
        matches!(answer(hbs_plan::fixtures::TEXT_FORM_VENDOR, 4), FormAnswer::Unresolved { arguments, .. } if arguments.is_empty())
    );
    assert!(
        resolved(answer("uses relay ign\ntest T\n  ign.close\n", 3))
            .fields
            .is_empty()
    );
}

#[test]
fn forms_follow_the_selected_document_and_reject_unknown_lines_and_files() {
    let registry = std_registry();
    let profile = dut_ecu_a();
    let hash = digest('a');
    let root = document_lf("uses supply main\ntest T\n  main.off\n");
    let other = document_lf("uses relay ign\ntest Other\n  ign.close\n");
    let root_script = hbs_script::parse(&root);
    let other_script = hbs_script::parse(&other);
    let files = [
        SourceFile::new(&root, &root_script, &hash),
        SourceFile::new(&other, &other_script, &hash),
    ];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    };
    let line = other.lines()[2].id;
    assert!(
        matches!(form(&input, hbs_plan::ProcedureLayers::default(), 1, line), Ok(FormAnswer::Resolved(Form { command: FormCommand::Action { role, .. }, .. })) if role == name("ign"))
    );
    assert_eq!(
        form(&input, hbs_plan::ProcedureLayers::default(), 8, line),
        Err(FormError::FileUnknown { file: 8 })
    );
    let unknown = document_lf("a\nb\nc\nd\ne\n").lines()[4].id;
    assert_eq!(
        form(&input, hbs_plan::ProcedureLayers::default(), 1, unknown),
        Err(FormError::LineUnknown { line: unknown })
    );
    assert_eq!(
        form(
            &input,
            hbs_plan::ProcedureLayers::default(),
            0,
            root.lines()[0].id
        ),
        Ok(FormAnswer::NotACommand)
    );
    // FX-AUTH (FR-UXA-54): a `test` line has the form of its title.
    assert!(matches!(
        form(
            &input,
            hbs_plan::ProcedureLayers::default(),
            0,
            root.lines()[1].id
        ),
        Ok(FormAnswer::Resolved(Form {
            command: FormCommand::Keyword {
                keyword: hbs_script::Keyword::Test
            },
            ..
        }))
    ));
    let mut broken = other_script.clone();
    if let hbs_script::NodeKind::Action(action) = &mut broken.nodes[1].children[0].kind {
        action.args.push(hbs_script::Argument {
            name: hbs_schema::Spanned {
                value: name("bad"),
                range: hbs_text::ByteRange {
                    start: 999,
                    end: 1000,
                },
            },
            value: hbs_schema::Spanned {
                value: hbs_script::ValueExpr::Text("x".into()),
                range: hbs_text::ByteRange {
                    start: 999,
                    end: 1000,
                },
            },
        });
    }
    let broken_files = [SourceFile::new(&other, &broken, &hash)];
    assert_eq!(
        form(
            &PlanInput {
                files: &broken_files,
                ..input
            },
            ProcedureLayers::default(),
            0,
            line
        ),
        Err(FormError::SourceMismatch { line })
    );
}

#[test]
fn form_limits_and_static_diagnostics_share_maximum_negative_and_advisory_minimum() {
    let registry = std_registry();
    let profile = dut_ecu_a();
    for (voltage, kind, below) in [
        ("16V", None, false),
        ("17V", Some("limit-exceeded"), false),
        ("-1V", Some("limit-negative"), false),
        ("5V", None, true),
    ] {
        let text = format!("uses supply main\ntest T\n  main.set voltage={voltage} limit=2A\n");
        let form = resolved(answer(&text, 3));
        let Some(FieldLimit::Bound(bound)) = &form.fields[0].limit else {
            panic!("bound")
        };
        assert_eq!(bound.max, hbs_schema::fixtures::volts(16, 0));
        assert_eq!(bound.min, Some(hbs_schema::fixtures::volts(6, 0)));
        assert_eq!(
            form.fields[0]
                .written
                .as_ref()
                .expect("written")
                .value
                .value,
            voltage
        );
        let built = crate::support::build_with(&text, &registry, &profile);
        assert_eq!(
            built
                .plan
                .diagnostics()
                .iter()
                .find(|diagnostic| diagnostic.kind.0.starts_with("limit-"))
                .map(|diagnostic| diagnostic.kind.0),
            kind
        );
        if let PlanNodeKind::Invoke(invoke) = &built.plan.tests()[0].body[0].kind {
            assert_eq!(!invoke.below_min.is_empty(), below);
            if below {
                let note = &invoke.below_min[0];
                assert_eq!(Some(&note.bound), bound.min.as_ref());
                assert_eq!(Some(&note.limit), bound.min_origin.as_ref());
                assert_eq!(note.limit_kind, bound.kind);
                assert_eq!(note.from, "arg:voltage");
                assert_eq!(note.got, hbs_schema::fixtures::volts(5, 0));
            }
        } else {
            panic!("invoke")
        }
        if kind == Some("limit-exceeded") {
            let note = built
                .plan
                .diagnostics()
                .iter()
                .find_map(|diagnostic| match &diagnostic.data {
                    hbs_schema::DiagnosticData::Limit(note) => Some(note),
                    _ => None,
                })
                .expect("limit note");
            assert_eq!(note.bound, bound.max);
            assert_eq!(note.limit, bound.origin);
            assert_eq!(note.limit_kind, bound.kind);
            assert_eq!(note.from, "arg:voltage");
            assert_eq!(note.got, hbs_schema::fixtures::volts(17, 0));
        }
    }
}

fn project_text(text: &str) -> Projection {
    let built = crate::support::build_with(text, &std_registry(), &dut_ecu_a());
    match project(&built.plan, 0) {
        Ok(value) => value,
        Err(error) => panic!("{error:?}"),
    }
}

#[test]
fn imported_and_pack_group_forms_keep_their_declaration_origin_and_units() {
    use hbs_script::fixtures::*;
    let registry = std_registry();
    let profile = dut_ecu_a();
    let hash = digest('c');
    let root = document_boot();
    let root_script = hbs_script::parse(&root);
    let power = document_power();
    let power_script = hbs_script::parse(&power);
    let mut root_file = SourceFile::new(&root, &root_script, &hash);
    root_file.imports = vec![(root.lines()[0].id, ImportTarget::File(1))];
    let files = [root_file, SourceFile::new(&power, &power_script, &hash)];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    };
    let value = resolved(
        form(
            &input,
            hbs_plan::ProcedureLayers::default(),
            0,
            root.lines()[7].id,
        )
        .expect("imported group"),
    );
    assert!(matches!(
        value.command,
        FormCommand::Call {
            origin: CallOrigin::File { file: 1 },
            ..
        }
    ));
    assert_eq!(
        value
            .fields
            .iter()
            .map(|field| field.name.as_str())
            .collect::<Vec<_>>(),
        ["psu", "sw", "limit"]
    );
    assert_eq!(
        value.fields[2].default,
        Some(hbs_schema::Value::Quantity(hbs_schema::fixtures::amps(
            2, 0
        )))
    );
    let group = resolved(
        form(
            &input,
            hbs_plan::ProcedureLayers::default(),
            1,
            power.lines()[5].id,
        )
        .expect("group body"),
    );
    assert!(
        group
            .fields
            .iter()
            .all(|field| matches!(field.limit, Some(FieldLimit::AtCall { .. })))
    );
    assert_eq!(
        project(&build(&input), 1),
        Err(ProjectionError::FileUnknown { file: 1 })
    );

    let registry = hbs_catalog::fixtures::registry_demo();
    let profile = hbs_bench::fixtures::dut_rig_a();
    let fan = document_demo_fan();
    let fan_script = hbs_script::parse(&fan);
    let command = document_demo_spin_up();
    let command_script = hbs_script::parse(&command);
    let command_id = hbs_catalog::fixtures::demo_spin_up().id;
    let groups = [(command_id.clone(), 1)];
    let files = [
        SourceFile::new(&fan, &fan_script, &hash),
        SourceFile::new(&command, &command_script, &hash),
    ];
    let input = PlanInput {
        files: &files,
        pack_groups: &groups,
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    };
    let value = resolved(
        form(
            &input,
            hbs_plan::ProcedureLayers::default(),
            0,
            fan.lines()[12].id,
        )
        .expect("pack group"),
    );
    assert_eq!(
        value.command,
        FormCommand::Call {
            name: hbs_schema::fixtures::type_name("demo.spin_up"),
            origin: CallOrigin::Pack { id: command_id }
        }
    );
    assert_eq!(
        value.fields[1]
            .units
            .iter()
            .map(|unit| unit.symbol.as_str())
            .collect::<Vec<_>>(),
        ["rpm"]
    );
    assert_eq!(
        value.fields[1].range,
        hbs_catalog::fixtures::demo_spin_up().params[1].range
    );
    assert_eq!(
        value.fields[1]
            .written
            .as_ref()
            .expect("written")
            .value
            .value,
        "1200rpm"
    );
    let fan_limit = document_demo_fan_limit();
    let script = hbs_script::parse(&fan_limit);
    let files = [SourceFile::new(&fan_limit, &script, &hash)];
    let value = resolved(
        form(
            &PlanInput {
                files: &files,
                pack_groups: &[],
                ..input
            },
            ProcedureLayers::default(),
            0,
            fan_limit.lines()[4].id,
        )
        .expect("limit form"),
    );
    let Some(FieldLimit::Bound(limit)) = &value.fields[0].limit else {
        panic!("bound")
    };
    assert_eq!(limit.origin, "limit.fan_speed.max");
    assert_eq!(limit.max.to_string(), "3000 rpm");
    assert_eq!(
        value.fields[0]
            .written
            .as_ref()
            .expect("written")
            .value
            .value,
        "3500rpm"
    );
}

#[test]
fn primary_and_child_arguments_are_kept_once_and_noncommands_have_no_form() {
    let mut device_type = hbs_catalog::fixtures::std_supply_v1();
    device_type
        .verbs
        .iter_mut()
        .find(|verb| verb.name == name("set"))
        .expect("set")
        .params[0]
        .primary = true;
    let registry = hbs_catalog::Registry::new(vec![device_type], hbs_schema::UnitTable::product())
        .expect("type unique");
    let profile = dut_ecu_a();
    let hash = digest('d');
    let doc = document_lf(
        "uses supply main\n# comment\n\ntest T\n  main.set 12V voltage=13V\n    limit=2A\n    extra=bad\n  wait 1 ms\n",
    );
    let script = hbs_script::parse(&doc);
    let files = [SourceFile::new(&doc, &script, &hash)];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    };
    let value = resolved(
        form(
            &input,
            hbs_plan::ProcedureLayers::default(),
            0,
            doc.lines()[4].id,
        )
        .expect("form"),
    );
    assert_eq!(
        value.fields[0]
            .written
            .as_ref()
            .expect("primary")
            .value
            .value,
        "12V"
    );
    assert!(
        value.fields[0]
            .written
            .as_ref()
            .expect("primary")
            .name
            .is_none()
    );
    assert_eq!(
        value.fields[1].written.as_ref().expect("child").value.value,
        "2A"
    );
    assert_eq!(
        value
            .extra
            .iter()
            .map(|arg| arg.value.value.as_str())
            .collect::<Vec<_>>(),
        ["13V", "bad"]
    );
    for line in [1, 2, 3, 6, 7] {
        assert_eq!(
            form(
                &input,
                hbs_plan::ProcedureLayers::default(),
                0,
                doc.lines()[line - 1].id
            ),
            Ok(FormAnswer::NotACommand)
        );
    }
    // FX-AUTH (FR-UXA-54): the `test` and `wait` lines have the forms of their values.
    for (line, keyword, written) in [
        (4, hbs_script::Keyword::Test, "T"),
        (8, hbs_script::Keyword::Wait, "1 ms"),
    ] {
        let value = resolved(
            form(
                &input,
                hbs_plan::ProcedureLayers::default(),
                0,
                doc.lines()[line - 1].id,
            )
            .expect("form"),
        );
        assert_eq!(value.command, FormCommand::Keyword { keyword });
        assert_eq!(
            value.fields[0]
                .written
                .as_ref()
                .expect("written")
                .value
                .value,
            written
        );
    }
    for text in [
        "uses supply main\ntest T\n  unknown.off\n",
        "uses absent main\ntest T\n  main.off\n",
        "group bad\n  param p int = $unknown\ntest T\n  call bad p=1\n",
        "group twice\ngroup twice\ntest T\n  call twice\n",
        "test T\n  call nowhere\n",
    ] {
        let document = document_lf(text);
        let actual = answer(text, document.lines().len());
        assert!(
            matches!(actual, FormAnswer::Unresolved { .. }),
            "{text}: {actual:?}"
        );
    }
}

#[test]
fn flash_action_lengths_stay_unknown_and_slot_timeouts_are_not_zero() {
    let plan = hbs_plan::fixtures::plan_s2_flash();
    let projection = project(&plan, 0).expect("file");
    fn walk(parts: &[Projected], found: &mut usize) {
        for part in parts {
            match &part.kind {
                ProjectedKind::Action(action) => {
                    assert_eq!(action.length, Length::Unknown(LengthUnknown::Action));
                    *found += 1;
                }
                ProjectedKind::Step { parts, .. }
                | ProjectedKind::Repeat { parts, .. }
                | ProjectedKind::ForEach { parts, .. } => walk(parts, found),
                ProjectedKind::Call(call) => walk(&call.parts, found),
                _ => {}
            }
        }
    }
    let mut actions = 0;
    walk(&projection.setup, &mut actions);
    walk(&projection.teardown, &mut actions);
    for test in &projection.tests {
        walk(&test.setup, &mut actions);
        walk(&test.body, &mut actions);
        walk(&test.teardown, &mut actions);
    }
    assert!(actions > 5);
    let projection = project_text("test T\n  for each delay in 1 ms, 2 ms\n    wait $delay\n");
    let ProjectedKind::ForEach { slot, parts, .. } = &projection.tests[0].body[0].kind else {
        panic!("loop")
    };
    assert_eq!(
        parts[0].kind,
        ProjectedKind::Wait {
            length: Length::Unknown(LengthUnknown::Slot(*slot))
        }
    );
}

#[test]
fn resource_lanes_use_the_first_later_stop_in_their_file_or_test_scope() {
    let projection = project_text(
        "uses console uart\nsetup\n  start uart.capture as file_log\nteardown\n  stop file_log\ntest T\n  setup\n    start uart.capture as test_log\n  step S\n    wait 1 ms\n  teardown\n    stop test_log\ntest U\n  start uart.capture as held\n",
    );
    let ProjectedKind::Start(start) = &projection.setup[0].kind else {
        panic!("start")
    };
    assert_eq!(start.lane, Lane::Stopped(projection.teardown[0].source));
    let ProjectedKind::Start(start) = &projection.tests[0].setup[0].kind else {
        panic!("start")
    };
    assert_eq!(
        start.lane,
        Lane::Stopped(projection.tests[0].teardown[0].source)
    );
    let ProjectedKind::Start(start) = &projection.tests[1].body[0].kind else {
        panic!("start")
    };
    assert_eq!(start.lane, Lane::Held);
    let plan = hbs_plan::fixtures::plan_pair();
    for (file, index) in [(0, 0), (1, 1)] {
        assert_eq!(project(&plan, file).expect("scope").tests[0].test, index);
    }
    let many = project(&hbs_plan::fixtures::plan_many_cycles(), 0).expect("scope");
    assert_eq!(many.tests[0].body.len(), 2);
    assert!(
        matches!(&many.tests[0].body[1].kind, ProjectedKind::Repeat { count: Count::Known(1_000_000), parts } if parts.len() == 3)
    );
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]
    #[test]
    fn forms_and_projections_are_deterministic_without_unrolling(count in 0u32..=1_000_000, voltage in -20i32..40) {
        let text = format!("uses supply main\ntest T\n  repeat {count}\n    main.set voltage={voltage}V limit=2A\n    wait 1 ms\n");
        prop_assert_eq!(answer(&text, 4), answer(&text, 4));
        let first = project_text(&text); prop_assert_eq!(&first, &project_text(&text));
        prop_assert_eq!(first.tests[0].body.len(), 1);
        let ProjectedKind::Repeat { count: actual, parts } = &first.tests[0].body[0].kind else { panic!("repeat") };
        prop_assert_eq!(*actual, Count::Known(count)); prop_assert_eq!(parts.len(), 2);
        prop_assert!(matches!(&parts[0].kind, ProjectedKind::Action(action) if action.length == Length::Unknown(LengthUnknown::Action)));
    }
}
