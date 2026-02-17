#![allow(dead_code)]
use engine_derive::Resource;
use itertools::Itertools;
use raylib::input::key_from_i32;
use tracing::warn;

use crate::{key::Key, utils::maps::{FastMapPrelude, BigMap, TinySet}, extensions::{GlobalExtension}, Engine};

#[derive(Resource, Clone)]
pub struct InputManager {
    actions: BigMap<String, Action>,
    key_just_pressed: TinySet<u32>,
    key_held: TinySet<u32>,
    key_released: TinySet<u32>,

    mouse_button_clicked: TinySet<u32>,
    mouse_button_down: TinySet<u32>,
    mouse_button_released: TinySet<u32>,

    mouse_position: (f32, f32),
}

impl InputManager {
    pub fn new() -> Self {
        Self {
            actions: BigMap::new(),
            key_just_pressed: TinySet::new(),
            key_held: TinySet::new(),
            key_released: TinySet::new(),
            mouse_button_clicked: TinySet::with_capacity(3),
            mouse_button_down: TinySet::with_capacity(3),
            mouse_button_released: TinySet::with_capacity(3),
            mouse_position: (0., 0.),
        }
    }
    
    pub fn tick(engine: &mut Engine) {
        let mut input_manager = engine.extension_mut::<InputManager>();
        let mut key_just_pressed = TinySet::new();
        let mut key_held = std::mem::take(&mut input_manager.key_held);
        let mut key_released = TinySet::new();
    
        drop(input_manager);


        let instance = &mut engine.renderer.instance;

        key_held.iter().for_each(|i| {
            if instance.is_key_released(key_from_i32((*i).try_into().unwrap()).expect("{i}")) {
                key_released.insert(*i);
            }
        });

        while let Some(key) = instance.get_key_pressed_number() {
            key_just_pressed.insert(key);
            key_held.insert(key);
        }

        let mut input_manager = engine.extension_mut::<InputManager>();
        input_manager.key_just_pressed = key_just_pressed;
        input_manager.key_held = key_held;
        input_manager.key_released = key_released;
    }

    pub fn assign_action(&mut self, action_id: &str, keys: &[&[ActionType]]) -> &mut Self {
        self.actions.insert(
            action_id.to_owned(),
            Action::new(
                keys.iter()
                    .map(|z| z.iter().cloned().collect_vec())
                    .collect(),
            ),
        );
        self
    }

    pub fn is_action_pressed(&self, action_id: &str) -> bool {
        self.is_action_active_in_vec(action_id, &self.key_held)
    }

    pub fn is_action_just_pressed(&self, action_id: &str) -> bool {
        self.is_action_active_in_vec(action_id, &self.key_just_pressed)
    }

    pub fn is_action_just_released(&self, action_id: &str) -> bool {
        self.is_action_active_in_vec(action_id, &self.key_released)
    }

    pub fn is_mouse_button_down(&self, mouse_button: &MouseButton) -> bool {
        self.mouse_button_down.contains(&mouse_button.into())
    }

    pub fn is_mouse_button_clicked(&self, mouse_button: &MouseButton) -> bool {
        self.mouse_button_clicked.contains(&mouse_button.into())
    }

    pub fn is_mouse_button_released(&self, mouse_button: &MouseButton) -> bool {
        self.mouse_button_released.contains(&mouse_button.into())
    }

    fn is_action_active_in_vec(&self, action_id: &str, vec: &TinySet<u32>) -> bool {
        let action = match self.actions.get(action_id) {
            Some(v) => v,
            None => {
                warn!(
                    "unable to check if action has just been pressed, invalid action id {}",
                    action_id
                );
                return false;
            }
        };

        'outer: for i in action.requirements.iter() {
            for j in i {
                match &j {
                    ActionType::Key(v) => {
                        if !vec.contains(&v.into()) {
                            continue 'outer;
                        }
                    }
                    ActionType::MouseButton(v) => {
                        if !self.is_mouse_button_down(v) {
                            continue 'outer;
                        }
                    }
                }
            }
            return true;
        }
        false
    }

    pub fn mouse_position(&self) -> (f32, f32) {
        self.mouse_position
    }
}

impl Default for InputManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
pub struct Action {
    requirements: Vec<Vec<ActionType>>,
}

impl Action {
    fn new(requirements: Vec<Vec<ActionType>>) -> Self {
        Self { requirements }
    }
}

#[derive(Clone, Debug)]
pub enum ActionType {
    Key(Key),
    MouseButton(MouseButton),
}

#[derive(Clone, Debug)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

impl From<&MouseButton> for raylib::consts::ffi::MouseButton {
    fn from(v: &MouseButton) -> Self {
        match v {
            MouseButton::Left => raylib::ffi::MouseButton::MOUSE_LEFT_BUTTON,
            MouseButton::Right => raylib::ffi::MouseButton::MOUSE_RIGHT_BUTTON,
            MouseButton::Middle => raylib::ffi::MouseButton::MOUSE_MIDDLE_BUTTON,
        }
    }
}

impl From<&MouseButton> for usize {
    fn from(v: &MouseButton) -> Self {
        match v {
            MouseButton::Left => 0,
            MouseButton::Right => 1,
            MouseButton::Middle => 2,
        }
    }
}

impl From<&MouseButton> for u32 {
    fn from(v: &MouseButton) -> Self {
        match v {
            MouseButton::Left => 0,
            MouseButton::Right => 1,
            MouseButton::Middle => 2,
        }
    }
}

impl GlobalExtension for InputManager {
    fn register(engine: &mut crate::Engine<'_>) {
        engine.add_global_system(InputManager::tick);
    }

    fn extension_id() -> String {
        "input_manager".to_string()
    }

    fn create() -> Self {
        Self::new()
    }
}
