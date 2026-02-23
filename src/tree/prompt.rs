use super::node::{Defaults, TreeNode};

/// Build an agent prompt from a tree node and its ancestor context.
///
/// Collects intent, specs, NFRs, and principles from the node and
/// all ancestors (cascading defaults).
pub fn build_prompt(node: &TreeNode, ancestors: &[&TreeNode]) -> String {
    let mut sections = Vec::new();

    // Title and intent
    sections.push(format!("# Task: {}", node.spec.title));
    if let Some(ref intent) = node.spec.intent {
        sections.push(format!("\n## Intent\n\n{}", intent));
    }

    // Description from body
    if !node.body.is_empty() {
        sections.push(format!("\n## Details\n\n{}", node.body));
    }

    // Specs
    if let Some(ref specs) = node.spec.specs {
        let mut spec_section = String::from("\n## Specifications\n");
        if !specs.preconditions.is_empty() {
            spec_section.push_str("\n### Preconditions\n");
            for p in &specs.preconditions {
                spec_section.push_str(&format!("- {}\n", p));
            }
        }
        if !specs.postconditions.is_empty() {
            spec_section.push_str("\n### Postconditions\n");
            for p in &specs.postconditions {
                spec_section.push_str(&format!("- {}\n", p));
            }
        }
        if !specs.invariants.is_empty() {
            spec_section.push_str("\n### Invariants\n");
            for p in &specs.invariants {
                spec_section.push_str(&format!("- {}\n", p));
            }
        }
        sections.push(spec_section);
    }

    // Collect cascading FRs, NFRs, principles, and anti-intent
    let mut all_frs: Vec<&str> = Vec::new();
    let mut all_nfrs: Vec<&str> = Vec::new();
    let mut all_principles: Vec<&str> = Vec::new();
    let mut all_anti_intent: Vec<&str> = Vec::new();

    // Gather from ancestors (root first)
    for ancestor in ancestors {
        // From defaults
        if let Some(ref defaults) = ancestor.spec.defaults {
            collect_defaults(defaults, &mut all_nfrs, &mut all_principles, &mut all_anti_intent);
        }
        // From direct fields
        for fr in &ancestor.spec.fr {
            all_frs.push(fr);
        }
        for nfr in &ancestor.spec.nfr {
            all_nfrs.push(nfr);
        }
        for p in &ancestor.spec.principles {
            all_principles.push(p);
        }
        for a in &ancestor.spec.anti_intent {
            all_anti_intent.push(a);
        }
    }

    // From the node itself (overrides/extends)
    if let Some(ref defaults) = node.spec.defaults {
        collect_defaults(defaults, &mut all_nfrs, &mut all_principles, &mut all_anti_intent);
    }
    for fr in &node.spec.fr {
        all_frs.push(fr);
    }
    for nfr in &node.spec.nfr {
        all_nfrs.push(nfr);
    }
    for p in &node.spec.principles {
        all_principles.push(p);
    }
    for a in &node.spec.anti_intent {
        all_anti_intent.push(a);
    }

    // Deduplicate
    all_frs.dedup();
    all_nfrs.dedup();
    all_principles.dedup();
    all_anti_intent.dedup();

    if !all_anti_intent.is_empty() {
        let mut s = String::from("\n## Anti-Intent\n\nThis feature is explicitly NOT:\n");
        for a in &all_anti_intent {
            s.push_str(&format!("- {}\n", a));
        }
        sections.push(s);
    }

    if !all_principles.is_empty() {
        let mut s = String::from("\n## Principles\n\n");
        for p in &all_principles {
            s.push_str(&format!("- {}\n", p));
        }
        sections.push(s);
    }

    if !all_frs.is_empty() {
        let mut s = String::from("\n## Functional Requirements\n\n");
        for fr in &all_frs {
            s.push_str(&format!("- {}\n", fr));
        }
        sections.push(s);
    }

    if !all_nfrs.is_empty() {
        let mut s = String::from("\n## Non-Functional Requirements\n\n");
        for nfr in &all_nfrs {
            s.push_str(&format!("- {}\n", nfr));
        }
        sections.push(s);
    }

    // Bug context
    if !node.spec.bugs.is_empty() {
        let mut s = String::from("\n## Known Bugs\n\n");
        for bug in &node.spec.bugs {
            s.push_str(&format!("- {}\n", bug));
        }
        sections.push(s);
    }

    sections.join("\n")
}

fn collect_defaults<'a>(
    defaults: &'a Defaults,
    nfrs: &mut Vec<&'a str>,
    principles: &mut Vec<&'a str>,
    anti_intent: &mut Vec<&'a str>,
) {
    for nfr in &defaults.nfr {
        nfrs.push(nfr);
    }
    for p in &defaults.principles {
        principles.push(p);
    }
    for a in &defaults.anti_intent {
        anti_intent.push(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::node::{FeatureSpec, Specs, TreeNode};
    use std::path::PathBuf;

    fn make_node(title: &str, intent: Option<&str>) -> TreeNode {
        TreeNode {
            path: PathBuf::from(format!("{}/intent.md", title)),
            spec: FeatureSpec {
                title: title.to_string(),
                intent: intent.map(String::from),
                ..Default::default()
            },
            body: String::new(),
            children: Vec::new(),
        }
    }

    #[test]
    fn test_basic_prompt() {
        let node = make_node("Build API", Some("Create a REST API"));
        let prompt = build_prompt(&node, &[]);
        assert!(prompt.contains("# Task: Build API"));
        assert!(prompt.contains("Create a REST API"));
    }

    #[test]
    fn test_cascading_nfrs() {
        let mut root = make_node("Root", None);
        root.spec.defaults = Some(Defaults {
            nfr: vec!["Write tests".to_string()],
            principles: vec!["Keep it simple".to_string()],
            verification: None,
            anti_intent: vec![],
        });

        let node = make_node("Feature", Some("Do a thing"));
        let prompt = build_prompt(&node, &[&root]);
        assert!(prompt.contains("Write tests"));
        assert!(prompt.contains("Keep it simple"));
    }

    #[test]
    fn test_cascading_anti_intent() {
        let mut root = make_node("Root", None);
        root.spec.defaults = Some(Defaults {
            nfr: vec![],
            principles: vec![],
            verification: None,
            anti_intent: vec!["Not an IDE".to_string()],
        });
        root.spec.anti_intent = vec!["Not a process framework".to_string()];

        let mut child = make_node("Feature", Some("Do a thing"));
        child.spec.anti_intent = vec!["Not a database".to_string()];

        let prompt = build_prompt(&child, &[&root]);
        assert!(prompt.contains("Anti-Intent"));
        assert!(prompt.contains("Not an IDE"));
        assert!(prompt.contains("Not a process framework"));
        assert!(prompt.contains("Not a database"));
    }

    #[test]
    fn test_specs_in_prompt() {
        let mut node = make_node("Payment", Some("Process payment"));
        node.spec.specs = Some(Specs {
            preconditions: vec!["valid_card(card)".to_string()],
            postconditions: vec!["charge_recorded(ledger)".to_string()],
            invariants: vec!["ledger_total == sum(charges)".to_string()],
        });

        let prompt = build_prompt(&node, &[]);
        assert!(prompt.contains("valid_card(card)"));
        assert!(prompt.contains("charge_recorded(ledger)"));
        assert!(prompt.contains("ledger_total == sum(charges)"));
    }
}
