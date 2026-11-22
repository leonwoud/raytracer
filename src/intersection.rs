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

    Computations {
        t: intersection.t,
        object: intersection.object,
        point,
        eyev,
        normalv,
        inside,
        over_point: point + normalv * EPSILON,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spheres::Sphere;

    #[test]
    fn test_intersection_creation() {
        let sphere = Sphere::new();
        let intersection = Intersection::new(3.5, &sphere);

        assert_eq!(intersection.t, 3.5);
        //assert_eq!(intersection.object, sphere);
    }

    #[test]
    fn test_aggregating_intersections() {
        let sphere = Sphere::new();
        let i1 = Intersection::new(1.0, &sphere);
        let i2 = Intersection::new(2.0, &sphere);
        let intersections = intersections(vec![i1, i2]);

        assert_eq!(intersections.len(), 2);
        assert_eq!(intersections[0].t, 1.0);
        assert_eq!(intersections[1].t, 2.0);
    }

    #[test]
    fn test_hit_all_positive_t() {
        let sphere = Sphere::new();
        let i1 = Intersection::new(1.0, &sphere);
        let i2 = Intersection::new(2.0, &sphere);
        let xs = intersections(vec![i2, i1]);
        let h = hit(&xs).unwrap();
        assert_eq!(h, i1);
    }

    #[test]
    fn test_hit_some_negative_t() {
        let sphere = Sphere::new();
        let i1 = Intersection::new(-1.0, &sphere);
        let i2 = Intersection::new(1.0, &sphere);
        let xs = intersections(vec![i2, i1]);
        let h = hit(&xs).unwrap();
        assert_eq!(h, i2);
    }

    #[test]
    fn test_hit_all_negative_t() {
        let sphere = Sphere::new();
        let i1 = Intersection::new(-2.0, &sphere);
        let i2 = Intersection::new(-1.0, &sphere);
        let xs = intersections(vec![i2, i1]);
        let h = hit(&xs);
        assert!(h.is_none());
    }

    #[test]
    fn test_hit_lowest_nonnegative_t() {
        let sphere = Sphere::new();
        let i1 = Intersection::new(5.0, &sphere);
        let i2 = Intersection::new(7.0, &sphere);
        let i3 = Intersection::new(-3.0, &sphere);
        let i4 = Intersection::new(2.0, &sphere);
        let xs = intersections(vec![i1, i2, i3, i4]);
        let h = hit(&xs).unwrap();
        assert_eq!(h, i4);
    }

    #[test]
    fn test_precomputing_state_of_intersection() {
        let ray = crate::ray::Ray::new(
            crate::tuple::Tuple::point(0.0, 0.0, -5.0),
            crate::tuple::Tuple::vector(0.0, 0.0, 1.0),
        );
        let shape = Sphere::new();
        let intersection = Intersection::new(4.0, &shape);
        let comps = prepare_computations(&intersection, &ray);
        assert_eq!(comps.t, intersection.t);
        assert_eq!(std::ptr::addr_eq(comps.object, intersection.object), true);
        assert_eq!(comps.point, crate::tuple::Tuple::point(0.0, 0.0, -1.0));
        assert_eq!(comps.eyev, crate::tuple::Tuple::vector(0.0, 0.0, -1.0));
        assert_eq!(comps.normalv, crate::tuple::Tuple::vector(0.0, 0.0, -1.0));
        assert_eq!(comps.inside, false);
    }

    #[test]
    fn test_hit_when_intersection_occurs_on_outside() {
        let ray = crate::ray::Ray::new(
            crate::tuple::Tuple::point(0.0, 0.0, -5.0),
            crate::tuple::Tuple::vector(0.0, 0.0, 1.0),
        );
        let shape = Sphere::new();
        let intersection = Intersection::new(4.0, &shape);
        let comps = prepare_computations(&intersection, &ray);
        assert_eq!(comps.point, crate::tuple::Tuple::point(0.0, 0.0, -1.0));
        assert_eq!(comps.eyev, crate::tuple::Tuple::vector(0.0, 0.0, -1.0));
        assert_eq!(comps.inside, false);
        assert_eq!(comps.normalv, crate::tuple::Tuple::vector(0.0, 0.0, -1.0));
    }

    #[test]
    fn test_hit_when_intersection_occurs_on_inside() {
        let ray = crate::ray::Ray::new(
            crate::tuple::Tuple::point(0.0, 0.0, 0.0),
            crate::tuple::Tuple::vector(0.0, 0.0, 1.0),
        );
        let shape = Sphere::new();
        let intersection = Intersection::new(1.0, &shape);
        let comps = prepare_computations(&intersection, &ray);
        assert_eq!(comps.point, crate::tuple::Tuple::point(0.0, 0.0, 1.0));
        assert_eq!(comps.eyev, crate::tuple::Tuple::vector(0.0, 0.0, -1.0));
        assert_eq!(comps.inside, true);
        assert_eq!(comps.normalv, crate::tuple::Tuple::vector(0.0, 0.0, -1.0));
    }
}
