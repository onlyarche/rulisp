(module
  ;; zero-write: a memory of 0 pages that grows one if it can, then
  ;; fd_write of "hi\n" to stdout through an iovec at address 0, and
  ;; proc_exit with fd_write's errno. Under a memory limit of 0 the grow
  ;; answers -1 and fd_write's iovec lies outside the memory: a trap.
  ;; Under 1 MiB the three bytes are written and the exit code is 0
  (import "wasi_snapshot_preview1" "fd_write"
    (func $fd_write (param i32 i32 i32 i32) (result i32)))
  (import "wasi_snapshot_preview1" "proc_exit" (func $proc_exit (param i32)))
  (memory (export "memory") 0)
  (func (export "_start")
    (if (i32.ne (memory.grow (i32.const 1)) (i32.const -1))
      (then
        (i32.store (i32.const 0) (i32.const 16))          ;; iovec: buf
        (i32.store (i32.const 4) (i32.const 3))           ;; iovec: len
        (i32.store (i32.const 16) (i32.const 0x0a6968)))) ;; "hi\n"
    (call $proc_exit
      (call $fd_write (i32.const 1) (i32.const 0) (i32.const 1) (i32.const 8)))))
