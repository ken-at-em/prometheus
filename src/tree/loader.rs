use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::node::{parse_feature_md, FeatureTree, TreeNode};

/// Load the feature tree from a root directory.
///
/// Walks the filesystem starting at `root_dir`, finds all `feature.md` files,
/// parses them, and assembles them into a hierarchical tree based on directory structure.
pub fn load_tree(root_dir: &Path) -> Result<FeatureTree> {
    let root_feature = root_dir.join("feature.md");
    if !root_feature.exists() {
        anyhow::bail!(
            "No feature.md found at root: {}",
            root_feature.display()
        );
    }

    let mut root = load_node(&root_feature)?;

    // Collect all child feature.md files
    let mut child_nodes: HashMap<PathBuf, TreeNode> = HashMap::new();

    for entry in walkdir::WalkDir::new(root_dir)
        .min_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_name() == "feature.md" {
            let node = load_node(entry.path())?;
            let dir = entry
                .path()
                .parent()
                .unwrap_or(root_dir)
                .to_path_buf();
            child_nodes.insert(dir, node);
        }
    }

    // Build tree structure by assigning children to parents
    assemble_children(&mut root, root_dir, &mut child_nodes);

    Ok(FeatureTree { root })
}

fn load_node(feature_path: &Path) -> Result<TreeNode> {
    let content = std::fs::read_to_string(feature_path)
        .with_context(|| format!("Failed to read {}", feature_path.display()))?;
    let (frontmatter, body) = parse_feature_md(&content)
        .with_context(|| format!("Failed to parse {}", feature_path.display()))?;

    Ok(TreeNode {
        path: feature_path.to_path_buf(),
        spec: frontmatter,
        body,
        children: Vec::new(),
    })
}

fn assemble_children(
    parent: &mut TreeNode,
    parent_dir: &Path,
    nodes: &mut HashMap<PathBuf, TreeNode>,
) {
    let child_dirs: Vec<PathBuf> = nodes
        .keys()
        .filter(|dir| dir.parent() == Some(parent_dir))
        .cloned()
        .collect();

    for child_dir in child_dirs {
        if let Some(mut child_node) = nodes.remove(&child_dir) {
            assemble_children(&mut child_node, &child_dir, nodes);
            parent.children.push(child_node);
        }
    }

    // Sort children by name for consistent ordering
    parent.children.sort_by(|a, b| a.name().cmp(b.name()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_feature(dir: &Path, content: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("feature.md"), content).unwrap();
    }

    #[test]
    fn test_load_single_node() {
        let tmp = TempDir::new().unwrap();
        create_feature(
            tmp.path(),
            r#"---
title: Root
status: pending
---

Root node.
"#,
        );

        let tree = load_tree(tmp.path()).unwrap();
        assert_eq!(tree.root.spec.title, "Root");
        assert!(tree.root.children.is_empty());
    }

    #[test]
    fn test_load_nested_tree() {
        let tmp = TempDir::new().unwrap();
        create_feature(
            tmp.path(),
            r#"---
title: Root
status: pending
---
"#,
        );
        create_feature(
            &tmp.path().join("child-a"),
            r#"---
title: Child A
status: done
---
"#,
        );
        create_feature(
            &tmp.path().join("child-b"),
            r#"---
title: Child B
status: pending
---
"#,
        );
        create_feature(
            &tmp.path().join("child-a").join("grandchild"),
            r#"---
title: Grandchild
status: failing
---
"#,
        );

        let tree = load_tree(tmp.path()).unwrap();
        assert_eq!(tree.root.spec.title, "Root");
        assert_eq!(tree.root.children.len(), 2);
        assert_eq!(tree.root.children[0].spec.title, "Child A");
        assert_eq!(tree.root.children[1].spec.title, "Child B");
        assert_eq!(tree.root.children[0].children.len(), 1);
        assert_eq!(
            tree.root.children[0].children[0].spec.title,
            "Grandchild"
        );
    }

    #[test]
    fn test_all_nodes() {
        let tmp = TempDir::new().unwrap();
        create_feature(
            tmp.path(),
            r#"---
title: Root
---
"#,
        );
        create_feature(
            &tmp.path().join("a"),
            r#"---
title: A
---
"#,
        );
        create_feature(
            &tmp.path().join("b"),
            r#"---
title: B
---
"#,
        );

        let tree = load_tree(tmp.path()).unwrap();
        let all = tree.all_nodes();
        assert_eq!(all.len(), 3);
    }

    #[test]
    fn test_no_root_feature_error() {
        let tmp = TempDir::new().unwrap();
        assert!(load_tree(tmp.path()).is_err());
    }
}
