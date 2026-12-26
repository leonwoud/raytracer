use raytracer::color::Color;

use approx::assert_abs_diff_eq;

#[test]
fn test_color() {
    let color = Color::new(-0.5, 0.4, 1.7);
    assert_eq!(color.red, -0.5);
    assert_eq!(color.green, 0.4);
    assert_eq!(color.blue, 1.7);
}

#[test]
fn test_add_colors() {
    let c1 = Color::new(0.9, 0.6, 0.75);
    let c2 = Color::new(0.7, 0.1, 0.25);
    let result = c1 + c2;
    assert_eq!(result, Color::new(1.6, 0.7, 1.0));
}

#[test]
fn test_subtract_colors() {
    let c1 = Color::new(0.9, 0.6, 0.75);
    let c2 = Color::new(0.7, 0.1, 0.25);
    let result = c1 - c2;
    let expected = Color::new(0.2, 0.5, 0.5);
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_multiply_color_by_scalar() {
    let c = Color::new(0.2, 0.3, 0.4);
    let result = c * 2.0;
    let expected = Color::new(0.4, 0.6, 0.8);
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_multiply_colors() {
    let c1 = Color::new(1.0, 0.2, 0.4);
    let c2 = Color::new(0.9, 1.0, 0.1);
    let result = c1 * c2;
    let expected = Color::new(0.9, 0.2, 0.04);
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_hadamard_product() {
    let c1 = Color::new(1.0, 0.2, 0.4);
    let c2 = Color::new(0.9, 1.0, 0.1);
    let result = c1.hadamard_product(&c2);
    let expected = Color::new(0.9, 0.2, 0.04);
    assert_abs_diff_eq!(result, expected);
}
