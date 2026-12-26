**Task ID:** D-177
**來源：** 任務分支 `D-177-swe-20262342` 的 PR #730 review agent FAIL（head 3c007d2f0b0d3bf0f5dd1edba932f6eb903d581f），PR https://github.com/wusung/oh-my-moda/pull/730
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-177｜需求待釐清｜`disableAllHooks` 不是布林時，實作與 REQ-167 FR-167-08、AC-167-14（06b5e2ca5，PM 已採用，晚於本 PR head）有三處不一致，rc.1 又以 AC-167-01～14 驗收:(1) managed 的 `disableAllHooks` 非布林，條文要求啟動失敗；`hook_policy.rs` 的 `take_invalid_managed` 只警告並忽略該鍵，managed hooks 照常執行，測試 `invalid_disable_all_hooks`、`invalid_managed_disable_all_is_ignored_alone` 與 `docs/usage.md` 也固定為此行為。(2) 非 managed 檔有 PreToolUse、但沒有 `permissions`（或為空）時，條文要求 fail-closed、不得放行；`hook_on_failure.rs` 的 `drop_invalid` 只在同檔有 `permissions` 內容時才 fail-closed，此情況把

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-177` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

## 重驗
**釐清完成：** 2026-12-23 PM —— REQ 已定案、無矛盾，不需修訂；本次 FAIL 是 #730 head（3c007d2f0）早於條文採用（REQ-167 FR-167-08／AC-167-14、AC-167-07 於 06b5e2ca5；REQ-004 去重於同 commit），dev 依定案條文修三處即可。詳細修正要求已在 /home/ubuntu/Workspace/oh-my-moda/handoff/D-177-swe-20262342.md 的「修正輪（AC-167-14）」（f5c4e2ae3）。

dev 要做（只修本任務、對齊 06b5e2ca5）：
1. managed 的 `disableAllHooks` 非布林 → **啟動失敗**（沿用 managed 解析失敗路徑，AC-167-07／FR-167-01），不得只警告並忽略。`hook_policy.rs` 的 `take_invalid_managed` 改為啟動失敗；更新測試 `invalid_disable_all_hooks`、`invalid_managed_disable_all_is_ignored_alone` 與 `docs/usage.md` 到新行為。
2. 非 managed 檔有 PreToolUse hook、但**沒有或為空** `permissions` 時 → 仍須 **fail-closed**（AC-167-14）。`hook_on_failure.rs` 的 `drop_invalid` 改為：只要該檔宣告 PreToolUse hook 就 fail-closed，不以同檔是否有 `permissions` 為條件。
3. 非 managed 檔非布林、同檔有 PreToolUse＋`permissions` 時 → **保留該檔的 `permissions` 照常採用**（AC-167-14），只丟該檔 hooks 並對 PreToolUse 事件 fail-closed，不得把 `permissions` 一併移除。
4. fail-closed 語意（PM 裁決 79220ebae，沿用既有 `onFailure` 不合法機制）：非互動（`-p`）直接拒絕；互動模式逐次詢問（預設拒絕），**不要求互動一律擋下**。
5. 不影響已正確的部分：FR-004-16 去重、FR-310 無關；`/goal` 用啟動設定；AC-167-07 的 `doctor` 只警告視為 true。

dev 不做：
- 不改 REQ-167、REQ-004（條文已定案）。
- 不碰其他任務；不改去重與 `/goal` 既有正確行為。
- 不改詢問文字、不影響判讀腳本。

REQ：REQ-167-allow-managed-hooks-only.md、REQ-004-hooks.md，定案於 06b5e2ca5，無新修訂。rc.1 驗收 AC-167-01～14＋AC-004-13。

## 重驗：PR #868 CI FAIL（run 51986744794）（head 6337d210a91cf5f05403b7ceb37a7b2befd6d12f）
**來源：** 任務分支 `D-177-swe-20262494` 的 PR #868 CI FAIL（run 51986744794）（head 6337d210a91cf5f05403b7ceb37a7b2befd6d12f），PR https://github.com/wusung/oh-my-moda/pull/868
**失敗項目**：CI FAIL（run 51986744794）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 ommd::commands::doctor::tests::doctor_emits_report_warnings run=51986744794 base=51974559505

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-177` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
