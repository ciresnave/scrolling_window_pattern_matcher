# scrolling_window_pattern_matcher roadmap

1. A pattern that ends in optional elements can lose a completed match: when the next item skips past them,
   `process_item` returns `None` and the earlier elements are forgotten.
2. An item that breaks a partial match is not tried as the start of a new one (`1, 1, 2` misses `1, 2`).
3. Cloning a predicate element gives one that never matches (needs a shared function type; breaking).
4. `window_size`, `max_retries`, `timeout_ms` and element `context` are stored but unused: implement or
   remove (removal is breaking). Extractors cannot see the matcher context.
5. `MatcherError::InvalidPattern` is never returned: remove it in the next breaking release.
6. LICENSE-MIT names "cires" as copyright holder.
