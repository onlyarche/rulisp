# ECL bug: `si:make-dynamic-callback` metadata is not GC-protected

Status, 2026-12-18: not filed upstream. Found in 2026-07 while
diagnosing rulisp's callback segfaults on ECL 21.2.1; re-checked on
2026-12-18:

- Reproduced on ECL 26.5.5 with plain ECL FFI and a three-line C shim
  (the appendix). In 23 runs of 23 the callback answered right after
  definition and failed at the first call after a full GC: 8 times with
  a segmentation violation, 15 times with the error `N does not denote
  an elementary foreign type` (`callback_executor` reading its type list
  from recycled memory).
- The definition of `si::make-dynamic-callback` in src/c/ffi.d is
  byte-identical in 21.2.1, in the 24.5.10 develop snapshot rulisp's CI
  installs (294da20f, 2025-09-14), in 26.5.5 and in develop at 041ace33
  (2026-12-16).
- ECL's GitLab tracker has no matching issue. Searching it for
  `make-dynamic-callback`, `dynamic-callback` and `trampoline` finds
  nothing, and `defcallback` and `callback` find other problems: #53 is
  a Windows crash in natively compiled code, and #797 is a `defcallback`
  crash on Apple silicon whose reporter says macOS x64 works, so it is
  likely another problem.
- ECL's CONTRIBUTING (added on 2026-09-14) expects every message in a
  discussion to be written by a person, not generated, and treats what
  an LLM generates as proprietary. This page and its appendix were
  written with one: they are notes for the maintainer's report, not its
  text or its test case.

## Symptom

Any bytecodes-compiled `ffi:defcallback` / `cffi:defcallback` (i.e. every
`defcallback` that goes through `eval`/`load` rather than the C
compiler's `compile-file`; after `(ext:install-bytecodes-compiler)`,
`compile-file` makes one too) works right after definition, then —
after enough GC activity — invoking it from C returns garbage or
segfaults.

Minimal reproduction (2026-07, cffi on 21.2.1): define a callback taking
`(:uint64, :pointer, :unsigned-long)`, call it from a 5-line C shim →
correct. Run `(si:gc t)` plus ~300k conses, call again → hard SIGSEGV,
every time. The appendix is the same test in plain ECL FFI.

## Root cause (src/c/ffi.d, `si_make_dynamic_callback`)

```c
cl_object data = cl_list(5,
                         fun, return_type, arg_types, cc_type,
                         ecl_make_foreign_data(..., cif),
                         ecl_make_foreign_data(..., types));  /* 6 args, count 5! */
int status = ffi_prep_closure_loc(closure, cif, callback_executor,
                                  data, executable_region);
...
si_put_sysprop(sym, @':callback', closure_object);
```

1. `data` — the list holding the Lisp closure, the return type, the arg
   types and the `ffi_cif` wrapper — is stored ONLY as the libffi
   closure's userdata, inside `ffi_closure_alloc`'d memory that the Boehm
   GC does not scan. The `:callback` sysprop retains only
   `closure_object`. Once no scanned stack/register happens to point at
   `data`, a full GC collects it (and the cif); the next invocation makes
   `callback_executor` walk recycled memory.
2. Bonus: `cl_list(5, …)` is passed six objects — the `types` foreign-data
   wrapper is silently dropped from the list (harmless today only by
   accident of it also being reachable through `cif`... which is itself
   collectable, see 1).

SBCL and CCL are unaffected (their defcallback implementations retain
callback metadata in GC-visible storage). ECL's native compiler is also
unaffected — `c1-defcallback`/`t3-defcallback` emit a static C function,
no libffi.

## Suggested fix

Retain `data` (and thereby the cif/types wrappers) in GC-visible storage
for the lifetime of the callback — e.g. store `CONS(closure_object, data)`
in the `:callback` sysprop — and fix the `cl_list` arity slip.

## Workaround (what rulisp does)

On ECL, write the `defcallback` form to a temporary file, `compile-file`
it (native C backend) and `load` the fasl instead of `eval`ing it — see
`%define-callback-trampoline` in `lisp/src/codegen.lisp`. Requires a C
toolchain at runtime; failures signal a clear load-time error instead of
a delayed segfault.

One hole, documented (README's ECL notes, BOUNDARY §7,
docs/distribution.md) and not guarded in code: after
`(ext:install-bytecodes-compiler)`, `compile-file` succeeds and writes
a bytecodes `.fasc`, the trampoline goes through
`si::make-dynamic-callback` again, and nothing signals. Checked on ECL
26.5.5 on 2026-12-18: plain ECL (the appendix's second control) failed
at the first call after a full GC in 7 runs of 7, and so did a
trampoline made by rulisp's own `ensure-trampoline`, which signalled
nothing, in 5 of 5; with `(ext:install-c-compiler)` after it, and the
trampoline defined only after that, rulisp's trampoline survived five
rounds of GC again (2 of 2). Switching back does not repair a trampoline
defined before: rulisp keeps one per callback shape for the image's life
(`*trampolines*` in `lisp/src/codegen.lisp`), so every later load or
reload of a crate with that shape reuses the bytecodes one; restart the
image.

## Appendix: the reproduction

`shim.c`:

```c
#include <stdint.h>
typedef int (*cb_t)(uint64_t, void *, unsigned long);
int call_cb(cb_t f, uint64_t a, void *p, unsigned long n) { return f(a, p, n); }
```

`repro.lisp` (loaded as source, so `ffi:defcallback` takes the bytecodes
path, `si::make-dynamic-callback`):

```lisp
(format t "~&ECL ~A~%" (lisp-implementation-version))
(ffi:def-function ("call_cb" call-cb)
    ((f :pointer-void) (a :uint64-t) (p :pointer-void) (n :unsigned-long))
  :returning :int
  ;; :module makes def-function use the dynamic FFI (si:call-cfun)
  :module (namestring (merge-pathnames "shim.so" *load-truename*)))
(ffi:defcallback cb :int ((a :uint64-t) (p :pointer-void) (n :unsigned-long))
  (declare (ignore p))
  (+ a n))
(defvar *cb* (ffi:callback 'cb))
(defun try (label)
  (format t "~&~A: (call_cb cb 7 NULL 35) => ~A~%" label
          (call-cb *cb* 7 (ffi:make-null-pointer :void) 35))
  (finish-output))
(defun churn ()
  (si:gc t)
  (let ((junk nil)) (dotimes (i 300000) (push (cons i i) junk)) (length junk))
  (si:gc t))
(try "right after definition")
(dotimes (k 5)
  (churn)
  (try (format nil "after GC round ~D" (1+ k))))
(format t "~&survived all rounds~%")
(finish-output)
```

Run, in a directory holding both: `cc -shared -fPIC -o shim.so shim.c && timeout 300 ecl --norc --load repro.lisp --eval '(ext:quit 0)' </dev/null`

It prints `=> 42` once, then `Condition of type: SEGMENTATION-VIOLATION`
or `… does not denote an elementary foreign type`; a callback that
survives prints `=> 42` six times and `survived all rounds`. The exit
status is no verdict (after a segmentation violation the debugger quits
at end of input with 0), so read the output. The controls: move the
`ffi:defcallback` form into `cb.lisp` and load it with
`(load (compile-file "cb.lisp"))` — it survives (the C compiler,
rulisp's workaround); put `(ext:install-bytecodes-compiler)` before
that `compile-file` and it fails as from source (the hole above).
