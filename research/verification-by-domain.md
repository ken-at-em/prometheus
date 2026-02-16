# Formal Verification by Domain

How proofs apply (and don't) to different kinds of software.

## General Principle: Separate What's Provable from What's Not

```
Fully Provable          Partially Provable       Test Only
─────────────          ──────────────────       ─────────
Algorithms              Interaction logic         Visual appearance
Data transforms         Protocol behavior         UX / "feel"
Business rules          Concurrent systems        Performance
Cryptography            Distributed systems       External dependencies
State machines          API contracts             User behavior
Numeric computation     Resource management       Network conditions
```

## GUIs

### Layer Separation

```
Visual Layer (pixels, CSS)         -> Can't meaningfully prove
Interaction Logic (state, events)  -> CAN verify as state machine
Business Logic (calcs, rules)      -> CAN verify fully
Data Layer (transforms, validation)-> CAN verify fully
```

### What You Can Prove About a GUI

- "Impossible to reach payment screen without accepting terms"
- "Back button always returns to previous state"
- "No dead-end states in navigation flow"
- "Form validation rejects all invalid inputs"
- "State transitions are deterministic"

### Research

**Formal UI verification** — Model UIs in formal languages, check temporal logic properties.
- Source: https://www.researchgate.net/publication/280752144_Formal_verification_of_UI_using_the_power_of_a_recent_tool_suite

**VeriSafe Agent** (2025) — Translates natural language user instructions into formal specs, verifies mobile GUI agent actions against them before execution.
- Source: https://arxiv.org/abs/2503.18492

**ProofWidgets** — Framework for building interactive UIs within theorem provers.
- Source: https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ITP.2021.4

### What You Still Test

- Visual regression (screenshot diffs)
- Accessibility
- Performance / responsiveness
- "Does it feel right?"

### Practical Approach

Verify the state machine and business logic formally. Test the visual layer traditionally.

## ETL / Data Pipelines

ETL is one of the **best** domains for formal verification because transformations have clear mathematical properties.

### Grain Theory (January 2026)

A formal mathematical framework for data pipeline verification with proofs in **Lean 4**.

Key capabilities:
- Encodes data granularity into the **type system**
- Verifies at **compile time** (zero runtime cost)
- Catches fan traps, chasm traps, aggregation errors before data is processed
- Covers joins, aggregations, filters, window functions, unions, arbitrary compositions
- 98-99% cost reduction vs traditional runtime validation

Paper: https://arxiv.org/abs/2601.00995
Code: https://github.com/nkarag/grain-theory-artifacts

Core insight: if you know the "grain" (unique key structure) of input tables, you can mathematically prove what the grain of any transformation output will be.

### What You Can Prove About ETL

```
Pipeline: raw_orders -> cleaned -> enriched -> aggregated -> output

Provable properties:
  - "No rows are silently dropped between stages"
  - "Grain is preserved (no accidental fan-out from joins)"
  - "Nulls in column X are impossible after the clean stage"
  - "Aggregation totals equal input totals (conservation)"
  - "Schema at each stage matches the expected type"
  - "This transformation is idempotent"
  - "This pipeline is commutative with respect to input ordering"
```

### What You Still Test

- Data quality of inputs (garbage in = garbage out)
- Performance characteristics
- External system behavior (API timeouts, etc.)
- Schema evolution / backwards compatibility in practice

## Algorithms and Pure Computation

The **sweet spot** for formal verification. Clear inputs, clear outputs, clear properties.

Examples already verified in production:
- Amazon uses Dafny for **critical AWS authentication services**
- CompCert: fully verified C compiler
- seL4: fully verified OS microkernel
- CakeML: fully verified ML compiler
- Source: https://www.amazon.science/blog/how-to-integrate-formal-proofs-into-software-development

## Cryptography

Another strong domain — mathematical by nature.
- Microsoft uses formal verification for cryptographic libraries
- TLS implementations have been formally verified (Project Everest)

## Concurrent / Distributed Systems

Partially provable — you can verify protocol correctness and absence of deadlocks, but real-world timing and failure modes require testing.

- TLA+ (Leslie Lamport) for specifying distributed protocols
- Amazon uses TLA+ for DynamoDB, S3, EBS

## The Middle Ground for Each Domain

| Domain | Recommended Level | What to Prove | What to Test |
|---|---|---|---|
| GUI | Level 4 (contracts) | State machine, business rules | Visual, UX, performance |
| ETL | Level 5 (lightweight proofs) | Grain, schema, conservation | Data quality, perf |
| Algorithms | Level 5-6 (full proofs) | Correctness, termination | Performance |
| Crypto | Level 6 (full proofs) | Everything | Side channels |
| Web APIs | Level 4 (contracts) | Request/response contracts | Integration, latency |
| Distributed | Level 4-5 | Protocol correctness | Failure modes, timing |
