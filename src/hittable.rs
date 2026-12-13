use std::rc::Rc;

use crate::{
    interval::Interval,
    material::Material,
    ray::Ray,
    vec3::{Point3, Vec3},
};

pub struct HitRecord {
    pub p: Point3,
    pub normal: Vec3,
    pub t: f64,
    pub mat: Rc<dyn Material>,
}

pub fn set_face_normal(r: &Ray, outward_normal: Vec3) -> Vec3 {
    // Set the hit record normal vector
    // NOTE: the parameter "outward_normal" is assumed
    // to have unit length
    let front_face = r.direction().dot(outward_normal) < 0.0;
    if front_face {
        outward_normal
    } else {
        -outward_normal
    }
}

pub trait Hittable {
    fn hit(&self, r: &Ray, ray_t: Interval) -> Option<HitRecord>;
}
