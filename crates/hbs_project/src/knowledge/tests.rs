#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::{
    derived::CatalogGeneration,
    revision::Freshness,
    service::OpenDocument,
    settings::{SettingValue, SettingsCommand, SettingsLocations},
};
use futures::FutureExt;
use gpui::TestAppContext;
#[path = "../../fixtures/knowledge.rs"]
mod fixture;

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
    fn snapshot(&self) -> KnowledgeSupplySnapshot {
        self.cx.read(|cx| self.supply.read(cx).snapshot().clone())
    }
    fn settings(&self, command: SettingsCommand) {
        let receipt = self.cx.read(|cx| self.settings.read(cx).submit(command));
        self.cx.run_until_parked();
        receipt.now_or_never().unwrap().unwrap();
    }
    fn path(&self, name: &str) {
        self.settings(SettingsCommand::Set(
            SettingKey::Hilbench,
            Some(SettingValue::Path(
                self.tree.0.join(name).to_str().unwrap().into(),
            )),
        ));
    }
    fn project(&self, name: &str) -> Entity<Project> {
        let project = self
            .cx
            .update(|cx| cx.new(|cx| Project::new(self.tree.0.join(name), cx)));
        self.cx.update(|cx| {
            self.workspace
                .update(cx, |w, cx| w.set_project(Some(project.clone()), cx))
        });
        self.cx.run_until_parked();
        project
    }
    fn reload(&self) -> Result<(), ReloadRejected> {
        let result = self
            .cx
            .update(|cx| self.supply.update(cx, |s, cx| s.reload(cx)));
        self.cx.run_until_parked();
        result
    }
    fn success(&self, surrogate: bool) {
        for _ in 0..3 {
            self.queries.succeed(surrogate);
            self.cx.run_until_parked();
        }
    }
    fn ready(&self) -> Entity<Project> {
        self.settings(SettingsCommand::Reload);
        self.path("FAKE-a.exe");
        self.project("")
    }
    fn open(&self, project: &Entity<Project>, name: &str) -> Entity<OpenDocument> {
        let root = self.cx.read(|cx| project.read(cx).root().to_path_buf());
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join(name);
        std::fs::write(&file, crate::fixtures::PLAIN_TC).unwrap();
        let task = self
            .cx
            .update(|cx| project.update(cx, |p, cx| p.open(file, cx)));
        self.cx.run_until_parked();
        task.now_or_never().unwrap().unwrap()
    }
    fn assert_catalog(
        &self,
        document: &Entity<OpenDocument>,
        catalog: Option<&Catalog>,
    ) -> CatalogGeneration {
        self.cx.read(|cx| {
            let document = document.read(cx);
            let derived = document.derived().read(cx);
            let result = derived.last_applied().unwrap();
            // T074 decisions 3,4 and interface 2 section 10.4: inspect the
            // consumer's current plan/Studio analysis, not the supply snapshot.
            assert!(!derived.is_updating());
            assert_eq!(derived.last_freshness(), Some(Freshness::Current));
            assert_eq!(result.stamp, document.snapshot().stamp);
            assert_eq!(&result.catalog_generation, derived.catalog_generation());
            assert_eq!(
                result.analysis.plan.inputs.catalog.is_none(),
                catalog.is_none()
            );
            assert_eq!(
                *result.analysis,
                hbs_plan::calculate_analysis(&document.snapshot().document, catalog)
            );
            derived.catalog_generation().clone()
        })
    }
}

#[test]
fn classification_shape_failure_is_catalog_failure_and_clears_supplied_knowledge() {
    let t = Test::new();
    let project = t.ready();
    let document = t.open(&project, "FAKE.csv");
    t.success(false);
    assert!(t.snapshot().loaded.is_some());
    t.reload().unwrap();
    t.queries.respond(include_bytes!(
        "../../../hbs_hilbench/fixtures/classification-capabilities.json"
    ));
    t.cx.run_until_parked();
    t.queries.respond(include_bytes!(
        "../../../hbs_hilbench/fixtures/classification-invalid.json"
    ));
    t.cx.run_until_parked();
    // The base catalog query succeeds; P11 validation waits for snapshot creation.
    assert_eq!(
        t.queries.calls().last().unwrap().1,
        KnowledgeQuery::KbStatus
    );
    t.queries.succeed(false);
    t.cx.run_until_parked();
    let snapshot = t.snapshot();
    assert_eq!(snapshot.state, KnowledgeState::Failed);
    assert!(snapshot.loaded.is_none());
    let failure = snapshot.failure.unwrap();
    assert_eq!(failure.query, KnowledgeQuery::Catalog);
    let error = failure.error.as_ref().unwrap();
    let hbs_hilbench::ErrorKind::Shape {
        path,
        problem,
        excerpt,
    } = &error.kind
    else {
        panic!()
    };
    assert_eq!(path, "$.commands[1].wait.timeout_param");
    assert_eq!(*problem, hbs_hilbench::ShapeProblem::Null);
    assert!(
        std::str::from_utf8(&excerpt.bytes)
            .unwrap()
            .contains("FakeInvalid")
    );
    assert!(failure.description.contains("FakeInvalid"));
    assert!(failure.description.contains("FAKE diagnostic stderr"));
    assert!(error.diagnostics.stdout.is_some());
    assert_eq!(error.diagnostics.exit.unwrap().code, Some(0));
    assert_eq!(t.queries.calls().len(), 6); // no retry or substitute query
    t.assert_catalog(&document, None);
}

#[test]
fn creation_and_missing_checking_paths_do_not_query_or_poll() {
    let t = Test::new();
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().state, KnowledgeState::Absent); // decisions 3,7
    assert_eq!(t.reload(), Err(ReloadRejected::NoProject));
    t.project("");
    assert!(
        matches!(t.snapshot().state, KnowledgeState::Unavailable { reason, .. } if reason == "설정 경로 확인 중")
    );
    assert!(t.queries.calls().is_empty());
    t.settings(SettingsCommand::Reload);
    assert!(
        matches!(t.snapshot().state, KnowledgeState::Unavailable { path: Some(_), reason } if !reason.is_empty())
    );
    t.cx.executor()
        .advance_clock(std::time::Duration::from_secs(3600));
    t.cx.run_until_parked();
    assert!(t.queries.calls().is_empty()); // PF-4, decision 3
    t.path("FAKE-a.exe");
    assert_eq!(t.queries.calls().len(), 1);
    t.success(false);
    assert!(t.snapshot().loaded.unwrap().surrogate.is_none()); // absence is not confirmation
}

#[test]
fn sequential_queries_publish_snapshot_and_recalculate_existing_document() {
    let t = Test::new();
    let project = t.ready();
    let document = t.open(&project, "FAKE.csv");
    let derived = t.cx.read(|cx| document.read(cx).derived().clone());
    let old_generation =
        t.cx.read(|cx| derived.read(cx).catalog_generation().clone());
    for query in KnowledgeQuery::ALL {
        let calls = t.queries.calls();
        let (source, actual) = calls.last().unwrap();
        assert_eq!(*actual, query); // decision 4: exact order, one executable and root
        assert_eq!(source.executable, t.tree.0.join("FAKE-a.exe"));
        assert_eq!(source.root, t.tree.0);
        assert!(t.snapshot().loaded.is_none()); // no partial knowledge
        t.queries.succeed(true);
        t.cx.run_until_parked();
    }
    let loaded = t.snapshot().loaded.unwrap();
    assert_eq!(t.snapshot().state, KnowledgeState::Loaded);
    assert_eq!(loaded.surrogate.as_deref(), Some("fake-query-complete"));
    assert_eq!(
        loaded.catalog.commands(),
        loaded.snapshot.catalog().commands()
    );
    assert_eq!(loaded.catalog.commands().len(), 4);
    assert!(loaded.catalog.versions().runner.value().is_none()); // HC-158
    assert!(loaded.catalog.versions().catalog.value().is_none());
    assert!(loaded.catalog.versions().kb.value().is_none());
    assert!(!loaded.contracts.is_empty());
    t.cx.read(|cx| {
        let d = derived.read(cx);
        assert_ne!(*d.catalog_generation(), old_generation); // T061 10.4
        assert_eq!(
            *d.last_applied().unwrap().analysis,
            hbs_plan::calculate_analysis(
                &document.read(cx).snapshot().document,
                Some(&loaded.catalog)
            )
        );
    });
    t.cx.executor()
        .advance_clock(std::time::Duration::from_secs(3600));
    t.cx.run_until_parked();
    assert_eq!(t.queries.calls().len(), 3); // no automatic refresh
    t.reload().unwrap();
    assert!(Arc::ptr_eq(&loaded, t.snapshot().loaded.as_ref().unwrap()));
    assert_eq!(t.reload(), Err(ReloadRejected::QueryInProgress));
    assert_eq!(t.queries.calls().len(), 4);
    t.success(true);
    assert!(!Arc::ptr_eq(
        &loaded.catalog,
        &t.snapshot().loaded.unwrap().catalog
    ));
}

#[test]
fn every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts() {
    for failed in KnowledgeQuery::ALL {
        let t = Test::new();
        let project = t.ready();
        let document = t.open(&project, "FAKE.csv");
        t.assert_catalog(&document, None);
        t.success(true);
        let loaded = t.snapshot().loaded.unwrap();
        let loaded_generation = t.assert_catalog(&document, Some(&loaded.catalog));
        t.reload().unwrap();
        assert!(t.snapshot().loaded.is_some()); // decision 4: same-path refresh retains until failure
        assert_eq!(
            t.assert_catalog(&document, Some(&loaded.catalog)),
            loaded_generation
        );
        for query in KnowledgeQuery::ALL {
            if query == failed {
                t.queries.respond(b"FAKE malformed response");
                t.cx.run_until_parked();
                break;
            }
            t.queries.succeed(true);
            t.cx.run_until_parked();
            assert_eq!(
                t.assert_catalog(&document, Some(&loaded.catalog)),
                loaded_generation
            ); // decision 4: partial replies do not replace the old catalog
        }
        let snapshot = t.snapshot();
        assert_eq!(snapshot.state, KnowledgeState::Failed);
        assert!(snapshot.loaded.is_none());
        assert_ne!(t.assert_catalog(&document, None), loaded_generation);
        // Acceptance 3: Project must also retain None for documents opened later.
        let later = t.open(&project, "FAKE-after-failure.csv");
        t.assert_catalog(&later, None);
        let failure = snapshot.failure.unwrap();
        assert_eq!(failure.query, failed);
        assert!(failure.description.contains("FAKE malformed response"));
        assert!(failure.description.contains("FAKE diagnostic stderr"));
        assert_eq!(
            failure
                .error
                .as_ref()
                .unwrap()
                .diagnostics
                .stdout
                .as_ref()
                .unwrap()
                .bytes,
            b"FAKE malformed response"
        );
        assert_eq!(t.queries.calls().len(), 4 + failed as usize);
    }
}

#[test]
fn path_change_clears_immediately_serializes_and_discards_even_aba_results() {
    let t = Test::new();
    let project = t.ready();
    let document = t.open(&project, "FAKE.csv");
    t.success(true);
    let loaded = t.snapshot().loaded.unwrap();
    let loaded_generation = t.assert_catalog(&document, Some(&loaded.catalog));
    t.reload().unwrap();
    assert_eq!(
        t.assert_catalog(&document, Some(&loaded.catalog)),
        loaded_generation
    );
    let started = t.snapshot().flight.unwrap().started_at;
    t.path("FAKE-b.exe");
    assert!(t.snapshot().loaded.is_none()); // decision 3
    // Acceptance 4: clear before releasing the still-pending old query.
    let cleared_generation = t.assert_catalog(&document, None);
    assert_ne!(cleared_generation, loaded_generation);
    let later = t.open(&project, "FAKE-after-path-change.csv");
    t.assert_catalog(&later, None);
    assert_eq!(t.queries.calls().len(), 4); // decision 5: no concurrent flight
    assert_eq!(t.snapshot().flight.unwrap().started_at, started);
    assert_eq!(
        t.snapshot().queued.unwrap().executable,
        t.tree.0.join("FAKE-b.exe")
    );
    t.path("FAKE-a.exe");
    assert_eq!(t.assert_catalog(&document, None), cleared_generation);
    t.success(true); // old A result is stale, despite same current path
    assert!(t.snapshot().loaded.is_none());
    assert_eq!(t.assert_catalog(&document, None), cleared_generation);
    t.assert_catalog(&later, None);
    assert_eq!(t.queries.calls().len(), 7);
    t.success(false);
    assert_eq!(t.snapshot().state, KnowledgeState::Loaded);
    let loaded = t.snapshot().loaded.unwrap();
    let loaded_generation = t.assert_catalog(&document, Some(&loaded.catalog));
    assert_ne!(loaded_generation, cleared_generation);
    t.assert_catalog(&later, Some(&loaded.catalog));
    t.path("FAKE-b.exe");
    assert!(t.snapshot().loaded.is_none());
    assert_ne!(t.assert_catalog(&document, None), loaded_generation);
    t.assert_catalog(&later, None);
    assert_eq!(
        t.queries.calls().last().unwrap().0.executable,
        t.tree.0.join("FAKE-b.exe")
    );
    t.success(false);
    let loaded = t.snapshot().loaded.unwrap();
    t.assert_catalog(&document, Some(&loaded.catalog));
    t.assert_catalog(&later, Some(&loaded.catalog));
}

#[test]
fn project_replacement_and_close_reject_old_completion_without_cancellation() {
    let t = Test::new();
    let first = t.ready();
    let first_document = t.open(&first, "FAKE.csv");
    t.success(true);
    let loaded = t.snapshot().loaded.unwrap();
    let first_generation = t.assert_catalog(&first_document, Some(&loaded.catalog));
    t.reload().unwrap();
    let second = t.project("FAKE-second");
    // Decisions 3,5: the replaced project is cleared while its query is pending.
    let cleared_first = t.assert_catalog(&first_document, None);
    assert_ne!(cleared_first, first_generation);
    let later = t.open(&first, "FAKE-after-replacement.csv");
    t.assert_catalog(&later, None);
    let second_document = t.open(&second, "FAKE.csv");
    t.assert_catalog(&second_document, None);
    assert_eq!(t.queries.calls().len(), 4);
    t.success(true);
    assert!(t.snapshot().loaded.is_none());
    assert_eq!(t.assert_catalog(&first_document, None), cleared_first);
    t.assert_catalog(&second_document, None);
    assert_eq!(t.queries.calls().len(), 7);
    assert_eq!(
        t.queries.calls().last().unwrap().0.root,
        t.cx.read(|cx| second.read(cx).root().to_path_buf())
    );
    t.success(false);
    let loaded = t.snapshot().loaded.unwrap();
    let second_generation = t.assert_catalog(&second_document, Some(&loaded.catalog));
    t.reload().unwrap();
    t.cx.update(|cx| t.workspace.update(cx, |w, cx| w.set_project(None, cx)));
    t.cx.run_until_parked();
    assert_eq!(t.snapshot().state, KnowledgeState::Absent);
    let cleared_second = t.assert_catalog(&second_document, None);
    assert_ne!(cleared_second, second_generation);
    let later = t.open(&second, "FAKE-after-close.csv");
    t.assert_catalog(&later, None);
    t.success(true);
    assert_eq!(t.snapshot().state, KnowledgeState::Absent);
    assert!(t.snapshot().loaded.is_none());
    assert_eq!(t.assert_catalog(&first_document, None), cleared_first);
    assert_eq!(t.assert_catalog(&second_document, None), cleared_second);
    t.assert_catalog(&later, None);
    assert_eq!(t.queries.calls().len(), 12);
}

#[test]
fn missing_path_during_flight_keeps_observation_and_never_injects_result() {
    let t = Test::new();
    t.ready();
    t.path("FAKE-missing.exe");
    assert!(matches!(
        t.snapshot().state,
        KnowledgeState::Unavailable { .. }
    ));
    assert!(t.snapshot().flight.is_some());
    assert_eq!(t.reload(), Err(ReloadRejected::QueryInProgress));
    t.success(true);
    assert!(matches!(
        t.snapshot().state,
        KnowledgeState::Unavailable { .. }
    ));
    assert!(t.snapshot().loaded.is_none());
    assert!(t.snapshot().flight.is_none());
    assert!(matches!(
        t.reload(),
        Err(ReloadRejected::PathUnavailable(_))
    ));
    assert_eq!(t.queries.calls().len(), 3);
}

#[test]
fn coalesced_project_aba_is_a_new_generation_and_does_not_restart_same_project() {
    let t = Test::new();
    let first = t.ready();
    t.cx.update(|cx| {
        let second = cx.new(|cx| Project::new(t.tree.0.join("FAKE-second"), cx));
        t.workspace.update(cx, |w, cx| {
            w.set_project(Some(second), cx);
            w.set_project(Some(first.clone()), cx);
        });
    });
    t.cx.run_until_parked();
    t.success(true);
    assert!(t.snapshot().loaded.is_none()); // decision 5, despite coalesced observe
    assert_eq!(t.queries.calls().len(), 4);
    t.success(true);
    t.cx.update(|cx| {
        t.workspace
            .update(cx, |w, cx| w.set_project(Some(first), cx))
    });
    t.settings(SettingsCommand::Set(
        SettingKey::UiFont,
        Some(SettingValue::Font(18)),
    ));
    t.settings(SettingsCommand::Reload);
    assert_eq!(t.queries.calls().len(), 6); // decision 3: unrelated notifications are not reloads
}

#[test]
fn default_path_metadata_is_preserved_without_discovery_by_supply() {
    let t = Test::new();
    let bin = t.tree.0.join("FAKE-local/hilbench/bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("hilbench.exe"), b"FAKE ONLY").unwrap();
    t.settings(SettingsCommand::Reload);
    t.project("");
    t.success(false);
    let loaded = t.snapshot().loaded.unwrap();
    assert!(loaded.source.default_location); // decision 2, settings owns default selection
    assert_eq!(loaded.source.executable, bin.join("hilbench.exe"));
    assert!(
        t.queries
            .calls()
            .iter()
            .all(|(source, _)| source.default_location)
    );
}
