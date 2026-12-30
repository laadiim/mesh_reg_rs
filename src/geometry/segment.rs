//! Straight segments between two points

use super::Vec3;

/// The straight segment between start and end
///
/// Distance to a line is measured to its segments, not its points
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub start: Vec3,
    pub end: Vec3,
}

impl Segment {
    pub fn new(start: Vec3, end: Vec3) -> Self {
        Self { start, end }
    }

    pub fn distance_to_squared(self, point: Vec3) -> f64 {
        let along = self.end - self.start;
        let length_squared = along.length_squared();

        if length_squared <= 0.0 {
            return self.start.distance_to_squared(point);
        }

        let t = ((point - self.start).dot(along) / length_squared).clamp(0.0, 1.0);
        point.distance_to_squared(self.start + (along * t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    fn along_x() -> Segment {
        Segment::new(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0))
    }

    fn assert_distance_squared(segment: Segment, point: Vec3, expected: f64) {
        let actual = segment.distance_to_squared(point);
        assert!(
            (actual - expected).abs() < TOLERANCE,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn beside_the_segment_measures_straight_across() {
        assert_distance_squared(along_x(), Vec3::new(5.0, 2.0, 0.0), 4.0);
    }

    #[test]
    fn beyond_an_end_measures_to_that_end() {
        assert_distance_squared(along_x(), Vec3::new(15.0, 0.0, 0.0), 25.0);
        assert_distance_squared(along_x(), Vec3::new(-5.0, 0.0, 0.0), 25.0);
    }

    #[test]
    fn zero_length_segment_acts_as_a_point() {
        let point = Vec3::new(1.0, 2.0, 3.0);
        let segment = Segment::new(point, point);
        assert_distance_squared(segment, point, 0.0);
        assert_distance_squared(segment, Vec3::new(1.0, 2.0, 6.0), 9.0);
    }

    #[test]
    fn swapping_the_ends_changes_nothing() {
        let (a, b) = (Vec3::new(1.0, -2.0, 0.5), Vec3::new(4.0, 1.0, 2.0));
        let point = Vec3::new(2.0, 3.0, -1.0);
        let forward = Segment::new(a, b).distance_to_squared(point);
        assert_distance_squared(Segment::new(b, a), point, forward);
    }
}
