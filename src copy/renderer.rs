use raylib::{
    prelude::{
        Color, RaylibDraw, RaylibDrawHandle, RaylibTextureMode, RaylibTextureModeExt, Rectangle,
    },
    texture::RenderTexture2D,
    RaylibHandle, RaylibThread,
};
use tracing::warn;

use crate::{
    math::vector::Vector2, options::window_options::ResizeMode, resources::texture::Texture,
    utils::colour::Colour,
};

pub struct Renderer<'a> {
    pub(crate) instance: RaylibHandle,
    pub(crate) thread: RaylibThread,

    pub(crate) render_texture_layers: Vec<RenderTexture2D>,
    pub(crate) current_layer: usize,
    pub(crate) draw_handle: Option<RaylibDrawHandle<'a>>,

    pub(crate) window_size: (usize, usize),
}

impl Renderer<'_> {
    pub fn init<'a>(
        title: &str,
        (window_x, window_y): (usize, usize),
        (render_texture_x, render_texture_y): (usize, usize),
        undecorated: bool,
        full_screen: bool,
        resizeable: &ResizeMode,
    ) -> Renderer<'a> {
        let mut b = raylib::init();
        b.size(window_x as i32, window_y as i32).title(title);
        if undecorated {
            b.undecorated();
        }
        if full_screen {
            b.fullscreen();
        }
        if !matches!(resizeable, ResizeMode::Off) {
            b.resizable();
        }
        let (mut handle, thread) = b.build();
        let render_texture = handle
            .load_render_texture(&thread, render_texture_x as u32, render_texture_y as u32)
            .unwrap();
        Renderer {
            instance: handle,
            thread,
            render_texture_layers: vec![render_texture],
            current_layer: 0,
            draw_handle: None,
            window_size: (window_x, window_y),
        }
    }

    pub fn set_window_size(&mut self, x: usize, y: usize) {
        self.instance.set_window_size(x as i32, y as i32)
    }
    pub fn set_canvas_resolution(&mut self, x: usize, y: usize) {
        self.render_texture_layers[0] = self
            .instance
            .load_render_texture(&self.thread, x as u32, y as u32)
            .unwrap()
    }

    pub fn should_terminate(&self) -> bool {
        self.instance.window_should_close()
    }

    pub fn change_layer(&mut self, layer: usize) {
        if self.render_texture_layers.len() >= layer {
            warn!("unable to change the current layer to {}, layer doesn't exist, creating layers until that point", layer);

            let texture = self.render_texture_layers.get(0).unwrap().texture;
            for _ in layer..self.render_texture_layers.len() {
                self.render_texture_layers.push(
                    self.instance
                        .load_render_texture(
                            &self.thread,
                            texture.width as u32,
                            texture.height as u32,
                        )
                        .unwrap(),
                )
            }
        }
        self.current_layer = layer
    }

    pub fn create_layer(&mut self, canvas_size: (usize, usize)) {
        self.render_texture_layers.push(
            self.instance
                .load_render_texture(&self.thread, canvas_size.0 as u32, canvas_size.1 as u32)
                .unwrap(),
        );
        self.current_layer = self.render_texture_layers.len() - 1;
    }

    pub fn set_target_fps(&mut self, fps: usize) {
        self.instance.set_target_fps(fps as u32)
    }

    pub fn window_size(&self) -> (usize, usize) {
        dbg!(self.window_size);
        self.window_size
    }

    pub fn update_window_size(&mut self) {
        self.window_size = (
            self.instance.get_screen_width() as usize,
            self.instance.get_screen_height() as usize,
        );
    }

    pub fn draw(&self) -> Brush {
        self.draw_layer(self.current_layer)
    }

    pub fn draw_layer(&self, layer: usize) -> Brush {
        let slf = unsafe { &mut *(self as *const Renderer as *mut Renderer) };
        if self.draw_handle.is_none() {
            slf.draw_handle = Some(slf.instance.begin_drawing(&slf.thread));
        }
        Brush { draw_handle: slf.draw_handle.as_mut().unwrap().begin_texture_mode(&slf.thread, match slf.render_texture_layers.get_mut(layer) {
            Some(v) => v,
            None => {
                warn!("failed to create a brush for the layer {} creating one for the current layer, layer doesn't exist", layer);
                return self.draw()
            },
        }),
            layer, }
    }
}

pub struct Brush<'a> {
    draw_handle: RaylibTextureMode<'a, RaylibDrawHandle<'a>>,
    layer: usize,
}

impl<'a> Brush<'a> {
    fn draw_handle(&mut self) -> &mut RaylibTextureMode<'a, RaylibDrawHandle<'a>> {
        &mut self.draw_handle
    }

    pub fn draw_circle(&mut self, x: i32, y: i32, r: f32, colour: Colour) {
        self.draw_handle.draw_circle(x, y, r, colour.0)
    }
    pub fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, colour: Colour) {
        self.draw_handle.draw_rectangle(x, y, w, h, colour.0)
    }

    pub fn draw_rect_outline(&mut self, x: i32, y: i32, w: i32, h: i32, colour: Colour) {
        self.draw_handle()
            .draw_rectangle_lines(x, y, w, h, colour.0);
    }

    pub fn draw_text(&mut self, text: &str, x: i32, y: i32, font_size: i32, colour: Colour) {
        self.draw_handle().draw_text(
            text,
            x - font_size * (text.len() - 1) as i32 / 2,
            y - font_size / 2,
            font_size,
            colour.0,
        );
    }

    pub fn draw_texture(
        &mut self,
        texture: &Texture,
        position: Vector2,
        rotation: f32,
        size: Vector2,
    ) {
        // println!("draw texture");
        self.draw_handle().draw_texture_pro(
            &texture.internal_texture,
            Rectangle::new(
                0.,
                0.,
                texture.internal_texture.width as f32,
                texture.internal_texture.height as f32,
            ),
            Rectangle::new(position.x.ceil(), position.y.ceil(), size.x, size.y),
            Vector2::new(size.x * 0.5, size.y * 0.5),
            rotation,
            Color::WHITE,
        );
    }

    pub fn draw_fps(&mut self, x: i32, y: i32) {
        self.draw_handle().draw_fps(x, y);
    }

    pub fn add_tint(&mut self, raylib: &Renderer, colour: Colour) {
        let render_texture = raylib.render_texture_layers.get(self.layer).unwrap();
        self.draw_handle().draw_texture_pro(
            TextureWrapper(render_texture.texture),
            Rectangle::new(
                0.,
                0.,
                render_texture.texture.width as f32,
                -render_texture.texture.height as f32,
            ),
            Rectangle::new(
                0.,
                0.,
                render_texture.texture.width as f32,
                render_texture.texture.height as f32,
            ),
            Vector2::new(0., 0.),
            0.,
            colour.0,
        )
    }

    pub fn clear_background(&mut self, colour: Colour) {
        self.draw_handle().clear_background(colour.0);
    }
}

pub(crate) struct TextureWrapper(pub(crate) raylib::ffi::Texture);
impl AsRef<raylib::ffi::Texture> for TextureWrapper {
    fn as_ref(&self) -> &raylib::ffi::Texture {
        &self.0
    }
}
