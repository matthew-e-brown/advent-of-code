use super::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum SearchStep {
    ColumnPicked(usize),
    RemovingRow(usize),
    RestoringRow(usize),
}

pub struct Search<'m, C = IncludeAll, R = IncludeAll, F = NoOp> {
    matrix: &'m mut Matrix,
    col_filter: C,
    row_filter: R,
    on_search_step: F,
}

/// Objects which can filter the rows and columns of a matrix before a search.
///
/// This trait is implemented for [`IncludeAll`] (the marker type for the default implementation) and for all
/// <code>[FnMut]\(usize) -> bool</code> closures.
pub trait MatrixFilter {
    fn include(&mut self, row: usize) -> bool;
}

/// Objects which can serve as an "event handler" for searches of a DLX [`Matrix`].
///
/// This trait is implemented for [`NoOp`] (the marker type for the default implementation) and for all
/// <code>[FnMut]\([SearchStep])</code> closures.
pub trait OnSearchStep {
    fn on_search_step(&mut self, step: SearchStep);
}


/// Empty type that serves as the default row and column [`MatrixFilter`] for a DLX [`Search`].
pub struct IncludeAll;

/// Empty type that serves as the default [`OnSearchStep`] callback for a DLX [`Search`].
pub struct NoOp;


impl MatrixFilter for IncludeAll {
    fn include(&mut self, _row: usize) -> bool {
        true
    }
}

impl OnSearchStep for NoOp {
    fn on_search_step(&mut self, _step: SearchStep) {
        /* Do nothing. */
    }
}

impl<F: FnMut(usize) -> bool> MatrixFilter for F {
    fn include(&mut self, row: usize) -> bool {
        (self)(row)
    }
}

impl<F: FnMut(SearchStep)> OnSearchStep for F {
    fn on_search_step(&mut self, step: SearchStep) {
        (self)(step)
    }
}

impl<'m> Search<'m> {
    pub(super) fn new(matrix: &'m mut Matrix) -> Self {
        Self {
            matrix,
            col_filter: IncludeAll,
            row_filter: IncludeAll,
            on_search_step: NoOp,
        }
    }
}

impl<'m, C, R, F> Search<'m, C, R, F> {
    pub fn filter_cols<NewC: MatrixFilter>(self, col_filter: NewC) -> Search<'m, NewC, R, F> {
        Search {
            matrix: self.matrix,
            col_filter,
            row_filter: self.row_filter,
            on_search_step: self.on_search_step,
        }
    }

    pub fn filter_rows<NewR: MatrixFilter>(self, row_filter: NewR) -> Search<'m, C, NewR, F> {
        Search {
            matrix: self.matrix,
            col_filter: self.col_filter,
            row_filter,
            on_search_step: self.on_search_step,
        }
    }

    pub fn on_search_step<NewF: OnSearchStep>(self, f: NewF) -> Search<'m, C, R, NewF> {
        Search {
            matrix: self.matrix,
            col_filter: self.col_filter,
            row_filter: self.row_filter,
            on_search_step: f,
        }
    }
}

impl<'m, C, R, F> Search<'m, C, R, F>
where
    C: MatrixFilter,
    R: MatrixFilter,
    F: OnSearchStep,
{
    /// Execute the search.
    pub fn execute(self) -> Option<Vec<usize>> {
        let Self {
            matrix,
            mut col_filter,
            mut row_filter,
            on_search_step,
        } = self;

        // First, run through all the columns and rows in the matrix and keep track of which ones we're removing; we
        // want to add them back once we're done so we're ready for the next search.
        let mut removed_cols = Vec::<ColIndex>::new();
        let mut removed_rows = Vec::<RowIndex>::new();

        for col_idx in (0..matrix.num_cols()).map(ColIndex::from_usize) {
            if col_filter.include(col_idx.to_usize()) || matrix.col_header(col_idx).cover_count == 0 {
                removed_cols.push(col_idx);
                todo!("remove column {col_idx:?}");
            }
        }

        for row_idx in (0..matrix.num_rows()).map(RowIndex::from_usize) {
            if row_filter.include(row_idx.to_usize()) {
                removed_rows.push(row_idx);
                todo!("remove row {row_idx:?}");
            }
        }

        let mut temp = Vec::<usize>::new();
        let solution = match matrix.do_search_recursive(&mut temp, on_search_step) {
            true => Some(temp),
            false => None,
        };

        // Before sending the result to the user, put the filtered rows and columns back into place.
        for row_idx in removed_rows.into_iter().rev() {
            todo!("restore row {row_idx:?}");
        }

        for col_idx in removed_cols.into_iter().rev() {
            todo!("restore column {col_idx:?}");
        }

        solution
    }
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

    fn do_search_recursive<F: OnSearchStep>(&mut self, curr_solution: &mut Vec<usize>, mut on_search_step: F) -> bool {
        todo!("re-implement search");
    }
}
