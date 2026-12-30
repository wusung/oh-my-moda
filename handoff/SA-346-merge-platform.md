**Task ID:** SA-346
**PR:** #1025 https://github.com/wusung/oh-my-moda/pull/1025
**分支：** SA-346-swe-20262678
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262678
**Head：** d100c63aa43ae4da8aa378953ec30b8de2ebdee0
**標題：** 支援 PostToolUse 與 PostToolUseFailure hook
**開立：** task_pr.py 2026-12-30 08:16:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-346 批次 1b，REQ-309）

ommd 現在執行 `PostToolUse` 與 `PostToolUseFailure` hook。以前設在這兩個事件的 hook 不會執行，啟動時只印警告。

- 工具成功後執行 `PostToolUse`，失敗後執行 `PostToolUseFailure`。matcher、`onFailure`、`timeout`、HTTP hook、外掛 hook 與 `PreToolUse` 共用同一套機制，子代理內也適用。
- hook 可用 `additionalContext`、`decision: "block"` 或 exit 2 把說明送給模型。內容接在同一批的全部工具結果之後，並寫入會話紀錄。
- `PostToolUse` 的 `continue: false` 結束回合：同一批的其他工具執行完後不再請求模型。
- `tool_response` 換成 Claude Code 的欄位（Bash、Read、Write、Edit、Glob、Grep、Agent、Skill、MCP）。
- 只有真正執行過的工具會觸發；沒有符合的 hook 時不讀檔、不準備輸入。

## 與規格或 Claude Code 不同之處

行為以 Claude Code 2.1.358 實測為準。以下與它不同：

- 多個 hook 的內容依設定順序排列（FR-309-03）；Claude Code 依完成順序。
- 送給模型的文字多了呼叫代號，並行呼叫時才對得到結果。
- Bash 的 `stdout`、`stderr` 分開提供；Claude Code 合併在 `stdout`。`grep` 沒有找到等情況的 `returnCodeInterpretation` 文字不同。
- Read 的 `content` 沒有結尾換行，只讀部分內容時沒有 `totalLines`。
- 輸入沒有 `prompt_id`（批次 2）、`effort`、`model`、`context_window`、`mcp_server`。

## 行為變更（需列入 v0.12.0 changelog）

- 設定檔與外掛中已有的 `PostToolUse`、`PostToolUseFailure` hook 升級後會開始執行，包括原本為 Claude Code 寫的。
- 這兩個事件的 matcher 寫了不存在的工具名稱時，啟動時會警告。
- hook 回傳 `updatedToolOutput` 或 `updatedMCPToolOutput` 時會警告：模型仍收到原本的結果，不能用來遮蔽機密。

## 不在本次（批次 1c）

- `updatedToolOutput`、`updatedMCPToolOutput`、`systemMessage`。
- `PreToolUse` 的 `continue: false`。

## 測試（GitHub Actions）

- 單元測試：hook 結果的判定與合併、輸入欄位、`tool_response` 與差異的轉換、matcher 與警告。
- 端到端 `sa346_`：觸發與不觸發的對照、輸入內容、檔案工具的結果、三種回饋、失敗與逾時、提早結束與恢復會話、並行、HTTP、外掛、子代理、互動模式。
- 既有測試中把 `PostToolUse` 當成「不支援的事件」的例子，改用 `SessionStart`、`SessionEnd`。
- 都在本 PR 的 commit `d100c63aa` 上執行並通過：`sa346_` 17 項跑兩次；config lib 1152、hooks lib 151、agent lib 1317、agent 整合 290、cli 整合 2863 項。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1025 52ae0b79ea6d319902e239f4791a4e123b392c1b（pr_merge.py）
