use std::collections::VecDeque;

use aoc2026::*;
use smallvec::SmallVec;

const NODE_CAP: usize = 3000;

fn solution(input: &str) -> usize {
    let mut graph = Graph::new();

    input
        .lines()
        .take_while(|l| !l.is_empty())
        .for_each(|line| {
            let (from, to) = line.split_once("-").unwrap();
            to.split(',')
                .for_each(|to| graph.insert(from.parse().unwrap(), to.parse().unwrap()));
        });

    graph.finalize();

    let mut centrality = vec![u32::MAX; NODE_CAP];
    let mut order = VecDeque::with_capacity(NODE_CAP);

    graph
        .iter()
        .filter(|(_, con)| con.len() < 4)
        .for_each(|(n, _)| {
            centrality[n] = 0;
            order.push_back(n);
        });

    let mut last = None;
    while let Some(node) = order.pop_front() {
        last = Some(node);
        let cent = centrality[node];
        graph
            .connected(node)
            .iter()
            .for_each(|n| {
                if centrality[*n] != u32::MAX {
                    return;
                }

                centrality[*n] = cent + 1;
                order.push_back(*n);
            });
    }

    last.unwrap()
}

struct Graph(Vec<SmallVec<[usize; 8]>>);

impl Graph {
    fn new() -> Self {
        Self(vec![SmallVec::new(); NODE_CAP])
    }

    fn insert(&mut self, a: usize, b: usize) {
        self.0[a].push(b);
        self.0[b].push(a);
    }

    fn finalize(&mut self) {
        self.0
            .iter_mut()
            .for_each(|x| {
                x.sort();
                x.dedup();
            });
    }

    fn connected(&self, a: usize) -> &[usize] {
        &self.0[a]
    }

    fn iter(&self) -> impl Iterator<Item = (usize, &[usize])> {
        self.0
            .iter()
            .enumerate()
            .map(|(i, x)| (i, x.as_slice()))
    }
}

aoc_solution!(DAY: 6, PART: 1, solution, usize);
