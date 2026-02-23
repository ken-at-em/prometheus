---
title: Prompt Builder
status: done
intent: Build agent prompts from feature tree nodes with cascading context from ancestors
principles: []
specs: null
fr:
  - Collect intent, specs, FRs, NFRs, principles, and anti-intent from a node
  - Cascade defaults from ancestor nodes (root-first ordering)
  - Deduplicate cascaded values
  - Include bug context when present
nfr:
  - Pure function — no side effects or I/O
verification: tests
dependencies: []
bugs: []
defaults: null
anti_intent: []
---

## Description

The prompt builder takes a tree node and its ancestor chain and produces
a structured markdown prompt containing all relevant context. Used by
agents to understand what they should build and what constraints apply.
