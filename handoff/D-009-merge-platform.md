**Task ID:** D-009
**PR:** #408 https://github.com/wusung/oh-my-moda/pull/408
**分支：** D-009-swe-20261865
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-009-swe-20261865
**Head：** 9aebc296704497a8faf654ed75bfb54ade84f0e6
**標題：** D-009: deny/auto permission message consistency fix
**開立：** task_pr.py 2026-12-20 01:50:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-009
**分支：** D-009-swe-20261865
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-009-swe-20261865
**本次修正：** 將 deny/auto 權限路徑的 Prompt 原因語氣中和邏輯，從 `oh-my-moda-agent/src/loop_.rs::permission_gate` 的 inline 块抽入新檔 `oh-my-moda-agent/src/loop_/d009_manual_reason.rs::on_prompt_permission`；deny/auto 路徑的拒絕／放行訊息改為「per-call approval required」，不再結尾附「Manual 模式：需逐次核准」，純 Manual 模式（prompts=User 且非 deny_instead_of_prompting）保留原 reason。連帶移除 inline 12 行，使 `loop_.rs` 回到模組化基準 1368 行、`permission_gate` 降至 98 行，消除 CI lint 違規（檔 ≤800、fn ≤100）。筆記於 `docs/notes/swe/D-009.md`。
**原因：** 頭盤 1781df311 已修正訊息內容，但以 inline 塊寫入已近上限的 `loop_.rs`，導致 `loop_.rs` 檔案 1380 > 基準 1368 與 `permission_gate` 111 > 100，CI lint job=lint（run 50511111233）擋下 PR #408，合入 main 前未通過。
**驗收條件：** `cargo check --workspace--tests` 與 `cargo test --workspace--no-fail-fast` 皆通過；`scripts/py/module_lint.py` 顯示 MODULE-LINT OK；deny/auto 路徑訊息不再殘留 Manual mode 說詞（既有測試 `d023_interactive_tool_rendering.rs` 斷言輸出不得含 `Manual 模式`）。
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-009-swe-20261865 log --oneline main..HEAD：**
9aebc2967 D-009: deny/auto 權限訊息不殘留 Manual mode 說詞（模組化重構）
1781df311 fix(D-009): deny/auto permission message no longer leaks Manual mode wording

**已合入：** PR #408 15b38d9e0b7740d1e5377580e0f5f7cfe9dd0778（pr_merge.py）
