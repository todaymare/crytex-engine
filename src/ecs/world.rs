use std::{any::TypeId, cell::RefCell};

use tracing::error;

use crate::{utils::maps::{TinyMap, FastMapPrelude}, resources::{Resources, ResMut, Res}, extensions::Extension};

use super::{SystemType, System, entity::{Entity, EntityBuilder}, component::Component, query::{Query, IntoQuery}};

#[derive(Clone)]
pub struct World {
    pub entities: Vec<Option<Entity>>,
    pub(crate) systems: Vec<Vec<System>>,
    extensions: Resources,
    pub resources: Resources,
    components: TinyMap<TypeId, Vec<Option<Box<dyn Component>>>>,

    pub entity_counter: usize,


    // CACHE
    query_cache: TinyMap<TypeId, Query>
}

impl World {
    pub fn init() -> Self {
        Self {
            entities: Vec::with_capacity(32),
            resources: Resources::new(),
            entity_counter: 0,
            extensions: Resources::new(),
            components: TinyMap::new(),
            systems: vec![vec![]; 4],
            query_cache: TinyMap::with_capacity(32),
        }
    }

    pub fn create_entity(&mut self) -> EntityBuilder {
        let id = self.entity_counter;
        self.entities.insert(
            id,
            Some(Entity {
                queued_free: false,
                id,
            }),
        );
        self.components.iter_mut().for_each(|(_, i)| i.push(None));
        self.entity_counter += 1;
        EntityBuilder::new(self, id)
    }

    pub fn add_system(&mut self, system: impl Into<System>) -> &mut World {
        let system : System = system.into();
        self.systems.get_mut(system.system_type().id()).unwrap().push(system);
        self
    }

    pub(crate) fn get_systems(&mut self, system: SystemType) -> &mut Vec<System> {
        self.systems.get_mut(system.id()).unwrap()
    }

    pub(crate) fn get_components_map<T: Component>(&self) -> Option<&Vec<Option<Box<dyn Component>>>> {
        self.get_components_map_type_id(&TypeId::of::<T>())
    }

    pub(crate) fn get_components_map_mut<T: Component>(&mut self) -> &mut Vec<Option<Box<dyn Component>>> {
        if let std::collections::hash_map::Entry::Vacant(e) = self.components.entry(TypeId::of::<T>()) {
            e.insert((0..self.entity_counter).map(|_| None).collect());
        }
        self.components.get_mut(&TypeId::of::<T>()).unwrap()
    }

    fn get_components_map_type_id(&self, type_id: &TypeId) -> Option<&Vec<Option<Box<dyn Component>>>> {
        if !self.components.contains_key(type_id) {
            return None
        }
        Some(self.components.get(type_id).unwrap())
    }

    fn check(&self, query: &Query, entity_id: usize) -> bool {
        let excluded_components_absent = query.exclude.iter().any(|c| self.has_component(c, entity_id));
    
        if excluded_components_absent {
            return false
        }
        let required_components_present = query.with.iter().all(|c| self.has_component(c, entity_id));
    
        if !required_components_present {
            return false
        }
    
        let queried_components_present = query.query_for.iter().all(|c| self.has_component(c, entity_id));

        queried_components_present
    }
    

    #[inline]
    fn has_component(&self, component_type: &TypeId, entity_id: usize) -> bool {
        match self.get_components_map_type_id(component_type) {
            Some(v) => v.get(entity_id).unwrap().is_some(),
            None => false,
        }
    }

    pub(crate) fn tick(&mut self) -> Vec<Entity> {
        let mut keys_to_remove = vec![];
        for (indx, entity) in self.entities.iter().enumerate() {
            let entity = match entity {
                Some(v) => v,
                None => continue,
            };
            if entity.queued_free {
                keys_to_remove.push(indx);
            }
        }

        let removed_entities = Vec::with_capacity(keys_to_remove.len());
        for i in keys_to_remove {
            *self.entities.get_mut(i).unwrap() = None
        }

        removed_entities
    }

}

// API
impl World {
    pub fn query<T: IntoQuery + 'static>(&self) -> Vec<(<T as IntoQuery>::Output, &Entity)> {
        // self.entities.values().map(|x| (self.get_components(x, query), x)).filter(|x| !x.0.is_empty()).collect()
        let query = match self.query_cache.get(&TypeId::of::<T>()) {
            Some(v) => v.clone(),
            None => T::query(),
        };
        // dbg!(&query);
        let mut vec = Vec::with_capacity(self.entities.len());
        for entity in self.entities.iter() {
            let entity = match entity  {
                Some(v) => v,
                None => continue,
            };
            let mut c = self.get_components(entity, &query);
            if c.is_empty() {
                continue
            }
            
            vec.push((T::into(&mut c.iter().collect()), entity))
        }
        vec
    }

    pub fn query_mut(&mut self, query: &Query) -> Vec<(Vec<&mut dyn Component>, &Entity)> {
        // self.entities.values().map(|x| (self.get_components_mut(x, query), x)).filter(|x| !x.0.is_empty()).collect()
        let mut vec = Vec::with_capacity(self.entities.len());
        for entity in self.entities.iter() {
            let entity = match entity  {
                Some(v) => v,
                None => continue,
            };
            let c = self.get_components_mut(entity, query);
            if c.is_empty() {
                continue
            }
            vec.push((c, entity))
        }
        vec
    }
    
    pub fn get_components(&self, entity: &Entity, query: &Query) -> Vec<&dyn Component> {
        if !self.check(query, entity.id()) {
            return vec![]
        }
        query.query_for.iter().map(|id| self.components.get(id).unwrap().get(entity.id()).unwrap().as_ref().unwrap().as_ref()).collect::<Vec<_>>()
    }

    pub fn get_components_mut(&self, entity: &Entity, query: &Query) -> Vec<&mut dyn Component> {
        if !self.check(query, entity.id()) {
            return vec![]
        }
        query.query_for.iter().map(|id| {
            unsafe {
                &mut *(self.components.get(id).unwrap().get(entity.id()).unwrap().as_ref().unwrap().as_ref() as *const dyn Component
                    as *mut dyn Component)
            }
        }).collect::<Vec<_>>()
    }

    pub fn extension<T: 'static + Extension>(&self) -> Res<T> {
        match self.extensions.get(&T::extension_id()) {
            Some(v) => v,
            None => {
                error!("extension {} is not registered", T::extension_id());
                std::process::exit(1)
            },
        }
    }
    
    pub fn extension_mut<T: 'static + Extension>(&self) -> ResMut<T> {
        match self.extensions.get_mut(&T::extension_id()) {
            Some(v) => v,
            None => {
                error!("extension {} is not registered", T::extension_id());
                std::process::exit(1)
            },
        }
    }

    pub fn register<T: Extension>(&mut self) -> &mut World {
        self.extensions.owned_add_resource(T::extension_id(), RefCell::new(Box::new(T::create())));
        T::register(self);
        self
    }
}
