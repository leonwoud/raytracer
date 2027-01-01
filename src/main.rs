use raytracer::color::Color;
use raytracer::cone::Cone;
use raytracer::cube::Cube;
use raytracer::geometry::Shape;
use raytracer::lighting::PointLight;
use raytracer::material::Material;
use raytracer::patterns::{CheckerPattern, Pattern};
use raytracer::plane::Plane;
use raytracer::sphere::Sphere;
use raytracer::transform::{self, Transform};
use raytracer::tuple::Tuple;

fn main() -> std::io::Result<()> {
    let width = 1024;
    let height = 1024;
    let start = std::time::Instant::now();

    // Floor
    let mut floor = Plane::new();
    let mut floor_material = Material::default();

    let mut floor_pattern = CheckerPattern::new(Color::WHITE, Color::BLACK);
    // Sample the middle of a checker layer so rounding at y = 0 cannot flip colors.
    let floor_pattern_matrix =
        transform::translate(0.0, -0.25, 0.0) * transform::scale(0.5, 0.5, 0.5);
    floor_pattern.set_transform(Transform::new(floor_pattern_matrix));
    floor_material.pattern = Some(Box::new(floor_pattern));

    floor_material.color = Color::new(1.0, 0.9, 0.9);
    floor_material.specular = 0.0;
    //floor_material.reflective = 0.5;
    floor.set_material(floor_material);

    // Left wall
    let mut left_wall = Plane::new();
    let mut left_wall_material = Material::default();
    left_wall_material.color = Color::new(1.0, 0.9, 0.9);
    left_wall_material.specular = 0.0;
    left_wall.set_material(left_wall_material);
    left_wall.set_transform(Transform::new(
        transform::translate(0.0, 0.0, 5.0)
            * transform::rotate_y(-std::f64::consts::FRAC_PI_4)
            * transform::rotate_x(std::f64::consts::FRAC_PI_2),
    ));

    // Right wall
    let mut right_wall = Plane::new();
    let mut right_wall_material = Material::default();
    right_wall_material.color = Color::new(1.0, 0.9, 0.9);
    right_wall_material.specular = 0.0;
    right_wall.set_material(right_wall_material);
    right_wall.set_transform(Transform::new(
        transform::translate(0.0, 0.0, 5.0)
            * transform::rotate_y(std::f64::consts::FRAC_PI_4)
            * transform::rotate_x(std::f64::consts::FRAC_PI_2),
    ));

    // Middle sphere
    let mut middle = Sphere::new();
    let mut middle_material = Material::default();

    let mut pattern = CheckerPattern::new(Color::new(0.1, 1.0, 0.5), Color::new(0.5, 1.0, 0.1));
    let mut pattern_matrix = transform::scale(0.5, 0.5, 0.5);
    pattern_matrix = pattern_matrix * transform::rotate_y(std::f64::consts::FRAC_PI_4);
    pattern.set_transform(Transform::new(pattern_matrix));
    middle_material.pattern = Some(Box::new(pattern));

    middle_material.color = Color::new(0.1, 1.0, 0.5);
    middle_material.diffuse = 0.2;
    middle_material.specular = 1.0;
    middle_material.reflective = 0.5;
    middle.set_material(middle_material);
    middle.set_transform(Transform::new(transform::translate(-0.5, 1.0, 0.5)));

    // Right cube
    let mut right: Sphere = Sphere::new();
    let mut right_material = Material::default();
    right_material.color = Color::new(0.0, 0.0, 0.8);
    right_material.diffuse = 0.01;
    right_material.specular = 1.0;
    right_material.transparency = 0.9;
    right_material.reflective = 0.9;
    right_material.refractive_index = 1.5;
    right_material.shininess = 300.0;
    right_material.ambient = 0.0;
    right.set_material(right_material);
    right.set_transform(Transform::new(
        transform::translate(1.5, 0.5, -0.5) * transform::scale(0.5, 0.5, 0.5),
    ));

    // Left cube
    let mut left = Cube::new();
    let mut left_material = Material::default();
    left_material.color = Color::new(1.0, 0.8, 0.1);
    left_material.diffuse = 0.8;
    left_material.specular = 0.3;
    left.set_material(left_material);
    left.set_transform(Transform::new(
        transform::translate(-1.5, 0.33, -0.75) * transform::scale(0.33, 0.33, 0.33),
    ));

    // Cone
    let mut cone = Cone::new();
    cone.set_closed(true);
    cone.set_min(-1.0);
    cone.set_max(0.0);
    let mut cone_material = Material::default();
    cone_material.color = Color::new(0.8, 0.1, 0.1);
    cone_material.diffuse = 0.8;
    cone_material.specular = 0.3;
    cone.set_material(cone_material);
    cone.set_transform(Transform::new(
        transform::translate(0.0, 1.0, -1.0) * transform::scale(0.5, 1.0, 0.5),
    ));

    // Light source
    let light_position = Tuple::point(-10.0, 10.0, -10.0);
    let light_color = Color::new(1.0, 1.0, 1.0);
    let light = PointLight::new(light_position, light_color);

    // Create a world and add the objects and light
    let mut world = raytracer::world::World::empty();
    world.add_object(Box::new(floor));
    world.add_object(Box::new(left_wall));
    world.add_object(Box::new(right_wall));
    world.add_object(Box::new(middle));
    world.add_object(Box::new(right));
    world.add_object(Box::new(left));
    world.add_object(Box::new(cone));
    world.light = light;

    // Camera
    let mut camera = raytracer::camera::Camera::new(width, height, std::f64::consts::FRAC_PI_3);
    camera.set_transform(raytracer::transform::view_transform(
        Tuple::point(0.0, 1.5, -5.0),
        Tuple::point(0.0, 1.0, 0.0),
        Tuple::vector(0.0, 1.0, 0.0),
    ));

    let canvas = camera.render(&world);
    println!("Rendered {width}x{height} in {:.2?}", start.elapsed());
    let file_start = std::time::Instant::now();
    canvas.write_binary("canvas.ppm")?;
    let file_elapsed = file_start.elapsed();
    println!("Wrote canvas.ppm to disk in: {:.2?}", file_elapsed);
    Ok(())
}
