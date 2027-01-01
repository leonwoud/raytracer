use raytracer::geometry::Shape;
use raytracer::ray::Ray;
use raytracer::cube::Cube;
use raytracer::tuple::Tuple;


#[test]
fn test_a_ray_intersects_a_cube() {
    let ray = Ray {
        origin: Tuple::point(5.0, 0.5, 0.0),
        direction: Tuple::vector(-1.0, 0.0, 0.0),
    };
    let cube = Cube::new();
    let intersections = cube.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - 4.0).abs() < 1e-6);
    assert!((intersections[1].t - 6.0).abs() < 1e-6);
}

#[test]
fn test_ray_intersects_cube_at_two_points() {
    let ray = Ray {
        origin: Tuple::point(0.0, 0.0, -5.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let cube = Cube::new();
    let intersections = cube.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - 4.0).abs() < 1e-6);
    assert!((intersections[1].t - 6.0).abs() < 1e-6);
}

#[test]
fn test_ray_misses_cube() {
    let ray = Ray {
        origin: Tuple::point(0.0, 2.0, -5.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let cube = Cube::new();
    let intersections = cube.intersect(&ray);
    assert_eq!(intersections.len(), 0);
}

#[test]
fn test_ray_originates_inside_cube() {
    let ray = Ray {
        origin: Tuple::point(0.0, 0.0, 0.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let cube = Cube::new();
    let intersections = cube.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - -1.0).abs() < 1e-6);
    assert!((intersections[1].t - 1.0).abs() < 1e-6);
}

#[test]
fn test_normal_on_surface_of_cube() {
    let cube = Cube::new();
    let points = vec![
        (Tuple::point(1.0, 0.5, -0.8), Tuple::vector(1.0, 0.0, 0.0)),
        (Tuple::point(-1.0, -0.2, 0.9), Tuple::vector(-1.0, 0.0, 0.0)),
        (Tuple::point(-0.4, 1.0, -0.1), Tuple::vector(0.0, 1.0, 0.0)),
        (Tuple::point(0.3, -1.0, -0.7), Tuple::vector(0.0, -1.0, 0.0)),
        (Tuple::point(-0.6, 0.3, 1.0), Tuple::vector(0.0, 0.0, 1.0)),
        (Tuple::point(0.4, 0.4, -1.0), Tuple::vector(0.0, 0.0, -1.0)),
        (Tuple::point(1.0, 1.0, 1.0), Tuple::vector(1.0, 0.0, 0.0)),
        (Tuple::point(-1.0, -1.0, -1.0), Tuple::vector(-1.0, 0.0, 0.0)),
    ];
    for (point, expected_normal) in points {
        let normal = cube.normal_at(point);
        assert_eq!(normal, expected_normal);
    }
}