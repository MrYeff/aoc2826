use aoc2026::*;
use itertools::izip;

const COLORS: &str = "roygbv";

fn solution(input: &str) -> usize {
    input
        .lines()
        .map(instr_len)
        .sum()
}

fn instr_len(code: &str) -> usize {
    all_solutions()
        .find(|s| check_solution(code, s))
        .unwrap()
        .len()
}

fn all_solutions() -> impl Iterator<Item = String> {
    (1..).flat_map(generate_solutions)
}

fn generate_solutions(l: usize) -> impl Iterator<Item = String> {
    match l {
        0 => panic!("Invalid length"),
        1 => COLORS
            .chars()
            .map(|c| c.to_string())
            .boxed(),
        _ => COLORS
            .chars()
            .flat_map(move |c1| generate_solutions(l - 1).map(move |tail| format!("{c1}{tail}")))
            .boxed(),
    }
}

fn check_solution(code: &str, pat: &str) -> bool {
    izip!(pat.chars().cycle(), code.chars()).all(|(c, p)| c == '?' || c == p)
}

aoc_solution!(DAY: 3, PART: 1, solution, usize);
