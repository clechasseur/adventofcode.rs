use aoclp::aoc::Input;
use itertools::Itertools;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part_1() -> usize {
    input()
        .into_iter()
        .fold((0, 0), |(mut pos, mut dist), w| {
            loop {
                pos = (pos + 1) % WAYPOINTS.len();
                dist += 1;
                if WAYPOINTS[pos] == w {
                    break (pos, dist);
                }
            }
        })
        .1
}

pub fn part_2() -> usize {
    const TARGETS: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];
    input()
        .into_iter()
        .map(|w| TARGETS.iter().position(|t| *t == w).unwrap())
        .sorted_unstable()
        .dedup_with_count()
        .fold((0, 0), |(dist, p), (c, tp)| {
            let delta = WAYPOINTS.len() - (tp - p) + (c - 1) * WAYPOINTS.len();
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
