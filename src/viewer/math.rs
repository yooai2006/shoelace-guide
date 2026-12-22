use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn vec3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl From<[f32; 3]> for Vec3 {
    fn from([x, y, z]: [f32; 3]) -> Self {
        vec3(x, y, z)
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, other: Vec3) -> Vec3 {
        vec3(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, other: Vec3) -> Vec3 {
        vec3(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, scale: f32) -> Vec3 {
        vec3(self.x * scale, self.y * scale, self.z * scale)
    }
}

impl Vec3 {
    pub fn dot(self, other: Vec3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Vec3) -> Vec3 {
        vec3(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalized_or(self, fallback: Vec3) -> Vec3 {
        let length = self.length();
        if length > 1e-6 {
            self * (1.0 / length)
        } else {
            fallback
        }
    }

    pub fn reflected_across_plane(self, plane_normal: Vec3) -> Vec3 {
        let squared = plane_normal.dot(plane_normal);
        if squared > 1e-12 {
            self - plane_normal * (2.0 * plane_normal.dot(self) / squared)
        } else {
            self
        }
    }

    pub fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

#[derive(Clone, Copy)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let backward = (eye - target).normalized_or(vec3(0.0, 0.0, 1.0));
        let right = up.cross(backward).normalized_or(vec3(1.0, 0.0, 0.0));
        let true_up = backward.cross(right);
        Mat4([
            right.x, true_up.x, backward.x, 0.0,
            right.y, true_up.y, backward.y, 0.0,
            right.z, true_up.z, backward.z, 0.0,
            -right.dot(eye), -true_up.dot(eye), -backward.dot(eye), 1.0,
        ])
    }

    pub fn perspective(vertical_fov: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let focal = 1.0 / (vertical_fov / 2.0).tan();
        let depth = near - far;
        Mat4([
            focal / aspect, 0.0, 0.0, 0.0,
            0.0, focal, 0.0, 0.0,
            0.0, 0.0, (far + near) / depth, -1.0,
            0.0, 0.0, 2.0 * far * near / depth, 0.0,
        ])
    }

    pub fn project(&self, point: Vec3) -> [f32; 2] {
        let m = &self.0;
        let row = |r: usize| m[r] * point.x + m[4 + r] * point.y + m[8 + r] * point.z + m[12 + r];
        let w = row(3);
        [row(0) / w, row(1) / w]
    }
}

impl Mul for Mat4 {
    type Output = Mat4;
    fn mul(self, other: Mat4) -> Mat4 {
        Mat4(std::array::from_fn(|index| {
            let (column, row) = (index / 4, index % 4);
            (0..4).map(|k| self.0[k * 4 + row] * other.0[column * 4 + k]).sum()
        }))
    }
}
