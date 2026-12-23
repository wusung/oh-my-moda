**Task ID:** D-201
**PR:** #712 https://github.com/wusung/oh-my-moda/pull/712
**分支：** D-201-swe-20262323
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-201-swe-20262323
**Head：** 0f83602cc240089c2c7bc3896affa563b316b3e7
**標題：** D-201、D-203: 警告不支援的 hook 事件，並修正 HTTP hook 白名單的 null
**開立：** task_pr.py 2026-12-23 16:06:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-201、D-203
**分支：** D-201-swe-20262323
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-201-swe-20262323
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-201-swe-20262323.md

## 問題

- **D-201：** hook 設在 ommd 不支援的事件（例如 `UserPromptSubmit`）或名稱拼錯時不會執行，也沒有警告，使用者會以為檢查有效。外掛附的 hook 也一樣。
- **D-203：** 專案設定把 `allowedHttpHookUrls` 或 `httpHookAllowedEnvVars` 寫成 `null`，會取消使用者自己設的限制。

## 改動

- 啟動時，每個設定檔的每個不支援或不明事件警告一次，附 hook 數量；只差大小寫時提示正確名稱。事件名稱顯示前會移除控制字元並限制長度。
- 載入附有 hook 的外掛時警告一次。ommd 仍不執行外掛的 hook。
- command hook 有 `args` 時警告參數不會傳入（lead 追加）。這是暫時措施，獨立放在 `settings/hook_args.rs`，D-209 合入時移除。
- `ommd hooks` 與警告共用 `settings/hook_events.rs` 的事件清單。
- 合併設定前移除這兩個白名單鍵的 `null`，等同該層沒有設定。其他鍵、`[]` 與型別錯誤的處理不變。
- `docs/usage.md` 補上支援的事件、各種警告，以及短於 6 個字元的標頭值不會遮蔽。

hook 的執行與決策邏輯沒有改動。

## 驗證

- 修正前，D-201 新測試 9 項中 8 項失敗，D-203 新測試 5 項中 2 項失敗。
- 併入 main 後，`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 共 3394 項通過、0 失敗、6 項略過。
- `module_lint` 通過，`settings.rs` 行數沒有增加。
- M1～M6 與測試的對應見派工單 Reply。

## Commits

```
0f83602cc D-201: 併入 main（#693、#709），解 settings.rs 衝突，更新 args 已知限制
699634873 D-203: HTTP hook 白名單的 null 不再取消較低層的限制
0e725b8c6 D-201: 警告不會執行的 hook 事件、外掛 hook 與遺失的 args
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #712 d6e9871a366e50927b04c7272dcc96e4d2596011（pr_merge.py）
