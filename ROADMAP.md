# scrolling_window_pattern_matcher roadmap

1. `window_size`, `max_retries`, `timeout_ms` and element `context` are stored but unused: implement or
   remove (removal is breaking). Extractors cannot see the matcher context.
2. `MatcherError::InvalidPattern` is never returned: remove it in the next breaking release.
3. LICENSE-MIT names "cires" as copyright holder.
