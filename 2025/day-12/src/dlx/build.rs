use std::borrow::Borrow;

use super::error::BuildError;
use super::*;

/// The first stage in building a DLX [`Matrix`]. Builds the list of columns in the matrix.
///
/// [TODO] Similar type-level docs as down below; consolidate docs from methods.
#[derive(Clone)]
pub struct HeaderBuilder {
    col_headers: Vec<ColHeader>,
    nodes: Vec<Node>,
    prev_required_idx: NodeIndex,
}

/// The second stage in building a DLX [`Matrix`]. Created by [`HeaderBuilder::finish_columns`].
///
/// # Adding rows
///
/// Rows are specified by listing the indices of the columns within which they contain a node. Columns are indexed in
/// the order they were originally inserted into the [`HeaderBuilder`]. If the same column index appears more than once
/// in the same row, all but the first instance is ignored.
///
/// There are several options for adding rows to the matrix:
///
/// * [`try_push_row`] and [`try_extend_rows`] are fallible. They return a `Result` in the event of an overflow.
/// * [`push_row`] and [`extend_rows`] do not return a result.
/// * [`row`] and [`rows`] are builder-style versions of `push_row` and `extend_rows` that take and return `self` to
///   allow for method chaining.
///
/// The `rows` (plural) methods accept a list of lists of column indices (a nested iterator of `usize`).
///
/// ## Overflows
///
/// Like columns, the current implementation indexes rows with [`u32`], and uses [`u32::MAX`] as a sentinel value. This
/// makes `u32::MAX - 1` the maximum allowed number of rows; an error will occur when attempting to push more than this
/// many rows. This number my change in the future.
///
/// Note however that the practical limit of rows is much lower. In addition to rows and columns, each **node** in the
/// DLX matrix is also indexed with a [`u32`] (and for nodes, `0` is used as a sentinel value for the root node). There
/// is one node for every row/column intersection. That is, the number of nodes will almost certainly overflow before
/// the number of rows.
///
/// [`try_push_row`]: Self::try_push_row
/// [`try_extend_rows`]: Self::try_extend_rows
/// [`push_row`]: Self::push_row
/// [`extend_rows`]: Self::extend_rows
/// [`row`]: Self::row
/// [`rows`]: Self::rows
#[derive(Clone)]
pub struct MatrixBuilder {
    col_headers: Box<[ColHeader]>,
    row_headers: Vec<RowHeader>,
    col_stack: Box<[NodeIndex]>,
    nodes: Vec<Node>,
}

impl Matrix {
    /// Creates a new [`HeaderBuilder`] to start constructing a [`Matrix`].
    pub fn builder() -> HeaderBuilder {
        HeaderBuilder::new()
    }

    /// Creates a new [`HeaderBuilder`] for a [`Matrix`], with enough capacity to hold `cap` initial columns.
    pub fn builder_with_capacity(cap: usize) -> HeaderBuilder {
        HeaderBuilder::with_capacity(cap)
    }
}

/// Specification for a column in a DLX [`Matrix`].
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
pub struct Column {
    /// The number of times this column may/must be "covered" before it is removed from consideration.
    pub count: usize,

    /// Whether or not this column represents an optional or a required constraint.
    pub optional: bool,
}

#[allow(dead_code)]
impl Column {
    /// Create a new required column specification.
    pub const fn required() -> Self {
        Column { count: 1, optional: false }
    }

    /// Create a new optional column specification.
    pub const fn optional() -> Self {
        Column { count: 1, optional: true }
    }

    /// Create a new column specification with the same `optional` flag as this one, but an updated `count`.
    pub const fn with_count(self, count: usize) -> Self {
        Column { count, ..self }
    }

    /// Create a new column specification with the same count as this one and its `optional` flag set to `false`.
    pub const fn to_required(self) -> Self {
        Column { optional: false, ..self }
    }

    /// Create a new column specification with the same count as this one and its `optional` flag set to `true`.
    pub const fn to_optional(self) -> Self {
        Column { optional: true, ..self }
    }

    /// Returns an iterator that repeats this criterion specification multiple times.
    pub fn repeat(self, n: usize) -> std::iter::RepeatN<Self> {
        std::iter::repeat_n(self, n)
    }
}

impl Default for Column {
    fn default() -> Self {
        Self::required().with_count(1)
    }
}

impl ColHeader {
    fn new(col_idx: ColIndex, node_idx: NodeIndex, count: usize) -> Self {
        ColHeader {
            index: col_idx,
            node: node_idx,
            count,
            num_rows: 0,
        }
    }
}

impl RowHeader {
    fn new(row_idx: RowIndex, first_node: NodeIndex) -> Self {
        RowHeader {
            index: row_idx,
            first_node,
            #[cfg(debug_assertions)]
            chosen: false,
        }
    }

    fn new_empty(index: RowIndex) -> Self {
        RowHeader {
            index,
            first_node: NodeIndex::ROOT,
            #[cfg(debug_assertions)]
            chosen: false,
        }
    }
}

impl HeaderBuilder {
    /// Creates a new [`HeaderBuilder`] containing a single root node.
    pub fn new() -> Self {
        Self {
            nodes: vec![Node {
                column: ColIndex::NONE,
                row: RowIndex::NONE,
                up: NodeIndex::ROOT,
                down: NodeIndex::ROOT,
                left: NodeIndex::ROOT,
                right: NodeIndex::ROOT,
            }],
            prev_required_idx: NodeIndex::ROOT,
            col_headers: Vec::new(),
        }
    }

    /// Creates a new [`HeaderBuilder`] containing a single root node, with enough capacity to hold `cap` additional
    /// columns.
    pub fn with_capacity(cap: usize) -> Self {
        let mut this = Self::new();
        this.reserve_columns(cap);
        this
    }

    /// Returns the number of columns currently in this builder.
    pub const fn num_columns(&self) -> usize {
        self.col_headers.len()
    }

    /// Reserves capacity for at least `additional` more columns.
    pub fn reserve_columns(&mut self, additional: usize) {
        self.col_headers.reserve(additional);
        self.nodes.reserve(additional);
    }

    /// Attempts to add a new column to the [`Matrix`] header, returning an error if the number of columns overflows.
    ///
    /// The current implementation indexes columns with [`u32`], and uses [`u32::MAX`] as a sentinel value. This makes
    /// `u32::MAX - 1` the maximum number of columns allowed. This may change in the future.
    pub fn try_push_column(&mut self, column: Column) -> Result<(), BuildError> {
        // Each step, we reach backwards to the last non-optional node and link it to the newest node.
        let row_idx = RowIndex::NONE;
        let col_idx = ColIndex::try_from_usize(self.col_headers.len()).ok_or(BuildError::col_limit())?;
        let node_idx = NodeIndex::try_from_usize(self.nodes.len()).unwrap(); // Cannot fail if `col_idx` succeeded

        // Create a node for an optional column first (i.e., it points to itself in al directions). Then, if it's
        // non-optional, update its left/right pointers.
        let mut node = Node {
            column: col_idx,
            row: row_idx,
            up: node_idx,
            down: node_idx,
            left: node_idx,
            right: node_idx,
        };

        if !column.optional {
            node.left = self.prev_required_idx;
            self.nodes[self.prev_required_idx.index()].right = node_idx;
            self.prev_required_idx = node_idx;
        }

        self.nodes.push(node);
        self.col_headers.push(ColHeader::new(col_idx, node_idx, column.count));

        Ok(())
    }

    /// Attempts to add multiple new columns to the [`Matrix`] header, returning an error if the number of columns
    /// overflows.
    ///
    /// The current implementation indexes columns with [`u32`], and uses [`u32::MAX`] as a sentinel value. This makes
    /// `u32::MAX - 1` the maximum number of columns allowed. This may change in the future.
    pub fn try_extend_columns(&mut self, columns: impl IntoIterator<Item = Column>) -> Result<(), BuildError> {
        let columns = columns.into_iter();
        let est_len = match columns.size_hint() {
            (_, Some(max)) => max,
            (min, None) => min,
        };

        self.reserve_columns(est_len);
        for column in columns {
            self.try_push_column(column)?;
        }

        Ok(())
    }

    /// Adds a new column to the [`Matrix`] header.
    ///
    /// See also [`extend_columns`][Self::extend_columns] to add multiple columns at once from an iterator.
    ///
    /// # Panics
    ///
    /// This function will panic if the number of columns exceeds the maximum allowed limit. The current implementation
    /// indexes columns with [`u32`], and uses [`u32::MAX`] as a sentinel value. This makes `u32::MAX - 1` the maximum
    /// number of columns allowed. This may change in the future.
    ///
    /// See [`try_push_column`][Self::try_push_column] for a version without panics.
    pub fn push_column(&mut self, column: Column) {
        match self.try_push_column(column) {
            Ok(()) => {},
            Err(err) => handle_overflow(err),
        }
    }

    /// Adds multiple new columns to the [`Matrix`] header.
    ///
    /// See also [`push_column`][Self::push_column] to add a single new column.
    ///
    /// # Panics
    ///
    /// This function will panic if the number of columns exceeds the maximum allowed limit. The current implementation
    /// indexes columns with [`u32`], and uses [`u32::MAX`] as a sentinel value. This makes `u32::MAX - 1` the maximum
    /// number of columns allowed. This may change in the future.
    ///
    /// See [`try_extend_columns`][Self::try_extend_columns] for a version without panics.
    pub fn extend_columns(&mut self, columns: impl IntoIterator<Item = Column>) {
        match self.try_extend_columns(columns) {
            Ok(()) => {},
            Err(err) => handle_overflow(err),
        }
    }

    /// Add a new column to the [`Matrix`] header.
    ///
    /// This is a builder-style version of [`Self::push_column`]. See there for details about panics.
    pub fn column(mut self, column: Column) -> Self {
        self.push_column(column);
        self
    }

    /// Add multiple new columns to the [`Matrix`] header.
    ///
    /// This is a builder-style version of [`Self::extend_columns`]. See there for details about panics.
    pub fn columns(mut self, columns: impl IntoIterator<Item = Column>) -> Self {
        self.extend_columns(columns);
        self
    }

    /// Finish adding columns to the [`Matrix`] header and move on to adding rows.
    pub fn finish_columns(self) -> MatrixBuilder {
        let Self {
            mut nodes,
            col_headers,
            prev_required_idx,
        } = self;

        // To finish up, connect the end of the chain of headers back to the start:
        nodes[prev_required_idx.index()].right = NodeIndex::ROOT;
        nodes[0].left = prev_required_idx; // 0 = root node

        // To add rows, the MatrixBuilder maintains a list of which node was the most recently pushed for any given
        // column. Initially, this is simply the list of column header nodes: AKA, all the nodes we just pushed, but
        // excluding the root (from 1 to n).
        let col_stack = (0..col_headers.len())
            .into_iter()
            .map(|i| NodeIndex(i as u32 + 1))
            .collect::<Box<[NodeIndex]>>();

        MatrixBuilder {
            col_headers: col_headers.into_boxed_slice(),
            row_headers: Vec::with_capacity(8),
            col_stack,
            nodes,
        }
    }
}

impl MatrixBuilder {
    /// Returns the number of columns in this builder.
    pub const fn num_columns(&self) -> usize {
        self.col_headers.len()
    }

    /// Returns the number of rows currently in this builder.
    pub const fn num_rows(&self) -> usize {
        self.row_headers.len()
    }

    /// Reserves capacity for at least `additional` more row **headers.**
    ///
    /// This method is called automatically by methods of this builder that insert multiple rows at once.
    ///
    /// Note that this method does **not** reserve any capacity for the nodes that actually make up rows; there is
    /// simply no good way to estimate how many nodes will be in each upcoming row. When this number is known, see
    /// [`reserve_nodes`].
    ///
    /// [`reserve_nodes`]: Self::reserve_nodes
    pub fn reserve_rows(&mut self, additional: usize) {
        self.row_headers.reserve(additional);
    }

    /// Reserves capacity for at least `additional` more nodes.
    ///
    /// This method is not called automatically by the builder, since there is no reliable way to estimate the number of
    /// incoming nodes based on the number of incoming rows. This method is useful for cases where the number of nodes
    /// per upcoming row is known in advance.
    pub fn reserve_nodes(&mut self, additional: usize) {
        self.nodes.reserve(additional);
    }

    /// Attempts to add a new row to the [`Matrix`], returning an error of an overflow occurs.
    ///
    /// See the [type-level documentation][MatrixBuilder] for information about overflows.
    ///
    /// # Panics
    ///
    /// This function will panic if one of the specified column indices is out of bounds (greater than
    /// [`Self::num_columns`]).
    pub fn try_push_row<R: Row>(&mut self, row: R) -> Result<(), BuildError> {
        let new_row_idx = RowIndex::try_from_usize(self.row_headers.len()).ok_or(BuildError::row_limit())?;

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
        for col_idx in row.column_indices() {
            last_in_row = Some(self.try_push_row_node(new_row_idx, col_idx, last_in_row)?);
            first_in_row = first_in_row.or(last_in_row);
        }

        // If we inserted at least one node, then the last node of the row needs to now point back around to the first
        // node, and it needs to point left to the last one.
        if let Some((first, last)) = first_in_row.zip(last_in_row) {
            self.nodes[last.index()].right = first;
            self.nodes[first.index()].left = last;
            self.row_headers.push(RowHeader::new(new_row_idx, first));
        } else {
            self.row_headers.push(RowHeader::new_empty(new_row_idx));
        }

        Ok(())
    }

    /// Non-generic implementation details of [`Self::try_push_row`].
    ///
    /// Returns the `NodeIndex` of the newest node, or an error if an overflow occurs.
    fn try_push_row_node(
        &mut self,
        row_idx: RowIndex,
        col_idx: usize,
        prev_in_row: Option<NodeIndex>,
    ) -> Result<NodeIndex, BuildError> {
        // Check what the most recent node at the bottom of this column was.
        let Some(&prev_in_col) = self.col_stack.get(col_idx) else {
            let n = self.num_columns();
            panic!("matrix row specified a column index out of bounds (index was {col_idx} for {n} columns)");
        };

        // Does the most recent node in this column already belong to this newest row? If so, a previous iteration of
        // the loop added it; this index is a duplicate.
        if self.nodes[prev_in_col.index()].row == row_idx {
            // This can only happen if at least one other node has been pushed to the row, so it's safe to unwrap here.
            return Ok(prev_in_row.unwrap());
        }

        let col_head = &mut self.col_headers[col_idx]; // Bounds of `col_idx` were checked above on `col_stack`
        let this_node_idx = NodeIndex::try_from_usize(self.nodes.len()).ok_or(BuildError::node_limit())?;

        // Is there at least one other node in this row yet? If so, reach over and update their `right` to point to us.
        // Then, we point left to them. Otherwise, we simply point left at ourselves (since we're the first, and
        // currently only, node, and want to wrap around the left edge).
        let left_node_idx = match prev_in_row {
            Some(prev_idx) => {
                self.nodes[prev_idx.index()].right = this_node_idx;
                prev_idx
            },
            None => this_node_idx,
        };

        self.nodes.push(Node {
            column: ColIndex(col_idx as u32), // Known to be in-bounds of u32 from our checks above
            row: row_idx,
            up: prev_in_col,
            down: col_head.node, // Wrap around back up to top of column
            left: left_node_idx,
            right: this_node_idx, // Point back to ourselves. This'll be fixed by subsequent loop steps.
        });

        col_head.num_rows += 1;

        self.nodes[prev_in_col.index()].down = this_node_idx;
        self.col_stack[col_idx] = this_node_idx;

        Ok(this_node_idx)
    }

    /// Adds a new row to the [`Matrix`].
    ///
    /// # Panics
    ///
    /// This function will panic if any of the specified column indices are out of bounds (greater than
    /// [`Self::num_columns`]) or if the number of rows/nodes grows beyond the maximum allowed value. Refer to [the
    /// type-level documentation][MatrixBuilder] for more information about overflows.
    pub fn push_row<R: Row>(&mut self, row: R) {
        match self.try_push_row(row) {
            Ok(()) => {},
            Err(err) => handle_overflow(err),
        }
    }

    /// Attempts to add multiple new rows to the [`Matrix`], returning an error if overflow occurs.
    ///
    /// See the [type-level documentation][MatrixBuilder] for information about overflows.
    ///
    /// # Panics
    ///
    /// This function will panic if any of the specified column indices in any of the rows are out of bounds (greater
    /// than [`Self::num_columns`]).
    pub fn try_extend_rows<R: Row>(&mut self, rows: impl IntoIterator<Item = R>) -> Result<(), BuildError> {
        let rows = rows.into_iter();
        let est_len = match rows.size_hint() {
            (_, Some(max)) => max,
            (min, None) => min,
        };

        self.reserve_rows(est_len);
        for row in rows {
            self.try_push_row(row)?;
        }

        Ok(())
    }

    /// Adds multiple new rows to the [`Matrix`].
    ///
    /// # Panics
    ///
    /// This function will panic if any of the specified column indices in any of the rows are out of bounds (greater
    /// than [`Self::num_columns`]), or if the number of rows/nodes grows beyond the maximum allowed value. Refer to
    /// [the type-level documentation][MatrixBuilder] for more information about overflows.
    pub fn extend_rows<R: Row>(&mut self, rows: impl IntoIterator<Item = R>) {
        match self.try_extend_rows(rows) {
            Ok(()) => {},
            Err(err) => handle_overflow(err),
        }
    }

    /// Add a new row to the [`Matrix`].
    ///
    /// This is a builder-style version of [`Self::push_row`]. See there for details about panics.
    pub fn row<R: Row>(mut self, row: R) -> Self {
        self.push_row(row);
        self
    }

    /// Add multiple new rows to the [`Matrix`].
    ///
    /// This is a builder-style version of [`Self::extend_rows`]. See there for details about panics.
    pub fn rows<R: Row>(mut self, rows: impl IntoIterator<Item = R>) -> Self {
        self.extend_rows(rows);
        self
    }

    /// Finish adding rows to and build the final [`Matrix`].
    pub fn build(self) -> Matrix {
        let Self {
            col_headers,
            row_headers,
            col_stack,
            mut nodes,
        } = self;

        // Once all rows have been placed, the last step is to loop down the column headers one last time and connect
        // them up to the things at the bottom of each column.
        for node_idx in col_stack {
            let node = &mut nodes[node_idx.index()];
            let head_idx = col_headers[node.column.index()].node;
            node.down = head_idx;
            nodes[head_idx.index()].up = node_idx;
        }

        Matrix {
            col_headers,
            row_headers: row_headers.into_boxed_slice(),
            nodes: nodes.into_boxed_slice(),
        }
    }
}

/// Common place to write down the panic messages for matrix overflow errors.
#[inline(always)]
fn handle_overflow(err: BuildError) -> ! {
    match err.kind() {
        super::error::BuildErrorKind::RowLimit => panic!("number of rows exceeded maximum allowed value"),
        super::error::BuildErrorKind::ColLimit => panic!("number of columns exceeded maximum allowed value"),
        super::error::BuildErrorKind::NodeLimit => panic!("number of nodes exceeded maximum allowed value"),
    }
}


/// Items that can specify a row in a DLX [`Matrix`].
///
/// This trait is automatically implemented for any iterator over `usize` or `&usize` (or anything else that implements
/// [`Borrow<usize>`]).
/* [TODO]: Rename to DLXRow? RowSpec? */
/* [TODO]: Could we make a trait abstracts "one row or multiple rows" and replace both `add_row` and `add_rows`? */
pub trait Row {
    /// Gets an iterator over the indices this row specifies.
    fn column_indices(self) -> impl Iterator<Item = usize>;
}

impl<I, T> Row for I
where
    I: IntoIterator<Item = T>,
    T: Borrow<usize>,
{
    fn column_indices(self) -> impl Iterator<Item = usize> {
        self.into_iter().map(|x| *x.borrow())
    }
}
