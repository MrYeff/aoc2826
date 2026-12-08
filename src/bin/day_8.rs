use aoc2026::*;
use parse_display::{Display, FromStr};

fn solution(input: &str) -> String {
    let params: Params = input.parse().unwrap();

    // 1 indext -> 0 indext
    solve(
        &params.seed,
        params.start + 100_000_000_000_000 - 1,
        params.length,
    )
}

fn solve(seed: &str, start: u64, length: u64) -> String {
    (start..start + length)
        .map(|i| char_at(seed, i))
        .collect()
}

fn char_at(seed: &str, i: u64) -> char {
    if i < seed.len() as u64 {
        return seed.as_bytes()[i as usize] as char;
    }

    let offset_source = source(i - seed.len() as u64);
    char_at(seed, offset_source)
}

fn source(i: u64) -> u64 {
    let n = rev_gaus_sum(i);
    let block_start = gaus_sum(n);
    let offset = i - block_start;

    let block_end = 2 * n;
    block_end - offset
}

fn gaus_sum(n: u64) -> u64 {
    n * (n + 1) / 2
}

fn rev_gaus_sum(s: u64) -> u64 {
    ((1 + 8 * s).isqrt() - 1) / 2
}

#[derive(Display, FromStr)]
#[display("Seed: {seed}\nPassword start: {start}\nPassword length: {length}")]
struct Params {
    seed: String,
    start: u64,
    length: u64,
}

aoc_solution!(DAY: 8, PART: 2, solution, String);

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test_case(0 => 0)]
    #[test_case(1 => 2)]
    #[test_case(2 => 1)]
    #[test_case(3 => 4)]
    #[test_case(5 => 2)]
    #[test_case(9 => 3)]
    #[test_case(13 => 5)]
    fn source_test(input: u64) -> u64 {
        source(input)
    }

    #[test]
    fn matches_generated_sequence() {
        let seed = "abcde";
        let mut generated = seed.to_owned();
        for n in 0..20 {
            let block: String = generated[n..2 * n + 1]
                .chars()
                .rev()
                .collect();
            generated.push_str(&block);
        }

        assert_eq!(solve(seed, 0, generated.len() as u64), generated);
    }
}
