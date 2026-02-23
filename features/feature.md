---
title: Prometheus
status: in_progress
intent: A shared context layer for teams and agents — the canonical place where intent, specs, and principles live.
principles: []
specs: null
fr: []
nfr: []
verification: null
dependencies: []
bugs: []
anti_intent: []
defaults:
  verification: tests
  nfr:
  - Write tests for all public functions
  - Organize code into focused modules
  - Use idiomatic Rust patterns
  principles:
  - Keep functions small and single-purpose
  - Prefer simple solutions over clever ones
  - Make invalid states unrepresentable
  anti_intent:
  - An IDE or editor — must work with any agent or editor
  - A process framework — no workflow gates or mandatory phases
  - A heavy spec ceremony tool — no 2000-line PRDs
  - Tied to a specific agent — agent-agnostic by design
  - An agent runner or orchestrator — it provides context, not execution
---

## Description

Prometheus is a shared context layer: humans build the feature tree,
agents read it for guidance. It bridges human intent and agent behavior
through structured feature specs and CLAUDE.md generation.

Two binaries:
- `pm` — CLI for managing the feature tree (add, show, lint, init)
- `pv` — read-only TUI viewer for browsing the tree

Prometheus dogfoods itself — this feature tree describes the system being built.
