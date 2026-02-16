---
title: Orchestrator
status: done
intent: "Schedule agent work on pending nodes and verify results"
verification: tests
---

## Description

The orchestrator walks the intent tree, finds eligible nodes (pending/failing with
satisfied dependencies), builds prompts, spawns agents, runs verification, and
updates node status. MVP runs one agent at a time sequentially.
