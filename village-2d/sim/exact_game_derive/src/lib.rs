//! Replacements for the Exact engine's `Data` and `Resource` derives.
//!
//! `Data` is what `exact_game::bin::to_vec` serializes. `#[data(skip)]` drops a
//! field (the battle path cache: a speed-up, not state). `Resource` was the
//! engine's world-storage marker; the rules never call it, so the derive is empty.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Index};

#[proc_macro_derive(Data, attributes(data))]
pub fn derive_data(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let body = match &input.data {
        Data::Struct(s) => write_fields(&quote!(self), &s.fields),
        Data::Enum(e) => {
            let arms = e.variants.iter().enumerate().map(|(i, v)| {
                let ident = &v.ident;
                let tag = i as u32;
                let tag_write = quote!(::exact_game::Bin::bin_write(&#tag, out););
                match &v.fields {
                    Fields::Unit => quote!(Self::#ident => { #tag_write }),
                    Fields::Unnamed(fields) => {
                        let mut binds = Vec::new();
                        let mut writes = Vec::new();
                        for (n, field) in fields.unnamed.iter().enumerate() {
                            if skipped(field) {
                                binds.push(quote!(_));
                            } else {
                                let b = syn::Ident::new(&format!("f{n}"), ident.span());
                                binds.push(quote!(#b));
                                writes.push(quote!(::exact_game::Bin::bin_write(#b, out);));
                            }
                        }
                        quote!(Self::#ident(#(#binds),*) => { #tag_write #(#writes)* })
                    }
                    Fields::Named(fields) => {
                        let mut binds = Vec::new();
                        let mut writes = Vec::new();
                        for field in &fields.named {
                            let ident = field.ident.as_ref().unwrap();
                            if skipped(field) {
                                binds.push(quote!(#ident: _));
                            } else {
                                binds.push(quote!(#ident));
                                writes.push(quote!(::exact_game::Bin::bin_write(#ident, out);));
                            }
                        }
                        quote!(Self::#ident { #(#binds),* } => { #tag_write #(#writes)* })
                    }
                }
            });
            quote!(match self { #(#arms)* })
        }
        Data::Union(_) => quote!(compile_error!("Data does not support unions");),
    };
    quote! {
        impl #impl_generics ::exact_game::Bin for #name #ty_generics #where_clause {
            fn bin_write(&self, out: &mut ::std::vec::Vec<u8>) {
                #body
            }
        }
    }
    .into()
}

#[proc_macro_derive(Resource)]
pub fn derive_resource(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}

fn skipped(field: &syn::Field) -> bool {
    field.attrs.iter().any(|attr| {
        if !attr.path().is_ident("data") {
            return false;
        }
        let mut skip = false;
        if let syn::Meta::List(list) = &attr.meta {
            let _ = list.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    skip = true;
                }
                Ok(())
            });
        }
        skip
    })
}

fn write_fields(prefix: &proc_macro2::TokenStream, fields: &Fields) -> proc_macro2::TokenStream {
    match fields {
        Fields::Unit => quote!(),
        Fields::Named(fields) => {
            let writes = fields.named.iter().filter(|f| !skipped(f)).map(|f| {
                let ident = f.ident.as_ref().unwrap();
                quote!(::exact_game::Bin::bin_write(&#prefix.#ident, out);)
            });
            quote!(#(#writes)*)
        }
        Fields::Unnamed(fields) => {
            let writes = fields.unnamed.iter().enumerate().filter(|(_, f)| !skipped(f)).map(|(n, _)| {
                let index = Index::from(n);
                quote!(::exact_game::Bin::bin_write(&#prefix.#index, out);)
            });
            quote!(#(#writes)*)
        }
    }
}
