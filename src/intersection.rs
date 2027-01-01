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
    pub under_point: crate::tuple::Tuple,
    pub n1: f64,
    pub n2: f64,
}

impl<'a> Computations<'a> {
    pub fn schlick(&self) -> f64 {
        let mut cos = self.eyev.dot(&self.normalv);

        if self.n1 > self.n2 {
            let n = self.n1 / self.n2;
            let sin2_t = n * n * (1.0 - cos * cos);
            if sin2_t > 1.0 {
                return 1.0;
            }
            let cos_t = (1.0 - sin2_t).sqrt();
            cos = cos_t;
        }

        let r0 = ((self.n1 - self.n2) / (self.n1 + self.n2)).powi(2);
        r0 + (1.0 - r0) * (1.0 - cos).powi(5)
    }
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
    intersections: &[Intersection<'a>],
) -> Computations<'a> {
    let point = ray.position(intersection.t);
    let eyev = -ray.direction;
    let normalv = intersection.object.normal_at(point);
    let inside = normalv.dot(&eyev) < 0.0;
    let normalv = if inside { -normalv } else { normalv };
    let reflectv = ray.direction.reflect(&normalv);

    let mut n1 = 1.0;
    let mut n2 = 1.0;

    let mut containers: Vec<&dyn Shape> = Vec::new();
    for i in intersections {
        if i == intersection {
            if containers.is_empty() {
                n1 = 1.0;
            } else {
                n1 = containers.last().unwrap().material().refractive_index;
            }
        }
        if containers.contains(&i.object) {
            containers.remove(containers.iter().position(|&x| x == i.object).unwrap());
        } else {
            containers.push(i.object);
        }

        if i == intersection {
            if containers.is_empty() {
                n2 = 1.0;
            } else {
                n2 = containers.last().unwrap().material().refractive_index;
            }
            break;
        }
    }

    Computations {
        t: intersection.t,
        object: intersection.object,
        point,
        eyev,
        normalv,
        inside,
        over_point: point + normalv * EPSILON,
        reflectv,
        under_point: point - normalv * EPSILON,
        n1,
        n2,
    }
}
