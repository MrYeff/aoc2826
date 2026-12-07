use std::{path::PathBuf, str::FromStr};

use itertools::{Itertools, izip};

/// Defines an executable entry point and example test for a solution function.
///
/// Invoke as `aoc_solution!(DAY: 2, PART: 2, solution, usize)`.
#[macro_export]
macro_rules! aoc_solution {
    (DAY: $day:expr, PART: $part:expr, $solution:path, $output:ty $(,)?) => {
        const HARNESS: $crate::Harness<$output> = $crate::Harness::new($day, $part, $solution);

        fn main() {
            let result = HARNESS.run();
            println!("Day {}, part {}: {}", $day, $part, result);
        }

        #[cfg(test)]
        mod solution_tests {
            use super::*;

            #[test]
            fn test_example() {
                HARNESS.check_examples();
            }
        }
    };
}

pub struct Harness<T: ToString> {
    day: u32,
    part: u32,
    fun: fn(&str) -> T,
}

impl<T: ToString> Harness<T> {
    pub const fn new(day: u32, part: u32, fun: fn(&str) -> T) -> Self {
        Self { day, part, fun }
    }

    pub fn get_example_inputs(&self) -> String {
        let file_path = self
            .day_path()
            .join(format!("ex_input_{}.txt", self.part));

        if let Ok(ex) = std::fs::read_to_string(file_path) {
            return ex;
        }

        let file_path = self
            .day_path()
            .join("ex_input.txt");

        std::fs::read_to_string(file_path).expect("Failed to read example input file")
    }

    pub fn get_actual_input(&self) -> String {
        let file_path = self
            .day_path()
            .join("input.txt");
        std::fs::read_to_string(file_path).expect("Failed to read actual input file")
    }

    pub fn get_example_solutions(&self) -> String {
        let file_path = self
            .day_path()
            .join(format!("ex_solution_{}.txt", self.part));

        if let Ok(solution) = std::fs::read_to_string(file_path) {
            return solution;
        }

        let file_path = self
            .day_path()
            .join("ex_solution.txt");
        std::fs::read_to_string(file_path).expect("Failed to read example solution file")
    }

    pub fn check_examples(&self) {
        let inputs = self.get_example_inputs();
        let solutions = self.get_example_solutions();

        let examples = if solutions.contains('\n') {
            let chunks = inputs
                .lines()
                .chunk_by(|x| x.is_empty());

            let inputs = chunks
                .into_iter()
                .filter(|(is_empty, _)| !is_empty)
                .map(|(_, mut group)| group.join("\n"));

            izip!(inputs, solutions.lines(),).collect()
        } else {
            vec![(inputs, solutions.as_str())]
        };

        examples
            .into_iter()
            .for_each(|(input, expectedd_solution)| {
                let actual_solution = (self.fun)(&input).to_string();
                assert_eq!(
                    actual_solution, expectedd_solution,
                    "Example solution does not match for day {}, part {}",
                    self.day, self.part
                )
            });
    }

    pub fn run(&self) -> T {
        let input = self.get_actual_input();
        (self.fun)(&input)
    }

    fn day_path(&self) -> PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("inputs/day{}", self.day))
    }
}

pub fn parse<T: FromStr>(x: &str) -> T {
    T::from_str(x).ok().unwrap()
}

pub trait BoxIterExtension<T> {
    fn boxed(self) -> Box<dyn Iterator<Item = T>>;
}

impl<T, I: Iterator<Item = T> + 'static> BoxIterExtension<T> for I {
    fn boxed(self) -> Box<dyn Iterator<Item = T>> {
        Box::new(self)
    }
}

pub trait AlsoExtension {
    fn also<F: FnOnce(&mut Self)>(self, f: F) -> Self;
}

impl<T> AlsoExtension for T {
    fn also<F: FnOnce(&mut Self)>(mut self, f: F) -> Self {
        f(&mut self);
        self
    }
}
