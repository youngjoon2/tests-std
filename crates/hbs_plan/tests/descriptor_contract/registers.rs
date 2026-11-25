//! FX-CONF (FX-FMT requests 2 and 3; contract 35, 32.3.1, `hbs_plan.md` 19.3.1): the binding
//! layer's check of the register format. A register with a step carries a quantity of its
//! dimension only; a register without a step carries an int only; a sim reply writes either
//! back from a text state (the captured token) and an integer register also from an int state.
use super::{param, relay, send, template, validate};
use hbs_bench::{
    descriptor::{Descriptor, SettingAtom},
    template::TemplateContext,
};
use hbs_catalog::{DeviceType, fixtures::std_relay_v1};
use hbs_plan::DescriptorValidation;
use hbs_schema::{Decoded, Dimension, Layer, Spanned, ValueType, fixtures::name};
use hbs_text::ByteRange;

/// std `relay@1` whose `close` takes one more required argument `level` of `kind`.
fn relay_with_level(kind: ValueType) -> DeviceType {
    let mut relay = std_relay_v1();
    let mut level = param();
    level.value_type = kind;
    level.range = None;
    relay.verbs[0].params.push(level);
    relay
}

/// The one diagnostic: binding layer `template-type` on the whole token at `range`.
fn template_type(result: &Decoded<DescriptorValidation>, range: ByteRange, case: &str) {
    assert!(result.value.is_none(), "{case}");
    let [diagnostic] = &result.diagnostics[..] else {
        panic!("{case}: {:?}", result.diagnostics)
    };
    assert_eq!(diagnostic.kind.0, "template-type", "{case}");
    assert_eq!(diagnostic.layer, Layer::Binding, "{case}");
    assert_eq!(diagnostic.range, range, "{case}");
}

fn accepted(result: &Decoded<DescriptorValidation>, case: &str) {
    assert!(
        result.diagnostics.is_empty(),
        "{case}: {:?}",
        result.diagnostics
    );
    assert!(result.value.is_some(), "{case}");
}

#[test]
fn a_quantity_register_in_an_int_or_enum_field_is_the_binding_layers_template_type() {
    // Mutation: the table lets a register with a step carry an int (the count read as the
    // integer) or an enum (the count read as an ordinal), or the check moves out of binding.
    let int = relay_with_level(ValueType::Int);
    for text in [
        "01 {level:reg(s16,msb_first,0.01 V)}",
        "01 {level:reg(u8,1 V)}",
        "01 {level:reg(s32,msb_first,lsw_first,0.1 A)}",
    ] {
        let mut descriptor = relay();
        descriptor.verbs[0].send = send(text, 3000);
        let result = validate(&descriptor, std::slice::from_ref(&int), &[]);
        template_type(&result, descriptor.verbs[0].send.range, text);
    }
    for text in [
        "01 {state:reg(u16,msb_first,1 V)}",
        "01 {state:reg(u8,1 A)}",
    ] {
        let mut descriptor = relay();
        descriptor.readings[0].exchange.reply = template(text, 3100, TemplateContext::Reply);
        descriptor.readings[0].exchange.map.clear();
        let result = validate(&descriptor, &[std_relay_v1()], &[]);
        template_type(&result, descriptor.readings[0].exchange.reply.range, text);
    }
    // The same register in a quantity field of its dimension is the accepted control.
    let voltage = relay_with_level(ValueType::Quantity(Dimension::Voltage));
    let mut descriptor = relay();
    descriptor.verbs[0].send = send("01 {level:reg(s16,msb_first,0.01 V)}", 3000);
    accepted(&validate(&descriptor, &[voltage], &[]), "quantity register");
}

#[test]
fn an_integer_register_carries_an_int_only() {
    // Mutation: a register without a step carries a quantity (a count with no step), an
    // enum, bytes or an address, or an int field refuses it.
    let accepted_kind = relay_with_level(ValueType::Int);
    for text in [
        "01 {level:reg(s16,msb_first)}",
        "01 {level:reg(u8)}",
        "01 {level:reg(u64,lsb_first,lsw_first)}",
    ] {
        let mut descriptor = relay();
        descriptor.verbs[0].send = send(text, 3000);
        accepted(
            &validate(&descriptor, std::slice::from_ref(&accepted_kind), &[]),
            text,
        );
    }
    for kind in [
        ValueType::Quantity(Dimension::Voltage),
        ValueType::Bytes,
        ValueType::Address,
        ValueType::Bool,
        ValueType::Text,
    ] {
        let relay_kind = relay_with_level(kind.clone());
        let mut descriptor = relay();
        descriptor.verbs[0].send = send("01 {level:reg(s16,msb_first)}", 3000);
        let result = validate(&descriptor, &[relay_kind], &[]);
        template_type(
            &result,
            descriptor.verbs[0].send.range,
            &format!("{kind:?}"),
        );
    }
    let mut descriptor = relay();
    descriptor.readings[0].exchange.reply = template(
        "01 {state:reg(u16,msb_first)}",
        3100,
        TemplateContext::Reply,
    );
    descriptor.readings[0].exchange.map.clear();
    let result = validate(&descriptor, &[std_relay_v1()], &[]);
    template_type(&result, descriptor.readings[0].exchange.reply.range, "enum");
}

/// relay8 with the sim state `count = 0` and `on = false` beside its text state `relay`, and
/// the read rule's reply replaced by `reply` (no reverse map).
fn sim_reply(reply: &str) -> Descriptor {
    let mut descriptor = hbs_bench::fixtures::descriptor_relay8();
    let sim = descriptor.sim.as_mut().unwrap();
    let range = ByteRange {
        start: 5000,
        end: 5010,
    };
    for (state, value) in [
        ("count", SettingAtom::Integer(0)),
        ("on", SettingAtom::Bool(false)),
    ] {
        sim.state.push((
            Spanned {
                value: name(state),
                range,
            },
            Spanned { value, range },
        ));
    }
    let rule = &mut sim.rules[2];
    rule.reply = Some(template(reply, 6000, TemplateContext::SimReply));
    rule.map.clear();
    descriptor
}

#[test]
fn a_sim_reply_writes_a_register_back_from_its_text_token_and_an_integer_from_an_int_state() {
    // Mutation: a sim reply cannot write a register from the captured text token, a register
    // with a step is spelled from an int state (a count read as a quantity), or an integer
    // register is spelled from a bool.
    for reply in [
        "{relay:reg(s16,msb_first,0.01 V)}",
        "{relay:reg(u8)}",
        "{relay:reg(s32,msb_first,lsw_first)}",
        "{count:reg(s16,msb_first)}",
        "{count:reg(u64,msb_first,msw_first)}",
    ] {
        let descriptor = sim_reply(reply);
        accepted(&validate(&descriptor, &[std_relay_v1()], &[]), reply);
    }
    for reply in [
        "{count:reg(s16,msb_first,0.01 V)}",
        "{on:reg(s16,msb_first)}",
        "{on:reg(u8,1 V)}",
    ] {
        let descriptor = sim_reply(reply);
        let range = descriptor.sim.as_ref().unwrap().rules[2]
            .reply
            .as_ref()
            .unwrap()
            .range;
        template_type(&validate(&descriptor, &[std_relay_v1()], &[]), range, reply);
    }
}
