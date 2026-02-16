---
title: Terminal UI
status: in_progress
intent: Provide a TUI for navigating the intent tree and monitoring agent progress
principles: []
specs: null
nfr: []
verification: tests
dependencies: []
bugs: []
defaults: null
---

## Description

Built with ratatui + crossterm. Two modes toggled with Tab:

- BUILD mode: Navigate tree, view/edit node details
- RUN mode: Trigger orchestrator, monitor agent output with status colors

Tree nodes are colored by status: green (done), yellow (in_progress), red (failing),
gray (pending).
