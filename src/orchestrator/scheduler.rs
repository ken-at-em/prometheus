use anyhow::Result;
use std::path::Path;

use crate::agent::{claude, prompt};
use crate::tree::node::{FeatureTree, NodeStatus, TreeNode};
use crate::tree::writer;

use super::verifier;

/// Configuration for the orchestrator scheduler.
pub struct SchedulerConfig {
    pub max_retries: usize,
    pub working_dir: std::path::PathBuf,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            working_dir: std::env::current_dir().unwrap_or_default(),
        }
    }
}

/// Find the next eligible node to work on.
///
/// A node is eligible if:
/// - Its status is `pending` or `failing`
/// - All its dependencies have status `done`
pub fn find_next_eligible<'a>(tree: &'a FeatureTree) -> Option<&'a TreeNode> {
    let all_nodes = tree.all_nodes();

    for node in &all_nodes {
        let status = node.status();
        if !matches!(status, NodeStatus::Pending | NodeStatus::Failing) {
            continue;
        }

        let deps_satisfied = node.spec.dependencies.iter().all(|dep| {
            let dep_path = std::path::Path::new(dep);
            tree.find_by_path(dep_path)
                .map_or(false, |n| matches!(n.status(), NodeStatus::Done))
        });

        if deps_satisfied {
            return Some(node);
        }
    }

    None
}

/// Collect ancestor nodes for a given node (for cascading context).
pub fn collect_ancestors<'a>(tree: &'a FeatureTree, node: &TreeNode) -> Vec<&'a TreeNode> {
    let node_dir = node.path.parent().unwrap_or(Path::new(""));
    let all = tree.all_nodes();

    let mut ancestors = Vec::new();
    let mut current = node_dir.to_path_buf();

    loop {
        let parent = match current.parent() {
            Some(p) => p.to_path_buf(),
            None => break,
        };
        for n in &all {
            if let Some(n_dir) = n.path.parent() {
                if n_dir == parent && !std::ptr::eq(*n, node) {
                    ancestors.push(*n);
                }
            }
        }
        if parent == Path::new("") || parent == Path::new("/") {
            break;
        }
        current = parent;
    }

    ancestors.reverse();
    ancestors
}

/// Run the orchestrator loop once: find next node, run agent, verify.
///
/// Returns Ok(true) if work was done, Ok(false) if no eligible nodes.
pub async fn run_once(tree: &FeatureTree, config: &SchedulerConfig) -> Result<bool> {
    let node = match find_next_eligible(tree) {
        Some(n) => n,
        None => return Ok(false),
    };

    let ancestors = collect_ancestors(tree, node);
    let agent_prompt = prompt::build_prompt(node, &ancestors);

    writer::update_status(&node.path, NodeStatus::InProgress)?;

    let _output = claude::run_claude(
        &agent_prompt,
        &config.working_dir,
        claude::DEFAULT_TOOLS,
    )
    .await?;

    let verification_passed =
        verifier::verify(&node.path, &config.working_dir).await?;

    if verification_passed {
        writer::update_status(&node.path, NodeStatus::Done)?;
        writer::append_prompt_history(
            &node.path,
            "claude-opus-4-6",
            &node.spec.title,
        )?;
    } else {
        writer::update_status(&node.path, NodeStatus::Failing)?;
    }

    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::node::{FeatureSpec, TreeNode};
    use std::path::PathBuf;

    fn make_tree_node(title: &str, status: NodeStatus, deps: Vec<String>) -> TreeNode {
        TreeNode {
            path: PathBuf::from(format!("features/{}/feature.md", title.to_lowercase())),
            spec: FeatureSpec {
                title: title.to_string(),
                status,
                dependencies: deps,
                ..Default::default()
            },
            body: String::new(),
            children: Vec::new(),
        }
    }

    #[test]
    fn test_find_next_eligible_pending() {
        let tree = FeatureTree {
            root: TreeNode {
                path: PathBuf::from("features/feature.md"),
                spec: FeatureSpec {
                    title: "Root".to_string(),
                    status: NodeStatus::Done,
                    ..Default::default()
                },
                body: String::new(),
                children: vec![
                    make_tree_node("Done Feature", NodeStatus::Done, vec![]),
                    make_tree_node("Pending Feature", NodeStatus::Pending, vec![]),
                ],
            },
        };

        let next = find_next_eligible(&tree);
        assert!(next.is_some());
        assert_eq!(next.unwrap().spec.title, "Pending Feature");
    }

    #[test]
    fn test_find_next_skips_blocked() {
        let tree = FeatureTree {
            root: TreeNode {
                path: PathBuf::from("features/feature.md"),
                spec: FeatureSpec {
                    title: "Root".to_string(),
                    status: NodeStatus::Done,
                    ..Default::default()
                },
                body: String::new(),
                children: vec![
                    make_tree_node("A", NodeStatus::Pending, vec![]),
                    make_tree_node(
                        "B",
                        NodeStatus::Pending,
                        vec!["../a".to_string()],
                    ),
                ],
            },
        };

        let next = find_next_eligible(&tree);
        assert!(next.is_some());
        assert_eq!(next.unwrap().spec.title, "A");
    }

    #[test]
    fn test_no_eligible_when_all_done() {
        let tree = FeatureTree {
            root: TreeNode {
                path: PathBuf::from("features/feature.md"),
                spec: FeatureSpec {
                    title: "Root".to_string(),
                    status: NodeStatus::Done,
                    ..Default::default()
                },
                body: String::new(),
                children: vec![make_tree_node("Feature", NodeStatus::Done, vec![])],
            },
        };

        assert!(find_next_eligible(&tree).is_none());
    }
}
