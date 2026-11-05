# Census tools (scratch, outside the build)

These files reproduce `cloud-reports/REACHABILITY.json`. They are not part of the Loom crate and were run outside the repository, on
a copy of it. Paths inside the scripts point at the session's scratch directory; change `S=` to rerun elsewhere.

1. `modmap/` — a `syn` 2 inventory tool. `cargo run --release -- <repo> inventory.json` walks the module tree from `src/lib.rs` and
   `src/main.rs` (following `mod`, `#[path]` and item-level `include!`) and writes every module and item with its line extent and cfgs,
   plus token hashes of function bodies (used for the duplication scan).
2. `lib_*_roots.rs.txt` — the replacement `src/lib.rs` files: the top modules made private and a root set re-exported (main only; the
   public pipeline; the pipeline plus every item `tests/*.rs` and `examples/*.rs` import; the runnable driver).
3. `pipeline_stop_model.diff` — the scratch-only edit for the runnable variants: `compile_to_backend_legal`, `compile_jit` and
   `LoweredCompilation::validate_lir` reduced to their only outcome outside `cfg(test)` (see the report's Method, step 3).
4. `run_variants.sh`, `run_runnable_variants.sh` — `cargo check --locked --lib --message-format=json` per variant with
   `RUSTFLAGS="--force-warn dead_code --force-warn unused_macros"`.
5. `join.py` then `rows.py` — map each `dead_code` diagnostic to an inventory item, evaluate each item's cfg chain per build configuration,
   attribute every line to the innermost covering item, and write the per-file rows.
