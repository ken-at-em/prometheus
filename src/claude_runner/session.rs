use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use super::config::ClaudeConfig;
use super::stream::{parse_stream_json, LineSink};

/// A multi-turn Claude CLI session.
///
/// Tracks whether a conversation has been started so subsequent calls
/// use `--continue` to maintain context.
pub struct ClaudeSession {
    config: ClaudeConfig,
    conversation_started: bool,
}

impl ClaudeSession {
    pub fn new(config: ClaudeConfig) -> Self {
        Self {
            config,
            conversation_started: false,
        }
    }

    /// Send a prompt to Claude and stream the output into the sink.
    ///
    /// Returns `true` if the process exited successfully.
    /// Sets `conversation_started` on success so the next call uses `--continue`.
    pub async fn send<S: LineSink>(&mut self, prompt: &str, sink: &S) -> bool {
        let mut cmd = Command::new("claude");
        cmd.arg("-p")
            .arg(prompt)
            .arg("--output-format")
            .arg("stream-json")
            .arg("--verbose"); // required for stream-json

        if !self.config.allowed_tools.is_empty() {
            cmd.arg("--allowedTools")
                .arg(self.config.allowed_tools.join(","));
        }

        if let Some(ref system_prompt) = self.config.system_prompt {
            cmd.arg("--system-prompt").arg(system_prompt);
        }

        if self.conversation_started {
            cmd.arg("--continue");
        }

        cmd.stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .current_dir(&self.config.working_dir);

        match cmd.spawn() {
            Ok(mut child) => {
                let stdout = child.stdout.take();
                let stderr = child.stderr.take();

                let sink_out = sink.clone();
                let stdout_task = tokio::spawn(async move {
                    if let Some(stdout) = stdout {
                        let reader = BufReader::new(stdout);
                        let mut lines = reader.lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            for display_line in parse_stream_json(&line) {
                                sink_out.push_line(display_line);
                            }
                        }
                    }
                });

                let sink_err = sink.clone();
                let stderr_task = tokio::spawn(async move {
                    if let Some(stderr) = stderr {
                        let reader = BufReader::new(stderr);
                        let mut lines = reader.lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            if !line.trim().is_empty() {
                                for display_line in parse_stream_json(&line) {
                                    sink_err.push_line(display_line);
                                }
                            }
                        }
                    }
                });

                let _ = stdout_task.await;
                let _ = stderr_task.await;

                let status = child.wait().await;
                let success = status.as_ref().map_or(false, |s| s.success());

                if success {
                    self.conversation_started = true;
                }

                success
            }
            Err(e) => {
                sink.push_line(format!("Failed to launch Claude: {}", e));
                false
            }
        }
    }
}
