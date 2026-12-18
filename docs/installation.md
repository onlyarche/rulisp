# Installation

Setting up rulisp on Linux, macOS and Windows: toolchains, Lisp-side
dependencies, and how to verify the install.

## What you need and why

| Dependency | Why | Verified with |
|---|---|---|
| Rust toolchain (`cargo`, `rustc`) | builds glue crates; invoked by `rulisp:use-crate` at development time only — loading the `rulisp` system itself needs no Rust | 1.78 or newer (the MSRV, checked in CI on exactly that toolchain); the other CI jobs build with the current stable |
| A Common Lisp | the host | the support table in [README §Status](../README.md#status) — the CI-required matrix: SBCL 2.6.0 on Linux x86-64 and 2.2.9 on aarch64 (Ubuntu 26.04's and 24.04's packages), and Homebrew's and Chocolatey's current SBCL on macOS and Windows (2.6.11 on 2026-12-18); Clozure CL 1.13 and ECL 24.5.10 (Ubuntu 26.04's, a develop snapshot of 2025-09-14) on Linux x86-64 |
| Quicklisp | pulls the CL dependencies | current dist |
| CL libraries: `cffi`, `babel`, `trivial-garbage`, `bordeaux-threads` (+ `fiveam` for the test suites) | FFI, UTF-8, finalizers, locks | Quicklisp dist versions |
| C toolchain (linker) | Rust needs a system linker | gcc / Xcode CLT / MSVC build tools |

## Linux (Debian/Ubuntu shown; adjust the package manager elsewhere)

```sh
# 1. system pieces: Lisp + linker for Rust
sudo apt update
sudo apt install -y sbcl build-essential curl

# 2. Rust (user-local, ~/.cargo)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# 3. Quicklisp (skip if you already have ~/quicklisp/)
curl -sO https://beta.quicklisp.org/quicklisp.lisp
sbcl --non-interactive --load quicklisp.lisp \
     --eval '(quicklisp-quickstart:install)' \
     --eval '(ql:add-to-init-file)'
rm quicklisp.lisp
```

Optional second implementation, Clozure CL:

```sh
curl -sL https://github.com/Clozure/ccl/releases/download/v1.13/ccl-1.13-linuxx86.tar.gz | tar xz -C "$HOME"
# binary: ~/ccl/lx86cl64
```

Optional third implementation, ECL — the distribution package, as in
CI. Callbacks need a C compiler there (rulisp compiles their
trampolines natively, [README §Status](../README.md#status)); the
`build-essential` of step 1 provides one:

```sh
sudo apt install -y ecl
```

musl-based distros (Alpine): glibc-built artifacts won't load; the usual
advice is to build glue crates with the musl target and
`-C target-feature=-crt-static`. Untested here — nothing in this
repository's CI covers musl.

## macOS

> Status: CI-verified on macOS arm64 with SBCL (full suite green). On Apple Silicon use SBCL:
> Clozure CL 1.13, the version CI tests, has no native arm64 macOS build (1.14 has one, untested here).

```sh
# 1. linker (if you don't have Xcode CLT yet)
xcode-select --install

# 2. Lisp + Rust
brew install sbcl
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# 3. Quicklisp — same as Linux
curl -sO https://beta.quicklisp.org/quicklisp.lisp
sbcl --non-interactive --load quicklisp.lisp \
     --eval '(quicklisp-quickstart:install)' \
     --eval '(ql:add-to-init-file)'
rm quicklisp.lisp
```

macOS notes:
- Locally built dylibs are ad-hoc signed by the linker automatically —
  nothing to do. Only dylibs *downloaded from the network* get quarantined
  by Gatekeeper (see docs/distribution.md); `use-crate` builds locally, so
  this doesn't affect development.
- rulisp loads libraries by absolute path, so SIP's stripping of
  `DYLD_LIBRARY_PATH` is irrelevant.

## Windows

> Status: CI-verified on Windows x86-64 with SBCL (full suite green).

Install [SBCL](http://www.sbcl.org/platform-table.html) (or
`choco install sbcl`), a Rust toolchain from <https://rustup.rs>, and
Quicklisp as above. Notes:

- Artifacts are `<name>.dll` — cargo drops the `lib` prefix on Windows —
  and `load-blob-crate` looks for `<name>-windows-x86_64.dll`.
- A loaded DLL is locked, so an artifact cannot be overwritten in place.
  rulisp already loads a uniquely named copy per generation, so
  `use-crate`/`reload-crate` work anyway; stale copies in the cache are
  swept on a later run.
- Check the repository out with LF endings (the shipped `.gitattributes`
  does this): the manifest fixtures are byte-compared, and a CR inside a
  Lisp format string breaks its line continuations.
- CI runs `make test-httpd` on Windows best-effort: it passes there
  since run 47290069840 ([README §Status](../README.md#status),
  docs/stability.md §5). `make test-m4` and `make test-fetch` are required
  of the Windows job (its `full gate` and `fetch suite` steps).

## Getting rulisp

rulisp is on Ultralisp (Quicklisp itself is planned for 1.0):

```lisp
(ql-dist:install-dist "http://dist.ultralisp.org/" :prompt nil)  ; once
(ql:quickload :rulisp)
```

Step 3's `(ql:add-to-init-file)` wrote SBCL's init file only: in an ECL
or Clozure CL REPL, evaluate `(load "~/quicklisp/setup.lisp")` first.

The dist polls GitHub on its own schedule and can lag a release by days
(`sh tools/check-dist.sh` in a checkout says which version it serves);
to be sure of the version you loaded, ask
`(asdf:component-version (asdf:find-system :rulisp))`, or track the
repository directly as below.

To track the repository instead, clone into Quicklisp's `local-projects`
(ASDF finds `lisp/rulisp.asd` there automatically):

```sh
git clone https://github.com/onlyarche/rulisp ~/quicklisp/local-projects/rulisp
```

then:

```lisp
(ql:quickload :rulisp)   ; pulls cffi/babel/trivial-garbage/bordeaux-threads
```

Alternative without `local-projects` — point ASDF at the checkout
(e.g. in `~/.sbclrc`):

```lisp
(push #p"/path/to/rulisp/lisp/" asdf:*central-registry*)
```

## Verify the installation

Smoke test (builds and loads the bundled `rx` example, a wrapper of the
`regex` crate — first build downloads crates.io deps):

```lisp
(ql:quickload :rulisp)
(rulisp:use-crate (asdf:system-relative-pathname :rulisp "../examples/rx/"))
(rx:regex-count (rx:make-regex "[0-9]+") "1 22 333")   ; => 3
```

`examples/rx/`, like the other examples and their Lisp veneers, is a
pattern to copy, not a frozen surface (docs/stability.md §8).

Full test gates, from the repository root:

```sh
make test-m4                          # every suite but fetch and httpd, on SBCL
make test-ccl CCL=~/ccl/lx86cl64      # same suites on Clozure CL (Linux)
ecl --norc --load tests/run-m4.lisp   # same suites on ECL (Linux)
make test-ecl-program                 # builds and runs an ECL program-op executable
make test-fetch                       # the async HTTPS example (hermetic)
make test-httpd                       # the HTTP server example (hermetic)
make bench                            # boundary throughput
cargo test --workspace                # manifest golden + compile-fail tests (current stable)
```

ECL exits 0 even from its debugger: on the `ecl` line read the suite's
`Pass:`/`Fail:` summary, as CI does, not the exit status.

## Runtime facts worth knowing

- **cargo discovery**: `use-crate` looks at `$RULISP_CARGO`, then
  `~/.cargo/bin/cargo`, then `cargo` on PATH. A build failure signals
  `rulisp:build-error` carrying cargo's stderr — a cargo that cannot be
  run at all is a `build-error` too, carrying the host's message — with a
  `retry-build` restart that looks cargo up again: install it, or set
  `RULISP_CARGO` from the debugger, and retry.
- **Release builds**: `(rulisp:use-crate dir :profile :release)`.
- **Other `use-crate` keywords**: `:features '("name" …)` passes
  `--features name,…` to `cargo build`, and `:package "NAME"` names the
  package the bindings are generated into when the crate is first
  loaded (default: the crate name, upcased).
- **Reloading**: `(rulisp:reload-crate "name")` runs no cargo. It loads
  the artifact again from where it was loaded: a new copy, a new
  dlopen, regenerated wrappers, generation + 1. Handles of the older
  generation signal `rulisp:stale-handle-error` on use and can still
  be freed. After editing Rust, call `use-crate` again instead — it
  rebuilds, then reloads.
- **Library cache**: every load dlopens a unique copy under UIOP's
  cache directory — `~/.cache/rulisp/` on Linux and macOS,
  `%LOCALAPPDATA%\cache\rulisp\` on Windows; `$XDG_CACHE_HOME` overrides
  on every OS. Older copies are swept automatically; `make clean-cache`
  removes the directory on request (`make clean` cleans the checkout
  only — the cache is shared with other checkouts and running images).
- **Loading rulisp itself never runs cargo** and opens no foreign
  libraries — cargo is needed only when you `use-crate` a glue crate.

## Troubleshooting

| Symptom | Likely cause | Fix |
|---|---|---|
| `rulisp:build-error` whose stderr says cargo could not be run | Rust not installed / not on PATH | install rustup, or set `RULISP_CARGO=/path/to/cargo`, then invoke `retry-build` |
| `rulisp:crate-not-loaded-error` with a dlopen message | artifact for the wrong platform, or missing system libs | rebuild on this machine (`use-crate`), check the message |
| `rulisp:abi-mismatch-error` "not a rulisp crate" | the cdylib wasn't built with `rulisp::module!` | add the `module!` block; check the crate name matches |
| `rulisp:abi-mismatch-error` "different target" | artifact built for another arch/OS | rebuild locally |
| Rust compile error `rulisp requires panic = "unwind"` | `panic = "abort"` in a Cargo profile | remove it — it would let a panic kill the Lisp image |
| A `; note: ... unknown type` on first use (SBCL) | harmless forward-reference note from the compiler | ignore |
