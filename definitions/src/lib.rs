use proc_macro::TokenStream;
use quote::quote;
use syn::{
    __private::{Span, TokenStream2},
    Data, DataStruct, DeriveInput, Fields, FieldsNamed, FieldsUnnamed, Ident, parse_macro_input,
};

// DERIVE MACROS

// <----------------------- METHOD 1 ----------------------->
#[proc_macro_derive(Hello)]
pub fn hello(item: TokenStream) -> TokenStream {
    /*
    struct DeriveInput {
            pub attrs: Vec<Attribute>, // the attributes defined on the item
            pub vis: Visibility, // visibility
            pub ident: Ident, // name of item
            pub generics: Generics, // all data about generics of item
            pub data: Data, // Enum with variants of types of inputs
        }

    pub enum Data {
        Struct(DataStruct),
        Enum(DataEnum),
        Union(DataUnion),
    }
    pub struct DataStruct {
        pub struct_token: Token![struct],
        pub fields: Fields,
        pub semi_token: Option<Token![;]>,
    }
    pub struct DataEnum {
        pub enum_token: Token![enum],
        pub brace_token: token::Brace,
        pub variants: Punctuated<Variant, Token![,]>,
    }
    */
    let ast = parse_macro_input!(item as DeriveInput); // DeriveInput contains either Struct or Enum
    let name = ast.ident; // The name of the item received as input to the macro
    let add_hello_world = quote! {
        impl #name {
            pub fn hello_world(&self) {
                println!("Hello, world!")
            }
        }
    };
    add_hello_world.into()
}

// <----------------------- METHOD 2 (Venial) ----------------------->
use venial::{Enum, Item, Struct, parse_item};
#[proc_macro_derive(Hello2)]
pub fn hello2(item: TokenStream) -> TokenStream {
    let item = parse_item(item.into()).unwrap();
    let name = match item {
        Item::Struct(Struct { name, .. }) => name,
        Item::Enum(Enum { name, .. }) => name,
        _ => panic!("only implemented for struct and enum"),
    };
    let add_hello_world = quote! {
        impl #name {
            pub fn hello_world(&self) {
                println!("Hello, world!")
            }
        }
    };
    add_hello_world.into()
}

// <----------------------- EXERCISES ----------------------->

#[proc_macro_derive(Uppercase)]
pub fn uppercase(item: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(item as DeriveInput);
    let ident = ast.ident;
    let name = ident.to_string();
    let upper = ident.to_string().to_uppercase();
    let add_uppercase = quote! {
        impl #ident {
            fn uppercase(&self) {
                println!("{}", #upper);
            }
            fn testing_testing() {
                println!("One two three");
            }
            fn greet() {
                println!("Hello, {}", #name)
            }
        }
    };
    add_uppercase.into()
}

// ATTRIBUTES

extern crate core;

// <----------------------- METHOD 1 ----------------------->
/*
pub struct Field {
    pub attrs: Vec<Attribute>,

    pub vis: Visibility,

    pub mutability: FieldMutability,

    /// Name of the field, if any.
    ///
    /// Fields of tuple structs have no names.
    pub ident: Option<Ident>,

    pub colon_token: Option<Token![:]>,

    pub ty: Type,
}
 */
#[proc_macro_attribute]
pub fn public(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(item as DeriveInput);
    let generics = &ast.generics;
    let (_impl_generics, _ty_generics, where_clause) = generics.split_for_impl();
    if let Data::Enum(ref e) = ast.data {
        let variants = &e.variants;
        let build_variants = variants.iter().map(|v| {
            let ident = &v.ident;
            let fields = &v.fields;
            match fields {
                Fields::Named(FieldsNamed { named, .. }) => {
                    let builder = named.iter().map(|f| {
                        let attrs = &f.attrs;
                        let ident = &f.ident;
                        let ty = &f.ty;
                        quote! {
                            #(#attrs)*
                            pub #ident: #ty
                        }
                    });
                    quote! {
                      pub #ident { #(#builder,)* }
                    }
                }
                Fields::Unnamed(FieldsUnnamed { unnamed, .. }) => {
                    let builder = unnamed.iter().map(|f| {
                        let ty = &f.ty;
                        quote! {
                            pub #ty
                        }
                    });
                    quote! {
                       pub #ident( #(#builder,)* )
                    }
                }
                Fields::Unit => {
                    let discriminant = v.discriminant.as_ref().map(|(_, expr)| quote! { = #expr });
                    quote! {
                       pub #ident #discriminant
                    }
                }
            }
        });
        let ident = ast.ident;
        let attrs = &ast.attrs;
        let output = quote! {
            #(#attrs)*
            pub enum #ident #generics #where_clause {
                #(#build_variants,)*
            }
        };
        return output.into();
    };
    let attrs = &ast.attrs;
    let ident = ast.ident;
    let mut is_tuple = false;
    let fields = match ast.data {
        Data::Struct(DataStruct {
            fields: Fields::Named(FieldsNamed { ref named, .. }),
            ..
        }) => named,

        Data::Struct(DataStruct {
            fields: Fields::Unnamed(FieldsUnnamed { ref unnamed, .. }),
            ..
        }) => {
            is_tuple = true;
            unnamed
        }
        Data::Struct(DataStruct {
            fields: Fields::Unit,
            ..
        }) => {
            return quote! {
                pub struct #ident;
            }
            .into();
        }
        _ => unimplemented!("only works for structs with named fields"),
    };
    let builder_fields = fields.iter().map(|f| {
        let name = &f.ident;
        let ty = &f.ty;
        if let Some(name) = name {
            quote! {
                pub #name: #ty
            }
        } else {
            quote! {
                pub #ty
            }
        }
    });
    if is_tuple {
        let public_version = quote! {
            #(#attrs)*
            pub struct #ident #generics #where_clause (
                #(#builder_fields,)*
            )
        };
        return public_version.into();
    }
    let public_version = quote! {
        #(#attrs)*
        pub struct #ident #generics #where_clause {
            #(#builder_fields,)*
        }
    };
    public_version.into()
}

// <----------------------- EXERCISES ----------------------->
#[proc_macro_attribute]
pub fn delete(_attr: TokenStream, _item: TokenStream) -> TokenStream {
    let empty = quote! {};
    empty.into()
}

// FUNCTION-LIKE MACROS
// <----------------------- METHOD 1 ----------------------->
fn generated_methods(ast: &DeriveInput) -> Vec<TokenStream2> {
    let named_fields = match ast.data {
        Data::Struct(DataStruct {
            fields: Fields::Named(FieldsNamed { ref named, .. }),
            ..
        }) => named,
        _ => unimplemented!("only works for structs with named fields"),
    };
    named_fields
        .iter()
        .map(|f| {
            let field_name = f.ident.as_ref().take().unwrap();
            let type_name = &f.ty;
            let method_name = Ident::new(&format!("get_{field_name}"), Span::call_site());
            quote!(
                fn #method_name(&self) -> &#type_name {
                    &self.#field_name
                }
            )
        })
        .collect()
}

#[proc_macro]
pub fn private(item: TokenStream) -> TokenStream {
    let item_as_stream: quote::__private::TokenStream = item.clone().into();
    let ast = parse_macro_input!(item as DeriveInput);
    let name = &ast.ident;
    let methods = generated_methods(&ast);
    quote!(
        #item_as_stream
        impl #name {
            #(#methods)*
        }
    )
    .into()
}
