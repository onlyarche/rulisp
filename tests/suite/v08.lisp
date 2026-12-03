;;; v0.8 suite: what a new user's first mistake should say.

(in-package #:rulisp/test)

(def-suite* :rulisp-v08)

;;; ---------------------------------------------------------------------------
;;; BOUNDARY §9: load-crate takes a built artifact; given a crate directory it
;;; used to fail inside the shape check with the host's stream error (SBCL
;;; 2.1.11: SIMPLE-STREAM-ERROR "couldn't read from #<SB-SYS:FD-STREAM ...>:
;;; Is a directory"), naming neither load-crate nor use-crate. It is refused
;;; as CRATE-NOT-LOADED-ERROR before anything is copied.
;;; ---------------------------------------------------------------------------

(test v08.load-crate-on-a-directory-is-refused
  (let* ((dir (asdf:system-relative-pathname :rulisp "../examples/rx/"))
         (slashless (uiop:native-namestring (string-right-trim "/\\" (uiop:native-namestring dir))))
         (before-crates (hash-table-count rulisp::*crates*))
         (before-cache (length (uiop:directory-files (rulisp::cache-directory)))))
    (dolist (spelling (list dir (pathname slashless)))
      (let ((c (handler-case (progn (rulisp:load-crate spelling) nil)
                 (error (e) e))))
        (is (typep c 'rulisp:crate-not-loaded-error)
            "load-crate on ~A signalled ~S, not crate-not-loaded-error" spelling (and c (type-of c)))
        (when c
          (let ((text (princ-to-string c)))
            (is (search "is a directory" text) "message: ~A" text)
            (is (search "use-crate" text) "message: ~A" text)))))
    (is (= before-crates (hash-table-count rulisp::*crates*)) "a refused directory was registered as a crate")
    (is (= before-cache (length (uiop:directory-files (rulisp::cache-directory))))
        "a refused directory left a cache copy")))

;;; ---------------------------------------------------------------------------
;;; The cache sweep removed other processes' copies only for the crate being
;;; loaded and only after an hour, so copies of crates a later process did
;;; not load again stayed for good: one development week left 180 of them,
;;; 3.4 GB in ~/.cache/rulisp. A copy whose process is gone is now removed
;;; for any crate once it is a minute old (POSIX; Windows keeps the old
;;; rule, since a loaded DLL cannot be deleted there anyway).
;;; ---------------------------------------------------------------------------

(defun %dead-pid ()
  "The pid of a process that has exited."
  (let* ((p (uiop:launch-program '("true")))
         ;; read before waiting: ECL's uiop forgets the pid once it has exited
         (pid (uiop:process-info-pid p)))
    (uiop:wait-process p)
    pid))

(defun %age-file (path seconds)
  "Set PATH's modification time SECONDS into the past (touch -t, POSIX)."
  (multiple-value-bind (s mi h d mo y) (decode-universal-time (- (get-universal-time) seconds))
    (uiop:run-program (list "touch" "-t" (format nil "~4,'0D~2,'0D~2,'0D~2,'0D~2,'0D.~2,'0D" y mo d h mi s)
                            (uiop:native-namestring path)))))

(test v08.cache-sweep-removes-copies-of-exited-processes
  (if (uiop:os-windows-p)
      (fiveam:skip "skipped: a loaded DLL cannot be deleted on Windows; the hour rule stands")
      (let* ((dir (rulisp::cache-directory))
             (dead (%dead-pid))
             (ext (rulisp::shared-library-type))
             (dead-old (merge-pathnames (format nil "sweepdead-p~D-c1-1.~A" dead ext) dir))
             (dead-fresh (merge-pathnames (format nil "sweepfresh-p~D-c1-1.~A" dead ext) dir))
             (live-old (merge-pathnames (format nil "sweeplive-~A-c1-1.~A" rulisp::*process-tag* ext) dir))
             (current (merge-pathnames (format nil "sweepother-~A-c1-1.~A" rulisp::*process-tag* ext) dir))
             (files (list dead-old dead-fresh live-old current)))
        (unwind-protect
             (progn
               (dolist (f files)
                 (with-open-file (s f :direction :output :if-exists :supersede)
                   (write-string "x" s)))
               (%age-file dead-old 300)
               (%age-file live-old 300)
               ;; a load of an unrelated crate sweeps the whole cache
               (rulisp::%sweep-crate-cache "sweepother" current)
               (is (null (probe-file dead-old))
                   "a copy whose process (pid ~D) exited 5 minutes ago was kept" dead)
               (is (probe-file dead-fresh)
                   "a fresh copy was deleted: its process may be one this one cannot see")
               (is (probe-file live-old) "a copy of a live process (this one) was deleted")
               (is (probe-file current) "the current copy was swept"))
          (dolist (f files) (ignore-errors (delete-file f)))))))

;;; ---------------------------------------------------------------------------
;;; Eleven exported condition readers were called by no test or example
;;; (0.8.2 item 5), while docs/usage.md's "Conditions and restarts" shows
;;; what they return. One test provokes each class and reads them:
;;; the function-name readers are "crate:function" in lower case, the two
;;; generations are the handle's and the calling wrapper's, the name of a
;;; crate that is not loaded is the name asked for, and build-error-command
;;; is the command line — NIL where the loader refused before running cargo.
;;; ---------------------------------------------------------------------------

(defun %condition-of (thunk)
  "The condition THUNK signals (errors and warnings alike), or NIL."
  (handler-case (progn (funcall thunk) nil)
    ((or error warning) (c) c)))

(test v08.condition-readers
  (ensure-crate)
  ;; rust-error, rust-panic, invalid-argument: the Lisp function called
  (let ((c (%condition-of (lambda () (wb-call "PARSE-NUMBER" "42x")))))
    (is (typep c 'rulisp:rust-error))
    (is (equal "wordbag:parse-number" (rulisp:rust-error-function-name c))))
  (let ((c (%condition-of (lambda () (wb-call "ALWAYS-PANIC")))))
    (is (typep c 'rulisp:rust-panic))
    (is (equal "wordbag:always-panic" (rulisp:rust-panic-function-name c))))
  ;; (a handle parameter given something else, then an octet sequence and
  ;; a :vec element refused while marshalling — lisp/src/ffi.lisp, which
  ;; named no function before 0.8.2)
  (let ((c (%condition-of (lambda () (wb-call "WORD-BAG-LEN" 5)))))
    (is (typep c 'rulisp:invalid-argument))
    (is (equal "wordbag:word-bag-len" (rulisp:invalid-argument-function-name c))))
  (let ((c (%condition-of (lambda () (wb-call "SUM" "abc")))))
    (is (typep c 'rulisp:invalid-argument))
    (is (equal "wordbag:sum" (rulisp:invalid-argument-function-name c))))
  (let ((c (%condition-of (lambda () (wb-call "DELTAS" '(:a :b))))))
    (is (typep c 'rulisp:invalid-argument))
    (is (equal "wordbag:deltas" (rulisp:invalid-argument-function-name c))))
  ;; a freed handle, then a stale one: the function, and the generations
  ;; of the handle and of the wrapper that refused it
  (let ((bag (make-bag "w")))
    (rulisp:free bag)
    (let ((c (%condition-of (lambda () (wb-call "WORD-BAG-LEN" bag)))))
      (is (typep c 'rulisp:freed-handle-error))
      (is (equal "wordbag:word-bag-len" (rulisp:invalid-handle-function-name c)))))
  (let ((bag (make-bag "w"))
        (born (rulisp:crate-generation *crate*)))
    (rulisp:use-crate *crate-dir*)      ; generation + 1, same build
    (let ((c (%condition-of (lambda () (wb-call "WORD-BAG-LEN" bag)))))
      (is (typep c 'rulisp:stale-handle-error))
      (is (equal "wordbag:word-bag-len" (rulisp:invalid-handle-function-name c)))
      (is (eql born (rulisp:stale-handle-generation c)))
      (is (eql (1+ born) (rulisp:stale-crate-generation c)))
      (is (eql (rulisp:crate-generation *crate*) (rulisp:stale-crate-generation c))))
    (is (eq t (rulisp:free bag))))
  ;; a crate that is not loaded: the name as the registry keys it, or the
  ;; artifact path as it was given
  (let ((c (%condition-of (lambda () (rulisp:reload-crate "No-Such-Crate")))))
    (is (typep c 'rulisp:crate-not-loaded-error))
    (is (equal "no-such-crate" (rulisp:crate-not-loaded-name c))))
  (let* ((path (merge-pathnames "rulisp-no-such-artifact.so" (uiop:temporary-directory)))
         (c (%condition-of (lambda () (rulisp:load-crate path)))))
    (is (typep c 'rulisp:crate-not-loaded-error))
    (is (equal (namestring path) (rulisp:crate-not-loaded-name c))))
  ;; build-error: the command line of a cargo that ran (or could not), and
  ;; NIL with no restart where there is no Cargo.toml or no [package] name
  (let* ((cargo "/nonexistent/rulisp-no-such-cargo")
         (rulisp::*cargo* cargo)
         (c (%condition-of (lambda () (rulisp:use-crate *crate-dir*))))
         (command (and (typep c 'rulisp:build-error) (rulisp:build-error-command c)))
         (toml (uiop:native-namestring (merge-pathnames "Cargo.toml" *crate-dir*))))
    (is (stringp command) "expected a build-error with a command line, got ~S" c)
    (when (stringp command)
      (is (eql 0 (search (format nil "~A build --manifest-path ~A --target-dir " cargo toml)
                         command))
          "the command line is ~S" command)))
  (let* ((dir (merge-pathnames (format nil "rulisp-condition-readers-~A/"
                                              rulisp::*process-tag*)
                                      (uiop:temporary-directory)))
         (toml (merge-pathnames "Cargo.toml" dir)))
    (ensure-directories-exist dir)
    (unwind-protect
         (flet ((refused (expected)
                  (let ((seen nil))
                    (handler-case
                        (handler-bind ((rulisp:build-error
                                         (lambda (e)
                                           (setf seen (list (rulisp:build-error-command e)
                                                            (find-restart 'rulisp:retry-build e)
                                                            (rulisp:build-error-stderr e))))))
                          (rulisp:use-crate dir))
                      (rulisp:build-error () nil))
                    (is (and seen (null (first seen)) (null (second seen))
                             (eql 0 (search expected (third seen))))
                        "expected a build-error ~S with command NIL and no retry-build, got ~S"
                        expected seen))))
           (when (probe-file toml) (delete-file toml))
           (refused "no Cargo.toml in ")
           (with-open-file (s toml :direction :output :if-exists :supersede)
             (format s "[workspace]~%"))
           (refused "no [package] name in "))
      (uiop:delete-directory-tree dir :validate t :if-does-not-exist :ignore)))
  ;; rulisp-version-skew: the crate, its version and the loader's
  (let ((c (%condition-of
            (lambda () (rulisp::parse-manifest (%manifest-with-rulisp-version "99.0.0"))))))
    (is (typep c 'rulisp:rulisp-version-skew))
    (is (typep c 'style-warning))
    (is (equal "x" (rulisp:rulisp-version-skew-crate c)))
    (is (equal "99.0.0" (rulisp:rulisp-version-skew-built-with c)))
    (is (equal rulisp::*rulisp-version* (rulisp:rulisp-version-skew-loader c)))))
