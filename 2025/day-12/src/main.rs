mod dlx;
mod input;

use self::dlx::{Matrix, NewColumn};
use self::input::Transform;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ColLabel {
    Present(usize),
    Tile(usize, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RowLabel {
    index: usize,
    position: (usize, usize),
    transform: Transform,
}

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
    //
    // Once those regions have been eliminated, we can build our DLX matrix to the maximum size it will need.
    let mut possible_regions = Vec::new();

    for (i, region) in regions.into_iter().enumerate() {
        let counts = region.counts().iter().copied().enumerate();
        let need = counts.fold(0, |total, (i, n)| total + shapes[i].surface_area() * n);
        let have = region.width() * region.height();
        if have < need {
            if aoc_utils::verbosity() > 1 {
                println!("Region {i} failed preliminary area check: {region}");
            }
        } else {
            possible_regions.push(region);
        }
    }

    // If there are any regions remaining, then we can move onto the complicated stuff.
    if possible_regions.len() > 0 {
        // First, figure out what the largest width and height of all the regions are. This will determine the overall
        // size we need for our DLX matrix.
        let mut max_width = possible_regions[0].width();
        let mut max_height = possible_regions[0].height();
        for region in &possible_regions[1..] {
            max_width = max_width.max(region.width());
            max_height = max_height.max(region.height());
        }

        let start_time = std::time::Instant::now();

        let mut matrix = Matrix::new();
        let mut col_labels = Vec::<ColLabel>::new();
        let mut row_labels = Vec::<RowLabel>::new();

        for i in 0..shapes.len() {
            col_labels.push(ColLabel::Present(i));
            matrix.push_column(NewColumn::Required(1));
        }

        for (x, y) in all_positions(max_width, max_height) {
            col_labels.push(ColLabel::Tile(x, y));
            matrix.push_column(NewColumn::Optional(1));
        }

        // Now, for all possible positions of all possible puzzle pieces...
        for (i, shape) in shapes.iter().enumerate() {
            for transform in Transform::VARIANTS {
                let shape = shape.with_transform(transform);

                // Loop while: (y + shape.height() < max_height) ==> (y < max_height - shape.height()).
                // If the shape is too large to fit on any board, it doesn't get included at all (saturate at 0).
                let max_y = max_height.saturating_sub(shape.height());
                let max_x = max_width.saturating_sub(shape.width());
                for (x, y) in all_positions(max_x, max_y) {
                    // (i, (x, y), transform) now give us all the information we need to label the choice. Now we
                    // just need to figure out which columns it intersects with.
                    row_labels.push(RowLabel {
                        index: i,
                        position: (x, y),
                        transform,
                    });

                    matrix.push_row(shape.points().iter().map(|&(point_x, point_y)| {
                        // - There are `shape.len()` points before the column for tile (0, 0).
                        // - Then, the tiles (x, 0) live at indices (shapes.len() + x);
                        // - Therefore, the tiles (x, y) live at (shapes.len() + x + (max_width * y)).
                        let tx = x + point_x;
                        let ty = y + point_y;
                        shapes.len() + tx + (ty * max_width)
                    }));
                }
            }
        }

        matrix.shrink_to_fit();
        col_labels.shrink_to_fit();
        row_labels.shrink_to_fit();

        let build_time = start_time.elapsed();

        println!(
            "Total matrix size:\ncolumns: {}\n   rows: {}\n  nodes: {}",
            matrix.num_cols(),
            matrix.num_rows(),
            matrix.num_nodes(),
        );

        println!("Time to construct: {build_time:?}");

        /* // Now, for each region, do a prepared search where we configure the columns first.
        for (i, region) in possible_regions.iter().enumerate() {
            let result = matrix.prepared_search(|idx| match col_labels[idx] {
                Criteria::Present(i) => region.counts()[i],
                Criteria::Tile(x, y) => region.is_in_bounds(x, y).then_some(1).unwrap_or(0),
            });

            match result {
                Some(row_indices) => {
                    let mapped = row_indices.into_iter().map(|i| (i, row_labels[i])).collect::<Box<[_]>>();
                    println!("Region #{i}: {mapped:#?}");
                },
                None => println!("Region #{i}: No solution found."),
            }
        } */
    }
}
