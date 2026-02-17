use std::cell::RefCell;

use tracing::warn;

use crate::{ecs::world::World, utils::maps::{BigMap, FastMapPrelude}};

pub struct SceneManager {
    // pub(crate) current_scene: World,
    pub(crate) active_scenes: Vec<World>,
    saved_scenes: BigMap<String, RefCell<World>>,
}

impl SceneManager {
    pub fn init() -> Self {
        Self {
            // current_scene: World::init(),
            saved_scenes: BigMap::new(),
            active_scenes: vec![World::init()],
        }
    }

    pub fn current_scene(&self) -> &World {
        &self.active_scenes[0]
    }
    pub fn current_scene_mut(&mut self) -> &mut World {
        &mut self.active_scenes[0]
    }

    pub fn load_scene(&mut self, string: &str) {
        match self.saved_scenes.get(string) {
            Some(v) => {
                self.active_scenes.remove(0);
                self.active_scenes.insert(0, (*v).borrow().clone())
            },
            None => warn!("failed to load scene {}, scene does not exist", string),
        }
    }

    pub fn activate_scene(&mut self, string: &str) {
        match self.saved_scenes.get(string) {
            Some(v) => self.active_scenes.push((*v).borrow().clone()),
            None => warn!("failed to load scene {}, scene does not exist", string),
        }
    }

    pub fn save_current_scene(&mut self, string: &str) {
        if self
            .saved_scenes
            .insert(string.to_owned(), RefCell::new(self.active_scenes[0].clone()))
            .is_some()
        {
            warn!(
                "a scene with the name {} already exists, overriding existing scene ",
                string
            )
        }
    }
}
