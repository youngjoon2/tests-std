//! Package FU3-UI (U2, BOARD 5): a result whose analysis went stale is told apart on the
//! panel's rows (honesty rule 3, `ux.md` 3: the current layer leaves out both the freshness word
//! and its icon; `낡음` comes with its word, and with its icon where the row has no other).
use super::*;
use crate::support::Harness;
use hbs_ui::UiLanguage::{English, Korean};
use hbs_ui::icons::Icon;
use hbs_workspace::LayerState;

/// One text-layer and one registry-layer finding, all three layers run: published with the
/// current inputs, no row says a freshness word and no row has the `Refresh` icon; published
/// against inputs that moved on (`Now::inputs`), the text layer and its finding stay as they
/// were, while the registry layer, its finding and the bench layer say ` · 낡음` / ` · Stale`,
/// and the bench layer (no finding) has the `Refresh` icon. Both languages. Catches a stale
/// layer or finding drawn as a current one (the word left out with the icon), and a current one
/// that says `현재` or `낡음`.
#[gpui::test]
fn rows_of_a_stale_analysis_say_stale_and_current_rows_say_no_freshness(cx: &mut TestAppContext) {
    for (lang, stale, current) in [
        (Korean, " · 낡음", "현재"),
        (English, " · Stale", "Current"),
    ] {
        let mut h = Harness::open(cx, &["tests/boot.hbt"], |_, s, a, w, c| {
            a.update(c, |look, cx| look.set_language(lang, cx));
            create_problems(
                ProblemsServices::new(s.documents, s.navigator, s.analysis),
                a,
                0,
                w,
                c,
            )
        });
        h.draw();
        let id = h.ids[0];
        let (mut analysis, now) = h.update(|v, _, cx| {
            let a = v.services().analysis();
            let a = a.read(cx);
            (
                (*a.snapshot(id).unwrap_or_else(|| panic!("analysis"))).clone(),
                a.now(id).unwrap_or_else(|| panic!("current key")),
            )
        });
        let mut text = hbs_workspace::fixtures::analysis_example().done.findings[0].clone();
        text.layer = CheckLayer::Text;
        text.diagnostic.range = ByteRange { start: 0, end: 0 };
        let mut registry = text.clone();
        registry.layer = CheckLayer::Registry;
        analysis.findings = vec![text, registry].into();
        analysis.layers = [LayerState::Done, LayerState::Done, LayerState::Done];
        let analysis = Arc::new(analysis);
        let names = [
            lang.label("Text", "텍스트"),
            lang.label("Registry", "레지스트리"),
            lang.label("DUT profile and bench", "DUT 프로필과 벤치"),
        ];
        // Current.
        h.update(|v, w, c| v.set_analysis(id, Some(analysis.clone()), Some(now), w, c))
            .unwrap_or_else(|e| panic!("{e:?}"));
        h.draw();
        let painted = frame(&mut h).painted;
        let labels: Vec<String> = painted
            .iter()
            .filter_map(|r| r.label.as_ref().map(|l| l.to_string()))
            .collect();
        for (i, name) in names.iter().enumerate() {
            let count = usize::from(i < 2);
            assert!(
                labels.iter().any(|l| *l == format!("{name} · {count}")),
                "{name} at {lang:?}: {labels:?}"
            );
        }
        assert!(
            labels
                .iter()
                .all(|l| !l.ends_with(stale) && !l.contains(current)),
            "{labels:?}"
        );
        assert!(painted.iter().all(|r| r.icon != Some(Icon::Refresh)));
        // Stale: the workspace's inputs moved on since the analysis.
        let later = Now {
            inputs: now.inputs.wrapping_add(1),
            ..now
        };
        h.update(|v, w, c| v.set_analysis(id, Some(analysis), Some(later), w, c))
            .unwrap_or_else(|e| panic!("{e:?}"));
        h.draw();
        let painted = frame(&mut h).painted;
        let row = |label: String| {
            painted
                .iter()
                .find(|r| r.label.as_deref() == Some(label.as_str()))
                .cloned()
                .unwrap_or_else(|| panic!("no row {label} at {lang:?}: {painted:?}"))
        };
        row(format!("{} · 1", names[0]));
        row(format!("{} · 1{stale}", names[1]));
        let bench = row(format!("{} · 0{stale}", names[2]));
        assert_eq!(bench.icon, Some(Icon::Refresh));
        // Of the two findings, the text layer's stays current and the registry layer's is stale.
        let findings: Vec<_> = painted
            .iter()
            // Each finding under its own layer (review L8).
            .filter(|r| r.depth == 2 && r.detail.as_deref() == Some("1:1"))
            .collect();
        assert_eq!(findings.len(), 2, "{painted:?}");
        assert_eq!(
            findings
                .iter()
                .filter(|r| r.label.as_deref().is_some_and(|l| l.ends_with(stale)))
                .count(),
            1,
            "{findings:?}"
        );
    }
}
