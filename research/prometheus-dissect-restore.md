# Prometheus: Dissect-and-Restore Verification

Paper: "Dissect-and-Restore: AI-based Code Verification with Transient Refactoring"
- https://arxiv.org/abs/2510.25406
- https://arxiv.org/html/2510.25406v2

## What It Is

Prometheus is a **research prototype** (not a product) — an LLM-assisted system that automates formal code verification by decomposing complex programs before attempting proofs.

## The Problem It Solves

LLMs are bad at verifying complex code in one shot. Nested loops, complex invariants, and long proofs cause failures. The baseline approach succeeds ~68% on hard problems and only ~25% on highly complex ones.

## Core Insight

Don't ask the LLM to verify the whole thing at once. **Break it apart**, verify the pieces, then **reassemble the proofs**.

## Components

1. **LLM** (Claude Sonnet 3.7) — generates annotations, invariants, proof fragments
2. **LLM** (OpenAI o4-mini) — verifiability checking
3. **Dafny** — the verification language where proofs are expressed
4. **Z3** (via Dafny) — the automated theorem prover
5. **Tree-search algorithm** — explores proof strategies, backtracks on failure

## Step-by-Step Process

### Step 1: DISSECT — "Loop Lifting"

Extract each loop into its own small sub-method. A method with 3 nested loops becomes 3 simple methods + a coordinator.

```
Original:
  method Complex() {
    while ... {           // loop 1
      while ... {         // loop 2 (nested)
        while ... { }     // loop 3 (deeply nested)
      }
    }
  }

After dissection:
  method Loop3(...) { while ... { } }
  method Loop2(...) { while ... { call Loop3() } }
  method Loop1(...) { while ... { call Loop2() } }
  method Complex() { call Loop1() }
```

The LLM generates pre/postconditions (contracts) for each sub-method.

### Step 2: GENERATE Proof Tree

For each sub-method, the LLM generates:
- Loop invariants
- Assertions
- Lemmas (helper proofs)

These form a tree where each node is a sub-lemma.

### Step 3: VERIFY with Dafny

Run each sub-proof through Dafny/Z3:
- If verified -> move to next node
- If failed -> create a SUB-LEMMA (smaller proof goal), try that recursively (DFS)
- If stuck -> rollback, reduce temperature (simulated annealing), retry

Parameters: t=10 generation attempts, s=2 retries, temperature delta=0.3

### Step 4: RESTORE

Merge all verified sub-proofs back into the original code structure. Re-verify end-to-end. Minor inconsistencies from restoration are fixed by feeding Dafny error messages back to the LLM.

## Results

| Benchmark | Baseline | Prometheus |
|---|---|---|
| Hard problems (TitanBench, 22 tasks) | 68% | **86%** |
| Nested loops specifically (10 tasks) | 60% | **100%** |
| Simple problems (MBPP-DFY, 90 tasks) | 98.9% | **100%** |
| Complex specs (13 tasks) | 30% | **69%** |
| Very complex, 200+ lines of proof (8 tasks) | 25% | **87.5%** |

Key finding: for nested loops, decomposition takes success from 60% to 100%.

## Limitations

1. **Specification complexity** — When specs misalign with code structure, bridging lemmas are hard to prove
2. **Scalability** — Task #8 (487 lines of verification code) remained unsolved
3. **Manual effort** — Creating TitanBench required hours of manual spec verification
4. **Partial solutions** — When full verification fails, humans must complete from partial proofs
5. **Decomposition sensitivity** — "Fully-Decoupled" approach only achieved 62.5% vs 87.5% for other strategies
6. **Temperature tuning** — Rollback parameters need tuning per problem class

## Relevance to Our Design

Prometheus builds a **tree of proofs** mirroring code structure — each node with its own pre/postconditions. This is structurally similar to the intent tree concept: a hierarchical decomposition where verification status is tracked at every level.

The insight for language design: if the language enforces modular decomposition (small functions with explicit contracts), verification becomes dramatically easier for LLMs. The language structure should make Dissect-and-Restore unnecessary by making code verifiable-by-construction.
