//! SigmaOS-pacman-hooks component.
//!
//! Rust implementation of `archlinux/pacman` hook subsystem (the
//! pacman-contrib/pacman `.hook` files under `/etc/pacman.d/hooks/`).
//!
//! This port implements the real hook model: `.hook` INI parsing
//! ([Trigger] Operation/Type/Target, [Action] Description/When/Exec),
//! trigger event matching against transactions, and ordered execution
//! planning — the logic pacman's hook runner implements.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod error;
pub mod hook;
pub mod parse;
pub mod trigger;

pub use error::HookError;
pub use hook::{Hook, HookAction, HookTrigger, Operation};
pub use parse::{parse_hook_file, parse_hook_text, scan_hooks_dir, HookDir};
pub use trigger::{matches_trigger, plan_execution, TransactionEvent};
