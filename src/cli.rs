use anyhow::{Context, Result};
use clap::Subcommand;
use std::path::PathBuf;

use crate::tree;
use crate::tree::node::{NodeStatus, TreeNode};

#[derive(Subcommand)]
pub enum Commands {
    /// Launch the interactive TUI viewer
    Ui,
    /// List all features in the tree
    #[command(alias = "ls")]
    List,
    /// Show details of a specific feature
    Show {
        /// Feature path (e.g. "auth" or "auth/oauth2")
        path: String,
    },
    /// Add a new feature to the tree
    Add {
        /// Parent feature path (omit for root-level)
        #[arg(long)]
        parent: Option<String>,
        /// Feature title
        #[arg(long)]
        title: String,
        /// Feature description/intent
        #[arg(long)]
        intent: Option<String>,
        /// Functional requirements (repeatable)
        #[arg(long)]
        fr: Vec<String>,
        /// Non-functional requirements (repeatable)
        #[arg(long)]
        nfr: Vec<String>,
        /// Anti-intent: what this feature is NOT (repeatable)
        #[arg(long)]
        anti_intent: Vec<String>,
    },
    /// Set a feature's status or intent
    Set {
        /// Feature path
        path: String,
        /// New status: pending, in_progress, done, failing
        #[arg(long)]
        status: Option<String>,
        /// New intent description
        #[arg(long)]
        intent: Option<String>,
    },
    /// Add a principle to a feature (or root for project-wide)
    AddPrinciple {
        /// Feature path ("root" for project-wide)
        path: String,
        /// The principle to add
        principle: String,
    },
    /// Add a non-functional requirement to a feature
    AddNfr {
        /// Feature path ("root" for project-wide)
        path: String,
        /// The NFR to add
        nfr: String,
    },
    /// Add a functional requirement to a feature
    AddFr {
        /// Feature path
        path: String,
        /// The functional requirement to add
        fr: String,
    },
    /// Add an anti-intent to a feature (what it is NOT)
    AddAntiIntent {
        /// Feature path ("root" for project-wide)
        path: String,
        /// The anti-intent statement to add
        anti_intent: String,
    },
    /// Remove a feature from the tree
    #[command(alias = "rm")]
    Remove {
        /// Feature path to remove
        path: String,
    },
    /// Lint the feature tree for incomplete or low-quality descriptions
    Lint,
    /// Generate a CLAUDE.md from the feature tree
    Init {
        /// Overwrite existing CLAUDE.md
        #[arg(long)]
        force: bool,
    },
}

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

pub fn handle(cmd: Commands) -> Result<()> {
    match cmd {
        Commands::List => cmd_list(),
        Commands::Show { path } => cmd_show(&path),
        Commands::Add {
            parent,
            title,
            intent,
            fr,
            nfr,
            anti_intent,
        } => cmd_add(parent.as_deref(), &title, intent.as_deref(), &fr, &nfr, &anti_intent),
        Commands::Set { path, status, intent } => cmd_set(&path, status.as_deref(), intent.as_deref()),
        Commands::AddPrinciple { path, principle } => cmd_add_principle(&path, &principle),
        Commands::AddNfr { path, nfr } => cmd_add_nfr(&path, &nfr),
        Commands::AddFr { path, fr } => cmd_add_fr(&path, &fr),
        Commands::AddAntiIntent { path, anti_intent } => cmd_add_anti_intent(&path, &anti_intent),
        Commands::Remove { path } => cmd_remove(&path),
        Commands::Lint => cmd_lint(),
        Commands::Init { force } => cmd_init(force),
        Commands::Ui => crate::tui::run(),
    }
}

fn cmd_list() -> Result<()> {
    let dir = features_dir()?;
    if !dir.exists() {
        println!("No feature tree found. Run `pm add --title \"My Project\"` to create one.");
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
    if !spec.anti_intent.is_empty() {
        println!("\nAnti-Intent (what this is NOT):");
        for a in &spec.anti_intent {
            println!("  - {}", a);
        }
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
        if !defaults.principles.is_empty() || !defaults.nfr.is_empty() || !defaults.anti_intent.is_empty() {
            println!("\nDefaults (cascade to children):");
            for p in &defaults.principles {
                println!("  principle: {}", p);
            }
            for a in &defaults.anti_intent {
                println!("  anti-intent: {}", a);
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

fn cmd_add(parent: Option<&str>, title: &str, intent: Option<&str>, frs: &[String], nfrs: &[String], anti_intents: &[String]) -> Result<()> {
    if intent.is_none() {
        anyhow::bail!(
            "Missing --intent. Every feature needs a reason to exist.\n  \
             hint: pm add --title \"{}\" --intent \"Describe what this feature does\"",
            title
        );
    }
    if frs.is_empty() && nfrs.is_empty() {
        anyhow::bail!(
            "At least one --fr or --nfr is required. What should this feature do, or how well?\n  \
             hint: pm add --title \"{}\" --intent \"...\" --fr \"What it must do\"",
            title
        );
    }

    let base = features_dir()?;

    // If no parent specified, check if root exists
    let target_dir = match parent {
        Some(p) => {
            let parent_dir = resolve_path(p)?;
            if !parent_dir.join("feature.md").exists() {
                anyhow::bail!("Parent feature not found: {}", p);
            }
            let slug = slugify(title);
            parent_dir.join(slug)
        }
        None => {
            if base.join("feature.md").exists() {
                let slug = slugify(title);
                base.join(slug)
            } else {
                base.clone()
            }
        }
    };

    if target_dir.join("feature.md").exists() {
        anyhow::bail!("Feature already exists at: {}", target_dir.display());
    }

    tree::writer::create_node(&target_dir, title, intent)?;

    // Apply inline FRs, NFRs, and anti-intents
    let feature_file = target_dir.join("feature.md");
    if !frs.is_empty() || !nfrs.is_empty() || !anti_intents.is_empty() {
        let content = std::fs::read_to_string(&feature_file)?;
        let (mut spec, body) = tree::node::parse_feature_md(&content)?;
        for fr in frs {
            spec.fr.push(fr.clone());
        }
        for nfr in nfrs {
            spec.nfr.push(nfr.clone());
        }
        for ai in anti_intents {
            spec.anti_intent.push(ai.clone());
        }
        let new_content = tree::node::serialize_feature_md(&spec, &body)?;
        std::fs::write(&feature_file, &new_content)?;
    }

    println!("Created feature: {}", title);
    Ok(())
}

fn cmd_set(path: &str, status: Option<&str>, intent: Option<&str>) -> Result<()> {
    let dir = resolve_path(path)?;
    let feature_file = dir.join("feature.md");

    if !feature_file.exists() {
        anyhow::bail!("No feature found at: {}", path);
    }

    if let Some(status_str) = status {
        let new_status = match status_str {
            "pending" => NodeStatus::Pending,
            "in_progress" => NodeStatus::InProgress,
            "done" => NodeStatus::Done,
            "failing" => NodeStatus::Failing,
            _ => anyhow::bail!("Invalid status: {}. Use: pending, in_progress, done, failing", status_str),
        };
        tree::writer::update_status(&feature_file, new_status)?;
        println!("Updated {} status to: {}", path, status_str);
    }

    if let Some(intent_str) = intent {
        let content = std::fs::read_to_string(&feature_file)?;
        let (mut spec, body) = tree::node::parse_feature_md(&content)?;
        spec.intent = Some(intent_str.to_string());
        let new_content = tree::node::serialize_feature_md(&spec, &body)?;
        std::fs::write(&feature_file, &new_content)?;
        println!("Updated {} intent.", path);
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

fn cmd_add_anti_intent(path: &str, anti_intent: &str) -> Result<()> {
    let dir = resolve_path(path)?;
    let feature_file = dir.join("feature.md");

    if !feature_file.exists() {
        anyhow::bail!("No feature found at: {}", path);
    }

    let content = std::fs::read_to_string(&feature_file)?;
    let (mut spec, body) = tree::node::parse_feature_md(&content)?;

    // If root, add to defaults (cascades to children); otherwise add directly
    if path == "root" || path == "." {
        let defaults = spec.defaults.get_or_insert_with(Default::default);
        defaults.anti_intent.push(anti_intent.to_string());
    } else {
        spec.anti_intent.push(anti_intent.to_string());
    }

    let new_content = tree::node::serialize_feature_md(&spec, &body)?;
    std::fs::write(&feature_file, &new_content)?;
    println!("Added anti-intent to {}: {}", path, anti_intent);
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

// --- Lint ---

enum Severity {
    Warning,
    Error,
}

struct LintViolation {
    path: String,
    rule: &'static str,
    severity: Severity,
    message: String,
}

fn lint_rules(node: &TreeNode, path: &str) -> Vec<LintViolation> {
    let mut violations = Vec::new();

    // Rule: missing intent
    if node.spec.intent.is_none() || node.spec.intent.as_deref() == Some("") {
        violations.push(LintViolation {
            path: path.to_string(),
            rule: "missing-intent",
            severity: Severity::Error,
            message: "Feature has no intent".to_string(),
        });
    }

    // Rule: root feature should have anti-intent
    if path == "root" {
        let has_direct = !node.spec.anti_intent.is_empty();
        let has_default = node.spec.defaults.as_ref()
            .map_or(false, |d| !d.anti_intent.is_empty());
        if !has_direct && !has_default {
            violations.push(LintViolation {
                path: path.to_string(),
                rule: "no-anti-intent",
                severity: Severity::Warning,
                message: "Root feature has no anti-intent (what the project is NOT)".to_string(),
            });
        }
    }

    // Rule: leaf nodes must have at least one FR or NFR
    // Parent nodes are containers — their job is context, not requirements
    if node.children.is_empty() && node.spec.fr.is_empty() && node.spec.nfr.is_empty() {
        violations.push(LintViolation {
            path: path.to_string(),
            rule: "no-requirements",
            severity: Severity::Error,
            message: "Feature has no functional or non-functional requirements".to_string(),
        });
    }

    violations
}

fn collect_lint(node: &TreeNode, path: &str, out: &mut Vec<LintViolation>) {
    out.extend(lint_rules(node, path));
    for child in &node.children {
        let child_path = if path == "root" {
            child.spec.title.to_lowercase().replace(' ', "-")
        } else {
            format!("{}/{}", path, child.spec.title.to_lowercase().replace(' ', "-"))
        };
        collect_lint(child, &child_path, out);
    }
}

fn cmd_lint() -> Result<()> {
    let dir = features_dir()?;
    if !dir.exists() {
        anyhow::bail!("No feature tree found.");
    }

    let feature_tree = tree::load_tree(&dir)?;
    let mut violations = Vec::new();
    collect_lint(&feature_tree.root, "root", &mut violations);

    if violations.is_empty() {
        println!("\x1b[32m✓\x1b[0m All features pass lint checks.");
        return Ok(());
    }

    let mut has_errors = false;
    for v in &violations {
        let (icon, color) = match v.severity {
            Severity::Error => { has_errors = true; ("error", "\x1b[31m") }
            Severity::Warning => ("warn ", "\x1b[33m"),
        };
        println!("{}{}\x1b[0m [{}] {}: {}", color, icon, v.rule, v.path, v.message);
    }

    let error_count = violations.iter().filter(|v| matches!(v.severity, Severity::Error)).count();
    let warn_count = violations.iter().filter(|v| matches!(v.severity, Severity::Warning)).count();
    println!("\n{} error(s), {} warning(s)", error_count, warn_count);

    if has_errors {
        std::process::exit(1);
    }

    Ok(())
}

// --- Init (CLAUDE.md generation) ---

fn cmd_init(force: bool) -> Result<()> {
    let dir = features_dir()?;
    if !dir.exists() {
        anyhow::bail!("No feature tree found. Create a feature tree first with `pm add`.");
    }

    let output_path = std::env::current_dir()?.join("CLAUDE.md");
    if output_path.exists() && !force {
        anyhow::bail!(
            "CLAUDE.md already exists. Use `pm init --force` to overwrite."
        );
    }

    let feature_tree = tree::load_tree(&dir)?;
    let root = &feature_tree.root;

    let mut out = String::new();

    // Project title and intent
    out.push_str(&format!("# {}\n\n", root.spec.title));
    if let Some(ref intent) = root.spec.intent {
        out.push_str(&format!("{}\n\n", intent));
    }

    // Anti-intent
    let mut anti_intents: Vec<&str> = Vec::new();
    for a in &root.spec.anti_intent {
        anti_intents.push(a);
    }
    if let Some(ref defaults) = root.spec.defaults {
        for a in &defaults.anti_intent {
            anti_intents.push(a);
        }
    }
    if !anti_intents.is_empty() {
        out.push_str("## This project is NOT\n\n");
        for a in &anti_intents {
            out.push_str(&format!("- {}\n", a));
        }
        out.push('\n');
    }

    // Cascading principles
    let mut principles: Vec<&str> = Vec::new();
    for p in &root.spec.principles {
        principles.push(p);
    }
    if let Some(ref defaults) = root.spec.defaults {
        for p in &defaults.principles {
            principles.push(p);
        }
    }
    if !principles.is_empty() {
        out.push_str("## Principles\n\n");
        for p in &principles {
            out.push_str(&format!("- {}\n", p));
        }
        out.push('\n');
    }

    // Cascading NFRs
    let mut nfrs: Vec<&str> = Vec::new();
    for n in &root.spec.nfr {
        nfrs.push(n);
    }
    if let Some(ref defaults) = root.spec.defaults {
        for n in &defaults.nfr {
            nfrs.push(n);
        }
    }
    if !nfrs.is_empty() {
        out.push_str("## Standards\n\n");
        for n in &nfrs {
            out.push_str(&format!("- {}\n", n));
        }
        out.push('\n');
    }

    // Feature tree overview
    out.push_str("## Feature Tree\n\n");
    out.push_str("The project is organized as a feature tree in `features/`. ");
    out.push_str("Each feature has a `feature.md` with intent, requirements, and status.\n\n");
    write_tree_overview(&mut out, root, 0);
    out.push('\n');

    // CLI usage
    out.push_str("## Managing the Feature Tree\n\n");
    out.push_str("Use the `pm` CLI to manage features:\n\n");
    out.push_str("```\n");
    out.push_str("pm list                              # Show the full feature tree\n");
    out.push_str("pm show <path>                       # Show feature details\n");
    out.push_str("pm add --title \"Name\" --intent \"...\" --fr \"...\"  # Add a feature\n");
    out.push_str("pm set <path> --status <status>      # Update status\n");
    out.push_str("pm add-principle <path> \"principle\"   # Add a principle\n");
    out.push_str("pm add-fr <path> \"requirement\"       # Add a functional requirement\n");
    out.push_str("pm add-nfr <path> \"requirement\"      # Add a non-functional requirement\n");
    out.push_str("pm lint                              # Check tree quality\n");
    out.push_str("pm init                              # Regenerate this file\n");
    out.push_str("```\n\n");
    out.push_str("Use `pv` to launch the read-only TUI viewer.\n");

    std::fs::write(&output_path, &out)?;
    println!("Generated CLAUDE.md from feature tree.");
    Ok(())
}

fn write_tree_overview(out: &mut String, node: &TreeNode, depth: usize) {
    let indent = "  ".repeat(depth);
    let status_icon = match node.status() {
        NodeStatus::Done => "[done]",
        NodeStatus::InProgress => "[in progress]",
        NodeStatus::Failing => "[failing]",
        NodeStatus::Pending => "[pending]",
    };
    out.push_str(&format!("{}- **{}** {}", indent, node.spec.title, status_icon));
    if let Some(ref intent) = node.spec.intent {
        out.push_str(&format!(" — {}", intent));
    }
    out.push('\n');
    for child in &node.children {
        write_tree_overview(out, child, depth + 1);
    }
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
