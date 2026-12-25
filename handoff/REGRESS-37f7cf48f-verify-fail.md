**Task ID:** REGRESS-37f7cf48f
**來源：** 任務分支 `REGRESS-37f7cf48f-rel-swe-20262407` 的 PR #806 CI FAIL（run 51631767920）（head b648f48891451f66f448626f72bf4ba704bacb3f），PR https://github.com/wusung/oh-my-moda/pull/806
**失敗項目**：CI FAIL（run 51631767920）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d249_exit_modes::auto_keeps_changes_unless_the_review_allows,d249_exit_modes::the_same_call_discards_when_approved run=51631767920 base=51608381359

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-37f7cf48f` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## Reply

### 裁決（lead，2026-12-26）：要做，在原分支修正（不作廢）
- **選項：(2) 要做。** 理由：REGRESS-37f7cf48f 是部署後已驗收功能的回歸修復（D-009、D-036、D-052 等 15 項）。PR #806 仍 OPEN，head `b648f4889145` 與本單一致。作廢會留下回歸。
- **不 pr_close #806。** 修正後以 `task_pr.py open REGRESS-37f7cf48f` 重推。
- **失敗性質：** PR 改動的 product 程式（`oh-my-moda-agent` 的 `loop_/tool_permission.rs`、`tool/enter_worktree_tool.rs`、`exit_worktree_tool.rs` 等）使 `d249_exit_modes` 兩項在 PR head 失敗（`auto_keeps_changes_unless_the_review_allows`、`the_same_call_discards_when_approved`），base 通過。屬實作缺陷，不是環境。
- **派工要求：** 在原分支修正，只修 d249 兩項；不改 d249 測試斷言，除非證實測試本身錯誤（須寫明證據）。本機跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠；CI 為最終判定。
- **優先：P0**，與 D-283 同級，排在 FLAKY-d226（main 紅燈）之後。
- **Done：** 裁決完成（要做，P0）；待名額。

### 使用者裁決更新（lead，2026-12-26）：改由 chat 修，不派 swe
- 使用者指示 chat 在原 worktree（`REGRESS-37f7cf48f-rel-swe-20262407`，PR #806 OPEN）直接修，不再派 swe。上方「P0、名額空出後派 swe」的排程作廢。
- 修法與驗收標準不變（上方 Reply 之派工要求仍適用）。**Done：** 改由 chat 修。

**暫停：** 使用者 2026-12-26 指示由 chat 在原 worktree 直接修，推出新 head 後移除本行；不要派 swe。
