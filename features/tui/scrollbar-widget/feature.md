---
title: Scrollbar Widget
status: pending
intent: Render a visible scrollbar indicator in all scrollable panes (chat, build log, tree view) so the user can see their position within the content and how much content exists above/below the viewport.
principles: []
specs: null
nfr:
- Scrollbar must appear on the right edge of any pane whose content exceeds the visible viewport height
- Scrollbar thumb size must be proportional to visible-content / total-content ratio
- Scrollbar thumb position must accurately reflect the current scroll offset within the content
- Scrollbar must be hidden when all content fits within the viewport (no scrolling needed)
- 'Scrollbar must render in all scrollable panes: chat panel, build log, and tree view'
- Use ratatui's built-in Scrollbar widget for consistent rendering and theme compatibility
verification: null
dependencies: []
bugs: []
defaults: null
---

## Description

Render a visible scrollbar indicator in all scrollable panes (chat, build log, tree view) so the user can see their position within the content and how much content exists above/below the viewport.
