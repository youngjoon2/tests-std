//! Sessions, handle reads and secrets in a plan (contract change P3-C1, ADR 0061 and ADR 0062;
//! `hbs_plan.md`, "P3-C1"; package P3-N1): what a session's `start`, an `update` and a handle read
//! bind to, where a secret may come from, the estimate of a capture's items, and the check of a
//! table file against the columns its parameter declares.
//!
//! The binder makes these values: `PlanNodeKind::StartSession`, `PlanNodeKind::Update`,
//! `ObservedSource::Handle` and `PlanValue::Secret`. Until the engine (P3-N2) and the hosts
//! (P3-N4, P3-N6) run them, every line that binds one carries the stage refusal
//! `not-in-this-stage`, so no plan with one runs.

use hbs_catalog::session::{MAX_TABLE_ROWS, TableColumn};
use hbs_schema::{Name, Nanos, Quantity, Spanned, UnitTable};
use hbs_text::ByteRange;

use crate::node::{PlanValue, PlanWindow, SlotId};

/// `start ROLE.SESSION ... as HANDLE`: a session of the role's type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSessionStart {
    pub role: Name,
    /// The session the line starts.
    pub session: Name,
    /// In the order the line writes them, then the declared defaults in declared order.
    pub args: Vec<(Name, PlanValue)>,
    /// The handle the line names.
    pub slot: SlotId,
    /// The windows under the line: from the start's send to its reply (design 6.5).
    pub windows: Vec<PlanWindow>,
}

/// `update HANDLE ARGS`: the arguments a running session changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanUpdate {
    /// The handle, held by a session's `start` at this line.
    pub slot: SlotId,
    /// In the order the line writes them; each is one the session declares in `update`.
    pub args: Vec<(Name, PlanValue)>,
    /// The windows under the line: from the update's send to its reply.
    pub windows: Vec<PlanWindow>,
}

/// A handle read `h.state` or `h.<field>`: a level of the session a handle holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandleRead {
    pub slot: SlotId,
    /// The role and session the handle's `start` names.
    pub role: Name,
    pub session: Name,
    pub field: HandleField,
    /// The session's `poll_period` for a field; `None` for the state, which the engine knows
    /// from the answers and the session's events without reading.
    pub poll_period: Option<Nanos>,
}

/// What a handle read reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandleField {
    /// `h.state`: one of the words of
    /// [`SessionState`](hbs_catalog::session::SessionState); `unknown` is not known.
    State,
    /// `h.<field>`: a field the session declares.
    Field(Name),
}

/// Where the value of a `secret` argument comes from. None of them is a value: the host fills
/// the value in just before the call, and every other place keeps the name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SecretSource {
    /// `$secret.<name>`: a secret of this PC's store.
    Stored(Name),
    /// `$<name>` of a `let` that read a sensitive reading.
    Sensitive(SlotId),
}

/// The items a capture of a stream with the highest rate `max_rate` writes while it is held for
/// at least `held` (the estimate of `capture-lines-exceeded`, `hbs_plan.md` "P3-C1"): the rate in
/// hertz times the time in seconds, rounded down. A lower bound: a rate whose base value cannot
/// be computed counts nothing, and a count beyond `u64` is `u64::MAX`.
pub fn capture_items(max_rate: &Quantity, held: Nanos) -> u64 {
    let Ok(hertz) = max_rate.to_base() else {
        return 0;
    };
    let Ok(mantissa) = u128::try_from(hertz.mantissa()) else {
        return 0;
    };
    let Some(scale) = 10u128.checked_pow(u32::from(hertz.scale())) else {
        return 0;
    };
    let Some(divisor) = scale.checked_mul(1_000_000_000) else {
        return 0;
    };
    match mantissa.checked_mul(u128::from(held.0)) {
        Some(product) => u64::try_from(product / divisor).unwrap_or(u64::MAX),
        None => u64::MAX,
    }
}

/// Why a table file does not fit the columns its parameter declares (`table-file-invalid`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableFileFault {
    /// The bytes are not UTF-8 text.
    NotText,
    /// The first row is not the declared column names joined by commas, in declared order.
    Header,
    /// A row holds another number of cells than the columns, or a cell is no value of its
    /// column's type: the row (1-based, the header row is 1) and the column.
    Cell { row: u32, column: Name },
    /// More rows than [`MAX_TABLE_ROWS`].
    TooManyRows,
}

/// The rows of a table file (`hbs_catalog.md` and `hbs_plan.md`, "P3-C1"): a UTF-8 CSV whose first
/// row is the declared column names joined by commas, in declared order, and whose every other
/// row holds one cell per column, each the unquoted `.hbt` value of its column's type (a quantity
/// `100ms`, a number, `0x…`, `true`/`false`, a word of the enumeration), at most
/// [`MAX_TABLE_ROWS`] of them. A line ending is a line feed, with or without a carriage return
/// before it; the last row may end without one.
pub fn table_rows(
    columns: &[TableColumn],
    bytes: &[u8],
    units: &UnitTable,
) -> Result<u32, TableFileFault> {
    let text = std::str::from_utf8(bytes).map_err(|_| TableFileFault::NotText)?;
    let mut lines = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    let header: Vec<&str> = columns.iter().map(|column| column.name.as_str()).collect();
    if lines.next() != Some(header.join(",").as_str()) {
        return Err(TableFileFault::Header);
    }
    let rows: Vec<&str> = lines.collect();
    let rows = match rows.split_last() {
        Some((last, before)) if last.is_empty() => before,
        _ => rows.as_slice(),
    };
    if rows.len() > usize::try_from(MAX_TABLE_ROWS).unwrap_or(usize::MAX) {
        return Err(TableFileFault::TooManyRows);
    }
    for (index, row) in rows.iter().enumerate() {
        let number = u32::try_from(index + 2).unwrap_or(u32::MAX);
        let cells: Vec<&str> = row.split(',').collect();
        let fault = |column: &TableColumn| TableFileFault::Cell {
            row: number,
            column: column.name.clone(),
        };
        if cells.len() != columns.len() {
            let column = columns
                .get(cells.len().min(columns.len().saturating_sub(1)))
                .or(columns.last());
            return Err(match column {
                Some(column) => fault(column),
                None => TableFileFault::Header,
            });
        }
        for (cell, column) in cells.iter().zip(columns) {
            let Some(value) = hbs_catalog::hbt_value(cell) else {
                return Err(fault(column));
            };
            let written = Spanned {
                value,
                range: ByteRange {
                    start: 0,
                    end: cell.len(),
                },
            };
            if crate::value::literal(&written, &column.value_type, units).is_err() {
                return Err(fault(column));
            }
        }
    }
    Ok(u32::try_from(rows.len()).unwrap_or(u32::MAX))
}
