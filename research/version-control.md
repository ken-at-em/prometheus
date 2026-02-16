# Rethinking Version Control for Agentic Coding

## The Problem

Git tracks **text diffs** — what changed line-by-line. In an agentic world, what matters is:
- **Why** did the code change? (the prompt/intent)
- **Which agent/model** made the change?
- **What was the reasoning chain** that led here?
- **Does the change still satisfy the specification?**

None of this is captured in a traditional git commit.

## Key Voices

### Andrej Karpathy: "Agents Need Diffs"

Diffs are a fundamental primitive for agentic systems — without them, you can't audit what an agent did.
- Source: https://www.dolthub.com/blog/2025-10-30-karpathy-agents-need-diffs/

### DoltHub: Version Control as Foundation for Agentic Workflows

The building blocks of version control — **diff, revert, branch, merge** — are the building blocks of agentic workflows.

Key arguments:
- Diffing makes it immediately clear what an agent did
- Agents can work on isolated branches, audited before merging
- Version control + testing are two of the "three pillars" (alongside a capable model)
- Dolt provides this for databases (Git-for-SQL) with branch/diff/merge at the data layer

Sources:
- https://www.dolthub.com/blog/2025-10-31-agentic-systems-need-version-control/
- https://www.dolthub.com/blog/2025-03-17-dolt-agentic-workflows/
- https://www.dolthub.com/blog/2025-09-08-agentic-ai-three-pillars/

### a16z: Code Becomes a Compiled Artifact

In agent-driven workflows, the source of truth shifts upstream — toward prompts, specs, API contracts, and architectural intent. Code becomes more like a compiled artifact than hand-authored source.

Git becomes an "artifact log" tracking not just what changed, but:
- Which agent or model made a change
- Which sections are protected
- Where human oversight is required

Source: https://a16z.com/nine-emerging-developer-patterns-for-the-ai-era/

## What's Missing: Prompt-Aware Version Control

Nobody has built a version control system where:

1. Each commit is tied to the **prompt/intent** that produced it
2. The model can traverse the full history of **prompt -> diff** pairs
3. You can ask "what was the reasoning chain that led to this code?"
4. Branching and merging happen at the **intent level**, not just text level
5. Verification status is tracked per-commit (did this change break any proofs?)

### Current Prompt Versioning Tools (Partial Solutions)

Tools that version prompts, but disconnected from code:
- Langfuse, Braintrust, PromptLayer, Statsig, Maxim
- They track prompt versions, execution traces, and provenance
- But they don't unify prompt history with code diffs

Source: https://www.braintrust.dev/articles/best-prompt-versioning-tools-2025

## Design Ideas for a New System

A version control system for agentic coding might track:

```
Commit {
  prompt: "Add retry logic to payment processing"
  agent: "claude-opus-4-6"
  parent_commit: abc123
  code_diff: <standard unified diff>
  spec_diff: <changes to formal specifications>
  verification_status: {
    before: VERIFIED,
    after: VERIFIED  // proofs still hold
  }
  intent_node: "/payments/process/retry"  // link to intent tree
}
```

The key insight: version control should track the **full chain** from intent to implementation, not just the text artifacts.
