# Changelog

Notable changes per release. Versions are shared by the Rust crates
(`rulisp`, `rulisp-macros`, `rulisp-runtime` on crates.io) and the ASDF
system. The C ABI has its own version, checked at load time: **ABI 1 since
0.1.0, unbroken** — every type added since is wire-additive.

## Unreleased (0.9.0 development)

### Security

- **Soundness: `rulisp::module!` tells handle types apart by type.** The
  manifest names a handle type by its `RUST_NAME` and the loader makes
  one class per name, so in every release up to 0.8.2 a value of one
  type could be used, and freed, as another from safe Rust: through a
  `HandleType` implemented by hand, another crate's handle type of the
  same name, metadata written by hand, or another crate's export listed
  in `module!`. Each export's hidden metadata now carries the handle
  types of its signature and the crate that made it, and `module!`
  compares both at compile time (BOUNDARY.md §5). *What stops
  compiling*: a listed fn whose handle type is not in `handles:` and a
  handle listed twice (both were refused at load); `module!` in one
  crate listing an export of another, which was refused at load too
  unless the two shared a C prefix. The one shape of that kind that
  worked is a package's example or second target listing the exports of
  its own library: put `module!` in the crate that has the exports.
- **Soundness: a scalar in a signature is the primitive.** It was known
  by its last path segment, so a type of the user's own called `i64` was
  exported as `:i64` and its shim wrote the whole value into Lisp's
  eight bytes. The shims are written with `::core::primitive` types, the
  bool and `Option` flags among them. *What stops compiling*: a type
  named `i8`..`u64`, `f32` or `f64` that is not that primitive, an alias
  such as `type i64 = isize` included; an alias of the primitive itself
  still builds.
- A user's own `env!` macro or constant `None` no longer reaches the
  manifest's text through the macros' expansion, and `\` in a
  constructor's `name = "…"` is refused.

### Added

- **`#[rulisp::export(name = "my-add")]` names a free fn's export**, and
  `#[rulisp(name = "…")]` a method's, as it already did beside
  `constructor`. It is the Lisp name; the C symbol keeps the Rust one.
  *Breaks a crate that already wrote it*: `export`'s arguments were
  dropped unread, so such an export kept its derived name and now gets
  the one it asked for.

### Changed

- **An argument with no meaning is a compile error**: an unknown key in
  `#[rulisp::export(…)]`, any argument to it on an `impl` block, any
  argument to `#[rulisp::handle]`, all ignored until now. A `name` given
  twice is refused too, and so are `,`, a backquote and
  control characters in one, which do not read as part of a symbol.
- Two exports whose Lisp names differ only in case are refused at load
  as duplicates: names are interned in upper case, so one hid the other.
- **An `async fn` export is a compile error.** Its call only makes a
  future, and nothing polls it: with a `()` result it compiled, a call
  returned NIL and the body never ran, an `on_dump` hook's included. Any
  other result already failed, with rustc's `mismatched types`; all now
  get one message that names the way out: keep a runtime in a handle,
  start the work in one export and wait a capped time for it in another
  (docs/quickstart.md §5). *What stops compiling and did work*: (1) an
  async helper inside an exported `impl`, called only from Rust: every
  fn there is checked, listed in `fns:` or not, so move it to a plain
  `impl` block; (2) an
  `async fn` that an attribute under `#[rulisp::export]`, such as
  `#[tokio::main]`, turns into a plain one: write that attribute above
  `#[rulisp::export]`, or, for a method, keep the attributed fn in a
  plain `impl` and call it from an exported plain method.
- A `()` result is checked to be one. A plain method of an exported
  trait `impl` with an inherent `async` method of the same name compiled,
  and its call made and dropped the inherent one's future; it is now
  rustc's `mismatched types`. Give one of the two another name.

- **ECL: a crate with callbacks is refused under the bytecodes
  compiler.** After `(ext:install-bytecodes-compiler)` it loaded, and
  its callbacks crashed after a garbage collection; `load-crate` now
  signals `manifest-error`, and `(ext:install-c-compiler)` switches
  back. A crate without callbacks loads as before, and so does one whose
  callback shapes got their trampolines before the switch.

### Fixed

- A parameter may have any name. One named like a local of the shim
  (`out`, or `x_ptr` beside a `&str` called `x`) or like the exported fn
  itself, and a fn named `out`, failed to build with an error about
  generated code.
- Raw identifiers: a fn, method, handle or error type named `r#…` gives
  its name without the `r#`. A fn, method or handle type made the macro
  panic; a parameter showed as `r#type` in the Lisp docstring.
- A method's shim calls that method by path. A parameter named `this`
  took the receiver's place, and a method that `#[cfg]` removed could
  fall through `Deref` to another of its name.

## 0.8.2 — 2026-12-22

**Surfaces this cycle.** A patch, with one soundness fix (docs/stability.md
§1 and §4). *Lisp API*: the golden's 47 rows and `lisp/src/package.lisp`
are byte-identical to v0.8.1 (`git diff --quiet v0.8.1 HEAD --` both;
`make compat PREV=v0.8.1`: API-SUBSET-OK); `invalid-argument-function-name`
names the function for a refused octet sequence or `:vec` element, where
0.8.1 gave NIL, through internal helpers only. *Rust API*: no item added,
removed or changed — the gate (cargo-semver-checks 0.52.0 against
crates.io 0.8.1) is set to `patch` for the cycle and passes as one. The
one move is the soundness fix under Security: a constructor's shim binds
its value to the handle type the manifest names, so a constructor whose
value is not that type no longer compiles. For a crate that compiled
soundly nothing changes: release builds of wordbag and rx are
byte-identical before and after the fix. The crates' sources otherwise
differ from 0.8.1 in comments (a `SAFETY:` reason on each `unsafe`
block), `#![deny(unsafe_op_in_unsafe_fn)]` in rulisp, two
`[lints.clippy]` tables and `HandleType`'s rustdoc, which names the hole
still open (Security). *Manifest schema*: unchanged; apart from the
`:rulisp-version` value, the blobs' manifests differ from 0.8.1's in one
`:doc` string, wasm's `make-wasi`, and in none in wordbag (its golden has
no diff), rx or fetch. *ABI*: 1. *The examples*: httpd ends a connection
with a lingering close; wasm moves to wasmi 0.51.5; Cargo.lock moves the
assets' dependencies past their advisories; docstrings change, and no
function is added, renamed or removed.

### Security

- **Soundness: a constructor's value is boxed as the type its signature
  names, so an `async` constructor no longer compiles; 0.3.0 to 0.8.1
  are yanked.** `#[rulisp::export]` accepted
  `#[rulisp(constructor)] pub async fn new() -> Self` without a warning.
  The call's value is the future, and the shim boxed it as the handle,
  so a method call, `rulisp:free` or the finalizer then took the
  future's memory for the handle type: undefined behaviour from safe
  Rust, in every release from 0.3.0 to 0.8.1 (0.1.0 to 0.2.1 are yanked
  already, for issue #1). The same shim trusted the `Result` it read
  off the signature: behind an alias that swaps `Result`'s parameters,
  a constructor declared to make a `B` boxed an `A`. A constructor's
  shim now binds the value to the handle type the manifest names (a
  bare `Self` read as the impl's type) before boxing it, and both fail
  to build with rustc's `mismatched types`, `expected Counter, found
  future` and `expected B, found A` (trybuild
  `crates/rulisp/tests/ui/async_ctor.rs` and `ctor_result_alias.rs`).
  What stops compiling is a constructor whose value is not its declared
  type: one in `impl A` that returns another handle type `B` builds as
  before, and the manifest and the C ABI do not change. Found by the
  cycle's review. With this release the three crates' versions 0.3.0
  to 0.8.1 are yanked from crates.io (docs/releasing.md, "Yanking");
  depend on 0.8.2 or later.
- **Known, and not fixed in this release: handle types are told apart
  by name.** The manifest names a handle type by its `RUST_NAME`, and
  the loader makes one class per name, so a glue crate whose
  signatures use two handle types of one name (from two modules or
  crates), or a `HandleType` implemented by hand, gets one type's
  shims called on the other's memory, from safe Rust — in every
  release, this one included. Closing it changes the Rust API, so it
  is planned for 0.9.0, as a soundness fix. Until then give each
  handle type its own name, list it in `rulisp::module!`, and
  implement `HandleType` only with `#[rulisp::handle]` (BOUNDARY.md
  §5, SECURITY.md).
- **The wasm asset is built on wasmi 0.51.5, past CVE-2025-66627.** The
  wasm asset of every release from 0.4.0 to 0.8.1 (on three hosts
  through 0.6.0, four since 0.7.0) is built on wasmi 0.50.0, which has
  CVE-2025-66627 (GHSA-g4v2-cjqp-rfmq, high): a use-after-free when the
  host cannot allocate the growth of a linear memory. A guest reaches it
  when its `memory.grow` passes the limiter and the host's allocator
  then fails — under `wasm:make-wasm`, which has no limiter, under
  `wasm:make-wasi` with very large limits, or on a host without memory
  overcommit. examples/wasm now asks for wasmi and wasmi_wasi 0.51 and
  gets 0.51.5 (the fix is in 0.51.3). The wasm suite passes unchanged on
  SBCL, CCL and ECL. Two defaults of wasmi's change with it, and no test
  pins either: a guest's interpreter stack can now take 8 MB of host
  memory, where 0.50 stopped it at 1 MiB, and recursion stops at 1000
  calls, not 1024. SECURITY.md and `wasm:make-wasi`'s docstring count
  the stack beside the memory number.
- **The other dependencies compiled into the release assets are past
  their advisories.** The same releases' fetch asset carries advisories
  in rustls (two medium — TLS 1.3 handshake messages accepted across
  encryption levels, secrets in `Debug` output — and two low), in
  rustls-webpki and webpki-roots (distrusted emSign intermediates
  accepted) and in h2 (a denial of service through empty DATA frames),
  and one each in tokio and url whose affected functions nothing in the
  asset calls; the wasm asset since 0.7.0 carries one in rustix,
  likewise not called. Cargo.lock moves each to a fixed release in its
  semver range (h2 0.4.21, rustls 0.23.49, rustls-webpki 0.103.17,
  webpki-roots 1.0.12, tokio 1.54.2, url 2.5.9, rustix 1.1.6), and three
  that no asset compiles (serde_json, quinn-proto, quinn-udp): sixteen
  packages move, with form_urlencoded (for url) and the five of wasmi,
  and nothing else. On 2026-12-18 an OSV query of the 236 crates.io
  packages in Cargo.lock finds no advisory (26 records on 11 packages
  before). The three crates on crates.io contain none of these
  dependencies, and their own four do not move. A tag's assets are built
  from that tag's Cargo.lock, and so is a re-run: the assets of 0.4.0 to
  0.8.1 stay as they are, and 0.8.2's are the first without these
  advisories.

### Fixed

- **httpd: an answer written before the request was all read is no
  longer followed by a reset.** After a 408, 413, 431 or an early 503
  hyper dropped the connection while the client was still sending; the
  kernel reset it, and a reset discards what a Windows client has not
  yet read — the answer was written and never seen (on Linux the client
  got a broken pipe and could still read it). The server now ends every
  connection with a lingering close: FIN, then what the client still
  sends is discarded until it closes, one second at most, with the
  connection's permit held meanwhile. `httpd.early-answer-ends-in-a-
  clean-close` fails without it. This is the cause of two of the four
  httpd tests that fail on Windows (os error 10053); the suite's probe
  now reads while it writes, as a client does. The other two gave a
  connection to a closed port one second to be refused, which Windows
  takes longer over; they wait five. On Windows the suite passed for
  the first time in CI run 47290069840 (2026-12-04: 228 checks there,
  `Fail: 0`); the step stays best-effort, and its green streak is
  counted from that run. The httpd suite is 236 checks (232).
- **`invalid-argument-function-name` names the function for every
  refusal.** An octet sequence or a `(:vec …)` element refused while it
  was marshalled (`(wordbag:sum "abc")`, `(wordbag:deltas '(:a :b))`)
  signalled `rulisp:invalid-argument` with the reader NIL, where the
  class and docs/usage.md say it is the Lisp function called. The two
  signals in lisp/src/ffi.lisp carry the name now, and
  `v08.condition-readers` reads it on both paths. The main suite is 751
  checks on SBCL and CCL (747) and 731 on ECL (727). An optional octet
  parameter, `(:option :bytes)`, hands the name on in a wrapper of its
  own, and `fetch.refused-body-names-the-function` reads it there: a
  string given as fetch's request body is refused while it is
  marshalled, before any request is made, and the condition names
  "fetch:make-req". The fetch suite is 136 checks (134).
- **The httpd suite's dump test no longer loses a race with its own
  probe.** The dump hook stops the servers, then the probes; a probe
  aborted its connections at once, so the 503 a server had just written
  to a parked client was sometimes unread and `httpd.dump-hook-quiesces`
  failed with "gone: connection closed" (1 run in 7 here, 1 in 6 under
  CPU load). A probe's connections now get up to 250 ms to reach their
  end before the abort, out of the shutdown's grace, which still bounds
  the whole (`probe-shutdown`'s GRACE-MS, the dump hook's 2 s). The
  probe is the suite's client; no server behaviour changes.
- **`make dist-dryrun` finds an sbcl outside /usr/bin.** Its stripped
  PATH (`/bin:/usr/bin`, to keep cargo out of reach) also hid an SBCL
  installed under /usr/local; the target resolves `$(SBCL)` before it
  strips the PATH.
- **The test system names everything its suites use.**
  tests/suite/httpd.lisp called `alexandria:flatten`, which
  `rulisp/test` (`#:rulisp #:fiveam`) does not declare: it came in only
  through dependencies (cffi, bordeaux-threads and fiveam each depend on
  alexandria); the suite has its own `flatten` now. The header of
  crates/rulisp/tests/compile_fail.rs no longer counts "five" forbidden
  shapes over ten cases.
- **The release gate takes a short SHA and survives one bad API
  answer.** `tools/required-ci-green.sh 2b7e163` answered `release
  refused: no CI run for 2b7e163` for a commit whose run was green (the
  API's `head_sha` filter matches the full SHA only), and one failed
  `gh api` call refused a release. The lookup now resolves its argument
  in the checkout (a short SHA, a tag or `HEAD`; outside a checkout only
  40 hex digits pass, and anything else is refused by name with exit 2)
  and gives each `gh api` call three attempts five seconds apart. The
  `JOBS_TSV` self-test path is unchanged.
- **Two tests of the fetch example can now fail on what they are named
  for.** `fetch.ready-queue-is-bounded` made 40 requests against a cap
  of 4096; it makes 4200 and asserts that exactly 4096 ids remain and
  that the oldest 104 are the ones dropped. `fetch.dump-hook-quiesces`
  compared the process's thread count with a baseline taken while the
  client was alive; it counts the threads named `rulisp-fetch` in
  /proc/self/task and asserts none is left after the hook (Linux; other
  hosts skip the count as before). SECURITY.md no longer says that no
  test reaches the cap or holds the threads' exit. The fetch suite is
  134 checks (132).
- **`httpd.dump-hook-quiesces` can fail on the threads too.** It had the
  comparison the fetch test lost, and passed with both runtimes left
  running after the hook. It counts the threads named `rulisp-httpd…`
  in /proc/self/task, asserts at least one before the hook and none
  after it (Linux; other hosts skip the count as before). The httpd
  suite is 232 checks (231).

### Added

- **A test reads the eleven condition readers no test called.**
  `rust-error-function-name`, `rust-panic-function-name`,
  `invalid-argument-function-name`, `invalid-handle-function-name`,
  `stale-handle-generation`, `stale-crate-generation`,
  `crate-not-loaded-name`, `build-error-command` and the three
  `rulisp-version-skew-` readers were exported, documented in
  docs/usage.md with hand-run transcripts, and read by no test or
  example. `v08.condition-readers` provokes each condition on wordbag
  and asserts what they return: "crate:function" in lower case, the
  handle's and the wrapper's generations, the name or path asked for,
  cargo's command line as one string — `NIL` with no `retry-build`
  restart for a directory that has no Cargo.toml or no `[package]`
  name. No export is added. The main suite is 743 checks on SBCL and
  CCL (716) and 723 on ECL (696).
- **A test pins the message of a panic whose payload is not a string.**
  The runtime gives `std::panic::panic_any(7u8)` the message
  `"panic (non-string payload)"`, and BOUNDARY §12 marked that branch
  untested. tests/inbox-fixture gains the export `panic_non_string`
  and `v09.non-string-panic-payload` asserts the condition, its message
  and its function name. The loader's docstring for
  `rust-panic-message` said such a payload "reads as its type"; it
  says what the runtime does. BOUNDARY §12's legend states that a
  runtime-check or test row may name a limit in its cell. The runtime's
  message is unchanged. The main suite is 747 checks on SBCL and CCL
  (743) and 727 on ECL (723).
- **Three tests pin what 0.7 probed in the WASI sandbox and left
  unpinned** (examples/wasm needed no change for them — none of the
  three is a defect). `wasm.wasi-limits-at-u64-max-are-taken-as-given`:
  fuel and the memory limit at 2^64−1 are neither refused nor clamped;
  a guest runs as it does under small numbers and `wasi-fuel-left`
  reads the maximum less what it consumed.
  `wasm.wasi-memory-limit-zero-admits-no-memory`: a limit of 0 is zero
  bytes, not "no limit" — a module declaring one page is refused at
  `make-wasi`, and the new guest tests/wasm-guests/wasi-zero.wat
  (0 pages, a table of 0 entries) runs, gets −1 from `memory.grow` and
  `table.grow`, and can write nothing.
  `wasm.wasi-free-during-a-run-is-deferred`: `rulisp:free` from another
  thread during `wasi-run` returns T at once, the handle is freed to
  every later call, and the run goes on to the end of its fuel on a
  store dropped only when it returns (on Linux the test sees the
  preopen's descriptor outlive the free; other hosts skip that part).
  SECURITY.md gains what follows from them: numbers set that high leave
  a 32-bit memory or table only wasm32's 4 GiB (measured: a guest's
  memory and, in another run, its table each reached 4.3 GB resident)
  and a 64-bit one, which make-wasi loads too (wasmi's default
  configuration has memory64 on), only the host's allocator; 0 is not
  "unlimited"; and a free does not stop a run. The wasm suite is 219
  checks (197); the main suite is 773 on SBCL and CCL (751) and 753 on
  ECL (731).
- **A test shows that a guest under a memory limit of 0 can write
  nothing.** `wasm.wasi-memory-limit-zero-admits-no-memory` asserted
  that wasi-zero.wat leaves stdout and stderr empty, which could not
  fail: that guest never writes. The two checks are dropped, and
  `wasm.wasi-memory-limit-zero-writes-nothing` runs a new guest,
  tests/wasm-guests/wasi-zero-write.wat, which grows its memory by a
  page if it can and then writes three bytes with `fd_write`. Under a
  limit of 0 the grow fails, the iovec lies outside a memory of 0
  pages, and the run ends in a `wasm:wasm-error` ("Pointer out of
  bounds") with both streams empty; under 1 MiB the bytes are written.
  The wasm suite is 222 checks (219); the main suite is 776 on SBCL and
  CCL (773) and 756 on ECL (753).
- **A test reads what the lingering close holds.** The lingering close
  (the first Fixed entry) keeps the connection's permit, and the server
  takes every permit back before it counts as stopped; no test read
  either (`httpd.early-answer-ends-in-a-clean-close` waits for the count
  to reach 0 after the client has closed, which holds either way), nor
  the one second. `httpd.lingering-close-holds-its-permit` drips a body
  for 3.2 s against a BODY-MS of 200: after the 408 the connection is
  still counted, `server-stopped` is NIL after `server-stop`, and it
  turns T within two seconds while the client is still sending.
  SECURITY.md's "how a connection ends" names it. The httpd suite is
  241 checks (236).
- **A check for known advisories in what the release assets are built
  from.** tools/check-advisories.sh sends the name and version of each
  crates.io package in Cargo.lock to osv.dev, which carries both
  RustSec's and GitHub's advisory databases — neither alone has every
  record — and either prints
  `no known advisories: N packages checked (osv.dev)` or lists each
  record as crate, version, id and summary and exits 1; an answer that
  is not whole (none after three tries, short of the queries, or cut
  into pages) is exit 2. Any record in any package of the lockfile
  counts; there is no allow-list.
  docs/releasing.md step 4 runs it before the push and says what a hit
  means: it is fixed in that release, by a targeted `cargo update -p`
  or in the example's manifest, and a record that names no fixed
  version, such as an unmaintained notice, is decided by the maintainer
  before the tag: the dependency replaced, or what it means for each
  asset written in ROADMAP. .github/workflows/advisories.yml runs
  it every Monday and on demand; a red run there holds up no release,
  as the release job's gate reads only ci.yml's runs. SECURITY.md's
  "Supported versions" states the policy: the assets are builds of the
  examples from the tag's Cargo.lock, the crates on crates.io contain
  none of the third-party code compiled into the assets, an advisory in
  an asset is fixed in the next release, and a tag's assets are never
  rebuilt to change their dependencies. On 2026-12-18 the script finds
  no record against Cargo.lock's 236 packages, and 26 records on 11
  packages in v0.8.1's.

### Changed

- **The fetch suite is required on Windows.** The step `make test-fetch`
  of the job `SBCL / Windows x86-64 (required)` no longer runs under
  `continue-on-error`: a failure of the async HTTPS example on Windows
  now fails the job and, through the release gate, refuses a release.
  Promoted on 2026-12-04 by the written procedure (docs/stability.md
  §5), on 36 consecutive green executions on main since the step was
  added on 2026-09-28, each read from the job's log (`Fail: 0`); the
  step did not run in 44073331294, where the job stopped earlier at
  `cargo test`, and never failed itself. README §Status,
  docs/stability.md §5, docs/installation.md and the registers say so;
  this replaces what the entry below says of fetch. The HTTP server
  example's step on Windows stays unrequired.
- **The documents say what the Windows job shows for the HTTP server
  example.** README §Status, docs/installation.md, docs/stability.md §5
  and the registers called `make test-httpd` "best-effort on Windows".
  Its step has failed in all 19 runs it has had there (from 2026-10-02;
  four tests today: `httpd.body-drip-is-408`,
  `httpd.bodies-in-flight-are-bounded`,
  `httpd.after-shutdown-answers-immediately`, `httpd.veneer-hello`),
  and `continue-on-error` reports a failed step as a success, so no
  page and no job result showed it. The pages now say that the Windows
  job runs both example suites without failing on them, that fetch
  passes there and that four httpd tests fail. In CI each of the two
  steps is followed by one that prints a warning annotation when it
  failed; no job's result changes. Nothing in the example changed in
  that step; the fix came after it and is the first Fixed entry above
  (decided on 2026-12-04; the suite passes on Windows since run
  47290069840, and the pages say that now).
- **A test the host did not run is reported as a skip, not a pass.**
  Eighteen places in tests/suite answered `(pass "…")` with a reason where
  the host cannot run the test — no image dump on ECL, no /proc, a
  Windows file rule, no lone-surrogate character on CCL — so every
  summary read `Skip: 0`. They call `fiveam:skip` now, and the summary
  lists each skipped test with its reason under `Skip Details:`. The
  check counts are unchanged; the passes are fewer by the skips: on
  Linux x86-64 the main suite is 746 passes and 1 skip of 747 on SBCL,
  745 and 2 on CCL, 723 and 4 of 727 on ECL. A skip is not a failure:
  the runners exit 0 as before, and CI's ECL step still reads `Pass: `
  and no non-zero `Fail:`.
- **Every `unsafe` block in the crates says why it is sound.** The 17
  blocks in `rulisp` and `rulisp-runtime` each carry a `// SAFETY:`
  comment stating the invariant they rely on, and the 24 inside
  `rulisp-macros`' templates are covered by nine, one per shape. `rulisp`
  now denies `unsafe_op_in_unsafe_fn`, as `rulisp-runtime` did; it fires
  nowhere. No code changed and no public item moved; BOUNDARY §12 and
  docs/claims.md cite the shifted lines.
- **The workflows name their actions by commit.** Every `uses:` in
  ci.yml and blobs.yml is a full commit SHA with the tag in a trailing
  comment, so a tag moved upstream no longer changes what CI or the
  release workflow (which holds a write token) runs.
  `dtolnay/rust-toolchain` is pinned to a commit of its `master` with
  `toolchain: stable`, since its ref was also its toolchain selector.
  `actions/checkout` moves from v4 to v5 (v5.1.0), the first major on
  Node 24: every job warned that v4 targets the deprecated Node 20.
  (v5.1.0 also brings `allow-unsafe-pr-checkout`, default false, for
  `pull_request_target` and `workflow_run` workflows; neither file
  has those triggers.)
  The two artifact actions stay on v4, pinned. ci.yml declares
  `permissions: contents: read`, which was the repository's default
  and is now in the tree. Moving a pin is a hand edit: no dependabot
  configuration is added.
- **CI's required jobs retry their network fetches.** The Quicklisp and
  choco installs already retried; the apt and brew installs, the
  Clozure CL tarball and the two `gh release download` steps were
  single shots, and one hiccup cost a required job until a manual
  re-run. tools/retry.sh (`retry.sh N SLEEP CMD…`) runs a command up to
  N times and exits with the last attempt's status; ci.yml gives each
  of those eight fetches three attempts fifteen seconds apart. The
  tarball is fetched with `curl -fsSL`, so an HTTP error fails the step
  instead of saving an error page for `tar` to trip on.
- **The WASI sandbox's fuel has a number to start from: 30,000,000.**
  `wasm:make-wasi`'s docstring and docs/usage.md said how fuel turns
  into time but named no value. Both now recommend 30,000,000, about
  thirty seconds — the time the fetch client waits for a response by
  default (`:timeout-ms` 30000) — because a run holds the calling
  thread as such a request does. Measured on a two-core x86-64 host:
  a tight loop uses that fuel up in 0.4 s on the default debug build
  (0.1 s on release), and a guest looping on `random_get` is stopped by
  the budget for WASI calls at 31.2 s. Nothing in the code changes: the
  fuel stays a required argument with no default, and values up to
  2^64−1 are still taken as given (decided on 2026-12-18).
- **The Rust API gate runs a pinned cargo-semver-checks, 0.52.0.**
  Pinning the action by commit (above) fixed the action's code, not the
  tool it installs: each run fetched the newest cargo-semver-checks
  release, so the gate's lints, and even which crates it checked, could
  change with no commit. On 2026-11-24 it ran 0.51.0, which checked
  `rulisp` and `rulisp-runtime` (229 checks each) and, silently, not
  `rulisp-macros`; every run since 2026-12-03 has run 0.52.0, which
  checks all three (235 checks each). The step now gives the action
  `version: '0.52.0'`: it installs that release and fails the step
  unless the binary reports that version. The toolchain stays `stable`.
  A newer version comes only by a deliberate commit, when a cycle opens
  or when stable's rustdoc JSON leaves the formats the pinned version
  reads (docs/releasing.md step 9; decided on 2026-12-18).
- **Clippy runs in CI on a pinned toolchain, and gates the release.**
  Nothing checked the Rust of the crates and the examples for lints. The
  `cargo tests` job, which a release requires green, now ends by
  installing Rust 1.100.1 with clippy and running clippy over every
  crate and target of the workspace with `-D warnings`, so a warning
  fails the job. The toolchain is pinned so that a new stable's clippy
  lints cannot turn the job red with no commit; the pin moves only by a
  deliberate commit (docs/releasing.md step 9), and the job's other
  steps stay on `stable`, where a new rustdoc lint or compiler message
  still can. The first pass found 11 warnings, none of them
  a bug: each marks code that is as intended — the borrowing helpers'
  explicit lifetimes, which BOUNDARY §4 quotes, for one — and is allowed
  in a `[lints.clippy]` table at the end of its package's Cargo.toml,
  with the reason beside it; the tables of `rulisp` and `rulisp-runtime`
  ship in their published manifests. No code, public item or behaviour
  changes. rustfmt is not adopted in this release: its first pass would
  reformat 10 files and move about 99 rows of the registers that cite
  source lines (decided on 2026-12-18).
- **The support table names the Lisp versions CI runs, and CI names its
  runner images.** README §Status said the table is exactly the required
  jobs, yet it claimed SBCL 2.1.11+ and ECL 21.2.1, which no job runs:
  the Linux jobs install from the runner image's packages, and when
  GitHub moved `ubuntu-latest` to Ubuntu 26.04 (2026-10-19 to 11-19) ECL
  went from 21.2.1 to 24.5.10 and SBCL on x86-64 from 2.2.9 to 2.6.0,
  with no commit. The table now names each job's version: SBCL 2.6.0 on
  Linux x86-64 and 2.2.9 on aarch64 (Ubuntu 26.04's and 24.04's
  packages), Homebrew's and Chocolatey's current SBCL on macOS and
  Windows (2.6.11 on 2026-12-18), Clozure CL 1.13, and ECL 24.5.10,
  Ubuntu 26.04's package of a develop snapshot of 2025-09-14. ci.yml and
  blobs.yml name their images instead of `-latest` labels
  (`ubuntu-26.04`, `macos-26`, `windows-2025-vs2026`; `ubuntu-24.04-arm`
  as before), so the next image move is a commit. Homebrew, Chocolatey
  and the Quicklisp dist still move on their own, so each of the six
  Lisp jobs now prints its Lisp's type and version and the dist's
  version, on ECL also ASDF's, on one `rulisp-ci:` line after its
  Quicklisp install. docs/installation.md gives the same versions and
  says that Clozure CL 1.13, the version CI tests, has no native Apple
  silicon build and 1.14 has one; docs/distribution.md says its four
  ECL facts were found on 21.2.1, whose package in Ubuntu 22.04 and
  24.04 lacks `libcmp.a` and `libasdf.a`, while 26.04's 24.5.10 ships
  both and CI runs the same recipe on it. No job is added for SBCL
  2.1.11 or ECL 21.2.1 (decided on 2026-12-18).
- **The ECL bug report is re-checked, and a hole in rulisp's way around
  the bug is written down.** docs/upstream/ecl-dynamic-callback-gc.md,
  the notes on ECL's `si::make-dynamic-callback` bug (a callback made
  through it fails after a garbage collection), said "apparently
  unreported upstream as of 2026-07". It now says what holds on
  2026-12-18: not filed; reproduced on ECL 26.5.5 by a plain-ECL test,
  now printed in the page (23 runs of 23 failed at the first call after
  a full GC); the function is byte-identical from 21.2.1 to ECL's
  develop branch, the 24.5.10 snapshot CI installs included; ECL's
  tracker has no matching issue. ECL's contributing rules of 2026-09-14
  ask for discussion messages written by a person, so the page is notes
  for a report the maintainer writes, not its text. The hole: on ECL
  rulisp compiles each callback trampoline with `compile-file` to stay
  off the buggy path, and refuses to load a crate when that fails, but
  after `(ext:install-bytecodes-compiler)` `compile-file` succeeds with
  bytecodes, the trampoline is on the buggy path again, and nothing
  signals; through rulisp's own trampoline code it failed at the first
  call after a full GC in 5 runs of 5. README's ECL notes, BOUNDARY §7
  and §12 and docs/distribution.md say so. No code changes: a guard is
  left for a later version (decided on 2026-12-18).
- **The design plans name files from the repository root, and mark the
  command a checkout cannot run.** Four lines of the v0.5 to v0.8 plans
  in docs/design wrote 25 file paths as absolute paths on the
  maintainer's machine, which mean nothing in any other checkout; they
  now start at the repository's root, and the 17 files they name all
  exist. The v0.8 plan gives item 6's failing-first command twice; it
  loads a probe from the panel's working directory, kept beside the
  repository and not in it, so both places now say that it does not
  run from a checkout and name the test that replaced the probe,
  `v08.load-crate-on-a-directory-is-refused`. The v0.7 plan now says
  its panel's scratch directory was not kept. Each edit is inside a
  line, so every line keeps its number and the citations into the
  plans stand. This is tidying, not a privacy fix: the user name in
  those paths is in LICENSE, lisp/rulisp.asd and every commit, and the
  tags v0.5.0 to v0.8.1 and the 0.8.0 archive Ultralisp serves keep the
  old lines (decided on 2026-12-18).
- **The quickstart says that an `async fn` is not an export.**
  `#[rulisp::export]` does not refuse one yet: with a `()` result it
  compiles and loads without a warning, and a call returns NIL without
  running the body, because the future is dropped unpolled; any other
  result fails to build with rustc's `mismatched types` — a
  constructor's since this release (Security, above). Checked on
  2026-12-18 and 2026-12-22 with scratch crates, on SBCL 2.6.11. The
  page's way out is a runtime in a handle that Lisp polls with capped
  waits, as examples/fetch does. Refusing the `()` case changes what
  compiles, and that code is sound, so it waits for 0.9.0.

## 0.8.1 — 2026-11-24

**Surfaces this cycle.** A patch: none moved. *Lisp API*: the golden's
47 rows and `lisp/src/package.lisp` are byte-identical to v0.8.0
(`git diff --quiet v0.8.0 HEAD --` both; `make compat PREV=v0.8.0`:
API-SUBSET-OK); three loader docstrings are reworded. *Rust API*:
unchanged — the crates' sources differ from 0.8.0 in ten doc-comment
lines, and three compile-fail expectations follow Rust 1.100.0's
wording; the gate (`cargo-semver-checks` against crates.io 0.8.0) is
set to `patch` from the cycle's first commit and passes as one.
*Manifest schema*: unchanged; apart from the `:rulisp-version` value,
which a release changes in every blob, the published blobs' manifests
differ from 0.8.0's in `:doc` strings only — one in `wordbag` (the
golden's diff), one in `rx`, four in `fetch`, none in `wasm`. *ABI*: 1.
*The examples*: docstring and message text only — no function added,
renamed or removed.

### Added

- **docs/fetch.md.** The HTTPS client example has a page, on the
  docs/httpd.md model: loading (`use-crate`, then `http.lisp`; a
  release's `fetch` blob carries the `FETCH` package only),
  `http:with-client`, `http:get` and `http:download`, the `http-error`
  readers and its twelve kind tokens, the `retry-request` restart, a
  limits table (the 100 ms wait cap, `http:client`'s four keywords with
  their defaults and clamps, `*max-bytes*`, `:timeout-ms`, the ready
  queue, the shutdown grace, the dump hook) and the generated `FETCH`
  functions a veneer author drives. Every form on it was run on SBCL
  against the crate's loopback server.
- **docs/usage.md: "WebAssembly from the REPL"** — loading
  `examples/wasm` from a checkout or a release's blobs, `wasm:make-wasm`
  and `wasm:make-wasi` with their printed results, `wasm:wasm-error` for
  a trap or an empty fuel budget, and all 19 functions by name; no page
  showed the example before. **"Handling conditions"** — the condition
  tree under `rulisp:rulisp-error`, the 21 exported readers by class, a
  `handler-case` on `rust-error` and one on `build-error`, the
  `use-value` and `retry-build` restarts, and the `rulisp-version-skew`
  warning; no user page named a reader before. **"An HTTPS client from
  the REPL"** points at docs/fetch.md.
- **SECURITY.md: "What the HTTP client bounds, and what it does not"**,
  beside the sandbox's and the server's lists: each bound names the
  `fetch.*` test or the audit that holds it, or says there is none; the
  other list names what reqwest's defaults leave open — redirects, the
  proxy environment variables, the compiled-in roots, a download's path
  and size, `:timeout-ms 0`, a header block built by hand.
- **Test `fetch.progress-accessors`**: the six `FETCH` exports no test
  or veneer called (`req-id`, `req-settled`, `req-failed`,
  `req-head-done`, `req-header`, `req-buffered`), against the crate's
  loopback server. The fetch suite is 24 tests.

### Changed

- **The examples' docstrings and messages say what the code does.**
  These are what `(documentation 'rx:regex-first-match 'function)`
  prints and what a condition reports. `rx:regex-first-match`: "First
  match, or NIL when there is none", where it said "no more sentinel
  values (v0.2)". `wordbag:opt-scale` loses its "(v0.6 — the value slot
  carried a fixnum 0 …)" remark — the one change in the `wordbag` blob's
  manifest. `fetch:client-shutdown`: the grace is bounded at 5 s, a
  deliberate exception to the 100 ms cap, not "capped like every other
  wait"; `fetch:make-client` names its clamps and that a stall timeout
  of 0 means 30 s; `fetch:make-req` and `http:request` say a timeout of
  0 means none. `fetch:req-headers` calls the header block re-encoded,
  not verbatim, and `http:request` says one name's values are adjacent
  and in wire order, where it said "an alist in wire order": the names
  come lower-cased and in reqwest's order. `httpd:make-server` states
  that out-of-range limits are clamped, not refused, with each range;
  `httpd:server-wait` names the "usage" condition of a stopped server;
  `httpd:server-shutdown` calls its grace a bounded exception to the
  100 ms wait cap. The two `wasm:wasm-error` messages for a type that
  does not cross end "(only i32 and i64 cross)", where they said "(v1
  speaks i32/i64)". No export, lambda list or behaviour changed.
- **Loader docstrings and the crates' rustdoc.** `rulisp:load-blob-crate`
  and `rulisp:load-crate` name the Windows artifact
  (`<name>-<os>-<arch>.dll`; `.so/.dylib/.dll`); `rulisp:build-error`'s
  says which signals carry the `retry-build` restart (a missing or
  nameless `Cargo.toml` has neither a command nor the restart). The
  rustdoc of `rulisp` and `rulisp-runtime` — the docs.rs pages — loses
  "(v0.2)", "v1 shapes only" and "v0.2:" on ten lines. Comments and
  docstrings only.
- **The examples are patterns, not a frozen surface, and the pages say
  so.** docs/stability.md §8: the examples, their packages and Lisp
  veneers (`web:`, `http:`, `wasm:`, `rx:`) are not among the four
  surfaces 1.0 freezes. docs/httpd.md, docs/fetch.md, docs/usage.md,
  docs/quickstart.md, docs/installation.md and SECURITY.md each carry
  the sentence where they show one.
- **docs/httpd.md says what Deploying left out.** `web:server` listens
  on 127.0.0.1 unless `:address` names a literal IP (IPv6 in brackets; a
  hostname is `web:http-error` kind "usage"), and the per-platform
  builds for `load-blob-crate` are your own: the GitHub Release attaches
  no httpd asset. The limits' ranges are stated (out-of-range values are
  clamped), with the dump hook's bound, `web:http-error-kind` and
  `web:http-error-detail`, the kinds a handler meets, `start`'s four
  pullers and `web:shutdown`.
- **docs/installation.md covers ECL and says what Windows runs.** An ECL
  install block and the two ECL gates CI runs; `make test-fetch` and
  `make test-httpd` are best-effort on Windows; `use-crate`'s
  `:features` and `:package` keywords and what `reload-crate` does are
  under Runtime facts — no user page named them. docs/usage.md names the
  four published blob files and says what the `wordbag` blob is: the
  suites' fixture.
- **The registers were re-read against the tree, citation by citation.**
  docs/claims.md: 128 rows re-anchored (the test-name citations into
  `tests/suite/m1.lisp` and `m2.lisp` sat 11 lines low, 25 rows cited
  `lisp/src/build.lisp` at the v0.5.0 tree's lines, the ci.yml line
  citations name the job and step now), 160 rows added for this cycle's
  sentences, then every citation audited again and 38 more rows
  corrected; the register is 589 rows, 0 unverified. Four rows cited a
  test for a bound that test cannot fail on (the ready queue's 4096-id
  cap, the exit of a client's threads at the dump hook); they cite the
  code and a hand evaluation now, and SECURITY.md says no test holds
  either. BOUNDARY §12:
  sixteen ranges in fourteen rows. No normative sentence of BOUNDARY.md
  changed.
- **docs/releasing.md is a patch's checklist too.** Step 1 names every
  site `make check-versions` checks; step 3 has the patch rule — the
  Lisp API golden and `lisp/src/package.lisp` byte-identical to the
  previous tag, the wordbag manifest golden's diff confined to `:doc`
  strings — because an added export is caught by the golden alone, and
  regenerating it turns every gate green; step 9 sets the Rust API
  gate's `release-type` for the cycle being opened, and step 1 names
  docs/stability.md §8's "Status as of" sentence as a site re-dated by
  hand. The gate is `patch` this cycle (an added item fails too, except
  a free fn or a module, which has no lint — the diff is read), and
  docs/stability.md §2 says a patch neither breaks nor adds.
- **Records.** ROADMAP: the 0.8.0 paragraph counts the nine items its
  list marks ✅, v0.7 items 6 and 7 carry their mark, the blob sentence
  dates its four legs, the v0.2 wish list says what became of each
  bullet, and "Later / exploratory" gains the 0.8 flagship's 1.x
  findings and the httpd adversarial pass — not scheduled; httpd ships
  source-only until it runs. docs/design/v10-plan.md is corrected where
  the tree already contradicted it (the trybuild diff rule, the
  exact-pin pattern, the pages whose words flip, `uiop` in the Quicklisp
  text), reads "after 0.8.1", and writes its example pin without a
  version (`"X.Y.Z"`). This file's 0.6.0 section has one
  heading per kind. DESIGN.md opens by saying it is the v0.1 plan of
  2026-07 and that BOUNDARY.md and docs/stability.md are the normative
  text.
- **Example sources.** examples/wordbag's header says what the crate is
  (README's snippet is its greet/WordBag corner; the rest is the suites'
  fixture); version-era tags are gone from the examples' comments and
  the oracle's; examples/httpd/Cargo.toml lists tokio's `io-util`, which
  `lib.rs` imports (`Cargo.lock` unchanged).
- **The compile-fail expectations follow Rust 1.100.0.** `module_typo`,
  `non_send_handle` and `stored_callback` under
  `crates/rulisp/tests/ui/` record rustc 1.100.0's wording — CI builds
  with the current stable, and docs/installation.md says so beside
  `cargo test --workspace`. None of rulisp's own messages changed. On an
  older stable (1.97 measured) `cargo test --workspace`, the first step
  of `make test-m4`, mismatches these three cases.

### Fixed

- **`make test-m4` was described as "every suite but fetch"** in the
  README and "everything" in docs/installation.md; it runs every suite
  but fetch and httpd, and both pages list `make test-httpd`.
- **The README and quickstart transcripts load rulisp with
  `(ql:quickload :rulisp)`**, as every other page does —
  `asdf:load-system` does not fetch cffi, babel, trivial-garbage and
  bordeaux-threads on an image that never loaded them. The quickstart's
  prerequisites name the three supported Lisps and say the system loads
  from Ultralisp or a checkout.
- **Counts and pointers that had aged.** "all twelve assets" in
  docs/distribution.md and tools/rulisp-audit.sh (sixteen since 0.7.0;
  both say "every asset it attaches"); docs/stability.md's "(§11's …
  rule)" names BOUNDARY §11, and its appendix no longer sizes the
  register at "some three hundred rows"; SECURITY.md pointed at
  stability §4 for the deprecation policy (§3) and at the closed v0.8
  item 2 for the httpd adversarial pass (ROADMAP "Later / exploratory");
  docs/installation.md's smoke test named a `regex` example (it is
  `rx`).
- **Transcripts.** docs/usage.md's Case A prints `#<RULISP:CRATE …>`, as
  the loader does, and its `describe` transcript marks the lines it
  leaves out. docs/httpd.md's JSON block loads alexandria, which it
  calls.
- **The hand-written oracle's `grenade_free`** prints the line the macro
  generates, `rulisp[wordbag]: panic in grenade_free (swallowed)` — the
  one place the oracle and examples/wordbag differed on stderr.
- **`make`'s `.PHONY`** lists `test-httpd` and `test-httpd-ccl`.
- **`make` finds cargo on PATH** when `~/.cargo/bin/cargo` is absent, as
  the loader and the audit scripts already did: the macOS runner image
  of 2026-11-12 has none there, and `make test-m4` stopped at its first
  line. `CARGO=…` still wins.
- **What the cycle's own review found on the new pages.** docs/fetch.md:
  the response headers are an alist whose names come in reqwest's order
  — only one name's values keep the wire's; `make-req` trims the
  whitespace around a header name before it checks it; two waits exceed
  the 100 ms cap, shutdown's grace and the dump hook's 2 s per client
  (SECURITY.md said "the one exception"). SECURITY.md and docs/usage.md
  no longer call `wasm:` and `rx:` Lisp veneers — they are the crates'
  packages. docs/usage.md: `wasi-preopen` takes the sandbox and two
  more arguments, and "Handling conditions" says which crate its `rx:`
  forms need. docs/installation.md: Quicklisp's init-file step wrote
  SBCL's only, so an ECL or Clozure CL REPL loads
  `~/quicklisp/setup.lisp` first. `rulisp:build-error`'s docstring: an
  attempted build has the `retry-build` restart, a cargo that cannot be
  run included.

## 0.8.0 — 2026-10-14

**Surfaces this cycle.** *Lisp API*: no export added or removed — the
golden's 47 rows are unchanged (`make compat PREV=v0.7.0`:
API-SUBSET-OK); `load-crate` on a directory now signals the documented
`crate-not-loaded-error` where a host stream error was. *Rust API*:
additive — `rulisp::Inbox`, `SendError`, `Closed`, `rulisp::inbox` and
its `WAIT_CAP_MS`; two diagnostics reworded; no crate that compiled stops
compiling (an `on_dump` hook with parameters never compiled; one with a
result still compiles and is refused by the loader as before).
*Manifest schema*: unchanged. *ABI*: 1. *Loader behaviour*: the cache
sweep now also removes copies of exited processes (POSIX), so the crate
cache must be host-local.

### Fixed

- **The cache no longer grows without bound.** The sweep removed other
  processes' copies only for the crate being loaded and only after an
  hour, so copies of crates no later process loaded again stayed for
  good: one development week left 180 of them, 3.4 GB in
  `~/.cache/rulisp`. On POSIX a copy whose process has exited
  (`kill(pid, 0)` fails) is now removed for any crate once it is a minute
  old; the minute covers a process in another pid namespace sharing the
  cache. Windows keeps the hour rule. Test
  `v08.cache-sweep-removes-copies-of-exited-processes`, failing first on
  the 0.7 sweep.
- **`load-crate` on a crate directory** signals `crate-not-loaded-error`
  saying "is a directory" and naming `use-crate`, before anything is
  copied. It used to fail inside the artifact check with the host's
  stream error (SBCL: `SIMPLE-STREAM-ERROR … Is a directory`), naming
  neither function. Test `v08.load-crate-on-a-directory-is-refused`, on
  every host through run-m4.

### Changed

- **Host tiers (docs/stability.md §5).** SBCL is tier 1:
  every feature and example. CCL is tier 2: what CFFI, bordeaux-threads,
  trivial-garbage, UIOP and standard Common Lisp can express; a feature
  that needs CCL-specific code ships for SBCL only and says so. ECL is
  tier 3: the core (loading, calls, handles, conditions, reload,
  `program-op`). Every required CI job is unchanged; the tiers decide
  what a new feature must reach.
- **Two macro diagnostics name their real rule.** `Option<Handle>` as a
  result, on a method or a constructor, used to say "handle-returning
  functions must be constructors", which is wrong on a constructor; it now
  says `Option<Handle>` is not a result type and points at the bool-wait
  plus constructor shape. `module!`'s `on_dump:` naming a function with
  parameters used to fail as a bare E0308 from a hidden fn-pointer
  coercion; a const assertion on the export's own metadata now fails with
  rulisp's sentence (BOUNDARY §10). A hook with a non-unit result still
  compiles and is refused by the loader, as in 0.7, so no crate that
  compiled stops compiling. `#[diagnostic::on_unimplemented]`
  was probed first and is not used for an arity mismatch on MSRV 1.78. No
  Rust API item comes with this change; the manifest and the shims are
  unchanged. Two
  trybuild cases, `option_handle_result` and `on_dump_with_params`.

### Added

- **`rulisp::Inbox<T>`**: the queue direction of the boundary as a
  library type. Producers on any Rust thread `try_send` (never blocks;
  the value comes back when the inbox is full or closed) or
  `send_timeout`; the export Lisp loops on calls `recv(wait_ms)`, capped
  at `WAIT_CAP_MS` = 100 ms; `close` lets the remaining values drain and
  then reports `Closed`, which converts into `rulisp::Error`. No thread is
  adopted and no Lisp code runs on the producer, so it works on every
  tier. *Rust API*: additive (`rulisp::inbox`, `Inbox`, `SendError`,
  `Closed`, `WAIT_CAP_MS`). *Lisp API*, manifest schema, ABI: unchanged.
  `Ticker` in a new fixture crate, tests/inbox-fixture, is the tested
  example (wordbag stays byte-identical to the hand-written oracle), and
  tests/suite/v09.lisp pins order, the
  cap, backpressure, no adoption and free mid-stream on SBCL, CCL and
  ECL; a mutation of the cap and one of the capacity check each fail
  exactly their test. docs/usage.md's event section now leads with the
  inbox.
- **`examples/httpd` — an HTTP server with Lisp handlers**, the 0.8
  flagship: HTTP/1.1 and h2c on axum/hyper/tokio in front of a Lisp pull
  loop (`server-wait`, `take-request`, `request-respond`,
  `request-respond-file`), with every bound in the first feature commit —
  a timer on every connection from its first byte, a body size and time,
  a connection cap, a bounded queue that waits before 503, bodies in
  memory bounded by the queue whatever the protocol, a handler timeout,
  a graceful stop, a bounded dump hook — and the checks on what Lisp puts
  on the wire. `web.lisp`, the veneer: `web:server` with keyword
  defaults, `web:with-server`, `web:serve` (the debugger in the handler's
  frame with `respond-500`, `retry-handler`, `skip-request`), `web:start`
  / `web:stop` for background pullers, request accessors, `query-params`,
  `match-path`, `web:respond` and `web:respond-file`. A hermetic suite of
  41 tests on the crate's own `Probe` client; a five-lens review before
  the merge found and closed three bounds the first cut lacked. SECURITY.md
  lists what the server bounds and what it does not. Not in 0.8: TLS (a
  proxy), streaming responses. The planned adversarial pass against the
  finished server was not run; SECURITY.md lists what stays unattacked.
  httpd ships as source (`use-crate`): the
  release still carries sixteen assets, for wordbag, rx, wasm and fetch.
- **docs/httpd.md, the web developer's page**: the hello, JSON and files,
  the loop's contract (which status on which path), errors in a handler,
  the limits table with the memory bound, testing, deploying, and when to
  stay on Hunchentoot. docs/usage.md gains "A web server from the REPL,
  six lines"; the suite's hello test reads that form from the page.

## 0.7.0 — 2026-09-30

**Surfaces this cycle** (docs/stability.md §8 criterion 3: a second
cycle without a break). *Lisp API*: no export added or removed —
`lisp/src/package.lisp` and its golden are as 0.6.0 left them; one
behaviour tightened, additively: a truncated or corrupt artifact is
refused with the documented `crate-not-loaded-error` where a fault or a
false success was. *Rust API*: none — `crates/` is unchanged since
0.6.0, and `cargo-semver-checks` is green against 0.6.0 as a minor.
*Manifest*: none; the goldens are untouched. *C ABI*: 1, unchanged
since 0.1.0. The flagship, the WASI sandbox, is an example: it moved no
surface and needed no boundary feature.

### Added
- **`examples/wasm` has a suite.** README made six claims about it,
  SECURITY.md called it the supported approach for untrusted logic, and
  every release attached three `wasm` blobs — with no test and no job
  that had ever loaded one. `tests/suite/wasm.lisp` (`:rulisp-wasm`, 15
  tests, in `run-m4` on every job) pins what ships: the `.wat` guests load
  and list their exports, a binary `.wasm` module loads, i32 coercion
  including the wrap at 2^31, traps and bad calls as `wasm:wasm-error`,
  fuel exhaustion and refuel, the
  unmetered fuel API, memory round trip and bounds (an offset of 2^64−1
  is refused, not wrapped), host callbacks into Lisp on the calling
  thread, a closure's condition becoming a guest trap, the unset and the
  dead callback, a freed instance, a missing file. These tests pin
  `wasm:make-wasm` as 0.6.0 shipped it; the sandbox below was built
  beside it.
- **`examples/wasm` runs WASI command modules in a sandbox** — the
  flagship of 0.7. A second handle, `wasm:make-wasi`, loads a WASI
  preview1 command module — what a `wasm32-wasip1` toolchain produces, or
  a hand-written `.wat` — with a fuel budget
  that must be set (the run is synchronous on the calling thread; only
  fuel makes it finite) and one memory number that bounds the guest's
  linear memory, its table and the bytes kept from stdout + stderr (a
  flooding guest gets ENOSPC inside the sandbox — measured before the
  cap: 5 M fuel bought 101 GiB of output). `wasi-arg`, `wasi-env`,
  `wasi-preopen`, `wasi-stdin` configure it; `wasi-run` calls `_start`
  once and returns the exit code as a value; `wasi-stdout`, `wasi-stderr`
  and `wasi-fuel-left` read the result. Nothing of the process is
  inherited, and the guest cannot wait through WASI: `poll_oneoff`/sleep
  — a guest-chosen `std::thread::sleep` at zero fuel in the stock
  scheduler, measured 3.0 s — answer ENOTSUP at once. The preopens are
  read-only and the guest holds at most 256 open descriptors, released
  when the run ends (the commit's adversarial review found a guest
  writing 8 MiB to the host disk for 5,000 fuel and another exhausting
  the image's file descriptors and keeping them until the handle was
  freed). An adversarial pass over the finished sandbox then found that
  fuel does not meter what the host does for a call — `random_get` of
  1 MiB in a loop ran 103 seconds on 100,000 fuel, and 1e9 would have
  been days — so the time spent inside host calls now has its own
  budget, a second plus a microsecond per unit of fuel; and that a FIFO
  inside a preopen blocked the run forever, so a preopen now offers
  regular files and directories only. SECURITY.md lists what the sandbox
  bounds (each line a test) and what it does not. Twenty-six
  `wasm.wasi-*` tests run on every host: hand-written guests
  (`examples/wasm/wasi-hello.wat`, `wasi-cat.wat`; `tests/wasm-guests/`)
  and one a toolchain built — a std-only Rust program compiled for
  `wasm32-wasip1`, committed as `tests/wasm-guests/rust-guest.wasm` with
  its source — which gets its arguments, environment, stdin and files,
  is refused an escape and a write, and exits with a code; its
  `thread::sleep` panics into a trap, since the sandbox refuses to wait.
  (A Rust-built module asks for 17 pages of memory before it runs: give
  `make-wasi` more than 1.1 MiB.) Dependencies: wasmi_wasi 0.50, cap-std 3 and
  cap-rand 3 (entropy from the OS; the crate's default RNG registers a
  fork handler) — no tokio, no C, and the §7 audit still passes. The
  existing `wasm:make-wasm` API is unchanged.

### Changed
- **`make clean` cleans the checkout.** It removed the root `target/`
  and the oracle's, while `use-crate` builds every crate into its own
  `<crate>/target/` and the other gates leave theirs: a 40 MB checkout
  grew to several GB with `git status` clean. It now removes every
  regenerable artifact `.gitignore` hides, by name; the loader's cache
  under `~/.cache/rulisp/`, shared with other checkouts and running
  images, goes only with the new `make clean-cache`.
- **The release gate also counts the `cargo tests` job.** The Rust API
  gate, the manifest golden, the trybuild cases and the signal audit run
  there; a tag on a commit where any of them was red is now refused, as
  it already was for a red host or MSRV (eight jobs).
- **Linux aarch64 is a supported host.** The SBCL job on
  `ubuntu-24.04-arm` is required: 26 consecutive green runs on main
  since its clock restarted on 2026-09-08, and the deployment path
  rehearsed first (the four examples built and audited on the arm host,
  sixteen assets re-audited, nothing published). From this release every
  GitHub Release carries `lib<crate>-linux-arm64.so` too — sixteen
  assets, four hosts — and the release gate counts the arm job.
- **The repository ships one `.asd`.** `rulisp-ecl-smoke`, the ECL
  `program-op` test consumer, was a committed system file, so a dist
  that indexes every `.asd` it finds published it: Ultralisp lists
  `rulisp-ecl-smoke` next to `rulisp`, and the Quicklisp submission at
  1.0 would have frozen that. Its system file is now a template
  (`tests/ecl-program/rulisp-ecl-smoke.asd.in`) that the build script
  writes out at test time. If you quickloaded `rulisp-ecl-smoke` from
  Ultralisp — it was never a documented entry point — it goes away with
  the dist's next poll.
- **The macOS fetch step is required** — 37 consecutive green runs since
  it was added, never a failure of its own; promoted by the written
  procedure. **fetch runs on Windows**, best-effort to start: the
  example's audit wrapper now finds `fetch.dll`, which every release
  attaches and no job had ever loaded.
- **`make compat` tells an additive change from a break.** The previous
  release's suite carried its own Lisp API golden, so one documented new
  export turned the cross-version gate red — and its `rulisp.asd` named
  the loader's files by hand, so a loader file this tree added never
  loaded there. The gate now assembles the old tree's `rulisp.asd` from
  this tree's `rulisp` defsystem and the previous release's `rulisp/test`,
  compares the two Lisp API goldens with `tests/compat/api-subset.lisp`
  (every previous entry present and unchanged; additions pass), and runs
  the old suite against this tree's golden. Every 1.x minor will add
  exports; the gate permits what stability §1 permits. And the rule that
  section already stated is now implemented: a test of the previous
  release's suite that reaches `rulisp::` internals is recorded by name
  with its reason (`tests/compat/skipped-internal.txt`) and not counted —
  one today, found at this release's version bump, where it would have
  turned the gate red on the release commit itself.

### Fixed
- **A truncated or corrupt artifact is refused before `dlopen`.** A
  partial download or copy used to reach the host loader: a cut that
  kept every loadable segment *loaded and ran* until the first call into
  the missing bytes, and a header-only file faulted inside `dlopen`
  (SBCL `Signal 7 … Continuing with fingers crossed`, with ld.so's load
  lock left held so the next load from another thread hung). The loader
  now checks each format's headers against the file size — ELF section
  table and `PT_LOAD`s, Mach-O `LC_SEGMENT_64`s, PE section raw data —
  before the cache copy is made, on the load and the image-restore path,
  and signals `crate-not-loaded-error` "artifact is truncated or corrupt:
  segment __TEXT ends at byte N (M bytes)". Formats it does not recognize
  pass through as before.

## 0.6.0 — 2026-09-14

**Surfaces this cycle** (docs/stability.md §8 criterion 3, the no-break
cycle). *Lisp API*: fifteen additive exports (`rulisp-version-skew`, its
readers, the eleven condition readers), documentation on every export,
`build-error` where a host error was, `Option<float>` NIL as None — and
one tightening, the undocumented `(setf crate-generation)` removed as a
§4 soundness fix; no rename, no removal of a documented call. *Rust
API*: doc text only; `cargo-semver-checks` green against 0.5.0 as a
minor. *Manifest*: no new key; the golden regenerated for two new
wordbag exports. *C ABI*: 1, unchanged since 0.1.0.

### Added
- **Quicklisp dist dry run in CI.** A dist builder loads every system of
  every `.asd` in the tarball; `make dist-dryrun` exports HEAD with
  `git archive` and does exactly that with cargo off PATH — `rulisp`,
  `rulisp/test` and `rulisp-ecl-smoke` all load. stability.md §9 said
  `rulisp/test` was "excluded from what a dist user loads"; it is not,
  and need not be: only running it needs cargo.
- **The loader's API describes itself, and exports what the docs already
  name.** Fifteen additive exports: `rulisp-version-skew` — the
  style-warning stability.md §7 tells users they may muffle — with its
  three readers, and the eleven condition readers that were internal
  while their siblings were exported (`rust-panic-function-name`,
  `invalid-argument-message`/`-function-name`,
  `invalid-handle-function-name`, `crate-not-loaded-name`/`-message`,
  `build-error-command`, `manifest-error-message`,
  `abi-mismatch-expected`/`-actual`/`-message`): 32 → 47. Every exported
  condition class, `crate` and `callback-token` carry a class
  documentation saying when they are signaled and which restart is
  offered; every exported reader has a docstring;
  `v06.exports-are-documented` keeps it so. `Error::msg`'s Rust doc no
  longer names the nonexistent `<crate>:rust-error`.
- **Lisp API gate.** `tests/golden/lisp-api.sexp` pins every exported
  symbol of `rulisp` with its kind, its superclasses (classes and
  conditions) or its lambda list (functions); `v06.exported-api-golden`
  compares it on every host — lambda lists exactly on SBCL, by parameter
  names on CCL and ECL. An additive export regenerates the golden in the
  same commit; a removal or a changed signature fails.
- **Rust API gate.** Every push runs `cargo-semver-checks` over
  `rulisp`, `rulisp-macros` and `rulisp-runtime` against the latest
  crates.io release with `--release-type minor` — the criterion-3
  question, "does this tree break a consumer of the release", asked
  mechanically. `rulisp::runtime` stays public and is checked with the
  rest; hiding it waits for the 1.0 major.
- **"Required" is a release gate.** The release job refuses to attach
  assets to a tag whose commit's CI run does not have every `(required)`
  job and `MSRV` concluded success — no run, or a run still in progress,
  refuses too, naming the job (`tools/required-ci-green.sh`, self-testable
  with an injected job listing). `skip-ci-gate` is the documented
  override for a re-run and prints a warning. Until now a tag on a red
  commit produced a release with twelve audited assets.
- **The audit reads every format from every host — the last BOUNDARY
  §12 gap closes.** `tools/rulisp-audit.sh` dispatches on the artifact's
  magic, not on `uname`: ELF through `nm`, Mach-O through Apple's `nm` or
  rustup's `llvm-nm`, PE through rustup's `llvm-readobj --coff-imports`
  (`rustup component add llvm-tools`), sweeping Windows' analogues of a
  signal handler (ucrt `signal`/`raise`, `SetConsoleCtrlHandler`, the
  exception-filter and vectored-handler installers). A format it cannot
  read fails instead of printing SKIP. The Windows CI job runs `make
  audit` with the self-test (the fixture DLL must be rejected), and the
  release job re-audits all twelve assets as downloaded, on Linux, before
  attaching them; `workflow_dispatch` gained `publish: false` for a
  build-and-audit-only run.
- **Cross-version gates, pinned to the previous release.** `make compat`
  loads this tree's `wordbag` with the v0.5.0 loader (any warning but
  `rulisp-version-skew` is an error) and runs the v0.5.0 test suite
  against this tree's loader, on every push; the release-asset step is
  pinned to v0.5.0 so it stays old-crate/new-loader after the next
  release. `v06.abi-mismatch-refused` loads `tests/abi-fixture`, whose
  `abi_version()` answers 2, and expects the refusal before a byte of
  manifest is read — the §12 row that said "no suite test simulates a
  mismatch" now cites it.

### Changed
- **`crate-generation` is a reader.** The slot was declared with an
  accessor, so `(setf (rulisp:crate-generation crate) 0)` was an exported
  function that no doc, test or example used — and it defeated the
  generation gate: reset the counter and reload, and a handle from the
  old library passed into the new one (a Box from one library copy
  dereferenced by another's shim). The writer is gone; the reader is
  unchanged, and `v06.crate-generation-is-read-only` checks that no
  exported symbol names a setf function. Classified under stability.md
  §4 (a soundness fix, forward), not §3: a style-warning stage would keep
  the hole open one more minor. The v0.5.0 suite, run against this
  loader by `make compat`, only ever read the generation.
- **`m4.gc-finalization` no longer assumes no collection runs inside its
  constructor loop.** It dropped each of 1000 handles as it made them and
  then asserted all 1000 live; a nursery GC inside the loop finalizes
  some first — the Linux aarch64 job's one failure, reproduced on x86-64
  with a small nursery. The test now holds the handles while it counts
  them, then releases every reference and collects. The arm job's
  promotion streak restarts here.

### Fixed
- **A renamed artifact is refused with the fix in the message, and a
  failed load leaves no cache copy.** `load-crate` guesses the export
  prefix from the file name, so an artifact committed under a
  Pattern-A name (`libmycrate-lin-amd64.so`, as docs/distribution.md
  suggests) was refused as "not a rulisp crate" with no hint that
  `:crate "mycrate"` is the answer; the message says so now, and the
  page shows the call. And the artifact was copied into the cache before
  it was verified, so every failed load left an artifact-sized copy the
  sweep could never match (its name carries the guessed prefix); a load
  that does not commit now deletes its copy (best-effort on Windows,
  where a mapped DLL cannot be unlinked).
- **`Option<f32>` / `Option<f64>` NIL is None, not a host type error.**
  For an optional float parameter the wrapper put the integer 0 in the
  value slot when the argument was NIL, and SBCL's and CCL's foreign-call
  checks refused a fixnum for `:double`/`:float`; README and quickstart
  promised NIL ↔ None. The placeholder is typed now; `wordbag` gained
  `opt_scale`/`opt_scale32` (manifest golden co-updated) and
  `v06.option-float-nil-is-none` pins it on every host.
- **A cargo that cannot be run is a `build-error`, on every host, with a
  `retry-build` that looks cargo up again.** `use-crate` promised
  `build-error` with a `retry-build` restart, but a cargo that could not
  be executed at all escaped as the host's own error on SBCL, arrived as
  a `build-error` with an empty stderr on CCL, and the restart was inert
  everywhere: cargo was looked up once, outside the restart loop, so
  setting `RULISP_CARGO` from the debugger and retrying re-ran the old
  path. Now the exec failure is a `build-error` carrying the host's
  message, an empty stderr is replaced by the exit status and the
  program name, and each retry looks cargo up again. Migration: code
  that handled the host's error class around `use-crate` handles
  `rulisp:build-error`.
- **A crate whose reload failed on image restore could crash the next
  dump.** `%stub-crate` replaced the generated functions but left the
  dumped image's library handle and dump-hook pointer on the crate
  object, so `%run-crate-dump-hooks` — what the next `uiop:dump-image`
  runs first — called into the dead mapping (SBCL: `CORRUPTION WARNING
  … Memory fault`; found by the v0.6 panel, docs/design/v06-plan.md item
  1). Every foreign pointer is dropped with the functions now; the crate
  is inert until `reload-crate` succeeds (which un-stubs it), `describe`
  says so with the reason, and BOUNDARY §10 states the rule. The restore
  hook also catches any `serious-condition` from the reload, not only
  `error` — on ECL a host fault inside `dlopen` is a storage-condition
  and used to escape the hook with the crate left half-alive.

## 0.5.0 — 2026-09-04

### Added
- **`:string` ASCII fast path** — both directions of a `:string` now take
  a typed check-and-store loop while the text is ASCII and hand the same
  bytes to babel at the first char/byte ≥ 128, after a peek at the first
  one so text that is non-ASCII from the start (CJK, say) allocates
  nothing extra. Host-neutral, no wire change, the copy contract of
  BOUNDARY §4 untouched — zero-copy `:string` stays refused. A 64 KiB
  ASCII round trip drops from ~1 ms to ~0.32 ms on the benchmark host
  (docs/benchmarks.md); non-ASCII text costs what it did. New
  `v05.utf8-fastpath-boundary` walks the seam (empty, DEL, code 128,
  interior NUL, Latin-1 range, 4-byte chars first/last, fill-pointer and
  base strings) through wordbag's echo on all three hosts, and the bench
  gains an rx "count over 1 MiB" row: a real `&str` consumer.
- **Releases with audited assets** — every `v*` tag builds the four
  examples in the release profile on each required host (Linux x86-64,
  macOS arm64, Windows x86-64), runs `tools/rulisp-audit.sh` over each
  (Windows: the script prints SKIP, recorded as a gap in BOUNDARY §12),
  and attaches the twelve blobs, named for `load-blob-crate`, to a
  GitHub Release whose body is that version's CHANGELOG section.
  `make check-versions` holds every site that repeats the version to
  one string; docs/releasing.md is the checklist around it.
- **MSRV** — `rust-version = "1.78"` in the three crates, checked in CI
  on exactly that toolchain over the macros, the runtime, `rulisp` and
  the code the macros generate for `wordbag`.
- **Linux aarch64** — `SBCL / Linux aarch64 (best-effort)` on GitHub's
  arm runners: the loader's aarch64 paths (the target check, the blob
  suffix) execute for the first time. Promotion follows the written
  procedure; the `linux-arm64` release asset comes with it.
- **docs.rs front door** — the three macros document the full attribute
  grammar and the closed type vocabulary, every public item in `rulisp`
  has a doc, the crate-level example is a compiled doctest, and CI builds
  the docs with `missing_docs` and broken links as errors.
- **Docstrings, `describe`, and `:doc`** — the REPL front door. Every
  generated function and handle class now has a docstring synthesized
  from the manifest (the Lisp call shape, the Rust signature, and which
  condition an `Err` becomes); `(describe crate)` prints where the crate
  came from, its generation, versions, dump hook, handle classes and every
  export's signature. A glue crate's `///` comments travel too: the macros
  put them in the manifest as `:doc` (an enhancement key — older loaders
  ignore it) and they lead the docstring. `#.` inside a `:doc` is text,
  never code: the loader's reader runs with `*read-eval*` off.
- **`:rulisp-version` in the manifest, and the key-class rule** (BOUNDARY
  §11): a load-bearing manifest key raises `:schema`; an enhancement key
  rides the ignore-unknown-keys rule. Every crate now records the rulisp
  it was built with, and a loader whose major.minor is older signals
  `rulisp-version-skew` (a `style-warning`) and loads anyway. Stated
  plainly, because this rule is new: a crate built with 0.4 or later that
  declares `on_dump` loads cleanly on a **0.3** loader with its dump hook
  silently dropped — `:on-dump` predates the rule and stays at `:schema` 1,
  since a retroactive bump would refuse every newer crate on the 0.4.0
  loaders that support it fully. Upgrade the loader.
- **docs/stability.md** — what is stable and what 1.0 will promise: the
  four versioned surfaces (Rust API, the 32-symbol Lisp API, the manifest
  schema, the C ABI) and what breaks each; semver and deprecation policy;
  host support defined as the required CI matrix with a written
  promotion/demotion procedure; the manifest key-class rule; the 1.0 exit
  criteria; the Quicklisp prerequisites. CI now proves the system loads
  with no cargo on PATH.

### Fixed
- **Docstrings named a symbol that does not exist** — for a
  `Result<_, Error>` export the synthesized "Signals:" line said
  `<crate>:rust-error`; the condition is `rulisp:rust-error` itself.
  `describe` listed a `///`-documented export by its first doc line
  instead of its call shape; it now prints the call shape for every
  export. Both surfaced when the docs audit compared usage.md's
  transcript with the loader's real output.
- **Audit false positive on macOS** — `tools/rulisp-audit.sh` matched an
  inner `_signal` (`_dispatch_semaphore_signal`, imported by every macOS
  artifact) as a signal import; only a leading underscore is Mach-O's now,
  and the self-test checks the pattern both ways.
- **On CCL, lending a buffer to Rust stopped the world.** CFFI's
  `with-pointer-to-vector-data` is `ccl:with-pointer-to-ivector` there,
  whose body runs under `without-gcing` — so every `:string`, `:bytes`
  and `:vec` argument suspended garbage collection for every thread for
  the whole export, callbacks included (measured: 0 collections
  completed on another thread during a 600 ms borrow; ~30 unpinned). The
  loader now pins only long enough to memcpy into a heap buffer on CCL
  and lends the copy. SBCL keeps the zero-copy borrow; ECL's pin never
  inhibited GC. `v05.pin-does-not-stop-the-world` proves it on all three.

### Changed
- **Docs claim audit** — every capability, host and performance claim in
  README and the docs pages (371 of them) now has a citation in
  docs/claims.md or was corrected: the handle bullet (a second free is
  refused, a racing free is deferred), "Scope (v0.1)" and the stale
  "non-SBCL image dump" out-list, the quickstart's error-class rule and
  its ~50 ns figure, usage.md's `:target`-check story and its Quicklisp
  mention, benchmarks.md's 16× comparison, installation.md's
  cargo-not-found and Windows cache-path rows. One support table (README
  §Status) equals the required CI matrix; benchmarks.md carries SBCL,
  CCL and ECL columns. CI now also loads rulisp from Quicklisp's
  local-projects and `load-blob-crate`s a downloaded release asset, as
  the pages instruct.
- **The fuzzers can fail now.** `m4h.thread-race` and
  `m4h.random-op-sequence` asserted only "no unexpected condition"; a
  leaked in-flight count or a free that never reached Rust passed. Both
  now reconcile every generation's live-handle and live-allocation
  counters at the end (captured as wrapper closures, so generations
  reloaded mid-run reconcile against their own library copy), take their
  seed from `RULISP_FUZZ_SEED` (a `workflow_dispatch` input in CI) and
  print it on failure. Verified by mutation: with half of all frees
  skipped, the race fuzzer reports the leak. New `m4h.reload-under-load`
  proves BOUNDARY §4's cross-reload claim — strings round-tripped by four
  threads across three live reloads are released through their own
  generation's dealloc; every generation ends at zero.
- The fetch suite runs in CI (SBCL/Linux and CCL/Linux required; macOS
  best-effort) — the 23 tests BOUNDARY §12 cites had only ever run on the
  maintainer's machine. Its first run on CCL fixed two host assumptions in
  the tests themselves.

## 0.4.0 — 2026-09-02

### Added
- **BOUNDARY.md §12: the conformance table.** Every normative claim in
  §1–§11 (103 rows) classified as compile error, runtime check, test,
  documented-UB-by-design, or gap — with verified citations. The two
  remaining gaps are scheduled v0.4 items and say so in the table.
- Eight new conformance tests (`:rulisp-v04`), closing every prose-only
  claim the sweep found: swallowed `CallbackError` discards the stash;
  swallow-then-fail re-signals the original condition (status 4); a panic
  in a `*_free` shim is caught and swallowed (new `Grenade` fixture handle
  whose `Drop` panics); a poisoned mutex reports `rust-panic` on the next
  lock; `last_error` is thread-local AND per-library (concurrent failures
  in wordbag and rx never cross); out-params survive an ERR return
  untouched (FFI-level sentinel test); ECL's missing-C-compiler failure is
  the named `manifest-error` (injected via `c::*cc*`).
- **`on_dump: <fn>` in `rulisp::module!`** — a declared, zero-arg shutdown
  export the loader auto-registers as an image-dump hook (new wire-additive
  manifest key `(:on-dump "symbol")`; ABI 1 intact). Hooks run in load
  order; a failing hook is warned and skipped — a dump is never wedged by
  its own cleanup. The manifest refuses a declaration whose function takes
  parameters or returns a value (the call goes through a fixed signature),
  and `module!` rejects it at compile time too. `examples/fetch` converts:
  its hook quiesces every live tokio runtime, and the suite proves the
  whole story by dumping an image with a request in flight and restoring
  it (the two tests the v0.3 risk table promised).
- **docs/benchmarks.md** — a dated, release-profile baseline with the
  method; every number quoted in this changelog traces to it.
- **The ECL CI job is required** (was best-effort): 24 consecutive green
  runs since the 0.2 trampoline fix, now including the program-op
  deployment smoke. The workflow documents the demotion procedure.
- **`tools/rulisp-audit.sh`** — BOUNDARY §7 as a command for any glue
  crate (signal-disposition imports on the artifact, tokio signal/process
  features, `block_on`), run over every example by `make audit` in CI. A
  self-test builds a library that deliberately imports `signal()` and
  requires the audit to reject it, so the gate cannot go inert unnoticed
  again. fetch's `audit.sh` is now a wrapper adding its OpenSSL rule.
- **`#[rulisp(constructor, name = "…")]`** — an explicit Lisp name for a
  constructor. Load-bearing since 0.3 made duplicate `:lisp-name` a hard
  error: two constructors on one type both derived `make-<type>`, so a
  second constructor was inexpressible. The attribute grammar is now
  strict — a misspelled key, a non-string name, a name with reader syntax,
  or `name` on a non-constructor are compile errors (previously unknown
  keys were silently ignored).
- **ECL deployment story** (docs/distribution.md Pattern B′): ECL has no
  image dump; applications ship as `asdf:program-op` executables. The
  documented recipe (`:no-uiop t` because the distro ECL cannot satisfy
  ASDF's default static link of `cmp` — no `libcmp.a` — a prologue
  `require`, an explicit epilogue entry call, and the dependencies loaded
  before `program-op`, which the bundled ASDF 3.1.8.8 cannot build from a
  cold cache) is exercised by `tests/ecl-program`, a minimal consumer the
  ECL CI job builds and runs (`make test-ecl-program`).
- The dump/restore test (m7) now really runs on CCL — and Windows —
  instead of passing vacuously off SBCL, with a new assertion: a pre-dump
  handle GC'd after restore must not make a foreign call.

### Fixed
- **Two processes sharing one crate cache could crash each other.** The
  cache copy was named `<crate>-c<n>-<universal-time>` with `n` counted per
  process, so two instances started in the same second wrote the same
  file, and `copy-file` rewrote a library the other process had already
  mapped — a segmentation fault (found by the ECL deployment verification,
  reproduced 5/5). Copies now carry a per-process tag (pid, or a random
  tag where the host has none), recomputed on image restore; the sweep
  deletes this process's older generations immediately and other
  processes' copies only after an hour, so it can no longer unlink a copy
  another process is about to `dlopen`.
- A failed `dlopen` names the artifact the user asked for, not only the
  cache copy.
- rulisp's load-time compiles are quiet now: on ECL, `compile` prints
  per-function notes, so a deployed program printed dozens of lines every
  time it loaded a crate.
- The loader now rejects `(:option :bool)` in a hand-written manifest
  (`option-inner`); previously only the macro refused to emit it.

## 0.3.0 — 2026-08-14

### Added
- **`examples/fetch`** — an async HTTPS client (reqwest + rustls on tokio),
  the v0.3 flagship. Pull-based: `Client` owns the runtime, admission
  semaphore and ready queue; `Req` owns one exchange; bodies are pulled as
  `:bytes` or streamed to a file; headers cross as the raw CRLF field block
  both ways. It needs **no new boundary feature** — no wire change, no ABI
  bump. Ships with a Lisp veneer (conditions with a kind slot, restarts,
  `with-client`), a hermetic loopback test server, and `audit.sh`, an
  executable BOUNDARY §7 check.
- `make bench` — a benchmark suite for the boundary paths.
- **Windows support.** The loader is abstracted over `dlopen`/`dlsym` and
  `LoadLibrary`/`GetProcAddress`, `uintptr` is derived from the pointer
  size (naming a C type is wrong on LLP64), and artifact naming knows
  Windows drops the `lib` prefix. CI runs the full suite there, 177/177.

### Changed
- **Bulk `:bytes`/`:vec` marshalling**: pinned vector + `memcpy`, with the
  inbound side now a true zero-copy borrow. Measured 24× on a 1 MiB byte
  transfer and 307× on a 65k-element `i64` vector.

### Fixed
- **Soundness (issue #1):** an explicit `'static` in an export signature
  compiled cleanly — under `#![forbid(unsafe_code)]` — and let a glue
  crate retain a Lisp-owned buffer past the end of the call (use after
  free). The borrowing helpers' lifetimes were unconstrained, so the
  caller's signature chose them. Fixed at both layers: the macro rejects
  any explicit lifetime anywhere in an export signature (`&'static str`,
  `Option<&'static str>`, slices, handle references, `Callback<'static,…>`,
  and the `&'a self` receiver — each pinned by a trybuild test), and the
  helpers now take a per-call `ShimFrame` whose borrow the returned
  lifetime is inferred from, so the guarantee no longer depends on the
  macro remembering to check. Affects 0.1.0–0.2.1.
- Duplicate `:lisp-name` in a manifest silently shadowed one export; now
  rejected before anything is interned.
- `#[rulisp(constructor)]` on a `&self` method dropped the receiver and
  surfaced as a raw `E0061`; now a compile error naming the fix.
- The `Cargo.toml` scraper could not tolerate CR, so `use-crate` failed on
  any CRLF manifest. The tree is also pinned to LF now: a CRLF checkout
  broke the golden byte-identity fixture and turned Lisp format-string
  line continuations into `FORMAT-ERROR`.

## 0.2.1 — 2026-08-03

### Fixed
- crates.io pages rendered no README: the file lives at the workspace root
  and no crate declared `readme`, so it was never packaged. Crate metadata
  comes from the published artifact, hence a release.

## 0.2.0 — 2026-07-29

### Added
- **`:bytes`** — `&[u8]` parameters and `Vec<u8>` returns as
  `(unsigned-byte 8)` vectors; the `:string` wire minus UTF-8 validation.
- **`(:option T)`** — `Option` of scalars, strings and byte buffers, both
  directions; Lisp `NIL` ↔ `None`. `Option<bool>` is a compile error (nil
  cannot distinguish `None` from `Some(false)`).
- **`(:vec S)`** — `&[scalar]` / `Vec<scalar>` as element-counted buffers,
  freed via `dealloc(ptr, len * size, align)`; Lisp gets specialized arrays.
- **Stored callbacks** — `StoredCallback<A>` plus `rulisp:callback` tokens:
  a registered Lisp closure Rust may keep, clone and invoke later from any
  thread. Fail-safe lifetime — after the token is unregistered or
  garbage-collected, invocation returns an error instead of dangling.
  Cross-thread invocation verified on SBCL and CCL.
- **`rulisp:load-blob-crate`** and the `lib<name>-<os>-<arch>.<ext>`
  convention for prebuilt artifacts (no Rust toolchain needed), with
  `.github/workflows/blobs.yml` building them on release tags.
- Examples: `examples/rx` (the `regex` crate) and `examples/wasm` — a
  WebAssembly runtime for CL with fuel-metered CPU budgets, bounds-checked
  linear-memory access, and host functions that call back into Lisp.
- Docs: quickstart, installation, usage (the two consumption paths),
  distribution, roadmap.

### Fixed
- **ECL is now fully supported.** Callbacks segfaulted after any GC because
  of an apparently unreported ECL bug — `si:make-dynamic-callback` keeps its
  libffi closure metadata only in memory the Boehm GC does not scan
  (writeup: `docs/upstream/ecl-dynamic-callback-gc.md`). rulisp now compiles
  trampolines natively on ECL. Full suite green on ECL 21.2.1; one
  documented limitation remains — ECL cannot adopt foreign threads, so
  stored callbacks must be invoked from Lisp-visible threads there.

### Notes
- Constructor `&key` arguments were dropped from the plan: dogfooding showed
  positional arguments read better at the 0–2 argument sizes real
  constructors have. May return as an opt-in attribute.

## 0.1.0 — 2026-07-15

First release: the frozen boundary (ABI 1) and the PyO3-style workflow.

### Added
- `#[rulisp::handle]`, `#[rulisp::export]`, `rulisp::module!` — plain Rust
  in, `extern "C"` shims plus an embedded s-expression manifest out.
- Load-time binding generation on the CL side: `defun`s, CLOS handle
  classes, typed conditions from Rust error types, GC finalizers.
- Handle safety as a state machine: in-flight counting with deferred free
  makes double-free, use-after-free and free-during-call unreachable;
  handles are gated against the generation of the wrapper that made them.
- Panics become `rulisp:rust-panic`; `panic = "abort"` builds fail to
  compile. Borrowed callbacks tunnel Lisp conditions back without unwinding
  Rust frames.
- Live reload (unique-copy `dlopen`, never `dlclose`) and
  `save-lisp-and-die` support (session counter invalidates pre-dump state,
  bindings regenerate on restore).
- `rulisp:use-crate` (cargo build + load) with `build-error` and a
  `retry-build` restart; `use-value` restarts on failed calls.
- Verified on SBCL and Clozure CL, Linux and macOS.
