---
title: Lint
status: done
intent: A prometheus lint command that scans the feature tree for incomplete or low-quality feature descriptions, with configurable rules that grow as the schema evolves
principles: []
specs: null
fr:
- prometheus lint scans all features and reports those with empty intent, FRs, or NFRs
- 'Each lint rule has a severity: error or warning'
- Exit code is non-zero when any error-level rules fire (suitable for CI)
- Rules are defined in code as a Vec of rule functions — adding a new rule is adding one function
nfr:
- Output lists each violation with feature path, rule name, and severity
- Runs in under 1 second on a tree with 100 features
- New schema fields should only require adding a lint rule, not modifying existing ones
verification: null
dependencies: []
bugs: []
defaults: null
---

## Description

A prometheus lint command that scans the feature tree for incomplete or low-quality feature descriptions, with configurable rules that grow as the schema evolves
