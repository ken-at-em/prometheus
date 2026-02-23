use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use std::path::{Path, PathBuf};

use crate::tree::{self, FeatureTree};

use super::tree_view::{self, TreeViewState};

pub struct App {
    pub tree: Option<FeatureTree>,
    pub features_dir: PathBuf,
    pub selected_index: usize,
    pub tree_view_state: TreeViewState,
}

impl App {
    pub fn new(features_dir: &Path) -> Self {
        let tree = tree::load_tree(features_dir).ok();
        let mut tree_view_state = TreeViewState::new();
        if let Some(ref t) = tree {
            tree_view_state.rebuild(t);
        }

        Self {
            tree,
            features_dir: features_dir.to_path_buf(),
            selected_index: 0,
            tree_view_state,
        }
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected_index + 1 < self.tree_view_state.visible_count() {
            self.selected_index += 1;
        }
    }

    /// Toggle expand/collapse on the currently selected feature node.
    pub fn toggle_expand(&mut self) {
        if let Some(tree) = self.tree.take() {
            self.tree_view_state.toggle(self.selected_index, &tree);
            self.tree = Some(tree);
        }
    }

    /// Returns the feature node index in all_nodes() for the current selection.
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

    pub fn reload_tree(&mut self) {
        self.tree = tree::load_tree(&self.features_dir).ok();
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

        // Left panel: feature tree
        tree_view::render_tree(frame, chunks[0], &self.tree, self.selected_index, &self.tree_view_state);

        // Right panel: feature detail
        self.render_detail(frame, chunks[1]);

        // Bottom: control hints
        self.render_hints(frame, hint_area);
    }

    fn render_detail(&self, frame: &mut Frame, area: Rect) {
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
                if !node.spec.anti_intent.is_empty() {
                    lines.push(String::new());
                    lines.push("Anti-Intent (what this is NOT):".to_string());
                    for a in &node.spec.anti_intent {
                        lines.push(format!("  - {}", a));
                    }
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
                    if !defaults.principles.is_empty() || !defaults.nfr.is_empty() || !defaults.anti_intent.is_empty() {
                        lines.push(String::new());
                        lines.push("Defaults (cascade to children):".to_string());
                        for p in &defaults.principles {
                            lines.push(format!("  principle: {}", p));
                        }
                        for a in &defaults.anti_intent {
                            lines.push(format!("  anti-intent: {}", a));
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
            "No feature tree found.\n\nRun: pm add --title \"My Project\"".to_string()
        };

        let block = Block::default()
            .title(" Feature Detail ")
            .borders(Borders::ALL);

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(ratatui::widgets::Wrap { trim: true });
        frame.render_widget(paragraph, area);
    }

    fn render_hints(&self, frame: &mut Frame, area: Rect) {
        let hints = " q:Quit  j/k:Navigate  Enter:Expand  r:Reload ";

        let mode_style = Style::default().fg(Color::Black).bg(Color::Cyan);
        let hint_style = Style::default().fg(Color::White).bg(Color::DarkGray);

        let bar = Line::from(vec![
            Span::styled(" VIEW ", mode_style),
            Span::styled(hints, hint_style),
        ]);

        let paragraph = Paragraph::new(bar);
        frame.render_widget(paragraph, area);
    }
}
