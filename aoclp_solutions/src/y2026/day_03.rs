use std::collections::HashSet;

use aoclp::aoc::Input;
use aoclp::positioning::pt::{Pt, matrix_to_map, rectangle_corners};
use itertools::Itertools;

pub fn part_1() -> usize {
    let trees = trees();
    trees
        .iter()
        .array_combinations()
        .filter(|[a, b]| a.x != b.x && a.y != b.y)
        .sorted_unstable()
        .map(|[&a, &b]| rectangle_corners(a, b))
        .filter(|[tl, tr, br, _]| (tr.x - tl.x) == (br.y - tr.y))
        .filter(|corners| corners.iter().all(|t| trees.contains(t)))
        .count()
        / 2
}

pub fn part_2() -> usize {
    0
}

fn trees() -> HashSet<Pt> {
    matrix_to_map(input())
        .into_iter()
        .filter(|(_, c)| *c == '#')
        .map(|(t, _)| t)
        .collect()
}

const EXAMPLE: &str = "\
    #.#.#\n\
    .....\n\
    #.#.#\n\
    .....\n\
    #.#.#";

fn input() -> Vec<Vec<char>> {
    Input::for_puzzle(2026, 3).into_terrain()
}

fn example() -> Vec<Vec<char>> {
    Input::for_example(EXAMPLE).into_terrain()
}
