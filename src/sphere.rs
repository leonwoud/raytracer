use crate::geometry::Shape;
use crate::intersection::Intersection;
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::tuple::Tuple;

#[derive(Debug)]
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

    fn material_mut(&mut self) -> &mut Material {
        &mut self.material
    }
}

pub fn glass_sphere() -> Sphere {
    let mut sphere = Sphere::new();
    let mut material = Material::default();
    material.transparency = 1.0;
    material.refractive_index = 1.5;
    sphere.set_material(material);
    sphere
}