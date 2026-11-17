//! Release-only observational measurements; no timing assertions or external IO.
use std::{
    error::Error,
    hint::black_box,
    time::{Duration, Instant},
};

use hbs_script::{Document, Edit, Editor, Field, LineEnding, LinePosition, NewLine, import_csv};

fn sample(csv: &[u8], script: &Document) -> Result<[Duration; 4], Box<dyn Error>> {
    let start = Instant::now();
    let imported = import_csv(black_box(csv))?;
    let import = start.elapsed();
    black_box(imported);

    let mut editor = Editor::new(script.clone());
    let row = editor
        .document()
        .line_id(5000)
        .ok_or("missing measurement row")?;
    let edit = Edit::SetField {
        line: row,
        field: Field::Description,
        value: "changed fake description".into(),
    };
    let start = Instant::now();
    black_box(editor.apply(&[edit])?);
    let field = start.elapsed();

    let edit = Edit::InsertLine {
        at: LinePosition::After(row),
        value: NewLine::Row {
            command: "Fake".into(),
            params: "p=0".into(),
            window: None,
            description: "inserted fake row".into(),
        },
        separator: LineEnding::Lf,
    };
    let start = Instant::now();
    black_box(editor.apply(&[edit])?);
    let insert = start.elapsed();
    let start = Instant::now();
    black_box(editor.undo()?);
    let undo = start.elapsed();
    Ok([import, field, insert, undo])
}

fn main() -> Result<(), Box<dyn Error>> {
    let csv = "TC#,Sequence,Command,Params,WindowTime,Description\n".to_owned()
        + &"1,1,Fake,p=0,300,fake\n".repeat(10_000);
    let source = "tc 1\n  slot 1 window 300\n".to_owned() + &"    Fake p=0 | fake\n".repeat(9_998);
    let script = Document::from_text(&source);
    println!(
        "csv_rows=10000 csv_bytes={} script_lines={} script_bytes={} warmup=1 samples=7",
        csv.len(),
        script.lines().len(),
        source.len()
    );
    black_box(sample(csv.as_bytes(), &script)?);
    let mut samples: [Vec<Duration>; 4] = std::array::from_fn(|_| Vec::with_capacity(7));
    for _ in 0..7 {
        for (index, duration) in sample(csv.as_bytes(), &script)?.into_iter().enumerate() {
            samples[index].push(duration);
        }
    }
    for (name, values) in ["import", "set_field", "insert_line", "undo_insert"]
        .into_iter()
        .zip(&mut samples)
    {
        values.sort_unstable();
        println!(
            "{name}: min_ms={:.3} median_ms={:.3} max_ms={:.3}",
            values[0].as_secs_f64() * 1000.0,
            values[3].as_secs_f64() * 1000.0,
            values[6].as_secs_f64() * 1000.0
        );
    }
    Ok(())
}
