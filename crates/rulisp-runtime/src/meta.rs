//! Export metadata + manifest rendering.
//!
//! `#[rulisp::export]` / `#[rulisp::handle]` emit const metadata; `module!`
//! collects it and lazily renders the s-expression manifest. The renderer's
//! formatting is pinned by the golden snapshot (tests/golden/, byte-identity
//! gate — DESIGN.md §8 M3): do not change it without bumping the golden.

use std::marker::PhantomData;

/// A parameter (or callback-parameter) type token.
#[derive(Clone, Copy)]
pub enum ParamTy {
    /// A lisp type token like ":i64" (includes the colon).
    Scalar(&'static str),
    Str,
    Bytes,
    /// Rust name of a `#[rulisp::handle]` type.
    Handle(&'static str),
    Callback {
        params: &'static [ParamTy],
        /// result token, always ":unit"
        result: &'static str,
    },
    /// Registered callback — storable, cloneable, any-thread.
    StoredCallback {
        params: &'static [ParamTy],
        result: &'static str,
    },
    /// `Option<inner>` — inner is Scalar/Str/Bytes.
    Option(&'static ParamTy),
    /// `&[scalar]` — the token is the element's, e.g. ":i64".
    Vec(&'static str),
}

#[derive(Clone, Copy)]
pub enum ResultTy {
    Unit,
    Scalar(&'static str),
    Str,
    Bytes,
    Handle(&'static str),
    /// `Option<inner>` — inner is Scalar/Str/Bytes.
    Option(&'static ResultTy),
    /// `Vec<scalar>` — the token is the element's.
    Vec(&'static str),
}

pub struct ParamMeta {
    pub name: &'static str,
    pub ty: ParamTy,
}

pub struct FnMeta {
    /// The item's `///` doc comment, normalized (0.5, manifest `:doc`).
    pub doc: Option<&'static str>,
    /// "add" or "WordBag::new"
    pub rust_name: &'static str,
    /// "make-word-bag"
    pub lisp_name: &'static str,
    /// unprefixed C symbol, e.g. "word_bag_new"
    pub symbol: &'static str,
    pub params: &'static [ParamMeta],
    pub result: ResultTy,
    /// error type name ("Error", "ParseError") or None for infallible
    pub error: Option<&'static str>,
}

pub struct HandleMeta {
    /// The struct's `///` doc comment, normalized (0.5, manifest `:doc`).
    pub doc: Option<&'static str>,
    pub rust_name: &'static str,
    pub lisp_name: &'static str,
    /// unprefixed free symbol, e.g. "word_bag_free"
    pub free_symbol: &'static str,
}

/// Rust target triple of this build, for the manifest `:target` key.
#[cfg(all(target_arch = "x86_64", target_os = "linux", target_env = "gnu"))]
pub const TARGET: &str = "x86_64-unknown-linux-gnu";
#[cfg(all(target_arch = "x86_64", target_os = "linux", target_env = "musl"))]
pub const TARGET: &str = "x86_64-unknown-linux-musl";
#[cfg(all(target_arch = "aarch64", target_os = "linux", target_env = "gnu"))]
pub const TARGET: &str = "aarch64-unknown-linux-gnu";
#[cfg(all(target_arch = "x86_64", target_os = "macos"))]
pub const TARGET: &str = "x86_64-apple-darwin";
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
pub const TARGET: &str = "aarch64-apple-darwin";
#[cfg(all(target_arch = "x86_64", target_os = "windows", target_env = "msvc"))]
pub const TARGET: &str = "x86_64-pc-windows-msvc";
#[cfg(all(target_arch = "x86_64", target_os = "windows", target_env = "gnu"))]
pub const TARGET: &str = "x86_64-pc-windows-gnu";
#[cfg(all(target_arch = "aarch64", target_os = "windows"))]
pub const TARGET: &str = "aarch64-pc-windows-msvc";
#[cfg(not(any(
    all(target_arch = "x86_64", target_os = "linux", target_env = "gnu"),
    all(target_arch = "x86_64", target_os = "linux", target_env = "musl"),
    all(target_arch = "aarch64", target_os = "linux", target_env = "gnu"),
    all(target_arch = "x86_64", target_os = "macos"),
    all(target_arch = "aarch64", target_os = "macos"),
    all(target_arch = "x86_64", target_os = "windows", target_env = "msvc"),
    all(target_arch = "x86_64", target_os = "windows", target_env = "gnu"),
    all(target_arch = "aarch64", target_os = "windows"),
)))]
pub const TARGET: &str = "unknown";

fn render_ty(ty: &ParamTy, out: &mut String) {
    match ty {
        ParamTy::Scalar(tok) => out.push_str(tok),
        ParamTy::Str => out.push_str(":string"),
        ParamTy::Bytes => out.push_str(":bytes"),
        ParamTy::Handle(n) => {
            out.push_str("(:handle \"");
            out.push_str(n);
            out.push_str("\")");
        }
        ParamTy::Callback { params, result } => {
            out.push_str("(:callback :params (");
            for (i, p) in params.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                render_ty(p, out);
            }
            out.push_str(") :result ");
            out.push_str(result);
            out.push(')');
        }
        ParamTy::Option(inner) => {
            out.push_str("(:option ");
            render_ty(inner, out);
            out.push(')');
        }
        ParamTy::Vec(tok) => {
            out.push_str("(:vec ");
            out.push_str(tok);
            out.push(')');
        }
        ParamTy::StoredCallback { params, result } => {
            out.push_str("(:stored-callback :params (");
            for (i, p) in params.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                render_ty(p, out);
            }
            out.push_str(") :result ");
            out.push_str(result);
            out.push(')');
        }
    }
}

fn render_param(p: &ParamMeta, out: &mut String) {
    out.push_str("(:name \"");
    out.push_str(p.name);
    out.push_str("\" :type ");
    render_ty(&p.ty, out);
    out.push(')');
}

fn render_result(r: &ResultTy, out: &mut String) {
    match r {
        ResultTy::Unit => out.push_str(":unit"),
        ResultTy::Scalar(tok) => out.push_str(tok),
        ResultTy::Str => out.push_str(":string"),
        ResultTy::Bytes => out.push_str(":bytes"),
        ResultTy::Handle(n) => {
            out.push_str("(:handle \"");
            out.push_str(n);
            out.push_str("\")");
        }
        ResultTy::Option(inner) => {
            out.push_str("(:option ");
            render_result(inner, out);
            out.push(')');
        }
        ResultTy::Vec(tok) => {
            out.push_str("(:vec ");
            out.push_str(tok);
            out.push(')');
        }
    }
}

fn render_error(e: &Option<&'static str>, out: &mut String) {
    match e {
        None => out.push_str("nil"),
        Some(name) => {
            out.push('"');
            out.push_str(name);
            out.push('"');
        }
    }
}

/// Renders one fn entry with a 2-space base indent (no trailing newline).
/// Width-driven layout, pinned by the golden snapshot: everything after the
/// name line goes on one line when it fits in `WIDTH` columns; otherwise
/// `:result`/`:error` drop to their own line; if the params list alone still
/// overflows, params break one per line.
/// A manifest string literal: only `\\` and `"` need escaping for the
/// loader's reader (newlines stay literal — the hardened reader accepts
/// them inside a string, and `#.` inside a string is just text).
fn push_escaped(text: &str, out: &mut String) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn render_fn(f: &FnMeta, out: &mut String) {
    const WIDTH: usize = 100;

    out.push_str("(:fn :rust-name \"");
    out.push_str(f.rust_name);
    out.push_str("\" :lisp-name \"");
    out.push_str(f.lisp_name);
    out.push_str("\" :symbol \"");
    out.push_str(f.symbol);
    out.push_str("\"\n");

    let params: Vec<String> = f
        .params
        .iter()
        .map(|p| {
            let mut s = String::new();
            render_param(p, &mut s);
            s
        })
        .collect();
    let params_inline = params.join(" ");

    let mut tail = String::from(":result ");
    render_result(&f.result, &mut tail);
    tail.push_str(" :error ");
    render_error(&f.error, &mut tail);
    // 0.5: the doc comment rides on its own line so the width rules above
    // stay exactly what the golden froze
    if let Some(doc) = f.doc {
        tail.push_str("\n   :doc ");
        push_escaped(doc, &mut tail);
    }
    tail.push(')');

    let one_line = format!("   :params ({params_inline}) {tail}");
    if one_line.len() <= WIDTH {
        out.push_str(&one_line);
        return;
    }
    let params_line = format!("   :params ({params_inline})");
    if params_line.len() <= WIDTH {
        out.push_str(&params_line);
    } else {
        out.push_str("   :params (");
        for (i, p) in params.iter().enumerate() {
            if i > 0 {
                out.push_str("\n            ");
            }
            out.push_str(p);
        }
        out.push(')');
    }
    out.push_str("\n   ");
    out.push_str(&tail);
}

/// Assemble the complete manifest string. Formatting is byte-pinned by the
/// golden snapshot.
pub fn render_manifest(
    crate_name: &str,
    crate_version: &str,
    prefix: &str,
    on_dump: Option<&str>,
    handles: &[&HandleMeta],
    fns: &[&FnMeta],
) -> String {
    let mut out = String::with_capacity(4096);
    out.push_str("(:rulisp-manifest\n :schema 1\n :abi ");
    out.push_str(&crate::ABI_VERSION.to_string());
    out.push_str("\n :crate \"");
    out.push_str(crate_name);
    out.push_str("\"\n :crate-version \"");
    out.push_str(crate_version);
    // enhancement key (docs/stability.md §7): pre-0.5 loaders ignore it
    out.push_str("\"\n :rulisp-version \"");
    out.push_str(crate::RULISP_VERSION);
    out.push_str("\"\n :target \"");
    out.push_str(TARGET);
    out.push_str("\"\n :prefix \"");
    out.push_str(prefix);
    out.push('"');
    // wire-additive since 0.4 (BOUNDARY §10): pre-0.4 loaders ignore it
    if let Some(sym) = on_dump {
        out.push_str("\n :on-dump \"");
        out.push_str(sym);
        out.push('"');
    }
    out.push_str("\n :errors (");
    let mut seen: Vec<&str> = Vec::new();
    for f in fns {
        if let Some(e) = f.error {
            if e != "Error" && !seen.contains(&e) {
                seen.push(e);
            }
        }
    }
    for (i, e) in seen.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push('"');
        out.push_str(e);
        out.push('"');
    }
    out.push_str(")\n :handles\n (");
    for (i, h) in handles.iter().enumerate() {
        if i > 0 {
            out.push_str("\n  ");
        }
        out.push_str("(:handle :rust-name \"");
        out.push_str(h.rust_name);
        out.push_str("\" :lisp-name \"");
        out.push_str(h.lisp_name);
        out.push_str("\" :free \"");
        out.push_str(h.free_symbol);
        out.push('"');
        if let Some(doc) = h.doc {
            out.push_str("\n   :doc ");
            push_escaped(doc, &mut out);
        }
        out.push(')');
    }
    out.push_str(")\n :functions\n (");
    for (i, f) in fns.iter().enumerate() {
        if i > 0 {
            out.push_str("\n  ");
        }
        render_fn(f, &mut out);
    }
    out.push_str("))\n");
    out
}

// ---------------------------------------------------------------------------
// Handle types told apart by type (BOUNDARY.md §5)
// ---------------------------------------------------------------------------

/// What `#[rulisp::handle]` and `#[rulisp::export]` emit: the metadata with
/// what its strings cannot say. `H` is the handle type described, or for a fn
/// the handle types its signature names, as a list: `(A, (B, ()))`. The
/// loader knows a type by its name alone, so `module!` compares the types.
#[doc(hidden)]
pub struct Export<M, H> {
    meta: M,
    crate_id: u64,
    handles: PhantomData<fn() -> H>,
}

impl<M, H> Export<M, H> {
    /// # Safety
    /// In the crate that `crate_id` stands for, `meta`'s symbol must be a
    /// shim with the signature `meta` describes, or for a handle the free
    /// shim of `H`. `H` must be as the type says, and `meta` must call each
    /// of those types by its `RUST_NAME`.
    pub const unsafe fn new(meta: M, crate_id: u64) -> Self {
        Export { meta, crate_id, handles: PhantomData }
    }

    pub const fn meta(&self) -> &M {
        &self.meta
    }
}

/// `module!` implements this for a type of its own, once for each `H` in
/// `handles:`.
#[doc(hidden)]
pub trait Lists<H> {}

/// No handle type, listed by all: with `handles: []` there would be no
/// `Lists` impl at all, and rustc would then take every signature's list for
/// `()` and report mismatched types instead of the unlisted one.
#[doc(hidden)]
pub enum NoHandle {}
impl<L> Lists<NoHandle> for L {}

/// `Lists` for every type of an [`Export`]'s list.
#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "rulisp: this export's signature uses a handle type that module!'s `handles: [...]` does not list",
    label = "of its handle types `{Hs}`, the missing one is named in `Lists<...>` below",
    note = "every handle type in a signature must be a #[rulisp::handle] type of this crate listed in `handles:`; a type of the same name from another crate or module is another type (BOUNDARY.md §5)"
)]
pub trait ListsAll<Hs> {}
impl<L> ListsAll<()> for L {}
impl<L: Lists<H> + ListsAll<Hs>, H, Hs> ListsAll<(H, Hs)> for L {}

/// The first half of `module!`'s check of an entry: this crate exported it.
/// By value to the end, so that the id does not reach the library.
#[doc(hidden)]
pub const fn own_export<M, H>(e: Export<M, H>, crate_id: u64) -> Export<M, H> {
    assert!(
        e.crate_id == crate_id,
        "rulisp: module! lists an export of another crate — only this crate's own \
         #[rulisp::handle] types and #[rulisp::export] fns can be listed (BOUNDARY.md §5)"
    );
    e
}

/// The second half for a `handles:` entry: it describes `H`.
#[doc(hidden)]
pub const fn listed_handle<H>(e: Export<HandleMeta, H>) -> HandleMeta {
    e.meta
}

/// The second half for a `fns:` entry: `L` lists every handle type in it.
#[doc(hidden)]
pub const fn listed_fn<L: ListsAll<Hs>, Hs>(e: Export<FnMeta, Hs>) -> FnMeta {
    e.meta
}
