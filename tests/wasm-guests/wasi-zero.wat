(module
  ;; zero: a memory of 0 pages and a table of 0 entries — the one shape a
  ;; memory limit of 0 admits. Exit code: 1 if memory.grow(1) answers -1,
  ;; plus 2 if table.grow(1) does — 3 under a limit of 0, 0 under 1 MiB
  (import "wasi_snapshot_preview1" "proc_exit" (func $proc_exit (param i32)))
  (memory (export "memory") 0)
  (table $t 0 funcref)
  (func (export "_start")
    (call $proc_exit
      (i32.add
        (i32.eq (memory.grow (i32.const 1)) (i32.const -1))
        (i32.shl (i32.eq (table.grow $t (ref.null func) (i32.const 1)) (i32.const -1))
                 (i32.const 1))))))
