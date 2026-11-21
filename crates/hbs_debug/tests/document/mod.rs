//! The description document writes the same spellings and the same cells as the code
//! (`hbs_debug.md` 5, guarantee 2 of section 7; acceptance 13 of the contract row). A cell
//! changed in the table or in the document alone fails here.

use hbs_debug::{
    Arrival, LIVE_TABLE, LiveCell, LiveEntry, LiveState, NotSettable, Operation, REPLAY_TABLE,
    ReplayCell, ReplayEntry, ReplayRow, Request, Unavailable,
};

use crate::support::{spelled, table_after, ticked};

/// The cells of `column` of the table after `marker`, backticked text only.
fn spelling_column(marker: &str, column: usize) -> Vec<String> {
    table_after(marker)
        .iter()
        .map(|row| match row.get(column) {
            Some(cell) => ticked(cell).to_owned(),
            None => panic!("a row after {marker:?} has no column {column}: {row:?}"),
        })
        .collect()
}

fn spellings<T: Copy>(all: &[T], as_str: fn(T) -> &'static str) -> Vec<String> {
    all.iter().map(|value| as_str(*value).to_owned()).collect()
}

/// The row, operation and cell columns of a table row of 5.4 or 5.5.
fn three(row: &[String]) -> (&str, &str, &str) {
    match row {
        [first, second, third, ..] => (ticked(first), ticked(second), third.as_str()),
        _ => panic!("a table row has fewer than three cells: {row:?}"),
    }
}

/// The kind word of a cell (`도착`, `요청`, `이유`) and its backticked spelling.
fn cell_kind(cell: &str) -> (&str, &str) {
    let word = cell.split_whitespace().next().unwrap_or_default();
    (word, ticked(cell))
}

/// The table of 5.4, read back into entries, is `REPLAY_TABLE`, cell by cell and in its order.
#[test]
fn the_replay_table_of_the_document_is_the_code_table() {
    let read: Vec<ReplayEntry> = table_after("### 5.4 재생 표")
        .iter()
        .map(|row| {
            let (row_spelling, operation, cell) = three(row);
            let cell = match cell_kind(cell) {
                ("도착", spelling) => {
                    ReplayCell::Arrive(spelled(Arrival::ALL, Arrival::as_str, spelling))
                }
                ("이유", spelling) => ReplayCell::Unavailable(spelled(
                    Unavailable::ALL,
                    Unavailable::as_str,
                    spelling,
                )),
                (word, _) => panic!("a replay cell is 도착 or 이유, not {word:?}: {cell:?}"),
            };
            ReplayEntry {
                row: spelled(ReplayRow::ALL, ReplayRow::as_str, row_spelling),
                operation: spelled(Operation::ALL, Operation::as_str, operation),
                cell,
            }
        })
        .collect();
    assert_eq!(read, REPLAY_TABLE.to_vec());
}

/// The table of 5.5, read back into entries, is `LIVE_TABLE`, cell by cell and in its order.
#[test]
fn the_live_table_of_the_document_is_the_code_table() {
    let read: Vec<LiveEntry> = table_after("### 5.5 실행 중 조작 표")
        .iter()
        .map(|row| {
            let (state, operation, cell) = three(row);
            let cell = match cell_kind(cell) {
                ("요청", spelling) => {
                    LiveCell::Send(spelled(Request::ALL, Request::as_str, spelling))
                }
                ("이유", spelling) => {
                    LiveCell::Unavailable(spelled(Unavailable::ALL, Unavailable::as_str, spelling))
                }
                (word, _) => panic!("a live cell is 요청 or 이유, not {word:?}: {cell:?}"),
            };
            LiveEntry {
                state: spelled(LiveState::ALL, LiveState::as_str, state),
                operation: spelled(Operation::ALL, Operation::as_str, operation),
                cell,
            }
        })
        .collect();
    assert_eq!(read, LIVE_TABLE.to_vec());
}

/// The spelling tables of 5.1, 5.2, 5.3 and 5.6 list the code spellings, every value once, in
/// the order of `ALL`.
#[test]
fn the_spelling_tables_of_the_document_are_the_code_spellings() {
    assert_eq!(
        spelling_column("### 5.1 조작", 1),
        spellings(Operation::ALL, Operation::as_str)
    );
    assert_eq!(
        spelling_column("### 5.2 쓸 수 없는 이유", 0),
        spellings(Unavailable::ALL, Unavailable::as_str)
    );
    assert_eq!(
        spelling_column("### 5.3 도착 (재생)", 0),
        spellings(Arrival::ALL, Arrival::as_str)
    );
    assert_eq!(
        spelling_column("재생 표의 행(`ReplayRow`):", 0),
        spellings(ReplayRow::ALL, ReplayRow::as_str)
    );
    assert_eq!(
        spelling_column("실행 중 조작 표의 행(`LiveState`):", 0),
        spellings(LiveState::ALL, LiveState::as_str)
    );
    assert_eq!(
        spelling_column("요청(`Request`):", 0),
        spellings(Request::ALL, Request::as_str)
    );
    assert_eq!(
        spelling_column("중단점을 걸 수 없는 이유(`NotSettable`):", 0),
        spellings(NotSettable::ALL, NotSettable::as_str)
    );
}
