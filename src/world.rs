use crate::geometry::Shape;
use crate::lighting::PointLight;
use crate::tuple::Tuple;

pub struct World {
    pub objects: Vec<Box<dyn Shape>>,
    pub light: PointLight,
}

impl World {
    pub fn new(objects: Vec<Box<dyn Shape>>, light: PointLight) -> Self {
        World { objects, light }
    }

    pub fn empty() -> Self {
        World {
            objects: Vec::new(),
            light: PointLight::new(
                Tuple::point(0.0, 0.0, 0.0),
                crate::color::Color::new(1.0, 1.0, 1.0),
            ),
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Shape>) {
        self.objects.push(object);
    }

    pub fn intersect(&self, ray: &crate::ray::Ray) -> Vec<crate::intersection::Intersection<'_>> {
        let mut intersections: Vec<crate::intersection::Intersection> = Vec::new();
        for object in &self.objects {
            let mut object_intersections = object.intersect(ray);
            intersections.append(&mut object_intersections);
        }
        intersections.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap());
        intersections
    }

    fn shade_hit(&self, comps: &crate::intersection::Computations<'_>) -> crate::color::Color {
        // We could support multiple lights by iterating over them and summing the results here,
        // but for now we only have one light.
        crate::lighting::lighting(
            comps.object.material(),
            &self.light,
            comps.point,
            comps.eyev,
            comps.normalv,
        )
    }

    pub fn color_at(&self, ray: &crate::ray::Ray) -> crate::color::Color {
        let intersections = self.intersect(ray);
        if let Some(hit) = crate::intersection::hit(&intersections) {
            let comps = crate::intersection::prepare_computations(&hit, ray);
            self.shade_hit(&comps)
        } else {
            crate::color::Color::new(0.0, 0.0, 0.0) // Black
        }
    }
}

impl Default for World {
    fn default() -> Self {
        let light = PointLight::new(
            crate::tuple::Tuple::point(-10.0, 10.0, -10.0),
            crate::color::Color::new(1.0, 1.0, 1.0),
        );

        let mut sphere1 = crate::spheres::Sphere::new();
        let mut material1 = crate::material::Material::default();
        material1.color = crate::color::Color::new(0.8, 1.0, 0.6);
        material1.diffuse = 0.7;
        material1.specular = 0.2;
        sphere1.set_material(material1);

        let mut sphere2 = crate::spheres::Sphere::new();
        sphere2.set_transform(crate::transform::scale(0.5, 0.5, 0.5));

        World {
            objects: vec![Box::new(sphere1), Box::new(sphere2)],
            light,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;

    #[test]
    fn test_default_world() {
        let world = World::default();
        assert_eq!(world.objects.len(), 2);
        assert_eq!(world.light.position, Tuple::point(-10.0, 10.0, -10.0));
        assert_eq!(world.light.intensity, Color::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn test_intersect_world_with_ray() {
        let world = World::default();
        let ray = crate::ray::Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
        let intersections = world.intersect(&ray);
        assert_eq!(intersections.len(), 4);
        assert_eq!(intersections[0].t, 4.0);
        assert_eq!(intersections[1].t, 4.5);
        assert_eq!(intersections[2].t, 5.5);
        assert_eq!(intersections[3].t, 6.0);
    }

    #[test]
    fn test_shading_an_intersection() {
        use approx::assert_abs_diff_eq;
        let world = World::default();
        let ray = crate::ray::Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
        let intersections = world.intersect(&ray);
        let hit = crate::intersection::hit(&intersections).unwrap();
        let comps = crate::intersection::prepare_computations(&hit, &ray);
        let color = world.shade_hit(&comps);
        assert_abs_diff_eq!(color, Color::new(0.38066, 0.47583, 0.2855), epsilon = 1e-5);
    }

    #[test]
    fn test_shading_an_intersection_from_inside() {
        use approx::assert_abs_diff_eq;
        let mut world = World::default();
        world.light = PointLight::new(Tuple::point(0.0, 0.25, 0.0), Color::new(1.0, 1.0, 1.0));
        let ray = crate::ray::Ray::new(Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 0.0, 1.0));
        let intersections = world.intersect(&ray);
        let hit = crate::intersection::hit(&intersections).unwrap();
        let comps = crate::intersection::prepare_computations(&hit, &ray);
        let color = world.shade_hit(&comps);
        assert_abs_diff_eq!(color, Color::new(0.90498, 0.90498, 0.90498), epsilon = 1e-5);
    }

    #[test]
    fn test_color_when_ray_misses() {
        let world = World::default();
        let ray = crate::ray::Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 1.0, 0.0));
        let color = world.color_at(&ray);
        assert_eq!(color, Color::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_color_when_ray_hits() {
        use approx::assert_abs_diff_eq;
        let world = World::default();
        let ray = crate::ray::Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
        let color = world.color_at(&ray);
        assert_abs_diff_eq!(color, Color::new(0.38066, 0.47583, 0.2855), epsilon = 1e-5);
    }
}
