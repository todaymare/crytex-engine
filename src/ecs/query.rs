use std::{any::{TypeId, Any}, marker::PhantomData, rc::Rc};

use super::component::Component;

#[derive(Clone, Debug)]
pub struct Query {
    pub(crate) query_for: Vec<TypeId>,
    pub(crate) with: Vec<TypeId>,
    pub(crate) exclude: Vec<TypeId>,
}

impl Query {
    pub const fn new() -> Self {
        Self {
            query_for: vec![],
            with: vec![],
            exclude: vec![],
        }
    }
    pub fn search_for<A: 'static>(mut self) -> Self {
        self.query_for.push(TypeId::of::<A>());
        self
    }

    pub fn with<A: 'static>(mut self) -> Self {
        self.with.push(TypeId::of::<A>());
        self
    }

    pub fn exclude<A: 'static>(mut self) -> Self {
        self.exclude.push(TypeId::of::<A>());
        self
    }

    pub fn combine(mut self, mut oth: Query) -> Self {
        self.exclude.append(&mut oth.exclude);
        self.with.append(&mut oth.with);
        self.query_for.append(&mut oth.query_for);
        self
    }
}

impl Default for Query {
    fn default() -> Self {
        Self::new()
    }
}

pub trait IntoQuery {
    type Output;
    fn query() -> Query;
    fn into(vec: &mut Vec<&&dyn Component>) -> Self::Output;
    // fn from() -> Self;
}

impl<A: Component> IntoQuery for &'static A {
    type Output = Self;

    fn query() -> Query {
        Query::new()
            .search_for::<A>()
    }

    fn into(vec: &mut Vec<&&dyn Component>) -> Self::Output {
        vec.remove(0).as_any().downcast_ref::<&A>().unwrap()
    }
}

impl<A: IntoQuery> IntoQuery for (A,) {
    type Output = (<A as IntoQuery>::Output, );
    fn query() -> Query {
        A::query()
    }

    fn into(vec: &mut Vec<&&dyn Component>) -> Self::Output {
        (A::into(vec), )
    }
}

impl<A: IntoQuery, B: IntoQuery> IntoQuery for (A, B) {
    type Output = (<A as IntoQuery>::Output, <B as IntoQuery>::Output);
    fn query() -> Query {
        Query::new()
            .combine(A::query())
            .combine(B::query())
    }

    fn into(vec: &mut Vec<&&dyn Component>) -> Self::Output {
        (
            A::into(vec),
            B::into(vec),
        )
    }
}


impl<A: IntoQuery, B: IntoQuery, C: IntoQuery> IntoQuery for (A, B, C) {
    type Output = (<A as IntoQuery>::Output, <B as IntoQuery>::Output, <C as IntoQuery>::Output);
    fn query() -> Query {
        Query::new()
            .combine(A::query())
            .combine(B::query())
    }

    fn into(vec: &mut Vec<&&dyn Component>) -> Self::Output {
        (
            A::into(vec),
            B::into(vec),
            C::into(vec),
        )
    }
}

pub struct With<A>(PhantomData<A>);
impl<A: Component> IntoQuery for With<A> {
    type Output = ();

    fn query() -> Query {
        Query::new().with::<A>()
    }

    fn into(vec: &mut Vec<&&dyn Component>) -> Self::Output {
        
    }
}


// impl<A: Component> IntoQuery for (A,) {
//     fn query() -> Query {
//         Query::new()
//             .with::<A>()
//     }
// }

// impl<A: Component, B: Component> IntoQuery for (A, B) {
//     fn query() -> Query {
//         Query::new()
//             .with::<A>()
//             .with::<B>()
//     }
// }

// impl<A: IntoQuery, T: 'static + IntoWith> IntoQuery for (A, With<T>) {
//     fn query() -> Query {
//         let mut q = A::query();
//         q.with.extend(T::with());
//         q
//     }
// }

// pub struct With<T> {
//     phantom_data: PhantomData<T>
// }
