//! Repeatable CPU-only measurement; no files, subprocesses or elapsed-time assertions.
use std::hint::black_box;
use std::time::Instant;

use hbs_doc::Document;

fn main() -> Result<(), hbs_doc::ParseError> {
    let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\r\n");
    for index in 0..10_000 {
        source.push_str(&format!(
            "{},{},FakeCommand,key=fake;zero=0;bool=false,0,fake\r\n",
            index / 100 + 1,
            index % 100 + 1
        ));
    }
    let warm = Document::parse(source.as_bytes())?;
    black_box(warm.serialize());
    let mut parse_us = Vec::new();
    let mut serialize_us = Vec::new();
    for _ in 0..31 {
        let start = Instant::now();
        let doc = Document::parse(black_box(source.as_bytes()))?;
        parse_us.push(start.elapsed().as_micros());
        let start = Instant::now();
        let bytes = black_box(doc.serialize());
        serialize_us.push(start.elapsed().as_micros());
        black_box(bytes);
        black_box(doc);
    }
    parse_us.sort_unstable();
    serialize_us.sort_unstable();
    println!("rows=10000 bytes={} samples=31 warmup=1", source.len());
    println!(
        "parse_us min={} median={} max={}",
        parse_us[0], parse_us[15], parse_us[30]
    );
    println!(
        "serialize_copy_us min={} median={} max={}",
        serialize_us[0], serialize_us[15], serialize_us[30]
    );
    Ok(())
}
