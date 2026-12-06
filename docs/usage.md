### 前向子代理指令

ommd 支援透過 `/forward-subagent` 指令將工具呼叫轉發給子代理，以實現更細粒度的代理協作。

- `/forward-subagent <agent_id> <message>`：將 `<message>` 作為工具呼叫傳送給指定的子代理 `<agent_id>`（必須是有效的 UUID）。
  - 子代理必須已經啟動並註冊至主代理的子代理管理器。
  - 轉發的訊息會被子代理視為一般工具呼叫，子代理會執行並將結果返回至主代理。
  - 若子代理不存在或無法聯繫，主代理會回傳錯誤訊息。

使用範例：
```bash
ommd /forward-subagent 123e4567-e89b-12d3-a456-426614174000 "read /path/to/file"
```

### 權限提示與自動允許清單

ommd 的權限系統已加強，支援更精細的工具允許與拒絕清單，以及改進的權限提示格式。

- `--allowed-tools <tool1>,<tool2>,...`：指定允許的工具清單，只有在此清單中的工具才會被允許執行（若未設定則預設允許所有工具）。
- `--disallowed-tools <tool1>,<tool2>,...`：指定禁止的工具清單，列表中的工具將被拒絕執行（與 `--allowed-tools` 合併時，disallowed 優先）。
- 權限提示現在會顯示工具的易讀名稱與參數摘要，例如：
  - `● Bash(ls -l)` 表示即將執行 Bash 工具，參數為 `ls -l`。
  - `⎿ file.txt` 表示工具執行結果的摘要。
- 在 `--permission-prompts auto` 模式下，系統會自動允許符合 `--allowed-tools` 且不符合 `--disallowed-tools` 的工具，減少彈出提示頻率。

這些功能使得在自動化環境中可以更安全地限制 ommd 能使用的工具，同時在互動模式下提供清晰的操作預覽。