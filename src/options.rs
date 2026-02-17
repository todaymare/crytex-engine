use self::{rendering_options::RenderingOptions, window_options::WindowOptions};

pub mod rendering_options;
pub mod window_options;

pub struct Options<'a> {
    pub rendering: RenderingOptions,
    pub window: WindowOptions<'a>,
}
