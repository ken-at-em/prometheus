---
title: Agent Output Renderer
status: pending
intent: Parse and render agent stdout JSON messages into a human-readable activity stream in the build log panel, replacing raw JSON dumps with formatted tool call labels, collapsible tool results, and properly rendered assistant text.
principles: []
specs: null
nfr:
- 'Must parse JSON message objects from agent stdout and classify them by type: system, tool_call, tool_result, assistant_text, error'
- Tool calls must render as a single labeled line showing the tool name and a short summary of arguments, not raw JSON
- Tool results must be collapsible — show a summary line by default with the option to expand to full content
- Assistant text must be rendered as readable text, not as JSON string fields
- System messages (init, session info) must be rendered as a compact header or hidden by default
- Malformed or unrecognized lines must fall back to plain text display rather than crashing
- Each message type must be visually distinct using color, icon, or indentation
verification: null
dependencies: []
bugs: []
defaults: null
---

## Description

Parse and render agent stdout JSON messages into a human-readable activity stream in the build log panel, replacing raw JSON dumps with formatted tool call labels, collapsible tool results, and properly rendered assistant text.
