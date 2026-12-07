#![feature(hash_map_macro)]

use std::{collections::HashMap, hash_map};

use aoc2026::*;
use arrayvec::ArrayString;
use derive_more::{Add, AddAssign, Constructor, Deref, DerefMut, Div, Mul, MulAssign, Neg, Sub};
use itertools::{Itertools as _, iproduct};
use num_rational::Ratio;
use parse_display::{Display, FromStr};

type Graph = HashMap<Key, RecipeSet>;

const GOAL: &str = "X";

fn solution(input: &str) -> Pos {
    let mut graph: Graph = input
        .lines()
        .map(|l| {
            l.parse::<Instruction>()
                .unwrap()
        })
        .flat_map(|ins| ins.into_recipes())
        .into_group_map()
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect();

    while let Some((k, _)) = graph
        .iter()
        .filter(|(k, _)| k.as_str() != GOAL)
        .min_by_key(|(_, rs)| {
            rs.iter()
                .map(|r| r.weights.len())
                .min()
        })
    {
        let k = *k;
        let rs = graph.remove(&k).unwrap();

        graph
            .iter_mut()
            .for_each(|(by, rs_other)| {
                if !rs_other
                    .iter()
                    .any(|r| r.weights.contains_key(&k))
                {
                    return;
                }

                *rs_other = iproduct!(rs_other.iter().cloned(), rs.iter())
                    .map(|(r_other, r)| r_other.also(|x| x.inset(by, &k, r)))
                    .collect();
            });

        let rs_goal = graph.get(GOAL).unwrap();

        if rs_goal.len() == 1 && rs_goal[0].weights.is_empty() {
            return rs_goal[0].bias;
        }
    }

    panic!("fuck")
}

#[derive(Deref, DerefMut)]
struct RecipeSet(Vec<Recipe>);

impl RecipeSet {
    fn insert(&mut self, new: Recipe) {
        if self
            .iter()
            .any(|old| old.is_subset_of(&new))
        {
            return;
        }

        self.retain(|old| !new.is_subset_of(old));
        self.push(new);
    }
}

impl FromIterator<Recipe> for RecipeSet {
    fn from_iter<T: IntoIterator<Item = Recipe>>(iter: T) -> Self {
        iter.into_iter()
            .fold(Self(Vec::new()), |acc, x| acc.also(|acc| acc.insert(x)))
    }
}

#[derive(Constructor, Clone)]
struct Recipe {
    bias: Pos,
    weights: HashMap<Key, Ratio<i32>>,
}

impl Recipe {
    fn inset(&mut self, owner: &str, key: &str, rec: &Self) {
        let Some(w) = self.weights.remove(key) else {
            return;
        };

        self.bias += rec.bias * w;
        rec.weights
            .iter()
            .for_each(|(k, x)| {
                *self
                    .weights
                    .entry(*k)
                    .or_insert(Ratio::ZERO) += x * w
            });

        // move my key to left (normalize to a = bias + sum form)
        self.weights
            .retain(|_, w| *w != Ratio::ZERO);

        let Some(w) = self.weights.remove(owner) else {
            return;
        };

        let f = Ratio::ONE - w;
        if f == Ratio::ZERO {
            // Keep the constraint when the left-hand variable cancels out.
            self.weights
                .insert(into_key(owner), w);
            return;
        }

        self.bias = self.bias / f;
        self.weights
            .iter_mut()
            .for_each(|(_, x)| *x /= f);
    }

    fn keys(&self) -> impl Iterator<Item = &Key> {
        self.weights.keys()
    }

    fn is_subset_of(&self, other: &Self) -> bool {
        self.keys()
            .all(|k| other.weights.contains_key(k))
    }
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

#[derive(
    Display,
    FromStr,
    Default,
    Clone,
    Copy,
    Add,
    Sub,
    Div,
    Mul,
    Neg,
    PartialEq,
    Eq,
    Debug,
    AddAssign,
    MulAssign,
)]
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

    fn new(x: impl Into<Ratio<i32>>, y: impl Into<Ratio<i32>>) -> Self {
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
