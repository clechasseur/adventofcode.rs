use aoclp::aoc::Input;
use itertools::Itertools;

pub fn part_1() -> usize {
    const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    input()
        .into_iter()
        .fold((0, 0), |(dist, p), w| {
            let tp = WAYPOINTS.iter().position(|t| *t == w).unwrap();
            let delta = (WAYPOINTS.len() + tp - p) % WAYPOINTS.len();
            let delta = if delta != 0 { delta } else { WAYPOINTS.len() };
            (dist + delta, tp)
        })
        .0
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
