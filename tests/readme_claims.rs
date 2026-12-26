//! One named test for each behaviour the README states that no example or other test covers.

use scrolling_window_pattern_matcher::{
    ElementSettings, ExtractorAction, ExtractorError, Matcher, MatcherError, PatternElement,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn settings(extractor_id: Option<u32>, optional: bool) -> ElementSettings<()> {
    ElementSettings {
        extractor_id,
        optional,
        ..Default::default()
    }
}

fn one_two() -> Matcher<i32, ()> {
    Matcher::with_patterns(vec![PatternElement::exact(1), PatternElement::exact(2)], 10)
}

#[test]
fn mismatched_item_is_retried_once_as_a_new_start() {
    let mut matcher = one_two();
    assert_eq!(matcher.process_items(vec![1, 1, 2]).unwrap(), vec![2]);

    // Only the breaking item is retried, not earlier ones
    let mut matcher = Matcher::<i32, ()>::with_patterns(
        vec![
            PatternElement::exact(1),
            PatternElement::exact(1),
            PatternElement::exact(2),
        ],
        10,
    );
    assert!(matcher.process_items(vec![1, 1, 1, 2]).unwrap().is_empty());
}

#[test]
fn an_item_nothing_matches_leaves_an_optional_start_idle() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.add_pattern(PatternElement::exact_with_settings(1, settings(None, true)));
    matcher.add_pattern(PatternElement::exact(2));

    assert_eq!(matcher.process_item(9).unwrap(), None);
    assert!(!matcher.is_matching());
}

#[test]
fn process_items_stops_at_the_first_error() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.register_extractor(1, |_| {
        Err(ExtractorError::InvalidConfiguration("bad".into()))
    });
    matcher.add_pattern(PatternElement::exact_with_settings(
        5,
        settings(Some(1), false),
    ));

    let result = matcher.process_items(vec![5, 5]);
    assert!(matches!(result, Err(MatcherError::ExtractorFailed(_))));
    assert_eq!(matcher.total_processed(), 1);
}

#[test]
fn unregistered_extractor_id_is_ignored() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.add_pattern(PatternElement::exact_with_settings(
        5,
        settings(Some(9), false),
    ));
    assert_eq!(matcher.process_item(5).unwrap(), Some(5));
}

#[test]
fn extract_returns_before_later_elements_match() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.register_extractor(1, |_| Ok(ExtractorAction::Extract(100)));
    matcher.add_pattern(PatternElement::exact_with_settings(
        1,
        settings(Some(1), false),
    ));
    matcher.add_pattern(PatternElement::exact(2));

    assert_eq!(matcher.process_item(1).unwrap(), Some(100));
    assert_eq!(matcher.current_position(), 0);
}

#[test]
fn match_state_reports_item_position_and_count() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.register_extractor(1, move |state| {
        log.borrow_mut()
            .push((state.current_item, state.position, state.total_processed));
        Ok(ExtractorAction::Continue)
    });
    matcher.add_pattern(PatternElement::exact(1));
    matcher.add_pattern(PatternElement::exact_with_settings(2, settings(None, true)));
    matcher.add_pattern(PatternElement::exact_with_settings(
        3,
        settings(Some(1), false),
    ));

    matcher.process_items(vec![1, 3]).unwrap();
    assert_eq!(*seen.borrow(), vec![(3, 1, 2)]);
}

#[test]
fn reset_keeps_patterns_extractors_and_context() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.register_extractor(1, |_| Ok(ExtractorAction::Extract(7)));
    matcher.add_pattern(PatternElement::exact_with_settings(
        5,
        settings(Some(1), false),
    ));
    matcher.set_context(());
    matcher.reset();

    assert_eq!(matcher.pattern_count(), 1);
    assert_eq!(matcher.context(), Some(&()));
    assert_eq!(matcher.process_item(5).unwrap(), Some(7));
}

#[test]
fn window_size_does_not_limit_a_match() {
    let mut matcher = one_two();
    matcher.set_window_size(0);
    assert_eq!(matcher.process_items(vec![1, 2]).unwrap(), vec![2]);
}

#[test]
fn retries_and_timeout_are_not_used() {
    let unused = ElementSettings::<()> {
        max_retries: 5,
        timeout_ms: Some(0),
        ..Default::default()
    };
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.add_pattern(PatternElement::exact_with_settings(1, unused));

    assert_eq!(matcher.process_item(2).unwrap(), None);
    assert_eq!(matcher.process_item(1).unwrap(), Some(1));
}

#[test]
fn optional_tail_match_is_returned_late_and_by_finish() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.add_pattern(PatternElement::exact(1));
    matcher.add_pattern(PatternElement::exact_with_settings(2, settings(None, true)));

    assert_eq!(matcher.process_item(1).unwrap(), None);
    assert_eq!(matcher.process_item(5).unwrap(), Some(1));
    assert_eq!(matcher.process_items(vec![1, 2]).unwrap(), vec![2]);
    assert_eq!(matcher.finish(), None);

    // The item that ends the match also starts the next one
    assert_eq!(matcher.process_items(vec![1, 1]).unwrap(), vec![1]);
    assert_eq!(matcher.finish(), Some(1));
    assert_eq!(matcher.finish(), None);
    assert!(!matcher.is_matching());

    assert_eq!(matcher.process_item(1).unwrap(), None);
    matcher.reset();
    assert_eq!(matcher.finish(), None);

    // Adding a required element withdraws the waiting match
    assert_eq!(matcher.process_item(1).unwrap(), None);
    matcher.add_pattern(PatternElement::exact(3));
    assert_eq!(matcher.process_item(5).unwrap(), None);
    assert_eq!(matcher.finish(), None);
}

#[test]
fn a_second_result_from_one_item_is_queued() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.register_extractor(1, |state| {
        Ok(if state.total_processed == 1 {
            ExtractorAction::Continue
        } else {
            assert_eq!(state.position, 0);
            ExtractorAction::Extract(99)
        })
    });
    matcher.add_pattern(PatternElement::exact_with_settings(
        1,
        settings(Some(1), false),
    ));
    matcher.add_pattern(PatternElement::exact_with_settings(2, settings(None, true)));

    assert_eq!(matcher.process_items(vec![1, 1]).unwrap(), vec![1, 99]);

    matcher.reset();
    assert_eq!(matcher.process_item(1).unwrap(), None);
    assert_eq!(matcher.process_item(1).unwrap(), Some(1));
    assert_eq!(matcher.finish(), Some(99));

    matcher.reset();
    assert_eq!(matcher.process_item(1).unwrap(), None);
    assert_eq!(matcher.process_item(1).unwrap(), Some(1));
    matcher.reset();
    assert_eq!(matcher.finish(), None);
}

#[test]
fn a_cloned_predicate_calls_the_same_function() {
    let element = PatternElement::<i32, ()>::predicate(|x| *x > 0);
    let clone = element.clone();
    drop(element);
    assert!(clone.matches(&1).unwrap());
    assert!(!clone.matches(&-1).unwrap());
}

#[test]
fn errors_elements_and_matcher_have_readable_output() {
    let error = MatcherError::ExtractorFailed(ExtractorError::ProcessingFailed("x".into()));
    assert_eq!(error.to_string(), "Extractor failed: Processing failed: x");

    let element = PatternElement::<i32, ()>::range(1, 2);
    assert_eq!(element.to_string(), "Range(1..2)");
    assert!(format!("{element:?}").starts_with("Range { min: 1, max: 2"));

    assert!(format!("{:?}", one_two()).starts_with("Matcher { pattern_count: 2"));
}

#[test]
fn continue_on_the_last_element_returns_the_item() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.register_extractor(1, |_| Ok(ExtractorAction::Continue));
    matcher.add_pattern(PatternElement::exact_with_settings(
        5,
        settings(Some(1), false),
    ));
    assert_eq!(matcher.process_item(5).unwrap(), Some(5));
}

#[test]
fn restart_discards_the_partial_match() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.register_extractor(1, |_| Ok(ExtractorAction::Restart));
    matcher.add_pattern(PatternElement::exact(1));
    matcher.add_pattern(PatternElement::exact_with_settings(
        2,
        settings(Some(1), false),
    ));
    matcher.add_pattern(PatternElement::exact(3));

    assert_eq!(matcher.process_item(1).unwrap(), None);
    assert_eq!(matcher.current_position(), 1);
    assert_eq!(matcher.process_item(2).unwrap(), None);
    assert_eq!(matcher.current_position(), 0);
    assert_eq!(matcher.process_item(3).unwrap(), None);
}

#[test]
fn element_context_is_not_used() {
    let with_context = ElementSettings::<u8> {
        context: Some(7),
        ..Default::default()
    };
    let mut matcher = Matcher::<i32, u8>::new(10);
    matcher.add_pattern(PatternElement::exact_with_settings(1, with_context));
    assert_eq!(matcher.process_item(1).unwrap(), Some(1));
}

#[test]
fn an_item_that_does_not_match_at_the_start_is_tested_once() {
    let calls = Rc::new(Cell::new(0));
    let counter = Rc::clone(&calls);
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.add_pattern(PatternElement::predicate(move |_| {
        counter.set(counter.get() + 1);
        false
    }));
    assert_eq!(matcher.process_item(1).unwrap(), None);
    assert_eq!(calls.get(), 1);
}

#[test]
fn restart_on_an_optional_tail_keeps_the_waiting_match() {
    let mut matcher = Matcher::<i32, ()>::new(10);
    matcher.register_extractor(1, |_| Ok(ExtractorAction::Restart));
    matcher.add_pattern(PatternElement::exact(1));
    matcher.add_pattern(PatternElement::exact_with_settings(
        2,
        settings(Some(1), true),
    ));

    assert_eq!(matcher.process_item(1).unwrap(), None);
    assert_eq!(matcher.process_item(2).unwrap(), Some(1));
    assert_eq!(matcher.current_position(), 0);
    assert_eq!(matcher.finish(), None);
}
