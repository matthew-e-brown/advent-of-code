// I am writing this like a public library (For Fun And For Profit), which means there are methods that never get used.
#![expect(dead_code)]

pub mod build;
pub mod error;
pub mod solve;
#[cfg(test)] mod tests;

use std::fmt::Debug;

pub use self::build::Column;

/*
 * When running against `input.txt`, the total size of the matrix is:
 *
 * - 2,506 column headers,
 * - 106,032 row headers,
 * - 691,715 nodes.
 *
 * Using the `get-size2` crate, the total size of the `Matrix` struct was:
 *
 * | Row/Col index | Node Index | Stack size | Heap Size    | Total Size            | Increase |
 * | :------------ | :--------- | ---------: | -----------: | --------------------: | -------: |
 * | `u32`         | `u32`      |       48 B | 17,933,688 B | 17,933,736 B (~18 MB) |          |
 * | `u32`         | `usize`    |       48 B | 29,445,304 B | 29,445,352 B (~29 MB) |  1.6419× |
 * | `usize`       | `usize`    |       48 B | 35,827,280 B | 35,827,328 B (~36 MB) |  1.9978× |
 *
 * This isn't so bad. I feel fine sending a copy of this to each thread for processing. At 16 threads, that's
 * 573,237,248 B (573 MB) of RAM usage **at most** (with `usize` indices); For eight threads, the total usage is only
 * 286,618,624 B (286 MB). For what we're doing, I don't think that's too bad.
 */

/// A matrix that implements a modified version of Donald Knuth's _Algorithm X._
///
/// Rows and columns are identified by their indices.
#[derive(Clone, Debug)]
pub struct Matrix {
    nodes: Box<[Node]>,
    col_headers: Box<[ColHeader]>,
    row_headers: Box<[RowHeader]>,
}

impl Matrix {
    pub fn num_nodes(&self) -> usize { self.nodes.len() }
    pub fn num_col_headers(&self) -> usize { self.col_headers.len() }
    pub fn num_row_headers(&self) -> usize { self.row_headers.len() }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    col: ColIndex,
    row: RowIndex,
    up: NodeIndex,
    down: NodeIndex,
    left: NodeIndex,
    right: NodeIndex,
}

#[derive(Debug, Clone)]
struct RowHeader {
    /// This row's index.
    index: RowIndex,
    /// The index of the first node in this row.
    ///
    /// Here, [`NodeIndex::ROOT`] is used as a sentinel value to denote an empty row (because the root node does not
    /// exist in any row). This avoids needing to introduce a 4-byte padded `Option`, keeping the size of the struct
    /// down, and avoids needing to introduce a second sentinel constant for `NodeIndex`.
    // One day we'll get custom niches, and this can become `Option<NodeIndex>`...
    first_node: NodeIndex,
    /// Whether or not this row is currently being used in the solution. Used for debugging.
    #[cfg(debug_assertions)]
    chosen: bool,
}

#[derive(Debug, Clone)]
struct ColHeader {
    /// This column's index.
    index: ColIndex,
    /// The number of rows still remaining in this column.
    num_rows: usize,
    /// The remaining number of times this column must be covered before it is considered done.
    cover_count: usize,
    /// The index of the head node of this column's list of nodes.
    node: NodeIndex,
}

impl RowHeader {
    #[cfg(debug_assertions)]
    fn choose_assert(&mut self) {
        assert!(self.chosen == false, "attempted to remove row already-removed row {}", self.index.index());
        self.chosen = true;
    }

    #[cfg(debug_assertions)]
    fn unchoose_assert(&mut self) {
        assert!(self.chosen == true, "attempted to restore already-restored row {}", self.index.index());
        self.chosen = false;
    }
}

/// An index into [`Matrix::nodes`].
///
/// These are used as the main links to create the linked-lattice between the nodes.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
struct NodeIndex(u32);

/// An index that refers to a specific column in a [`Matrix`].
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
struct ColIndex(u32);

/// An index that refers to a specific row in a [`Matrix`].
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
struct RowIndex(u32);

impl NodeIndex {
    /// The index of the root node. Always zero.
    pub const ROOT: NodeIndex = NodeIndex(0);

    /// The maximum valid node index.
    pub const MAX: NodeIndex = NodeIndex(u32::MAX);
}

impl ColIndex {
    /// The column index used by the root node to denote that it does not have a column header.
    pub const NONE: ColIndex = ColIndex(u32::MAX);

    /// The maximum valid column index.
    pub const MAX: ColIndex = ColIndex(u32::MAX - 1);
}

impl RowIndex {
    /// The row index used by the nodes in the header row to denote that they do not have a row header.
    pub const NONE: RowIndex = RowIndex(u32::MAX);

    /// The maximum valid row index.
    pub const MAX: RowIndex = RowIndex(u32::MAX - 1);
}

macro_rules! index_impl {
    ($name:ident) => {
        index_impl!($name; @debug_as());
    };
    ($name:ident; @debug_as($($debug_val:expr => $debug_as:literal),*$(,)?)) => {
        impl $name {
            const fn index(self) -> usize {
                self.0 as usize
            }

            const fn try_from_usize(i: usize) -> Option<$name> {
                if i <= ($name::MAX.0 as usize) {
                    Some($name(i as u32))
                } else {
                    None
                }
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                $(if *self == $debug_val {
                    return write!(f, $debug_as);
                })*

                write!(f, concat!(stringify!($name), "({})"), self.0)
            }
        }
    };
}

index_impl!(NodeIndex; @debug_as(Self::ROOT => "NodeIndex::ROOT"));
index_impl!(ColIndex; @debug_as(Self::NONE => "ColIndex::NONE"));
index_impl!(RowIndex; @debug_as(Self::NONE => "RowIndex::NONE"));

/// Internal getter functions for implementing other functionality.
#[expect(dead_code)]
impl Matrix {
    fn root(&self) -> &Node {
        self.node(NodeIndex::ROOT)
    }

    fn node(&self, i: NodeIndex) -> &Node {
        &self.nodes[i.index()]
    }

    fn node_mut(&mut self, i: NodeIndex) -> &mut Node {
        &mut self.nodes[i.index()]
    }

    fn col_header(&self, i: ColIndex) -> &ColHeader {
        &self.col_headers[i.index()]
    }

    fn col_header_mut(&mut self, i: ColIndex) -> &mut ColHeader {
        &mut self.col_headers[i.index()]
    }

    fn row_header(&self, i: RowIndex) -> &RowHeader {
        &self.row_headers[i.index()]
    }

    fn row_header_mut(&mut self, i: RowIndex) -> &mut RowHeader {
        &mut self.row_headers[i.index()]
    }

    fn col_header_for_node(&self, i: NodeIndex) -> &ColHeader {
        self.col_header(self.node(i).col)
    }

    fn col_header_for_node_mut(&mut self, i: NodeIndex) -> &mut ColHeader {
        self.col_header_mut(self.node(i).col)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColRef<'a> {
    matrix: &'a Matrix,
    index: ColIndex,
}

#[derive(Debug)]
pub struct ColRefMut<'a> {
    matrix: &'a mut Matrix,
    index: ColIndex,
}

#[derive(Debug, Clone, Copy)]
pub struct RowRef<'a> {
    matrix: &'a Matrix,
    index: RowIndex,
}

impl Matrix {
    /// Gets the number of columns in this matrix.
    pub fn num_cols(&self) -> usize {
        self.col_headers.len()
    }

    /// Gets the number of rows in this matrix.
    pub fn num_rows(&self) -> usize {
        self.row_headers.len()
    }

    /// Gets a reference to a column in this matrix.
    ///
    /// # Panics
    ///
    /// Panics if `idx` is out of bounds.
    pub fn col(&self, idx: usize) -> ColRef<'_> {
        assert!(idx < self.num_cols(), "column index out of bounds");
        ColRef {
            matrix: self,
            index: ColIndex(idx as u32),
        }
    }

    /// Gets a reference to a row in this matrix.
    ///
    /// # Panics
    ///
    /// Panics if `idx` is out of bounds.
    pub fn row(&self, idx: usize) -> RowRef<'_> {
        assert!(idx < self.num_rows(), "row index out of bounds");
        RowRef {
            matrix: self,
            index: RowIndex(idx as u32),
        }
    }
}

impl<'a> ColRef<'a> {
    /// Gets the index of this column.
    pub fn index(&self) -> usize {
        self.index.index()
    }

    /// Checks if this column has already been covered or not.
    ///
    /// True if <code>[self.cover_count()] == 0</code>.
    ///
    /// [self.cover_count()]: Self::cover_count()
    pub fn is_covered(&self) -> bool {
        self.cover_count() == 0
    }

    /// Checks if this column represents an optional constraint.
    pub fn is_optional(&self) -> bool {
        // Does this column header point to itself?
        let &Self { matrix, index } = self;
        let h_node_idx = matrix.col_header(index).node;
        let h_node = matrix.node(h_node_idx);

        // I'm *pretty* sure we should only have to check one direction, since
        // all required nodes should start pointing at their neighbours, and all
        // operations should only ever make them point to other neighbours down
        // the chain. But I am not 100% sure on what sorts of edge cases exist
        // in cases where there's only one or two nodes plus the root... so may
        // as well just check both? lol.
        h_node.left == h_node_idx && h_node.right == h_node_idx
    }

    /// Checks if this column represents a required constraint.
    pub fn is_required(&self) -> bool {
        !self.is_optional()
    }

    /// Gets this column's cover-count.
    pub fn cover_count(&self) -> usize {
        self.matrix.col_header(self.index).cover_count
    }

    /// Gets the number of rows which contain a node in this column.
    pub fn num_rows(&self) -> usize {
        self.matrix.col_header(self.index).num_rows
    }

    /// Returns an iterator over the indices of all rows in this column.
    pub fn iter_rows(&self) -> IterRows<'_> {
        let head = self.matrix.col_header(self.index).node;
        IterRows {
            matrix: self.matrix,
            head,
            curr: self.matrix.node(head).down,
        }
    }
}

/// An iterator over the indices of the rows contained in a particular column.
///
/// Created by the [`iter_rows`][ColRef::iter_rows] method on a [`ColRef`].
#[derive(Clone)]
pub struct IterRows<'a> {
    matrix: &'a Matrix,
    head: NodeIndex,
    curr: NodeIndex,
}

impl<'a> Iterator for IterRows<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        if self.curr == self.head {
            None
        } else {
            let node = self.matrix.node(self.curr);
            let item = node.row.index();
            self.curr = node.down;
            Some(item)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // We know exactly how many elements the iterator started with, but not how far it has been advanced.
        let max = self.matrix.col_header_for_node(self.curr).num_rows;
        (0, Some(max))
    }
}

impl<'a> DoubleEndedIterator for IterRows<'a> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.curr == self.head {
            None
        } else {
            // `head` starts on the actual header node. So we step backwards and *then* yield.
            // This technically makes "head" no longer actually be the "head node", but that's ok.
            self.head = self.matrix.node(self.head).up;
            Some(self.head.index())
        }
    }
}

impl<'a> RowRef<'a> {
    /// Gets the index of this row.
    pub fn index(&self) -> usize {
        self.index.index()
    }

    /// Gets an iterator over all the columns this row contains.
    pub fn iter_cols(&self) -> IterCols<'_> {
        // RowHeader::new_empty() sets `first_node` to `ROOT` if the row is empty.
        let first = self.matrix.row_header(self.index).first_node;
        let last = self.matrix.node(first).left;
        IterCols {
            matrix: self.matrix,
            curr: first,
            last,
        }
    }
}

/// An iterator over the columns referenced by a given row.
///
/// Created by the [`iter_cols`][RowRef::iter_cols] method on a [`RowRef`].
#[derive(Clone)]
pub struct IterCols<'a> {
    matrix: &'a Matrix,
    /// The index of the current node; the next one to be yielded. If set to [`NodeIndex::ROOT`], the iterator is empty.
    curr: NodeIndex,
    /// The index of the last node in the row.
    last: NodeIndex,
}

impl<'a> Iterator for IterCols<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        if self.curr == NodeIndex::ROOT {
            None
        } else {
            let item = self.curr.index();

            // If this is the last node, then instead of stepping forwards, set to ROOT to stop at the next iteration.
            // (we still want to yield this node, though).
            if self.curr == self.last {
                self.curr = NodeIndex::ROOT;
            } else {
                self.curr = self.matrix.node(self.curr).right;
            }

            Some(item)
        }
    }
}
