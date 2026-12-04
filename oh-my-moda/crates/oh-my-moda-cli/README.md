# oh-my-moda-cli

`ommd` 是 `oh-my-moda` 的命令列工具，用於管理 Herdr agent 實例與執行 agentic 工作流。

## 指令

### `instance` 子命令

管理 Herdr agent 實例。

#### `list`
列出所有 Herdr 實例。

```bash
ommd instance list
```

輸出範例：
```json
[
  {
    "pane_id": "wD:pT",
    "tab_label": "lead",
    "agent_name": "moda",
    "status": "idle"
  },
  {
    "pane_id": "wD:pV",
    "tab_label": "swe-1",
    "agent_name": "moda",
    "status": "working"
  }
]
```

#### `start <label>`
啟動指定 label 的 agent 實例。

```bash
ommd instance start swe-3
ommd instance start lead
```

支援的 label：
- `swe-<N>`（N 為數字，如 `swe-1`、`swe-2`）
- `lead`、`pm`、`platform`、`sa`、`coordinator`、`patrol`、`watchdog`

輸出範例：
```json
{
  "pane_id": "wD:pX",
  "status": "started"
}
```

#### `stop <pane_id>`
停止指定 pane ID 的 agent 實例。

```bash
ommd instance stop wD:pT
```

輸出範例：
```json
{
  "pane_id": "wD:pT",
  "status": "stopped"
}
```

#### `restart <pane_id>`
重啟指定 pane ID 的 agent 實例。

```bash
ommd instance restart wD:pT
```

輸出範例：
```json
{
  "pane_id": "wD:pT",
  "status": "restarted"
}
```

#### `logs <pane_id>`
輸出指定 pane ID 的最近 50 行 agent log。

```bash
ommd instance logs wD:pT
```

輸出範例：
```json
{
  "pane_id": "wD:pT",
  "lines": [
    "line1",
    "line2",
    "line3"
  ]
}
```

## 錯誤處理

所有指令皆以 JSON 格式輸出，錯誤訊息包含在 `error` 欄位。

範例：
```json
{
  "error": "Invalid label: invalid-label. Supported labels: swe-<N>, lead, pm, platform, sa, coordinator, patrol, watchdog"
}
```