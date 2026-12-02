use std::cmp::Ordering;

fn main() {
    let input = aoc_utils::puzzle_input().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid color {c} in puzzle input"),
    });

    let mut curr = 0;
    let mut dist = 0usize;
    for next in input {
        // (could also do this with `(6 + next - curr) % 6` in both cases, but... this is prettier to look at lol).
        dist += match curr.cmp(&next) {
            // curr = next
            Ordering::Equal => 6,
            // curr < next: moving forwards
            Ordering::Less => next - curr,
            // curr > next: moving "backwards" (wrapping around)
            Ordering::Greater => 6 + next - curr,
        };
        curr = next;
    }

    println!("Total distance moved (part 1): {dist}");
}
