use std::any::TypeId;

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
}

impl Default for Query {
    fn default() -> Self {
        Self::new()
    }
}

// struct Q<T> {
//     phantom_data: PhantomData<T>
// }

// impl<T> Q<T> {
//     fn new() -> Self { Self { phantom_data: PhantomData } }
// }

// trait IntoQuery {
//     fn query() -> Q<Box<Self>>;
//     fn from() -> Self;
// }


// // trait IntoWith {
// //     fn with() -> Vec<TypeId>;
// // }


// impl<A: Component> IntoQuery for A {
//     fn query() -> Query {
//         Query::new()
//             .with::<A>()
//     }
// }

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