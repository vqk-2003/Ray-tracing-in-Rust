use crate::vec3::{Point3, Vec3};

pub struct Ray<'a> {
    orig: &'a Point3,
    dir: &'a Vec3,
}

impl<'a> Ray<'a> {
    pub fn new(orig: &'a Point3, dir: &'a Vec3) -> Ray<'a> {
        Ray { orig, dir }
    }

    pub fn origin(&self) -> &Point3 {
        self.orig
    }

    pub fn direction(&self) -> &Vec3 {
        self.dir
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.orig + t * self.dir
    }
}
