# scrolling_window_pattern_matcher

Match a sequence of pattern elements against items that arrive one at a time.

```toml
[dependencies]
scrolling_window_pattern_matcher = "6"
```

## Quick start

```rust
use scrolling_window_pattern_matcher::{Matcher, PatternElement};

// The second type parameter is the context type; use `()` if you need none.
let mut matcher = Matcher::<i32, ()>::new();
matcher.add_pattern(PatternElement::exact(1));
matcher.add_pattern(PatternElement::predicate(|x| *x % 2 == 0));
matcher.add_pattern(PatternElement::range(10, 20)); // inclusive at both ends

assert_eq!(matcher.process_item(1)?, None);
assert_eq!(matcher.process_item(8)?, None);
assert_eq!(matcher.process_item(15)?, Some(15)); // complete: returns the last item
# Ok::<(), scrolling_window_pattern_matcher::MatcherError>(())
```

Every type named here is imported from the crate root. `MatcherError` and
`ExtractorError` implement `std::error::Error`.

The item type `T` must be `Clone + PartialEq + PartialOrd + Debug`. The context type
must be `Clone + Debug`.

A pattern element is a `PatternElement<T>`. `exact`, `predicate` and `range` each
have a `_with_settings` form that takes an `ElementSettings` as the last argument.
`predicate` accepts any `'static` `Fn(&T) -> bool`, including a `move` closure. The context is
set with `set_context(context)` and read with `context()`, which returns `Option<&Context>`.

## How matching works

- Each call to `process_item` returns `Ok(Some(value))` when a match completes and
  `Ok(None)` otherwise. After a match the matcher starts again at the first element.
- Calling `process_item` with no pattern elements returns `MatcherError::NoPatterns`.
- An item that does not match the next required element resets the matcher, and is then
  tried once as the start of a new match, so the pattern `1, 2` is found in `1, 1, 2`.
  Earlier items are not revisited, so the pattern `1, 1, 2` is not found in `1, 1, 1, 2`.
- An element with `optional` set is skipped when the item does not match it, and the same
  item is then tried against the next element.
- When only optional elements remain, the match waits for them. If an item matches none of
  them, that call returns the waiting match (its last matched item), and the item is tried
  as the start of a new match. At the end of the input, call `finish()`, which returns an
  `Option<T>`, until it returns `None`, to collect a match that is still waiting.
- One call returns at most one value. If an item produces a second one, a later call to
  `process_item` or `finish` returns it; `process_items` returns all of them.

```rust
use scrolling_window_pattern_matcher::{ElementSettings, Matcher, PatternElement};

let mut matcher = Matcher::<i32, ()>::new();
let mut optional = ElementSettings::default();
optional.optional = true;
matcher.add_pattern(PatternElement::exact(1));
matcher.add_pattern(PatternElement::exact_with_settings(2, optional));
matcher.add_pattern(PatternElement::exact(3));

assert_eq!(matcher.process_items(vec![1, 2, 3])?, vec![3]);
assert_eq!(matcher.process_items(vec![1, 3])?, vec![3]);
# Ok::<(), scrolling_window_pattern_matcher::MatcherError>(())
```

`process_items` calls `process_item` for each item and collects the values returned.
It stops at the first error.

## Extractors

An extractor is a function registered under a numeric ID. It runs when an element whose
`extractor_id` is that ID matches an item. An ID with no registered extractor is ignored.
It is a `'static` `Fn(&MatchState<T>) -> Result<ExtractorAction<T>, ExtractorError>`.
The extractor returns one of:

- `ExtractorAction::Continue`: carry on matching. On the last element this completes the
  match and returns the item.
- `ExtractorAction::Extract(value)`: return `value` now and start again, even if later
  elements have not matched.
- `ExtractorAction::Restart`: discard the partial match. A match that was only waiting for
  optional elements is returned.

To fail, return `ExtractorError::ProcessingFailed(String)` or
`ExtractorError::InvalidConfiguration(String)`. It comes back as
`MatcherError::ExtractorFailed(error)`, holding that `ExtractorError`.

The `MatchState` it receives holds `current_item` (a clone of the item, a `T`), `position` (the index of the element
the matcher was waiting for when the item arrived) and `total_processed` (items seen,
including this one).

```rust
use scrolling_window_pattern_matcher::{
    ElementSettings, ExtractorAction, Matcher, PatternElement,
};

let mut matcher = Matcher::<i32, ()>::new();
matcher.register_extractor(1, |state| Ok(ExtractorAction::Extract(state.current_item * 2)));

let mut settings = ElementSettings::default();
settings.extractor_id = Some(1);
matcher.add_pattern(PatternElement::exact_with_settings(5, settings));

assert_eq!(matcher.process_item(5)?, Some(10));
# Ok::<(), scrolling_window_pattern_matcher::MatcherError>(())
```

## State

`reset()` discards the partial match and any waiting results, and sets the item count back to zero. Pattern
elements, extractors and context are kept. `current_position()`, `total_processed()`,
`pattern_count()`, `patterns()` and `is_matching()` report the current state.

`patterns()` returns `&[PatternElement<T>]`.
`Matcher::with_patterns(elements)` takes a `Vec` of elements and returns the
matcher, and
`Matcher::default()` is an empty matcher, the same as `Matcher::new()`.

## Limits of this version

- The matcher's context (`set_context` / `context`) is stored for you; extractors do not
  receive it.
- A matcher follows one partial match at a time. For a pattern with no optional elements, to
  look for a match at every starting position, give a new matcher each run of
  `pattern_count()` items:

```rust
use scrolling_window_pattern_matcher::{Matcher, PatternElement};

fn new_matcher() -> Matcher<i32, ()> {
    let mut matcher = Matcher::new();
    for value in [1, 1, 2] {
        matcher.add_pattern(PatternElement::exact(value));
    }
    matcher
}

let items = [1, 1, 1, 2];
let mut starts = Vec::new();
for (start, run) in items.windows(new_matcher().pattern_count()).enumerate() {
    if !new_matcher().process_items(run.to_vec())?.is_empty() {
        starts.push(start);
    }
}
assert_eq!(starts, vec![1]);
# Ok::<(), scrolling_window_pattern_matcher::MatcherError>(())
```

## License

Licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your
option.
