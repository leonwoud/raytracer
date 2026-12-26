use raytracer::color::Color;
use raytracer::lighting::{PointLight, lighting};
use raytracer::tuple::Tuple;

use raytracer::patterns::StripePattern;
use raytracer::sphere::Sphere;

#[test]
fn test_point_light_creation() {
    let position = Tuple::point(0.0, 0.0, 0.0);
    let intensity = Color::new(1.0, 1.0, 1.0);
    let light = PointLight::new(position, intensity);

    assert_eq!(light.position, position);
    assert_eq!(light.intensity, intensity);
}

#[test]
fn test_lighting_with_pattern_applied() {
    let material = raytracer::material::Material {
        pattern: Some(Box::new(StripePattern::new(Color::WHITE, Color::BLACK))),
        ambient: 1.0,
        diffuse: 0.0,
        specular: 0.0,
        ..Default::default()
    };
    let eyev = Tuple::vector(0.0, 0.0, -1.0);
    let normalv = Tuple::vector(0.0, 0.0, -1.0);
    let light = PointLight::new(Tuple::point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
    let object = Sphere::new();

    let c1 = lighting(
        &object,
        &material,
        &light,
        Tuple::point(0.9, 0.0, 0.0),
        eyev,
        normalv,
        false,
    );
    let c2 = lighting(
        &object,
        &material,
        &light,
        Tuple::point(1.1, 0.0, 0.0),
        eyev,
        normalv,
        false,
    );

    assert_eq!(c1, Color::WHITE);
    assert_eq!(c2, Color::BLACK);
}
