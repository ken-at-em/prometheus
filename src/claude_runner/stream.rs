use std::path::Path;

/// Trait for receiving display lines from a Claude session.
pub trait LineSink: Clone + Send + Sync + 'static {
    fn push_line(&self, line: String);
}

/// Parse a stream-json line from Claude and extract human-readable display lines.
///
/// Without `--include-partial-messages`, the CLI emits these event types:
///   - `system`    — session init metadata
///   - `assistant` — complete assistant turn (text + tool_use blocks)
///   - `user`      — tool result turn
///   - `result`    — final summary with cost/duration/tokens
///
/// With `--include-partial-messages`, additional `stream_event` wrappers
/// around the Anthropic API SSE events are also emitted.
pub fn parse_stream_json(line: &str) -> Vec<String> {
    let v: serde_json::Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(_) => return vec![],
    };

    let event_type = match v.get("type").and_then(|t| t.as_str()) {
        Some(t) => t,
        None => return vec![],
    };

    match event_type {
        "system" => parse_system(&v),
        "assistant" => parse_assistant(&v),
        "user" => parse_user(&v),
        "result" => parse_result(&v),

        // stream_event wrappers (only with --include-partial-messages)
        "stream_event" => {
            if let Some(event) = v.get("event") {
                parse_stream_event(event)
            } else {
                vec![]
            }
        }

        other => vec![format!("[{}]", other)],
    }
}

/// `system` init event — show model and session info.
fn parse_system(v: &serde_json::Value) -> Vec<String> {
    let subtype = v.get("subtype").and_then(|s| s.as_str()).unwrap_or("unknown");
    if subtype != "init" {
        return vec![format!("[system:{}]", subtype)];
    }

    let model = v.get("model").and_then(|m| m.as_str()).unwrap_or("unknown");
    vec![format!("[session] model={}", model)]
}

/// `assistant` event — complete assistant turn with content blocks.
fn parse_assistant(v: &serde_json::Value) -> Vec<String> {
    let mut lines = Vec::new();

    let content = match v
        .get("message")
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_array())
    {
        Some(c) => c,
        None => return lines,
    };

    for block in content {
        match block.get("type").and_then(|t| t.as_str()) {
            Some("text") => {
                if let Some(text) = block.get("text").and_then(|t| t.as_str()) {
                    lines.push(text.to_string());
                }
            }
            Some("tool_use") => {
                if let Some(line) = format_tool_use(block) {
                    lines.push(line);
                }
            }
            _ => {}
        }
    }

    lines
}

/// `user` event — tool result turn. Shows which tools returned results.
fn parse_user(v: &serde_json::Value) -> Vec<String> {
    let mut lines = Vec::new();

    let content = match v.get("content").and_then(|c| c.as_array()) {
        Some(c) => c,
        None => return lines,
    };

    for block in content {
        match block.get("type").and_then(|t| t.as_str()) {
            Some("tool_result") => {
                let tool_use_id = block
                    .get("tool_use_id")
                    .and_then(|id| id.as_str())
                    .unwrap_or("?");
                let is_error = block
                    .get("is_error")
                    .and_then(|e| e.as_bool())
                    .unwrap_or(false);
                let status = if is_error { "error" } else { "ok" };
                let short_id = if tool_use_id.len() > 12 {
                    &tool_use_id[..12]
                } else {
                    tool_use_id
                };
                lines.push(format!("  [result] {} ({})", short_id, status));
            }
            _ => {}
        }
    }

    lines
}

/// `result` event — final summary with cost and duration.
fn parse_result(v: &serde_json::Value) -> Vec<String> {
    let duration_ms = v.get("duration_ms").and_then(|d| d.as_f64());
    let cost = v.get("total_cost_usd").and_then(|c| c.as_f64());
    let turns = v.get("num_turns").and_then(|t| t.as_u64());
    let subtype = v.get("subtype").and_then(|s| s.as_str()).unwrap_or("done");

    let mut parts = vec![format!("[{}]", subtype)];
    if let Some(turns) = turns {
        parts.push(format!("{} turns", turns));
    }
    if let Some(ms) = duration_ms {
        parts.push(format!("{:.1}s", ms / 1000.0));
    }
    if let Some(usd) = cost {
        parts.push(format!("${:.4}", usd));
    }

    vec![parts.join(" | ")]
}

/// Parse an inner SSE event from a `stream_event` wrapper.
/// Only present with `--include-partial-messages`.
fn parse_stream_event(event: &serde_json::Value) -> Vec<String> {
    let event_type = match event.get("type").and_then(|t| t.as_str()) {
        Some(t) => t,
        None => return vec![],
    };

    match event_type {
        "content_block_start" => {
            if let Some(cb) = event.get("content_block") {
                if cb.get("type").and_then(|t| t.as_str()) == Some("tool_use") {
                    if let Some(line) = format_tool_use(cb) {
                        return vec![line];
                    }
                }
            }
            vec![]
        }
        "content_block_delta" => {
            if let Some(delta) = event.get("delta") {
                if delta.get("type").and_then(|t| t.as_str()) == Some("text_delta") {
                    if let Some(text) = delta.get("text").and_then(|t| t.as_str()) {
                        return vec![text.to_string()];
                    }
                }
            }
            vec![]
        }
        // message_start, message_delta, message_stop, content_block_stop — no display
        _ => vec![],
    }
}

/// Format a tool_use block into a human-readable line.
pub fn format_tool_use(block: &serde_json::Value) -> Option<String> {
    let name = block.get("name").and_then(|n| n.as_str())?;
    let input = block.get("input")?;

    let detail = match name {
        "Read" => {
            let path = input.get("file_path").and_then(|p| p.as_str()).unwrap_or("?");
            let short = Path::new(path)
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or(path);
            format!("Reading {}", short)
        }
        "Edit" => {
            let path = input.get("file_path").and_then(|p| p.as_str()).unwrap_or("?");
            let short = Path::new(path)
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or(path);
            format!("Editing {}", short)
        }
        "Write" => {
            let path = input.get("file_path").and_then(|p| p.as_str()).unwrap_or("?");
            let short = Path::new(path)
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or(path);
            format!("Writing {}", short)
        }
        "Bash" => {
            let cmd = input.get("command").and_then(|c| c.as_str()).unwrap_or("?");
            let short = if cmd.len() > 60 {
                format!("{}...", &cmd[..57])
            } else {
                cmd.to_string()
            };
            format!("$ {}", short)
        }
        "Glob" => {
            let pattern = input.get("pattern").and_then(|p| p.as_str()).unwrap_or("?");
            format!("Searching {}", pattern)
        }
        "Grep" => {
            let pattern = input.get("pattern").and_then(|p| p.as_str()).unwrap_or("?");
            format!("Grep: {}", pattern)
        }
        _ => format!("{}", name),
    };

    Some(format!("  [{}] {}", name, detail))
}
