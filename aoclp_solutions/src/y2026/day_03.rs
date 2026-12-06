use std::collections::HashSet;
use std::iter::successors;

use aoclp::aoc::Input;
use aoclp::positioning::direction::MovementDirection;
use aoclp::positioning::direction::four_points::Direction4;
use aoclp::positioning::pt::{Pt, matrix_to_map, rectangle_corners};
use itertools::Itertools;

pub fn part_1() -> usize {
    let trees = trees(&input());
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
    let map = input();
    let width = map[0].len() as i64;
    let height = map.len() as i64;
    let trees = trees(&map);
    let sorted_trees = trees.iter().copied().sorted_unstable().collect_vec();

    sorted_trees
        .iter()
        .flat_map(|&tl| {
            let trees = &trees;
            angles(tl, width, height)
                .flat_map(move |angle| line(tl, angle, width, height).skip(1))
                .filter(|pt| trees.contains(pt))
                .filter_map(move |tr| {
                    let dist = tr - tl;
                    let right_turn = Pt::new(-dist.y, dist.x);
                    let (br, bl) = (tr + right_turn, tl + right_turn);
                    if trees.contains(&br) && trees.contains(&bl) {
                        Some([tl, tr, br, bl])
                    } else {
                        None
                    }
                })
        })
        .map(|mut corners| {
            corners.sort_unstable();
            corners
        })
        .collect::<HashSet<_>>()
        .len()
}

fn trees(input: &Vec<Vec<char>>) -> HashSet<Pt> {
    matrix_to_map(input)
        .into_iter()
        .filter(|(_, c)| **c == '#')
        .map(|(t, _)| t)
        .collect()
}

fn angles(start: Pt, width: i64, height: i64) -> impl Iterator<Item = Pt> {
    let initial = Pt::new(1, -start.y);

    successors(Some(initial), move |&prev| {
        let mut next = prev + Direction4::Down.displacement();
        if next.y == height {
            next = Pt::new(prev.x + 1, initial.y);
        }
        if next.x < width { Some(next) } else { None }
    })
}

fn line(start: Pt, step: Pt, width: i64, height: i64) -> impl Iterator<Item = Pt> {
    let x_bounds = 0..width;
    let y_bounds = 0..height;

    successors(Some(start), move |&prev| {
        if x_bounds.contains(&prev.x) && y_bounds.contains(&prev.y) {
            Some(prev + step)
        } else {
            None
        }
    })
}

const EXAMPLE_1: &str = "\
    #.#.#\n\
    .....\n\
    #.#.#\n\
    .....\n\
    #.#.#";

const EXAMPLE_2: &str = "\
    ..#....\n\
    ....#..\n\
    .#....#\n\
    ...#...\n\
    #....#.\n\
    ..#....\n\
    ....#..";

fn input() -> Vec<Vec<char>> {
    Input::for_puzzle(2026, 3).into_terrain()
}

fn example_1() -> Vec<Vec<char>> {
    Input::for_example(EXAMPLE_1).into_terrain()
}

fn example_2() -> Vec<Vec<char>> {
    Input::for_example(EXAMPLE_2).into_terrain()
}
