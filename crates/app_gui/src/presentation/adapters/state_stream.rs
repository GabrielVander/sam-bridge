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

    /// Looks at the state without copying it.
    pub fn shows(&self, check: impl FnOnce(&State) -> bool) -> bool {
        check(&self.shown().state)
    }

    /// The subscriber answers whether it is still there. Once it is not, it gets no more states.
    pub fn subscribe(&self, subscriber: impl Fn(State) -> bool + Send + 'static) {
        let mut shown = self.shown();

        if subscriber(shown.state.clone()) {
            shown.subscribers.push(Box::new(subscriber));
        }
    }

    pub fn emit(&self, state: State) {
        self.shown().change_to(state);
    }

    /// Answers whether the state was emitted. Nothing can change it between the check and that.
    pub fn emit_if(&self, allowed: impl FnOnce(&State) -> bool, state: State) -> bool {
        let mut shown = self.shown();

        let emits: bool = allowed(&shown.state);
        if emits {
            shown.change_to(state);
        }
        emits
    }

    fn shown(&self) -> MutexGuard<'_, Shown<State>> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Shown<State> {
    state: State,
    subscribers: Vec<Subscriber<State>>,
}

impl<State: Clone> Shown<State> {
    // Subscribers are called under the stream's lock, so all see the states in the same order.
    fn change_to(&mut self, state: State) {
        self.subscribers
            .retain(|subscriber| subscriber(state.clone()));
        self.state = state;
    }
}

type Subscriber<State> = Box<dyn Fn(State) -> bool + Send>;
