use aoc_utils::Grid;

fn main() {
    // Keep track of all the tree positions while we parse the input -- it's still useful to have the grid itself along
    // with the list, though, since wanna do quick lookups of other trees.
    let mut trees = Vec::new();
    let grid = Grid::from_lines_map(aoc_utils::puzzle_input().lines(), |c, pos| match c {
        '#' => {
            trees.push(pos);
            true
        },
        '.' => false,
        _ => panic!("invalid char {c} in puzzle input"),
    })
    .unwrap();

    // Normally I'd count "part 1" and "part 2"... but if I do it this way, my variable names will line up :3
    let mut sq_aligned = 0usize;
    let mut sq_rotated = 0usize;

    // Find all '#' tiles in the grid and attempt to locate all squares that have them as their top left corner.
    for (tl_x, tl_y) in trees {
        // Assume that the starting tree is the "top left" of the square (even though it may be to the right of the
        // "bottom left", due to a rotation: see example2.txt). Then, scan to the right and down and try and find the
        // "top right" of the square. For each candidate "top right" corner, we then rotate this `(dx,dy)` vector 90° to
        // check for the two "bottom" corners.
        for tr_x in (tl_x + 1)..grid.width() {
            for tr_y in (tl_y + 0)..grid.height() {
                if grid[[tr_x, tr_y]] {
                    // We have found a second tree!
                    let dx = tr_x - tl_x;
                    let dy = tr_y - tl_y;

                    // For a (dx,dy) of (4,2), we have:
                    //
                    //               4
                    //             *---→
                    //       ......#........ *
                    //       ............... | 2
                    //    *  ..........#.... ↓
                    //    |  ...............
                    //  4 |  ....#..........
                    //    |  ...............
                    //    ↓  ........#......
                    //               ←-*
                    //               -2
                    //
                    // Then, to find the other two corners, we want to add (-dy,dx) to our tl and tr positions.

                    // [TODO]: Add support for signed indexing to `Grid` so I can just do `tl_x - dy` without worrying
                    // about overflow. Cuz this **sucks.**
                    let bl = tl_x.checked_sub(dy).and_then(|x| grid.get((x, tl_y + dx))).is_some_and(|&t| t);
                    let br = tr_x.checked_sub(dy).and_then(|x| grid.get((x, tr_y + dx))).is_some_and(|&t| t);
                    if bl && br {
                        // This is a square!
                        if dy == 0 {
                            sq_aligned += 1;
                        } else {
                            sq_rotated += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Axis-aligned squares found (part 1): {sq_aligned}");
    println!("Total squares found (part 2): {}", sq_aligned + sq_rotated);
}
