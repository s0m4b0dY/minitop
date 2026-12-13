use std::{
    collections::{BTreeMap, HashMap},
    sync::{Condvar, Mutex},
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId(u64);

pub struct Scheduler<E> {
    scheduled: BTreeMap<(Instant, EventId), E>,
    deadlines: HashMap<EventId, Instant>,
    next_id: u64,
}

impl<E> Default for Scheduler<E> {
    fn default() -> Self {
        Self {
            scheduled: Default::default(),
            deadlines: Default::default(),
            next_id: Default::default(),
        }
    }
}

impl<E> Scheduler<E> {
    pub fn post(&mut self, event: E) -> EventId {
        self.schedule_at(Instant::now(), event)
    }

    fn allocate_id(&mut self) -> EventId {
        let ret = self.next_id;
        self.next_id = self.next_id.checked_add(1).expect("Event ID exhausted");

        EventId(ret)
    }

    pub fn schedule_at(&mut self, deadline: Instant, event: E) -> EventId {
        let event_id = self.allocate_id();
        self.scheduled.insert((deadline, event_id), event);
        self.deadlines.insert(event_id, deadline);

        event_id
    }

    pub fn schedule_after(&mut self, delay: Duration, event: E) -> EventId {
        self.schedule_at(Instant::now() + delay, event)
    }

    pub fn cancel(&mut self, id: EventId) -> Option<E> {
        let Some(event_deadline) = self.deadlines.get(&id) else {
            return None;
        };

        let key = (*event_deadline, id);
        let event = self
            .scheduled
            .remove(&key)
            .expect("Scheduler invariant violated: missing scheduled event");

        self.deadlines.remove(&id);

        Some(event)
    }

    pub fn reschedule(&mut self, id: EventId, new_deadline: Instant) -> bool {
        let Some(deadline) = self.deadlines.get_mut(&id) else {
            return false;
        };

        let previous_deadline = *deadline;

        let event = self
            .scheduled
            .remove(&(previous_deadline, id))
            .expect("Scheduler invariant violated: missing scheduled event");

        let None = self.scheduled.insert((new_deadline, id), event) else {
            panic!("Scheduler invariant violated: such event already exist in the scheduler");
        };

        *deadline = new_deadline;

        return true;
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.scheduled
            .first_key_value()
            .map(|((deadline, _), _)| *deadline)
    }

    pub fn pop_due(&mut self, now: Instant) -> Option<E> {
        let entry = self.scheduled.first_entry()?;

        // Use `<=` if events scheduled for exact `now` are considered due
        if entry.key().0 <= now {
            let ((_, id), event) = entry.remove_entry();
            self.deadlines
                .remove(&id)
                .expect("Scheduler invariant violated: missing deadline entry");
            Some(event)
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        self.scheduled.len()
    }

    pub fn is_empty(&self) -> bool {
        self.scheduled.is_empty()
    }
}
