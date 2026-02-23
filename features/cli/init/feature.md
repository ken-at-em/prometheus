---
title: Init Command
status: done
intent: Generate a CLAUDE.md file from the feature tree to bridge human intent and agent behavior
principles: []
specs: null
fr:
  - Generate CLAUDE.md containing project intent, anti-intent, principles, and standards
  - Include a feature tree overview with status indicators
  - Include pm CLI usage instructions
  - Warn if CLAUDE.md exists (require --force to overwrite)
nfr:
  - Output is immediately useful as agent guidance without manual editing
verification: tests
dependencies: []
bugs: []
defaults: null
anti_intent: []
---

## Description

The `pm init` command reads the feature tree and generates a CLAUDE.md file
that serves as agent guidance. It extracts project-level context (intent,
anti-intent, principles, NFRs) and produces a structured document that
any AI agent can use to understand the project.
