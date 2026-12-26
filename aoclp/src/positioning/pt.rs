//! Provides [`Pt`], a representation of a point in 2D space.

use std::cmp::{max, min};
use std::collections::HashMap;
use std::convert::Infallible;
use std::fmt::{Debug, Display, Formatter};
use std::hash::Hash;
use std::ops::{Add, AddAssign, Mul, MulAssign, RangeBounds, Sub, SubAssign};
use std::str::FromStr;
use std::sync::OnceLock;

use strum::IntoEnumIterator;

use crate::captures::CapturesHelper;
use crate::num::{Signed, Zero, zero};
use crate::positioning::Point;
use crate::positioning::direction::MovementDirection;
use crate::positioning::direction::eight_points::Direction8;
use crate::positioning::direction::four_points::Direction4;
use crate::regex::Regex;

/// A point in 2D space.
#[derive(Debug, Default, Copy, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pt<T = i64> {
    /// X coordinate.
    pub x: T,

    /// Y coordinate.
    pub y: T,
}

impl<T> Pt<T> {
    /// Returns a [`Pt`] with `(x, y)` coordinates.
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T> Pt<T>
where
    Self: Add<Output = Self> + Copy,
    Direction4: MovementDirection<T>,
{
    /// Returns the four neighbours of this point (in all [directions])`
    ///
    /// [directions]: Direction4
    pub fn four_neighbours(self) -> impl Iterator<Item = Self> {
        Direction4::iter().map(move |dir| self + dir.displacement())
    }
}

impl<T> Pt<T>
where
    Self: Add<Output = Self> + Copy,
    Direction8: MovementDirection<T>,
{
    /// Returns the eight neighbours of this point (in all [directions])`
    ///
    /// [directions]: Direction8
    pub fn eight_neighbours(self) -> impl Iterator<Item = Self> {
        Direction8::iter().map(move |dir| self + dir.displacement())
    }
}

impl<T> Pt<T>
where
    T: PartialOrd,
{
    /// Checks if this point is within a given rectangular region of 2D
    /// space, as represented by the given X and Y bounds.
    ///
    /// ## Example
    ///
    /// ```
    /// # use aoclp::positioning::pt::Pt;
    /// #
    /// let pt = Pt::new(3, 7);
    /// assert!(pt.within(0..5, 3..13));
    /// assert!(!pt.within(0..7, 11..67));
    /// assert!(!pt.within(23..42, 0..17));
    /// assert!(!pt.within(0..2, 0..3));
    /// ```
    pub fn within<XR, YR>(&self, x_bounds: XR, y_bounds: YR) -> bool
    where
        XR: RangeBounds<T>,
        YR: RangeBounds<T>,
    {
        x_bounds.contains(&self.x) && y_bounds.contains(&self.y)
    }
}

impl<T> Point for Pt<T> {
    type Coord = T;
}

impl<T, U, V> From<(U, V)> for Pt<T>
where
    U: Into<T>,
    V: Into<T>,
{
    /// Converts from a 2-number tuple to a [`Pt`].
    fn from(value: (U, V)) -> Self {
        Self::new(value.0.into(), value.1.into())
    }
}

impl<T, U, V> From<Pt<T>> for (U, V)
where
    T: Into<U> + Into<V>,
{
    /// Converts from a [`Pt`] to a 2-number tuple.
    fn from(value: Pt<T>) -> Self {
        (value.x.into(), value.y.into())
    }
}

impl<T> FromStr for Pt<T>
where
    T: FromStr,
{
    type Err = Infallible;

    /// Parses a [`Pt`] from a string in the form `(x, y)`.
    /// Parentheses and whitespace are optional.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let re = REGEX.get_or_init(|| {
            Regex::new(r"\(?(?<x>-?\d+(?:\.\d*)?),\s*(?<y>-?\d+(?:\.\d*)?)\)?$").unwrap()
        });

        let captures = re
            .captures(s)
            .unwrap_or_else(|| panic!("invalid Pt value: {s}"));
        Ok(Self::new(captures.ez_get("x"), captures.ez_get("y")))
    }
}

impl<T> Display for Pt<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl<T> Add for Pt<T>
where
    T: Add<Output = T>,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T> AddAssign for Pt<T>
where
    T: AddAssign,
{
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<T> Sub for Pt<T>
where
    T: Sub<Output = T>,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<T> SubAssign for Pt<T>
where
    T: SubAssign,
{
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl<T> Mul<T> for Pt<T>
where
    T: Mul<Output = T> + Copy,
{
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl<T> MulAssign<T> for Pt<T>
where
    T: MulAssign + Copy,
{
    fn mul_assign(&mut self, rhs: T) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl<T> Zero for Pt<T>
where
    T: Zero,
{
    fn zero() -> Self {
        Self::new(zero(), zero())
    }

    fn is_zero(&self) -> bool {
        self.x.is_zero() && self.y.is_zero()
    }
}

/// Returns the [Manhattan distance] between two points in 2D space.
///
/// [Manhattan distance]: https://en.wikipedia.org/wiki/Taxicab_geometry
pub fn manhattan<T>(a: Pt<T>, b: Pt<T>) -> T
where
    T: Signed,
{
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

/// Given two arbitrary points `a` and `b` in 2D space, returns the point with the
/// minimum `x` and `y` values of `a` and `b`, and the point with the maximum
/// `x` and `y` values of `a` and `b`.
///
/// Put another way, if we see `a` and `b` as being any two opposite corners of a
/// rectangle, then this function returns the top-left and bottom-right corners of
/// that rectangle, in that order.
pub fn min_max<T>(a: Pt<T>, b: Pt<T>) -> (Pt<T>, Pt<T>)
where
    T: Ord + Copy,
{
    (Pt::new(min(a.x, b.x), min(a.y, b.y)), Pt::new(max(a.x, b.x), max(a.y, b.y)))
}

/// Given two points representing any two opposite corners of a rectangle in 2D space,
/// returns points representing the four corners of that rectangle, in this order:
///
/// - top-left
/// - top-right
/// - bottom-right
/// - bottom-left
pub fn rectangle_corners<T>(a: Pt<T>, b: Pt<T>) -> [Pt<T>; 4]
where
    T: Ord + Copy,
{
    [
        Pt::new(min(a.x, b.x), min(a.y, b.y)),
        Pt::new(max(a.x, b.x), min(a.y, b.y)),
        Pt::new(max(a.x, b.x), max(a.y, b.y)),
        Pt::new(min(a.x, b.x), max(a.y, b.y)),
    ]
}

/// Returns the size of the rectangle formed between two points in 2D space,
/// as if the points were two of the rectangle's opposing corners.
pub fn rectangular_area<T>(a: Pt<T>, b: Pt<T>) -> T
where
    T: Signed,
{
    ((a.x - b.x).abs() + T::one()) * ((a.y - b.y).abs() + T::one())
}

/// Given a two-dimensional matrix of elements, returns a map of
/// [`Pt`] associated with the element at that position in the matrix.
pub fn matrix_to_map<T, M, R, PT>(matrix: M) -> HashMap<Pt<PT>, T>
where
    M: IntoIterator<Item = R>,
    R: IntoIterator<Item = T>,
    PT: TryFrom<usize>,
    <PT as TryFrom<usize>>::Error: Debug,
    Pt<PT>: Copy + Hash + Eq,
{
    filtered_matrix_to_map(matrix, |_, _| true)
}

/// Given a two-dimensional matrix of elements, returns a map of
/// [`Pt`] associated with the element at that position in the matrix
/// for all elements for which the predicate `f` returns `true`.
pub fn filtered_matrix_to_map<T, M, R, PT, F>(matrix: M, f: F) -> HashMap<Pt<PT>, T>
where
    M: IntoIterator<Item = R>,
    R: IntoIterator<Item = T>,
    PT: TryFrom<usize>,
    <PT as TryFrom<usize>>::Error: Debug,
    Pt<PT>: Copy + Hash + Eq,
    F: FnMut(Pt<PT>, &T) -> bool + Clone,
{
    matrix
        .into_iter()
        .enumerate()
        .flat_map(|(y, row)| {
            let mut f = f.clone();
            row.into_iter()
                .enumerate()
                .map(move |(x, t)| (Pt::new(x.try_into().unwrap(), y.try_into().unwrap()), t))
                .filter(move |(pt, t)| f(*pt, t))
        })
        .collect()
}
