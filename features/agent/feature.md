---
title: Agent Wrapper
status: done
intent: "Wrap Claude Code CLI as a subprocess and build prompts from tree context"
verification: tests
---

## Description

Spawns Claude Code with -p (headless mode) and --output-format stream-json.
The prompt builder collects intent, specs, NFRs, and principles from the node
and all ancestors via cascading defaults.
