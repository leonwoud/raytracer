use crate::color::Color;
use crate::geometry::Shape;
use crate::intersection::{Computations, Intersection, hit, prepare_computations};
use crate::lighting::{PointLight, lighting};
use crate::material::Material;
use crate::ray::Ray;
use crate::sphere::Sphere;
use crate::transform::{self, Transform};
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

    pub fn intersect(&self, ray: &Ray) -> Vec<Intersection<'_>> {
        let mut intersections: Vec<Intersection> = Vec::new();
        for object in &self.objects {
            let mut object_intersections = object.intersect(ray);
            intersections.append(&mut object_intersections);
        }
        intersections.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap());
        intersections
    }

    pub fn is_shadowed(&self, point: Tuple) -> bool {
        let v = self.light.position - point;
        let distance = v.magnitude();
        let direction = v.normalize();

        let ray = Ray::new(point, direction);
        let intersections = self.intersect(&ray);

        if let Some(hit) = hit(&intersections) {
            hit.t < distance
        } else {
            false
        }
    }

    pub fn shade_hit(&self, comps: &Computations<'_>, remaining: i32) -> Color {
        // We could support multiple lights by iterating over them and summing the results here,
        // but for now we only have one light.
        let in_shadow = self.is_shadowed(comps.over_point);

        let surface = lighting(
            comps.object,
            comps.object.material(),
            &self.light,
            comps.point,
            comps.eyev,
            comps.normalv,
            in_shadow,
        );

        let reflected = self.reflected_color(comps, remaining);
        let refracted = self.refracted_color(comps, remaining);

        let material = comps.object.material();
        if material.reflective > 0.0 && material.transparency > 0.0 {
            let reflectance = comps.schlick();
            return surface + reflected * reflectance + refracted * (1.0 - reflectance);
        }

        surface + reflected + refracted
    }

    pub fn color_at(&self, ray: &Ray, remaining: i32) -> Color {
        let intersections = self.intersect(ray);
        if let Some(hit) = hit(&intersections) {
            let comps = prepare_computations(&hit, ray, &intersections);
            self.shade_hit(&comps, remaining)
        } else {
            Color::new(0.0, 0.0, 0.0) // Black
        }
    }

    pub fn reflected_color(&self, comps: &Computations<'_>, remaining: i32) -> Color {
        if remaining <= 0 || comps.object.material().reflective == 0.0 {
            return Color::new(0.0, 0.0, 0.0);
        }

        let reflect_ray = Ray::new(comps.over_point, comps.reflectv);
        let color = self.color_at(&reflect_ray, remaining - 1);

        color * comps.object.material().reflective
    }

    pub fn refracted_color(&self, comps: &Computations<'_>, remaining: i32) -> Color {
        if remaining <= 0 || comps.object.material().transparency == 0.0 {
            return Color::new(0.0, 0.0, 0.0);
        }

        let n_ratio = comps.n1 / comps.n2;
        let cos_i = comps.eyev.dot(&comps.normalv);
        let sin2_t = n_ratio * n_ratio * (1.0 - cos_i * cos_i);

        if sin2_t > 1.0 {
            return Color::new(0.0, 0.0, 0.0);
        }

        let cos_t = (1.0 - sin2_t).sqrt();
        let direction = comps.normalv * (n_ratio * cos_i - cos_t) - comps.eyev * n_ratio;
        let refract_ray = Ray::new(comps.under_point, direction);

        let color =
            self.color_at(&refract_ray, remaining - 1) * comps.object.material().transparency;

        color
    }
}

impl Default for World {
    fn default() -> Self {
        let light = PointLight::new(Tuple::point(-10.0, 10.0, -10.0), Color::new(1.0, 1.0, 1.0));

        let mut sphere1 = Sphere::new();
        let mut material1 = Material::default();
        material1.color = Color::new(0.8, 1.0, 0.6);
        material1.diffuse = 0.7;
        material1.specular = 0.2;
        sphere1.set_material(material1);

        let mut sphere2 = Sphere::new();
        sphere2.set_transform(Transform::new(transform::scale(0.5, 0.5, 0.5)));

        World {
            objects: vec![Box::new(sphere1), Box::new(sphere2)],
            light,
        }
    }
}
