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

const ORDER: &[u8; 6] = b"oygbvr";
const ORDER_IDX: [usize; 6] = ORDER.map(perfect_hash);

#[implicit_fn::implicit_fn]
fn solution(input: &str) -> usize {
    if input.len() == 0 {
        return 0;
    }

    let mut exists = [false; 6];
    input.bytes().for_each(|x| {
        let idx = perfect_hash(x);
        exists[idx] = true;
    });

    let first = ORDER_IDX
        .into_iter()
        .position(exists[_])
        .unwrap();

    let last = ORDER_IDX
        .into_iter()
        .rposition(exists[_])
        .unwrap();

    input.len() * 6 - (last - first)
}

const fn perfect_hash(x: u8) -> usize {
    ((x.wrapping_mul(7)
        .wrapping_add(82))
        >> 5) as usize
}

aoc_solution!(solution_vec, String);
