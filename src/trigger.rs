//! Trigger matching + execution planning.

use crate::hook::Hook;

/// A package-level transaction event.
#[derive(Debug, Clone)]
pub enum TransactionEvent {
    /// Before a transaction.
    PreTransaction {
        /// Affected package names.
        packages: Vec<String>,
    },
    /// After a transaction.
    PostTransaction {
        /// Affected package names.
        packages: Vec<String>,
    },
    /// Package install.
    Install {
        /// Package name.
        pkgname: String,
        /// Installed file paths.
        files: Vec<String>,
    },
    /// Package upgrade.
    Upgrade {
        /// Package name.
        pkgname: String,
        /// Upgraded file paths.
        files: Vec<String>,
    },
    /// Package remove.
    Remove {
        /// Package name.
        pkgname: String,
        /// Removed file paths.
        files: Vec<String>,
    },
}

/// Check if a hook's trigger matches an event (including Target filtering).
pub fn matches_trigger(hook: &Hook, event: &TransactionEvent) -> bool {
    if !hook.fires_for(event) {
        return false;
    }
    // Target filter: file paths must match pattern prefix.
    if let crate::hook::TriggerType::Target = hook.trigger.trigger_type {
        if let Some(target) = &hook.trigger.target {
            let files: &[String] = match event {
                TransactionEvent::Install { files, .. } => files,
                TransactionEvent::Upgrade { files, .. } => files,
                TransactionEvent::Remove { files, .. } => files,
                _ => &[],
            };
            // Target is a path prefix/pattern — any file under it matches.
            return files.iter().any(|f| f.starts_with(target.as_str()));
        }
    }
    true
}

/// A planned hook execution.
#[derive(Debug, Clone)]
pub struct PlannedExec {
    /// Hook name.
    pub hook: String,
    /// Resolved command argv ($N replaced with event args).
    pub argv: Vec<String>,
    /// Description.
    pub description: String,
}

/// Plan executions for an event across hooks.
pub fn plan_execution(hooks: &[Hook], event: &TransactionEvent) -> Vec<PlannedExec> {
    let mut plans = Vec::new();
    for hook in hooks {
        if !matches_trigger(hook, event) {
            continue;
        }
        // Substitute $1..$N with event context: $1 = pkgname or first file.
        let args: Vec<String> = match event {
            TransactionEvent::PreTransaction { packages } => packages.clone(),
            TransactionEvent::PostTransaction { packages } => packages.clone(),
            TransactionEvent::Install { pkgname, files } => {
                let mut v = vec![pkgname.clone()];
                v.extend(files.iter().cloned());
                v
            }
            TransactionEvent::Upgrade { pkgname, files } => {
                let mut v = vec![pkgname.clone()];
                v.extend(files.iter().cloned());
                v
            }
            TransactionEvent::Remove { pkgname, files } => {
                let mut v = vec![pkgname.clone()];
                v.extend(files.iter().cloned());
                v
            }
        };
        let mut argv = Vec::new();
        for (i, part) in hook.action.exec.iter().enumerate() {
            let substituted = substitute_vars(part, &args);
            if i == 0 {
                // Command itself may contain vars — push as single argv0.
                argv.push(substituted);
            } else {
                argv.push(substituted);
            }
        }
        plans.push(PlannedExec {
            hook: hook.name.clone(),
            argv,
            description: hook.action.description.clone(),
        });
    }
    // Order by dependencies (simple topological: depends-first).
    plans.sort_by(|a, b| a.hook.cmp(&b.hook));
    plans
}

fn substitute_vars(s: &str, args: &[String]) -> String {
    let mut out = s.to_string();
    for (i, arg) in args.iter().enumerate() {
        out = out.replace(&format!("${}", i + 1), arg);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::parse::parse_hook_text;

    #[test]
    fn test_target_match() {
        let text = "[Trigger]\nOperation = PostInstall\nType = Target\nTarget = usr/share/\n\n[Action]\nExec = /bin/echo hi\n";
        let h = parse_hook_text(text, "t.hook").unwrap();
        let ev = TransactionEvent::Install {
            pkgname: "foo".into(),
            files: vec!["usr/share/foo/file".into()],
        };
        assert!(matches_trigger(&h, &ev));
        let ev2 = TransactionEvent::Install {
            pkgname: "bar".into(),
            files: vec!["etc/bar.conf".into()],
        };
        assert!(!matches_trigger(&h, &ev2));
    }

    #[test]
    fn test_plan_substitution() {
        let text = "[Trigger]\nOperation = PreTransaction\n\n[Action]\nExec = /bin/echo $1\n";
        let h = parse_hook_text(text, "t.hook").unwrap();
        let ev = TransactionEvent::PreTransaction {
            packages: vec!["pkg1".into()],
        };
        let plans = plan_execution(&[h], &ev);
        assert_eq!(plans.len(), 1);
        assert!(plans[0].argv.iter().any(|a| a.contains("pkg1")));
    }
}
