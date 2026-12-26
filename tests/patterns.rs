use approx::assert_abs_diff_eq;
use raytracer::color::Color;
use raytracer::geometry::Shape;
use raytracer::lighting::{PointLight, lighting};
use raytracer::material::Material;
use raytracer::patterns::{GradientPattern, Pattern, StripePattern};
use raytracer::sphere::Sphere;
use raytracer::transform::{self, Transform};
use raytracer::tuple::Tuple;

// A second implementation verifies that sampling and lighting work for any pattern.
#[derive(Debug)]
struct CoordinatePattern {
    transform: Transform,
}

impl Pattern for CoordinatePattern {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn set_transform(&mut self, transform: Transform) {
        self.transform = transform;
    }

    fn local_color_at(&self, point: Tuple) -> Color {
        Color::new(point.x, point.y, point.z)
    }
}

#[test]
fn pattern_sampling_applies_object_transform() {
    let mut object = Sphere::new();
    object.set_transform(Transform::new(transform::scale(2.0, 3.0, 4.0)));
    let pattern = CoordinatePattern {
        transform: Transform::identity(),
    };

    assert_eq!(
        pattern.get_color_at(Tuple::point(2.0, 6.0, 12.0), &object),
        Color::new(1.0, 2.0, 3.0)
    );
}

#[test]
fn pattern_sampling_applies_pattern_transform() {
    let object = Sphere::new();
    let mut pattern = CoordinatePattern {
        transform: Transform::identity(),
    };
    pattern.set_transform(Transform::new(transform::translate(0.5, 1.0, 1.5)));

    assert_eq!(
        pattern.get_color_at(Tuple::point(1.25, 1.5, 1.75), &object),
        Color::new(0.75, 0.5, 0.25)
    );
}

#[test]
fn lighting_samples_custom_pattern_with_both_transforms() {
    let mut object = Sphere::new();
    object.set_transform(Transform::new(transform::scale(2.0, 3.0, 4.0)));
    let pattern = CoordinatePattern {
        transform: Transform::new(transform::translate(0.5, 1.0, 1.5)),
    };
    let material = Material {
        pattern: Some(Box::new(pattern)),
        ambient: 1.0,
        diffuse: 0.0,
        specular: 0.0,
        ..Default::default()
    };
    let light = PointLight::new(Tuple::point(0.0, 0.0, -10.0), Color::WHITE);

    let color = lighting(
        &object,
        &material,
        &light,
        Tuple::point(2.5, 4.5, 7.0),
        Tuple::vector(0.0, 0.0, -1.0),
        Tuple::vector(0.0, 0.0, -1.0),
        false,
    );

    assert_abs_diff_eq!(color, Color::new(0.75, 0.5, 0.25));
}

#[test]
fn stripes_alternate_at_integer_x_boundaries() {
    let a = Color::new(1.0, 0.2, 0.3);
    let b = Color::new(0.1, 0.4, 0.7);
    let pattern = StripePattern::new(a, b);

    for (x, expected) in [
        (-2.0, a),
        (-1.1, a),
        (-1.0, b),
        (-0.1, b),
        (0.0, a),
        (0.9, a),
        (1.0, b),
        (1.9, b),
        (2.0, a),
    ] {
        assert_eq!(
            pattern.local_color_at(Tuple::point(x, 0.0, 0.0)),
            expected,
            "x = {x}"
        );
    }
}

#[test]
fn stripes_ignore_y_and_z_in_both_colors() {
    let pattern = StripePattern::new(Color::WHITE, Color::BLACK);

    for (x, expected) in [(0.25, Color::WHITE), (1.25, Color::BLACK)] {
        for (y, z) in [
            (0.0, 0.0),
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (0.75, -1.5),
        ] {
            assert_eq!(
                pattern.local_color_at(Tuple::point(x, y, z)),
                expected,
                "point = ({x}, {y}, {z})"
            );
        }
    }
}

#[test]
fn gradient_interpolates_each_color_channel() {
    let a = Color::new(1.0, 0.5, 0.0);
    let b = Color::new(0.0, 0.0, 1.0);
    let pattern = GradientPattern::new(a, b);

    for (x, expected) in [
        (0.0, a),
        (0.25, Color::new(0.75, 0.375, 0.25)),
        (0.5, Color::new(0.5, 0.25, 0.5)),
        (0.75, Color::new(0.25, 0.125, 0.75)),
    ] {
        assert_abs_diff_eq!(pattern.local_color_at(Tuple::point(x, 0.0, 0.0)), expected);
    }
}

#[test]
fn gradient_repeats_across_positive_and_negative_x() {
    let pattern = GradientPattern::new(Color::WHITE, Color::BLACK);

    for (x, expected_channel) in [
        (-2.0, 1.0),
        (-1.75, 0.75),
        (-1.0, 1.0),
        (-0.75, 0.75),
        (-0.25, 0.25),
        (1.0, 1.0),
        (1.25, 0.75),
        (2.0, 1.0),
        (2.75, 0.25),
    ] {
        let expected = Color::new(expected_channel, expected_channel, expected_channel);
        assert_abs_diff_eq!(pattern.local_color_at(Tuple::point(x, 0.0, 0.0)), expected);
    }
}
