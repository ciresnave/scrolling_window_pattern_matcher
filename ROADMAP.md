# scrolling_window_pattern_matcher roadmap

1. A pattern that ends in optional elements can lose a completed match: when the next item skips past them,
   `process_item` returns `None` and the earlier elements are forgotten.
2. `env_logger` is a dependency of the library; move it to dev-dependencies if only examples need it.
3. Remove the `homepage` field (same as `repository`) and the leftover notes file BORROWING_SOLUTION.md.
4. LICENSE-MIT names "cires" as copyright holder.
