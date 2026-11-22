//! Hook model — triggers and actions.

/// Hook trigger operation (pacman hook `Operation=` values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Operation {
    /// Before transaction.
    PreTransaction,
    /// After transaction.
    PostTransaction,
    /// Before package upgrade.
    PreUpgrade,
    /// After package upgrade.
    PostUpgrade,
    /// Before package install.
    PreInstall,
    /// After package install.
    PostInstall,
    /// Before package remove.
    PreRemove,
    /// After package remove.
    PostRemove,
}

impl Operation {
    /// Parse from pacman hook file value.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "PreTransaction" => Some(Self::PreTransaction),
            "PostTransaction" => Some(Self::PostTransaction),
            "PreUpgrade" => Some(Self::PreUpgrade),
            "PostUpgrade" => Some(Self::PostUpgrade),
            "PreInstall" => Some(Self::PreInstall),
            "PostInstall" => Some(Self::PostInstall),
            "PreRemove" => Some(Self::PreRemove),
            "PostRemove" => Some(Self::PostRemove),
            _ => None,
        }
    }

    /// Whether this operation fires for a given package event.
    pub fn fires_for(&self, event: &crate::trigger::TransactionEvent) -> bool {
        use crate::trigger::TransactionEvent as E;
        match (self, event) {
            (Self::PreTransaction, E::PreTransaction { .. }) => true,
            (Self::PostTransaction, E::PostTransaction { .. }) => true,
            (Self::PreUpgrade, E::Upgrade { .. }) => true,
            (Self::PostUpgrade, E::Upgrade { .. }) => true,
            (Self::PreInstall, E::Install { .. }) => true,
            (Self::PostInstall, E::Install { .. }) => true,
            (Self::PreRemove, E::Remove { .. }) => true,
            (Self::PostRemove, E::Remove { .. }) => true,
            _ => false,
        }
    }
}

/// Trigger type (pacman `Type=`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerType {
    /// Any package.
    Any,
    /// Packages matching a target pattern.
    Target,
}

/// Hook trigger section.
#[derive(Debug, Clone)]
pub struct HookTrigger {
    /// Operation(s) this trigger fires on.
    pub operations: Vec<Operation>,
    /// Type (`Any` or `Target`).
    pub trigger_type: TriggerType,
    /// Target pattern (for Target type).
    pub target: Option<String>,
}

/// Hook action section.
#[derive(Debug, Clone)]
pub struct HookAction {
    /// Human description.
    pub description: String,
    /// When to run relative to trigger (`PreTransaction`, `PostTransaction`, etc.).
    pub when: Option<Operation>,
    /// Exec command template (with `$1`, `$2`... placeholders).
    pub exec: Vec<String>,
    /// Depends (other hook files required first).
    pub depends: Vec<String>,
}

/// A complete pacman hook.
#[derive(Debug, Clone)]
pub struct Hook {
    /// Hook file name.
    pub name: String,
    /// Trigger section.
    pub trigger: HookTrigger,
    /// Action section.
    pub action: HookAction,
}

impl Hook {
    /// Whether this hook fires for a transaction event.
    pub fn fires_for(&self, event: &crate::trigger::TransactionEvent) -> bool {
        self.trigger.operations.iter().any(|op| op.fires_for(event))
    }
}
