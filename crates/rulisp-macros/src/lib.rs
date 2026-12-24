//! Proc-macros for rulisp glue crates.
//!
//! The generated shims are pinned by the hand-written ABI oracle in
//! `tests/m1-handwritten/` and the manifest formatting by the golden
//! snapshot in `tests/golden/` (byte-identity gate, DESIGN.md §8 M3).
#![warn(missing_docs)]

use std::hash::{Hash, Hasher};

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::meta::ParseNestedMeta;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    parse_macro_input, Error, FnArg, GenericArgument, Ident, ImplItem, ItemFn, ItemImpl,
    ItemStruct, LitStr, Pat, Path, PathArguments, ReturnType, Token, Type,
};

// ---------------------------------------------------------------------------
// Naming helpers
// ---------------------------------------------------------------------------

fn crate_name() -> String {
    std::env::var("CARGO_PKG_NAME").expect("CARGO_PKG_NAME not set (run under cargo)")
}

fn crate_prefix() -> String {
    format!("{}_rulisp_", crate_name().replace('-', "_"))
}

/// Tells the crate being compiled from every other one in the build. The C
/// prefix does not: packages `a-b` and `a_b`, two versions of one package,
/// and a library and its own example share theirs. A hash, since it holds
/// the build directory.
fn crate_id() -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    for key in ["CARGO_PKG_NAME", "CARGO_PKG_VERSION", "CARGO_MANIFEST_DIR", "CARGO_CRATE_NAME"] {
        std::env::var(key).unwrap_or_default().hash(&mut h);
    }
    h.finish()
}

fn camel_to_snake(s: &str) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn snake_to_kebab(s: &str) -> String {
    s.replace('_', "-")
}

/// Collect `///` lines into one normalized string: each line loses the
/// single leading space rustdoc keeps, lines join with newlines, and the
/// whole is trimmed. None when there is no doc comment.
fn doc_of(attrs: &[syn::Attribute]) -> Option<String> {
    let mut lines: Vec<String> = Vec::new();
    for a in attrs {
        if !a.path().is_ident("doc") {
            continue;
        }
        if let syn::Meta::NameValue(nv) = &a.meta {
            if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) = &nv.value {
                let raw = s.value();
                lines.push(raw.strip_prefix(' ').unwrap_or(&raw).to_string());
            }
        }
    }
    let joined = lines.join("\n");
    let trimmed = joined.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

// ---------------------------------------------------------------------------
// Type classification (the closed v1 vocabulary)
// ---------------------------------------------------------------------------

const SCALARS: &[(&str, &str)] = &[
    ("i8", ":i8"),
    ("i16", ":i16"),
    ("i32", ":i32"),
    ("i64", ":i64"),
    ("u8", ":u8"),
    ("u16", ":u16"),
    ("u32", ":u32"),
    ("u64", ":u64"),
    ("f32", ":f32"),
    ("f64", ":f64"),
];

/// The primitive a scalar's name stands for. Shims are written with it and
/// not with the type as declared: another type of the name (`my::i64`) then
/// fails to compile where the user's fn is called.
fn primitive(name: &str) -> Type {
    let ident = format_ident!("{}", name);
    syn::parse_quote!(::core::primitive::#ident)
}

enum PTy {
    Scalar { tok: &'static str, ty: Type },
    Bool,
    StrRef,
    BytesRef,
    HandleRef(Path),
    Callback { param_toks: Vec<&'static str> },
    StoredCallback { param_toks: Vec<&'static str> },
    OptionScalar { tok: &'static str, ty: Type },
    OptionStr,
    OptionBytes,
    VecScalar { tok: &'static str, ty: Type },
}

fn unsupported(span: proc_macro2::Span) -> Error {
    Error::new(
        span,
        "rulisp: unsupported type for export — accepted: i8..i64, u8..u64, f32, f64, bool, \
         &str, &[u8], &[scalar], Option of these, &HandleType, Callback/StoredCallback; \
         String/Vec<u8>/Vec<scalar>/Option/handle returns; and Result thereof \
         (DESIGN.md §5 type vocabulary; Option<bool> is rejected — Lisp nil is ambiguous)",
    )
}

/// Reject any named lifetime anywhere in an export parameter type. The
/// borrowing helpers pin their lifetime to the shim frame, so an explicit
/// `'static` would fail to unify anyway — but this turns that into an
/// actionable message at the annotation's span instead of a borrow-checker
/// error inside generated code. `'_` is elision spelled out and stays
/// legal. (Without both layers, `&'static str` compiled cleanly and let
/// safe Rust retain a Lisp-owned buffer past the call — issue #1.)
fn reject_named_lifetimes(ty: &Type) -> Result<(), Error> {
    fn named(lt: &syn::Lifetime) -> Result<(), Error> {
        if lt.ident == "_" {
            Ok(())
        } else {
            Err(Error::new(
                lt.span(),
                "rulisp: explicit lifetimes are not allowed in export signatures — \
                 a Lisp-owned borrow is only valid for the duration of the call; \
                 elide the lifetime",
            ))
        }
    }
    match ty {
        Type::Reference(r) => {
            if let Some(lt) = &r.lifetime {
                named(lt)?;
            }
            reject_named_lifetimes(&r.elem)
        }
        Type::Slice(s) => reject_named_lifetimes(&s.elem),
        Type::Tuple(t) => t.elems.iter().try_for_each(reject_named_lifetimes),
        Type::Paren(p) => reject_named_lifetimes(&p.elem),
        Type::Group(g) => reject_named_lifetimes(&g.elem),
        Type::Path(p) => {
            for seg in &p.path.segments {
                if let PathArguments::AngleBracketed(args) = &seg.arguments {
                    for a in &args.args {
                        match a {
                            GenericArgument::Lifetime(lt) => named(lt)?,
                            GenericArgument::Type(t) => reject_named_lifetimes(t)?,
                            _ => {}
                        }
                    }
                }
            }
            Ok(())
        }
        // anything else fails classification as unsupported anyway
        _ => Ok(()),
    }
}

fn classify_param(ty: &Type) -> Result<PTy, Error> {
    reject_named_lifetimes(ty)?;
    match ty {
        Type::Reference(r) => {
            if r.mutability.is_some() {
                return Err(Error::new(
                    ty.span(),
                    "rulisp: &mut parameters are not supported (v1) — use interior \
                     mutability (Mutex/RwLock/atomics) inside the handle type",
                ));
            }
            match &*r.elem {
                Type::Path(p) if p.path.is_ident("str") => Ok(PTy::StrRef),
                Type::Slice(s) => match &*s.elem {
                    Type::Path(p) if p.path.is_ident("u8") => Ok(PTy::BytesRef),
                    Type::Path(p) => {
                        let name = p.path.segments.last().unwrap().ident.to_string();
                        match SCALARS.iter().find(|(r, _)| *r == name) {
                            Some((_, tok)) => Ok(PTy::VecScalar {
                                tok,
                                ty: primitive(&name),
                            }),
                            None => Err(unsupported(s.elem.span())),
                        }
                    }
                    other => Err(unsupported(other.span())),
                },
                Type::Path(p) => Ok(PTy::HandleRef(p.path.clone())),
                other => Err(unsupported(other.span())),
            }
        }
        Type::Path(p) => {
            let seg = p.path.segments.last().ok_or_else(|| unsupported(ty.span()))?;
            let name = seg.ident.to_string();
            if let Some((_, tok)) = SCALARS.iter().find(|(r, _)| *r == name) {
                return Ok(PTy::Scalar {
                    tok,
                    ty: primitive(&name),
                });
            }
            if name == "bool" {
                return Ok(PTy::Bool);
            }
            if name == "Callback" {
                return classify_callback(seg, ty.span(), false);
            }
            if name == "StoredCallback" {
                return classify_callback(seg, ty.span(), true);
            }
            if name == "Option" {
                let PathArguments::AngleBracketed(args) = &seg.arguments else {
                    return Err(unsupported(ty.span()));
                };
                let Some(GenericArgument::Type(inner)) = args.args.first() else {
                    return Err(unsupported(ty.span()));
                };
                return match classify_param(inner)? {
                    PTy::Scalar { tok, ty } => Ok(PTy::OptionScalar { tok, ty }),
                    PTy::StrRef => Ok(PTy::OptionStr),
                    PTy::BytesRef => Ok(PTy::OptionBytes),
                    PTy::Bool => Err(Error::new(
                        inner.span(),
                        "rulisp: Option<bool> is rejected — Lisp nil cannot \
                         distinguish None from Some(false); use Option<i8>",
                    )),
                    _ => Err(unsupported(inner.span())),
                };
            }
            Err(unsupported(ty.span()))
        }
        other => Err(unsupported(other.span())),
    }
}

fn classify_callback(
    seg: &syn::PathSegment,
    span: proc_macro2::Span,
    stored: bool,
) -> Result<PTy, Error> {
    let PathArguments::AngleBracketed(args) = &seg.arguments else {
        return Err(unsupported(span));
    };
    let tys: Vec<&Type> = args
        .args
        .iter()
        .filter_map(|a| match a {
            GenericArgument::Type(t) => Some(t),
            _ => None,
        })
        .collect();
    // StoredCallback<A> defaults R to (); both accept an explicit R too
    let (tuple, result) = match tys.as_slice() {
        [tuple] if stored => (tuple, None),
        [tuple, result] => (tuple, Some(result)),
        _ => return Err(unsupported(span)),
    };
    let Type::Tuple(t) = *tuple else {
        return Err(unsupported(span));
    };
    if let Some(result) = result {
        if !matches!(*result, Type::Tuple(rt) if rt.elems.is_empty()) {
            return Err(Error::new(
                span,
                "rulisp: callbacks must return () — Callback<(...), ()>",
            ));
        }
    }
    let mut param_toks = Vec::new();
    for elem in &t.elems {
        match classify_param(elem)? {
            PTy::StrRef => param_toks.push(":string"),
            PTy::Scalar { tok, .. } => param_toks.push(tok),
            PTy::Bool => param_toks.push(":bool"),
            _ => {
                return Err(Error::new(
                    elem.span(),
                    "rulisp: v1 callback parameters may only be scalars or &str",
                ))
            }
        }
    }
    Ok(if stored {
        PTy::StoredCallback { param_toks }
    } else {
        PTy::Callback { param_toks }
    })
}

enum RTy {
    Unit,
    Scalar { tok: &'static str, ty: Type },
    Bool,
    Str,
    Bytes,
    Handle(Path),
    OptionScalar { tok: &'static str, ty: Type },
    OptionStr,
    OptionBytes,
    VecScalar { tok: &'static str, ty: Type },
}

/// Classify a *success* return type (after unwrapping Result).
fn classify_result(ty: Option<&Type>, ctor: bool) -> Result<RTy, Error> {
    let Some(ty) = ty else { return Ok(RTy::Unit) };
    match ty {
        Type::Tuple(t) if t.elems.is_empty() => Ok(RTy::Unit),
        Type::Path(p) => {
            let seg = p.path.segments.last().ok_or_else(|| unsupported(ty.span()))?;
            let name = seg.ident.to_string();
            if let Some((_, tok)) = SCALARS.iter().find(|(r, _)| *r == name) {
                return Ok(RTy::Scalar {
                    tok,
                    ty: primitive(&name),
                });
            }
            match name.as_str() {
                "bool" => Ok(RTy::Bool),
                "String" => Ok(RTy::Str),
                "Vec" => {
                    if let PathArguments::AngleBracketed(args) = &seg.arguments {
                        if let Some(GenericArgument::Type(Type::Path(ep))) =
                            args.args.first()
                        {
                            if args.args.len() == 1 {
                                if ep.path.is_ident("u8") {
                                    return Ok(RTy::Bytes);
                                }
                                let ename =
                                    ep.path.segments.last().unwrap().ident.to_string();
                                if let Some((_, tok)) =
                                    SCALARS.iter().find(|(r, _)| *r == ename)
                                {
                                    return Ok(RTy::VecScalar {
                                        tok,
                                        ty: primitive(&ename),
                                    });
                                }
                            }
                        }
                    }
                    Err(unsupported(ty.span()))
                }
                "Option" => {
                    let PathArguments::AngleBracketed(args) = &seg.arguments else {
                        return Err(unsupported(ty.span()));
                    };
                    let Some(GenericArgument::Type(inner)) = args.args.first() else {
                        return Err(unsupported(ty.span()));
                    };
                    // ctor = true so a handle inner type reaches the arm
                    // below, which names the real rule
                    match classify_result(Some(inner), true)? {
                        RTy::Scalar { tok, ty } => Ok(RTy::OptionScalar { tok, ty }),
                        RTy::Str => Ok(RTy::OptionStr),
                        RTy::Bytes => Ok(RTy::OptionBytes),
                        RTy::Bool => Err(Error::new(
                            inner.span(),
                            "rulisp: Option<bool> is rejected — Lisp nil cannot \
                             distinguish None from Some(false); use Option<i8>",
                        )),
                        RTy::Handle(_) => Err(Error::new(
                            inner.span(),
                            "rulisp: Option<T> is not a result type when T is a handle \
                             or a type rulisp does not know — a handle result is a \
                             constructor's Handle or Result<Handle, E>; for \
                             'the next item or none', export a bool wait and a \
                             constructor (examples/fetch: client-next-ready + make-req; \
                             examples/httpd: server-wait + take-request)",
                        )),
                        _ => Err(unsupported(inner.span())),
                    }
                }
                _ if ctor => Ok(RTy::Handle(p.path.clone())),
                _ => Err(Error::new(
                    ty.span(),
                    "rulisp: handle-returning functions must be constructors — \
                     mark the method with #[rulisp(constructor)]",
                )),
            }
        }
        other => Err(unsupported(other.span())),
    }
}

/// Split `Result<T, E>` into (T, Some(E-name)); anything else is infallible.
fn split_result(rt: &ReturnType) -> (Option<Type>, Option<String>) {
    let ReturnType::Type(_, ty) = rt else {
        return (None, None);
    };
    if let Type::Path(p) = &**ty {
        if let Some(seg) = p.path.segments.last() {
            if seg.ident == "Result" {
                if let PathArguments::AngleBracketed(args) = &seg.arguments {
                    let tys: Vec<&Type> = args
                        .args
                        .iter()
                        .filter_map(|a| match a {
                            GenericArgument::Type(t) => Some(t),
                            _ => None,
                        })
                        .collect();
                    if let [ok, err] = tys.as_slice() {
                        let err_name = match err {
                            Type::Path(ep) => ep
                                .path
                                .segments
                                .last()
                                .map(|s| s.ident.unraw().to_string())
                                .unwrap_or_default(),
                            _ => String::new(),
                        };
                        return (Some((*ok).clone()), Some(err_name));
                    }
                }
            }
        }
    }
    (Some((**ty).clone()), None)
}

// ---------------------------------------------------------------------------
// Shim + metadata generation for one function
// ---------------------------------------------------------------------------

struct ExportedFn {
    doc: Option<String>,
    /// e.g. "WordBag::new" or "add"
    rust_name: String,
    lisp_name: String,
    /// unprefixed symbol, e.g. "word_bag_new"
    symbol: String,
    /// (manifest param name, classified type)
    params: Vec<(String, PTy)>,
    result: RTy,
    error: Option<String>,
    /// how the shim invokes the user fn, given arg expressions
    call: CallKind,
}

enum CallKind {
    Free(Ident),
    Method { self_ty: Path, method: Ident },
    Ctor { self_ty: Path, method: Ident },
}

fn cb_ffi_types(param_toks: &[&'static str]) -> TokenStream2 {
    let (u8, usize) = (primitive("u8"), primitive("usize"));
    let mut cb_ffi = TokenStream2::new();
    for tok in param_toks {
        cb_ffi.extend(match *tok {
            ":string" => quote! { *const #u8, #usize, },
            ":bool" => quote! { #u8, },
            tok => {
                let ty = primitive(&tok[1..]);
                quote! { #ty, }
            }
        });
    }
    cb_ffi
}

/// The argument tuple a callback of these tokens is declared with.
fn cb_args_type(param_toks: &[&'static str]) -> TokenStream2 {
    let tys = param_toks.iter().map(|tok| match *tok {
        ":string" => quote! { &str },
        tok => {
            let ty = primitive(&tok[1..]);
            quote! { #ty }
        }
    });
    quote! { (#(#tys,)*) }
}

fn gen_fn(f: &ExportedFn) -> Result<TokenStream2, Error> {
    let prefix = crate_prefix();
    // the user's module may give these names to other types
    let [u8, usize, u64, i32] = ["u8", "usize", "u64", "i32"].map(primitive);
    let shim_ident = format_ident!("{}{}", prefix, f.symbol);

    let mut extern_params = TokenStream2::new(); // shim signature params
    let mut preludes = TokenStream2::new(); // arg conversions
    let mut call_args: Vec<TokenStream2> = Vec::new(); // user-fn arguments
    let mut self_expr: Option<TokenStream2> = None;
    let mut has_callback = false;

    for (i, (name, pty)) in f.params.iter().enumerate() {
        let is_self = name == "self";
        // not the parameter's own name: it could be another local's
        // (`out`, `x_ptr`), or the exported fn's, which the call would miss
        let ident = if is_self {
            format_ident!("__this")
        } else {
            format_ident!("__a{}", i)
        };
        match pty {
            PTy::Scalar { ty, .. } => {
                extern_params.extend(quote! { #ident: #ty, });
                call_args.push(quote! { #ident });
            }
            PTy::Bool => {
                extern_params.extend(quote! { #ident: #u8, });
                call_args.push(quote! { (#ident != 0) });
            }
            PTy::StrRef => {
                let ptr = format_ident!("{}_ptr", ident);
                let len = format_ident!("{}_len", ident);
                extern_params.extend(quote! { #ptr: *const #u8, #len: #usize, });
                // SAFETY: one reason for the five argument borrows (this one,
                // `bytes_arg`, `slice_arg` and the two `Option` forms below).
                // The shim's caller passes the pointer and length of a buffer
                // it keeps readable, and aligned for the element type, until
                // the shim returns; `__frame` is a local of the shim body, so
                // the borrow ends with the call. The helpers do not
                // dereference the pointer when the length is zero.
                preludes.extend(quote! {
                    let #ident = match unsafe { ::rulisp::runtime::str_arg(&__frame, #ptr, #len) } {
                        Ok(s) => s,
                        Err(status) => return status,
                    };
                });
                call_args.push(quote! { #ident });
            }
            PTy::BytesRef => {
                let ptr = format_ident!("{}_ptr", ident);
                let len = format_ident!("{}_len", ident);
                extern_params.extend(quote! { #ptr: *const #u8, #len: #usize, });
                preludes.extend(quote! {
                    let #ident: &[#u8] =
                        unsafe { ::rulisp::runtime::bytes_arg(&__frame, #ptr, #len) };
                });
                call_args.push(quote! { #ident });
            }
            PTy::VecScalar { ty, .. } => {
                let ptr = format_ident!("{}_ptr", ident);
                let len = format_ident!("{}_len", ident);
                extern_params.extend(quote! { #ptr: *const #ty, #len: #usize, });
                preludes.extend(quote! {
                    let #ident: &[#ty] =
                        unsafe { ::rulisp::runtime::slice_arg(&__frame, #ptr, #len) };
                });
                call_args.push(quote! { #ident });
            }
            PTy::OptionScalar { ty, .. } => {
                let present = format_ident!("{}_present", ident);
                extern_params.extend(quote! { #present: #u8, #ident: #ty, });
                preludes.extend(quote! {
                    let #ident = if #present != 0 { Some(#ident) } else { None };
                });
                call_args.push(quote! { #ident });
            }
            PTy::OptionStr => {
                let present = format_ident!("{}_present", ident);
                let ptr = format_ident!("{}_ptr", ident);
                let len = format_ident!("{}_len", ident);
                extern_params.extend(quote! {
                    #present: #u8, #ptr: *const #u8, #len: #usize,
                });
                preludes.extend(quote! {
                    let #ident = if #present != 0 {
                        match unsafe { ::rulisp::runtime::str_arg(&__frame, #ptr, #len) } {
                            Ok(s) => Some(s),
                            Err(status) => return status,
                        }
                    } else {
                        None
                    };
                });
                call_args.push(quote! { #ident });
            }
            PTy::OptionBytes => {
                let present = format_ident!("{}_present", ident);
                let ptr = format_ident!("{}_ptr", ident);
                let len = format_ident!("{}_len", ident);
                extern_params.extend(quote! {
                    #present: #u8, #ptr: *const #u8, #len: #usize,
                });
                preludes.extend(quote! {
                    let #ident = if #present != 0 {
                        Some(unsafe { ::rulisp::runtime::bytes_arg(&__frame, #ptr, #len) })
                    } else {
                        None
                    };
                });
                call_args.push(quote! { #ident });
            }
            PTy::HandleRef(path) => {
                extern_params.extend(quote! { #ident: *const ::std::ffi::c_void, });
                // SAFETY: the shim's caller passes the pointer of a live
                // handle of this type: the Lisp wrapper checks the argument's
                // class and the cell's state, and holds a free back while the
                // call is in flight. `__frame` ends the borrow with the call.
                preludes.extend(quote! {
                    let #ident: &#path = unsafe { ::rulisp::runtime::handle_ref(&__frame, #ident) };
                });
                if is_self {
                    self_expr = Some(quote! { #ident });
                } else {
                    call_args.push(quote! { #ident });
                }
            }
            PTy::Callback { param_toks } => {
                has_callback = true;
                let userdata = format_ident!("{}_userdata", ident);
                let cb_ffi = cb_ffi_types(param_toks);
                let cb_args = cb_args_type(param_toks);
                extern_params.extend(quote! {
                    #ident: unsafe extern "C" fn(#u64, #cb_ffi) -> #i32,
                    #userdata: #u64,
                });
                // SAFETY: the parameter is declared just above with the
                // trampoline signature of the declared shape, which is what
                // `Callback::from_raw` requires of its `fnptr`; `&__frame`
                // pins the callback's lifetime to this call.
                preludes.extend(quote! {
                    let #ident: ::rulisp::Callback<'_, #cb_args, ()> = unsafe {
                        ::rulisp::Callback::from_raw(&__frame, #ident as *const (), #userdata)
                    };
                });
                call_args.push(quote! { #ident });
            }
            PTy::StoredCallback { param_toks } => {
                // same two ABI values as Callback — userdata carries the
                // registry id; no tunnel involvement (errors are warned on
                // the Lisp side and reported as plain CallbackError)
                let userdata = format_ident!("{}_userdata", ident);
                let cb_ffi = cb_ffi_types(param_toks);
                let cb_args = cb_args_type(param_toks);
                extern_params.extend(quote! {
                    #ident: unsafe extern "C" fn(#u64, #cb_ffi) -> #i32,
                    #userdata: #u64,
                });
                // SAFETY: as for `Callback` above, the parameter is declared
                // with the trampoline signature of the declared shape, which
                // is what `StoredCallback::from_raw` requires; the userdata
                // is the registry id that trampoline looks up.
                preludes.extend(quote! {
                    let #ident: ::rulisp::StoredCallback<#cb_args, ()> = unsafe {
                        ::rulisp::StoredCallback::from_raw(#ident as #usize, #userdata)
                    };
                });
                call_args.push(quote! { #ident });
            }
        }
    }

    let call = match &f.call {
        CallKind::Free(ident) => quote! { #ident(#(#call_args),*) },
        // by path, as for a constructor: `recv.method()` could reach another
        // fn, through Deref or a trait
        CallKind::Method { self_ty, method } => {
            let recv = self_expr.ok_or_else(|| {
                Error::new(method.span(), "rulisp: methods must take &self")
            })?;
            quote! { <#self_ty>::#method(#recv, #(#call_args),*) }
        }
        CallKind::Ctor { self_ty, method } => quote! { <#self_ty>::#method(#(#call_args),*) },
    };

    // success plumbing: out-params + writer
    // SAFETY: one reason for every `unsafe` in this match. The out-pointers
    // are the shim's own parameters, declared here with the type that is
    // written through them; the shim's caller passes each one valid for that
    // write, and each is written once, on the success path only.
    let (out_params, write_ok) = match &f.result {
        RTy::Unit => (quote! {}, quote! { let () = __v; }), // `()`, not a future an async namesake made
        RTy::Scalar { ty, .. } => (
            quote! { __out: *mut #ty, },
            quote! { unsafe { *__out = __v }; },
        ),
        RTy::Bool => (
            quote! { __out: *mut #u8, },
            quote! { unsafe { *__out = if __v { 1 } else { 0 } }; },
        ),
        RTy::Str => (
            quote! { __out_ptr: *mut *mut #u8, __out_len: *mut #usize, },
            quote! {
                let (__p, __l) = ::rulisp::runtime::string_into_raw(__v);
                unsafe {
                    *__out_ptr = __p;
                    *__out_len = __l;
                }
            },
        ),
        RTy::Bytes => (
            quote! { __out_ptr: *mut *mut #u8, __out_len: *mut #usize, },
            quote! {
                let (__p, __l) = ::rulisp::runtime::bytes_into_raw(__v);
                unsafe {
                    *__out_ptr = __p;
                    *__out_len = __l;
                }
            },
        ),
        RTy::Handle(p) => ( // box only the type the manifest names: a `Result` alias can hide another
            quote! { __out: *mut *mut ::std::ffi::c_void, },
            { let d = match &f.call { CallKind::Ctor { self_ty, .. } if p.is_ident("Self") => quote! { #self_ty }, _ => quote! { #p } }; quote! { let __v: #d = __v; unsafe { *__out = ::rulisp::runtime::handle_new(__v) }; } },
        ),
        RTy::VecScalar { ty, .. } => (
            quote! { __out_ptr: *mut *mut #ty, __out_len: *mut #usize, },
            quote! {
                let (__p, __l) = ::rulisp::runtime::vec_into_raw(__v);
                unsafe {
                    *__out_ptr = __p;
                    *__out_len = __l;
                }
            },
        ),
        RTy::OptionScalar { ty, .. } => (
            quote! { __some_out: *mut #u8, __out: *mut #ty, },
            quote! {
                match __v {
                    Some(__x) => unsafe {
                        *__some_out = 1;
                        *__out = __x;
                    },
                    None => unsafe { *__some_out = 0 },
                }
            },
        ),
        RTy::OptionStr => (
            quote! { __some_out: *mut #u8, __out_ptr: *mut *mut #u8, __out_len: *mut #usize, },
            quote! {
                match __v {
                    Some(__s) => {
                        let (__p, __l) = ::rulisp::runtime::string_into_raw(__s);
                        unsafe {
                            *__some_out = 1;
                            *__out_ptr = __p;
                            *__out_len = __l;
                        }
                    }
                    None => unsafe { *__some_out = 0 },
                }
            },
        ),
        RTy::OptionBytes => (
            quote! { __some_out: *mut #u8, __out_ptr: *mut *mut #u8, __out_len: *mut #usize, },
            quote! {
                match __v {
                    Some(__b) => {
                        let (__p, __l) = ::rulisp::runtime::bytes_into_raw(__b);
                        unsafe {
                            *__some_out = 1;
                            *__out_ptr = __p;
                            *__out_len = __l;
                        }
                    }
                    None => unsafe { *__some_out = 0 },
                }
            },
        ),
    };

    let clear_tunnel = if has_callback {
        quote! { ::rulisp::runtime::clear_callback_tunnel(); }
    } else {
        quote! {}
    };
    let tunnel_check = if has_callback {
        quote! {
            if ::rulisp::runtime::callback_tunnel() {
                return ::rulisp::runtime::STATUS_CB_ERR;
            }
        }
    } else {
        quote! {}
    };

    let body = match &f.error {
        None => quote! {
            let __v = #call;
            #write_ok
            ::rulisp::runtime::STATUS_OK
        },
        Some(err_name) => quote! {
            match #call {
                Ok(__v) => {
                    #write_ok
                    ::rulisp::runtime::STATUS_OK
                }
                Err(__e) => {
                    #tunnel_check
                    ::rulisp::runtime::set_last_error(#err_name, &__e.to_string());
                    ::rulisp::runtime::STATUS_ERR
                }
            }
        },
    };

    Ok(quote! {
        #[no_mangle]
        pub unsafe extern "C" fn #shim_ident(#extern_params #out_params) -> #i32 {
            ::rulisp::runtime::shim(|| {
                // pins every borrowed argument's lifetime to this call
                let __frame = ::rulisp::runtime::ShimFrame::new();
                #clear_tunnel
                #preludes
                #body
            })
        }
    })
}

fn gen_meta_const(f: &ExportedFn) -> TokenStream2 {
    let doc = match &f.doc {
        Some(d) => quote! { ::core::option::Option::Some(#d) },
        None => quote! { ::core::option::Option::None },
    };
    let rust_name = &f.rust_name;
    let lisp_name = &f.lisp_name;
    let symbol = &f.symbol;
    let params: Vec<TokenStream2> = f
        .params
        .iter()
        .map(|(name, pty)| {
            let ty = match pty {
                PTy::Scalar { tok, .. } => quote! { ::rulisp::runtime::ParamTy::Scalar(#tok) },
                PTy::Bool => quote! { ::rulisp::runtime::ParamTy::Scalar(":bool") },
                PTy::StrRef => quote! { ::rulisp::runtime::ParamTy::Str },
                PTy::BytesRef => quote! { ::rulisp::runtime::ParamTy::Bytes },
                PTy::HandleRef(p) => quote! {
                    ::rulisp::runtime::ParamTy::Handle(
                        <#p as ::rulisp::HandleType>::RUST_NAME)
                },
                PTy::Callback { param_toks } => quote! {
                    ::rulisp::runtime::ParamTy::Callback {
                        params: &[#(::rulisp::runtime::ParamTy::Scalar(#param_toks)),*],
                        result: ":unit",
                    }
                },
                PTy::StoredCallback { param_toks } => quote! {
                    ::rulisp::runtime::ParamTy::StoredCallback {
                        params: &[#(::rulisp::runtime::ParamTy::Scalar(#param_toks)),*],
                        result: ":unit",
                    }
                },
                PTy::OptionScalar { tok, .. } => quote! {
                    ::rulisp::runtime::ParamTy::Option(
                        &::rulisp::runtime::ParamTy::Scalar(#tok))
                },
                PTy::OptionStr => quote! {
                    ::rulisp::runtime::ParamTy::Option(&::rulisp::runtime::ParamTy::Str)
                },
                PTy::OptionBytes => quote! {
                    ::rulisp::runtime::ParamTy::Option(&::rulisp::runtime::ParamTy::Bytes)
                },
                PTy::VecScalar { tok, .. } => quote! {
                    ::rulisp::runtime::ParamTy::Vec(#tok)
                },
            };
            quote! { ::rulisp::runtime::ParamMeta { name: #name, ty: #ty } }
        })
        .collect();
    let result = match &f.result {
        RTy::Unit => quote! { ::rulisp::runtime::ResultTy::Unit },
        RTy::Scalar { tok, .. } => quote! { ::rulisp::runtime::ResultTy::Scalar(#tok) },
        RTy::Bool => quote! { ::rulisp::runtime::ResultTy::Scalar(":bool") },
        RTy::Str => quote! { ::rulisp::runtime::ResultTy::Str },
        RTy::Bytes => quote! { ::rulisp::runtime::ResultTy::Bytes },
        RTy::Handle(p) => quote! {
            ::rulisp::runtime::ResultTy::Handle(<#p as ::rulisp::HandleType>::RUST_NAME)
        },
        RTy::OptionScalar { tok, .. } => quote! {
            ::rulisp::runtime::ResultTy::Option(
                &::rulisp::runtime::ResultTy::Scalar(#tok))
        },
        RTy::OptionStr => quote! {
            ::rulisp::runtime::ResultTy::Option(&::rulisp::runtime::ResultTy::Str)
        },
        RTy::OptionBytes => quote! {
            ::rulisp::runtime::ResultTy::Option(&::rulisp::runtime::ResultTy::Bytes)
        },
        RTy::VecScalar { tok, .. } => quote! {
            ::rulisp::runtime::ResultTy::Vec(#tok)
        },
    };
    let error = match &f.error {
        None => quote! { ::core::option::Option::None },
        Some(e) => quote! { ::core::option::Option::Some(#e) },
    };
    quote! {
        ::rulisp::runtime::FnMeta {
            doc: #doc,
            rust_name: #rust_name,
            lisp_name: #lisp_name,
            symbol: #symbol,
            params: &[#(#params),*],
            result: #result,
            error: #error,
        }
    }
}

/// The hidden const `module!` lists: the metadata, with the handle types the
/// signature names, by which `module!` tells them apart (BOUNDARY.md §5).
fn gen_export_const(f: &ExportedFn, fn_name: &str) -> TokenStream2 {
    let ident = meta_const_ident(fn_name);
    let id = crate_id();
    let meta = gen_meta_const(f);
    let mut handles = quote! { () };
    if let RTy::Handle(p) = &f.result {
        handles = quote! { (#p, #handles) };
    }
    for (_, pty) in &f.params {
        if let PTy::HandleRef(p) = pty {
            handles = quote! { (#p, #handles) };
        }
    }
    // SAFETY: `gen_fn` makes the shim from the same `ExportedFn`, in this
    // crate; the list is every handle type in it, and `gen_meta_const`
    // names each by its RUST_NAME.
    quote! {
        #[doc(hidden)]
        pub const #ident: ::rulisp::runtime::Export<::rulisp::runtime::FnMeta, #handles> =
            unsafe { ::rulisp::runtime::Export::new(#meta, #id) };
    }
}

/// Note: Callback params render as Scalar(tok) in the meta, which prints
/// ":string" identically to ParamTy::Str for callback parameter lists.
fn meta_const_ident(name: &str) -> Ident {
    format_ident!("__RULISP_META_{}", name.to_uppercase())
}

// ---------------------------------------------------------------------------
// #[rulisp::handle]
// ---------------------------------------------------------------------------

/// Mark a struct as an opaque handle type: Lisp holds it by pointer, calls
/// `&self` methods on it, and frees it with `rulisp:free` or lets the GC
/// finalizer do it.
///
/// ```ignore
/// #[rulisp::handle]
/// pub struct WordBag { words: Mutex<Vec<String>> }
/// ```
///
/// Requirements, enforced at compile time: `Send + Sync + 'static` (the
/// finalizer may drop on any thread; concurrent `&self` calls are
/// allowed). Methods are exported with [`export`] on an `impl` block. A
/// `///` comment on the struct becomes the Lisp class docstring.
#[proc_macro_attribute]
pub fn handle(attr: TokenStream, item: TokenStream) -> TokenStream {
    if !attr.is_empty() {
        return Error::new_spanned(
            TokenStream2::from(attr),
            "rulisp: #[rulisp::handle] takes no argument",
        )
        .to_compile_error()
        .into();
    }
    let item = parse_macro_input!(item as ItemStruct);
    let ty = &item.ident;
    let handle_doc = match doc_of(&item.attrs) {
        Some(d) => quote! { ::core::option::Option::Some(#d) },
        None => quote! { ::core::option::Option::None },
    };
    let ty_str = ty.unraw().to_string();
    let snake = camel_to_snake(&ty_str);
    let kebab = snake_to_kebab(&snake);
    let free_symbol = format!("{snake}_free");
    let id = crate_id();
    let free_ident = format_ident!("{}{}", crate_prefix(), free_symbol);
    let swallow_msg = format!(
        "rulisp[{}]: panic in {} (swallowed)",
        crate_name(),
        free_symbol
    );

    // impl HandleType enforces Send + Sync + 'static (supertrait bounds):
    // a non-thread-safe handle type is a compile error, as required —
    // finalizers may drop on any thread and same-handle calls may overlap.
    quote! {
        #item

        impl ::rulisp::HandleType for #ty {
            const RUST_NAME: &'static str = #ty_str;
            const LISP_NAME: &'static str = #kebab;
        }

        impl #ty {
            #[doc(hidden)]
            pub const __RULISP_HANDLE_META: ::rulisp::runtime::Export<
                ::rulisp::runtime::HandleMeta, #ty> =
                // SAFETY: the free shim below is this type's, in this crate;
                // the HandleType impl above gives the same name.
                unsafe { ::rulisp::runtime::Export::new(::rulisp::runtime::HandleMeta {
                    doc: #handle_doc,
                    rust_name: #ty_str,
                    lisp_name: #kebab,
                    free_symbol: #free_symbol,
                }, #id) };
        }

        #[no_mangle]
        pub unsafe extern "C" fn #free_ident(this: *mut ::std::ffi::c_void) {
            // SAFETY: the shim's caller passes NULL or a pointer this type's
            // constructor shim returned (`handle_new` of this type) and does
            // not use it again; exactly-once is the CL handle cell's job
            // (BOUNDARY.md §5).
            let r = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| unsafe {
                ::rulisp::runtime::handle_free::<#ty>(this)
            }));
            if r.is_err() {
                eprintln!(#swallow_msg);
            }
        }
    }
    .into()
}

// ---------------------------------------------------------------------------
// #[rulisp::export]
// ---------------------------------------------------------------------------

/// Export a free function, or every method of an `impl` block of a
/// [`handle`] type, to Lisp.
///
/// ```ignore
/// #[rulisp::export]
/// pub fn greet(name: &str) -> String { format!("Hello, {name}!") }
///
/// #[rulisp::export]
/// impl WordBag {
///     #[rulisp(constructor)]                      // (wordbag:make-word-bag)
///     pub fn new() -> WordBag { ... }
///     #[rulisp(constructor, name = "make-word-bag-from")]
///     pub fn from_csv(csv: &str) -> WordBag { ... }
///     pub fn add(&self, word: &str) -> Result<(), Error> { ... }
/// }
/// ```
///
/// # Attribute grammar
///
/// | Attribute | Meaning |
/// |---|---|
/// | `#[rulisp::export(name = "…")]` | on a free fn: its Lisp name, in place of the kebab-cased Rust one; the C symbol keeps the Rust name |
/// | `#[rulisp(name = "…")]` | the same on a method of an exported `impl` |
/// | `#[rulisp(constructor)]` | an associated fn returning the handle type (or `Result` of it); Lisp name `make-<type>` |
/// | `#[rulisp(constructor, name = "…")]` | the same with an explicit Lisp name — required for a second constructor, since duplicate Lisp names are a load-time error |
///
/// Anything else — an unknown key, a non-string name, a name with
/// whitespace or reader syntax, an argument on an exported `impl`, a constructor
/// taking `&self`, `&mut self`, by-value `self`, `async fn` — is a compile error.
///
/// # The type vocabulary (closed; BOUNDARY.md §11)
///
/// | Rust | Lisp |
/// |---|---|
/// | `i8..i64`, `u8..u64`, `f32`, `f64`, `bool` | numbers, `t`/`nil` |
/// | `&str` param, `String` result | string |
/// | `&[u8]` param, `Vec<u8>` result | `(unsigned-byte 8)` vector |
/// | `&[scalar]` param, `Vec<scalar>` result | specialized vector |
/// | `Option<T>` of the above (not `bool`) | `nil` ↔ `None` |
/// | `&Handle` param, `Handle` result | a handle object |
/// | `Callback<(A, …), ()>` param | a Lisp function, callable during the call only |
/// | `StoredCallback<(A, …)>` param | a `rulisp:callback` token Rust may keep and call from any thread |
/// | `Result<T, E>` result | `T`, or the condition `<crate>:<e>` — `E: Display` |
///
/// Explicit lifetimes are rejected: a borrowed argument is valid for the
/// duration of the call only. A `///` comment becomes the Lisp docstring.
#[proc_macro_attribute]
pub fn export(attr: TokenStream, item: TokenStream) -> TokenStream {
    let item2: TokenStream2 = item.clone().into();
    if let Ok(f) = syn::parse::<ItemFn>(item.clone()) {
        let mut name = None;
        let args = syn::meta::parser(|meta| {
            if meta.path.is_ident("name") {
                parse_name(&meta, &mut name)
            } else {
                Err(meta.error("rulisp: unknown argument — expected `name = \"…\"`"))
            }
        });
        match args.parse(attr).and_then(|()| export_free_fn(&f, name)) {
            Ok(extra) => quote! { #item2 #extra }.into(),
            Err(e) => e.to_compile_error().into(),
        }
    } else if let Ok(i) = syn::parse::<ItemImpl>(item) {
        if !attr.is_empty() {
            return Error::new_spanned(
                TokenStream2::from(attr),
                "rulisp: #[rulisp::export] takes no argument on an impl block — \
                 #[rulisp(name = \"…\")] on a method names that method",
            )
            .to_compile_error()
            .into();
        }
        match export_impl(i) {
            Ok(ts) => ts.into(),
            Err(e) => e.to_compile_error().into(),
        }
    } else {
        Error::new(
            proc_macro2::Span::call_site(),
            "rulisp: #[rulisp::export] goes on a fn or an impl block",
        )
        .to_compile_error()
        .into()
    }
}

fn fn_params(sig: &syn::Signature, self_ty: Option<&Path>) -> Result<Vec<(String, PTy)>, Error> {
    if let Some(a) = &sig.asyncness {
        return Err(Error::new(
            a.span(),
            "rulisp: an async fn cannot be exported — its call only makes a future, \
             and nothing polls it. Export plain fns and keep a runtime in a handle: \
             one export starts the work, another waits a capped time for it \
             (BOUNDARY.md §7)",
        ));
    }
    let mut params = Vec::new();
    for input in &sig.inputs {
        match input {
            FnArg::Receiver(r) => {
                if let Some((_, Some(lt))) = &r.reference {
                    if lt.ident != "_" {
                        return Err(Error::new(
                            lt.span(),
                            "rulisp: explicit lifetimes are not allowed in export \
                             signatures — a handle borrow is only valid for the \
                             duration of the call; write &self",
                        ));
                    }
                }
                if r.mutability.is_some() {
                    return Err(Error::new(
                        r.span(),
                        "rulisp: &mut self methods are not supported (v1) — use interior \
                         mutability (Mutex/RwLock/atomics)",
                    ));
                }
                if r.reference.is_none() {
                    // `self: &'static Self` also lands here (syn puts the
                    // reference in r.ty, not the shorthand slot), so the
                    // message must not claim it is by-value
                    return Err(Error::new(
                        r.span(),
                        if r.colon_token.is_some() {
                            "rulisp: typed self receivers are not supported — write &self"
                        } else {
                            "rulisp: by-value self is not supported — methods take &self"
                        },
                    ));
                }
                let self_ty = self_ty.ok_or_else(|| {
                    Error::new(
                        r.span(),
                        "rulisp: a method is exported by #[rulisp::export] on its \
                         impl block, and named by #[rulisp(name = \"…\")]",
                    )
                })?;
                params.push(("self".to_string(), PTy::HandleRef(self_ty.clone())));
            }
            FnArg::Typed(t) => {
                let name = match &*t.pat {
                    Pat::Ident(p) => p.ident.unraw().to_string(),
                    other => {
                        return Err(Error::new(
                            other.span(),
                            "rulisp: parameter patterns are not supported — use plain names",
                        ))
                    }
                };
                params.push((name, classify_param(&t.ty)?));
            }
        }
    }
    Ok(params)
}

/// `name = "…"`, the export's Lisp name: it must read as one token.
fn parse_name(meta: &ParseNestedMeta, name: &mut Option<String>) -> Result<(), Error> {
    if name.is_some() {
        return Err(meta.error("rulisp: `name` is given twice"));
    }
    let lit: LitStr = meta.value()?.parse()?;
    let v = lit.value();
    let bad = v.is_empty()
        || v.chars().any(|c| {
            c.is_whitespace()
                || c.is_control()
                || matches!(c, ':' | '"' | '\\' | '(' | ')' | '|' | '#' | ';' | '\'' | '`' | ',')
        });
    if bad {
        return Err(Error::new(
            lit.span(),
            "rulisp: `name` must be a non-empty Lisp symbol name without \
             whitespace or reader syntax (e.g. \"make-bag-from\")",
        ));
    }
    *name = Some(v);
    Ok(())
}

fn export_free_fn(f: &ItemFn, lisp_name: Option<String>) -> Result<TokenStream2, Error> {
    let name = f.sig.ident.unraw().to_string();
    let (ok_ty, err) = split_result(&f.sig.output);
    let exported = ExportedFn {
        doc: doc_of(&f.attrs),
        rust_name: name.clone(),
        lisp_name: lisp_name.unwrap_or_else(|| snake_to_kebab(&name)),
        symbol: name.clone(),
        params: fn_params(&f.sig, None)?,
        result: classify_result(ok_ty.as_ref(), false)?,
        error: err,
        call: CallKind::Free(f.sig.ident.clone()),
    };
    let shim = gen_fn(&exported)?;
    let meta = gen_export_const(&exported, &name);
    Ok(quote! {
        #shim
        #meta
    })
}

fn export_impl(mut i: ItemImpl) -> Result<TokenStream2, Error> {
    let Type::Path(self_path) = &*i.self_ty else {
        return Err(Error::new(
            i.self_ty.span(),
            "rulisp: exported impl must be on a plain type",
        ));
    };
    let self_ty = self_path.path.clone();
    let ty_ident = self_ty
        .segments
        .last()
        .ok_or_else(|| Error::new(self_ty.span(), "rulisp: bad impl type"))?
        .ident
        .unraw()
        .to_string();
    let snake = camel_to_snake(&ty_ident);
    let kebab = snake_to_kebab(&snake);

    let mut extra = TokenStream2::new();
    let mut metas = TokenStream2::new();

    for item in &mut i.items {
        let ImplItem::Fn(m) = item else { continue };
        // detect + strip #[rulisp(constructor)], #[rulisp(name = "…")] and both
        let mut is_ctor = false;
        let mut name: Option<String> = None;
        let mut attr_err: Option<Error> = None;
        m.attrs.retain(|a| {
            if !a.path().is_ident("rulisp") {
                return true;
            }
            let mut empty = true;
            let r = a.parse_nested_meta(|meta| {
                empty = false;
                if meta.path.is_ident("constructor") {
                    is_ctor = true;
                    Ok(())
                } else if meta.path.is_ident("name") {
                    parse_name(&meta, &mut name)
                } else {
                    Err(meta.error(
                        "rulisp: unknown attribute key — expected `constructor`, \
                         `name = \"…\"` or both",
                    ))
                }
            });
            if let Err(e) = r {
                attr_err.get_or_insert(e);
            } else if empty {
                attr_err.get_or_insert(Error::new(
                    a.span(),
                    "rulisp: empty attribute — expected `constructor`, \
                     `name = \"…\"` or both",
                ));
            }
            false // strip
        });
        if let Some(e) = attr_err {
            return Err(e);
        }

        let method = m.sig.ident.clone();
        let mname = method.unraw().to_string();
        // A constructor's shim calls `<Type>::method(args)` — there is no
        // receiver to pass, so `&self` here would silently drop it and hand
        // the author a raw E0061 from inside generated code.
        if is_ctor && m.sig.receiver().is_some() {
            return Err(Error::new(
                m.sig.span(),
                "rulisp: a constructor cannot take &self — take the producing \
                 handle as an ordinary parameter instead, e.g. \
                 `fn start(client: &Client, url: &str) -> Result<Req, Error>`",
            ));
        }
        let (ok_ty, err) = split_result(&m.sig.output);
        let exported = ExportedFn {
            doc: doc_of(&m.attrs),
            rust_name: format!("{ty_ident}::{mname}"),
            lisp_name: if let Some(name) = name {
                // two constructors on one type both derive make-<type>, and
                // duplicate lisp names are a load-time error — the explicit
                // name is what makes a second constructor expressible
                name
            } else if is_ctor {
                format!("make-{kebab}")
            } else {
                format!("{}-{}", kebab, snake_to_kebab(&mname))
            },
            symbol: format!("{snake}_{mname}"),
            params: fn_params(&m.sig, Some(&self_ty))?,
            result: classify_result(ok_ty.as_ref(), is_ctor)?,
            error: err,
            call: if is_ctor {
                CallKind::Ctor {
                    self_ty: self_ty.clone(),
                    method,
                }
            } else {
                CallKind::Method { self_ty: self_ty.clone(), method }
            },
        };
        extra.extend(gen_fn(&exported)?);
        metas.extend(gen_export_const(&exported, &mname));
    }

    Ok(quote! {
        #i
        impl #self_ty { #metas }
        #extra
    })
}

// ---------------------------------------------------------------------------
// rulisp::module! { name: "...", handles: [...], fns: [...] }
// ---------------------------------------------------------------------------

struct ModuleInput {
    name: LitStr,
    handles: Vec<Path>,
    fns: Vec<Path>,
    on_dump: Option<Ident>,
}

impl Parse for ModuleInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut name = None;
        let mut handles = None;
        let mut fns = None;
        let mut on_dump = None;
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![:]>()?;
            match key.to_string().as_str() {
                "name" => name = Some(input.parse::<LitStr>()?),
                "handles" => {
                    let content;
                    syn::bracketed!(content in input);
                    handles = Some(
                        Punctuated::<Path, Token![,]>::parse_terminated(&content)?
                            .into_iter()
                            .collect(),
                    );
                }
                "fns" => {
                    let content;
                    syn::bracketed!(content in input);
                    fns = Some(
                        Punctuated::<Path, Token![,]>::parse_terminated(&content)?
                            .into_iter()
                            .collect(),
                    );
                }
                "on_dump" => on_dump = Some(input.parse::<Ident>()?),
                other => {
                    return Err(Error::new(
                        key.span(),
                        format!(
                            "rulisp: unknown module! key `{other}` (expected name/handles/fns/on_dump)"
                        ),
                    ))
                }
            }
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(ModuleInput {
            name: name.ok_or_else(|| input.error("rulisp: module! needs name:"))?,
            handles: handles.ok_or_else(|| input.error("rulisp: module! needs handles: []"))?,
            fns: fns.ok_or_else(|| input.error("rulisp: module! needs fns: []"))?,
            on_dump,
        })
    }
}

/// `fns:` entries are const paths: `greet` → `__RULISP_META_GREET`,
/// `WordBag::new` → `WordBag::__RULISP_META_NEW`. A typo is a compile error
/// (unresolved const) — the registry is explicit by design.
fn meta_path(p: &Path) -> Result<TokenStream2, Error> {
    let segs: Vec<&Ident> = p.segments.iter().map(|s| &s.ident).collect();
    match segs.as_slice() {
        [f] => {
            let c = meta_const_ident(&f.unraw().to_string());
            Ok(quote! { #c })
        }
        [ty, m] => {
            let c = meta_const_ident(&m.unraw().to_string());
            Ok(quote! { #ty::#c })
        }
        _ => Err(Error::new(
            p.span(),
            "rulisp: fns entries are `fn_name` or `Type::method`",
        )),
    }
}

/// Declare the crate's export registry and emit the manifest, the ABI
/// entry points and the per-crate allocator. Exactly one per cdylib.
///
/// ```ignore
/// rulisp::module! {
///     name: "wordbag",                 // must equal the cargo package name
///     handles: [WordBag],              // every #[rulisp::handle] type
///     fns: [greet, WordBag::new, WordBag::add],   // every export, in manifest order
///     on_dump: shutdown_all,           // optional: a zero-arg export run before an image dump
/// }
/// ```
///
/// The registry is explicit by design: a function missing from `fns` is
/// not in the library (its signature is checked all the same), and a typo there is a compile error (unresolved
/// constant). `on_dump` must name a zero-argument fn that also appears
/// in `fns`; the loader calls it before `save-lisp-and-die` so a crate
/// that owns threads can quiesce them (BOUNDARY.md §10).
#[proc_macro]
pub fn module(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ModuleInput);
    let name = input.name.value();
    let pkg = crate_name();
    if name != pkg {
        return Error::new(
            input.name.span(),
            format!("rulisp: module! name {name:?} must equal the cargo package name {pkg:?}"),
        )
        .to_compile_error()
        .into();
    }
    let prefix = crate_prefix();

    // BOUNDARY §10: the on-dump export must be a zero-arg free fn declared
    // in fns (the loader independently validates params/result from the
    // manifest). A const assertion on the export's own metadata rejects
    // parameters here, in rulisp's words: a fn-pointer coercion did the
    // same with a bare E0308, and on MSRV 1.78
    // #[diagnostic::on_unimplemented] is not used for an arity mismatch.
    // A non-unit result is still left to the loader, as in 0.7: refusing
    // it here would stop a crate that compiled from compiling.
    let (on_dump_meta, on_dump_guard) = match &input.on_dump {
        Some(f) => {
            let sym = f.unraw().to_string();
            if !input.fns.iter().any(|p| p.is_ident(f)) {
                return Error::new(
                    f.span(),
                    "rulisp: on_dump must name a free fn that also appears in fns: [...]",
                )
                .to_compile_error()
                .into();
            }
            (
                quote! { ::core::option::Option::Some(#sym) },
                {
                    let meta = meta_const_ident(&sym);
                    quote! {
                        const _: () = ::core::assert!(
                            #meta.meta().params.len() == 0,
                            "rulisp: on_dump must name a fn with no parameters (BOUNDARY §10) \
                             — a hook that needs a server reaches it through a registry of \
                             live handles, as examples/fetch and examples/httpd do"
                        );
                    }
                },
            )
        }
        None => (quote! { ::core::option::Option::None }, quote! {}),
    };

    // BOUNDARY §5: the manifest calls a handle type by its bare name, so the
    // types are compared here. `__RulispListed` implements `Lists<H>` for
    // the listed types, and what is written outside this fn cannot name it.
    // Errors point at the entry, but the tokens keep this macro's edition:
    // `::rulisp` does not resolve in a 2015 crate's own.
    let id = crate_id();
    let at = |p: &Path| proc_macro2::Span::call_site().located_at(p.span());
    let handle_impls = input.handles.iter().map(|h| {
        quote_spanned! {at(h)=> impl ::rulisp::runtime::Lists<#h> for __RulispListed {} }
    });
    let handle_metas = input.handles.iter().map(|h| {
        quote_spanned! {at(h)=>
            &::rulisp::runtime::listed_handle::<#h>(
                ::rulisp::runtime::own_export(<#h>::__RULISP_HANDLE_META, #id))
        }
    });
    let fn_metas = input.fns.iter().map(|p| -> Result<TokenStream2, Error> {
        let meta = meta_path(p)?;
        // a `let`, so that the list is known before the bound on it is
        // checked: rustc names the missing type then
        Ok(quote_spanned! {at(p)=> &{
            let __e = ::rulisp::runtime::own_export(#meta, #id);
            ::rulisp::runtime::listed_fn::<__RulispListed, _>(__e)
        }})
    });
    let fn_metas: Vec<TokenStream2> = match fn_metas.collect() {
        Ok(v) => v,
        Err(e) => return e.to_compile_error().into(),
    };

    let abi_ident = format_ident!("{}abi_version", prefix);
    let manifest_ident = format_ident!("{}manifest", prefix);
    let last_error_ident = format_ident!("{}last_error", prefix);
    let dealloc_ident = format_ident!("{}dealloc", prefix);

    quote! {
        #[doc(hidden)]
        pub fn __rulisp_manifest_str() -> &'static str {
            struct __RulispListed;
            #(#handle_impls)*
            const HANDLES: &[&::rulisp::runtime::HandleMeta] = &[#(#handle_metas),*];
            const FNS: &[&::rulisp::runtime::FnMeta] = &[#(#fn_metas),*];
            static MANIFEST: ::std::sync::OnceLock<String> = ::std::sync::OnceLock::new();
            MANIFEST.get_or_init(|| {
                ::rulisp::runtime::render_manifest(
                    #name,
                    ::core::env!("CARGO_PKG_VERSION"),
                    #prefix,
                    #on_dump_meta,
                    HANDLES,
                    FNS,
                )
            })
        }

        #on_dump_guard

        #[no_mangle]
        pub extern "C" fn #abi_ident() -> u32 {
            ::rulisp::runtime::ABI_VERSION
        }

        /// Static after first assembly: permanent borrow, caller never frees.
        #[no_mangle]
        pub unsafe extern "C" fn #manifest_ident(len: *mut usize) -> *const u8 {
            let s = __rulisp_manifest_str();
            // SAFETY: the shim's caller passes `len` valid for one write.
            unsafe { *len = s.len() };
            s.as_ptr()
        }

        #[no_mangle]
        pub unsafe extern "C" fn #last_error_ident(
            type_ptr: *mut *const u8,
            type_len: *mut usize,
            msg_ptr: *mut *const u8,
            msg_len: *mut usize,
        ) {
            // SAFETY: the four out-pointers are this shim's own parameters,
            // passed on unchanged; its caller owes `read_last_error`'s
            // contract.
            unsafe { ::rulisp::runtime::read_last_error(type_ptr, type_len, msg_ptr, msg_len) }
        }

        #[no_mangle]
        pub unsafe extern "C" fn #dealloc_ident(ptr: *mut u8, size: usize, align: usize) {
            // SAFETY: passed on unchanged; the shim's caller hands back the
            // `(ptr, size, align)` of one buffer this library gave it, once
            // (BOUNDARY.md §4).
            unsafe { ::rulisp::runtime::dealloc(ptr, size, align) }
        }
    }
    .into()
}
