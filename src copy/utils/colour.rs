#![allow(dead_code)]
use raylib::prelude::Color;

#[derive(Debug, Clone, Copy)]
pub struct Colour(pub(crate) Color);

impl Colour {
    pub const RED: Colour = Colour::from_rgba(255, 0, 0, 255);
    pub const BLUE: Colour = Colour::from_rgba(0, 0, 255, 255);
    pub const GREEN: Colour = Colour::from_rgba(0, 255, 0, 255);
    pub const BLACK: Colour = Colour::from_rgba(0, 0, 0, 255);
    pub const WHITE: Colour = Colour::from_rgba(255, 255, 255, 255);

    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Colour {
        Colour(Color::new(r, g, b, a))
    }
}
