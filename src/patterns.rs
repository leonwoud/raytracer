use crate::color::Color;
use crate::geometry::Shape;
use crate::transform::Transform;
use crate::tuple::Tuple;

pub trait Pattern: std::fmt::Debug {
    fn transform(&self) -> &Transform;
    fn set_transform(&mut self, transform: Transform);

    fn local_color_at(&self, point: Tuple) -> Color;

    fn get_color_at(&self, world_point: Tuple, object: &dyn Shape) -> Color {
        let object_point = object.transform().inverse() * world_point;
        let pattern_point = self.transform().inverse() * object_point;
        self.local_color_at(pattern_point)
    }
}

#[derive(Debug)]
pub struct StripePattern {
    a: Color,
    b: Color,
    transform: Transform,
}

impl StripePattern {
    pub fn new(a: Color, b: Color) -> Self {
        StripePattern {
            a,
            b,
            transform: Transform::identity(),
        }
    }
}

impl Pattern for StripePattern {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn set_transform(&mut self, transform: Transform) {
        self.transform = transform;
    }

    fn local_color_at(&self, point: Tuple) -> Color {
        if point.x.floor() as i32 % 2 == 0 {
            self.a
        } else {
            self.b
        }
    }
}

#[derive(Debug)]
pub struct GradientPattern {
    a: Color,
    b: Color,
    transform: Transform,
}

impl GradientPattern {
    pub fn new(a: Color, b: Color) -> Self {
        GradientPattern {
            a,
            b,
            transform: Transform::identity(),
        }
    }
}

impl Pattern for GradientPattern {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn set_transform(&mut self, transform: Transform) {
        self.transform = transform;
    }

    fn local_color_at(&self, point: Tuple) -> Color {
        let distance = self.b - self.a;
        let fraction = point.x - point.x.floor();
        self.a + distance * fraction
    }
}

#[derive(Debug)]
pub struct RingPattern {
    a: Color,
    b: Color,
    transform: Transform,
}

impl RingPattern {
    pub fn new(a: Color, b: Color) -> Self {
        RingPattern {
            a,
            b,
            transform: Transform::identity(),
        }
    }
}

impl Pattern for RingPattern {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn set_transform(&mut self, transform: Transform) {
        self.transform = transform;
    }

    fn local_color_at(&self, point: Tuple) -> Color {
        let distance = (point.x.powi(2) + point.z.powi(2)).sqrt();
        if distance.floor() as i32 % 2 == 0 {
            self.a
        } else {
            self.b
        }
    }
}

#[derive(Debug)]
pub struct CheckerPattern {
    a: Color,
    b: Color,
    transform: Transform,
}

impl CheckerPattern {
    pub fn new(a: Color, b: Color) -> Self {
        CheckerPattern {
            a,
            b,
            transform: Transform::identity(),
        }
    }
}

impl Pattern for CheckerPattern {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn set_transform(&mut self, transform: Transform) {
        self.transform = transform;
    }

    fn local_color_at(&self, point: Tuple) -> Color {
        if (point.x.floor() + point.y.floor() + point.z.floor()) as i32 % 2 == 0 {
            self.a
        } else {
            self.b
        }
    }
}
