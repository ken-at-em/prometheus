use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use std::path::{Path, PathBuf};

use crate::tree::{self, FeatureTree};
use crate::tree::node::NodeStatus;
use crate::tree::writer;

use super::build_runner::{self, BuildHistory};
use super::chat::{self, ChatState};
use super::tree_view::{self, TreeViewState};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppMode {
    Build,
    Run,
    Chat,
}

pub struct App {
    pub mode: AppMode,
    pub tree: Option<FeatureTree>,
    pub features_dir: PathBuf,
    pub selected_index: usize,
    pub node_count: usize,
    pub agent_output: Vec<String>,
    pub running: bool,
    pub chat: ChatState,
    pub builds: BuildHistory,
    /// When true, the left panel shows build logs instead of the feature tree.
    pub viewing_builds: bool,
    /// Tracks expand/collapse state and visible items for the tree view.
    pub tree_view_state: TreeViewState,
}

impl App {
    pub fn new(features_dir: &Path) -> Self {
        let tree = tree::load_tree(features_dir).ok();
        let node_count = tree.as_ref().map_or(0, |t| t.all_nodes().len());
        let mut tree_view_state = TreeViewState::new();
        if let Some(ref t) = tree {
            tree_view_state.rebuild(t);
        }

        Self {
            mode: AppMode::Build,
            tree,
            features_dir: features_dir.to_path_buf(),
            selected_index: 0,
            node_count,
            agent_output: Vec::new(),
            running: false,
            chat: ChatState::new(),
            builds: BuildHistory::new(),
            viewing_builds: false,
            tree_view_state,
        }
    }

    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            AppMode::Build => AppMode::Run,
            AppMode::Run => AppMode::Chat,
            AppMode::Chat => AppMode::Build,
        };
    }

    pub fn move_up(&mut self) {
        if self.viewing_builds {
            self.builds.select_up();
        } else if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.viewing_builds {
            self.builds.select_down();
        } else if self.selected_index + 1 < self.tree_view_state.visible_count() {
            self.selected_index += 1;
        }
    }

    /// Toggle expand/collapse on the currently selected feature node.
    pub fn toggle_expand(&mut self) {
        // Split borrow: take tree out temporarily to avoid conflicting borrows
        if let Some(tree) = self.tree.take() {
            self.tree_view_state.toggle(self.selected_index, &tree);
            self.tree = Some(tree);
        }
    }

    /// Returns the feature node index in all_nodes() for the current selection.
    /// Used by detail panel and build to resolve which feature is "selected".
    pub fn selected_feature_index(&self) -> usize {
        if let Some(ref tree) = self.tree {
            self.tree_view_state
                .feature_index_for_visible(self.selected_index, tree)
                .unwrap_or(0)
        } else {
            0
        }
    }

    pub fn select_node(&mut self) {
        self.toggle_expand();
    }

    pub fn add_feature(&mut self) {
        // Placeholder: in future, prompt for feature name and create it
    }

    pub fn start_build_selected(&mut self) {
        if let Some(ref tree) = self.tree {
            let feature_idx = self.selected_feature_index();
            let working_dir = std::env::current_dir().unwrap_or_default();
            build_runner::start_build(tree, feature_idx, &working_dir, &self.builds);
            // Auto-switch to build log view
            self.viewing_builds = true;
        }
    }

    /// Check if a build just finished and update the feature status accordingly.
    pub fn poll_build(&mut self) {
        if let Some((feature_path, success)) = self.builds.take_finished() {
            let new_status = if success {
                NodeStatus::Done
            } else {
                NodeStatus::Failing
            };
            let _ = writer::update_status(&feature_path, new_status);
            self.reload_tree();
        }
    }

    pub async fn start_run(&mut self) {
        if self.mode != AppMode::Run || self.running {
            return;
        }
        self.running = true;
        self.agent_output
            .push("Starting orchestrator...".to_string());

        if let Some(ref tree) = self.tree {
            if let Some(node) =
                crate::orchestrator::scheduler::find_next_eligible(tree)
            {
                self.agent_output.push(format!(
                    "Next eligible feature: {}",
                    node.spec.title
                ));
            } else {
                self.agent_output
                    .push("No eligible features found.".to_string());
            }
        }
        self.running = false;
    }

    pub fn reload_tree(&mut self) {
        self.tree = tree::load_tree(&self.features_dir).ok();
        self.node_count = self.tree.as_ref().map_or(0, |t| t.all_nodes().len());
        if let Some(ref t) = self.tree {
            self.tree_view_state.rebuild(t);
        }
        // Clamp selection to new visible count
        let max = self.tree_view_state.visible_count();
        if max > 0 && self.selected_index >= max {
            self.selected_index = max - 1;
        }
    }

    pub fn render(&mut self, frame: &mut Frame) {
        let outer = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(frame.area());

        let main_area = outer[0];
        let hint_area = outer[1];

        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
            .split(main_area);

        // Left panel: build logs or feature tree
        if self.viewing_builds && self.builds.has_logs() {
            build_runner::render_build_list(frame, chunks[0], &self.builds);
        } else {
            tree_view::render_tree(frame, chunks[0], &self.tree, self.selected_index, &self.tree_view_state);
        }

        // Right panel: depends on mode and build state
        match self.mode {
            AppMode::Build => {
                if self.viewing_builds && self.builds.has_logs() {
                    build_runner::render_build_output(frame, chunks[1], &self.builds);
                } else {
                    self.render_build_detail(frame, chunks[1]);
                }
            }
            AppMode::Run => {
                self.render_run_panel(frame, chunks[1]);
            }
            AppMode::Chat => {
                chat::render_chat(frame, chunks[1], &mut self.chat);
            }
        }

        // Bottom: control hints
        self.render_hints(frame, hint_area);
    }

    fn render_build_detail(&self, frame: &mut Frame, area: Rect) {
        let content = if let Some(ref tree) = self.tree {
            let nodes = tree.all_nodes();
            let feature_idx = self.selected_feature_index();
            if let Some(node) = nodes.get(feature_idx) {
                let mut lines = Vec::new();
                lines.push(format!("Title:  {}", node.spec.title));
                lines.push(format!("Status: {}", node.spec.status));
                if let Some(ref intent) = node.spec.intent {
                    lines.push(format!("Intent: {}", intent));
                }
                if !node.spec.principles.is_empty() {
                    lines.push(String::new());
                    lines.push("Principles:".to_string());
                    for p in &node.spec.principles {
                        lines.push(format!("  - {}", p));
                    }
                }
                if !node.spec.fr.is_empty() {
                    lines.push(String::new());
                    lines.push("Functional Requirements:".to_string());
                    for f in &node.spec.fr {
                        lines.push(format!("  - {}", f));
                    }
                }
                if !node.spec.nfr.is_empty() {
                    lines.push(String::new());
                    lines.push("NFRs:".to_string());
                    for n in &node.spec.nfr {
                        lines.push(format!("  - {}", n));
                    }
                }
                if let Some(ref defaults) = node.spec.defaults {
                    if !defaults.principles.is_empty() || !defaults.nfr.is_empty() {
                        lines.push(String::new());
                        lines.push("Defaults (cascade to children):".to_string());
                        for p in &defaults.principles {
                            lines.push(format!("  principle: {}", p));
                        }
                        for n in &defaults.nfr {
                            lines.push(format!("  nfr: {}", n));
                        }
                    }
                }
                if !node.body.is_empty() {
                    lines.push(String::new());
                    lines.push(node.body.clone());
                }
                lines.join("\n")
            } else {
                "No feature selected".to_string()
            }
        } else {
            "No feature tree found.\n\nRun: prometheus add --title \"My Project\"".to_string()
        };

        let block = Block::default()
            .title(" Feature Detail ")
            .borders(Borders::ALL);

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(ratatui::widgets::Wrap { trim: true });
        frame.render_widget(paragraph, area);
    }

    fn render_run_panel(&self, frame: &mut Frame, area: Rect) {
        let title = if self.running {
            " Agent Running... "
        } else {
            " Agent Output "
        };

        let block = Block::default().title(title).borders(Borders::ALL);

        let content = if self.agent_output.is_empty() {
            "No agent output yet.\n\nPress 'r' to run the orchestrator.".to_string()
        } else {
            self.agent_output.join("\n")
        };

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(ratatui::widgets::Wrap { trim: true });
        frame.render_widget(paragraph, area);
    }

    fn render_hints(&self, frame: &mut Frame, area: Rect) {
        let hints = match self.mode {
            AppMode::Build => {
                if self.viewing_builds {
                    " q:Quit  Tab:Mode  j/k:Navigate  Esc:Tree  b:Build  c:Chat "
                } else {
                    " q:Quit  Tab:Mode  j/k:Navigate  Enter/→:Expand  b:Build  l:Logs  a:Add  c:Chat  r:Reload "
                }
            }
            AppMode::Run => {
                " q:Quit  Tab:Next Mode  j/k:Navigate  r:Run Agent "
            }
            AppMode::Chat => {
                " Esc:Back  Enter:Send  \u{2191}/\u{2193}:Scroll  PgUp/PgDn:Fast Scroll  End:Bottom "
            }
        };

        let mode_label = match self.mode {
            AppMode::Build => {
                if self.viewing_builds {
                    " BUILDS "
                } else {
                    " BUILD "
                }
            }
            AppMode::Run => " RUN ",
            AppMode::Chat => " CHAT ",
        };

        let mode_style = match self.mode {
            AppMode::Build => {
                if self.viewing_builds {
                    Style::default().fg(Color::Black).bg(Color::Yellow)
                } else {
                    Style::default().fg(Color::Black).bg(Color::Cyan)
                }
            }
            AppMode::Run => Style::default().fg(Color::Black).bg(Color::Green),
            AppMode::Chat => Style::default().fg(Color::Black).bg(Color::Magenta),
        };

        let hint_style = Style::default().fg(Color::White).bg(Color::DarkGray);

        let bar = Line::from(vec![
            Span::styled(mode_label, mode_style),
            Span::styled(hints, hint_style),
        ]);

        let paragraph = Paragraph::new(bar);
        frame.render_widget(paragraph, area);
    }
}
