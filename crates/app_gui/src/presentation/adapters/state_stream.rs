use std::sync::{Mutex, MutexGuard, PoisonError};

/// The state a presenter shows now, sent to every subscriber each time it changes.
pub struct StateStream<State> {
    shown: Mutex<Shown<State>>,
}

impl<State: Clone> StateStream<State> {
    pub fn starting_with(state: State) -> Self {
        Self {
            shown: Mutex::new(Shown {
                state,
                subscribers: Vec::new(),
            }),
        }
    }

    pub fn current(&self) -> State {
        self.shown().state.clone()
    }

    /// The subscriber answers whether it is still there. Once it is not, it gets no more states.
    pub fn subscribe(&self, subscriber: impl Fn(State) -> bool + Send + 'static) {
        let mut shown = self.shown();

        if subscriber(shown.state.clone()) {
            shown.subscribers.push(Box::new(subscriber));
        }
    }

    // Subscribers are called under the lock, so they all see the states in the same order.
    pub fn emit(&self, state: State) {
        let mut shown = self.shown();

        shown
            .subscribers
            .retain(|subscriber| subscriber(state.clone()));
        shown.state = state;
    }

    fn shown(&self) -> MutexGuard<'_, Shown<State>> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Shown<State> {
    state: State,
    subscribers: Vec<Subscriber<State>>,
}

type Subscriber<State> = Box<dyn Fn(State) -> bool + Send>;
