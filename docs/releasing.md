# Releasing rulisp

One version string, released together: the three crates, `rulisp.asd` and
the tag (docs/stability.md §2). The steps below are in the order that has
worked; each has a check, so a slip is caught before the next step.

1. **Bump.** Set the new version in `crates/rulisp/Cargo.toml` — the
   source of truth — then in every site `make check-versions` lists: the
   other two crates, the two path-dependency pins, `lisp/rulisp.asd`, the
   README status line, the `rulisp = "X.Y"` lines in docs/quickstart.md
   and docs/usage.md (major.minor — a patch leaves them), docs/usage.md's
   `describe` transcript and docs/stability.md §2's
   "(X.Y.Z everywhere today)". The script's other two checks hold the
   three crates to one `rust-version`; a bump leaves it alone.
   docs/stability.md §8's "Status as of X.Y.Z" sentence is outside the
   script: re-read it and re-date it by hand.
   `make check-versions` must pass; `cargo build` refreshes
   `Cargo.lock`, which is committed. The standalone fixtures
   pin rulisp by path in their own locks: run `cargo update -p rulisp`
   with `--manifest-path tests/m1-handwritten/Cargo.toml` and with
   `--manifest-path tests/inbox-fixture/Cargo.toml` and
   `tests/token-fixture/Cargo.toml`, and commit all three.
2. **CHANGELOG.** Rename `## Unreleased (…)` to `## X.Y.Z — YYYY-MM-DD`.
   The release workflow takes that section, verbatim, as the GitHub
   Release body — and fails if it cannot find it.
3. **Golden.** Nothing to do for a version bump: both golden tests
   replace the value of the golden's `:rulisp-version` key, whatever it
   is, with the running version before comparing byte for byte.
   Regenerate the goldens only when the renderer's output changed.
   **A patch** adds a check that no gate makes. The Lisp API golden and
   the package definition are byte-identical to the previous tag —
   `git diff --quiet vPREV HEAD -- tests/golden/lisp-api.sexp lisp/src/package.lisp`
   exits 0 — and the wordbag manifest golden differs from that tag's
   inside `:doc` strings only (read
   `git diff vPREV HEAD -- tests/golden/wordbag.manifest.sexp`):
   anything else there means the macros' rendering or the fixture
   moved. The reason: an added export is caught by the golden alone
   (`v06.exported-api-golden`, and `make check-1.0`'s export count
   against its rows), docs/stability.md §1 tells a contributor to
   regenerate it in the same commit, and `make compat` passes an
   addition by design — after that every gate is green and the patch
   has grown a surface.
4. **Gates.** Before the push, `sh tools/check-advisories.sh` asks
   osv.dev about each crates.io package in `Cargo.lock`, the lockfile
   the release assets are built from, and must print
   `no known advisories`, or list only records judged as below;
   otherwise it lists every hit. A hit is fixed
   in this release: a targeted `cargo update -p <crate>`, or the
   example's `Cargo.toml` when the fixed version is outside the range
   it asks for; then run the suites of the examples that compile the
   crate. A record that names no fixed version, as RustSec's
   unmaintained and unsound notices often do, has no such fix: the
   maintainer decides it before the tag, by replacing the dependency or
   by writing in the cycle's ROADMAP section, under the record's id,
   what it means for each asset that compiles the crate. While such a
   record stands, the weekly run below stays red by design, and its
   list is read against those ids. A tag's assets are
   never rebuilt to change their dependencies (SECURITY.md, "Supported
   versions"). The same script runs every week in
   `.github/workflows/advisories.yml`, whose runs hold up nothing. Then
   push and wait for every required CI job plus
   `MSRV` and `cargo tests` to be green. Never tag on a red run — and
   the release job checks: before it attaches a single asset,
   `tools/required-ci-green.sh` looks up the tagged commit's CI run and
   refuses, naming the job, unless every `(required)` job, `MSRV` and
   `cargo tests` (the Rust API gate, the manifest golden, trybuild, the
   signal audit, clippy) concluded success (no run, or a run still
   in progress, refuses too). The `skip-ci-gate` dispatch input is the
   documented override; it prints a warning in the release log.
   **Rehearse the release workflow on this commit before step 5** —
   crates.io cannot be undone, and the examples' release-profile builds
   and their audits on macOS and Windows run nowhere else: Actions →
   `blobs` → Run workflow with `tag` = `main` and `publish` unchecked
   builds and audits all sixteen assets, runs the CI gate and the
   re-audit, and publishes nothing. The release notes are checked only
   when publishing, so check them here too: after step 2,
   `awk -v v=X.Y.Z '$1=="##" && $2==v {p=1; next} $1=="##" {p=0} p' CHANGELOG.md | grep -q .`
   must succeed.
5. **Publish to crates.io** — one command for the three crates (cargo
   1.90 or later; the five examples are `publish = false`):

   ```sh
   cargo publish --workspace
   ```

   cargo verifies all three before it uploads the first, then uploads
   them dependencies first, waiting for each to be indexed.
   `cargo publish --workspace --dry-run` shows the plan and uploads
   nothing. One crate at a time, in dependency order, does the same:

   ```sh
   cargo publish -p rulisp-runtime
   cargo publish -p rulisp-macros
   cargo publish -p rulisp
   ```

   When this release fixes a hole that makes earlier ones unsound, yank
   those now, once the three uploads are indexed (Yanking, below), and
   check each crate:
   `curl -s -A 'release-check' https://crates.io/api/v1/crates/<crate>/versions | jq -r '.versions[] | "\(.num) \(.yanked)"'`
   must print `true` beside every version yanked.

6. **Tag, and push the tag.** `git tag vX.Y.Z && git push origin vX.Y.Z`.
   The tag push runs `.github/workflows/blobs.yml`: release-profile builds
   of four of the examples (wordbag, rx, wasm, fetch; httpd ships as
   source) on every required host, each run through
   `tools/rulisp-audit.sh` on its own host and again, all sixteen
   together, in the release job on Linux (BOUNDARY §7), attached to a
   GitHub Release for the tag with the CHANGELOG section as its body.
7. **Check the assets.** `gh release view vX.Y.Z` lists sixteen:
   `lib<crate>-linux-x86_64.so`, `lib<crate>-linux-arm64.so`,
   `lib<crate>-darwin-arm64.dylib` and `<crate>-windows-x86_64.dll` for
   `wordbag`, `rx`, `wasm`, `fetch`. A
   host that flaked is re-run for the same tag from the Actions tab
   (`blobs` → Run workflow → the tag); existing assets are replaced. A
   release job that failed on a GitHub API error (`gh: Server Error` in
   the gate step, seen in the 0.8.0 rehearsal; the gate now tries each
   call three times before it refuses) is re-run in place, the
   build jobs' results standing:
   `gh api -X POST repos/onlyarche/rulisp/actions/runs/<run id>/rerun-failed-jobs`.
8. **Ultralisp.** The dist polls GitHub on its own schedule and has
   lagged a tag by days. Run `sh tools/check-dist.sh` until it prints
   the new version; if it has not within a day, the place to look is the
   Ultralisp project page — its sources and its check queue — not the
   tree. Users then get it with `(ql:update-dist "ultralisp")`. Quicklisp
   is a 1.0 decision (docs/stability.md §9).
9. **Open the next cycle.** Add `## Unreleased (<next version> development)`
   at the top of CHANGELOG.md, and move the previous-release pins to the
   release just made: the Makefile's `PREV ?=`, and in
   `.github/workflows/ci.yml` `make compat PREV=vX.Y.Z` with the step
   name above it, and both `gh release download vX.Y.Z` lines (x86-64
   and aarch64) — they compare every push against the last release, so
   they cannot be moved at step 1. With the pin on it, the release just
   made knows the tokens it added: move the exports of
   tests/token-fixture into `*old-vocabulary*` in
   tests/compat/new-tokens.lisp. In ci.yml, set the Rust API
   gate's `release-type` — and the word in its step name and in the
   comment above it — to the kind of release the cycle being opened
   is: `patch` for a patch cycle, `minor` for a minor
   (docs/stability.md §1's gate sentence states the same rule). A 1.0.0
   commit, when the maintainer makes one, would set `major` for its one
   push (docs/design/v10-plan.md §2 step 4), and the commit that opens
   1.1 would set `minor` once crates.io serves 1.0.0 — the release the
   gate then compares against. The gate's `version:` pins
   cargo-semver-checks itself, and only a deliberate commit moves it,
   one whose run log shows the new version and each crate's
   `N checks: N pass, M skip` line. Bump it when a cycle opens, here,
   or when stable's rustdoc JSON leaves the formats the pinned version
   reads, which fails the gate loudly (`unsupported rustdoc format`)
   instead of passing it. The clippy step at the end of the same job runs a
   pinned toolchain, `toolchain: '1.100.1'` and `cargo +1.100.1` (two
   sites, moved together), so a new stable's clippy lints cannot turn the
   job red with no commit; on stable, its rustdoc lints (`-D warnings`) and
   trybuild messages still can. That pin, too, moves only by a deliberate
   commit, one that settles what the newer clippy reports, in the code
   or as an allow with its reason in the manifest's `[lints.clippy]`.
   A lockfile update whose crates need a newer rustc fails the step
   until the pin moves. The runner images are named, not `-latest`, in
   ci.yml and blobs.yml: a label moves only by a commit that also
   updates README's support table, when GitHub retires an image or a
   cycle chooses a newer one. ROADMAP's section for the next cycle says
   the cycle is open.

**Yanking.** A release found unsound is yanked from crates.io
(`cargo yank <crate>@X.Y.Z`, all three crates) once the release that
fixes it is published (step 5), and the GitHub Release notes say so —
with gh 2.4.0, which has no `gh release edit`,
`gh api -X PATCH repos/onlyarche/rulisp/releases/<id> -F body=@notes.md`;
the tag stays. 0.1.0–0.2.1 were yanked this way after issue #1
(see CHANGELOG 0.3.0), and 0.3.0–0.8.1 are yanked with 0.8.2, for the
`async` constructor (see CHANGELOG 0.8.2).
