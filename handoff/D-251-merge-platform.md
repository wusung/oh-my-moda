**Task ID:** D-251
**PR:** #754 https://github.com/wusung/oh-my-moda/pull/754
**分支：** D-251-swe-20262368
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-251-swe-20262368
**Head：** 6d8ac63d0ce37daea27ebf99e9e9a0afbe143ec5
**標題：** D-251: /clear 後仍可離開 worktree
**開立：** task_pr.py 2026-12-24 08:14:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
在 worktree 內執行 `/clear`（別名 `/reset`、`/new`）後，新會話沿用目前的 worktree，可以用 `ExitWorktree` 離開（REQ-189 FR-189-21，AC-189-24、25）。

**原因**：D-235 之後，換到不同的會話 id 一律改讀新 id 的狀態檔。`/clear` 的新會話沒有檔案，狀態因此消失，但目前目錄仍在 worktree 內。

**做法**
- 新增 `state::carry(id)`：沿用行程內的狀態，以新 id 另寫一份；舊會話的檔案不讀也不改。沒有進入 worktree 或不保存會話時不寫檔。
- `attach_history` 由呼叫端指定狀態來源：`/clear` 傳 `state::carry`；啟動、`/resume`、`/teleport` 傳 `state::bind`，行為不變。
- `/clear` 改成先清畫面再切換，狀態寫檔失敗的警告才看得到。
- 離開前的驗證（`state::verify`）與寫入隔離不變。

**測試**
- 新增 `d251_clear_keeps_worktree.rs`（互動模式 PTY，13 項）與兩項單元測試。修正前 13 項中有 11 項失敗。
- 併入 main 後 `cargo test --workspace`：3939 通過、0 失敗、9 忽略。
- PATH 找不到 bwrap 時，新測試連跑 3 次都通過（併入 main 前執行）。

**不含**：`ExitWorktree` 的 `keep`／`remove`（D-249）、寫入主工作樹的隔離（D-250）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #754 3c7d3ed5b2b2ca46eeb6e771e5b7b8ec458b9561（pr_merge.py）
