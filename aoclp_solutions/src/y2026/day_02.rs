use std::cmp::Reverse;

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
    let mut program = input().into_iter().counts();
    let mut pos = 0;
    let mut dist = 0;

    loop {
        if program.is_empty() {
            break;
        }

        let (next, target_pos, target_dist) = program
            .keys()
            .map(|w| {
                let target_pos = WAYPOINTS.iter().position(|wp| wp == w).unwrap();
                let target_dist = if target_pos > pos {
                    target_pos - pos
                } else {
                    WAYPOINTS.len() - (pos - target_pos)
                };
                (*w, target_pos, target_dist)
            })
            .sorted_unstable_by_key(|(_, _, dist)| Reverse(*dist))
            .next()
            .unwrap();

        let count = program.get_mut(&next).unwrap();
        *count -= 1;
        if *count == 0 {
            program.remove(&next);
        }
        pos = target_pos;
        dist += target_dist;
    }

    dist
}

fn input() -> Vec<char> {
    Input::for_puzzle(2026, 2).into_string().chars().collect()
}

fn example() -> Vec<char> {
    vec!['r', 'y', 'b', 'r', 'y', 'b']
}
