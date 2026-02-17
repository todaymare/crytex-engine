#![warn(clippy::cast_ref_to_mut)]
#![allow(clippy::mut_from_ref)]
#![warn(clippy::disallowed_types)]
// Yes I know and I do not care

use std::cell::RefCell;
use std::ops::Deref;

use ecs::SystemType;
use extensions::GlobalExtension;
pub use once_cell::sync::Lazy as Constant;
use rayon::prelude::{IntoParallelRefMutIterator, ParallelIterator, IndexedParallelIterator};
use resources::{GlobalResMut, GlobalRes};
use utils::maps::{TinyMap};

use ecs::world::World;
use include_dir::{include_dir, Dir};
// use input_manager::InputManager;
use math::shapes::Rectangle;
use math::vector::Vector2;
use options::window_options::{ResizeMode, WindowDecoration, WindowIcon};
use options::Options;
use raylib::ffi::RenderTexture2D;
use raylib::prelude::{Color, RaylibDraw, Rectangle as RaylibRectangle, TraceLogLevel};
use raylib::texture::Image;
use renderer::{Brush, Renderer, TextureWrapper};
use resources::texture::TextureId;
use resources::{texture::Texture, GlobalResources};
use scene_manager::SceneManager;
use tracing::{error, event, Level};

extern crate engine_derive;
extern crate raylib;

use crate::options::window_options::WindowSize;

pub mod ecs;
// pub mod input_manager;
pub mod key;
pub mod macros;
pub mod math;
pub mod options;
pub mod prelude;
pub mod renderer;
pub mod resources;
mod scene_manager;
pub mod utils;
pub mod extensions;

mod private {
    pub trait Sealed {}
}

static ASSETS_DIRECTORY: Dir<'_> = include_dir!("./assets");

// type App = (Renderer<'a>)

pub struct Engine<'a> {
    pub renderer: Renderer<'a>,
    pub scene_manager: SceneManager,

    pub(crate) systems: Vec<fn(&mut Engine)>,

    pub options: Options<'a>,
    pub global_resources: GlobalResources,
    global_extensions: GlobalResources,

    exit_function: fn(&mut Engine),
    engine_loop_function: fn(&'a mut Engine<'a>) -> !,

    pub time_scale: f32,
    
}

// *****************************
// *
// *           API
// *
// *****************************

impl Engine<'_> {
    pub fn current_scene(&self) -> &World {
        self.scene_manager.current_scene()
    }

    pub fn current_scene_mut(&mut self) -> &mut World {
        self.scene_manager.current_scene_mut()
    }

    pub fn init(options: Options<'_>) -> Engine {
        if cfg!(debug_assertions) {
            tracing_subscriber::fmt().init();
        } else {
            raylib::set_trace_log(TraceLogLevel::LOG_NONE);
            // tracing_subscriber::fmt().with_max_level(LevelFilter::ERROR).init();
        }

        event!(Level::INFO, "Initializing Crytex Engine");

        let window_size = match options.window.window_size {
            WindowSize::FullScreen => ((0, 0), true),
            WindowSize::MaximizeWindowSize => ((0, 0), false),
            WindowSize::CanvasSize => (options.window.canvas_size, false),
            WindowSize::SetSize(x, y) => ((x, y), false),
        };
        Engine {
            renderer: Renderer::init(
                match &options.window.window_decoration {
                    WindowDecoration::Decoration { window_title, .. } => window_title,
                    WindowDecoration::Undecorated => "",
                },
                window_size.0,
                options.window.canvas_size,
                matches!(
                    options.window.window_decoration,
                    WindowDecoration::Undecorated
                ),
                window_size.1,
                &options.window.resize,
            ),
            scene_manager: SceneManager::init(),
            // input_manager: InputManager::new(),
            options,
            global_resources: GlobalResources::new(),
            global_extensions: GlobalResources::new(),
            exit_function: (|_| {}),
            engine_loop_function: Engine::engine_loop,
            time_scale: 1.,
            systems: vec![],
        }
    }

    pub fn load_asset(&mut self, path: &str, texture_id: TextureId) {
        Texture::load_asset(self, path, texture_id)
    }

    pub fn load_scene(&mut self, string: &str) {
        self.scene_manager.load_scene(string)
    }

    pub fn load_texture(&mut self, path: &str, texture_id: TextureId) {
        Texture::load_texture(self, path, texture_id)
    }

    pub fn save_scene(&mut self, string: &str) {
        self.scene_manager.save_current_scene(string)
    }

    pub fn set_engine_loop(&mut self, engine_loop_function: fn(&mut Engine) -> !) {
        self.engine_loop_function = engine_loop_function
    }

    pub fn set_exit_function(&mut self, exit_function: fn(&mut Engine)) {
        self.exit_function = exit_function
    }

    pub fn rendered_canvas_size(&self, layer: usize) -> Rectangle {
        let rect = self
            .render_options(self.renderer.render_texture_layers.get(layer).unwrap())
            .0;
        Rectangle::new(
            Vector2::new(rect.x, rect.y),
            Vector2::new(rect.width, rect.height),
        )
    }

    pub fn start(mut self) -> ! {
        match &self.options.window.window_decoration {
            WindowDecoration::Decoration { window_icon, .. } => match window_icon {
                WindowIcon::ImageId(v) => match self.global_resources.get::<Image>(
                    if v.starts_with("raw_") {
                        v.to_string()
                    } else {
                        format!("raw_{v}")
                    }
                    .as_str(),
                ) {
                    Some(v) => self.renderer.instance.set_window_icon(v.deref()),
                    None => error!("unable to load window icon, image not found"),
                },
                WindowIcon::DefaultIcon => (),
            },
            WindowDecoration::Undecorated => (),
        };
        self.engine_loop()
    }

    pub fn start_drawing(&self) -> Brush {
        self.renderer.draw()
    }

    pub fn tick(&mut self) {
        self.renderer.draw_handle = None;
        if self.renderer.should_terminate() {
            self.terminate_engine()
        }

        // self.input_manager.tick(&mut self.renderer.instance);
        run_systems(self);
        self.scene_manager.current_scene_mut().tick();

        self.render();
        self.render_to_window()
    }

    pub fn extension<T: 'static + GlobalExtension>(&self) -> GlobalRes<T> {
        match self.global_extensions.get(&T::extension_id()) {
            Some(v) => v,
            None => {
                error!("extension {} is not registered", T::extension_id());
                std::process::exit(1)
            },
        }
    }
    
    pub fn extension_mut<T: 'static + GlobalExtension>(&self) -> GlobalResMut<T> {
        match self.global_extensions.get_mut(&T::extension_id()) {
            Some(v) => v,
            None => {
                error!("extension {} is not registered", T::extension_id());
                std::process::exit(1)
            },
        }
    }

    pub fn add_global_system(&mut self, system: fn(&mut Engine)) {
        self.systems.push(system);
    }
}

impl<'a> Engine<'a> {
    pub fn register<T: GlobalExtension>(&mut self) {
        self.global_extensions.owned_add_resource(T::extension_id(), RefCell::new(Box::new(T::create())));
        T::register(self);
    }
}

// *****************************
// *
// *        INTERNAL
// *
// *****************************
impl Engine<'_> {
    fn terminate_engine(&mut self) -> ! {
        event!(Level::INFO, "Terminating Crytex Engine");
        (self.exit_function)(self);
        std::process::exit(0)
    }
    fn render(&mut self) {
        let mut brushes: TinyMap<usize, Brush> = TinyMap::default();
        for system in self.current_scene().systems.get(&SystemType::Render.id()).unwrap_or(&vec![]).iter() {
            let (render_layer, function) = match system {
                ecs::System::Render(v, v1) => (v, v1),
                _ => panic!("something went horribly wrong what the fuck")
            };

            if !brushes.contains_key(render_layer) {
                brushes.insert(*render_layer, self.renderer.draw_layer(*render_layer));
            }

            let brush = brushes.get_mut(render_layer).unwrap();
            (function)(brush, self)
        }
    }

    fn render_to_window(&mut self) {
        self.renderer.update_window_size();
        match self.renderer
                    .draw_handle
                    .as_mut() {
            Some(v) => v,
            None => return,
        }
            .clear_background(Color::BLACK);

        for render_texture in self.renderer.render_texture_layers.iter() {
            let render_options = self.render_options(render_texture);
            self.renderer
                .draw_handle
                .as_mut()
                .unwrap()
                .draw_texture_pro(
                    TextureWrapper(render_texture.texture),
                    RaylibRectangle::new(
                        0.,
                        0.,
                        render_texture.texture.width as f32,
                        -render_texture.texture.height as f32,
                    ),
                    render_options.0,
                    render_options.1,
                    0.,
                    Color::WHITE,
                );
        }
    }

    fn render_options(&self, render_texture: &RenderTexture2D) -> (RaylibRectangle, Vector2) {
        match self.options.window.resize {
            ResizeMode::Stretch => (
                RaylibRectangle::new(
                    render_texture.texture.width as f32 * 0.5,
                    render_texture.texture.height as f32 * 0.5,
                    self.renderer.instance.get_screen_width() as f32,
                    self.renderer.instance.get_screen_height() as f32,
                ),
                Vector2::new(
                    render_texture.texture.width as f32 * 0.5,
                    render_texture.texture.height as f32 * 0.5,
                ),
            ),
            ResizeMode::KeepRatio => {
                let (width, height) = (
                    self.renderer.instance.get_screen_width() as f32,
                    self.renderer.instance.get_screen_height() as f32,
                );
                // dbg!(width, height);
                let ratio = (width / render_texture.texture.width as f32)
                    .min(height / render_texture.texture.height as f32);
                (
                    RaylibRectangle::new(
                        width * 0.5,
                        height * 0.5,
                        render_texture.texture.width as f32 * ratio,
                        render_texture.texture.height as f32 * ratio,
                    ),
                    Vector2::new(
                        render_texture.texture.width as f32 * ratio * 0.5,
                        render_texture.texture.height as f32 * ratio * 0.5,
                    ),
                )
            }
            ResizeMode::None | ResizeMode::Off => (
                RaylibRectangle::new(
                    render_texture.texture.width as f32 * 0.5,
                    render_texture.texture.height as f32 * 0.5,
                    render_texture.texture.width as f32,
                    render_texture.texture.height as f32,
                ),
                Vector2::new(
                    render_texture.texture.width as f32 * 0.5,
                    render_texture.texture.height as f32 * 0.5,
                ),
            ),
        }
    }

    fn engine_loop(&mut self) -> ! {
        loop {
            self.tick()
        }
    }
}

unsafe impl Send for Engine<'_> {}
unsafe impl Sync for Engine<'_> {}

fn run_systems(engine: &mut Engine) {

    // ##################################
    //
    // GLOBAL SYSTEMS
    //
    // ##################################
    {
        let systems = core::mem::take::<Vec<_>>(&mut engine.systems);
        for system in systems.iter() {
            (system)(engine)
        }
        if !systems.is_empty() {
            engine.systems = systems;
        }
    }

    // ##################################
    //
    // WORLD SYSTEMS 
    //
    // ##################################
    {
        let systems = match engine.current_scene_mut().systems.get_mut(&SystemType::MutEngineAccess.id()) {
            Some(v) => core::mem::take::<Vec<_>>(v),
            None => vec![],
        };
        for system in systems.iter() {
            match system {
                ecs::System::MutEngineAccess(func) => func(engine),
                _ => {
                    panic!("something went horribly wrong what the fuck {system}");
                }
            }
        }
        if !systems.is_empty() {
            *engine.current_scene_mut().systems.get_mut(&SystemType::MutEngineAccess.id()).unwrap() = systems;
        }
    }
    
    {
        let mut active_scenes = core::mem::take::<Vec<_>>(&mut engine.scene_manager.active_scenes);
        active_scenes.par_iter_mut().with_min_len(2).for_each(|world| {
            let systems = match world.systems.get_mut(&SystemType::WorldSpecific.id()) {
                Some(v) => core::mem::take::<Vec<_>>(v),
                None => vec![],
            };
            for system in systems.iter() {
                match system {
                    ecs::System::WorldSpecific(v) => v(world),
                    ecs::System::EngineAccess(v) => v(world, engine),
                    _ => panic!("something went horribly wrong what the fuck")
                }
            }
            if !systems.is_empty() {
                *world.systems.get_mut(&SystemType::WorldSpecific.id()).unwrap() = systems;
            }
        });
        engine.scene_manager.active_scenes = active_scenes;
    }
}