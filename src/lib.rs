use std::{path::PathBuf, str::FromStr};

use itertools::izip;

/// Defines an executable entry point and example test for a solution function.
///
/// Declare `const DAY: u32` and `const PART: u32` in the calling module.
/// Invoke as `aoc_solution!(solution, u64)` with the function and its return type.
#[macro_export]
macro_rules! aoc_solution {
    ($solution:path, $output:ty $(,)?) => {
        const HARNESS: $crate::Harness<$output> = $crate::Harness::new(DAY, PART, $solution);

        fn main() {
            let result = HARNESS.run();
            println!("Day {}, part {}: {}", DAY, PART, result);
        }

        #[cfg(test)]
        mod tests {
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
        std::fs::read_to_string(file_path).expect("Failed to read example solution file")
    }

    pub fn check_examples(&self) {
        let inputs = self.get_example_inputs();
        let expected_solutions = self.get_example_solutions();

        let examples = if expected_solutions.contains('\n') {
            izip!(inputs.lines(), expected_solutions.lines()).collect()
        } else {
            vec![(inputs.as_str(), expected_solutions.as_str())]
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
