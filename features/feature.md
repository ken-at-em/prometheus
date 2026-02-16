---
title: Prometheus
status: in_progress
intent: "Feature tree orchestration system — define what software should do, agents build it."
defaults:
  verification: tests
  nfr:
    - "Write tests for all public functions"
    - "Organize code into focused modules"
    - "Use idiomatic Rust patterns"
  principles:
    - "Keep functions small and single-purpose"
    - "Prefer simple solutions over clever ones"
    - "Make invalid states unrepresentable"
---

## Description

Prometheus replaces the prompt-driven loop with a tree-driven model:
humans build the feature tree, agents work until verification passes.

Each feature defines what the software should do, with specs, constraints,
and verification criteria. The orchestrator walks the tree, assigns work to
Claude Code agents, verifies results, and updates status.

Prometheus dogfoods itself — this feature tree describes the system being built.
