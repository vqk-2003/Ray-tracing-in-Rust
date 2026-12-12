use crate::vec3::Vec3;

pub type Color = Vec3;

pub fn write_color(pixel_color: &Color) {
    let r = pixel_color.x();
    let g = pixel_color.y();
    let b = pixel_color.z();

    // Translate the [0, 1] component values to the byte range [0, 255].
    const MIN_INTENSITY: f64 = 0.0;
    const MAX_INTENSITY: f64 = 0.999;
    let rbyte = (255.99 * r.clamp(MIN_INTENSITY, MAX_INTENSITY)) as u8;
    let gbyte = (255.99 * g.clamp(MIN_INTENSITY, MAX_INTENSITY)) as u8;
    let bbyte = (255.99 * b.clamp(MIN_INTENSITY, MAX_INTENSITY)) as u8;

    println!("{rbyte} {gbyte} {bbyte}\n");
}
