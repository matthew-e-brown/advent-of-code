use super::{ColIndex, Matrix, Node, NodeIndex, RowIndex};
use super::NewColumn;

/// Creates a new `Node { ... }` literal by manually specifying indices in `U, D, L, R` order.
///
/// Rows and columns are specified using `r: ...` and `c: ...` after the other indices. Row/column can be omitted to set
/// it to `RowIndex::NONE` or `ColIndex::NONE`.
macro_rules! node {
    // 'r: ...' and 'c: ...' are optional at the end of the four, in either order.
    ($u:expr, $d:expr, $l:expr, $r:expr $(, r: $row:expr)? $(, c: $col:expr)?) => {
        node!(@impl: $u, $d, $l, $r, row: node!(@r: $($row)?), col: node!(@c: $($col)?))
    };
    ($u:expr, $d:expr, $l:expr, $r:expr $(, c: $col:expr)? $(, r: $row:expr)?) => {
        node!(@impl: $u, $d, $l, $r, row: node!(@r: $($row)?), col: node!(@c: $($col)?))
    };
    // These internal arms resolve a missing 'r: ...' or 'c: ...' into NONE:
    (@r:) => (RowIndex::NONE);
    (@c:) => (ColIndex::NONE);
    // If the 'r: ...' or 'c: ...' weren't missing, they get passed through as-is.
    (@r: $row:expr) => (RowIndex::from_usize($row));
    (@c: $col:expr) => (ColIndex::from_usize($col));
    (@impl: $u:expr, $d:expr, $l:expr, $r:expr, row: $row_idx:expr, col: $col_idx:expr) => {
        Node {
            col: $col_idx,
            row: $row_idx,
            up: NodeIndex::from_usize($u),
            down: NodeIndex::from_usize($d),
            left: NodeIndex::from_usize($l),
            right: NodeIndex::from_usize($r),
        }
    };
}

/// Tests building the matrix for a simple example:
///
/// ```txt
///     | 0 | 1 | 2 | 3 |
/// |---|---|---|---|---|
/// | A | 1 |   | 1 |   |
/// | B | 1 |   | 1 | 1 |
/// | C |   | 1 |   |   |
/// | D |   |   | 1 | 1 |
/// ```
#[test]
fn build_simple() {
    let mut matrix = Matrix::new();
    matrix.extend_columns(std::iter::repeat_n(NewColumn::Required(1), 4));
    matrix.extend_rows([&[0, 2][..], &[0, 2, 3], &[1], &[2, 3]]);

    // To ensure valid construction, we manually specify what the nodes should look like:
    #[rustfmt::skip]
    let expected_nodes: &[Node] = &[
        // Root node:
        /*  0 */ node!( 0,  0,  4,  1),
        // Header nodes:
        /*  1 */ node!( 7,  5,  0,  2, c: 0),
        /*  2 */ node!(10, 10,  1,  3, c: 1),
        /*  3 */ node!(11,  6,  2,  4, c: 2),
        /*  4 */ node!(12,  9,  3,  0, c: 3),
        // Body nodes:
        /*  5 */ node!( 1,  7,  6,  6, r: 0, c: 0),
        /*  6 */ node!( 3,  8,  5,  5, r: 0, c: 2),
        /*  7 */ node!( 5,  1,  9,  8, r: 1, c: 0),
        /*  8 */ node!( 6, 11,  7,  9, r: 1, c: 2),
        /*  9 */ node!( 4, 12,  8,  7, r: 1, c: 3),
        /* 10 */ node!( 2,  2, 10, 10, r: 2, c: 1),
        /* 11 */ node!( 8,  3, 12, 12, r: 3, c: 2),
        /* 12 */ node!( 9,  4, 11, 11, r: 3, c: 3),
    ];

    assert_eq!(&matrix.nodes[..], expected_nodes);
}

/// Solves the "simple" example from above.
#[test]
#[rustfmt::skip]
fn solve_simple() {
    let mut matrix = Matrix::new();
    matrix.extend_columns(NewColumn::Required(1).repeat(4));
    matrix.extend_rows([
        &[0, 2],
        &[0, 2, 3],
        &[1],
        &[2, 3],
    ] as [&[usize]; _]);

    let solution = matrix.search().execute();
    println!("Solution: {solution:?}");
}

/// Solves the example from Wikipedia.
///
/// https://en.wikipedia.org/w/index.php?title=Knuth%27s_Algorithm_X&oldid=1267470602#Example
///
/// In the example from Wikipedia, there are 7 columns and six rows (renumbered here to start from 0):
///
/// ```txt
///     | 0 | 1 | 2 | 3 | 4 | 5 | 6 |
/// |---|---|---|---|---|---|---|---|
/// | A | 1 |   |   | 1 |   |   | 1 |
/// | B | 1 |   |   | 1 |   |   |   |
/// | C |   |   |   | 1 | 1 |   | 1 |
/// | D |   |   | 1 |   | 1 | 1 |   |
/// | E |   | 1 | 1 |   |   | 1 | 1 |
/// | F |   | 1 |   |   |   |   | 1 |
/// ```
#[test]
#[rustfmt::skip]
fn solve_wikipedia() {
    let mut matrix = Matrix::new();
    matrix.extend_columns(NewColumn::Required(1).repeat(7));
    matrix.extend_rows([
        &[0, 3, 6],
        &[0, 3],
        &[3, 4, 6],
        &[2, 4, 5],
        &[1, 2, 5],
        &[1, 6],
    ] as [&[usize]; _]);

    let solution = matrix.search().execute();
    println!("Solution: {solution:?}");
}

/// Solves an example from my notebook.
#[test]
#[rustfmt::skip]
fn solve_notebook() {
    let mut matrix = Matrix::new();
    matrix.push_column(NewColumn::Required(2));
    matrix.push_column(NewColumn::Required(1));
    matrix.extend_columns(NewColumn::Optional(1).repeat(8));
    matrix.extend_rows([
        &[0, 2, 3],
        &[0, 3, 4],
        &[0, 4, 5],
        &[0, 5, 6],
        &[0, 6, 7],
        &[0, 8, 9],
        &[1, 3, 6, 7],
        &[1, 4, 7, 8],
        &[1, 5, 8, 9],
    ] as [&[usize]; _]);

    let solution = matrix.search().execute();
    println!("Solution: {solution:?}");
}
