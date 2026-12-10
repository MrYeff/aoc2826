use std::collections::VecDeque;

use aoc2026::*;

const WALL: char = '#';
const ROBOT: char = '@';
const SHELTER: char = 'S';

fn solution(input: &str) -> u64 {
    let inputs = input.split("\n\n");

    inputs.map(solve).product()
}

fn solve(input: &str) -> u64 {
    let world: Grid<char> = input.parse().unwrap();

    let shelters: Vec<_> = world
        .cells()
        .filter(|(_, c)| **c == SHELTER)
        .map(|(pos, _)| pos)
        .collect();

    let mut costs = Grid::new_with(world.width(), world.height(), u16::MAX);
    shelters
        .iter()
        .for_each(|pos| costs[*pos] = 0);

    let mut updated = VecDeque::from(shelters);

    while let Some(x) = updated.pop_front() {
        let ys = neighbours(world.width(), world.height(), x).filter(|pos| world[*pos] != WALL);
        let cost = costs[x];

        ys.for_each(|y| {
            if costs[y] > cost + 1 {
                costs[y] = cost + 1;
                updated.push_back(y);
            }
        });
    }

    let robots = world
        .cells()
        .filter(|(_, c)| **c == ROBOT)
        .map(|(pos, _)| pos);

    robots
        .map(|pos| costs[pos] as u64)
        .sum()
}

fn neighbours(w: usize, h: usize, pos: (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
    const OFSETS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    OFSETS
        .iter()
        .filter_map(move |(dx, dy)| {
            let x = pos.0 as isize + dx;
            let y = pos.1 as isize + dy;

            if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
                None
            } else {
                Some((x as usize, y as usize))
            }
        })
}

aoc_solution!(DAY: 10, PART: 1, solution, u64);
