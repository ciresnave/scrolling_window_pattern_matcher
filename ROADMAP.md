# scrolling_window_pattern_matcher roadmap

1. Cloning a predicate element gives one that never matches (needs a shared function type; breaking).
2. `window_size`, `max_retries`, `timeout_ms` and element `context` are stored but unused: implement or
   remove (removal is breaking). Extractors cannot see the matcher context.
3. `MatcherError::InvalidPattern` is never returned: remove it in the next breaking release.
4. LICENSE-MIT names "cires" as copyright holder.
