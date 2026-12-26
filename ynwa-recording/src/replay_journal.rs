//! Filtered journal collection feeding the replay sampler without per-step allocations.

use std::cell::RefCell;
use std::rc::Rc;

use ynwa_core::game::Game;
use ynwa_core::journal::{JournalEntry, JournalEvent, JournalSink};

use crate::replay_sampler::ReplaySampler;

/// Collects only journal events needed for replay cues and drains them into a [`ReplaySampler`],
/// reusing its internal buffers across steps.
pub struct ReplayJournalRecorder {
    entries: Rc<RefCell<Vec<JournalEntry>>>,
    drain_buffer: Vec<JournalEntry>,
}

impl ReplayJournalRecorder {
    pub fn new() -> Self {
        Self {
            entries: Rc::new(RefCell::new(Vec::new())),
            drain_buffer: Vec::new(),
        }
    }

    /// Returns the journal sink to attach to the game.
    pub fn sink(&self) -> Box<dyn JournalSink> {
        Box::new(ReplayJournalSink {
            entries: Rc::clone(&self.entries),
        })
    }

    /// Drains all collected events into the sampler.
    pub fn drain_into(&mut self, game: &Game, sampler: &mut ReplaySampler) {
        {
            let mut entries = self.entries.borrow_mut();
            if entries.is_empty() {
                return;
            }
            self.drain_buffer.clear();
            self.drain_buffer.append(&mut entries);
        }
        sampler.record_journal_entries(game, &self.drain_buffer);
    }

    #[cfg(test)]
    pub(crate) fn pending_count(&self) -> usize {
        self.entries.borrow().len()
    }
}

impl Default for ReplayJournalRecorder {
    fn default() -> Self {
        Self::new()
    }
}

struct ReplayJournalSink {
    entries: Rc<RefCell<Vec<JournalEntry>>>,
}

impl JournalSink for ReplayJournalSink {
    fn push(&mut self, timestamp: f32, event: JournalEvent) {
        if matches!(
            &event,
            JournalEvent::DecisionAssigned { .. } | JournalEvent::PossessionContest { .. }
        ) {
            self.entries
                .borrow_mut()
                .push(JournalEntry { timestamp, event });
        }
    }
}
