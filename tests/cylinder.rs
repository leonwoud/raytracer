use raytracer::cylinder::Cylinder;
use raytracer::geometry::Shape;
use raytracer::ray::Ray;
use raytracer::tuple::Tuple;

#[test]
fn test_a_ray_misses_a_cylinder() {
    let ray = Ray {
        origin: Tuple::point(1.0, 0.0, 0.0),
        direction: Tuple::vector(0.0, 1.0, 0.0),
    };
    let cylinder = Cylinder::new();
    let intersections = cylinder.intersect(&ray);
    assert_eq!(intersections.len(), 0);
}

#[test]
fn test_ray_intersects_cylinder_at_two_points() {
    let ray = Ray {
        origin: Tuple::point(0.0, 0.0, -5.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let cylinder = Cylinder::new();
    let intersections = cylinder.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - 4.0).abs() < 1e-6);
    assert!((intersections[1].t - 6.0).abs() < 1e-6);
}

#[test]
fn test_normal_vector_on_a_cylinder() {
    let cylinder = Cylinder::new();
    let points = vec![
        (Tuple::point(1.0, 0.0, 0.0), Tuple::vector(1.0, 0.0, 0.0)),
        (Tuple::point(0.0, 5.0, -1.0), Tuple::vector(0.0, 0.0, -1.0)),
        (Tuple::point(0.0, -2.0, 1.0), Tuple::vector(0.0, 0.0, 1.0)),
        (Tuple::point(-1.0, 1.0, 0.0), Tuple::vector(-1.0, 0.0, 0.0)),
    ];

    for (point, expected_normal) in points {
        let normal = cylinder.normal_at(point);
        assert_eq!(normal, expected_normal);
    }
}

#[test]
fn test_ray_intersects_cylinder_with_limited_height() {
    let mut cylinder = Cylinder::new();
    cylinder.set_min(1.0);
    cylinder.set_max(2.0);

    // point, direction, count of intersections
    let examples = vec![
        (Tuple::point(0.0, 1.5, 0.0), Tuple::vector(0.1, 1.0, 0.0), 0),
        (
            Tuple::point(0.0, 3.0, -5.0),
            Tuple::vector(0.0, 0.0, 1.0),
            0,
        ),
        (
            Tuple::point(0.0, 0.0, -5.0),
            Tuple::vector(0.0, 0.0, 1.0),
            0,
        ),
        (
            Tuple::point(0.0, 2.0, -5.0),
            Tuple::vector(0.0, 0.0, 1.0),
            0,
        ),
        (
            Tuple::point(0.0, 1.0, -5.0),
            Tuple::vector(0.0, 0.0, 1.0),
            0,
        ),
        (
            Tuple::point(0.0, 1.5, -2.0),
            Tuple::vector(0.0, 0.0, 1.0),
            2,
        ),
    ];

    for (point, direction, count) in examples {
        let ray = Ray {
            origin: point,
            direction,
        };
        let intersections = cylinder.intersect(&ray);
        assert_eq!(intersections.len(), count);
    }
}

#[test]
fn test_ray_intersects_cylinder_end_caps() {
    let mut cylinder = Cylinder::new();
    cylinder.set_min(1.0);
    cylinder.set_max(2.0);
    cylinder.set_closed(true);

    // point, direction, count of intersections
    let examples = vec![
        (
            Tuple::point(0.0, 3.0, 0.0),
            Tuple::vector(0.0, -1.0, 0.0),
            2,
        ),
        (
            Tuple::point(0.0, 3.0, -2.0),
            Tuple::vector(0.0, -1.0, 2.0),
            2,
        ),
        (
            Tuple::point(0.0, 4.0, -2.0),
            Tuple::vector(0.0, -1.0, 1.0),
            2,
        ),
        (Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 1.0, 0.0), 2),
        (
            Tuple::point(0.0, 0.0, -2.0),
            Tuple::vector(0.0, 1.0, 2.0),
            2,
        ),
        (
            Tuple::point(0.0, -1.0, -2.0),
            Tuple::vector(0.0, 1.0, 1.0),
            2,
        ),
    ];

    for (point, direction, count) in examples {
        let dir = direction.normalize();
        let ray = Ray {
            origin: point,
            direction: dir,
        };
        let intersections = cylinder.local_intersect(&ray);
        assert_eq!(
            intersections.len(),
            count,
            "origin={point:?}, direction={dir:?}"
        );
    }
}
