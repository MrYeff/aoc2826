use std::collections::HashMap;

use aoc2026::*;
use arrayvec::ArrayString;
use derive_more::{Add, Constructor, Div, Into, Sub};
use parse_display::{Display, FromStr};

fn solution(input: &str) -> Pos {
    let graph: HashMap<Key, Inst> = input
        .lines()
        .map(|l| {
            l.parse::<Instruction>()
                .unwrap()
        })
        .map(|ins| ins.into())
        .collect();

    resolve(&graph, "SHOVEL").unwrap()
}

fn resolve(graph: &HashMap<Key, Inst>, key: &str) -> Option<Pos> {
    let inst = graph.get(key)?;

    let pos = match inst {
        Inst::At { pos } => *pos,
        Inst::From { pos, b } => *pos + resolve(graph, b)?,
        Inst::Between { b, c } => (resolve(graph, b)? + resolve(graph, c)?) / 2,
    };

    Some(pos)
}

#[derive(Display, FromStr, Clone, Copy, Into, Constructor, PartialEq, Eq, Debug)]
#[display("{key} is {inst}")]
struct Instruction {
    key: Key,
    inst: Inst,
}

#[derive(Display, FromStr, Clone, Copy, PartialEq, Eq, Debug)]
enum Inst {
    /// A is at 10606,13707
    #[display("at {pos}")]
    At { pos: Pos },

    // B is +17,-161 from A
    #[display("{pos} from {b}")]
    From { pos: Pos, b: Key },

    // SHOVEL is between F and C
    #[display("between {b} and {c}")]
    Between { b: Key, c: Key },
}

#[derive(Display, FromStr, Default, Clone, Copy, Add, Sub, Div, PartialEq, Eq, Debug)]
#[display("{x},{y}")]
struct Pos {
    x: i32,
    y: i32,
}

type Key = ArrayString<8>;

aoc_solution!(DAY: 7, PART: 1, solution, Pos);

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    fn key(s: &str) -> Key {
        Key::from(s).unwrap()
    }

    fn inst(k: &str, inst: Inst) -> Instruction {
        Instruction::new(key(k), inst)
    }

    #[test_case("10606,13707" => Pos { x: 10606, y: 13707 })]
    #[test_case("+17,-161" => Pos { x: 17, y: -161 })]
    #[test_case("-91,+60" => Pos { x: -91, y: 60 })]
    #[test_case("+0,-0" => Pos { x: 0, y: 0 })]
    fn parse_pos(input: &str) -> Pos {
        input.parse().unwrap()
    }

    #[test_case("A is at 10606,13707" => inst("A", Inst::At { pos: Pos { x: 10606, y: 13707 } }))]
    #[test_case("B is +17,-161 from A" => inst("B", Inst::From { pos: Pos { x: 17, y: -161 }, b: key("A") }))]
    #[test_case("C is -91,+60 from D" => inst("C", Inst::From { pos: Pos { x: -91, y: 60 }, b: key("D") }))]
    #[test_case("E is at 10379,13888" => inst("E", Inst::At { pos: Pos { x: 10379, y: 13888 } }))]
    #[test_case("G is +0,-0 from H" => inst("G", Inst::From { pos: Pos { x: 0, y: 0 }, b: key("H") }))]
    #[test_case("SHOVEL is between F and C" => inst("SHOVEL", Inst::Between { b: key("F"), c: key("C") }))]
    #[test_case("F is at 9960,13817" => inst("F", Inst::At { pos: Pos { x: 9960, y: 13817 } }))]
    #[test_case("D is between E and B" => inst("D", Inst::Between { b: key("E"), c: key("B") }))]
    fn parse_instruction(input: &str) -> Instruction {
        input.parse().unwrap()
    }
}
