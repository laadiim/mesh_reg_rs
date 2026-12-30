//! 3x3 matrices, mainly for rotations.

use std::array;
use std::ops::{Add, Index, Mul, Sub};

use super::Vec3;

/// A 3x3 matrix in double precision, stored as three rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub rows: [Vec3; 3],
}

impl Mat3 {
    pub const ZERO: Self = Self::from_rows([Vec3::ZERO; 3]);
    pub const IDENTITY: Self = Self::from_rows([Vec3::UNIT_X, Vec3::UNIT_Y, Vec3::UNIT_Z]);

    pub const fn from_rows(rows: [Vec3; 3]) -> Self {
        Self { rows }
    }

    /// The outer product: a matrix whose element `(i, j)` is `a[i] * b[j]`.
    pub fn outer(a: Vec3, b: Vec3) -> Self {
        Self::from_rows([b * a.x, b * a.y, b * a.z])
    }

    /// The rotation by `angle` radians about the unit vector `axis` (right-hand rule).
    ///
    /// Rodrigues' formula, the same one `Vec3::rotate` applies to a single vector.
    pub fn from_axis_angle(axis: Vec3, angle: f64) -> Self {
        let (sin, cos) = angle.sin_cos();
        let k = 1.0 - cos;
        let Vec3 { x, y, z } = axis;

        Self::from_rows([
            Vec3::new(cos + x * x * k, x * y * k - z * sin, x * z * k + y * sin),
            Vec3::new(y * x * k + z * sin, cos + y * y * k, y * z * k - x * sin),
            Vec3::new(z * x * k - y * sin, z * y * k + x * sin, cos + z * z * k),
        ])
    }

    /// The rotation described by the quaternion `w + x·i + y·j + z·k`.
    ///
    /// The length does not matter: any multiple gives the same rotation, the negative included.
    /// A zero quaternion gives the identity rather than NaN.
    pub fn from_quaternion(w: f64, x: f64, y: f64, z: f64) -> Self {
        let norm = w * w + x * x + y * y + z * z;
        if norm <= 0.0 || !norm.is_finite() {
            return Self::IDENTITY;
        }

        let s = 2.0 / norm;
        let (wx, wy, wz) = (s * w * x, s * w * y, s * w * z);
        let (xx, xy, xz) = (s * x * x, s * x * y, s * x * z);
        let (yy, yz, zz) = (s * y * y, s * y * z, s * z * z);

        Self::from_rows([
            Vec3::new(1.0 - (yy + zz), xy - wz, xz + wy),
            Vec3::new(xy + wz, 1.0 - (xx + zz), yz - wx),
            Vec3::new(xz - wy, yz + wx, 1.0 - (xx + yy)),
        ])
    }

    /// The matrix with rows and columns swapped. For a rotation this is its inverse.
    pub fn transpose(self) -> Self {
        let [a, b, c] = self.rows;
        Self::from_rows([
            Vec3::new(a.x, b.x, c.x),
            Vec3::new(a.y, b.y, c.y),
            Vec3::new(a.z, b.z, c.z),
        ])
    }

    pub fn trace(self) -> f64 {
        self[(0, 0)] + self[(1, 1)] + self[(2, 2)]
    }

    /// The factor by which the matrix scales volumes; 1 for a rotation, -1 for a reflection.
    pub fn determinant(self) -> f64 {
        let [a, b, c] = self.rows;
        a.dot(b.cross(c))
    }

    /// The sum of the products of matching elements, equal to the trace of `selfᵀ * other`.
    pub fn frobenius_dot(self, other: Self) -> f64 {
        // Added one by one in the same order as in C#, so that the rounding matches too.
        let mut sum = 0.0;
        for row in 0..3 {
            for column in 0..3 {
                sum += self[(row, column)] * other[(row, column)];
            }
        }
        sum
    }

    pub fn is_finite(self) -> bool {
        self.rows.iter().all(|row| row.is_finite())
    }
}

/// Element access as `m[(row, column)]`, counted from 0.
impl Index<(usize, usize)> for Mat3 {
    type Output = f64;

    fn index(&self, (row, column): (usize, usize)) -> &f64 {
        &self.rows[row][column]
    }
}

impl Add for Mat3 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::from_rows(array::from_fn(|i| self.rows[i] + other.rows[i]))
    }
}

impl Sub for Mat3 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::from_rows(array::from_fn(|i| self.rows[i] - other.rows[i]))
    }
}

/// matrix * vector
impl Mul<Vec3> for Mat3 {
    type Output = Vec3;

    fn mul(self, v: Vec3) -> Vec3 {
        let [a, b, c] = self.rows;
        Vec3::new(a.dot(v), b.dot(v), c.dot(v))
    }
}

/// matrix * matrix
impl Mul for Mat3 {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        let [a, b, c] = other.transpose().rows;
        Self::from_rows(
            self.rows
                .map(|row| Vec3::new(row.dot(a), row.dot(b), row.dot(c))),
        )
    }
}

/// matrix * number
impl Mul<f64> for Mat3 {
    type Output = Self;

    fn mul(self, s: f64) -> Self {
        Self::from_rows(self.rows.map(|row| row * s))
    }
}

/// number * matrix
impl Mul<Mat3> for f64 {
    type Output = Mat3;

    fn mul(self, m: Mat3) -> Mat3 {
        m * self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    fn axis() -> Vec3 {
        Vec3::new(1.0, 2.0, 3.0).normalized()
    }

    fn sample() -> Mat3 {
        Mat3::from_rows([
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(4.0, 5.0, 6.0),
            Vec3::new(7.0, 8.0, 10.0),
        ])
    }

    fn assert_close(actual: Mat3, expected: Mat3) {
        let difference = actual - expected;
        assert!(
            difference.frobenius_dot(difference).sqrt() <= TOLERANCE,
            "expected {expected:?}, got {actual:?}"
        );
    }

    #[test]
    fn index_is_row_then_column() {
        assert_eq!(sample()[(1, 2)], 6.0);
        assert_eq!(sample().transpose()[(2, 1)], 6.0);
    }

    #[test]
    fn trace_and_determinant_match_values_worked_out_by_hand() {
        assert_eq!(sample().trace(), 16.0);
        assert_eq!(sample().determinant(), -3.0);
    }

    #[test]
    fn sums_and_multiples_work_element_by_element() {
        let m = sample();
        assert_eq!(m + m, m * 2.0);
        assert_eq!(m - m, Mat3::ZERO);
        assert_eq!(m.frobenius_dot(m), 304.0);
    }

    #[test]
    fn product_applies_the_right_matrix_first() {
        let a = sample();
        let b = Mat3::from_axis_angle(axis(), 0.4);
        let v = Vec3::new(4.0, -3.0, 2.0);
        assert!(((a * b) * v).distance_to(a * (b * v)) < TOLERANCE);
    }

    #[test]
    fn outer_product_has_a_down_and_b_across() {
        let m = Mat3::outer(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(m.rows[0], Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(m.rows[2], Vec3::new(12.0, 15.0, 18.0));
    }

    #[test]
    fn axis_angle_rotates_like_vec3_rotate() {
        let rotation = Mat3::from_axis_angle(axis(), 0.7);
        for p in [
            Vec3::ZERO,
            Vec3::UNIT_X,
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, 3.0),
            Vec3::new(-1.5, 2.5, 0.5),
            Vec3::new(4.0, -3.0, 2.0),
        ] {
            assert!((rotation * p).distance_to(p.rotate(axis(), 0.7)) < TOLERANCE);
        }
    }

    #[test]
    fn quaternion_holds_half_the_angle_and_any_multiple_is_the_same() {
        let expected = Mat3::from_axis_angle(axis(), 0.7);
        let (sin, cos) = 0.35_f64.sin_cos();
        let v = axis() * sin;

        for scale in [1.0, -1.0, 3.0] {
            let rotation =
                Mat3::from_quaternion(scale * cos, scale * v.x, scale * v.y, scale * v.z);
            assert_close(rotation, expected);
        }
    }

    #[test]
    fn zero_quaternion_gives_the_identity_not_nan() {
        assert_eq!(Mat3::from_quaternion(0.0, 0.0, 0.0, 0.0), Mat3::IDENTITY);
    }

    #[test]
    fn rotation_is_undone_by_its_transpose_and_keeps_volume() {
        let rotation = Mat3::from_axis_angle(axis(), 2.1);
        assert_close(rotation * rotation.transpose(), Mat3::IDENTITY);
        assert!((rotation.determinant() - 1.0).abs() < TOLERANCE);
    }
}
