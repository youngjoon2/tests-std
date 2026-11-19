#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::settings::{SettingValue, SettingsCommand, SettingsLocations};
use futures::FutureExt;
use gpui::TestAppContext;
use hbs_catalog::{Coverage, Evidence, KnowledgeStatus};
#[path = "../../fixtures/cards.rs"]
mod fixture;
use fixture::CallKind;

struct Test {
    cx: TestAppContext,
    settings: Entity<SettingsService>,
    workspace: Entity<Workspace>,
    supply: Entity<KnowledgeSupply>,
    queries: fixture::Queries,
    tree: fixture::Sandbox,
}
impl Test {
    fn new() -> Self {
        let tree = fixture::Sandbox::default();
        let cx = TestAppContext::single();
        let queries = fixture::Queries::default();
        let (settings, workspace, supply) = cx.update(|cx| {
            let settings = cx.new(|cx| {
                SettingsService::new(
                    SettingsLocations {
                        settings_directory: Ok(tree.0.join("settings")),
                        local_app_data: Ok(tree.0.join("FAKE-local")),
                    },
                    cx,
                )
            });
            let workspace = cx.new(|_| Workspace::default());
            let supply = cx.new(|cx| {
                KnowledgeSupply::with_backend(
                    settings.clone(),
                    workspace.clone(),
                    Arc::new(queries.clone()),
                    cx,
                )
            });
            (settings, workspace, supply)
        });
        Self {
            cx,
            settings,
            workspace,
            supply,
            queries,
            tree,
        }
    }
    fn path(&self, name: &str) {
        let receipt = self.cx.read(|cx| {
            self.settings.read(cx).submit(SettingsCommand::Set(
                SettingKey::Hilbench,
                Some(SettingValue::Path(
                    self.tree.0.join(name).to_str().unwrap().into(),
                )),
            ))
        });
        self.cx.run_until_parked();
        receipt.now_or_never().unwrap().unwrap();
    }
    fn begin(&self) {
        let receipt = self
            .cx
            .read(|cx| self.settings.read(cx).submit(SettingsCommand::Reload));
        self.cx.run_until_parked();
        receipt.now_or_never().unwrap().unwrap();
        self.path("FAKE-a.exe");
        self.cx.update(|cx| {
            let project = cx.new(|cx| Project::new(self.tree.0.clone(), cx));
            self.workspace
                .update(cx, |workspace, cx| workspace.set_project(Some(project), cx));
        });
        self.cx.run_until_parked();
    }
    fn complete_supply(&self) {
        for query in KnowledgeQuery::ALL {
            assert_eq!(
                self.queries.calls().last().unwrap().kind,
                CallKind::Supply(query)
            );
            let bytes: &[u8] = match query {
                KnowledgeQuery::Capabilities => {
                    include_bytes!("../../../hbs_hilbench/fixtures/capabilities-surrogate.json")
                }
                KnowledgeQuery::Catalog => fixture::CATALOG,
                KnowledgeQuery::KbStatus => {
                    include_bytes!("../../../hbs_hilbench/fixtures/kb-status.json")
                }
            };
            self.respond(bytes);
        }
    }
    fn ready(&self) -> Arc<LoadedKnowledge> {
        self.begin();
        self.complete_supply();
        self.loaded()
    }
    fn loaded(&self) -> Arc<LoadedKnowledge> {
        self.cx
            .read(|cx| self.supply.read(cx).snapshot().loaded.clone().unwrap())
    }
    fn card(&self, name: &str) {
        self.cx.update(|cx| {
            self.supply
                .update(cx, |supply, cx| supply.request_card(name, cx))
        });
        self.cx.run_until_parked();
    }
    fn retry(&self) -> bool {
        let accepted = self
            .cx
            .update(|cx| self.supply.update(cx, |supply, cx| supply.retry_card(cx)));
        self.cx.run_until_parked();
        accepted
    }
    fn fill_cache(&self) {
        let names = [
            "FakeA", "FakeB", "FakeC", "FakeD", "FakeE", "FakeF", "FakeG", "FakeH",
        ];
        assert_eq!(names.len(), CARD_CACHE_LIMIT);
        for name in names {
            self.card(name);
            self.respond(fixture::COMPLETE);
        }
    }
    fn respond(&self, bytes: &[u8]) {
        self.queries.respond(bytes);
        self.cx.run_until_parked();
    }
    fn snapshot(&self) -> CardSnapshot {
        self.cx
            .read(|cx| self.supply.read(cx).card_snapshot().clone())
    }
    fn result(&self) -> Arc<CardResult> {
        self.snapshot().result.unwrap()
    }
    fn reload(&self) {
        self.cx
            .update(|cx| self.supply.update(cx, |supply, cx| supply.reload(cx)))
            .unwrap();
        self.cx.run_until_parked();
    }
    fn card_ids(&self) -> Vec<String> {
        self.queries
            .calls()
            .into_iter()
            .filter_map(|call| match call.kind {
                CallKind::Card(id) => Some(id),
                _ => None,
            })
            .collect()
    }
}

fn assert_basis(evidence: &Evidence) {
    let Evidence::Unverified(basis) = evidence else {
        panic!("must stay unverified")
    };
    let contracts: Vec<_> = basis.contracts().map(|id| id.as_str()).collect();
    assert!(contracts.contains(&"HC-162"));
    assert!(contracts.contains(&"HC-203"));
}

#[test]
fn explicit_card_preserves_body_sources_mismatched_id_and_evidence() {
    let t = Test::new();
    let loaded = t.ready();
    assert_eq!(t.snapshot().state, CardState::Absent);
    assert_eq!(t.queries.calls().len(), 3); // no cards in startup's ALL
    t.card("FakeA");
    assert_eq!(t.snapshot().state, CardState::Querying);
    assert!(t.snapshot().result.is_none());
    let call = t.queries.calls().pop().unwrap();
    assert_eq!(call.source, loaded.source);
    assert_eq!(call.kind, CallKind::Card("cmd:FakeA".into()));
    t.respond(fixture::COMPLETE);
    let snapshot = t.snapshot();
    assert_eq!(snapshot.state, CardState::Received);
    assert!(!snapshot.stale);
    let result = snapshot.result.unwrap();
    assert!(Arc::ptr_eq(&result.request.knowledge, &loaded));
    assert_eq!(
        result.request.knowledge.surrogate.as_deref(),
        Some("fake-query-complete")
    );
    assert_eq!(result.request.command.as_ref(), "FakeA");
    assert_eq!(result.requested_id, "cmd:FakeA");
    let reply = result.outcome.as_ref().unwrap();
    assert_eq!(reply.card.body, "FAKE body\r\nsecond line");
    assert_eq!(reply.card.id.value().unwrap(), "cmd:ExpectCanRx");
    assert_eq!(
        reply.card.sources.value().unwrap(),
        &["FAKE-source:1", "FAKE-source:1", ""]
    );
    assert_eq!(reply.card.coverage.value(), Some(&Coverage::Complete));
    assert_eq!(reply.card.coverage.status(), KnowledgeStatus::Unverified);
    assert_basis(&reply.evidence);
    assert_basis(reply.card.id.evidence().unwrap());
    assert_basis(reply.card.sources.evidence().unwrap());
    assert_basis(reply.card.coverage.evidence().unwrap());
    assert!(reply.continuation.next_offset.is_none());
    assert!(reply.continuation.next_part.is_none());
}

#[test]
fn each_continuation_keeps_exact_token_partial_and_never_reads_more() {
    for (bytes, offset, part) in [
        (
            fixture::NEXT_OFFSET,
            Some(r#"{ "fake":1.00, "raw":"\u0061" }"#),
            None,
        ),
        (fixture::NEXT_PART, None, Some(r#"["FAKE-part", 7.00]"#)),
    ] {
        let t = Test::new();
        t.ready();
        t.card("FakeA");
        t.respond(bytes);
        let result = t.result();
        let reply = result.outcome.as_ref().unwrap();
        assert_eq!(reply.card.coverage.value(), Some(&Coverage::Partial));
        assert_eq!(reply.card.id.status(), KnowledgeStatus::NotProvided);
        assert_eq!(reply.card.sources.status(), KnowledgeStatus::NotProvided);
        assert_eq!(
            reply
                .continuation
                .next_offset
                .as_ref()
                .map(|raw| raw.as_str()),
            offset
        );
        assert_eq!(
            reply
                .continuation
                .next_part
                .as_ref()
                .map(|raw| raw.as_str()),
            part
        );
        assert_basis(&reply.evidence);
        t.cx.executor()
            .advance_clock(std::time::Duration::from_secs(3600));
        t.cx.run_until_parked();
        t.card("FakeA");
        assert!(Arc::ptr_eq(&t.result(), &result));
        assert_eq!(t.queries.calls().len(), 4);
    }
}

#[test]
fn unavailable_inputs_never_query_and_alias_uses_catalog_name() {
    let t = Test::new();
    t.card("FakeA");
    assert_eq!(t.snapshot().unavailable, Some(CardUnavailable::NoKnowledge));
    assert!(t.queries.calls().is_empty());
    t.ready();
    for (name, reason) in [
        ("FakeMissing", CardUnavailable::Missing),
        ("FakeAmbiguous", CardUnavailable::Ambiguous),
    ] {
        t.card(name);
        assert_eq!(t.snapshot().state, CardState::Unavailable);
        assert_eq!(t.snapshot().unavailable, Some(reason));
        assert_eq!(t.queries.calls().len(), 3);
    }
    t.card("fakealias");
    assert_eq!(t.card_ids(), ["cmd:FakeA"]); // HC-162: not cmd:fakealias
    t.respond(fixture::COMPLETE);
    let result = t.result();
    t.card("FakeA");
    assert!(Arc::ptr_eq(&result, &t.result()));
    assert_eq!(t.card_ids().len(), 1);
}

#[test]
fn envelope_failure_keeps_kind_raw_observations_and_is_cached() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    t.respond(fixture::ERROR);
    assert_eq!(t.snapshot().state, CardState::Failed);
    let result = t.result();
    let CardFailure::Query(error) = result.outcome.as_ref().unwrap_err() else {
        panic!()
    };
    assert_eq!(
        error.kind,
        CardQueryErrorKind::Envelope {
            code: "FAKE-unknown-code".into(),
            message: "FAKE error\r\n original".into()
        }
    );
    assert_eq!(
        error.diagnostics.stdout.as_ref().unwrap().bytes,
        fixture::ERROR
    );
    assert_eq!(
        error.diagnostics.stderr.as_ref().unwrap().bytes,
        b"FAKE card stderr"
    );
    assert_eq!(error.diagnostics.exit.unwrap().code, Some(0));
    assert!(
        error
            .contracts
            .iter()
            .any(|contract| contract.id == "HC-162")
    );
    assert!(
        error
            .contracts
            .iter()
            .any(|contract| contract.id == "HC-203")
    );
    t.card("FakeB");
    t.respond(fixture::COMPLETE);
    t.card("FakeA");
    assert!(Arc::ptr_eq(&result, &t.result()));
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeB"]);
}

#[test]
fn execution_failure_preserves_missing_and_non_utf8_observations() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    let source = hbs_rpc::Error {
        kind: hbs_rpc::ErrorKind::Spawn,
        operation: "FAKE spawn".into(),
        detail: "FAKE refused".into(),
        path: Some("FAKE-executable.exe".into()),
        excerpt: vec![0xff, 0],
    };
    let failure = CardQuery::for_command("FakeA")
        .finish(Err(hbs_rpc::RunError {
            error: Box::new(source.clone()),
            observed: hbs_rpc::ObservedOutput {
                stdout: None,
                stderr: Some(vec![0xfe, 0]),
                exit: None,
            },
        }))
        .unwrap_err();
    t.queries.fail(failure);
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().state, CardState::Failed);
    let result = t.result();
    let CardFailure::Query(error) = result.outcome.as_ref().unwrap_err() else {
        panic!()
    };
    assert_eq!(error.kind, CardQueryErrorKind::Execution(Box::new(source)));
    assert!(error.diagnostics.stdout.is_none());
    assert!(error.diagnostics.exit.is_none());
    assert_eq!(error.diagnostics.stderr.as_ref().unwrap().bytes, [0xfe, 0]);
    t.card("FakeA");
    assert!(Arc::ptr_eq(&result, &t.result()));
    assert_eq!(t.card_ids().len(), 1);
}

#[test]
fn active_query_finishes_only_latest_waiter_runs_and_both_results_are_reused() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    let started = t.snapshot().started_at;
    t.card("FakeB");
    t.card("FakeC");
    assert_eq!(t.card_ids(), ["cmd:FakeA"]);
    assert_eq!(t.snapshot().started_at, started);
    assert_eq!(t.snapshot().queued.unwrap().command.as_ref(), "FakeC");
    t.respond(fixture::COMPLETE);
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeC"]);
    assert_eq!(t.snapshot().state, CardState::Querying);
    assert!(t.snapshot().result.is_none()); // A must not masquerade as C
    t.respond(fixture::NEXT_PART);
    let c = t.result();
    assert_eq!(c.request.command.as_ref(), "FakeC");
    t.card("FakeA");
    assert_eq!(t.result().request.command.as_ref(), "FakeA");
    t.card("FakeC");
    assert!(Arc::ptr_eq(&c, &t.result()));
    assert_eq!(t.card_ids().len(), 2);
}

#[test]
fn returning_to_active_request_cancels_waiter_without_sending_duplicate() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    t.card("FakeA");
    t.card("FakeB");
    t.card("fakealias");
    assert!(t.snapshot().queued.is_none());
    t.respond(fixture::COMPLETE);
    assert_eq!(t.snapshot().state, CardState::Received);
    assert_eq!(t.card_ids(), ["cmd:FakeA"]);
}

#[test]
fn reload_marks_old_result_stale_and_requires_explicit_new_request() {
    let t = Test::new();
    let old = t.ready();
    t.card("FakeA");
    t.respond(fixture::COMPLETE);
    let result = t.result();
    t.reload();
    assert!(t.snapshot().stale);
    assert!(Arc::ptr_eq(&result, &t.result()));
    t.complete_supply();
    assert!(t.snapshot().stale);
    assert!(!Arc::ptr_eq(&old, &t.loaded()));
    assert_eq!(t.card_ids().len(), 1);
    t.card("FakeA");
    assert!(!t.snapshot().stale);
    assert!(t.snapshot().result.is_none());
    t.respond(fixture::NEXT_OFFSET);
    assert!(Arc::ptr_eq(&t.result().request.knowledge, &t.loaded()));
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeA"]);
}

#[test]
fn supply_waits_for_card_then_runs_three_queries_without_interleaving() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    t.card("FakeB");
    t.reload();
    assert_eq!(t.queries.calls().len(), 4);
    assert!(t.snapshot().stale);
    assert!(t.snapshot().queued.is_none());
    assert!(
        t.cx.update(|cx| t.supply.update(cx, |s, cx| s.reload(cx)))
            .is_err()
    );
    t.respond(fixture::COMPLETE);
    assert_eq!(t.queries.calls().len(), 5);
    for query in KnowledgeQuery::ALL {
        t.card("FakeC");
        assert_eq!(
            t.snapshot().unavailable,
            Some(CardUnavailable::KnowledgeReloading)
        );
        assert_eq!(
            t.queries.calls().last().unwrap().kind,
            CallKind::Supply(query)
        );
        let bytes: &[u8] = match query {
            KnowledgeQuery::Capabilities => {
                include_bytes!("../../../hbs_hilbench/fixtures/capabilities-surrogate.json")
            }
            KnowledgeQuery::Catalog => fixture::CATALOG,
            KnowledgeQuery::KbStatus => {
                include_bytes!("../../../hbs_hilbench/fixtures/kb-status.json")
            }
        };
        t.respond(bytes);
    }
    assert_eq!(t.card_ids(), ["cmd:FakeA"]);
    t.card("FakeC");
    t.respond(fixture::COMPLETE);
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeC"]);
}

#[test]
fn path_aba_during_card_keeps_old_source_stale_and_never_rebinds_waiter() {
    let t = Test::new();
    let old = t.ready();
    t.card("FakeA");
    t.path("FAKE-b.exe");
    t.path("FAKE-a.exe");
    assert_eq!(t.queries.calls().len(), 4);
    assert!(t.snapshot().stale);
    t.respond(fixture::COMPLETE);
    assert!(Arc::ptr_eq(&t.result().request.knowledge, &old));
    assert!(t.snapshot().stale);
    assert_eq!(t.snapshot().state, CardState::Received);
    t.complete_supply();
    assert!(!Arc::ptr_eq(&old, &t.loaded()));
    assert!(t.snapshot().stale);
    t.card("FakeA");
    t.respond(fixture::COMPLETE);
    assert!(Arc::ptr_eq(&t.result().request.knowledge, &t.loaded()));
}

#[test]
fn full_cache_evicts_least_recently_used_and_alias_hit_refreshes_use() {
    let t = Test::new();
    t.ready();
    t.fill_cache();
    t.card("fakealias"); // A is now recent; B is the least recently used.
    let a = t.result();
    t.card("FakeI");
    assert_eq!(t.snapshot().state, CardState::Querying);
    assert!(t.snapshot().unavailable.is_none());
    assert_eq!(t.card_ids().len(), CARD_CACHE_LIMIT + 1);
    t.respond(fixture::COMPLETE);
    let i = t.result();
    t.card("FakeA");
    assert!(Arc::ptr_eq(&a, &t.result()));
    for name in ["FakeC", "FakeD", "FakeE", "FakeF", "FakeG", "FakeH"] {
        t.card(name);
        assert_eq!(t.snapshot().state, CardState::Received);
    }
    t.card("FakeI");
    assert!(Arc::ptr_eq(&i, &t.result()));
    assert_eq!(t.card_ids().len(), CARD_CACHE_LIMIT + 1);
    t.card("FakeB"); // Eviction permits a new explicit lookup, without reload.
    assert_eq!(t.snapshot().state, CardState::Querying);
    assert_eq!(t.card_ids().len(), CARD_CACHE_LIMIT + 2);
    t.respond(fixture::COMPLETE);
}

#[test]
fn eviction_keeps_active_query_and_caches_completion_before_latest_waiter() {
    let t = Test::new();
    t.ready();
    t.fill_cache();
    t.card("FakeI"); // Evicts completed A, never interrupts I.
    let started = t.snapshot().started_at;
    t.card("FakeA"); // Evicted A waits behind I.
    assert_eq!(t.snapshot().queued.unwrap().command.as_ref(), "FakeA");
    t.card("FakeB"); // Cache hit cancels A and promotes B over C.
    let b = t.result();
    t.card("FakeA");
    assert_eq!(t.snapshot().started_at, started);
    assert_eq!(t.snapshot().flight.unwrap().command.as_ref(), "FakeI");
    assert_eq!(t.card_ids().len(), CARD_CACHE_LIMIT + 1);
    t.respond(fixture::COMPLETE); // Stores I; starting A now evicts C.
    assert_eq!(t.snapshot().flight.unwrap().command.as_ref(), "FakeA");
    assert!(t.snapshot().result.is_none());
    assert_eq!(t.card_ids().len(), CARD_CACHE_LIMIT + 2);
    t.card("FakeI"); // Off-selection I completion was retained.
    let i = t.result();
    t.card("FakeB");
    assert!(Arc::ptr_eq(&b, &t.result()));
    t.respond(fixture::COMPLETE); // A must not replace selected B.
    assert!(Arc::ptr_eq(&b, &t.result()));
    t.card("FakeA");
    assert_eq!(t.snapshot().state, CardState::Received);
    t.card("FakeI");
    assert!(Arc::ptr_eq(&i, &t.result()));
    assert_eq!(t.card_ids().len(), CARD_CACHE_LIMIT + 2);
    t.card("FakeC");
    assert_eq!(t.snapshot().state, CardState::Querying);
    assert_eq!(t.card_ids().len(), CARD_CACHE_LIMIT + 3);
    t.respond(fixture::COMPLETE);
}

#[test]
fn failed_card_retries_once_per_explicit_request_and_replaces_cached_failure() {
    let t = Test::new();
    t.ready();
    t.card("fakealias");
    t.respond(fixture::ERROR);
    let failure = t.result();
    t.cx.executor()
        .advance_clock(std::time::Duration::from_secs(3600));
    t.cx.run_until_parked();
    t.card("FakeA");
    assert!(Arc::ptr_eq(&failure, &t.result()));
    assert_eq!(t.card_ids(), ["cmd:FakeA"]);

    assert!(t.retry());
    assert_eq!(t.snapshot().state, CardState::Querying);
    assert!(t.snapshot().result.is_none());
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeA"]);
    assert!(!t.retry()); // No duplicate while in flight.
    t.card("fakealias");
    assert_eq!(t.snapshot().state, CardState::Querying);
    t.respond(fixture::ERROR);
    let second_failure = t.result();
    assert!(!Arc::ptr_eq(&failure, &second_failure));
    t.cx.executor()
        .advance_clock(std::time::Duration::from_secs(3600));
    t.cx.run_until_parked();
    t.card("FakeA");
    assert!(Arc::ptr_eq(&second_failure, &t.result()));
    assert_eq!(t.card_ids().len(), 2);

    assert!(t.retry());
    t.respond(fixture::COMPLETE);
    let success = t.result();
    assert_eq!(t.snapshot().state, CardState::Received);
    assert!(!t.retry());
    t.card("fakealias");
    assert!(Arc::ptr_eq(&success, &t.result()));
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeA", "cmd:FakeA"]);
}

#[test]
fn retry_rejects_absent_unavailable_success_partial_and_stale_results() {
    let t = Test::new();
    assert!(!t.retry());
    t.ready();
    assert!(!t.retry());
    t.card("FakeMissing");
    assert!(!t.retry());
    for bytes in [fixture::COMPLETE, fixture::NEXT_PART, fixture::NEXT_OFFSET] {
        t.card("FakeA");
        t.respond(bytes);
        let success = t.result();
        assert!(!t.retry());
        assert!(Arc::ptr_eq(&success, &t.result()));
        t.reload();
        t.complete_supply();
    }
    t.card("FakeA");
    t.respond(fixture::ERROR);
    let failure = t.result();
    t.reload();
    assert!(!t.retry());
    t.complete_supply();
    assert!(t.snapshot().stale);
    assert!(!t.retry());
    assert!(Arc::ptr_eq(&failure, &t.result()));
    assert_eq!(t.card_ids().len(), 4);
    t.card("FakeA"); // Only explicit selection binds to the new knowledge.
    t.respond(fixture::COMPLETE);
    assert!(!t.snapshot().stale);
    assert!(!Arc::ptr_eq(
        &failure.request.knowledge,
        &t.result().request.knowledge
    ));
}

#[test]
fn queued_retry_waits_once_and_superseded_retry_preserves_cached_failure() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    t.respond(fixture::ERROR);
    let failure = t.result();
    t.card("FakeB");
    t.card("FakeA");
    assert!(t.retry());
    assert!(!t.retry());
    assert_eq!(t.snapshot().queued.unwrap().command.as_ref(), "FakeA");
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeB"]);
    t.card("FakeC"); // Latest selection supersedes the queued retry.
    t.respond(fixture::COMPLETE);
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeB", "cmd:FakeC"]);
    t.card("FakeA");
    assert!(Arc::ptr_eq(&failure, &t.result())); // Still requires explicit retry.
    assert!(t.retry());
    assert!(!t.retry());
    t.respond(fixture::COMPLETE); // C then the accepted retry, never overlapping.
    assert_eq!(
        t.card_ids(),
        ["cmd:FakeA", "cmd:FakeB", "cmd:FakeC", "cmd:FakeA"]
    );
    assert_eq!(t.snapshot().state, CardState::Querying);
    assert!(!t.retry());
    t.respond(fixture::COMPLETE);
    assert_eq!(t.snapshot().state, CardState::Received);
}

#[test]
fn retry_at_capacity_replaces_failure_without_evicting_another_card() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    t.respond(fixture::ERROR);
    for name in [
        "FakeB", "FakeC", "FakeD", "FakeE", "FakeF", "FakeG", "FakeH",
    ] {
        t.card(name);
        t.respond(fixture::COMPLETE);
    }
    t.card("FakeA");
    assert!(t.retry());
    t.respond(fixture::COMPLETE);
    for name in [
        "FakeA", "FakeB", "FakeC", "FakeD", "FakeE", "FakeF", "FakeG", "FakeH",
    ] {
        t.card(name);
        assert_eq!(t.snapshot().state, CardState::Received);
    }
    assert_eq!(t.card_ids().len(), CARD_CACHE_LIMIT + 1);
}

#[test]
fn reload_discards_queued_retry_without_rebinding_it_to_new_knowledge() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    t.respond(fixture::ERROR);
    t.card("FakeB");
    t.card("FakeA");
    assert!(t.retry());
    t.reload();
    assert!(t.snapshot().stale);
    assert_eq!(t.snapshot().state, CardState::Unavailable);
    assert!(t.snapshot().queued.is_none());
    assert!(!t.retry());
    t.respond(fixture::COMPLETE);
    t.complete_supply();
    assert_eq!(t.card_ids(), ["cmd:FakeA", "cmd:FakeB"]);
    assert!(!t.retry());
}

#[test]
fn latest_resolution_wins_and_missing_selection_discards_queued_request() {
    let t = Test::new();
    t.ready();
    t.cx.update(|cx| {
        t.supply.update(cx, |s, cx| {
            s.request_card("FakeA", cx);
            s.request_card("FakeB", cx);
            s.request_card("FakeC", cx);
        })
    });
    t.cx.run_until_parked();
    assert_eq!(t.card_ids(), ["cmd:FakeC"]);
    t.card("FakeB");
    t.card("FakeMissing");
    assert_eq!(t.snapshot().state, CardState::Unavailable);
    t.respond(fixture::COMPLETE);
    assert_eq!(t.snapshot().state, CardState::Unavailable);
    assert!(t.snapshot().result.is_none());
    t.card("FakeC");
    assert_eq!(t.snapshot().state, CardState::Received);
    assert_eq!(t.card_ids(), ["cmd:FakeC"]);
}

#[test]
fn dropping_supply_finishes_issued_card_without_starting_waiter_or_reload() {
    let t = Test::new();
    t.ready();
    t.card("FakeA");
    t.card("FakeB");
    t.reload();
    drop(t.supply);
    t.queries.respond(fixture::COMPLETE);
    t.cx.run_until_parked();
    assert_eq!(t.queries.calls().len(), 4);
}

#[test]
fn supply_only_backend_explicitly_fails_cards_without_process_fallback() {
    struct SupplyOnly(fixture::Queries);
    impl KnowledgeBackend for SupplyOnly {
        fn query(&self, source: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture {
            self.0.query(source, query)
        }
    }
    let mut t = Test::new();
    t.supply = t.cx.update(|cx| {
        cx.new(|cx| {
            KnowledgeSupply::with_backend(
                t.settings.clone(),
                t.workspace.clone(),
                Arc::new(SupplyOnly(t.queries.clone())),
                cx,
            )
        })
    });
    t.ready();
    t.card("FakeA");
    assert_eq!(t.snapshot().state, CardState::Failed);
    assert_eq!(
        t.result().outcome.as_ref().unwrap_err(),
        &CardFailure::BackendUnsupported
    );
    assert_eq!(t.queries.calls().len(), 3);
    t.card("FakeA");
    assert_eq!(t.queries.calls().len(), 3);
}

#[test]
fn invalidated_resolution_and_waiter_do_not_remain_querying() {
    let t = Test::new();
    t.ready();
    t.cx.update(|cx| {
        t.supply.update(cx, |s, cx| {
            s.request_card("FakeA", cx);
            s.reload(cx).unwrap();
        })
    });
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().state, CardState::Unavailable);
    assert_eq!(
        t.snapshot().unavailable,
        Some(CardUnavailable::KnowledgeChanged)
    );
    assert!(t.snapshot().stale);
    t.complete_supply();
    assert!(t.card_ids().is_empty());
    assert_eq!(t.snapshot().state, CardState::Unavailable);

    t.card("FakeA");
    t.card("FakeB");
    t.path("FAKE-missing.exe");
    assert_eq!(t.snapshot().state, CardState::Unavailable);
    assert!(t.snapshot().stale);
    t.respond(fixture::COMPLETE);
    assert_eq!(t.snapshot().state, CardState::Unavailable);
    assert_eq!(
        t.snapshot().unavailable,
        Some(CardUnavailable::KnowledgeChanged)
    );
    assert!(t.snapshot().flight.is_none());
    assert!(t.snapshot().result.is_none());
    assert_eq!(t.card_ids(), ["cmd:FakeA"]);
}
