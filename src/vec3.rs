use std::{fmt};
use auto_ops::*;

#[derive(Clone)]
pub struct Vec3 {
    e: [f64; 3],
}

impl Vec3 {
    pub fn new(e0: f64, e1: f64, e2: f64) -> Vec3 {
        Vec3 { e: [e0, e1, e2] }
    }

    pub fn x(&self) -> f64 {
        self.e[0]
    }

    pub fn y(&self) -> f64 {
        self.e[1]
    }

    pub fn z(&self) -> f64 {
        self.e[2]
    }
}

impl_op_ex!(- |a: &Vec3| -> Vec3 {
    Vec3::new(-a.e[0], -a.e[1], -a.e[2])
});

impl_op_ex!(+= |a: &mut Vec3, b: &Vec3| {
    a.e[0] += b.e[0];
    a.e[1] += b.e[1];
    a.e[2] += b.e[2];
});

impl_op_ex!(*= |a: &mut Vec3, b: f64| {
    a.e[0] *= b;
    a.e[1] *= b;
    a.e[2] *= b;
});

impl_op_ex!(/= |a: &mut Vec3, b: f64| {
    *a *= 1.0 / b;
});

impl Vec3 {
    fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    fn length_squared(&self) -> f64 {
        self.e.iter().map(|x| x.powi(2)).sum()
    }
}

// Create an alias
pub type Point3 = Vec3;

impl fmt::Display for Vec3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.e[0], self.e[1], self.e[2])
    }
}

impl_op_ex!(+ |a: &Vec3, b: &Vec3| -> Vec3 {
    Vec3::new(
        a.e[0] + b.e[0],
        a.e[1] + b.e[1],
        a.e[2] + b.e[2],
    )
});

impl_op_ex!(- |a: &Vec3, b: &Vec3| -> Vec3 {
    Vec3::new(
        a.e[0] - b.e[0], 
        a.e[1] - b.e[1], 
        a.e[2] - b.e[2],
    )
});

impl_op_ex!(* |a: &Vec3, b: &Vec3| -> Vec3 {
    Vec3::new(
        a.e[0] * b.e[0],
        a.e[1] * b.e[1],
        a.e[2] + b.e[2],
    )
});

impl_op_ex!(* |a: f64, b: &Vec3| -> Vec3 {
    Vec3::new(
        a * b.e[0], 
        a * b.e[1], 
        a * b.e[2],
    )
});

impl_op_ex!(* |a: &Vec3, b: f64| -> Vec3 {
    b * a
});

impl_op_ex!(/ |a: &Vec3, b: f64| -> Vec3 {
    (1.0 / b) * a
});

impl Vec3 {
    pub fn dot(&self, rhs: &Self) -> f64 {
        self.e[0] * rhs.e[0] + self.e[1] * rhs.e[1] + self.e[2] * rhs.e[2]
    }

    pub fn cross(&self, rhs: &Self) -> Self {
        Self::new(
            self.e[1] * rhs.e[2] - self.e[2] * rhs.e[1],
            self.e[2] * rhs.e[0] - self.e[0] * rhs.e[2],
            self.e[0] * rhs.e[1] - self.e[1] * rhs.e[0],
        )
    }

    pub fn unit_vector(&self) -> Self {
        self / self.length()
    }
}
