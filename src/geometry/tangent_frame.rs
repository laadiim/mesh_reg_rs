//! Coordinate frames in the tangent plane of the surface

use super::Vec3;

/// A right handed frame of three perpendicular unit vectors at a surface point
///
/// `e1` and `e2` span the tangent plane, direcion of `e1` in the plane is arbitrary
/// but the same normal always gives the same plane
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TangentFrame {
    pub e1: Vec3,
    pub e2: Vec3,
    pub normal: Vec3,
}

impl TangentFrame {
    pub fn from_normal(normal: Vec3) -> Self {
        let e1 = normal.any_orthogonal();
        let e2 = normal.cross(e1);
        Self {
            e1,
            e2,
            normal: normal.normalized(),
        }
    }

    pub fn project(self, world_vector: Vec3) -> (f64, f64) {
        (world_vector.dot(self.e1), world_vector.dot(self.e2))
    }

    pub fn lift(self, u: f64, v: f64) -> Vec3 {
        self.e1 * u + self.e2 * v
    }

    pub fn direction_at(self, angle: f64) -> Vec3 {
        let (sin, cos) = angle.sin_cos();
        self.e1 * cos + self.e2 * sin
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    const TOLERANCE: f64 = 1e-12;

    fn tilted_frame() -> TangentFrame {
        TangentFrame::from_normal(Vec3::new(1.0, -2.0, 3.0).normalized())
    }

    #[test]
    fn axes_are_perpendicular_unit_vectors_and_right_handed() {
        for normal in [
            Vec3::UNIT_X,
            Vec3::UNIT_Y,
            Vec3::UNIT_Z,
            -Vec3::UNIT_Z,
            Vec3::new(1.0, 1.0, 1.0).normalized(),
            Vec3::new(1.0, -2.0, 3.0).normalized(),
        ] {
            let frame = TangentFrame::from_normal(normal);

            assert!((frame.e1.length() - 1.0).abs() < TOLERANCE);
            assert!((frame.e2.length() - 1.0).abs() < TOLERANCE);
            assert!(frame.e1.dot(frame.e2).abs() < TOLERANCE);
            assert!(frame.e1.dot(normal).abs() < TOLERANCE);
            assert!(frame.e1.cross(frame.e2).distance_to(normal) < TOLERANCE);
        }
    }

    #[test]
    fn project_undoes_lift() {
        let frame = tilted_frame();
        let (u, v) = frame.project(frame.lift(2.0, -3.0));
        assert!((u - 2.0).abs() < TOLERANCE);
        assert!((v + 3.0).abs() < TOLERANCE);
    }

    #[test]
    fn project_drops_the_part_along_the_normal() {
        let frame = tilted_frame();
        let (u, v) = frame.project(frame.normal * 5.0);
        assert!(u.abs() < TOLERANCE);
        assert!(v.abs() < TOLERANCE);
    }

    #[test]
    fn angle_runs_from_e1_to_e2() {
        let frame = tilted_frame();
        assert!(frame.direction_at(0.0).distance_to(frame.e1) < TOLERANCE);
        assert!(frame.direction_at(FRAC_PI_2).distance_to(frame.e2) < TOLERANCE);
    }

    #[test]
    fn zero_normal_gives_zero_axes_not_nan() {
        let frame = TangentFrame::from_normal(Vec3::ZERO);
        assert_eq!(frame.e1, Vec3::ZERO);
        assert_eq!(frame.e2, Vec3::ZERO);
    }
}
