//! The surface contract 24 adds to the world (`docs/interfaces/hbs_sim.md` 2.1): the traits
//! and public fields of `TwinEvent` and `TwinOpened`, the signatures of the four new functions,
//! what `opened` reports for a stage-1 twin and for a role the world does not have, and the
//! event queue of a world whose twin and model produce no event (it stays empty, and taking
//! from it changes nothing).

use std::fmt::Debug;

use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Name, Nanos, Origin, Rating, Value};
use hbs_sim::{SimError, TwinEvent, TwinOpened, TwinValue, World};

use crate::support::{Model, P, advance, set_12_volts, verb, world};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn shared_between_threads<T: Send + Sync>() {}

#[test]
fn the_new_types_are_comparable_values_for_any_thread() {
    value::<TwinEvent>();
    value::<TwinOpened>();
    shared_between_threads::<TwinEvent>();
    shared_between_threads::<TwinOpened>();
}

/// The fields are public: a host takes an event apart and sends it, and builds what an open
/// reports into its answer.
#[test]
fn the_fields_of_an_event_and_of_an_open_are_public() {
    let TwinEvent {
        role,
        reading,
        at,
        fields,
    } = TwinEvent {
        role: name("uart"),
        reading: name("line"),
        at: Nanos(3 * P),
        fields: vec![TwinValue {
            name: name("text"),
            value: Value::Text("BOOT OK".to_owned()),
            origin: Origin::Measured,
        }],
    };
    assert_eq!(
        (role.as_str(), reading.as_str(), at),
        ("uart", "line", Nanos(3 * P))
    );
    assert_eq!(fields.len(), 1);

    let TwinOpened {
        groups,
        channels,
        rating,
    } = TwinOpened {
        groups: vec![name("protection")],
        channels: vec!["1".to_owned()],
        rating: vec![Rating {
            kind: name("voltage"),
            min: None,
            max: volts(30, 0),
        }],
    };
    assert_eq!(groups, [name("protection")]);
    assert_eq!(channels, ["1"]);
    assert_eq!(rating[0].max, volts(30, 0));
}

/// The signatures of section 2.1. A change of an argument or of the answer stops this module
/// from compiling.
#[test]
fn the_new_functions_have_the_signatures_of_the_document() {
    let _: fn(&World, Nanos) -> Option<Nanos> = World::next_event_time;
    let _: fn(&mut World, usize) -> Vec<TwinEvent> = World::take_events;
    let _: fn(&World) -> usize = World::pending_events;
    let _: fn(&World, &Name) -> Result<TwinOpened, SimError> = World::opened;
}

/// `opened` reports what the twin declares (section 2.1, table 13.7): the stage-1 supply twin
/// declares no group and no rating, and its type has channels, so one channel named `1`. A role
/// the world does not have is `UnknownRole`. Asking changes nothing. An `opened` that inferred
/// groups from the twin's entries, or answered a stub, fails here.
#[test]
fn opened_reports_what_the_twin_declares() {
    let world = world(Model::A);
    let before = world.clone();
    assert_eq!(
        world.opened(&name("main")),
        Ok(TwinOpened {
            groups: Vec::new(),
            channels: vec!["1".to_owned()],
            rating: Vec::new(),
        })
    );
    assert_eq!(
        world.opened(&name("aux")),
        Err(SimError::UnknownRole(name("aux")))
    );
    assert_eq!(world, before);
}

/// The stage-1 twin has no `emit` and the board model no `emit` (sections 3.1 and 6.4: only an
/// `emit` produces an event), so through the calls and the times of the board model's rule
/// nothing is pending, nothing is taken, and taking leaves the world as it was. A queue that
/// answered anything here would answer an event no twin produced.
#[test]
fn a_world_without_forms_of_contract_24_has_no_events() {
    let mut world = world(Model::A);
    let check = |world: &mut World, at: &str| {
        assert_eq!(world.pending_events(), 0, "{at}");
        let before = world.clone();
        assert_eq!(world.take_events(usize::MAX), Vec::new(), "{at}");
        assert_eq!(world.take_events(0), Vec::new(), "{at}");
        assert_eq!(*world, before, "{at}: taking changed the world");
    };
    check(&mut world, "at the start");
    set_12_volts(&mut world);
    verb(&mut world, "on");
    check(&mut world, "after on");
    advance(&mut world, 3 * P);
    check(&mut world, "at the activation");
    assert_eq!(
        world.invoke(&name("main"), &name("current"), &[]),
        Ok(hbs_sim::TwinReply::Done {
            values: vec![TwinValue {
                name: name("current"),
                value: Value::Quantity(amps(25, 2)),
                origin: Origin::Measured,
            }],
        })
    );
    verb(&mut world, "off");
    check(&mut world, "after off");
}
