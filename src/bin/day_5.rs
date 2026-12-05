use std::collections::HashSet;

use aoc2026::*;
use itertools::Itertools;
use parse_display::{Display, FromStr};

fn solution(input: &str) -> u32 {
    let ops: Vec<Op> = input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let mut mem = HashSet::<u32>::new();
    mem.insert(0);

    for _ in 0..3 {
        mem.extend(
            ops.iter()
                .cartesian_product(mem.iter())
                .map(|(op, x)| op.apply(*x))
                .collect_vec(),
        );
    }

    mem.into_iter().sum()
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

aoc_solution!(DAY: 5, PART: 1, solution, u32);
