**Task ID:** D-136
**PR:** #973 https://github.com/wusung/oh-my-moda/pull/973
**分支：** D-136-swe-20262613
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-136-swe-20262613
**Head：** c21945137bb1f9e308776ac13a15a009107f4e84
**標題：** plan 與 bypassPermissions 模式檢查受保護路徑
**開立：** task_pr.py 2026-12-29 22:10:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
plan 與 bypassPermissions 模式也檢查受保護路徑與關鍵路徑（AC-153-13）。

- plan：寫入受保護路徑、刪除關鍵路徑會詢問；`-p` 拒絕；`allow` 規則不能核准。
- bypassPermissions：寫入受保護路徑照常執行；刪除關鍵路徑會詢問，`-p` 拒絕。
- 使用說明更新各模式的結果。

測試（GitHub Actions）：config `permission` 444 項、agent `protected_paths` 4 項、cli `d136_` 6 項、`d135_` 10 項、`d314_` 12 項、`d133_` 11 項，全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #973 486849d3537d706af3ac6d92acff05b0ab7476d7（pr_merge.py）
