# Formal Verification: How It Works

## The Core Idea

- **Testing**: "I tried 50 inputs and they all worked."
- **Formal verification**: "I have a mathematical proof this works for ALL possible inputs, forever."

You can only prove code matches a **specification**. The proof is only as good as the spec.

## The Spectrum

```
Level 0: No guarantees              (vibe coding)
Level 1: Types                      ("this takes a string, not an int")
Level 2: Rich types                 ("this is a NonEmptyList, not just a List")
Level 3: Property-based tests       ("for 10,000 random inputs, X always holds")
Level 4: Design-by-contract         (requires/ensures on every function)
Level 5: Lightweight proofs          (key invariants proven, rest tested)
Level 6: Full verification           (everything proven — CompCert, seL4)
```

Most software today is at Level 0-1. The sweet spot for agentic coding may be **Level 4-5**.

## The Three Building Blocks (Dafny)

### 1. Preconditions — what must be true BEFORE code runs

```dafny
method Divide(a: int, b: int) returns (r: int)
  requires b != 0    // "I promise b won't be zero"
```

### 2. Postconditions — what must be true AFTER code runs

```dafny
method Divide(a: int, b: int) returns (r: int)
  requires b != 0
  ensures r == a / b  // "I guarantee the result is a/b"
```

### 3. Loop invariants — what stays true DURING every iteration

```dafny
while i < n
  invariant 0 <= i <= n
  invariant sum == i * (i - 1) / 2
```

## How It Works Under the Hood

```
Your code + specs (Dafny)
      |
      v
Dafny compiler
      |
      v
Boogie (intermediate verification language)
      |
      v
Z3 (SMT solver / automated theorem prover)
      |
      v
Either:  "Verified" (proven for ALL inputs)
    Or:  "Assertion might not hold on line 42"
```

Z3 tries to find ANY counterexample. If it can't, it's proven. This isn't running examples — it's reasoning about mathematical structure.

## Key Tools

| Tool | Description |
|---|---|
| **Dafny** | Verification-aware programming language. Used by Amazon for AWS auth. |
| **Lean 4** | Proof assistant / programming language. Used for mathematical proofs. |
| **Z3** | SMT solver by Microsoft. The engine behind Dafny's proofs. |
| **Boogie** | Intermediate verification language between Dafny and Z3. |
| **Coq** | Proof assistant. Used for CompCert verified C compiler. |
| **Isabelle** | Proof assistant. Used for seL4 verified OS kernel. |
| **Verus** | Rust verification tool. |
| **Dafny-annotator** | AI-assisted Dafny verification tool. |

## The Cost Problem (and Why LLMs Change It)

Historically: ~23 lines of proof per 1 line of implementation, written by specialists. Prohibitively expensive.

Martin Kleppmann's prediction (Dec 2025): AI will make formal verification go mainstream because:
1. LLMs make writing proofs **dramatically cheaper**
2. AI-generated code **needs** verification (can't trust probabilistic output)
3. The precision of proofs **counteracts** the imprecision of LLMs

The key framing: LLMs can generate code AND proofs. Have them generate both, use the proof to verify the code.

Source: https://martin.kleppmann.com/2025/12/08/ai-formal-verification.html

### "Vericoding"

A September 2025 paper coins the term "vericoding" (contrast with "vibecoding") — using LLMs to generate formally verified code. Benchmark results exist for Dafny, Nagini, and Verus.

## Ben Congdon: "The Coming Need for Formal Specification"

The irony: people predicted engineers would shift to writing tests/specs while AI writes code. But AI-written tests were one of the first tasks people felt comfortable delegating. So who watches the watchmen?

Answer: formal specifications with mathematical proofs.

Source: https://benjamincongdon.me/blog/2025/12/12/The-Coming-Need-for-Formal-Specification/

## Fundamental Limitations

1. **Specification is the hard part** — You can only prove code matches a spec. Most software has no formal spec.
2. **Scalability** — Full verification of large systems is still expensive even with LLMs.
3. **The real world is messy** — Physics, user behavior, network conditions can't be fully formalized.
4. **Specs can be wrong** — A correct proof of a wrong spec is still wrong.
5. **Compiler trust** — Verified source code compiled by an unverified compiler may still fail.
6. **Undecidability** — Some properties are mathematically impossible to prove in general (halting problem).

Source: https://en.wikipedia.org/wiki/Formal_verification
