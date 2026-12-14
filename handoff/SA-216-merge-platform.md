**Task ID:** SA-216
**PR:** #133 https://github.com/wusung/oh-my-moda/pull/133
**分支：** SA-216-lead-sync
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/lead-sa216-backlog-sync
**Head：** f32b16aa51e8e936d2dae64cd2956b8e9419952e
**標題：** SA-216 結案：backlog 標 Done，guard 放行 decide 階段關 tab 釋放 swe 名額
**開立：** task_pr.py 2026-12-14 20:46:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-216
**分支:** SA-216-lead-sync
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/lead-sa216-backlog-sync
**派工單:** Lead 操作變更（SA-216 結案，無 swe 派工；LEAD-unblock-20261214）

## 本次修正與原因

SA-216 輪數上限 / 裁決流程收尾，並釋放 swe 名額：

1. `oh-my-moda/docs/requirements/backlog.md`：SA-216 狀態 Pending → Done（功能 `--include-partial-messages` (REQ-214) 已在 main 完整實作；見 args.rs:139、main.rs:132；測試 sa012_output_format.rs:331、:543；swe-20261316 分支 0 commit、工作樹乾淨，分支為 main 祖先 4569fa6a）。
2. `scripts/hooks/herdr-prompt-guard.sh`：swe tab 關閉守衛放行 `decide` 階段（swe_facts.py 已回傳 decide：分支 0 commit、無未提交改動、## Reply 寫「請 lead 裁決／無變更」），與 lib-roles.sh swe_facts.py「關 tab 釋放名額」一致，讓 SA-216-swe-20261316 tab 可關閉，釋放 swe 名額。

## 修正提交（`git log --oneline main..HEAD`）

f32b16aa lead: SA-216 結案，backlog 標 Done；guard 放行 decide 階段關 tab 釋放 swe 名額

## 驗收條件（REQ-214 AC）

- `--include-partial-messages` 旗標存在於 main：args.rs:139、main.rs:132（須搭配 `--output-format stream-json`）
- `sa012_include_partial_messages_requires_stream_json` 與 `sa012_stream_json_include_partial_messages` 測試皆通過
- SA-216 backlog 狀態 Done；swe-20261316 tab 已關閉釋放名額（CAP=2 回復 2/2）

本機已在 worktree 內 commit，CI 以 GitHub Actions 最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
