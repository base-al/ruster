use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{braced, token, Expr, Ident, ImplItemFn, Result, Token, Type};

// ---------------------------------------------------------------------------
// Parsed representations
// ---------------------------------------------------------------------------

/// A single field inside a Model body: `name: Type = default_expr`
struct ModelField {
    name: Ident,
    _colon: Token![:],
    ty: Type,
    _eq: Token![=],
    default: Expr,
}

impl Parse for ModelField {
    fn parse(input: ParseStream) -> Result<Self> {
        Ok(ModelField {
            name: input.parse()?,
            _colon: input.parse()?,
            ty: input.parse()?,
            _eq: input.parse()?,
            default: input.parse()?,
        })
    }
}

/// The body of a Model class: `{ field: Type = default, ... }`
struct ModelBody {
    fields: Punctuated<ModelField, Token![,]>,
}

impl Parse for ModelBody {
    fn parse(input: ParseStream) -> Result<Self> {
        let content;
        braced!(content in input);
        let fields = content.parse_terminated(ModelField::parse, Token![,])?;
        Ok(ModelBody { fields })
    }
}

/// The body of a View or Controller class: `{ fn method(...) { ... } ... }`
struct MethodBody {
    _brace: token::Brace,
    methods: Vec<ImplItemFn>,
}

impl Parse for MethodBody {
    fn parse(input: ParseStream) -> Result<Self> {
        let content;
        let brace = braced!(content in input);
        let mut methods = Vec::new();
        while !content.is_empty() {
            methods.push(content.parse()?);
        }
        Ok(MethodBody {
            _brace: brace,
            methods,
        })
    }
}

/// Top-level input: `Name extends (Model|View|Controller) { ... }`
enum ClassKind {
    Model(ModelBody),
    View(MethodBody),
    Controller(MethodBody),
}

struct ClassInput {
    name: Ident,
    kind: ClassKind,
}

impl Parse for ClassInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let name: Ident = input.parse()?;

        // Parse the `extends` keyword (custom token)
        let extends_kw: Ident = input.parse()?;
        if extends_kw != "extends" {
            return Err(syn::Error::new_spanned(
                extends_kw,
                "expected `extends`",
            ));
        }

        // Parse the base class name
        let base: Ident = input.parse()?;
        let base_str = base.to_string();

        let kind = match base_str.as_str() {
            "Model" => ClassKind::Model(input.parse()?),
            "View" => ClassKind::View(input.parse()?),
            "Controller" => ClassKind::Controller(input.parse()?),
            _ => {
                return Err(syn::Error::new_spanned(
                    base,
                    "expected `Model`, `View`, or `Controller`",
                ));
            }
        };

        Ok(ClassInput { name, kind })
    }
}

// ---------------------------------------------------------------------------
// Code generation
// ---------------------------------------------------------------------------

fn expand_model(name: &Ident, body: &ModelBody) -> TokenStream {
    let field_names: Vec<&Ident> = body.fields.iter().map(|f| &f.name).collect();
    let field_types: Vec<&Type> = body.fields.iter().map(|f| &f.ty).collect();
    let field_defaults: Vec<&Expr> = body.fields.iter().map(|f| &f.default).collect();
    let name_str = name.to_string();

    quote! {
        pub struct #name {
            #(pub #field_names: ruster_reactive::Signal<#field_types>,)*
        }

        impl #name {
            pub fn new() -> Self {
                #name {
                    #(#field_names: ruster_reactive::Signal::new(#field_defaults),)*
                }
            }
        }

        impl Default for #name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl ruster_core::Model for #name {
            fn as_any(&self) -> &dyn std::any::Any { self }
            fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
            fn type_name(&self) -> &'static str { #name_str }
        }
    }
}

fn expand_view(name: &Ident, body: &MethodBody) -> TokenStream {
    let methods = &body.methods;

    // Rewrite method signatures to use fully-qualified types from ruster_core/ruster_widgets.
    // We emit the methods exactly as the user wrote them into the trait impl block.
    // The user's code references types like `AppState` and `Widget` which they import
    // in their own crate via `use ruster::prelude::*` or similar.

    quote! {
        pub struct #name;

        impl Default for #name {
            fn default() -> Self { #name }
        }

        impl #name {
            pub fn boxed() -> Box<dyn ruster_core::View> {
                Box::new(#name)
            }
        }

        impl ruster_core::View for #name {
            #(#methods)*
        }
    }
}

fn expand_controller(name: &Ident, body: &MethodBody) -> TokenStream {
    let methods = &body.methods;
    let action_map_field = format_ident!("action_map");

    quote! {
        pub struct #name {
            #action_map_field: ruster_core::ActionMap,
        }

        impl Default for #name {
            fn default() -> Self {
                #name {
                    #action_map_field: ruster_core::ActionMap::new(),
                }
            }
        }

        impl #name {
            pub fn boxed() -> Box<dyn ruster_core::Controller> {
                Box::new(Self::default())
            }

            pub fn action_for(&self, widget_id: u64) -> Option<&str> {
                self.action_map.action_for(widget_id)
            }
        }

        impl ruster_core::Controller for #name {
            #(#methods)*
        }
    }
}

// ---------------------------------------------------------------------------
// Entry point (called from lib.rs)
// ---------------------------------------------------------------------------

pub fn expand(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as ClassInput);

    let tokens = match &input.kind {
        ClassKind::Model(body) => expand_model(&input.name, body),
        ClassKind::View(body) => expand_view(&input.name, body),
        ClassKind::Controller(body) => expand_controller(&input.name, body),
    };

    tokens.into()
}
