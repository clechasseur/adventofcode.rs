//! Helpers dealing with direction of movement or facing.
//!
//! Defines the generic [`Direction`] and [`MovementDirection`].
//! For concrete implementation, see [`Direction4`] and [`Direction8`].
//!
//! [`Direction4`]: four_points::Direction4
//! [`Direction8`]: eight_points::Direction8

pub mod eight_points;
pub mod four_points;

use crate::positioning::pt::Pt;

/// Trait implemented by enums defining directions for movement or facing.
///
/// See [`Direction4`] and [`Direction8`].
///
/// [`Direction4`]: four_points::Direction4
/// [`Direction8`]: eight_points::Direction8
pub trait Direction {
    fn turn_left(&self) -> Self;
    fn turn_right(&self) -> Self;
    fn turn_around(&self) -> Self;
}

pub trait MovementDirection<T>: Direction {
    fn displacement(&self) -> Pt<T>;
}
