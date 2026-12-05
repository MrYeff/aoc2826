use std::ops::Not;

use aoc2026::*;
use itertools::{Itertools, izip};

fn solution(input: &str) -> usize {
    let input = input.lines().join("");

    instr_len(&input)
}

fn instr_len(code: &str) -> usize {
    (1..)
        .find(|l| try_solution(code, *l))
        .unwrap()
}

fn try_solution(code: &str, l: usize) -> bool {
    slice(code, l)
        .try_fold(vec![None; l], |mut acc, slice| {
            izip!(acc.iter_mut(), slice.chars())
                .all(|(acc, c)| set_or_reject(acc, c))
                .then_some(acc)
        })
        .is_some()
}

fn set_or_reject(acc: &mut Option<char>, c: char) -> bool {
    if c == '?' {
        return true;
    }
    match acc {
        Some(x) => *x == c,
        None => {
            *acc = Some(c);
            true
        }
    }
}

fn slice(mut x: &str, l: usize) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        x.is_empty().not().then_some(
            x.split_at_checked(l)
                .map(|(fi, la)| {
                    x = la;
                    fi
                })
                .unwrap_or_else(|| {
                    let tail = x;
                    x = "";
                    tail
                }),
        )
    })
}

aoc_solution!(DAY: 4, PART: 2, solution, usize);
