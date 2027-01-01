use raytracer::cone::Cone;
use raytracer::geometry::Shape;
use raytracer::ray::Ray;
use raytracer::tuple::Tuple;

#[test]
fn test_intersecting_a_cone_with_a_ray() {
    let cone = Cone::new();

    let examples = vec![
        (
            Tuple::point(0.0, 0.0, -5.0),
            Tuple::vector(0.0, 0.0, 1.0),
            5.0,
            5.0,
        ),
        (
            Tuple::point(0.0, 0.0, -5.0),
            Tuple::vector(1.0, 1.0, 1.0),
            8.66025,
            8.66025,
        ),
        (
            Tuple::point(1.0, 1.0, -5.0),
            Tuple::vector(-0.5, -1.0, 1.0),
            4.55006,
            49.44994,
        ),
    ];

    for (origin, direction, t0, t1) in examples {
        let direction = direction.normalize();
        let ray = Ray::new(origin, direction);
        let xs = cone.intersect(&ray);
        assert_eq!(xs.len(), 2);
        assert!((xs[0].t - t0).abs() < 1e-4);
        assert!((xs[1].t - t1).abs() < 1e-4);
    }
}

#[test]
fn test_intersecting_a_cone_with_a_ray_parallel_to_one_of_its_halves() {
    let cone = Cone::new();
    let direction = Tuple::vector(0.0, 1.0, 1.0).normalize();
    let ray = Ray::new(Tuple::point(0.0, 0.0, -1.0), direction);
    let xs = cone.intersect(&ray);
    assert_eq!(xs.len(), 1);
    assert!((xs[0].t - 0.35355).abs() < 1e-4);
}

#[test]
fn test_truncated_cone_clips_rays_parallel_to_its_surface() {
    for (minimum, direction, expected_count) in [
        (-1.0, Tuple::vector(0.0, 1.0, 1.0), 0),
        (-1.0, Tuple::vector(0.0, -1.0, 1.0), 1),
        (-0.1, Tuple::vector(0.0, -1.0, 1.0), 0),
    ] {
        let mut cone = Cone::new();
        cone.set_min(minimum);
        cone.set_max(0.0);
        let ray = Ray::new(Tuple::point(0.0, 0.0, -1.0), direction.normalize());
        let xs = cone.intersect(&ray);
        assert_eq!(
            xs.len(),
            expected_count,
            "minimum={minimum}, direction={direction:?}"
        );
    }
}

#[test]
fn test_intersecting_a_cone_end_caps() {
    let mut cone = Cone::new();
    cone.set_min(-0.5);
    cone.set_max(0.5);
    cone.set_closed(true);

    // point, direction, count of intersections
    let examples = vec![
        (
            Tuple::point(0.0, 0.0, -5.0),
            Tuple::vector(0.0, 1.0, 0.0),
            0,
        ),
        (
            Tuple::point(0.0, 0.0, -0.25),
            Tuple::vector(0.0, 1.0, 1.0),
            2,
        ),
        (
            Tuple::point(0.0, 0.0, -0.25),
            Tuple::vector(0.0, 1.0, 0.0),
            4,
        ),
    ];
    for (point, direction, count) in examples {
        let ray = Ray::new(point, direction.normalize());
        let xs = cone.intersect(&ray);
        assert_eq!(xs.len(), count);
    }
}

#[test]
fn test_computing_the_normal_vector_on_a_cone() {
    let cone = Cone::new();
    let examples = vec![
        (Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 0.0, 0.0)),
        (
            Tuple::point(1.0, 1.0, 1.0),
            Tuple::vector(1.0, -2f64.sqrt(), 1.0),
        ),
        (Tuple::point(-1.0, -1.0, 0.0), Tuple::vector(-1.0, 1.0, 0.0)),
    ];
    for (point, normal) in examples {
        let n = cone.local_normal_at(point);
        assert!((n.x - normal.x).abs() < 1e-4);
        assert!((n.y - normal.y).abs() < 1e-4);
        assert!((n.z - normal.z).abs() < 1e-4);
    }
}

#[test]
fn test_world_space_cone_normal_is_normalized() {
    let cone = Cone::new();
    let normal = cone.normal_at(Tuple::point(1.0, 2f64.sqrt(), 1.0));

    approx::assert_abs_diff_eq!(
        normal,
        Tuple::vector(0.5, -std::f64::consts::FRAC_1_SQRT_2, 0.5),
        epsilon = 1e-6
    );
}

#[test]
fn test_normal_vectors_on_cone_end_caps() {
    let mut cone = Cone::new();
    cone.set_min(-0.5);
    cone.set_max(2.0);
    cone.set_closed(true);

    for (point, expected) in [
        (Tuple::point(0.0, -0.5, 0.0), Tuple::vector(0.0, -1.0, 0.0)),
        (Tuple::point(0.25, -0.5, 0.0), Tuple::vector(0.0, -1.0, 0.0)),
        (Tuple::point(0.0, 2.0, 0.0), Tuple::vector(0.0, 1.0, 0.0)),
        (Tuple::point(1.5, 2.0, 0.0), Tuple::vector(0.0, 1.0, 0.0)),
        (Tuple::point(0.0, 2.0, -1.5), Tuple::vector(0.0, 1.0, 0.0)),
    ] {
        assert_eq!(cone.local_normal_at(point), expected, "point={point:?}");
    }
}

#[test]
fn test_open_cone_has_side_normals_near_height_limits() {
    let mut cone = Cone::new();
    cone.set_min(-0.5);
    cone.set_max(0.5);

    for y in [-0.4999995_f64, 0.4999995] {
        let point = Tuple::point(y.abs(), y, 0.0);
        let expected = Tuple::vector(y.abs(), -y, 0.0);
        approx::assert_abs_diff_eq!(cone.local_normal_at(point), expected, epsilon = 1e-10);
    }
}
