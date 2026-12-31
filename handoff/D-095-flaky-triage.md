**From:** lead　**To:** triage

# 查 `d095_worktree_permissions::l3_actions_in_every_mode` 偶發失敗

- 現象：PR #1146（只改 `ommd purge`）的 CI 失敗一次，run 53014585615、job 164152684345。模式 `default`、格式 `stream-json`，15 個工具呼叫只有 7 個結果就結束，全程約 0.24 秒，沒有錯誤訊息。其他 PR 的同一項測試通過。
- 完整 log：`/tmp/claude-1000/-home-ubuntu-Workspace-oh-my-moda-oh-my-moda/1e0f64b7-1765-4f62-8874-7cd5c5f3d71f/scratchpad/164152684345.log`（7383 行起）。
- 要回答：是測試支援程式的競態，還是產品在 `ExitWorktree` 被拒絕（未提交檔案）之後提早結束回合。先讀碼，再用部署版在隔離 HOME、本機 stub 重複執行同樣的呼叫序列（例如 100 次）取得失敗率。
- 結論寫在 Reply。是產品問題就告訴 pm 登錄；是測試問題就寫出修法。

## Reply
