**Task ID:** SA-346
**PR:** #1034 https://github.com/wusung/oh-my-moda/pull/1034
**分支：** SA-346-swe-20262690
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262690
**Head：** 7a20f087067e835bd64d4f9099da1f2ca3f28a93
**標題：** hook 可結束回合、改寫工具結果並顯示訊息
**開立：** task_pr.py 2026-12-30 13:28:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-346
分支: SA-346-swe-20262690
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262690
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-swe-20262690.md

## 範圍

REQ-309 批次 1c。1a（#1013）與 1b（#1025）已合入。第 2 批（`prompt_id`、`effort` 等輸入欄位與其餘事件）未做，所以合入後 SA-346 維持 In Progress。

## 改動

- **`PreToolUse` 的 `continue: false`／`stopReason`：** 同一次回覆的工具都處理完後結束回合，不再請求模型，也不執行 `Stop` hook。不影響該工具是否執行；搭配 `ask` 時，核准才會結束。理由寫入會話紀錄。`-p` 與互動模式都適用。
- **`updatedToolOutput`／`updatedMCPToolOutput`：** `PostToolUse` 可以換掉模型看到的工具結果，例如遮蔽機密。必要欄位缺少或型別錯誤時不採用，並在 stderr 警告。
- **`systemMessage`：** `PreToolUse`、`PostToolUse`、`PostToolUseFailure`、`Stop` 可以顯示訊息給使用者。互動模式顯示在畫面，stream-json 輸出 `informational` 事件；不送給模型，也不寫入會話紀錄。
- `docs/usage.md` 補上三項說明，標為 v0.12.0 起。

## 已知限制（已寫入使用說明）

- 工具輸出過長而存成檔案時，hook 收到的是檔案路徑與開頭一段。只取代部分文字會留下檔案路徑，模型仍可讀到完整輸出。
- Agent、Skill 等工具不支援取代結果。
- 互動模式的畫面仍顯示原本的結果，只有模型、會話紀錄與 stream-json 使用取代後的內容。

## 測試（GitHub Actions）

| 測試 | commit | 結果 |
|---|---|---|
| `oh-my-moda-cli sa346_` | `7a20f0870`（本 PR 的 head） | 42 過、0 失敗（run 52682885816） |
| `oh-my-moda-hooks --lib` | `7a20f0870` | 163 過、0 失敗（run 52683289703） |
| `oh-my-moda-agent` 整合測試 | `7a20f0870` | 294 過、0 失敗（run 52683488988） |
| `oh-my-moda-agent --lib` | `09744a521` | 1356 過、0 失敗（run 52681958031） |
| `oh-my-moda-cli` 整合測試整套 | `7a20f0870` | 2977 過、0 失敗、5 略過（run 52683792308） |

`7a20f0870` 只改測試輔助函式 `d196_support/mod.rs`，所以 agent 的單元測試沿用 `09744a521` 的結果。

`09744a521` 上 `sa346_` 曾有 1 項失敗（run 52682256369）：測試輔助函式不允許 `PreToolUse` 結束回合時沒有工具結果，`7a20f0870` 已修正。run 52683120300 失敗是因為 `oh-my-moda-hooks` 沒有整合測試目標，指令用錯。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1034 3e772d3efebe5516d826a15447871a2a52285bf4（pr_merge.py）
