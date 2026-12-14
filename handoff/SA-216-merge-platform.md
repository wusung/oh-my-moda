**Task ID:** SA-216
**PR:** #133 https://github.com/wusung/oh-my-moda/pull/133
**分支：** SA-216-lead-sync
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/lead-sa216-backlog-sync
**Head：** eba79aa5810d2bf63769a31cbf44c10590bf491d
**標題：** SA-216 結案：backlog 標 Done（功能已在 main 完整實作）
**開立：** task_pr.py 2026-12-14 20:56:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-216
**分支:** SA-216-lead-sync
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/lead-sa216-backlog-sync
**派工單:** Lead 操作變更（SA-216 結案，無 swe 派工；LEAD-unblock-20261214）

## 本次修正與原因

SA-216 裁決流程收尾，並釋放 swe 名額：

`oh-my-moda/docs/requirements/backlog.md`：SA-216 狀態 Pending → Done（功能 `--include-partial-messages` (REQ-214) 已在 main 完整實作；見 args.rs:139、main.rs:132；測試 sa012_output_format.rs:331、:543；swe-20261316 分支 0 commit、工作樹乾淨，分支為 main 祖先 4569fa6a）。

`scripts/hooks/herdr-prompt-guard.sh` 的 decide 階段改動已還原，流程面防護由 coordinator PR #134 處理，本 PR 僅保留 backlog SA-216 結案改動。

## 修正提交（`git log --oneline main..HEAD`）

eba79aa5 lead: SA-216 結案，backlog 標 Done（guard 修改還原，交由 coordinator PR #134 處理）

## 驗收條件（REQ-214 AC）

- `--include-partial-messages` 旗標存在於 main：args.rs:139、main.rs:132（須搭配 `--output-format stream-json`）
- `sa012_include_partial_messages_requires_stream_json` 與 `sa012_stream_json_include_partial_messages` 測試皆通過
- SA-216 backlog 狀態 Done；swe-20261316 tab 已關閉釋放名額（CAP=2 回復 2/2）

本機已在 worktree 內 commit，CI 以 GitHub Actions 最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
