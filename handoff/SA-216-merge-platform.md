**Task ID:** SA-216
**PR:** #133 https://github.com/wusung/oh-my-moda/pull/133
**分支：** SA-216-lead-sync
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/lead-sa216-backlog-sync
**Head：** 8fff3dd801f809e2698df6265bce3246afa15c9f
**標題：** SA-216 結案：backlog 標 Done（功能已在 main 完整實作）
**開立：** task_pr.py 2026-12-14 21:32:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-216
**分支:** SA-216-lead-sync
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/lead-sa216-backlog-sync
**派工單:** /home/ubuntu/Workspace/oh-my-moda-wt/lead-sa216-backlog-sync/handoff/SA-216-swe-20261341.md

## 本次修正與原因

merge-guard 擋下 PR #133（/home/ubuntu/Workspace/oh-my-moda-wt/lead-sa216-backlog-sync/handoff/SA-216-verify-fail.md）：「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」。本任務純為文件變更（backlog.md SA-216 Pending→Done；herdr-prompt-guard.sh 決定階段改動已於 eba79aa5 還原，流程面防護由 coordinator PR #134 處理），故不改程式碼；本輪僅補寫 docs/notes/swe/SA-216.md 修正筆記（結果／根因／教訓）。

本機驗證：`cargo check --workspace --tests` 及 `cargo test --workspace --no-fail-fast` 均全綠（0 失敗；先前 sa154_interactive_rendering 單次抖動，單獨重跑及全區重跑皆通過）。

## 修正提交（`git log --oneline main..HEAD`）

8fff3dd8 Merge branch 'main' into SA-216-lead-sync
4c66ed9b SA-216: 補寫 swe-20261341 修正筆記（純文件任務 PR 說明缺「純文件：是」標記，merge-guard 擋 PR）
eba79aa5 lead: SA-216 結案，backlog 標 Done（guard 修改還原，交由 coordinator PR #134 處理）
f32b16aa lead: SA-216 結案，backlog 標 Done；guard 放行 decide 階段關 tab 釋放 swe 名額

## 驗收條件（REQ-214 AC）

- `--include-partial-messages` 旗標存在於 main：args.rs:139、main.rs:132（須搭配 `--output-format stream-json`）
- `sa012_include_partial_messages_requires_stream_json` 與 `sa012_stream_json_include_partial_messages` 測試皆通過
- SA-216 backlog 狀態 Done；swe-20261316 tab 已關閉釋放名額（CAP=2 回復 2/2）

**純文件：** 是

**已合入：** PR #133 b8876d19e04172effdaac68e9517b4475e7ad5b5（pr_merge.py）
