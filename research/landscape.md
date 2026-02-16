# Agentic Coding Language Landscape

## The Three Camps

### 1. Pragmatists: Better Tooling for Existing Languages

The dominant view — just use Python/TypeScript with better conventions and agent-aware tooling.

- Python overtook JavaScript as GitHub's most popular language (Octoverse 2024), driven by 98% surge in AI project contributions
- Frameworks like LangChain, AutoGen, CrewAI, LangGraph provide agent orchestration on top of existing languages
- Armin Ronacher's take: even with existing languages, conventions around code organization and project structure are shifting to be more agent-friendly
  - Source: https://lucumr.pocoo.org/2025/6/12/agentic-coding/
- Addy Osmani's workflow notes on LLM coding going into 2026
  - Source: https://addyosmani.com/blog/ai-coding-workflow/

### 2. Reformists: New DSLs for Agent Workflows

Domain-specific languages designed for how agents work:

**Pel** — A programming language for orchestrating AI agents
- Inspired by Lisp, Elixir, Gleam, Haskell
- Homoiconic syntax (easy for LLMs to parse/generate)
- Built-in natural language conditions evaluated by LLMs
- Automatic parallelization via static dependency analysis
- Capability control at the syntax level (security without sandboxing)
- First-class piping, closures, partial application
- REPeL with Common Lisp-style restarts and LLM-powered error correction
- Paper: https://arxiv.org/abs/2505.13453

**Dyad 2.0** (JuliaHub) — Declarative DSL for engineering simulation
- Write physical equations, compiler handles computation
- AI agents can generate, simulate, validate, and refine models in a closed loop
- Insight: constrain the language enough that AI-generated code is correct by construction
- Deep integrations with Claude and Cursor via MCP
- Source: https://juliahub.com/blog/announcing-dyad-2.0

**LMQL** — Language Model Query Language
- Designed specifically for LLM interaction
- Constrained generation, typed outputs, multi-part prompts
- Source: https://lmql.ai/

**SudoLang** — Pseudocode language for LLMs
- Natural language IS the syntax
- LLMs interpret it directly without rigid grammar
- Source: https://medium.com/javascript-scene/sudolang-a-powerful-pseudocode-programming-language-for-llms-d64d42aa719b

### 3. Revolutionaries: Languages Where Machines Are the Primary Audience

**NERD** — LLM-native, agent-first language
- Machines write, humans audit
- Token-efficient, compiles to native code
- Not for human authorship, but human-observable
- Philosophy: evolve based on what agents need, not human ergonomics
- Source: https://www.nerd-lang.org/agent-first

## Key Design Principles Emerging

1. **Token efficiency** — Simpler syntax = fewer tokens = cheaper/faster/more accurate. Julia and Ruby outperform C-like languages here.
2. **Minimal ambiguity** — JSON-based or homoiconic formats eliminate parsing edge cases.
3. **Security at the syntax level** — Dangerous operations are inexpressible in the grammar.
4. **Built-in tool/agent coordination** — First-class primitives for inter-agent communication, tool calling, parallel execution.
5. **Human-auditable, not human-authored** — Readability for review, not authorship.

## Broader Trends

- AI agentic programming survey (comprehensive): https://arxiv.org/html/2508.11126v1
- a16z emerging developer patterns: https://a16z.com/nine-emerging-developer-patterns-for-the-ai-era/
- Spec-driven development rising as counter to "vibe coding": https://engineering.01cloud.com/2026/01/13/from-vibe-coding-chaos-to-spec-driven-precision-why-2025s-hottest-ai-engineering-practice-is-redefining-reliable-code/
