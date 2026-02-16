---
title: Tree Engine
status: done
intent: "Parse, load, and manage the intent tree from filesystem"
verification: tests
---

## Description

The tree engine reads intent.md files from the filesystem, parses YAML frontmatter
and markdown body, assembles them into a hierarchical in-memory tree, and supports
writing updates back to disk.
