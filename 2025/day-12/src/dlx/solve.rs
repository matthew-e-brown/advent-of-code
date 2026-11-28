use super::*;

// [TODO] What do we need to be able to make this good?
//
// - Would like a way to configure column cover-counts outside of a search
//   - Either with ColRefMut or just with a .set_cover_count(col, count)
// - Before *any* search, we need to do a preliminary scan over the column headers and cover anything with a count of 0.
//   - This is because it is possible for the user to create columns with a count of zero, and, if we allow them to
//     update the column counts externally, they could change them to zero.
//   - The fact that a freshly made matrix can still have columns set to zero is why it makes sense to do it before any
//     search, not just after updating counts.
// - It would also make sense to provide a way to exclude rows from a search, too.
//   - Since rows don't have a notion of a "count", it doesn't really make sense to have a `set_row_counts` function
//     like it would a `set_col_counts()`.
//   - In that case, I feel like having a `Search::exclude_row()` method makes sense?
//   - The lack of symmetry between removing rows and removing columns kinda bothers me. Maybe it makes sense to lean
//     into the fact that they represent different things.
// - Oh yeah, also need some way to track the search as it happens. Since I eventually wanna render it.

impl Matrix {
    pub fn search(&mut self) -> Option<Vec<usize>> {
        // First, do a preliminary scan and find all columns whose counts are zero. They need to be removed.
        // All columns start uncovered, and we restore them afterwards.

        let mut removed_cols = Vec::new();
        for i in 0..self.num_cols() {
            if self.col(i).cover_count() == 0 {
                let idx = ColIndex::try_from_usize(i).unwrap(); // i < num_cols() < ColIndex::MAX
                self.remove_column(idx);
                removed_cols.push(idx);
            }
        }

        let mut solution = Vec::new();
        let result = if self.search_recursive(&mut solution) {
            Some(solution)
        } else {
            None
        };

        for idx in removed_cols.into_iter().rev() {
            self.restore_column(idx);
        }

        result
    }

    /* pub fn prepared_search<F>(&mut self, mut f: F) -> Option<Vec<usize>>
    where
        F: FnMut(usize) -> usize,
    {
        let mut covered_columns = Vec::new();
        for i in 0..self.col_headers.len() {
            let header = &mut self.col_headers[i];
            header.cover_count = f(i);
            if header.cover_count == 0 {
                let index = header.index;
                self.remove_column(index);
                covered_columns.push(index);
            }
        }

        let mut solution = Vec::new();
        let solution = if self.search_recursive(&mut solution) {
            Some(solution)
        } else {
            None
        };

        // Uncover all the columns we covered, but in the other direction:
        for index in covered_columns.into_iter().rev() {
            self.restore_column(index);
        }

        solution
    }

    pub fn set_column_counts<F>(&mut self, mut f: F)
    where
        F: FnMut(usize) -> usize,
    {
        for i in 0..self.col_headers.len() {
            let col_idx = ColIndex::try_from_usize(i).unwrap(); // col_headers.len() <= ColIndex::MAX

            let old_count = self.col_headers[i].cover_count;
            let new_count = f(i);

            match (old_count == 0, new_count == 0) {
                // The count wasn't zero, but is now: column should be covered.
                (false, true) => {
                    self.remove_column(col_idx);
                },
                // The count was zero, but is no longer: column should be un-covered.
                (true, false) => {
                    self.restore_column(col_idx);
                },
                _ => {},
            }

            self.col_headers[i].cover_count = new_count;
        }
    } */
}

enum PickResult {
    Next(ColIndex),
    SearchSuccess,
    SearchFailure,
}

impl Matrix {
    /// Removes the given node from its row by modifying its left/right siblings to point to one another.
    fn remove_left_right(&mut self, index: NodeIndex) {
        let left = self.node(index).left;
        let right = self.node(index).right;
        self.node_mut(right).left = left;
        self.node_mut(left).right = right;
    }

    /// Removes the given node from its column by modifying its up/down siblings to point to one another.
    fn remove_up_down(&mut self, index: NodeIndex) {
        let u = self.node(index).up;
        let d = self.node(index).down;
        self.node_mut(d).up = u;
        self.node_mut(u).down = d;
    }

    /// Restores the given node to its row list by modifying its left/right siblings to once again point to it.
    fn restore_left_right(&mut self, index: NodeIndex) {
        let l = self.node(index).left;
        let r = self.node(index).right;
        self.node_mut(r).left = index;
        self.node_mut(l).right = index;
    }

    /// Restores the given node to its column list by modifying its up/down siblings to once again point to it.
    fn restore_up_down(&mut self, index: NodeIndex) {
        let u = self.node(index).up;
        let d = self.node(index).down;
        self.node_mut(d).up = index;
        self.node_mut(u).down = index;
    }

    /// Finds the column with the smallest _branching factor_ to cover next.
    fn pick_next_column(&self) -> PickResult {
        // Look for the column with the smallest branching factor.
        let mut min = None;
        let mut idx = self.root().right;

        while idx != NodeIndex::ROOT {
            let col_index = self.node(idx).col;
            let col_header = self.col_header(col_index);

            // If there are any columns that need to be covered some `n` more times, but which do not actually have `n`
            // more rows to choose from, then this entire branch of the search is invalid, and can be pruned.
            if col_header.cover_count > col_header.num_rows {
                return PickResult::SearchFailure;
            }

            let branch_factor = col_header.cover_count * col_header.num_rows;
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

    // Returns `true` if this branch of the recursive search process identified a solution. Returns `false` if no
    // solution could be found before running out of valid rows.
    fn search_recursive(&mut self, solution: &mut Vec<usize>) -> bool {
        // 1. Find the next column we wish to attempt to cover.
        let col: ColIndex = match self.pick_next_column() {
            PickResult::Next(col) => col,
            PickResult::SearchSuccess => return true,
            PickResult::SearchFailure => return false,
        };

        // 2. Start picking rows for this column.
        let col_head_idx: NodeIndex = self.col_header(col).node;
        let mut r: NodeIndex = self.node(col_head_idx).down;
        while r != col_head_idx {
            solution.push(self.node(r).row.index());

            // 3. Remove this row from all its columns. They can no longer see the row. That includes the column we
            //    started in. This also covers the row.
            self.remove_row(r);

            // 4. Now that we've removed our chosen row, see if there is a solution:
            let solution_found = self.search_recursive(solution);

            // 5. Now re-add this row to the matrix for the next iteration (even if we found a solution, since the
            //    matrix itself should be re-usable over multiple searches).
            self.restore_row(r);

            if solution_found {
                return true;
            }

            // Try the next row:
            solution.pop();
            r = self.node(r).down;
        }

        false
    }

    fn remove_row(&mut self, r: NodeIndex) {
        #[cfg(debug_assertions)]
        self.row_header_mut(self.node(r).row).choose_assert();

        let mut j = r;
        loop {
            self.remove_up_down(j);

            let header = self.col_header_for_node_mut(j);
            header.num_rows -= 1;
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
                self.col_header_for_node_mut(j).num_rows -= 1;
                j = self.node(j).right;
            }
            r = self.node(r).down;
        }
    }

    fn restore_row(&mut self, r: NodeIndex) {
        #[cfg(debug_assertions)]
        self.row_header_mut(self.node(r).row).unchoose_assert();

        let mut j = r;
        loop {
            let header = self.col_header_for_node_mut(j);
            header.num_rows += 1;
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
                self.col_header_for_node_mut(j).num_rows += 1;
                j = self.node(j).left;
            }
            r = self.node(r).up;
        }

        self.restore_left_right(head);
    }
}

/* impl Matrix {
    fn for_each_mut_inclusive<D: Direction>(&mut self, start: NodeIndex, mut func: impl FnMut(&mut Self, NodeIndex)) {
        let mut index = start;
        loop {
            (func)(self, index);
            index = D::next(self, index);
            if index == start {
                break;
            }
        }
    }

    fn for_each_mut_exclusive<D: Direction>(&mut self, start: NodeIndex, mut func: impl FnMut(&mut Self, NodeIndex)) {
        let mut index = D::next(self, start);
        while index != start {
            (func)(self, index);
            index = D::next(self, index);
        }
    }
}

trait Direction {
    fn next(matrix: &Matrix, index: NodeIndex) -> NodeIndex;
}

struct Up;
struct Down;
struct Left;
struct Right;

impl Direction for Up {
    fn next(matrix: &Matrix, index: NodeIndex) -> NodeIndex {
        matrix.node(index).up
    }
}

impl Direction for Down {
    fn next(matrix: &Matrix, index: NodeIndex) -> NodeIndex {
        matrix.node(index).down
    }
}

impl Direction for Left {
    fn next(matrix: &Matrix, index: NodeIndex) -> NodeIndex {
        matrix.node(index).left
    }
}

impl Direction for Right {
    fn next(matrix: &Matrix, index: NodeIndex) -> NodeIndex {
        matrix.node(index).right
    }
}

fn search_recursive(this: &mut Matrix, solution: &mut Vec<usize>) -> bool {
    // 1. Find the next column we wish to attempt to cover.
    let col: ColIndex = match this.select_next_column() {
        ColumnResult::Next(col) => col,
        ColumnResult::SearchSuccess => return true,
        ColumnResult::SearchFailure => return false,
    };

    let mut solved = false;

    // 2. Start picking rows for this column.
    let head = this.col_header(col).node;
    this.for_each_mut_exclusive::<Down>(head, |this, col_node| {
        solution.push(this.node(col_node).row.index());

        // 3. We are choosing the row with node `r` in it. This means removing this row's other nodes from all other
        //    columns' lists.
        this.for_each_mut_inclusive::<Right>(col_node, |this, row_node| {
            this.remove_up_down(row_node);

            let header = this.col_header_for_node_mut(row_node);
            header.num_rows -= 1;
            header.cover_count -= 1;
            if header.cover_count == 0 {
                // This column just got covered for the last time! Yippee!

                // It gets removed from the header list.
                let head = header.node;
                this.remove_left_right(head);

                // - This means that all rows which contain this column are no longer eligible for selection.
                // - So, we need to loop down the column and find all the other rows, then remove all of their cells
                //   from all of their columns.
                this.for_each_mut_exclusive::<Down>(row_node, |this, other_col_node| {
                    this.for_each_mut_exclusive::<Right>(other_col_node, |this, node| {
                        this.remove_up_down(node);
                        this.col_header_for_node_mut(node).num_rows -= 1;
                    });
                });
            }
        });

        // 4. Now search recursively:
        solved = search_recursive(this, solution);

        // 5. Restore the matrix to how we found it:
        this.for_each_mut_inclusive::<Left>(col_node, |this, row_node| {
            // 5.1. Put the row back
            let header = this.col_header_for_node_mut(row_node);
            header.num_rows += 1;
            header.cover_count += 1;
            if header.cover_count == 1 {
                this.for_each_mut_exclusive::<Up>(row_node, |this, other_col_node| {
                    this.for_each_mut_exclusive::<Left>(other_col_node, |this, node| {
                        this.restore_up_down(node);
                        this.col_header_for_node_mut(node).num_rows += 1;
                    });
                });
            }
        });
    });

    false
} */
