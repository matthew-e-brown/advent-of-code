//! [TODO] Bring over the public-facing part of the builder API (since it's nice for tests, and can now be implemented
//! as a simple thin API-layer over the regular push/extend methods) then fully replace the old dlx module. We're now
//! back to where we left off but with a fresh set of eyes.
//!
//! [TODO] Then, I think our next bet is to use that new SearchCallback and bring in a TUI visualizer with CrossTerm or
//! something. I need to be able to see what's going on.

use super::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum SearchStep {
    ColumnPicked(usize),
    ColumnFailed(usize),
    RowSelected(usize),
    RowDeselected(usize),
}

pub struct Search<'m, C = NoFilter, R = NoFilter, F = NoCallback> {
    matrix: &'m mut Matrix,
    col_filter: C,
    row_filter: R,
    search_callback: F,
}

// -------------------------------------------------------------------------------------------------
// MARK: `Search` traits
// -------------------------------------------------------------------------------------------------

/// Sealed traits to prevent implementations of the [`MatrixFilter`] and [`SearchCallback`] traits outside of this
/// module.
///
/// We need two traits instead of one `private::Sealed` trait because trying to implement a single `Sealed` trait on
/// both `FnMut(usize) -> bool` and `FnMut(SearchStep)` results in an overlapping-impl error: both are treated as the
/// lone `FnMut` trait (despite the fact that `FnMut` is actually parameterized as `FnMut<Args>`; surely they should be
/// separate? Maybe that's a job for the next generation of the trait solver...).
mod sealed {
    pub trait Filter {}
    pub trait Callback {}
}

/// Marker trait that can filter the rows and columns of a matrix before a search.
///
/// This trait is implemented for [`NoFilter`] (the marker type for the default implementation) and for all
/// <code>[FnMut]\(usize) -> bool</code> closures.
pub trait MatrixFilter {
    fn include(&mut self, index: usize) -> bool;
}

impl<F: FnMut(usize) -> bool> sealed::Filter for F {}
impl<F: FnMut(usize) -> bool> MatrixFilter for F {
    fn include(&mut self, index: usize) -> bool {
        (self)(index)
    }
}

/// Empty marker type that serves as the default row and column [`MatrixFilter`] for a DLX [`Search`].
pub struct NoFilter;

impl sealed::Filter for NoFilter {}
impl MatrixFilter for NoFilter {
    fn include(&mut self, _index: usize) -> bool {
        true
    }
}

/// Callback for events during searches of a DLX [`Matrix`].
///
/// This trait is implemented for [`NoCallback`] (the marker type for the default implementation) and for all
/// <code>[FnMut]\([SearchStep])</code> closures.
pub trait SearchCallback: sealed::Callback {
    fn call(&mut self, step: SearchStep);
}

impl<F: FnMut(SearchStep)> sealed::Callback for F {}
impl<F: FnMut(SearchStep)> SearchCallback for F {
    fn call(&mut self, step: SearchStep) {
        (self)(step)
    }
}

/// Empty marker type that serves as the default [`SearchCallback`] callback for a DLX [`Search`].
pub struct NoCallback;

impl sealed::Callback for NoCallback {}
impl SearchCallback for NoCallback {
    fn call(&mut self, _step: SearchStep) {
        /* Do nothing. */
    }
}

// -------------------------------------------------------------------------------------------------
// MARK: `Search` methods
// -------------------------------------------------------------------------------------------------

impl<'m> Search<'m> {
    /// Constructs a new search over the given matrix.
    ///
    /// Use [`filter_cols`], [`filter_rows`], and [`search_callback`] to configure the search, and [`execute`] to run
    /// it.
    ///
    /// [`filter_cols`]: Self::filter_cols
    /// [`filter_rows`]: Self::filter_rows
    /// [`search_callback`]: Self::search_callback
    /// [`execute`]: Self::execute
    pub fn new(matrix: &'m mut Matrix) -> Self {
        Self {
            matrix,
            col_filter: NoFilter,
            row_filter: NoFilter,
            search_callback: NoCallback,
        }
    }
}

impl<'m, C, R, F> Search<'m, C, R, F> {
    pub fn filter_cols<NewC: MatrixFilter>(self, col_filter: NewC) -> Search<'m, NewC, R, F> {
        Search {
            matrix: self.matrix,
            col_filter,
            row_filter: self.row_filter,
            search_callback: self.search_callback,
        }
    }

    pub fn filter_rows<NewR: MatrixFilter>(self, row_filter: NewR) -> Search<'m, C, NewR, F> {
        Search {
            matrix: self.matrix,
            col_filter: self.col_filter,
            row_filter,
            search_callback: self.search_callback,
        }
    }

    pub fn search_callback<NewF: SearchCallback>(self, cb: NewF) -> Search<'m, C, R, NewF> {
        Search {
            matrix: self.matrix,
            col_filter: self.col_filter,
            row_filter: self.row_filter,
            search_callback: cb,
        }
    }
}

// ------------------------------------------------------------------------------------------------
// MARK: Search impl
// ------------------------------------------------------------------------------------------------

impl<'m, C, R, F> Search<'m, C, R, F>
where
    C: MatrixFilter,
    R: MatrixFilter,
    F: SearchCallback,
{
    /// Executes the search.
    pub fn execute(self) -> Option<Vec<usize>> {
        let Self {
            matrix,
            mut col_filter,
            mut row_filter,
            mut search_callback,
        } = self;

        // First, run through all the columns and rows in the matrix and keep track of which ones we're removing; we
        // want to add them back once we're done so we're ready for the next search.
        let mut removed_cols = Vec::<ColIndex>::new();
        let mut removed_rows = Vec::<RowIndex>::new();

        for col_idx in (0..matrix.num_cols()).map(ColIndex::from_usize) {
            if !col_filter.include(col_idx.to_usize()) || matrix.col_header(col_idx).cover_count == 0 {
                removed_cols.push(col_idx);
                matrix.remove_column(col_idx);
            }
        }

        for row_idx in (0..matrix.num_rows()).map(RowIndex::from_usize) {
            if !row_filter.include(row_idx.to_usize()) {
                removed_rows.push(row_idx);
                todo!("remove row {row_idx:?}");
            }
        }

        let mut temp = Vec::<usize>::new();
        let solution = match matrix.do_search_recursive(&mut temp, &mut search_callback) {
            true => Some(temp),
            false => None,
        };

        // Before sending the result to the user, put the filtered rows and columns back into place.
        for row_idx in removed_rows.into_iter().rev() {
            todo!("restore row {row_idx:?}");
        }

        for col_idx in removed_cols.into_iter().rev() {
            matrix.restore_column(col_idx);
        }

        solution
    }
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

    fn do_search_recursive<F: SearchCallback>(
        &mut self,
        current_solution: &mut Vec<usize>,
        search_callback: &mut F,
    ) -> bool {
        // 1. Find the next column we wish to attempt to cover.
        let col: ColIndex = match self.pick_next_column() {
            PickResult::Next(col) => col,
            PickResult::SearchSuccess => return true,
            PickResult::SearchFailure => return false,
        };

        search_callback.call(SearchStep::ColumnPicked(col.to_usize()));

        // 2. Start picking rows for this column.
        let col_head_idx: NodeIndex = self.col_header(col).node;
        let mut r = self.node(col_head_idx).down;
        while r != col_head_idx {
            let row_idx = self.node(r).row.to_usize();
            current_solution.push(row_idx);
            search_callback.call(SearchStep::RowSelected(row_idx));

            // 3. Remove this row from all its columns. They can no longer see the row. This includes the column we
            //    started in.
            self.remove_row(r);

            // 4. Now that we've removed our chosen row, see if there's a solution:
            let solution_found = self.do_search_recursive(current_solution, search_callback);

            // 5. Now re-add this row to the matrix for the next iteration (even if we found a solution, since the
            //    matrix itself should be re-usable over multiple searches).
            self.restore_row(r);

            if solution_found {
                return true;
            }

            // Try the next row:
            search_callback.call(SearchStep::RowDeselected(row_idx));
            current_solution.pop();
            r = self.node(r).down;
        }

        search_callback.call(SearchStep::ColumnFailed(col.to_usize()));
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
