use std::cmp::min;

use aoc2026::*;
use parse_display::{Display, FromStr};

fn solution(input: &str) -> String {
    let params: Params = input.parse().unwrap();
    let start = params.start - 1; // 1 based indexing

    let total_len = start + params.length;
    let mut chars = Vec::with_capacity(total_len);
    chars.extend(params.seed.chars());

    for i in 0.. {
        let limit = min(total_len, 2 * i + 1);
        if limit - i == 0 {
            break;
        }

        let start_of_new = chars.len();
        chars.extend_from_within(i..limit);
        chars[start_of_new..].reverse();
    }

    chars[start..total_len]
        .into_iter()
        .collect()
}

aoc_solution!(DAY: 8, PART: 1, solution, String);

#[derive(Display, FromStr)]
#[display("Seed: {seed}\nPassword start: {start}\nPassword length: {length}")]
struct Params {
    seed: String,
    start: usize,
    length: usize,
}
