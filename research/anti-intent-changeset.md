# Anti-Intent Changeset

Changes needed to add `anti_intent` support to Prometheus.

## 1. Data Model — `src/tree/node.rs`

Add `anti_intent: Vec<String>` to `FeatureSpec`:

```yaml
anti_intent:
  - "An IDE or editor"
  - "A process framework with workflow gates"
```

Serde handles it automatically with `#[serde(default)]`.

## 2. CLI Commands — `src/cli.rs` + `src/main.rs`

- Add `AddAntiIntent` subcommand (parallel to `AddPrinciple`, `AddNfr`):
  `prometheus add-anti-intent <path> "What this is NOT"`
- Add `--anti-intent` flag to `Add` command for inline use:
  `prometheus add --title "Foo" --anti-intent "Not a database"`
- Update `cmd_show` to display anti-intent section.

## 3. Agent Prompt Builder — `src/agent/prompt.rs`

- Collect `anti_intent` from node + ancestors (same cascading as principles).
- Add `## Anti-Intent` section to generated prompts so agents know what to avoid.

## 4. TUI Detail Panel — `src/tui/app.rs`

- Display anti-intent in the feature detail view (right panel in Build mode).

## 5. Lint Rules — `src/cli.rs`

- Optional: warn if root feature has no anti-intent (lower severity than missing intent).

## 6. Writer — `src/tree/writer.rs`

- No changes needed — `serialize_feature_md` already round-trips all FeatureSpec fields.

## 7. Tests

- Add parse/roundtrip test for `anti_intent` in `node.rs`.
- Add prompt builder test for cascading anti-intent in `prompt.rs`.
- Add CLI integration test for `add-anti-intent` command.

## 8. Update Root Feature

After implementation, use Prometheus itself to update `features/feature.md`:

```
prometheus set root --status in_progress
prometheus add-anti-intent root "An IDE or editor — must work with any agent or editor"
prometheus add-anti-intent root "A process framework — no workflow gates or mandatory phases"
prometheus add-anti-intent root "A heavy spec ceremony tool — no 2000-line PRDs"
prometheus add-anti-intent root "Tied to a specific agent — agent-agnostic by design"
```

## 9. Update Root Intent

```
prometheus set root --intent "A shared context layer for teams and agents — the canonical place where intent, specs, and principles live."
```

Note: `set --intent` doesn't exist yet. Could add it or just edit the YAML directly.
