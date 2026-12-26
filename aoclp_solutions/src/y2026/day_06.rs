use std::str::FromStr;
use std::sync::OnceLock;

use aoclp::anyhow::Context;
use aoclp::aoc::Input;
use aoclp::captures::CapturesHelper;
use aoclp::regex::Regex;

pub fn part_1() -> usize {
    input().len()
}

pub fn part_2() -> usize {
    0
}

fn input() -> Vec<Instruction> {
    Input::for_puzzle(2026, 6).lines_into()
}

#[derive(Debug, Clone)]
struct Instruction {
    id: usize,
    connections: Vec<usize>,
}

impl FromStr for Instruction {
    type Err = aoclp::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let re = REGEX.get_or_init(|| Regex::new(r"^(?<id>\d+)-(?<conns>\d+(?:,\d+)*)$").unwrap());

        let captures = re
            .captures(s)
            .with_context(|| format!("invalid instruction: {s}"))?;
        Ok(Self {
            id: captures.ez_get("id"),
            connections: captures["conns"]
                .split(",")
                .map(|c| {
                    c.parse::<usize>()
                        .with_context(|| format!("invalid connection id: {c}"))
                })
                .collect::<Result<_, _>>()?,
        })
    }
}
