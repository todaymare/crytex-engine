use std::{any::Any, cell::{RefCell, Ref, RefMut}, ops::{Deref, DerefMut}, marker::PhantomData};

use dyn_clone::DynClone;
use tracing::warn;

use crate::utils::maps::{BigMap, FastMapPrelude};

pub mod texture;

pub struct GlobalResources {
    resource_map: BigMap<String, RefCell<Box<dyn Any>>>,
}

impl<'a> GlobalResources {
    pub(crate) fn new() -> Self {
        Self {
            resource_map: BigMap::new(),
        }
    }
    pub fn add(&mut self, id: &str, value: impl Any) {
        self.owned_add_resource(id.to_owned(), RefCell::new(Box::new(value)));
    }

    pub(crate) fn owned_add_resource(&mut self, id: String, value: RefCell<Box<dyn Any>>) {
        self.resource_map.insert(id, value);
    }

    pub fn resource(&'a self, id: &str) -> Option<&'a RefCell<Box<dyn Any>>> {
        match self.resource_map.get(id) {
            Some(v) => Some(v),
            None => {
                warn!("resource with id {} does not exist", id);
                None
            }
        }
    }

    pub fn get<T: 'static>(&self, id: &str) -> Option<GlobalRes<T>> {
        let x = self.resource(id)?.borrow();
        let res = GlobalRes {
            // reference: None,
            refcell: x,
            phantom_data: PhantomData,
        };
        // res.reference = Some(res.refcell.as_any().downcast_ref().unwrap());
        Some(res)
    }


    pub fn get_mut<T: 'static>(&self, id: &str) -> Option<GlobalResMut<T>> {
        let x = self.resource(id)?.borrow_mut();
        let res = GlobalResMut {
            refcell: x,
            phantom_data: PhantomData,
        };
        Some(res)
    }

    pub fn has_resource(&self, id: &str) -> bool {
        self.resource_map.contains_key(id)
    }
}

#[derive(Clone)]
pub struct Resources {
    resource_map: BigMap<String, RefCell<Box<dyn Resource>>>,
}

impl<'a> Resources {
    pub(crate) fn new() -> Self {
        Self {
            resource_map: BigMap::new(),
        }
    }


    pub(crate) fn owned_add_resource(&mut self, id: String, value: RefCell<Box<dyn Resource>>) {
        self.resource_map.insert(id, value);
    }

    pub fn add(&mut self, id: &str, value: impl Resource) {
        self.owned_add_resource(id.to_string(), RefCell::new(Box::new(value)));
    }

    pub fn resource(&'a self, id: &str) -> Option<&'a RefCell<Box<dyn Resource>>> {
        match self.resource_map.get(id) {
            Some(v) => Some(v),
            None => {
                warn!("resource with id {} does not exist", id);
                None
            }
        }
    }

    pub fn get<T: 'static>(&self, id: &str) -> Option<Res<T>> {
        let x = self.resource(id)?.borrow();
        let res = Res {
            // reference: None,
            refcell: x,
            phantom_data: PhantomData,
        };
        // res.reference = Some(res.refcell.as_any().downcast_ref().unwrap());
        Some(res)
    }


    pub fn get_mut<T: 'static>(&self, id: &str) -> Option<ResMut<T>> {
        let x = self.resource(id)?.borrow_mut();
        let res = ResMut {
            refcell: x,
            phantom_data: PhantomData,
        };
        Some(res)
    }

    pub fn has_resource(&self, id: &str) -> bool {
        self.resource_map.contains_key(id)
    }
}

pub trait Resource: Any + DynClone {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl Clone for Box<dyn Resource> {
    fn clone(&self) -> Self {
        dyn_clone::clone_box(&**self)
    }
}

pub struct Res<'a, T> {
    refcell: Ref<'a, Box<dyn Resource>>,
    phantom_data: PhantomData<T>
}

impl<'a, T: 'static> Deref for Res<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.refcell.as_any().downcast_ref().unwrap()
    }
}
pub struct ResMut<'a, T> {
    refcell: RefMut<'a, Box<dyn Resource>>,
    phantom_data: PhantomData<T>
}

impl<'a, T: 'static> Deref for ResMut<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.refcell.as_any().downcast_ref().unwrap()
    }
}
impl<'a, T: 'static> DerefMut for ResMut<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.refcell.as_any_mut().downcast_mut().unwrap()
    }
}


pub struct GlobalRes<'a, T> {
    pub refcell: Ref<'a, Box<dyn Any>>,
    phantom_data: PhantomData<T>
}

impl<'a, T: 'static> Deref for GlobalRes<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.refcell.downcast_ref().unwrap()
    }
}
pub struct GlobalResMut<'a, T> {
    refcell: RefMut<'a, Box<dyn Any>>,
    phantom_data: PhantomData<T>
}

impl<'a, T: 'static> Deref for GlobalResMut<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.refcell.downcast_ref().unwrap()
    }
}
impl<'a, T: 'static> DerefMut for GlobalResMut<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.refcell.downcast_mut().unwrap()
    }
}