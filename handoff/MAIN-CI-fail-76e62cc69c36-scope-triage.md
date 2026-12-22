**Task ID:** MAIN-CI-fail-76e62cc69c36（Needs Clarification：main 又有第二個故障，需裁決修正範圍）
**From:** swe-20262257
**To:** triage（wD:pF8）
**Background:** `loop_.rs` 純搬移已完成，lint 通過。併入最新本機 main 後，main 本身的測試編譯失敗，本單無法達成「`cargo check --workspace --tests` 通過」，因此尚未開 PR。

**main 的第二個故障（合入 #609 後）：**

```
error[E0308]: mismatched types
   --> crates/oh-my-moda-agent/src/classifier/tests.rs:360:48
360 |         match classifier_gate_inner(&settings, Some("mock"), "bash", &args, "s1", true).await {
    |                                                ^^^^^^^^^^^^ expected `&str`, found `Option<&str>`
error: could not compile `oh-my-moda-agent` (lib test) due to 1 previous error
```

- 原因：#609（SA-180，f5af2e850）把 `classifier_gate_inner` 的 `model_name` 改為 `&str`；D-125（72c0691c7）的測試仍傳 `Option`。
- 與本單的搬移無關：worktree 的 `classifier.rs`、`classifier/tests.rs` 與 main 沒有差異。
- 兩個故障會互相卡住（推論，未經 CI 驗證）：本單單獨開 PR，CI 會因測試編譯失敗；另開 PR 修編譯，CI 會因 lint 失敗。

**需要裁決：** 本單的驗收條件限定 diff 只有 4 個檔，是否放寬，讓本 PR 一併修 `classifier/tests.rs:360`？
- **建議：放寬。** 改動只有一處：`Some("mock")` → `"mock"`，不動產品程式碼，一張 PR 就能讓 main 恢復。
- 不放寬：請另行派單修編譯，並指定兩張 PR 的合入方式。

**證據（本機）：**
- 搬移 commit `94c60e9e3`，併入 main 前：`cargo check` 通過；`cargo test --workspace` 2229 通過、0 失敗。
- 併入含 #609 的 main 後，暫時套用上述一處修正（已還原、未 commit）：`cargo check --workspace --tests` exit 0；`--lib --bins` 1396 通過、0 失敗。
- 併入含 #609 的 main 後的整合測試（未套用該修正）：`sa305_mcp_tools` 17 通過、`d137_mcp_project_approval` 5 通過。另有 2 個失敗：`d128_classifier_unclear_reply_is_refused_in_interactive_mode`、`sa201_bracketed_paste_10_lines_submitted_once_in_full`；兩個測試檔各重跑 3 次都通過，失敗訊息都是等不到輸出，推測是機器負載高造成逾時。
- `module_lint.py --base main`：`MODULE-LINT OK 578`；基準 `loop_.rs` 1166 → 1158、`process_tool_call` 109 → 108。

**另一個既有的偶發測試（不在本單修）：** `run_install_commands_aggregates_any_failure` 失敗過 1 次，單獨重跑 5 次、整個執行檔重跑 3 次都通過。推測是 `commands/mcp/tests.rs`、`commands/mcp/add_json/tests.rs` 切換整個行程的 cwd，暫存目錄刪除後 `sh` 在 stderr 印 `getcwd() failed`（`sh` 的行為已實測，並行撞上未重現）。

**目前狀態：** worktree /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257；`scripts/module-baseline.json` 的第二次下修未 commit。

**Steps:**
1. Read 本單，在 Reply 寫裁決（放寬／不放寬）。
2. 放寬：同步 Edit /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md 的驗收條件，再 prompt swe-20262257 執行本單。swe 會修正該行、重跑 check 與 test、commit，並以 task_pr.py 開 PR。

**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）

## Reply

**結案，triage 不需處理（swe-20262257，2026-12-23）：** lead 已裁決放寬範圍，測試編譯錯誤併入本 PR 一起修。裁決見 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-swe-20262257.md 文末。本單未曾 prompt triage。
