#![cfg(test)]

use hbs_bench::{
    ParamSchema,
    descriptor::*,
    template::{Template, TemplateContext, parse_template},
};
use hbs_catalog::{DeviceType, Param, ReadingField, SafeDecl, VendorSet, fixtures::std_relay_v1};
use hbs_plan::{DescriptorValidation, VendorBindingError, bind_vendor_call, validate_descriptor};
use hbs_schema::{
    Decoded, Dimension, Spanned, UnitTable, Value, ValueType,
    fixtures::{name, type_name},
};
use hbs_text::ByteRange;

mod binding;
mod registers;
pub(crate) use binding::vendor_impacts;

fn template(text: &str, at: usize, context: TemplateContext) -> Template {
    parse_template(
        text,
        ByteRange {
            start: at,
            end: at + text.len() + 2,
        },
        context,
        &UnitTable::product(),
    )
    .value
    .unwrap()
}
fn send(text: &str, at: usize) -> Template {
    template(text, at, TemplateContext::Send)
}
fn validate(
    descriptor: &Descriptor,
    types: &[DeviceType],
    groups: &[hbs_schema::Name],
) -> Decoded<DescriptorValidation> {
    validate_descriptor(
        descriptor,
        types,
        groups,
        &type_name("acme.relay8"),
        &type_name("acme.relay8"),
        &UnitTable::product(),
    )
}
fn relay() -> Descriptor {
    let mut descriptor = hbs_bench::fixtures::descriptor_relay8();
    // Separate core template failures from the optional byte peer's dependent captures.
    descriptor.sim = None;
    descriptor
}
fn param() -> Param {
    Param {
        name: name("level"),
        value_type: ValueType::Int,
        limit: None,
        required: true,
        default: None,
        primary: false,
        range: Some((Value::Int(0), Value::Int(3))),
        filter: None,
        help: None,
    }
}
fn schema(word: &str) -> ParamSchema {
    ParamSchema {
        name: name("level"),
        type_word: Spanned {
            value: word.into(),
            range: ByteRange {
                start: 2000,
                end: 2010,
            },
        },
        range: None,
        default: None,
    }
}
fn bad(result: Decoded<DescriptorValidation>, kind: &str, range: ByteRange) {
    assert!(result.value.is_none());
    assert!(
        result
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.kind.0 == kind && diagnostic.range == range),
        "{:?}",
        result.diagnostics
    );
}

#[test]
fn old_relay8_keeps_all_positions_and_typed_local_ranges_without_changing_bytes() {
    let descriptor = hbs_bench::fixtures::descriptor_relay8();
    let result = validate(&descriptor, &[std_relay_v1()], &[]);
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let checked = result.value.unwrap();
    assert_eq!(
        checked.safety,
        [
            (std_relay_v1().id, name("close")),
            (std_relay_v1().id, name("open"))
        ]
    );
    assert_eq!(checked.placeholders.len(), 9);
    assert!(
        checked
            .placeholders
            .iter()
            .any(|part| part.context == TemplateContext::SimReply
                && part.name == name("relay")
                && part.value_type == ValueType::Text)
    );
    let send = &descriptor.verbs[0].send;
    let channel = checked
        .placeholders
        .iter()
        .find(|part| part.template_range == send.range)
        .unwrap();
    assert_eq!(channel.local_range, ByteRange { start: 9, end: 18 });
    assert_eq!(channel.value_type, ValueType::Int);
}

#[test]
fn unknown_members_channels_and_colliding_target_sources_are_not_inferred() {
    let kind = std_relay_v1();
    let mut descriptor = relay();
    descriptor.verbs[0].name.value = name("invented");
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.verbs[0].name.range,
    );
    let mut descriptor = relay();
    descriptor.channels = None;
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.verbs[0].send.range,
    );
    let mut descriptor = relay();
    descriptor.target.push(ParamSchema {
        name: name("channel"),
        ..schema("int")
    });
    bad(
        validate(&descriptor, &[kind], &[]),
        "template-type",
        descriptor.verbs[0].send.range,
    );
}

#[test]
fn all_safe_positions_are_required_and_optional_safe_is_only_exact_text_assertion() {
    let kind = std_relay_v1();
    let mut descriptor = relay();
    descriptor.verbs.remove(0);
    let result = validate(&descriptor, std::slice::from_ref(&kind), &[]);
    assert_eq!(result.diagnostics.len(), 1);
    bad(result, "safe-verb-missing", descriptor.range);
    let mut descriptor = relay();
    descriptor.safe.as_mut().unwrap().send = send("relay  off {channel}", 3000);
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "safe-send-mismatch",
        descriptor.safe.as_ref().unwrap().send.range,
    );
    descriptor.safe = None;
    assert!(
        validate(&descriptor, std::slice::from_ref(&kind), &[])
            .diagnostics
            .is_empty()
    );
    let mut kind = kind;
    kind.safe = SafeDecl::None;
    descriptor.safe = relay().safe;
    bad(
        validate(&descriptor, &[kind], &[]),
        "safe-send-mismatch",
        descriptor.safe.as_ref().unwrap().send.range,
    );
}

#[test]
fn required_inputs_outputs_dimensions_and_formats_are_checked_against_declarations() {
    let mut kind = std_relay_v1();
    kind.verbs[0].params.push(param());
    let mut descriptor = relay();
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.verbs[0].send.range,
    );
    descriptor.verbs[0].send = send("ON {level:word}", 3000);
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.verbs[0].send.range,
    );
    kind.verbs[0].params[0].value_type = ValueType::Quantity(Dimension::Voltage);
    kind.verbs[0].params[0].range = None;
    descriptor.verbs[0].send = send("ON {level:dec(3,A)}", 3000);
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.verbs[0].send.range,
    );
    descriptor.verbs[0].send = send("ON {level:dec(3,V)}", 3000);
    kind.verbs[0].outputs.push(ReadingField {
        name: name("accepted"),
        value_type: ValueType::Bool,
        unit: None,
        limit: None,
        not_known: Vec::new(),
    });
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.verbs[0].send.range,
    );
    descriptor.verbs[0].reply = Some(template("ok {accepted}", 3100, TemplateContext::Reply));
    assert!(validate(&descriptor, &[kind], &[]).diagnostics.is_empty());
}

#[test]
fn missing_groups_incompatible_multi_type_schemas_and_bad_map_words_are_rejected() {
    let mut kind = std_relay_v1();
    kind.verbs[0].group = Some(name("pulse"));
    let descriptor = relay();
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.verbs[0].name.range,
    );
    assert!(
        validate(&descriptor, std::slice::from_ref(&kind), &[name("pulse")])
            .diagnostics
            .is_empty()
    );
    let mut other = kind.clone();
    other.verbs[0].params.push(param());
    other.id.major = 2;
    bad(
        validate(&descriptor, &[kind, other], &[name("pulse")]),
        "template-type",
        descriptor.verbs[0].name.range,
    );
    let mut descriptor = relay();
    descriptor.readings[0].exchange.map[0].value.value = "invented".into();
    bad(
        validate(&descriptor, &[std_relay_v1()], &[]),
        "template-type",
        descriptor.readings[0].exchange.reply.range,
    );
}

#[test]
fn vendor_schema_namespace_defaults_and_ranges_share_catalog_grammar() {
    let mut descriptor = relay();
    descriptor.vendor.push(VendorVerb {
        vendor: Spanned {
            value: name("acme"),
            range: ByteRange {
                start: 1900,
                end: 1904,
            },
        },
        action: VerbTemplate {
            name: Spanned {
                value: name("boost"),
                range: ByteRange {
                    start: 1905,
                    end: 1910,
                },
            },
            send: send("BOOST {level}", 2020),
            reply: None,
            map: Vec::new(),
        },
        params: vec![schema("int")],
    });
    let checked = validate(&descriptor, &[std_relay_v1()], &[]).value.unwrap();
    assert_eq!(checked.vendor[0].params[0].value_type, ValueType::Int);
    descriptor.vendor[0].vendor.value = name("foreign");
    bad(
        validate(&descriptor, &[std_relay_v1()], &[]),
        "template-type",
        descriptor.vendor[0].vendor.range,
    );
    descriptor.vendor[0].vendor.value = name("acme");
    descriptor.vendor[0].params[0].range = Some(Spanned {
        value: "0 .. 3".into(),
        range: ByteRange {
            start: 2100,
            end: 2108,
        },
    });
    descriptor.vendor[0].params[0].default = Some(Spanned {
        value: "4".into(),
        range: ByteRange {
            start: 2120,
            end: 2123,
        },
    });
    bad(
        validate(&descriptor, &[std_relay_v1()], &[]),
        "template-type",
        descriptor.vendor[0].params[0]
            .default
            .as_ref()
            .unwrap()
            .range,
    );
}

#[test]
fn vendor_binding_preserves_providers_and_refuses_every_argument_failure() {
    let declaration = hbs_catalog::VendorDeclaration {
        device_type: std_relay_v1().id,
        vendor: name("acme"),
        action: name("boost"),
        pack: type_name("acme.relay8"),
        driver: type_name("acme.first"),
        params: vec![param()],
    };
    let mut second = declaration.clone();
    second.driver = type_name("acme.second");
    let vendors = VendorSet {
        actions: vec![second.clone(), declaration.clone()],
        conflicts: Vec::new(),
    };
    let bind = |args: &[(hbs_schema::Name, Value)]| {
        bind_vendor_call(
            &vendors,
            &declaration.device_type,
            &name("acme"),
            &name("boost"),
            args,
        )
    };
    let result = bind(&[(name("level"), Value::Int(2))]).unwrap();
    assert_eq!(result.declarations, [declaration.clone(), second]);
    for args in [
        vec![],
        vec![(name("other"), Value::Int(1))],
        vec![(name("level"), Value::Bool(true))],
        vec![(name("level"), Value::Int(4))],
        vec![
            (name("level"), Value::Int(1)),
            (name("level"), Value::Int(2)),
        ],
    ] {
        assert!(matches!(
            bind(&args),
            Err(VendorBindingError::Arguments { .. })
        ));
    }
    let mut vendors = vendors;
    vendors.actions[0].params[0].required = false;
    vendors.actions[0].params[0].default = Some(Value::Int(1));
    assert_eq!(
        bind_vendor_call(
            &vendors,
            &declaration.device_type,
            &name("acme"),
            &name("boost"),
            &[]
        ),
        Err(VendorBindingError::Conflict)
    );
    vendors.actions.remove(1);
    assert_eq!(
        bind_vendor_call(
            &vendors,
            &declaration.device_type,
            &name("acme"),
            &name("boost"),
            &[]
        )
        .unwrap()
        .arguments,
        [(name("level"), Value::Int(1))]
    );
    assert_eq!(
        bind_vendor_call(
            &vendors,
            &declaration.device_type,
            &name("acme"),
            &name("missing"),
            &[]
        ),
        Err(VendorBindingError::Missing)
    );
}

#[test]
fn vendor_parameters_use_the_supplied_pack_unit_table_without_product_fallback() {
    let registry = hbs_catalog::fixtures::registry_two_dimensions();
    let mut descriptor = relay();
    let range = ByteRange {
        start: 4000,
        end: 4030,
    };
    let send = parse_template(
        "SPEED {level:dec(0,rpm)}",
        range,
        TemplateContext::Send,
        registry.units(),
    )
    .value
    .unwrap();
    descriptor.vendor.push(VendorVerb {
        vendor: Spanned {
            value: name("acme"),
            range,
        },
        action: VerbTemplate {
            name: Spanned {
                value: name("speed"),
                range,
            },
            send,
            reply: None,
            map: Vec::new(),
        },
        params: vec![schema("alpha.speed")],
    });
    let kind = std_relay_v1();
    let checked = validate_descriptor(
        &descriptor,
        std::slice::from_ref(&kind),
        &[],
        &type_name("acme.relay8"),
        &type_name("acme.relay8"),
        registry.units(),
    );
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    assert_eq!(
        checked.value.unwrap().vendor[0].params[0].value_type,
        registry
            .type_by_id(&hbs_schema::fixtures::type_id("alpha.fan", 1))
            .unwrap()
            .verbs[0]
            .params[0]
            .value_type
    );
    assert!(validate(&descriptor, &[kind], &[]).value.is_none());
}

#[test]
fn stream_and_auxiliary_templates_have_only_their_own_declared_sources() {
    let mut kind = std_relay_v1();
    let mut events = kind.readings[0].clone();
    events.name = name("sample");
    events.class = hbs_catalog::ReadingClass::Event;
    events.poll_period = None;
    kind.readings.push(events);
    kind.streams.push(hbs_catalog::Stream {
        name: name("capture"),
        group: None,
        records: Some(name("sample")),
        params: vec![param()],
        title: None,
        help: None,
    });
    let mut descriptor = relay();
    descriptor.streams.push(StreamTemplate {
        name: Spanned {
            value: name("capture"),
            range: ByteRange {
                start: 4000,
                end: 4007,
            },
        },
        commands: Some((
            send("START {channel} {level}", 4010),
            send("STOP {channel} {level}", 4050),
        )),
        reply: template("{state:word}", 4100, TemplateContext::Reply),
        map: Vec::new(),
    });
    descriptor.kick = Some(send("KICK", 4200));
    descriptor.health = Some(HealthTemplate {
        exchange: Exchange {
            query: send("HEALTH?", 4300),
            reply: template("{status:word}", 4320, TemplateContext::Reply),
            map: Vec::new(),
        },
    });
    assert!(
        validate(&descriptor, std::slice::from_ref(&kind), &[])
            .diagnostics
            .is_empty()
    );
    descriptor.kick = Some(send("KICK {channel}", 4200));
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.kick.as_ref().unwrap().range,
    );
    descriptor.kick = Some(send("KICK", 4200));
    descriptor.streams[0].commands.as_mut().unwrap().1 = send("STOP {undeclared}", 4050);
    bad(
        validate(&descriptor, std::slice::from_ref(&kind), &[]),
        "template-type",
        descriptor.streams[0].commands.as_ref().unwrap().1.range,
    );
    descriptor.streams[0].commands.as_mut().unwrap().1 = send("STOP", 4050);
    descriptor.health.as_mut().unwrap().exchange.reply =
        template("{state:word}", 4320, TemplateContext::Reply);
    bad(
        validate(&descriptor, &[kind], &[]),
        "template-type",
        descriptor.health.as_ref().unwrap().exchange.reply.range,
    );
}
