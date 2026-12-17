**Task ID:** SA-097
**PR:** #276 https://github.com/wusung/oh-my-moda/pull/276
**分支：** SA-097-swe-20261606
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-20261606
**Head：** f1b5d33b897f0dbd9c1b07b868f8f6904178bc30
**標題：** SA-097: 實作 Vim mode
**開立：** task_pr.py 2026-12-17 18:56:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-097 修正 PR #276 與 main 的衝突（merge main），重推同一張 PR

Task ID: SA-097
分支：SA-097-swe-20261606
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-20261606
本次修正：在 worktree 執行 `git merge main`（不 rebase／force），僅 crates/oh-my-moda-config/src/settings.rs 發生衝突（SA-097 的 vim 設定區段與 main 的 checkpoint 區段在同一處），兩邊皆保留；補寫 docs/notes/swe/SA-097.md 修正輪筆記（與修正同一個 commit）；移除 settings.rs 一處多餘空行使 module_lint 行數回到基準內（1529 ≤ 基準 1529）。
原因：PR #276 head 93878daa 與 main 無法自動合併，被擋於合入前（分類：實作缺陷；見 handoff/SA-097-verify-fail.md）。
git log --oneline main..HEAD：
f1b5d33b SA-097: 修正 PR #276 與 main 的分支衝突（merge main）
93878daa SA-097: 實作 Vim mode（REQ-077）
驗收條件：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（settings::vim 4 測試、commands::vim 4 測試通過）
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0，無新違規
- commit f1b5d33b 訊息含 SA-097；筆記與修正同一個 commit

**已合入：** PR #276 fed61b5a1e4936b8043142c6175bc6e3592b9ea7（pr_merge.py）
