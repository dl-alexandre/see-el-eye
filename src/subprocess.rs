use anyhow::{Result, anyhow};
use std::process::{Command, Output};
use std::time::Duration;
use wait_timeout::ChildExt;

/// Execute a command with timeout support
pub struct SubprocessRunner {
    timeout: Duration,
}

impl SubprocessRunner {
    /// Create a new subprocess runner with the specified timeout
    pub fn new(timeout_secs: u64) -> Self {
        SubprocessRunner {
            timeout: Duration::from_secs(timeout_secs),
        }
    }

    /// Execute a command and return its output, respecting timeout
    pub fn execute(&self, command: &str, args: &[&str]) -> Result<Output> {
        self.execute_with_timeout(command, args, self.timeout.as_secs())
    }

    /// Execute a command with a specific timeout in seconds
    pub fn execute_with_timeout(
        &self,
        command: &str,
        args: &[&str],
        timeout_secs: u64,
    ) -> Result<Output> {
        let timeout = Duration::from_secs(timeout_secs);
        let mut child = Command::new(command)
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| anyhow!("Failed to spawn process '{}': {}", command, e))?;

        match child.wait_timeout(timeout) {
            Ok(Some(_status)) => {
                // Process exited within timeout, collect output
                let output = child
                    .wait_with_output()
                    .map_err(|e| anyhow!("Failed to get output from '{}': {}", command, e))?;
                Ok(output)
            }
            Ok(None) => {
                // Timeout occurred
                let _ = child.kill();
                Err(anyhow!(
                    "Command '{}' timed out after {}s",
                    command,
                    timeout_secs
                ))
            }
            Err(e) => Err(anyhow!("Error waiting for command '{}': {}", command, e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_successful_command_execution() {
        let runner = SubprocessRunner::new(5);
        let output = runner.execute("echo", &["hello"]).expect("Command failed");
        assert!(output.status.success());
    }

    #[test]
    fn test_command_with_multiple_args() {
        let runner = SubprocessRunner::new(5);
        let output = runner
            .execute("echo", &["hello", "world"])
            .expect("Command failed");
        assert!(output.status.success());
    }

    #[test]
    fn test_timeout_exceeded() {
        let runner = SubprocessRunner::new(1);
        let result = runner.execute("sleep", &["10"]);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("timed out"));
    }

    #[test]
    fn test_nonexistent_command() {
        let runner = SubprocessRunner::new(5);
        let result = runner.execute("nonexistent_command_xyz_123", &[]);
        assert!(result.is_err());
    }
}
