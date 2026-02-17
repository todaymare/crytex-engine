use crate::{
    ecs::{component::{convert, convert_mut}, query::Query},
    math::{vector::Vector2, shapes::Rectangle},
    renderer::Brush,
    resources::texture::{Texture, TextureId},
    utils::{colour::Colour, TimeUnit, maps::BigMap, Time},
    Constant, Engine,
};
use engine_derive::Component;
use once_cell::sync::Lazy;
use tracing::{error, warn};

#[derive(Component, Clone)]
pub struct Sprite {
    pub size: Vector2,
    pub texture: String,
}

#[derive(Debug, Component, Clone)]
pub struct RectangleSprite {
    pub size: Vector2,
    pub colour: Colour,
}

impl RectangleSprite {
    pub fn new(size: Vector2, colour: Colour) -> Self {
        Self { size, colour }
    }
}

impl From<(RectangleSprite, Transform)> for Rectangle {
    fn from(v: (RectangleSprite, Transform)) -> Self {
        Rectangle::new(
            v.1.vector,
            v.0.size,
        )
    }
}
impl From<(&RectangleSprite, &Transform)> for Rectangle {
    fn from(v: (&RectangleSprite, &Transform)) -> Self {
        Rectangle::new(
            v.1.vector.clone(),
            v.0.size.clone(),
        )
    }
}

#[derive(Debug, Component, Clone)]
pub struct Transform {
    pub vector: Vector2,
    pub rotation: f32,
}

impl Transform {
    pub fn new(vector: Vector2, rotation: f32) -> Self {
        Self { vector, rotation }
    }
}

impl Sprite {
    pub fn new(size: Vector2, texture: TextureId) -> Self {
        Self {
            size,
            texture: texture.0.to_owned(),
        }
    }
}

#[derive(Component, Clone)]
pub struct AnimationPlayer {
    current_animation: String,
    animations: BigMap<String, Animation>,
}

#[derive(Clone)]
pub struct Animation {
    internal_timer: f32,
    frame_time: f32,
    current_frame: i32,
    frames: Vec<String>,
    repeat_mode: RepeatMode,
}

impl Animation {
    pub fn new(frame_time: TimeUnit, repeat_mode: RepeatMode, frames: &[&str]) -> Self {
        Self {
            internal_timer: 0.,
            frame_time: frame_time.as_millis(),
            current_frame: 0,
            frames: frames.iter().map(|x| x.to_string()).collect(),
            repeat_mode,
        }
    }
}

impl AnimationPlayer {
    pub fn new(current_animation: &str, frames: BigMap<&str, Animation>) -> AnimationPlayer {
        AnimationPlayer {
            current_animation: current_animation.to_owned(),
            animations: frames.into_iter().map(|x| (x.0.to_owned(), x.1)).collect(),
        }
    }

    pub fn set_current_animation(&mut self, id: &str) {
        let old_current_animation = self.current_animation.clone();
        self.current_animation = id.to_owned();
        let current_animation = match self.get_current_animation_mut() {
            Some(v) => v,
            None => {
                error!(
                    "unable to update current animation to {} for predictability reasons",
                    self.current_animation
                );
                self.set_current_animation(&old_current_animation);
                return;
            }
        };
        current_animation.current_frame = 0;
        current_animation.internal_timer = 0.;
    }

    pub fn get_current_animation(&self) -> Option<&Animation> {
        match self.animations.get(&self.current_animation) {
            Some(animation) => Some(animation),
            None => {
                warn!("current animation {} doesn't exist", self.current_animation);
                None
            }
        }
    }

    pub fn get_current_animation_mut(&mut self) -> Option<&mut Animation> {
        match self.animations.get_mut(&self.current_animation) {
            Some(animation) => Some(animation),
            None => {
                warn!("current animation {} doesn't exist", self.current_animation);
                None
            }
        }
    }
}

pub fn animation_player_system(engine: &mut Engine) {
    static QUERY: Lazy<Query> = Lazy::new(|| {
        Query::new()
            .search_for::<AnimationPlayer>()
            .search_for::<Sprite>()
    });

    let delta = engine.current_scene().extension::<Time>().delta_time().as_secs_f32();

    for (components, _) in engine.current_scene_mut().query_mut(&QUERY) {
        let animation_player = convert_mut::<AnimationPlayer>(components[0]).unwrap();
        let sprite = convert_mut::<Sprite>(components[1]).unwrap();

        let current_animation = match animation_player
            .animations
            .get_mut(&animation_player.current_animation)
        {
            Some(v) => v,
            None => {
                warn!(
                    "current animation {} doesn't exist",
                    animation_player.current_animation
                );
                continue;
            }
        };
        current_animation.internal_timer += delta;

        if current_animation.internal_timer > current_animation.frame_time {
            current_animation.internal_timer -= current_animation.frame_time;
            sprite.texture = match current_animation
                .frames
                .get(current_animation.current_frame as usize)
            {
                Some(v) => v,
                None => continue,
            }
            .clone();
            current_animation.current_frame += 1;
            if current_animation.current_frame >= current_animation.frames.len() as i32
                && matches!(current_animation.repeat_mode, RepeatMode::Repeat)
            {
                current_animation.current_frame = 0;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum RepeatMode {
    Repeat,
    OneShot,
}

pub fn sprite_rendering_render_system(brush: &mut Brush, engine: &Engine) {
    static QUERY: Constant<Query> = Constant::new(|| {
        Query::new()
            .search_for::<Transform>()
            .search_for::<Sprite>()
    });

    for (components, _) in engine.current_scene().query(&QUERY) {
        let transform = convert::<Transform>(components[0]).unwrap();
        let sprite = convert::<Sprite>(components[1]).unwrap();

        match engine
            .global_resources
            .get::<Texture>(&sprite.texture)
        {
            Some(v) => brush.draw_texture(
                &v,
                transform.vector.clone(),
                transform.rotation,
                sprite.size.clone(),
            ),
            None => {
                warn!("unable to render sprite");
            }
        }
    }
}


pub fn rectangle_sprite_rendering_render_system(brush: &mut Brush, engine: &Engine) {
    static QUERY: Constant<Query> = Constant::new(|| {
        Query::new()
            .search_for::<Transform>()
            .search_for::<RectangleSprite>()
    });

    for (components, _) in engine.current_scene().query(&QUERY) {
        let transform = convert::<Transform>(components[0]).unwrap();
        let sprite = convert::<RectangleSprite>(components[1]).unwrap();

        brush.draw_rect(transform.vector.x as i32, transform.vector.y as i32, sprite.size.x as i32, sprite.size.y as i32, sprite.colour)
    }
}

pub fn fps_render_system(brush: &mut Brush, _: &Engine) {
    brush.draw_fps(0, 0)
}

pub fn clear_background_render_system(brush: &mut Brush, engine: &Engine) {
    brush.clear_background(engine.options.rendering.background_colour)
}

#[derive(Component, Clone)]
struct EntityId(usize);