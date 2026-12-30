use crate::geometry::Shape;

const EPSILON: f64 = 1e-5;

#[derive(Debug, Copy, Clone)]
pub struct Intersection<'a> {
    pub t: f64,
    pub object: &'a dyn Shape,
}

pub struct Computations<'a> {
    pub t: f64,
    pub object: &'a dyn Shape,
    pub point: crate::tuple::Tuple,
    pub eyev: crate::tuple::Tuple,
    pub normalv: crate::tuple::Tuple,
    pub inside: bool,
    pub over_point: crate::tuple::Tuple,
    pub reflectv: crate::tuple::Tuple,
}

impl<'a> Intersection<'a> {
    pub fn new(t: f64, object: &'a dyn Shape) -> Self {
        Intersection { t, object }
    }
}

impl PartialEq for Intersection<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.t == other.t && std::ptr::addr_eq(self.object, other.object)
    }
}

pub fn intersections(mut xs: Vec<Intersection>) -> Vec<Intersection> {
    xs.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap());
    xs
}

pub fn hit<'a>(xs: &[Intersection<'a>]) -> Option<Intersection<'a>> {
    xs.iter()
        .filter(|i| i.t >= 0.0)
        .min_by(|a, b| a.t.partial_cmp(&b.t).unwrap())
        .copied()
}

pub fn prepare_computations<'a>(
    intersection: &Intersection<'a>,
    ray: &crate::ray::Ray,
) -> Computations<'a> {
    let point = ray.position(intersection.t);
    let eyev = -ray.direction;
    let normalv = intersection.object.normal_at(point);
    let inside = normalv.dot(&eyev) < 0.0;
    let normalv = if inside { -normalv } else { normalv };
    let reflectv = ray.direction.reflect(&normalv);

    Computations {
        t: intersection.t,
        object: intersection.object,
        point,
        eyev,
        normalv,
        inside,
        over_point: point + normalv * EPSILON,
        reflectv,
    }
}
