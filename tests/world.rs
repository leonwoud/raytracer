use raytracer::geometry::Shape;
use raytracer::intersection::{Intersection, hit, prepare_computations};
use raytracer::lighting::PointLight;
use raytracer::patterns::StripePattern;
use raytracer::ray::Ray;
use raytracer::sphere::Sphere;
use raytracer::transform::{self, Transform};
use raytracer::tuple::Tuple;
use raytracer::world::World;

use raytracer::color::Color;

#[test]
fn test_default_world() {
    let world = World::default();
    assert_eq!(world.objects.len(), 2);
    assert_eq!(world.light.position, Tuple::point(-10.0, 10.0, -10.0));
    assert_eq!(world.light.intensity, Color::new(1.0, 1.0, 1.0));
}

#[test]
fn material_edits_on_default_world_objects_affect_shading() {
    use approx::assert_abs_diff_eq;

    let mut world = World::default();
    let expected = Color::new(0.2, 0.3, 0.4);
    let material = world.objects[0].material_mut();
    material.color = expected;
    material.ambient = 1.0;
    material.diffuse = 0.0;
    material.specular = 0.0;

    let ray = Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
    assert_abs_diff_eq!(world.color_at(&ray, 5), expected);
    assert_eq!(world.objects[0].material().color, expected);
    assert_eq!(world.objects[1].material().color, Color::WHITE);
}

#[test]
fn test_intersect_world_with_ray() {
    let world = World::default();
    let ray = Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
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
    let ray = Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
    let intersections = world.intersect(&ray);
    let hit = hit(&intersections).unwrap();
    let comps = prepare_computations(&hit, &ray, &intersections);
    let color = world.shade_hit(&comps, 5);
    assert_abs_diff_eq!(color, Color::new(0.38066, 0.47583, 0.2855), epsilon = 1e-5);
}

#[test]
fn test_shading_an_intersection_from_inside() {
    use approx::assert_abs_diff_eq;
    let mut world = World::default();
    world.light = PointLight::new(Tuple::point(0.0, 0.25, 0.0), Color::new(1.0, 1.0, 1.0));
    let ray = Ray::new(Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 0.0, 1.0));
    let intersections = world.intersect(&ray);
    let hit = hit(&intersections).unwrap();
    let comps = prepare_computations(&hit, &ray, &intersections);
    let color = world.shade_hit(&comps, 5);
    assert_abs_diff_eq!(color, Color::new(0.90498, 0.90498, 0.90498), epsilon = 1e-5);
}

#[test]
fn test_color_when_ray_misses() {
    let world = World::default();
    let ray = Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 1.0, 0.0));
    let color = world.color_at(&ray, 5);
    assert_eq!(color, Color::new(0.0, 0.0, 0.0));
}

#[test]
fn test_color_when_ray_hits() {
    use approx::assert_abs_diff_eq;
    let world = World::default();
    let ray = Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
    let color = world.color_at(&ray, 5);
    assert_abs_diff_eq!(color, Color::new(0.38066, 0.47583, 0.2855), epsilon = 1e-5);
}

#[test]
fn test_no_shadow_when_nothing_is_collinear_with_point_and_light() {
    let world = World::default();
    let point = Tuple::point(0.0, 10.0, 0.0);
    assert_eq!(world.is_shadowed(point), false);
}

#[test]
fn test_shadow_when_object_is_between_point_and_light() {
    let world = World::default();
    let point = Tuple::point(10.0, -10.0, 10.0);
    assert_eq!(world.is_shadowed(point), true);
}

#[test]
fn test_no_shadow_when_object_is_behind_light() {
    let world = World::default();
    let point = Tuple::point(-20.0, 20.0, -20.0);
    assert_eq!(world.is_shadowed(point), false);
}

#[test]
fn test_no_shadow_when_object_is_behind_point() {
    let world = World::default();
    let point = Tuple::point(-2.0, 2.0, -2.0);
    assert_eq!(world.is_shadowed(point), false);
}

#[test]
fn test_shade_hit_is_given_an_intersection_in_shadow() {
    use approx::assert_abs_diff_eq;
    let mut world = World::default();
    world.light = PointLight::new(Tuple::point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
    let sphere1 = Sphere::new();
    let mut sphere2 = Sphere::new();
    sphere2.set_transform(Transform::new(transform::translate(0.0, 0.0, 10.0)));
    world.add_object(Box::new(sphere1));
    world.add_object(Box::new(sphere2));
    let ray = Ray::new(Tuple::point(0.0, 0.0, 5.0), Tuple::vector(0.0, 0.0, 1.0));
    let intersections = world.intersect(&ray);
    let hit = hit(&intersections).unwrap();
    let comps = prepare_computations(&hit, &ray, &intersections);
    let color = world.shade_hit(&comps, 5);
    assert_abs_diff_eq!(color, Color::new(0.1, 0.1, 0.1), epsilon = 1e-5);
}

#[test]
fn test_reflected_color_for_nonreflective_material() {
    let mut world = World::default();
    let ray = Ray::new(Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 0.0, 1.0));
    world.objects[1].material_mut().ambient = 1.0;
    let i = Intersection::new(1.0, world.objects[1].as_ref());
    let comps = prepare_computations(&i, &ray, &vec![i]);
    let color = world.reflected_color(&comps, 1);
    assert_eq!(color, Color::new(0.0, 0.0, 0.0));
}

#[test]
fn test_reflected_color_for_reflective_material() {
    use approx::assert_abs_diff_eq;
    let mut world = World::default();
    let mut plane = raytracer::plane::Plane::new();
    plane.set_transform(Transform::new(transform::translate(0.0, -1.0, 0.0)));
    plane.material_mut().reflective = 0.5;
    world.add_object(Box::new(plane));
    let ray = Ray::new(
        Tuple::point(0.0, 0.0, -3.0),
        Tuple::vector(0.0, -2f64.sqrt() / 2.0, 2f64.sqrt() / 2.0),
    );
    let i = Intersection::new(2f64.sqrt(), world.objects[2].as_ref());
    let comps = prepare_computations(&i, &ray, &vec![i]);
    let color = world.reflected_color(&comps, 1);
    assert_abs_diff_eq!(color, Color::new(0.19033, 0.23791, 0.14274), epsilon = 1e-5);
}

#[test]
fn test_mutually_reflective_surfaces_respect_recursive_depth() {
    let mut world = World::empty();
    world.light = PointLight::new(Tuple::point(0.0, 0.0, -10.0), Color::WHITE);

    for y in [-1.0, 1.0] {
        let mut plane = raytracer::plane::Plane::new();
        plane.set_transform(Transform::new(transform::translate(0.0, y, 0.0)));
        let material = plane.material_mut();
        material.ambient = 1.0;
        material.diffuse = 0.0;
        material.specular = 0.0;
        material.reflective = 1.0;
        world.add_object(Box::new(plane));
    }

    let ray = Ray::new(Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 1.0, 0.0));
    for remaining in [0, 1, 5] {
        // Each permitted bounce adds one white surface contribution.
        let expected = Color::WHITE * f64::from(remaining + 1);
        assert_eq!(world.color_at(&ray, remaining), expected);
    }
}

#[test]
fn test_reflective_transparent_sphere_respects_recursive_depth() {
    use approx::assert_abs_diff_eq;

    let mut world = World::empty();
    world.light = PointLight::new(Tuple::point(0.0, 0.0, -10.0), Color::WHITE);
    let mut sphere = Sphere::new();
    let material = sphere.material_mut();
    material.ambient = 1.0;
    material.diffuse = 0.0;
    material.specular = 0.0;
    material.reflective = 0.9;
    material.transparency = 0.9;
    material.refractive_index = 1.5;
    world.add_object(Box::new(sphere));

    // Internal reflections keep hitting the sphere; transmitted rays escape.
    let ray = Ray::new(Tuple::point(0.0, 0.0, 0.0), Tuple::vector(0.0, 0.0, 1.0));
    for remaining in [i32::MIN, -1, 0, 1, 5] {
        // At normal incidence, each bounce contributes 0.9 * 0.04 of the next.
        let contribution: f64 = (0..=remaining.max(0))
            .map(|bounce| 0.036_f64.powi(bounce))
            .sum();
        assert_abs_diff_eq!(
            world.color_at(&ray, remaining),
            Color::WHITE * contribution,
            epsilon = 1e-10
        );
    }
}

#[test]
fn test_refracted_color_with_opaque_surface() {
    let mut world = World::default();
    let ray = Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
    world.objects[0].material_mut().ambient = 1.0;
    let i = Intersection::new(4.0, world.objects[0].as_ref());
    let comps = prepare_computations(&i, &ray, &vec![i]);
    let color = world.refracted_color(&comps, 5);
    assert_eq!(color, Color::new(0.0, 0.0, 0.0));
}

#[test]
fn test_refracted_color_at_maximum_recursive_depth() {
    let mut world = World::default();
    let ray = Ray::new(Tuple::point(0.0, 0.0, -5.0), Tuple::vector(0.0, 0.0, 1.0));
    world.objects[0].material_mut().ambient = 1.0;
    let i = Intersection::new(4.0, world.objects[0].as_ref());
    let comps = prepare_computations(&i, &ray, &vec![i]);
    let color = world.refracted_color(&comps, 0);
    assert_eq!(color, Color::new(0.0, 0.0, 0.0));
}

#[test]
fn test_refracted_color_under_total_internal_reflection() {
    let mut world = World::default();
    let ray = Ray::new(
        Tuple::point(0.0, 0.0, 2f64.sqrt() / 2.0),
        Tuple::vector(0.0, 1.0, 0.0),
    );
    world.objects[0].material_mut().ambient = 1.0;
    world.objects[0].material_mut().refractive_index = 1.5;
    let i1 = Intersection::new(-2f64.sqrt() / 2.0, world.objects[0].as_ref());
    let i2 = Intersection::new(2f64.sqrt() / 2.0, world.objects[0].as_ref());
    let comps = prepare_computations(&i2, &ray, &vec![i1, i2]);
    let color = world.refracted_color(&comps, 5);
    assert_eq!(color, Color::new(0.0, 0.0, 0.0));
}

#[test]
fn test_the_refracted_color_with_a_refracted_ray() {
    let mut world = World::default();
    world.objects[0].material_mut().ambient = 1.0;
    world.objects[0].material_mut().pattern = Some(Box::new(StripePattern::new(
        Color::new(0.0, 0.99888, 0.04725),
        Color::new(0.0, 0.0, 0.0),
    )));

    world.objects[1].material_mut().transparency = 1.0;
    world.objects[1].material_mut().refractive_index = 1.5;

    let ray = Ray::new(Tuple::point(0.0, 0.0, 0.1), Tuple::vector(0.0, 1.0, 0.0));

    let xs = vec![
        Intersection::new(-0.9899, world.objects[0].as_ref()),
        Intersection::new(-0.4899, world.objects[1].as_ref()),
        Intersection::new(0.4899, world.objects[1].as_ref()),
        Intersection::new(0.9899, world.objects[0].as_ref()),
    ];

    let comps = prepare_computations(&xs[2], &ray, &xs);
    let color = world.refracted_color(&comps, 5);
    assert_eq!(color, Color::new(0.0, 0.99888, 0.04725));
}

#[test]
fn test_shade_hit_with_reflective_transparent_material() {
    use approx::assert_abs_diff_eq;
    let mut world = World::default();
    let mut floor = raytracer::plane::Plane::new();
    floor.set_transform(Transform::new(transform::translate(0.0, -1.0, 0.0)));
    floor.material_mut().reflective = 0.5;
    floor.material_mut().transparency = 0.5;
    floor.material_mut().refractive_index = 1.5;
    world.add_object(Box::new(floor));

    let mut ball = Sphere::new();
    ball.material_mut().color = Color::new(1.0, 0.0, 0.0);
    ball.material_mut().ambient = 0.5;
    ball.set_transform(Transform::new(transform::translate(0.0, -3.5, -0.5)));
    world.add_object(Box::new(ball));

    let ray = Ray::new(
        Tuple::point(0.0, 0.0, -3.0),
        Tuple::vector(0.0, -2f64.sqrt() / 2.0, 2f64.sqrt() / 2.0),
    );
    let i = Intersection::new(2f64.sqrt(), world.objects[2].as_ref());
    let comps = prepare_computations(&i, &ray, &vec![i]);
    let color = world.shade_hit(&comps, 5);
    assert_abs_diff_eq!(color, Color::new(0.93391, 0.69643, 0.69243), epsilon = 1e-5);
}
