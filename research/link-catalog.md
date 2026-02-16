# Link Catalog

All sources referenced across the research files, organized by topic.

---

## Agentic Programming Languages

| # | Link | Synopsis |
|---|---|---|
| 1 | [Pel — Language for Orchestrating AI Agents](https://arxiv.org/abs/2505.13453) | Research paper on Pel, a homoiconic language inspired by Lisp/Elixir/Gleam/Haskell with built-in NL conditions, auto-parallelization, and syntax-level security for agent orchestration. |
| 2 | [NERD — Agent-First Language](https://www.nerd-lang.org/agent-first) | LLM-native language where machines write and humans audit. Token-efficient, compiles to native code. Evolves based on what agents need, not human ergonomics. |
| 3 | [Dyad 2.0 — JuliaHub](https://juliahub.com/blog/announcing-dyad-2.0) | Declarative DSL for engineering simulation. Write equations, compiler handles computation. AI agents can generate-simulate-validate-refine in a closed loop. MCP integrations with Claude/Cursor. |
| 4 | [LMQL — Language Model Query Language](https://lmql.ai/) | Language designed for LLM interaction with constrained generation, typed outputs, and multi-part prompts. |
| 5 | [SudoLang — Pseudocode for LLMs](https://medium.com/javascript-scene/sudolang-a-powerful-pseudocode-programming-language-for-llms-d64d42aa719b) | Natural language IS the syntax. LLMs interpret it directly without rigid grammar rules. |

## Agentic Coding Practices & Trends

| # | Link | Synopsis |
|---|---|---|
| 6 | [Armin Ronacher — Agentic Coding Recommendations](https://lucumr.pocoo.org/2025/6/12/agentic-coding/) | Practical take on how code organization and project structure are shifting to be agent-friendly, even with existing languages. |
| 7 | [Addy Osmani — LLM Coding Workflow into 2026](https://addyosmani.com/blog/ai-coding-workflow/) | Practical workflow notes for coding with LLMs, conventions and patterns for 2026. |
| 8 | [AI Agentic Programming Survey](https://arxiv.org/html/2508.11126v1) | Comprehensive academic survey of techniques, challenges, and opportunities in AI agentic programming. Asks whether languages, compilers, debuggers need rethinking. |
| 9 | [a16z — Emerging Developer Patterns for AI Era](https://a16z.com/nine-emerging-developer-patterns-for-the-ai-era/) | Nine patterns including: code as compiled artifact, source of truth shifting to prompts/specs, git becoming an artifact log with agent metadata. |
| 10 | [Spec-Driven Development Rising](https://engineering.01cloud.com/2026/01/13/from-vibe-coding-chaos-to-spec-driven-precision-why-2025s-hottest-ai-engineering-practice-is-redefining-reliable-code/) | The counter-movement to "vibe coding" — structured specs as the source of truth for agent behavior. |
| 11 | [5 Key Trends Shaping Agentic Development 2026](https://thenewstack.io/5-key-trends-shaping-agentic-development-in-2026/) | The New Stack on agentic development trends including agent-native APIs, orchestrated agent teams. |
| 12 | [7 Agentic AI Trends 2026](https://machinelearningmastery.com/7-agentic-ai-trends-to-watch-in-2026/) | Machine Learning Mastery roundup of agentic AI trends. |

## Version Control & Diffs for Agents

| # | Link | Synopsis |
|---|---|---|
| 13 | [Karpathy: Agents Need Diffs](https://www.dolthub.com/blog/2025-10-30-karpathy-agents-need-diffs/) | Andrej Karpathy's argument that diffs are a fundamental primitive for agentic systems. |
| 14 | [DoltHub: Agentic Systems Need Version Control](https://www.dolthub.com/blog/2025-10-31-agentic-systems-need-version-control/) | diff/revert/branch/merge as the building blocks of agentic workflows. Diffs reveal what agents did. |
| 15 | [DoltHub: Dolt for Agentic Workflows](https://www.dolthub.com/blog/2025-03-17-dolt-agentic-workflows/) | Dolt (Git-for-SQL) providing version control at the data layer for agent workflows with branch/diff/merge. |
| 16 | [DoltHub: Three Pillars of Agentic AI](https://www.dolthub.com/blog/2025-09-08-agentic-ai-three-pillars/) | The three pillars: capable model + version control + testing. |
| 17 | [Prompt Versioning Tools 2025](https://www.braintrust.dev/articles/best-prompt-versioning-tools-2025) | Guide to prompt versioning tools (Langfuse, Braintrust, PromptLayer, Statsig, Maxim). Tracks prompt versions and execution traces, but disconnected from code. |

## Formal Verification — Theory & Predictions

| # | Link | Synopsis |
|---|---|---|
| 18 | [Kleppmann: AI Will Make Formal Verification Mainstream](https://martin.kleppmann.com/2025/12/08/ai-formal-verification.html) | LLMs make proofs cheap, AI code needs verification, precision of proofs counteracts LLM imprecision. Coins concept of LLMs generating code AND proofs together. |
| 19 | [Congdon: The Coming Need for Formal Specification](https://benjamincongdon.me/blog/2025/12/12/The-Coming-Need-for-Formal-Specification/) | AI-written tests were the first thing delegated — so who verifies the tests? Answer: formal specifications with mathematical proofs. |
| 20 | [Formal Verification — Wikipedia](https://en.wikipedia.org/wiki/Formal_verification) | Overview of formal verification, its capabilities, and fundamental limitations including undecidability and specification issues. |
| 21 | [AAAI Post-AI Formal Methods Workshop](https://www.p-ai-fm.com/talks) | Academic workshop on formal methods in the post-AI era. |

## Formal Verification — Tools & Systems

| # | Link | Synopsis |
|---|---|---|
| 22 | [Prometheus: Dissect-and-Restore Paper](https://arxiv.org/abs/2510.25406) | LLM-assisted verification system. Decomposes complex code via "loop lifting," verifies pieces, reassembles proofs. 86% success vs 68% baseline on hard problems. |
| 23 | [Prometheus Paper — HTML Version](https://arxiv.org/html/2510.25406v2) | Full HTML version of the Dissect-and-Restore paper with detailed methodology and results. |
| 24 | [DafnyPro — LLM-Assisted Dafny Verification](https://arxiv.org/html/2601.05385) | Tool for LLM-assisted automated verification of Dafny programs. |
| 25 | [SpecGen — Automated Spec Generation via LLMs](https://www.researchgate.net/publication/392965895) | Research on automated generation of formal program specifications using large language models. |
| 26 | [Amazon: Integrating Formal Proofs into Dev](https://www.amazon.science/blog/how-to-integrate-formal-proofs-into-software-development) | How Amazon uses Dafny for critical AWS auth services. References CompCert, seL4, CakeML as verified systems. |

## Verification by Domain

| # | Link | Synopsis |
|---|---|---|
| 27 | [Formal UI Verification](https://www.researchgate.net/publication/280752144_Formal_verification_of_UI_using_the_power_of_a_recent_tool_suite) | Modeling UIs in formal languages to check temporal logic properties for interactive systems. |
| 28 | [VeriSafe Agent — Mobile GUI Verification](https://arxiv.org/abs/2503.18492) | Translates natural language instructions into formal specs, verifies mobile GUI agent actions before execution (2025). |
| 29 | [ProofWidgets — UI in Theorem Provers](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ITP.2021.4) | Framework for building interactive UIs within interactive theorem provers using web technology. |
| 30 | [Grain Theory — ETL Pipeline Verification](https://arxiv.org/abs/2601.00995) | Formal framework for data pipeline verification in Lean 4. Encodes granularity into the type system for compile-time verification. 98-99% cost reduction vs runtime validation. |
| 31 | [Grain Theory — GitHub Artifacts](https://github.com/nkarag/grain-theory-artifacts) | Code and proofs for the Grain Theory paper (VLDB 2026). |

## Autonomous Agent Execution

| # | Link | Synopsis |
|---|---|---|
| 32 | [Ralph Wiggum Pattern](https://ralph-wiggum.ai/) | Bash loop running AI agents repeatedly until tests pass. Popularized by Geoffrey Huntley mid-2025, formalized as Claude Code plugin. |
| 33 | [Ralph — GitHub](https://github.com/snarktank/ralph) | Open-source implementation: autonomous AI agent loop running until all PRD items complete. |
| 34 | [Kiro — AWS Spec-Driven IDE](https://kiro.dev/) | AI IDE generating requirements.md, design.md, tasks.md. Agents work through tasks autonomously. Agent hooks fire on events. |
| 35 | [Kiro — InfoQ Writeup](https://www.infoq.com/news/2025/08/aws-kiro-spec-driven-agent/) | Detailed coverage of Kiro's spec-driven approach and DevOps automation. |
| 36 | [Kiro — AWS Project Init](https://aws.amazon.com/startups/prompt-library/kiro-project-init) | AWS documentation on Kiro's automated spec-driven development setup. |
| 37 | [Self-Evolving Software: Autonomous Codebases by 2026](https://www.cogentinfo.com/resources/ai-driven-self-evolving-software-the-rise-of-autonomous-codebases-by-2026) | Agents continuously monitor code health, detect regressions, patch vulnerabilities, refactor, and deploy without human involvement. |

## Agents Replace Software / SaaS Predictions

| # | Link | Synopsis |
|---|---|---|
| 38 | [Nadella: SaaS Is Dead](https://www.windowscentral.com/microsoft/hey-why-do-i-need-excel-microsoft-ceo-satya-nadella-foresees-a-disruptive-agentic-ai-era-that-could-aggressively-collapse-saas-apps) | Business apps are "CRUD databases with business logic" — logic moves to AI tier, apps collapse. Microsoft's Charles Lamanna: traditional apps obsolete by 2030. |
| 39 | [Bain: Will Agentic AI Disrupt SaaS?](https://www.bain.com/insights/will-agentic-ai-disrupt-saas-technology-report-2025/) | SaaS disrupted not killed. By 2028, 70% of vendors refactor pricing from per-seat to per-outcome. |
| 40 | [Bain: The Great Debate](https://www.bain.com/insights/the-great-debate-will-agentic-ai-kill-saas/) | Debate format exploring both sides of the SaaS disruption question. |
| 41 | [Gartner: 40% of Apps Get Agents by 2026](https://www.gartner.com/en/newsroom/press-releases/2025-08-26-gartner-predicts-40-percent-of-enterprise-apps-will-feature-task-specific-ai-agents-by-2026-up-from-less-than-5-percent-in-2025) | Up from <5% in 2025 to 40% by end of 2026. By 2028, 1/3 of UX shifts to agentic front-ends. |
| 42 | [Deloitte: 5+ Years for Full Transition](https://www.deloitte.com/us/en/insights/industry/technology/technology-media-and-telecom-predictions/2026/saas-ai-agents.html) | Skeptical take: transitions create heterogeneous ecosystems, not total replacement. Full agent takeover takes at least 5 years. |
| 43 | [IDC: Is SaaS Dead?](https://www.idc.com/resource-center/blog/is-saas-dead-rethinking-the-future-of-software-in-the-age-of-ai/) | Asks whether the concept of "software" itself needs rethinking in the age of AI. |

## Generative UI / Agent Interfaces

| # | Link | Synopsis |
|---|---|---|
| 44 | [Google A2UI — Agent-Driven Interfaces](https://developers.googleblog.com/introducing-a2ui-an-open-project-for-agent-driven-interfaces/) | Open standard for AI agents to exchange user interfaces, not just text. |
| 45 | [CopilotKit: Developer Guide to GenUI 2026](https://www.copilotkit.ai/blog/the-developer-s-guide-to-generative-ui-in-2026) | How to build AI that generates UI components in real-time based on context rather than hardcoded screens. |
| 46 | [Thesys — The Generative UI Company](https://www.thesys.dev) | Company focused entirely on generative UI. |
| 47 | [Jakob Nielsen: 2026 Predictions](https://jakobnielsenphd.substack.com/p/2026-predictions) | Predicts 2026 as the year GenUI shift begins — interfaces no longer hardcoded, assembled in real-time. |

---

*47 unique sources. Last updated: 2026-02-15.*
