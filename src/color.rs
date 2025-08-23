pub type Color = crate::vec3::Vec3;

pub fn write_color(pixel_color: &Color) {
    let r = pixel_color.e[0];
    let g = pixel_color.e[1];
    let b = pixel_color.e[2];

    let rbyte = (255.999 * r) as i32;
    let gbyte = (255.999 * g) as i32;
    let bbyte = (255.999 * b) as i32;

    println!("{rbyte} {gbyte} {bbyte}");
}
