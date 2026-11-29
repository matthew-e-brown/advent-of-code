#![allow(dead_code)]

mod indices;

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
    /// Whether or not this row is currently a part of the solution set.
    is_chosen: bool,
    /// The index of the first node in this row.
    ///
    /// Here, [`NodeIndex::ROOT`] is used as a sentinel value to denote an empty row (because the root node does not
    /// exist in any row). This avoids needing to introduce a 4-byte padded `Option`, keeping the size of the struct
    /// down, and avoids needing to introduce a second sentinel constant for `NodeIndex`.
    node1: NodeIndex,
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
            out.push_col_header(NewColumn::default());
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
    pub fn push_col_header(&mut self, new_column: NewColumn) -> usize {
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
}
