use std::iter;

use aoc2026::*;
use itertools::Itertools as _;

const DAY: u32 = 2;
const PART: u32 = 2;

const ORDER: &str = "oygbvr";

fn solution_vec(input: &str) -> String {
    input
        .lines()
        .map(solution)
        .join("\n")
}

fn solution(input: &str) -> usize {
    robot(reorder(input.chars()))
}

fn reorder(input: impl Iterator<Item = char>) -> impl Iterator<Item = char> {
    let counts = input.counts();

    ORDER
        .chars()
        .rev()
        .flat_map(move |x| iter::repeat_n(x, *counts.get(&x).unwrap_or(&0)))
}

fn robot(input: impl Iterator<Item = char>) -> usize {
    let mut programm = input.peekable();
    let tape = ORDER.chars().cycle();

    tape.take_while(|x| {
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
