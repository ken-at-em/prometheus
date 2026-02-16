# New Language Research

Research notes for designing a programming language/toolchain for the agentic coding era.

## Research Files

| File | Topic |
|---|---|
| [landscape.md](./landscape.md) | Overview of languages being built for agentic coding |
| [version-control.md](./version-control.md) | Rethinking version control for AI-native workflows |
| [formal-verification.md](./formal-verification.md) | How formal verification works, tools, and the Dafny ecosystem |
| [prometheus-dissect-restore.md](./prometheus-dissect-restore.md) | The Prometheus system and Dissect-and-Restore technique |
| [verification-by-domain.md](./verification-by-domain.md) | How proofs apply to GUIs, ETL, and other complex domains |
| [intent-tree.md](./intent-tree.md) | The unified intent/spec/code/proof tree concept |
| [autonomous-execution.md](./autonomous-execution.md) | The tree replaces prompting — agents work until verified |
| [agents-replace-software.md](./agents-replace-software.md) | Predictions: agents replace apps, SaaS dies, GenUI rises |
| [link-catalog.md](./link-catalog.md) | Consolidated catalog of all 47 source links with synopses |
| [open-questions.md](./open-questions.md) | Unresolved design questions and areas for further research |

## Key Thesis

Current software development scatters intent, specifications, code, tests, bugs, and history across disconnected systems (git, Jira, test suites, docs, CI, monitoring). In an agentic world, these should be unified into a single navigable structure — a tree-like hierarchy where:

1. **Intent** (prompts/goals) is the root
2. **Specifications** (formal contracts) are derived from intent
3. **Code** is a generated artifact satisfying those specs
4. **Proofs/verification** confirm the code meets its specs
5. **Version history** tracks prompt-to-diff mappings across all iterations
6. **Bugs and issues** are attached to the nodes they affect

The agent navigates this tree as its primary interface to a codebase.
