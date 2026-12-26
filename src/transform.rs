use crate::matrix::Matrix;
use crate::tuple::Tuple;

// TODO: Move these to contructors in Matrix impl

#[derive(Debug, Clone, PartialEq)]
pub struct Transform {
    matrix: Matrix,
    inverse: Matrix,
    inverse_transpose: Matrix,
}

impl Transform {
    pub fn new(matrix: Matrix) -> Self {
        let inverse = matrix.inverse();
        let inverse_transpose = inverse.transpose();
        Transform {
            matrix,
            inverse,
            inverse_transpose,
        }
    }

    pub fn identity() -> Self {
        return Transform::new(Matrix::identity(4));
    }

    pub fn set(&mut self, matrix: Matrix) {
        self.matrix = matrix.clone();
        self.inverse = matrix.inverse();
        self.inverse_transpose = self.inverse.transpose();
    }

    pub fn matrix(&self) -> &Matrix {
        &self.matrix
    }
    pub fn inverse(&self) -> &Matrix {
        &self.inverse
    }
    pub fn inverse_transpose(&self) -> &Matrix {
        &self.inverse_transpose
    }
}

pub fn translate(x: f64, y: f64, z: f64) -> Matrix {
    // 1, 0, 0, X,
    // 0, 1, 0, Y,
    // 0, 0, 1, Z,
    // 0, 0, 0, 1
    let mut m = Matrix::identity(4);
    m.set(0, 3, x);
    m.set(1, 3, y);
    m.set(2, 3, z);
    m
}

pub fn scale(x: f64, y: f64, z: f64) -> Matrix {
    // X, 0, 0, 0,
    // 0, Y, 0, 0,
    // 0, 0, Z, 0,
    // 0, 0, 0, 1
    let mut m = Matrix::identity(4);
    m.set(0, 0, x);
    m.set(1, 1, y);
    m.set(2, 2, z);
    m
}

pub fn shear(xy: f64, xz: f64, yx: f64, yz: f64, zx: f64, zy: f64) -> Matrix {
    // 1, XY, XZ, 0,
    // YX, 1, YZ, 0,
    // ZX, ZY, 1, 0,
    // 0, 0, 0, 1
    let mut m = Matrix::identity(4);
    m.set(0, 1, xy);
    m.set(0, 2, xz);
    m.set(1, 0, yx);
    m.set(1, 2, yz);
    m.set(2, 0, zx);
    m.set(2, 1, zy);
    m
}

pub fn rotate_x(radians: f64) -> Matrix {
    // 1, 0, 0, 0,
    // 0, cos(r), -sin(r), 0,
    // 0, sin(r), cos(r), 0,
    // 0, 0, 0, 1
    let mut m = Matrix::identity(4);
    m.set(1, 1, radians.cos());
    m.set(1, 2, -radians.sin());
    m.set(2, 1, radians.sin());
    m.set(2, 2, radians.cos());
    m
}

pub fn rotate_y(radians: f64) -> Matrix {
    // cos(r), 0, sin(r), 0,
    // 0, 1, 0, 0,
    // -sin(r), 0, cos(r), 0,
    // 0, 0, 0, 1
    let mut m = Matrix::identity(4);
    m.set(0, 0, radians.cos());
    m.set(0, 2, radians.sin());
    m.set(2, 0, -radians.sin());
    m.set(2, 2, radians.cos());
    m
}

pub fn rotate_z(radians: f64) -> Matrix {
    // cos(r), -sin(r), 0, 0,
    // sin(r), cos(r), 0, 0,
    // 0, 0, 1, 0,
    // 0, 0, 0, 1
    let mut m = Matrix::identity(4);
    m.set(0, 0, radians.cos());
    m.set(0, 1, -radians.sin());
    m.set(1, 0, radians.sin());
    m.set(1, 1, radians.cos());
    m
}

pub fn view_transform(from: Tuple, to: Tuple, up: Tuple) -> Matrix {
    let forward = (to - from).normalize();
    let upn = up.normalize();
    let left = forward.cross(&upn);
    let true_up = left.cross(&forward);
    let orientation = Matrix::from_vec(vec![
        vec![left.x, left.y, left.z, 0.0],
        vec![true_up.x, true_up.y, true_up.z, 0.0],
        vec![-forward.x, -forward.y, -forward.z, 0.0],
        vec![0.0, 0.0, 0.0, 1.0],
    ]);
    orientation * translate(-from.x, -from.y, -from.z)
}
