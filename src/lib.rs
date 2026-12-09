use darling::{FromDeriveInput, FromVariant};
use quote::quote;
use syn::{DeriveInput, Ident, Visibility, parse_macro_input, spanned::Spanned};

#[derive(Debug, FromVariant)]
struct VtVariant {
    ident: Ident,
}

#[derive(Debug)]
struct VtVariants {
    variants: Vec<VtVariant>,
}

#[derive(Debug, FromDeriveInput)]
struct VtEnum {
    ident: Ident,
    vis: Visibility,
    data: VtVariants,
}

impl TryFrom<&syn::Data> for VtVariants {
    type Error = darling::Error;

    fn try_from(data: &syn::Data) -> Result<Self, Self::Error> {
        let mut errors = darling::Error::accumulator();
        let syn::Data::Enum(variants) = data else {
            Err(syn::Error::new(
                match data {
                    syn::Data::Struct(data) => data.struct_token.span(),
                    syn::Data::Union(data) => data.union_token.span(),
                    _ => unreachable!(),
                },
                "expected `enum`",
            ))?
        };
        let variants = variants
            .variants
            .iter()
            .filter_map(|variant| errors.handle(VtVariant::from_variant(variant)))
            .collect();
        errors.finish()?;
        Ok(Self { variants })
    }
}

#[proc_macro_derive(VariantTypes)]
pub fn derive_variant_types(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let output = try_derive(input).unwrap_or_else(syn::Error::into_compile_error);
    output.into()
}

fn try_derive(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let VtEnum { ident, vis, data } = VtEnum::from_derive_input(&input)?;
    let variants = data.variants.into_iter().map(|VtVariant { ident: vi }| {
        quote! {
            #[derive(
                ::core::fmt::Debug,
                ::core::clone::Clone,
                ::core::marker::Copy,
                ::core::cmp::PartialEq,
                ::core::cmp::Eq,
                ::core::cmp::PartialOrd,
                ::core::cmp::Ord,
                ::core::default::Default,
            )]
            #vis struct #vi;

            impl ::core::convert::From<#vi> for #ident {
                fn from(#vi: #vi) -> Self {
                    Self::#vi
                }
            }

            impl ::core::cmp::PartialEq<#vi> for #ident {
                fn eq(&self, #vi: &#vi) -> bool {
                    matches!(self, Self::#vi)
                }
            }

            impl ::core::cmp::PartialEq<#ident> for #vi {
                fn eq(&self, e: &#ident) -> bool {
                    e == self
                }
            }

            impl ::core::hash::Hash for #vi {
                fn hash<H: ::core::hash::Hasher>(&self, state: &mut H) {
                    #ident::from(*self).hash(state);
                }
            }
        }
    });
    let output = quote! {
        #(#variants)*
    };
    Ok(output)
}
