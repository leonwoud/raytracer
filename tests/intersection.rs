use raytracer::intersection::{Intersection, hit, intersections, prepare_computations};

use raytracer::plane::Plane;
use raytracer::sphere::Sphere;

#[test]
fn test_intersection_creation() {
    let sphere = Sphere::new();
    let intersection = Intersection::new(3.5, &sphere);

    assert_eq!(intersection.t, 3.5);
}

#[test]
fn test_aggregating_intersections() {
    let sphere = Sphere::new();
    let i1 = Intersection::new(1.0, &sphere);
    let i2 = Intersection::new(2.0, &sphere);
    let intersections = intersections(vec![i1, i2]);

    assert_eq!(intersections.len(), 2);
    assert_eq!(intersections[0].t, 1.0);
    assert_eq!(intersections[1].t, 2.0);
}

#[test]
fn test_hit_all_positive_t() {
    let sphere = Sphere::new();
    let i1 = Intersection::new(1.0, &sphere);
    let i2 = Intersection::new(2.0, &sphere);
    let xs = intersections(vec![i2, i1]);
    let h = hit(&xs).unwrap();
    assert_eq!(h, i1);
}

#[test]
fn test_hit_some_negative_t() {
    let sphere = Sphere::new();
    let i1 = Intersection::new(-1.0, &sphere);
    let i2 = Intersection::new(1.0, &sphere);
    let xs = intersections(vec![i2, i1]);
    let h = hit(&xs).unwrap();
    assert_eq!(h, i2);
}

#[test]
fn test_hit_all_negative_t() {
    let sphere = Sphere::new();
    let i1 = Intersection::new(-2.0, &sphere);
    let i2 = Intersection::new(-1.0, &sphere);
    let xs = intersections(vec![i2, i1]);
    let h = hit(&xs);
    assert!(h.is_none());
}

#[test]
fn test_hit_lowest_nonnegative_t() {
    let sphere = Sphere::new();
    let i1 = Intersection::new(5.0, &sphere);
    let i2 = Intersection::new(7.0, &sphere);
    let i3 = Intersection::new(-3.0, &sphere);
    let i4 = Intersection::new(2.0, &sphere);
    let xs = intersections(vec![i1, i2, i3, i4]);
    let h = hit(&xs).unwrap();
    assert_eq!(h, i4);
}

#[test]
fn test_precomputing_state_of_intersection() {
    let ray = raytracer::ray::Ray::new(
        raytracer::tuple::Tuple::point(0.0, 0.0, -5.0),
        raytracer::tuple::Tuple::vector(0.0, 0.0, 1.0),
    );
    let shape = Sphere::new();
    let intersection = Intersection::new(4.0, &shape);
    let comps = prepare_computations(&intersection, &ray);
    assert_eq!(comps.t, intersection.t);
    assert_eq!(std::ptr::addr_eq(comps.object, intersection.object), true);
    assert_eq!(comps.point, raytracer::tuple::Tuple::point(0.0, 0.0, -1.0));
    assert_eq!(comps.eyev, raytracer::tuple::Tuple::vector(0.0, 0.0, -1.0));
    assert_eq!(
        comps.normalv,
        raytracer::tuple::Tuple::vector(0.0, 0.0, -1.0)
    );
    assert_eq!(comps.inside, false);
}

#[test]
fn test_precomputing_the_reflection_vector() {
    let ray = raytracer::ray::Ray::new(
        raytracer::tuple::Tuple::point(0.0, 1.0, -1.0),
        raytracer::tuple::Tuple::vector(0.0, -2f64.sqrt() / 2.0, 2f64.sqrt() / 2.0),
    );
    let shape = Plane::new();
    let intersection = Intersection::new(2f64.sqrt(), &shape);
    let comps = prepare_computations(&intersection, &ray);
    assert_eq!(
        comps.reflectv,
        raytracer::tuple::Tuple::vector(0.0, 2f64.sqrt() / 2.0, 2f64.sqrt() / 2.0)
    );
}

#[test]
fn test_hit_when_intersection_occurs_on_outside() {
    let ray = raytracer::ray::Ray::new(
        raytracer::tuple::Tuple::point(0.0, 0.0, -5.0),
        raytracer::tuple::Tuple::vector(0.0, 0.0, 1.0),
    );
    let shape = Sphere::new();
    let intersection = Intersection::new(4.0, &shape);
    let comps = prepare_computations(&intersection, &ray);
    assert_eq!(comps.point, raytracer::tuple::Tuple::point(0.0, 0.0, -1.0));
    assert_eq!(comps.eyev, raytracer::tuple::Tuple::vector(0.0, 0.0, -1.0));
    assert_eq!(comps.inside, false);
    assert_eq!(
        comps.normalv,
        raytracer::tuple::Tuple::vector(0.0, 0.0, -1.0)
    );
}

#[test]
fn test_hit_when_intersection_occurs_on_inside() {
    let ray = raytracer::ray::Ray::new(
        raytracer::tuple::Tuple::point(0.0, 0.0, 0.0),
        raytracer::tuple::Tuple::vector(0.0, 0.0, 1.0),
    );
    let shape = Sphere::new();
    let intersection = Intersection::new(1.0, &shape);
    let comps = prepare_computations(&intersection, &ray);
    assert_eq!(comps.point, raytracer::tuple::Tuple::point(0.0, 0.0, 1.0));
    assert_eq!(comps.eyev, raytracer::tuple::Tuple::vector(0.0, 0.0, -1.0));
    assert_eq!(comps.inside, true);
    assert_eq!(
        comps.normalv,
        raytracer::tuple::Tuple::vector(0.0, 0.0, -1.0)
    );
}
