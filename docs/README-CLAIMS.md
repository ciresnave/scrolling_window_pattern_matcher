# README claims and tests

Audit of 2026-12-24: each run-time sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 31; 4 had no test.
- Sentences removed or folded away as unpinnable: 1.
- Claims now: 30; tested 30; untested 0.
- After ROADMAP rows 1 and 2 (matching changed): 35 claims; tested 35; untested 0.

## Known-bad check of the new tests

One hand break at a time (not cargo-mutants): did the named test fail?

| Test | Failed | Break |
| --- | --- | --- |
| `mismatched_item_is_retried_once_as_a_new_start` | yes | the item is not retried |
| `process_items_stops_at_the_first_error` | yes | process_items swallows errors |
| `unregistered_extractor_id_is_ignored` | yes | unregistered extractor id fails |
| `extract_returns_before_later_elements_match` | yes | Extract ignored |
| `match_state_reports_item_position_and_count` | yes | wrong position in MatchState |
| `reset_keeps_patterns_extractors_and_context` | yes | Extract ignored |
| `window_size_does_not_limit_a_match` | yes | window_size limits the match |
| `retries_and_timeout_are_not_used` | yes | max_retries, timeout and context used |
| `optional_tail_match_is_returned_late_and_by_finish` | yes | no waiting match is kept |
| `a_cloned_predicate_calls_the_same_function` | not yet run | clone given a function that returns false |
| `errors_elements_and_matcher_have_readable_output` | yes | Range display changed |
| `continue_on_the_last_element_returns_the_item` | yes | Continue does not complete |
| `restart_discards_the_partial_match` | yes | Restart keeps the position |
| `element_context_is_not_used` | yes | max_retries, timeout and context used |
| `a_second_result_from_one_item_is_queued` | yes | no waiting match is kept; `reset` keeps the queue |
| `an_item_nothing_matches_leaves_an_optional_start_idle` | yes | a mismatch keeps the position |
| `restart_on_an_optional_tail_keeps_the_waiting_match` | yes | `Restart` drops the waiting match |
