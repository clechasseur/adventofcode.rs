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

/// Trait implemented by enums defining directions for facing.
///
/// See [`Direction4`] and [`Direction8`].
///
/// [`Direction4`]: four_points::Direction4
/// [`Direction8`]: eight_points::Direction8
pub trait Direction {
    /// Returns the direction faced when turning to the left from this direction.
    fn turn_left(&self) -> Self;

    /// Returns the direction faced when turning to the right from this direction.
    fn turn_right(&self) -> Self;

    /// Returns the direction faced when turning around from this direction.
    fn turn_around(&self) -> Self;
}

/// Sub-trait of [`Direction`] for enums defining directions for movement.
///
/// See [`Direction4`] and [`Direction8`].
///
/// [`Direction4`]: four_points::Direction4
/// [`Direction8`]: eight_points::Direction8
pub trait MovementDirection<T>: Direction {
    /// Returns a [`Pt`] that represents the "displacement" one would do if
    /// moving one "unit" in this direction.
    ///
    /// For example, when facing right, moving one "unit" would increase
    /// our position's x coordinate by 1, which means this would return `(1, 0)`.
    fn displacement(&self) -> Pt<T>;
}
