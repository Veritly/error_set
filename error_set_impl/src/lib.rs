mod ast;
mod expand;
mod resolve;
mod validate;

use ast::AstErrorSet;
use expand::expand;
use quote::TokenStreamExt;
use resolve::resolve;
use validate::validate;

use crate::ast::AstErrorKind;

#[proc_macro]
pub fn error_set(tokens: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let error_set = syn::parse_macro_input!(tokens as AstErrorSet);
    generate(error_set).into()
}

fn generate(error_set: AstErrorSet) -> proc_macro2::TokenStream {
    let mut error_enum_decls = Vec::new();
    let mut error_struct_decls = Vec::new();
    for item in error_set.set_items.into_iter() {
        match item {
            AstErrorKind::Enum(error_enum_decl) => {
                error_enum_decls.push(error_enum_decl);
            }
            AstErrorKind::Struct(struct_decl) => {
                error_struct_decls.push(struct_decl);
            }
        }
    }
    let error_enums = match resolve(error_enum_decls) {
        Ok(ok) => ok,
        Err(err) => {
            return err.into_compile_error();
        }
    };
    if let Err(err) = validate(&error_enums) {
        return err.into_compile_error();
    }
    expand(error_enums, error_struct_decls)
}

#[proc_macro]
pub fn error_set_part(tokens: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let error_set = syn::parse_macro_input!(tokens as AstErrorSet);
    let mut token_stream = proc_macro2::TokenStream::new();
    for item in error_set.set_items.into_iter() {
        let name = match item {
            AstErrorKind::Enum(error_enum_decl) => {
                error_enum_decl.error_name
            }
            AstErrorKind::Struct(struct_decl) => {
                struct_decl.r#struct.ident
            }
        };
        token_stream.append_all(quote::quote! {
            use crate::error_set::#name;
        });
    }
    token_stream.into()
}

#[cfg(test)]
mod tests {
    use super::generate;

    /// The same source must compile to the same program, so the generated code keeps the
    /// declaration order.
    #[test]
    fn output_follows_declaration_order() {
        let output = generate(
            syn::parse_str(
                "Small := {
                    #[cfg(one)] A,
                    #[cfg(two)] B,
                    #[cfg(three)] C,
                    #[cfg(one)] D,
                }
                Big := Small || {
                    E(u8), F(u16), G(u32), H(u64), I(i8), J(i16), K(i32), L(i64),
                }",
            )
            .unwrap(),
        )
        .to_string();
        let found = |needle: &str| {
            output
                .find(needle)
                .unwrap_or_else(|| panic!("{needle} is missing from {output}"))
        };
        assert!(
            ["u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64"]
                .map(|source| found(&format!("From < {source} > for Big")))
                .is_sorted()
        );
        found("# [cfg (one)] # [cfg (two)] # [cfg (three)] impl From < Small > for Big");
    }
}
