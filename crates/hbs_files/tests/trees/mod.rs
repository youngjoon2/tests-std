//! The five TOML files of the slice read into the trees their owners declared by hand
//! (ACC-1.9, files part), and the same files with CRLF line endings and with a byte order
//! mark, which are byte literals here, not files.

use hbs_bench::fixtures::{
    TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, TEXT_SIM_BOARD_A, TEXT_SIM_BOARD_A_FOREIGN,
    tree_dut_board_a, tree_dut_board_a_foreign, tree_sim_board_a, tree_sim_board_a_foreign,
};
use hbs_catalog::fixtures::{TEXT_SUPPLY_V1, tree_supply_v1};
use hbs_files::parse_toml;
use hbs_schema::{Tree, TreeKind};
use hbs_text::ByteRange;

use crate::support::moved;

/// The five files with the tree fixture of each.
fn files() -> [(&'static str, &'static str, Tree); 5] {
    [
        ("board_a.dut.toml", TEXT_DUT_BOARD_A, tree_dut_board_a()),
        ("board_a.sim.toml", TEXT_SIM_BOARD_A, tree_sim_board_a()),
        (
            "board_a_foreign.dut.toml",
            TEXT_DUT_BOARD_A_FOREIGN,
            tree_dut_board_a_foreign(),
        ),
        (
            "board_a_foreign.sim.toml",
            TEXT_SIM_BOARD_A_FOREIGN,
            tree_sim_board_a_foreign(),
        ),
        ("supply.type.toml", TEXT_SUPPLY_V1, tree_supply_v1()),
    ]
}

#[test]
fn each_file_reads_into_its_tree_fixture() {
    for (file, text, expected) in files() {
        assert_eq!(parse_toml(text.as_bytes()), Ok(expected), "{file}");
    }
}

/// The ranges the description document of contract 16 quotes, as `hbs_bench.md` 11.1 lists
/// them, found in the tree that was read.
#[test]
fn the_quoted_ranges_of_the_profile_are_found() {
    let tree = parse_toml(TEXT_DUT_BOARD_A.as_bytes()).unwrap();
    let root = &tree.root;
    assert_eq!(root.range, span(0, 172));
    assert_eq!(root.get("sim").unwrap().value.range, span(34, 52));
    let rail = root.get("rail").unwrap();
    assert_eq!(rail.key_range, span(55, 59));
    let vbat = table_of(&rail.value.kind).get("vbat").unwrap();
    assert_eq!(vbat.key_range, span(60, 64));
    assert_eq!(vbat.value.range, span(54, 65));
    let vbat = table_of(&vbat.value.kind);
    assert_eq!(vbat.get("max").unwrap().value.range, span(101, 107));
    assert_eq!(vbat.get("max_current").unwrap().value.range, span(122, 127));
    assert_eq!(vbat.get("min").unwrap().value.range, span(89, 94));
    let role = table_of(&root.get("role").unwrap().value.kind);
    let main = role.get("main").unwrap();
    assert_eq!(main.value.range, span(129, 140));
    let feeds = table_of(&main.value.kind).get("feeds").unwrap();
    assert_eq!(feeds.value.range, span(165, 171));
}

/// CRLF in place of every LF: the same keys and values, and every offset moves by the number
/// of line endings in front of it.
#[test]
fn crlf_files_read_into_the_same_trees_moved_by_one_byte_per_line() {
    for (file, text, expected) in files() {
        let crlf = text.replace('\n', "\r\n");
        let lines_before = |offset: usize| {
            text.as_bytes()[..offset]
                .iter()
                .filter(|&&b| b == b'\n')
                .count()
        };
        let expected = moved(&expected, crlf.len(), &|offset| {
            offset + lines_before(offset)
        });
        assert_eq!(parse_toml(crlf.as_bytes()), Ok(expected), "{file}");
    }
}

/// A few offsets of the CRLF profile counted by hand: `sim` is on line 3, `[role.main]` on
/// line 11.
#[test]
fn crlf_profile_ranges_counted_by_hand() {
    let crlf = TEXT_DUT_BOARD_A.replace('\n', "\r\n");
    assert_eq!(crlf.len(), 185);
    let tree = parse_toml(crlf.as_bytes()).unwrap();
    assert_eq!(tree.root.range, span(0, 185));
    let sim = tree.root.get("sim").unwrap();
    assert_eq!(sim.value.range, span(36, 54));
    assert_eq!(&crlf[36..54], "\"board_a.sim.toml\"");
    let role = table_of(&tree.root.get("role").unwrap().value.kind);
    assert_eq!(role.get("main").unwrap().value.range, span(139, 150));
    assert_eq!(&crlf[139..150], "[role.main]");
}

/// A byte order mark in front: every offset moves by its three bytes, and the root holds it.
#[test]
fn files_with_a_byte_order_mark_read_into_the_same_trees_moved_by_three() {
    for (file, text, expected) in files() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(text.as_bytes());
        let expected = moved(&expected, bytes.len(), &|offset| offset + 3);
        assert_eq!(parse_toml(&bytes), Ok(expected), "{file}");
    }
}

#[test]
fn bom_profile_ranges_counted_by_hand() {
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice(TEXT_DUT_BOARD_A.as_bytes());
    let tree = parse_toml(&bytes).unwrap();
    assert_eq!(tree.root.range, span(0, 175));
    let schema = tree.root.get("schema").unwrap();
    assert_eq!(schema.key_range, span(3, 9));
    assert_eq!(tree.root.get("name").unwrap().key_range, span(14, 18));
    assert_eq!(tree.root.get("sim").unwrap().value.range, span(37, 55));
}

fn span(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

fn table_of(kind: &TreeKind) -> &hbs_schema::TreeTable {
    match kind {
        TreeKind::Table(table) => table,
        other => panic!("not a table: {other:?}"),
    }
}
