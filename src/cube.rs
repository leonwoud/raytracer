use crate::geometry::Shape;
use crate::intersection::Intersection;
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct Cube {
    transform: Transform,
    material: Material,
}

impl Cube {
    pub fn new() -> Self {
        Cube {
            transform: Transform::identity(),
            material: Material::default(),
        }
    }
}

impl Shape for Cube {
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
        let mut intersections: Vec<Intersection> = Vec::new();

        let (xtmin, xtmax) = check_axis(ray.origin.x, ray.direction.x);
        let (ytmin, ytmax) = check_axis(ray.origin.y, ray.direction.y);
        let (ztmin, ztmax) = check_axis(ray.origin.z, ray.direction.z);

        let tmin = xtmin.max(ytmin).max(ztmin);
        let tmax = xtmax.min(ytmax).min(ztmax);

        if tmin > tmax {
            return intersections;
        }

        intersections.push(Intersection::new(tmin, self));
        intersections.push(Intersection::new(tmax, self));

        intersections
    }

    fn local_normal_at(&self, point: Tuple) -> Tuple {
        let maxc = point.x.abs().max(point.y.abs()).max(point.z.abs());

        if maxc == point.x.abs() {
            Tuple::vector(point.x, 0.0, 0.0)
        } else if maxc == point.y.abs() {
            Tuple::vector(0.0, point.y, 0.0)
        } else {
            Tuple::vector(0.0, 0.0, point.z)
        }
    }

    fn material(&self) -> &crate::material::Material {
        &self.material
    }

    fn material_mut(&mut self) -> &mut Material {
        &mut self.material
    }
}

fn check_axis(origin: f64, direction: f64) -> (f64, f64) {
    let tmin_numerator = -1.0 - origin;
    let tmax_numerator = 1.0 - origin;

    let (tmin, tmax) = if direction.abs() >= 1e-6 {
        (tmin_numerator / direction, tmax_numerator / direction)
    } else {
        (
            tmin_numerator * f64::INFINITY,
            tmax_numerator * f64::INFINITY,
        )
    };

    if tmin > tmax {
        (tmax, tmin)
    } else {
        (tmin, tmax)
    }
}
