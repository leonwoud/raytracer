use crate::color::Color;
use crate::tuple::Tuple;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct PointLight {
    pub position: Tuple,
    pub intensity: Color,
}

impl PointLight {
    pub fn new(position: Tuple, intensity: Color) -> Self {
        PointLight {
            position,
            intensity,
        }
    }
}

pub fn lighting(
    object: &dyn crate::geometry::Shape,
    material: &crate::material::Material,
    light: &PointLight,
    point: Tuple,
    eyev: Tuple,
    normalv: Tuple,
    in_shadow: bool,
) -> Color {
    let color = match &material.pattern {
        Some(pattern) => pattern.get_color_at(point, object),
        None => material.color,
    };

    let effective_color = color * light.intensity;
    let ambient = effective_color * material.ambient;
    if in_shadow {
        return ambient;
    }
    let lightv = (light.position - point).normalize();
    let light_dot_normal = lightv.dot(&normalv);
    let (diffuse, specular) = if light_dot_normal < 0.0 {
        (Color::new(0.0, 0.0, 0.0), Color::new(0.0, 0.0, 0.0))
    } else {
        let diffuse = effective_color * material.diffuse * light_dot_normal;

        let reflectv = (-lightv).reflect(&normalv);
        let reflect_dot_eye = reflectv.dot(&eyev);

        let specular = if reflect_dot_eye <= 0.0 {
            Color::new(0.0, 0.0, 0.0)
        } else {
            let factor = reflect_dot_eye.powf(material.shininess);
            light.intensity * material.specular * factor
        };

        (diffuse, specular)
    };
    ambient + diffuse + specular
}
