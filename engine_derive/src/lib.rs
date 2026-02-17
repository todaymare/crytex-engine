use proc_macro::{TokenStream};
use proc_macro_crate::{crate_name, FoundCrate};
use syn::Ident;
use proc_macro2::Span;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Component)]
pub fn derive_component(input: TokenStream) -> TokenStream {
    let DeriveInput { ident, generics, ..  } = parse_macro_input!(input);
    let resource = match crate_name("engine").unwrap() {
        FoundCrate::Itself => quote!(crate::ecs::component::Component),
        FoundCrate::Name(name) => {
            let name = Ident::new(&name, Span::call_site());
            quote!(::#name::ecs::component::Component)
        }
    };
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let output = quote! {
    impl #impl_generics #resource for #ident #ty_generics #where_clause {
        fn as_any(&self) -> &dyn core::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn core::any::Any { self }
    }
    };
    output.into()
}

#[proc_macro_derive(Resource)]
pub fn derive_resource(input: TokenStream) -> TokenStream {
    let DeriveInput { ident, generics, ..  } = parse_macro_input!(input);
    let resource = match crate_name("engine").unwrap() {
        FoundCrate::Itself => quote!(crate::resources::Resource), 
        FoundCrate::Name(name) => {
            let name = Ident::new(&name, Span::call_site());
            quote!(::#name::resources::Resource)
        }
    };

    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let output = quote! {
    impl #impl_generics #resource for #ident #ty_generics #where_clause {
        fn as_any(&self) -> &dyn core::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn core::any::Any { self }
    }
    };
    output.into()
}
