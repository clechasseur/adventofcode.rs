use aoclp::aoc::Input;
use itertools::Itertools;

pub fn part_1() -> usize {
    let mut waypoints = waypoints().cycle().skip(1).enumerate();
    let program = input();

    for next in program {
        while waypoints.next().is_some_and(|(_, w)| w != next) {}
    }

    waypoints.next().unwrap().0
}

pub fn part_2() -> usize {
    let mut waypoints_order = waypoints().rev().cycle().skip(5).peekable();
    let mut waypoints = waypoints().cycle().enumerate().peekable();
    let mut program = input().into_iter().counts();

    while !program.is_empty() {
        let cur = waypoints.next().unwrap().1;
        while waypoints_order.peek().is_some_and(|w| *w != cur) {
            waypoints_order.next();
        }
        while waypoints_order
            .peek()
            .is_some_and(|w| !program.contains_key(w))
        {
            waypoints_order.next();
        }

        let next = waypoints_order.next().unwrap();
        while waypoints.peek().is_some_and(|(_, w)| *w != next) {
            waypoints.next();
        }

        let count = program.get_mut(&next).unwrap();
        *count -= 1;
        if *count == 0 {
            program.remove(&next);
        }
    }

    waypoints.next().unwrap().0
}

fn input() -> Vec<char> {
    Input::for_puzzle(2026, 2).into_string().chars().collect()
}

fn example() -> Vec<char> {
    vec!['r', 'y', 'b', 'r', 'y', 'b']
}

fn waypoints() -> impl DoubleEndedIterator<Item = char> + Clone {
    const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    WAYPOINTS.iter().copied()
}
