use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::process::Command;

use crate::agent::prompt;
use crate::claude_runner::config::ClaudeConfig;
use crate::claude_runner::session::ClaudeSession;
use crate::claude_runner::stream::LineSink;
use crate::tree::node::{FeatureTree, NodeStatus, TreeNode};
use crate::tree::writer;

/// Status of a single build.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BuildStatus {
    Running,
    Passed,
    Failed,
}

/// A single build log entry.
struct BuildLog {
    feature_title: String,
    feature_path: PathBuf,
    lines: Vec<String>,
    status: BuildStatus,
    /// Set when the async task finishes so the main loop can pick it up.
    just_finished: bool,
}

/// Shared build history — holds all build logs for the session.
#[derive(Clone)]
pub struct BuildHistory {
    inner: Arc<Mutex<BuildHistoryInner>>,
}

struct BuildHistoryInner {
    logs: Vec<BuildLog>,
    /// Index of the currently viewed build log in the list.
    selected: usize,
    /// Index of the currently running build (if any).
    running_index: Option<usize>,
}

impl BuildHistory {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(BuildHistoryInner {
                logs: Vec::new(),
                selected: 0,
                running_index: None,
            })),
        }
    }

    /// Start a new build log entry. Returns false if a build is already running.
    fn start_new(&self, title: &str, path: &Path) -> bool {
        let mut inner = self.inner.lock().unwrap();
        if inner.running_index.is_some() {
            return false;
        }
        let idx = inner.logs.len();
        inner.logs.push(BuildLog {
            feature_title: title.to_string(),
            feature_path: path.to_path_buf(),
            lines: vec![format!("Building: {}", title), String::new()],
            status: BuildStatus::Running,
            just_finished: false,
        });
        inner.running_index = Some(idx);
        inner.selected = idx;
        true
    }

    fn mark_finished(&self, success: bool) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(idx) = inner.running_index {
            if let Some(log) = inner.logs.get_mut(idx) {
                log.status = if success {
                    BuildStatus::Passed
                } else {
                    BuildStatus::Failed
                };
                log.just_finished = true;
            }
            inner.running_index = None;
        }
    }

    pub fn is_running(&self) -> bool {
        self.inner.lock().unwrap().running_index.is_some()
    }

    pub fn has_logs(&self) -> bool {
        !self.inner.lock().unwrap().logs.is_empty()
    }

    pub fn log_count(&self) -> usize {
        self.inner.lock().unwrap().logs.len()
    }

    pub fn selected_index(&self) -> usize {
        self.inner.lock().unwrap().selected
    }

    pub fn select_up(&self) {
        let mut inner = self.inner.lock().unwrap();
        if inner.selected > 0 {
            inner.selected -= 1;
        }
    }

    pub fn select_down(&self) {
        let mut inner = self.inner.lock().unwrap();
        if inner.selected + 1 < inner.logs.len() {
            inner.selected += 1;
        }
    }

    /// Get a snapshot of the build list for rendering (title, status).
    pub fn list_snapshot(&self) -> Vec<(String, BuildStatus)> {
        let inner = self.inner.lock().unwrap();
        inner
            .logs
            .iter()
            .map(|log| (log.feature_title.clone(), log.status))
            .collect()
    }

    /// Get the lines for the currently selected build log.
    pub fn selected_lines(&self) -> Vec<String> {
        let inner = self.inner.lock().unwrap();
        inner
            .logs
            .get(inner.selected)
            .map(|log| log.lines.clone())
            .unwrap_or_default()
    }

    /// Get the selected build's status.
    pub fn selected_status(&self) -> Option<BuildStatus> {
        let inner = self.inner.lock().unwrap();
        inner.logs.get(inner.selected).map(|log| log.status)
    }

    /// Get the selected build's title.
    pub fn selected_title(&self) -> String {
        let inner = self.inner.lock().unwrap();
        inner
            .logs
            .get(inner.selected)
            .map(|log| log.feature_title.clone())
            .unwrap_or_default()
    }

    /// Check if any build just finished and return (feature_path, success).
    pub fn take_finished(&self) -> Option<(PathBuf, bool)> {
        let mut inner = self.inner.lock().unwrap();
        for log in inner.logs.iter_mut() {
            if log.just_finished {
                log.just_finished = false;
                let success = log.status == BuildStatus::Passed;
                return Some((log.feature_path.clone(), success));
            }
        }
        None
    }
}

impl LineSink for BuildHistory {
    fn push_line(&self, line: String) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(idx) = inner.running_index {
            if let Some(log) = inner.logs.get_mut(idx) {
                log.lines.push(line);
            }
        }
    }
}

// ── Prompt building ──────────────────────────────────────────────────

fn build_implementation_prompt(
    node: &TreeNode,
    ancestors: &[&TreeNode],
    working_dir: &Path,
) -> String {
    let feature_prompt = prompt::build_prompt(node, ancestors);

    format!(
        r#"You are an implementation agent for the Prometheus project.

Your job is to implement the following feature. Write the code, write tests, and make sure everything compiles and tests pass.

{feature_prompt}

## Project Context

- Working directory: {working_dir}
- This is a Rust project using cargo
- Run `cargo test` to verify your work
- Follow existing code patterns and module structure in `src/`

## Instructions

1. Read the relevant existing code to understand the current state
2. Implement the feature described above
3. Write tests for any new public functions
4. Run `cargo test` and fix any failures
5. Keep changes focused — only modify what's needed for this feature"#,
        feature_prompt = feature_prompt,
        working_dir = working_dir.display(),
    )
}

fn collect_ancestors_for_node<'a>(
    tree: &'a FeatureTree,
    node_index: usize,
) -> Vec<&'a TreeNode> {
    let all_nodes = tree.all_nodes();
    let node = match all_nodes.get(node_index) {
        Some(n) => *n,
        None => return Vec::new(),
    };

    let node_dir = node.path.parent().unwrap_or(std::path::Path::new(""));
    let mut ancestors = Vec::new();
    let mut current = node_dir.to_path_buf();

    loop {
        let parent = match current.parent() {
            Some(p) => p.to_path_buf(),
            None => break,
        };
        for n in &all_nodes {
            if let Some(n_dir) = n.path.parent() {
                if n_dir == parent && !std::ptr::eq(*n, node) {
                    ancestors.push(*n);
                }
            }
        }
        if parent == std::path::Path::new("") || parent == std::path::Path::new("/") {
            break;
        }
        current = parent;
    }

    ancestors.reverse();
    ancestors
}

// ── Build execution ──────────────────────────────────────────────────

/// Start building a feature. Spawns Claude in the background.
pub fn start_build(
    tree: &FeatureTree,
    node_index: usize,
    working_dir: &Path,
    history: &BuildHistory,
) {
    let all_nodes = tree.all_nodes();
    let node = match all_nodes.get(node_index) {
        Some(n) => *n,
        None => return,
    };

    let ancestors = collect_ancestors_for_node(tree, node_index);
    let agent_prompt = build_implementation_prompt(node, &ancestors, working_dir);

    if !history.start_new(&node.spec.title, &node.path) {
        return; // already running
    }

    // Mark the feature as in_progress
    let _ = writer::update_status(&node.path, NodeStatus::InProgress);

    let history_clone = history.clone();
    let working_dir = working_dir.to_path_buf();

    tokio::spawn(async move {
        run_build_with_session(agent_prompt, working_dir, history_clone).await;
    });
}

async fn run_build_with_session(
    agent_prompt: String,
    working_dir: PathBuf,
    history: BuildHistory,
) {
    let config = ClaudeConfig::new(working_dir.clone())
        .allowed_tools(vec![
            "Edit".to_string(),
            "Write".to_string(),
            "Read".to_string(),
            "Bash".to_string(),
            "Glob".to_string(),
            "Grep".to_string(),
        ]);

    let mut session = ClaudeSession::new(config);

    // First turn: implement the feature
    let claude_success = session.send(&agent_prompt, &history).await;

    history.push_line(format!(
        "Claude exited {}",
        if claude_success { "successfully" } else { "with error" }
    ));

    // Run cargo test verification
    history.push_line(String::new());
    history.push_line("Running cargo test...".to_string());

    let tests_passed = run_cargo_test(&working_dir, &history).await;

    if tests_passed {
        history.push_line(String::new());
        history.push_line("Tests passed!".to_string());
        history.mark_finished(claude_success && tests_passed);
    } else {
        history.push_line(String::new());
        history.push_line("Tests FAILED. Asking Claude to fix...".to_string());
        history.push_line(String::new());

        // Retry turn: ask Claude to fix test failures
        let retry_success = session.send(
            "The tests are failing. Please read the test output above, fix the issues, and make all tests pass. Run `cargo test` to verify.",
            &history,
        ).await;

        history.push_line(format!(
            "Claude retry exited {}",
            if retry_success { "successfully" } else { "with error" }
        ));

        // Run cargo test again
        history.push_line(String::new());
        history.push_line("Running cargo test (retry)...".to_string());

        let retry_tests_passed = run_cargo_test(&working_dir, &history).await;

        if retry_tests_passed {
            history.push_line(String::new());
            history.push_line("Tests passed on retry!".to_string());
        } else {
            history.push_line(String::new());
            history.push_line("Tests still FAILED after retry.".to_string());
        }

        history.mark_finished(retry_success && retry_tests_passed);
    }
}

async fn run_cargo_test(working_dir: &Path, history: &BuildHistory) -> bool {
    let test_output = Command::new("cargo")
        .arg("test")
        .current_dir(working_dir)
        .output()
        .await;

    match test_output {
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            for line in stderr
                .lines()
                .rev()
                .take(5)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                history.push_line(format!("  {}", line));
            }
            output.status.success()
        }
        Err(e) => {
            history.push_line(format!("Failed to run tests: {}", e));
            false
        }
    }
}

// ── Rendering ────────────────────────────────────────────────────────

/// Render the build log list (left panel, replaces the tree).
pub fn render_build_list(frame: &mut Frame, area: Rect, history: &BuildHistory) {
    let snapshot = history.list_snapshot();
    let selected = history.selected_index();

    let items: Vec<ListItem> = snapshot
        .iter()
        .enumerate()
        .map(|(i, (title, status))| {
            let (icon, color) = match status {
                BuildStatus::Running => ("\u{25cc}", Color::Yellow), // ◌
                BuildStatus::Passed => ("\u{2714}", Color::Green),   // ✔
                BuildStatus::Failed => ("\u{2718}", Color::Red),     // ✘
            };
            let label = format!("{} {}", icon, title);
            let style = if i == selected {
                Style::default().fg(color).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(color)
            };
            ListItem::new(Line::from(Span::styled(label, style)))
        })
        .collect();

    let block = Block::default()
        .title(" Build Logs ")
        .borders(Borders::ALL);

    let mut state = ListState::default();
    state.select(Some(selected));

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(Color::DarkGray));

    frame.render_stateful_widget(list, area, &mut state);
}

/// Render the selected build's output (right panel).
pub fn render_build_output(frame: &mut Frame, area: Rect, history: &BuildHistory) {
    let title = history.selected_title();
    let status = history.selected_status();
    let is_running = status == Some(BuildStatus::Running);

    let header = match status {
        Some(BuildStatus::Running) => format!(" Building: {} ... ", title),
        Some(BuildStatus::Passed) => format!(" {} \u{2714} ", title),
        Some(BuildStatus::Failed) => format!(" {} \u{2718} ", title),
        None => " Build Output ".to_string(),
    };

    let block = Block::default().title(header).borders(Borders::ALL);

    let lines = history.selected_lines();
    let mut content_lines: Vec<Line> = Vec::new();

    for line in &lines {
        let style = if line.starts_with("Building:") || line.starts_with("Tests passed") {
            Style::default().fg(Color::Green)
        } else if line.starts_with("Tests FAILED") || line.starts_with("Failed") {
            Style::default().fg(Color::Red)
        } else if line.starts_with("Running cargo test") {
            Style::default().fg(Color::Yellow)
        } else if line.starts_with("  [") {
            // Tool use lines
            Style::default().fg(Color::Cyan)
        } else if line.starts_with("> ") {
            // Raw/unparsed lines from the agent
            Style::default().fg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        };
        content_lines.push(Line::from(Span::styled(line.clone(), style)));
    }

    if is_running {
        content_lines.push(Line::from(Span::styled(
            "...",
            Style::default().fg(Color::Yellow),
        )));
    }

    let visible_height = area.height.saturating_sub(2) as usize;
    let total_lines = content_lines.len();
    let scroll = if total_lines > visible_height {
        (total_lines - visible_height) as u16
    } else {
        0
    };

    let paragraph = Paragraph::new(content_lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0));

    frame.render_widget(paragraph, area);
}
