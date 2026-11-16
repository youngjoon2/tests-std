//! CPU-only edit measurement: full source replacement, parsing, identity mapping and history.
use std::hint::black_box;
use std::time::Instant;

use hbs_doc::{Column, Document, Edit, Editor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\r\n");
    for index in 0..10_000 {
        source.push_str(&format!(
            "{},{},FakeCommand,key=fake;zero=0;bool=false,0,fake\r\n",
            index / 100 + 1,
            index % 100 + 1
        ));
    }
    let mut editor = Editor::new(Document::from_text(&source));
    let row = editor
        .document()
        .rows()
        .get(5000)
        .ok_or("missing measurement row")?
        .id;
    let edits = [Edit::SetCell {
        row,
        column: Column::Description,
        value: "changed fake".into(),
    }];
    editor.apply(&edits)?;
    editor.undo()?;
    let mut edit_ns = Vec::new();
    let mut undo_ns = Vec::new();
    for _ in 0..31 {
        let start = Instant::now();
        black_box(editor.apply(black_box(&edits))?);
        edit_ns.push(start.elapsed().as_nanos());
        let start = Instant::now();
        black_box(editor.undo()?);
        undo_ns.push(start.elapsed().as_nanos());
        black_box(editor.document());
    }
    edit_ns.sort_unstable();
    undo_ns.sort_unstable();
    println!(
        "rows=10000 bytes={} samples=31 warmup=1 target_row=5001",
        source.len()
    );
    println!(
        "edit_ns min={} median={} max={}",
        edit_ns[0], edit_ns[15], edit_ns[30]
    );
    println!(
        "undo_ns min={} median={} max={}",
        undo_ns[0], undo_ns[15], undo_ns[30]
    );
    Ok(())
}
