use raytracer::color::Color;
use raytracer::material::Material;

use approx::assert_abs_diff_eq;
use raytracer::lighting::{PointLight, lighting};
use raytracer::sphere::Sphere;
use raytracer::tuple::Tuple;

#[test]
fn test_material_creation() {
    let material = Material {
        pattern: None,
        color: Color::new(1.0, 0.2, 1.0),
        ambient: 0.1,
        diffuse: 0.9,
        specular: 0.9,
        shininess: 200.0,
        reflective: 0.0,
        transparency: 0.0,
        refractive_index: 1.0,
    };

    assert_eq!(material.color, Color::new(1.0, 0.2, 1.0));
    assert_eq!(material.ambient, 0.1);
    assert_eq!(material.diffuse, 0.9);
    assert_eq!(material.specular, 0.9);
    assert_eq!(material.shininess, 200.0);
    assert_eq!(material.reflective, 0.0);
}

#[test]
fn test_lighting_with_eye_between_light_and_surface() {
    let object = Sphere::new();
    let material = Material::default();
    let position = Tuple::point(0.0, 0.0, 0.0);
    let eyev = Tuple::vector(0.0, 0.0, -1.0);
    let normalv = Tuple::vector(0.0, 0.0, -1.0);
    let light = PointLight::new(Tuple::point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
    let result = lighting(&object, &material, &light, position, eyev, normalv, false);
    assert_eq!(result, Color::new(1.9, 1.9, 1.9));
}

#[test]
fn test_lighting_with_eye_between_light_and_surface_eye_offset_45_degrees() {
    let object = Sphere::new();
    let material = Material::default();
    let position = Tuple::point(0.0, 0.0, 0.0);
    let eyev = Tuple::vector(0.0, 2f64.sqrt() / 2.0, -2f64.sqrt() / 2.0);
    let normalv = Tuple::vector(0.0, 0.0, -1.0);
    let light = PointLight::new(Tuple::point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
    let result = lighting(&object, &material, &light, position, eyev, normalv, false);
    assert_eq!(result, Color::new(1.0, 1.0, 1.0));
}

#[test]
fn test_lighting_with_eye_opposite_surface_light_offset_45_degrees() {
    let object = Sphere::new();
    let material = Material::default();
    let position = Tuple::point(0.0, 0.0, 0.0);
    let eyev = Tuple::vector(0.0, 0.0, -1.0);
    let normalv = Tuple::vector(0.0, 0.0, -1.0);
    let light = PointLight::new(Tuple::point(0.0, 10.0, -10.0), Color::new(1.0, 1.0, 1.0));
    let result = lighting(&object, &material, &light, position, eyev, normalv, false);
    assert_abs_diff_eq!(result, Color::new(0.7364, 0.7364, 0.7364), epsilon = 1e-5);
}

#[test]
fn test_lighting_with_eye_in_path_of_reflection_vector() {
    let object = Sphere::new();
    let material = Material::default();
    let position = Tuple::point(0.0, 0.0, 0.0);
    let eyev = Tuple::vector(0.0, -2f64.sqrt() / 2.0, -2f64.sqrt() / 2.0);
    let normalv = Tuple::vector(0.0, 0.0, -1.0);
    let light = PointLight::new(Tuple::point(0.0, 10.0, -10.0), Color::new(1.0, 1.0, 1.0));
    let result = lighting(&object, &material, &light, position, eyev, normalv, false);
    assert_abs_diff_eq!(result, Color::new(1.6364, 1.6364, 1.6364), epsilon = 1e-5);
}
