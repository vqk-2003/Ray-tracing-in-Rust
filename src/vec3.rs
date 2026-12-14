use std::ops::{Add, AddAssign, Div, DivAssign, Index, Mul, MulAssign, Neg, Sub};

#[derive(Debug, Default, Copy, Clone)]
pub struct Vec3 {
    e: (f64, f64, f64),
}

pub type Point3 = Vec3;

impl Vec3 {
    pub fn new(e0: f64, e1: f64, e2: f64) -> Self {
        Self { e: (e0, e1, e2) }
    }

    pub fn x(&self) -> f64 {
        self.e.0
    }

    pub fn y(&self) -> f64 {
        self.e.1
    }

    pub fn z(&self) -> f64 {
        self.e.2
    }

    pub fn length_squared(&self) -> f64 {
        self.e.0.powi(2) + self.e.1.powi(2) + self.e.2.powi(2)
    }

    pub fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn dot(self, v: Self) -> f64 {
        self.e.0 * v.e.0 + self.e.1 * v.e.1 + self.e.2 * v.e.2
    }

    pub fn cross(self, v: Self) -> Self {
        Self {
            e: (
                self.e.1 * v.e.2 - self.e.2 * v.e.1,
                self.e.2 * v.e.0 - self.e.0 * v.e.2,
                self.e.0 * v.e.1 - self.e.1 * v.e.0,
            ),
        }
    }

    pub fn unit_vector(&self) -> Self {
        *self / self.length()
    }

    pub fn near_zero(&self) -> bool {
        // Return true if the vector is close to zero in all dimensions.
        const S: f64 = 1e-8;
        (self.e.0.abs() < S) && (self.e.1.abs() < S) && (self.e.2.abs() < S)
    }
}

impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.e.0, -self.e.1, -self.e.2)
    }
}

impl Index<usize> for Vec3 {
    type Output = f64;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.e.0,
            1 => &self.e.1,
            2 => &self.e.2,
            _ => panic!("Index out of bound!"),
        }
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        self.e.0 += rhs.e.0;
        self.e.1 += rhs.e.1;
        self.e.2 += rhs.e.2;
    }
}

impl MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, rhs: f64) {
        self.e.0 *= rhs;
        self.e.1 *= rhs;
        self.e.2 *= rhs;
    }
}

impl DivAssign<f64> for Vec3 {
    fn div_assign(&mut self, rhs: f64) {
        self.e.0 /= rhs;
        self.e.1 /= rhs;
        self.e.2 /= rhs;
    }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.e.0 + rhs.e.0, self.e.1 + rhs.e.1, self.e.2 + rhs.e.2)
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.e.0 - rhs.e.0, self.e.1 - rhs.e.1, self.e.2 - rhs.e.2)
    }
}

impl Mul for Vec3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(self.e.0 * rhs.e.0, self.e.1 * rhs.e.1, self.e.2 * rhs.e.2)
    }
}

impl Mul<Vec3> for f64 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        Vec3::new(self * rhs.e.0, self * rhs.e.1, self * rhs.e.2)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::new(self.e.0 * rhs, self.e.1 * rhs, self.e.2 * rhs)
    }
}

impl Div<f64> for Vec3 {
    type Output = Self;

    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.e.0 / rhs, self.e.1 / rhs, self.e.2 / rhs)
    }
}

pub fn random_range(min: f64, max: f64) -> Vec3 {
    use rand::random_range;

    Vec3::new(
        random_range(min..=max),
        random_range(min..=max),
        random_range(min..=max),
    )
}

pub fn random() -> Vec3 {
    random_range(0.0, 1.0)
}

pub fn random_unit_vector() -> Vec3 {
    loop {
        let p = random_range(-1.0, 1.0);
        let lensq = p.length_squared();
        if 1e-160 < lensq && lensq <= 1.0 {
            return p / lensq.sqrt();
        }
    }
}

pub fn random_on_hemisphere(normal: Vec3) -> Vec3 {
    let on_unit_sphere = random_unit_vector();
    if on_unit_sphere.dot(normal) > 0.0 {
        on_unit_sphere
    } else {
        -on_unit_sphere
    }
}

pub fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v - 2.0 * v.dot(n) * n
}

pub fn refract(uv: Vec3, n: Vec3, etai_over_etat: f64) -> Vec3 {
    let cos_theta = (-uv).dot(n).min(1.0);
    let r_out_perp = etai_over_etat * (uv + cos_theta * n);
    let r_out_parallel = -(1.0 - r_out_perp.length_squared()).abs().sqrt() * n;
    r_out_perp + r_out_parallel
}

pub fn random_in_unit_disk() -> Vec3 {
    use rand::random_range;

    loop {
        let p = Vec3::new(random_range(-1.0..=1.0), random_range(-1.0..=1.0), 0.0);
        if p.length_squared() < 1.0 {
            return p;
        }
    }
}
