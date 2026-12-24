;;; The previous release's loader refuses every type token added since — why
;;; a token needs no :schema bump (docs/stability.md §7). Loaded by
;;; old-loader.lisp, so RULISP here is the previous release's, with
;;;   RULISP_TOKENS  the tests/token-fixture artifact this tree just built.
;;; Each case is that crate through load-crate with a manifest cut to one
;;; export, since a crate is refused at its first bad one.

(defparameter *old-vocabulary* '("items-live" "make-item" "item-id")
  "The fixture's exports that use no new token: these must load.")

(defparameter *planned*
  '((:result (:option (:handle "Item")))                       ; ROADMAP 0.9.0, item 6
    (:param (:option (:handle "Item")))
    (:result (:vec :string))                                   ; item 7
    (:param (:vec :string))
    (:param (:callback :params (:i64) :result :i64))           ; item 8
    (:param (:callback :params () :result :bool))
    (:param (:stored-callback :params (:i64) :result :i64))
    (:result (:values :i64 :string)))                          ; item 10
  "Tokens no export has yet. One leaves this list when the fixture has it.")

(defvar *artifact* (uiop:getenv "RULISP_TOKENS"))
(defvar *manifest*
  (with-standard-io-syntax
    (read-from-string
     (nth-value 1 (rulisp::%read-library-manifest (rulisp::dlopen* *artifact*)
                                                  "tokfix_rulisp_")))))

(defun refusal (fn)
  "The manifest-error of loading the crate with FN as its only export, or
NIL. One that is not about a type token is an error here."
  (let ((form (copy-list *manifest*))
        (read (fdefinition 'rulisp::%read-library-manifest)))
    (setf (getf (rest form) :functions) (list fn))
    (setf (fdefinition 'rulisp::%read-library-manifest)
          (lambda (lib prefix)
            (declare (ignore lib prefix))
            (let ((text (with-standard-io-syntax (prin1-to-string form))))
              (values (rulisp::parse-manifest text) text))))
    (unwind-protect
         (handler-case
             (handler-bind ((style-warning #'muffle-warning)) ; the version skew
               (rulisp:load-crate *artifact* :crate "tokfix")
               nil)
           (rulisp:manifest-error (e)
             (let ((message (rulisp:manifest-error-message e)))
               (unless (or (search "unsupported" message)
                           (search "callbacks must have :result :unit" message))
                 (error "~S is refused for another reason: ~A" fn e)))
             e))
      (setf (fdefinition 'rulisp::%read-library-manifest) read))))

(let ((exports (getf (rest *manifest*) :functions)))
  (flet ((lisp-name (fn) (getf (rest fn) :lisp-name)))
    (dolist (fn exports)
      (let ((e (refusal fn))
            (old (member (lisp-name fn) *old-vocabulary* :test #'string=)))
        (format t "~&~A: ~:[loads~;~:*~A~]~%" (lisp-name fn) e)
        (when (if old e (not e))
          (error "the ~A loader ~:[loads~;refuses~] ~A" *prev* e (lisp-name fn)))))
    (dolist (name *old-vocabulary*)
      (assert (find name exports :key #'lisp-name :test #'string=))))
  (loop for (where token) in *planned*
        ;; a symbol the library has, so that only the token can be refused
        for fn = (list* :fn :rust-name "planned" :lisp-name "planned"
                        :symbol (getf (rest (first exports)) :symbol)
                        (if (eq where :result)
                            (list :params '() :result token)
                            (list :params `((:name "x" :type ,token)) :result :unit)))
        for e = (refusal fn)
        do (format t "~&~(~S ~S~): ~A~%" where token e)
           (unless e
             (error "the ~A loader accepts ~S as a ~(~A~)" *prev* token where)))
  (format t "~&NEW-TOKENS-OK ~D exports, ~D planned~%" (length exports) (length *planned*)))
