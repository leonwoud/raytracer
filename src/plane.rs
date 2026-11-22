use crate::geometry::Shape;
use crate::intersection::Intersection;
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::tuple::Tuple;

#[derive(Debug, Clone, PartialEq)]
struct Plane {
    transform: Transform,
    material: Material,
}

impl Plane {
    pub fn new() -> Self {
        Plane {
            transform: Transform::identity(),
            material: Material::default(),
        }
    }
}

impl Shape for Plane {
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
        if ray.direction.y.abs() < 1e-5 {
            return vec![];
        }
        let t = -ray.origin.y / ray.direction.y;
        vec![Intersection::new(t, self)]
    }

    fn local_normal_at(&self, _point: Tuple) -> Tuple {
        Tuple::vector(0.0, 1.0, 0.0)
    }

    fn material(&self) -> &crate::material::Material {
        &self.material
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    #[test]
    fn test_plane_creation() {
        let plane = Plane::new();
        assert_eq!(plane.transform(), &Transform::identity());
        assert_eq!(plane.material(), &Material::default());
    }

    #[test]
    fn test_plane_intersection() {
        let plane = Plane::new();
        let ray = Ray::new(Tuple::point(0.0, 1.0, 0.0), Tuple::vector(0.0, -1.0, 0.0));
        let intersections = plane.intersect(&ray);
        assert_eq!(intersections.len(), 1);
        assert_abs_diff_eq!(intersections[0].t, 1.0);
    }

    #[test]
    fn test_plane_normal() {
        let plane = Plane::new();
        let normal = plane.normal_at(Tuple::point(0.0, 0.0, 0.0));
        assert_eq!(normal, Tuple::vector(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_plane_parallel_ray() {
        let plane = Plane::new();
        let ray = Ray::new(Tuple::point(0.0, 10.0, 0.0), Tuple::vector(0.0, 0.0, 1.0));
        let intersections = plane.intersect(&ray);
        assert_eq!(intersections.len(), 0);
    }

    #[test]
    fn test_plane_no_intersection() {
        let plane = Plane::new();
        let ray = Ray::new(Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 0.0, 1.0));
        let intersections = plane.intersect(&ray);
        assert_eq!(intersections.len(), 0);
    }
}
