use std::{
    convert::Infallible,
    fmt::Display,
    ops::{Index, IndexMut},
    path::PathBuf,
    str::FromStr,
};

use getset::CopyGetters;
use itertools::{Itertools, iproduct, izip};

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

#[derive(CopyGetters)]
#[getset(get_copy = "pub")]
pub struct Grid<T> {
    width: usize,
    height: usize,
    #[getset(skip)]
    data: Vec<T>,
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize, data: Vec<T>) -> Self {
        assert_eq!(width * height, data.len());
        Self {
            width,
            height,
            data,
        }
    }

    pub fn new_with(width: usize, height: usize, x: T) -> Self
    where
        T: Clone,
    {
        let data = vec![x; width * height];
        Self::new(width, height, data)
    }

    pub fn new_default(width: usize, height: usize) -> Self
    where
        T: Default + Clone,
    {
        Self::new_with(width, height, T::default())
    }

    fn idx(&self, x: usize, y: usize) -> usize {
        assert!(x < self.width);
        assert!(y < self.height);
        y * self.width + x
    }

    pub fn rev_idx(&self, idx: usize) -> (usize, usize) {
        assert!(idx < self.data.len());
        (idx % self.width, idx / self.width)
    }

    // outer: top to bottom, inner: left to right
    pub fn rows(&self) -> impl Iterator<Item: Iterator<Item = &T>> {
        (0..self.height).map(move |y| (0..self.width).map(move |x| &self[(x, y)]))
    }

    // outer: left to right, inner: top to bottom
    pub fn columns(&self) -> impl Iterator<Item: Iterator<Item = &T>> {
        (0..self.width).map(move |x| (0..self.height).map(move |y| &self[(x, y)]))
    }

    pub fn cells(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        iproduct!(0..self.width, 0..self.height).map(|pos| (pos, &self[pos]))
    }

    pub fn cells_mut(&mut self) -> impl Iterator<Item = ((usize, usize), &mut T)> {
        let width = self.width;
        self.data
            .iter_mut()
            .enumerate()
            .map(move |(idx, value)| ((idx % width, idx / width), value))
    }

    pub fn map<TOut, F: FnMut(&T) -> TOut>(&self, mut f: F) -> Grid<TOut> {
        let data = self
            .data
            .iter()
            .map(|x| f(x))
            .collect();
        Grid::new(self.width, self.height, data)
    }
}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
        let idx = self.idx(x, y);
        &self.data[idx]
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
        let idx = self.idx(x, y);
        &mut self.data[idx]
    }
}

/// Assumes grid shaped data else undefined
impl FromStr for Grid<char> {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines: Vec<_> = s.lines().collect();
        let height = lines.len();
        let width = lines
            .first()
            .map(|l| l.len())
            .unwrap_or(0);
        let data = lines
            .into_iter()
            .flat_map(|l| l.chars())
            .collect();

        Ok(Grid::new(width, height, data))
    }
}

impl Display for Grid<char> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                write!(f, "{}", self[(x, y)])?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
