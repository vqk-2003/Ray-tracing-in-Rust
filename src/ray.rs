use crate::vec3::{Point3, Vec3};

pub struct Ray<'a> {
    pub orig: &'a Point3,
    pub dir: &'a Vec3,
}

impl<'a> Ray<'a> {
    pub fn new(orig: &'a Point3, dir: &'a Vec3) -> Ray<'a> {
        Ray { orig, dir }
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.orig + t * self.dir
    }
}
