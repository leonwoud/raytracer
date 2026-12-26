use raytracer::geometry::Shape;
use raytracer::material::Material;
use raytracer::plane::Plane;
use raytracer::ray::Ray;
use raytracer::transform::Transform;
use raytracer::tuple::Tuple;

use approx::assert_abs_diff_eq;

#[test]
fn test_plane_creation() {
    let plane = Plane::new();
    assert_eq!(plane.transform(), &Transform::identity());
    let material = plane.material();
    let expected = Material::default();
    assert!(material.pattern.is_none());
    assert_eq!(material.color, expected.color);
    assert_eq!(material.ambient, expected.ambient);
    assert_eq!(material.diffuse, expected.diffuse);
    assert_eq!(material.specular, expected.specular);
    assert_eq!(material.shininess, expected.shininess);
}

#[test]
fn test_plane_intersection() {
    let plane = Plane::new();
    let ray = Ray::new(Tuple::point(0.0, 1.0, 0.0), Tuple::vector(0.0, -1.0, 0.0));
    let intersections = plane.intersect(&ray);
    assert_eq!(intersections.len(), 1);
    assert_abs_diff_eq!(intersections[0].t, 1.0);
}

#[test]
fn test_plane_normal() {
    let plane = Plane::new();
    let normal = plane.normal_at(Tuple::point(0.0, 0.0, 0.0));
    assert_eq!(normal, Tuple::vector(0.0, 1.0, 0.0));
}

#[test]
fn test_plane_parallel_ray() {
    let plane = Plane::new();
    let ray = Ray::new(Tuple::point(0.0, 10.0, 0.0), Tuple::vector(0.0, 0.0, 1.0));
    let intersections = plane.intersect(&ray);
    assert_eq!(intersections.len(), 0);
}

#[test]
fn test_plane_no_intersection() {
    let plane = Plane::new();
    let ray = Ray::new(Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 0.0, 1.0));
    let intersections = plane.intersect(&ray);
    assert_eq!(intersections.len(), 0);
}
