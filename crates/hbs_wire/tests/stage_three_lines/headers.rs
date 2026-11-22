//! Compare hand header facts with generic JSON, without the stage-3 codec.

use hbs_record::{Capability, Header, IdentityReport, JobCheck};
use serde_json::Value;

use super::{array, fields};

fn check_job(json: &Value, job: &JobCheck) {
    fields(
        json,
        &["connection", "in_job", "kill_on_close", "breakaway"],
    );
    assert_eq!(json["connection"], job.connection);
    for (key, result) in [
        ("in_job", &job.in_job),
        ("kill_on_close", &job.kill_on_close),
        ("breakaway", &job.breakaway),
    ] {
        match result {
            Ok(value) => assert_eq!(json[key], *value),
            Err(error) => {
                fields(&json[key], &["error"]);
                assert_eq!(json[key]["error"], *error);
            }
        }
    }
}

pub fn compare(json: &Value, header: &Header) {
    let mut expected = vec![
        "k",
        "n",
        "record",
        "protocol",
        "tool",
        "run",
        "started_utc",
        "target",
        "clock",
        "checked",
        "dut",
        "sim_model",
    ];
    expected.extend(["registry", "input_digest", "inputs", "roles", "flags"]);
    if !header.packs.is_empty() {
        expected.push("packs");
    }
    if !header.units.is_empty() {
        expected.push("units");
    }
    if !header.selection.is_empty() {
        expected.push("selection");
    }
    if !header.images.is_empty() {
        expected.push("images");
    }
    if header.arming.is_some() {
        expected.push("arming");
    }
    if header.bench.is_some() {
        expected.push("bench");
    }
    expected.push("source");
    fields(json, &expected);
    assert_eq!(json["record"], header.record);
    assert_eq!(json["protocol"], header.protocol);
    assert_eq!(json["tool"]["name"], header.tool.name);
    assert_eq!(json["tool"]["version"], header.tool.version);
    assert_eq!(json["run"], header.run);
    assert_eq!(json["started_utc"], header.started_utc);
    assert_eq!(json["target"], header.target.as_str());
    assert_eq!(json["clock"], header.clock.as_str());
    assert_eq!(json["checked"], serde_json::json!(header.checked));
    assert_eq!(json["dut"]["name"], header.dut.name.as_str());
    assert_eq!(json["dut"]["in"], header.dut.input.as_str());
    if let Some(model) = &header.sim_model {
        assert_eq!(json["sim_model"]["in"], model.as_str());
    } else {
        assert!(json["sim_model"].is_null());
    }
    assert_eq!(json["registry"], header.registry.as_str());
    assert_eq!(json["input_digest"], header.input_digest.as_str());
    assert_eq!(json["flags"], serde_json::json!(header.flags));
    assert_eq!(array(&json["inputs"]).len(), header.inputs.len());
    for (input, typed) in array(&json["inputs"]).iter().zip(&header.inputs) {
        fields(input, &["kind", "path", "in"]);
        assert_eq!(input["kind"], typed.kind.as_str());
        assert_eq!(input["path"], typed.path);
        assert_eq!(input["in"], typed.input.as_str());
    }
    assert_eq!(array(&json["roles"]).len(), header.roles.len());
    for (role, typed) in array(&json["roles"]).iter().zip(&header.roles) {
        let mut expected = vec!["role", "type", "source", "driver"];
        if !typed.verification.is_empty() {
            expected.push("verification");
        }
        fields(role, &expected);
        assert_eq!(role["role"], typed.role.as_str());
        assert_eq!(role["type"], typed.type_id.to_string());
        assert_eq!(role["source"], typed.source.as_str());
        assert_eq!(role["driver"].as_str(), typed.driver.as_deref());
        if !typed.verification.is_empty() {
            assert_eq!(array(&role["verification"]).len(), typed.verification.len());
            for (verified, expected) in array(&role["verification"]).iter().zip(&typed.verification)
            {
                fields(verified, &["capability", "level"]);
                assert_eq!(verified["level"], expected.level.as_str());
                let capability = &verified["capability"];
                match &expected.capability {
                    Capability::Base => {
                        fields(capability, &["kind"]);
                        assert_eq!(capability["kind"], "base");
                    }
                    Capability::SafetyEof => {
                        fields(capability, &["kind"]);
                        assert_eq!(capability["kind"], "safety_eof");
                    }
                    Capability::Group(group) => {
                        fields(capability, &["kind", "group"]);
                        assert_eq!(capability["kind"], "group");
                        assert_eq!(capability["group"], group.as_str());
                    }
                }
            }
        }
    }
    if let Some(arming) = &header.arming {
        let a = &json["arming"];
        fields(
            a,
            if arming.permit.is_some() {
                &["rehearsal", "permit", "fingerprint", "jobs"]
            } else {
                &["rehearsal", "fingerprint", "jobs"]
            },
        );
        assert_eq!(a["rehearsal"], arming.rehearsal);
        assert_eq!(a["permit"].as_str(), arming.permit.as_deref());
        assert_eq!(a["fingerprint"], arming.fingerprint.as_str());
        assert_eq!(array(&a["jobs"]).len(), arming.jobs.len());
        for (json, job) in array(&a["jobs"]).iter().zip(&arming.jobs) {
            check_job(json, job);
        }
    }
    if let Some(bench) = &header.bench {
        fields(&json["bench"], &["devices"]);
        assert_eq!(array(&json["bench"]["devices"]).len(), bench.devices.len());
        for (device, expected) in array(&json["bench"]["devices"]).iter().zip(&bench.devices) {
            fields(device, &["device", "state", "expected", "reported"]);
            assert_eq!(device["device"], expected.device);
            assert_eq!(device["state"], expected.state.as_str());
            assert_eq!(array(&device["expected"]).len(), expected.expected.len());
            for (item, (key, value)) in array(&device["expected"]).iter().zip(&expected.expected) {
                fields(item, &["key", "value"]);
                assert_eq!(item["key"], key.as_str());
                assert_eq!(item["value"], *value);
            }
            let report = &device["reported"];
            match &expected.reported {
                IdentityReport::NoQuery => {
                    fields(report, &["kind"]);
                    assert_eq!(report["kind"], "no_query");
                }
                IdentityReport::Absent => {
                    fields(report, &["kind"]);
                    assert_eq!(report["kind"], "absent");
                }
                IdentityReport::Unreadable { raw } => {
                    fields(report, &["kind", "raw"]);
                    assert_eq!(report["kind"], "unreadable");
                    assert_eq!(report["raw"], *raw);
                }
                IdentityReport::Fields(items) => {
                    fields(report, &["kind", "fields"]);
                    assert_eq!(report["kind"], "fields");
                    assert_eq!(array(&report["fields"]).len(), items.len());
                    for (item, (key, value)) in array(&report["fields"]).iter().zip(items) {
                        fields(item, &["key", "value"]);
                        assert_eq!(item["key"], *key);
                        assert_eq!(item["value"], *value);
                    }
                }
            }
        }
    }
}
