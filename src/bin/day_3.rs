use aoc2026::*;
use derive_more::Constructor;

#[implicit_fn::implicit_fn]
fn solution(input: &str) -> usize {
    let w = input
        .chars()
        .position(_ == '\n')
        .unwrap_or(input.len()) as usize;

    let idx = |x: usize, y: usize| y * w + x;
    let idx_rev = |i: usize| (i % w, i / w);

    let grid: Vec<bool> = input
        .chars()
        .filter(*_ != '\n')
        .map(_ == '#')
        .collect();

    let h = grid.len() / w;

    let count_squares = |i: usize| {
        let (x, y) = idx_rev(i);

        // generate solutions
        let generator = || {
            let k = (w - x).min(h - y);
            1..k
        };

        // check solutions
        let checker =
            |s: usize| grid[idx(x, y + s)] && grid[idx(x + s, y)] && grid[idx(x + s, y + s)];

        generator()
            .filter(|s| checker(*s))
            .count()
    };

    let trees = grid
        .iter()
        .enumerate()
        .filter(*_.1)
        .map(_.0);

    trees.map(count_squares).sum()
}

aoc_solution!(DAY: 3, PART: 1, solution, usize);
