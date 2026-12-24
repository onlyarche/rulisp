# rulisp Boundary Contract (ABI 1)

This is the normative contract between a rulisp glue cdylib (Rust side) and
the rulisp loader (Common Lisp side). The `#[rulisp::export]` /
`#[rulisp::handle]` / `rulisp::module!` macros generate exactly this;
`tests/m1-handwritten/` is the permanent hand-written reference
implementation ("ABI oracle") and `tests/golden/` pins the manifest bytes.

Breaking anything in this document is an ABI break: bump `abi_version()`
(exact-match required by the loader). Adding manifest keys is NOT a break —
unknown keys are ignored.

## 1. Symbols and per-library resolution

- Every export is prefixed `<crate>_rulisp_` (crate name with `-` → `_`).
- Each cdylib statically links its own copy of `rulisp-runtime`: last-error
  TLS and allocator pairing are **per library**. The loader therefore
  resolves every symbol against the specific `dlopen` handle, never the
  global namespace — after a reload, two generations export identical names.
- Library-level entry points:
  - `uint32_t <p>abi_version(void)` — checked first; `1`.
  - `const uint8_t *<p>manifest(uintptr_t *len)` — static UTF-8
    s-expression manifest; permanent borrow, never freed by the caller.
  - `void <p>last_error(const uint8_t **type_ptr, uintptr_t *type_len,
    const uint8_t **msg_ptr, uintptr_t *msg_len)` — see §3.
  - `void <p>dealloc(uint8_t *ptr, uintptr_t size, uintptr_t align)` — see §4.

## 2. Status codes

Every function shim returns `int32_t`; out-params are written only on `OK`.

| code | name | meaning | CL reaction |
|---|---|---|---|
| 0 | OK | success, out-params valid | convert and return |
| 1 | ERR | Rust returned `Err` | signal typed condition (⊂ `rulisp:rust-error`) |
| 2 | PANIC | panic caught in the shim | signal `rulisp:rust-panic` |
| 3 | INVALID | boundary rejected an argument (e.g. bad UTF-8) | signal `rulisp:invalid-argument` |
| 4 | CB_ERR | a Lisp callback signaled; condition stashed CL-side | re-signal the original condition |

Exception: `*_free` shims return `void`; a panic inside free is caught,
logged to stderr and swallowed (finalizer context has no error channel).

## 3. last_error

- Thread-local, per library. Valid (borrowed) until the next call into the
  same library on the same thread; the CL wrapper copies both strings
  immediately after reading a non-zero status.
- `type` is the Rust error type name (e.g. `"ParseError"`, `"Error"`,
  `"panic"`, `"InvalidUtf8"`); `msg` is the `Display` output (for panics:
  the payload if it is `&str`/`String`, else `"panic (non-string payload)"`).

## 4. Strings and buffers

- Wire format both directions: `(const uint8_t *ptr, uintptr_t len)`,
  UTF-8, **no NUL terminator, interior NULs legal**.
- Lisp→Rust: borrowed for the duration of the call. Rust validates UTF-8
  (failure → status 3). Rust must not retain the pointer. How the loader
  lends the buffer is per host and must never stop the world: on SBCL the
  Lisp vector is pinned and Rust borrows it in place (zero-copy); on ECL
  the pin aliases the storage without inhibiting GC; on CCL a pin is
  `without-gcing`, so the loader pins only long enough to memcpy into a
  heap buffer and lends the copy (`v05.pin-does-not-stop-the-world`
  measures collections completing on another thread during a 600 ms
  borrow on every host). Retention is a
  compile error, enforced twice (issue #1 showed one layer is not enough:
  an explicit `&'static str` in an export signature used to defeat it from
  safe Rust): the macro rejects any explicit lifetime in an export
  signature, and every borrowing helper takes a per-call `ShimFrame` whose
  borrow pins the returned lifetime to the shim invocation — so even code
  that bypasses the macro check cannot name a longer lifetime and have it
  unify. The same two layers cover byte buffers, scalar slices, handle
  references and borrowed callbacks.
- Rust→Lisp: out-params `(uint8_t **ptr, uintptr_t *len)`. Ownership
  transfers to Lisp, which copies then releases **exactly once** via the
  owning library's `dealloc(ptr, len, 1)` (strings have align 1;
  `len == capacity` guaranteed by construction).
- Empty transfer: `len == 0` carries no allocation — the pointer is
  dangling, must not be dereferenced, and `dealloc` is skipped (a size-0
  dealloc is a no-op).
- Never `libc free()`; never another library's dealloc. Buffers returned by
  a generation-N call are released through generation N's dealloc (the CL
  wrapper's immutable generation context guarantees this even across
  concurrent reloads).

## 5. Handles

- A handle is `void*` = `Box::into_raw(Box<T>)`; constructors return it via
  `void **out`. Method shims reborrow `const void*` → `&T`. There is no
  `&mut` across the boundary and no by-value consumption. The manifest names a handle type by its `RUST_NAME` alone and the loader makes one class per name, so `rulisp::module!` compares the types (since 0.9.0): each export's metadata carries the handle types of its signature, and one that `handles:` does not list — another crate's type of the same name, a hand-written `HandleType` — is a compile error, as is metadata not made by the macros or made in another crate. A scalar is the primitive of its name, whatever else the name means in the module. Up to 0.8.2 both were undefined behaviour from safe Rust. This assumes that `::rulisp`, `::core` and `::std` are the real crates (no `extern crate … as` in their place), and that procedural macros are trusted: one can write `unsafe` where the crate shows none.
- `T: Send + Sync + 'static` is enforced at compile time (supertrait bounds
  of `HandleType`): finalizers may drop on any thread (`Send`) and
  concurrent `&self` calls on one handle are allowed (`Sync`).
- Free: `void <p>_<type>_free(void*)`, NULL is a no-op. **A non-NULL double
  free is undefined behavior at the C level**; exactly-once is guaranteed
  by the CL handle cell state machine (in-flight counting + deferred free:
  a free racing an in-flight call is accepted, deferred, and executed by
  the last call to finish).
- Generation discipline: a handle is stamped with the generation of the
  wrapper that created it and is only accepted by wrappers of that same
  birth generation; it is always freed by its birth generation's free shim.

## 6. Callbacks

Wire: one function-pointer parameter (per-signature typedef, first param
`uint64_t userdata`, then the encoded arguments) plus a reserved
`uint64_t userdata` (0 in v1). The trampoline returns `0` (OK) or `1`
(a condition was signaled and stashed CL-side).

Contract:
1. A callback may be invoked only on the calling thread, before the export
   returns. Enforced in Rust: `Callback<'a, A, ()>` is `!Send`/`!Sync` and
   lifetime-pinned to the shim frame — storing or moving it is a compile
   error.
2. A Lisp condition never unwinds Lisp-style through Rust frames: the
   trampoline catches `serious-condition`, stashes it, returns 1. Rust sees
   `Err(CallbackError)` and unwinds normally (destructors run). Propagated
   with `?`, the shim reports status 4 and the CL wrapper re-signals the
   original condition object.
3. If Rust swallows the `CallbackError` and returns `Ok`, the stash is
   discarded (its dynamic binding scope ends). If Rust swallows it and then
   fails with its own error while a callback had signaled during the same
   shim call, the call is conservatively classified as status 4 and the
   stashed condition is re-signaled.
4. **Documented UB**: a non-local Lisp exit (`throw`, `return-from`, a
   restart transfer) out of a callback unwinds through live Rust frames,
   skipping destructors. This cannot be prevented from Lisp; the trampoline
   logs a best-effort warning. Signal conditions instead — they are caught
   and tunneled correctly.

Stored callbacks (0.2, `StoredCallback<A>`): same wire, different
trampoline — the leading `uint64` carries a registry id minted by
`rulisp:callback`, whose CALLBACK-TOKEN keeps the closure registered.
Differences from the borrowed form:

- Storable, `Clone`/`Copy`, `Send + Sync`: Rust may keep it and invoke
  from any thread (the Lisp adopts foreign threads on entry; verified on
  SBCL and CCL).
- Lifetime is fail-safe, not compile-enforced: once the token is
  unregistered (explicitly or by GC), invocation returns an error status
  after a Lisp-side warning — a dead id can never dangle.
- Error protocol: there may be no rulisp call frame on the invoking
  thread, so a signaled condition is WARNED and reported as
  `Err(CallbackError)` (status 1; a dead id is status 2). No stash, no
  re-signal, no status 4.
- The non-local-exit clause above applies identically.

## 7. Threads and signals

- Any Lisp thread may call any export; execution is on the calling thread.
  No global lock, no runtime.
- Concurrent method calls on one handle are allowed (`T: Sync` carries the
  load). Free-vs-in-flight races are resolved by deferral (§5).
- Rust code may spawn internal threads but cannot call Lisp callbacks from
  them (`!Send`, §6.1).
- **Blocking exports must cap their wait in Rust, and the loop belongs in
  Lisp.** A Lisp thread inside a foreign call cannot be interrupted — SBCL
  cannot deliver `sb-thread:interrupt-thread` there — so an export that
  waits without a bound makes the image unkillable. Take a `wait_ms`
  parameter, cap it (100 ms is a good default), return a "not ready yet"
  answer, and let the caller loop in Lisp where interrupts and restarts
  work. Since 0.8 the library does this for event streams:
  `rulisp::Inbox::recv` caps every wait at `rulisp::inbox::WAIT_CAP_MS`
  (100 ms), whatever it is asked (test `v09.inbox-wait-is-capped`).
- **A blocking export must refuse re-entry from its own runtime's worker
  thread** (e.g. `Handle::try_current().is_some()`) and report it as an
  error, rather than letting the async runtime panic inside `catch_unwind`.
- ECL specifics: callback trampolines are natively compiled at load time
  (a C toolchain must be present — bytecodes defcallbacks are unsafe on
  ECL, see docs/upstream/ecl-dynamic-callback-gc.md), and foreign-thread
  invocation of stored callbacks is UNSUPPORTED there: ECL cannot adopt
  threads it didn't create (`ecl_import_current_thread` would have to run
  on the foreign thread itself). Invoke stored callbacks from Lisp-visible
  threads only, or use the queue pattern. The trampolines are native only while ECL's C compiler is installed: after `(ext:install-bytecodes-compiler)` `compile-file` succeeds with bytecodes, so a crate that needs a new trampoline is refused with a `manifest-error` (§12). Trampolines made before the switch are native and stay in use: rulisp keeps one per callback shape for the image's life.
- Signals: a plain Rust cdylib (tokio included) installs no signal
  handlers. **Audit glue-crate dependencies for `sigaction`** (JIT,
  wasmtime, crash-handler crates are the usual offenders) — SBCL's GC is
  signal-driven and foreign handlers are a stability hazard. The Lisp side
  owns SIGINT/SIGTERM; expose an explicit Rust shutdown function instead of
  trapping signals. On Windows the analogues are ucrt's `signal`/`raise`,
  `SetConsoleCtrlHandler` (the console's Ctrl-C ownership) and the
  unhandled-exception-filter and vectored-handler installers; the audit
  sweeps PE imports for those.

## 8. Panics and non-local exits

- Every shim body runs under `catch_unwind`; a panic maps to status 2.
- `panic = "abort"` builds are rejected at compile time
  (`compile_error!` in rulisp-runtime): with abort, the first panic would
  kill the host image.
- Shims are `extern "C"` (not `"C-unwind"`): an escaped panic — which the
  wrapper makes impossible — would abort rather than corrupt the caller.
- Poisoned mutexes after a caught panic are the glue crate's own concern
  (subsequent `.lock().unwrap()` panics are themselves caught and reported
  as status 2).

## 9. Reload and unloading

- The loader never calls `dlclose`. Old generations stay mapped forever
  (one leaked mapping per reload; zero in production). This is what makes
  TLS destructors, `std::thread`, and stale-generation frees safe.
- Every load dlopens a **unique copy** of the artifact, defeating dlopen
  path caching (macOS dyld would otherwise silently return the old
  mapping). Older cache copies are unlinked (mappings keep the inodes
  alive): this process's previous generations at once, another
  process's copies of the same crate after an hour, and on POSIX any
  crate's copy whose process has exited once it is a minute old
  (`v08.cache-sweep-removes-copies-of-exited-processes`; a copy tagged
  without a pid falls under the hour rule only). The cache must be
  host-local: a pid names a process on this host only, so on a home
  directory several hosts share (NFS) set `XDG_CACHE_HOME` to a local
  directory.
- Before the copy, the artifact's own headers are checked against its
  size — ELF: the section header table and every `PT_LOAD`; Mach-O:
  every `LC_SEGMENT_64`; PE: every section's raw data — and a file they
  place beyond its end is refused with `crate-not-loaded-error`
  ("truncated or corrupt"), never handed to `dlopen`, which faults on
  one instead of failing. What is refused is a file its own headers
  overrun — what a partial download or copy looks like. A stripped
  artifact is not one: `strip = true`, `strip --strip-all`, and a tool
  that removes the section headers and clears the header's fields with
  them (`llvm-objcopy --strip-sections`) all still load. Formats not
  recognized pass through to `dlopen` as before. A directory, with or
  without its trailing slash, is refused the same way, naming
  `use-crate` (test `v08.load-crate-on-a-directory-is-refused`).

## 10. Image dump / restore

- On restore, the loader first bumps a global session counter — every
  pre-dump handle cell and captured wrapper closure is instantly invalid
  (signaling, never dereferencing) — then reloads each crate from its
  recorded artifact path and regenerates all bindings.
- Freeing a dead-session handle performs no foreign call (the pointer
  belonged to a previous process image).
- A crate whose reload failed on restore is inert until `reload-crate`
  succeeds: its exports signal `crate-not-loaded-error`, its declared
  dump hook is not run, and the crate object keeps no pointer into the
  dead mapping (v0.6).
- **There is no guardrail against dumping with live foreign threads.**
  `save-lisp-and-die` refuses to run with multiple *Lisp* threads, but it
  does not see threads a glue crate spawned — the dump succeeds and those
  threads simply do not exist in the restored image, while any state they
  owned is gone. A crate that owns threads (an async runtime, a watcher)
  must export an explicit shutdown entry point.
- **Declared dump hooks** (`:on-dump`, wire-additive since 0.4): a crate
  may name ONE of its own exports in the manifest key
  `(:on-dump "symbol")`. The named function must be declared in
  `:functions` with zero parameters and `:unit` result (`:error` may name
  a type); the loader refuses the manifest otherwise. The loader
  registers a single image-dump hook that, immediately before a dump,
  calls every loaded crate's declared hook **in load order**. A non-OK
  status (error or panic) is reported as a warning and the dump proceeds
  — a dump must never be wedged by its own cleanup. Hook bodies are
  subject to §7's capped-wait rule as a normative requirement: an
  unbounded wait here makes the image undumpable. The hook is
  **dump-only**: reload does not call it (stale-generation state is
  already recoverable through §9), and the restored image never re-runs
  it. Crates without the key keep the manual pattern: export a shutdown
  function and have the application register the hook itself.

## 11. Manifest

- UTF-8 s-expression, grammar: keywords, strings, integers, lists, `nil`.
  Read hardened: `*read-eval*` nil, scratch package, closed grammar.
- `:schema` (form version, accept `<=` supported), `:abi` (must equal
  `abi_version()` exactly), `:crate`, `:crate-version`, `:target` (checked
  against the host, unknown tokens pass), `:prefix`, `:errors` (Rust error
  type names that become condition classes), `:handles`, `:functions`.
- Unknown keys are ignored everywhere: additive evolution is free.
- Type vocabulary (closed): `:unit :bool :i8 :i16 :i32 :i64 :u8 :u16
  :u32 :u64 :f32 :f64 :string :bytes (:option T) (:vec S)
  (:handle "Name") (:callback :params (...) :result :unit)
  (:stored-callback :params (...) :result :unit)`.
  - `(:option T)`, T ∈ scalars/`:string`/`:bytes` (0.2): a leading
    `uint8` present flag; the value's usual wire representation follows and
    is meaningful only when present. Lisp NIL ↔ None. `:bool` inner is
    rejected (nil ambiguity).
  - `(:vec S)`, S a scalar (0.2): `(const S*, uintptr_t len)` counted in
    ELEMENTS; owned returns are freed via
    `dealloc(ptr, len * sizeof(S), alignof(S))`.
  `:bytes` (added in 0.2, wire-additive on ABI 1) uses the exact `:string`
  convention — borrowed `(ptr,len)` in, owned + dealloc'd out, empty
  transfer at len 0 — minus UTF-8 validation; Rust sees `&[u8]` in and
  returns `Vec<u8>`. A new token raises no `:schema`: the vocabulary is closed, so an older loader refuses the crate with a `manifest-error` at the token, before any export is called (docs/stability.md §7).

- **Key classes (0.5).** A new manifest key is an *enhancement* — an
  older loader that ignores it still runs the crate correctly — or
  *load-bearing*: a crate that declares it is not correct without it. A
  load-bearing key raises `:schema` in the release that introduces it,
  so an older loader refuses the crate instead of mis-running it; an
  enhancement key rides the ignore-unknown-keys rule. `:on-dump` (0.4) is
  load-bearing and predates this rule; it stays at `:schema` 1 because a
  retroactive bump would refuse every newer crate on the 0.4.0 loaders
  that support it fully — the 0.3-loader exposure (a hook silently never
  runs) is documented in CHANGELOG 0.5 rather than re-fixed.
- **`:rulisp-version`** (0.5, enhancement): the rulisp release the crate
  was built with, e.g. `(:rulisp-version "0.5.0")`. A loader whose own
  major.minor is older signals `rulisp-version-skew`, a `style-warning`,
  and loads the crate anyway.

## 12. Conformance: claim → enforcement

Issue #1 was a documented claim that turned out to be enforced by nothing.
This table is the standing answer to "which of these sentences are backed
by what": every normative claim in §1–§11, classified. Rebuild it whenever
a section changes. (v0.4 plan item 1; produced by an exhaustive sweep with
per-citation verification.)

Legend: **compile-error** = macro check or type-system mechanism · **runtime-check** = code on the load/call path · **test** = a suite/trybuild/shell gate that fails when the claim breaks · **UB-by-design** = documented, deliberately unenforced · **GAP** = documented, enforced by nothing found. A **runtime-check** or **test** row may state a limit in its cell (a half no test reaches, a scope of reference crates only): the limit is part of the claim as classified, and the row is not a GAP.

| Claim | Enforcement | Where |
|---|---|---|
| **§1 preamble — ABI discipline** | | |
| Breaking the contract requires bumping `abi_version()`; loader requires exact match | runtime-check | `lisp/src/crate.lisp:314-315` (`abi-mismatch-error` unless `= +abi-version+`) |
| Adding manifest keys is NOT a break — unknown keys are ignored | test | `fx.unknown-keys-ignored` (`tests/suite/m2.lisp:68-72`) |
| `tests/golden/` pins the manifest bytes (macro output byte-identical) | test | `fx.golden-manifest` (`tests/suite/m2.lisp:136-158`) |
| **§1 — Symbols and per-library resolution** | | |
| Every export is prefixed `<crate>_rulisp_` (crate `-` → `_`) | runtime-check | `lisp/src/crate.lisp:346-351` (`manifest-error` if prefixed symbol absent); prefix minted `crates/rulisp-macros/src/lib.rs:27-45` |
| Loader resolves every symbol against the specific dlopen handle, never the global namespace | runtime-check | `lisp/src/ffi.lisp:95-98` (`dlsym-ptr`); `%find-symbol-in` `ffi.lisp:58-59` |
| After a reload two generations export identical names yet stay distinct per wrapper/handle | test | `m6.reload` + `m6.captured-wrapper-gate` (`tests/suite/m1.lisp:245,259`) |
| Each cdylib statically links its own rulisp-runtime copy: last-error TLS and allocator pairing per library | test | `v04.last-error-is-per-library` (`tests/suite/v04.lisp`): concurrent failures in wordbag and rx never cross |
| `abi_version()` is checked first, before the manifest is read; must equal 1 | runtime-check | `lisp/src/crate.lisp:304-315` (`%open-and-verify`) |
| `manifest()` is a static permanent borrow (`'static str` behind OnceLock/static) | compile-error | `crates/rulisp-macros/src/lib.rs:1548-1580`; oracle `tests/m1-handwritten/src/lib.rs:18,38-43` |
| Caller copies the manifest and never frees it | runtime-check | `lisp/src/crate.lisp:329-338` (`%read-library-manifest`: copies, no dealloc) |
| `last_error` and `dealloc` entry points exist per library (resolved at load) | runtime-check | `lisp/src/crate.lisp:352-353` (resolve signals `manifest-error` if missing) |
| **§2 — Status codes** | | |
| Every function shim returns `int32_t` | compile-error | `crates/rulisp-macros/src/lib.rs:819-829` (generated shim signature `-> i32`) |
| Out-params are written only on OK | test | `v04.out-params-untouched-on-err` (`tests/suite/v04.lisp:117-147`) |
| OK (0): out-params valid; CL converts and returns | test | `m3.strings` (`tests/suite/m1.lisp:102`); dispatch `lisp/src/codegen.lisp:552-556` |
| ERR (1): Rust `Err` → typed condition ⊂ `rulisp:rust-error` | test | `m3.typed-conditions` (`tests/suite/m3.lisp:11`); `m2.fallible` (`tests/suite/m1.lisp:87`) |
| PANIC (2): panic caught in shim → `rulisp:rust-panic`, image survives | test | `m1.panic` (`tests/suite/m1.lisp:57-63`) |
| INVALID (3): boundary rejects a bad argument (e.g. bad UTF-8) as status 3 | test | `v06.invalid-utf8-is-invalid-argument` (`tests/suite/v06.lisp`: a lone surrogate, encoded as ED A0 80, comes back as `invalid-argument` "InvalidUtf8"); mechanism `crates/rulisp-runtime/src/lib.rs` (`str_arg`) |
| Status 3 → CL signals `rulisp:invalid-argument` | runtime-check | `lisp/src/codegen.lisp:596-600` |
| CB_ERR (4): CL re-signals the original stashed condition object | test | `m5.callback-condition-identity` (`tests/suite/m1.lisp:202-215`) |
| Exception: `*_free` returns void; a panic inside free is caught, logged to stderr, swallowed | test | `v04.free-shim-swallows-drop-panic` (`tests/suite/v04.lisp:53-67`); shim `crates/rulisp-macros/src/lib.rs:1024-1036` |
| **§3 — last_error** | | |
| `last_error` is thread-local | test | `v04.last-error-is-thread-local` (`tests/suite/v04.lisp:96-110`) |
| `last_error` is per library (each cdylib its own TLS slot; errors never cross libraries) | test | `v04.last-error-is-per-library` (`tests/suite/v04.lisp`) |
| CL reads `last_error` through the owning generation's resolved pointer | runtime-check | `lisp/src/codegen.lisp:581-600` (`gen-ctx-last-error-ptr`); resolved `lisp/src/crate.lisp:352` |
| Borrowed until next call into same library on same thread; CL copies both strings immediately | runtime-check | `lisp/src/ffi.lisp:315-326` (`read-crate-last-error` copies; called from `codegen.lisp:584-597`) |
| `type` is the Rust error type name; `msg` is the Display output | test | `m2.fallible` (`tests/suite/m1.lisp:94-96`: `"ParseError"` + exact Display text) |
| Panics: type `"panic"`, msg is the payload when `&str`/`String` | test | `m1.panic` (`tests/suite/m1.lisp:57-62`); `crates/rulisp-runtime/src/lib.rs:114-129` |
| Non-string panic payload → msg `"panic (non-string payload)"` | runtime-check | `crates/rulisp-runtime/src/lib.rs:118-125`; test `v09.non-string-panic-payload` (`tests/suite/v09.lisp`; the export is `panic_non_string` in `tests/inbox-fixture/src/lib.rs`, which calls `std::panic::panic_any(7u8)`) |
| UTF-8 rejection records type `"InvalidUtf8"` | runtime-check | `crates/rulisp-runtime/src/lib.rs:171` |
| **§4 — Strings and buffers** | | |
| Wire format both directions: `(ptr,len)` UTF-8 | test | `m3.strings` (`tests/suite/m1.lisp:102-108`) |
| No NUL terminator; interior NULs legal | test | `v05.utf8-fastpath-boundary` (`tests/suite/v05.lisp`: "nul~Cinside" round-trips); mechanism `lisp/src/ffi.lisp` (length-delimited encode), `crates/rulisp-runtime/src/lib.rs` (`str_arg`) |
| Lisp→Rust: borrowed for the duration of the call (dynamic-extent pin/copy) | runtime-check | `lisp/src/ffi.lisp:213-238,267-273` (`call-with-bytes-arg` / `call-with-utf8-arg`) |
| Lending a buffer never stops the world (CCL's pin is `without-gcing`, so it copies) | test | `v05.pin-does-not-stop-the-world` (`tests/suite/v05.lisp`) on SBCL, CCL and ECL; `%call-with-copied-buffer` (`lisp/src/ffi.lisp`, `#+ccl`) |
| Rust validates UTF-8; failure → status 3 | runtime-check | `crates/rulisp-runtime/src/lib.rs:157-174` (`str_arg`) |
| Retention layer 1: macro rejects any explicit lifetime in an export signature | compile-error | `crates/rulisp-macros/src/lib.rs:147-188,1145-1154`; pinned by `crates/rulisp/tests/ui/static_lifetime.rs` (trybuild) |
| Retention layer 2: borrowing helpers pin the returned lifetime to a per-call ShimFrame | compile-error | `crates/rulisp-runtime/src/lib.rs:139-174` (`ShimFrame` + `str_arg<'a>(&'a ShimFrame)`) |
| Both layers cover byte buffers, scalar slices, handle references and borrowed callbacks | compile-error | `crates/rulisp-runtime/src/lib.rs:214-284`; `crates/rulisp/src/lib.rs:254-269`; `ui/static_lifetime.rs:22-56` |
| Rust→Lisp: Lisp copies then releases exactly once via the owning library's `dealloc(ptr,len,1)` | test | `m3.string-allocations` (`tests/suite/m1.lisp:110-117`); `v02.bytes-alloc-pairing` (`tests/suite/v02.lisp:33-39`) |
| Strings have align 1; `len == capacity` guaranteed by construction | runtime-check | `crates/rulisp-runtime/src/lib.rs:180-193` (`into_boxed_slice`); align-1 dealloc `lisp/src/ffi.lisp:337-339` |
| Empty transfer: len 0 carries no allocation and dealloc is skipped | test | `v02.bytes-roundtrip` + `v02.bytes-alloc-pairing` (`tests/suite/v02.lisp:20,33`); `m3.strings` ECHO `""` |
| len-0 dangling pointer never dereferenced; size-0 dealloc is a no-op | runtime-check | `lisp/src/ffi.lisp:171-181,203-211,328-335`; `crates/rulisp-runtime/src/lib.rs:251-254` |
| Never libc free/another library's dealloc; gen-N buffers freed via gen N's dealloc across reloads | test | `m4h.reload-under-load` (`tests/suite/m4.lisp`): threads round-trip strings across three live reloads and every generation's allocation counter returns to zero; mechanism `lisp/src/codegen.lisp` (immutable gen-ctx captures dealloc-ptr) |
| **§5 — Handles** | | |
| Handle is `void*` = `Box::into_raw(Box<T>)`; constructors return it via `void **out` | runtime-check | `crates/rulisp-runtime/src/lib.rs:268-270` (`handle_new`); `crates/rulisp-macros/src/lib.rs:723-726` (`__out: *mut *mut c_void`; since 0.8.2 the value is bound to the handle type the manifest names, a bare `Self` read as the impl's type, so a value behind a `Result` alias that swaps its parameters is a compile error: trybuild `crates/rulisp/tests/ui/ctor_result_alias.rs`; an `async` constructor is refused with every other `async fn`: `async_ctor.rs`). |
| The type a handle's name stands for is the one `module!` lists; metadata is the macros' own and this crate's | compile-error | `crates/rulisp-runtime/src/meta.rs` (`Export`, `Lists`, `own_export`); trybuild `crates/rulisp/tests/ui/handle_type_by_hand.rs`, `handle_foreign.rs`, `handle_unlisted.rs`, `handle_meta_by_hand.rs`, `fn_meta_by_hand.rs`, `foreign_handle_listed.rs`, `foreign_fn_listed.rs`, `foreign_same_prefix.rs` |
| A scalar in a signature is the primitive of its name; flags are one byte | compile-error | `crates/rulisp/tests/ui/scalar_name.rs`; `crates/rulisp/tests/shims.rs` (`flags_are_one_byte`) |
| Method shims reborrow `const void*` → `&T` | runtime-check | `crates/rulisp-runtime/src/lib.rs:278-284` (`handle_ref`); `crates/rulisp-macros/src/lib.rs:615-628` |
| No `&mut` across the boundary and no by-value consumption | compile-error | `crates/rulisp-macros/src/lib.rs:194-200` (&mut param), `1155-1174` (&mut/by-value self); `crates/rulisp/tests/ui/mut_self.rs` |
| `T: Send + Sync + 'static` enforced at compile time (HandleType supertrait bounds) | compile-error | `crates/rulisp/src/lib.rs:111`; impl emitted at `crates/rulisp-macros/src/lib.rs:1002-1008`; `crates/rulisp/tests/ui/non_send_handle.rs` |
| Free shim: NULL is a no-op | runtime-check | `crates/rulisp-runtime/src/lib.rs:290-297` (`handle_free` null check) |
| A non-NULL double free is undefined behavior at the C level | UB-by-design | `BOUNDARY.md:93-95`; safety contract `crates/rulisp-runtime/src/lib.rs:286-289` |
| Exactly-once free via CL cell state machine; free racing in-flight call accepted, deferred, run by last call | runtime-check | `lisp/src/handle.lisp:54-97` (`cell-end-call`, `%cell-free`); tests `m4.handle-lifecycle`, `m4.free-vs-in-flight` (`tests/suite/m1.lisp:124-134,162-174`) |
| Handle stamped with birth generation; accepted only by wrappers of that same birth generation | runtime-check | `lisp/src/handle.lisp:30-52` (`cell-begin-call` gate); `lisp/src/codegen.lisp:504-510,348-358`; test `m6.captured-wrapper-gate`. The generation counter is not writable through the exported API: `crate-generation` is a reader (v0.6 — an exported setf once let a stale handle into a new library); test `v06.crate-generation-is-read-only` |
| Handle always freed by its birth generation's free shim | runtime-check | `lisp/src/codegen.lisp:348-358` (gen-ctx free-table); `lisp/src/handle.lisp:65,91` (`cell-free-fn`); test `m6.reload` (`tests/suite/m1.lisp:254`) |
| **§6 — Callbacks (wire + borrowed)** | | |
| Fn-ptr param + reserved uint64 userdata (0 in v1); trampoline returns 0 OK / 1 condition-stashed | runtime-check | `lisp/src/codegen.lisp:138-171` (returns), `:524` (`:uint64 0`); `crates/rulisp-macros/src/lib.rs:630-648` |
| §6.1 Callback invoked only on calling thread before export returns; `!Send`/`!Sync` + lifetime-pinned; storing = compile error | compile-error | `crates/rulisp/src/lib.rs:194-198` (`PhantomData *mut ()`), `254-269` (ShimFrame pin); `crates/rulisp/tests/ui/stored_callback.rs`, `crates/rulisp/tests/ui/static_lifetime.rs` |
| §6.2 Lisp condition never unwinds through Rust: trampoline catches serious-condition, stashes it, returns 1 | runtime-check | `lisp/src/codegen.lisp:151-165`; test `m5.callback-condition-identity` |
| §6.2 Rust sees `Err(CallbackError)` and unwinds normally: destructors run | test | `m5.callback-condition-identity` (`tests/suite/m1.lisp:202-215`, guard-drops assertion `:214`); Err mapping `crates/rulisp/src/lib.rs:274-288` |
| §6.2 Propagated with `?`: shim reports status 4; CL wrapper re-signals the original condition object | runtime-check | `crates/rulisp-macros/src/lib.rs:783-816` (CB tunnel); `lisp/src/codegen.lisp:601-605`; identity tested by `m5.callback-condition-identity`, `m4h.nested-callbacks` |
| §6.3 Rust swallows CallbackError and returns Ok: stash discarded (dynamic binding scope ends) | test | `v04.swallowed-callback-error-is-discarded` (`tests/suite/v04.lisp:14-26`); binding `lisp/src/codegen.lisp:518-521` |
| §6.3 Swallow-then-fail with a stashed condition is conservatively status 4; original condition re-signaled | runtime-check | `crates/rulisp-macros/src/lib.rs:804-816` (tunnel_check on Err branch); test `v04.swallow-then-fail-resignals-the-original` (`tests/suite/v04.lisp:35-46`) |
| §6.4 Non-local Lisp exit unwinds through Rust frames skipping destructors; trampoline logs best-effort warning | UB-by-design | `BOUNDARY.md:124-128`; warning at `lisp/src/codegen.lisp:166-171` |
| **§6 — Stored callbacks** | | |
| Same wire, different trampoline; leading uint64 carries registry id minted by `rulisp:callback`; token keeps closure registered | runtime-check | `lisp/src/stored-callback.lisp:42-58`; `lisp/src/codegen.lisp:525-539` (token-id in `:uint64` slot) |
| Storable, Clone/Copy, Send+Sync; Rust may invoke from any thread (Lisp adopts foreign threads; SBCL/CCL) | test | `v02.stored-callback-cross-thread` (`tests/suite/v02.lisp:118-137`); derives `crates/rulisp/src/lib.rs:211-216` |
| Unregistered/GC'd token: invocation returns error status after Lisp-side warning; dead id never dangles | runtime-check | `lisp/src/codegen.lisp:211-217` (lookup nil → warn, status 2); test `v02.stored-callback-dead-id` (`tests/suite/v02.lisp:139-152`) |
| Signaled condition is warned, reported `Err(CallbackError)` status 1 (dead id 2); no stash, no re-signal, no status 4 | runtime-check | `lisp/src/codegen.lisp:226-229`; no tunnel in `crates/rulisp/src/lib.rs:234-251`; test `v02.stored-callback-condition` (`v02.lisp:154-170`) |
| Non-local-exit UB clause applies identically to stored callbacks | UB-by-design | `BOUNDARY.md:145`; warning at `lisp/src/codegen.lisp:230-232` |
| **§7 — Threads and signals** | | |
| Any Lisp thread may call any export; execution on the calling thread; no global lock, no runtime | test | `m4h.thread-race` (`tests/suite/m4.lisp:63-104`); also `fetch.concurrent-lisp-threads` (`tests/suite/fetch.lisp`) and `httpd.concurrent-pullers-exactly-once`, `httpd.no-thread-adoption` (`tests/suite/httpd.lisp`; CI: the `make test-fetch` and `make test-httpd` steps of the SBCL/Linux, CCL/Linux, SBCL/macOS and SBCL/aarch64 required jobs; on Windows the fetch step is required too, since 2026-12-04, and the httpd step is best-effort — it passes there since run 47290069840 (228 checks, `Fail: 0`), and its green streak is counted from that run) |
| Concurrent method calls on one handle allowed (`T: Sync` carries the load) | compile-error | `crates/rulisp/src/lib.rs:111` (Sync supertrait); `crates/rulisp/tests/ui/non_send_handle.rs`; exercised by `m4h.thread-race` |
| Free-vs-in-flight races resolved by deferral (restates §5) | test | `m4.free-vs-in-flight` (`tests/suite/m1.lisp:162-174`); mechanism `lisp/src/handle.lisp:54-97` |
| Rust internal threads cannot call borrowed Lisp callbacks (`!Send`) | compile-error | `crates/rulisp/src/lib.rs:194-197` (`PhantomData *mut ()`); `crates/rulisp/tests/ui/stored_callback.rs` |
| Blocking exports must cap their wait in Rust; the loop belongs in Lisp (glue-author norm) | test | `fetch.waits-are-capped` (`tests/suite/fetch.lisp`) and `httpd.waits-are-capped`, `httpd.after-shutdown-answers-immediately` (`tests/suite/httpd.lisp`; CI: the `make test-fetch` and `make test-httpd` steps of the SBCL/Linux, CCL/Linux, SBCL/macOS and SBCL/aarch64 required jobs; on Windows the fetch step is required too, since 2026-12-04, and the httpd step is best-effort — it passes there since run 47290069840 (228 checks, `Fail: 0`), and its green streak is counted from that run; `httpd.after-shutdown-answers-immediately` failed there in every run before it); caps `examples/fetch/src/lib.rs:42-47` and `WAIT_CAP_MS` in `examples/httpd/src/lib.rs` — reference crates only, unenforceable for third-party glue |
| Blocking export must refuse re-entry from its own runtime's worker thread, reported as an error | runtime-check | `examples/fetch/src/lib.rs:52-59` (`refuse_reentry`; call sites 331,347,612,650) — reference crate only; no test can trigger it from Lisp |
| ECL: callback trampolines natively compiled at load time; missing C toolchain fails via named `manifest-error` | runtime-check | `lisp/src/codegen.lisp:105-130` (`#+ecl` compile-file branch); test `v04.ecl-toolchain-failure-is-named` (`tests/suite/v04.lisp:156-166`, non-vacuous on ECL only). The bytecodes compiler, whose `compile-file` succeeds, is refused by the `.fasc` it writes, before the file is loaded (`codegen.lisp:119-124`); test `v09.ecl-bytecodes-compiler-is-refused` (`tests/suite/v09.lisp:148`, ECL only), which also loads a crate without callbacks there |
| ECL: foreign-thread invocation of stored callbacks UNSUPPORTED (cannot adopt foreign threads) | UB-by-design | `BOUNDARY.md:169-173`; `docs/upstream/ecl-dynamic-callback-gc.md`; `#+ecl` skip `tests/suite/v02.lisp:118-124` |
| Plain Rust cdylib installs no signal handlers; audit glue-crate deps for sigaction | test | `tools/rulisp-audit.sh` (signal-symbol sweep on the artifact by format — ELF via nm, Mach-O via nm/llvm-nm, PE via llvm-readobj; tokio signal/process features; `block_on`), run over all examples by `make audit` in the `cargo tests` job and the `SBCL / Windows x86-64` job; every release asset re-audited as downloaded by blobs.yml's release job; self-tested against `tools/audit-fixture` on Linux, macOS and Windows (v0.6 closed the last of this table's gaps here) |
| Lisp side owns SIGINT/SIGTERM; a glue crate's artifact imports no signal-disposition symbol | test | `tools/rulisp-audit.sh` over every example (`make audit`, CI), with `tools/rulisp-audit-selftest.sh` proving the gate rejects a signal-importing fixture; fetch shows the explicit shutdown function §7 asks for in place of a handler (`Client::shutdown`, `examples/fetch/src/lib.rs:346`) |
| **§8 — Panics and non-local exits** | | |
| Every shim body runs under `catch_unwind`; a panic maps to status 2 | runtime-check | `crates/rulisp-runtime/src/lib.rs:114-129` (`rt::shim`); every generated shim wrapped `crates/rulisp-macros/src/lib.rs:819-829`; test `m1.panic` |
| `panic = "abort"` builds are rejected at compile time (`compile_error!` in rulisp-runtime) | compile-error | `crates/rulisp-runtime/src/lib.rs:11-17`; proven non-vacuous by `m1.panic-abort-guard` (`tests/suite/m1.lisp:65-81`) |
| Shims are `extern "C"` not `"C-unwind"`: an escaped panic aborts rather than corrupting the caller | runtime-check | `crates/rulisp-macros/src/lib.rs:821,1025,1569-1596` (all shims/entry points `extern "C"`; abort-on-escape is rustc's extern-C backstop) |
| Poisoned mutexes after a caught panic are the glue crate's own concern (rulisp adds no mitigation) | UB-by-design | `BOUNDARY.md:192-194` |
| Subsequent `.lock().unwrap()` on a poisoned mutex panics, is caught, reported as status 2 | test | `v04.poisoned-mutex-reports-panic` (`tests/suite/v04.lisp:74-89`; oracle `word_bag_poison` `tests/m1-handwritten/src/lib.rs:475-482`) |
| **§9 — Reload and unloading** | | |
| The loader never calls dlclose; old generations stay mapped forever | test | `m6.captured-wrapper-gate` (`tests/suite/m1.lisp:259-279`): old-gen wrapper+handle callable post-reload (`:273`); no dlclose/FreeLibrary anywhere in `lisp/src` |
| One leaked mapping per reload (zero in production) — a deliberate, accepted leak | UB-by-design | `BOUNDARY.md:198-200`; `lisp/src/crate.lisp:3-6` |
| Persisting mappings make TLS destructors, `std::thread`, and stale-generation frees safe | test | `m6.reload` (`tests/suite/m1.lisp:254`: stale handle freed via birth-gen shim); TLS-destructor half rides on no-dlclose, untested directly |
| Every load dlopens a unique copy of the artifact, defeating dlopen path caching | runtime-check | `lisp/src/crate.lisp:91-100,268-272` (counter+timestamp copy name, `uiop:copy-file`), `:305` (dlopen the copy) |
| Older cache copies are unlinked; live mappings keep the inodes alive | test | `v04.cache-sweep-spares-other-processes-fresh-copies` (`tests/suite/v04.lisp`), `v08.cache-sweep-removes-copies-of-exited-processes` (`tests/suite/v08.lisp`, POSIX); mechanism `lisp/src/crate.lisp` (`%sweep-crate-cache`, invoked from `%commit-generation`); a load that does not commit deletes its own copy (`v06.failed-load-leaves-no-cache-copy`) |
| A truncated or corrupt artifact is refused before `dlopen`, on the load and the restore path | test | `v07.truncated-artifact-is-refused` (`tests/suite/v07.lisp`: a 60 % cut — every `PT_LOAD` present, the section table missing — is refused as "truncated", the registered crate and the cache untouched, the real artifact loads afterwards), `v07.header-only-artifact-is-refused-without-a-fault` (a 4,096-byte head in a subprocess; the log carries no `Signal 7`, `CORRUPTION WARNING` or bus error); mechanism `%check-artifact-shape` (`lisp/src/crate.lisp`), called by `%load-crate-locked` before `uiop:copy-file`, which `%restore-all-crates` also goes through; all twelve v0.6.0 release assets accepted, 36 cuts of them refused (v0.7 item 2); a stripped artifact is not a cut one — `v07.section-stripped-artifact-still-loads` clears the section table of the wordbag ELF as `llvm-objcopy --strip-sections` does and loads it |
| **§10 — Image dump / restore** | | |
| On restore the loader bumps the global session counter FIRST, before any reload | runtime-check | `lisp/src/crate.lisp:604-611` (`incf *session*` precedes the reload loop; hook registered `:647`) |
| Every pre-dump handle cell is invalid: signals `stale-handle-error`, never dereferences | runtime-check | `lisp/src/handle.lisp:37-52` (session gate in `cell-begin-call`); pinned by `m7.dump-restore` (`tests/suite/m1.lisp:328-332`) |
| Every captured wrapper closure of a dead session refuses (`crate-not-loaded-error`) | runtime-check | `lisp/src/codegen.lisp:573-578`; pinned by `m7.dump-restore` (`tests/suite/m1.lisp:335-339`) |
| Then each crate reloads from its recorded artifact path and all bindings regenerate | test | `m7.dump-restore` (`tests/suite/m1.lisp:326-327`: post-restore GREET works); mechanism `lisp/src/crate.lisp:612-623` |
| A crate whose reload failed on restore keeps no pointer into the dead mapping; its dump hook is not run | test | `v06.restore-failure-leaves-no-live-foreign-pointer` (`tests/suite/v06.lisp`: restore without the artifact, then run the dump hooks; the log must carry no memory fault); mechanism `%stub-crate` (`lisp/src/crate.lisp`) |
| Freeing a dead-session handle performs no foreign call | runtime-check | `lisp/src/handle.lisp:69-75` (`%maybe-foreign-free` session gate); m7 exercises explicit free + GC-finalizer path (`m1.lisp:333,340-345`) |
| No guardrail against dumping with live foreign threads; they vanish on restore, their state gone | UB-by-design | `BOUNDARY.md:238-243` |
| Thread-owning crates quiesce before a dump via the declared `:on-dump` hook (or the manual pattern) | runtime-check | `%run-crate-dump-hooks` + `%validate-on-dump`; tests `v04.on-dump-*` (every suite host), `fetch.dump-hook-quiesces`, `fetch.dump-restore-refuses`, `httpd.dump-hook-quiesces`, `httpd.stop-then-dump-restores` (CI: the `make test-fetch` and `make test-httpd` steps of the SBCL/Linux, CCL/Linux, SBCL/macOS and SBCL/aarch64 required jobs; on Windows the fetch step is required too, since 2026-12-04, and the httpd step is best-effort — it passes there since run 47290069840 (228 checks, `Fail: 0`), and its green streak is counted from that run). The hook runs on every dump attempt, including one the host then refuses — a Lisp thread still serving at dump time (SBCL refuses; CCL saved an image that faulted at exit) finds every server already stopped, so the order is: stop your pullers, then dump |
| **§11 — Manifest** | | |
| Manifest read hardened: `*read-eval*` nil, symbols land in a scratch package | runtime-check | `lisp/src/manifest.lisp:8-10,25-34`; test `fx.read-eval-blocked` (`tests/suite/m2.lisp:37-40`) |
| Grammar closed: keywords, strings, integers, lists, nil only — anything else rejected | runtime-check | `lisp/src/manifest.lisp:36-50` (`%sanitize`); test `fx.unknown-symbols-rejected` (`tests/suite/m2.lisp:42-44`) |
| `:schema` accepted only when <= supported form version (1) | runtime-check | `lisp/src/manifest.lisp:128-131`; test `fx.newer-schema-refused` (`tests/suite/m2.lisp:46-48`) |
| `:abi` must equal `abi_version()` exactly (loader exact-match + manifest/entry-point agreement) | test | `v06.abi-mismatch-refused` (`tests/suite/v06.lisp`; `tests/abi-fixture` answers 2 and is refused with expected 1, actual 2, nothing registered); mechanism `%open-and-verify` (`lisp/src/crate.lisp`) |
| `:target` checked against the host; unknown tokens pass | runtime-check | `lisp/src/manifest.lisp:106-121` + `lisp/src/crate.lisp:320-326`; test `fx.target-check` (`tests/suite/m2.lisp:82-89`) |
| Required keys and well-formed specs; any corruption signals a named `manifest-error` | runtime-check | `lisp/src/manifest.lisp:52-62,123-152`; tests `fx.missing-required-keys`, `fx.not-a-manifest`, `fx.bad-param-form` (`tests/suite/m2.lisp`) |
| `:errors` names become condition classes, subclasses of `rulisp:rust-error` | test | `m3.typed-conditions` (`tests/suite/m3.lisp:11-28`); mechanism `lisp/src/crate.lisp:359-361,443-445` |
| Load-bearing keys raise `:schema`; enhancement keys ride the ignore rule; a newer crate warns `rulisp-version-skew` on an older loader | test | `v05.newer-rulisp-warns` (`tests/suite/v05.lisp`); `%check-rulisp-version` (`lisp/src/manifest.lisp`); rule text §11 |
| Unknown keys are ignored everywhere; additive evolution is free | test | `fx.unknown-keys-ignored` (`tests/suite/m2.lisp:68-72`); getf-based parsing ignores by construction |
| Type vocabulary is closed: tokens outside it signal `manifest-error` at binding generation | runtime-check | `lisp/src/codegen.lisp:40-42,80-86,173-181`; test `fx.partial-generation-ban` (`m2.lisp:107-129`); macro side: trybuild `ui/bad_type.rs`; the previous release's loader refuses each token added since: `make compat` (`tests/compat/new-tokens.lisp`) |
| `(:option T)`: leading uint8 present flag; value meaningful only when present; Lisp NIL ↔ None | test | `v02.option-result` + `v02.option-param` (`tests/suite/v02.lisp:52-62`); mechanism `codegen.lisp:280-301,462-483`, `ffi.lisp:275-285` |
| `(:option T)` with `:bool` inner is rejected (nil ambiguity) | compile-error | `crates/rulisp-macros/src/lib.rs:250-254` (param), `385-389` (result) |
| `(:option :bool)` rejected by the loader too (hand-written manifests) | runtime-check | `option-inner` (`lisp/src/codegen.lisp`), both param and result branches; test `v04.option-bool-rejected-by-the-loader` |
| `(:vec S)`: S scalar only; len counts ELEMENTS; freed via `dealloc(ptr, len*sizeof(S), alignof(S))` | runtime-check | `lisp/src/codegen.lisp:80-86,332-346`; `crates/rulisp-runtime/src/lib.rs:195-206`; test `v02.vec-roundtrip` (`v02.lisp:69-81`) |
| `:bytes` = exact `:string` convention minus UTF-8 validation; empty transfer at len 0 | test | `v02.bytes-in`/`bytes-roundtrip`/`bytes-alloc-pairing` (`tests/suite/v02.lisp:10-39`); no-validation path `crates/rulisp-runtime/src/lib.rs:227-242` |

## Verification notes

- Every `file:line` above was read and confirmed against the working tree — first in v0.4, again in v0.6 (item 14: 110 line ranges had drifted with the code and were re-anchored; every named test still exists), and again in v0.8.1 (every named test still exists; sixteen ranges in fourteen rows were re-anchored: the eight `tests/suite/m2.lisp` ranges that the 11-line helper of 33c5920 (2026-09-30) had moved, three `lisp/src/manifest.lisp` ranges that sat one line early, two ranges written without their file name that still carried their v0.6 lines (the `&mut`/by-value receiver checks in `crates/rulisp-macros/src/lib.rs` and `Callback::from_raw` in `crates/rulisp/src/lib.rs`), a `tests/suite/v02.lisp` range that ran one test past the three its row names, a `tests/suite/m1.lisp` range that ran across a test standing between the two its row names, and the receiver's lifetime check in `crates/rulisp-macros/src/lib.rs`, cited one line short of its block's end; and the signal-ownership row's fourth cell — its Where text as a GAP row, left behind when 5241783 (2026-09-02) made it a test, and shown by no renderer of a three-column table — was folded into its Where cell: the `Client::shutdown` citation kept, the clause that nothing enforces the norm dropped). Two citations in the input were corrected in v0.4 (the oracle manifest static and the stored-callback dead-id branch); both have been re-anchored since and the table carries today's lines. In 0.8.2 the `// SAFETY:` comments added to `crates/rulisp/src/lib.rs`, `crates/rulisp-runtime/src/lib.rs` and `crates/rulisp-macros/src/lib.rs` moved lines in all three, and the 31 rows citing them were re-anchored by the insertions' line map: each cited line is the line it was before.
- The five GAP rows of the first sweep (`on_dump`, cross-library tests, the general signal audit, loader-side option-bool validation, the Windows audit) have all since become tests; the last, the Windows half of the signal audit, in v0.6. `grep -c '^|.*GAP' BOUNDARY.md` is 0.
- Test spot-checks (fail-if-broken confirmed): `fx.unknown-keys-ignored`, `m5.callback-condition-identity` (eq-identity assertion), `m4.free-vs-in-flight` (live-count timing assertions), `v02.bytes-alloc-pairing` (LIVE_ALLOCATIONS drift), `m7.dump-restore` (subprocess exit-code + RESTORE-OK), plus all seven new v0.4 tests.

