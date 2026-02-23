use anyhow::{Context, Result};
use std::path::Path;

use super::node::{serialize_feature_md, FeatureSpec, NodeStatus};

/// Create a new feature node at the given directory path.
///
/// Creates the directory and writes a feature.md with the given title and intent.
pub fn create_node(dir: &Path, title: &str, intent: Option<&str>) -> Result<()> {
    std::fs::create_dir_all(dir)
        .with_context(|| format!("Failed to create directory: {}", dir.display()))?;

    let spec = FeatureSpec {
        title: title.to_string(),
        intent: intent.map(|s| s.to_string()),
        ..Default::default()
    };

    let body = format!("## Description\n\n{}", intent.unwrap_or("TODO"));
    let content = serialize_feature_md(&spec, &body)?;

    let feature_path = dir.join("feature.md");
    std::fs::write(&feature_path, &content)
        .with_context(|| format!("Failed to write {}", feature_path.display()))?;

    Ok(())
}

/// Update the status of an existing feature node.
pub fn update_status(feature_path: &Path, status: NodeStatus) -> Result<()> {
    let content = std::fs::read_to_string(feature_path)
        .with_context(|| format!("Failed to read {}", feature_path.display()))?;

    let (mut spec, body) = super::node::parse_feature_md(&content)?;
    spec.status = status;

    let new_content = serialize_feature_md(&spec, &body)?;
    std::fs::write(feature_path, &new_content)
        .with_context(|| format!("Failed to write {}", feature_path.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_create_node() {
        let tmp = TempDir::new().unwrap();
        let node_dir = tmp.path().join("my-feature");
        create_node(&node_dir, "My Feature", Some("Build something cool")).unwrap();

        let feature_path = node_dir.join("feature.md");
        assert!(feature_path.exists());

        let content = std::fs::read_to_string(&feature_path).unwrap();
        assert!(content.contains("title: My Feature"));
        assert!(content.contains("Build something cool"));
    }

    #[test]
    fn test_update_status() {
        let tmp = TempDir::new().unwrap();
        let node_dir = tmp.path();
        create_node(node_dir, "Test", None).unwrap();

        let feature_path = node_dir.join("feature.md");
        update_status(&feature_path, NodeStatus::Done).unwrap();

        let content = std::fs::read_to_string(&feature_path).unwrap();
        assert!(content.contains("done"));
    }
}
