use aoc2026::*;
use itertools::Itertools as _;

const DAY: u32 = 1;
const PART: u32 = 2;

#[implicit_fn::implicit_fn]
fn solution(input: &str) -> u32 {
    let counts = input
        .lines()
        .map(parse::<u32>)
        .counts();

    counts
        .into_iter()
        .sorted_by_key(_.1)
        .map(_.0)
        .take(3)
        .product()
}

aoc_solution!(solution, u32);
