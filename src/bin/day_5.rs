use std::collections::{HashSet, VecDeque};

use aoc2026::*;
use parse_display::{Display, FromStr};

fn solution(input: &str) -> u32 {
    let ops: Vec<Op> = input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let mut visited = HashSet::<u32>::new();
    let mut expand = VecDeque::<u32>::new();
    expand.push_back(0);

    while let Some(x) = expand.pop_front() {
        let buff: Vec<u32> = ops
            .iter()
            .map(|op| op.apply(x))
            .filter(|x| *x < 10_000)
            .filter(|x| !visited.contains(x))
            .collect();

        visited.extend(&buff);
        expand.extend(buff);
    }

    visited.iter().sum()
}

#[derive(Display, FromStr, Clone, Copy)]
enum Op {
    #[display("[{0}]")]
    Append(u32),
    #[display("[*{0}]")]
    Mul(u32),
    #[display("[/{0}]")]
    Div(u32),
    #[display("[{0}->{1}]")]
    Replace(u32, u32),
    #[display("[oct]")]
    Oct,
    #[display("[bksp]")]
    Bksp,
}

impl Op {
    fn apply(self, x: u32) -> u32 {
        match self {
            Op::Append(k) => x * 10 + k,
            Op::Bksp => x / 10,

            Op::Mul(k) => x * k,
            Op::Div(k) => x / k,

            Op::Replace(a, b) => replace_digits(x, a, b),

            Op::Oct => convert_base(x, 10, 8),
        }
    }
}

fn replace_digits(mut x: u32, a: u32, b: u32) -> u32 {
    if x == a {
        return b;
    }

    let mut y = 0;
    let mut k = 1;

    while x > 0 {
        let mut d = x % 10;

        if d == a {
            d = b
        }

        y += d * k;
        k *= 10;
        x /= 10;
    }

    y
}

fn convert_base(mut x: u32, from_base: u32, to_base: u32) -> u32 {
    let mut y = 0;
    let mut k = 1;

    while x > 0 {
        y += (x % to_base) * k;
        k *= from_base;
        x /= to_base;
    }

    y
}

aoc_solution!(DAY: 5, PART: 2, solution, u32);
