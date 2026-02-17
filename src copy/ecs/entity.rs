use super::{component::Component, world::World};

#[derive(Clone)]
pub struct Entity {
    pub(crate) queued_free: bool,
    pub(crate) id: usize,
}

impl Entity {
    pub fn queue_free(&mut self) {
        self.queued_free = true
    }

    pub fn is_queued_free(&self) -> bool {
        self.queued_free
    }

    pub fn id(&self) -> usize {
        self.id
    }
}

pub struct EntityBuilder<'a> {
    world: &'a mut World,
    id: usize,
}

impl<'a> EntityBuilder<'a> {
    pub(crate) fn new(world: &'a mut World, id: usize) -> Self { Self { world, id } }

    pub fn add_component<T: Component>(self, comp: T) -> Self {
        *self.world.get_components_map_mut::<T>().get_mut(self.id).unwrap_or_else(|| panic!("{}", self.id)) = Some(Box::new(comp));
        self
    }
}