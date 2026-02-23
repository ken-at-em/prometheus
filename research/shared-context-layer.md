# Prometheus: Shared Context Layer

## Updated Vision

Prometheus is a shared context layer for software teams and AI agents.
It provides a lightweight, recursive feature tree where intent, specs,
and principles are defined once and cascaded to everything below.

Any agent — Claude Code, Codex, or whatever comes next — can read the
tree and understand what to build, what matters, and what constraints
apply. Any teammate can read it and stay aligned.

### Core Identity

- **Not an IDE.** A CLI tool and file format that works with any agent or editor.
- **Not a process framework.** No waterfall gates, no mandatory phases.
  The tree is a living document, not a sequential pipeline.
- **Not heavy ceremony.** No 2000-line PRDs. A feature can be three lines
  or three pages — whatever it needs.
- **Agent-agnostic.** Works with Claude Code, Codex, or whatever comes next.
  Prometheus provides shared context, not an execution runtime.

### What It Is

- A recursive feature tree with inheritance (principles, NFRs cascade parent to child).
- The canonical place where intent, anti-intent, specs, and principles live.
- Lightweight: YAML frontmatter + optional markdown body.
- A CLI tool that humans and agents both use to read and update the tree.

## Anti-Intent

A new field: `anti_intent` — explicit statements about what a feature is NOT,
what it should NOT do, what to avoid. Often just as important as intent.

Example for the root Prometheus feature:

```yaml
intent: "A shared context layer for teams and agents"
anti_intent:
  - "An IDE or editor — must work with any agent or editor"
  - "A process framework — no workflow gates or mandatory phases"
  - "A heavy spec ceremony tool — no 2000-line PRDs"
  - "Tied to a specific agent — agent-agnostic by design"
```

Anti-intent cascades the same way principles do: a parent's anti-intent
provides context to all children. Agents receiving a prompt should see
both what to do and what to avoid.

## Competitive Landscape

### Kiro (AWS)
- IDE-based spec-driven development (VS Code fork)
- 3-phase workflow: requirements.md -> design.md -> tasks.md
- Agent hooks (auto-trigger on file save/commit)
- Praised for: forcing structured thinking, code quality
- Criticized for: IDE lock-in, verbose for small tasks, resource-heavy,
  Claude-only models, pricing concerns
- Fowler/Bockeler analysis: inflates simple bugs into multiple user stories

### GitHub Spec Kit
- Agent-agnostic CLI + templates (Python-based)
- Lives in repo (.specify/ folder), version-controlled
- Workflow: Constitution -> Specify -> Plan -> Tasks -> Implement
- Praised for: agent-agnostic, repo-native, clean workflow
- Criticized for: ~10x slower than just coding, generates 2000+ lines of
  markdown per feature, called "reinvented waterfall", experimental
- Fowler/Bockeler: agents are trained on code not markdown, elaborate
  documentation first is a misuse of the technology

### Augment Intent
- Mac desktop workspace for agent orchestration
- Coordinator -> implementor agents -> verifier agent loop
- Living specs that evolve as agents work
- Heavy, proprietary, Mac-only

### Tessl
- Aspires to "spec-as-source" — humans only edit specs, never code
- Generated code marked "DO NOT EDIT"
- Still in beta, file-level granularity

## Prometheus Differentiators

1. **Recursive tree with inheritance** — no one else does cascading defaults
2. **Lightweight** — YAML frontmatter, not thousands of markdown lines
3. **Agent-agnostic** — CLI tool, not an IDE
4. **Anti-intent** — explicitly captures what something is NOT
5. **No workflow gates** — the tree is a living document, not a pipeline
6. **Dogfoods itself** — the feature tree describes the system being built

## Fowler/Bockeler SDD Levels

1. **Spec-first** — write spec, then code (Kiro, Spec Kit)
2. **Spec-anchored** — maintain spec through evolution (Prometheus fits here)
3. **Spec-as-source** — humans only edit specs, never code (Tessl, aspirational)

Prometheus is spec-anchored: the feature tree is the living source of truth
that evolves with the project, without rigidity or ceremony overhead.
