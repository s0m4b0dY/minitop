use std::{
    collections::{BTreeMap, HashMap}, sync::{Condvar, Mutex}, time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId(u64);

pub struct SharedScheduler<E> {
    scheduler: Mutex<Scheduler<E>>,
    wakeup: Condvar,
}

impl<E> Default for SharedScheduler<E> {
    fn default() -> Self {
        Self { scheduler: Default::default(), wakeup: Default::default() }
    }
}

impl<E> SharedScheduler<E> {
    pub fn post(&self, event: E) -> EventId {
        self.schedule_at(Instant::now(), event)
    }

    pub fn schedule_at(&self, deadline: Instant, event: E) -> EventId {
        let id = self.scheduler
            .lock()
            .unwrap()
            .schedule_at(deadline, event);

        self.wakeup.notify_one();

        id
    }

    pub fn schedule_after(&self, delay: Duration, event: E) -> EventId {
        self.schedule_at(Instant::now() + delay, event)
    }

    pub fn cancel(&self, id: EventId) -> Option<E> {
        let event = self.scheduler.lock().unwrap().cancel(id);

        if event.is_some() {
            self.wakeup.notify_one();
        }

        event
    }

    pub fn reschedule(&self, id: EventId, deadline: Instant) -> bool {
        let result = self.scheduler
            .lock()
            .unwrap()
            .reschedule(id, deadline);

        if result {
            self.wakeup.notify_one();
        }

        result
    }

    pub fn next_event(&self) -> E {
        let mut scheduler = self.scheduler.lock().unwrap();

        loop {
            let now = Instant::now();

            if let Some(event) = scheduler.pop_due(now) {
                return event;
            }

            scheduler = match scheduler.next_deadline() {
                Some(deadline) => {
                    let timeout = deadline.saturating_duration_since(now);

                    self.wakeup
                        .wait_timeout(scheduler, timeout)
                        .unwrap()
                        .0
                }

                None => self.wakeup.wait(scheduler).unwrap(),
            };
        }
    }

    pub fn len(&self) -> usize {
        self.scheduler.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.scheduler.lock().unwrap().is_empty()
    }
}

