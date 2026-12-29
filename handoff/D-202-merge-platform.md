**Task ID:** D-202
**PR:** #1008 https://github.com/wusung/oh-my-moda/pull/1008
**分支：** D-202-swe-20262658
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-20262658
**Head：** aa29ccdd7949fdb0b078a56705cbe4d521df68c2
**標題：** PreToolUse hook 的 additionalContext 送給模型
**開立：** task_pr.py 2026-12-30 04:29:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-202 第 2 部分，REQ-004 FR-004-13、14）

`PreToolUse` hook 輸出的 `additionalContext` 現在會送給模型，行為與 Claude Code 相同：

- 接在工具結果之後送出，標明工具名稱與呼叫代號，不修改工具結果本身。同一次回覆呼叫多個工具時，接在全部結果之後，依呼叫順序排列。
- 任何決策都會送達，包含 `deny`、exit 2、規則拒絕與命令失敗；內容不影響是否執行。
- 多個 hook 的內容依設定順序全部送達；超過 10,000 字元時存檔，只送路徑與預覽。
- 內容寫入會話紀錄，恢復會話時重放，不重新執行 hook。

第 1 部分（`Stop` hook）已由 #999 合入。

## 行為變更（需列入 v0.12.0 changelog）

- 只輸出 `additionalContext` 且結束碼不是 0 或 2 的 hook，不再顯示為 hook 失敗。
- `additionalContext` 型別錯誤時整份輸出無效；有效的 `deny` 仍然擋下。

說明在 `docs/usage.md`「PreToolUse hook 的 `additionalContext`」。

## 一併處理

D-222 剩下的測試：核准工具真的改寫 Bash 命令，並確認執行的是改寫後的命令、hook 只執行一次。產品行為沒有改變。

## 測試（GitHub Actions）

- hooks 單元測試：`hook::`、`http::`
- agent 單元測試：`loop_::`
- cli 整合測試：`d202_`、`d196_`、`d219_`、`d144_`、`d183_`、`sa311_`、`sa348_`、`d209_`、`sa355_`、`d217_`、`d198_`

以上全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1008 73ea8e49575d7c701e5a527d7215c4da67423b1b（pr_merge.py）
