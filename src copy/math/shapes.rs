use engine_derive::Resource;

use super::vector::Vector2;

#[derive(Debug, Resource, Clone)]
pub struct Rectangle {
    pub position: Vector2,
    pub size: Vector2,
}
pub type Point = Vector2;

impl Rectangle {
    pub fn new(position: Vector2, size: Vector2) -> Self {
        Self { position, size }
    }

    // #[inline(always)]
    // pub fn intersects(&self, other: &Rectangle) -> bool {
    //     /*
    //            return r.width > 0 && r.height > 0 && width > 0 && height > 0
    //     546:       && r.x < x + width && r.x + r.width > x
    //     547:       && r.y < y + height && r.y + r.height > y;
    //      */

    //     other.size.x > 0.
    //         && other.size.y > 0.
    //         && self.size.x > 0.
    //         && self.size.y > 0.
    //         && other.position.x < self.position.x + self.size.x
    //         && other.position.x + other.size.x > self.position.x
    //         && other.position.y < self.position.y + self.size.y
    //         && other.position.y + other.size.y > self.position.y
    // }

    #[inline]
    pub fn intersects(&self, other: &Rectangle) -> bool {
        other.size.x > 0. && other.size.y > 0. && self.size.x > 0. && self.size.y > 0.
            && (other.position.x < self.position.x + self.size.x) as u32
                & (other.position.x + other.size.x > self.position.x) as u32
                & (other.position.y < self.position.y + self.size.y) as u32
                & (other.position.y + other.size.y > self.position.y) as u32
            == 1
    }

}

impl From<(Vector2, Vector2)> for Rectangle {
    fn from(v: (Vector2, Vector2)) -> Self {
        Rectangle::new(v.0, v.1)
    }
}
