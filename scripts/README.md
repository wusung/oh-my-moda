# Scripts Documentation

## stuck_tab_detection.sh

Detects stuck tabs in Herdr workspace `wD` based on skill reference/handoff.md 原 §7 signals.

### Detection Signals
1. **Empty Pane**: `herdr agent get` returns `agent_not_found`.
2. **Stuck in Dialog**: Agent status is `blocked`.
3. **Loop**: ≥3 identical tool calls with no output in `herdr agent read --source recent-unwrapped`.
4. **No Progress**: >10 minutes since `last_activity_at` (T-015b).
5. **Overreach**: Lead pane (`label=lead`) invokes `edit`/`write` tools.
6. **Destructive Edit**: Requires backup comparison (coordinator responsibility).

### Usage
```bash
# Dry run (default)
bash scripts/stuck_tab_detection.sh

# Real run (not implemented; requires coordinator backup)
bash scripts/stuck_tab_detection.sh --real
```

### Output
TSV format: `pane_id<tab>tab_id<tab>label<tab>signals` (signals are comma-separated).

### Dependencies
- `herdr` CLI
- `jq` (for JSON parsing)
- `date` (for epoch conversion)