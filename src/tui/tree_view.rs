use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, List, ListItem};
use std::collections::HashSet;
use std::path::PathBuf;

use crate::tree::node::{FeatureTree, NodeStatus, TreeNode};

/// Identifies a visible row in the tree view.
#[derive(Debug, Clone, PartialEq)]
pub enum VisibleItem {
    /// A feature node at a given tree depth.
    Feature { path: PathBuf, depth: usize },
    /// A requirement sub-item belonging to a parent feature.
    Requirement {
        parent_path: PathBuf,
        kind: RequirementKind,
        index: usize,
        depth: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum RequirementKind {
    Fr,
    Nfr,
    Principle,
    Spec,
}

/// Tracks expand/collapse state and produces a flat list of visible items.
pub struct TreeViewState {
    /// Set of feature paths that are currently expanded.
    expanded: HashSet<PathBuf>,
    /// Cached flat list of visible items, rebuilt on changes.
    visible_items: Vec<VisibleItem>,
}

impl TreeViewState {
    pub fn new() -> Self {
        Self {
            expanded: HashSet::new(),
            visible_items: Vec::new(),
        }
    }

    /// Returns the number of visible items.
    pub fn visible_count(&self) -> usize {
        self.visible_items.len()
    }

    /// Returns a reference to all visible items.
    pub fn visible_items(&self) -> &[VisibleItem] {
        &self.visible_items
    }

    /// Returns true if the given feature path is expanded.
    pub fn is_expanded(&self, path: &PathBuf) -> bool {
        self.expanded.contains(path)
    }

    /// Toggle expand/collapse for the feature at the given visible index.
    /// Returns true if a toggle actually happened (i.e. the index pointed to a feature).
    pub fn toggle(&mut self, index: usize, tree: &FeatureTree) -> bool {
        if let Some(VisibleItem::Feature { path, .. }) = self.visible_items.get(index) {
            // Only toggle if the node actually has requirements to show
            let node = find_node_by_path(&tree.root, path);
            if let Some(node) = node {
                if !has_requirements(node) {
                    return false;
                }
            }
            let path = path.clone();
            if self.expanded.contains(&path) {
                self.expanded.remove(&path);
            } else {
                self.expanded.insert(path);
            }
            self.rebuild(tree);
            true
        } else {
            false
        }
    }

    /// Rebuild the visible items list from the current tree and expanded state.
    pub fn rebuild(&mut self, tree: &FeatureTree) {
        self.visible_items.clear();
        self.collect_visible(&tree.root, 0);
    }

    fn collect_visible(&mut self, node: &TreeNode, depth: usize) {
        let path = node.path.clone();
        self.visible_items.push(VisibleItem::Feature {
            path: path.clone(),
            depth,
        });

        if self.expanded.contains(&path) {
            let req_depth = depth + 1;
            // FRs
            for (i, _) in node.spec.fr.iter().enumerate() {
                self.visible_items.push(VisibleItem::Requirement {
                    parent_path: path.clone(),
                    kind: RequirementKind::Fr,
                    index: i,
                    depth: req_depth,
                });
            }
            // NFRs
            for (i, _) in node.spec.nfr.iter().enumerate() {
                self.visible_items.push(VisibleItem::Requirement {
                    parent_path: path.clone(),
                    kind: RequirementKind::Nfr,
                    index: i,
                    depth: req_depth,
                });
            }
            // Principles
            for (i, _) in node.spec.principles.iter().enumerate() {
                self.visible_items.push(VisibleItem::Requirement {
                    parent_path: path.clone(),
                    kind: RequirementKind::Principle,
                    index: i,
                    depth: req_depth,
                });
            }
            // Specs (preconditions, postconditions, invariants)
            if let Some(ref specs) = node.spec.specs {
                let mut spec_index = 0;
                for _ in specs.preconditions.iter().chain(specs.postconditions.iter()).chain(specs.invariants.iter()) {
                    self.visible_items.push(VisibleItem::Requirement {
                        parent_path: path.clone(),
                        kind: RequirementKind::Spec,
                        index: spec_index,
                        depth: req_depth,
                    });
                    spec_index += 1;
                }
            }
        }

        for child in &node.children {
            self.collect_visible(child, depth + 1);
        }
    }

    /// Map a visible index to the corresponding feature node index in all_nodes().
    /// Returns None if the index points to a requirement sub-item.
    pub fn feature_index_for_visible(&self, visible_idx: usize, tree: &FeatureTree) -> Option<usize> {
        match self.visible_items.get(visible_idx)? {
            VisibleItem::Feature { path, .. } => {
                let all = tree.all_nodes();
                all.iter().position(|n| &n.path == path)
            }
            VisibleItem::Requirement { parent_path, .. } => {
                let all = tree.all_nodes();
                all.iter().position(|n| &n.path == parent_path)
            }
        }
    }
}

/// Check if a node has any requirements (NFRs, principles, or specs) worth displaying.
pub fn has_requirements(node: &TreeNode) -> bool {
    !node.spec.fr.is_empty()
        || !node.spec.nfr.is_empty()
        || !node.spec.principles.is_empty()
        || node.spec.specs.as_ref().map_or(false, |s| {
            !s.preconditions.is_empty() || !s.postconditions.is_empty() || !s.invariants.is_empty()
        })
}

/// Find a node by its path in the tree.
fn find_node_by_path<'a>(node: &'a TreeNode, path: &PathBuf) -> Option<&'a TreeNode> {
    if &node.path == path {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_node_by_path(child, path) {
            return Some(found);
        }
    }
    None
}

/// Get the text for a requirement item.
fn requirement_text(node: &TreeNode, kind: &RequirementKind, index: usize) -> String {
    match kind {
        RequirementKind::Fr => {
            node.spec.fr.get(index)
                .map(|s| format!("FR: {}", s))
                .unwrap_or_default()
        }
        RequirementKind::Nfr => {
            node.spec.nfr.get(index)
                .map(|s| format!("NFR: {}", s))
                .unwrap_or_default()
        }
        RequirementKind::Principle => {
            node.spec.principles.get(index)
                .map(|s| format!("PRI: {}", s))
                .unwrap_or_default()
        }
        RequirementKind::Spec => {
            let specs = match &node.spec.specs {
                Some(s) => s,
                None => return String::new(),
            };
            let all_specs: Vec<(&str, &str)> = specs.preconditions.iter().map(|s| ("PRE", s.as_str()))
                .chain(specs.postconditions.iter().map(|s| ("POST", s.as_str())))
                .chain(specs.invariants.iter().map(|s| ("INV", s.as_str())))
                .collect();
            all_specs.get(index)
                .map(|(label, text)| format!("{}: {}", label, text))
                .unwrap_or_default()
        }
    }
}

/// Render the feature tree as a navigable list with expandable nodes.
pub fn render_tree(
    frame: &mut Frame,
    area: Rect,
    tree: &Option<FeatureTree>,
    selected_index: usize,
    state: &TreeViewState,
) {
    let block = Block::default()
        .title(" Feature Tree ")
        .borders(Borders::ALL);

    let items: Vec<ListItem> = match tree {
        Some(tree) => {
            state.visible_items().iter().map(|item| {
                match item {
                    VisibleItem::Feature { path, depth } => {
                        let node = find_node_by_path(&tree.root, path);
                        match node {
                            Some(node) => {
                                let indent = "  ".repeat(*depth);
                                let status_icon = match node.status() {
                                    NodeStatus::Done => "●",
                                    NodeStatus::InProgress => "◐",
                                    NodeStatus::Failing => "✗",
                                    NodeStatus::Pending => "○",
                                };
                                let status_color = match node.status() {
                                    NodeStatus::Done => Color::Green,
                                    NodeStatus::InProgress => Color::Yellow,
                                    NodeStatus::Failing => Color::Red,
                                    NodeStatus::Pending => Color::DarkGray,
                                };
                                let expand_indicator = if has_requirements(node) {
                                    if state.is_expanded(path) { "▼ " } else { "▶ " }
                                } else {
                                    ""
                                };
                                let text = format!(
                                    "{}{} {}{}", indent, status_icon, expand_indicator, node.spec.title
                                );
                                ListItem::new(text).style(Style::default().fg(status_color))
                            }
                            None => ListItem::new("  (unknown node)").style(Style::default().fg(Color::DarkGray)),
                        }
                    }
                    VisibleItem::Requirement { parent_path, kind, index, depth } => {
                        let node = find_node_by_path(&tree.root, parent_path);
                        match node {
                            Some(node) => {
                                let indent = "  ".repeat(*depth);
                                let text = requirement_text(node, kind, *index);
                                let display = format!("{}  ◦ {}", indent, text);
                                ListItem::new(display).style(Style::default().fg(Color::Cyan))
                            }
                            None => ListItem::new("  (unknown)").style(Style::default().fg(Color::DarkGray)),
                        }
                    }
                }
            }).collect()
        }
        None => {
            vec![ListItem::new("  (no feature tree found)").style(Style::default().fg(Color::DarkGray))]
        }
    };

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");

    let mut list_state = ratatui::widgets::ListState::default();
    list_state.select(Some(selected_index));

    frame.render_stateful_widget(list, area, &mut list_state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::node::{FeatureSpec, Specs, TreeNode, FeatureTree};
    use std::path::PathBuf;

    fn make_node(title: &str, path: &str, nfrs: Vec<&str>, principles: Vec<&str>, specs: Option<Specs>) -> TreeNode {
        TreeNode {
            path: PathBuf::from(path),
            spec: FeatureSpec {
                title: title.to_string(),
                nfr: nfrs.into_iter().map(String::from).collect(),
                principles: principles.into_iter().map(String::from).collect(),
                specs,
                ..Default::default()
            },
            body: String::new(),
            children: Vec::new(),
        }
    }

    fn make_tree() -> FeatureTree {
        let mut root = make_node(
            "Root",
            "features/feature.md",
            vec!["Write tests"],
            vec!["Keep it simple"],
            None,
        );
        let child = make_node(
            "Auth",
            "features/auth/feature.md",
            vec!["latency < 100ms"],
            vec![],
            Some(Specs {
                preconditions: vec!["valid token".to_string()],
                postconditions: vec![],
                invariants: vec![],
            }),
        );
        let empty_child = make_node(
            "Empty",
            "features/empty/feature.md",
            vec![],
            vec![],
            None,
        );
        root.children.push(child);
        root.children.push(empty_child);
        FeatureTree { root }
    }

    #[test]
    fn test_initial_state_all_collapsed() {
        let tree = make_tree();
        let mut state = TreeViewState::new();
        state.rebuild(&tree);
        // Should show only feature nodes: Root, Auth, Empty
        assert_eq!(state.visible_count(), 3);
        assert!(matches!(&state.visible_items()[0], VisibleItem::Feature { .. }));
        assert!(matches!(&state.visible_items()[1], VisibleItem::Feature { .. }));
        assert!(matches!(&state.visible_items()[2], VisibleItem::Feature { .. }));
    }

    #[test]
    fn test_expand_shows_requirements() {
        let tree = make_tree();
        let mut state = TreeViewState::new();
        state.rebuild(&tree);

        // Expand root (index 0) — has 1 NFR + 1 principle = 2 sub-items
        let toggled = state.toggle(0, &tree);
        assert!(toggled);
        // Root + 2 requirements + Auth + Empty = 5
        assert_eq!(state.visible_count(), 5);
        // Items: Root, NFR, Principle, Auth, Empty
        assert!(matches!(&state.visible_items()[1], VisibleItem::Requirement { kind: RequirementKind::Nfr, .. }));
        assert!(matches!(&state.visible_items()[2], VisibleItem::Requirement { kind: RequirementKind::Principle, .. }));
    }

    #[test]
    fn test_collapse_hides_requirements() {
        let tree = make_tree();
        let mut state = TreeViewState::new();
        state.rebuild(&tree);

        // Expand then collapse root
        state.toggle(0, &tree);
        assert_eq!(state.visible_count(), 5);

        state.toggle(0, &tree);
        assert_eq!(state.visible_count(), 3);
    }

    #[test]
    fn test_toggle_empty_node_does_nothing() {
        let tree = make_tree();
        let mut state = TreeViewState::new();
        state.rebuild(&tree);

        // Empty node (index 2) has no requirements
        let toggled = state.toggle(2, &tree);
        assert!(!toggled);
        assert_eq!(state.visible_count(), 3);
    }

    #[test]
    fn test_expand_with_specs() {
        let tree = make_tree();
        let mut state = TreeViewState::new();
        state.rebuild(&tree);

        // Expand Auth (index 1) — has 1 NFR + 1 spec precondition = 2 sub-items
        let toggled = state.toggle(1, &tree);
        assert!(toggled);
        // Root + Auth + 2 requirements + Empty = 5
        assert_eq!(state.visible_count(), 5);
        assert!(matches!(&state.visible_items()[2], VisibleItem::Requirement { kind: RequirementKind::Nfr, .. }));
        assert!(matches!(&state.visible_items()[3], VisibleItem::Requirement { kind: RequirementKind::Spec, .. }));
    }

    #[test]
    fn test_feature_index_for_visible_feature() {
        let tree = make_tree();
        let mut state = TreeViewState::new();
        state.rebuild(&tree);

        // Root is feature index 0
        assert_eq!(state.feature_index_for_visible(0, &tree), Some(0));
        // Auth is feature index 1
        assert_eq!(state.feature_index_for_visible(1, &tree), Some(1));
        // Empty is feature index 2
        assert_eq!(state.feature_index_for_visible(2, &tree), Some(2));
    }

    #[test]
    fn test_feature_index_for_visible_requirement() {
        let tree = make_tree();
        let mut state = TreeViewState::new();
        state.rebuild(&tree);

        // Expand root
        state.toggle(0, &tree);
        // Index 1 is an NFR of Root — should map to feature index 0 (Root)
        assert_eq!(state.feature_index_for_visible(1, &tree), Some(0));
        // Index 2 is a Principle of Root — also maps to feature index 0
        assert_eq!(state.feature_index_for_visible(2, &tree), Some(0));
        // Index 3 is Auth — maps to feature index 1
        assert_eq!(state.feature_index_for_visible(3, &tree), Some(1));
    }

    #[test]
    fn test_has_requirements() {
        let tree = make_tree();
        assert!(has_requirements(&tree.root));
        assert!(has_requirements(&tree.root.children[0])); // Auth
        assert!(!has_requirements(&tree.root.children[1])); // Empty
    }

    #[test]
    fn test_requirement_text_nfr() {
        let tree = make_tree();
        let text = requirement_text(&tree.root, &RequirementKind::Nfr, 0);
        assert_eq!(text, "NFR: Write tests");
    }

    #[test]
    fn test_requirement_text_principle() {
        let tree = make_tree();
        let text = requirement_text(&tree.root, &RequirementKind::Principle, 0);
        assert_eq!(text, "PRI: Keep it simple");
    }

    #[test]
    fn test_requirement_text_spec() {
        let tree = make_tree();
        let text = requirement_text(&tree.root.children[0], &RequirementKind::Spec, 0);
        assert_eq!(text, "PRE: valid token");
    }

    #[test]
    fn test_multiple_nodes_expanded() {
        let tree = make_tree();
        let mut state = TreeViewState::new();
        state.rebuild(&tree);

        // Expand both Root and Auth
        state.toggle(0, &tree); // Root expanded: +2 items
        // Now Auth is at index 3
        state.toggle(3, &tree); // Auth expanded: +2 items
        // Root + 2 reqs + Auth + 2 reqs + Empty = 7
        assert_eq!(state.visible_count(), 7);
    }
}
