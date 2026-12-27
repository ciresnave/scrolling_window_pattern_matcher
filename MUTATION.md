# Mutation record

Tool: cargo-mutants 27.1.0, 2026-12-24 and 2026-12-25. It does not mutate functions named `new`.

## At `f27e9a1`

82 tests (`cargo test -- --list`). 61 mutants: 44 caught, 0 missed, 15 unviable, 2 timeouts
(300 s limit). Baseline passed.

- Timeout, unconfirmed (both). Unmutated baseline: 25 s build, 4 s test; limit 300 s, 75 times the
  baseline test time. They are `src/lib.rs:544` `+=` to `*=` and `src/lib.rs:548` delete `!`, both in
  `advance`. By reading the code, each makes the matching loop never end (reasoned, not proven).

## At `c8ac60a`

2026-12-26. 78 tests (`cargo test -- --list`). 65 mutants: 48 caught, 0 missed, 15 unviable,
2 timeouts (300 s limit). Baseline passed.

- Timeouts: `src/lib.rs:543` `+=` to `*=` and `src/lib.rs:547` delete `!`, both in `advance`. By
  reading the code, each makes the matching loop never end (reasoned, not proven).

## At `f9a6a2a`

76 tests (`cargo test -- --list`). 65 mutants: 47 caught, 1 missed, 15 unviable, 2 timeouts
(300 s limit). Baseline passed.

- Missed: `src/lib.rs:477` `> 0` to `>= 0` in `advance`. An item that fails at the start would be
  tried twice, which only a predicate that counts its calls can see. The test
  `an_item_that_does_not_match_at_the_start_is_tested_once` was added after this run. That it
  catches the mutant is reasoned, not run.
- Timeouts, unconfirmed: `src/lib.rs:543` `+=` to `*=` and `src/lib.rs:547` delete `!`, both in
  `advance`. By reading the code, each makes the matching loop never end (reasoned, not proven).

## Earlier runs

- Commit `851fbf6`: 70 tests (`cargo test -- --list`); 58 mutants listed by cargo-mutants.
  Baseline passed. 39 caught, 4 missed, 14 unviable, 1 timeout.
- The 4 misses were `Display`/`Debug` output (`MatcherError`, `PatternElement` twice,
  `Matcher`). Commit `bb5c1d9` adds a test for them; a rerun of the 5 `fmt` mutants caught all 5.
- The timeout, `src/lib.rs:505` `+=` to `*=` in `process_item`, timed out again with a
  300 s limit at `bb5c1d9`. Reason: the loop index stops advancing, so the test never ends.
