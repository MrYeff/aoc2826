use aoc2026::*;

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

    let count = |i: usize| {
        let (x, y) = idx_rev(i);
        let k = (w - x).min(h - y);
        let side_len = 1..k;

        side_len
            .filter(|l| grid[idx(x, y + l)] && grid[idx(x + l, y)] && grid[idx(x + l, y + l)])
            .count()
    };

    let trees = grid
        .iter()
        .enumerate()
        .filter(*_.1)
        .map(_.0);

    trees.map(count).sum()
}

aoc_solution!(DAY: 3, PART: 1, solution, usize);
