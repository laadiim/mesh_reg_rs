//! Symetric 2x2 matrices and their eigenvalues

use std::ops::{Add, Mul};

/// A symmetric 2x2 matrix `[[a, b], [b, c]]`.
///
/// It holds the shape operator of a surface in a tangent frame: the eigenvalues are the
/// principal curvatures and the eigenvectors the principal directions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sym2x2 {
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

/// The eigenvalues of a `Sym2x2`, with `max >= min`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eigen2x2 {
    pub max: f64,
    pub min: f64,
    /// Angle in radians from the first axis to the eigenvector belonging to `max`.
    pub angle_max: f64,
}

impl Sym2x2 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const fn new(a: f64, b: f64, c: f64) -> Self {
        Self { a, b, c }
    }

    pub fn trace(self) -> f64 {
        self.a + self.c
    }

    pub fn determinant(self) -> f64 {
        self.a * self.c - self.b * self.b
    }

    pub fn is_finite(self) -> bool {
        self.a.is_finite() && self.b.is_finite() && self.c.is_finite()
    }

    /// Eigenvalues and the direction of the larger one.
    ///
    /// On a plane (all zero) and on a sphere (`a == c`, `b == 0`) every direction is an
    /// eigenvector. The textbook formula divides 0 by 0 there and gives NaN. This one never
    /// divides, so the result is finite. The direction is still arbitrary in those cases:
    /// callers must check that it is usable before following it.
    pub fn eigen(self) -> Eigen2x2 {
        let mean = (self.a + self.c) * 0.5;
        let radius = self.curvature_deviation();

        Eigen2x2 {
            max: mean + radius,
            min: mean - radius,
            angle_max: 0.5 * (2.0 * self.b).atan2(self.a - self.c),
        }
    }

    /// Half the gap between eigenvalues
    /// zero exactly where no direction is preferred
    pub fn curvature_deviation(self) -> f64 {
        ((self.a - self.c) * 0.5).hypot(self.b)
    }

    /// The same operator expressed in a tangent basis turned by `angle` radians.
    ///
    /// Needed to average operators that were computed in different frames.
    pub fn rotated_by(self, angle: f64) -> Self {
        let (sin2, cos2) = (2.0 * angle).sin_cos();

        let mean = (self.a + self.c) * 0.5;
        let half_difference = (self.a - self.c) * 0.5;

        let rotated_half_difference = (half_difference * cos2) + (self.b * sin2);
        let rotated_b = (self.b * cos2) - (half_difference * sin2);

        Sym2x2::new(
            mean + rotated_half_difference,
            rotated_b,
            mean - rotated_half_difference,
        )
    }
}

impl Add for Sym2x2 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.a + other.a, self.b + other.b, self.c + other.c)
    }
}

impl Mul<f64> for Sym2x2 {
    type Output = Self;

    fn mul(self, s: f64) -> Self {
        Self::new(s * self.a, s * self.b, s * self.c)
    }
}

impl Mul<Sym2x2> for f64 {
    type Output = Sym2x2;

    fn mul(self, m: Sym2x2) -> Sym2x2 {
        m * self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    const TOLERANCE: f64 = 1e-12;

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "expected {expected}, got {actual}"
        );
    }

    fn assert_finite(e: Eigen2x2) {
        assert!(e.max.is_finite() && e.min.is_finite() && e.angle_max.is_finite());
    }

    #[test]
    fn plane_is_finite_and_zero() {
        let e = Sym2x2::ZERO.eigen();
        assert_finite(e);
        assert_eq!(e.max, 0.0);
        assert_eq!(e.min, 0.0);
    }

    #[test]
    fn sphere_is_finite_with_equal_eigenvalues() {
        for curvature in [0.1, -0.1, 1e-9, 1e9_f64] {
            let e = Sym2x2::new(curvature, 0.0, curvature).eigen();
            assert_finite(e);
            assert_close(e.max, curvature, curvature.abs() * TOLERANCE);
            assert_close(e.min, curvature, curvature.abs() * TOLERANCE);
        }
    }

    #[test]
    fn nearly_a_sphere_stays_finite() {
        let smallest_positive = f64::from_bits(1);
        let perturbations = [0.0, 1e-18, -1e-18, 1e-12, smallest_positive];

        for b in perturbations {
            for gap in perturbations {
                assert_finite(Sym2x2::new(0.1, b, 0.1 + gap).eigen());
            }
        }
    }

    #[test]
    fn larger_first_axis_gives_angle_zero() {
        let e = Sym2x2::new(2.0, 0.0, 1.0).eigen();
        assert_close(e.max, 2.0, TOLERANCE);
        assert_close(e.min, 1.0, TOLERANCE);
        assert_close(e.angle_max, 0.0, TOLERANCE);
    }

    #[test]
    fn larger_second_axis_gives_a_quarter_turn() {
        let e = Sym2x2::new(1.0, 0.0, 2.0).eigen();
        assert_close(e.max, 2.0, TOLERANCE);
        assert_close(e.min, 1.0, TOLERANCE);
        assert_close(e.angle_max.abs(), FRAC_PI_2, TOLERANCE);
    }

    #[test]
    fn pure_shear_gives_the_diagonal() {
        let e = Sym2x2::new(0.0, 1.0, 0.0).eigen();
        assert_close(e.max, 1.0, TOLERANCE);
        assert_close(e.min, -1.0, TOLERANCE);
        assert_close(e.angle_max, FRAC_PI_4, TOLERANCE);
    }

    #[test]
    fn eigenvalues_match_trace_and_determinant() {
        for m in [
            Sym2x2::new(3.0, 1.0, 2.0),
            Sym2x2::new(-1.0, 0.5, 4.0),
            Sym2x2::new(0.001, -0.002, 0.003),
            Sym2x2::new(-5.0, -7.0, -11.0),
        ] {
            let e = m.eigen();
            assert_close(e.max + e.min, m.trace(), 1e-9);
            assert_close(e.max * e.min, m.determinant(), 1e-9);
            assert!(e.max >= e.min);
        }
    }

    #[test]
    fn rotation_keeps_eigenvalues_and_shifts_the_angle() {
        let rotation = 0.7;
        let original = Sym2x2::new(3.0, 1.0, -2.0);
        let before = original.eigen();
        let after = original.rotated_by(rotation).eigen();

        assert_close(after.max, before.max, TOLERANCE);
        assert_close(after.min, before.min, TOLERANCE);

        // A direction and its opposite are the same axis, so compare up to half turns.
        let difference = after.angle_max - (before.angle_max - rotation);
        let half_turns = (difference / PI).round();
        assert_close(difference - half_turns * PI, 0.0, TOLERANCE);
    }

    #[test]
    fn full_turn_changes_nothing() {
        let original = Sym2x2::new(1.5, -0.25, 0.75);
        let round = original.rotated_by(PI).rotated_by(PI);
        assert_close(round.a, original.a, TOLERANCE);
        assert_close(round.b, original.b, TOLERANCE);
        assert_close(round.c, original.c, TOLERANCE);
    }

    #[test]
    fn deviation_is_half_the_eigenvalue_gap() {
        for m in [
            Sym2x2::new(3.0, 1.0, 2.0),
            Sym2x2::ZERO,
            Sym2x2::new(5.0, 0.0, 5.0),
            Sym2x2::new(-2.0, 4.0, 7.0),
        ] {
            let e = m.eigen();
            assert_close(m.curvature_deviation(), (e.max - e.min) * 0.5, TOLERANCE);
        }
    }
}
