#![feature(hash_map_macro)]
#![feature(const_trait_impl)]
#![feature(const_convert)]

use std::{
    collections::{HashMap, HashSet},
    hash_map,
};

use aoc2026::*;
use arrayvec::ArrayString;
use derive_more::{Add, Constructor, Div, Mul, Neg, Sub};
use itertools::Itertools as _;
use num_rational::Ratio;
use parse_display::{Display, FromStr};

type Graph = HashMap<Key, Vec<Recipe>>;

fn solution(input: &str) -> Pos {
    let graph: Graph = input
        .lines()
        .map(|l| {
            l.parse::<Instruction>()
                .unwrap()
        })
        .flat_map(|ins| ins.into_recipes())
        .into_group_map();

    resolve(&graph, &mut HashSet::new(), "X").unwrap()
}

fn resolve(graph: &Graph, working: &mut HashSet<Key>, key: &str) -> Option<Pos> {
    if working.contains(key) {
        return None;
    }

    working.insert(into_key(key));

    let mut resolve = |x| resolve(graph, working, x);

    let recipes = graph.get(key)?;

    let pos = recipes
        .iter()
        .find_map(|rec| {
            rec.weights
                .iter()
                .try_fold(rec.bias, |acc, (k, w)| Some(acc + resolve(k)? * *w))
        });

    working.remove(key);

    pos
}

#[derive(Constructor)]
struct Recipe {
    bias: Pos,
    weights: HashMap<Key, Ratio<i32>>,
}

#[derive(Display, FromStr, Clone, Copy, Constructor, PartialEq, Eq, Debug)]
#[display("{key} is {inst}")]
struct Instruction {
    key: Key,
    inst: Inst,
}

impl Instruction {
    fn into_recipes(self) -> impl Iterator<Item = (Key, Recipe)> {
        match self.inst {
            Inst::At { pos } => vec![(self.key, Recipe::new(pos, hash_map! {}))],
            Inst::From { offset, b } => {
                vec![
                    (self.key, Recipe::new(offset, hash_map! { b => 1.into() })),
                    (b, Recipe::new(-offset, hash_map! { self.key => 1.into() })),
                ]
            }
            Inst::Intrapolate { b, c } => vec![
                (
                    self.key,
                    Recipe::new(Pos::ZERO, hash_map! { b => ratio(1, 2), c => ratio(1, 2) }),
                ),
                (
                    b,
                    Recipe::new(
                        Pos::ZERO,
                        hash_map! { self.key => ratio(2, 1), c => ratio(-1, 1) },
                    ),
                ),
                (
                    c,
                    Recipe::new(
                        Pos::ZERO,
                        hash_map! { self.key => ratio(2, 1), b => ratio(-1, 1) },
                    ),
                ),
            ],
        }
        .into_iter()
    }
}

#[derive(Display, FromStr, Clone, Copy, PartialEq, Eq, Debug)]
enum Inst {
    /// A is at 10606,13707
    #[display("at {pos}")]
    At { pos: Pos },

    /// B is +17,-161 from A
    #[display("{offset} from {b}")]
    From { offset: Pos, b: Key },

    /// SHOVEL is between F and C
    /// key = ( b + c ) / 2
    #[display("between {b} and {c}")]
    Intrapolate { b: Key, c: Key },
}

#[derive(Display, FromStr, Default, Clone, Copy, Add, Sub, Div, Mul, Neg, PartialEq, Eq, Debug)]
#[display("{x},{y}")]
struct Pos {
    x: Ratio<i32>,
    y: Ratio<i32>,
}

impl Pos {
    const ZERO: Self = Self {
        x: Ratio::ZERO,
        y: Ratio::ZERO,
    };

    const fn new(x: impl [const] Into<Ratio<i32>>, y: impl [const] Into<Ratio<i32>>) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
        }
    }
}

type Key = ArrayString<8>;

fn into_key(s: &str) -> Key {
    Key::from(s).unwrap()
}

fn ratio(num: i32, denom: i32) -> Ratio<i32> {
    Ratio::new(num, denom)
}

aoc_solution!(DAY: 7, PART: 2, solution, Pos);

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    fn inst(k: &str, inst: Inst) -> Instruction {
        Instruction::new(into_key(k), inst)
    }

    #[test_case("10606,13707" => Pos::new(10606, 13707))]
    #[test_case("+17,-161" => Pos::new(17, -161))]
    #[test_case("-91,+60" => Pos::new(-91, 60))]
    #[test_case("+0,-0" => Pos::new(0, 0))]
    fn parse_pos(input: &str) -> Pos {
        input.parse().unwrap()
    }

    #[test_case("A is at 10606,13707" => inst("A", Inst::At { pos: Pos::new(10606, 13707) }))]
    #[test_case("B is +17,-161 from A" => inst("B", Inst::From { offset: Pos::new(17, -161), b: into_key("A") }))]
    #[test_case("C is -91,+60 from D" => inst("C", Inst::From { offset: Pos::new(-91, 60), b: into_key("D") }))]
    #[test_case("E is at 10379,13888" => inst("E", Inst::At { pos: Pos::new(10379, 13888) }))]
    #[test_case("G is +0,-0 from H" => inst("G", Inst::From { offset: Pos::new(0, 0), b: into_key("H") }))]
    #[test_case("SHOVEL is between F and C" => inst("SHOVEL", Inst::Intrapolate { b: into_key("F"), c: into_key("C") }))]
    #[test_case("F is at 9960,13817" => inst("F", Inst::At { pos: Pos::new(9960, 13817) }))]
    #[test_case("D is between E and B" => inst("D", Inst::Intrapolate { b: into_key("E"), c: into_key("B") }))]
    fn parse_instruction(input: &str) -> Instruction {
        input.parse().unwrap()
    }
}
