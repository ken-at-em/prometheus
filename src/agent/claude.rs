use anyhow::Result;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::claude_runner::config::ClaudeConfig;
use crate::claude_runner::session::ClaudeSession;
use crate::claude_runner::stream::LineSink;

/// Output from a Claude Code agent run.
#[derive(Debug)]
pub struct AgentOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Simple LineSink that collects lines into a Vec.
#[derive(Clone)]
struct LineCollector {
    lines: Arc<Mutex<Vec<String>>>,
}

impl LineCollector {
    fn new() -> Self {
        Self {
            lines: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn join(&self, sep: &str) -> String {
        self.lines.lock().unwrap().join(sep)
    }
}

impl LineSink for LineCollector {
    fn push_line(&self, line: String) {
        self.lines.lock().unwrap().push(line);
    }
}

/// Spawn Claude Code as a subprocess with the given prompt.
pub async fn run_claude(
    prompt: &str,
    working_dir: &Path,
    allowed_tools: &[&str],
) -> Result<AgentOutput> {
    let config = ClaudeConfig::new(working_dir.to_path_buf())
        .allowed_tools(allowed_tools.iter().map(|s| s.to_string()).collect());

    let mut session = ClaudeSession::new(config);
    let collector = LineCollector::new();
    let success = session.send(prompt, &collector).await;

    Ok(AgentOutput {
        success,
        stdout: collector.join("\n"),
        stderr: String::new(),
    })
}

/// Default set of tools for agent work.
pub const DEFAULT_TOOLS: &[&str] = &["Edit", "Write", "Read", "Bash", "Glob", "Grep"];
