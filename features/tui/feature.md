---
title: Viewer (pv)
status: in_progress
intent: Read-only TUI viewer for browsing the feature tree — navigate nodes, view details, and see status at a glance
principles: []
specs: null
fr:
  - Display the full feature tree with expand/collapse navigation
  - Show feature details (intent, FRs, NFRs, specs, status) when a node is selected
  - Color nodes by status — green (done), yellow (in_progress), red (failing), gray (pending)
  - Keyboard navigation — arrow keys to move, Enter/Space to expand/collapse, q to quit
nfr:
  - Launches instantly (no network calls, no agent startup)
  - Works on standard 80x24 terminals
  - Read-only — does not modify feature files
verification: tests
dependencies: []
bugs: []
defaults: null
anti_intent: []
---

## Description

A read-only ratatui + crossterm viewer for the Prometheus feature tree. Single-screen
layout showing the tree on the left with node details on the right. No chat, no agent
integration — just a fast way to browse the project structure.
