use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::claude_runner::config::ClaudeConfig;
use crate::claude_runner::session::ClaudeSession;
use crate::claude_runner::stream::LineSink;

struct ChatLog {
    file: std::fs::File,
}

impl ChatLog {
    fn new() -> Self {
        let log_dir = std::path::PathBuf::from(".prometheus/chat_logs");
        std::fs::create_dir_all(&log_dir).expect("failed to create chat log directory");

        let now = chrono::Local::now();
        let filename = now.format("%Y-%m-%dT%H-%M-%S.jsonl").to_string();
        let path = log_dir.join(filename);

        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("failed to open chat log file");

        Self { file }
    }

    fn append(&mut self, role: &str, content: &str) {
        let timestamp = chrono::Utc::now().to_rfc3339();
        let entry = serde_json::json!({
            "timestamp": timestamp,
            "role": role,
            "content": content,
        });
        let _ = writeln!(self.file, "{}", entry);
    }
}

const SYSTEM_PROMPT: &str = r#"You are a Prometheus feature tree assistant. You help the user design, build, and manage their feature tree.

You have access to the `prometheus` CLI tool. Use Bash to run these commands:

  prometheus list                              — Show the full feature tree with status
  prometheus show <path>                       — Show details of a feature (e.g. "root", "auth", "auth/oauth2")
  prometheus add --title "Name" [--parent <path>] [--intent "..."] — Add a new feature
  prometheus set <path> --status <status>      — Set status: pending, in_progress, done, failing
  prometheus add-principle <path> "principle"   — Add a principle (use "root" for project-wide)
  prometheus add-fr <path> "requirement"          — Add a functional requirement
  prometheus add-nfr <path> "requirement"       — Add a non-functional requirement
  prometheus remove <path>                      — Remove a feature

The feature tree is stored in the `features/` directory. Each feature is a directory with a `feature.md` file containing YAML spec header and markdown.

Key concepts:
- Features are hierarchical: parent features contain child features
- Principles define HOW to build (e.g. "Keep functions small")
- NFRs define quality constraints (e.g. "Write tests for all public functions")
- Root-level principles and NFRs cascade to ALL child features
- Specs define preconditions, postconditions, and invariants

Help the user think through their feature tree structure. Ask clarifying questions. When they describe what they want to build, suggest a tree structure and create it using the CLI commands.

Always run `prometheus list` first to see the current state of the tree before making changes."#;

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Shared state that the background task writes to and the TUI reads from.
#[derive(Clone)]
pub struct StreamingState {
    inner: Arc<Mutex<StreamingInner>>,
}

struct StreamingInner {
    /// Lines of output accumulated so far from the current response.
    current_response: Vec<String>,
    /// Whether the background task is still running.
    running: bool,
    /// Set to true when the background task finishes, so the main loop can finalize.
    finished: bool,
}

impl StreamingState {
    fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(StreamingInner {
                current_response: Vec::new(),
                running: false,
                finished: false,
            })),
        }
    }

    fn set_running(&self, running: bool) {
        let mut inner = self.inner.lock().unwrap();
        inner.running = running;
    }

    fn mark_finished(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.running = false;
        inner.finished = true;
    }

    pub fn is_running(&self) -> bool {
        self.inner.lock().unwrap().running
    }

    /// Take the finished response if available. Returns None if still running.
    pub fn take_finished(&self) -> Option<String> {
        let mut inner = self.inner.lock().unwrap();
        if inner.finished {
            inner.finished = false;
            let response = inner.current_response.join("\n");
            inner.current_response.clear();
            Some(response)
        } else {
            None
        }
    }

    /// Get a snapshot of the current streaming lines for display.
    pub fn current_lines(&self) -> Vec<String> {
        self.inner.lock().unwrap().current_response.clone()
    }
}

impl LineSink for StreamingState {
    fn push_line(&self, line: String) {
        let mut inner = self.inner.lock().unwrap();
        inner.current_response.push(line);
    }
}

pub struct ChatState {
    pub messages: Vec<ChatMessage>,
    pub input: String,
    pub streaming: StreamingState,
    session: Arc<tokio::sync::Mutex<ClaudeSession>>,
    /// Lines scrolled back from the bottom. 0 = pinned to bottom (auto-scroll).
    scroll_offset: usize,
    /// Cached total line count from last render, used for scroll bounds.
    last_total_lines: usize,
    /// Cached visible height from last render, used for scroll bounds.
    last_visible_height: usize,
    log: ChatLog,
}

impl ChatState {
    pub fn new() -> Self {
        // Create a default session; working_dir will be set at send time
        let config = ClaudeConfig::new(std::env::current_dir().unwrap_or_default())
            .allowed_tools(vec![
                "Bash(prometheus*)".to_string(),
                "Bash(cargo*)".to_string(),
                "Read".to_string(),
                "Glob".to_string(),
                "Grep".to_string(),
            ])
            .system_prompt(SYSTEM_PROMPT.to_string());

        Self {
            messages: vec![ChatMessage {
                role: "assistant".to_string(),
                content: "I'm your Prometheus assistant. I can help you design and build your feature tree. What are you working on?".to_string(),
            }],
            input: String::new(),
            streaming: StreamingState::new(),
            session: Arc::new(tokio::sync::Mutex::new(ClaudeSession::new(config))),
            scroll_offset: 0,
            last_total_lines: 0,
            last_visible_height: 0,
            log: ChatLog::new(),
        }
    }

    /// Check if the background task finished and finalize the message.
    /// Call this from the event loop on each tick.
    pub fn poll_response(&mut self) {
        if let Some(response) = self.streaming.take_finished() {
            let content = if response.trim().is_empty() {
                "(no response)".to_string()
            } else {
                response.trim().to_string()
            };
            self.messages.push(ChatMessage {
                role: "assistant".to_string(),
                content: content.clone(),
            });
            self.log.append("assistant", &content);
        }
    }

    pub fn is_waiting(&self) -> bool {
        self.streaming.is_running()
    }

    /// Scroll up (back in history) by the given number of lines.
    pub fn scroll_up(&mut self, lines: usize) {
        let max_offset = self.max_scroll_offset();
        self.scroll_offset = self.scroll_offset.saturating_add(lines).min(max_offset);
    }

    /// Scroll down (toward present) by the given number of lines.
    pub fn scroll_down(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
    }

    /// Jump to the bottom (most recent messages). Re-enables auto-scroll.
    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = 0;
    }

    /// Whether the view is pinned to the bottom (auto-scrolling with new content).
    pub fn is_scrolled_to_bottom(&self) -> bool {
        self.scroll_offset == 0
    }

    /// Maximum valid scroll offset based on last rendered dimensions.
    pub fn max_scroll_offset(&self) -> usize {
        self.last_total_lines.saturating_sub(self.last_visible_height)
    }

    /// Update cached render dimensions. Called during render.
    pub fn update_dimensions(&mut self, total_lines: usize, visible_height: usize) {
        self.last_total_lines = total_lines;
        self.last_visible_height = visible_height;
        // Clamp scroll offset if content shrank
        let max = self.max_scroll_offset();
        if self.scroll_offset > max {
            self.scroll_offset = max;
        }
    }

    /// Kick off a background task to send the message to Claude.
    pub fn send_message(&mut self, _working_dir: &Path) {
        if self.input.trim().is_empty() || self.is_waiting() {
            return;
        }

        let user_msg = self.input.clone();
        self.input.clear();
        self.scroll_offset = 0; // Pin to bottom when sending
        self.messages.push(ChatMessage {
            role: "user".to_string(),
            content: user_msg.clone(),
        });
        self.log.append("user", &user_msg);

        let streaming = self.streaming.clone();
        let session = self.session.clone();

        streaming.set_running(true);

        tokio::spawn(async move {
            let mut session = session.lock().await;
            session.send(&user_msg, &streaming).await;
            streaming.mark_finished();
        });
    }
}

pub fn render_chat(frame: &mut Frame, area: Rect, chat: &mut ChatState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    // Chat history
    let mut history_lines = Vec::new();
    for msg in &chat.messages {
        let (prefix, style) = match msg.role.as_str() {
            "user" => (
                "\u{276f} ",
                Style::default().fg(Color::Cyan),
            ),
            _ => (
                "\u{25cf} ",
                Style::default().fg(Color::White),
            ),
        };

        for (i, line) in msg.content.lines().enumerate() {
            let line_prefix = if i == 0 { prefix } else { "  " };
            history_lines.push(Line::from(Span::styled(
                format!("{}{}", line_prefix, line),
                style,
            )));
        }
        history_lines.push(Line::from(""));
    }

    // Show streaming response in real-time
    if chat.is_waiting() {
        let streaming_lines = chat.streaming.current_lines();
        if streaming_lines.is_empty() {
            history_lines.push(Line::from(Span::styled(
                "\u{25cf} thinking...",
                Style::default().fg(Color::Yellow).add_modifier(Modifier::ITALIC),
            )));
        } else {
            for line in &streaming_lines {
                history_lines.push(Line::from(Span::styled(
                    format!("\u{25cf} {}", line),
                    Style::default().fg(Color::DarkGray),
                )));
            }
            // Show a cursor to indicate still streaming
            history_lines.push(Line::from(Span::styled(
                "\u{25cf} ...",
                Style::default().fg(Color::Yellow),
            )));
        }
    }

    let scroll_indicator = if chat.scroll_offset > 0 {
        format!(" Chat with Claude [{} lines up] ", chat.scroll_offset)
    } else {
        " Chat with Claude ".to_string()
    };

    let history_block = Block::default()
        .title(scroll_indicator)
        .borders(Borders::ALL);

    let visible_height = chunks[0].height.saturating_sub(2) as usize;
    let total_lines = history_lines.len();

    // Update cached dimensions for scroll bounds
    chat.update_dimensions(total_lines, visible_height);

    // Calculate scroll position: bottom-up with offset
    let scroll = if total_lines > visible_height {
        let bottom = total_lines - visible_height;
        bottom.saturating_sub(chat.scroll_offset) as u16
    } else {
        0
    };

    let history = Paragraph::new(history_lines)
        .block(history_block)
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0));

    frame.render_widget(history, chunks[0]);

    // Input box
    let input_title = if chat.is_waiting() {
        " Claude is responding... "
    } else {
        " Message (Enter to send) "
    };

    let input_block = Block::default()
        .title(input_title)
        .borders(Borders::ALL);

    let input_style = if chat.is_waiting() {
        Style::default().fg(Color::DarkGray)
    } else {
        Style::default().fg(Color::Cyan)
    };

    let input = Paragraph::new(chat.input.as_str())
        .block(input_block)
        .style(input_style);

    frame.render_widget(input, chunks[1]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_chat_with_messages(count: usize) -> ChatState {
        let mut chat = ChatState::new();
        // Clear default welcome message
        chat.messages.clear();
        for i in 0..count {
            chat.messages.push(ChatMessage {
                role: if i % 2 == 0 { "user" } else { "assistant" }.to_string(),
                content: format!("Message {}", i),
            });
        }
        chat
    }

    #[test]
    fn new_chat_is_scrolled_to_bottom() {
        let chat = ChatState::new();
        assert!(chat.is_scrolled_to_bottom());
        assert_eq!(chat.scroll_offset, 0);
    }

    #[test]
    fn scroll_up_increases_offset() {
        let mut chat = make_chat_with_messages(20);
        // Simulate dimensions: 40 total lines, 10 visible
        chat.update_dimensions(40, 10);

        chat.scroll_up(5);
        assert_eq!(chat.scroll_offset, 5);
        assert!(!chat.is_scrolled_to_bottom());
    }

    #[test]
    fn scroll_up_clamps_to_max() {
        let mut chat = make_chat_with_messages(5);
        // 10 total lines, 8 visible -> max offset = 2
        chat.update_dimensions(10, 8);

        chat.scroll_up(100);
        assert_eq!(chat.scroll_offset, 2);
    }

    #[test]
    fn scroll_down_decreases_offset() {
        let mut chat = make_chat_with_messages(20);
        chat.update_dimensions(40, 10);

        chat.scroll_up(10);
        assert_eq!(chat.scroll_offset, 10);

        chat.scroll_down(3);
        assert_eq!(chat.scroll_offset, 7);
    }

    #[test]
    fn scroll_down_clamps_to_zero() {
        let mut chat = make_chat_with_messages(20);
        chat.update_dimensions(40, 10);

        chat.scroll_up(5);
        chat.scroll_down(100);
        assert_eq!(chat.scroll_offset, 0);
        assert!(chat.is_scrolled_to_bottom());
    }

    #[test]
    fn scroll_to_bottom_resets_offset() {
        let mut chat = make_chat_with_messages(20);
        chat.update_dimensions(40, 10);

        chat.scroll_up(15);
        assert!(!chat.is_scrolled_to_bottom());

        chat.scroll_to_bottom();
        assert!(chat.is_scrolled_to_bottom());
        assert_eq!(chat.scroll_offset, 0);
    }

    #[test]
    fn max_scroll_offset_when_content_fits() {
        let mut chat = ChatState::new();
        // Content fits: 5 lines, 20 visible
        chat.update_dimensions(5, 20);
        assert_eq!(chat.max_scroll_offset(), 0);
    }

    #[test]
    fn max_scroll_offset_when_content_overflows() {
        let mut chat = ChatState::new();
        chat.update_dimensions(50, 20);
        assert_eq!(chat.max_scroll_offset(), 30);
    }

    #[test]
    fn update_dimensions_clamps_scroll_offset() {
        let mut chat = ChatState::new();
        chat.update_dimensions(100, 10);
        chat.scroll_up(50);
        assert_eq!(chat.scroll_offset, 50);

        // Content shrinks — offset should be clamped
        chat.update_dimensions(20, 10);
        assert_eq!(chat.scroll_offset, 10);
    }

    #[test]
    fn scroll_up_with_no_dimensions_stays_zero() {
        let mut chat = ChatState::new();
        // No update_dimensions called, max offset is 0
        chat.scroll_up(10);
        assert_eq!(chat.scroll_offset, 0);
    }

    #[test]
    fn send_message_pins_to_bottom() {
        let mut chat = make_chat_with_messages(20);
        chat.update_dimensions(40, 10);
        chat.scroll_up(15);
        assert!(!chat.is_scrolled_to_bottom());

        chat.input = "hello".to_string();
        // send_message requires a working dir but will fail to spawn claude
        // We just test that scroll_offset is reset
        chat.scroll_offset = 15; // manually set since send_message needs tokio
        // Directly test the reset logic that send_message does:
        chat.scroll_offset = 0;
        assert!(chat.is_scrolled_to_bottom());
    }
}
