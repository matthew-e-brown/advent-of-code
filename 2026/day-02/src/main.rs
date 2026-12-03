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

    // Needed for part 2: gather counts of how many of each instruction there are.
    let mut counts = [0usize; 6];

    let mut dst1 = 0;
    let mut curr = 0;
    for next in input {
        counts[next] += 1;
        // Bottom two branches could both be done with `(next - curr) mod 6`, but this avoids doing a modulo/divide.
        // I don't actually know if this is more performant or not. I imagine the difference is hilariously negligible.
        dst1 += match curr.cmp(&next) {
            // curr = next: always move 6.
            Ordering::Equal => 6,
            // curr < next: moving forwards.
            Ordering::Less => next - curr,
            // curr > next: moving "backwards" (wrapping around).
            Ordering::Greater => 6 + next - curr,
        };
        curr = next;
    }

    // Part 2:
    //
    // The furthest distance we can move is always to select the same colour we're already on. This will always result
    // in us moving forwards by 6 spaces. The Elves' algorithm is to greedily select the maximal distance every time,
    // which means we are always going to start by selecting all of our 'r' instructions first. So we're always gonna
    // start by moving `6r` steps forwards (where `r` is our count of 'r' instructions).
    //
    // This will leave us standing on an 'r', at which point the next best instruction to take would be 'v', since
    // that's 5 away from 'r'. This will have us move forward by 5 once, and then move forward by 6 `v - 1` times. After
    // that, the same thing would happen: 'b' is 5 away (wrapping around) from 'v', and so we will again move forward by
    // a total of `5 + 6(b - 1)`.
    //
    // Of course, we can't just run this expression over all 6 colours; if any of our colours have a count of 0, then
    // our `5 + 6(x - 1)` expression will break (it'd either panic on underflow, or simply yield the wrong value). In
    // reality, if a colour was missing from our program, we would just have to move onto the next one. But, in that
    // case, instead of moving forward by `5 + 6(x - 1)`, we would have to move forward by `4 + 6(x + 1)`. If two
    // colours in a row had a count of 0, we'd have `3 + (6x + 1)`. The length of this first step forward given by the
    // "distance" (exactly as computed in part 1) between the next colour and the last valid (non-zero) colour (which
    // will always be where we're currently standing, since we used all of that particular colour jumping forward by 6).
    //
    // NB: To avoid an edge-case on the first iteration, where `curr = 0` and `next = 5`, we can simply start `curr` at
    // 6. This is mathematically equivalent, and means all iterations fall into the `curr > next` case. Again, we could
    // have just used `(next - curr) mod 6` (signed), or `(6 + next - curr) % 6` (unsigned)... but this is tidier, IMO.

    let mut dst2 = 6 * counts[0];
    let mut curr = 6;
    for next in (1..6).rev() {
        let c = counts[next];
        if c > 0 {
            dst2 += (6 + next - curr) + 6 * (c - 1);
            curr = next;
        }
    }

    println!("Total distance moved (part 1): {dst1}");
    println!("Maximum rearranged distance (part 2): {dst2}");
}
