use std::ffi::OsStr;
use std::path::Path;
use std::time::{Duration, Instant};

use engine_derive::Resource;

use crate::Engine;
use crate::ecs::System;
use crate::extensions::Extension;

pub mod colour;
pub mod maps;

#[derive(Clone)]
pub enum TimeUnit {
    FPS(i32),
    Millisecond(f32),
    Second(f32),
}

impl TimeUnit {
    pub fn as_millis(&self) -> f32 {
        match self {
            TimeUnit::FPS(v) => 1. / (*v) as f32,
            TimeUnit::Millisecond(v) => *v,
            TimeUnit::Second(v) => v * 1000.,
        }
    }
}

pub fn get_extension_from_filename(filename: &str) -> Option<&str> {
    Path::new(filename).extension().and_then(OsStr::to_str)
}


#[derive(Resource, Clone)]
pub struct Time {
    life_time: Instant,
    frame_time: Duration,
}

impl Time {
    pub fn tick(engine: &mut Engine) {
        let mut timer = engine.current_scene().extension_mut::<Time>();
        timer.frame_time = Duration::from_secs_f32(engine.renderer.instance.get_frame_time());
    }

    pub fn delta_time(&self) -> Duration {
        self.frame_time
    }

    pub fn life_time(&self) -> Duration {
        self.life_time.elapsed()
    }
}

impl Extension for Time {
    fn register(world: &mut crate::ecs::world::World) {
        world.add_system(System::MutEngineAccess(Self::tick));
    }

    fn extension_id() -> String {
        "time".to_string()
    }

    fn create() -> Self {
        Time {
            life_time: Instant::now(),
            frame_time: Duration::from_secs(0),
        }
    }
}