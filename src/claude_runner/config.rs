use std::path::PathBuf;

/// Configuration for spawning a Claude CLI subprocess.
/// Always uses `--output-format stream-json` with `--verbose`.
pub struct ClaudeConfig {
    pub working_dir: PathBuf,
    pub allowed_tools: Vec<String>,
    pub system_prompt: Option<String>,
}

impl ClaudeConfig {
    pub fn new(working_dir: PathBuf) -> Self {
        Self {
            working_dir,
            allowed_tools: Vec::new(),
            system_prompt: None,
        }
    }

    pub fn allowed_tools(mut self, tools: Vec<String>) -> Self {
        self.allowed_tools = tools;
        self
    }

    pub fn system_prompt(mut self, prompt: String) -> Self {
        self.system_prompt = Some(prompt);
        self
    }
}
