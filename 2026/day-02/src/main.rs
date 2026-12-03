use std::cmp::Ordering;

fn main() {
    let instructions = aoc_utils::puzzle_input()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            c => panic!("invalid color character {c} in puzzle input"),
        })
        .collect::<Vec<usize>>();

    let p1 = part1(instructions.iter().copied());
    let p2 = part2(instructions);

    println!("Total distance moved (part 1): {p1}");
    println!("Maximum rearranged distance (part 2): {p2}");
}

fn part1(input: impl IntoIterator<Item = usize>) -> usize {
    let mut curr = 0;
    let mut dist = 0;

    for next in input {
        // Could have just done `(6 + next - curr) % 6` for both lt/gt instead, but... this is prettier to look at lol.
        dist += match curr.cmp(&next) {
            // curr = next: always move 6
            Ordering::Equal => 6,
            // curr < next: moving forwards
            Ordering::Less => next - curr,
            // curr > next: moving "backwards" (wrapping around)
            Ordering::Greater => 6 + next - curr,
        };
        curr = next;
    }

    dist
}

fn part2(input: impl IntoIterator<Item = usize>) -> usize {
    // Build a list of counts for each index
    let mut counts = [0; 6];
    for inst in input {
        counts[inst] += 1;
    }

    // Now, we always select the color (index) which moves us forward the most.
    //
    // When sitting on a given color, the furthest we can move is always picking that same color. Since doing so will
    // always move us back onto the same colour, and the next furthest choice will be to repeat the same step again, we
    // will always end up consuming all of the instructions for a given colour at once. For example, since we start at
    // `r`, if we have 100 total `r` instructions in our program, we will always start by moving forwards 6 spaces 100
    // times, or 600 spaces total.
    //
    // Once we have exhausted all of `r` instructions in our list, the next furthest choice would be to move to `v`
    // (assuming we have at least one `v` in our list). This would move us forwards by 5. Once we've done that, we again
    // want to step forwards once for every remaining `v` in the list; each time, moving by 6 spaces. So, in total, that
    // means we'll have moved `(6r) + (5 + 6(v - 1))` spaces.
    //
    // Then, we'll move onto the next colour, which is furthest from `v`, (again with a distance of five), which is `b`.
    // However, my *particular* input doesn't have any `b`s. So attempting to use our `(5 + 6(b - 1))` formula won't
    // work; we'll get an extra 5, not to mention an underflow on `b - 1`. Instead, we will have to step forwards to
    // `g`. Moving from `v -> g` is a distance of only 4; but it'll be followed by that same move of `6(g - 1)` spaces
    // forwards.
    //
    // The size of the initial step before our step of `6(x - 1)` is given by the distance between our current colour
    // and the next valid (non-zero) colour. Since we're always stepping backwards, this distance is `6 + next - curr`
    // (from part 1). The only catch is that, on the first iteration, `curr` is zero and `next` is 5; this gives a
    // distance of 11 instead of 5. We could just do this math mod 6... or we can pretend to start `curr` as 6; this is
    // functionally equivalent, since `curr` is never actually used to index anything.

    let mut dist = 6 * counts[0];
    let mut curr = 6;
    for next in (1..6).rev() {
        let c = counts[next];
        if c > 0 {
            dist += (6 + next - curr) + 6 * (c - 1);
            curr = next;
        }
    }

    dist
}
