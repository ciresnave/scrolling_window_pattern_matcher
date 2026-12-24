# Mutation record

Tool: cargo-mutants 27.1.0, 2026-12-24. It does not mutate functions named `new`.

- Commit `851fbf6`: 70 tests (`cargo test -- --list`); 58 mutants listed by cargo-mutants.
  Baseline passed. 39 caught, 4 missed, 14 unviable, 1 timeout.
- The 4 misses were `Display`/`Debug` output (`MatcherError`, `PatternElement` twice,
  `Matcher`). Commit `bb5c1d9` adds a test for them; a rerun of the 5 `fmt` mutants caught all 5.
- The timeout, `src/lib.rs:505` `+=` to `*=` in `process_item`, timed out again with a
  300 s limit at `bb5c1d9`. Reason: the loop index stops advancing, so the test never ends.
