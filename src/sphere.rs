use crate::geometry::Shape;
use crate::intersection::Intersection;
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::tuple::Tuple;

#[derive(Debug, Clone, PartialEq)]
pub struct Sphere {
    transform: Transform,
    material: Material,
}

impl Sphere {
    pub fn new() -> Self {
        Sphere {
            transform: Transform::identity(),
            material: Material::default(),
        }
    }
}

impl Shape for Sphere {
    fn set_material(&mut self, material: Material) {
        self.material = material;
    }
    fn set_transform(&mut self, transform: Transform) {
        self.transform = transform;
    }
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn local_intersect(&self, ray: &Ray) -> Vec<Intersection<'_>> {
        let sphere_to_ray = ray.origin - Tuple::point(0.0, 0.0, 0.0);

        let a = ray.direction.dot(&ray.direction);
        let b = 2.0 * ray.direction.dot(&sphere_to_ray);
        let c = sphere_to_ray.dot(&sphere_to_ray) - 1.0;

        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            return vec![];
        }

        let sqrt_d = discriminant.sqrt();
        let t1 = (-b - sqrt_d) / (2.0 * a);
        let t2 = (-b + sqrt_d) / (2.0 * a);
        vec![Intersection::new(t1, self), Intersection::new(t2, self)]
    }

    fn local_normal_at(&self, point: Tuple) -> Tuple {
        point - Tuple::point(0.0, 0.0, 0.0)
    }

    fn material(&self) -> &crate::material::Material {
        &self.material
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transform;
    use approx::assert_abs_diff_eq;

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
        sphere.transform = Transform::new(transform::scale(2.0, 2.0, 2.0));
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
        sphere.transform = Transform::new(transform::translate(0.0, 1.0, 0.0));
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
        sphere.transform = Transform::new(transform);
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
        assert_eq!(sphere.material, Material::default());
    }

    #[test]
    fn test_sphere_can_set_material() {
        let mut sphere = Sphere::new();
        let mut material = Material::default();
        material.ambient = 1.0;
        sphere.set_material(material);
        assert_eq!(sphere.material.ambient, 1.0);
    }
}
