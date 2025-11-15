//! Hook system for executing custom commands on Codex events.
//!
//! Supports both blocking and non-blocking hooks:
//! - Blocking hooks: Wait for the command to complete before proceeding
//! - Non-blocking hooks: Fire-and-forget, don't wait for completion

use serde::{Deserialize, Serialize};
use std::process::Command;
use tracing::{error, warn};

/// Configuration for event hooks that can be triggered during Codex operation.
#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize)]
pub struct EventHooks {
    /// Hook triggered when approval/permission is required (blocking).
    /// The command will be executed and Codex will wait for it to complete.
    /// This is useful for playing sounds or showing notifications that need
    /// to complete before the user interacts with the approval prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_approval_required: Option<Vec<String>>,

    /// Hook triggered when an agent turn completes (non-blocking).
    /// The command is spawned and Codex continues without waiting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_task_complete: Option<Vec<String>>,
}

/// Represents a notification payload that can be passed to hooks.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum HookNotification {
    /// Approval is required for a command execution.
    #[serde(rename_all = "kebab-case")]
    ApprovalRequired {
        thread_id: String,
        call_id: String,
        cwd: String,
        command: Option<Vec<String>>,
        reason: Option<String>,
    },
    /// An agent turn has completed.
    #[serde(rename_all = "kebab-case")]
    TaskComplete {
        thread_id: String,
        turn_id: String,
        cwd: String,
        input_messages: Vec<String>,
        last_assistant_message: Option<String>,
    },
}

/// Executes hooks based on event type.
#[derive(Debug, Default)]
pub struct HookExecutor {
    config: EventHooks,
}

impl HookExecutor {
    pub fn new(config: EventHooks) -> Self {
        Self { config }
    }

    /// Execute a blocking hook (waits for completion).
    pub fn execute_blocking(&self, notification: &HookNotification) {
        let hook_command = match notification {
            HookNotification::ApprovalRequired { .. } => self.config.on_approval_required.as_ref(),
            HookNotification::TaskComplete { .. } => {
                // Task complete hooks are non-blocking, don't execute here
                return;
            }
        };

        if let Some(command) = hook_command {
            if !command.is_empty() {
                self.run_blocking(command, notification);
            }
        }
    }

    /// Execute a non-blocking hook (fire-and-forget).
    pub fn execute_non_blocking(&self, notification: &HookNotification) {
        let hook_command = match notification {
            HookNotification::TaskComplete { .. } => self.config.on_task_complete.as_ref(),
            HookNotification::ApprovalRequired { .. } => {
                // Approval hooks are blocking, don't execute here
                return;
            }
        };

        if let Some(command) = hook_command {
            if !command.is_empty() {
                self.run_non_blocking(command, notification);
            }
        }
    }

    fn run_blocking(&self, command: &[String], notification: &HookNotification) {
        let Ok(json) = serde_json::to_string(&notification) else {
            error!("failed to serialize hook notification payload");
            return;
        };

        let mut cmd = Command::new(&command[0]);
        if command.len() > 1 {
            cmd.args(&command[1..]);
        }
        cmd.arg(json);

        match cmd.output() {
            Ok(output) => {
                if !output.status.success() {
                    warn!(
                        "blocking hook '{}' exited with status: {}",
                        command[0], output.status
                    );
                }
            }
            Err(e) => {
                warn!("failed to execute blocking hook '{}': {}", command[0], e);
            }
        }
    }

    fn run_non_blocking(&self, command: &[String], notification: &HookNotification) {
        let Ok(json) = serde_json::to_string(&notification) else {
            error!("failed to serialize hook notification payload");
            return;
        };

        let mut cmd = Command::new(&command[0]);
        if command.len() > 1 {
            cmd.args(&command[1..]);
        }
        cmd.arg(json);

        // Fire-and-forget – we do not wait for completion.
        if let Err(e) = cmd.spawn() {
            warn!("failed to spawn non-blocking hook '{}': {}", command[0], e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approval_notification_serialization() {
        let notification = HookNotification::ApprovalRequired {
            thread_id: "thread-123".to_string(),
            call_id: "call-456".to_string(),
            cwd: "/home/user/project".to_string(),
            command: Some(vec!["ls".to_string(), "-la".to_string()]),
            reason: Some("List files".to_string()),
        };

        let json = serde_json::to_string(&notification).unwrap();
        assert!(json.contains(r#""type":"approval-required"#));
        assert!(json.contains(r#""thread-id":"thread-123"#));
        assert!(json.contains(r#""call-id":"call-456"#));
    }

    #[test]
    fn test_task_complete_notification_serialization() {
        let notification = HookNotification::TaskComplete {
            thread_id: "thread-123".to_string(),
            turn_id: "turn-456".to_string(),
            cwd: "/home/user/project".to_string(),
            input_messages: vec!["Do something".to_string()],
            last_assistant_message: Some("Done!".to_string()),
        };

        let json = serde_json::to_string(&notification).unwrap();
        assert!(json.contains(r#""type":"task-complete"#));
        assert!(json.contains(r#""turn-id":"turn-456"#));
    }

    #[test]
    fn test_hook_executor_creation() {
        let config = EventHooks {
            on_approval_required: Some(vec!["echo".to_string(), "approval".to_string()]),
            on_task_complete: Some(vec!["echo".to_string(), "complete".to_string()]),
        };

        let executor = HookExecutor::new(config.clone());
        assert_eq!(executor.config, config);
    }
}
