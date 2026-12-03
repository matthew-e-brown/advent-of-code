use aoc_utils::Grid;
use aoc_utils::grid::Pos;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
struct Square {
    top_left: Pos,
    side_len: usize,
}

fn main() {
    let grid = Grid::from_lines_map(aoc_utils::puzzle_input().lines(), |c, _| match c {
        '#' => true,
        '.' => false,
        _ => panic!("invalid char {c} in puzzle input"),
    })
    .unwrap();

    // Find all '#' tiles in the grid and attempt to locate all squares that have them as their top left corner.
    let mut squares = Vec::new();

    for ((start_x, start_y), _) in grid.entries().filter(|&(_, &is_tree)| is_tree) {
        // Starting from pos, loop to the right and find all places that another '#' lives
        for x in (start_x + 1)..grid.width() {
            if grid[[x, start_y]] {
                // This is a potential top-right corner for a square. Check if there's another '#' below this point and
                // below (start_x, start_y) by the same distance.
                let side_len = x - start_x;
                let bottom_y = start_y + side_len;

                let bl = (start_x, bottom_y);
                let br = (x, bottom_y);

                if grid.get(bl) == Some(&true) && grid.get(br) == Some(&true) {
                    let square = Square { top_left: (start_x, start_y), side_len };

                    if aoc_utils::verbosity() >= 1 {
                        println!("Found {square:?}");
                    }

                    squares.push(square);
                }
            }
        }
    }

    println!("Total squares found (part 1): {}", squares.len());
}
