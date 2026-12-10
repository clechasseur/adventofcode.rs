use std::collections::{HashSet, VecDeque};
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
    numbers(&input(), None).into_iter().sum()
}

fn numbers(buttons: &[Button], max_presses: Option<usize>) -> HashSet<u64> {
    let mut numbers = HashSet::new();
    let mut q = VecDeque::new();
    numbers.insert((0, max_presses.map(|_| 0)));
    q.push_back((0, max_presses.map(|_| 0)));

    while let Some((v, presses)) = q.pop_front() {
        let new_presses = match (presses, max_presses) {
            (Some(p), Some(m)) if p == m => continue,
            (Some(p), _) => Some(p + 1),
            (None, _) => None,
        };

        for b in buttons {
            let new_v = b.apply(v);
            if numbers.insert((new_v, new_presses)) {
                q.push_back((new_v, new_presses));
            }
        }
    }

    numbers.into_iter().map(|(n, _)| n).collect()
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Button {
    Digit(u64),
    Mul(u64),
    Div(u64),
    Swap { from: char, to: char },
    Oct,
    Bksp,
}

impl Button {
    fn apply(self, value: u64) -> u64 {
        let new_value = match (self, value) {
            (Self::Digit(a), v) => v * 10 + a,
            (Self::Mul(a), v) => v * a,
            (Self::Div(a), v) => v / a,
            (Self::Swap { from, to }, v) => v
                .to_string()
                .chars()
                .map(|c| if c == from { to } else { c })
                .join("")
                .parse()
                .unwrap(),
            (Self::Oct, v) => format!("{v:o}").parse().unwrap(),
            (Self::Bksp, v) => v / 10,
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
        let re =
            REGEX.get_or_init(|| Regex::new(r"^\[(?<op>[*/])?(?<a>\d+)(?:->(?<b>\d))?]$").unwrap());

        let captures = re.captures(s).unwrap();
        let op = captures.name("op").map(|op| op.as_str());
        let a = captures.ez_get("a");
        let b = captures
            .name("b")
            .map(|b| b.as_str().chars().next().unwrap());

        match (op, a, b) {
            (Some("*"), a, _) => Ok(Self::Mul(a)),
            (Some("/"), a, _) => Ok(Self::Div(a)),
            (Some(op), _, _) => panic!("invalid op: {op}"),
            (None, a, Some(b)) => {
                Ok(Self::Swap { from: char::from_digit(a as u32, 10).unwrap(), to: b })
            },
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
