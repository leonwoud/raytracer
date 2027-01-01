use crate::geometry::Shape;
use crate::intersection::Intersection;
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct Cylinder {
    transform: Transform,
    material: Material,
    min: f64,
    max: f64,
    closed: bool,
}

impl Cylinder {
    pub fn new() -> Self {
        Cylinder {
            transform: Transform::identity(),
            material: Material::default(),
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            closed: false,
        }
    }
    pub fn set_min(&mut self, min: f64) {
        self.min = min;
    }

    pub fn set_max(&mut self, max: f64) {
        self.max = max;
    }

    pub fn set_closed(&mut self, closed: bool) {
        self.closed = closed;
    }
}

impl Shape for Cylinder {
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

        let a = ray.direction.x * ray.direction.x + ray.direction.z * ray.direction.z;

        if a.abs() < 1e-6 {
            intersect_caps(self, ray, &mut intersections);
            return intersections;
        }

        let b = 2.0 * (ray.origin.x * ray.direction.x + ray.origin.z * ray.direction.z);
        let c = ray.origin.x * ray.origin.x + ray.origin.z * ray.origin.z - 1.0;

        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            return intersections;
        }

        let sqrt_d = discriminant.sqrt();
        let mut t1 = (-b - sqrt_d) / (2.0 * a);
        let mut t2 = (-b + sqrt_d) / (2.0 * a);

        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }

        let y1 = ray.origin.y + t1 * ray.direction.y;
        if self.min < y1 && y1 < self.max {
            intersections.push(Intersection::new(t1, self));
        }

        let y2 = ray.origin.y + t2 * ray.direction.y;
        if self.min < y2 && y2 < self.max {
            intersections.push(Intersection::new(t2, self));
        }

        intersect_caps(self, ray, &mut intersections);
        intersections
    }

    fn local_normal_at(&self, point: Tuple) -> Tuple {
        let dist = point.x * point.x + point.z * point.z;

        if dist < 1.0 && point.y >= self.max - 1e-6 {
            return Tuple::vector(0.0, 1.0, 0.0);
        } else if dist < 1.0 && point.y <= self.min + 1e-6 {
            return Tuple::vector(0.0, -1.0, 0.0);
        }

        Tuple::vector(point.x, 0.0, point.z)
    }

    fn material(&self) -> &crate::material::Material {
        &self.material
    }

    fn material_mut(&mut self) -> &mut Material {
        &mut self.material
    }
}

fn check_cap(ray: &Ray, t: f64, radius: f64) -> bool {
    let x = ray.origin.x + t * ray.direction.x;
    let z = ray.origin.z + t * ray.direction.z;
    (x * x + z * z) <= radius * radius
}

fn intersect_caps<'a>(
    cylinder: &'a Cylinder,
    ray: &Ray,
    intersections: &mut Vec<Intersection<'a>>,
) {
    if !cylinder.closed || ray.direction.y.abs() < 1e-6 {
        return;
    }

    let t = (cylinder.min - ray.origin.y) / ray.direction.y;
    if check_cap(ray, t, 1.0) {
        intersections.push(Intersection::new(t, cylinder));
    }

    let t = (cylinder.max - ray.origin.y) / ray.direction.y;
    if check_cap(ray, t, 1.0) {
        intersections.push(Intersection::new(t, cylinder));
    }
}
