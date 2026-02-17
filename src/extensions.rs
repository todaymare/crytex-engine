use crate::{ecs::world::World, resources::Resource, Engine};

pub trait Extension : Resource {
    fn register(world: &mut World);
    fn extension_id() -> String;
    fn create() -> Self;
}

pub trait GlobalExtension : Resource {
    fn register(engine: &mut Engine);
    fn extension_id() -> String;
    fn create() -> Self;
}
