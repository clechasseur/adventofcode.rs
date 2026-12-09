use std::cmp::min;

use aoclp::aoc::Input;
use itertools::Itertools;

pub fn part_1() -> usize {
    input()
        .iter()
        .map(|barcode| shortest_pattern_len(barcode))
        .sum()
}

pub fn part_2() -> usize {
    let barcode_prime = input().join("");
    shortest_pattern_len(&barcode_prime)
}

const COLOURS: &str = "roygbv";

fn shortest_pattern_len(barcode: &str) -> usize {
    (1..barcode.len())
        .find(|&len| {
            let mut instructions = barcode[0..len].to_string().bytes().collect_vec();
            for i in (len..barcode.len()).step_by(len) {
                let end = min(i + len, barcode.len());
                let window = &barcode[i..end];

                let matches = instructions
                    .iter_mut()
                    .zip(window.as_bytes())
                    .all(|(i, c)| match (*i, *c) {
                        (_, b'?') => true,
                        (b'?', c) => {
                            *i = c;
                            true
                        },
                        (i, c) if i == c => true,
                        _ => false,
                    });
                if !matches {
                    return false;
                }
            }

            true
        })
        .unwrap_or(barcode.len())
}

fn input() -> Vec<String> {
    Input::for_puzzle(2026, 4).lines_into()
}
