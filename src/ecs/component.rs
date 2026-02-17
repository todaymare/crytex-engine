use std::{any::Any};

use dyn_clone::DynClone;
use tracing::error;

pub trait Component: Any + DynClone {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl Clone for Box<dyn Component> {
    fn clone(&self) -> Self {
        dyn_clone::clone_box(&**self)
    }
}

pub fn convert<T: 'static>(component: &dyn Component) -> Option<&T> {
    match component.as_any().downcast_ref::<T>() {
        Some(v) => Some(v),
        None => {
            error!("component is not of valid type");
            None
        }
    }
}

pub fn convert_mut<T: 'static>(component: &dyn Component) -> Option<&mut T> {
    match unsafe { &mut *(component as *const dyn Component as *mut dyn Component) }
        .as_any_mut()
        .downcast_mut::<T>()
    {
        Some(v) => Some(v),
        None => {
            error!("component is not of valid type");
            None
        }
    }
}