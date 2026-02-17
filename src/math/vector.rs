use std::ops;

use engine_derive::Resource;
// use crate::resources::Resource;

#[derive(Debug, Clone, Resource)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length_squared(&self) -> f32 {
        (self.x * self.x) + (self.y * self.y)
    }

    pub fn length(&self) -> f32 {
        self.length_squared().sqrt()
    }

    pub fn normalized(&self) -> Vector2 {
        let length = self.length().abs();
        if length == 0. {
            return Vector2::new(0., 0.);
        }
        Vector2::new(self.x / length.abs(), self.y / length.abs())
    }

    pub fn add_y(mut self, y: f32) -> Self {
        self.y += y;
        self
    }

    pub fn add_x(mut self, x: f32) -> Self {
        self.x += x;
        self
    }
}

impl ops::Add for Vector2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Vector2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl ops::AddAssign for Vector2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl ops::Sub for Vector2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Vector2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl ops::SubAssign for Vector2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl ops::Mul for Vector2 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Vector2::new(self.x * rhs.x, self.y * rhs.y)
    }
}

impl ops::Mul<f32> for Vector2 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Vector2::new(self.x * rhs, self.y * rhs)
    }
}

impl ops::MulAssign for Vector2 {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

impl ops::MulAssign<f32> for Vector2 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl From<Vector2> for raylib::ffi::Vector2 {
    fn from(v: Vector2) -> Self {
        raylib::ffi::Vector2 { x: v.x, y: v.y }
    }
}

impl From<raylib::ffi::Vector2> for Vector2 {
    fn from(v: raylib::ffi::Vector2) -> Self {
        Vector2 { x: v.x, y: v.y }
    }
}

impl From<Vector2> for (f32, f32) {
    fn from(v: Vector2) -> Self {
        (v.x, v.y)
    }
}

impl From<(f32, f32)> for Vector2 {
    fn from(v: (f32, f32)) -> Self {
        Vector2::new(v.0, v.1)
    }
}