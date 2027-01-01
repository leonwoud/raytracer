use crate::intersection::Intersection;
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::tuple::Tuple;

pub trait Shape: std::fmt::Debug {
    fn transform(&self) -> &Transform;
    fn material(&self) -> &crate::material::Material;
    fn material_mut(&mut self) -> &mut Material;

    fn local_intersect(&self, ray: &Ray) -> Vec<Intersection<'_>>;
    fn local_normal_at(&self, point: Tuple) -> Tuple;

    fn set_transform(&mut self, transform: Transform);
    fn set_material(&mut self, material: Material);

    fn intersect(&self, ray: &Ray) -> Vec<Intersection<'_>> {
        let local_ray = ray.transform(self.transform().inverse());
        self.local_intersect(&local_ray)
    }

    fn normal_at(&self, world_point: Tuple) -> Tuple {
        let local_point = self.transform().inverse() * world_point;
        let local_normal = self.local_normal_at(local_point);
        let world_normal = self.transform().inverse_transpose() * local_normal;
        Tuple::vector(world_normal.x, world_normal.y, world_normal.z).normalize()
    }
}

impl PartialEq for dyn Shape + '_ {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(self, other)
    }
}
