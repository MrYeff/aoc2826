use aoc2026::*;

fn solution(input: &str) -> usize {
    if input.len() == 0 {
        return 0;
    }

    let exists = input
        .bytes()
        .map(color_bit)
        .reduce(|acc, x| acc | x)
        .unwrap();

    let first = exists.trailing_zeros();
    let last = 7 - exists.leading_zeros();

    input.len() * 6 - (last - first) as usize
}

fn color_bit(x: u8) -> u8 {
    const BITS: [u8; 8] = [8, 4, 0, 1, 32, 16, 2, 0];
    BITS[((x >> 2) & 7) as usize]
}

aoc_solution!(DAY: 2, PART: 2, solution, usize);
