// SPDX-License-Identifier: Apache-2.0
//! SigmaOS-pacman-hooks: pacman hooks component model.
//!
//! Real implementation: hookss, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hooks {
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
pub enum PacmanHooksError {
    EmptyHooksName,
    DuplicateHooks(String),
    EmptyEventSubject,
}

impl fmt::Display for PacmanHooksError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHooksName => write!(f, "hooks name must not be empty"),
            Self::DuplicateHooks(id) => write!(f, "duplicate hooks {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
        }
    }
}

impl std::error::Error for PacmanHooksError {}

pub struct PacmanHooks {
    pub name: String,
    hookss: BTreeMap<String, Hooks>,
    events: BTreeMap<String, Event>,
}

impl PacmanHooks {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            hookss: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_hooks(&mut self, item: Hooks) -> Result<(), PacmanHooksError> {
        if item.name.trim().is_empty() {
            return Err(PacmanHooksError::EmptyHooksName);
        }
        let id = item.id.clone();
        if self.hookss.contains_key(&id) {
            return Err(PacmanHooksError::DuplicateHooks(id.clone()));
        }
        self.hookss.insert(id, item);
        Ok(())
    }

    pub fn hooks_count(&self) -> usize {
        self.hookss.len()
    }

    pub fn get_hooks(&self, id: &str) -> Option<&Hooks> {
        self.hookss.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), PacmanHooksError> {
        if event.subject.trim().is_empty() {
            return Err(PacmanHooksError::EmptyEventSubject);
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

    fn sample_hooks(id: &str, name: &str) -> Hooks {
        Hooks {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = PacmanHooks::new("PacmanHooks");
        assert_eq!(m.name, "PacmanHooks");
        assert_eq!(m.hooks_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_hooks() {
        let mut m = PacmanHooks::new("PacmanHooks");
        m.add_hooks(sample_hooks("a1", "Alpha")).unwrap();
        assert_eq!(m.hooks_count(), 1);
        assert!(m.get_hooks("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = PacmanHooks::new("PacmanHooks");
        assert!(m.add_hooks(sample_hooks("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = PacmanHooks::new("PacmanHooks");
        m.add_hooks(sample_hooks("x", "One")).unwrap();
        assert!(m.add_hooks(sample_hooks("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = PacmanHooks::new("PacmanHooks");
        let bad = Event { id: "e1".into(), subject: "".into(), detail: String::new(), timestamp: 0 };
        assert!(m.add_event(bad).is_err());
        let good = Event { id: "e1".into(), subject: "boot".into(), detail: String::new(), timestamp: 1 };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}
