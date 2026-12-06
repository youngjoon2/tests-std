//! The full-screen language sweep (ACC-7.25, `ux.md` 13, package UXR-L2): the assembled app is
//! started in one language, walked through every panel, subview, menu, overlay, dialog and the
//! settings window's categories, and every text the windows laid out is read. A Korean window
//! holds no two English words in a row outside the allowed list; an English window holds no
//! Hangul outside it.
//!
//! The text is read below the views: the test platform's text system is wrapped
//! ([`Recorder`]) and every line the windows shape is kept, so a text that no frame or selector
//! names is read too. Each language starts an app of its own, so a line shaped in the other
//! language is never in the cache of the one read.
//!
//! The allowed list ([`ALLOWED`], [`ALLOWED_PAIRS`], [`allowed_hangul`]) holds, each with its
//! reason: keywords and spellings of the files, format and proper names, key names, units, the
//! words `ux.md` 3 declares the same in both languages, the text after a raw marker
//! (`ux.md` 13.1), and the data of the fixtures the walk opens (the files of the example project
//! and the std pack, the conversation and the halted run the uix scenes record).

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use gpui::{
    Bounds, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, LineLayout, Modifiers,
    NoopTextSystem, Pixels, PlatformTextSystem, RenderGlyphParams, Size, TestAppContext,
    TextRenderingMode,
};
use hbs_schema::language::StatusWord;
use hbs_workspace::{Language, NavTarget, Target};

use crate::scenario::shell;
use crate::support::{AppHarness, ScratchApp, WindowDriver};

/// The test platform's text system, keeping every line it shapes.
struct Recorder {
    inner: NoopTextSystem,
    lines: Mutex<Vec<String>>,
}

impl Recorder {
    /// The lines shaped since the last take.
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.lines.lock().unwrap())
    }
}

impl PlatformTextSystem for Recorder {
    fn add_fonts(&self, fonts: Vec<std::borrow::Cow<'static, [u8]>>) -> gpui::Result<()> {
        self.inner.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.inner.all_font_names()
    }
    fn font_id(&self, descriptor: &Font) -> gpui::Result<FontId> {
        self.inner.font_id(descriptor)
    }
    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        self.inner.font_metrics(font_id)
    }
    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> gpui::Result<Bounds<f32>> {
        self.inner.typographic_bounds(font_id, glyph_id)
    }
    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> gpui::Result<Size<f32>> {
        self.inner.advance(font_id, glyph_id)
    }
    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        self.inner.glyph_for_char(font_id, ch)
    }
    fn glyph_raster_bounds(
        &self,
        params: &RenderGlyphParams,
    ) -> gpui::Result<Bounds<DevicePixels>> {
        self.inner.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> gpui::Result<(Size<DevicePixels>, Vec<u8>)> {
        self.inner.rasterize_glyph(params, raster_bounds)
    }
    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.lines.lock().unwrap().push(text.to_owned());
        self.inner.layout_line(text, font_size, runs)
    }
    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        self.inner.recommended_rendering_mode(font_id, font_size)
    }
}

/// The places the walk visits, in order, each with what it opens. A scene's texts are the lines
/// shaped from the end of the scene before it to its own last frame.
const PANELS: [&str; 12] = [
    "hbstudio.panel.welcome",
    "hbstudio.panel.explorer",
    "hbstudio.panel.outline",
    hbstudio::PANEL_COMMAND,
    hbstudio::PANEL_PROBLEMS,
    "hbstudio.panel.bench",
    hbstudio::PANEL_RUN,
    hbstudio::PANEL_RESULTS,
    "hbstudio.panel.monitor",
    "hbstudio.panel.packs",
    "hbstudio.panel.conversation",
    "hbstudio.panel.review",
];

/// The commands that open an overlay, a dialog or a subview without a system window, a run or a
/// change on disk.
const OPENING_COMMANDS: [&str; 16] = [
    hbstudio::COMMAND_VIEW_STEPS,
    hbstudio::COMMAND_VIEW_DIAGRAM,
    hbstudio::COMMAND_VIEW_SOURCE,
    "shell.finder.file",
    hbstudio::COMMAND_PICK_DUT,
    hbstudio::COMMAND_PICK_BENCH,
    hbstudio::COMMAND_PICK_TARGET,
    "hbstudio.help.shortcuts",
    "hbstudio.help.about",
    "hbstudio.view.notices",
    "hbstudio.breakpoints.show",
    "shell.run.start",
    "hbstudio.run.simulation_setup",
    hbstudio::COMMAND_BENCH_SETUP,
    "hbstudio.editor.find",
    "hbstudio.editor.replace",
];

/// The scenes walked and the lines each shaped first.
type Walk = Vec<(String, Vec<String>)>;

/// Starts the app in `language` over a copy of the example project and the product packs, walks
/// every place and returns what each scene shaped.
fn walk(cx: &TestAppContext, language: Language) -> Walk {
    let recorder = Arc::new(Recorder {
        inner: NoopTextSystem,
        lines: Mutex::new(Vec::new()),
    });
    let app = TestAppContext::build_with_text_system(
        cx.dispatcher.clone(),
        None,
        recorder.clone() as Arc<dyn PlatformTextSystem>,
    );
    app.executor().allow_parking();
    let scratch = ScratchApp::new(&format!("lang-sweep-{}", language.code()));
    // The example project, the product packs and the built engine, copied: no process starts
    // unless a run does, and the walk starts none.
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(
        &scratch.settings_file(),
        format!("language = '{}'\n", language.code()).as_bytes(),
    );
    let mut walked: Walk = Vec::new();
    let mut h = AppHarness::start(&app, inputs).unwrap();
    h.settle();
    let mut scene = |name: &str, h: &mut AppHarness| {
        h.settle();
        h.main_window().draw();
        if h.read(|a, _| a.settings_window()).is_some() {
            h.settings_window().draw();
        }
        walked.push((name.to_owned(), recorder.take()));
    };
    scene("welcome", &mut h);

    let root = scratch.project_root().to_path_buf();
    h.update(|a, cx| a.open_folder(&root, cx)).unwrap();
    h.settle();
    h.update(|a, cx| {
        a.models().context().update(cx, |c, cx| {
            c.set(
                Some(scratch.project_path("duts/ecu_a.dut.toml").into()),
                None,
                Some(Target::Simulation),
                cx,
            )
        });
        a.open_document(
            &scratch.project_path("tests/boot.hbt"),
            NavTarget::Start,
            cx,
        );
    });
    scene("project", &mut h);

    let shell = shell(&h);
    for panel in PANELS {
        let _ = h
            .main_window()
            .update(|w, cx| shell.update(cx, |s, cx| s.activate_panel(panel, false, w, cx)));
        scene(&format!("panel {panel}"), &mut h);
    }

    // The welcome panel is a tab of the center: the test's document comes back to the front.
    let boot = scratch.project_path("tests/boot.hbt");
    h.update(|a, cx| a.open_document(&boot, NavTarget::Start, cx));
    h.settle();

    let groups =
        h.cx.read(|cx| shell.read(cx).menu().read(cx).groups().len());
    for index in 0..groups {
        let menu = h.cx.read(|cx| shell.read(cx).menu());
        h.main_window()
            .update(|w, cx| menu.update(cx, |m, cx| m.select_group(index, w, cx)));
        scene(&format!("menu {index}"), &mut h);
        h.main_window()
            .update(|w, cx| menu.update(cx, |m, cx| m.close(w, cx)));
    }

    h.main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.toggle_palette(w, cx)))
        .unwrap();
    scene("palette", &mut h);
    close_overlay(&mut h);

    for command in OPENING_COMMANDS {
        let ran = h
            .main_window()
            .update(|w, cx| shell.update(cx, |s, cx| s.run_command(command, w, cx)));
        scene(&format!("command {command} {:?}", ran.is_ok()), &mut h);
        close_overlay(&mut h);
    }

    // A halted debug run with its monitor, and a recorded conversation with a proposal (the
    // uix scenes' recorded observations; no engine and no agent start).
    let assembly = h.assembly.clone();
    h.update(|a, cx| a.open_document(&boot, NavTarget::Start, cx));
    h.settle();
    let project = scratch.project_root().to_path_buf();
    h.cx.update(|cx| crate::uix::simulation::halt(&assembly, &project, cx))
        .unwrap();
    for panel in [
        hbstudio::PANEL_RUN,
        "hbstudio.panel.monitor",
        hbstudio::PANEL_RESULTS,
    ] {
        let _ = h
            .main_window()
            .update(|w, cx| shell.update(cx, |s, cx| s.activate_panel(panel, false, w, cx)));
        scene(&format!("halted run, panel {panel}"), &mut h);
    }
    h.cx.update(|cx| crate::uix::simulation::conversation(&assembly, &project, cx))
        .unwrap();
    for panel in ["hbstudio.panel.conversation", "hbstudio.panel.review"] {
        let _ = h
            .main_window()
            .update(|w, cx| shell.update(cx, |s, cx| s.activate_panel(panel, false, w, cx)));
        scene(&format!("conversation, panel {panel}"), &mut h);
    }

    // The DUT profile's form, the bench file's editor and the unsaved-changes question.
    for file in [
        "duts/ecu_a.dut.toml",
        "benches/desk3.bench.toml",
        "commands/power.hbt",
    ] {
        let path = scratch.project_path(file);
        h.update(|a, cx| a.open_document(&path, NavTarget::Start, cx));
        scene(&format!("document {file}"), &mut h);
    }
    let _ = h.main_window().update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.run_command(hbstudio::COMMAND_VIEW_SOURCE, w, cx)
        })
    });
    let _ = h.main_window().update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.run_command("hbstudio.file.new_document", w, cx)
        })
    });
    h.settle();
    h.main_window().keys("a");
    let _ = h
        .main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command("shell.tab.close", w, cx)));
    scene("unsaved question", &mut h);
    close_overlay(&mut h);

    // The settings window and each of its categories.
    let _ = h
        .main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command(hbs_shell::SETTINGS_OPEN, w, cx)));
    scene("settings window", &mut h);
    for category in [
        ["Appearance", "모양"],
        ["Agents", "에이전트"],
        ["Keyboard", "키보드"],
    ] {
        let name = category[usize::from(language == Language::Korean)];
        let mut settings = h.settings_window();
        if let Some(bounds) = super::painted_at(&mut settings, name) {
            click(&mut settings, bounds);
        }
        scene(&format!("settings category {}", category[0]), &mut h);
    }

    drop(h);
    scratch.finish();
    walked
}

/// Clicks the middle of `bounds` in `window` and draws.
fn click(window: &mut WindowDriver, bounds: Bounds<Pixels>) {
    window.cx.simulate_click(bounds.center(), Modifiers::none());
    window.draw();
}

/// Closes the main window's overlay, if one is open, as Escape does.
fn close_overlay(h: &mut AppHarness) {
    let shell = shell(h);
    for _ in 0..3 {
        if h.cx.read(|cx| shell.read(cx).overlay()).is_none() {
            break;
        }
        h.main_window().key("escape");
        h.settle();
    }
}

/// Words a Korean window may show in English, each with its reason.
const ALLOWED: &[(&str, &str)] = &[
    // Keywords and words of the `.hbt` format (`ux.md` 0, 13.1: spellings of the files).
    ("test", "keyword"),
    ("step", "keyword"),
    ("expect", "keyword"),
    ("wait", "keyword"),
    ("within", "keyword"),
    ("at", "keyword"),
    ("end", "keyword"),
    ("setup", "keyword"),
    ("teardown", "keyword"),
    ("call", "keyword"),
    ("group", "keyword"),
    ("repeat", "keyword"),
    ("ask", "keyword"),
    ("operator", "keyword"),
    ("set", "keyword"),
    ("read", "keyword"),
    ("in", "keyword (`expect … in a .. b`)"),
    ("suite", "keyword"),
    ("use", "keyword"),
    ("hbt", "format name"),
    // Format and proper names (`ux.md` 13.1).
    ("hbstudio", "product name"),
    ("CSV", "format name"),
    ("TOML", "format name"),
    ("JSON", "format name"),
    ("JUnit", "format name"),
    ("UTF", "format name"),
    ("ELF", "format name"),
    ("DUT", "glossary word"),
    ("AI", "glossary word"),
    ("OS", "proper name"),
    ("PC", "glossary word (PC 저장소)"),
    ("UTC", "clock name"),
    ("Zed", "proper name"),
    ("One", "theme name One Dark / One Light"),
    ("Dark", "theme name One Dark"),
    ("Light", "theme name One Light"),
    ("Claude", "agent name"),
    ("Codex", "agent name"),
    ("Copilot", "agent name"),
    ("Windows", "proper name"),
    ("GDB", "proper name"),
    ("RSP", "proper name"),
    ("SHA", "format name"),
    ("ACP", "protocol name"),
    ("MCP", "protocol name"),
    ("TCP", "protocol name"),
    ("COM", "port name"),
    ("ID", "glossary word"),
    // Key names (`ux.md` 7.1).
    ("Ctrl", "key name"),
    ("Shift", "key name"),
    ("Alt", "key name"),
    ("Enter", "key name"),
    ("Esc", "key name"),
    ("Escape", "key name"),
    ("Tab", "key name"),
    ("Space", "key name"),
    ("Backspace", "key name"),
    ("Delete", "key name"),
    ("Home", "key name"),
    ("End", "key name"),
    ("Up", "key name"),
    ("Down", "key name"),
    ("Left", "key name"),
    ("Right", "key name"),
    ("PageUp", "key name"),
    ("PageDown", "key name"),
    // Key context names (`ux.md` 13.1).
    ("Shell", "key context name"),
    ("Editor", "key context name"),
    // CSV head names (`ux.md` 13.1).
    ("Sequence", "CSV head name"),
    ("Command", "CSV head name"),
    ("Params", "CSV head name"),
];

/// Pairs of words a Korean window may show in a row, each with its reason.
const ALLOWED_PAIRS: &[(&str, &str, &str)] = &[];

/// Whether `word` is a word of English prose: ASCII letters only. A token with a digit, a dot,
/// an underscore, a slash or a colon in it is a spelling, a path or a value.
fn english_word(word: &str) -> bool {
    !word.is_empty()
        && word
            .bytes()
            .all(|b| b.is_ascii_alphabetic() || b == b'\'' || b == b'-')
        && word.bytes().any(|b| b.is_ascii_alphabetic())
}

/// The token `token` without the punctuation around it.
fn trimmed(token: &str) -> &str {
    token
        .trim_matches(|c: char| {
            !(c.is_alphanumeric() || c == '_' || c == '.' || c == '/' || c == '\\' || c == ':')
        })
        .trim_end_matches(['.', ':'])
}

/// `text` without what follows a raw marker of `language` (`ux.md` 13.1): the text from
/// outside is shown as it came.
fn without_raw(text: &str, language: hbs_schema::language::Language) -> &str {
    let mut cut = text.len();
    for source in [
        hbs_schema::language::RawSource::Unnamed,
        hbs_schema::language::RawSource::Os,
        hbs_schema::language::RawSource::Device,
        hbs_schema::language::RawSource::Parser,
        hbs_schema::language::RawSource::Pack,
        hbs_schema::language::RawSource::Agent,
        hbs_schema::language::RawSource::Engine,
    ] {
        let marker = format!("{}: ", source.word().text(language));
        if let Some(at) = text.find(&marker) {
            cut = cut.min(at + marker.len());
        }
    }
    &text[..cut]
}

/// The fixture data the walk shows: the files of the example project and the product packs,
/// and the recorded observations of the uix scenes.
fn fixture_text() -> String {
    let mut text = String::new();
    for folder in [
        hbs_workspace::fixtures::example_project(),
        hbs_workspace::fixtures::product_place(),
    ] {
        read_all(&folder, &mut text);
    }
    text.push_str(include_str!("../uix/simulation.rs"));
    text.push_str(include_str!("../../examples/uix/conversation.jsonl"));
    text
}

fn read_all(folder: &Path, text: &mut String) {
    let mut entries: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            read_all(&path, text);
        } else if let Ok(content) = std::fs::read_to_string(&path) {
            text.push_str(&content);
            text.push('\n');
        }
    }
}

/// The pairs of English words in a row in `text`, after [`trimmed`]. A word cut short (`…` at
/// its end) is a value the row had no room for, not a word.
fn english_pairs(text: &str) -> Vec<(String, String)> {
    let tokens: Vec<&str> = text
        .split_whitespace()
        .map(|token| {
            if token.ends_with('…') {
                "…"
            } else {
                trimmed(token)
            }
        })
        .collect();
    tokens
        .windows(2)
        .filter(|pair| english_word(pair[0]) && english_word(pair[1]))
        .map(|pair| (pair[0].to_owned(), pair[1].to_owned()))
        .collect()
}

/// Whether the Hangul run `run` may stand in an English window.
fn allowed_hangul(run: &str, fixture: &str) -> bool {
    // The language choice names each language in its own words (`ux.md` 13.2).
    run == "한국어" || fixture.contains(run)
}

/// The Hangul runs of `text`.
fn hangul_runs(text: &str) -> Vec<String> {
    let mut runs = Vec::new();
    let mut run = String::new();
    for c in text.chars() {
        if ('\u{AC00}'..='\u{D7A3}').contains(&c) || ('\u{3131}'..='\u{318E}').contains(&c) {
            run.push(c);
        } else if !run.is_empty() {
            runs.push(std::mem::take(&mut run));
        }
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs
}

/// The faults of the walk in `language`: `scene: text` lines.
fn faults(walked: &Walk, language: Language) -> BTreeSet<String> {
    let fixture = fixture_text();
    let schema_language = match language {
        Language::English => hbs_schema::language::Language::English,
        Language::Korean => hbs_schema::language::Language::Korean,
    };
    // The words of the fixture's strings, whatever quotes, escapes or code stand around them.
    let fixture_words: String = fixture
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '\'' | '-' | '\n') {
                c
            } else {
                ' '
            }
        })
        .collect();
    let fixture_pairs: BTreeSet<(String, String)> =
        fixture_words.lines().flat_map(english_pairs).collect();
    // `ux.md` 3's words that are the same English in both languages (`Step Over` and the like).
    let declared_pairs: BTreeSet<(String, String)> = StatusWord::ALL
        .iter()
        .flat_map(|word| english_pairs(word.text(hbs_schema::language::Language::Korean)))
        .collect();
    let allowed: BTreeSet<&str> = ALLOWED.iter().map(|(word, _)| *word).collect();
    let mut found = BTreeSet::new();
    for (scene, lines) in walked {
        for line in lines {
            let shown = without_raw(line, schema_language);
            match language {
                Language::Korean => {
                    for (a, b) in english_pairs(shown) {
                        let pair = (a.clone(), b.clone());
                        if allowed.contains(a.as_str()) || allowed.contains(b.as_str()) {
                            continue;
                        }
                        if fixture_pairs.contains(&pair)
                            || declared_pairs.contains(&pair)
                            || ALLOWED_PAIRS.iter().any(|(x, y, _)| *x == a && *y == b)
                        {
                            continue;
                        }
                        found.insert(format!("{scene}: {line}"));
                    }
                }
                Language::English => {
                    if hangul_runs(shown)
                        .iter()
                        .any(|run| !allowed_hangul(run, &fixture))
                    {
                        found.insert(format!("{scene}: {line}"));
                    }
                }
            }
        }
    }
    found
}

/// Catches a text of any panel, menu, overlay, dialog or settings category that a Korean window
/// shows in English prose (two English words in a row outside the allowed list), or an English
/// window in Hangul: a pair whose half is lost, a one-language literal, a text kept in the
/// other language. The scenes walked are listed by name in the assertion's message.
#[gpui::test]
fn every_place_of_the_app_is_drawn_in_the_window_language(cx: &mut TestAppContext) {
    let mut report = Vec::new();
    for language in [Language::Korean, Language::English] {
        let walked = walk(cx, language);
        let scenes: Vec<&str> = walked.iter().map(|(name, _)| name.as_str()).collect();
        let shaped: usize = walked.iter().map(|(_, lines)| lines.len()).sum();
        assert!(
            shaped > 500,
            "{language:?}: only {shaped} lines shaped in {scenes:?}"
        );
        let found = faults(&walked, language);
        if !found.is_empty() {
            report.push(format!(
                "{language:?} window, {} faults:\n{}",
                found.len(),
                found.into_iter().collect::<Vec<_>>().join("\n")
            ));
        }
    }
    assert!(report.is_empty(), "{}", report.join("\n\n"));
}

/// Catches a checker that lets the faults through: an English sentence in a Korean line, Hangul
/// in an English line, and the allowed forms that pass.
#[test]
fn the_sweep_checks_find_their_faults_in_hand_made_lines() {
    assert_eq!(
        english_pairs("저장하지 못함 · file not found"),
        [
            ("file".to_owned(), "not".to_owned()),
            ("not".to_owned(), "found".to_owned())
        ]
    );
    assert!(english_pairs("tests/boot.hbt · 3줄 · uart.line").is_empty());
    assert!(english_pairs("Ctrl+Shift+F12 키").is_empty());
    assert_eq!(
        without_raw(
            "읽지 못함 · 운영체제 원문: access is denied",
            hbs_schema::language::Language::Korean
        ),
        "읽지 못함 · 운영체제 원문: "
    );
    assert_eq!(hangul_runs("Saved · 저장됨"), ["저장됨"]);
    assert!(allowed_hangul("한국어", ""));
    assert!(!allowed_hangul("저장됨", ""));
}
