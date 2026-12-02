#![allow(dead_code)]

mod indices;
#[cfg(test)] mod tests;

use std::borrow::Borrow;
use std::range::Range;

use self::indices::*;

/// A sparse matrix that implements a custom variant of Donald Knuth's _Algorithm X_ using _Dancing Links_.
#[derive(Debug, Clone)]
pub struct Matrix {
    nodes: Vec<Node>,
    col_headers: Vec<ColHeader>,
    row_headers: Vec<RowHeader>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Node {
    row: RowIndex,
    col: ColIndex,
    up: NodeIndex,
    down: NodeIndex,
    left: NodeIndex,
    right: NodeIndex,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct ColHeader {
    /// This header's own index in [`Matrix::col_headers`].
    index: ColIndex,
    /// How may nodes are currently in this column.
    num_nodes: usize,
    /// The number of times this column needs to be covered.
    cover_count: usize,
    /// Whether or not this column is required or optional.
    is_required: bool,
    /// The index of this column's actual head node.
    node: NodeIndex,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct RowHeader {
    /// This header's own index in [`Matrix::row_headers`].
    index: RowIndex,
    /// The number of nodes in this row.
    num_nodes: usize,
    /// The index of the first node in this row.
    ///
    /// Here, [`NodeIndex::ROOT`] is used as a sentinel value to denote an empty row (because the root node does not
    /// exist in any row). This avoids needing to introduce a 4-byte padded `Option`, keeping the size of the struct
    /// down, and avoids needing to introduce a second sentinel constant for `NodeIndex`.
    node1: NodeIndex,
    /// Whether or not this row is currently a part of the solution set.
    is_chosen: bool,
}

impl ColHeader {
    /// Checks if the column is empty.
    fn is_empty(&self) -> bool {
        self.num_nodes == 0
    }
}

impl RowHeader {
    /// Checks if the row is empty.
    fn is_empty(&self) -> bool {
        self.num_nodes == 0
    }

    /// Marks this row as being "chosen" in the current solution.
    ///
    /// In debug mode, this method asserts that the row is not already chosen.
    fn choose(&mut self) {
        debug_assert!(!self.is_chosen);
        self.is_chosen = true;
    }

    /// Un-marks this row as being "chosen" in the current solution.
    ///
    /// In debug mode, this method asserts that this row is currently marked as chosen.
    fn unchoose(&mut self) {
        debug_assert!(self.is_chosen);
        self.is_chosen = false;
    }
}

/// Specification for a newly added column in a DLX [`Matrix`].
///
/// See [`Matrix::add_column()`] and [`Matrix::add_columns()`].
///
/// Every column has a "cover count" associated with it. This count determines how many times rows containing it may be
/// selected as part of a solution. Once a column has been covered by `count` rows, the columns and all remaining rows
/// which contain it are removed from consideration for the rest of the search.
///
/// Additionally, each column may be either _required_ or _optional._ This property changes how the column's `count`
/// affects the overall search:
///
/// - A **required** column with count `n` **must** be covered exactly `n` times before its associated problem is
///   considered solved.
/// - An **optional** column with count `n` may be covered **at most** `n` times.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct NewColumn {
    /// The number of times this column may/must be "covered" before it is removed from consideration.
    pub cover_count: usize,
    /// Whether or not this column represents a required constraint (as opposed to an optional one).
    pub is_required: bool,
}

impl NewColumn {
    /// Create a new required column specification.
    pub const fn required() -> Self {
        NewColumn { cover_count: 1, is_required: true }
    }

    /// Create a new optional column specification.
    pub const fn optional() -> Self {
        NewColumn { cover_count: 1, is_required: false }
    }

    /// Create a new column specification with the same `is_required` flag as this one, but an updated `cover_count`.
    pub const fn cover_count(self, n: usize) -> Self {
        NewColumn { cover_count: n, ..self }
    }

    /// Create a new column specification with the same `cover_count` as this one and its `is_required` flag set to
    /// `false`.
    pub const fn to_required(self) -> Self {
        NewColumn { is_required: true, ..self }
    }

    /// Create a new column specification with the same `cover_count` as this one and its `is_required` flag set to
    /// `true`.
    pub const fn to_optional(self) -> Self {
        NewColumn { is_required: false, ..self }
    }

    /// Returns an iterator that repeats this criterion specification multiple times.
    pub fn repeat(self, n: usize) -> std::iter::RepeatN<Self> {
        std::iter::repeat_n(self, n)
    }
}

impl Default for NewColumn {
    fn default() -> Self {
        Self::required().cover_count(1)
    }
}

/// A trait for items that describe new rows being added into a DLX [`Matrix`].
///
/// This trait is automatically implemented for any iterator over `usize` or `&usize` (or anything else that implements
/// [`Borrow<usize>`]).
pub trait NewRow {
    /// Returns an iterator of the columns (represented by their indices) this row's nodes should be placed into.
    fn columns(self) -> impl Iterator<Item = usize>;
}

impl<I, T> NewRow for I
where
    I: IntoIterator<Item = T>,
    T: Borrow<usize>,
{
    fn columns(self) -> impl Iterator<Item = usize> {
        self.into_iter().map(|x| *x.borrow())
    }
}

// -------------------------------------------------------------------------------------------------
// MARK: Matrix impl
// -------------------------------------------------------------------------------------------------

#[inline]
fn est_size_hint<I: Iterator>(iter: &I) -> usize {
    match iter.size_hint() {
        (_, Some(max)) => max,
        (min, None) => min,
    }
}

impl Matrix {
    /// Creates a new DLX [`Matrix`].
    pub fn new() -> Matrix {
        Matrix::new_with_caps(0, 0, 0)
    }

    /// Creates a new DLX [`Matrix`] with preallocated capacity for the given amount of columns, rows, and nodes.
    ///
    /// Node that `node_cap` does not include the space required for the columns' internal "header" nodes nor the
    /// internal root node.
    pub fn new_with_caps(col_cap: usize, row_cap: usize, node_cap: usize) -> Matrix {
        let col_headers = Vec::with_capacity(col_cap);
        let row_headers = Vec::with_capacity(row_cap);

        // For nodes, we want the provided `node_cap` to include the space required for the columns.
        let node_cap = node_cap + col_cap + 1;
        let mut nodes = Vec::with_capacity(node_cap);

        nodes.push(Node {
            row: RowIndex::NONE,
            col: ColIndex::NONE,
            up: NodeIndex::ROOT,
            down: NodeIndex::ROOT,
            left: NodeIndex::ROOT,
            right: NodeIndex::ROOT,
        });

        Matrix { nodes, col_headers, row_headers }
    }

    /// Returns the number of columns in this DLX [`Matrix`].
    pub fn num_cols(&self) -> usize {
        self.col_headers.len()
    }

    /// Returns the number of rows in this DLX [`Matrix`].
    pub fn num_rows(&self) -> usize {
        self.row_headers.len()
    }

    /// Returns the number of nodes in this DLX [`Matrix`].
    ///
    /// This number does not include the head nodes at the start of each column nor the root node. For the full number,
    /// including internal nodes, use `num_nodes() + num_cols() + 1`.
    pub fn num_nodes(&self) -> usize {
        self.nodes.len() - self.num_cols() - 1
    }

    /// Shrinks the capacities of all internal vectors of this matrix to be as small as possible.
    pub fn shrink_to_fit(&mut self) {
        self.nodes.shrink_to_fit();
        self.col_headers.shrink_to_fit();
        self.row_headers.shrink_to_fit();
    }

    // ---------------------------------------------------------------------------------------------
    // MARK: Internal getters
    // ---------------------------------------------------------------------------------------------

    fn root(&self) -> &Node {
        &self.nodes[0]
    }

    fn root_mut(&mut self) -> &mut Node {
        &mut self.nodes[0]
    }

    fn node(&self, i: NodeIndex) -> &Node {
        &self.nodes[i.to_usize()]
    }

    fn node_mut(&mut self, i: NodeIndex) -> &mut Node {
        &mut self.nodes[i.to_usize()]
    }

    fn col_header(&self, i: ColIndex) -> &ColHeader {
        &self.col_headers[i.to_usize()]
    }

    fn col_header_node(&self, i: ColIndex) -> &Node {
        &self.nodes[self.col_headers[i.to_usize()].node.to_usize()]
    }

    fn col_header_mut(&mut self, i: ColIndex) -> &mut ColHeader {
        &mut self.col_headers[i.to_usize()]
    }

    fn col_header_node_mut(&mut self, i: ColIndex) -> &mut Node {
        &mut self.nodes[self.col_headers[i.to_usize()].node.to_usize()]
    }

    fn col_header_for_node(&self, i: NodeIndex) -> &ColHeader {
        self.col_header(self.node(i).col)
    }

    fn col_header_for_node_mut(&mut self, i: NodeIndex) -> &mut ColHeader {
        self.col_header_mut(self.node(i).col)
    }

    fn row_header(&self, i: RowIndex) -> &RowHeader {
        &self.row_headers[i.to_usize()]
    }

    fn row_header_mut(&mut self, i: RowIndex) -> &mut RowHeader {
        &mut self.row_headers[i.to_usize()]
    }

    // ---------------------------------------------------------------------------------------------
    // MARK: Construction
    // ---------------------------------------------------------------------------------------------

    /// Fills the list of column headers (with [`NewColumn::default`]) until the given index is within range.
    fn pad_columns_to(&mut self, index: ColIndex) {
        let index = index.to_usize();
        if index >= self.col_headers.len() {
            // e.g., we have 5, asked for index 10: [0 1 2 3 4, 5 6 7 8 9 10]; need 6.
            let needed = index - self.col_headers.len() + 1;
            self.add_columns(std::iter::repeat_n(NewColumn::default(), needed));
        }
    }

    /// Fills the list of row headers (with empty rows) until the given index is within range.
    fn pad_rows_to(&mut self, index: RowIndex) {
        let index = index.to_usize();
        if index >= self.row_headers.len() {
            let needed = index - self.row_headers.len() + 1;
            self.add_rows(std::iter::repeat_n::<[usize; 0]>([], needed));
        }
    }

    /// Builder-style version of [`Matrix::add_column()`]. See that method's docs for more info.
    #[must_use = "method consumes `self`; assign or chain the returned value"]
    pub fn with_column(mut self, new_column: NewColumn) -> Self {
        self.add_column(new_column);
        self
    }

    /// Builder-style version of [`Matrix::add_columns()`]. See that method's docs for more info.
    #[must_use = "method consumes `self`; assign or chain the returned value"]
    pub fn with_columns(mut self, new_columns: impl IntoIterator<Item = NewColumn>) -> Self {
        self.add_columns(new_columns);
        self
    }

    /// Builder-style version of [`Matrix::add_row()`]. See that method's docs for more info.
    #[must_use = "method consumes `self`; assign or chain the returned value"]
    pub fn with_row<R: NewRow>(mut self, new_row: R) -> Self {
        self.add_row(new_row);
        self
    }

    /// Builder-style version of [`Matrix::add_rows()`]. See that method's docs for more info.
    #[must_use = "method consumes `self`; assign or chain the returned value"]
    pub fn with_rows<R: NewRow>(mut self, new_rows: impl IntoIterator<Item = R>) -> Self {
        self.add_rows(new_rows);
        self
    }

    /// Builder-style version of [`Matrix::insert_node()`]. See that method's docs for more info.
    #[must_use = "method consumes `self`; assign or chain the returned value"]
    pub fn with_node(mut self, row: usize, col: usize) -> Self {
        self.insert_node(row, col);
        self
    }

    // MARK: Add columns

    /// Adds a new column header to this matrix.
    ///
    /// The index of the new column is returned.
    pub fn add_column(&mut self, new_column: NewColumn) -> usize {
        let new_col_idx = ColIndex::from_usize(self.col_headers.len());
        let new_node_idx = NodeIndex::from_usize(self.nodes.len());
        let left_node_idx = match self.col_headers.last() {
            Some(header) => header.node,
            None => NodeIndex::ROOT,
        };

        let NewColumn { cover_count, is_required } = new_column;

        self.col_headers.push(ColHeader {
            index: new_col_idx,
            num_nodes: 0,
            cover_count,
            is_required,
            node: new_node_idx,
        });

        // Create a node for an optional column first (i.e., points to itself in all directions), and then update its
        // left/right pointers if it's a required column.
        let new_node = self.nodes.push_mut(Node {
            row: RowIndex::NONE,
            col: new_col_idx,
            up: new_node_idx,
            down: new_node_idx,
            left: new_node_idx,
            right: new_node_idx,
        });

        if is_required {
            // This is the new rightmost column, so its right neighbour wraps around and is the root node.
            new_node.left = left_node_idx;
            new_node.right = NodeIndex::ROOT;

            // Now go and find the previous rightmost required column and point its `.right` index at this new node.
            // Also, set the root to point to us, off the left-hand side.
            let prev_req_idx = (0..(self.col_headers.len() - 1))
                .rev()
                .find(|&i| self.col_headers[i].is_required)
                .map_or(NodeIndex::ROOT, |col| self.col_headers[col].node);
            self.node_mut(prev_req_idx).right = new_node_idx;
            self.node_mut(NodeIndex::ROOT).left = new_node_idx;
        }

        new_col_idx.to_usize()
    }

    /// Adds multiple new column headers to this matrix.
    ///
    /// The indices of the new columns are returned as a [`Range`].
    pub fn add_columns(&mut self, new_columns: impl IntoIterator<Item = NewColumn>) -> Range<usize> {
        let columns = new_columns.into_iter();
        let est_len = est_size_hint(&columns);

        let start = self.col_headers.len();

        self.col_headers.reserve(est_len);
        self.nodes.reserve(est_len);
        for column in columns {
            self.add_column(column);
        }

        let end = self.col_headers.len();
        Range { start, end }
    }

    // MARK: Add rows

    /// Adds a new row to this matrix.
    ///
    /// The index of the new row is returned.
    pub fn add_row<R: NewRow>(&mut self, new_row: R) -> usize {
        let indices = new_row.columns();
        let row_idx = RowIndex::from_usize(self.row_headers.len());

        self.row_headers.push(RowHeader {
            index: row_idx,
            node1: NodeIndex::ROOT,
            num_nodes: 0,
            is_chosen: false,
        });

        self.nodes.reserve(est_size_hint(&indices));

        for col_idx in indices.map(ColIndex::from_usize) {
            // If the column we're trying to push into doesn't exist, extend our list of columns until it does. This
            // means the user doesn't need to push all their column headers upfront, they can just push rows until
            // they're done.
            self.pad_columns_to(col_idx);

            let col_head_node = self.col_header(col_idx).node;
            let prev_in_col = self.node(col_head_node).up;

            // Does the most recent node in this column already belong to this newest row? If so, a previous iteration
            // of the loop added it; this index is a duplicate.
            if self.node(prev_in_col).row == row_idx {
                continue;
            }

            let new_node_idx = NodeIndex::from_usize(self.nodes.len());

            // The first node in the row's `left` pointer should wrap around to the current last node. It should be
            // updated to point to us now. Otherwise, `node1` is the leftmost node in the row, and so it'll be our new
            // right node; the node to _its_ left (wrapping around the edge) is our new left.
            let row_header = self.row_header_mut(row_idx);
            let (first_in_row, last_in_row) = match row_header.node1 {
                NodeIndex::ROOT => {
                    row_header.node1 = new_node_idx;
                    (new_node_idx, new_node_idx)
                },
                first_in_row => (first_in_row, self.node(first_in_row).left),
            };

            self.nodes.push(Node {
                row: row_idx,
                col: col_idx,
                up: prev_in_col,
                down: col_head_node,
                left: last_in_row,
                right: first_in_row,
            });

            self.node_mut(col_head_node).up = new_node_idx;
            self.node_mut(prev_in_col).down = new_node_idx;
            self.node_mut(first_in_row).left = new_node_idx;
            self.node_mut(last_in_row).right = new_node_idx;

            self.row_header_mut(row_idx).num_nodes += 1;
            self.col_header_mut(col_idx).num_nodes += 1;
        }

        row_idx.to_usize()
    }

    /// Adds multiple new rows to this matrix.
    ///
    /// The indices of the new rows are returned as a [`Range`].
    pub fn add_rows<R: NewRow>(&mut self, new_rows: impl IntoIterator<Item = R>) -> Range<usize> {
        let mut rows = new_rows.into_iter();
        let est_row_count = est_size_hint(&rows);

        let start = self.row_headers.len();

        self.row_headers.reserve(est_row_count);

        // Push the first row here and use its `size_hint` as an estimate for how much space to reserve for all the rest
        // of the nodes. This won't be entirely accurate, and may have some negative performance implications if the
        // caller repeatedly adds many rows whose first row is larger than average; but I think it's a fine way to do
        // this.
        let est_row_size = match rows.next() {
            None => 0,
            Some(row) => {
                let indices = row.columns();
                let size = est_size_hint(&indices);
                self.add_row(indices);
                size
            },
        };

        let est_node_count = est_row_size * est_row_count.saturating_sub(1);
        self.nodes.reserve(est_node_count);
        for row in rows {
            self.add_row(row);
        }

        let end = self.row_headers.len();
        Range { start, end }
    }

    // MARK: Add node

    /// Adds a new node at the given `(row, col)` intersection.
    ///
    /// Returns `false` if the node already existed,
    ///
    /// This method is O(n) in the number of rows and columns, as it must scan the linked-lattice of nodes to find the
    /// right position.
    pub fn insert_node(&mut self, row: usize, col: usize) -> bool {
        let row = RowIndex::from_usize(row);
        let col = ColIndex::from_usize(col);
        self.pad_columns_to(col);
        self.pad_rows_to(row);

        let new_node_idx = NodeIndex::from_usize(self.nodes.len());

        // Scan down column until we find the first node with `row_idx` > goal; also scan across the row until we find
        // the first node with `col_idx` > goal. We can do that easily since we have actual row headers in our impl.
        let goal_below = self.find_col_node(col, |i| self.node(i).row > row);
        let goal_right = self.find_row_node(row, |i| self.node(i).col > col);

        let (up, down) = match goal_below {
            Some(below) => (self.node(below).up, below),
            None => (self.col_header(col).node, self.col_header(col).node),
        };

        let (left, right) = match goal_right {
            Some(right) => (self.node(right).left, right),
            None => (new_node_idx, new_node_idx),
        };

        // Quick check: we just scanned down until we hit a node beyond our goal, then derived `up` by stepping back by
        // one; so, if `up.row == row` then that means there's already a node in the desired place. The same goes for
        // checking `left.col == col`. In theory, both checks should always match.
        let up_check = self.node(up).row == row;
        let left_check = self.node(left).col == col;
        debug_assert_eq!(up_check, left_check);
        if up_check || left_check {
            // Node was already present.
            return false;
        }

        // Otherwise, we can push :)
        self.nodes.push(Node { row, col, up, down, left, right });
        self.col_header_mut(col).num_nodes += 1;
        self.row_header_mut(row).num_nodes += 1;

        // Then adjust all the other pointers to point to this new node.
        self.node_mut(up).down = new_node_idx;
        self.node_mut(down).up = new_node_idx;
        self.node_mut(left).right = new_node_idx;
        self.node_mut(right).left = new_node_idx;

        // If there was nothing else in the row yet, the row header needs to now point at this node.
        if goal_right.is_none() {
            self.row_header_mut(row).node1 = new_node_idx;
        }

        // Node was added.
        true
    }

    /// Finds the index of the first node in `col` for which `pred` returns true.
    ///
    /// Returns `None` if the column is empty or if `pred` does not return true.
    fn find_col_node<F>(&self, col: ColIndex, mut pred: F) -> Option<NodeIndex>
    where
        F: FnMut(NodeIndex) -> bool,
    {
        if self.col_header(col).is_empty() {
            return None;
        }

        // Start in the first row beneath the headers.
        let head_idx = self.col_header(col).node;
        let mut curr = self.node(head_idx).down;

        loop {
            // NB: checking against head_idx first here is important, since `node.row > goal` would be true on the head
            // node, whose indices are `u32/usize::MAX`.
            if curr == head_idx {
                return None;
            } else if pred(curr) {
                return Some(curr);
            } else {
                curr = self.node(curr).down;
            }
        }
    }

    /// Finds the index of the first node in `row` for which `pred` returns true.
    ///
    /// Returns `None` if the row is empty or if `pred` does not return true.
    fn find_row_node<F>(&self, row: RowIndex, mut pred: F) -> Option<NodeIndex>
    where
        F: FnMut(NodeIndex) -> bool,
    {
        if self.row_header(row).is_empty() {
            return None;
        }

        let start = self.row_header(row).node1;
        let mut curr = start;
        loop {
            if pred(curr) {
                return Some(curr);
            } else {
                let next = self.node(curr).right;
                if next == start {
                    return None;
                } else {
                    curr = next;
                }
            }
        }
    }

    /// Checks if this matrix contains a node at the given `row`/`col` intersection.
    ///
    /// This method is O(n) in the number of rows/columns in the matrix (whichever is smaller), as it must scan one of
    /// the linked-lists in the lattice to find the given node.
    pub fn contains_node(&self, row: usize, col: usize) -> bool {
        if row >= self.num_rows() || col >= self.num_cols() {
            return false;
        }

        let row = RowIndex::from_usize(row);
        let col = ColIndex::from_usize(col);

        // If the matrix is taller than it is narrow, scan left-to-right in the goal row. Otherwise, scan down the goal
        // column.
        if self.num_rows() >= self.num_cols() {
            self.find_row_node(row, |i| self.node(i).col == col).is_some()
        } else {
            self.find_col_node(col, |i| self.node(i).row == row).is_some()
        }
    }
}

// -------------------------------------------------------------------------------------------------
// MARK: Search impl
// -------------------------------------------------------------------------------------------------

// [TODO] real doc comments
pub trait SearchState {
    fn on_col_select(&mut self, col: usize);
    fn on_row_select(&mut self, row: usize);
    fn on_col_deselect(&mut self, col: usize);
    fn on_row_deselect(&mut self, row: usize);
}

impl SearchState for () {
    fn on_col_select(&mut self, _col: usize) {}
    fn on_row_select(&mut self, _row: usize) {}
    fn on_col_deselect(&mut self, _col: usize) {}
    fn on_row_deselect(&mut self, _row: usize) {}
}

enum PickResult {
    Next(ColIndex),
    SearchSuccess,
    SearchFailure,
}

impl Matrix {
    /// Removes the given node from its row by modifying its left/right siblings to point to one another.
    fn remove_left_right(&mut self, index: NodeIndex) {
        let &Node { left, right, .. } = self.node(index);
        self.node_mut(right).left = left;
        self.node_mut(left).right = right;
    }

    /// Removes the given node from its column by modifying its up/down siblings to point to one another.
    fn remove_up_down(&mut self, index: NodeIndex) {
        let &Node { up, down, .. } = self.node(index);
        self.node_mut(down).up = up;
        self.node_mut(up).down = down;
    }

    /// Restores the given node to its row list by modifying its left/right siblings to once again point to it.
    fn restore_left_right(&mut self, index: NodeIndex) {
        let &Node { left, right, .. } = self.node(index);
        self.node_mut(right).left = index;
        self.node_mut(left).right = index;
    }

    /// Restores the given node to its column list by modifying its up/down siblings to once again point to it.
    fn restore_up_down(&mut self, index: NodeIndex) {
        let &Node { up, down, .. } = self.node(index);
        self.node_mut(down).up = index;
        self.node_mut(up).down = index;
    }

    /// Searches this matrix for a solution to its column constraints.
    pub fn search(&mut self) -> Option<Vec<usize>> {
        self.search_with(&mut ())
    }

    /// Executes a "stateful" search on this matrix. See [`SearchState`] for more information.
    pub fn search_with<S: SearchState>(&mut self, state: &mut S) -> Option<Vec<usize>> {
        let mut solution = Vec::new();
        if self.do_search_recursive(&mut solution, state) {
            Some(solution)
        } else {
            None
        }
    }

    fn do_search_recursive<S: SearchState>(&mut self, solution: &mut Vec<usize>, state: &mut S) -> bool {
        // 1. Find the next column we wish to attempt to cover.
        let col: ColIndex = match self.pick_next_column() {
            PickResult::Next(col) => col,
            PickResult::SearchSuccess => return true,
            PickResult::SearchFailure => return false,
        };

        state.on_col_select(col.to_usize());

        // 2. Start picking rows for this column.
        let col_head_idx: NodeIndex = self.col_header(col).node;
        let mut r = self.node(col_head_idx).down;
        while r != col_head_idx {
            let row_idx = self.node(r).row.to_usize();
            solution.push(row_idx);
            state.on_row_select(row_idx);

            // 3. Remove this row from all its columns. They can no longer see the row. This includes the column we
            //    started in.
            self.remove_row(r);

            // 4. Now that we've removed our chosen row, see if there's a solution:
            let solution_found = self.do_search_recursive(solution, state);

            // 5. Now re-add this row to the matrix for the next iteration (even if we found a solution, since the
            //    matrix itself should be re-usable over multiple searches).
            self.restore_row(r);

            if solution_found {
                return true;
            }

            // Try the next row:
            state.on_row_deselect(row_idx);
            solution.pop();
            r = self.node(r).down;
        }

        state.on_col_deselect(col.to_usize());
        false
    }

    fn pick_next_column(&self) -> PickResult {
        // Look for the column with the smallest branching factor.
        let mut min = None;
        let mut idx = self.root().right;

        while idx != NodeIndex::ROOT {
            let col_index = self.node(idx).col;
            let col_header = self.col_header(col_index);

            // If there are any columns that need to be covered some `n` more times, but which do not actually have `n`
            // more rows to choose from, then this entire branch of the search is invalid, and can be pruned.
            if col_header.cover_count > col_header.num_nodes {
                return PickResult::SearchFailure;
            }

            let branch_factor = col_header.cover_count * col_header.num_nodes;
            if min.is_none_or(|(_, min_bf)| branch_factor < min_bf) {
                min = Some((col_index, branch_factor));
            }

            idx = self.node(idx).right;
        }

        // If there are no more columns, we have covered all the required criteria. We're done!
        match min {
            Some((col, _)) => PickResult::Next(col),
            None => PickResult::SearchSuccess,
        }
    }

    fn remove_row(&mut self, r: NodeIndex) {
        self.row_header_mut(self.node(r).row).choose();

        let mut j = r;
        loop {
            self.remove_up_down(j);

            let header = self.col_header_for_node_mut(j);
            header.num_nodes -= 1;
            header.cover_count -= 1;
            if header.cover_count == 0 {
                self.remove_column(self.node(j).col);
            }

            j = self.node(j).right;
            if j == r {
                break;
            }
        }
    }

    fn remove_column(&mut self, col: ColIndex) {
        let head = self.col_header(col).node;

        // This column has received its last required "covering." So it gets removed from the header list.
        self.remove_left_right(head);

        // Also, all remaining rows in this column now need to be removed from their other columns. This does *not*
        // cover those columns; it means those columns can no longer select those rows.
        let mut r = self.node(head).down;
        while r != head {
            let mut j = self.node(r).right;
            while j != r {
                self.remove_up_down(j);
                self.col_header_for_node_mut(j).num_nodes -= 1;
                j = self.node(j).right;
            }
            r = self.node(r).down;
        }
    }

    fn restore_row(&mut self, r: NodeIndex) {
        self.row_header_mut(self.node(r).row).unchoose();

        let mut j = r;
        loop {
            let header = self.col_header_for_node_mut(j);
            header.num_nodes += 1;
            header.cover_count += 1;
            if header.cover_count == 1 {
                self.restore_column(self.node(j).col);
            }

            self.restore_up_down(j);

            j = self.node(j).left;
            if j == r {
                break;
            }
        }
    }

    fn restore_column(&mut self, col: ColIndex) {
        let head = self.col_header(col).node;

        let mut r = self.node(head).up;
        while r != head {
            let mut j = self.node(r).left;
            while j != r {
                self.restore_up_down(j);
                self.col_header_for_node_mut(j).num_nodes += 1;
                j = self.node(j).left;
            }
            r = self.node(r).up;
        }

        self.restore_left_right(head);
    }
}
