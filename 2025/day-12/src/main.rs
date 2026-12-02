mod dlx;
mod input;

use std::collections::VecDeque;
use std::ops::AddAssign;
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

use self::dlx::{Matrix, NewColumn};
use self::input::{PresentShape, Region, Transform};

/// Generates an iterator over all (x, y) positions inside of a grid of size (w, h).
fn all_positions(w: usize, h: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)))
}

fn main() {
    let input = aoc_utils::puzzle_input();
    let (shapes, regions) = input::parse_input(input).unwrap();

    // First, start with a simple preliminary check: what's the total surface area of all required presents? Any region
    // whose area is smaller than that amount won't be able to fit them all, period; so we don't need to do anything
    // fancy.
    let mut possible_regions = VecDeque::new();

    for (i, region) in regions.into_iter().enumerate() {
        let counts = region.counts().iter().copied().enumerate();
        let need = counts.fold(0, |total, (i, n)| total + shapes[i].surface_area() * n);
        let have = region.width() * region.height();
        if have < need {
            if aoc_utils::verbosity() > 1 {
                println!("Region {i} failed preliminary area check: {region}");
            }
        } else {
            possible_regions.push_back((i, region));
        }
    }

    let job_queue = Mutex::new(possible_regions);
    let (sender, receiver) = mpsc::channel::<(usize, usize, TempStats)>();
    let num_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(8) - 1;

    std::thread::scope(|scope| {
        let start_time = Instant::now();

        for thread_id in 0..num_threads {
            let shapes = &shapes;
            let sender = sender.clone();
            let job_queue = &job_queue;
            scope.spawn(move || {
                loop {
                    // Try and pull the next job off the queue
                    let Some((i, region)) = job_queue.lock().expect("mutex poisoned").pop_front() else {
                        break;
                    };

                    // Build the matrix and send the stats:
                    let (matrix, _, duration) = build_matrix(&region, shapes);
                    let stats = TempStats::new(&matrix, duration);
                    sender.send((thread_id, i, stats)).expect("channel hung up");
                }
            });
        }

        // Drop the last non-cloned sender to make sure the channel hangs up correctly when the last worker is done.
        drop(sender);

        // No, this table was not vibe-coded.
        // Yes, it was entirely hand-made by copy-pasting symbols from multiple websites.
        // Yes, this table is completely temporary and will go away in the next commit.
        // Yes, I am insane.
        println!("╔════════╤════════╤═════════════╤═════════════╤═══════════════╤════════════════╗");
        println!("║ Thread │ Region │ Columns     │ Rows        │ Nodes         │ Time to build  ║");
        println!("╟────────┼────────┼─────────────┼─────────────┼───────────────┼────────────────╢");

        let mut total_stats = TempStats::default();

        while let Ok((thread_id, region, stats @ TempStats { cols, rows, nodes, duration })) = receiver.recv() {
            println!("║ {thread_id:>6} │ {region:>6} │ {cols:>11} │ {rows:>11} │ {nodes:>13} │ {duration:>14.2?} ║");
            total_stats += stats;
        }

        {
            let TempStats { cols, rows, nodes, duration } = total_stats;
            let walltime = start_time.elapsed();
            println!("╟────────┴────────┴─────────────┴─────────────┴───────────────┼────────────────╢");
            println!("║                                              Total columns: │ {cols:>14} ║");
            println!("║                                                 Total rows: │ {rows:>14} ║");
            println!("║                                                Total nodes: │ {nodes:>14} ║");
            println!("║                                             Total CPU Time: │ {duration:>14.2?} ║");
            println!("║                                                  Wall Time: │ {walltime:>14.2?} ║");
            println!("╚═════════════════════════════════════════════════════════════╧════════════════╝");
        }
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RowLabel {
    index: usize,
    position: (usize, usize),
    transform: Transform,
}

fn build_matrix(region: &Region, shapes: &[PresentShape]) -> (Matrix, Vec<RowLabel>, std::time::Duration) {
    let start_time = Instant::now();

    let mut row_labels = Vec::<RowLabel>::new();

    /*
     * I did some testing with hardcoded initial capacities to see how much pre-allocating space affects construction
     * time. Answer: A LOT!
     *
     * With only column headers preallocated, construction time is ~2s on average. With nothing preallocated, it's about
     * ~2.2s. Pre-allocating to the maximum size seen in our test data (103776 rows, 674544 internal nodes) brings the
     * overall construction time all the way down to ~1s! Twice as fast! So it's definitely worth figuring out the math
     * for the number of rows.
     *
     * Additionally, throwing a `shrink_to_fit()` at the end does not appear to noticeably increase overall construction
     * time by much of anything. So even if our math is a little bit off and it does not correctly account for
     * odd-shaped presents that poke off the sides in odd ways, anything we miss at the end should go away without
     * consequence.
     */

    // For columns, we have:
    // - One required column for each of the present shapes, each with a cover-count from that specific region.
    // - One optional column, with a cover-count of 1, for each tile in the region.
    let num_cols = shapes.len() + region.width() * region.height();

    // For rows, we have:
    // - [TODO] Too tired to re-do/re-remember this derivation right now.
    let num_rows = /* TEMP: */ 103776;

    // For nodes, we have:
    // - One node for every tile within each shape (i.e., its "surface area"). The number of nodes per row changes
    //   depending on the specific present shape that the current row refers to.
    // - Averaging the surface area of all shapes and multiplying by the number of rows gives us the right number.
    // - To avoid trying to multiply by e.g., 6.5 instead of an integer, we can do the multiplication with `num_rows`
    //   before dividing.
    let num_nodes = shapes.iter().map(|s| s.surface_area()).sum::<usize>() * num_rows / shapes.len();

    let shape_cols = (0..shapes.len()).map(|i| NewColumn::required().cover_count(region.counts()[i]));
    let tile_cols = NewColumn::optional().repeat(region.width() * region.height());

    let mut matrix = Matrix::new_with_caps(num_cols, num_rows, num_nodes + num_cols + 1)
        .with_columns(shape_cols)
        .with_columns(tile_cols);

    // One row for each position that a shape could be placed on.
    for (i, shape) in shapes.iter().enumerate() {
        for transform in Transform::VARIANTS {
            let shape = shape.with_transform(transform);
            // Loop while: (y + shape.height() < max_height) ==> (y < max_height - shape.height()).
            // If the shape is too large to fit on any board, it doesn't get included at all (saturate at 0).
            let max_y = region.height().saturating_sub(shape.height());
            let max_x = region.width().saturating_sub(shape.width());
            for (x, y) in all_positions(max_x, max_y) {
                matrix.add_row(shape.points().into_iter().map(|(point_x, point_y)| {
                    // - There are `shape.len()` points before the column for tile (0, 0).
                    // - Then, the tiles (x, 0) live at indices (shapes.len() + x);
                    // - Therefore, the tiles (x, y) live at (shapes.len() + x + (region.width() * y)).
                    let tx = x + point_x;
                    let ty = y + point_y;
                    shapes.len() + tx + (ty * region.width())
                }));

                row_labels.push(RowLabel { index: i, position: (x, y), transform });
            }
        }
    }

    matrix.shrink_to_fit();
    (matrix, row_labels, start_time.elapsed())
}

/// Temporary little struct so I can see how long matrix construction is taking.
#[derive(Default, Clone, Copy)]
struct TempStats {
    cols: usize,
    rows: usize,
    nodes: usize,
    duration: Duration,
}

impl AddAssign for TempStats {
    fn add_assign(&mut self, rhs: Self) {
        self.cols += rhs.cols;
        self.rows += rhs.rows;
        self.nodes += rhs.nodes;
        self.duration += rhs.duration;
    }
}

impl TempStats {
    fn new(matrix: &Matrix, duration: Duration) -> Self {
        Self {
            cols: matrix.num_cols(),
            rows: matrix.num_rows(),
            nodes: matrix.num_nodes(),
            duration,
        }
    }
}
