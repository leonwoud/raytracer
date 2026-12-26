use raytracer::tuple::Tuple;

use approx::assert_abs_diff_eq;

#[test]
fn test_point() {
    let a = Tuple::point(4.3, -4.2, 3.1);
    assert_eq!(a.x, 4.3);
    assert_eq!(a.y, -4.2);
    assert_eq!(a.z, 3.1);
    assert_eq!(a.w, 1.0);
}

#[test]
fn test_vector() {
    let a = Tuple::vector(4.3, -4.2, 3.1);
    assert_eq!(a.x, 4.3);
    assert_eq!(a.y, -4.2);
    assert_eq!(a.z, 3.1);
    assert_eq!(a.w, 0.0);
}

#[test]
fn test_equal() {
    let a = Tuple::new(1.0, 2.0, 3.0, 1.0);
    let b = Tuple::new(1.0, 2.0, 3.0, 1.0);
    assert_abs_diff_eq!(a, b);
}

#[test]
fn test_add() {
    let a1 = Tuple::new(3.0, -2.0, 5.0, 1.0);
    let a2 = Tuple::new(-2.0, 3.0, 1.0, 0.0);
    let result = a1 + a2;
    assert_eq!(result, Tuple::new(1.0, 1.0, 6.0, 1.0));
}

#[test]
fn test_sub() {
    let p1 = Tuple::point(3.0, 2.0, 1.0);
    let p2 = Tuple::point(5.0, 6.0, 7.0);
    let result = p1 - p2;
    assert_eq!(result, Tuple::vector(-2.0, -4.0, -6.0));
}

#[test]
fn test_neg() {
    let a = Tuple::new(1.0, -2.0, 3.0, -4.0);
    let result = -a;
    assert_eq!(result, Tuple::new(-1.0, 2.0, -3.0, 4.0));
}

#[test]
fn test_mul() {
    let a = Tuple::new(1.0, -2.0, 3.0, -4.0);
    let result = a * 3.5;
    assert_eq!(result, Tuple::new(3.5, -7.0, 10.5, -14.0));
}

#[test]
fn test_div() {
    let a = Tuple::new(1.0, -2.0, 3.0, -4.0);
    let result = a / 2.0;
    assert_eq!(result, Tuple::new(0.5, -1.0, 1.5, -2.0));
}

#[test]
fn test_vector_magnitude_x() {
    let v = Tuple::vector(1.0, 0.0, 0.0);
    assert_eq!(v.magnitude(), 1.0);
}

#[test]
fn test_vector_magnitude_y() {
    let v = Tuple::vector(0.0, 1.0, 0.0);
    assert_eq!(v.magnitude(), 1.0);
}

#[test]
fn test_vector_magnitude_z() {
    let v = Tuple::vector(0.0, 0.0, 1.0);
    assert_eq!(v.magnitude(), 1.0);
}

#[test]
fn test_vector_magnitude_pos_xyz() {
    let v = Tuple::vector(1.0, 2.0, 3.0);
    assert_eq!(v.magnitude(), (14.0 as f64).sqrt());
}

#[test]
fn test_vector_magnitude_neg_xyz() {
    let v = Tuple::vector(-1.0, -2.0, -3.0);
    assert_eq!(v.magnitude(), (14.0 as f64).sqrt());
}

#[test]
fn test_vector_normalize() {
    let v = Tuple::vector(4.0, 0.0, 0.0);
    let result = v.normalize();
    assert_eq!(result, Tuple::vector(1.0, 0.0, 0.0));
}

#[test]
fn test_vector_normalize_non_unit() {
    let v = Tuple::vector(1.0, 2.0, 3.0);
    let result = v.normalize();
    let expected = Tuple::vector(
        1.0 / (14.0 as f64).sqrt(),
        2.0 / (14.0 as f64).sqrt(),
        3.0 / (14.0 as f64).sqrt(),
    );
    assert_abs_diff_eq!(result, expected);
}

#[test]
fn test_vector_magnitude_normalized() {
    let v = Tuple::vector(1.0, 2.0, 3.0);
    let norm = v.normalize();
    assert_eq!(norm.magnitude(), 1.0);
}

#[test]
fn test_dot_product() {
    let a = Tuple::vector(1.0, 2.0, 3.0);
    let b = Tuple::vector(2.0, 3.0, 4.0);
    let result = a.dot(&b);
    assert_eq!(result, 20.0);
}

#[test]
fn test_cross_product() {
    let a = Tuple::vector(1.0, 2.0, 3.0);
    let b = Tuple::vector(2.0, 3.0, 4.0);
    let result1 = a.cross(&b);
    let result2 = b.cross(&a);
    assert_eq!(result1, Tuple::vector(-1.0, 2.0, -1.0));
    assert_eq!(result2, Tuple::vector(1.0, -2.0, 1.0));
}

#[test]
fn test_reflect_vector_at_45_degrees() {
    let v = Tuple::vector(1.0, -1.0, 0.0);
    let n = Tuple::vector(0.0, 1.0, 0.0);
    let r = v.reflect(&n);
    assert_eq!(r, Tuple::vector(1.0, 1.0, 0.0));
}

#[test]
fn test_reflect_vector_off_slanted_surface() {
    let v = Tuple::vector(0.0, -1.0, 0.0);
    let n = Tuple::vector(2f64.sqrt() / 2.0, 2f64.sqrt() / 2.0, 0.0);
    let r = v.reflect(&n);
    assert_abs_diff_eq!(r, Tuple::vector(1.0, 0.0, 0.0), epsilon = 1e-5);
}
