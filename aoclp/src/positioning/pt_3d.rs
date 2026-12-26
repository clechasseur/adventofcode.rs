//! Provides [`Pt3d`], a representation of a point in 3D space.

use std::convert::Infallible;
use std::fmt::{Display, Formatter};
use std::ops::{Add, AddAssign, RangeBounds, Sub, SubAssign};
use std::str::FromStr;
use std::sync::OnceLock;

use num::{NumCast, cast};

use crate::captures::CapturesHelper;
use crate::num::{Signed, Zero, zero};
use crate::positioning::Point;
use crate::regex::Regex;

/// A point in 3D space.
#[derive(Debug, Default, Copy, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pt3d<T = i64> {
    /// X coordinate.
    pub x: T,

    /// Y coordinate.
    pub y: T,

    /// Z coordinate.
    pub z: T,
}

impl<T> Pt3d<T> {
    /// Returns a new [`Pt3d`] with `(x, y, z)` coordinates.
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
}

impl<T> Pt3d<T>
where
    T: PartialOrd,
{
    /// Checks if this point is within a given square region of 3D
    /// space, as represented by the given X, Y and Z bounds.
    ///
    /// ## Example
    ///
    /// ```
    /// # use aoclp::positioning::pt_3d::Pt3d;
    /// #
    /// let pt = Pt3d::new(3, 7, 4);
    /// assert!(pt.within(0..5, 3..13, 2..7));
    /// assert!(!pt.within(0..7, 2..19, 7..10));
    /// assert!(!pt.within(1..6, 11..67, 1..9));
    /// assert!(!pt.within(23..42, 0..17, 1..11));
    /// assert!(!pt.within(1..7, 0..3, 8..10));
    /// assert!(!pt.within(4..18, 5..8, 1..3));
    /// assert!(!pt.within(0..2, 14..41, 1..99));
    /// assert!(!pt.within(100..200, 300..400, 500..600));
    /// ```
    pub fn within<XR, YR, ZR>(&self, x_bounds: XR, y_bounds: YR, z_bounds: ZR) -> bool
    where
        XR: RangeBounds<T>,
        YR: RangeBounds<T>,
        ZR: RangeBounds<T>,
    {
        x_bounds.contains(&self.x) && y_bounds.contains(&self.y) && z_bounds.contains(&self.z)
    }
}

impl<T> Pt3d<T>
where
    T: NumCast,
{
    /// Casts this [`Pt3d`]'s coordinates to another numeric type.
    ///
    /// # Example
    ///
    /// ```
    /// # use aoclp::positioning::pt_3d::Pt3d;
    /// #
    /// let p: Pt3d<i32> = Pt3d::new(42, 23, 11);
    /// let fp: Pt3d<f64> = p.cast();
    /// assert_eq!(Pt3d::new(42.0, 23.0, 11.0), fp);
    /// ```
    pub fn cast<U>(self) -> Pt3d<U>
    where
        U: NumCast,
    {
        Pt3d::new(cast(self.x).unwrap(), cast(self.y).unwrap(), cast(self.z).unwrap())
    }
}

impl<T> Point for Pt3d<T> {
    type Coord = T;
}

impl<T, U, V, W> From<(U, V, W)> for Pt3d<T>
where
    U: Into<T>,
    V: Into<T>,
    W: Into<T>,
{
    /// Converts form a 3-number tuple to a [`Pt3d`].
    fn from(value: (U, V, W)) -> Self {
        Self::new(value.0.into(), value.1.into(), value.2.into())
    }
}

impl<T, U, V, W> From<Pt3d<T>> for (U, V, W)
where
    T: Into<U> + Into<V> + Into<W>,
{
    /// Converts from a [`Pt3d`] to a 3-number tuple.
    fn from(value: Pt3d<T>) -> Self {
        (value.x.into(), value.y.into(), value.z.into())
    }
}

impl<T> FromStr for Pt3d<T>
where
    T: FromStr,
{
    type Err = Infallible;

    /// Parses a [`Pt3d`] from a string in the form `(x, y, z)`.
    /// Parentheses and whitespace are optional.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static REGEX: OnceLock<Regex> = OnceLock::new();
        let re = REGEX.get_or_init(|| {
            Regex::new(
                r"\(?(?<x>-?\d+(?:\.\d*)?),\s*(?<y>-?\d+(?:\.\d*)?),\s*(?<z>-?\d+(?:\.\d*)?)\)?$",
            )
            .unwrap()
        });

        let captures = re
            .captures(s)
            .unwrap_or_else(|| panic!("invalid Pt3d value: {s}"));
        Ok(Self::new(captures.ez_get("x"), captures.ez_get("y"), captures.ez_get("z")))
    }
}

impl<T> Display for Pt3d<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl<T> Add for Pt3d<T>
where
    T: Add<Output = T>,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl<T> AddAssign for Pt3d<T>
where
    T: AddAssign,
{
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl<T> Sub for Pt3d<T>
where
    T: Sub<Output = T>,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl<T> SubAssign for Pt3d<T>
where
    T: SubAssign,
{
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl<T> Zero for Pt3d<T>
where
    T: Zero,
{
    fn zero() -> Self {
        Self::new(zero(), zero(), zero())
    }

    fn is_zero(&self) -> bool {
        self.x.is_zero() && self.y.is_zero() && self.z.is_zero()
    }
}

/// Returns the [Manhattan distance] between two points in 3D space.
///
/// [Manhattan distance]: https://en.wikipedia.org/wiki/Taxicab_geometry
pub fn manhattan<T>(a: Pt3d<T>, b: Pt3d<T>) -> T
where
    T: Signed,
{
    (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs()
}

/// Returns the square of the [Euclidean distance] between two points in 3D space.
///
/// [Euclidean distance]: https://en.wikipedia.org/wiki/Euclidean_distance
pub fn euclidean_squared<T>(a: Pt3d<T>, b: Pt3d<T>) -> T
where
    T: Signed + Clone,
{
    let (x, y, z) = ((a.x - b.x).abs(), (a.y - b.y).abs(), (a.z - b.z).abs());
    (x.clone() * x) + (y.clone() * y) + (z.clone() * z)
}
