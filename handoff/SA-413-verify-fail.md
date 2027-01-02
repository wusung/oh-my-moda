**Task ID:** SA-413

## 重驗：PR #1248 lead 審查不通過（head 7c343be62c96881541011a510417a40d0bcddb1f）

**分支／worktree：** `SA-413-swe-20263129` ／ `/home/ubuntu/Workspace/oh-my-moda-wt/SA-413-swe-20263129`

1. `PermissionDenied`、`UserPromptExpansion` 已移入 `SUPPORTED`，代理端卻沒有觸發點：使用者設定後靜默不觸發。兩者都要接線（FR-309-25、26；`UserPromptExpansion` 本單只做 `slash_command`，AC-309-22～24）。
2. `sa413_hooks.rs` 要走實際行程（本機 stub、hook 寫紀錄檔），逐項對 AC-309-18～24、32～35，每列有只差一個條件的對照；只呼叫 Hooks API 不算驗收。做不到的 AC 逐項寫原因。
3. `SubagentStart`、`StopFailure`、`PostToolBatch` 依上述 AC 自行核對，不符就修。
4. 用 `quick_test.py` 驗證，**本機不跑任何 cargo**（前一輪違反）。
5. PR 的 `windows-build` 必須是 success。

修好後 commit、`task_pr.py open SA-413` 重推。

**分類：** 實作缺陷
