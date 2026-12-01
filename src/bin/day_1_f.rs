use aoc2026::*;
use derive_more::From;

const DAY: u32 = 1;
const PART: u32 = 1;

#[implicit_fn::implicit_fn]
fn solution(input: &str) -> usize {
    let mut slots = [0; 1000];

    input
        .lines()
        .map(parse::<usize>)
        .for_each(slots[_] += 1);

    let mut results = [Entry::default(); 3];

    slots
        .into_iter()
        .enumerate()
        .for_each(|x| {
            if x.1 >= results[0].count {
                results[0] = x.into();
                bubble(&mut results);
            }
        });

    results
        .into_iter()
        .map(_.id)
        .product()
}

fn bubble(vec: &mut [Entry; 3]) {
    for i in 0..vec.len() - 1 {
        if vec[i].count > vec[i + 1].count {
            vec.swap(i, i + 1);
        } else {
            break;
        }
    }
}

#[derive(From, Default, Clone, Copy)]
struct Entry {
    id: usize,
    count: u32,
}

aoc_solution!(solution, usize);
