#![feature(const_trait_impl)]
#![feature(const_array)]

use aoc2026::*;
use itertools::Itertools as _;

const DAY: u32 = 2;
const PART: u32 = 2;

fn solution_vec(input: &str) -> String {
    input
        .lines()
        .map(solution)
        .join("\n")
}

#[implicit_fn::implicit_fn]
fn solution(input: &str) -> usize {
    if input.len() == 0 {
        return 0;
    }

    let exists = input
        .bytes()
        .map(color_bit)
        .reduce(|acc, x| acc | x)
        .unwrap();

    let first = exists.trailing_zeros();
    let last = exists.leading_zeros();

    input.len() * 6 - (last - first) as usize
}

const fn color_bit(x: u8) -> u8 {
    let hash = (x >> 2) & 7;
    let index = (0x65013u32 >> (hash * 3)) & 7;
    1u8 << index
}

aoc_solution!(solution_vec, String);
