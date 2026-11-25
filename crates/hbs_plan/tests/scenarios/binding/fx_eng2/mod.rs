//! The plan's part of package FX-ENG2 (FR judgment 96): the sources a line that reads over time
//! cannot read (judgment D-4) and the comparisons the engine judges (judgment D-5). Each test
//! names its finding, what it reproduces, and the change it catches.

use hbs_bench::fixtures::dut_ecu_a;

use super::fx_plan::{code_registry, with_fan};
use super::support::{Declarations, at, binding_of, written};

/// FR-FNA-9, judgment D-4: a `$name` and a `call` hold no value that changes over a window, a
/// `wait until` or a `watch` (a name holds one value for the run, a code command's output has
/// no sample instants), and design 6.4 to 6.6 give such a line no meaning: the plan refuses each
/// with `source-not-sampled` on its source, so the run never meets it. `expect` outside a window
/// reads either once, as before. Catches the old plan, which took them all: the engine then
/// ended the run with an engine error at the `wait until` and the `watch`, or wrote an error
/// line that stopped nothing in the window.
#[test]
fn a_line_over_time_of_a_name_or_a_call_is_source_not_sampled() {
    let file = written(
        "uses alpha.fan fan\n\
         test T\n  \
         watch never call acme.sample in 1 V .. 2 V\n  \
         let x = fan.speed\n  \
         wait until $x in 1 rpm .. 2 rpm timeout 1 s\n  \
         wait until call acme.sample in 1 V .. 2 V timeout 1 s\n  \
         call acme.poke\n    \
         within 0 s .. 1 s\n      \
         never $x in 1 rpm .. 2 rpm\n      \
         expect call acme.sample in 1 V .. 2 V\n      \
         let y = $x\n  \
         expect $x in 1 rpm .. 2 rpm\n  \
         expect call acme.sample in 1 V .. 2 V\n",
        '1',
    );
    let declarations = Declarations {
        registry: code_registry(),
        run: with_fan(dut_ecu_a()),
        listed: Vec::new(),
    };
    let plan = declarations.build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(3, "acme.sample", "source-not-sampled"),
            at(5, "$x", "source-not-sampled"),
            at(6, "acme.sample", "source-not-sampled"),
            at(9, "$x", "source-not-sampled"),
            at(10, "acme.sample", "source-not-sampled"),
            at(11, "$x", "source-not-sampled"),
        ]
    );
}

/// FR-FNA-11, judgment D-5: `contains` on bytes and an order or a range on addresses are taken
/// (the engine judges them); an order or a range on bytes has no meaning in design 6.4 and is
/// `order-on-word` on its operator or on `in`, like one on a word. Catches the old plan, which
/// took an order and a range on bytes the engine could only call incomparable.
#[test]
fn an_order_on_bytes_is_refused_and_one_on_addresses_is_taken() {
    let file = written(
        "uses can bus\n\
         uses debugger probe\n\
         test T\n  \
         within 1 s\n    \
         expect bus.frame contains hex\"01\"\n    \
         expect bus.frame < hex\"01\"\n    \
         expect bus.frame in hex\"00\" .. hex\"FF\"\n    \
         expect probe.halted.pc in 0x1000 .. 0x1FFF\n    \
         expect probe.halted.pc > 0x2000\n",
        '2',
    );
    let declarations = Declarations::example(dut_ecu_a(), Vec::new());
    let plan = declarations.build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(6, "<", "order-on-word"), at(7, "in", "order-on-word")]
    );
}
