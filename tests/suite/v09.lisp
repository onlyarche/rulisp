;;; rulisp::Inbox (shipped in 0.8; the suite keeps the name of the cycle it
;;; was planned for): the queue direction of the boundary as a
;;; library type. tests/inbox-fixture's Ticker produces numbered events on a
;;; Rust thread of its own; Lisp pulls them through a capped wait. Nothing
;;; here needs a callback or an adopted thread, so the suite runs on every
;;; tier. (The fixture is its own crate because wordbag must stay
;;; byte-identical to the hand-written oracle.)

(in-package #:rulisp/test)

(def-suite* :rulisp-v09)

(defvar *inbox-crate* nil)

(defun ensure-inbox ()
  (or *inbox-crate*
      (setf *inbox-crate*
            (rulisp:use-crate (asdf:system-relative-pathname :rulisp "../tests/inbox-fixture/")))))

(defun ib-call (name &rest args)
  (apply (symbol-function (or (find-symbol name "INBOXFIX")
                              (error "symbol ~A not found in INBOXFIX" name)))
         args))

(defun %drain-ticker (ticker &key (wait-ms 100) (limit 2000))
  "Pull every event until the inbox reports closed; returns the events in
arrival order and the closed condition. LIMIT bounds the loop so a
regression that never closes fails instead of hanging."
  (let ((got '()))
    (loop repeat limit
          do (handler-case
                 (let ((e (ib-call "TICKER-NEXT" ticker wait-ms)))
                   (when e (push e got)))
               (rulisp:rust-error (c)
                 (return-from %drain-ticker (values (nreverse got) c)))))
    (values (nreverse got) nil)))

(test v09.inbox-delivers-in-order-then-closed
  "Every event the producer sent arrives once, in order, and then the
export signals \"closed\" — the end of the stream is a condition the loop
can stop on, not a NIL that looks like an idle tick."
  (ensure-inbox)
  (let ((ticker (ib-call "MAKE-TICKER" 50 1 64)))
    (unwind-protect
         (multiple-value-bind (events closed) (%drain-ticker ticker)
           (is (equal (loop for i below 50 collect i) events))
           (is (typep closed 'rulisp:rust-error) "the stream never reported closed")
           (when closed
             (is (search "closed" (rulisp:rust-error-message closed))))
           (is (= 0 (ib-call "TICKER-DROPPED" ticker)))
           (is (= 0 (ib-call "TICKER-PENDING" ticker))))
      (rulisp:free ticker))))

(test v09.inbox-wait-is-capped
  "Asked to wait ten minutes, a pull with nothing to take returns NIL
within the 100 ms cap: the loop stays in Lisp, where Ctrl-C lands. A
failure here is a Lisp thread stuck in a foreign call."
  (ensure-inbox)
  ;; one event now, the next a second later
  (let ((ticker (ib-call "MAKE-TICKER" 2 1000 4)))
    (unwind-protect
         (progn
           (is (eql 0 (loop repeat 20 thereis (ib-call "TICKER-NEXT" ticker 100))))
           (let ((start (get-internal-real-time)))
             (is (null (ib-call "TICKER-NEXT" ticker 600000)))
             (let ((ms (/ (* 1000 (- (get-internal-real-time) start)) internal-time-units-per-second)))
               (is (< ms 500) "a pull asked for 600000 ms took ~,0F ms" ms))))
      (rulisp:free ticker))))

(test v09.inbox-full-is-backpressure
  "A consumer that falls behind costs the producer refusals, not memory: a
capacity-4 inbox under 200 back-to-back events holds four, the producer
counts the rest as dropped, and what arrives is still in order."
  (ensure-inbox)
  (let ((ticker (ib-call "MAKE-TICKER" 200 0 4)))
    (unwind-protect
         (progn
           (sleep 0.3)
           (is (<= (ib-call "TICKER-PENDING" ticker) 4))
           (multiple-value-bind (events closed) (%drain-ticker ticker)
             (let ((dropped (ib-call "TICKER-DROPPED" ticker)))
               (is (typep closed 'rulisp:rust-error))
               (is (plusp dropped) "nothing was dropped against a capacity of 4")
               (is (= 200 (+ dropped (length events))) "~D received + ~D dropped" (length events) dropped)
               (is (equal events (sort (copy-list events) #'<))))))
      (rulisp:free ticker))))

(test v09.inbox-adopts-no-thread
  "The producer is a Rust thread that never runs Lisp code: the Lisp's own
thread list is the same while it runs, which is what keeps the garbage
collector and the debugger away from it."
  (ensure-inbox)
  (let* ((before (length (bt:all-threads)))
         (ticker (ib-call "MAKE-TICKER" 20 5 32)))
    (unwind-protect
         (progn
           (is (eql 0 (loop repeat 20 thereis (ib-call "TICKER-NEXT" ticker 100))))
           (is (= before (length (bt:all-threads))))
           (%drain-ticker ticker)
           (is (= before (length (bt:all-threads)))))
      (rulisp:free ticker))))

(test v09.inbox-free-mid-stream
  "Freeing the handle while the producer is still sending closes the
inbox; the producer stops at its next send (within one 10 ms interval),
and a new ticker works."
  (ensure-inbox)
  ;; earlier tests' producers end within their own intervals (at most 1 s)
  (loop repeat 40 until (zerop (ib-call "PRODUCERS-LIVE")) do (sleep 0.05))
  (let ((ticker (ib-call "MAKE-TICKER" 1000 10 8)))
    (is (eql 0 (loop repeat 20 thereis (ib-call "TICKER-NEXT" ticker 100))))
    (is (= 1 (ib-call "PRODUCERS-LIVE")))
    (is (eq t (rulisp:free ticker)))
    (is (loop repeat 40 thereis (zerop (ib-call "PRODUCERS-LIVE")) do (sleep 0.05))
        "the producer was still running 2 s after its ticker was freed"))
  (let ((again (ib-call "MAKE-TICKER" 3 1 8)))
    (unwind-protect
         (is (equal '(0 1 2) (%drain-ticker again)))
      (rulisp:free again))))

(test v09.non-string-panic-payload
  "A panic whose payload is neither &str nor String (panic_any(7u8)) is a
rulisp:rust-panic like any other, and its message is the runtime's fixed
text: there is no string to carry. The crate keeps working afterwards."
  (ensure-inbox)
  (let ((c (handler-case (progn (ib-call "PANIC-NON-STRING") nil)
             (rulisp:rust-panic (e) e))))
    (is (typep c 'rulisp:rust-panic) "the export returned instead of signalling rust-panic")
    (when c
      (is (equal "panic (non-string payload)" (rulisp:rust-panic-message c)))
      (is (equal "inboxfix:panic-non-string" (rulisp:rust-panic-function-name c)))))
  (is (integerp (ib-call "PRODUCERS-LIVE"))))

(test v09.name-attribute-names-the-export
  "#[rulisp::export(name = …)] on a fn and #[rulisp(name = …)] on a method
are the Lisp names, and the derived ones are not there."
  (ensure-inbox)
  (is (= 3 (ib-call "MY-SUB" 10 7)))
  (is (null (find-symbol "DO" "INBOXFIX")))
  (let ((ticker (ib-call "MAKE-TICKER" 0 1 8)))
    (unwind-protect (is (eq t (ib-call "TICKER-IDLE-P" ticker)))
      (rulisp:free ticker)))
  (is (null (find-symbol "TICKER-IS-IDLE" "INBOXFIX")))
  (let ((doc (documentation (find-symbol "MY-SUB" "INBOXFIX") 'function)))
    (is (search "(inboxfix:my-sub out in)" doc) "~A" doc)
    (is (search "Rust: do(" doc) "~A" doc)))

(test v09.ecl-bytecodes-compiler-is-refused
  "Under ECL's bytecodes compiler compile-file succeeds, with trampolines
that crash after a GC: a crate that needs a new trampoline is refused and
its loaded generation stays, while a crate without callbacks loads."
  #-ecl (fiveam:skip "skipped: exercises ECL's native-compiler guard (rulisp::%define-callback-trampoline #+ecl branch)")
  #+ecl
  (flet ((count-words ()
           (let ((bag (make-bag "a" "b")))
             (unwind-protect (wb-call "FOR-EACH-WORD" bag #'identity)
               (rulisp:free bag)))))
    (ensure-crate)
    (ensure-inbox)
    (unwind-protect
         (progn
           (ext:install-bytecodes-compiler)
           ;; trampolines are kept for the image's life: hide the native
           ;; ones that earlier loads made
           (let ((rulisp::*trampolines* (make-hash-table :test 'equal)))
             (let ((c (handler-case (progn (rulisp:reload-crate "wordbag") nil)
                        (rulisp:manifest-error (e) e))))
               (is (typep c 'rulisp:manifest-error) "a crate with callbacks loaded")
               (when c
                 (is (search "install-c-compiler" (rulisp:manifest-error-message c)))))
             (signals rulisp:manifest-error
               (rulisp::ensure-stored-trampoline '(:callback :params (:i64) :result :unit)))
             (is (zerop (hash-table-count rulisp::*trampolines*))))
           (is (= 2 (count-words)))
           (rulisp:reload-crate "inboxfix")
           (is (= 3 (ib-call "MY-SUB" 10 7)))
           ;; with its trampolines made natively before the switch, a crate
           ;; with callbacks reloads too
           (rulisp:reload-crate "wordbag")
           (is (= 2 (count-words))))
      (ext:install-c-compiler))
    (rulisp:reload-crate "wordbag")
    (is (= 2 (count-words)))))
