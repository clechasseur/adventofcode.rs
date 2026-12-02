use std::iter::once;

use aoclp::aoc::Input;
use itertools::Itertools;

pub fn part_1() -> usize {
    const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    once('r')
        .chain(input())
        .map(|w| WAYPOINTS.iter().position(|t| *t == w).unwrap())
        .tuple_windows()
        .map(
            |(p, tp)| {
                if tp == p { WAYPOINTS.len() } else { (WAYPOINTS.len() + tp - p) % WAYPOINTS.len() }
            },
        )
        .sum()
}

pub fn part_2() -> usize {
    const TARGETS: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];
    input()
        .into_iter()
        .map(|w| TARGETS.iter().position(|t| *t == w).unwrap())
        .sorted_unstable()
        .dedup_with_count()
        .fold((0, 0), |(dist, p), (c, tp)| {
            let delta = TARGETS.len() - (tp - p) + (c - 1) * TARGETS.len();
            (dist + delta, tp)
        })
        .0
}

fn input() -> Vec<char> {
    Input::for_puzzle(2026, 2).into_string().chars().collect()
}

fn example() -> Vec<char> {
    vec!['r', 'y', 'b', 'r', 'y', 'b']
}
