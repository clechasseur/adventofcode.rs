# `aoclp`

[![CI](https://github.com/clechasseur/adventofcode.rs/actions/workflows/ci.yml/badge.svg?branch=main&event=push)](https://github.com/clechasseur/adventofcode.rs/actions/workflows/ci.yml) [![codecov](https://codecov.io/gh/clechasseur/adventofcode.rs/graph/badge.svg?token=deVxW9nOm2)](https://codecov.io/gh/clechasseur/adventofcode.rs) [![Security audit](https://github.com/clechasseur/adventofcode.rs/actions/workflows/audit-check.yml/badge.svg?branch=main)](https://github.com/clechasseur/adventofcode.rs/actions/workflows/audit-check.yml) [![crates.io](https://img.shields.io/crates/v/aoclp.svg)](https://crates.io/crates/aoclp) [![downloads](https://img.shields.io/crates/d/aoclp.svg)](https://crates.io/crates/aoclp) [![docs.rs](https://img.shields.io/badge/docs-latest-blue.svg)](https://docs.rs/aoclp) [![Contributor Covenant](https://img.shields.io/badge/Contributor%20Covenant-2.1-4baaaa.svg)](../CODE_OF_CONDUCT.md)

A helper library for [Advent of Code](https://adventofcode.com/).

## Installing

Add `aoclp` to your dependencies:

```toml
[dependencies]
aoclp = "1.0.0"
```

or by running:

```shell
cargo add aoclp
```

## Getting puzzle input data

Puzzle data can be automatically downloaded and cached locally the first time.
This requires an Advent of Code session cookie.
Example:

```rust
use aoclp::aoc::Input;

fn input() -> Vec<i64> {
    // This requires the session cookie to be in the `AOCLP_AOC_SESSION`
    // environment variable, otherwise it needs to be passed via `session`.
    Input::for_puzzle(2026, 1).lines_into()
}
```

For more information, see [`Input`](https://docs.rs/aoclp/latest/aoclp/aoc/struct.Input.html).

## Building a solvers CLI application

The [`build_solvers`](https://docs.rs/aoclp/latest/aoclp/macro.build_solvers.html) macro can be used to build a map of solvers that can then be used to call them individually.
This can be used to build a CLI application to run your Advent of Code solutions.
For an example, see [this project](https://github.com/clechasseur/adventofcode.rs/tree/main/aoclp_solutions).

## Other utilities

This library includes several helpers for common tasks in AoC solutions.
For more information, refer to [the docs](https://docs.rs/aoclp).

## Advent of Code automation guidelines

This crate does follow the [automation guidelines](https://www.reddit.com/r/adventofcode/wiki/faqs/automation/) on the `/r/adventofcode` community wiki. Specifically:

- Outbound calls are throttled to every **2** minutes in [`Input`](https://docs.rs/aoclp/latest/aoclp/aoc/struct.Input.html)
- Once inputs are downloaded, they are cached locally
- If you suspect your input is corrupted, you can manually request a fresh copy using [`Input::force`](https://docs.rs/aoclp/1.0.0/aoclp/aoc/struct.Input.html#method.force)
- The `User-Agent` header used by [`Input`](https://docs.rs/aoclp/latest/aoclp/aoc/struct.Input.html) points to this repository and its author

## Minimum Rust version

`aoclp` currently builds on Rust 1.91.1 or newer.

## Contributing / Local development

For information about contributing to this project, see [CONTRIBUTING](../CONTRIBUTING.md).
For information regarding local development, see [DEVELOPMENT](../DEVELOPMENT.md).
