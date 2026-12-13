#![allow(clippy::unwrap_used)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};

use app_gui::presentation::adapters::state_stream::StateStream;
use pretty_assertions::assert_eq;

#[test]
fn a_new_subscriber_gets_the_current_state_and_then_each_change_in_order() {
    let states = StateStream::starting_with("first");
    states.emit("second");
    let (subscriber, received) = mpsc::channel();

    states.subscribe(move |state| subscriber.send(state).is_ok());
    states.emit("third");
    states.emit("fourth");

    assert_eq!(
        received.try_iter().collect::<Vec<_>>(),
        ["second", "third", "fourth"]
    );
}

#[test]
fn a_subscriber_that_has_gone_away_is_dropped_and_the_others_still_get_states() {
    let states = StateStream::starting_with("first");
    let (subscriber, received) = mpsc::channel();
    let sent_to_the_gone = Arc::new(AtomicUsize::new(0));
    let sent = sent_to_the_gone.clone();

    states.subscribe(move |_| {
        sent.fetch_add(1, Ordering::SeqCst);
        false
    });
    states.subscribe(move |state| subscriber.send(state).is_ok());
    states.emit("second");

    assert_eq!(sent_to_the_gone.load(Ordering::SeqCst), 1);
    assert_eq!(received.try_iter().collect::<Vec<_>>(), ["first", "second"]);
}
