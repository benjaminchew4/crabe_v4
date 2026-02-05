// blackboard_macros/src/lib.rs
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Slots)]
pub fn derive_slots(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let slots_name = syn::Ident::new(&format!("{}Slots", name), name.span());

    let fields = if let syn::Data::Struct(data) = &input.data {
        &data.fields
    } else {
        panic!("#[derive(Slots)] only works on structs");
    };

    let slot_fields = fields.iter().map(|f| {
        let fname = &f.ident;
        let fty = &f.ty;
        quote! { pub #fname: crate::behaviors::blackboard::Slot<#name, #fty> }
    });

    let slot_inits = fields.iter().map(|f| {
        let fname = &f.ident;
        quote! {
            #fname: crate::behaviors::blackboard::Slot::new(|s: &#name| &s.#fname, |s: &mut #name| &mut s.#fname)
        }
    });

    let expanded = quote! {
        pub struct #slots_name {
            #(#slot_fields),*
        }

        impl #slots_name {
            pub fn new() -> Self {
                Self {
                    #(#slot_inits),*
                }
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(IntentPorts)]
pub fn derive_intent_ports(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let ports_name = syn::Ident::new(&format!("{}Ports", name), name.span());

    let fields = if let syn::Data::Struct(data) = &input.data {
        &data.fields
    } else {
        panic!("#[derive(IntentPorts)] only works on structs");
    };

    let port_fields = fields.iter().map(|f| {
        let fname = &f.ident;
        let fty = &f.ty;
        quote! { pub #fname: crate::behaviors::blackboard::IntentPort<#fty> }
    });

    let port_inits = fields.iter().map(|f| {
        let fname = &f.ident;
        quote! {
            #fname: crate::behaviors::blackboard::Slot::new(|s: &#name| &s.#fname, |s: &mut #name| &mut s.#fname).intent()
        }
    });

    let expanded = quote! {
        pub struct #ports_name {
            #(#port_fields),*
        }

        impl #ports_name {
            pub fn new() -> Self {
                Self {
                    #(#port_inits),*
                }
            }
        }
    };

    TokenStream::from(expanded)
}
