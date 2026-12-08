use aoclp::aoc::Input;
use itertools::Itertools;

pub fn part_1() -> usize {
    input()
        .iter()
        .map(|barcode| shortest_pattern_len(barcode))
        .sum()
}

pub fn part_2() -> usize {
    0
}

const COLOURS: &str = "roygbv";

fn shortest_pattern_len(barcode: &str) -> usize {
    let colours = barcode
        .bytes()
        .filter(|c| *c != b'?')
        .sorted_unstable()
        .dedup()
        .collect_vec();
    if colours.len() <= 1 {
        return 1;
    }

    for len in 1..barcode.len() {
        let instructions = &barcode[0..len];
        if permutations(instructions, &colours).any(|p| valid_instructions(barcode, &p)) {
            return len;
        }
    }

    barcode.len()
}

fn permutations<'a>(instructions: &'a str, colours: &'a [u8]) -> impl Iterator<Item = String> + 'a {
    let instructions = instructions.as_bytes();
    (0..instructions.len())
        .map(|i| match instructions[i] {
            b'?' => colours.iter().copied(),
            _ => instructions[i..=i].iter().copied(),
        })
        .multi_cartesian_product()
        .map(|p| str::from_utf8(&p).unwrap().to_string())
}

fn valid_instructions(barcode: &str, instructions: &str) -> bool {
    instructions
        .bytes()
        .cycle()
        .zip(barcode.bytes())
        .all(|(i, b)| i == b || b == b'?')
}

const EXAMPLE: &str = "\
    rgbrgbrgbr\n\
    ?rv\n\
    o??v???y\n\
    ??bg?v??\n\
    ??b?????\n\
    ???";

fn input() -> Vec<String> {
    Input::for_puzzle(2026, 4).lines_into()
}

fn example() -> Vec<String> {
    Input::for_example(EXAMPLE).lines_into()
}
