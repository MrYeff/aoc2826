use std::collections::HashMap;

use aoc2026::aoc_solution;
use itertools::Itertools;

const DAY: u32 = 1;
const PART: u32 = 1;

aoc_solution! {
    fn solution(input: &str) -> u64 {
        let mut counts = HashMap::<u64,u32>::new();
        input.lines().map(|x|x.parse().unwrap()).for_each( |x| {
            *counts.entry(x).or_default() += 1;
        });

        counts.into_iter().sorted_by_key(|(_,v)|u32::MAX - v).map(|(k,_)|k).take(3).product()
    }
}
