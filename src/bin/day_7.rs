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

#[implicit_fn::implicit_fn]
fn solution(input: &str) -> Pos {
    let mut graph: Graph = input
        .lines()
        .map(
            _.parse::<Instruction>()
                .unwrap(),
        )
        .flat_map(_.into_recipes())
        .into_group_map()
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect();

    loop {
        // done
        let goal = graph.get(GOAL).unwrap();
        if goal.len() == 1 && goal[0].weights.is_empty() {
            return goal[0].bias;
        }

        let next = graph
            .iter()
            .filter(|(k, _)| *k != GOAL)
            .min_by_key(|(_, rs)| {
                rs.iter()
                    .map(_.weights.len())
                    .min()
            })
            .map(*_.0);

        let Some(key) = next else {
            panic!("Could not resolve {GOAL}");
        };

        let recipes = graph.remove(&key).unwrap();

        for (owner, others) in &mut graph {
            if !others
                .iter()
                .any(_.weights.contains_key(&key))
            {
                continue;
            }

            *others = iproduct!(others.iter().cloned(), recipes.iter())
                .map(|(other, recipe)| other.also(_.inset(owner, &key, recipe)))
                .collect();
        }
    }
}

#[derive(Deref, DerefMut)]
struct RecipeSet(Vec<Recipe>);

impl RecipeSet {
    #[implicit_fn::implicit_fn]
    fn insert(&mut self, new: Recipe) {
        if self
            .iter()
            .any(_.is_subset_of(&new))
        {
            return;
        }

        self.retain(!new.is_subset_of(_));
        self.push(new);
    }
}

impl FromIterator<Recipe> for RecipeSet {
    #[implicit_fn::implicit_fn]
    fn from_iter<T: IntoIterator<Item = Recipe>>(iter: T) -> Self {
        iter.into_iter()
            .fold(Self(Vec::new()), |acc, x| acc.also(_.insert(x)))
    }
}

#[derive(Constructor, Clone)]
struct Recipe {
    bias: Pos,
    weights: HashMap<Key, Ratio<i32>>,
}

impl Recipe {
    #[implicit_fn::implicit_fn]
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

        // Keep the constraint when the left-hand variable cancels out.
        if f == Ratio::ZERO {
            self.weights
                .insert(into_key(owner), w);
            return;
        }

        self.bias = self.bias / f;
        self.weights
            .iter_mut()
            .for_each(*_.1 /= f);
    }

    fn keys(&self) -> impl Iterator<Item = &Key> {
        self.weights.keys()
    }

    #[implicit_fn::implicit_fn]
    fn is_subset_of(&self, other: &Self) -> bool {
        self.keys()
            .all(other.weights.contains_key(_))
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

    fn pos(x: impl Into<Ratio<i32>>, y: impl Into<Ratio<i32>>) -> Pos {
        Pos {
            x: x.into(),
            y: y.into(),
        }
    }

    #[test_case("10606,13707" => pos(10606, 13707))]
    #[test_case("+17,-161" => pos(17, -161))]
    #[test_case("-91,+60" => pos(-91, 60))]
    #[test_case("+0,-0" => pos(0, 0))]
    fn parse_pos(input: &str) -> Pos {
        input.parse().unwrap()
    }

    #[test_case("A is at 10606,13707" => inst("A", Inst::At { pos: pos(10606, 13707) }))]
    #[test_case("B is +17,-161 from A" => inst("B", Inst::From { offset: pos(17, -161), b: into_key("A") }))]
    #[test_case("C is -91,+60 from D" => inst("C", Inst::From { offset: pos(-91, 60), b: into_key("D") }))]
    #[test_case("E is at 10379,13888" => inst("E", Inst::At { pos: pos(10379, 13888) }))]
    #[test_case("G is +0,-0 from H" => inst("G", Inst::From { offset: pos(0, 0), b: into_key("H") }))]
    #[test_case("SHOVEL is between F and C" => inst("SHOVEL", Inst::Intrapolate { b: into_key("F"), c: into_key("C") }))]
    #[test_case("F is at 9960,13817" => inst("F", Inst::At { pos: pos(9960, 13817) }))]
    #[test_case("D is between E and B" => inst("D", Inst::Intrapolate { b: into_key("E"), c: into_key("B") }))]
    fn parse_instruction(input: &str) -> Instruction {
        input.parse().unwrap()
    }
}
