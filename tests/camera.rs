use raytracer::camera::Camera;
use raytracer::matrix::Matrix;
use raytracer::transform;
use raytracer::tuple::Tuple;

use approx::assert_abs_diff_eq;

#[test]
fn test_camera_creation() {
    let hsize = 160;
    let vsize = 120;
    let field_of_view = std::f64::consts::PI / 2.0;
    let camera = Camera::new(hsize, vsize, field_of_view);
    assert_eq!(camera.hsize(), hsize);
    assert_eq!(camera.vsize(), vsize);
    assert_eq!(camera.field_of_view(), field_of_view);
    assert_eq!(camera.transform(), &Matrix::identity(4));
}

#[test]
fn test_pixel_size_horizontal_canvas() {
    let camera = Camera::new(200, 125, std::f64::consts::PI / 2.0);
    assert_abs_diff_eq!(camera.pixel_size(), 0.01, epsilon = 1e-6);
}

#[test]
fn test_pixel_size_vertical_canvas() {
    let camera = Camera::new(125, 200, std::f64::consts::PI / 2.0);
    assert_abs_diff_eq!(camera.pixel_size(), 0.01, epsilon = 1e-6);
}

#[test]
fn test_ray_for_pixel_center() {
    let camera = Camera::new(201, 101, std::f64::consts::PI / 2.0);
    let ray = camera.ray_for_pixel(100, 50);
    assert_abs_diff_eq!(ray.origin, Tuple::point(0.0, 0.0, 0.0), epsilon = 1e-6);
    assert_abs_diff_eq!(ray.direction, Tuple::vector(0.0, 0.0, -1.0), epsilon = 1e-6);
}

#[test]
fn test_ray_for_pixel_corner() {
    let camera = Camera::new(201, 101, std::f64::consts::PI / 2.0);
    let ray = camera.ray_for_pixel(0, 0);
    assert_abs_diff_eq!(ray.origin, Tuple::point(0.0, 0.0, 0.0), epsilon = 1e-6);
    assert_abs_diff_eq!(
        ray.direction,
        Tuple::vector(0.66519, 0.33259, -0.66851),
        epsilon = 1e-5
    );
}

#[test]
fn test_ray_for_pixel_transformed_camera() {
    let mut camera = Camera::new(201, 101, std::f64::consts::PI / 2.0);
    camera.set_transform(
        transform::rotate_y(std::f64::consts::PI / 4.0) * transform::translate(0.0, -2.0, 5.0),
    );
    let ray = camera.ray_for_pixel(100, 50);
    assert_abs_diff_eq!(ray.origin, Tuple::point(0.0, 2.0, -5.0), epsilon = 1e-6);
    assert_abs_diff_eq!(
        ray.direction,
        Tuple::vector(2f64.sqrt() / 2.0, 0.0, -2f64.sqrt() / 2.0),
        epsilon = 1e-5
    );
}
