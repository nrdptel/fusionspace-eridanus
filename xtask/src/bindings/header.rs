//! The C header, written from `hpr-ffi`'s `abi` module.
//!
//! The interface uses a short list of types, and this knows just those: anything else in a public
//! signature fails to generate, so nothing reaches the header that a C compiler would read another
//! way than Rust does.

use syn::{Expr, FnArg, Item, Lit, Meta, Pat, ReturnType, Type, Visibility};

/// The header for the module in `source`.
///
/// # Errors
///
/// The module holds a public item, or a type in one, that has no place in the header.
pub fn header(source: &str) -> Result<String, String> {
    let file = syn::parse_file(source).map_err(|e| format!("the abi module: {e}"))?;
    let (mut codes, mut types, mut functions) = (String::new(), String::new(), String::new());
    for item in &file.items {
        match item {
            Item::Const(item) if public(&item.vis) => {
                let value = match &*item.expr {
                    Expr::Lit(literal) => match &literal.lit {
                        Lit::Int(value) => value.base10_digits().to_owned(),
                        _ => return Err(format!("`{}` isn't a whole number", item.ident)),
                    },
                    _ => return Err(format!("`{}` isn't a literal", item.ident)),
                };
                codes.push_str(&comment(&docs(&item.attrs), ""));
                codes.push_str(&format!("#define {} {value}\n\n", item.ident));
            }
            Item::Struct(item) if public(&item.vis) => {
                let name = c_name(&item.ident.to_string());
                types.push_str(&comment(&docs(&item.attrs), ""));
                types.push_str(&format!("typedef struct {name} {name};\n\n"));
            }
            Item::Type(item) if public(&item.vis) => {
                let name = item.ident.to_string();
                types.push_str(&comment(&docs(&item.attrs), ""));
                types.push_str(&callback(&name, &item.ty)?);
            }
            Item::Fn(item) if public(&item.vis) => {
                let name = item.sig.ident.to_string();
                let c = item.sig.abi.as_ref().and_then(|abi| abi.name.as_ref());
                if c.is_none_or(|abi| abi.value() != "C") {
                    return Err(format!("`{name}` isn't `extern \"C\"`"));
                }
                if !item.attrs.iter().any(exported) {
                    return Err(format!("`{name}` isn't `#[unsafe(no_mangle)]`"));
                }
                let arguments = item
                    .sig
                    .inputs
                    .iter()
                    .map(|argument| match argument {
                        FnArg::Typed(argument) => match &*argument.pat {
                            Pat::Ident(pat) => declared(&argument.ty, &pat.ident.to_string()),
                            _ => Err(format!("`{name}` has an argument with no name")),
                        },
                        FnArg::Receiver(_) => Err(format!("`{name}` takes `self`")),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                functions.push_str(&comment(&docs(&item.attrs), ""));
                functions.push_str(&prototype(
                    &returned(&item.sig.output, &format!("{name}("))?,
                    &arguments,
                ));
            }
            // What the module keeps to itself.
            Item::Impl(_) => {}
            Item::Use(item) if !public(&item.vis) => {}
            Item::Const(_) | Item::Struct(_) | Item::Type(_) | Item::Fn(_) => {}
            Item::Mod(item) if !public(&item.vis) => {}
            _ => return Err("the abi module holds an item the header can't".to_owned()),
        }
    }
    Ok(format!(
        "/* FusionSpace HPR: the C interface.\n\
         \x20* SPDX-License-Identifier: MIT OR Apache-2.0\n\
         \x20* From https://github.com/nrdptel/fusionspace-eridanus\n\
         \x20* How to use it: https://hpr.fusionspace.co/c-and-the-browser.html\n\
         \x20*\n\
         \x20* Written from crates/hpr-ffi/src/abi.rs by `cargo xtask bindings`. Don't edit by hand:\n\
         \x20* the next run overwrites it, and CI fails while it is stale.\n\
         \x20*/\n\
         #ifndef HPR_H\n\
         #define HPR_H\n\n\
         #include <stddef.h>\n\
         #include <stdint.h>\n\n\
         #ifdef __cplusplus\n\
         extern \"C\" {{\n\
         #endif\n\n\
         {codes}{types}{functions}\
         #ifdef __cplusplus\n\
         }}\n\
         #endif\n\n\
         #endif /* HPR_H */\n"
    ))
}

fn public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

/// Whether an attribute is `#[unsafe(no_mangle)]`.
fn exported(attribute: &syn::Attribute) -> bool {
    match &attribute.meta {
        Meta::List(list) if list.path.is_ident("unsafe") => list.tokens.to_string() == "no_mangle",
        _ => false,
    }
}

/// An item's documentation, a line each.
fn docs(attributes: &[syn::Attribute]) -> Vec<String> {
    attributes
        .iter()
        .filter_map(|attribute| match &attribute.meta {
            Meta::NameValue(pair) if pair.path.is_ident("doc") => match &pair.value {
                Expr::Lit(literal) => match &literal.lit {
                    Lit::Str(text) => Some(text.value()),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .map(|line| line.strip_prefix(' ').unwrap_or(&line).to_owned())
        .collect()
}

/// `lines` as a C comment, their Rust names as C's and their safety section as the caller's part.
fn comment(lines: &[String], indent: &str) -> String {
    let mut out = format!("{indent}/*\n");
    for line in lines {
        let line = if line == "# Safety" {
            "The caller's part:".to_owned()
        } else {
            line.replace("*/", "* /")
        };
        out.push_str(format!("{indent} * {line}").trim_end());
        out.push('\n');
    }
    out.push_str(&format!("{indent} */\n"));
    out
}

/// A function's prototype: `opening` is its return type, its name and the bracket.
fn prototype(opening: &str, arguments: &[String]) -> String {
    if arguments.is_empty() {
        return format!("{opening}void);\n\n");
    }
    let one_line = format!("{opening}{});\n\n", arguments.join(", "));
    if one_line.len() <= 101 {
        return one_line;
    }
    format!("{opening}\n    {});\n\n", arguments.join(",\n    "))
}

/// A `typedef` for a callback: an `Option` of an `extern "C"` function pointer, null for none.
fn callback(name: &str, ty: &Type) -> Result<String, String> {
    let refused = || format!("`{name}` isn't an `Option` of an `extern \"C\"` function");
    let inner = match ty {
        Type::Path(path) => path.path.segments.last().filter(|s| s.ident == "Option"),
        _ => None,
    };
    let Some(syn::PathArguments::AngleBracketed(arguments)) = inner.map(|s| &s.arguments) else {
        return Err(refused());
    };
    let Some(syn::GenericArgument::Type(Type::BareFn(function))) = arguments.args.first() else {
        return Err(refused());
    };
    let c = function.abi.as_ref().and_then(|abi| abi.name.as_ref());
    if c.is_none_or(|abi| abi.value() != "C") {
        return Err(refused());
    }
    let arguments = function
        .inputs
        .iter()
        .map(|argument| {
            let argument_name = argument
                .name
                .as_ref()
                .map(|(ident, _)| ident.to_string())
                .ok_or_else(|| format!("`{name}` has an argument with no name"))?;
            declared(&argument.ty, &argument_name)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let opening = returned(&function.output, &format!("(*{})(", c_name(name)))?;
    Ok(prototype(&format!("typedef {opening}"), &arguments))
}

/// A return type before what is declared: `int32_t hpr_fly(`.
fn returned(output: &ReturnType, declares: &str) -> Result<String, String> {
    match output {
        ReturnType::Default => Ok(format!("void {declares}")),
        ReturnType::Type(_, ty) => declared(ty, declares),
    }
}

/// The C declaration of `name` as a `ty`: `const char *request_json`.
fn declared(ty: &Type, name: &str) -> Result<String, String> {
    let c = c_type(ty).map_err(|why| format!("`{}`: {why}", name.trim_end_matches('(')))?;
    Ok(if c.ends_with('*') {
        format!("{c}{name}")
    } else {
        format!("{c} {name}")
    })
}

/// The C type of a Rust one: a number, or a pointer to one, to text or to a type of the module's.
fn c_type(ty: &Type) -> Result<String, String> {
    match ty {
        Type::Path(path) => {
            let name = path
                .path
                .get_ident()
                .ok_or("a type with a path or arguments")?
                .to_string();
            Ok(match name.as_str() {
                "i32" => "int32_t".to_owned(),
                "u32" => "uint32_t".to_owned(),
                "usize" => "size_t".to_owned(),
                "f64" => "double".to_owned(),
                "c_char" => "char".to_owned(),
                "c_void" => "void".to_owned(),
                own if own.starts_with("Hpr") => c_name(own),
                other => return Err(format!("the header has no type for `{other}`")),
            })
        }
        Type::Ptr(pointer) => {
            let inner = c_type(&pointer.elem)?;
            let star = if inner.ends_with('*') { "*" } else { " *" };
            Ok(match (&pointer.const_token, inner.ends_with('*')) {
                // `const char *` is a pointer to a constant; a constant pointer isn't used here.
                (Some(_), true) => return Err("a constant pointer to a pointer".to_owned()),
                (Some(_), false) => format!("const {inner}{star}"),
                (None, _) => format!("{inner}{star}"),
            })
        }
        _ => Err("a type that isn't a number or a pointer".to_owned()),
    }
}

/// A Rust type's name as C writes it: `HprRowCallback` is `hpr_row_callback`.
fn c_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}
