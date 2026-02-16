# The Intent Tree: Unified Program Representation

## The Problem

Modern software development scatters related information across 6+ disconnected systems:

| Information | Where It Lives Today |
|---|---|
| Intent / goals | Jira tickets, Slack messages, lost prompts |
| Specifications | Scattered docs, or nowhere |
| Code | Git repository |
| Tests | Test files in the repo |
| Proofs / verification | Barely exists for most software |
| Bugs | Issue trackers |
| History / reasoning | Git log messages (inadequate) |
| Non-functional reqs | Confluence pages nobody reads |
| Architecture decisions | ADR files, or tribal knowledge |

An AI agent trying to make a change must reconstruct context from all of these. Usually it can't.

## The Proposal

A single tree-like hierarchy where all of this lives together:

```
Program Root
|-- Intent: "A web service that processes payments"
|-- Principles
|   |-- "Never lose money"
|   |-- "Always audit"
|   +-- "Idempotent operations"
|-- Non-Functional Requirements
|   |-- Latency < 200ms
|   |-- 99.99% uptime
|   +-- PCI-DSS compliant
|-- Functional Requirements
|   |-- process_payment
|   |   |-- Spec: requires valid_card(card) ensures charged(amount)
|   |   |-- Implementation: process_payment.rs
|   |   |-- Verification: PROVEN (Dafny/Z3)
|   |   |-- Prompt History:
|   |   |   |-- v1: "implement payment processing" -> diff_abc
|   |   |   |-- v2: "add retry logic" -> diff_def
|   |   |   +-- v3: "handle currency conversion" -> diff_ghi
|   |   +-- Bugs:
|   |       +-- BUG-42: race condition on concurrent charges (fixed in v2)
|   |-- refund_payment
|   |   |-- Spec: requires valid_charge(id) ensures refunded(id)
|   |   |-- Implementation: refund.rs
|   |   |-- Verification: PROVEN
|   |   +-- Prompt History: ...
|   +-- list_transactions
|       |-- Spec: ensures result is sorted by date
|       |-- Implementation: transactions.rs
|       |-- Verification: PROVEN
|       +-- Prompt History: ...
+-- Infrastructure
    |-- Database schema
    |-- API contracts
    +-- Deployment config
```

## What This Enables for Agents

An agent navigating this tree can:

1. **See intent** behind any piece of code before modifying it
2. **Trace prompt->diff history** to understand how code evolved and why
3. **Check verification status** before and after changes
4. **Know about bugs** that have been found and how they were fixed
5. **Understand constraints** (non-functional reqs) before making changes
6. **Respect principles** that should never be violated
7. **Generate specs** from intent nodes, then generate code from specs
8. **Verify changes** automatically against the spec at that tree node

## Key Design Questions

### What is the format?

Options:
- A structured file format (JSON/TOML tree) checked into version control
- A database (like Dolt) with version-controlled tree structure
- A new file system abstraction
- Code annotations that compile to the tree

### How does it compose?

- Libraries/dependencies would have their own intent trees
- Importing a library = grafting its subtree under yours
- Version conflicts become spec conflicts (detectable via proofs)

### How does version control work?

Each change is a commit against the tree, not just the code:

```
TreeCommit {
  prompt: "Add retry logic to payment processing"
  agent: "claude-opus-4-6"
  parent: abc123
  node: "/payments/process_payment"
  changes: {
    spec_diff: <added retry postcondition>
    code_diff: <implementation changes>
    verification: PROVEN -> PROVEN  // still holds
  }
}
```

### How granular are nodes?

Possible granularities:
- Per module
- Per function
- Per logical capability
- Per user story / feature

Probably: per function for code, per feature for intent, with cross-references.

### How do proofs attach?

Each node with code also has:
- A specification (pre/postconditions)
- A verification status (PROVEN / UNPROVEN / FAILING)
- A proof artifact (the actual Dafny/Lean proof, if it exists)
- A list of properties that are tested-but-not-proven

## Relationship to Existing Work

| Concept | Existing Tool | Gap |
|---|---|---|
| Code versioning | Git | No prompt/intent tracking |
| Data versioning | Dolt | Code, not data |
| Prompt versioning | Langfuse, PromptLayer | Disconnected from code |
| Specifications | Dafny, TLA+ | Not integrated with intent |
| Bug tracking | Jira, Linear | Not attached to code nodes |
| Architecture docs | ADRs, Confluence | Static, not machine-navigable |
| Proof artifacts | Lean, Coq | Not integrated with anything |

The intent tree unifies all of these into one navigable structure.

## Analogy: The DOM for Programs

HTML has the DOM — a tree that represents structure, content, style, and behavior in one navigable object. Browsers, screen readers, and JavaScript all interact with the same tree.

The intent tree is the DOM for programs — a single tree that represents intent, specification, implementation, verification, and history. Agents, humans, and tools all interact with the same tree.
