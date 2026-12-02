use std::iter;

use aoc2026::*;
use itertools::Itertools as _;

const DAY: u32 = 2;
const PART: u32 = 1;

const ORDER: &str = "roygbv";

fn solution_vec(input: &str) -> String {
    input
        .lines()
        .map(solution)
        .join("\n")
}

fn solution(input: &str) -> usize {
    let mut programm = input.chars().peekable();
    let tape = iter::repeat(ORDER.chars()).flatten();

    tape.skip(1)
        .take_while(|x| {
            let Some(p) = programm.peek() else {
                return false; // programm done
            };

            if p == x {
                programm.next(); // advance pc
            };

            true
        })
        .count()
}

aoc_solution!(solution_vec, String);
