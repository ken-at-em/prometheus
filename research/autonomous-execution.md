# Autonomous Execution: The Tree Replaces Prompting

## Core Thesis

If the intent tree is sufficiently detailed — with formal specifications, principles, and requirements — then agents should work autonomously and continuously until the entire tree is satisfied. No prompting loop. No human-in-the-loop for each step. The tree IS the instruction.

"Done" is defined by verification, not by a human saying "looks good."

## The Evolution

```
Era 1 - Manual:        Human writes all code
Era 2 - Assisted:      Human prompts, AI suggests, human accepts
Era 3 - Agentic:       Human prompts, AI executes, human reviews
Era 4 - Spec-driven:   Human writes specs, AI implements + tests
Era 5 - Tree-driven:   Human builds intent tree, AI works until verified
```

We're mostly at Era 3, with early Era 4 tools appearing. Era 5 is the target.

## Existing Approaches (Partial Solutions)

### Ralph Wiggum Pattern (Mid-2025)

The simplest "work until done" loop:

```
while true:
  run_agent_on_task
  run_tests / run_linter
  if all_pass: break
  feed_failures_back_to_agent
```

- Popularized by Geoffrey Huntley, mid-2025
- Formalized as Claude Code plugin by Anthropic
- A bash harness decides when it's done, not the model
- Dumb but effective for bounded tasks
- Source: https://ralph-wiggum.ai/
- GitHub: https://github.com/snarktank/ralph

Limitation: relies on tests (which may be incomplete), no structured understanding of intent.

### Kiro (Amazon/AWS)

Spec-driven development IDE. Generates three structured files:

1. **requirements.md** — User stories + acceptance criteria (EARS format)
2. **design.md** — Technical architecture, components, data models, interfaces
3. **tasks.md** — Ordered implementation checklist

Agents work through tasks.md autonomously. Agent hooks fire on events (file save, create, delete) to auto-generate tests, docs, etc.

- Source: https://kiro.dev/
- InfoQ writeup: https://www.infoq.com/news/2025/08/aws-kiro-spec-driven-agent/
- AWS docs: https://aws.amazon.com/startups/prompt-library/kiro-project-init

Limitation: still prompt-driven at the top. Human types a goal, system generates specs, then works from them. Specs are markdown, not formally verifiable.

### Self-Healing Code / Autonomous Codebases

Emerging concept where AI agents continuously:
- Monitor code health
- Detect regressions in real time
- Patch vulnerabilities automatically
- Refactor architecture
- Deploy improvements

Source: https://www.cogentinfo.com/resources/ai-driven-self-evolving-software-the-rise-of-autonomous-codebases-by-2026

Limitation: reactive (fixes what breaks) rather than constructive (builds toward a spec).

## The Tree-Driven Model (Our Proposal)

### How It Differs

| Approach | Input | "Done" Criteria | Human Role |
|---|---|---|---|
| Prompting | Natural language prompt | Human says "looks good" | Per-step guidance |
| Ralph Wiggum | Prompt + test suite | Tests pass | Write tests |
| Kiro | Goal -> generated specs | Tasks checked off | Review specs + output |
| **Tree-driven** | Intent tree with formal specs | All specs mathematically verified | Build and maintain the tree |

### Execution Model

```
         INTENT TREE
         (intent, specs, constraints, reqs, principles)
                |
      +---------+---------+
      v         v         v
  Agent A    Agent B    Agent C
  (auth)     (payments) (UI state)
      |         |         |
      v         v         v
  Generate   Generate   Generate
  code       code       code
      |         |         |
      v         v         v
  Verify     Verify     Verify
  against    against    against
  spec       spec       spec
      |         |         |
      v         v         v
  INTEGRATION VERIFICATION
  (cross-cutting specs: principles, NFRs)
                |
                v
  All green? -> DONE
  Something red? -> Agents keep working
```

### Key Properties

1. **No prompting loop** — The tree contains all information agents need
2. **Parallel execution** — Multiple agents work on different subtrees simultaneously
3. **Objective completion** — "Done" = verifier confirms all specs satisfied
4. **Unsupervised operation** — Agents can work overnight without human input
5. **Incremental growth** — Adding a feature = adding tree nodes. Agents pick them up.

### The Human's Job Changes

From: crafting prompts, reviewing output, iterating
To: **tree engineering** — carefully defining intent, principles, and specifications

The quality of output is determined by the quality of the tree, not the cleverness of prompts.

### Bug Model

When something goes wrong, it means one of:
1. **Spec was incomplete** — Add/strengthen the spec in the tree
2. **Verification missed a case** — Strengthen the proof
3. **Agent generated wrong code** — Agent retries (self-correcting)
4. **Cross-cutting constraint violated** — Integration verification catches it

Bugs become gaps in the tree, not mysteries in the code.

### What the Tree Must Contain (Minimum)

For autonomous execution to work, each node needs:

```
TreeNode {
  intent:          "Process credit card payments"          // why
  principles:      ["idempotent", "audit everything"]      // constraints
  spec: {
    preconditions:  [valid_card, positive_amount]           // formal
    postconditions: [charge_recorded, receipt_generated]    // formal
    invariants:     [total_charges == sum(ledger)]          // formal
  }
  nfrs: {
    latency:       "< 200ms p99"
    availability:  "99.99%"
  }
  dependencies:    ["/auth/validate_session", "/data/ledger"]
  verification:    PROVEN | UNPROVEN | FAILING
}
```

The more formal the spec, the more autonomous the agent can be. Informal specs require human review. Formal specs enable mathematical verification.

## Two Modes of Operation

The system has two distinct modes:

### Mode 1: Tree Building (Collaborative)

Humans and AI work together to construct the tree. This IS prompt-driven — conversational, iterative, exploratory. The human describes intent, the AI helps formalize it into specs, they go back and forth.

```
Human: "I need a payment processing system"
  AI: "What payment methods? What's the failure model?"
Human: "Cards and ACH. Retry 3 times, then fail gracefully."
  AI: generates tree nodes with specs:
      requires valid_payment_method(method)
      ensures retries <= 3
      ensures failure_state.is_graceful()
Human: "Also needs to be PCI compliant"
  AI: adds principle node + derived constraints
```

This phase is creative, ambiguous, requires human judgment. Prompting is the right interface here. The output is the tree, not code.

### Mode 2: Execution (Autonomous)

Once the tree exists (or a subtree is sufficiently specified), agents work continuously without prompting. They:

1. Read tree nodes
2. Generate implementations
3. Verify against specs
4. Move to next node
5. Repeat until everything is green

No human in the loop. Agents can work overnight, over weekends, continuously.

### Human Feedback = Tree Modifications

Human feedback never touches code directly. It modifies the tree:

| Human Action | Tree Effect | Agent Response |
|---|---|---|
| Files a bug | Bug node added under affected feature | Agent reads bug, fixes code, re-verifies |
| Requests a feature | New subtree with intent + specs | Agent implements from scratch |
| Changes a requirement | Spec modified on existing node | Agent re-generates/modifies code, re-verifies |
| Adjusts a principle | Principle node updated | All affected subtrees re-verified |
| Marks something as "not right" | Node flagged for review | Agent proposes alternatives |

```
Human files a bug: "Currency conversion rounds incorrectly for JPY"
      |
      v
Bug node added to /payments/process/currency_conversion
      |
      v
Agent notices tree changed
      |
      v
Reads bug, examines current spec + implementation
      |
      v
Fixes code, re-verifies against spec
      |
      v
Spec still holds? -> Bug marked resolved, agent moves on
Spec was incomplete? -> Agent proposes spec amendment, human approves
```

### The Key Insight

**Prompting builds the tree. The tree drives the agents. Humans modify the tree. Agents respond to tree changes.**

Code is a generated artifact that humans rarely need to look at directly — like object files or compiled binaries today. The tree is the source of truth.

```
Traditional:     Human <-> Code <-> Tests
Agentic today:   Human <-> Prompts <-> Agent <-> Code <-> Tests
Tree-driven:     Human <-> Tree <-> Agents <-> Code + Proofs
                           ^^^^
                     this is the interface
```

## MVP: Build/Run Toggle

The simplest viable interface is a toggle between two modes:

```
[BUILD MODE]  <──toggle──>  [RUN MODE]
```

**Build mode (toggle OFF):**
- Human edits the tree — adding nodes, writing specs, filing bugs, adjusting requirements
- Conversational AI assists with formalizing intent into specs
- Agents are idle (or doing background analysis/suggestions)
- Tree is mutable

**Run mode (toggle ON):**
- Agents work autonomously against the tree
- Human watches progress (nodes going from red -> yellow -> green)
- Tree is effectively read-only (agents don't change specs, only implementations)
- Human can monitor, but doesn't need to intervene

**Workflow:**
1. Build mode: define a feature subtree with specs
2. Toggle to Run: agents implement and verify
3. See something wrong? Toggle to Build, adjust the tree
4. Toggle to Run again: agents pick up changes, continue

This avoids the hard problem of "when should the agent ask for help vs. keep going" — the human controls that boundary explicitly with the toggle.

Later iterations could make this more fluid (agents request tree changes, humans approve async), but the toggle is a clean MVP.

## Open Questions

- **How detailed must the tree be before agents can work autonomously?** Is there a minimum spec density?
- **How do agents coordinate when working on interdependent subtrees?** Locking? Message passing? Branch-and-merge?
- **What happens when an agent is stuck?** Escalate to human? Try different approach? Ask another agent?
- **How do you bootstrap the tree for existing codebases?** Can agents help build the tree from existing code?
- **How do you handle non-verifiable requirements?** (UX, performance, "feels responsive") — these still need human judgment.
- **What's the feedback loop?** When verification fails, how does the agent get useful signal about WHY?

## The Analogy

- **Traditional coding** is like giving someone turn-by-turn directions.
- **Prompt-driven agentic coding** is like saying "drive to the store" and correcting them at each intersection.
- **Tree-driven autonomous coding** is like giving someone a detailed map with the destination marked, all road rules listed, and a GPS that confirms arrival. They drive themselves.
