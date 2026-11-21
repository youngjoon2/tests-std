//! What package S2-C3 row j0 added to the record codec before its wave package (S2-N12) writes
//! the new members (`hbs_wire.md` 19, `hbs_record.md` 18):
//!
//! - the labels row j0 added (`ReadCause::Identity`, `FaultKind::IdentityMismatch`) are read and
//!   written with their spellings, through the closed tables of `hbs_record`;
//! - a member row j0 added that holds something (a refused read, the refusals of preflight, the
//!   reason of a safe plan that sends nothing, a refusal of a stage-2 check) is refused by the
//!   writer, so that nothing it holds is dropped from the bytes; so is the data of a refusing
//!   diagnostic the fix round added (`fix.md` C3), which the reader reports as unknown members;
//! - the simulator's units input is a stage stub, and its unit table is the record's.

use hbs_record::fixtures::{TEXT_RUN_LIMIT_STATIC, TEXT_RUN_SIM_LOST};
use hbs_record::{
    ActionOutcome, Event, EventBody, FaultKind, IdentityCause, PackUnit, PreflightRefusal,
    ReadCause, RefusalError, RefusedAbout, SafeNothing,
};
use hbs_schema::fixtures::{decimal, name, type_name};
use hbs_schema::{Digest, UnitDecl, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::{
    decode_line, decode_units, encode_line, encode_units, pack_unit_table, unit_table,
};

/// Line `number` (1-based) of the reference record `sim_lost`, read with the product table.
fn sim_lost(number: usize) -> (&'static str, Event) {
    let Some(line) = TEXT_RUN_SIM_LOST.lines().nth(number - 1) else {
        panic!("sim_lost has no line {number}");
    };
    match decode_line(line, &UnitTable::product()) {
        Ok(received) => (line, received.value),
        Err(error) => panic!("{error:?}: {line}"),
    }
}

fn refused_to_write(event: &Event) -> bool {
    matches!(
        encode_line(event, &UnitTable::product()),
        Err(WireError::Unencodable { .. })
    )
}

/// The two labels row j0 added go through the closed tables both ways.
/// Catches: a spelling missing from `hbs_record`'s table (the line would not read), a writer
/// that spells the label another way.
#[test]
fn the_labels_row_j0_added_are_read_and_written_with_their_spellings() {
    let (line, _) = sim_lost(8);
    let changed = line.replacen("\"port_lost\"", "\"identity_mismatch\"", 1);
    let received = match decode_line(&changed, &UnitTable::product()) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}: {changed}"),
    };
    let EventBody::Fault(fault) = &received.value.body else {
        panic!("line 8 of sim_lost is a fault");
    };
    assert_eq!(fault.kind, FaultKind::IdentityMismatch);
    assert_eq!(
        encode_line(&received.value, &UnitTable::product()).as_deref(),
        Ok(changed.as_str())
    );

    let (line, _) = sim_lost(5);
    let changed = line.replacen("\"precondition\"", "\"identity\"", 1);
    let received = match decode_line(&changed, &UnitTable::product()) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}: {changed}"),
    };
    let EventBody::Read(read) = &received.value.body else {
        panic!("line 5 of sim_lost is a read");
    };
    assert_eq!(read.cause, ReadCause::Identity);
    assert_eq!(
        encode_line(&received.value, &UnitTable::product()).as_deref(),
        Ok(changed.as_str())
    );
}

/// A refused read is not read in this version: its `outcome` is a spelling the read line does
/// not take yet. The writer refuses one.
/// Catches: a reader that takes `refused` as some outcome of the exchange; a writer that writes
/// a refused read without its refusal.
#[test]
fn a_refused_read_is_s2_n12s() {
    let (line, mut event) = sim_lost(7);
    let changed = line.replacen("\"outcome\":\"unknown\"", "\"outcome\":\"refused\"", 1);
    assert_eq!(
        decode_line(&changed, &UnitTable::product()).map(|received| received.value),
        Err(WireError::WrongType { field: "outcome" })
    );
    let EventBody::Read(read) = &mut event.body else {
        panic!("line 7 of sim_lost is a read");
    };
    read.outcome = ActionOutcome::Refused(RefusalError::GroupNotOffered {
        group: name("protection"),
    });
    read.t = None;
    read.clock = None;
    read.detail = None;
    assert!(refused_to_write(&event));
}

/// Every member row j0 added that holds something is refused by the writer.
/// Catches: a writer that drops the refusals of preflight, the reason of an empty safe plan or
/// the members of a stage-2 refusal from the bytes.
#[test]
fn every_member_row_j0_added_is_refused_by_the_writer() {
    let (_, mut plan) = sim_lost(2);
    let EventBody::SafePlan(safe_plan) = &mut plan.body else {
        panic!("line 2 of sim_lost is a safe plan");
    };
    safe_plan.plan.clear();
    safe_plan.nothing = Some(SafeNothing::Position(name("leave")));
    assert!(refused_to_write(&plan));

    let refused = Event {
        n: 1,
        source: hbs_schema::Source::Simulated,
        body: EventBody::Refused(hbs_record::Refused {
            stage: hbs_record::RefusalStage::Preflight,
            diagnostics: Vec::new(),
            preflight: vec![PreflightRefusal {
                kind: "image-missing".to_owned(),
                subject: "app".to_owned(),
                place: None,
            }],
        }),
    };
    assert!(refused_to_write(&refused));

    let Some(action_line) = TEXT_RUN_SIM_LOST
        .lines()
        .position(|line| line.contains("\"k\":\"action\""))
    else {
        panic!("sim_lost has an action line");
    };
    let (_, action) = sim_lost(action_line + 1);
    for refusal in [
        RefusalError::GroupNotOffered {
            group: name("flash"),
        },
        RefusalError::IdentityUnverified {
            check: 1,
            cause: IdentityCause::OriginWeak,
        },
    ] {
        let mut event = action.clone();
        let EventBody::Action(line) = &mut event.body else {
            panic!("an action line");
        };
        line.outcome = ActionOutcome::Refused(refusal.clone());
        line.t = None;
        line.clock = None;
        line.detail = None;
        assert!(refused_to_write(&event), "{refusal:?}");
    }
}

/// The data of a refusing diagnostic besides its limit note (`hbs_record.md` 19.2: `profile`,
/// `safe_order`, `file`; package S2-C3's fix round, `fix.md` C3) is S2-N12's to write and to
/// read. The writer refuses a diagnostic that holds some; the reader takes none of the three
/// members and reports each by its path; a line without them is written back as it was.
/// Catches: a writer that drops the profile, the name or the file from the bytes (the line
/// would read back as a diagnostic that names none); a reader that takes one of the members
/// without reporting it.
#[test]
fn the_data_of_a_refusing_diagnostic_is_s2_n12s() {
    let Some(line) = TEXT_RUN_LIMIT_STATIC.lines().nth(1) else {
        panic!("limit_static has a refused line");
    };
    let received = match decode_line(line, &UnitTable::product()) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}: {line}"),
    };
    assert!(received.unknown_fields.is_empty());
    assert_eq!(
        encode_line(&received.value, &UnitTable::product()).as_deref(),
        Ok(line)
    );
    let earlier = Digest::new(&format!("sha256:{}", "d".repeat(64))).unwrap();
    for about in [
        RefusedAbout::Profile(name("ecu_b")),
        RefusedAbout::SafeOrder {
            profile: name("ecu_a"),
            name: name("fan"),
        },
        RefusedAbout::File(earlier.clone()),
    ] {
        let mut event = received.value.clone();
        let EventBody::Refused(refused) = &mut event.body else {
            panic!("line 2 of limit_static is a refused line");
        };
        let Some(diagnostic) = refused.diagnostics.first_mut() else {
            panic!("the refused line of limit_static has a diagnostic");
        };
        diagnostic.about = Some(about.clone());
        assert!(refused_to_write(&event), "{about:?}");
    }

    let close = "\"from\":\"arg:voltage\"}";
    assert_eq!(line.matches(close).count(), 1);
    let with = line.replacen(
        close,
        &format!(
            "{close},\"profile\":\"ecu_b\",\"safe_order\":\"fan\",\"file\":\"{}\"",
            earlier.as_str()
        ),
        1,
    );
    let read = match decode_line(&with, &UnitTable::product()) {
        Ok(read) => read,
        Err(error) => panic!("{error:?}: {with}"),
    };
    assert_eq!(read.value, received.value);
    assert_eq!(read.unknown_fields.len(), 3, "{:?}", read.unknown_fields);
    for (path, member) in read
        .unknown_fields
        .iter()
        .zip(["profile", "safe_order", "file"])
    {
        assert!(path.ends_with(&format!(".{member}")), "{path}");
    }
}

/// The units input of the simulator is a stage stub both ways; its table is the table a
/// record header with the same declarations gives.
/// Catches: a stub that writes something S2-N12 has not specified; a simulator table built
/// another way than a record's.
#[test]
fn the_units_input_is_a_stub_and_its_table_is_the_records() {
    let units = vec![PackUnit {
        pack: type_name("demo"),
        unit: UnitDecl {
            symbol: "rpm".to_owned(),
            dimension: "demo.rotation".to_owned(),
            factor: decimal(1, 0),
        },
    }];
    assert_eq!(encode_units(&units), Err(WireError::NotInThisStage));
    assert_eq!(decode_units("[]\n"), Err(WireError::NotInThisStage));

    let (_, header) = sim_lost(1);
    let EventBody::Header(mut header) = header.body else {
        panic!("line 1 of sim_lost is the header");
    };
    assert_eq!(pack_unit_table(&[]), unit_table(&header));
    assert_eq!(pack_unit_table(&[]).0, UnitTable::product());
    header.units = units.clone();
    let (table, problems) = pack_unit_table(&units);
    assert_eq!((table.clone(), problems), unit_table(&header));
    assert!(table.lookup("rpm").is_some());
}
