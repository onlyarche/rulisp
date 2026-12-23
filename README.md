# rulisp

**Write Rust, call it from Common Lisp.** rulisp is the missing
PyO3/rustler-style bridge for CL: annotate plain Rust with a couple of
macros, build a cdylib, and load it from the REPL as an idiomatic Lisp
package — CLOS handles, typed conditions, GC finalizers, restarts, and
live reload included.

```rust
use rulisp::prelude::*;
use std::sync::Mutex;

#[rulisp::handle]
pub struct WordBag { words: Mutex<Vec<String>> }

#[rulisp::export]
impl WordBag {
    #[rulisp(constructor)]
    pub fn new() -> WordBag { WordBag { words: Mutex::new(Vec::new()) } }

    pub fn add(&self, word: &str) -> Result<(), Error> {
        if word.is_empty() { return Err(Error::msg("empty word not allowed")); }
        self.words.lock().unwrap().push(word.to_owned());
        Ok(())
    }

    pub fn len(&self) -> u64 { self.words.lock().unwrap().len() as u64 }
}

#[rulisp::export]
pub fn greet(name: &str) -> String { format!("Hello, {name}!") }

rulisp::module! {
    name: "wordbag",
    handles: [WordBag],
    fns: [greet, WordBag::new, WordBag::add, WordBag::len],
}
```

```lisp
CL-USER> (ql:quickload :rulisp)
CL-USER> (rulisp:use-crate #p"~/src/wordbag/")   ; cargo build + load
#<RULISP:CRATE "wordbag" gen 1 abi 1 :: 4 fns, 1 handle, package WORDBAG>

CL-USER> (wordbag:greet "리스퍼")
"Hello, 리스퍼!"

CL-USER> (defvar *bag* (wordbag:make-word-bag))
#<WORDBAG:WORD-BAG live gen 1 {100A3C2E13}>

CL-USER> (wordbag:word-bag-add *bag* "hello")
CL-USER> (wordbag:word-bag-len *bag*)
1

;; edit Rust, rebuild, reload — without restarting the image:
CL-USER> (rulisp:use-crate #p"~/src/wordbag/")
#<RULISP:CRATE "wordbag" gen 2 ...>
```

## How it works

The macros generate `extern "C"` shims (panic-catching, status codes,
`(ptr,len)` UTF-8 strings, opaque handles) **plus an s-expression manifest
embedded in the cdylib**. The CL side dlopens a unique copy of the library,
reads the manifest, and generates wrappers at load time — `defun`s, CLOS
handle classes, typed conditions from your Rust error types, and
`trivial-garbage` finalizers. No C headers, no hand-written FFI on either
side, and the bindings are derived by construction from the exact library
that was just loaded.

The hard problems are handled structurally, not by convention:

- **Panics** become `rulisp:rust-panic` conditions; `panic = "abort"`
  builds fail to compile.
- **Handles** are gated by a state machine (in-flight counting + deferred
  free): a second free is refused (idempotent, returns NIL), use-after-free
  and stale handles after reload or image restore signal named
  conditions, and a free racing an in-flight call is deferred until that
  call returns — memory is never corrupted.
- **Callbacks** are borrowed, same-thread, lifetime-pinned (`!Send`):
  storing one is a compile error. A Lisp condition tunnels through Rust
  (destructors run) and re-signals as the *same object*.
- **Live reload** never calls `dlclose` and always dlopens a fresh copy —
  the reload cannot lie.
- **Image dump/restore** (`save-lisp-and-die`) invalidates every pre-dump
  handle via a session counter and regenerates all bindings on startup.

**Start here:** [docs/installation.md](https://github.com/onlyarche/rulisp/blob/main/docs/installation.md)
(Linux/macOS/Windows setup, dependencies), then
[docs/quickstart.md](https://github.com/onlyarche/rulisp/blob/main/docs/quickstart.md) — wrapping the real `regex`
crate (the finished example is [`examples/rx/`](https://github.com/onlyarche/rulisp/tree/main/examples/rx)). [docs/usage.md](https://github.com/onlyarche/rulisp/blob/main/docs/usage.md) explains
the two ways to consume rulisp — running a prebuilt glue library (no Rust
toolchain needed) vs building your own. For something bigger,
[`examples/wasm/`](https://github.com/onlyarche/rulisp/tree/main/examples/wasm) (how to load and call it: [docs/usage.md](https://github.com/onlyarche/rulisp/blob/main/docs/usage.md#webassembly-from-the-repl)) gives Common Lisp a WebAssembly runtime
in a few hundred lines of glue: load `.wat`/`.wasm` modules from the REPL, call
their exports under a fuel-metered CPU budget (runaway guest code traps as
a condition instead of hanging the image), move byte buffers in and out of
the guest's linear memory (bounds-checked; out-of-bounds is a condition),
wire host functions so GUEST code calls straight into your Lisp closures
(stored callbacks; a condition in the closure becomes a guest trap), and
watch wasm traps arrive as Lisp conditions (built on the
signal-handler-free `wasmi` interpreter — see BOUNDARY.md §7 for why that
matters). Since 0.7 it also runs a **WASI command module** — what a
`wasm32-wasip1` toolchain produces; the suite runs a Rust program built
that way beside its hand-written `.wat` guests — in a sandbox: a fuel budget that must be set, one memory number
that bounds the guest's memory and its stdout + stderr alike,
stdin/stdout/stderr as byte vectors, the directories you hand it as its
whole filesystem — read-only, and `..`, absolute paths and symlinks that
lead outside are refused, FIFOs and devices too — at most 256 open
descriptors, released when the run ends, its exit code as a value, no
way to sleep or wait, and a budget for the time spent inside host calls,
which fuel does not meter (a second plus a microsecond per unit of
fuel). SECURITY.md lists what that bounds and what it does not. The
suite runs on every CI host.
[`examples/fetch/`](https://github.com/onlyarche/rulisp/tree/main/examples/fetch) is an async HTTPS client
on tokio and rustls: the pattern for a crate that owns threads (capped
waits, no signal handlers, a declared dump hook), with its own suite in
CI — [docs/fetch.md](https://github.com/onlyarche/rulisp/blob/main/docs/fetch.md) has the calls, the error kinds and the limits. [`examples/httpd/`](https://github.com/onlyarche/rulisp/tree/main/examples/httpd) is the pattern for Rust events with
Lisp handlers, worked through as an HTTP/1.1 and h2c server: axum, hyper
and tokio hold the connections and enforce the limits before Lisp sees a
byte, Lisp threads take requests off a queue, and every request gets an
answer, even from a handler that fails — [docs/httpd.md](https://github.com/onlyarche/rulisp/blob/main/docs/httpd.md)
explains the split. The full contract is in [BOUNDARY.md](https://github.com/onlyarche/rulisp/blob/main/BOUNDARY.md).
[DESIGN.md](https://github.com/onlyarche/rulisp/blob/main/DESIGN.md) (Korean) is the v0.1 plan of 2026-07 — the architecture and its rationale as designed then, not kept current: BOUNDARY.md and docs/stability.md are the normative text. Measured boundary costs, with the method:
[docs/benchmarks.md](https://github.com/onlyarche/rulisp/blob/main/docs/benchmarks.md). What is stable, what 1.0 will
promise, and how hosts are supported: [docs/stability.md](https://github.com/onlyarche/rulisp/blob/main/docs/stability.md). Release
history: [CHANGELOG.md](https://github.com/onlyarche/rulisp/blob/main/CHANGELOG.md). Reporting a vulnerability and the
threat model: [SECURITY.md](https://github.com/onlyarche/rulisp/blob/main/SECURITY.md).

## Status

0.8.2. A host is supported exactly when it is a **required** CI job
(docs/stability.md §5); this table is that matrix, each cell the Lisp
version its job runs, and nothing else is claimed:

| Host | Linux x86-64 | macOS arm64 | Windows x86-64 | Linux aarch64 |
|---|---|---|---|---|
| SBCL | 2.6.0 | current Homebrew (2.6.11) | current Chocolatey (2.6.11) | 2.2.9 |
| Clozure CL | 1.13 | — | — | — |
| ECL | 24.5.10 | — | — | — |

SBCL and ECL on Linux are the Ubuntu packages of the runner image each
job pins (Ubuntu 26.04; 24.04 on aarch64) — ECL's 24.5.10 there is a
develop snapshot of 2025-09-14 — and the CCL job downloads the 1.13
release. macOS and Windows take Homebrew's and Chocolatey's current
SBCL, 2.6.11 on 2026-12-18. Each job's log prints its versions on a
`rulisp-ci:` line.

Every required job runs the full gate (races, nested callbacks, reload,
the 10k-op fuzzers, and dump/restore where the host dumps images); SBCL on
all four platforms and CCL on Linux also run the async HTTPS example, and
all of those but Windows the HTTP server example (the Windows job runs
that one best-effort: it passes there since run 47290069840), and the
ECL job
builds and runs a `program-op` executable. Since 0.8 the hosts have
tiers (docs/stability.md §5): SBCL gets every feature, CCL gets what
portable libraries can express, and ECL keeps the core. ECL notes: a C toolchain is required for callbacks (rulisp
natively compiles trampolines to dodge an upstream GC bug we root-caused
— docs/upstream/ecl-dynamic-callback-gc.md), and foreign-thread stored
callbacks are unsupported there. After `(ext:install-bytecodes-compiler)` the trampolines compile to bytecodes instead, with no error, and crash after a garbage collection: load crates with callbacks while the C compiler is installed (ECL's default; `(ext:install-c-compiler)` restores it). A trampoline made under the bytecodes compiler stays in the image, as rulisp keeps one per callback shape and reuses it in every later load or reload, so restart the image after switching back.

Versions up to 0.8.1 have a soundness hole and are yanked from
crates.io — depend on 0.8.2 or later. Up to 0.2.1 an explicit `'static`
in an export signature could retain a Lisp-owned buffer past the call
(issue #1); up to 0.8.1 an `async` constructor compiled, and its handle
was the future (CHANGELOG, 0.8.2). Up to 0.8.2 a type is
known by its name alone, so give each handle type its own name, list it
in `rulisp::module!`, implement `HandleType` only with
`#[rulisp::handle]`, and give no type of yours a scalar's name; 0.9.0
makes each of these a compile error (BOUNDARY.md §5).

Requirements: a Rust toolchain (`cargo`), CFFI-capable Lisp, Quicklisp
(deps: cffi, babel, trivial-garbage, bordeaux-threads).

```sh
make test-m4    # full gate: cargo tests + every suite but fetch and httpd, on SBCL
make test-fetch # the async HTTPS example (hermetic)
make test-httpd # the HTTP server example (hermetic)
make test-ccl   # the m4 suites on Clozure CL
```

## What crosses the boundary

Scalars, `bool`, `&str`/`String`, `&[u8]`/`Vec<u8>` byte buffers,
`Option<T>` (NIL ↔ None; `Option<bool>` is refused), `&[scalar]`/
`Vec<scalar>` vectors, opaque handles (`&self` methods, constructors),
borrowed same-thread callbacks and stored any-thread callbacks
(`StoredCallback` + `rulisp:callback` tokens — fail-safe lifetime,
verified cross-thread on SBCL and CCL), `Result` errors → typed
conditions, prebuilt-blob loading (`load-blob-crate`, no Rust toolchain
needed), live reload, image dump/restore on SBCL and CCL (ECL has no
image dump — ship a `program-op` executable, docs/distribution.md),
`use-value`/`retry-build` restarts. The closed type vocabulary, token by
token, is BOUNDARY.md §11; every claim on this page has a citation in
docs/claims.md, the claims register.

Out — see [ROADMAP.md](https://github.com/onlyarche/rulisp/blob/main/ROADMAP.md): `Vec<String>`/nested containers,
multiple return values.

rulisp is for writing glue crates — it does not auto-bind arbitrary
existing crates, by design (neither does PyO3).

## License

MIT
