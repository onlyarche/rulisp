# Stability: the four surfaces, and what 1.0 means

rulisp has four independently versioned surfaces. A change is "breaking"
only with respect to a surface, and each surface has its own rule. This
page is the contract for all four; BOUNDARY.md is the normative text for
one of them (the C ABI) and §12 there is the evidence that every claim it
makes is enforced.

## 1. The four surfaces and what breaks them

| Surface | Where it lives | Breaking means |
|---|---|---|
| **Rust API** — `#[rulisp::export]`, `#[rulisp::handle]`, `rulisp::module!`, their attribute grammar, `Error`, `Callback`, `StoredCallback`, `HandleType`, `Inbox`, `SendError`, `Closed`, `inbox::WAIT_CAP_MS`, the `prelude` | crates.io: `rulisp`, `rulisp-macros`, `rulisp-runtime` | a glue crate that compiled stops compiling, or compiles to a different manifest/shim — save a soundness fix (§4), which may refuse a shape whose shim could be undefined behaviour (0.8.2: a constructor whose value is not its declared handle type, an `async` one's future among them; 0.9.0: a handle type `module!` does not list, a type named like a scalar that is not it) |
| **Lisp API** — the symbols `lisp/src/package.lisp` exports, pinned in `tests/golden/lisp-api.sexp` (`use-crate`, `load-crate`, `load-blob-crate`, `reload-crate`, `free`, `callback`, the condition classes and their readers, …) | ASDF system `rulisp` | a call that worked signals, returns a different type, or a documented condition class stops being signaled where it was |
| **Manifest schema** — the s-expression a cdylib embeds (`:schema`, `:functions`, `:handles`, type tokens, `:on-dump`, …) | BOUNDARY.md §11 | a manifest a released macro emitted no longer loads, or a token's meaning changes |
| **C ABI** — symbol naming, status codes, `last_error`, buffer ownership, handle and callback wire | BOUNDARY.md §1–§10, `abi_version()` | anything §1–§10 says, changed |

`rulisp-runtime`'s helper functions (`str_arg`, `handle_new`, …) are an
implementation detail of the macros, not a surface: only generated code
and the hand-written ABI oracle call them, and they may change in any
minor. Until 1.0 hides them, though, the semver job checks them like
the rest — hiding is the 1.0 major's first commit, and what the tool
makes of it was measured in advance (docs/design/v10-plan.md: hiding
the `rulisp::runtime` re-export alone is invisible to it; hiding the
runtime crate's items is what needs the major).

The Lisp surface's gate: `v06.exported-api-golden` compares the export
list, each symbol's kind, the classes' superclasses and the functions'
lambda lists with `tests/golden/lisp-api.sexp` on every host. An
additive change regenerates the golden in the same commit (from SBCL,
`(rulisp/test::write-lisp-api-golden)`) with a CHANGELOG line; a removal
or a changed signature fails the test and does not land in a minor.

The Rust surface's gates: `cargo-semver-checks --release-type minor`
(`patch` in a patch cycle) against the latest crates.io release in the
`cargo tests` CI job (the tree stays at the released version until a
release, so it asks whether this tree breaks a consumer of it); the manifest
byte gates `fx.golden-manifest` and `manifest_matches_golden`; and
`make test-m2` against the hand-written ABI oracle.

The previous release is the yardstick, on every push: `make compat` in
the SBCL/Linux CI job loads this tree's crate with the previous release's
loader, checks that it refuses each type token added since (§7) and that every export the previous release had is still in
this tree's Lisp API golden with the same kind, superclasses and lambda
list (`tests/compat/api-subset.lisp` — an addition passes, a removal or
a changed signature fails by name), and runs the previous release's test
suite against this tree's loader through an assembled `rulisp.asd` (this
tree's loader files, the previous release's tests). When that old suite
fails, the rule is: a test that reaches `rulisp::` internals is recorded
by name with its reason (`tests/compat/skipped-internal.txt`) and not
counted; a failure through an exported symbol is a break and does not
land in a minor. One test is recorded today: the previous release's suite
asserts that the crate it loads was built with the loader's own version,
which stops being true in the compat tree at every version bump.

## 2. Versions

- The three crates and the ASDF system **share one version** and are
  released together (0.8.2 everywhere today). A glue crate built against
  `rulisp = "0.x"` loads under the `rulisp` ASDF system of the same 0.x.
- Pre-1.0 semver: a **minor** (0.x → 0.x+1) may break the Rust API or the
  Lisp API, with the change and its migration named in CHANGELOG.md; a
  **patch** neither breaks nor adds to either.
- The **C ABI** is a named integer, `abi_version()` = 1 since 0.1.0, exact-
  match checked by the loader. It has not changed and every feature since
  has been wire-additive. Bumping it is a major event, not a minor one.
- The **manifest schema** is a named integer too (`:schema` = 1). The
  loader accepts any schema ≤ the one it knows; adding a key never bumps it
  (BOUNDARY §11's ignore-unknown-keys rule). See §7 for which keys are
  allowed to ride on that rule.

## 3. Deprecation

Policy only — nothing is deprecated today. Reviewed for 0.6, 0.7, 0.8 and
again for 0.8.2: no rename or removal found necessary — 44 of the 47 exports
are used by README, BOUNDARY, the quickstart, the suite or the fetch and
httpd veneers (0.8.2's `v08.condition-readers` reads the eleven condition
readers); the other three (`rulisp-error`, `invalid-handle-error`,
`crate-name`) are two condition superclasses and an accessor, pinned by the
golden (docs/usage.md §Handling conditions names the protocol) — the 0.8
review counted them where the earlier reviews had written "every export";
argument conventions are consistent (paths positional, `:package`
keyword throughout); and a class name in a `handler-case` cannot be
staged by a style-warning anyway. 0.6's one tightening, the undocumented
`(setf crate-generation)`, was a §4 soundness fix; 0.7 and 0.8 added and
removed no export (`lisp/src/package.lisp` and its golden are unchanged
since the 0.6.0 tag).

- Rust: `#[deprecated]` for at least one minor before removal, with the
  replacement in the note.
- Lisp: a `style-warning` at first use, for at least one minor, with the
  replacement in the text.
- Manifest tokens are **never removed** while the schema number stands:
  a token a released macro once emitted keeps loading.
- The C ABI is not deprecated; it is bumped (§2), and the loader refuses
  the old number with `abi-mismatch-error`.

## 4. Supported versions

The latest release only, while pre-1.0 (SECURITY.md). A soundness or
security fix ships as a new release and the affected versions are yanked
from crates.io (0.1.0–0.2.1 were, for issue #1); the ASDF system is not
"yanked" — fix forward and say so in CHANGELOG.md.

## 5. Host support

A host is supported exactly when it is a **required** CI job, and
"required" is checked, not just named: the release job refuses to attach
assets to a tag whose commit does not have every `(required)` job,
`MSRV` and `cargo tests` green (`tools/required-ci-green.sh`,
docs/releasing.md step 4).
The one
support table lives in [README §Status](../README.md#status) and equals
the required jobs in `.github/workflows/ci.yml`; a **best-effort** job
(none today — SBCL on Linux aarch64 was the last, promoted 2026-09-30)
runs on every push without being required and is not a supported host
until promoted. Everything else (LispWorks,
Allegro, ABCL, other architectures) is untested and unclaimed.

**Tiers (since 0.8).** Every required job keeps running what it runs
today; the tiers decide what a *new* feature must reach.

- **SBCL is tier 1.** Every feature works on it on all four platforms; the
  fetch suite is required on all four (on Windows since 2026-12-04), the
  httpd suite on Linux x86-64, aarch64 and macOS; Windows runs httpd
  unrequired: it passes there since CI run 47290069840 (228 checks), and its green streak is counted from that run (README §Status). Design decisions and measurements are made on SBCL.
- **CCL is tier 2.** A feature reaches CCL when it can be written with
  the portable libraries rulisp already depends on (CFFI,
  bordeaux-threads, trivial-garbage, UIOP) and standard Common Lisp. A
  feature that would need CCL-specific code ships for SBCL only, and its
  documentation says so.
- **ECL is tier 3.** It keeps the core: loading, calls, handles,
  conditions, reload, and `program-op` delivery. New features are not
  promised there. Foreign-thread stored callbacks are already
  unsupported on ECL (BOUNDARY.md §7).

A feature that is tier 1 only is named in CHANGELOG.md and on its page,
and its tests skip the other hosts with a reason.

Promotion and demotion follow the procedure written into
`.github/workflows/ci.yml`: a job becomes required after a documented
green streak with the platform's deployment path exercised; it is demoted
in **one** commit that restores `continue-on-error`, links the failing
run, records the cause in ROADMAP.md, and downgrades the wording in
CHANGELOG.md and README.md from "supported" to "best-effort" — never by
quietly flipping the flag.

## 6. Minimum supported Rust version

The declared `rust-version` in the three `Cargo.toml`s is the MSRV —
**1.78**, the oldest cargo that reads this repository's lockfile. The
`MSRV` CI job installs exactly that toolchain and checks the three crates
plus the `wordbag` example, so the code the macros generate is held to it
as well. Raising it is a **minor**, named in CHANGELOG.md.

## 7. Manifest keys: which may ride the ignore-unknown-keys rule

A new manifest key is either an **enhancement** — an older loader that
ignores it still runs the crate correctly (`:doc`, `:rulisp-version`) —
or **load-bearing**: a crate that declares it is not correct without it.
`:on-dump` is load-bearing (a 0.4 crate's dump hook silently never runs on
a 0.3 loader; BOUNDARY §10). The rule: a load-bearing key raises
`:schema` in the release that introduces it, so an older loader refuses
the crate instead of mis-running it; an enhancement key does not. (Item 5
of the v0.5 plan applies this rule and adds the informational
`:rulisp-version` key with a `style-warning` on loader/crate skew;
`:on-dump` keeps `:schema` 1 because raising it retroactively would refuse
every 0.5 crate on the 0.4.0 loaders that support it fully.)

A new **type token** needs no bump. It stands where an older loader reads
a `:type` or a `:result`, the vocabulary there is closed (BOUNDARY §11),
and so that loader refuses the crate with a `manifest-error`, before any
export is called. This holds only for what the older
loader does refuse: a token it accepts with another meaning is a change
of wire, and anything carried in a key is under the rule above.
`make compat` shows the previous release's loader each new token
(`tests/compat/new-tokens.lisp`).

## 8. What 1.0 promises, and its exit criteria

1.0 means: the four surfaces above are frozen under the rules above for
the whole 1.x line — a glue crate written against 1.0, and a Lisp
application written against 1.0, keep working on every 1.x without
change. The examples are not among the four: they, their packages and
Lisp veneers (`web:`, `http:`, `wasm:`, `rx:`, …) are patterns to copy,
not a frozen surface. Exit criteria, all checkable:

1. `abi_version()` still 1, unchanged since 0.1.0. Checked:
   `tools/check-1.0.sh` greps the constant on both sides.
2. The v0.5 plan's items shipped (docs/design/v05-plan.md; item 10 is
   optional).
3. One full release cycle after v0.5 with **no** break on any surface —
   the deprecation policy exercised only if something turns out to need
   it. Checked: `make compat` (§1) on every push, the pinned release
   asset loaded with `load-blob-crate` in the same job, and
   `v06.abi-mismatch-refused` for the ABI gate.
4. Every user-facing claim in README and docs/ cites a test, a CI job or a
   benchmark row, or is gone (v0.5 item 11), and BOUNDARY §12 has no gap.
   Checked: `grep -c '^|.*GAP' BOUNDARY.md` is 0 and docs/claims.md's
   footer says 0 unverified.
5. The Quicklisp prerequisites in §9 met. Checked: the dist dry run in
   CI; the submission itself is the 1.0 decision.

`make check-1.0` (`tools/check-1.0.sh`, run by the MSRV CI job) holds
the mechanical part of criteria 1, 3, 4 and 5 — the ABI constants, the
gates by name, the export count against the golden, the GAP count, the
register's footer, the dry-run step — so a criterion cannot lapse
quietly. Status as of 0.8.2: 1 holds; 2 shipped; 3 holds — three
cycles (0.6, 0.7, 0.8) and the 0.8.1 and 0.8.2 patches with no break
on any surface; 0.7 and 0.8.1 moved none at all, 0.8 moved one,
additively — the Rust API gained `rulisp::Inbox` — and 0.8.2's one
move is a §4 soundness fix, which §1 does not count as a break: a
constructor whose value is not its declared handle type, an `async`
one among them, stopped compiling (CHANGELOG's surfaces paragraphs);
4 holds as checked, though BOUNDARY §5 names a known hole, handle
types told apart by name, that 0.9.0 closes; 5 mechanical part
holds — the tarball is down to one `.asd` — and the submission waits
for 1.0, which is not scheduled. What a 1.0.0 commit would contain is
written down and measured: docs/design/v10-plan.md.

## 9. Quicklisp prerequisites (listed, not scheduled)

Submission is a 1.0 decision. What it needs, so nothing is discovered at
the last minute:

- A tagged release with attached, audited artifacts for every required
  host (v0.5 item 8).
- `(ql:quickload :rulisp)` succeeds **without cargo on PATH** — loading the
  system opens no library and runs no toolchain; cargo is needed only by
  `use-crate`. The SBCL/Linux CI job proves this on every push.
- The tarball has one `.asd`, `lisp/rulisp.asd`, and both systems it
  defines — `rulisp`, `rulisp/test` — load with no cargo reachable (the
  ECL smoke consumer's system file is a template, `.asd.in`, that its
  build script copies at test time: a dist that indexes every `.asd`
  would otherwise publish a test consumer) (`make dist-dryrun`,
  run by the SBCL/Linux CI job on a `git archive` of every push; a
  top-level `use-crate` anywhere in the tree would turn it red); only *running*
  `rulisp/test` needs cargo, because its tests build the examples
  (docs/installation.md).
- The examples are not part of the ASDF system and stay out of the dist.
- The manifest key-class rule (§7) in force, so a dist user on an older
  loader is refused rather than mis-run by a newer crate.

## Appendix: the claims register

Every capability, host and performance claim in README.md and the
docs/ pages, each with what enforces or demonstrates it — a suite test,
a trybuild case, a CI job or step, a bench row, or a code site — is
[docs/claims.md](claims.md), built by the v0.5 docs audit. It is a
separate file because it is long; the next audit is
a diff of that file against the pages. A claim it marks **unverified**
is worded as such on its page.
