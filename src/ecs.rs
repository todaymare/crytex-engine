#![allow(dead_code)]
pub mod component;
pub mod entity;
pub mod world;
pub mod query;

use std::fmt::Display;

use crate::{renderer::Brush, Engine};

use self::{world::World, query::IntoQuery};

// static mut COMPONENTS : Lazy<TypeMap<usize>> = Lazy::new(|| TypeMap::<usize>::new());

unsafe impl Send for World {}
unsafe impl Sync for World {}

#[derive(Clone)]
pub struct RenderSystem {
    pub(crate) render_layer: usize,
    pub(crate) system: fn(&mut Brush, &Engine),
}

impl RenderSystem {
    pub fn new(render_layer: usize, system: fn(&mut Brush, &Engine)) -> Self {
        Self {
            render_layer,
            system,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemType {
    WorldSpecific,
    MutEngineAccess,
    EngineAccess,
    Render,
}

impl SystemType {
    pub fn id(&self) -> usize {
        match self {
            SystemType::WorldSpecific => 0,
            SystemType::MutEngineAccess => 1,
            SystemType::EngineAccess => 2,
            SystemType::Render => 3,
        }
    }
}

// type WorldSpecificSyts<A: Fn(&mut World) + DynClone> = A;
#[derive(Clone)]
pub enum System {
    WorldSpecific(fn(&mut World)),
    MutEngineAccess(fn(&mut Engine)),
    EngineAccess(fn(&mut World, &Engine)),
    Render(usize, fn(&mut Brush, &Engine)),
}
impl Display for System {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            System::WorldSpecific(_) => "world specific",
            System::MutEngineAccess(_) => "mut engine acc",
            System::EngineAccess(_) => "engine acc",
            System::Render(_, _) => "render",
        })
    }
}

impl System {
    pub(crate) fn system_type(&self) -> SystemType {
        match self {
            System::WorldSpecific(_) => SystemType::WorldSpecific,
            System::MutEngineAccess(_) => SystemType::MutEngineAccess,
            System::Render(_, _) => SystemType::Render,
            System::EngineAccess(_) => SystemType::WorldSpecific,
        }
    }
}

impl From<fn(&mut World)> for System {
    fn from(v: fn(&mut World)) -> Self {
        System::WorldSpecific(v)
    }
}