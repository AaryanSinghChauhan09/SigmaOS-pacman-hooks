//! `.hook` file parsing — pacman hook INI format.
//!
//! Format:
//! ```ini
//! [Trigger]
//! Operation = PreTransaction
//! Type = Target
//! Target = usr/share/libalpm/hooks/
//!
//! [Action]
//! Description = Doing something
//! When = PreTransaction
//! Exec = /path/to/script $1
//! Depends = other-hook
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::HookError;
use crate::hook::{Hook, HookAction, HookTrigger, Operation, TriggerType};

/// Parse a single `.hook` file.
pub fn parse_hook_file(path: &Path) -> Result<Hook, HookError> {
    let text = std::fs::read_to_string(path)?;
    parse_hook_text(
        &text,
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .as_ref(),
    )
}

/// Parse hook file contents.
pub fn parse_hook_text(text: &str, name: &str) -> Result<Hook, HookError> {
    let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current = Some(line[1..line.len() - 1].to_string());
            continue;
        }
        if let Some(sec) = &current {
            if let Some((k, v)) = line.split_once('=') {
                sections
                    .entry(sec.clone())
                    .or_default()
                    .insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    let trigger_sec = sections
        .get("Trigger")
        .ok_or_else(|| HookError::InvalidHook(format!("{name}: missing [Trigger]")))?;
    let action_sec = sections
        .get("Action")
        .ok_or_else(|| HookError::InvalidHook(format!("{name}: missing [Action]")))?;

    // Operations can be comma-separated or repeated.
    let ops_str = trigger_sec.get("Operation").cloned().unwrap_or_default();
    let mut operations = Vec::new();
    for part in ops_str.split(',') {
        let p = part.trim();
        if let Some(op) = Operation::parse(p) {
            operations.push(op);
        }
    }
    if operations.is_empty() {
        return Err(HookError::InvalidHook(format!(
            "{name}: no valid Operation"
        )));
    }
    let trigger_type = match trigger_sec.get("Type").map(|s| s.as_str()) {
        Some("Target") => TriggerType::Target,
        _ => TriggerType::Any,
    };
    let trigger = HookTrigger {
        operations,
        trigger_type,
        target: trigger_sec.get("Target").cloned(),
    };
    let when = action_sec.get("When").and_then(|w| Operation::parse(w));
    let exec = action_sec
        .get("Exec")
        .map(|e| e.split_whitespace().map(|s| s.to_string()).collect())
        .unwrap_or_default();
    let depends = action_sec
        .get("Depends")
        .map(|d| {
            d.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let action = HookAction {
        description: action_sec.get("Description").cloned().unwrap_or_default(),
        when,
        exec,
        depends,
    };
    Ok(Hook {
        name: name.to_string(),
        trigger,
        action,
    })
}

/// Scan a hooks directory for `*.hook` files.
pub fn scan_hooks_dir(dir: &Path) -> Result<Vec<Hook>, HookError> {
    let mut hooks = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().map(|e| e == "hook").unwrap_or(false) {
            hooks.push(parse_hook_file(&path)?);
        }
    }
    hooks.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(hooks)
}

/// A hooks directory handle (for scanning).
#[derive(Debug, Clone)]
pub struct HookDir {
    /// Directory path.
    pub path: PathBuf,
}

impl HookDir {
    /// New hook dir.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
    /// Scan for hooks.
    pub fn scan(&self) -> Result<Vec<Hook>, HookError> {
        scan_hooks_dir(&self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hook() {
        let text = "[Trigger]\nOperation = PreTransaction\nType = Target\nTarget = usr/share/libalpm/hooks/\n\n[Action]\nDescription = Test hook\nWhen = PreTransaction\nExec = /usr/bin/test $1\n";
        let h = parse_hook_text(text, "test.hook").unwrap();
        assert_eq!(h.trigger.operations, vec![Operation::PreTransaction]);
        assert_eq!(
            h.action.exec,
            vec!["/usr/bin/test".to_string(), "$1".to_string()]
        );
        assert_eq!(h.action.description, "Test hook");
    }

    #[test]
    fn test_missing_sections_fail() {
        assert!(parse_hook_text("[Trigger]\nOperation = PreTransaction\n", "x.hook").is_err());
    }
}
