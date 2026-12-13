use std::{
    collections::{BTreeMap, HashMap},
    time::Instant,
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
            next_id: 0,
        }
    }
}

impl<E> Scheduler<E> {
    pub(super) fn allocate_id(&mut self) -> EventId {
        let id = EventId(self.next_id);
        self.next_id = self.next_id.checked_add(1).expect("Event ID exhausted");
        id
    }

    pub(super) fn insert_with_id(&mut self, id: EventId, deadline: Instant, event: E) {
        assert!(!self.deadlines.contains_key(&id), "Duplicate event ID");
        self.scheduled.insert((deadline, id), event);
        self.deadlines.insert(id, deadline);
    }

    pub fn schedule_at(&mut self, deadline: Instant, event: E) -> EventId {
        let id = self.allocate_id();
        self.insert_with_id(id, deadline, event);
        id
    }

    pub fn cancel(&mut self, id: EventId) -> Option<E> {
        let deadline = *self.deadlines.get(&id)?;
        let event = self.scheduled.remove(&(deadline, id))
            .expect("Scheduler invariant violated: missing scheduled event");
        self.deadlines.remove(&id);
        Some(event)
    }

    pub fn reschedule(&mut self, id: EventId, deadline: Instant) -> bool {
        let Some(event) = self.cancel(id) else {
            return false;
        };
        self.insert_with_id(id, deadline, event);
        true
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.scheduled.first_key_value().map(|((deadline, _), _)| *deadline)
    }

    pub fn pop_due(&mut self, now: Instant) -> Option<(EventId, E)> {
        let entry = self.scheduled.first_entry()?;
        if entry.key().0 > now {
            return None;
        }
        let ((_, id), event) = entry.remove_entry();
        self.deadlines.remove(&id)
            .expect("Scheduler invariant violated: missing deadline entry");
        Some((id, event))
    }

    pub fn len(&self) -> usize {
        self.scheduled.len()
    }
}
