**Task ID:** D-287
**PR:** #841 https://github.com/wusung/oh-my-moda/pull/841
**分支：** D-287-swe-20262453
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-287-swe-20262453
**Head：** 590fd906c408b901d294249f732940418d2a8af9
**標題：** D-287: 登記目錄不依 HOME 環境變數
**開立：** task_pr.py 2026-12-26 07:39:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
- 修正 review FAIL 重驗段（`handoff/D-287-verify-fail.md`，head c1c1f05a8）：共用 spawn helper 未設登記根目錄 seam。
  - `tests/d114_support/mod.rs` `command()`：`env_clear()` 後只設 `HOME`，本次補 `OMMD_TEST_REGISTRY_ROOT=<tempdir>/registry`（影響 d235 `l4_state_is_read_only_in_the_sandbox`）。
  - `tests/d196_support/mod.rs` `run()`：同上，補 `OMMD_TEST_REGISTRY_ROOT=<tempdir>/registry`（影響 d196 `sandbox_and_deny_read_apply`）。
- 僅測試建置生效（`test-registry-root` feature）；不改實作、不加 `#[ignore]`。
- 筆記：`docs/notes/swe/D-287.md` 新增 `## 2026-12-26 swe-20262458`，同一 commit。

## 本次修正與原因
- 根因：上一輪只補直接 spawn ommd 的 d141／sa317；共用 helper 內的 spawn 點漏列，前一輪全 workspace 驗證帶全域變數，未能看出。
- 掃描：`rg -n "CARGO_BIN_EXE_ommd"` 所有 spawn 點；其中 d114／d196 為本次修正。其餘 spawn 點未在退回檔點名，且不啟用 sandbox 的測試不在本次範圍。

## 未做項目
- 無。退回檔未列「屬其他任務」條件。
- 另見下方「驗證」之 flaky 註記。

## 驗證（本機，worktree `oh-my-moda/`）
- `cargo check --workspace --tests`：`Finished \`dev\` profile`（無 error；既有 warning）。
- 不設全域變數、單檔執行：`d235_worktree_state` 10 passed；`d196_hook_safety` 13 passed；`d141_sandbox_settings` 21 passed；`sa317_managed_sandbox` 4 passed。
- 真實登記 `~/.local/state/ommd/sandbox`：執行前後 mtime 皆 `2026-12-26 05:42:07`，僅含 `lock`。
- 全 workspace：`OMMD_TEST_REGISTRY_ROOT=<mktemp> cargo test --workspace --no-fail-fast`：341 個 `test result` 行，合計 4694 passed，1 failed（`d149_prompt_typeahead::typed_ahead_yes_never_answers_worktree_prompts`，TUI 等待逾時「等不到第 3 個請求」）。同一測試單獨重跑 9 passed，判定為負載下的時序 flake，與本次改動無關；CI 為最終判定。
- 全 workspace 以全域變數跑、未在無全域變數下跑全 workspace（會寫真實登記）。

## 驗收條件（沿用 D-287-lead.md 裁決 A）
- 登記目錄仍由 passwd 家目錄決定；測試只透過 seam 寫 tempdir；`serial()` 保留；不改 `trust.rs`、不加 `#[ignore]`。
- fail-open 疑點（`link_registry.rs` `current()`）另登錄 defect，不在本 PR 修。

## 提交
```
git log --oneline main..HEAD
```
見 PR 紀錄 commit 列表（3 個提交：cccd8b912、c1c1f05a8、590fd906c）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
