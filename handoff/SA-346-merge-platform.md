**Task ID:** SA-346
**PR:** #1013 https://github.com/wusung/oh-my-moda/pull/1013
**分支：** SA-346-swe-20262662
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262662
**Head：** c79e0777b71104dc0498676c17205bfc368fb0ec
**標題：** PreToolUse hook 的 matcher 改用 Claude Code 規則
**開立：** task_pr.py 2026-12-30 05:59:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-346 批次 1a，REQ-309 FR-309-02、AC-309-01 的 `PreToolUse` 部分）

`PreToolUse` hook 的 `matcher` 以前一律當成正規表示式，現在與 Claude Code 相同：

- 省略、空白或 `*`：全部符合。
- 只含英數、`_`、`-`、空白、`,`、`|`：工具名稱清單，須完整相符並區分大小寫。`Edit, Bash` 現在有效，`Ba` 不再符合 Bash。
- 其他寫法：不錨定的正規表示式，例如 `^Web`。

設定檔與外掛的 hook 規則相同，`Interrupt` 也共用同一份比對程式，行為不變。

## 行為變更（需列入 v0.12.0 changelog）

**把關用的 hook 涵蓋範圍可能變小，升級前請檢查：**

- `Edit` 不再涵蓋 `NotebookEdit`，請寫 `Write|Edit|NotebookEdit`。
- `mcp__github` 不再涵蓋該伺服器的所有工具，請寫 `mcp__github__.*`。
- `Web` 這類部分名稱請寫完整名稱或 `^Web`。

清單中有不存在的工具名稱，或只寫 MCP 伺服器時，啟動時警告並附建議寫法。名稱正確、只是涵蓋範圍變小的寫法（`Edit`）不警告。

## 規格沒寫、這次決定的

- ommd 有五個工具的 `tool_name` 與 Claude Code 不同，例如 `EnterWorktreeTool`、`todowrite`。名稱清單兩種寫法都接受，否則照 Claude Code 寫的設定會失效。
- 逐個名稱檢查，不是整個 matcher 都不相符才警告：`Bash|Edti` 也會指出 `Edti`。

## 不在這個 PR

`PostToolUse`、`PostToolUseFailure`（批次 1b）與 `updatedToolOutput` 等輸出欄位（批次 1c）。

## 測試

- 單元測試：比對表、別名、警告與建議、內建工具清單同步。
- 端到端 `sa346_`：7 種 matcher 與外掛 hook，以 Bash 是否被擋下判斷 hook 有沒有觸發。
- 既有 hook 測試：`sa348_`、`sa341_`、`d201_`、`d196_`、`d177_`、`d182_`、`d209_`、`d095_worktree`、`boot3_`、`d218_`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1013 da9603dc1dfd8b65eee847480abf9a771befd32f（pr_merge.py）
