#![warn(missing_docs)]

//! Derive macro for automatically generating implementations of the Info trait
//! for structs

use proc_macro::TokenStream;
use quote::{ToTokens, quote};

/// Derive Info for a non-generic struct, printing the name and type of each
/// field
#[proc_macro_derive(Info)]
pub fn derive_info(input: TokenStream) -> TokenStream {
    let ast: syn::DeriveInput = syn::parse(input).expect("parse failed");

    if !ast.generics.params.is_empty() {
        return syn::Error::new_spanned(ast, "Info cannot be derived for generic structs")
            .to_compile_error()
            .into();
    }

    if let syn::Data::Struct(data_struct) = &ast.data {
        let name = &ast.ident;

        let fields = data_struct.fields.iter().enumerate().map(|(idx, field)| {
            let name = field
                .ident
                .as_ref()
                .map_or(format!("{{{idx}}}"), |ident| ident.to_string());
            let ty = field.ty.to_token_stream();
            quote! {
                println!("- {}: {}", #name, stringify!(#ty));
            }
        });

        quote! {
            impl info::Info for #name {
                fn info() {
                    println!("{}", stringify!(#name));
                    #(#fields)*
                }
            }
        }
        .into()
    } else {
        syn::Error::new_spanned(ast, "Info can only be derived for structs")
            .to_compile_error()
            .into()
    }
}
