---
title: Intent Parser
status: done
intent: "Parse intent.md files into structured frontmatter and body"
specs:
  preconditions:
    - "File starts with --- YAML frontmatter delimiter"
  postconditions:
    - "Returns Frontmatter struct and markdown body string"
  invariants:
    - "Roundtrip: parse(serialize(fm, body)) == (fm, body)"
verification: tests
---

## Description

Parses intent.md format: YAML frontmatter between --- delimiters, followed by
markdown body. Supports all frontmatter fields including specs, defaults, NFRs,
principles, and dependencies.
