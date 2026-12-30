//! Axis aligned bounding box

use super::Vec3;

/// The smallest axis aligned box around set of points
///
/// Its diagonal is the length scale of a model. Tolerances are fractions of it, because
/// model sizes differ by a factor of thousands and no absolute length would suit them all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingBox {
    pub min: Vec3,
    pub max: Vec3,
}

impl BoundingBox {
    /// Builds the bounding box of a set of points.
    ///
    /// # Panics
    ///
    /// Panics when `points` is empty: no box exists then.
    pub fn from_points(points: &[Vec3]) -> Self {
        let (&first, rest) = points
            .split_first()
            .expect("Cannot compute bounding box of an empty point set");

        let mut min = first;
        let mut max = first;

        for &point in rest {
            min = min.min(point);
            max = max.max(point);
        }

        Self { min, max }
    }

    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn extent(self) -> Vec3 {
        self.max - self.min
    }

    pub fn diagonal_length(self) -> f64 {
        self.extent().length()
    }

    pub fn contains(self, p: Vec3) -> bool {
        let above_min = p.x >= self.min.x && p.y >= self.min.y && p.z >= self.min.z;

        let below_max = p.x <= self.max.x && p.y <= self.max.y && p.z <= self.max.z;

        below_max && above_min
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_spans_the_extremes_of_each_axis() {
        let bounds = BoundingBox::from_points(&[
            Vec3::new(1.0, -2.0, 3.0),
            Vec3::new(-1.0, 4.0, 0.0),
            Vec3::new(0.0, 0.0, 5.0),
        ]);

        assert_eq!(bounds.min, Vec3::new(-1.0, -2.0, 0.0));
        assert_eq!(bounds.max, Vec3::new(1.0, 4.0, 5.0));
        assert_eq!(bounds.center(), Vec3::new(0.0, 1.0, 2.5));
        assert_eq!(bounds.extent(), Vec3::new(2.0, 6.0, 5.0));
    }

    #[test]
    fn diagonal_is_the_distance_between_opposite_corners() {
        let bounds = BoundingBox::from_points(&[Vec3::ZERO, Vec3::new(2.0, 3.0, 6.0)]);
        assert_eq!(bounds.diagonal_length(), 7.0);
    }

    #[test]
    fn single_point_gives_a_box_of_size_zero() {
        let point = Vec3::new(1.0, 2.0, 3.0);
        let bounds = BoundingBox::from_points(&[point]);
        assert_eq!(bounds.center(), point);
        assert_eq!(bounds.diagonal_length(), 0.0);
    }

    #[test]
    fn contains_includes_the_surface_and_excludes_the_outside() {
        let bounds = BoundingBox::from_points(&[Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)]);

        assert!(bounds.contains(Vec3::new(0.5, 0.5, 0.5)));
        assert!(bounds.contains(Vec3::new(1.0, 0.0, 1.0)));

        // One axis at a time, so that a mistake in any of them is caught.
        assert!(!bounds.contains(Vec3::new(1.5, 0.5, 0.5)));
        assert!(!bounds.contains(Vec3::new(0.5, -0.5, 0.5)));
        assert!(!bounds.contains(Vec3::new(0.5, 0.5, 1.5)));
    }

    #[test]
    fn nan_point_shows_up_in_the_box() {
        let bounds = BoundingBox::from_points(&[
            Vec3::ZERO,
            Vec3::new(f64::NAN, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 1.0),
        ]);
        assert!(!bounds.min.is_finite());
        assert!(!bounds.max.is_finite());
    }

    #[test]
    #[should_panic(expected = "empty point set")]
    fn empty_set_panics() {
        BoundingBox::from_points(&[]);
    }
}
