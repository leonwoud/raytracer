use raytracer::matrix::Matrix;
use raytracer::transform::{rotate_x, rotate_y, rotate_z, scale, shear, translate, view_transform};
use raytracer::tuple::Tuple;

use approx::assert_abs_diff_eq;

#[test]
fn test_translation() {
    let transform = translate(5.0, -3.0, 2.0);
    let p = Tuple::point(-3.0, 4.0, 5.0);
    let expected = Tuple::point(2.0, 1.0, 7.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_inverse_translation() {
    // The inverse of a translation should move in the opposite direction
    let transform = translate(5.0, -3.0, 2.0);
    let inv = transform.inverse();
    let p = Tuple::point(-3.0, 4.0, 5.0);
    let expected = Tuple::point(-8.0, 7.0, 3.0);
    let result = inv * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_vector_translation() {
    // Translation should not affect vectors
    let transform = translate(5.0, -3.0, 2.0);
    let v = Tuple::vector(-3.0, 4.0, 5.0);
    let result = transform * v;
    assert_abs_diff_eq!(result, v);
}

#[test]
fn test_scaling() {
    let transform = scale(2.0, 3.0, 4.0);
    let p = Tuple::point(-4.0, 6.0, 8.0);
    let expected = Tuple::point(-8.0, 18.0, 32.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_inverse_scaling() {
    let transform = scale(2.0, 3.0, 4.0);
    let inv = transform.inverse();
    let p = Tuple::point(-4.0, 6.0, 8.0);
    let expected = Tuple::point(-2.0, 2.0, 2.0);
    let result = inv * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_reflection_x() {
    let transform = scale(-1.0, 1.0, 1.0);
    let p = Tuple::point(2.0, 3.0, 4.0);
    let expected = Tuple::point(-2.0, 3.0, 4.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_rotation_x() {
    let half_quarter = rotate_x(std::f64::consts::PI / 4.0);
    let full_quarter = rotate_x(std::f64::consts::PI / 2.0);
    let p = Tuple::point(0.0, 1.0, 0.0);
    let expected_half = Tuple::point(0.0, 2f64.sqrt() / 2.0, 2f64.sqrt() / 2.0);
    let expected_full = Tuple::point(0.0, 0.0, 1.0);
    let result_half = half_quarter * p;
    let result_full = full_quarter * p;
    assert_abs_diff_eq!(result_half, expected_half, epsilon = 1e-5);
    assert_abs_diff_eq!(result_full, expected_full, epsilon = 1e-5);
}

#[test]
fn test_rotation_y() {
    let half_quarter = rotate_y(std::f64::consts::PI / 4.0);
    let full_quarter = rotate_y(std::f64::consts::PI / 2.0);
    let p = Tuple::point(0.0, 0.0, 1.0);
    let expected_half = Tuple::point(2f64.sqrt() / 2.0, 0.0, 2f64.sqrt() / 2.0);
    let expected_full = Tuple::point(1.0, 0.0, 0.0);
    let result_half = half_quarter * p;
    let result_full = full_quarter * p;
    assert_abs_diff_eq!(result_half, expected_half, epsilon = 1e-5);
    assert_abs_diff_eq!(result_full, expected_full, epsilon = 1e-5);
}

#[test]
fn test_rotation_z() {
    let half_quarter = rotate_z(std::f64::consts::PI / 4.0);
    let full_quarter = rotate_z(std::f64::consts::PI / 2.0);
    let p = Tuple::point(0.0, 1.0, 0.0);
    let expected_half = Tuple::point(-2f64.sqrt() / 2.0, 2f64.sqrt() / 2.0, 0.0);
    let expected_full = Tuple::point(-1.0, 0.0, 0.0);
    let result_half = half_quarter * p;
    let result_full = full_quarter * p;
    assert_abs_diff_eq!(result_half, expected_half, epsilon = 1e-5);
    assert_abs_diff_eq!(result_full, expected_full, epsilon = 1e-5);
}

#[test]
fn test_inverse_rotation() {
    let half_quarter = rotate_x(std::f64::consts::PI / 4.0);
    let inv = half_quarter.inverse();
    let p = Tuple::point(0.0, 1.0, 0.0);
    let expected = Tuple::point(0.0, 2f64.sqrt() / 2.0, -2f64.sqrt() / 2.0);
    let result = inv * p;
    assert_abs_diff_eq!(result, expected, epsilon = 1e-5);
}

#[test]
fn test_shearing_x_proportional_to_y() {
    let transform = shear(1.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let p = Tuple::point(2.0, 3.0, 4.0);
    let expected = Tuple::point(5.0, 3.0, 4.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_shearing_x_proportional_to_z() {
    let transform = shear(0.0, 1.0, 0.0, 0.0, 0.0, 0.0);
    let p = Tuple::point(2.0, 3.0, 4.0);
    let expected = Tuple::point(6.0, 3.0, 4.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_shearing_y_proportional_to_x() {
    let transform = shear(0.0, 0.0, 1.0, 0.0, 0.0, 0.0);
    let p = Tuple::point(2.0, 3.0, 4.0);
    let expected = Tuple::point(2.0, 5.0, 4.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_shearing_y_proportional_to_z() {
    let transform = shear(0.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    let p = Tuple::point(2.0, 3.0, 4.0);
    let expected = Tuple::point(2.0, 7.0, 4.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_shearing_z_proportional_to_x() {
    let transform = shear(0.0, 0.0, 0.0, 0.0, 1.0, 0.0);
    let p = Tuple::point(2.0, 3.0, 4.0);
    let expected = Tuple::point(2.0, 3.0, 6.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_shearing_z_proportional_to_y() {
    let transform = shear(0.0, 0.0, 0.0, 0.0, 0.0, 1.0);
    let p = Tuple::point(2.0, 3.0, 4.0);
    let expected = Tuple::point(2.0, 3.0, 7.0);
    let result = transform * p;
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_chained_transformations() {
    let p = Tuple::point(1.0, 0.0, 1.0);
    let a = rotate_x(std::f64::consts::PI / 2.0);
    let b = scale(5.0, 5.0, 5.0);
    let c = translate(10.0, 5.0, 7.0);
    let p2 = a * p;
    let p3 = b * p2;
    let p4 = c * p3;
    let expected = Tuple::point(15.0, 0.0, 7.0);
    assert_abs_diff_eq!(p4, expected, epsilon = 1e-5);
}

#[test]
fn test_chained_applied_in_reverse_order() {
    let p = Tuple::point(1.0, 0.0, 1.0);
    let a = rotate_x(std::f64::consts::PI / 2.0);
    let b = scale(5.0, 5.0, 5.0);
    let c = translate(10.0, 5.0, 7.0);
    let t = c * b * a;
    let result = t * p;
    let expected = Tuple::point(15.0, 0.0, 7.0);
    assert_abs_diff_eq!(result, expected, epsilon = 1e-5);
}

#[test]
fn test_view_transform_default_orientation() {
    let from = Tuple::point(0.0, 0.0, 0.0);
    let to = Tuple::point(0.0, 0.0, -1.0);
    let up = Tuple::vector(0.0, 1.0, 0.0);
    let t = view_transform(from, to, up);
    assert_abs_diff_eq!(t, Matrix::identity(4));
}

#[test]
fn test_view_transform_looking_in_positive_z_direction() {
    let from = Tuple::point(0.0, 0.0, 0.0);
    let to = Tuple::point(0.0, 0.0, 1.0);
    let up = Tuple::vector(0.0, 1.0, 0.0);
    let t = view_transform(from, to, up);
    assert_abs_diff_eq!(t, scale(-1.0, 1.0, -1.0));
}

#[test]
fn test_view_transform_moves_the_world() {
    let from = Tuple::point(0.0, 0.0, 8.0);
    let to = Tuple::point(0.0, 0.0, 0.0);
    let up = Tuple::vector(0.0, 1.0, 0.0);
    let t = view_transform(from, to, up);
    assert_abs_diff_eq!(t, translate(0.0, 0.0, -8.0));
}

#[test]
fn test_view_transform_arbitrary() {
    let from = Tuple::point(1.0, 3.0, 2.0);
    let to = Tuple::point(4.0, -2.0, 8.0);
    let up = Tuple::vector(1.0, 1.0, 0.0);
    let t = view_transform(from, to, up);
    let expected = Matrix::from_vec(vec![
        vec![-0.50709, 0.50709, 0.67614, -2.36643],
        vec![0.76772, 0.60609, 0.12122, -2.82843],
        vec![-0.35857, 0.59761, -0.71714, 0.00000],
        vec![0.00000, 0.00000, 0.00000, 1.00000],
    ]);
    assert_abs_diff_eq!(t, expected, epsilon = 1e-4);
}
