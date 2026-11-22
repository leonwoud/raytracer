//use raytracer::tuple::Tuple;
use raytracer::color::Color;
use raytracer::geometry::Shape;
use raytracer::lighting::PointLight;
use raytracer::material::Material;
use raytracer::sphere::Sphere;
use raytracer::transform::{self, Transform};
use raytracer::tuple::Tuple;

fn main() -> std::io::Result<()> {
    let width = 1024;
    let height = 1024;
    let start = std::time::Instant::now();

    // Floor
    let mut floor = Sphere::new();
    let mut floor_material = Material::default();
    floor_material.color = Color::new(1.0, 0.9, 0.9);
    floor_material.specular = 0.0;
    floor.set_material(floor_material);
    floor.set_transform(Transform::new(transform::scale(10.0, 0.01, 10.0)));

    // Left wall
    let mut left_wall = Sphere::new();
    let mut left_wall_material = Material::default();
    left_wall_material.color = Color::new(1.0, 0.9, 0.9);
    left_wall_material.specular = 0.0;
    left_wall.set_material(left_wall_material);
    left_wall.set_transform(Transform::new(
        transform::translate(0.0, 0.0, 5.0)
            * transform::rotate_y(-std::f64::consts::FRAC_PI_4)
            * transform::rotate_x(std::f64::consts::FRAC_PI_2)
            * transform::scale(10.0, 0.01, 10.0),
    ));

    // Right wall
    let mut right_wall = Sphere::new();
    let mut right_wall_material = Material::default();
    right_wall_material.color = Color::new(1.0, 0.9, 0.9);
    right_wall_material.specular = 0.0;
    right_wall.set_material(right_wall_material);
    right_wall.set_transform(Transform::new(
        transform::translate(0.0, 0.0, 5.0)
            * transform::rotate_y(std::f64::consts::FRAC_PI_4)
            * transform::rotate_x(std::f64::consts::FRAC_PI_2)
            * transform::scale(10.0, 0.01, 10.0),
    ));

    // Middle sphere
    let mut middle = Sphere::new();
    let mut middle_material = Material::default();
    middle_material.color = Color::new(0.1, 1.0, 0.5);
    middle_material.diffuse = 0.7;
    middle_material.specular = 0.3;
    middle.set_material(middle_material);
    middle.set_transform(Transform::new(transform::translate(-0.5, 1.0, 0.5)));

    // Right sphere
    let mut right = Sphere::new();
    let mut right_material = Material::default();
    right_material.color = Color::new(0.5, 1.0, 0.1);
    right_material.diffuse = 0.7;
    right_material.specular = 0.3;
    right.set_material(right_material);
    right.set_transform(Transform::new(
        transform::translate(1.5, 0.5, -0.5) * transform::scale(0.5, 0.5, 0.5),
    ));

    // Left sphere
    let mut left = Sphere::new();
    let mut left_material = Material::default();
    left_material.color = Color::new(1.0, 0.8, 0.1);
    left_material.diffuse = 0.7;
    left_material.specular = 0.3;
    left.set_material(left_material);
    left.set_transform(Transform::new(
        transform::translate(-1.5, 0.33, -0.75) * transform::scale(0.33, 0.33, 0.33),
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
