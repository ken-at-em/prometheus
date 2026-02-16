use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::tree;
use crate::tree::node::{NodeStatus, TreeNode};
use crate::Commands;

/// Resolve the features directory (looks for `features/` in cwd).
fn features_dir() -> Result<PathBuf> {
    let dir = std::env::current_dir()?.join("features");
    Ok(dir)
}

/// Resolve a feature path like "auth/oauth2" to the filesystem directory.
fn resolve_path(feature_path: &str) -> Result<PathBuf> {
    let base = features_dir()?;
    if feature_path == "root" || feature_path == "." {
        Ok(base)
    } else {
        Ok(base.join(feature_path))
    }
}

pub async fn handle(cmd: Commands) -> Result<()> {
    match cmd {
        Commands::List => cmd_list(),
        Commands::Show { path } => cmd_show(&path),
        Commands::Add {
            parent,
            title,
            intent,
        } => cmd_add(parent.as_deref(), &title, intent.as_deref()),
        Commands::Set { path, status } => cmd_set(&path, status.as_deref()),
        Commands::AddPrinciple { path, principle } => cmd_add_principle(&path, &principle),
        Commands::AddNfr { path, nfr } => cmd_add_nfr(&path, &nfr),
        Commands::AddFr { path, fr } => cmd_add_fr(&path, &fr),
        Commands::Remove { path } => cmd_remove(&path),
        Commands::Ui => unreachable!(),
    }
}

fn cmd_list() -> Result<()> {
    let dir = features_dir()?;
    if !dir.exists() {
        println!("No feature tree found. Run `prometheus add --title \"My Project\"` to create one.");
        return Ok(());
    }

    let tree = tree::load_tree(&dir)?;
    print_tree(&tree.root, 0);
    Ok(())
}

fn print_tree(node: &TreeNode, depth: usize) {
    let indent = "  ".repeat(depth);
    let status = match node.status() {
        NodeStatus::Done => "\x1b[32m●\x1b[0m",       // green
        NodeStatus::InProgress => "\x1b[33m◐\x1b[0m",  // yellow
        NodeStatus::Failing => "\x1b[31m✗\x1b[0m",     // red
        NodeStatus::Pending => "\x1b[90m○\x1b[0m",     // gray
    };
    println!("{}{} {} [{}]", indent, status, node.spec.title, node.spec.status);
    for child in &node.children {
        print_tree(child, depth + 1);
    }
}

fn cmd_show(path: &str) -> Result<()> {
    let dir = resolve_path(path)?;
    let feature_file = dir.join("feature.md");

    if !feature_file.exists() {
        anyhow::bail!("No feature found at: {}", path);
    }

    let content = std::fs::read_to_string(&feature_file)?;
    let (spec, body) = tree::node::parse_feature_md(&content)?;

    println!("\x1b[1m{}\x1b[0m", spec.title);
    println!("Status: {}", spec.status);
    if let Some(ref intent) = spec.intent {
        println!("Intent: {}", intent);
    }
    if !spec.principles.is_empty() {
        println!("\nPrinciples:");
        for p in &spec.principles {
            println!("  - {}", p);
        }
    }
    if !spec.fr.is_empty() {
        println!("\nFunctional Requirements:");
        for f in &spec.fr {
            println!("  - {}", f);
        }
    }
    if !spec.nfr.is_empty() {
        println!("\nNon-Functional Requirements:");
        for n in &spec.nfr {
            println!("  - {}", n);
        }
    }
    if let Some(ref specs) = spec.specs {
        if !specs.preconditions.is_empty() || !specs.postconditions.is_empty() || !specs.invariants.is_empty() {
            println!("\nSpecifications:");
            for p in &specs.preconditions {
                println!("  pre:  {}", p);
            }
            for p in &specs.postconditions {
                println!("  post: {}", p);
            }
            for i in &specs.invariants {
                println!("  inv:  {}", i);
            }
        }
    }
    if let Some(ref defaults) = spec.defaults {
        if !defaults.principles.is_empty() || !defaults.nfr.is_empty() {
            println!("\nDefaults (cascade to children):");
            for p in &defaults.principles {
                println!("  principle: {}", p);
            }
            for n in &defaults.nfr {
                println!("  nfr: {}", n);
            }
        }
    }
    if !body.is_empty() {
        println!("\n{}", body);
    }

    Ok(())
}

fn cmd_add(parent: Option<&str>, title: &str, intent: Option<&str>) -> Result<()> {
    let base = features_dir()?;

    // If no parent specified, check if root exists
    let target_dir = match parent {
        Some(p) => {
            let parent_dir = resolve_path(p)?;
            if !parent_dir.join("feature.md").exists() {
                anyhow::bail!("Parent feature not found: {}", p);
            }
            // Create slug from title
            let slug = slugify(title);
            parent_dir.join(slug)
        }
        None => {
            if base.join("feature.md").exists() {
                // Root exists, create a top-level child
                let slug = slugify(title);
                base.join(slug)
            } else {
                // Create root
                base.clone()
            }
        }
    };

    if target_dir.join("feature.md").exists() {
        anyhow::bail!("Feature already exists at: {}", target_dir.display());
    }

    tree::writer::create_node(&target_dir, title, intent)?;
    println!("Created feature: {}", title);
    Ok(())
}

fn cmd_set(path: &str, status: Option<&str>) -> Result<()> {
    let dir = resolve_path(path)?;
    let feature_file = dir.join("feature.md");

    if !feature_file.exists() {
        anyhow::bail!("No feature found at: {}", path);
    }

    if let Some(status_str) = status {
        let status = match status_str {
            "pending" => NodeStatus::Pending,
            "in_progress" => NodeStatus::InProgress,
            "done" => NodeStatus::Done,
            "failing" => NodeStatus::Failing,
            _ => anyhow::bail!("Invalid status: {}. Use: pending, in_progress, done, failing", status_str),
        };
        tree::writer::update_status(&feature_file, status)?;
        println!("Updated {} status to: {}", path, status_str);
    }

    Ok(())
}

fn cmd_add_principle(path: &str, principle: &str) -> Result<()> {
    let dir = resolve_path(path)?;
    let feature_file = dir.join("feature.md");

    if !feature_file.exists() {
        anyhow::bail!("No feature found at: {}", path);
    }

    let content = std::fs::read_to_string(&feature_file)?;
    let (mut spec, body) = tree::node::parse_feature_md(&content)?;

    // If root, add to defaults; otherwise add to node directly
    if path == "root" || path == "." {
        let defaults = spec.defaults.get_or_insert_with(Default::default);
        defaults.principles.push(principle.to_string());
    } else {
        spec.principles.push(principle.to_string());
    }

    let new_content = tree::node::serialize_feature_md(&spec, &body)?;
    std::fs::write(&feature_file, &new_content)?;
    println!("Added principle to {}: {}", path, principle);
    Ok(())
}

fn cmd_add_nfr(path: &str, nfr: &str) -> Result<()> {
    let dir = resolve_path(path)?;
    let feature_file = dir.join("feature.md");

    if !feature_file.exists() {
        anyhow::bail!("No feature found at: {}", path);
    }

    let content = std::fs::read_to_string(&feature_file)?;
    let (mut spec, body) = tree::node::parse_feature_md(&content)?;

    if path == "root" || path == "." {
        let defaults = spec.defaults.get_or_insert_with(Default::default);
        defaults.nfr.push(nfr.to_string());
    } else {
        spec.nfr.push(nfr.to_string());
    }

    let new_content = tree::node::serialize_feature_md(&spec, &body)?;
    std::fs::write(&feature_file, &new_content)?;
    println!("Added NFR to {}: {}", path, nfr);
    Ok(())
}

fn cmd_add_fr(path: &str, fr: &str) -> Result<()> {
    let dir = resolve_path(path)?;
    let feature_file = dir.join("feature.md");

    if !feature_file.exists() {
        anyhow::bail!("No feature found at: {}", path);
    }

    let content = std::fs::read_to_string(&feature_file)?;
    let (mut spec, body) = tree::node::parse_feature_md(&content)?;

    spec.fr.push(fr.to_string());

    let new_content = tree::node::serialize_feature_md(&spec, &body)?;
    std::fs::write(&feature_file, &new_content)?;
    println!("Added FR to {}: {}", path, fr);
    Ok(())
}

fn cmd_remove(path: &str) -> Result<()> {
    if path == "root" || path == "." {
        anyhow::bail!("Cannot remove the root feature. Delete the features/ directory manually.");
    }

    let dir = resolve_path(path)?;
    if !dir.exists() {
        anyhow::bail!("No feature found at: {}", path);
    }

    std::fs::remove_dir_all(&dir)
        .with_context(|| format!("Failed to remove {}", dir.display()))?;
    println!("Removed feature: {}", path);
    Ok(())
}

fn slugify(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
