use std::collections::HashSet;
use std::str::FromStr;
use std::sync::OnceLock;

use aoclp::aoc::Input;
use aoclp::captures::CapturesHelper;
use aoclp::regex::Regex;
use itertools::Itertools;

pub fn part_1() -> u64 {
    numbers(&input(), Some(3)).into_iter().sum()
}

pub fn part_2() -> u64 {
    //numbers(&input(), None).into_iter().sum()
    0
}

fn numbers(buttons: &[Button], n: Option<usize>) -> HashSet<u64> {
    let mut numbers = HashSet::new();
    recursive_numbers(buttons, n, 0, 0, &mut numbers);
    numbers.into_iter().map(|(n, _)| n).collect()
}

fn recursive_numbers(
    buttons: &[Button],
    n: Option<usize>,
    v: u64,
    depth: usize,
    numbers: &mut HashSet<(u64, Option<usize>)>,
) {
    if n.is_some_and(|n| depth == n) {
        return;
    }

    for button in buttons {
        let new_v = button.apply(v);
        if new_v != v && numbers.insert((new_v, n.map(|_| depth))) {
            recursive_numbers(buttons, n, new_v, depth + 1, numbers);
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Button {
    Digit(u64),
    Mul(u64),
    Div(u64),
    Swap { from: u64, to: u64 },
    Oct,
    Bksp,
    Noop,
}

impl Button {
    fn apply(self, value: u64) -> u64 {
        let new_value = match (self, value) {
            (Self::Digit(a), 0) => a,
            (Self::Digit(a), v) => v * 10 + a,
            (Self::Mul(a), v) => v * a,
            (Self::Div(a), v) => v / a,
            (Self::Swap { from, to }, v) => {
                let from = from.to_string().chars().next().unwrap();
                let to = to.to_string().chars().next().unwrap();
                v.to_string()
                    .chars()
                    .map(|c| if c == from { to } else { c })
                    .join("")
                    .parse()
                    .unwrap()
            },
            (Self::Oct, v) => format!("{v:o}").parse().unwrap(),
            (Self::Bksp, v) => v / 10,
            (Self::Noop, v) => v,
        };

        if new_value < 10_000 { new_value } else { value }
    }
}

impl FromStr for Button {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[oct]" {
            return Ok(Self::Oct);
        } else if s == "[bksp]" {
            return Ok(Self::Bksp);
        }

        static REGEX: OnceLock<Regex> = OnceLock::new();
        let re = REGEX
            .get_or_init(|| Regex::new(r"^\[(?<op>[*/])?(?<a>\d+)(?:->(?<b>\d+))?]$").unwrap());

        let captures = re.captures(s).unwrap();
        let op = captures.name("op").map(|op| op.as_str());
        let a = captures.ez_get("a");
        let b = captures.name("b").map(|b| b.as_str().parse().unwrap());

        match (op, a, b) {
            (Some("*"), a, _) => Ok(Self::Mul(a)),
            (Some("/"), a, _) => Ok(Self::Div(a)),
            (Some(op), _, _) => panic!("invalid op: {op}"),
            (None, a, Some(b)) => Ok(Self::Swap { from: a, to: b }),
            (None, a, None) => Ok(Self::Digit(a)),
        }
    }
}

const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

fn input() -> Vec<Button> {
    Input::for_puzzle(2026, 5).split_into()
}

fn example() -> Vec<Button> {
    Input::for_example(EXAMPLE).split_into()
}
