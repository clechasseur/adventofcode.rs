//! Helper library for [Advent of Code].
//!
//! ## Features
//!
//! This library includes multiple helpers that can come in handy when implementing AoC solutions
//! in Rust. The main ones that should be useful are:
//!
//! - [`Input`]: Wrapper to download puzzle input automatically from the AoC website
//! - [`build_solvers`]: macro to generate a map of functions to solve puzzles per year/day/part
//! - [`Pt`]/[`Pt3d`]: Simple structs representing points to 2D or 3D space
//! - [`Direction4`]/[`Direction8`]: Enums representing movement directions in 2D space
//! - [`Turtle`]: A turtle moving in 2D space. Combines a [`Pt`] and a [`Direction`].
//! - [`dij::build`]: Implementation of [Dijkstra's pathfinding algorithm]
//!
//! ## API stability
//!
//! While efforts will be made to guarantee API stability via Semver version changes, the goal
//! of this crate is to be helpful for a programming puzzle event and thus might not have the
//! same kind of design as a Production-ready crate. Please do not use this crate to solve
//! Advent of Code puzzles in Production 😉
//!
//! [Advent of Code]: https://adventofcode.com/
//! [`Input`]: aoc::Input
//! [`Pt`]: positioning::pt::Pt
//! [`Pt3d`]: positioning::pt_3d::Pt3d
//! [`Direction4`]: positioning::direction::four_points::Direction4
//! [`Direction8`]: positioning::direction::eight_points::Direction8
//! [`Turtle`]: positioning::turtle::Turtle
//! [`Direction`]: positioning::direction::Direction
//! [`dij::build`]: mapping::dij::build
//! [Dijkstra's pathfinding algorithm]: https://en.wikipedia.org/wiki/Dijkstra%27s_algorithm

#![deny(missing_docs)]
#![deny(rustdoc::missing_crate_level_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![cfg_attr(aoclp_docsrs, feature(doc_cfg))]
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

pub mod aoc;
pub mod cache;
pub mod captures;
pub mod forth;
pub mod functional;
pub mod looping;
pub mod mapping;
pub mod positioning;
pub mod solvers;
pub mod str;

/// Error type used by this library.
///
/// Because this is meant to be a helper for local code, we use [`anyhow::Error`] for simplicity.
pub type Error = anyhow::Error;

/// Result type using our crate's [`Error`].
pub type Result<T> = anyhow::Result<T>;

pub use anyhow;
pub use num;
pub use pastey;
pub use regex;
