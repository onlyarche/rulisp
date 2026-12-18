# Roadmap

## 1.0 — the freeze (not scheduled)

What a 1.0.0 commit would contain, measured in advance with
cargo-semver-checks, the release-day sequence, the commit that opens
1.1 and the Quicklisp issue text:
[docs/design/v10-plan.md](docs/design/v10-plan.md). 1.0 has no plan
date and no open cycle: it is the release the maintainer makes when
they judge the project complete (said 2026-12-03). Until then the plan
stays the description of that commit.

## v0.8.2 — the carried backlog, the part that needs no decision (next)

A patch (docs/stability.md §2): nothing on the four surfaces moves. No
Rust API item is added, removed or changed (cargo-semver-checks against
crates.io 0.8.1, run as a `patch` for the cycle), the Lisp API golden's
47 rows stay byte-identical to v0.8.1 (`git diff --quiet v0.8.1 HEAD --
tests/golden/lisp-api.sexp lisp/src/package.lisp` exits 0 today and
must at the tag), ABI 1 and `:schema` 1 stand. What the cycle does is
what the 2026-12-03 re-verification of the carried backlog found: the
100 items earlier reviews left open were re-read against the tree at
5d2fbb8 — 21 already fixed, 79 live — and this patch takes the live
ones that need no maintainer decision. They are of four kinds: a test
that does not reach what its name says, or a behaviour no test reads;
a failing step CI reports as green; a release gate that trusts one API
call; workflows whose actions and network fetches float. Docstrings,
comments, tests, tools, CI and documents change, and five Cargo.toml
files gain a `[lints.clippy]` table (item 20); no export, no public
Rust item, no manifest key. One fix changes the loader's code:
lisp/src/ffi.lisp's three marshalling helpers take the function's name
and codegen.lisp passes it, so `invalid-argument-function-name` names
the function for a refused octet sequence or `:vec` element, where
0.8.1 gave NIL (item 12 (h); the helpers are internal, and no export
changes). Two examples' code changes: examples/httpd's server gets a
lingering close (item 14), and examples/wasm moves to wasmi 0.51 while
Cargo.lock moves the release assets' dependencies past their known
advisories (item 17). Items 13 to 24 are the exception to
the heading: each was decided by the maintainer and added to this patch
— 13 to 15 on 2026-12-04 (the WASI pins, the Windows httpd fix, the
Windows fetch step required), 16 to 24 on 2026-12-18. The cycle is
open (opened by 2b7e163 on 2026-11-24 under 1.0's name; re-labelled
0.8.2 on 2026-12-03, when the maintainer said 1.0 has no plan and no
date): its gates compare against v0.8.1 throughout — the Makefile's
`PREV`, ci.yml's compat step and both `gh release download` lines — and
the pins move to v0.8.2 when it ships. No plan file: a patch's items are
listed here.
The dist, recorded and left alone: on 2026-12-03 `sh tools/check-dist.sh`
printed `ultralisp serves rulisp 0.8.0
(onlyarche-rulisp-20261112173124.tgz), not 0.8.1`; the Ultralisp
project page shows the last check failed inside Ultralisp's own `qlot
update` step (`CALL-WITH-FRESH-QUICKLISP`), before any rulisp code
loads; and of the 2,149 archives in the dist's release index (dist
version 20261202052000) none was built after 2026-11-19. That is
outside the tree, and nothing in the tree changes for it.
Budget 6 S + 6 M, plus three S added on 2026-12-04 (items 13-15) and
nine on 2026-12-18 (items 16-24); item 12 holds one more S, reserved
for what the review finds.

1. ✅ **Open the cycle on the right name.** CHANGELOG.md's `## Unreleased (1.0 development)` → `(0.8.2 development)`; the 1.0 section's heading loses "(next)", says 1.0 is not scheduled, and its "cycle is open" sentence moves into this section; each sentence that scheduled 1.0 states the rule instead — the comment above the Rust API gate in .github/workflows/ci.yml (six lines kept, `release-type: patch` untouched), docs/stability.md §1 and §8, docs/releasing.md step 9, docs/design/v10-plan.md's status line, §2 step 4 and §4; v10-plan §5 gains the bullet that httpd ships source-only with the adversarial pass unrun; the dist record above. Acceptance: `git grep -n '1\.0 development' CHANGELOG.md` empty; this section's list carries 11 ☐ and 1 ✅; `git grep -n -i adversarial docs/design/v10-plan.md` prints one line in §5; `wc -l .github/workflows/ci.yml` = 374 as before; `make check-versions check-1.0` (S). Done 2026-12-03 by the commit that adds this section. Evidence: `git grep -n '1\.0 development' CHANGELOG.md` prints nothing; `git grep -c '^[0-9]*\. ☐' ROADMAP.md` went from 1 (v0.8 item 5) to 12; ci.yml keeps 374 lines and parses to the same YAML as its parent (comment lines only); `make check-versions check-1.0` pass (47 exports = 47 golden rows, 0 unverified); the golden check above exits 0. The dist's numbers were read that day: `sh tools/check-dist.sh` exited 1 with the line quoted above, and the release index of dist version 20261202052000 lists 2,149 archives, the newest stamped 20261119045423. The gates were already at v0.8.1 (2b7e163) and stay. History is left as written: the v0.8.1 section gained one sentence naming 2b7e163 and this item, nothing else.
2. ✅ **Small truths: a test header's count, an undeclared dependency in a test, a register row that rots.** crates/rulisp/tests/compile_fail.rs:1 says "the five forbidden shapes" over ten ui cases and loses the count; tests/suite/httpd.lisp's one `alexandria:flatten` becomes a local function, so lisp/rulisp.asd's test system (`#:rulisp #:fiveam`) names everything the suite uses; the docs/claims.md row on crates.io hosting the three crates keeps its dated index reading as history and stops quoting the release's own pin, which is stale at every release. Acceptance: `git grep -n 'five forbidden' crates/` empty; `git grep -n 'alexandria:' lisp tests examples` empty; `git grep -n 'requires rulisp-macros/rulisp-runtime 0\.8\.0' docs/claims.md` empty; `make test-httpd` green; `git diff --stat` touches nothing under crates/*/src or tests/golden (S). Done 2026-12-03 by the commit that marks this item. The header reads "the forbidden shapes each fail to COMPILE"; `cargo test -p rulisp --test compile_fail` under cargo 1.100.0: `test ui ... ok`, no `.stderr` touched. tests/suite/httpd.lisp has a five-line `flatten` above `doc-hello-form`, and `httpd.veneer-hello` counts 8080 in what it returns; `make test-httpd`: 231 checks, 231 pass. Mutation on a scratch copy: with `flatten` dropping every atom the suite fails 1 of 231 — `httpd.veneer-hello`, "the hello names port 8080 once" — and the file was restored from the copy. The six added lines moved four citations in docs/claims.md (`httpd.veneer-respond-file` :1196 → :1202 in two rows, `httpd.stop-then-dump-restores` :1257 → :1263 in two rows with :1297/:1313 → :1303/:1319); BOUNDARY.md cites no line of that file. The crates.io row keeps "the index as cargo cached it on 2026-10-14 … 0.1.0–0.8.0" and says Cargo.toml:14-15 requires the two crates "at the release's own version"; the three acceptance greps print nothing; `make check-versions check-1.0` pass (589 rows, 0 unverified). Not measured: a load of `rulisp/test` on an image without alexandria — cffi and bordeaux-threads bring it in on every image that loads rulisp.
3. ✅ **Release gate script: resolve the SHA, retry the API.** tools/required-ci-green.sh takes a short SHA today and answers `release refused: no CI run for …`, and one failed `gh api` call refuses a release. Inside the lookup branch (so the `JOBS_TSV` self-test hook keeps accepting any token) the argument is resolved with `git rev-parse --verify "$1^{commit}"`, or refused with a message when it is not a commit, and the two `gh api` calls get three attempts with a pause; docs/releasing.md keeps `rerun-failed-jobs` as the fallback. Acceptance: `sh tools/required-ci-green.sh 2b7e163` reaches the verdict the full SHA does; `sh tools/required-ci-green.sh nonsense` exits non-zero naming the argument; under `JOBS_TSV` a file with a red `cargo tests` row exits 1 and an all-green one exits 0 (S). Done 2026-12-03 by the commit that marks this item. Inside `if [ -z "$TSV" ]` the argument goes through `git rev-parse --verify --quiet "$SHA^{commit}"`; where that fails (no checkout, or the commit is not in it) a full 40-hex SHA is taken as given and anything else exits 2 by name; the two calls go through one `api` function, three attempts five seconds apart, whose stdout carries only the attempt that succeeded. Evidence, against the live API with `GITHUB_REPOSITORY=onlyarche/rulisp` and gh 2.4.0 under dash: `sh tools/required-ci-green.sh 2b7e163` and the same with `2b7e1635545f9294b4b18e53221823618d55bb75` both exit 0 with byte-identical output ending `required CI jobs green on 2b7e1635545f9294b4b18e53221823618d55bb75 (8 jobs)` (run 45337156047), where the script as it was answered `release refused: no CI run for 2b7e163`, exit 1; `nonsense` → `release refused: 'nonsense' is not a commit in this checkout and not a full 40-hex SHA`, exit 2; from `/` the short SHA is refused the same way and the full one passes; an unknown 40-hex SHA still gets `no CI run`, exit 1. `JOBS_TSV`: that run's eight rows exit 0, the same rows with `cargo tests` set to `failure` exit 1 naming the job, token `deadbeef` both times, and the red case's output is byte-identical to the old script's. Retry, with a stand-in `gh` on PATH that fails its first N calls and then runs the real one: N=2 → exit 0 after 11 s, four calls, stdout identical to the clean run; N=3 → exit 1 after three calls, `gh api … failed three times`; the jobs call failing three times → exit 1 the same way; the old script exited 1 on the first failure.
4. ✅ **The two fetch tests reach their bound.** `fetch.ready-queue-is-bounded` makes more requests than READY_CAP (4096) on a private client, drains, and asserts 4096 remain with the oldest dropped; `fetch.dump-hook-quiesces` reads the thread count with the client alive and asserts a strict drop after the hook (Linux /proc; other hosts keep the skip); SECURITY.md and the claims rows that say no test reaches the cap cite the tests again. Timing the 2000 ms shutdown bound is not in this item. Acceptance: `make test-fetch` green; mutation on a scratch copy: READY_CAP at 8192 fails the first test, the hook's `shutdown_timeout` call removed fails the second; `git grep -n 'no test reaches the cap' SECURITY.md docs/claims.md` empty (M). Done 2026-12-03 by the commit that marks this. `fetch.ready-queue-is-bounded` makes 4200 requests on a private client (cap + 104; 5.7 s here on SBCL 2.6.11, two CPUs), drains, and asserts two things: 4096 ids came out, and the first is 105 — a private client numbers from 1 and each request settles before the next starts, so the test needs no `req-id` call and the docs/fetch.md sentence that only `fetch.progress-accessors` calls it stays true. `fetch.dump-hook-quiesces` does not assert the strict drop this item described: written that way (`Threads:` of /proc/self/status read with the client alive, `<` after the hook) it passed against a hook that stopped no runtime, because inside the suite some other thread of the process exits in that window (which one was not identified; alone in a fresh image the count stayed at 4). It counts instead the threads named `rulisp-fetch` — the name `Client::new` gives its runtime's threads — in /proc/self/task (`fetch-thread-count`), asserts at least one with the client alive, so a blind count cannot pass, and none after the hook; a host without /proc/self/task keeps the skip. Mutations on a scratch copy of examples/fetch/src/lib.rs, restored from the copy each time, `sbcl --load tests/run-fetch.lisp`: `READY_CAP = 8192` → `Fail: 2` (`ready queue held 4200 ids`, `the oldest id left is 1, not 105`); `pop_back` for `pop_front` → `Fail: 1` (the first-id check); the hook's `take()` and `shutdown_timeout` removed, so the runtime stays → `Fail: 1`, `2 of the 2 tokio threads survived the dump hook`. The acceptance's own mutation — only the `shutdown_timeout` call removed — passes, and rightly: the runtime taken out of the client is then dropped, and tokio's drop stops the worker threads as well; what that call adds is the 2000 ms bound, which no test times (not this item's). Restored: `cmp` with the copy clean, then `make test-fetch` `Did 134 checks … Pass: 134` (was 132; 16 s with the library built) and `make test-fetch-ccl` 134 of 134. SECURITY.md's two bullets and docs/claims.md's four rows cite the tests again with the mutation results; 24 further `tests/suite/fetch.lisp:N` citations in docs/claims.md and three bare `:N` ones moved with the file (+9 after the first test, +21 and +27 around the second). `git grep -n 'no test reaches the cap' SECURITY.md docs/claims.md` empty; `make check-versions check-1.0` pass. Not run here: the suite on macOS and Windows, where the thread count is skipped and the 4200 loopback requests are untimed, and on Linux aarch64.
5. ✅ **The eleven untested condition readers get a test.** One suite test, run by tests/run-m4.lisp on SBCL, CCL and ECL, provokes each condition through the existing fixtures and reads the eleven exported readers no test or example calls today (build-error-command, crate-not-loaded-name, invalid-argument-function-name, invalid-handle-function-name, rulisp-version-skew-built-with, -crate and -loader, rust-error-function-name, rust-panic-function-name, stale-crate-generation, stale-handle-generation), asserting the values docs/usage.md shows; the register rows for those readers cite the test instead of a dated hand evaluation. No export added. Acceptance: `git grep -n -w <name> -- tests/suite` prints a line for each of the eleven; `make test-m4` green; on the rows naming those readers docs/claims.md says neither "no suite test" nor "evaluated on SBCL 2.1.11 on 2026-11-17" (the other eleven "no suite test" rows are ten of fetch's and httpd's and one of the loader's (docs/claims.md:228, use-crate's `:package`), not this item's); the golden check above exits 0 (M). Done 2026-12-03 by the commit that marks this. `v08.condition-readers` (tests/suite/v08.lisp, 27 checks, appended to the suite whose header is "what a new user's first mistake should say"; no new file, so run-m4.lisp and rulisp.asd are untouched) provokes on wordbag: an Err (`rust-error-function-name` = "wordbag:parse-number"), a panic ("wordbag:always-panic"), a handle parameter given 5 (`invalid-argument-function-name` = "wordbag:word-bag-len"), a freed handle and one made before a `use-crate` reload (`invalid-handle-function-name`; `stale-handle-generation` the generation the bag was born in, `stale-crate-generation` that plus one and the crate's own), `reload-crate` of a name never loaded and `load-crate` of a path that does not exist (`crate-not-loaded-name` the down-cased name, and the path's namestring), a cargo that cannot be run (`build-error-command` one string beginning `<cargo> build --manifest-path …/Cargo.toml --target-dir `), a scratch directory with no Cargo.toml and then with a `[workspace]`-only one (command NIL, no `retry-build` restart, the loader's two messages), and a manifest saying 99.0.0 (the three skew readers: "x", "99.0.0", the loader's version). Found while writing it and left as it is: `invalid-argument-function-name` is NIL when the refusal is of an octet sequence or a `:vec` element (lisp/src/ffi.lisp's two `(error 'invalid-argument :message …)` carry no `:function-name`; `(wordbag:sum "abc")` → NIL), while the class's docstring says the reader tells "which call" — the test reads the name where the wrapper gives it and pins nothing for those two; making them carry the name, or the docstring say less, is a follow-up, not this item's. Mutations on scratch copies of lisp/src/{codegen,handle,build,crate,manifest}.lisp, each restored from its copy (`cmp` clean), the one test on SBCL: `:function-name` removed from the rust-error, the rust-panic, the handle-class invalid-argument and the freed-handle signal → `Fail: 1` each; the two generations swapped → `Fail: 3`; resolve-crate's `:name` given un-down-cased → `Fail: 1`; `:command cmd` (the list) → `Fail: 1`; scrape-cargo-name's first `:command nil` made a string → `Fail: 1`; `:built-with` and `:loader` swapped → `Fail: 2`; `:crate manifest` → `Fail: 1`. `make test-m4` `Did 743 checks … Pass: 743` (716 + 27); `make test-ccl` 743 of 743; ECL 26.5.5 `Did 723 checks … Pass: 723` (696 + 27). No present-tense sentence quoted the main suite's count (`git grep -n -E '\b(716|696)\b'` found it in neither the Makefile, ci.yml, README nor docs/ — only in v0.8's record below), so none is restated. docs/claims.md: the four rows of usage.md's condition paragraphs and the reader-table row cite the test; the rx and `fromat!` transcripts stay marked as hand runs (no suite loads rx; rustc's wording is pinned by no test), and 11 `no suite test` rows remain: ten fetch's and httpd's, and use-crate's `:package` (:228). The golden check exits 0; `make check-versions check-1.0` pass. Not run locally: macOS, Windows, Linux aarch64.
6. ✅ **The non-string panic payload pinned by a test.** tests/inbox-fixture (not a published crate, and not wordbag, which must stay identical to the oracle) gains an export that calls `std::panic::panic_any(7u8)`, and a v09 test asserts the message "panic (non-string payload)" (crates/rulisp-runtime/src/lib.rs); BOUNDARY §12's row drops "(branch untested)", its legend gains one sentence that a runtime-check or test row may state a limit in its cell, and the loader's docstring for `rust-panic-message` (lisp/src/crate.lisp, "a non-string payload reads as its type") is reworded in place to what the runtime does. Acceptance: `git grep -n 'branch untested' BOUNDARY.md` empty; `git grep -n -i panic_any tests` prints the fixture; `make test-m4` green; mutation on a scratch copy: the runtime's message string changed fails the test; `git diff --stat -- crates/` empty (M). Done 2026-12-03 by the commit that marks this. tests/inbox-fixture/src/lib.rs gains `panic_non_string` (`std::panic::panic_any(7u8)`, listed last in `module!`); `v09.non-string-panic-payload` (tests/suite/v09.lisp, 4 checks, appended) asserts a `rulisp:rust-panic`, the message `equal` to "panic (non-string payload)", the function name "inboxfix:panic-non-string", and that the crate still answers. lisp/src/crate.lisp's docstring for `rust-panic-message` reads `(one that is not a string reads "panic (non-string payload)")`, edited on its own line (no line moves; the golden and package.lisp are untouched). BOUNDARY §12: the row cites the test in place of "(branch untested)", and the legend ends with the sentence that a runtime-check or test row may state a limit in its cell and is not a GAP for it, which owns the `refuse_reentry` row ("no test can trigger it from Lisp") and the TLS-destructor half ("untested directly"); `grep -c '^|.*GAP' BOUNDARY.md` is still 0. Mutation on a scratch copy of crates/rulisp-runtime/src/lib.rs, restored from the copy (`cmp` clean): the string changed to "panic (payload of another type)" → the test's message check fails on SBCL (`"panic (payload of another type)" which is not EQUAL to "panic (non-string payload)"`), 4 of 4 before and after. `make test-m4` `Did 747 checks … Pass: 747` (743 + 4); `make test-ccl` 747 of 747; ECL 26.5.5 `Did 727 checks … Pass: 727` (723 + 4). `git grep -n 'branch untested' BOUNDARY.md` empty; `git grep -n -i panic_any tests` prints the fixture; `git diff --stat -- crates/` empty; no docs/claims.md row quoted the docstring or the row, so the register is unchanged. Not run locally: macOS, Windows, Linux aarch64.
7. ✅ **Skipped tests reported as skips.** Eighteen `(pass "…")` sites in tests/suite that report a test the host did not run become `(fiveam:skip "…")` — the fifteen that say "skipped", plus wasm.lisp's "no /proc on this host", v02.lisp's ECL line and v05.lisp's slow-host line; v04.lisp's "armed grenade abandoned to GC" is a real pass and stays. Check counts quoted in the documents are re-stated where they change (`make compat` runs the previous release's suite, so its number stays), and ci.yml's ECL grep is checked against the new output. Acceptance: `git grep -c '(pass "' tests/suite` sums to 1; `git grep -c 'fiveam:skip' tests/suite` sums to 18; the commit's CI logs print a non-zero `Skip:` on SBCL/Linux, ECL and Windows with the eight gated jobs green (M). Done 2026-12-03 by the commit that marks this. The eighteen forms changed in place, their reasons word for word (no line moves, so no citation is re-anchored): fetch.lisp 2, httpd.lisp 2, m1.lisp 1, v02.lisp 1, v04.lisp 1, v05.lisp 2, v06.lisp 3, v07.lisp 2, v08.lisp 1, wasm.lisp 3; `git grep -c '(pass "' tests/suite` prints `tests/suite/v04.lisp:1` and the `fiveam:skip` counts sum to 18. The installed fiveam (fiveam-20241012-git) has `skip` (src/check.lisp), prints `Skip: N` and a `Skip Details:` list (src/explain.lisp), and its `results-status` is true unless a result is a failure (src/run.lisp), so no runner changed: all nine tests/run-*.lisp exit on `results-status`, and tests/compat/old-suite-verdict.sh reads `Did N checks` and failure lines (` NAME in RULISP-…`), which a skip line (` NAME [doc]:`) does not match. Evidence on Linux x86-64 (SBCL 2.6.11, CCL 1.14, ECL 26.5.5), every run exiting 0: `make test-m4` `Did 747 checks` Pass 746, Skip 1 (v04.ecl-toolchain-failure-is-named), Fail 0; `make test-ccl` 747: 745, 2 (that one and v06.invalid-utf8-is-invalid-argument), 0; `ecl --norc --load tests/run-m4.lisp` 727: 723, 4 (m7.dump-restore, v02.stored-callback-cross-thread, v06.restore-failure-leaves-no-live-foreign-pointer, v07.header-only-artifact-is-refused-without-a-fault), 0, and ci.yml's `grep -q "Pass: " ecl.log && ! grep -qE "Fail: *[1-9]" ecl.log` exits 0 on that log; `make test-fetch` 134: 134, 0, 0 and `make test-fetch-ccl` the same; `make test-httpd` 231: 231, 0, 0; `make test-httpd-ccl` 230: 230, 0, 0 in two runs of three — the first failed 2 of 230 in httpd.framing-and-status-are-checked (a connection count of 1 where 0 was awaited) and httpd.abandoned-request-is-500-after-gc ("no 500 within 5 s of GCs"), two timing tests this item does not touch; `make test-m2` 83: 83, 0, 0. The fetch and httpd runners on ECL, which no CI job runs: 132 checks, 131 pass, 1 skip (fetch.dump-restore-refuses); 226 checks, 225 pass, 1 skip (httpd.stop-then-dump-restores). `make compat`: `OLD-SUITE-OK (Did 716 checks)`, `Skip: 0` — v0.8.1's suite has no skip form. Eight of the eighteen sites ran here; the other ten need another host and were compiled, not run (each is a branch of an `if` SBCL and CCL compile): the four Windows ones (v06.lisp, v08.lisp, wasm.lisp twice), the three no-/proc ones (fetch.lisp, httpd.lisp, wasm.lisp), v05.lisp's two and v07.lisp's non-ELF one. The acceptance's CI half waits for the push.
8. ✅ **Unsafe blocks carry their SAFETY reason.** A `// SAFETY:` line on each of the 17 `unsafe {}` blocks in crates/rulisp and crates/rulisp-runtime, one comment per shape for the 24 in rulisp-macros' `quote!` templates, and `#![deny(unsafe_op_in_unsafe_fn)]` in crates/rulisp/src/lib.rs as rulisp-runtime has it; the comments shift lines in cited files, so BOUNDARY §12 and docs/claims.md are re-anchored in the same commit. No public item changes. Acceptance: `git grep -c SAFETY crates/rulisp/src/lib.rs crates/rulisp-runtime/src/lib.rs` sums to at least 17; `git grep -n unsafe_op_in_unsafe_fn crates` prints two crates; `cargo test --workspace` green; the Rust API gate green as a patch on the push; `make check-1.0` (M). Done 2026-12-03 by the commit that marks this. Comments and one attribute, no code: `git diff v0.8.1 HEAD -- crates/*/src` adds 100 lines to the three lib.rs files, 99 of them `//` comments and one `#![deny(unsafe_op_in_unsafe_fn)]` (crates/rulisp/src/lib.rs:51), and removes none. Each of the 17 blocks has its own `// SAFETY:` (crates/rulisp/src/lib.rs 10: the eight in the four `CbArgsFor::invoke` impls and the two `call`s; crates/rulisp-runtime/src/lib.rs 7), each saying what holds there: the trait contract and the trampoline's C signature for a transmute, the `# Safety` clause the caller owes for a borrow or a free, and for `StoredCallback::call` that the trampoline outlives the token and that a thread the Lisp did not create relies on the host adopting it (SBCL and CCL; not ECL, BOUNDARY §7). rulisp-macros has 9 for the 24 in its templates: the five argument borrows, `handle_ref`, the two `from_raw` calls, the twelve out-pointer writes, the free shim, and the three entry points of `module!` (manifest length, `last_error`, `dealloc`). The comments sit in the macro's source; `quote!` does not carry them into the expansion. The two `segments.last().unwrap()` calls are left: no trybuild case reaches them (a `syn::Path` that parsed has a segment). Evidence: `git grep -c SAFETY crates` prints 9, 7 and 10; `git grep -n unsafe_op_in_unsafe_fn crates` prints both crates; the lint is live — with the `unsafe { }` taken off the call in the `bool` impl, `cargo check -p rulisp` fails with E0133 naming the attribute's line, and the file was restored from a copy; `cargo test --workspace` exits 0 with the trybuild cases passing and no `.stderr` file changed; `make test-m4` `Did 747 checks` Pass 746, Skip 1, Fail 0; `cargo semver-checks check-release -p rulisp -p rulisp-macros -p rulisp-runtime --release-type patch` (0.50.0, baseline v0.8.1 from crates.io) prints `223 pass, 31 skip` and `no semver update required` for rulisp and for rulisp-runtime, and nothing for the proc-macro crate. Re-anchoring: every citation of the three files in BOUNDARY §12 (31 rows) and docs/claims.md (17 rows) was mapped through the insertions' old-line → new-line table, so each cites the line it cited before; a range that spans a new comment grew by it. SECURITY.md and the user pages cite no line of these files; docs/design keeps its dated lines.
9. ✅ **Windows httpd: say what CI shows, and make a best-effort failure visible.** The httpd suite's step fails on Windows behind `continue-on-error`, which the jobs API reports as success (run 47060261433: `Did 221 checks … Fail: 4`, then `test-httpd] Error 1`, the job green). ci.yml's comment stops saying the streak is "counted from its first green run"; both best-effort steps get an `id` and a following step that prints a `::warning::` when the outcome is failure; this file records the count from the saved logs with the failing tests' names, and that streaks are counted from logs; README, docs/installation.md, docs/stability.md §5, the two claims rows and BOUNDARY §12's httpd rows stop calling the httpd suite "best-effort" on Windows without saying four of its tests fail there. Fixing it or declaring it unsupported is not this item's. Acceptance: the commit's Windows job carries an annotation naming the httpd step; `git grep -n 'first green run' .github/workflows/ci.yml` empty; `git grep -c 'BODY-DRIP-IS-408' ROADMAP.md` = 1; every hit of `git grep -n -i 'best-effort on Windows' README.md docs BOUNDARY.md` outside docs/design names fetch only or states the failure (S). **Done.** Read from the Windows job's logs, not from step conclusions: of the 36 runs on main from 36388353221 (2026-09-28) to 47060261433 (5d2fbb8, 2026-12-03), 19 ran `make test-httpd` — 36981165084 (2026-10-02) was the first — and all 19 end in `make: *** [Makefile:36: test-httpd] Error 1`; the httpd step's streak on Windows is 0. The first run printed `Did 165 checks` with `Fail: 3`; the 18 since print `Fail: 4` (of 219, then 220, then 221 checks; the last thirteen `Did 221 checks`, `Pass: 217`). The failing tests in 47060261433 (job 144093700912): HTTPD.BODY-DRIP-IS-408 and HTTPD.BODIES-IN-FLIGHT-ARE-BOUNDED, both `Rust error HttpError in httpd:probe-poll: io: An established connection was aborted by the software in your host machine. (os error 10053)`; HTTPD.AFTER-SHUTDOWN-ANSWERS-IMMEDIATELY, `a connection to the closed port gave NIL`; HTTPD.VENEER-HELLO, `the port was still open after WITH-SERVER returned`. The first three failed in all 19 runs; the fourth in the 18 from 36981394535 on (the first run's log shows no failure of it; the second fails it with another message, the 17 after with the one above). The jobs API gives the step `conclusion: success` in every one of them (in 47060261433: step 10, `httpd suite (best-effort on Windows)`, `success`), which is what `continue-on-error` does and why earlier counts of a green streak were wrong: a streak is counted from the log's `Fail:` line. The fetch step, by the same reading: 35 executions, `Fail: 0` in each (117, later 132 checks); the one run without it is 44073331294, where the job stopped at `cargo test`. Changed: .github/workflows/ci.yml — the two steps have the ids `fetch_windows` and `httpd_windows`, each followed by a step with `if: steps.<id>.outcome == 'failure'` that echoes `::warning::… suite on Windows failed (best-effort)` (`outcome` is the result before `continue-on-error` is applied; the new steps run `echo` only and neither step's `continue-on-error` moved, so no job's result changes), and the httpd comment says the step has failed in every run, in its three lines; the file grew by ten lines, all below the two lines the registers cite (ci.yml:23, :31-32). README §Status, docs/installation.md (Windows notes), docs/stability.md §5's tier-1 bullet, the docs/claims.md rows on the two sentences (they follow them and cite run 47060261433's log; the footer stays 589 rows, 0 unverified) and BOUNDARY §12's three rows that cite httpd tests under "Windows best-effort" say that Windows runs both suites without failing the job, that fetch passes and four httpd tests fail; the row citing `httpd.after-shutdown-answers-immediately` names it as one of the four, and none of the other five httpd tests those rows cite is among them. installation.md and stability.md keep their line counts (the registers cite lines below the edits). Evidence: `python3 -I -c "import yaml;yaml.safe_load(open('.github/workflows/ci.yml'))"` parses and the Windows job's last four steps read back as written; `git grep -n 'first green run' .github/workflows/ci.yml` is empty; `git grep -n -i 'best-effort on Windows' README.md docs BOUNDARY.md` outside docs/design prints the two docs/claims.md rows only, where the phrase is the CI step's name and the row states the failure (the fetch row's "Windows best-effort" there is about fetch only); `make check-versions check-1.0` hold. Not verifiable before the push: the annotation on the Windows job (`gh api repos/onlyarche/rulisp/check-runs/<job id>/annotations --jq '.[].message'`). Left as it is: stability §5's "Every feature works on it on all four platforms" beside an example suite that fails on one of them — whether Windows httpd is fixed or declared unsupported was the decision listed below; decided on 2026-12-04, item 14 is the fix, and that sentence stands on it once a Windows log shows `Fail: 0`.
10. ✅ **Workflows: actions pinned by commit SHA, permissions in the tree.** Every `uses:` in ci.yml and blobs.yml names a full commit SHA with the tag in a trailing comment — `dtolnay/rust-toolchain`, whose ref is also its toolchain selector, by SHA plus an explicit `toolchain: stable`; `permissions: contents: read` at the top of ci.yml; .github/dependabot.yml with a `github-actions` entry only. The version of cargo-semver-checks the pinned action installs stays unpinned here; item 19 pins it. Acceptance: `git grep -n 'uses:' .github | grep -v -E '@[0-9a-f]{40}'` prints nothing; `git grep -n '^permissions' .github/workflows/ci.yml` prints one line; the commit's run is green on the eight gated jobs and prints a `rustc 1.` line; a `publish=false` dispatch of blobs.yml prints `re-audited 16 assets` (S). **Done**, less the dependabot file. Every SHA was resolved on 2026-12-03 with `gh api repos/<owner>/<repo>/git/ref/tags/<tag>` (each ref a commit, not a tag object) and the release tag on the same commit read from the tags API: `actions/upload-artifact` ea165f8 (v4 = v4.6.2), `actions/download-artifact` d3f86a1 (v4 = v4.3.0), `obi1kenobi/cargo-semver-checks-action` ca1782e (v2 = v2.10; the SHA run 47060261433's log shows it downloaded). `dtolnay/rust-toolchain` is pinned to df2a88e, the head of its `master` on 2026-11-15, with `toolchain: stable` on each of its eight uses: action.yml at that SHA declares the input `toolchain` as required and its README says "When passing an explicit `toolchain` as an input instead of @rev, you'll want to use "dtolnay/rust-toolchain@master" as the revision of the action"; df2a88e is the parent of 3900882, the `stable` branch's head that run 47060261433 used, whose one commit sets that default. **One major moved:** `actions/checkout` v4 → v5 (fbc6f39 = v5.1.0), on the warning all eight jobs of run 47060261433 carry — `Node.js 20 is deprecated. The following actions target Node.js 20 but are being forced to run on Node.js 24: actions/checkout@v4`; action.yml says `using: node20` at v4 and `node24` at v5, and v5.0.0's notes list that change alone. The two artifact actions carry the same warning in blobs.yml's run 45336159852 and stay on v4: their Node-24 majors are v6 (upload) and v7 (download), two and three majors on, and only a release rehearsal exercises them — that move is left for a commit that can be rehearsed by itself. `permissions: contents: read` is at ci.yml:16-17; the job's log already printed `Contents: read` / `Metadata: read` / `Packages: read` under the repository default, and the only token users in the file are the two `gh release download` steps of a public repository's release (nothing reads packages). **Not taken:** .github/dependabot.yml — the maintainer commits to main directly and has not asked for a bot's pull requests, so a pin is moved by hand, re-resolving the tag as above. The cargo-semver-checks version the action installs (0.52.0 in that run) stays unpinned, as said. Checked here: `git grep -n 'uses:' .github | grep -v -E '@[0-9a-f]{40}'` prints nothing over 23 `uses:` lines; `git grep -n '^permissions' .github/workflows/ci.yml` prints one line; both files parse with PyYAML and read back 8 and 2 jobs with the refs and inputs as written; docs/claims.md re-anchored (ci.yml:23 → :28-30, :31-32 → :38-39; blobs.yml's lines below :73 +2); `make check-versions check-1.0` exit 0. Only the pushed run can show the rest: the eight gated jobs green with a `rustc 1.` line and no Node 20 warning for checkout, and `re-audited 16 assets` from a `publish=false` dispatch of blobs.yml.
11. ✅ **Required jobs retry their network fetches.** tools/retry.sh (`retry.sh N SLEEP CMD…`) wraps both `gh release download` steps, the CCL tarball (fetched with `curl -fsSL`, so an HTTP error fails instead of saving an error page), and the apt and brew installs. Acceptance: `sh tools/retry.sh 3 0 false` exits non-zero after three attempts and `sh tools/retry.sh 3 0 true` exits 0; `git grep -n 'curl -sL' .github` empty; the commit's run is green on the eight gated jobs at attempt 1 (M). **Done.** tools/retry.sh is 23 lines of POSIX sh: it runs the command up to N times, SLEEP seconds apart, stops at the first exit 0, and after the Nth failure exits with that attempt's own status; a non-numeric or zero N, or no command, is `usage:` and exit 2. ci.yml calls it eight times, each as `sh tools/retry.sh 3 15 …`: the four apt steps (`sh -c 'sudo apt-get update && sudo apt-get install -y …'`, so a retry refreshes the index as well), `brew install sbcl`, the CCL tarball and the two `gh release download` lines. The tarball is fetched with `curl -fsSL`: against a missing asset under the same release `curl -sL` exits 0 with the error page saved and `curl -fsSL` exits 22 (both run here, 2026-12-03). The two `gh release download` lines gain `--clobber`, so a second attempt overwrites what a failed first one left in /tmp/blobs instead of refusing an existing file. Each edit replaces a line with a line, so ci.yml keeps its 403 lines and no citation moves. Left as they are: the six Quicklisp loops, which clear `~/quicklisp` between attempts (folding them was optional), and the choco loop, which also asks `choco list` what is installed. Checked here, under dash, `bash --posix` and bash: `sh tools/retry.sh 3 0 false` exits 1 after three `attempt … failed` lines; `sh tools/retry.sh 3 0 true` exits 0 and prints nothing; `sh -c 'exit 7'` comes back as 7 and a missing command as 127; `printf '[%s]\n' 'a b' "c  'd'" '' '*'` prints its four arguments unchanged; a command that succeeds on its third run is run three times and exits 0; `3 1 false` takes 2 s; stdin reaches the command. The eight `run:` lines, read back from the YAML with PyYAML (8 jobs) and run under `bash -eo pipefail` with stub `sudo`/`apt-get`/`brew`/`curl`/`gh` that fail their first calls: two failures then success exits 0 on the third call, three failures exit with the stub's 22 after exactly three calls, and each stub receives the arguments the line names. Mutation, on a scratch copy and restored from it: with the retry test made false the script stops after one attempt and the two-failure simulation exits 22. `git grep -n 'curl -sL' .github` is empty; `make check-versions check-1.0` exit 0. Only the pushed run can show the rest: the eight gated jobs green at attempt 1, and that the runners' `gh` accepts `--clobber` (the local gh 2.4.0 predates the flag).
12. ☐ **Close the cycle: the review of v0.8.1..HEAD, what it finds, and the release.** The pre-release review of the cycle's diff, with one S reserved for what it finds; docs/stability.md §3's review sentence and §8's status sentence re-dated; then docs/releasing.md's steps for 0.8.2, with the surfaces paragraph in CHANGELOG. Acceptance: the review's findings recorded here with their evidence; `git diff --quiet v0.8.1 HEAD -- tests/golden/lisp-api.sexp lisp/src/package.lisp` exits 0 at the tag; `make check-versions check-1.0`; `sh tools/required-ci-green.sh` on the release commit (S). **First review, 2026-12-03** (three readers over 5d2fbb8..71c2f3e; fixed by the commit that adds this record; the item stays open). (a) httpd.dump-hook-quiesces had the comparison item 4 took out of the fetch test (the process's thread count below a baseline): with both `quiesce` functions of examples/httpd/src/lib.rs changed to `std::mem::forget(rt)` in place of `rt.shutdown_timeout(…)` on a scratch copy, `make test-httpd` failed 1 of 231 in httpd.no-thread-adoption and the dump test passed. It now counts the threads whose /proc/self/task/*/comm starts with `rulisp-httpd` (httpd-thread-count; a server's are `rulisp-httpd`, a probe's `rulisp-httpd-probe`, cut by the kernel to 15 characters), asserts at least one before the hook and none after: `Did 232 checks … Pass: 232`, and under the same mutation `Fail: 2`, the dump test with `45 of the 47 tokio threads survived the dump hook`; the file restored from the copy. BOUNDARY §12's dump row and the register rows that cite the test hold on Linux. (b) v08.condition-readers' scratch directory carries `rulisp::*process-tag*`, as the dump tests' files do, so two suites side by side do not share it. (c) docs/claims.md: the two rows that said a host without /proc/self/task "passes without counting" at fetch.lisp:524 say it is a skip (item 7 made it one); two rows re-anchored to httpd.lisp:1279, :1319, :1335. (d) Item 10's record cites v5.0.0's notes for a pin at v5.1.0: `gh api repos/actions/checkout/releases/tags/v5.1.0 --jq .body` also lists "**[BREAKING]** backport `allow-unsafe-pr-checkout` to v5", an input (default false) for workflows triggered by `pull_request_target` or `workflow_run`; `git grep -n 'pull_request_target\|workflow_run' .github` is empty, so nothing here changes. (e) tools/retry.sh refuses a SLEEP that is not a number with its usage line (`sh tools/retry.sh 2 abc false` exits 2; it ran both attempts with no pause); an N of `00` still means one attempt. (f) docs/stability.md §5 cited BOUNDARY.md §6 for ECL's foreign-thread callbacks; the sentence is in §7. (g) CHANGELOG's skip entry quoted `(pass "skipped: …")` for all eighteen sites; fifteen say "skipped". `make test-m4` and the gates below ran after the fixes. **Second pass, 2026-12-03** (the full local gates on SBCL 2.6.11, CCL 1.14 and ECL 26.5.5, before the cycle's first push). (h) Item 5 found and left `invalid-argument-function-name` NIL for an octet sequence or a `:vec` element refused in lisp/src/ffi.lisp; `call-with-bytes-arg`, `call-with-optional-bytes-arg` and `call-with-vec-arg` take the name as an optional last argument and the wrappers pass it (internal functions; no export changes), and v08.condition-readers reads `"wordbag:sum"` and `"wordbag:deltas"`: `make test-m4` `Did 751 checks … Fail: 0`. One line more in codegen.lisp: eleven citations at or past :466 re-anchored by +1. (i) `make test-httpd` failed once in seven runs in httpd.dump-hook-quiesces (`gone: connection closed, nothing left to return` from probe-poll): `ProbeInner::quiesce` aborted its connection tasks before they had read the 503 the server's quiesce wrote. It waits up to 250 ms for its connections to close first. Under three `yes` loops on a 2-CPU host: six of six green with the change, five of six without. The code is as old as the probe (0.8.0), so the failure is too. (j) `make dist-dryrun` ran `sbcl` under `PATH=/bin:/usr/bin`, which a source-built SBCL in /usr/local is not on; it resolves `$(SBCL)` first. **Third pass, 2026-12-04** (the review of items 13-15, b041439..8af9cb8; four findings, all four real, none in the server). (k) Item 14 holds a connection's permit through its lingering close, and `httpd.bodies-in-flight-are-bounded` sent ten connections against the default cap of eight: the last two were accepted only once a refused client had finished its 600 ms drip and closed, so their 503s moved from about 620 ms to about 916 ms (measured, three runs: six at 302-311 ms, two at 913-919 ms) against a count taken once at 1500 ms — 580 ms of slack where the suite's header promises a second, in one of the four tests item 14 is to turn green on Windows. The test is about body slots, not connections: it now takes `:connections 16`, and all eight 503s arrive at 302-306 ms (three runs). (l) `httpd.early-answer-ends-in-a-clean-close` passes only if the probe's drip ends inside the server's one-second linger; it ended 300 ms after the 408 (408 at 302 ms, closed at 606 ms). A body of five bytes at `drip:80` against a BODY-MS of 200 still puts three bytes after the 408 and ends 205 ms after it (202 ms, 407 ms): 800 ms of slack. A second is not to be had — the linger starts at the 408 and something must follow it — and the docstring says so. Mutation repeated on the new numbers (`drop(stream)` in place of `linger(stream).await`): the test fails three of three with `after its 408 the connection ended in "io"`, and passes three of three restored. Six lines more in tests/suite/httpd.lisp: 27 line numbers in docs/claims.md's citations re-anchored (+3 from :395, +6 from :618). (m) CHANGELOG's item-9 entry still ended "Nothing in the example changed: whether it is fixed on Windows or declared unsupported there is not decided", in the same section as item 14's entry, which says it was decided and changed; the sentence now points at that entry. (n) This section's frame did not count items 13-15: the introduction says they were decided and added on 2026-12-04, and the budget line counts their three S. After the fixes: `make test-httpd` three times, `Did 236 checks … Fail: 0` each; `make test-m4` `Did 773 checks … Fail: 0`. Nothing here has run on Windows. (o) `make test-httpd-ccl` failed once in five runs at httpd.no-thread-adoption's first Lisp-thread comparison (3 where 2 was expected, right after the puller was joined): CCL 1.14 can still list a thread just joined (683 times in 20,000 joins, bordeaux-threads alone). The comparison waits up to a second for the list to settle; a thread that stays still fails it. (p) **Run on Windows, 2026-12-04**: what (k)-(n) left unrun ran in CI run 47290069840 (37af8cf) — the Windows job's httpd step `Did 228 checks`, `Skip: 1`, `Fail: 0`, its first green run; the step stays best-effort, its streak counted from that run, and the pages that said four httpd tests fail there say so (item 14's record has the details).

13. ✅ **The three WASI behaviours 0.7 probed and did not pin** (v0.7 item 7's "probed, not pinned"; decided by the maintainer on 2026-12-04). Each was measured on SBCL 2.6.11 first, none is a defect, and examples/wasm/src/lib.rs is unchanged: three tests at the end of tests/suite/wasm.lisp pin what the code does, and SECURITY.md says what is surprising in it. Acceptance: each test fails under a mutation that changes the behaviour; `make test-m4`, the same runner on CCL and on ECL (S). **Done.** (a) `wasm.wasi-limits-at-u64-max-are-taken-as-given`: fuel and the memory number at 2^64−1 are neither refused, clamped nor wrapped — wasi-hello.wat exits 7, consumes the 34 units it consumes under 1,000,000, and `wasi-fuel-left` reads the maximum before the run and the maximum less 34 after it; wasi-bigmem.wat, which 1 MiB refuses, loads. Measured and not run by the suite, because it is 4 GiB: under those numbers wasi-grow.wat reached 65,536 pages (peak RSS 4,313,996 kB, 17.8 s) and a table-growing guest about half a billion entries (4,314,528 kB), so SECURITY.md's second list now says that numbers set that high bound nothing but wasm32's ceiling and the host's allocator, and that the output cap goes with them. Mutation: `let fuel = fuel.min(u64::MAX / 2);` in `Wasi::load` — `Fail: 2`, "9223372036854775807 which is not = to 18446744073709551615". (b) `wasm.wasi-memory-limit-zero-admits-no-memory`: 0 is zero bytes, not "no limit" — wasi-hello.wat (one page) is refused at make-wasi with wasmi's "resource limiter" message, and the new guest tests/wasm-guests/wasi-zero.wat (a memory of 0 pages, a table of 0 entries) runs, gets −1 from `memory.grow` and from `table.grow` (exit code 3; 0 under 1 MiB) and leaves both streams empty. Mutation: `if memory_limit == 0 { usize::MAX }` — `Fail: 2`. (c) `wasm.wasi-free-during-a-run-is-deferred`: `rulisp:free` from another thread during `wasi-run` returns T at once, the next call on the handle is `rulisp:freed-handle-error`, the run goes on to the end of its 100,000,000 fuel, and the second free is NIL; the test frees only after a call has answered "a run is in progress". That the store outlives the free is seen through the preopened directory's descriptor in /proc (one before the free, one after it, none after the run), on Linux; elsewhere that part is a skip. Two mutations of lisp/src/handle.lisp, each restored from a copy (`cmp` clean): `%cell-free` freeing at once with a call in flight — `Fail: 1`, "the store was dropped under the run: 0 descriptor(s) on the preopen after the free" (the first form of the test, without the descriptor, passed 216 of 216 under this mutation: the run went on over freed memory and nothing showed); `free` waiting for the calls in flight — `Fail: 1`, "free returned only after the run had ended". The mechanism is the loader's (BOUNDARY §5, `m4.free-vs-in-flight`); what is new is that a `Wasi` run is pinned under it, and SECURITY.md's sentence that a free does not stop a run. Runs, 2026-12-04, Linux x86-64: `make test-m4` (SBCL 2.6.11) `Did 773 checks … Pass: 772, Skip: 1, Fail: 0`; `lx86cl64 --batch --load tests/run-m4.lisp` (CCL 1.14) 773 checks, 771 pass, 2 skip, 0 fail; `ecl --norc --load tests/run-m4.lisp` (ECL 26.5.5) 753 checks, 749 pass, 4 skip, 0 fail; on all three the new tests ran their 22 checks, the descriptor part included. The wasm suite alone on SBCL, 219 of 219, four times idle and five times with four busy loops on the two cores. Not run anywhere: Windows and macOS — the three tests use nothing the suite does not already use there (threads, a preopen, the per-process scratch tree), and the /proc part skips itself as `wasm.wasi-open-descriptors-are-capped-and-released` does; the first CI run is their evidence.
14. ✅ **Windows httpd: the four failing tests, at their two causes** (item 9 left "fixed or declared unsupported" to the maintainer, who decided on 2026-12-04: fixed). Diagnosed from the Windows log of run 47086990419 (b041439: `Did 221 checks`, `Pass: 216`, `Skip: 1`, `Fail: 4`), from the code and from a raw client on Linux. No Windows host exists here: what this entry says about Windows is reasoning, and the first run after the push is its evidence. Acceptance: on Linux the suite stays green on SBCL and CCL and a new test fails without the server change; on Windows the step's log reads `Fail: 0` (S). **Done on Linux; green on Windows in run 47290069840 (the last paragraph of this record).** (a) *The two `os error 10053` failures* (`httpd.body-drip-is-408`, `httpd.bodies-in-flight-are-bounded`) were a defect of the server, with a habit of the probe on top. hyper answers early — 408 at BODY-MS, 503 when no body slot came within QUEUE-WAIT-MS, 413, 431 — and is then done with the connection: it dropped its IO, the socket closed under a request still arriving, and the kernel answered the client's next byte with a reset. The probe wrote its whole request before it read anything, so the answer sat unread when the reset came; Linux still hands over what arrived before a reset, Windows discards it, and the probe's read failed with 10053 in place of the 408 and of the eight 503s. A real Windows client that is still sending when the answer is written loses it the same way. Measured on Linux (SBCL 2.6.11) with a Python client that does not read until it has sent everything, against a 64 KiB BODY-CAP: before, 8 MiB sent at once ended in `BrokenPipeError` after 9 ms and 1 MiB in 64 KiB pieces 50 ms apart after 150 ms, each followed by the 413 and end-of-stream; after, both were sent in full (11 ms, 802 ms) and then read the 413 and end-of-stream. The server now closes every connection with a lingering close (examples/httpd/src/lib.rs: `HandBack`, the IO hyper is given, hands the socket back to the connection task when hyper drops it; `linger` sends FIN, then reads and discards until the client closes, `LINGER` = 1 s at most). The connection's permit is held until the socket is closed, so MAX-CONNECTIONS still counts open sockets, and the accept loop takes every permit back before `server-stopped` is T, so that still means every connection has closed. What it costs: a client that never closes keeps its connection one second past its timer. No argument of `make-server` changed. The probe reads while it writes and, in "hold" and "drip", still sends what is left of the request after the server's FIN: an early answer is taken when it arrives, and a write the server reset is the connection's error ("io") once what arrived has been returned. (b) *The two closed-port failures* (`httpd.after-shutdown-answers-immediately`: "a connection to the closed port gave NIL"; `httpd.veneer-hello`: "the port was still open after WITH-SERVER returned") were the tests' own wait. Each gave a connection to the closed port 1000 ms to fail; Linux refuses at once, Windows sends the SYN again after the RST and reports the refusal seconds later (the log has the first test end 1.02 s after it began: the wait ran out, nothing was refused). The listener was gone: `httpd.port-reuse-after-stop` binds the same port again and passes in the same log, which Windows refuses while a listener holds it. Both waits are 5000 ms; the assertion is the same "io", and an open port with nobody pulling is still NIL, or `:answered`, at the end of it. New test `httpd.early-answer-ends-in-a-clean-close`: a body dripped for 600 ms against a BODY-MS of 300, so three bytes follow the 408; the connection must end in "gone" and SERVER-CONNECTIONS return to 0. Mutation (`drop(stream)` in place of `linger(stream).await`, restored from a copy, `cmp` clean): `Fail: 1`, `after its 408 the connection ended in "io"`, three runs of three. The first form of the test (1 MiB at once on a held connection) passed with and without the change — loopback buffers took the megabyte before the close — and was replaced. Runs, 2026-12-04, Linux x86-64, two cores: `make test-httpd` (SBCL 2.6.11) `Did 236 checks … Pass: 236, Fail: 0` thirteen times of thirteen, two of them with four busy loops running (232 before; the new test is four checks); `make test-httpd-ccl` (CCL 1.14) 235 checks, `Fail: 0` in four runs of five. The fifth failed one check of `httpd.no-thread-adoption`, `(length (bt:all-threads))` 3 where 2 was expected, straight after `stop-puller` joined its thread: on CCL a thread just joined can still be listed — 683 times in 20,000 joins in a bare CCL 1.14 with only bordeaux-threads loaded — so the failure is that test's and CCL's, older than this item and independent of it, and it is left as found (a required job can meet it). Why each of the four should pass on Windows: `httpd.body-drip-is-408` — the 408 is read when it arrives, between two bytes of the drip, and no reset can come while the server lingers (the drip ends 700 ms after the 408, the linger lasts 1 s; if the drip outlasts it the reset comes after the answer is already taken); `httpd.bodies-in-flight-are-bounded` — the same for the eight 503s, written 300 ms into a 600 ms drip; `httpd.after-shutdown-answers-immediately` and `httpd.veneer-hello` — the refusal arrives inside 5 s where it did not inside 1 s. To read after the push, in the Windows job's step `httpd suite (best-effort on Windows)`: `Did 225 checks` (221 and the new test's four), `Fail: 0`, `Skip: 1`, and no `httpd suite on Windows failed` annotation on the job; if the two closed-port tests still fail, the next thing to measure is how long a refused connect takes on the runner. Unchanged: the step keeps `continue-on-error` and is not promoted — its streak is 0 until a log says otherwise; the sentences in README, docs/installation.md, docs/stability.md §5, docs/claims.md and BOUNDARY §12 that say four httpd tests fail on Windows stand until a Windows log contradicts them. ci.yml's comment above the step names this item (same line count). SECURITY.md's first httpd list and docs/httpd.md say how a connection ends; docs/claims.md has two rows for them (591, 0 unverified) and its citations of the two files moved with the lines (lib.rs by 91 below the new code, httpd.lisp by 20 to 25); one row's `:1295-1298`, stale since an earlier commit, is `:1342-1345`. `make check-versions check-1.0` hold; tests/golden/lisp-api.sexp and lisp/src/package.lisp are untouched. **Run on Windows, 2026-12-04.** CI run 47290069840 (37af8cf), the Windows job's step `httpd suite (best-effort on Windows)`: `Did 228 checks`, `Pass: 227`, `Skip: 1` (httpd.dump-hook-quiesces's /proc thread count), `Fail: 0` — the first run in which the suite passed there (four checks failed in every run before it; the last was 47086990419, b041439). All eight required jobs were green, the fetch step item 15 made required among them, and the job carries no `httpd suite on Windows failed` annotation. 228 checks, not the 225 predicted above: the count was not reconciled against the test bodies; the two tests that used to stop at their `HttpError` now reach their remaining checks, which would account for three. The step keeps `continue-on-error` and its warning step and is not promoted: docs/stability.md §5's procedure wants a streak, and the streak is counted from this run (1). The commit that adds this note rewords the sentences named above — README §Status, docs/installation.md, docs/stability.md §5, the docs/claims.md rows, BOUNDARY §12's three rows, ci.yml's comment and CHANGELOG — to: best-effort still, passing since run 47290069840; every edited page but CHANGELOG keeps its line count.
15. ✅ **The Windows fetch step is required** (v0.8 item 5's open box; the maintainer decided on 2026-12-04 to promote it in this patch, by the written procedure of docs/stability.md §5 and the comments in ci.yml). Acceptance: the streak counted from the job logs, not from step conclusions; `continue-on-error` and the warning step gone from the fetch step and no `if:` left naming its id; every page that called the step best-effort or unrequired says required; the httpd step untouched (S). **Done; the first required run is the one after the push.** The count, made on 2026-12-04: `gh api 'repos/onlyarche/rulisp/actions/workflows/ci.yml/runs?branch=main&per_page=100'` lists 116 runs, 37 of them from 36388353221 (729b888, 2026-09-28, the commit that added the step) to 47086990419 (b041439, 2026-12-03). For each attempt of each of the 37 the Windows job's log was fetched (`gh api repos/onlyarche/rulisp/actions/jobs/<job>/logs`): 40 logs, all 40 still readable, none expired. Between `Run make test-fetch` and the next step, 36 runs print one `Did N checks.` line and `Fail: 0` with no `Error` line — `Did 117 checks` in the 29 runs through 38496355591 (2026-10-14), `Did 132 checks` in the six from 44074265767 to 47060261433, `Did 133 checks` with `Skip: 1` in 47086990419 (item 7's skip) — which is item 9's 35 and the one run since. Two of the 40 logs are re-run attempts that did not execute the job again (attempt 2 of 36388353221 and of 36404431479: byte-identical to attempt 1, timestamps included), so they add nothing to the count. The step did not run twice, and failed neither time: in 44073331294 (3159ff8, 2026-11-17) the job stopped at `cargo test --workspace` (exit code 101, the compile errors of the first run under rustc 1.100.0) and the jobs API gives the fetch step `skipped`; in attempt 1 of 45332603155 (2d4435e, 2026-11-24) it stopped at the choco install, and attempt 2 ran the step green. The maintainer decided that 44073331294 does not reset the streak, because the step itself never failed; the comment in ci.yml names that run. So: 36 executions, 36 green, in 36 of 37 runs — ECL's number was 24, macOS fetch's 37, aarch64's 26. The deployment path the procedure asks for is the one the step has run since its first day: `fetch.dll`, which every release attaches, found by examples/fetch/audit.sh and loaded by the suite. Changed: .github/workflows/ci.yml — the step is `fetch suite (async HTTPS example)`, the macOS step's name, without `id`, `continue-on-error` or the warning step after it, under a comment with the date, the count, the run that did not run it and the demotion procedure; the new comment and step take the eleven lines the old ones took, so ci.yml keeps its 403 lines and no citation moves. `git grep -c -E '^ *continue-on-error: true' .github/workflows/ci.yml` is 1 (2): the httpd step's, with its `id: httpd_windows` and its warning step as item 14 left them. Read back with PyYAML: 8 jobs, the Windows job has 10 steps (11), and the one `steps.<id>` an `if:` names, `httpd_windows`, is an id of a step in the same job. README §Status, docs/stability.md §5 (Tiers), docs/installation.md, three BOUNDARY §12 rows and five docs/claims.md rows say the fetch suite is required on Windows and keep what they say of httpd; each edit keeps its file's line count (591 rows, 0 unverified, unchanged). README's table does not change — SBCL on Windows was a required job already; what moves is what that job must pass. SECURITY.md and docs/fetch.md never said which hosts run the suite and are unchanged. v0.8 item 5's box is closed below. Not verified here: no Windows host exists locally, so the required step's first run is the push's; nothing in the step's command (`make test-fetch`) changed, only whether its failure fails the job. Demotion, should it flake, is the comment's one commit.
16. ✅ **The WASI fuel: a number to start from** (asked for by the maintainer on 2026-12-18, who decided the same day that limits up to 2^64−1 stay taken as given — item 13 (a) pins that, and nothing caps or refuses them). `wasm:make-wasi`'s docstring (examples/wasm/src/lib.rs) and docs/usage.md recommend 30,000,000 fuel and give the reason: about thirty seconds, the fetch client's default `:timeout-ms` 30000, since a run holds the calling thread as a request waiting on a server does. The fuel stays a required argument: of the three ways offered — a documented value, NIL meaning a default, a Lisp veneer with keyword defaults — the maintainer chose the first, so no code changes. Measured before it was written, SBCL 2.6.11 on a two-core x86-64 host: tests/wasm-guests/wasi-spin.wat used up 30,000,000 fuel in 0.42 s and 0.41 s under `use-crate`'s default :dev profile and in 0.07 s and 0.09 s under :release; wasi-random.wat (random_get of 1 MiB in a loop) was stopped by the host-call budget after 31.19 s with 29,967,398 fuel left. So the time a run takes is the budget's, not the instructions'. docs/claims.md gains one row (592); the docstring's four new lines move seven citations in five rows into examples/wasm/src/lib.rs by four, and the page's fourteen move docs/usage.md:322 to :336. Acceptance: `git grep -n '30,000,000' -- examples/wasm/src/lib.rs docs/usage.md` prints both; after a rebuild, `(documentation 'wasm:make-wasi 'function)` carries the sentence; `make check-versions check-1.0` passes; the commit's run is green (S). **Done.**
17. ✅ **The release assets' dependencies, past their advisories** (decided by the maintainer on 2026-12-18; the first part of that decision — the policy and the check that finds advisories are item 18). blobs.yml builds a release's 16 assets (wordbag, rx, wasm and fetch on four hosts) from the tag's Cargo.lock with `--locked`, and nothing had read that lockfile for advisories: an OSV querybatch of its 236 crates.io packages returned 26 records on 11 packages, and every release since v0.4.0 has the same versions of ten of them, and since v0.7.0 of the eleventh, rustix (`git show <tag>:Cargo.lock`). Compiled into assets on the four blob targets (`cargo tree -i <pkg>@<ver> --workspace -e normal --target <t>`): in wasm, wasmi 0.50.0 — CVE-2025-66627 / GHSA-g4v2-cjqp-rfmq, high, a use-after-free when the host allocator fails a memory growth the limiter allowed (wasmi 0e6f0d2: `grow_vec` dropped the `Vec` rebuilt from the buffer's raw parts on that early return), so reachable under make-wasm (no limiter), make-wasi with very large limits, or a host without overcommit — and rustix 1.1.5 (unsound xattr functions); in fetch, rustls 0.23.43 (two medium, two low), rustls-webpki 0.103.13 and webpki-roots 1.0.9 (distrusted emSign intermediates), h2 0.4.15 (empty DATA frames), tokio 1.53.1 (unsound `AsyncFd` constructors) and url 2.5.8 (`Url::origin`); a grep of the cached sources finds no caller of the rustix, tokio or url functions in the asset's graph (82 and 105 packages). serde_json, quinn-proto and quinn-udp reach no asset. The change: examples/wasm/Cargo.toml asks for wasmi and wasmi_wasi "0.51" (0.51.5, the newest 0.51; wasmi_wasi's source is byte-identical to 0.50.0's, and wasmi's 0.51 changelog lists the stack `Config` API, a lazily compiled function left stuck when fuel ran out, the fuel of some bulk table instructions, the frame size of functions past 30,000 instructions, the growth fix and a leak in it, and `set_max_cached_stacks` setting the recursion limit); `cargo update -p h2 -p rustls -p rustls-webpki -p webpki-roots -p tokio -p rustix@1.1.5 -p serde_json -p quinn-proto -p quinn-udp` and `cargo update -p url --precise 2.5.9` (a plain `-p url` locks nothing: 2.5.9 needs form_urlencoded 1.2.3). Cargo.lock moves 16 packages and no dependency list; proc-macro2, quote, syn and unicode-ident, all that the published crates compile, stay, and `cargo tree` shows the same for wordbag. After it the same query returns 0 records (the old lockfile, re-queried as a control, 26). Two defaults of wasmi's change, and no test pins either: the value stack's cap goes from 131,072 eight-byte cells to 1,000,000 and the call depth from 1024 to 1000 (src/engine/limits/stack.rs), and 0.51.5's `set_max_stack_height` refuses a value below the current maximum, so the old cap cannot be set back. Measured on SBCL 2.6.11 with a guest recursing on frames of 5,000 locals, against a scratch build of HEAD's wasmi 0.50.0: "call stack exhausted" at depth 199 under make-wasm (26 before), and under make-wasi with a 1 MiB limit RSS 8,268 kB higher after the run (1,516 kB before); with no locals the recursion stops after 999 calls below the exported one (1023 before) — so SECURITY.md's second list and make-wasi's docstring (examples/wasm/src/lib.rs) count up to 8 MB of interpreter stack, each reflowed in place with no line added, and docs/claims.md's row for the list cites the measurement; after a rebuild the Lisp docstring carries it, and `:rulisp-wasm` passes 219 of 219 and `v05.docstrings-present` 76 of 76. Item 16's figures, re-measured on 0.51.5: wasi-spin.wat used 30,000,000 fuel in 0.58 s and 0.52 s under :dev, then in 0.42-0.78 s and 0.34-0.50 s over five runs in each of two later processes, the second beside 0.37-0.46 s over five for the 0.50.0 build, and in 0.08 s and 0.07 s under :release; wasi-random.wat was stopped by the host-call budget after 31.17 s with 29,964,275 fuel left — the page's 0.4 s, 0.1 s and 31.2 s stand, and item 16's text and row are unchanged. docs/claims.md otherwise: the two wasmi rows say "0.51", the webpki-roots row 1.0.12, and the two tokio citations 1.54.2 (src/runtime/builder.rs:324, runtime.rs:428-429; the same text). Runs, 2026-12-18, Linux x86-64, before the docstring's reflow (the two re-runs above cover it): `cargo test --workspace` ok; the MSRV job's `cargo +1.78.0 check -p rulisp -p rulisp-macros -p rulisp-runtime -p wordbag --locked` ok; `make audit` ok over the five examples; `make test-m4` (SBCL 2.6.11) `Did 773 checks … Pass: 772, Skip: 1, Fail: 0`; `make test-fetch` 134 of 134; `make test-httpd` 236 of 236; `make test-ccl` (CCL 1.14) 773 checks, 771 pass, 2 skip, 0 fail; `ecl --norc --load tests/run-m4.lisp` (ECL 26.5.5) 753 checks, 749 pass, 4 skip, 0 fail; no test changed. By hand, the fetch example over real TLS, which its loopback suite never makes: www.rust-lang.org and badssl.com answered 200, and expired.badssl.com and untrusted-root.badssl.com were refused with kind "transport". Not run here: macOS, Windows and Linux aarch64 — their CI jobs, and the 0.8.2 blobs build, are the evidence. Acceptance: an OSV query of Cargo.lock returns no record; `git diff v0.8.1 -- Cargo.lock` moves only the 16 packages; every suite above `Fail: 0` with no test changed; the commit's run green on every job (S). **Done.**
18. ✅ **The release assets: an advisory policy, and a check before each tag** (decided by the maintainer on 2026-12-18, the second part of item 17's decision; the same day the maintainer switched on private vulnerability reporting, which SECURITY.md's first paragraph sends reporters to — `gh api repos/onlyarche/rulisp/private-vulnerability-reporting` answers `{"enabled":true}` — so that sentence stands unchanged). Nothing looked for advisories: no workflow ran on a schedule, Dependabot alerts were off (`gh api repos/onlyarche/rulisp/vulnerability-alerts`: 404), and SECURITY.md promised patch releases and crates.io yanks, which do nothing for an attached asset. tools/check-advisories.sh (POSIX sh, curl and jq) sends the name and version of each crates.io package in Cargo.lock, or in the lockfile given, to osv.dev's querybatch through tools/retry.sh (three tries, 15 s apart), then asks again for each package with a record, for the summaries; it prints `<crate> <version> <id> <summary>` per record and exits 1, or `no known advisories: N packages checked (osv.dev)` and exits 0, and exits 2 when it could not ask or the answer is short of the queries or in pages (osv.dev may page an answer, and documents a page token with no record yet for a query past its time limit). osv.dev because each database behind it misses a record the other has: RustSec has no wasmi entry (`gh api repos/rustsec/advisory-db/contents/crates/wasmi`: 404), and GitHub's database returns nothing for h2 0.4.15 (`gh api 'advisories?ecosystem=rust&affects=h2@0.4.15'`: `[]`), whose RUSTSEC-2026-0258 RustSec has. The rule is any record against any package of the lockfile, with no allow-list: whether a record reaches an asset is a judgment per advisory (item 17 made it by hand, with `cargo tree` per target and a grep for callers) that a script cannot make, a package no asset compiles costs the same targeted `cargo update -p`, and after item 17 there is none to allow. docs/releasing.md step 4 runs it before the push and says what a hit means — fixed in this release by a targeted `cargo update -p` or the example's manifest, then the suites of the examples that compile the crate, and a tag's assets never rebuilt to change their dependencies; it sits inside step 4, not in a new step, because fifteen live sites cite steps 4-9 by number (blobs.yml, ci.yml, the Makefile, docs/claims.md, docs/stability.md, tests/compat/skipped-internal.txt and tools/), and the line anchors into releasing.md are all in dated records. .github/workflows/advisories.yml runs it every Monday at 05:23 UTC and on dispatch, with `contents: read`, actions/checkout at ci.yml's SHA, on ubuntu-26.04 (jq 1.8.1 and curl 8.18.0 by the image's readme); tools/required-ci-green.sh:45 reads only `actions/workflows/ci.yml/runs`, so a red run there cannot hold up a release; its comment says what docs.github.com ("Events that trigger workflows", read 2026-12-18) says: in a public repository scheduled workflows are disabled after 60 days without repository activity, and a failed scheduled run notifies whoever last changed the cron line. SECURITY.md's "Supported versions" gains one paragraph, at the end of the file so that no cited line moves: the assets are builds of four examples from the tag's Cargo.lock; the three crates contain none of the third-party code compiled into the assets (their dependencies are proc-macro2, quote, syn and unicode-ident, which `cargo tree -e normal,no-proc-macro` finds in none of the four asset crates on the four blob targets); an advisory in an asset is fixed in the next release, found by the script before each tag and weekly; a tag's assets are rebuilt only to replace a missing or lost one; the wasm assets of 0.4.0-0.8.1 carry wasmi 0.50.0 (CVE-2025-66627) and their fetch assets advisories in rustls, rustls-webpki, webpki-roots and h2 (`git show <tag>:Cargo.lock` for the six tags, and `cargo tree -i` on a copy of v0.8.1's tree: wasmi reaches wasm, the other four fetch, on all four blob targets). docs/claims.md gains four rows under README.md (596). Runs, 2026-12-18, Linux x86-64: on Cargo.lock `no known advisories: 236 packages checked (osv.dev)`, exit 0; on `git show v0.8.1:Cargo.lock` 26 records on 11 packages, exit 1, wasmi 0.50.0 GHSA-g4v2-cjqp-rfmq among them — item 17's before and after; the lockfiles of tests/inbox-fixture and tests/m1-handwritten (4 packages each) exit 0, the three with no crates.io package exit 2; against a local stand-in for osv.dev, a short answer and a page token with no record exit 2, an HTTP 500 exits 2 after three tries (30 s of waiting), and a hit lists each record, its summary's whitespace folded, and exits 1; every request carries `package.ecosystem`, `package.name` and `version` and nothing else; the parser's 236 packages equal a separate Python reading of Cargo.lock under gawk, `gawk --posix` and busybox awk, and the script runs under dash, bash and busybox sh with jq 1.6 (the runner's jq 1.8.1 is not run here); the workflow parses with PyYAML 5.4.1 and validates against SchemaStore's github-workflow schema, as do ci.yml and blobs.yml. Acceptance: the script exits 0 on HEAD's Cargo.lock and 1 on v0.8.1's with wasmi 0.50.0 listed; `make check-versions check-1.0` passes and the patch rule holds; the workflow's first run, scheduled or dispatched, is green (S). **Done.**
19. ✅ **The Rust API gate runs a pinned cargo-semver-checks** (decided by the maintainer on 2026-12-18: the tool's version pinned in this patch through the action's own input, the toolchain left on stable). Item 10 pinned the action (ca1782e = v2.10) but not the tool it installs: with no `version` input and no cargo-semver-checks on PATH, every run downloaded GitHub's latest release, so the gate's lints, and which crates it checks, moved with no commit — run 45337156047 (2b7e163, 2026-11-24, `@v2`, at the time 6b69fcf = v2.9, which has no such input) ran 0.51.0 and printed `229 checks: 229 pass, 31 skip` for rulisp and rulisp-runtime and nothing for rulisp-macros, which `package:` names; the five runs from 47060261433 (2026-12-03) to 50235949053 (45f83bd, 2026-12-18) ran 0.52.0, released 2026-12-02 and still the latest, with three `235 checks: 235 pass, 44 skip` lines each. ci.yml's gate step gains `version: '0.52.0'` after `release-type: patch` (:51; the only live anchors into ci.yml, docs/claims.md's :28-30 and :38-39, sit above it), with a trailing comment naming docs/releasing.md step 9; `rust-toolchain` stays the action's default, `stable`. Read at ca1782e — action.yml, src/main.ts and dist/index.js, the file that runs: `version` is a declared input; a value other than empty or `latest` must be an exact version (`Invalid version input` otherwise); with one the action always installs, from the release tagged `v0.52.0` (`getReleaseByTag`, the asset ending `x86_64-unknown-linux-gnu.tar.gz`) or else by `cargo install cargo-semver-checks --locked --version 0.52.0 --root <temp>`, then runs that binary directly with `CARGO` set, and fails the step unless `semver-checks --version` prints exactly `cargo-semver-checks 0.52.0`; the action's own CI runs that path (test-inputs.yml, job test-version: 0.49.0 over a 0.50.0 put first on PATH). The asset is the one run 50235949053 fetched, release asset 821018972, whose sha256 (3240d156…0e4b) a local download matched. docs/releasing.md step 9 gains the rule: the version moves only by a deliberate commit whose run log shows the new version and each crate's `N checks: N pass, M skip` line, bumped when a cycle opens or when stable's rustdoc JSON leaves the formats the pinned version reads — 0.52.0 reads v57, v60 and v61 (trustfall_rustdoc 0.41.0's features in its Cargo.toml), `FORMAT_VERSION` is 61 on rust-lang/rust's stable, beta and main today, and an unknown format is trustfall-rustdoc's `unsupported rustdoc format` error, which cargo-semver-checks treats as fatal for a freshly generated rustdoc (src/data_generation/request.rs), so the gate fails instead of passing. Item 10's sentence now says item 19 pins it, the decision leaves the list below, and CHANGELOG says so under Changed; no page claims the gate's version, so docs/claims.md is unchanged (596 rows). Checked here, 2026-12-18: ci.yml parses with PyYAML 5.4.1 and validates against SchemaStore's github-workflow schema, as it did before; the gate step's `with:` reads back `package`, `release-type` and `version` as strings, each an input of action.yml at ca1782e, and no `rust-toolchain`; `make check-versions check-1.0` exits 0 with `ok   criterion 3: ci.yml runs cargo-semver-checks-action`; the patch rule holds. The downloaded binary was not run here, so only the pushed run shows the pinned path in this repository. Acceptance: the first CI run after the push prints `cargo-semver-checks 0.52.0` and three `235 checks: 235 pass, 44 skip` lines in the `cargo tests` job, and the run is green (S). **Done.**
20. ✅ **Clippy is a gate, on a pinned toolchain; rustfmt is measured and not adopted** (decided by the maintainer on 2026-12-18: clippy in this patch as a release-blocking step on a pinned toolchain, its first pass settled without moving a cited line; rustfmt recorded with its numbers and left to a later version). Nothing checked the Rust for lints or formatting: no clippy or rustfmt step, configuration file or `[lints]` table existed. Clippy at HEAD, items 17-19 in (`cargo clippy --workspace --all-targets`, clippy 0.1.100 of Rust 1.100.0): 11 warnings, no error and no rustc warning (item 17's lock update brought no deprecation) — `needless_lifetimes` 5, `type_complexity`, `new_without_default`, `len_without_is_empty`, `result_large_err`, `single_match` and `while_let_loop` 1 each, all style, complexity or perf and none correctness or suspicious; crates/rulisp-runtime 4, crates/rulisp 2, examples/wordbag 2, examples/fetch 2, examples/httpd 1, none in rulisp-macros, rx or wasm. Each marks code as intended, so each is allowed in a `[lints.clippy]` table appended to its package's Cargo.toml, with a comment saying why: rulisp-runtime's `str_arg`, `slice_arg`, `bytes_arg` and `handle_ref` spell out the `'a` of BOUNDARY §4's retention layer 2; rulisp's `CbArgsFor` impl names `'call` and `'decl`, which differ by design, and `Callback`'s marker is one tuple on purpose; wordbag's `new` and `len` are the exports make-word-bag and word-bag-len, so a `Default` impl or an `is_empty` would have no caller, and an `is_empty` in the export impl would be an export the oracle's golden manifest lacks; httpd's `Svc::push` hands a refused request back by value to its one caller, which answers 503; fetch's `start_test_server` and its test server's accept loop write out the `Err` arm that ends each. A table at the end of a manifest moves no line, where a one-line `#[allow]` at each site would have moved 84 register rows (150 citation units, mapped at HEAD); no .rs file changes, so no public item and no cited line moves, and the tables of `rulisp` and `rulisp-runtime` reach crates.io in their normalized manifests. .github/workflows/ci.yml: the `cargo tests` job, which tools/required-ci-green.sh requires green before a release, ends with dtolnay/rust-toolchain at the SHA the file already uses, `toolchain: '1.100.1'` and `components: clippy` (the action installs the minimal profile, which has no clippy), then the step `clippy (pinned toolchain, warnings are errors)`: `cargo +1.100.1 clippy --workspace --all-targets --locked -- -D warnings`. The ten lines sit below :51, under every ci.yml line the registers cite (:28-30, :38-39), and no step follows them, so the action's `rustup default 1.100.1` reaches nothing. The pin keeps a new stable's clippy lints from turning a required job red with no commit; `cargo test` and the job's other steps stay on `stable`, where a new stable's wording did that once (run 44073331294, trybuild's messages under 1.100.0) — the pin adds no second way to fail and does not remove that one. docs/releasing.md step 9: the pin's two sites move together, only by a deliberate commit that settles what the newer clippy reports, and a lockfile update whose crates need a newer rustc fails the step until the pin moves. docs/claims.md's toolchain row (:179) says the job installs the pin for that step alone (596 rows, unchanged). rustfmt is not adopted: `cargo fmt --all --check` (rustfmt 1.11.0) at HEAD reports 10 files, 87 hunks, +451/-188 — crates/ 4 files, 17 hunks, +61/-51; examples/ 6 files, 70 hunks, +390/-137 — the figures measured for the decision, with examples/wasm's hunks four lines lower since item 16; mapping every `path.rs:N` citation in the tracked Markdown through a formatted scratch copy moves 99 register rows (69 of the 118 docs/claims.md rows that cite .rs files and 30 of 38 in BOUNDARY §12; 154 citation units, 26 of them on lines rustfmt rewrites), and nothing would catch a missed one; the paragraph below records it. Runs, 2026-12-18, Linux x86-64: `cargo clippy --workspace --all-targets -- -D warnings` (1.100.0) exits 0, with and without `--locked`; CI's exact command on Rust 1.100.1 with clippy, installed for the run and removed after it, exits 0 (1 min 48 s from cold on two cores), and with HEAD's manifests 1.100.1's clippy reports the same 11 warnings at the same spans as 1.100.0's; with rulisp-runtime's allow taken out, the same `cargo clippy … -D warnings` exits 101 naming its lib.rs:157, :214, :233 and :278, and the manifest was restored from a copy (`cmp` clean); `cargo test --workspace` ok (the ten trybuild cases, no .stderr written, `manifest_matches_golden`, inbox 6 of 6, the doctests); the MSRV job's `cargo +1.78.0 check -p rulisp -p rulisp-macros -p rulisp-runtime -p wordbag --locked` ok (`[lints]` needs Cargo 1.74); `make doc` and `make audit` ok; `make test-m4` (SBCL 2.6.11), whose suites build wordbag through `use-crate`, `Did 773 checks … Pass: 772, Skip: 1, Fail: 0`; `cargo package -p rulisp-runtime -p rulisp-macros -p rulisp` packages and verifies the three; `cargo semver-checks check-release -p rulisp -p rulisp-macros -p rulisp-runtime --release-type patch` (0.50.0) prints `223 checks: 223 pass, 31 skip` and `no semver update required` for rulisp and for rulisp-runtime; ci.yml parses with PyYAML 5.4.1, validates against SchemaStore's github-workflow schema, reads back its other seven jobs and the job's first eight steps unchanged, and both `with:` keys are inputs of the action at df2a88e; `make check-versions check-1.0` and the patch rule hold. Acceptance: `cargo clippy --workspace --all-targets -- -D warnings` exits 0 with no .rs file changed; the first CI run after the push shows Rust 1.100.1 installed in the `cargo tests` job and its clippy step green, and the run is green (S). **Done.**
21. ✅ **The support table says what CI runs; CI's images are named** (decided by the maintainer on 2026-12-18: the ECL cell claims 24.5.10, the package the required job installs; the SBCL cells name what each required job runs, 2.1.11 kept only as history; runs-on pinned in ci.yml and blobs.yml; every Lisp job prints its versions; CCL stays 1.13, pinned by URL; the CCL Apple-silicon sentence fixed; no ECL 21.2.1 or SBCL 2.1.11 leg). README §Status said its table is exactly the required jobs, yet named SBCL 2.1.11+ and ECL 21.2.1, which no job runs: the Linux jobs install from the runner image's apt, and GitHub's move of `ubuntu-latest` to Ubuntu 26.04 (2026-10-19 to 11-19, runner-images#14748) took ECL from 21.2.1 to 24.5.10 and x86-64 SBCL from 2.2.9 to 2.6.0 with no commit — run 38496355591 (2026-10-14) still shows `Image: ubuntu-24.04` and `Setting up ecl (21.2.1+ds-4.1ubuntu2)`. Re-read from the job logs of run 50235949053 (45f83bd, 2026-12-18, the newest green run): SBCL / Linux x86-64 `Image: ubuntu-26.04` (20261214.36.1), `Setting up sbcl (2:2.6.0-1)`, `This is SBCL 2.6.0.debian`; aarch64 `Image: ubuntu-24.04-arm` (20261213.212.1), `2:2.2.9-1ubuntu2`, `2.2.9.debian`; macOS `Image: macos-26-arm64` (20261215.0569.1), `Pouring sbcl--2.6.11.arm64_tahoe.bottle.tar.gz`; Windows `Image: windows-2025-vs2026` (20261213.340.1), `sbcl v2.6.11 [Approved]`; CCL on ubuntu-26.04 from ccl-1.13-linuxx86.tar.gz; ECL on ubuntu-26.04, `Setting up ecl (24.5.10.20250914.git294da20+dfsg-3)`, loading `/usr/lib/x86_64-linux-gnu/ecl-24.5.10/asdf.fas`, `ECL-PROGRAM-OK`; every Lisp job `Installing dist "quicklisp" version "2026-11-29"`. README's table cells now give each job's version — SBCL 2.6.0, current Homebrew (2.6.11), current Chocolatey (2.6.11) and 2.2.9 across its four platforms, Clozure CL 1.13, ECL 24.5.10 — on the lines the registers cite (:138-140), the sentence above it says each cell is the version its job runs, and a paragraph below it says where each comes from (Ubuntu 26.04's and 24.04's packages on the pinned images; ECL's 24.5.10 a develop snapshot, GitLab 294da20f of 2025-09-14; the 1.13 tarball; Homebrew's and Chocolatey's current release, 2.6.11 on 2026-12-18) and that each job's log prints its versions. docs/installation.md's "Verified with" cell says the same, and its macOS note now says Clozure CL 1.13, the version CI tests, has no native arm64 macOS build and 1.14 (2026-10-28, ccl-1.14-darwinarm64.tar.gz) has one, untested here, both in place. docs/distribution.md says its four ECL facts were found on 21.2.1 (ASDF 3.1.8.8) and that CI runs the recipe on 24.5.10; fact 1 says the .fas-only package is 21.2.1's in Ubuntu 22.04 and 24.04, while 26.04's 24.5.10 ships both static libraries (packages.ubuntu.com: no .a in jammy's libecl21.2 or noble's libecl21.2t64, twelve in resolute's libecl24.5, libasdf.a and libcmp.a among them), and its heading says ASDF "is not linked in" where it said "cannot be", which 24.5.10 leaves untested. ci.yml's seven `-latest` runs-on lines become `ubuntu-26.04` (five), `macos-26` and `windows-2025-vs2026` — the image the Windows job's log names; runner-images' README gives `windows-latest`, `windows-2025` and `windows-2025-vs2026` for it, and `windows-2025` has already been moved between images once (runner-images#14004) — and blobs.yml's four the same way (blobs run 47088275525 built on exactly these images); `ubuntu-24.04-arm` stays, and every edit is in place, so ci.yml's lines 1-39 change only at :25 and the cited :28-30 and :38-39 stand. Each of the six Lisp jobs gains a step right after its Quicklisp install that runs its Lisp as the job does (`sbcl --non-interactive`, `"$HOME/ccl/lx86cl64" --batch … (quit)`, `ecl --norc … (ext:quit 0)`, the Windows job under its bash) and prints `rulisp-ci: <type> <version> quicklisp <dist>`, on ECL followed by `asdf <version>` and a grep for the line, ECL's exit status being no evidence (the snapshot's source, configure.ac's `AC_INIT([ecl],[24.5.10],[])` and contrib/asdf's 3.1.8.10, says what that line should show); one comment in the SBCL / Linux job says why. Homebrew's and Chocolatey's SBCL and the Quicklisp dist stay unpinned and are printed. docs/claims.md: rows :121-124, :126, :182, :184, :195, :196, :299, :302, :408 and :411 (numbered as they now stand) are edited in place with the versions, labels and log lines, and a new row at :127 registers the `rulisp-ci:` line (597 rows), which moves every row below it down one — item 20's toolchain row is now :179 (item 22's row below README's ECL notes moved it once more), and its text says so; the dated rows that name SBCL 2.1.11 or ECL 21.2.1 (the benchmark baseline, the hand probes) stay. Checked here, 2026-12-18: ci.yml and blobs.yml parse with PyYAML 5.4.1 and validate against SchemaStore's github-workflow schema, and with the six steps taken out and the labels mapped back both read back equal to HEAD's; the six steps' scripts, extracted from ci.yml and run under `bash -e`, printed `rulisp-ci: SBCL 2.6.11 quicklisp 2026-01-01` (the four SBCL steps), `rulisp-ci: Clozure Common Lisp Version 1.14 (v1.14) linuxx8664 quicklisp 2026-01-01` and `rulisp-ci: ECL 26.5.5 quicklisp 2026-01-01 asdf 3.1.8.11`, each exiting 0, and with no ~/quicklisp exited 1 (SBCL), 255 (CCL) and 1 (ECL, its grep); Git Bash leaves the Windows step's two forms as written (msys2-runtime's path conversion skips an argument whose first space comes before any slash); ECL 24.5.10's cmdline.lsp at 294da20 takes `--eval`; `make check-versions check-1.0` passes; the patch rule holds. Acceptance: `git grep -n -E 'ubuntu-latest|macos-latest|windows-latest' .github/workflows` prints nothing; every Lisp job log of the push has a printed `rulisp-ci:` line (`rulisp-ci: SBCL `, `rulisp-ci: Clozure Common Lisp `, `rulisp-ci: ECL ` — the echoed command shows `~A` there) and each version the README table names — 2.6.0, 2.6.11, 2.2.9, 1.13 and 24.5.10 — appears in one of them; the run is green (S). **Done.**
22. ✅ **The ECL bug notes, re-checked; the bytecodes-compiler hole, written down** (decided by the maintainer on 2026-12-18: the notes' evidence refreshed and the hole documented in this patch; filing the bug upstream stays the maintainer's own, later, in their own words — ECL's CONTRIBUTING, added in 310d4450 on 2026-09-14, expects every message in a discussion to be written by a person and treats what an LLM generates as proprietary, and the notes were written with one; a code guard is a behaviour change, left as a candidate for a later version). docs/upstream/ecl-dynamic-callback-gc.md, written for an upstream report in 71b1f2b (2026-07-29) and not touched since, said "apparently unreported upstream as of 2026-07" and held no runnable reproduction. Its status is now a dated list — not filed; reproduced on ECL 26.5.5; `si::make-dynamic-callback` unchanged from 21.2.1 to develop; no matching issue on ECL's tracker; the page and its appendix are notes for the maintainer's report, not its text or its test case — and an appendix prints the reproduction (a three-line C shim and a 24-line `repro.lisp`, plain ECL FFI, no cffi) with a one-line command, the output to expect and two controls, so the next re-check is mechanical; the Symptom paragraph says the bytecodes compiler's `compile-file` makes such a callback too. The hole: `%define-callback-trampoline`'s `#+ecl` branch errors only when `compile-file` reports failure or returns no fasl (lisp/src/codegen.lisp:117-118), and after `(ext:install-bytecodes-compiler)` `compile-file` succeeds with a bytecodes `.fasc`, so a crate with callbacks loads with no error and its trampolines take the buggy path. README's ECL notes (:160), BOUNDARY §7's ECL bullet (:173) and its §12 row (:390, a limit stated in the cell, as the legend allows) and docs/distribution.md step 3 (:203: do not install the bytecodes compiler to do without gcc) each gain a sentence on a line they already had, and the notes' Workaround section a paragraph. Measured on 2026-12-18, ECL 26.5.5 on x86-64 Linux, every run under a timeout and judged by its output (ECL exits 0 after a segmentation violation): the plain-ECL test failed at the first call after a full GC in 23 runs of 23 — 8 segmentation violations and 15 `N does not denote an elementary foreign type` errors, `callback_executor` reading a recycled type list — 10 of them the appendix extracted from the page and run by its own command; its native control survived five GC rounds, 3 of 3, and its bytecodes-compiler control failed, 7 of 7. Through rulisp, without cargo (rulisp loaded through Quicklisp on ECL; `rulisp::ensure-trampoline` for a borrowed `(:i64)` callback, its trampoline called from a C shim): with the bytecodes compiler installed after rulisp loads, no condition at definition and a failure at the first call after a full GC, 5 of 5 (3 segmentation violations, 2 type errors); with the C compiler, five rounds survived, 3 of 3; with `(ext:install-c-compiler)` after the bytecodes one, 2 of 2, which is the README's advice. Re-checked the same day against gitlab.com: the definition of `si::make-dynamic-callback` (src/c/ffi.d:984-1020) has one sha256 at 21.2.1, 294da20f (the 24.5.10 snapshot CI installs), 26.5.5 and develop 041ace33 (2026-12-16, still develop's head); the issue search finds nothing for `make-dynamic-callback`, `dynamic-callback` or `trampoline`, and for `defcallback` and `callback` only other problems (#53, Windows and compiled code; #797, Apple silicon only — its reporter says macOS x64 works — with no reply since 2025-11-04). docs/claims.md: row :134 gains the new evidence in place, and two rows register the new sentences, :136 (README) and :425 (docs/distribution.md), each citing the guard's lines and the dated evaluation (599 rows); they move the rows below them, so items 20 and 21 above now give their rows' new numbers, and only dated records (the v0.8.1 section, docs/design) cite the others by line. Nothing in lisp/ or crates/ changes. Acceptance: `git grep -n 'apparently unreported' -- README.md BOUNDARY.md docs` prints nothing; the appendix, extracted from the page, reproduces by its own command on ECL 26.5.5, and its two controls behave as the page says; `git grep -n 'install-bytecodes-compiler' -- README.md BOUNDARY.md docs/distribution.md` finds the four sentences; `make check-versions check-1.0` passes; the patch rule holds (S). **Done.**
23. ✅ **The design plans lose this machine's paths, and their off-tree commands are marked** (decided by the maintainer on 2026-12-18: tidied in this patch, in place, with every line keeping its number). Tidying, not a privacy fix: the user name in the paths is in LICENSE and lisp/rulisp.asd and is the author and committer name of every commit (164 before this one), and the tags v0.5.0 to v0.8.1 (one to four plans each) and the 0.8.0 archive Ultralisp still serves (onlyarche-rulisp-20261112173124.tgz, read for the decision the same day) keep the old lines; what the edit buys is paths and commands that mean the same in any checkout. Four lines, the file lists at docs/design/v05-plan.md:91, v06-plan.md:121, v07-plan.md:120 and v08-plan.md:167, gave 25 paths as absolute paths into the maintainer's checkout; one `sed` dropped that prefix, and each of the 17 distinct paths it left, a `:N` taken off, is a file at HEAD (`git cat-file -e`). v07-plan.md:5's `(scratchpad/panel7/, tree untouched)` now adds that the scratch directory was not kept (no panel7 directory under the home directory or /tmp, searched eight and seven levels deep). v08-plan.md:124 and :169, the two places that give `sbcl --non-interactive --load panel8/propose-user/dir-probe.lisp`, now say in place that it does not run from a checkout — `panel8/` is the working directory v08-plan.md:3 describes, beside the repository, not in it — and that the test `v08.load-crate-on-a-directory-is-refused` in tests/suite/v08.lisp replaced the probe; the probe, still in that directory on this machine, loads rulisp and calls `load-crate` on both spellings of examples/rx/, as the test does. Every edit is inside a line: `wc -l` stays 93, 124, 124 and 192, and `git diff --numstat` gives 1/1, 1/1, 2/2 and 3/3 for the four plans; each file:line citation into them — 17 distinct, from the plans and the v0.8.1 section, plus that section's continuation `:97` — shows the same text as before, compared against copies saved first, and the new v08-plan.md:3 is the note that names `../rulisp-panel8/`. docs/claims.md's already shortened `/home/…` stays; the plans have no section in the register, so no row changes (599 rows). Acceptance: `git grep -n '/home/[a]rche' -- .` prints nothing (the bracket keeps this line from matching itself); the line counts and numstat above; `make check-versions check-1.0` passes; the patch rule holds (S). **Done.**
24. ✅ **`async fn` exports: what they do today, written down** (found on 2026-12-18 by the sweep for 0.9.0's feature candidates; the maintainer decided the same day to say it in 0.8.2 and to refuse it at compile time in 0.9.0, since a crate that compiled and stops compiling is a Rust API change under docs/stability.md §1). `#[rulisp::export]` reads neither `sig.asyncness` nor `sig.unsafety`; the shim binds the call's value (`let __v = #call;`, crates/rulisp-macros/src/lib.rs:761) and a `()` result's writer is `let _ = __v;` (:655), so an `async fn` with a `()` result compiles without a warning and each call drops its future unpolled. Checked with a scratch crate outside the tree on SBCL 2.6.11: `bump_async`, an `async fn` that increments a counter, loaded (`#<CRATE "asyncprobe" gen 1 abi 1 :: 3 fns, 0 handles, package ASYNCPROBE>`), its call returned NIL and the counter stayed 0, while the same body as a plain fn made it 1; `async fn answer() -> i64` failed to build with E0308 `expected i64, found future` at the attribute. docs/quickstart.md §5's patterns for what the vocabulary lacks gain an `async fn` bullet (do the work inside a plain export, or keep a runtime in a handle as examples/fetch does) and docs/claims.md a row (:281, 600 rows); the rows below it moved by one, so items 21 and 22's :298, :301, :407, :410 and :424 were re-anchored. Acceptance: `git grep -n 'async fn' docs/quickstart.md` prints the bullet; `make check-versions check-1.0` passes (S). **Done.**

Not in this patch, decided on 2026-12-18 and recorded here. Miri is
not planned: the Rust tests it could run (the six Inbox tests) execute
none of the 41 unsafe blocks in crates/, and the lengths, layouts and
frees those blocks trust are decided on the Lisp side, which Miri
cannot run; it is re-proposed with a concrete UB hypothesis and the
Rust-only test that would show it. rustfmt is not adopted: a first pass
reformats 10 files in 87 hunks (+451/-188) and would move about 99
register rows that nothing checks; it is revisited in a version that
re-anchors the registers anyway, crates/ first (17 hunks). Filing the
ECL bug upstream is the maintainer's, in their own words (item 22).
Left for 0.9.0, the cycle after this one (0.8.2 ships first, features
follow): refusing `async fn` exports at compile time (item 24), and the
feature candidates gathered the same day. Still waiting on a maintainer
decision: checksums for the release blobs, and protection rules for
main and the `v*` tags. What belongs to a 1.0 freeze, unscheduled: the
text of the 1.x contract, re-measuring docs/design/v10-plan.md on the
tree and toolchain of that day, and the Quicklisp submission.

## v0.8.1 — the documents and the examples, tidied

**Released as 0.8.1** (2026-11-24): fourteen items ✅, none cut or
carried; no surface moved. The commit that moved the pins to v0.8.1
(2b7e163, 2026-11-24) opened the following cycle under 1.0's name; the
v0.8.2 section's item 1 re-labelled it 0.8.2 on 2026-12-03.

A patch (docs/stability.md §2): nothing on the four surfaces moves. No
Rust API item is added or removed (cargo-semver-checks against crates.io
0.8.0, run as a `patch` for the cycle — item 11), the Lisp API golden's
47 rows stay byte-identical to v0.8.0 (`v06.exported-api-golden` on six
hosts; `git diff --quiet v0.8.0 HEAD -- tests/golden/lisp-api.sexp
lisp/src/package.lisp` exits 0 today and must at the tag), ABI 1 and
`:schema` 1 stand. What the cycle does is what the 2026-11-04 review of
the documents and the five examples found — ten lenses, 97 findings, a
skeptic and a fix review on each, none refuted, and a completeness pass
that added six. No defect in the published crates or the loader: text
that aged, and three small slips in the examples (a docstring that
states the wrong cap, a tokio feature missing from a manifest, an oracle
line on stderr that differs from the macro's). The registers' citations
moved under them (36 docs/claims.md rows and 8 BOUNDARY §12 rows cite a
test at a line outside it — tests/suite/m1.lisp and m2.lisp moved 11
lines under them in e32e114 of 2026-09-07 and 33c5920 of 2026-09-30; 25
rows citing lisp/src/build.lisp at the v0.5.0 tree's lines, moved by
8c8704d of 2026-09-09; 8 rows citing ci.yml lines that are other steps
now); the examples' `///` docstrings — what `(documentation
'rx:regex-first-match 'function)` prints — still say "(v0.2)", "v1
speaks i32/i64", "(v0.6 — the value slot carried a fixnum 0 …)"; three
counts rotted ("all twelve assets" at tools/rulisp-audit.sh:17 and
docs/distribution.md:243 against blobs.yml:145's 16; "some three hundred
rows" at stability.md:234 against the register's 429; README.md:161's
"every suite but fetch" against run-m4's 13 suites and httpd's own
runner); and two examples have no user page — wasm's 19 functions and
two handles are shown nowhere, fetch's 13 `HTTP` exports, 24 `FETCH`
functions and twelve error kinds are named nowhere. The cycle is open
(opened by 4197662 on 2026-10-14 as 1.0's; re-aimed at 0.8.1 — decided
2026-11-04, this section written 2026-11-17): the gates compare against
v0.8.0 throughout, and the x86-64 and aarch64 jobs load its `wordbag`
assets with `load-blob-crate`; the pins move to v0.8.1 when it ships,
and 1.0 opens then. No plan file: a patch's items are listed here;
0.2.1, the only earlier patch, had neither a plan nor a ROADMAP record.
The Windows fetch promotion (v0.8 item 5, 26 green at the release) stays
carried: it moves the host matrix and is a change of its own, not a
patch's. The benchmarks table is not re-run (no code changed; 1.0's
release day does it), and each page that shows an example's veneer says
it is a pattern, not a frozen surface.
Budget 8 S + 6 M, one S reserved for what the review finds.

1. ✅ **Open the cycle on the right name.** CHANGELOG.md:8 `## Unreleased (1.0 development)` → `(0.8.1 development)` (the form docs/releasing.md:74 prescribes); ROADMAP.md:3 `(next)` → `(after 0.8.1)` and its "cycle is open" sentence moves into this section; v0.8 item 8's "This commit opens 1.0" names 4197662 and this section; docs/design/v10-plan.md:3-4 "to be executed after 0.8" → "after 0.8.1 (the patch decided 2026-11-04)". Acceptance: `sed -n '8p' CHANGELOG.md`; `grep -n '^## ' ROADMAP.md | head -3` prints 1.0 (after 0.8.1), v0.8.1 (next), v0.8; `grep -c 'after 0\.8\.1' docs/design/v10-plan.md` = 1 (S). Done 2026-11-17 by the commit that adds this section; item 11's ci.yml half (`release-type: patch`, with the two sentences of stability §1 and §2) went in with it.
2. ✅ **Document truth on the user pages.** Every sentence a reader meets that is false or points wrong today, each a same-line edit with its register row: README.md:161 "every suite but fetch" → "every suite but fetch and httpd" (tests/run-m4.lisp runs 13 suites, neither fetch nor httpd; Makefile:32-33 "its own runner, not run-m4") and a `make test-httpd` line after :162; README.md:41 and docs/quickstart.md:108 `(asdf:load-system :rulisp)` → `(ql:quickload :rulisp)`, the form installation.md:101/:120/:136, usage.md:26/:104/:120 and httpd.md:37 use (lisp/rulisp.asd:6 depends on cffi, babel, trivial-garbage, bordeaux-threads, uiop, which load-system does not fetch); quickstart.md:10-13 "SBCL (or CCL) … this repository set up" → the three hosts of README §Status (ECL is required at README.md:140, and its job builds examples/rx through tests/suite/v04.lisp:188) and "loadable from Ultralisp or a checkout" (installation.md:97), four lines kept; installation.md:144 "everything, on SBCL", :146 "HTTP" → "HTTPS" (README:162, ci.yml:98), :132 "the bundled `regex` example" → "the bundled `rx` example, a wrapper of the `regex` crate" (`ls examples/` has no regex; examples/rx/Cargo.toml:2); usage.md:30 `#<CRATE` → `#<RULISP:CRATE` (crate.lisp:44-45 prints with `:type t`; README:43, quickstart:110, usage:214 carry the prefix); usage.md:217-218 a `  ...` line between Artifact and Built with (crate.lisp:504-513 prints Loaded copy, State and Crate version between them); stability.md:69 "(§11's ignore-unknown-keys rule)" → "(BOUNDARY §11's …)" (stability has nine sections; BOUNDARY.md:260 is `## 11. Manifest`); stability.md:234 "some three hundred rows" → "long" (claims.md:482: 429); SECURITY.md:179 "§4 has the full support and deprecation policy" → "§4 states the supported versions; §3 the deprecation policy" (stability.md:72, :98); docs/distribution.md:243 and tools/rulisp-audit.sh:17 "twelve" → "every asset it attaches" (blobs.yml:145 asserts 16; these are the two live sites); DESIGN.md gains a two-line header naming it the v0.1 plan of 2026-07 with BOUNDARY.md and docs/stability.md as the normative text, and README.md:124 says so. Register rows 99, 163, 165, 167, 189 (+ the `ECL / Linux (required)` job), 235, 239 ("exactly those four" → "those four plus httpd, which ships as source"; `ls examples/` = five) with its sister 308 (blobs.yml:76/:80, :148), 269 ("9 :doc keys" → 11: `grep -c ':doc' tests/golden/wordbag.manifest.sexp`). Acceptance: `grep -c 'every suite but fetch and httpd' README.md docs/installation.md` → 1 and 1; `grep -c 'asdf:load-system :rulisp' README.md docs/quickstart.md` → 0 0; `grep -rniw twelve tools docs/*.md` empty; `grep -c 'three hundred' docs/stability.md` = 0; `grep -c '#<CRATE ' docs/usage.md` = 0; `sh tools/check-versions.sh` ok; `make test-httpd` green (httpd.veneer-hello finds the hello by `(search "(web:with-server" text)`, so inserted lines move nothing it reads) (M). Done 2026-11-17 (26b9f89; tools/rulisp-audit.sh in 8cbd77c, the rows in 27744db): as listed. Beyond it: docs/quickstart.md ends with the patterns sentence, DESIGN.md's header is in Korean and English, and installation.md's Rust row says what CI builds with instead of "tested with 1.97".
3. ✅ **The examples' Lisp-visible text: docstrings and messages.** A `///` on an export is the Lisp docstring (usage.md:226-227; the manifest's `:doc`), and the examples carry version-era remarks and wrong facts in them. examples/rx/src/lib.rs:37-38 "no more sentinel values (v0.2)" → "First match, or NIL when there is none — `Option<String>` crosses as `(:option :string)`" (two lines kept so claims.md:216's :38-41 holds), :4 "~60 lines" → "under 70" (`wc -l` = 68); examples/wasm/src/lib.rs:10-12 "v1 scope … a v0.2 rulisp feature" → the shipped description plus one `//!` paragraph naming the `Wasi` sandbox (643 of the file's 813 non-blank non-comment lines, introduced today only by a `//` block at :230-266), and :212/:223 "(v1 speaks i32/i64)" → "(only i32 and i64 cross)" in two `wasm:wasm-error` messages, and :231's banner loses "(v0.7)"; examples/wordbag/src/lib.rs:120-121 the opt_scale docstring loses "(v0.6 — the value slot carried a fixnum 0 …)" (two lines kept), with the same two lines in tests/golden/wordbag.manifest.sexp:119-120 and the oracle's copy tests/m1-handwritten/wordbag.manifest.sexp:119-120 (`cmp` = IDENTICAL today; the oracle serves it via `include_str!`) and the oracle's twin comment at tests/m1-handwritten/src/lib.rs:74-75; examples/fetch/src/lib.rs:343-345 "capped like every other wait" → "bounded at 5 s, the one deliberate exception to the 100 ms cap" (:359 `grace_ms.min(5_000)`, :43 `WAIT_CAP_MS = 100`; three lines kept so `pub fn shutdown` stays :346 for BOUNDARY.md:393), :281-283 make-client gains the clamps 1..64 / 1..4096 and "0 = 30 s" (:291, :311, :318, :319), :414-417 make-req gains "TIMEOUT-MS 0 means no timeout" (:683), examples/fetch/http.lisp:225 the same for `:timeout-ms`; examples/httpd/src/lib.rs:586-588 server-wait gains 'kind "usage" once the server is stopped' (:591-593; take-request's :708-710 already says it); bind's docstring after :489 gains the clamp line — queue 1..65536, workers 1..64, body-cap 1 KiB..1 GiB, head-ms/body-ms 1..3 600 000, queue-wait-ms ≤ 3 600 000, max-connections 1..1 048 576 (:512-530), handler-ms taken as given (:528). The published crates' rustdoc — the docs.rs front door — carries the same remarks on ten lines (crates/rulisp/src/lib.rs:120, :175, :178; crates/rulisp-runtime/src/lib.rs:189; crates/rulisp-runtime/src/meta.rs:19, :22, :27, :29, :40, :42): same-line rewordings, comments only, so the crates stay API-identical to v0.8.0. Two loader docstrings forget Windows: lisp/src/build.lisp:94 (`load-blob-crate` loads `<name>-<os>-<arch>.dll` there, build.lisp:87-91) and lisp/src/crate.lisp:123 (`load-crate`'s ".so/.dylib" → ".so/.dylib/.dll"); docstrings are not in the Lisp API golden. One `### Changed` line in the CHANGELOG for the docstrings a blob or example user sees; the wordbag golden's diff against v0.8.0 is confined to `:doc` values (the decision below). Acceptance: with item 9, `grep -rn 'v0\.[0-9]\|v1 speaks' examples/*/src/*.rs` empty; `grep -nE '^\s*//[!/].*(v0\.[0-9]|\bv1\b)' crates/*/src/*.rs` empty, `git diff v0.8.0 HEAD -- crates/` shows comment lines only and `make doc` is green; `cargo test -p wordbag` and `make test-m2` green with the regenerated golden; `make test-fetch`, `make test-httpd`, `make test-m4` green; claims.md:58's "1066 lines total" re-measured (M). Done 2026-11-17 (8cbd77c): as listed, with what the tree corrected. fetch's grace is "a deliberate exception" to the 100 ms cap, not the one: the dump hook's `shutdown_all` waits up to 2 s per client (examples/fetch/src/lib.rs:778). The two loader docstrings were re-wrapped over the lines they had (three and two) rather than edited on one, and `rulisp:build-error`'s says which signals carry `retry-build` (a missing or nameless Cargo.toml has neither command nor restart, lisp/src/build.lisp:22-24, :43-45). wasm's lib.rs is 1072 lines, httpd's grew by five; the wordbag golden's diff against v0.8.0 is opt_scale's two `:doc` lines, the oracle's copy identical. Left for 1.0, four messages: codegen.lisp:540's "(v1)", and in crates/rulisp-macros/src/lib.rs "v1 callback parameters" (:282) and the "(v1)" of the two `&mut` refusals (:173, :1027 — the latter pinned by crates/rulisp/tests/ui/mut_self.stderr:1).
4. ✅ **docs/fetch.md and the HTTP client's bounds.** On the docs/httpd.md model: loading (http.lisp:8-9 — `use-crate` the directory, then `load` http.lisp; the release blob carries the FETCH package only, no veneer), `http:with-client` / `http:get` → `(values body status headers)` (http.lisp:216-217, :245), `http:download` (:254-256), the `http-error` slots (:36-39) and twelve kind tokens (usage, busy, request — error.rs:21-29; runtime, cancelled, timeout, transport, io, too-large, stalled — lib.rs; status — http.lisp:242; the fallback "error" — http.lisp:36, :49), the `retry-request` restart (:247-249), and a limits table: WAIT_CAP_MS 100 ms (lib.rs:43), make-client's four arguments with the veneer defaults 2/16/8/30000 (http.lisp:144) and their clamps (lib.rs:291, :311, :318, :319), `*max-bytes*` 256 MiB (http.lisp:165), `:timeout-ms` 30000 and 0 = none (http.lisp:213, lib.rs:683), READY_CAP 4096 (lib.rs:200), shutdown grace ≤ 5 s (lib.rs:359), CRLF/NUL header refusal (http.lisp:64-89); one sentence that the veneer is example code, not a frozen surface — the sentence httpd.md:4 and the wasm section get too. Then `### What the HTTP client bounds, and what it does not` in SECURITY.md after :175 (`grep -c fetch SECURITY.md` = 0 today; :47-48's intro names httpd only), a pointer section in usage.md after :140, the link from README.md:115-118 as :122 links httpd.md, and one test — `fetch.progress-accessors`, appended after tests/suite/fetch.lisp:583 — for the six FETCH exports no test or veneer calls (req-id, req-settled, req-failed, req-head-done, req-header, req-buffered), so the page's accessor rows can cite it. Register: a `## docs/fetch.md` section after the httpd rows (:427-479), one row per sentence citing fetch.buffered-body-is-capped-by-default (:351), fetch.header-injection-refused (:365), fetch.admission-refuses-loudly (:231), fetch.waits-are-capped (:68), fetch.body-and-status (:98); claims.md:3's "seven docs/ pages" brought to the tree's count (item 8's header edit); the footer recounted with its `, 0 unverified.` tail (tools/check-1.0.sh greps it). Acceptance: `test -f docs/fetch.md`; `grep -c 'HTTP client bounds' SECURITY.md` = 1; `grep -c 'fetch.md' README.md docs/usage.md` ≥ 1 each; `grep -c '^(test ' tests/suite/fetch.lisp` = 24 and `make test-fetch` green; `sh tools/check-1.0.sh` prints `ok criterion 4: docs/claims.md: 0 unverified` (M). Done 2026-11-17 (26b9f89; the test in 8cbd77c, the rows in 27744db): docs/fetch.md, nine sections, every form run on SBCL 2.1.11 against the crate's loopback server. Measured against the draft: the `FETCH` package exports 27 symbols (24 functions, the two handle classes, the condition); `fetch.progress-accessors` (tests/suite/fetch.lisp:589-631) uses a client of its own so the ids are exact, and the suite is 24 tests, 132 checks; the page says the suite makes no TLS connection. SECURITY's list of what is not bounded names what the review of the page found: reqwest reads the proxy environment variables, follows redirects, and `:sink` has neither the size default nor the stall timer.
5. ✅ **WebAssembly from the REPL.** docs/usage.md gains a section between :140 and :142 (`## Events from Rust threads`): the load line (tests/suite/wasm.lisp:21-23's) and the blob form; the runner — `wasm:make-wasm` on examples/wasm/fib.wat with a string path (lib.rs:60 `path: &str`) and fuel, `wasm:wasm-exports` → "add,boom,fib,sum_mem" and `(wasm:wasm-call1 w "fib" 20)` → 6765 (wasm.lisp:83, :124) under `unwind-protect`/`rulisp:free`; the sandbox — `wasm:make-wasi` on examples/wasm/wasi-hello.wat with fuel and a memory limit, `wasi-run` → the exit code, `wasi-stdout` as octets to decode (lib.rs:996 `Vec<u8>`), `wasi-preopen` with its two arguments (lib.rs:944); traps and out-of-fuel signal `wasm:wasm-error`, a `rulisp:rust-error` (wasm.lisp:46-49); on ECL loading the crate compiles a trampoline for its stored callback, so a C toolchain is needed (README.md:148, wasm.lisp:66-70). Today README.md:94-114 is the example's only page and names none of the 19 functions the module! block (lib.rs:1055-1066) generates; the README idiom v07-plan.md:61/:97 promised never landed. Link from README.md:94; register rows after claims.md:274; footer recounted; the snippet run once before committing (no test reads it). Acceptance: `grep -c 'make-wasm\|make-wasi' docs/usage.md` ≥ 2; `grep -c 'usage.md' README.md` grows by one at :94; `sh tools/check-1.0.sh` ok (S). Done 2026-11-17 (26b9f89): docs/usage.md's section, both transcripts evaluated on SBCL 2.1.11 (`wasi-preopen` called for real, on examples/wasm/ as "/"; octets decoded with `babel:octets-to-string`); all 19 functions named.
6. ✅ **docs/httpd.md's gaps.** (a) Deploying (:172-177): `web:server` listens on 127.0.0.1 unless `:address` is given — a literal IP, not a hostname (web.lisp:138 `(address "127.0.0.1")`; lib.rs:503-507 refuses a name with kind "usage"; `grep -i address docs/httpd.md` = 0 today) — and the per-platform builds are the reader's own: the Release attaches no httpd asset (blobs.yml:76/:80 build four crates; usage.md:48 "httpd ships as source"); (b) under the Limits table after :155: out-of-range values are clamped, not refused (item 3's ranges; lib.rs:512-530), `:handler-ms` taken as given; (c) :99-100 names `web:http-error-kind` and `web:http-error-detail` (web.lisp:29 exports them, :51-53 define them; both count 0 on every user page today) and the kinds a handler meets; :56 says `start` runs four pullers by default (web.lisp:255 `(threads 4)`) and `stop` ends with `web:shutdown` (web.lisp:283); (d) :180 "(2 s each at most)" for the dump hook (lib.rs:1125, :1135); (e) :71 `(ql:quickload '(:com.inuoe.jzon :alexandria))` — the block uses `alexandria:plist-hash-table` (:79) and neither rulisp.asd:6 nor jzon depends on alexandria; it loads today only through cffi (cffi.asd:40-42). Register: new rows after :464 and :474, rows 444/449/473/475 extended, footer recounted; row 446 re-dated after the JSON block is re-run. Acceptance: `grep -c ':address' docs/httpd.md` ≥ 1; `grep -c 'http-error-kind' docs/httpd.md` ≥ 1; `grep -c 'clamped' docs/httpd.md` = 1; `make test-httpd` green (S). Done 2026-11-17 (26b9f89): as listed, with three sentences the tree asked for — an IPv6 literal goes in brackets (a bare "::1" is refused, kind "usage"), a proxy on another host needs an address it can reach ("0.0.0.0" listens on every IPv4 interface), and the limits are unsigned integers. The kinds a handler meets are "io", "response" and "usage".
7. ✅ **installation.md and usage.md: what a newcomer and a Case-A user miss.** installation.md: an ECL block after the CCL one (:35-40) — `sudo apt install -y ecl` (ci.yml:288) — and two gate lines after :145 (`ecl --norc --load tests/run-m4.lisp`, ci.yml:308; `make test-ecl-program`, Makefile:47-56): today `grep -ni ecl docs/installation.md` hits only :11 though README.md:140 lists ECL as required; a Windows bullet after :91-93 saying `make test-fetch` and `make test-httpd` are best-effort there (README.md:144-145, stability.md:124-125, ci.yml:265/:271 `continue-on-error: true`), the fetch promotion staying carried, both are named; the Runtime-facts bullet :160 names `use-crate`'s `:features` and `:package` (lisp-api.sexp:55 `(crate-dir &key (profile :dev) package features)`; build.lisp:52-54, crate.lisp:121-131) and what `reload-crate` does (no cargo; crate.lisp:132-139) — `grep -n ':features\|:package'` over the user pages is empty today. usage.md: after :55 one sentence saying what the `wordbag` blob is — the suites' fixture, 35 fns and 2 handles (`grep -c '(:fn ' tests/golden/wordbag.manifest.sexp` = 35), shipped so the no-toolchain path can be exercised; README's "4 fns, 1 handle" is the trimmed snippet (`grep -n examples/wordbag README.md docs/*.md` minus claims hits only benchmarks.md:12); :39-41 lists the four published blob names (blobs.yml:43/47/51/55: linux-x86_64, darwin-arm64, windows-x86_64, linux-arm64 — `darwin-arm64` and `linux-arm64` appear on no user page today). Register: rows for each new sentence in the installation (:128-183) and usage (:225-283) sections, row 236 extended and its `build.lisp:58-75` → :74-91 (host-blob-suffix and blob-file-name, both named by the row), footer recounted, and claims.md:350's `docs/installation.md:97` re-anchored once after all installation.md inserts (the only line-numbered citation of that page). Acceptance: `grep -c 'apt install -y ecl' docs/installation.md` = 1; `grep -c 'best-effort' docs/installation.md` = 1; `grep -c ':features' docs/installation.md` = 1; `grep -c 'darwin-arm64' docs/usage.md` = 1; `grep -c "suites' fixture" docs/usage.md` = 1; `sh tools/check-1.0.sh` ok (M). Done 2026-11-17 (26b9f89): as listed; `:package` is said to apply when the crate is first loaded (lisp/src/crate.lisp:289-297), and installation.md's Ultralisp sentence is at :110.
8. ✅ **The registers re-anchored.** Every line citation in docs/claims.md and BOUNDARY §12 checked against today's files, the way bc5e7ac did for lib.rs before 0.8.0 (52 rows): (a) 36 claims.md rows cite a test at a line outside it (docs/claims.md:219's m5.callback-basic 183→194 among them) — tests/suite/m1.lisp +11 since e32e114 (m6.reload 234→245, m7.dump-restore 274→285, m4.free-vs-in-flight 151→162, m5.callback-basic 183→194), m2.lisp +11 since 33c5920 (fx.golden-manifest 125→136, fx.use-value-restart 84→95, fx.target-check 71→82), v05.lisp wrong since the register's first commit (doc-escaping 149→154, describe-crate 170→175, utf8-fastpath-boundary 185→193); the same m2 shift in 8 BOUNDARY §12 rows (:314, :315, :417, :418, :419, :421, :425, :426 — fx.golden-manifest runs 136-158) and manifest.lisp's three off-by-one ranges (:417 → 25-34, :418 → 36-50, :422 → 52-62); (b) 25 claims rows cite lisp/src/build.lisp at the v0.5.0 tree's lines (today find-cargo 12, %run-cargo-build 47 with `--release` at 52, host-blob-suffix 74, blob-file-name 87, load-blob-crate 93-104, use-crate 106-131, restart-case 117-124), plus conditions.lisp (rows 171/253 `56-61` → build-error 90-99; 206 `5-12` → 9-16; 210/252 → stale-handle-error 62-75), package.lisp:41 → :56 (row 118), codegen.lisp `238-239` → 242-246 (row 30) and `378-405` → 394-426 (row 260); (c) 8 rows cite ci.yml lines that are other steps now (305 :66/:110, 311/312 :186-187, 315 :170-175, 318/368 :175, 340/342 :181-185, 368 :101) — cite the job/step names as rows 82-86 and 167 do; Makefile:75/70-71 → :143/:139-140 (rows 146, 166, 168), blobs.yml:42-44/65-68/104 → :50-53/:76,80/:148 (rows 307, 308), tools/rulisp-audit.sh:16/36-40/44-52 → :24/:81-84/:93-98 (row 344); (d) tests/bench.lisp rows 362/363/380/392/393/417/420 (the rx block is :70-83, the callback blocks :105-115 and :117-122), crate.lisp `409-428` → 625-646 (row 301), rows 82/83/85/86/138/148 add the test-httpd steps the jobs run (ci.yml:98-101, :178-181, :212-215, :351-354), quickstart.md:92-94 → :96-98 (row 164), examples/wordbag/src/lib.rs:149 → `notify_from_thread`'s line after items 3 and 9, tests/ecl-program/build.lisp:17 → :25 and :3-19 → :3-26 (rows 335, 313; the quickload form moved in d04680e of 2026-09-30); (e) the header: "seven docs/ pages" → the count after item 4, "347 are rows here" made historical, :159/:256 refreshed, and one clause at :9-10 — the next audit also checks every `NAME (tests/suite/X.lisp:N)` against its `(test NAME` line; BOUNDARY.md:435's verification note dated 0.8.1 and its two stale "corrected" citations (`lib.rs:17,37-42`, `codegen.lisp:179-185`) dropped. Then every `path:line` citation in both registers is re-read against the tree, row by row — the audit claims.md:9-10 promises. Acceptance: `grep -cE '(m1\.lisp:(151|183|191|234|238|240|242|248|274)|m2\.lisp:(71-78|84|125)|v05\.lisp:(149|170-175|185))\b' docs/claims.md` = 0 (36 today); `grep -cE 'm2\.lisp:(26-29|31-33|35-37|57-61|71-78|96-118|125-146)' BOUNDARY.md` = 0 (8 today); `grep -cE 'lisp/src/build\.lisp:(7-1[01]|41-56|49-56|58-75|77-88|90-(91|102|108|112)|104|97,106-111|99-105|46\b|109\b|73-74)|build\.lisp:(96|7-11,98)' docs/claims.md` = 0 (25 today); `grep -cE 'ci\.yml:(66|110|170-175|175|181-185|184-185|186-187|101)\b' docs/claims.md` = 0 (8 today); `grep -c 'ecl-program/build\.lisp:17\b\|ecl-program/build\.lisp:3-19' docs/claims.md` = 0 (2 today); `sh tools/check-1.0.sh` ok (M). Done 2026-11-17 (27744db): 128 claims.md rows re-anchored — the listed ones and some forty the item did not list (18 benchmark rows cited the table by "row N", two rows low since the register's first commit; the v02.blob-loading pair; seven codegen.lisp rows); 159 rows added for this cycle's sentences; then six auditors re-read every citation and 38 more rows were corrected, none of their findings refuted. 588 rows: 541 cited as they stand, 47 resolved by the audit, 0 unverified. BOUNDARY §12: sixteen ranges in fourteen rows (the eight m2.lisp rows, three manifest.lisp ranges, two bare ranges without a file name that still carried their v0.6 lines, three tightened), and the shutdown row's stray fourth cell folded in. Measured anchors differ from the text above by a line: conditions.lisp 62-74 and 90-98, rulisp-audit.sh :83-87 and :92-99.
9. ✅ **Example source hygiene** — comments and manifests, nothing Lisp sees. examples/wordbag/src/lib.rs:134 and tests/m1-handwritten/src/lib.rs:655 "Stored callback (v0.2)" → "Stored callback", and the oracle's five `(v0.2 …)` shim comments (:183, :198, :555, :578, :610) lose the tag; lib.rs:303-306's "Module registry" banner moved above `rulisp::module!` (:357), the dump hook and Grenade (:308-355) headed by their own; the header (:1-3) says README's hero snippet is this crate's greet/WordBag corner and the rest the suites' fixture (`grep -rn examples/wordbag README.md docs/{installation,quickstart,usage}.md` = 0 today); examples/wordbag/Cargo.toml:5 in the other four's "rulisp example: …" shape, naming the ABI oracle instead of "M1"; examples/wordbag/tests/manifest_golden.rs:1-2 "frozen in M2" → regenerated with the oracle's copy whenever the manifest changes (`git log --oneline -3 -- tests/golden/wordbag.manifest.sexp` shows three regenerations); tests/m1-handwritten/src/lib.rs:551 prints the macro's line `rulisp[wordbag]: panic in grenade_free (swallowed)` (crates/rulisp-macros/src/lib.rs:897-901; its own :374 already does); examples/fetch/src/lib.rs:24 one line naming 0.4's `on_dump` as the one feature past 0.3 it uses (:795); examples/fetch/src/testserver.rs:59 says the blank line is kept (:42, :61 — nothing strips it); examples/httpd/src/lib.rs:12-18 re-flowed without "not in a later commit" (seven lines kept); examples/httpd/web.lisp:3-4 "nine positional limits" → "an address, eight positional limits" (lib.rs:492-501; two lines kept so :22-30 stays cited); examples/httpd/Cargo.toml:19 gains `"io-util"` (lib.rs:38 imports AsyncReadExt/AsyncWriteExt; fetch's Cargo.toml:19 lists it); Makefile:4 `.PHONY` gains test-httpd test-httpd-ccl (targets :34, :38; 19 names today, 21 targets); ci.yml:100 "httpd suite (the HTTP server example, v0.8's flagship)" → the :214 form; ci.yml:267-268 "httpd.dll will ship in every release" → httpd ships as source; tests/bench.lisp:71-72 "a memchr sweep" → benchmarks.md:90-93's wording (claims.md:418 records the attribution as removed); tests/run-m4.lisp:2 "All suites (M1..M4)" → what it runs (13 suites, neither fetch nor httpd), and run-v05/v06/v07.lisp:2, which copied the line, name their one suite; lisp/src/stored-callback.lisp:3 "Stored callbacks (v0.2)" → "Stored callbacks" (lisp/src/package.lisp:12's twin stays, the file being byte-identical to v0.8.0 for item 11's check; codegen.lisp:540's "(v1)" in a condition message is loader text, left for 1.0). Acceptance: `grep -rn 'v0\.[0-9]' examples/wordbag tests/m1-handwritten/src/lib.rs` empty; `sed -n '4p' Makefile | grep -c 'test-httpd test-httpd-ccl'` = 1; `grep -c memchr tests/bench.lisp` = 0; `grep -c "v0.8's flagship" .github/workflows/ci.yml` = 0; `grep -c 'All suites (M1..M4)' tests/run-*.lisp` all 0; `make audit`, `cargo test -p wordbag`, `make test-httpd` green (S). Done 2026-11-17 (8cbd77c): as listed, examples/wasm/Cargo.toml's "(v0.7)" comment with it. The acceptance grep is `git grep -n 'v0\.[0-9]' -- examples/wordbag tests/m1-handwritten/src/lib.rs` (empty): GNU grep also reads the binaries under the ignored target directories.
10. ✅ **ROADMAP and CHANGELOG records, and the sentences that point at them.** ROADMAP.md:105 (line numbers as this section left them) "eight items ✅ (1, 2, 3, 6, 7, 9, 10, 11)" → "nine items ✅ (1, 2, 3, 6–11)" (items :117-127 carry nine ✅, one ✂, one ☐); :189 and :203 gain the leading ✅ every other numbered item has (51 of 53 do; :146 says 0.7.0 shipped all nine); :779-781 dates the blob legs — two in 0.2, Windows x86-64 in 0.5 (a71af56), Linux aarch64 in 0.7 (2b77a1f), four since — against blobs.yml:42-55; :796 ✅ (v0.4 item 2, CHANGELOG.md:554-555); :807 ✅ (v0.3's groundwork 902bac7 and v0.4 item 7), :805/:812 "refused with cause"; "Later / exploratory" (:819) gains the 0.8 flagship's 1.x findings and streaming responses, and a line on the httpd adversarial pass — not scheduled; httpd stays source-only until it runs — that SECURITY.md:99 and :173 point at instead of the closed v0.8 item 2; CHANGELOG.md's 0.6.0 section loses its nine repeated headings (:261, :276, :283, :290, :298, :311 `### Added`; :334 `### Changed`; :355, :375 `### Fixed` — every other release has one per kind); docs/releasing.md:67's "gh 2.4.0" aside and installation.md:10's "tested with 1.97" dropped or dated. Acceptance: `grep -nE '^[0-9]+\. ' ROADMAP.md | grep -vcE '^[0-9]+:[0-9]+\. (✅|✂|☐)'` = 0; `awk '/^## 0\.6\.0/{f=1;next} /^## /{f=0} f && /^### /' CHANGELOG.md | wc -l` = 3; `grep -c '^\*\*Released as 0\.8\.0\*\*.*nine items' ROADMAP.md` = 1; `grep -c 'ROADMAP v0.8 item 2' SECURITY.md` = 0 (S). Done 2026-11-17 (this commit; SECURITY.md and installation.md in 26b9f89): as listed. The zero-copy bullet says what shipped (an inbound `:bytes` or `(:vec T)` is lent in place on SBCL and ECL since v0.3) and what was refused (zero-copy `:string`); the 0.6.0 section was already ordered Added, Changed, Fixed, so deleting nine heading lines was the whole edit.
11. ✅ **releasing.md for a patch, and the gates.** docs/releasing.md step 1 (:7-11) names 8 of `make check-versions`' 12 sites: add docs/usage.md's `describe` transcript (check-versions.sh:27) and stability §2's "(X.Y.Z everywhere today)" (:28, a site since 5fe4655), and say the `rulisp = "X.Y"` lines are major.minor — a patch leaves them (:10 `MM=${V%.*}`); step 3 (:19-22) gains the patch rule — the goldens byte-identical to the previous tag, `git diff --quiet vPREV HEAD -- tests/golden/lisp-api.sexp lisp/src/package.lisp` (exits 0 against v0.8.0 today), the wordbag golden's diff confined to `:doc` values — because an added export fails only `v06.exported-api-golden` and stability.md:30-31 tells a contributor to regenerate it, after which every gate is green; step 9 (:74-81) gains the Rust API gate's `release-type` for the cycle being opened (`grep -c release-type docs/releasing.md` = 0 today). The gate itself went in with item 1's commit: ci.yml:43 `release-type: minor` → `patch` for this cycle — the tool's 58 Minor-level lints (`*_struct_added`, `*_enum_added`, `trait_added`, `inherent_method_added`, `pub_const_added`, `pub_static_added`) then fail too, a free `pub fn` or `pub mod` has no lint under either — with :39's name "as a patch", the :33-38 comment saying why, stability.md:35 "(`patch` in a patch cycle)" and :63 "a **patch** neither breaks nor adds"; the crates are byte-identical to v0.8.0 at that commit (`git diff --stat v0.8.0 HEAD -- crates/` empty), it was not a push tip and has no run: the gate first ran as `patch` in run 44074265767 (e543529), green; item 3's doc-comment edits leave them API-identical. Acceptance: `grep -c 'everywhere today' docs/releasing.md` = 1; `grep -c 'byte-identical' docs/releasing.md` = 1; `grep -c 'release-type' docs/releasing.md` ≥ 1; `grep -c '^ *release-type: patch' .github/workflows/ci.yml` = 1; `sh tools/check-1.0.sh` prints `ok criterion 3: ci.yml runs cargo-semver-checks-action` (S). Done 2026-11-17 (this commit; the gate in 3a8cd61): as listed. Step 1 accounts for all twelve `need` lines (ten version sites and the two rust-version lines); step 3's reason is stated as the tree has it — an added export is caught by the golden alone (`v06.exported-api-golden`, and `make check-1.0`'s count of exports against golden rows).
12. ✅ **v10-plan corrections the tree already contradicts.** docs/design/v10-plan.md step 2 (:79-80) → "the diff must consist only of std path abbreviations" over 10 ui cases (only non_send_handle.stderr has `std::vec::Vec`); step 3's pin pattern `=` required, not `=?`, and stability §2's shared-version site added to its list; step 5's grep widened to `planned for 1\.0`, `1\.0 decision`, `follows 0\.8` and its page list gaining docs/installation.md:97 and docs/distribution.md:9-15/:263-264; step 1's check gaining "re-anchor every lib.rs/meta.rs citation in BOUNDARY §12 and claims.md"; the Quicklisp issue text's depends-on gaining `uiop` (lisp/rulisp.asd:6); §4 :153 and :88-89 saying which release-type the gate ran as before the 1.0 push; :61's example pin written version-free (`"X.Y.Z"`). Not here: the §1 table's re-measurement, which waits until crates.io serves 0.8.1 — the gate's baseline then. Acceptance: `grep -c uiop docs/design/v10-plan.md` ≥ 1; `grep -c '=?' docs/design/v10-plan.md` = 0; `grep -c 'planned for 1' docs/design/v10-plan.md` ≥ 1; `grep -c '"0\.8\.0"' docs/design/v10-plan.md` = 0 (S). Done 2026-11-17 (this commit): as listed; step 5 names the new pages by heading and quoted phrase rather than by line, and says the two distribution.md sentences change when Quicklisp serves rulisp, not in the 1.0.0 commit.
13. ✅ **Handling conditions** (1.0-cycle work a docs cycle can take; last in the cut order). docs/usage.md gains a short section: the class tree with `rulisp-error` as the root, one `handler-case` reading `rust-error-type`/`rust-error-message`/`rust-error-function-name`, one on `build-error` reading `build-error-stderr`/`build-error-command`, the `use-value` and `retry-build` restarts, the `rulisp-version-skew` warning's readers. 21 condition readers are exported (package.lisp:34-54) and no user page names one (`build-error-stderr` appears only in claims.md:171/:253/:347); 22 of the 47 exports appear on no user page. A claims row per sentence, the footer recounted; stability.md:75-80's "named only in DESIGN.md or the CHANGELOG" reviewed. Acceptance: `grep -c 'handler-case' docs/usage.md` ≥ 1; `grep -cw 'rust-error-message' docs/usage.md` ≥ 1; `sh tools/check-1.0.sh` ok (M). Done 2026-11-17 (26b9f89): docs/usage.md "Handling conditions" — the tree, the 21 readers by class, a `handler-case` on `rust-error` and one on `build-error` (transcripts from SBCL 2.1.11), the two restarts, the skew warning. stability §3 says the page names the protocol. Not taken: whether `crate-package`, `callback-token` and `unregister-callback` belong on the public surface — a 1.0 decision.
14. ✅ **Reserved: one S for what the review finds** (S). Done 2026-11-17 (e543529, 8d37355 and this commit), three things that were no item's. (a) Rust 1.100.0, CI's stable since 2026-11-09, words three diagnostics differently, so the push of 3159ff8 went red at `cargo test --workspace` (run 44073331294); e543529 regenerated crates/rulisp/tests/ui/{module_typo,non_send_handle,stored_callback}.stderr under 1.100.0 — rustc's wording only, no rulisp message — so `git diff --stat v0.8.0 HEAD -- crates/` lists six files: item 3's ten comment lines in three sources and these three expectations. On an older stable (1.97 measured) the three cases mismatch; local cargo steps need `rustup update stable`. e543529's message says the four red jobs all stopped at that test: five were red, and the macOS one never reached it — (b) the macOS runner image (macos-26-arm64 20261112.0504.1) has no ~/.cargo/bin/cargo, which Makefile:1 hard-coded, so `make test-m4` stopped at its first line there in runs 44073331294 and 44074265767. 8d37355 makes the Makefile fall back to `cargo` on PATH; run 44087463702 on it is the cycle's first with all eight jobs green. The four commits before 3159ff8 were not push tips and have no run; the Rust API gate ran as `patch` on e543529 and 8d37355, green. (c) The cycle review — nine lenses over 4197662..e543529, a skeptic per lens, a completeness critic; 36 findings kept, 11 refuted — and its fixes, each verified by a second reader: docs/fetch.md and the `http:request` and `fetch:req-headers` docstrings no longer promise wire order or a verbatim block for the response headers (reqwest's order; a decoded gzip response loses two fields and moves a third — measured), `make-req` trims a header name, "the one exception" is two waits (SECURITY.md, docs/fetch.md, `httpd:server-shutdown`, a comment in examples/fetch/src/lib.rs); SECURITY.md and four register rows no longer cite `fetch.ready-queue-is-bounded` and `fetch.dump-hook-quiesces` for what those tests cannot fail on (the rows cite the code and a hand evaluation: 4200 requests drain 4096 ids; 4 OS threads with the client alive, 2 after the hook); `wasm:` and `rx:` are packages, not veneers (SECURITY.md, docs/usage.md); `wasi-preopen`'s arguments and the `rx` load in docs/usage.md; the ECL and Clozure CL Quicklisp sentence in docs/installation.md (a 589th register row); `rulisp:build-error`'s docstring ("An attempted build"); the register header's two rules; docs/releasing.md step 1 names stability §8's status sentence; v10-plan's pin is version-free; and the corrections to CHANGELOG's surfaces paragraph and to items 3, 10, 11 and 12 above. Left knowingly, for 1.0: the two fetch tests just named do not reach their bound (test work, not text); crates/rulisp/tests/compile_fail.rs:1 says "the five forbidden shapes" of ten; docs/stability.md §8's "Status as of 0.8.0 … follows 0.8" is the release commit's edit.

## v0.8 — the server that owns a listener

The first example that owns a listening socket: `examples/httpd`, an
HTTP/1.1 + h2c server on axum/hyper/tokio whose handlers are Lisp
functions, built on the boundary exactly as 0.7's flagship was — the
maintainer's call of 2026-09-28 ("a recent web server, light and fast,
with good async support"; MCP on rmcp follows it, on its HTTP
transport). The shape is dictated: a stored callback returns no value
to Rust, so the server is fetch's mirror, pull-based — Rust owns the
listener, every connection and the protocol, parks each request in a
bounded queue, Lisp threads pull with capped waits and answer through
the request handle. The panel's probe built it on 0.7.0's macros
unchanged (axum 0.8.9, tokio 1.53.1, hyper 1.11.1; 52 registry
packages, four new over fetch's tree; 2.03 MB stripped with h2;
`audit ok`) and measured it from SBCL: two OS threads and no Lisp thread
per server, 14k req/s with two pullers, h2c answered, 413/503/500 where
they belong, the dump hook quiescing and the restored image serving.
One surface moves, additively: the Rust API gains `rulisp::Inbox`
(item 11), checked as a minor against 0.7.0; ABI 1, `:schema` 1 and the
Lisp API golden's 47 rows (no export added) stand. Every
bound a server cannot ship without — a head timer, a body timer, a
handler timeout, a connection cap, a bounded queue that waits before
503, dead-slot pruning, a bounded dump drain — is in the first feature
commit, because the probe measured the holes and `axum::serve` sets no
timer; the cross-host compile is dispatched from a branch before any
feature; the suite's client is an in-crate `Probe`; a web developer
reads docs/httpd.md first. CI is budgeted on the measured baseline —
run 36690864696 (2026-09-30): 6 min 42 s wall, Lisp jobs 134-397 s; the
0.7 flagship cost +30-50 s per Lisp job — and 0.8's cost was measured the
same way at its close (below). The cycle's gates compared against
v0.7.0, and the aarch64 job loaded its own release asset with
`load-blob-crate`, as the x86-64 job does. Full plan with demand cases,
acceptance criteria and cut order:
[docs/design/v08-plan.md](docs/design/v08-plan.md).
Budget 1 L + 1 M + 7 S, one S reserved for what the review and the pass find.

**Released as 0.8.0** (2026-10-14): nine items ✅ (1, 2, 3, 6–11);
item 4 cut (httpd ships source-only, sixteen assets); item 5
carried (the Windows fetch count passed 24 only at the release — see the
item); item 8 closed by the release commit and the one that opens the
next cycle. One surface moved, additively: the Rust API gained
`rulisp::Inbox`; ABI 1, `:schema` 1 and the 47 Lisp exports are as 0.7.0
left them. CI cost at the close, run 38351565952 (bc5e7ac, 2026-10-13):
6 min 8 s wall, Lisp jobs 166–365 s, against 0.7's baseline of 6 min
42 s and 134–397 s — SBCL/Linux grew most, 168 → 286 s, with the httpd,
v08 and v09 suites; CCL 134 → 166 s, aarch64 173 → 202 s, macOS 234 →
238 s; ECL (291 → 288 s) and Windows (397 → 365 s) got shorter.

1. ✅ Open the cycle on true documents: BOUNDARY §12's fetch rows name the four hosts that run them, README and claims.md add aarch64, ROADMAP's missing ✅ and stale v0.2 sentences, stability.md's "0.6.0 suite" (S). Done 2026-10-01: the three §12 rows cite the `make test-fetch` steps of the four required jobs and the best-effort Windows step; README's job paragraph and claims row 162 add aarch64 (required since 2026-09-30); v0.5 item 1 ✅ with c58ff38; the v0.2 Windows and WASI sentences are records now; stability §1 says "the previous release's suite". Found on the way: two claims rows cited ROADMAP by line numbers that had been stale since v0.3 — they cite by section now, which does not rot; `check-1.0.sh` holds and the footer still reads 362 rows.
2. ✅ The flagship: `examples/httpd` — the pull-based server with every bound in the first feature commit, the `web` veneer with the debugger-in-the-handler-frame discipline, an in-crate `Probe` client, ≈ 33 tests on fetch's route (required on SBCL/Linux, CCL, macOS, aarch64; best-effort on Windows), the cross-host compile dispatched first, the five-lens review and the adversarial pass before any blob ships (L). Progress (2026-10-02): commits 0, 1 and the review's fixes merged to main at 58d4765 — the fifth crate compiled and loaded on every host from the first dispatch; the review (five lenses, 16 skeptics, a critic) found three bounds the first cut lacked — hyper-util's protocol sniff has no timer, one h2c connection could hold 200 streams × BODY-CAP, `respond-file` opened before it stat'ed — and the framing hyper would have asserted on, all closed with a test each (41 tests, 229 checks); commit 2 adds `web.lisp`, the dump tests, BOUNDARY §12's rows and SECURITY's list; the planned adversarial pass was not run, and the maintainer chose to ship httpd as a source-only pattern example instead (2026-10-07). What stands in for it is the pre-merge review's attack lens and the tests it left (slowloris and silent connections, unanswered handlers, a client that left while parked, CRLF/NUL in Lisp headers, racing pullers, double respond, port reuse, reload and dump while serving, the h2 body bound); floods past the queue, huge or lying lengths, h2 SETTINGS floods and rapid reset, a handler that frees or stops its server, descriptor exhaustion and a GC storm under load remain unattacked, and SECURITY.md says the pass was not run. Reframed 2026-10-07 (043da14): docs/httpd.md opens on the split — Rust events, Lisp handlers, a queue between.
3. ✅ The web developer's page: docs/httpd.md (transcripts, the loop's contract, the error discipline, the limits table, testing, deployment), the six-line hello in docs/usage.md evaluated byte-identically by a test, the README sentence, and a claims row per sentence with the footer recounted (S). Done 2026-10-07: docs/httpd.md (168 lines; the JSON transcript uses jzon as the user's choice, and the page's Lisp blocks were evaluated verbatim with their curl output diffed against the page); `httpd.veneer-hello` reads the hello from docs/usage.md (only the port swapped) and asserts docs/httpd.md prints the same text — changing the page's response text alone fails it; README's sentence and job paragraph; installation's `make test-httpd`; 56 claims rows (47 for the page), footer 418 / 370 / 48 / 0. Deferred to item 4: usage.md:44's "four examples ship this way", which becomes true for httpd only when blobs.yml builds it.
4. ✂ The fifth crate across every count site (blobs.yml 16 → 20, releasing, usage, distribution, claims, v10-plan, installation) and the release path rehearsed from a branch with `publish=false` and twenty assets before the tag (M). Cut 2026-10-07 by the plan's own clause: httpd ships source-only, blobs.yml stays at sixteen assets for four of the examples, and docs/releasing.md, docs/distribution.md, docs/usage.md and the CHANGELOG say so. The pass it waited on was not run (item 2).
5. ✅ Windows: the fetch step promoted at ECL's count of 24 green runs; the httpd step starts best-effort on the same procedure (S). Not promoted: 19 consecutive green Windows fetch executions on main from 36388353221 (729b888) to 37575345718 (da4e5d2), short of 24; the step stays best-effort and the count carries into the next cycle, never by calendar. At the 0.8.0 release the count is 26: seven more green executions, 37588981465 (877ff03) through 38351565952 (bc5e7ac), so the threshold is met; 0.8.0 ships with the step still best-effort — the promotion is a change of its own (ci.yml's `continue-on-error`, stability §5, README's table, BOUNDARY §12's fetch rows, claims) and is pending. Promoted 2026-12-04 at 36 green executions, in v0.8.2 item 15; the httpd step stays best-effort.
6. ✅ `load-crate` on a directory signals `crate-not-loaded-error` naming `use-crate`, not the host's stream error (reproduced on SBCL: `SIMPLE-STREAM-ERROR … Is a directory`); tests/suite/v08.lisp on all six Lisp jobs (S). Done 2026-10-07 (942be6e): failing first on SBCL 2.1.11 with SB-INT:SIMPLE-STREAM-ERROR for both spellings (6 of 8 checks); green on SBCL, CCL and ECL through run-m4.
7. ✅ Two macro diagnostics the flagship's author hit: `Option<Handle>` as a result names its real rule, and `on_dump` naming a function with parameters is a rulisp-worded error, not a raw E0308; two trybuild cases (S). Done 2026-10-07 (877ff03, narrowed in the review fixes): `#[diagnostic::on_unimplemented]` was probed on MSRV 1.78 and is not used for an arity mismatch (E0593) or a non-unit result (E0271); the guard is a const assertion on the export's own metadata, on parameters only, so a hook with a result still compiles and is refused by the loader as in 0.7. No Rust API item added; trybuild option_handle_result and on_dump_with_params.
8. ✅ Close the cycle: the pre-release review of v0.7.0..HEAD, the write-up with its falsification evidence and the measured CI cost, stability §3/§8 "as of 0.8", 0.8.0 with sixteen assets (httpd source-only, item 4 cut), and the commit that opens the next cycle with the pins at v0.8.0 (S). Done 2026-10-14: three passes reviewed the cycle — the whole-diff review that is item 9's record (722fd07, 2026-10-07); bc5e7ac's final review of 2268804..HEAD (three lenses — code, documents, release readiness — and a skeptic per finding; four findings confirmed, no code defect: citations re-anchored by hand, the cache stated host-local, the release notes completed, send_timeout's no-deadline branch exercised); and the pre-publish check on 1b89247 (three lenses, a skeptic per finding), which found three older document slips, fixed in 5fe4655 before `cargo publish` (README's fifteen relative links, dead on crates.io since 0.7.0 because cargo records the crate's directory as the README's path, made absolute; stability §2's shared version, stale through two releases and a check-versions site now; the hello's line count). The write-up is the paragraph above, and stability §3 is reviewed for 0.8 and §8 reads as of 0.8.0 (1b89247). Release day as docs/releasing.md: the workflow rehearsed twice from main with `publish=false` — 38468233245 on 1b89247, whose release job failed in the gate step on a GitHub API 502 and passed when the failed job was re-run in place (step 7 says how now), and 38471288870 on 5fe4655, clean — then the three crates published in order (crates.io 0.8.0 ×3), the tag on 5fe4655, and its run 38490986425 green at the first attempt: sixteen assets, `audit ok` on their own hosts and `re-audited 16 assets` on Linux, the Release body the CHANGELOG section. Ultralisp still served 0.7.0 minutes after the tag (`tools/check-dist.sh`; it polls on its own schedule). The commit that follows, 4197662, opens the next cycle — written as 1.0's, re-labelled 0.8.1 on 2026-11-17 (the v0.8.1 section) — with the pins at v0.8.0 — locally `make compat PREV=v0.8.0` is green (the 0.8.0 loader loads this tree's wordbag; API-SUBSET-OK, all 47 entries; the 0.8.0 suite's 716 checks pass with nothing skipped, the versions agreeing again) and v0.8.0's `libwordbag-linux-x86_64.so` loads with `load-blob-crate`, cargo out of reach. The release is dated 2026-10-14 here and in the CHANGELOG: the release commits were made on the 13th UTC, the crates, the tag and the Release went out after midnight.
9. ✅ Reserved: one S for what the review and the pass find; if nothing claims it, the three WASI behaviours 0.7 probed but did not pin (ROADMAP v0.7 item 7's "probed, not pinned") (S). Claimed by the pre-release review (2026-10-07, five lenses' worth in four: inbox, macros, docs, tests; 12 findings verified, all confirmed, plus a critic): send_timeout's overflow on a huge timeout, the on_dump assertion narrowed to parameters, the 503 at stop now carries Retry-After (pinned in httpd.stop-answers-parked-503-and-pulled-finish), every lib.rs citation in BOUNDARY.md and docs/claims.md re-anchored after the diff moved them, the tier-1 sentence matched to the Windows example steps, the free-mid-stream test now observes the producer stop, a refused answer no longer counts as answered in web.lisp. The WASI behaviours stay unpinned.
10. ✅ Added 2026-10-07 by the maintainer, after the httpd discussion: **host tiers** (docs/stability.md §5) — SBCL gets every feature, CCL what CFFI, bordeaux-threads, trivial-garbage, UIOP and standard CL express, ECL the core; no required job demoted (d92a4a0).
11. ✅ Added 2026-10-07 by the maintainer: **`rulisp::Inbox<T>`**, the queue direction of the boundary as a library type (2268804; moved to tests/inbox-fixture in 2c949b3 because wordbag must stay identical to the hand-written oracle). Falsification: tests/suite/v09.lisp; WAIT_CAP_MS at 2000 fails exactly v09.inbox-wait-is-capped, the capacity check removed fails exactly v09.inbox-full-is-backpressure. The cache sweep fix (7e5055e) came from the same week: 180 copies of exited processes, 3.4 GB.

## v0.7 — the freeze rehearsal, and the flagship the ask named

The freeze rehearsal before 1.0 (0.8, the axum flagship, comes first —
the maintainer's call, 2026-09-28), and the first cycle with a flagship on
demand — the maintainer's own ask ("the very first reason I made this
project was wasm; what about the AI-agent programs built in Rust?").
No surface moves: ABI 1, `:schema` 1, the Lisp API golden and the Rust
API (checked as a minor against 0.6.0) all unchanged. The cycle fixes
the two gates that go red on *allowed* changes before 1.0 freezes
them, lands the corrupt-artifact hazard found in v0.6, stops the dist
indexing a test program, promotes what the written procedures have
earned, gives `examples/wasm` the suite it never had and grows it into
a WASI plugin sandbox, makes `make clean` clean, and writes the 1.0.0
plan from a measured rehearsal. Full plan with demand cases, acceptance
criteria and cut order: [docs/design/v07-plan.md](docs/design/v07-plan.md).
Budget 1 L + 1 M + 7 S.

**Released as 0.7.0** (2026-09-30): all nine items, the flagship with
its review and its adversarial pass, a pre-release review of the whole
cycle, and a Rust-built guest in the suite. No versioned surface moved.

1. ✅ **`make compat` tells additive from breaking** — the old tree's
   `rulisp.asd` is assembled from this tree's `rulisp` defsystem and the
   previous release's `rulisp/test`, this tree's golden replaces the
   archived one, and `tests/compat/api-subset.lisp` requires every
   previous entry present and unchanged. Falsified both ways: a
   documented new export turned the old gate red and passes now; a new
   loader file the old `.asd` never loaded fails the old gate and loads
   now; a golden missing `retry-build`, or with `use-crate`'s lambda
   list changed, fails api-subset by name.
2. ✅ **A truncated or corrupt artifact is refused before `dlopen`** —
   `%check-artifact-shape` reads the headers before the cache copy is
   made: ELF section table and every `PT_LOAD`, Mach-O `LC_SEGMENT_64`s,
   PE section raw data, each must end within the file; a violation is
   `crate-not-loaded-error` "truncated or corrupt". Falsified: against
   the unmodified loader `v07.truncated-artifact-is-refused` fails
   because the 60 % cut *loads* (generation bumped, artifact replaced)
   and the 4 KiB head's subprocess log carries `Signal 7`, `CORRUPTION
   WARNING` and `bus error`; after, 13/13 and none of the three; all
   twelve v0.6.0 assets accepted and 36 cuts of them (60 %, 4 KiB,
   −1 KiB) refused naming the segment, section or table that overruns.
3. ✅ **One `.asd` in the tarball** — the ECL smoke's system file is a
   committed template, `rulisp-ecl-smoke.asd.in`, that its `build.lisp`
   writes out as a `.asd` at test time (ignored by git); `git ls-files
   '*.asd'` is `lisp/rulisp.asd` alone and the dist dry run asserts two
   systems, not three. Ultralisp's index still lists `rulisp-ecl-smoke`
   until it polls this tree — `tools/check-dist.sh` now prints the
   dist's system rows so the change is visible when it happens.
4. ✅ **Version-agnostic manifest-golden comparison** — both golden
   tests replace the value of the `:rulisp-version` key by pattern
   instead of the literal `"0.4.0"`: with the golden's version set to
   `9.9.9` both stay green (both red before), any other changed byte
   still turns both red, and releasing.md step 3 has nothing left to
   edit.
5. ✅ **Every attached asset has a job that runs its suite on its host** —
   the macOS fetch step is required (promoted 2026-09-28 after 37
   consecutive green runs; demotion procedure beside it); fetch runs on
   Windows as a best-effort step, `fetch.dll` found by the example's
   audit wrapper — its first run: `audit ok`, 117/117. Streak from
   2026-09-28 (run 36388353221).
6. ✅ **aarch64** — A ✅: the deployment path rehearsed from branch
   `arm-deploy-rehearsal` (blobs.yml + the `ubuntu-24.04-arm /
   linux-arm64 / so / lib` leg and the 16-asset count, not merged):
   `publish: false` dispatch for v0.6.0, run 36388354650 — the arm leg
   built and audited the four examples in 1m1s, the release job
   re-audited 16 downloaded assets on Linux, nothing published. B ✅
   (2026-09-30): promoted in one commit at 26 consecutive green runs on
   main since 2026-09-08 (34173012968 … 36669486379) — the job is
   `(required)` with the promotion/demotion record beside it, blobs.yml
   has the `linux-arm64` leg and expects 16 assets, the release gate
   counts seven jobs, and README, stability §5, releasing, usage,
   installation and the claims register say so. The arm job's own
   `load-blob-crate` step came with the first release that has an arm
   asset, in the commit that opened 0.8.
7. ✅ **The flagship (L)** — *commit 1 done:* `tests/suite/wasm.lisp`
   pins the existing API (15 tests, 46 checks, SBCL/CCL/ECL; four
   mutations — `boom` that no longer traps, `host.notify` swallowing the
   closure's failure, a wrapped memory offset, a wrong expected value —
   each fail the test that names the claim). *Commit 2 done:* the `Wasi`
   handle — fuel mandatory, one memory number for memory, table and
   captured output, a scheduler that never waits (the stock one slept
   3.0 s at zero fuel, measured), stdio as bytes, preopens as the whole
   filesystem — with sixteen `wasm.wasi-*` tests over hand-written
   guests; seven readers established the facts first (the WASI context
   API, every fuel-free blocking path, the output cap's errno — an
   `io::Error` would have been a trap — wasmi's limits, the macros, the
   three Lisps' scratch idioms, the guests), then the branch run was the
   cross-host check: run 36663154994 on `wasi-sandbox`, 8/8 green at the
   first attempt — the sixteen tests ran on Windows (588 checks, the
   symlink test skipping itself), macOS arm64 and Linux aarch64 (599),
   SBCL/CCL Linux (602) and ECL (582); the escape refusals answered the
   same EPERM through cap-std's manual resolver on macOS and Windows as
   through Linux's openat2. A five-lens adversarial review of the branch
   (rust, sandbox attacks, test vacuity, hosts, docs; every unreproduced
   finding given a skeptic; a critic last) found 21, kept 19, all fixed
   before the merge: preopens are now read-only (a guest wrote 8 MiB of
   host disk for 5,000 fuel and could plant symlinks), the guest's
   descriptors are capped at 256 and released when the run ends (a
   guest exhausted the image's descriptors and kept them until the
   handle was freed), `_start`'s type is checked at load, NUL bytes and
   malformed or repeated environment keys are refused, a `(start)`
   section that exits is refused by name, every method answers rather
   than blocks while another thread is inside a run, entropy comes from
   the OS instead of a thread-local RNG that registered a fork handler,
   the wall-time estimate says minutes where it said seconds, and the
   tests pin the two-memory/two-table refusal, the unaligned and the
   stderr cap, the (start) section's fuel, the defaults of stdin and
   argv, and configuration after a run. Two review remarks were refuted
   by their skeptics (an aligned cap is not a defect; inheriting stdin
   would be caught). *The pass, done:* attacks written against the
   finished sandbox, each now a test or a stated limit. Found and closed:
   **host calls are not metered by fuel** — `random_get` of 1 MiB in a
   loop ran 103.6 s on 100,000 fuel (1e9: days), `fd_readdir` of a
   5,000-entry directory likewise — so the time inside host calls has a
   budget of a second plus a microsecond per unit of fuel (the same
   guests now trap at 1.10 s; `wasm.wasi-host-time-is-budgeted`); **a
   FIFO inside a preopen blocked the run forever** — a preopen now
   offers regular files and directories only
   (`wasm.wasi-special-files-are-refused`). Attacked and held, now
   pinned: unbounded recursion and a WASI call without an exported
   memory are traps (`wasi-traps-leave-the-image-standing`); the cap
   cuts inside a call and inside an iovec, `table.grow` answers −1 at
   the bound (added to the output and memory tests); `path_filestat_get`
   outside is EPERM and an opened subdirectory is its own root
   (`wasi-every-path-call-stays-inside`); reading through the wrapper
   works — readdir, filestat, seek, pread (`wasi-reads-through-the-
   wrapper`); `fd_renumber` onto stdout loses nothing and writes nothing
   (`wasi-renumbering-stdout-loses-nothing`); a second thread's call
   during a run answers at once (`wasi-busy-handle-answers`); fuel and
   memory at u64's maximum, a memory number of 0, and freeing the handle
   from another thread during a run behave (probed, not pinned). Stated
   as limits in SECURITY.md and on `make-wasi`: in-process, not
   isolation; ~3× the memory number resident; one host call in flight;
   the module file's size; real clocks, real entropy, names and sizes
   under a preopen and the text of its symlinks; a slow or changing
   filesystem. Two mutations fail exactly the tests that name them (the
   budget check removed; the file-type check removed — that one hung
   the suite until the test got a writer that releases a wrongly
   admitted open, so a regression now fails instead of hanging CI).
   SECURITY.md is
   re-cited and says `make-wasm` is for trusted modules, as its docstring
   now does. The item: `examples/wasm` gets the suite it never had
   (six README claims, SECURITY.md's "supported approach", three blobs
   per release, zero tests), then grows a WASI plugin sandbox: a second
   `Wasi` handle on wasmi 0.50 + wasmi_wasi 0.50 + cap-std (117 packages,
   no C, 43 s cold build, audit-clean — probed), fuel and one memory cap
   that also bounds captured stdio, explicit args/env/preopens, exit code
   as a value; hand-written `.wat` guests; an adversarial pass over the
   sandbox claims before the tag. Boundary features it would want are
   recorded as 1.x findings, not 0.7 wire changes.
8. ✅ **`make clean` removes every regenerable artifact** the suite leaves
   in the tree — every `.gitignore` entry by name (a 3.9 GB checkout back
   to 40 MB, `.git` included; `git clean -Xdn` then lists nothing); `clean-cache` removes the loader's cache on request and
   prints its size first.
9. ✅ **Close the cycle (M)** — the release gate counts the `cargo
   tests` job too (eight jobs; a red semver gate, golden, trybuild or
   audit now refuses a tag); `docs/design/v10-plan.md` written from a
   rehearsal measured again on this tree: the re-export hide is
   invisible to cargo-semver-checks (196 of 196 pass), hiding the
   runtime's items fires five `*_now_doc_hidden` lints as a minor and
   passes as a major with 0 checks — and, new against the panel's
   record, it changes two trybuild expectations (`Rc<Vec<u8>>` where
   rustc printed `Rc<std::vec::Vec<u8>>`), so the 1.0 commit
   regenerates them; the macros crate is not checkable by the tool at
   all. Stability §3 and §8 read as of 0.7; 1.0 follows 0.8.

**Pre-release review** (2026-09-30, the whole `v0.6.0..HEAD` diff). No
defect in behaviour; documents that disagreed with the code, and a gap
in the release procedure. A real Rust program built for `wasm32-wasip1`
ran in the sandbox for the first time — arguments, environment, stdin,
files, EPERM, EROFS, read_dir, the exit code, `thread::sleep` panicking
into a trap, fuel, a failed allocation, the output cap — and showed that
`make-wasi`'s own example numbers refused it: Rust asks for 17 pages of
memory before it runs, the example said 1 MiB (now 16 MiB, and says
why). BOUNDARY §9 said a section-stripped ELF is refused; it loads, as
it should — the sentence is corrected and
`v07.section-stripped-artifact-still-loads` holds the loader to it (an
over-refusing check fails it). The release workflow was rehearsed on
HEAD for the first time — sixteen assets built and audited on four
hosts, `libwasm` with its WASI dependencies audited on macOS and
Windows at last — and the rehearsal is now a step of
docs/releasing.md, before crates.io, with the notes step guarded so it
can end green. The Rust guest is committed, by the maintainer's call,
as `tests/wasm-guests/rust-guest.wasm` with its source, and
`wasm.wasi-runs-a-toolchain-built-module` makes that run a test rather
than a record.

Not in v0.7 (causes in the plan): an axum HTTP server with Lisp
handlers — probed clean (47 packages, 38 s, §7 sweep ok) and decided as
**the 0.8 flagship**, pull-based like fetch's mirror; an MCP example on
rmcp as the flagship (feasible — probed over a duplex — but its standard
transports are what §7 refuses or duplicates, and it is fetch's whole
pattern again as a fifth crate: the candidate after axum, whose HTTP
transport it builds on), tokenizers (ready for 1.x, one
flagship per cycle), llama.cpp (cmake/libclang/C++ on every job,
`abort()` on fault, no hermetic model), candle (fails the audit: a
transitive `lscpu` spawn), rig/async-openai (a second TLS stack for
what fetch already gives), a new `examples/wasi` crate, wasmi 2.0,
compiling real `.wasm` in CI, preview2/the component model, hiding
`rulisp::runtime` early, a docs/api.md generator, a benchmark refresh,
the Quicklisp submission, and every earlier refusal.

## v0.6 — the no-break cycle, measured

docs/stability.md §8 criterion 3 asks for one full cycle after v0.5 with
no break on any surface. v0.6 is that cycle, and it makes the claim a CI
fact: each of the four surfaces gets a gate keyed to the 0.5.0 release
(cargo-semver-checks, a golden of the exported Lisp API, three-way
loader/crate/suite compatibility pinned to v0.5.0, an `abi_version()=2`
fixture), the last BOUNDARY §12 GAP closes, and the loader defects the
panel reproduced — the ones only a pre-freeze minor may fix — land
classified up front. No new boundary feature, no flagship; ABI 1 and
`:schema` 1 untouched. Full plan with demand cases, acceptance criteria
and cut order: [docs/design/v06-plan.md](docs/design/v06-plan.md).
Budget 2 M + 12 S. **All fourteen items shipped by 2026-09-11; released
as 0.6.0 on 2026-09-14** (crates.io, tag `v0.6.0`, a GitHub Release with
12 re-audited assets cut through the new CI gate). stability.md §8
criterion 3 — one cycle after v0.5 with no break on any surface — is
met by this release: every gate item 3, 6 and 7 built stayed green from
0.5.0 to 0.6.0, and the one non-additive change (item 9) is a §4
soundness fix on record.

1. ✅ **Restore-failure dead pointers** — a crate whose reload failed on
   image restore kept the dead library's pointers; the next dump's hook
   run jumped into unmapped memory (SBCL `CORRUPTION WARNING`). Every
   foreign slot is stubbed with the functions now; `describe` says so;
   `v06.restore-failure-leaves-no-live-foreign-pointer` restores without
   the artifact and runs the hooks — red on the old loader (three checks,
   the fault in the log), green on SBCL and CCL after.
2. ✅ **`m4.gc-finalization` GC-timing assumption** — the aarch64
   "failure" was the pre-GC assertion racing a nursery collection inside
   the constructor loop (the handles were dropped as they were made);
   reproduced on x86-64 with a 256 KiB nursery, 4 of 5 runs. The test now
   holds all 1000 handles while it counts them, then drops every
   reference and runs the unchanged bounded GC loop — 0 of 5 under the
   same mutation. The arm promotion clock restarts at this commit
   (2026-09-08). Promotion, once the streak is documented (ECL's
   precedent: 24 runs over 35 days), is ONE commit: drop
   `continue-on-error`, rename to "(required)", add the
   `ubuntu-24.04-arm / linux-arm64 / so / lib` leg to blobs.yml and raise
   its asset count from 12 to 16, docs/releasing.md "twelve" → sixteen,
   the README §Status table, stability.md §5, usage.md's release blob
   list, docs/claims.md's two host rows, and a `load-blob-crate` step on
   the arm job (Case A exercised on arm). A second, *different* arm
   failure is a real finding: the job stays best-effort and this entry
   says how many runs it has.
3. ✅ **Cross-version gates pinned to v0.5.0** (M) — `make compat` on
   every push: the v0.5.0 loader loads this tree's wordbag (any warning
   but `rulisp-version-skew` is an error) and the v0.5.0 suite runs
   against this tree's loader (366/366 today); the release-asset step is
   pinned to v0.5.0. Both directions falsified: a renderer emitting
   `:schema 2` is refused by the old loader, and a changed `free` return
   value fails ten old-suite checks. `v06.abi-mismatch-refused` loads a
   fixture whose `abi_version()` answers 2 and expects the refusal with
   nothing registered — the §12 row that said "no suite test simulates
   a mismatch" now cites it. The pins move at each release
   (docs/releasing.md step 9).
4. ✅ **Close the last §12 GAP** (M) — the audit dispatches on the
   artifact's magic, not the host: ELF via `nm`, Mach-O via `nm` or
   rustup's `llvm-nm`, PE via rustup's `llvm-readobj --coff-imports`
   against Windows' analogues of a signal handler; a format it cannot
   read fails. The Windows CI job runs `make audit` (its self-test
   rejects the fixture DLL), and the release job re-audits all twelve
   downloaded assets on Linux before attaching them — verified with a
   `publish: false` dispatch for v0.5.0 (12 `audit ok`, assets
   untouched). `grep -c '^|.*GAP' BOUNDARY.md` is 0.
5. ✅ **"Required" becomes a release gate** — `tools/required-ci-green.sh`
   in the release job: the tagged commit's latest CI run must have every
   `(required)` job and `MSRV` green; no run, in progress, or fewer than
   six such jobs refuses, naming the job; `skip-ci-gate` is the loud,
   documented override. Live: a scratch tag on a commit with no CI run
   was refused before any asset was touched; v0.5.0 passed. The matching
   repository ruleset on `main` is the maintainer's call — it would
   force every change through a pull request — and is not set.
6. ✅ **Rust API gate** — `cargo-semver-checks` over the three crates
   against the latest crates.io release with `--release-type minor`, in
   the cargo-tests job on every push (196 checks per crate, green on
   HEAD). Falsified: renaming `Error::msg` reports
   `inherent_method_missing` and fails. `rulisp::runtime` stays public
   and checked; hiding it is the 1.0 major's first commit.
7. ✅ **Lisp API gate** — `tests/golden/lisp-api.sexp` pins the 32
   exports with kind, superclasses and lambda lists;
   `v06.exported-api-golden` compares it on every host (lambda lists
   exactly on SBCL, by parameter names on CCL and ECL). Falsified: a
   golden without `retry-build` fails naming it. From here every
   package.lisp change co-updates the golden — item 8 is the first.
8. ✅ **Export what the docs already name** — `rulisp-version-skew` with
   its three readers and the eleven condition readers that were internal
   while their siblings were exported (32 → 47, the golden regenerated in
   the same commit); a class documentation on every exported condition,
   `crate` and `callback-token` (when it is signaled, which restart) and a
   docstring on every exported reader; `v06.exports-are-documented` keeps
   it so (red today: 13 classes and 10 readers). `Error::msg`'s Rust doc
   no longer names `<crate>:rust-error`.
9. ✅ **`crate-generation` is a reader** — the exported `setf` let a stale
   handle into a new library (reset the counter, reload); the writer is
   gone, `v06.crate-generation-is-read-only` checks no exported symbol
   names a setf function, and the panel's probe now stops at the `setf`
   with an undefined-function error. A §4 soundness fix, the cycle's one
   non-additive Lisp change; the v0.5.0 suite under `make compat` only
   ever read the counter and stays green.
10. ✅ **A cargo that cannot run is `build-error`** with a `retry-build`
    that looks cargo up again, identically on every host. Before: SBCL
    let the host's error escape, CCL signaled with an empty stderr, and
    the restart re-ran the old lookup — the test's one-shot retry showed
    the old code looping forever on CCL. `v06.missing-cargo-is-a-build-error`
    asserts the class, a non-empty stderr, the restart, and a retry that
    recovers; `rulisp::*cargo*` (internal) names the missing program
    without touching the environment.
11. ✅ **`Option<f32>`/`Option<f64>` NIL** was a host TYPE-ERROR on SBCL
    and CCL — the wrapper passed a fixnum 0 in the value slot; the
    placeholder is typed now. `opt_scale`/`opt_scale32` joined wordbag
    (oracle shims and the manifest golden co-updated);
    `v06.option-float-nil-is-none` was red on the old codegen and is
    green on every host. quickstart states the plain-scalar policy as it
    is: host-checked.
12. ✅ **Renamed artifacts** — the "not a rulisp crate" refusal now says
    to pass `:crate` (distribution.md shows the call), and a load that
    does not commit deletes the cache copy it made before verifying
    (best-effort on Windows). `v06.renamed-artifact-names-the-fix` and
    `v06.failed-load-leaves-no-cache-copy` were red on the old loader.
13. ✅ **Quicklisp dist dry run in CI** — `make dist-dryrun` exports HEAD
    with `git archive`, finds every `.asd`, and `quickload`s every system
    each defines with no cargo reachable (off PATH, `RULISP_CARGO` pointed
    at nothing — rulisp's lookup would otherwise find `~/.cargo/bin`):
    `rulisp`, `rulisp/test`, `rulisp-ecl-smoke` load. Falsified: a
    top-level `use-crate` in an exported suite file turns it red, and so
    does a reachable cargo. stability §9 no longer claims `rulisp/test`
    is excluded from the dist — it loads; only running it needs cargo.
14. ✅ **Close the cycle** — `tools/check-1.0.sh` holds the mechanical
    part of the exit criteria (run by the MSRV job); `tools/check-dist.sh`
    says which rulisp the Ultralisp dist serves (0.3.0, a week after the
    v0.5.0 tag — releasing.md step 8 is a command now, and the source
    cleanup on ultralisp.org is the maintainer's); §12's 110 drifted
    `file:line` ranges re-anchored by a four-way verification and a
    checker, its three false "no test" cells cite the tests that exist,
    and `v06.invalid-utf8-is-invalid-argument` drives status 3 end to
    end; the stale ROADMAP sentences, the claims count, CHANGELOG's
    surfaces paragraph and stability §3's review result are in place.

Found during item 1 (closed by v0.7 item 2 — the check runs before the
copy on the load path, which the restore path shares): a **truncated
artifact at restore** — the file is present but cut
short, as a partial copy leaves it — faults inside glibc's `dlopen`
(SBCL: `Signal 7 … Continuing with fingers crossed`; ld.so's load lock
is left held, so a later `reload-crate` from another thread hangs; CCL
hangs at startup). Reproduced by the item-1 attack agent on SBCL 2.1.11
and CCL 1.13 (scripts in the session scratchpad). The stub itself works;
the hazard is the dlopen of a corrupt file, which no check precedes. A
fix would validate the object file's headers against its size before
`dlopen` (ELF, Mach-O and PE each need their own ~15 lines) — an S item
if wanted, with a test that truncates the artifact between dump and
restore.

Found during v0.7 item 2, not scheduled: `m4h.reload-under-load` failed
ONCE on CCL in CI (run 36404431479 attempt 1, job 108869644728; green on
the rerun and in every other CCL run since the test landed 2026-09-03) —
one `UNDEFINED-FUNCTION` caught by a thread round-tripping strings while
the crate reloaded. Not reproduced locally on CCL 1.13 in 40 iterations
(120 reloads, 4.3 M calls) with the same loader. The GREET/ECHO wrapper
calls only loader functions a reload never rebinds; `commit-bindings`
unbinds nothing when the export set is unchanged; CCL's `export` leaves
an already-external symbol alone and its documentation store is locked.
The fuzzers now print each unexpected condition's report text instead of
the object, so the next occurrence names the function and its arguments.

Not in v0.6 (causes in the plan): a flagship (no external request),
hiding `rulisp::runtime` (the 1.0 major), a deprecation round (nothing
to deprecate), renames, scheduled arm promotion (the streak decides),
scalar coercion, structured error payloads, Miri/sanitizers/soak,
introspection APIs without a consumer, and every v0.4/v0.5 refusal.

## v0.5 — a 1.0 candidate a stranger can verify

**Released as 0.5.0 on 2026-09-04** (crates.io, tag `v0.5.0`, GitHub Release with 12 audited assets). Items 1–9 and 11 shipped; 10 cut.

Make every front door true — CI runs what BOUNDARY §12 cites, releases
exist, docs.rs and the REPL explain themselves — fix the two defects §12
cannot see, and write down what 1.0 promises. No new boundary feature, no
flagship (still no external request; the tracker holds one closed
soundness issue). ABI 1 frozen; every wire change is an additive manifest
key. Full plan with demand cases, acceptance criteria and cut order:
docs/design/v05-plan.md (three-proposal panel, two verifying judges).

1. ✅ **Run the fetch suite in CI** — 23 tests §12 cites as enforcement had
   only ever run on the maintainer's machine; since c58ff38 (2026-09-02)
   the SBCL/Linux and CCL/Linux jobs run `make test-fetch` (the macOS
   step, required since v0.7, and the aarch64 job run it too; Windows
   best-effort).
2. ✅ **docs/stability.md** — the four versioned surfaces, semver and
   deprecation policy, host support = the required matrix with the
   promotion/demotion procedure, the manifest key-class rule, the 1.0 exit
   criteria, and the Quicklisp prerequisites (listed, not scheduled). The
   SBCL/Linux job now proves `(ql:quickload :rulisp)` needs no cargo.
3. ✅ **CCL pin semantics** — confirmed and fixed: with a 4 MiB buffer
   lent for 600 ms, another thread completed 0 collections on CCL (~30
   unpinned); the loader now pins only for a memcpy there. The test
   counts completed collections via the host GC counter — its first
   version counted requests and passed on the broken code, its second
   let a warm-up window through; the shipped one starts counting at the
   call.
4. ✅ **Falsifiable fuzzers** — per-generation live-count reconciliation
   (captured wrappers, so reloaded generations reconcile against their own
   copy), `RULISP_FUZZ_SEED` in messages and as a CI dispatch input, and
   `m4h.reload-under-load` for the §4 cross-reload claim. Mutation-tested:
   skipping half the frees makes the race fuzzer fail.
5. ✅ **Manifest skew rule + `:rulisp-version`** — the key-class rule is
   normative in BOUNDARY §11; every crate records the rulisp it was built
   with, and an older loader warns (`rulisp-version-skew`, a
   style-warning) and loads anyway. The golden carries a placeholder
   version so a release bump does not rewrite it. The 0.3-loader exposure
   of `on_dump` is stated in the changelog rather than re-fixed.
6. ✅ **REPL front door** — all three layers: docstrings synthesized from
   the manifest on every function and handle class, `describe-object` on
   a crate, and Rust `///` carried as the `:doc` enhancement key with a
   proper string escaper in the renderer (the golden now carries nine).
7. ✅ **docs.rs front door** — `///` on the three macros with the
   attribute grammar and the type table, `missing_docs` clean on `rulisp`
   and `rulisp-macros`, a compiled crate-level doctest, `make doc` and a
   CI step with `RUSTDOCFLAGS=-D warnings`.
8. ✅ **Release engineering + Linux aarch64** — every `v*` tag now
   yields a GitHub Release with twelve audited assets (three required
   hosts × four examples, named for `load-blob-crate`; Windows unaudited,
   recorded in BOUNDARY §12) and the CHANGELOG section as body; v0.4.0
   was backfilled the same way and its Linux blob loads. The first macOS
   run found a real audit bug (an inner `_signal` read as a signal
   import). `rust-version = "1.78"` with an MSRV job that also checks
   generated code, `make check-versions` (fails on a skewed site),
   docs/releasing.md, and `SBCL / Linux aarch64 (best-effort)` — green on
   its first four runs; its one failure, on the 0.5.0 release commit,
   was `m4.gc-finalization`'s pre-GC assertion racing a nursery
   collection inside the constructor loop — a timing assumption in the
   test, reproduced on x86-64 with a 256 KiB nursery, never an arm
   difference. Fixed in v0.6 item 2, where the promotion clock restarts.
9. ✅ **`:string` ASCII fast path** — a typed check-and-store loop in
   both directions, babel from the first char/byte ≥ 128, a peek before
   any allocation so non-ASCII text pays nothing extra: 64 KiB ASCII
   1015 → 318 µs (3.2×), non-ASCII unchanged. Differentially tested
   against babel on all three hosts (no counterexample in ~12k checks)
   and swept adversarially through echo; zero-copy `:string` stays
   refused.
10. ✂ **Miri over the generated shims** — cut, as the plan's cut order
    said to do first: the shims are macro-generated and byte-identical
    to the hand-written oracle crate under the golden gate, so the
    expected yield of a nightly Miri job did not justify another
    best-effort CI leg this cycle. Not deferred to a date; re-proposed
    only with a concrete UB hypothesis.
11. ✅ **User-facing docs claim audit** — 371 claims across README and
    the six docs pages, each cited in docs/claims.md or corrected (45
    were flagged; 24 false). It found two loader defects, not just prose:
    docstrings naming a nonexistent `<crate>:rust-error`, and `describe`
    printing doc prose where the call shape belongs. One support table,
    per-host benchmark columns, and two CI steps that follow the pages'
    own instructions (local-projects, a downloaded release asset).

Not in v0.5 (causes in the plan): a flagship example, vocabulary round 2,
zero-copy `:string`, a retroactive `:schema 2`, print-object polish, a
soak workflow, cargo-fuzz/sanitizers (Miri fits; sanitizers cannot
coexist with SBCL's signal-driven GC), `cargo rulisp new`, LispWorks/
Allegro/ABCL/ocicl, macOS x86_64 blobs, Quicklisp (1.0), constructor
`&key`, push callbacks, dlclose, any ABI bump.

## v0.4 — enforced, everywhere

Issue #1's reporter praised the boundary because "the surrounding
invariants are otherwise enforced rather than merely documented" — and
0.1.0–0.2.1 were yanked over the one claim that wasn't. v0.4 makes that
property total: every normative BOUNDARY.md claim becomes a compile error,
a runtime check, or a non-vacuous test on every claimed host, and the §10
dump discipline becomes structural. ABI 1 stays frozen; nothing here adds
an ECL load-time toolchain requirement. Full plan with demand cases and
acceptance criteria: docs/design/v04-plan.md (scoped by a three-proposal
panel with two verifying judges).

1. ✅ **BOUNDARY conformance sweep** — §12: all 103 normative claims
   classified with verified citations. The six pre-verified prose-only
   gaps got tests, plus two the sweep itself found (per-library
   last_error isolation; loader-side `(:option :bool)` rejection).
2. ✅ **De-vacuous m7** — the dump/restore test now really runs on CCL
   (`uiop:dump-image` → `ccl:save-application`; assertions live in
   `*image-entry-point*` since CCL's toplevel is fixed), plus a new
   finalizer assertion: a pre-dump handle GC'd after restore must not make
   a foreign call. First real CCL execution passed immediately — the
   machinery was portable all along; only the test was missing.
3. ✅ **`on_dump`** — a declared zero-arg shutdown export in
   `rulisp::module!`, auto-registered as a dump hook by the loader
   (wire-additive `(:on-dump "symbol")` key; validated at macro AND
   loader). fetch converted; the flagship test dumps an image with a
   tokio transfer live and restores it — the two tests v0.3's risk table
   promised.
4. ✅ **ECL deploy story** — no `dump-image` exists there (verified);
   `asdf:program-op` is the delivery path. Three traps found and
   documented (docs/distribution.md Pattern B′): the distro ECL cannot
   satisfy ASDF's default static link (its `cmp.asd` names a `libcmp.a`
   the package does not ship), so `:no-uiop t` + a prologue `require`;
   `:no-uiop` also drops the entry-point wiring; and the bundled ASDF
   3.1.8.8 cannot `program-op` the dependencies from a cold cache — load
   them first. `tests/ecl-program` is the smoke consumer, run by the ECL
   job (`make test-ecl-program`). The adversarial verification of this
   item also found a real core bug on every host — two processes sharing
   a cache could crash each other (copy names were unique only per
   process) — and rulisp's load-time compiles went quiet, since a
   deployed ECL program printed fifty compiler notes per crate load.
5. ✅ **`#[rulisp(constructor, name = "…")]`** — wordbag's second
   constructor (`make-word-bag-from`) is the demand case; the attribute
   grammar became strict on the way (misspelled keys used to be ignored
   silently). Oracle, manifest and golden co-updated; trybuild pins the
   four rejection paths.
6. ✅ **Reusable signal-audit tool** — `tools/rulisp-audit.sh`, run over
   all four examples by `make audit` in CI; `tools/audit-fixture` imports
   `signal()` on purpose and the self-test requires the audit to reject
   it. The last GAP row in BOUNDARY §12 closed with it.
7. ✅ **docs/benchmarks.md** — dated, release-profile baseline with host,
   toolchain and raw `make bench` output; the CHANGELOG multipliers trace
   to two of its rows. It also says plainly that `:string` is the slow
   path (UTF-8 codec, deliberately deferred) — pass bulk data as `:bytes`.
8. ✅ **ECL CI promoted to required** — 24 consecutive green runs since
   2026-07-29 (35 days), item 4's program-op smoke included. The workflow
   carries a written demotion procedure so a flake is handled in one
   honest commit, never by quietly flipping a flag.

Not in v0.4 (causes in the plan): boundary vocabulary round 2
(`(:vec :string)`, multiple values, tagged enums), the push/doorbell
callback layer, reload semantics for on_dump, a new flagship example,
print-object polish, LispWorks/ABCL/ocicl, Quicklisp (1.0, user
decision), constructor `&key`, anything that would `dlclose`.

## v0.3 — prove it on something hard, and keep it fast

Theme: v0.1 froze the boundary, v0.2 filled in types and callbacks; v0.3
takes a demanding real consumer and makes the performance claims defensible.
The flagship is an **async HTTPS client** (`examples/fetch`: reqwest +
rustls on a tokio runtime), chosen because CL's TLS story is genuinely
painful and because tokio is the hardest test of the v0.2 thread contract.

A design panel (three independent designs, two judges) settled the API:
**pull-based**, two handles (`Client` owning the runtime + readiness queue,
`Req` per in-flight request), bodies pulled chunk-by-chunk as `:bytes`,
headers crossing as the raw CRLF field block in `:bytes` both ways, every
wait capped in Rust with the loop in Lisp, and a thin pure-Lisp veneer
providing conditions, restarts and `with-client`. Headline finding:

> **It requires zero new boundary features.** No wire change, no ABI bump,
> no new type token. `:bytes` in callback params, `(:vec :string)`,
> core cancellation and `Vec<Vec<u8>>` were each examined and refused with
> cause — the pull design either doesn't need them or is better without.

### Prerequisites (all zero-wire, ABI 1 preserved)
- ✅ **Bulk `:bytes`/`:vec` marshalling** — pinned vector + `memcpy` fast
  paths, element-wise fallback retained. Measured: 1 MiB byte transfer
  **24× faster**, a 65k-element `i64` vector **307× faster**. A flagship
  moving megabyte bodies could not ship on the old marshaller.
- ✅ **Duplicate `:lisp-name` rejected at the manifest** — shipped v0.2.1
  silently shadowed the loser (two `#[rulisp(constructor)]` fns on one type
  both compute `make-<type>`), leaving it unreachable with no diagnostic.
- ✅ **`#[rulisp(constructor)]` on a `&self` method is a compile error**
  with the workaround in the message — it used to drop the receiver and
  surface as a raw `E0061` inside generated code.
- ✅ **Contract text** (BOUNDARY §7/§10): cap blocking waits in Rust,
  refuse re-entry from runtime threads, and the surprising one — dumping
  with live foreign threads succeeds silently, so thread-owning crates need
  an explicit shutdown called from a dump hook.

### Remaining
- ✅ `examples/fetch` — shipped, with its Lisp veneer and a hermetic
  loopback test server. An adversarial review (3 lenses, per-finding
  verification) produced **18 findings, all 18 confirmed**, most reproduced
  empirically; every one is fixed and covered by a regression test. The
  sharpest were: a failed `download` reported as success (the sink drain
  loop could exit without ever re-entering the read that carries the
  error), an uncapped default body size that would exhaust the Lisp heap,
  CRLF request-splitting through caller-supplied header values, an
  audit-gate regex that could never fire because glibc imports are
  version-tagged, and a `TaskGuard` ordering that published "done" before
  releasing the admission permit.
- ✅ **Windows works** — and earlier than planned. `uintptr` is derived
  from the pointer size (naming a C type was wrong on LLP64, where
  `unsigned long` is 32 bits); the loader is abstracted over
  `dlopen`/`dlsym` and `LoadLibrary`/`GetProcAddress`; artifact naming
  knows Windows drops the `lib` prefix and uses `.dll`; the unique-copy
  load policy, added for macOS dyld caching, also sidesteps the DLL-in-use
  lock. Three real portability bugs surfaced on the way, none of them
  Windows-only in principle: a Cargo.toml scraper that could not tolerate
  CR, the golden fixture broken by CRLF translation, and Lisp format
  strings whose `~` end-of-line continuation is not the tilde-newline
  directive once a CR sits between them (the tree is now pinned to LF).
  The CI job is **required**, at 177/177. (It runs three fewer assertions
  than Linux: `fx.target-check` guards a couple of them behind
  `#+(and x86-64 linux)`.)
- ✅ A worked Deploy recipe (docs/distribution.md), including the two things
  that bite silently: platform-named artifacts and quiescing foreign
  threads in a dump hook.
- **Quicklisp: deliberately deferred to 1.0.** Until then rulisp ships via
  Ultralisp (and crates.io for the Rust side) — a pre-1.0 API does not
  belong in a dist users treat as stable.

Explicitly **not** in v0.3: the push/doorbell layer (no `StoredCallback` in
the example — declaring one forces `compile-file` and a C toolchain on ECL
at binding-generation time), streaming uploads, cookie/redirect/proxy
configuration, zero-copy `:string`, constructor `&key`.


v0.1.0 shipped the frozen boundary (BOUNDARY.md, ABI 1) and the PyO3-style
developer experience. Everything below is **additive on the wire** — the
manifest's ignore-unknown-keys rule and the universal `dealloc(ptr, size,
align)` ABI were designed so these land without an ABI bump.

Items are grouped by theme; roughly priority-ordered within each. Demand
notes reference real cases hit while building the examples.

## v0.2

### 1. Type vocabulary: binary data and optionals

- ✅ `:bytes` — **shipped** (0.2 dev): `&[u8]` / `Vec<u8>` crossings, same
  `(ptr,len)` + dealloc convention strings use, no UTF-8 validation.
  Verified on SBCL + CCL; oracle/golden updated in lockstep.
- ✅ `(:option T)` — **shipped** (0.2 dev): `Option<scalar/&str/&[u8]>`
  params and `Option<scalar/String/Vec<u8>>` results as a (present, value)
  pair; Lisp NIL ↔ None. `Option<bool>` is rejected at compile time (nil
  cannot distinguish None from Some(false)). rx gained `first-match`.
- ✅ `(:vec T)` — **shipped** (0.2 dev): `&[scalar]` params / `Vec<scalar>`
  results as element-counted `(ptr,len)`, freed via
  `dealloc(ptr, len*size, align)`; Lisp side gets specialized arrays.

### 2. Stored and cross-thread callbacks

- ✅ **Shipped** (0.2 dev): `StoredCallback<A>` + `rulisp:callback` tokens
  — registered closures Rust may store, clone and invoke from any thread
  (foreign threads are adopted; verified on SBCL AND CCL). Fail-safe
  lifetime: a dead id warns and errors, never dangles. The wire is the
  `userdata` slot v1 reserved — ABI 1 unchanged. Demand case closed: wasm
  host functions (examples/wasm `on-notify` + guest.wat).
- ✅ Queue-polling: documented as a five-line user pattern in
  docs/usage.md — a dedicated helper adds nothing over it. Superseded
  2026-10-07: `rulisp::Inbox` is that helper, because the pattern's real
  cost was not the five Lisp lines but each thread-owning crate
  re-deriving the capped wait, the bound and the close on the Rust side.

### 3. Constructor `&key` arguments

**Deferred with cause** (was: deferred from M3). Dogfooding overturned the
premise: `(rx:make-regex "[0-9]+")` reads strictly better than
`(rx:make-regex :pattern "[0-9]+")` — all real constructors so far take
0–2 obvious positional arguments. Revisit only when a multi-argument
constructor demand case appears, and then as an OPT-IN attribute
(`#[rulisp(constructor, keyargs)]`), not a blanket rule.

### 4. Distribution tooling

- ✅ `rulisp:load-blob-crate` + the `lib<name>-<os>-<arch>.<ext>` naming
  convention, and `.github/workflows/blobs.yml` building release blobs for
  Linux x86-64 and macOS arm64 (dispatch + release tags) — the two legs
  of 0.2. Windows x86-64 joined in 0.5 (a71af56) and Linux aarch64 in
  0.7 (2b77a1f): four legs since, sixteen assets a release.
- Since closed: the worked Deploy recipe shipped in v0.3
  (docs/distribution.md Pattern B); Quicklisp submission is a 1.0
  decision (docs/stability.md §9), with the dist dry run in CI since v0.6.

### 5. Portability

- ✅ **ECL callback segfault — root-caused and fixed** (0.2 dev): an
  apparently unreported ECL bug (`si:make-dynamic-callback` doesn't
  GC-protect its libffi closure metadata — writeup for upstream filing in
  docs/upstream/ecl-dynamic-callback-gc.md). rulisp natively compiles
  trampolines on ECL instead of eval'ing them; full suite now green on
  ECL 21.2.1 (139/139), with one documented platform limitation:
  foreign-thread stored-callback invocation (ECL cannot adopt foreign
  threads).
- ✅ Image dump/restore on non-SBCL hosts: the m7 test runs for real on CCL
  and on Windows since v0.4 (item 2); ECL has no image dump and ships
  `program-op` executables instead (docs/distribution.md Pattern B′).
- Windows: shipped in 0.3 (`uintptr` derived from the pointer size,
  `LoadLibrary`/`GetProcAddress`, artifact naming without the `lib`
  prefix); the Windows job is required and runs the full suite.

### 6. Performance

- Zero-copy paths for `:bytes`/`:string` (static-vectors,
  `with-pointer-to-vector-data`) where the borrow contract allows.
  Shipped for vectors going in, refused with cause for strings: since
  v0.3's bulk marshalling a simple specialized vector passed as `:bytes`
  or `(:vec T)` is pinned and lent in place where the host can pin it —
  SBCL and ECL; CCL copies it since v0.5 (BOUNDARY §4). Zero-copy
  `:string` was refused in v0.3 and v0.5 (the "not in" lists above;
  v0.5 item 9 took the codec gain under the copy contract).
- ✅ A small benchmark suite (call overhead, string sizes, callback round
  trips) so regressions are visible: `make bench` (tests/bench.lisp),
  in 0.3 with the v0.3 groundwork (902bac7); its dated baseline is
  docs/benchmarks.md, v0.4 item 7.

### 7. DX polish

- Opt-in `Display`-driven `print-object` for handles (DESIGN.md §6.4).
  Refused with cause in v0.4 and v0.5 ("print-object polish" in the
  "not in" lists above): no demand case, and a veneer can specialize
  `print-object` on a handle class today.
- ✅ Wasm linear-memory access via `:bytes` — shipped alongside `:bytes`
  (bounds-checked `memory-read`/`memory-write` + a guest function summing
  a host-written buffer). Host functions via stored callbacks shipped
  with 0.2 (§2 above); WASI is 0.7's flagship — the `Wasi` sandbox
  (v0.7 item 7).

## Later / exploratory

- Tagged enums / richer value types (UniFFI-style semantics without the
  per-call serialization cost).
- Multiple return values mapped to CL `(values ...)`.
- What the 0.7 flagship would have used, had it existed (each a new type
  token, so `:schema` 2 and additive in 1.x — the flagship needed none):
  `(:vec :string)` for argument lists, environments and export names
  (`wasi-arg` is one call per item, `wasm-exports` is comma-joined); a
  structured trap payload, kind and exit code in one condition, instead
  of a message the caller parses; several values from one call (exit
  code, stdout, stderr); a stored callback that returns a value to the
  guest — host functions implemented in Lisp with results.
- What the 0.8 flagship would have used (docs/design/v08-plan.md item 2,
  "Findings for 1.x"; new type tokens again, so `:schema` 2 and additive
  in 1.x — the server needed none): `(:option (:handle …))` as a result,
  "the next request or NIL" in one call where `httpd:server-wait` and
  `httpd:take-request` are two; `(:vec :string)` for header names, query
  parameters and route captures, where the CRLF header block is 0.8's
  spelling; several values for a request's method, path and query, three
  calls today; a record type for a request's parts.
- Streaming responses and server-sent events in `examples/httpd` — not
  in 0.8 (CHANGELOG 0.8.0; docs/httpd.md, "Not in this example"). The
  plan's measure of it, as example code: `respond-start` / `write` /
  `finish` over a channel body, about 80 lines plus the backpressure
  proof fetch needed and a test axis (docs/design/v08-plan.md,
  "Explicitly not in v0.8").
- The httpd adversarial pass — not scheduled; httpd ships source-only
  until it runs. The pass planned for 0.8 was not run (v0.8 item 2):
  floods past the queue, huge or lying lengths, HTTP/2 SETTINGS floods
  and rapid reset, a handler that frees or stops its own server,
  descriptor exhaustion and a GC storm under load remain unattacked, as
  SECURITY.md lists ("What the HTTP server bounds, and what it does
  not"). A release asset for httpd (v0.8 item 4, cut) waits on it.
- Bulk zero-copy data via Apache Arrow's C data interface.
- LispWorks / Allegro / ABCL validation.

## Non-goals (unchanged from v0.1)

Auto-binding arbitrary existing crates; `&mut self` across the boundary;
`dlclose`/true unloading; Rust holding Lisp object references. See
DESIGN.md §1.
