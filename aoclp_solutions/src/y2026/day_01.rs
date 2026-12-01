use aoclp::aoc::Input;
use itertools::Itertools;

pub fn part_1() -> usize {
    count_things(true)
}

pub fn part_2() -> usize {
    count_things(false)
}

fn input() -> Vec<usize> {
    Input::for_puzzle(2026, 1).lines_into()
}

fn count_things(most_common: bool) -> usize {
    input()
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by(|(_, cl), (_, cr)| {
            let mut cmp = cl.cmp(cr);
            if most_common {
                cmp = cmp.reverse();
            }
            cmp
        })
        .map(|(id, _)| id)
        .take(3)
        .product()
}
