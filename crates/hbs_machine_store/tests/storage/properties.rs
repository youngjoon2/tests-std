use super::*;
use hbs_bench::{IdentityGap, IdentityState, ReportedIdentity};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]
    /// Catches loss of raw identity text, duplicate reported fields, optional facts or extreme timestamps.
    #[test]
    fn generated_permits_round_trip_every_identity_variant(
        raw in ".{0,80}",
        expires in any::<i64>(),
        choice in 0u8..4,
        report in 0u8..4,
        without_watchdog in any::<bool>(),
        bundle in any::<bool>(),
    ) {
        let (folder, root) = scratch();
        let mut permit = fixtures::permit();
        permit.expires_utc = expires;
        permit.without_watchdog = without_watchdog;
        permit.binding.test_bundle = bundle.then(|| digest('f'));
        permit.binding.identities[0].state = match choice {
            0 => IdentityState::Matched,
            1 => IdentityState::NotDeclared,
            2 => IdentityState::Unverifiable,
            _ => IdentityState::Mismatched { gaps: vec![
                IdentityGap::Missing { key: name("missing"), expected: raw.clone() },
                IdentityGap::Repeated { key: name("repeated"), expected: raw.clone(), reported: vec![raw.clone(), raw.clone()] },
                IdentityGap::Differs { key: name("differs"), expected: "expected".to_owned(), reported: raw.clone() },
            ] },
        };
        permit.binding.identities[0].reported = match report {
            0 => ReportedIdentity::NoQuery,
            1 => ReportedIdentity::Absent,
            2 => ReportedIdentity::Unreadable { raw },
            _ => ReportedIdentity::Fields(vec![("serial".to_owned(), raw.clone()), ("serial".to_owned(), raw)]),
        };
        fixtures::write_permit(&root, &permit).unwrap();
        let read = writer(&root).read_permit(&permit.id).unwrap();
        prop_assert_eq!(read, Some(permit));
        fs::remove_dir_all(folder).unwrap();
    }
}
