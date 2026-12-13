use std::{
    collections::VecDeque,
    sync::{Condvar, Mutex},
    time::{Duration, Instant},
};

use super::scheduler::{EventId, Scheduler};

struct State<E> {
    scheduled: Scheduler<E>,
    ready: VecDeque<(EventId, E)>,
    stopped: bool,
}

pub struct SharedScheduler<E> {
    state: Mutex<State<E>>,
    schedule_changed: Condvar,
    ready_available: Condvar,
}

impl<E> Default for SharedScheduler<E> {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                scheduled: Scheduler::default(),
                ready: VecDeque::new(),
                stopped: false,
            }),
            schedule_changed: Condvar::new(),
            ready_available: Condvar::new(),
        }
    }
}

impl<E> SharedScheduler<E> {
    /// Immediate events bypass the timer thread.
    /// None means the event loop has been stopped.
    pub fn post(&self, event: E) -> Option<EventId> {
        let mut state = self.state.lock().unwrap();
        if state.stopped {
            return None;
        }
        let id = state.scheduled.allocate_id();
        state.ready.push_back((id, event));
        drop(state);
        self.ready_available.notify_one();
        Some(id)
    }

    pub fn schedule_at(&self, deadline: Instant, event: E) -> Option<EventId> {
        let mut state = self.state.lock().unwrap();
        if state.stopped {
            return None;
        }
        let id = state.scheduled.schedule_at(deadline, event);
        drop(state);
        self.schedule_changed.notify_one();
        Some(id)
    }

    pub fn schedule_after(&self, delay: Duration, event: E) -> Option<EventId> {
        self.schedule_at(Instant::now() + delay, event)
    }

    /// Cancel from either queue, until the consumer takes the event.
    pub fn cancel(&self, id: EventId) -> Option<E> {
        let mut state = self.state.lock().unwrap();
        if state.stopped {
            return None;
        }
        if let Some(event) = state.scheduled.cancel(id) {
            drop(state);
            self.schedule_changed.notify_one();
            return Some(event);
        }
        let index = state.ready.iter().position(|(event_id, _)| *event_id == id)?;
        state.ready.remove(index).map(|(_, event)| event)
    }

    /// A ready event can be moved back to the scheduled queue with its ID intact.
    pub fn reschedule(&self, id: EventId, deadline: Instant) -> bool {
        let mut state = self.state.lock().unwrap();
        if state.stopped {
            return false;
        }
        if !state.scheduled.reschedule(id, deadline) {
            let Some(index) = state.ready.iter().position(|(event_id, _)| *event_id == id) else {
                return false;
            };
            let (_, event) = state.ready.remove(index).expect("Ready event disappeared");
            state.scheduled.insert_with_id(id, deadline, event);
        }
        drop(state);
        self.schedule_changed.notify_one();
        true
    }

    /// Only the application consumer calls this. No timed wait is needed here.
    pub fn next_event(&self) -> Option<E> {
        let mut state = self.state.lock().unwrap();
        loop {
            if state.stopped {
                return None;
            }
            if let Some((_, event)) = state.ready.pop_front() {
                return Some(event);
            }
            state = self.ready_available.wait(state).unwrap();
        }
    }

    /// Runs on the timer thread. It never executes application code.
    pub(super) fn timer_loop(&self) {
        let mut state = self.state.lock().unwrap();
        while !state.stopped {
            let now = Instant::now();
            let mut promoted = false;
            while let Some(event) = state.scheduled.pop_due(now) {
                state.ready.push_back(event);
                promoted = true;
            }
            if promoted {
                self.ready_available.notify_one();
            }
            state = match state.scheduled.next_deadline() {
                Some(deadline) => {
                    let timeout = deadline.saturating_duration_since(Instant::now());
                    self.schedule_changed.wait_timeout(state, timeout).unwrap().0
                }
                None => self.schedule_changed.wait(state).unwrap(),
            };
        }
    }

    /// Immediate shutdown: pending events are discarded, not executed.
    pub fn stop(&self) {
        let (scheduled, ready) = {
            let mut state = self.state.lock().unwrap();
            state.stopped = true;
            (std::mem::take(&mut state.scheduled), std::mem::take(&mut state.ready))
        };
        self.schedule_changed.notify_all();
        self.ready_available.notify_all();
        // Drop user payloads outside the lock.
        drop((scheduled, ready));
    }

    pub fn len(&self) -> usize {
        let state = self.state.lock().unwrap();
        state.scheduled.len() + state.ready.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
