use raytracer::geometry::Shape;
use raytracer::material::Material;
use raytracer::ray::Ray;
use raytracer::sphere::Sphere;
use raytracer::transform::Transform;
use raytracer::tuple::Tuple;

use approx::assert_abs_diff_eq;
use raytracer::transform;

#[test]
fn test_ray_intersects_sphere_at_two_points() {
    let ray = Ray {
        origin: Tuple::point(0.0, 0.0, -5.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let sphere = Sphere::new();
    let intersections = sphere.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - 4.0).abs() < 1e-6);
    assert!((intersections[1].t - 6.0).abs() < 1e-6);
}

#[test]
fn test_ray_intersects_sphere_at_a_tangent() {
    let ray = Ray {
        origin: Tuple::point(0.0, 1.0, -5.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let sphere = Sphere::new();
    let intersections = sphere.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - 5.0).abs() < 1e-6);
    assert!((intersections[1].t - 5.0).abs() < 1e-6);
}

#[test]
fn test_ray_misses_sphere() {
    let ray = Ray {
        origin: Tuple::point(0.0, 2.0, -5.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let sphere = Sphere::new();
    let intersections = sphere.intersect(&ray);
    assert_eq!(intersections.len(), 0);
}

#[test]
fn test_ray_originates_inside_sphere() {
    let ray = Ray {
        origin: Tuple::point(0.0, 0.0, 0.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let sphere = Sphere::new();
    let intersections = sphere.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - -1.0).abs() < 1e-6);
    assert!((intersections[1].t - 1.0).abs() < 1e-6);
}

#[test]
fn test_ray_originates_behind_sphere() {
    let ray = Ray {
        origin: Tuple::point(0.0, 0.0, 5.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let sphere = Sphere::new();
    let intersections = sphere.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - -6.0).abs() < 1e-6);
    assert!((intersections[1].t - -4.0).abs() < 1e-6);
}

#[test]
fn test_intersection_scaled_sphere() {
    let mut sphere = Sphere::new();
    sphere.set_transform(Transform::new(transform::scale(2.0, 2.0, 2.0)));
    let ray = Ray {
        origin: Tuple::point(0.0, 0.0, -5.0),
        direction: Tuple::vector(0.0, 0.0, 1.0),
    };
    let intersections = sphere.intersect(&ray);
    assert_eq!(intersections.len(), 2);
    assert!((intersections[0].t - 3.0).abs() < 1e-6);
    assert!((intersections[1].t - 7.0).abs() < 1e-6);
}

#[test]
fn test_normal_at_point_on_x_axis() {
    let sphere = Sphere::new();
    let normal = sphere.normal_at(Tuple::point(1.0, 0.0, 0.0));
    assert_eq!(normal, Tuple::vector(1.0, 0.0, 0.0));
}

#[test]
fn test_normal_at_point_on_y_axis() {
    let sphere = Sphere::new();
    let normal = sphere.normal_at(Tuple::point(0.0, 1.0, 0.0));
    assert_eq!(normal, Tuple::vector(0.0, 1.0, 0.0));
}

#[test]
fn test_normal_at_point_on_z_axis() {
    let sphere = Sphere::new();
    let normal = sphere.normal_at(Tuple::point(0.0, 0.0, 1.0));
    assert_eq!(normal, Tuple::vector(0.0, 0.0, 1.0));
}

#[test]
fn test_normal_at_nonaxial_point() {
    let sphere = Sphere::new();
    let normal = sphere.normal_at(Tuple::point(
        3f64.sqrt() / 3.0,
        3f64.sqrt() / 3.0,
        3f64.sqrt() / 3.0,
    ));
    assert_eq!(
        normal,
        Tuple::vector(3f64.sqrt() / 3.0, 3f64.sqrt() / 3.0, 3f64.sqrt() / 3.0)
    );
}

#[test]
fn test_normal_is_normalized() {
    let sphere = Sphere::new();
    let normal = sphere.normal_at(Tuple::point(
        3f64.sqrt() / 3.0,
        3f64.sqrt() / 3.0,
        3f64.sqrt() / 3.0,
    ));
    assert_eq!(normal, normal.normalize());
}

#[test]
fn test_normal_on_translated_sphere() {
    let mut sphere = Sphere::new();
    sphere.set_transform(Transform::new(transform::translate(0.0, 1.0, 0.0)));
    let normal = sphere.normal_at(Tuple::point(0.0, 1.70711, -0.70711));
    assert_abs_diff_eq!(
        normal,
        Tuple::vector(0.0, 0.70711, -0.70711),
        epsilon = 1e-5
    );
}

#[test]
fn test_normal_on_transformed_sphere() {
    let mut sphere = Sphere::new();
    let transform =
        transform::scale(1.0, 0.5, 1.0) * transform::rotate_z(std::f64::consts::PI / 5.0);
    sphere.set_transform(Transform::new(transform));
    let normal = sphere.normal_at(Tuple::point(0.0, 2f64.sqrt() / 2.0, -2f64.sqrt() / 2.0));
    assert_abs_diff_eq!(
        normal,
        Tuple::vector(0.0, 0.97014, -0.24254),
        epsilon = 1e-5
    );
}

#[test]
fn test_sphere_has_default_material() {
    let sphere = Sphere::new();
    let material = sphere.material();
    let expected = Material::default();
    assert!(material.pattern.is_none());
    assert_eq!(material.color, expected.color);
    assert_eq!(material.ambient, expected.ambient);
    assert_eq!(material.diffuse, expected.diffuse);
    assert_eq!(material.specular, expected.specular);
    assert_eq!(material.shininess, expected.shininess);
}

#[test]
fn test_sphere_can_set_material() {
    let mut sphere = Sphere::new();
    let mut material = Material::default();
    material.ambient = 1.0;
    sphere.set_material(material);
    assert_eq!(sphere.material().ambient, 1.0);
}
