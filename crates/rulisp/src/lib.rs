//! User-facing crate for rulisp glue crates.
//!
//! Write plain Rust, annotate it with `#[rulisp::handle]` / `#[rulisp::export]`,
//! list the exports in `rulisp::module!`, build a cdylib — then load it from
//! Common Lisp with `(rulisp:use-crate #p"...")`.
//!
//! ```
//! use rulisp::prelude::*;
//! use std::sync::Mutex;
//!
//! /// An opaque object Lisp holds by handle; freed by `rulisp:free` or the GC.
//! #[rulisp::handle]
//! pub struct WordBag { words: Mutex<Vec<String>> }
//!
//! #[rulisp::export]
//! impl WordBag {
//!     #[rulisp(constructor)]                 // -> (wordbag:make-word-bag)
//!     pub fn new() -> WordBag { WordBag { words: Mutex::new(Vec::new()) } }
//!
//!     /// Rejects the empty word — an `Err` becomes a Lisp condition.
//!     pub fn add(&self, word: &str) -> Result<(), Error> {
//!         if word.is_empty() { return Err(Error::msg("empty word not allowed")); }
//!         self.words.lock().unwrap().push(word.to_owned());
//!         Ok(())
//!     }
//!
//!     pub fn len(&self) -> u64 { self.words.lock().unwrap().len() as u64 }
//! }
//!
//! #[rulisp::export]
//! pub fn greet(name: &str) -> String { format!("Hello, {name}!") }
//! # fn main() {}
//! ```
//!
//! The last piece, `rulisp::module!`, lists the exports and must live in
//! the cdylib crate (its `name:` is checked against the package name):
//!
//! ```ignore
//! rulisp::module! {
//!     name: "wordbag",
//!     handles: [WordBag],
//!     fns: [greet, WordBag::new, WordBag::add, WordBag::len],
//! }
//! ```
//!
//! What crosses the boundary, how errors and panics map to conditions, and
//! what is undefined, is the contract in `BOUNDARY.md`; the attribute
//! grammar and the type vocabulary are on [`export`], [`handle`] and
//! [`module`].
#![warn(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use rulisp_macros::{export, handle, module};
pub use rulisp_runtime as runtime;

pub mod inbox;
pub use inbox::{Closed, Inbox, SendError};

use std::marker::PhantomData;

/// Everything a glue crate normally needs: the three macros, [`Error`],
/// [`Callback`] and [`StoredCallback`].
pub mod prelude {
    pub use crate::{export, handle, module, Callback, Error, StoredCallback};
}

/// Generic string error for glue code that doesn't define its own error type.
/// Crosses the boundary as last-error type `"Error"`.
#[derive(Debug)]
pub struct Error(String);

impl Error {
    /// An error carrying just a message; on the Lisp side it signals
    /// `rulisp:rust-error` with that message.
    pub fn msg(m: impl Into<String>) -> Self {
        Error(m.into())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// A Lisp callback signaled a condition; it is stashed on the CL side and
/// will be re-signaled there. Propagate with `?` — Rust destructors run
/// normally on the way out, and the shim reports `STATUS_CB_ERR`.
#[derive(Debug)]
pub struct CallbackError;

impl std::fmt::Display for CallbackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Lisp callback signaled a condition")
    }
}

impl std::error::Error for CallbackError {}

impl From<CallbackError> for Error {
    fn from(_: CallbackError) -> Self {
        Error::msg("Lisp callback signaled a condition")
    }
}

/// Implemented by `#[rulisp::handle]` types. The loader knows a handle type by its `RUST_NAME`, so
/// `module!` accepts only the types it lists: a hand-written impl does not make a handle (BOUNDARY.md §5).
/// Carries the names the macros and the manifest agree on; makes `&T` parameters type-check as handles.
pub trait HandleType: Send + Sync + 'static {
    /// The Rust type name as it appears in the manifest (`"WordBag"`).
    const RUST_NAME: &'static str;
    /// The Lisp class name the loader generates (`"word-bag"`).
    const LISP_NAME: &'static str;
}

/// Relates a callback's DECLARED argument tuple (the `A` in `Callback<A, ()>`,
/// whose reference lifetimes are the caller's and irrelevant) to the tuple
/// actually passed at a call site (which may borrow locals). Encodes the
/// arguments onto the C trampoline. 1-tuples only — extend by adding impls.
pub trait CbArgsFor<Decl> {
    /// # Safety
    /// `fnptr` must be the trampoline pointer matching this tuple's shape.
    unsafe fn invoke(fnptr: *const (), userdata: u64, args: Self) -> i32;
}

impl<'call, 'decl> CbArgsFor<(&'decl str,)> for (&'call str,) {
    unsafe fn invoke(fnptr: *const (), userdata: u64, args: Self) -> i32 {
        // SAFETY: by this fn's contract `fnptr` is the trampoline for a
        // one-string callback, and this is that trampoline's C signature (the
        // leading u64, then pointer and length). A data pointer and a fn
        // pointer have the same size on every target rulisp builds for;
        // `transmute` does not compile otherwise.
        let f: unsafe extern "C" fn(u64, *const u8, usize) -> i32 =
            unsafe { std::mem::transmute(fnptr) };
        // SAFETY: `f` is called with the signature it was defined with. The
        // pointer and length are those of a live `&str`, and the trampoline
        // copies the bytes into a Lisp string before it returns.
        unsafe { f(userdata, args.0.as_ptr(), args.0.len()) }
    }
}

macro_rules! impl_cb_args_scalar {
    ($($t:ty),*) => {$(
        impl CbArgsFor<($t,)> for ($t,) {
            unsafe fn invoke(fnptr: *const (), userdata: u64, args: Self) -> i32 {
                // SAFETY: by this fn's contract `fnptr` is the trampoline for
                // a callback taking one `$t`, which crosses the C ABI as
                // itself. Pointer sizes: as in the `&str` impl above.
                let f: unsafe extern "C" fn(u64, $t) -> i32 =
                    unsafe { std::mem::transmute(fnptr) };
                // SAFETY: `f` is called with the signature it was defined
                // with; the argument is passed by value.
                unsafe { f(userdata, args.0) }
            }
        }
    )*};
}

impl_cb_args_scalar!(i8, i16, i32, i64, u16, u32, u64, f32, f64);

impl CbArgsFor<(bool,)> for (bool,) {
    unsafe fn invoke(fnptr: *const (), userdata: u64, args: Self) -> i32 {
        // SAFETY: by this fn's contract `fnptr` is the trampoline for a
        // one-bool callback; a bool crosses the C ABI as a u8, which the
        // trampoline reads as true when non-zero. Pointer sizes: as in the
        // `&str` impl above.
        let f: unsafe extern "C" fn(u64, u8) -> i32 =
            unsafe { std::mem::transmute(fnptr) };
        // SAFETY: `f` is called with the signature it was defined with; `bool
        // as u8` is 0 or 1.
        unsafe { f(userdata, args.0 as u8) }
    }
}

impl CbArgsFor<(u8,)> for (u8,) {
    unsafe fn invoke(fnptr: *const (), userdata: u64, args: Self) -> i32 {
        // SAFETY: by this fn's contract `fnptr` is the trampoline for a
        // one-u8 callback, which takes the u8 as itself. Pointer sizes: as in
        // the `&str` impl above.
        let f: unsafe extern "C" fn(u64, u8) -> i32 =
            unsafe { std::mem::transmute(fnptr) };
        // SAFETY: `f` is called with the signature it was defined with; the
        // argument is passed by value.
        unsafe { f(userdata, args.0) }
    }
}

/// A borrowed Lisp callback (DESIGN.md §4.7): synchronous, same-thread,
/// valid only for the duration of the export call — `!Send`/`!Sync` via the
/// raw-pointer marker and pinned by the `'a` lifetime the shim supplies, so
/// storing or moving it to a thread is a compile error.
pub struct Callback<'a, A, R> {
    fnptr: *const (),
    userdata: u64,
    _marker: PhantomData<(*mut (), &'a (), fn(A) -> R)>,
}

/// A REGISTERED Lisp callback: unlike [`Callback`], this one may be
/// stored, cloned and invoked later from any thread — it is two plain
/// numbers (the per-shape trampoline pointer and a registry id minted by
/// `rulisp:callback` on the Lisp side — the trampoline's leading `u64`).
///
/// Lifetime contract: the Lisp `callback-token` keeps the closure
/// registered. Once the token is unregistered or garbage-collected,
/// invoking here fails SAFELY — `Err(CallbackError)` plus a Lisp-side
/// warning — never undefined behavior. Conditions signaled inside the
/// closure are warned and reported as `Err(CallbackError)`; they do not
/// unwind into Rust.
#[derive(Clone, Copy)]
pub struct StoredCallback<A, R = ()> {
    fnptr: usize,
    id: u64,
    _marker: PhantomData<fn(A) -> R>,
}

impl<A> StoredCallback<A, ()> {
    /// Used by generated shims only — the macro guarantees `fnptr` matches
    /// the declared shape `A`.
    #[doc(hidden)]
    pub unsafe fn from_raw(fnptr: usize, id: u64) -> Self {
        StoredCallback {
            fnptr,
            id,
            _marker: PhantomData,
        }
    }

    /// Invoke the registered Lisp closure, from any thread. `Err` means the
    /// closure signaled (the condition was warned about on the Lisp side)
    /// or its token has been unregistered or garbage-collected — a dead
    /// token fails safely, it never dangles.
    pub fn call<Args: CbArgsFor<A>>(&self, args: Args) -> Result<(), CallbackError> {
        // SAFETY: `fnptr` reached `from_raw` from a generated shim's
        // parameter, typed there as the stored trampoline for the declared
        // shape `A`, and every `CbArgsFor<A>` impl in this crate transmutes
        // it back to that signature. The trampoline is a Lisp callback
        // defined once per shape and never removed, so the pointer outlives
        // the token: the trampoline looks `id` up and answers a non-zero
        // status for a dead one. On a thread the Lisp did not create this
        // relies on the host adopting foreign threads: SBCL and CCL do, ECL
        // does not (BOUNDARY.md §7).
        let status =
            unsafe { CbArgsFor::invoke(self.fnptr as *const (), self.id, args) };
        if status == 0 {
            Ok(())
        } else {
            Err(CallbackError)
        }
    }
}

impl<'a, A> Callback<'a, A, ()> {
    /// Used by generated shims only — the macro guarantees `fnptr` matches
    /// the declared shape `A`. The frame pins `'a` to the shim invocation,
    /// so the callback cannot be given a caller-chosen lifetime.
    #[doc(hidden)]
    pub unsafe fn from_raw(
        _frame: &'a runtime::ShimFrame,
        fnptr: *const (),
        userdata: u64,
    ) -> Self {
        Callback {
            fnptr,
            userdata,
            _marker: PhantomData,
        }
    }

    /// Invoke the Lisp closure. `Err(CallbackError)` means the closure
    /// signaled: the condition is stashed on the CL side — propagate with
    /// `?` and let the shim turn it into `STATUS_CB_ERR`.
    pub fn call<Args: CbArgsFor<A>>(&self, args: Args) -> Result<(), CallbackError> {
        // SAFETY: the pointer's shape is guaranteed as in
        // `StoredCallback::call`. The borrowed trampoline calls the closure
        // the Lisp wrapper bound for the export call in progress: `'a` is
        // pinned to that call's `ShimFrame` and this type is neither `Send`
        // nor `Sync`, so this runs on the calling thread before the export
        // returns.
        let status = unsafe { CbArgsFor::invoke(self.fnptr, self.userdata, args) };
        if status == 0 {
            Ok(())
        } else {
            runtime::set_callback_tunnel();
            Err(CallbackError)
        }
    }
}
