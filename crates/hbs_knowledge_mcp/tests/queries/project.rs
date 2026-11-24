use hbs_bench::fixtures::dut_rig_a;
use hbs_catalog::fixtures::demo_snapshot;
use hbs_knowledge_mcp::project;
use hbs_schema::{Name, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;
use hbs_wire::knowledge::Entry;
use std::collections::BTreeMap;

#[test]
fn only_public_role_facts_leave_the_profile_and_bindings_stay_three_valued() {
    let registry = demo_snapshot();
    let mut dut = dut_rig_a();
    let range = ByteRange { start: 0, end: 0 };
    let private = ["192.0.2.42", "EXAMPLE0001", "example-host.invalid"];
    let entries = ["address", "serial", "host"]
        .into_iter()
        .zip(private)
        .map(|(key, raw)| TreeEntry {
            key: key.into(),
            key_range: range,
            value: TreeValue {
                range,
                kind: TreeKind::Text(raw.into()),
            },
        })
        .collect();
    dut.roles[0].target = Some(TreeTable { range, entries });
    dut.sim.as_mut().unwrap().value = "example-private.sim.toml".into();
    let bindings = BTreeMap::from([(Name::new("cooler").unwrap(), false)]);
    let value = project(&registry, Some(&dut), &bindings);
    let data = String::from_utf8(value.encode().unwrap()).unwrap();
    for marker in private.into_iter().chain(["example-private.sim.toml"]) {
        assert!(!data.contains(marker));
    }
    assert_eq!(value.selected_profile.as_deref(), Some("rig_a"));
    assert_eq!(value.registry_digest, registry.content.as_str());
    let role = |n: &str| {
        value.entries.iter().find_map(|e| match e {
            Entry::Role { name, bound, .. } if name == n => Some(*bound),
            _ => None,
        })
    };
    assert_eq!(role("cooler"), Some(Some(false)));
    assert_eq!(role("main"), Some(None));
    assert!(value.entries.iter().any(
        |e| matches!(e,Entry::Limit{name,maximum,..} if name=="fan_speed" && maximum=="3000 rpm")
    ));
    assert!(value.entries.iter().any(|e| matches!(e,Entry::Command{id,parameters,..} if id=="demo.fan.set_speed@1" && parameters.iter().any(|p|p.name=="speed" && p.limit.as_deref()==Some("speed")))));
    let no_dut = project(&registry, None, &bindings);
    assert!(no_dut.selected_profile.is_none());
    assert!(
        !no_dut
            .entries
            .iter()
            .any(|e| matches!(e, Entry::Role { .. } | Entry::Limit { .. }))
    );
}
