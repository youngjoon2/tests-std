//! Release-only CPU measurement; allocator accounting reports live requested heap bytes.
//! No files/devices/network; fake input, no process/window enumeration.
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use hbs_doc::{Document, Editor};

struct Meter;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static LARGEST: AtomicUsize = AtomicUsize::new(0);

fn allocated(size: usize) {
    let live = LIVE.fetch_add(size, Ordering::Relaxed) + size;
    PEAK.fetch_max(live, Ordering::Relaxed);
    LARGEST.fetch_max(size, Ordering::Relaxed);
}

// SAFETY: every operation forwards the unchanged layout/pointer to System. Accounting neither
// allocates nor touches the returned memory; only successful allocations update the counters.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            allocated(layout.size());
        }
        pointer
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            allocated(layout.size());
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe {
            System.dealloc(pointer, layout);
        }
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let result = unsafe { System.realloc(pointer, layout, new_size) };
        if !result.is_null() {
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
            allocated(new_size);
        }
        result
    }
}

#[global_allocator]
static ALLOCATOR: Meter = Meter;

fn reset_peak() -> usize {
    let baseline = LIVE.load(Ordering::Relaxed);
    PEAK.store(baseline, Ordering::Relaxed);
    LARGEST.store(0, Ordering::Relaxed);
    baseline
}

fn measure(rows: usize) -> Result<(), Box<dyn std::error::Error>> {
    let header = "TC#,Sequence,Command,Params,WindowTime,Description\r\n";
    let mut base = String::from(header);
    let mut target = String::from(header);
    for index in 0..rows {
        let start = format!("{},1,FakeCommand,key=fake,0,", index + 1);
        base.push_str(&format!("{start}fake\r\n"));
        let changed = [rows / 10, rows / 2, rows * 9 / 10].contains(&index);
        target.push_str(&format!(
            "{start}{}\r\n",
            if changed { "changed fake" } else { "fake" }
        ));
    }
    let base = Document::from_text(&base);
    let target = Document::from_text(&target);
    let mut diff_times = Vec::with_capacity(5);
    let mut apply_times = Vec::with_capacity(5);
    let (mut diff_peak, mut apply_peak, mut diff_largest, mut hunks) = (0, 0, 0, 0);
    // Each sample owns and drops its editor/history. Parsing inputs/cloning baseline are untimed.
    for sample in 0..6 {
        let mut editor = Editor::new(base.clone());
        let baseline = reset_peak();
        let start = Instant::now();
        let diff = black_box(base.diff(black_box(&target)));
        let diff_ns = start.elapsed().as_nanos();
        let peak = PEAK.load(Ordering::Relaxed).saturating_sub(baseline);
        let largest = LARGEST.load(Ordering::Relaxed);
        let selected: Vec<_> = (0..diff.changes().len()).collect();
        hunks = selected.len();
        let baseline = reset_peak();
        let start = Instant::now();
        black_box(editor.apply_diff(black_box(&diff), black_box(&selected))?);
        let apply_ns = start.elapsed().as_nanos();
        let apply_memory = PEAK.load(Ordering::Relaxed).saturating_sub(baseline);
        if !editor.document().same_content(&target) {
            return Err("diff did not reproduce target".into());
        }
        if sample > 0 {
            diff_times.push(diff_ns);
            apply_times.push(apply_ns);
            diff_peak = diff_peak.max(peak);
            apply_peak = apply_peak.max(apply_memory);
            diff_largest = diff_largest.max(largest);
        }
    }
    diff_times.sort_unstable();
    apply_times.sort_unstable();
    println!(
        "data_rows={rows} physical_lines={} base_bytes={} hunks={hunks} warmup=1 samples=5",
        base.lines().len(),
        base.source().len()
    );
    println!(
        "diff_ns min={} median={} max={}",
        diff_times[0], diff_times[2], diff_times[4]
    );
    println!(
        "apply_ns min={} median={} max={}",
        apply_times[0], apply_times[2], apply_times[4]
    );
    println!(
        "diff_peak_extra_bytes={diff_peak} diff_largest_allocation_bytes={diff_largest} apply_peak_extra_bytes={apply_peak}"
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        return Err("run with --release".into());
    }
    measure(5_000)?;
    measure(10_000)
}
