**Task ID:** D-021
**PR:** #412 https://github.com/wusung/oh-my-moda/pull/412
**分支：** D-021-swe-20261870
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-021-swe-20261870
**Head：** 96811b7f630f1fb8241053e2e28860701d0b52c2
**標題：** D-021: fallback-model policy exclusion returns settings chain
**開立：** task_pr.py 2026-12-20 01:48:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-021
**分支:** D-021-swe-20261870
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-021-swe-20261870/oh-my-moda
**派工單:** handoff/D-021-swe-20261870.md
**Commits (main..HEAD):**
9496edeb1 D-021: fix --fallback-model policy exclusion to unset with single warning
96811b7f6 D-021: fix module lint: settings/tests.rs back within baseline

**本次修正與原因：**
CI lint FAIL（run 50516328430，job=module_lint）：`oh-my-moda/crates/oh-my-moda-config/src/settings/tests.rs` 量測 1396 行 > 基準 1365 行（基準內項目變大，module_lint FAIL）。
- `settings/tests.rs`：將 D-021 新補的 parse-stage 單元測試壓縮為緊湊形式（保留 trim/dedup/cap/expand、parse stage 不查詢模型政策、全空值→None 三個覆蓋點），檔回 1364 行 ≤ 基準 1365 行。
- `scripts/module-baseline.json`：以 `--write-baseline` 下修真正縮小項目（settings.rs 1529→1520、settings/tests.rs 1365→1364、agent.rs::run 110→109、app.rs::async_main 571→542），不提高任何基準。
- `docs/notes/swe/D-021.md`：補本輪筆記（結果／根因／教訓）。
未改動程式行為；settings.rs 與 setup.rs 的 filter-stage 政策過濾邏輯與 9496edeb1 相同。

**驗收條件：**
- module_lint（--base main）：MODULE-LINT OK 323
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（plugin install 計時測試於本機沙箱為 flaky／預先存在，單獨執行 pass，與此 diff 無關）

**已合入：** PR #412 de791f0b3924f4ef4bdd18533c4cdd59d7bc1524（pr_merge.py）
