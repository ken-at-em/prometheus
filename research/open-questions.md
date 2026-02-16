# Open Questions

Unresolved design questions and areas needing further research.

## Language Design

- **What syntax optimizes for LLM generation AND human auditing?** Homoiconic (Lisp-like)? JSON-based? Something new?
- **Should the language enforce small functions with contracts?** (Making Dissect-and-Restore unnecessary by construction)
- **How do you express non-functional requirements in a way that's checkable?** Latency and uptime aren't provable at compile time.
- **What's the compilation target?** Native (like NERD)? WASM? JVM? Or is it interpreted?
- **How does the type system encode verification?** Can types carry proof obligations (like Grain Theory does for ETL)?

## Verification

- **Where is the sweet spot between testing and full proofs?** Level 4-5 seems right, but what does that look like in practice for a whole application?
- **Can LLMs reliably generate specs from natural language intent?** This is the autoformalization problem — the biggest point of failure.
- **How do you verify properties that span multiple functions/modules?** Compositional verification is still hard.
- **What about probabilistic code?** ML models, random algorithms — how do you specify "usually correct"?
- **How do you handle external dependencies?** Database calls, API calls, file I/O can't be formally verified. What's the boundary?

## Version Control / Intent Tree

- **What's the right granularity for tree nodes?** Per function? Per feature? Per user story?
- **How do you handle refactoring?** If code moves between nodes, how does history follow?
- **How do you merge intent trees?** Two agents working on different branches with different intents.
- **How does this work for existing codebases?** Can you retrofit an intent tree onto legacy code?
- **What's the storage format?** Files? Database? New abstraction?

## Practical Concerns

- **Adoption path** — How do you get from "interesting research" to "people actually use this"?
- **Incremental verification** — Can you verify only what changed, not the whole program?
- **Performance** — Z3/SMT solving can be slow. How do you keep the feedback loop fast?
- **Escape hatches** — When you need to do something the system can't verify, how do you mark it as "human-approved, unverified"?
- **Multi-language interop** — Real systems use multiple languages. How does verification work across boundaries?

## Research to Follow

- **AAAI Post-AI Formal Methods workshop**: https://www.p-ai-fm.com/talks
- **AI Agentic Programming survey**: https://arxiv.org/html/2508.11126v1
- **DafnyPro** (LLM-assisted Dafny verification): https://arxiv.org/html/2601.05385
- **SpecGen** (automated spec generation via LLMs): https://www.researchgate.net/publication/392965895
- **Grain Theory** (type-level ETL verification): https://arxiv.org/abs/2601.00995
- **Pel language**: https://arxiv.org/abs/2505.13453
- **NERD language**: https://www.nerd-lang.org/agent-first
