# Agents Replace Software: The Predictions

## Key Predictions

### Satya Nadella: "SaaS Is Dead" (Late 2024)

Business apps "will all collapse" in the agent era because they are "essentially CRUD databases with a bunch of business logic." The business logic moves to the AI tier. Agents become multi-database CRUD operators that don't care what the backend is.

- Source: https://www.windowscentral.com/microsoft/hey-why-do-i-need-excel-microsoft-ceo-satya-nadella-foresees-a-disruptive-agentic-ai-era-that-could-aggressively-collapse-saas-apps
- Microsoft's Charles Lamanna predicts traditional business apps obsolete by 2030

### Bain & Company: SaaS Disrupted, Not Killed

Agents transform SaaS pricing and delivery rather than eliminating it entirely. By 2028, pure seat-based pricing will be obsolete, with 70% of vendors refactoring pricing around new value metrics (per-outcome, per-task, etc.).

- Source: https://www.bain.com/insights/will-agentic-ai-disrupt-saas-technology-report-2025/
- Debate: https://www.bain.com/insights/the-great-debate-will-agentic-ai-kill-saas/

### Gartner: 40% of Enterprise Apps Get Agents by End of 2026

Up from less than 5% in 2025. By 2028, a third of user experiences shift from native apps to agentic front-ends.

- Source: https://www.gartner.com/en/newsroom/press-releases/2025-08-26-gartner-predicts-40-percent-of-enterprise-apps-will-feature-task-specific-ai-agents-by-2026-up-from-less-than-5-percent-in-2025

### Deloitte: 5+ Years for Full Transition

Technological revolutions create heterogeneous ecosystems, not total replacement. Full agent takeover takes at least 5 years.

- Source: https://www.deloitte.com/us/en/insights/industry/technology/technology-media-and-telecom-predictions/2026/saas-ai-agents.html

### IDC: Rethinking Software Entirely

Asks whether the concept of "software" itself needs rethinking in the age of AI.

- Source: https://www.idc.com/resource-center/blog/is-saas-dead-rethinking-the-future-of-software-in-the-age-of-ai/

### Market Size

- Agentic AI market: $7.8B today -> projected $52B+ by 2030
- Could drive ~30% of enterprise software revenue by 2035, surpassing $450B

## The Three Layers of the Shift

### Layer 1: UI Disappears (Generative UI / GenUI)

Interfaces are no longer hardcoded. AI assembles UI components in real-time based on user intent, context, and history. You give the agent a "catalog" of components and a goal; it builds the interface dynamically.

Key developments:
- **GenUI pattern**: Parts of UI generated/controlled by AI at runtime, not predefined by developers
- **Google A2UI**: Open standard for agents to exchange user interfaces, not just text
  - Source: https://developers.googleblog.com/introducing-a2ui-an-open-project-for-agent-driven-interfaces/
- **CopilotKit**: Developer guide to GenUI in 2026
  - Source: https://www.copilotkit.ai/blog/the-developer-s-guide-to-generative-ui-in-2026
- **Thesys**: "The Generative UI company"
  - Source: https://www.thesys.dev
- **Jakob Nielsen**: Predicts 2026 as the year GenUI shift begins
  - Source: https://jakobnielsenphd.substack.com/p/2026-predictions

What this means: You no longer hardcode every interface variation. AI constructs the optimal UI dynamically. The "app" UI becomes ephemeral.

### Layer 2: Business Logic Moves to the Agent Tier

Today:
```
User -> UI -> Business Logic (in app) -> Database
```

Agent era:
```
User -> Agent -> Database(s) directly
                 (logic lives in the agent)
```

Each SaaS app's custom logic becomes redundant. The agent understands the business rules and operates across multiple backends. You don't need Salesforce's UI if an agent can manipulate the CRM data directly.

### Layer 3: Software Becomes On-Demand / Ephemeral

Instead of buying an app that does X, you describe X and an agent builds/runs it on the fly. Software is generated for the task and discarded after.

```
Traditional: Buy app -> Learn app -> Use app -> Pay monthly
Agent era:   Describe need -> Agent executes -> Done
```

## Infrastructure That Enables This

### Protocols

- **MCP (Model Context Protocol)** — Anthropic's standard for agents connecting to external tools. Broad adoption throughout 2025.
- **A2A (Agent-to-Agent Protocol)** — Google's standard for agents from different vendors to communicate.
- **A2UI** — Google's standard for agents to exchange user interfaces.

### Architecture

Single all-purpose agents being replaced by **orchestrated teams of specialized agents**. Agent-native APIs designed for machine consumption rather than human-clickable UIs.

- Source: https://thenewstack.io/5-key-trends-shaping-agentic-development-in-2026/
- Source: https://machinelearningmastery.com/7-agentic-ai-trends-to-watch-in-2026/

## Connection to the Intent Tree

If the future is agents executing against specifications rather than humans clicking through UIs, then the intent tree isn't just a tool for building software — **it IS the software**.

```
Today:       Intent -> Code -> App -> UI -> User interacts
Agent era:   Intent tree -> Agents execute directly -> Results
```

The tree defines what the system does. Agents execute against it. There may be no traditional "application" at all — just:

1. A tree of intent and formal specifications
2. Agents that fulfill those specifications
3. Data stores
4. Verification that specs are met
5. GenUI if a human needs to see/interact with something

The "application" is the tree + agents. The UI is generated on demand. The business logic IS the specs in the tree.

### Implication for Language Design

This means the language we're designing isn't just a programming language — it's potentially:
- The language for defining intent trees
- The specification language agents execute against
- The verification language that confirms correctness
- The interface definition that GenUI renders from

All in one. The tree expressed in this language IS the software product.

## Skeptical Takes

- Deloitte: Full transition takes 5+ years minimum
- Many point out AI agents still can't handle complex multi-step workflows reliably
- Security, compliance, and auditability remain unsolved for fully autonomous agents
- Enterprise inertia is enormous — legacy systems don't disappear overnight
- Nadella may have been "speaking off the cuff" — Microsoft still sells plenty of traditional SaaS
