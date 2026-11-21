//! The plan text `hbs-plan 1` (description document, section 5): `render` of every stage-2
//! plan fixture equals its hand-written `.plan` file byte for byte (two hand forms compared
//! early, `fixtures/README.md` rule 8), the files have the shape of the form, and a plan with
//! every form renders to the text written out here by hand.

use hbs_plan::fixtures::{
    TEXT_PLAN_DEMO_FAN, TEXT_PLAN_DEMO_FAN_LIMIT, TEXT_PLAN_EX_BOOT_ECU_A, TEXT_PLAN_EX_BOOT_ECU_B,
    TEXT_PLAN_PAIR, TEXT_PLAN_S1_BOOT, TEXT_PLAN_S2_FLASH, TEXT_PLAN_S3_CYCLE,
    TEXT_PLAN_STREAM_FAULTS, TEXT_PLAN_SUITE, plan_demo_fan, plan_demo_fan_limit, plan_every_form,
    plan_ex_boot_ecu_a, plan_ex_boot_ecu_b, plan_pair, plan_s1_boot, plan_s2_flash, plan_s3_cycle,
    plan_stream_faults, plan_suite,
};
use hbs_plan::{Plan, render};

/// A stage-2 scenario id, its plan fixture and its plan text.
pub type Text = (&'static str, fn() -> Plan, &'static str);

/// Every stage-2 scenario id with its plan fixture and its plan text.
pub fn texts() -> Vec<Text> {
    vec![
        ("s1_boot", plan_s1_boot as fn() -> Plan, TEXT_PLAN_S1_BOOT),
        ("s2_flash", plan_s2_flash, TEXT_PLAN_S2_FLASH),
        ("s3_cycle", plan_s3_cycle, TEXT_PLAN_S3_CYCLE),
        ("suite", plan_suite, TEXT_PLAN_SUITE),
        ("stream_faults", plan_stream_faults, TEXT_PLAN_STREAM_FAULTS),
        ("pair", plan_pair, TEXT_PLAN_PAIR),
        ("ex_boot_ecu_a", plan_ex_boot_ecu_a, TEXT_PLAN_EX_BOOT_ECU_A),
        ("ex_boot_ecu_b", plan_ex_boot_ecu_b, TEXT_PLAN_EX_BOOT_ECU_B),
        ("demo_fan", plan_demo_fan, TEXT_PLAN_DEMO_FAN),
        (
            "demo_fan_limit",
            plan_demo_fan_limit,
            TEXT_PLAN_DEMO_FAN_LIMIT,
        ),
    ]
}

/// The first line that differs, for a readable failure.
fn first_difference(rendered: &str, written: &str) -> String {
    let pairs = rendered.lines().zip(written.lines()).enumerate();
    for (index, (got, want)) in pairs {
        if got != want {
            return format!("line {}:\n  render: {got}\n  file:   {want}", index + 1);
        }
    }
    format!(
        "{} lines rendered, {} written",
        rendered.lines().count(),
        written.lines().count()
    )
}

#[test]
fn every_plan_fixture_renders_to_its_plan_file() {
    for (id, plan, written) in texts() {
        let rendered = render(&plan());
        assert!(
            rendered == written,
            "{id}: {}",
            first_difference(&rendered, written)
        );
    }
}

#[test]
fn every_plan_file_has_the_shape_of_the_form() {
    for (id, _, written) in texts() {
        assert!(written.starts_with("hbs-plan 1\n"), "{id}");
        assert!(written.ends_with('\n'), "{id}");
        assert!(!written.contains('\r'), "{id}: LF only");
        for line in written.lines() {
            let content = line.trim_start_matches(' ');
            let indent = line.len() - content.len();
            assert!(indent % 2 == 0 && !content.is_empty(), "{id}: `{line}`");
            assert!(!content.ends_with(' '), "{id}: `{line}`");
        }
    }
}

#[test]
fn render_is_a_function_of_the_plan() {
    for (id, plan, _) in texts() {
        assert_eq!(render(&plan()), render(&plan()), "{id}");
    }
}

/// The text of `plan_every_form()`, written from the grammar of section 5.
const EVERY_FORM: &str = concat!(
    "hbs-plan 1\n",
    "file 0 sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n",
    "file 1 sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n",
    "profile none\n",
    "role main supply@1 safe off de_energize confirm main.output:output level poll 100 ms == off\n",
    "role link raw@1 safe none\n",
    "role probe debugger@1 sends nothing\n",
    "slot 0 let seen bool at 0:2 file/test:1\n",
    "slot 1 loop mode (fast|slow) at 0:2 file/test:1\n",
    "slot 2 handle log at 0:2 file/test:1\n",
    "slot 3 let count int at 0:2 file/test:1\n",
    "slot 4 let frame bytes at 0:2 file/test:1\n",
    "slot 5 let pc address at 0:2 file/test:1\n",
    "slot 6 let file path at 0:2 file/test:1\n",
    "slot 7 let image image at 0:2 file/test:1\n",
    "slot 8 let who supply at 0:2 file/test:1\n",
    "slot 9 let symbol unit at 0:2 file/test:1\n",
    "slot 10 let size data at 0:2 file/test:1\n",
    "slot 11 let rate data_rate at 0:2 file/test:1\n",
    "slot 12 let spin acme.speed at 0:2 file/test:1\n",
    "slot 13 let heat temperature at 0:2 file/test:1\n",
    "slot 14 let said text at 0:2 file/test:1\n",
    "scope 0\n",
    "  setup\n",
    "    wait 3 ms at 0:29 file/setup\n",
    "  test \"Every \\\"form\\\"\" at 0:2 file/test:1\n",
    "    id every\n",
    "    tags a b\n",
    "    duts ecu_a\n",
    "    needs sleep_mode\n",
    "    on fail continue\n",
    "    watch always main.voltage:voltage level poll 100 ms effective 1500 ns in 11 V .. 13 V at 0:26 file/test:1\n",
    "    setup\n",
    "      wait 1 ms at 0:27 file/test:1/setup\n",
    "    body\n",
    "      invoke main.acme.ramp to=5 V shape=default(linear) at 0:3 file/test:1\n",
    "        below_min rail.vbat.min voltage bound 6 V got 5 V from arg:to\n",
    "        within action 10 ms .. 2 s full at 0:4 file/test:1\n",
    "          always main.voltage:voltage level poll 100 ms effective 200 ms == 5 V +- 5 % at 0:5 file/test:1\n",
    "          never main.trip:cause event != ocp stimulus_unconfirmed at 0:6 file/test:1\n",
    "          let $said#14 = probe.reg:reg name=\"tab\\t\\\"q\\\"\\\\\" level poll 100 ms at 0:7 file/test:1\n",
    "      check main.output:output level poll 100 ms != $mode#1 at 0:8 file/test:1\n",
    "      call dut.reset from procedure 1 at 0:9 file/test:1/call:9\n",
    "        wait 20 ms at 1:2 file/test:1/call:9\n",
    "        within call 1 s at 0:10 file/test:1\n",
    "          expect link.reply:text event matches \"OK*\" at 0:11 file/test:1\n",
    "      call acme.spin from pack acme.spin@2 fan=role(main) speed=1200 rpm at 0:12 file/test:1/call:12\n",
    "      step at 0:13 file/test:1/step:1\n",
    "        let $seen#0 = $count#3 at 0:14 file/test:1/step:1\n",
    "        wait until main.current:current level poll 100 ms effective 100 ms <= 0.25 A timeout $dut.var.patience(3 s) at 0:15 file/test:1/step:1\n",
    "      within block 500 ms at 0:16 file/test:1\n",
    "        expect probe.halted:reason event occurs for 50 ms at 0:17 file/test:1\n",
    "      start link.capture as_unit=unit(ms) as $log#2 at 0:18 file/test:1\n",
    "        within action 1 s at 0:19 file/test:1\n",
    "          expect link.reply:text event contains \"\\u{1}\" at 0:20 file/test:1\n",
    "      repeat $count#3 at 0:21 file/test:1\n",
    "        invoke link.send data=hex\"0A FF\" empty=hex\"\" at=0x80000FF path='it''s.bin' who=role(main) on=false count=-3 heat=-0.5 degC at 0:22 file/test:1\n",
    "      for each $mode#1 in fast, slow at 0:23 file/test:1\n",
    "        stop $log#2 at 0:24 file/test:1\n",
    "      attach $log#2 at 0:25 file/test:1\n",
    "    teardown\n",
    "      wait 2 ms at 0:28 file/test:1/teardown\n",
    "  teardown\n",
    "    wait 4 ms at 0:30 file/teardown\n",
    "scope 1\n",
    "  test \"Skipped\" at 1:3 file/test:1\n",
    "    needs turbo\n",
    "    on fail stop\n",
    "    skip feature_missing\n",
    "diagnostic 0 0..0 error binding safe-order-unknown profile check_order safe_order fan\n",
    "diagnostic 0 4..9 error binding limit-exceeded profile ecu_b limit rail.vbat.max voltage bound 32 V got 40 V from arg:voltage\n",
    "diagnostic 0 10..20 error binding dut-value-missing profile ecu_b\n",
    "diagnostic 0 21..35 hint binding vendor-action\n",
    "diagnostic 1 0..3 unresolved binding unresolved\n",
    "diagnostic 1 4..8 error binding role-conflict file 0\n",
);

#[test]
fn every_form_of_the_plan_text_renders_as_written() {
    let rendered = render(&plan_every_form());
    assert!(
        rendered == EVERY_FORM,
        "{}",
        first_difference(&rendered, EVERY_FORM)
    );
}
