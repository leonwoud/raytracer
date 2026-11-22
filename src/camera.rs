use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::transform;
use crate::tuple::Tuple;

#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    hsize: usize,
    vsize: usize,
    field_of_view: f64,
    transform: Matrix,
    inverse_transform: Matrix,
    origin: Tuple,
    pixel_size: f64,
    half_width: f64,
    half_height: f64,
}

impl Camera {
    pub fn new(hsize: usize, vsize: usize, field_of_view: f64) -> Self {
        let half_view = (field_of_view / 2.0).tan();
        let aspect = hsize as f64 / vsize as f64;

        let (half_width, half_height) = if aspect >= 1.0 {
            (half_view, half_view / aspect)
        } else {
            (half_view * aspect, half_view)
        };

        let pixel_size = (half_width * 2.0) / hsize as f64;

        Camera {
            hsize,
            vsize,
            field_of_view,
            transform: Matrix::identity(4),
            inverse_transform: Matrix::identity(4),
            origin: Tuple::point(0.0, 0.0, 0.0),
            pixel_size,
            half_width,
            half_height,
        }
    }

    pub fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform.clone();
        self.inverse_transform = transform.inverse();
        self.origin = &self.inverse_transform * Tuple::point(0.0, 0.0, 0.0);
    }

    pub fn ray_for_pixel(&self, px: usize, py: usize) -> Ray {
        // The offset from the edge of the canvas to the pixel's center
        let xoffset = (px as f64 + 0.5) * self.pixel_size;
        let yoffset = (py as f64 + 0.5) * self.pixel_size;

        // The untransformed coordinates of the pixel in world space.
        // Remember that the camera looks toward -z, so +x is to the left.
        let world_x = self.half_width - xoffset;
        let world_y = self.half_height - yoffset;

        // Using the camera matrix, transform the canvas point and the origin,
        // and then compute the ray's direction vector.
        // Remember that the canvas is at z = -1
        let pixel = &self.inverse_transform * Tuple::point(world_x, world_y, -1.0);
        let direction = (pixel - self.origin).normalize();

        Ray::new(self.origin, direction)
    }

    pub fn render(&self, world: &crate::world::World) -> crate::canvas::Canvas {
        let mut image = crate::canvas::Canvas::new(self.hsize, self.vsize);

        for y in 0..self.vsize {
            for x in 0..self.hsize {
                let ray = self.ray_for_pixel(x, y);
                let color = world.color_at(&ray);
                image.write_pixel(x, y, color);
            }
        }

        image
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    #[test]
    fn test_camera_creation() {
        let hsize = 160;
        let vsize = 120;
        let field_of_view = std::f64::consts::PI / 2.0;
        let camera = Camera::new(hsize, vsize, field_of_view);
        assert_eq!(camera.hsize, hsize);
        assert_eq!(camera.vsize, vsize);
        assert_eq!(camera.field_of_view, field_of_view);
        assert_eq!(camera.transform, Matrix::identity(4));
    }

    #[test]
    fn test_pixel_size_horizontal_canvas() {
        let camera = Camera::new(200, 125, std::f64::consts::PI / 2.0);
        assert_abs_diff_eq!(camera.pixel_size, 0.01, epsilon = 1e-6);
    }

    #[test]
    fn test_pixel_size_vertical_canvas() {
        let camera = Camera::new(125, 200, std::f64::consts::PI / 2.0);
        assert_abs_diff_eq!(camera.pixel_size, 0.01, epsilon = 1e-6);
    }

    #[test]
    fn test_ray_for_pixel_center() {
        let camera = Camera::new(201, 101, std::f64::consts::PI / 2.0);
        let ray = camera.ray_for_pixel(100, 50);
        assert_abs_diff_eq!(ray.origin, Tuple::point(0.0, 0.0, 0.0), epsilon = 1e-6);
        assert_abs_diff_eq!(ray.direction, Tuple::vector(0.0, 0.0, -1.0), epsilon = 1e-6);
    }

    #[test]
    fn test_ray_for_pixel_corner() {
        let camera = Camera::new(201, 101, std::f64::consts::PI / 2.0);
        let ray = camera.ray_for_pixel(0, 0);
        assert_abs_diff_eq!(ray.origin, Tuple::point(0.0, 0.0, 0.0), epsilon = 1e-6);
        assert_abs_diff_eq!(
            ray.direction,
            Tuple::vector(0.66519, 0.33259, -0.66851),
            epsilon = 1e-5
        );
    }

    #[test]
    fn test_ray_for_pixel_transformed_camera() {
        let mut camera = Camera::new(201, 101, std::f64::consts::PI / 2.0);
        camera.transform =
            transform::rotate_y(std::f64::consts::PI / 4.0) * transform::translate(0.0, -2.0, 5.0);
        let ray = camera.ray_for_pixel(100, 50);
        assert_abs_diff_eq!(ray.origin, Tuple::point(0.0, 2.0, -5.0), epsilon = 1e-6);
        assert_abs_diff_eq!(
            ray.direction,
            Tuple::vector(2f64.sqrt() / 2.0, 0.0, -2f64.sqrt() / 2.0),
            epsilon = 1e-5
        );
    }
}
