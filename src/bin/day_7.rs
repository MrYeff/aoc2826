use std::collections::{HashMap, HashSet};

use aoc2026::*;
use arrayvec::ArrayString;
use derive_more::{Add, Constructor, Div, Mul, Sub};
use itertools::Itertools as _;
use parse_display::{Display, FromStr};

type Graph = HashMap<Key, Vec<Inst>>;

fn solution(input: &str) -> Pos {
    let graph: Graph = input
        .lines()
        .map(|l| {
            l.parse::<Instruction>()
                .unwrap()
        })
        .flat_map(|ins| ins.into_recepies())
        .into_group_map();

    resolve(&graph, &mut HashSet::new(), "X").unwrap()
}

fn resolve(graph: &Graph, working: &mut HashSet<Key>, key: &str) -> Option<Pos> {
    if working.contains(key) {
        return None;
    }

    working.insert(into_key(key));

    let mut resolve = |x| resolve(graph, working, x);

    let insts = graph.get(key)?;

    let pos = insts.iter().find_map(|inst| {
        Some(match inst {
            Inst::At { pos } => *pos,
            Inst::From { pos, b } => *pos + resolve(b)?,
            Inst::Intrapolate { b, c } => (resolve(b)? + resolve(c)?) / 2,
            Inst::Extrapolate { b, c } => resolve(b)? * 2 - resolve(c)?,
        })
    });

    working.remove(key);

    pos
}

#[derive(Display, FromStr, Clone, Copy, Constructor, PartialEq, Eq, Debug)]
#[display("{key} is {inst}")]
struct Instruction {
    key: Key,
    inst: Inst,
}

impl Instruction {
    fn into_recepies(self) -> impl Iterator<Item = (Key, Inst)> {
        match self.inst {
            Inst::At { pos } => vec![(self.key, Inst::At { pos })],
            Inst::From { pos, b } => vec![
                (self.key, Inst::From { pos, b }),
                (
                    b,
                    Inst::From {
                        pos: Pos::ZERO - pos,
                        b: self.key,
                    },
                ),
            ],
            Inst::Intrapolate { b, c } => vec![
                (self.key, Inst::Intrapolate { b, c }),
                (b, Inst::Extrapolate { b: self.key, c }),
                (c, Inst::Extrapolate { b: self.key, c: b }),
            ],
            _ => panic!("not in assignment"),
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
    #[display("{pos} from {b}")]
    From { pos: Pos, b: Key },

    /// SHOVEL is between F and C
    /// key = ( b + c ) / 2
    #[display("between {b} and {c}")]
    Intrapolate { b: Key, c: Key },

    /// b is the midpoint: key = b + (b - c) = 2 * b - c
    #[display("extrapolate {b} and {c}")]
    Extrapolate { b: Key, c: Key },
}

#[derive(Display, FromStr, Default, Clone, Copy, Add, Sub, Div, Mul, PartialEq, Eq, Debug)]
#[display("{x},{y}")]
struct Pos {
    x: i32,
    y: i32,
}

impl Pos {
    const ZERO: Self = Self { x: 0, y: 0 };
}

type Key = ArrayString<8>;

fn into_key(s: &str) -> Key {
    Key::from(s).unwrap()
}

aoc_solution!(DAY: 7, PART: 2, solution, Pos);

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    fn inst(k: &str, inst: Inst) -> Instruction {
        Instruction::new(into_key(k), inst)
    }

    #[test_case("10606,13707" => Pos { x: 10606, y: 13707 })]
    #[test_case("+17,-161" => Pos { x: 17, y: -161 })]
    #[test_case("-91,+60" => Pos { x: -91, y: 60 })]
    #[test_case("+0,-0" => Pos { x: 0, y: 0 })]
    fn parse_pos(input: &str) -> Pos {
        input.parse().unwrap()
    }

    #[test_case("A is at 10606,13707" => inst("A", Inst::At { pos: Pos { x: 10606, y: 13707 } }))]
    #[test_case("B is +17,-161 from A" => inst("B", Inst::From { pos: Pos { x: 17, y: -161 }, b: into_key("A") }))]
    #[test_case("C is -91,+60 from D" => inst("C", Inst::From { pos: Pos { x: -91, y: 60 }, b: into_key("D") }))]
    #[test_case("E is at 10379,13888" => inst("E", Inst::At { pos: Pos { x: 10379, y: 13888 } }))]
    #[test_case("G is +0,-0 from H" => inst("G", Inst::From { pos: Pos { x: 0, y: 0 }, b: into_key("H") }))]
    #[test_case("SHOVEL is between F and C" => inst("SHOVEL", Inst::Intrapolate { b: into_key("F"), c: into_key("C") }))]
    #[test_case("F is at 9960,13817" => inst("F", Inst::At { pos: Pos { x: 9960, y: 13817 } }))]
    #[test_case("D is between E and B" => inst("D", Inst::Intrapolate { b: into_key("E"), c: into_key("B") }))]
    fn parse_instruction(input: &str) -> Instruction {
        input.parse().unwrap()
    }
}
