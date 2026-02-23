---
title: Add Validation
status: done
intent: Enforce that new features have meaningful descriptions at creation time — require --intent, warn on empty FRs/NFRs
principles: []
specs: null
fr:
- prometheus add requires --intent flag (error if omitted)
- After creating a feature, print a reminder if no FRs or NFRs have been added
- Add --fr and --nfr flags to prometheus add so requirements can be set inline at creation time
nfr:
- Must not break existing scripts that call prometheus add without --intent — use a warning for one release before making it an error
- Error messages should suggest the missing flag with example usage
verification: null
dependencies: []
bugs: []
defaults: null
---

## Description

Enforce that new features have meaningful descriptions at creation time — require --intent, warn on empty FRs/NFRs
