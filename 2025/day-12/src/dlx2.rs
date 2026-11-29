#![allow(dead_code)]

mod indices;

use std::borrow::Borrow;
use std::range::Range;

use self::indices::*;

#[derive(Clone)]
pub struct Matrix {
    nodes: Vec<Node>,
    col_headers: Vec<ColHeader>,
    row_headers: Vec<RowHeader>,
}

#[derive(Clone, PartialEq, Eq)]
struct Node {
    row: RowIndex,
    col: ColIndex,
    up: NodeIndex,
    down: NodeIndex,
    left: NodeIndex,
    right: NodeIndex,
}

#[derive(Clone, PartialEq, Eq)]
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

#[derive(Clone, PartialEq, Eq)]
struct RowHeader {
    /// This header's own index in [`Matrix::row_headers`].
    index: RowIndex,
    /// The index of the first node in this row.
    ///
    /// Here, [`NodeIndex::ROOT`] is used as a sentinel value to denote an empty row (because the root node does not
    /// exist in any row). This avoids needing to introduce a 4-byte padded `Option`, keeping the size of the struct
    /// down, and avoids needing to introduce a second sentinel constant for `NodeIndex`.
    node1: NodeIndex,
    /// Whether or not this row is currently a part of the solution set.
    is_chosen: bool,
}

/// Defines newly added columns pushed onto DLX [`Matrix`].
#[derive(Debug, Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub enum NewColumn {
    /// This column *must* be covered exactly `n` times before the puzzle is considered solved.
    Required(usize),
    /// This column may optionally be covered up to `n` times before its rows are removed from the puzzle.
    Optional(usize),
}

impl Default for NewColumn {
    /// Denotes a new column which is **required** and has a cover-count of **one*.
    fn default() -> Self {
        Self::Required(1)
    }
}

impl Matrix {
    pub fn new() -> Matrix {
        let root = Node {
            row: RowIndex::NONE,
            col: ColIndex::NONE,
            up: NodeIndex::ROOT,
            down: NodeIndex::ROOT,
            left: NodeIndex::ROOT,
            right: NodeIndex::ROOT,
        };

        Matrix {
            nodes: vec![root],
            col_headers: Vec::new(),
            row_headers: Vec::new(),
        }
    }

    /// Creates a new matrix with the given number of columns pre-pushed into the internal `nodes` array.
    ///
    /// Nodes are pre-added with
    pub fn new_with_column_capacity(num_cols: usize) -> Matrix {
        let mut out = Self::new();
        for _ in 0..num_cols {
            out.push_column(NewColumn::default());
        }
        out
    }

    /// Returns the number of columns in this matrix.
    pub fn num_cols(&self) -> usize {
        self.col_headers.len()
    }

    /// Returns the number of rows in this matrix.
    pub fn num_rows(&self) -> usize {
        self.row_headers.len()
    }

    /// Returns the total number of nodes in this matrix.
    ///
    /// This number includes the head nodes of each column as well as the root node; for a count of just the internal
    /// nodes, use `num_nodes() - num_cols() - 1`.
    pub fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    /// Shrinks the capacities of all internal vectors of this matrix to be as small as possible.
    pub fn shrink_to_fit(&mut self) {
        self.nodes.shrink_to_fit();
        self.col_headers.shrink_to_fit();
        self.row_headers.shrink_to_fit();
    }

    fn root(&self) -> &Node {
        &self.nodes[0]
    }

    fn root_mut(&mut self) -> &mut Node {
        &mut self.nodes[0]
    }

    /// Pushes a new column header into this matrix and returns its index.
    pub fn push_column(&mut self, new_column: NewColumn) -> usize {
        let new_col_idx = ColIndex::from_usize(self.col_headers.len());
        let new_node_idx = NodeIndex::from_usize(self.nodes.len());
        let left_node_idx = match self.col_headers.last() {
            Some(header) => header.node,
            None => NodeIndex::ROOT,
        };

        let (cover_count, is_required) = match new_column {
            NewColumn::Required(n) => (n, true),
            NewColumn::Optional(n) => (n, false),
        };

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
            self.nodes[prev_req_idx.to_usize()].right = new_node_idx;
            self.nodes[NodeIndex::ROOT.to_usize()].left = new_node_idx;
        }

        new_col_idx.to_usize()
    }

    pub fn push_row<R: NewRow>(&mut self, new_row: R) -> usize {
        let indices = new_row.column_indices();
        let new_row_idx = RowIndex::from_usize(self.row_headers.len());
        let est_row_size = est_size_hint(&indices);

        self.nodes.reserve(est_row_size);

        // Once we get to the end of the row, we will need to point the `right` pointer of the last node back around to
        // the first one, and vice versa. That means we need to know both what the first index pushed to this row was
        // and what the last one was.
        //
        // In theory, we could calculate `first_in_row` right now, since it's just `nodes.len()`. But, *just in case*
        // we're right before the overflow limit, we only want to trigger an error in the event this row actually has
        // any nodes. What are the odds somebody actually tries to push an empty row right before they overflow the node
        // count? Practically zero. But it never hurts to be technically correct!
        let mut last_in_row = None;
        let mut first_in_row = None;
        for col_idx in indices {
            last_in_row = Some(self.push_row_node(new_row_idx, col_idx, last_in_row));
            if first_in_row.is_none() {
                first_in_row = last_in_row;
            }
        }

        // By default, the "first node in the row" is set to the `ROOT` node, which we use a special sentinel to denote
        // that the row is empty.
        let new_header = self.row_headers.push_mut(RowHeader {
            index: new_row_idx,
            node1: NodeIndex::ROOT,
            is_chosen: false,
        });

        // If we inserted at least one node, then the last node of the row needs to now point back around to the first
        // node, and it needs to point left to the last one.
        if let Some((first, last)) = first_in_row.zip(last_in_row) {
            new_header.node1 = first;
            self.nodes[last.to_usize()].right = first;
            self.nodes[first.to_usize()].left = last;
        }

        new_row_idx.to_usize()
    }

    fn push_row_node(&mut self, row_idx: RowIndex, col_idx: usize, prev_in_row: Option<NodeIndex>) -> NodeIndex {
        let prev_in_col = {
            // If the column we're trying to push into doesn't exist, extend our list of columns until it does. This
            // means the user doesn't need to push all their column headers upfront, they can just push rows until
            // they're done.
            if col_idx >= self.col_headers.len() {
                // e.g., we have 5, asked for index 10: [0 1 2 3 4, 5 6 7 8 9 10]; need 6.
                let needed = col_idx - self.col_headers.len() + 1;
                self.extend_columns(std::iter::repeat_n(NewColumn::default(), needed));
            }

            let header = &self.col_headers[col_idx];
            self.nodes[header.node.to_usize()].up
        };

        // Does the most recent node in this column already belong to this newest row? If so, a previous iteration of
        // the loop added it; this index is a duplicate.
        if self.nodes[prev_in_col.to_usize()].row == row_idx {
            return prev_in_col;
        }

        let col_head = &mut self.col_headers[col_idx];
        let this_node_idx = NodeIndex::from_usize(self.nodes.len());

        // Need to know which node is to the left of us to be able to point left at them. While we're at it, have them
        // update their `right` pointer to point at us. If there is no other node in the row, we're the first one, so
        // our left pointer is just ourselves.
        let left_node_idx = if let Some(prev) = prev_in_row {
            self.nodes[prev.to_usize()].right = this_node_idx;
            prev
        } else {
            this_node_idx
        };

        self.nodes.push(Node {
            col: ColIndex::from_usize(col_idx),
            row: row_idx,
            up: prev_in_col,
            down: col_head.node, // Wrap around back up to the top of the column
            left: left_node_idx,
            right: this_node_idx, // Point back to ourselves; this'll be fixed in the next loop iteration.
        });

        col_head.num_nodes += 1;

        self.nodes[prev_in_col.to_usize()].down = this_node_idx;

        this_node_idx
    }

    pub fn extend_columns(&mut self, new_columns: impl IntoIterator<Item = NewColumn>) -> Range<usize> {
        let columns = new_columns.into_iter();
        let est_len = est_size_hint(&columns);

        let start = self.col_headers.len();

        self.col_headers.reserve(est_len);
        self.nodes.reserve(est_len);
        for column in columns {
            self.push_column(column);
        }

        let end = self.col_headers.len();
        Range { start, end }
    }

    pub fn extend_rows<R: NewRow>(&mut self, new_rows: impl IntoIterator<Item = R>) -> Range<usize> {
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
                let indices = row.column_indices();
                let size = est_size_hint(&indices);
                self.push_row(indices);
                size
            },
        };

        let est_node_count = est_row_size * est_row_count.saturating_sub(1);
        self.nodes.reserve(est_node_count);
        for row in rows {
            self.push_row(row);
        }

        let end = self.row_headers.len();
        Range { start, end }
    }
}

#[inline]
fn est_size_hint<I: Iterator>(iter: &I) -> usize {
    match iter.size_hint() {
        (_, Some(max)) => max,
        (min, None) => min,
    }
}

/// A trait for items that describe new rows being added into a DLX [`Matrix`].
///
/// This trait is automatically implemented for any iterator over `usize` or `&usize` (or anything else that implements
/// [`Borrow<usize>`]).
pub trait NewRow {
    /// Gets an iterator over the indices of the columns this row's nodes are in.
    fn column_indices(self) -> impl Iterator<Item = usize>;
}

impl<I, T> NewRow for I
where
    I: IntoIterator<Item = T>,
    T: Borrow<usize>,
{
    fn column_indices(self) -> impl Iterator<Item = usize> {
        self.into_iter().map(|x| *x.borrow())
    }
}
