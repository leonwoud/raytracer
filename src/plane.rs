use crate::geometry::Shape;
use crate::intersection::Intersection;
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct Plane {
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

    fn material_mut(&mut self) -> &mut Material {
        &mut self.material
    }
}
