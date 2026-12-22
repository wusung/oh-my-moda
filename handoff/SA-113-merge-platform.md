**Task ID:** SA-113
**PR:** #396 https://github.com/wusung/oh-my-moda/pull/396
**分支：** SA-113-swe-20261843
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-113-swe-20261843
**Head：** 5c0932ed4f8a18cb851f0d80b2417ef600dbae9f
**標題：** Redo：settings autoCompactWindow 讀寫改為頂層鍵，使 /autocompact 新 session 以 settings 值生效
**開立：** task_pr.py 2026-12-19 21:03:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-113 Redo：/autocompact 設定驗收失敗修正（AC-094-05）

**Task ID:** SA-113
**分支:** SA-113-swe-20261843
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-113-swe-20261843
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-113-swe-20261843.md
**提交 (main..HEAD):**
5c0932ed4 SA-113: Redo 修正 settings autoCompactWindow 讀寫改為頂層鍵，讓 /autocompact 新 session 以 settings 值生效（AC-094-05）

**修改檔與原因：**
- oh-my-moda/crates/oh-my-moda-config/src/autocompact_window.rs：read_settings_value 先讀頂層 autoCompactWindow，舊鍵 context.autoCompactWindow 作為相容 fallback；persist_window 寫回頂層 autoCompactWindow（REQ-094 FR-094-02 設定鍵 SETTINGS_KEY）。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact.rs：effective_window 先讀頂層鍵再讀 context.autoCompactWindow；set_window 寫頂層鍵；doc 誤植（寫入 settings context.autoCompactWindow）更正。
- oh-my-moda/crates/oh-my-moda-config/src/autocompact_window/tests.rs、oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs：改為頂層鍵驗證，補舊鍵 fallback 與顯示路徑測試。
- docs/notes/swe/SA-113.md：Redo 筆記（結果／根因／教訓）。

**驗收條件（對應退回原因 AC-094-05）：**
- settings 設 autoCompactWindow: "30%"（頂層 key）→ 新 session `/autocompact` 顯示 30%，不再停留預設 50%。
- `/autocompact 80%` → 顯示 80%，寫回 settings 頂層 autoCompactWindow: "80%"。
- cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全部通過。

**分類：** 實作缺陷；僅修本任務問題，未實作退回檔註明屬其他任務的條件。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #396 72e486c290a0cd75798bfe54d2f0bace2ce2e447（pr_merge.py）
