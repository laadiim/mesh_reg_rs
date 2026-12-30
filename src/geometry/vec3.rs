//! A three component vector of doubles

use std::ops::{Add, Div, Index, Mul, Neg, Sub};

/// A three component vector in double precision
///
/// Curvature estimation subtracts nearly equal vectors,
/// single precision would not be enough
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const UNIT_X: Self = Self::new(1.0, 0.0, 0.0);
    pub const UNIT_Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const UNIT_Z: Self = Self::new(0.0, 0.0, 1.0);

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// Returns length of the vector squared
    /// Prefer over length for comparisions, since no square root is involved
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn distance_to(self, other: Self) -> f64 {
        (self - other).length()
    }

    pub fn distance_to_squared(self, other: Self) -> f64 {
        (self - other).length_squared()
    }

    pub fn normalized(self) -> Self {
        let length_squared = self.length_squared();
        if length_squared > 0.0 {
            self / length_squared.sqrt()
        } else {
            Self::ZERO
        }
    }

    pub fn is_usable_direction(self) -> bool {
        let length_squared = self.length_squared();
        length_squared > 0.0 && length_squared.is_finite()
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    /// Component-wise minimum of two vectors, NaN stays NaN
    pub fn min(self, other: Self) -> Self {
        Self::new(
            min_keeping_nan(self.x, other.x),
            min_keeping_nan(self.y, other.y),
            min_keeping_nan(self.z, other.z),
        )
    }

    /// Component-wise maximum of two vectors, NaN stays NaN
    pub fn max(self, other: Self) -> Self {
        Self::new(
            max_keeping_nan(self.x, other.x),
            max_keeping_nan(self.y, other.y),
            max_keeping_nan(self.z, other.z),
        )
    }

    pub fn lerp(self, other: Self, t: f64) -> Self {
        self + (other - self) * t
    }

    /// The unsigned angle between two vectors, in radians.
    ///
    /// `acos(dot)` loses precision near 0 and π; this form is accurate everywhere.
    pub fn angle_between(self, other: Self) -> f64 {
        self.cross(other).length().atan2(self.dot(other))
    }

    /// The signed angle from `self` to `to` about the unit vector `axis` (right-hand rule).
    pub fn signed_angle(self, to: Self, axis: Self) -> f64 {
        self.cross(to).dot(axis).atan2(self.dot(to))
    }

    /// Rotates by `angle` radians about the unit vector `axis` (Rodrigues' formula).
    pub fn rotate(self, axis: Self, angle: f64) -> Self {
        let (sin, cos) = angle.sin_cos();
        self * cos + axis.cross(self) * sin + axis * (axis.dot(self) * (1.0 - cos))
    }

    /// Applies the smallest rotation that takes `from_normal` onto `to_normal`.
    /// Both normals must have unit length.
    ///
    /// The line tracer uses it to carry a direction from one triangle to the next.
    pub fn transport_between_normals(self, from_normal: Self, to_normal: Self) -> Self {
        let axis = from_normal.cross(to_normal);
        let sin_angle = axis.length();
        let cos_angle = from_normal.dot(to_normal);

        if sin_angle < 1e-12 {
            if cos_angle > 0.0 {
                return self;
            }

            // Opposite normals have no unique smallest rotation, so pick a repeatable axis.
            return self.rotate(from_normal.any_orthogonal(), std::f64::consts::PI);
        }

        self.rotate(axis / sin_angle, sin_angle.atan2(cos_angle))
    }

    /// Some unit vector perpendicular to this one; the same input gives the same result.
    ///
    /// Crossing with the least aligned world axis keeps the product well away from zero.
    pub fn any_orthogonal(self) -> Self {
        let (x, y, z) = (self.x.abs(), self.y.abs(), self.z.abs());

        let least_aligned = if x <= y && x <= z {
            Self::UNIT_X
        } else if y <= z {
            Self::UNIT_Y
        } else {
            Self::UNIT_Z
        };

        self.cross(least_aligned).normalized()
    }
}

// f64::min and f64::max drop a NaN; C#'s Math.Min and Math.Max keep it.
fn min_keeping_nan(a: f64, b: f64) -> f64 {
    if a < b || a.is_nan() { a } else { b }
}

fn max_keeping_nan(a: f64, b: f64) -> f64 {
    if a > b || a.is_nan() { a } else { b }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

/// vector * number
impl Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}

/// number * vector
impl Mul<Vec3> for f64 {
    type Output = Vec3;

    fn mul(self, v: Vec3) -> Vec3 {
        v * self
    }
}

impl Div<f64> for Vec3 {
    type Output = Self;

    fn div(self, s: f64) -> Self {
        self * (1.0 / s)
    }
}

impl Index<usize> for Vec3 {
    type Output = f64;

    fn index(&self, axis: usize) -> &f64 {
        match axis {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => panic!("Index out of range: axis must be 0, 1, 2, got {axis}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    const TOLERANCE: f64 = 1e-12;

    #[test]
    fn dot_of_perpendicular_vectors_is_zero() {
        assert_eq!(Vec3::UNIT_X.dot(Vec3::UNIT_Y), 0.0);
    }

    #[test]
    fn cross_follows_the_right_hand_rule() {
        assert_eq!(Vec3::UNIT_X.cross(Vec3::UNIT_Y), Vec3::UNIT_Z);
    }

    #[test]
    fn normalizing_zero_gives_zero_not_nan() {
        let result = Vec3::ZERO.normalized();
        assert_eq!(result, Vec3::ZERO);
        assert!(!result.is_usable_direction());
    }

    #[test]
    fn min_and_max_keep_nan() {
        let bad = Vec3::new(f64::NAN, 0.0, 0.0);
        assert!(bad.min(Vec3::ZERO).x.is_nan());
        assert!(Vec3::ZERO.min(bad).x.is_nan());
        assert!(bad.max(Vec3::ZERO).x.is_nan());
        assert!(Vec3::ZERO.max(bad).x.is_nan());
    }

    #[test]
    fn any_orthogonal_is_unit_and_perpendicular() {
        for v in [
            Vec3::UNIT_X,
            Vec3::UNIT_Y,
            Vec3::UNIT_Z,
            Vec3::new(1.0, -2.0, 3.0),
        ] {
            let result = v.any_orthogonal();
            assert!((result.length() - 1.0).abs() < TOLERANCE);
            assert!(result.dot(v).abs() < TOLERANCE);
        }
    }

    #[test]
    fn signed_angle_changes_sign_with_the_axis() {
        let (x, y, z) = (Vec3::UNIT_X, Vec3::UNIT_Y, Vec3::UNIT_Z);
        assert!((x.signed_angle(y, z) - FRAC_PI_2).abs() < TOLERANCE);
        assert!((x.signed_angle(y, -z) + FRAC_PI_2).abs() < TOLERANCE);
    }

    #[test]
    fn quarter_turn_about_z_takes_x_to_y() {
        let result = Vec3::UNIT_X.rotate(Vec3::UNIT_Z, FRAC_PI_2);
        assert!(result.distance_to(Vec3::UNIT_Y) < TOLERANCE);
    }

    #[test]
    fn transport_takes_one_normal_onto_the_other() {
        let from = Vec3::UNIT_Z;
        for to in [Vec3::UNIT_Z, Vec3::UNIT_X, -Vec3::UNIT_Z] {
            let result = from.transport_between_normals(from, to);
            assert!(result.distance_to(to) < TOLERANCE);
        }
    }
}
