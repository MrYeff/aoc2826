use std::path::PathBuf;

/// Defines a solution, its executable entry point, and an example test.
///
/// Declare `const DAY: u32` and `const PART: u32` in the calling module.
#[macro_export]
macro_rules! aoc_solution {
    (
        fn $solution:ident($input:ident: &str) -> $output:ty $body:block
    ) => {
        fn $solution($input: &str) -> $output $body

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
                HARNESS.check_example();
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

    pub fn get_example_input(&self) -> String {
        let file_path = self.day_path().join("ex_input.txt");
        std::fs::read_to_string(file_path).expect("Failed to read example input file")
    }

    pub fn get_actual_input(&self) -> String {
        let file_path = self.day_path().join("input.txt");
        std::fs::read_to_string(file_path).expect("Failed to read actual input file")
    }

    pub fn get_example_solution(&self) -> String {
        let file_path = self
            .day_path()
            .join(format!("ex_solution_{}.txt", self.part));
        std::fs::read_to_string(file_path).expect("Failed to read example solution file")
    }

    pub fn check_example(&self) {
        let input = self.get_example_input();
        let expected_solution = self.get_example_solution();
        let actual_solution = (self.fun)(&input).to_string();
        assert_eq!(
            actual_solution, expected_solution,
            "Example solution does not match for day {}, part {}",
            self.day, self.part
        );
    }

    pub fn run(&self) -> T {
        let input = self.get_actual_input();
        (self.fun)(&input)
    }

    fn day_path(&self) -> PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("inputs/day{}", self.day))
    }
}
