use std::cell::RefCell;

use raylib::texture::{Image, Texture2D};
use tracing::error;

use crate::{
    options::window_options::{WindowDecoration, WindowIcon},
    utils::get_extension_from_filename,
    Engine, ASSETS_DIRECTORY,
};

pub struct Texture {
    pub(crate) internal_texture: Texture2D,
}

impl Texture {
    pub fn load_texture(engine: &mut Engine, path: &str, texture_id: TextureId) {
        engine.global_resources.add(
            texture_id.0,
            Box::new(Texture {
                internal_texture: match engine
                    .renderer
                    .instance
                    .load_texture(&engine.renderer.thread, path)
                {
                    Ok(v) => v,
                    Err(_) => {
                        error!("could not load texture with path {}", path);
                        return;
                    }
                },
            }),
        );
    }

    pub fn asset_exists(path_in_assets: &str) -> bool {
        ASSETS_DIRECTORY.contains(path_in_assets)
    }

    pub fn find_asset(path_in_assets: &str) -> Vec<u8> {
        match ASSETS_DIRECTORY.get_file(path_in_assets) {
            Some(v) => v,
            None => {
                error!(
                    "failed to load asset at {}, file doesn't exist",
                    path_in_assets
                );
                return vec![];
            }
        }
        .contents()
        .to_vec()
    }

    pub fn load_asset(engine: &mut Engine, path_in_assets: &str, texture_id: TextureId) {
        let image_type = ImageType::from(match get_extension_from_filename(path_in_assets) {
            Some(v) => v,
            None => {
                error!("failed to load asset at {}, can't determine an image type -- consider using Texture::load_asset_pro and pick an image type yourself", path_in_assets);
                return;
            }
        });

        let should_save_raw = match &engine.options.window.window_decoration {
            WindowDecoration::Decoration { window_icon, .. } => match window_icon {
                WindowIcon::ImageId(v) => v == &texture_id.0,
                WindowIcon::DefaultIcon => false,
            },
            WindowDecoration::Undecorated => false,
        };

        Texture::load_asset_pro(
            engine,
            path_in_assets,
            texture_id,
            image_type,
            should_save_raw,
        );
    }

    pub fn load_asset_pro(
        engine: &mut Engine,
        path_in_assets: &str,
        texture_id: TextureId,
        image_type: ImageType,
        save_raw: bool,
    ) {
        let asset = Texture::find_asset(path_in_assets);
        let image =
            Image::load_image_from_mem((&image_type).into(), &asset, asset.len() as i32).unwrap();
        engine.global_resources.add(
            texture_id.0,
            Box::new(Texture {
                internal_texture: engine
                    .renderer
                    .instance
                    .load_texture_from_image(&engine.renderer.thread, &image)
                    .unwrap(),
            }),
        );

        if save_raw {
            engine
                .global_resources
                .owned_add_resource("raw_".to_owned() + texture_id.0, RefCell::new(Box::new(image)));
        }
    }
}

pub enum ImageType {
    PNG,
}

impl From<&ImageType> for &str {
    fn from(v: &ImageType) -> Self {
        match v {
            ImageType::PNG => ".png",
        }
    }
}

impl From<&str> for ImageType {
    fn from(v: &str) -> Self {
        match v {
            ".png" | "png" => Self::PNG,
            _ => panic!("invalid image type"),
        }
    }
}

pub struct TextureId<'a>(pub &'a str);
