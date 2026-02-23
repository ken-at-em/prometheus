use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum NodeStatus {
    Pending,
    InProgress,
    Done,
    Failing,
}

impl Default for NodeStatus {
    fn default() -> Self {
        Self::Pending
    }
}

impl std::fmt::Display for NodeStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending => write!(f, "pending"),
            Self::InProgress => write!(f, "in_progress"),
            Self::Done => write!(f, "done"),
            Self::Failing => write!(f, "failing"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VerificationMethod {
    Tests,
    Contracts,
    Proofs,
}

impl Default for VerificationMethod {
    fn default() -> Self {
        Self::Tests
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Specs {
    #[serde(default)]
    pub preconditions: Vec<String>,
    #[serde(default)]
    pub postconditions: Vec<String>,
    #[serde(default)]
    pub invariants: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Defaults {
    #[serde(default)]
    pub verification: Option<VerificationMethod>,
    #[serde(default)]
    pub nfr: Vec<String>,
    #[serde(default)]
    pub principles: Vec<String>,
    #[serde(default)]
    pub anti_intent: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FeatureSpec {
    pub title: String,
    #[serde(default)]
    pub status: NodeStatus,
    #[serde(default)]
    pub intent: Option<String>,
    #[serde(default)]
    pub principles: Vec<String>,
    #[serde(default)]
    pub specs: Option<Specs>,
    #[serde(default)]
    pub fr: Vec<String>,
    #[serde(default)]
    pub nfr: Vec<String>,
    #[serde(default)]
    pub verification: Option<VerificationMethod>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub bugs: Vec<String>,
    #[serde(default)]
    pub anti_intent: Vec<String>,
    #[serde(default)]
    pub defaults: Option<Defaults>,
}

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub path: PathBuf,
    pub spec: FeatureSpec,
    pub body: String,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn name(&self) -> &str {
        self.path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("root")
    }

    pub fn status(&self) -> &NodeStatus {
        &self.spec.status
    }
}

/// The full feature tree rooted at a directory.
#[derive(Debug)]
pub struct FeatureTree {
    pub root: TreeNode,
}

impl FeatureTree {
    /// Collect all nodes as a flat list of references.
    pub fn all_nodes(&self) -> Vec<&TreeNode> {
        let mut result = Vec::new();
        collect_nodes(&self.root, &mut result);
        result
    }

    /// Find a node by its directory path (relative to feature root).
    pub fn find_by_path(&self, path: &std::path::Path) -> Option<&TreeNode> {
        self.all_nodes()
            .into_iter()
            .find(|n| n.path.parent().map_or(false, |p| p.ends_with(path)))
    }
}

fn collect_nodes<'a>(node: &'a TreeNode, result: &mut Vec<&'a TreeNode>) {
    result.push(node);
    for child in &node.children {
        collect_nodes(child, result);
    }
}

/// Parse a feature.md file into spec + body.
pub fn parse_feature_md(content: &str) -> Result<(FeatureSpec, String)> {
    let content = content.trim();

    if !content.starts_with("---") {
        anyhow::bail!("feature.md must start with YAML spec header (---)");
    }

    let after_first = &content[3..];
    let end = after_first
        .find("\n---")
        .context("No closing --- for YAML spec header")?;

    let yaml_str = &after_first[..end];
    let body_start = end + 4; // skip \n---
    let body = if body_start < after_first.len() {
        after_first[body_start..].trim().to_string()
    } else {
        String::new()
    };

    let spec: FeatureSpec =
        serde_yaml::from_str(yaml_str).context("Failed to parse YAML spec header")?;

    Ok((spec, body))
}

/// Serialize spec + body back to feature.md format.
pub fn serialize_feature_md(spec: &FeatureSpec, body: &str) -> Result<String> {
    let yaml = serde_yaml::to_string(spec).context("Failed to serialize spec")?;
    let mut result = String::new();
    result.push_str("---\n");
    result.push_str(&yaml);
    result.push_str("---\n");
    if !body.is_empty() {
        result.push('\n');
        result.push_str(body);
        result.push('\n');
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic_frontmatter() {
        let content = r#"---
title: Test Node
status: pending
intent: "Do something useful"
principles:
  - "Keep it simple"
nfr:
  - "latency < 100ms"
verification: tests
---

## Description

This is a test node.
"#;
        let (fm, body) = parse_feature_md(content).unwrap();
        assert_eq!(fm.title, "Test Node");
        assert_eq!(fm.status, NodeStatus::Pending);
        assert_eq!(fm.intent.as_deref(), Some("Do something useful"));
        assert_eq!(fm.principles, vec!["Keep it simple"]);
        assert_eq!(fm.nfr, vec!["latency < 100ms"]);
        assert!(matches!(fm.verification, Some(VerificationMethod::Tests)));
        assert!(body.contains("This is a test node."));
    }

    #[test]
    fn test_parse_with_specs() {
        let content = r#"---
title: Payment
status: done
specs:
  preconditions:
    - "valid_card(card)"
  postconditions:
    - "charge_recorded(ledger)"
  invariants:
    - "ledger_total == sum(charges)"
---
"#;
        let (fm, _) = parse_feature_md(content).unwrap();
        let specs = fm.specs.unwrap();
        assert_eq!(specs.preconditions, vec!["valid_card(card)"]);
        assert_eq!(specs.postconditions, vec!["charge_recorded(ledger)"]);
        assert_eq!(specs.invariants, vec!["ledger_total == sum(charges)"]);
    }

    #[test]
    fn test_parse_with_defaults() {
        let content = r#"---
title: Root
defaults:
  verification: tests
  nfr:
    - "Write tests"
  principles:
    - "Keep functions small"
---
"#;
        let (fm, _) = parse_feature_md(content).unwrap();
        let defaults = fm.defaults.unwrap();
        assert!(matches!(
            defaults.verification,
            Some(VerificationMethod::Tests)
        ));
        assert_eq!(defaults.nfr, vec!["Write tests"]);
        assert_eq!(defaults.principles, vec!["Keep functions small"]);
    }

    #[test]
    fn test_roundtrip() {
        let fm = FeatureSpec {
            title: "Test".into(),
            status: NodeStatus::InProgress,
            intent: Some("Do stuff".into()),
            ..Default::default()
        };
        let body = "## Description\n\nHello world.";
        let serialized = serialize_feature_md(&fm, body).unwrap();
        let (fm2, body2) = parse_feature_md(&serialized).unwrap();
        assert_eq!(fm.title, fm2.title);
        assert_eq!(fm.status, fm2.status);
        assert_eq!(fm.intent, fm2.intent);
        assert!(body2.contains("Hello world."));
    }

    #[test]
    fn test_parse_with_anti_intent() {
        let content = r#"---
title: Root
intent: "Build the thing"
anti_intent:
  - "Not an IDE"
  - "Not a process framework"
defaults:
  anti_intent:
    - "Never tied to a specific agent"
  principles:
    - "Keep it simple"
---
"#;
        let (fm, _) = parse_feature_md(content).unwrap();
        assert_eq!(fm.anti_intent, vec!["Not an IDE", "Not a process framework"]);
        let defaults = fm.defaults.unwrap();
        assert_eq!(defaults.anti_intent, vec!["Never tied to a specific agent"]);
    }

    #[test]
    fn test_roundtrip_anti_intent() {
        let fm = FeatureSpec {
            title: "Test".into(),
            status: NodeStatus::Pending,
            intent: Some("Do stuff".into()),
            anti_intent: vec!["Not X".into(), "Not Y".into()],
            ..Default::default()
        };
        let body = "";
        let serialized = serialize_feature_md(&fm, body).unwrap();
        let (fm2, _) = parse_feature_md(&serialized).unwrap();
        assert_eq!(fm2.anti_intent, vec!["Not X", "Not Y"]);
    }

    #[test]
    fn test_no_frontmatter_error() {
        let content = "# Just markdown\n\nNo frontmatter here.";
        assert!(parse_feature_md(content).is_err());
    }

    #[test]
    fn test_status_display() {
        assert_eq!(NodeStatus::Pending.to_string(), "pending");
        assert_eq!(NodeStatus::InProgress.to_string(), "in_progress");
        assert_eq!(NodeStatus::Done.to_string(), "done");
        assert_eq!(NodeStatus::Failing.to_string(), "failing");
    }
}
