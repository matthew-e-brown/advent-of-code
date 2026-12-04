fn main() {
    let input = aoc_utils::puzzle_input();
    let mut combined_barcode = Vec::with_capacity(input.len());
    let barcodes = input.lines().map(|line| {
        let code = line
            .chars()
            .map(|c| match c {
                'r' => b'r',
                'o' => b'o',
                'y' => b'y',
                'g' => b'g',
                'b' => b'b',
                'v' => b'v',
                '?' => b'?',
                _ => panic!("invalid char {c} in puzzle input"),
            })
            .collect::<Vec<_>>();
        combined_barcode.extend_from_slice(&code);
        code
    });

    let min_for_all = barcodes.map(|code| solve_barcode(&code)).sum::<usize>();
    let min_for_one = solve_barcode(&combined_barcode);

    println!("Total length of all minimum-length programs (part 1): {min_for_all}");
    println!("Minimum length for combined barcode (part 2): {min_for_one}");
}

/// Finds the length of the smallest program required to print the given barcode.
fn solve_barcode(barcode: &[u8]) -> usize {
    if barcode.len() == 0 {
        return 0;
    }

    let mut buf = vec![0; barcode.len()];

    // Try to find a solution of size `s = 1, 2, ... n`.
    's: for s in 1..barcode.len() {
        // Take a look at the first `s` characters. Accounting for any wildcards, does this first chunk match **all**
        // other chunks of size `s`? If so, repeating these `s` characters is a valid solution.
        //
        // Example: `??bg?v??`:
        //
        // - s = 1: [?][?][b][g][?][v][?][?]:
        //   - Does [?] match [?]? Yes.
        //   - Does [?] match [b]? Yes, but it means our program has to be [b]; change our "candidate" to [b].
        //   - Does [b] match [g]? No! So we cannot match both [b] and [g] with a size-1 program.
        // - s = 2: [??][bg][?v][??]:
        //   - Does [??] match [bg]? Yes, but it means our program has to be [bg]; change our candidate.
        //   - Does [bg] match [?v]? No!
        // - s = 3: [??b][g?v][??]:
        //   - Does [??b] match [g?v]? No!
        // - s = 4: [??bg][?v??]:
        //   - Does [??bg] match [?v??]? It can, since the 'v' can be placed into the second '?'. This means our
        //     candidate has to become [?vbg].
        //   - Does [?vbg] match [?v??]? Yes!
        //   - Since all chunks can match with [?vbg], it's the shortest program that works!
        let candidate = &mut buf[..s];
        candidate.copy_from_slice(&barcode[..s]);
        for target in barcode[s..].chunks(s) {
            // *Can* this chunk match the current candidate?
            for i in 0..target.len() {
                match (candidate[i], target[i]) {
                    // If the target has a wildcard in this position, anything in the pattern works.
                    (_, b'?') => {},
                    // If the pattern currently has a wildcard, but the target doesn't, then the pattern will also work,
                    // but only if the pattern is updated to contain this character.
                    (b'?', t) => candidate[i] = t,
                    // Otherwise, the pattern can only work if the two are equal.
                    (x, y) if x != y => continue 's,
                    (_, _) => {},
                }
            }
        }

        if aoc_utils::verbosity() >= 1 {
            let barcode = str::from_utf8(barcode).unwrap();
            let pattern = str::from_utf8(candidate).unwrap();
            println!("Found pattern of length {s} for {barcode}: {pattern}");
        }

        // If we got through all chunks without continuing the outer loop, this pattern is valid!
        return s;
    }

    // If all else fails, the worst-case is always to just output the entire barcode verbatim.
    barcode.len()
}
