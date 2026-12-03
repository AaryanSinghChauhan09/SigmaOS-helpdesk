// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-helpdesk: arch helpdesk component model.
//!
//! Real implementation: helpdesks, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Helpdesk {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub subject: String,
    pub detail: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchHelpdeskError {
    EmptyHelpdeskName,
    DuplicateHelpdesk(String),
    EmptyEventSubject,
}

impl fmt::Display for ArchHelpdeskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHelpdeskName => write!(f, "helpdesk name must not be empty"),
            Self::DuplicateHelpdesk(id) => write!(f, "duplicate helpdesk {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
        }
    }
}

impl std::error::Error for ArchHelpdeskError {}

pub struct ArchHelpdesk {
    pub name: String,
    helpdesks: BTreeMap<String, Helpdesk>,
    events: BTreeMap<String, Event>,
}

impl ArchHelpdesk {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            helpdesks: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_helpdesk(&mut self, item: Helpdesk) -> Result<(), ArchHelpdeskError> {
        if item.name.trim().is_empty() {
            return Err(ArchHelpdeskError::EmptyHelpdeskName);
        }
        let id = item.id.clone();
        if self.helpdesks.contains_key(&id) {
            return Err(ArchHelpdeskError::DuplicateHelpdesk(id.clone()));
        }
        self.helpdesks.insert(id, item);
        Ok(())
    }

    pub fn helpdesk_count(&self) -> usize {
        self.helpdesks.len()
    }

    pub fn get_helpdesk(&self, id: &str) -> Option<&Helpdesk> {
        self.helpdesks.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), ArchHelpdeskError> {
        if event.subject.trim().is_empty() {
            return Err(ArchHelpdeskError::EmptyEventSubject);
        }
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn get_event(&self, id: &str) -> Option<&Event> {
        self.events.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_helpdesk(id: &str, name: &str) -> Helpdesk {
        Helpdesk {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = ArchHelpdesk::new("ArchHelpdesk");
        assert_eq!(m.name, "ArchHelpdesk");
        assert_eq!(m.helpdesk_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_helpdesk() {
        let mut m = ArchHelpdesk::new("ArchHelpdesk");
        m.add_helpdesk(sample_helpdesk("a1", "Alpha")).unwrap();
        assert_eq!(m.helpdesk_count(), 1);
        assert!(m.get_helpdesk("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = ArchHelpdesk::new("ArchHelpdesk");
        assert!(m.add_helpdesk(sample_helpdesk("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = ArchHelpdesk::new("ArchHelpdesk");
        m.add_helpdesk(sample_helpdesk("x", "One")).unwrap();
        assert!(m.add_helpdesk(sample_helpdesk("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = ArchHelpdesk::new("ArchHelpdesk");
        let bad = Event { id: "e1".into(), subject: "".into(), detail: String::new(), timestamp: 0 };
        assert!(m.add_event(bad).is_err());
        let good = Event { id: "e1".into(), subject: "boot".into(), detail: String::new(), timestamp: 1 };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}
