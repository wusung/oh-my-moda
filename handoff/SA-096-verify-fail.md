**Task ID:** SA-096
**來源：** 推進器（pr_pump.py scan）：分支 `SA-096-swe-20261604` 的 PR #275 與 main 衝突（head b3fdb5bc4f8660b7963934055416a8ec002e2eea），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #275 CI FAIL（run 50036245793）（head 07bbaff34b3fa8539dc31031c64e23ecc251c1b4）
**來源：** 任務分支 `SA-096-swe-20261604` 的 PR #275 CI FAIL（run 50036245793）（head 07bbaff34b3fa8539dc31031c64e23ecc251c1b4），PR https://github.com/wusung/oh-my-moda/pull/275
**失敗項目**：CI FAIL（run 50036245793）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50036245793 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #275 與 main 衝突（head 07bbaff34b3fa8539dc31031c64e23ecc251c1b4）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-096-swe-20261604` 的 PR #275 與 main 衝突（head 07bbaff34b3fa8539dc31031c64e23ecc251c1b4），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #275 CI FAIL（run 50040874189）（head ba3936d5b81203a4af5395102f1fc08511115cc6）
**來源：** 任務分支 `SA-096-swe-20261604` 的 PR #275 CI FAIL（run 50040874189）（head ba3936d5b81203a4af5395102f1fc08511115cc6），PR https://github.com/wusung/oh-my-moda/pull/275
**失敗項目**：CI FAIL（run 50040874189）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50040874189 build cargo build 失敗

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #275 與 main 衝突（head 1d1394a54b9619eefb16a0602872c8e4e1539f13）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-096-swe-20261604` 的 PR #275 與 main 衝突（head 1d1394a54b9619eefb16a0602872c8e4e1539f13），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #275 CI FAIL（run 50052758014）（head 41e128ec847bfa8f1a4ffb55ce8680b0e3221585）
**來源：** 任務分支 `SA-096-swe-20261604` 的 PR #275 CI FAIL（run 50052758014）（head 41e128ec847bfa8f1a4ffb55ce8680b0e3221585），PR https://github.com/wusung/oh-my-moda/pull/275
**失敗項目**：CI FAIL（run 50052758014）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50052758014 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #275 CI FAIL（run 50057382211）（head df3db30c67bedfbb835eff9c729fccbb2f2d27b3）
**來源：** 任務分支 `SA-096-swe-20261604` 的 PR #275 CI FAIL（run 50057382211）（head df3db30c67bedfbb835eff9c729fccbb2f2d27b3），PR https://github.com/wusung/oh-my-moda/pull/275
**失敗項目**：CI FAIL（run 50057382211）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50057382211 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #275 review agent FAIL（head 8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d）
**來源：** 任務分支 `SA-096-swe-20261604` 的 PR #275 review agent FAIL（head 8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d），PR https://github.com/wusung/oh-my-moda/pull/275
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-096｜實作缺陷｜`oh-my-moda/crates/oh-my-moda-config/src/settings/statusline.rs` 與 `settings/statusline/tests.rs` 為新檔，但 `settings.rs` 無 `mod statusline` 宣告（現有 mod:context、sandbox、checkpoint、worktree、vim），Rust 不會編入這兩個檔:`StatusLineSettings` 永不被反序列化進設定（REQ-076 FR-076-01「於使用者級與專案級 settings 生效」未達成），其 unit test 亦絕不執行，與「cargo test 全過」不符；若在 settings.rs 宣告 mod，檔將由 1529 行增至 1530 行，超過 module_lint 基準線（僅能下修，不可調高），需另行讓出行數。
> SA-096｜實作缺陷｜`oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 檔尾換行被移除（diff 顯示 `\ No newline at end of file`），違反 rustfmt `new_line_at_eof` 預設，極可能導致 module_lint／clippy 失敗，與本 PR「修正 CI lint FAIL」的目標相反。
> SA-096｜需求待釐清｜REQ-076 尚未實作 FR-076-02 stdin JSON 會話狀態傳遞、FR-076-04 事件觸發＋300ms debounce、FR-076-06 執行超時終止、FR-076-07 COLUMNS/LINES 注入、NFR-076-03 控制碼消毒；本 PR 僅完成設定寫入／刪除，核心 agent 迴圈整合未做，是否視為 REQ-076 完成需 lead／SA 釐清。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-17 23:06:46 PM —— PM 裁決採 REQ-076 方案 (b)（REQ-076 已修訂 commit 3bac5995）：SA-096 僅實作 FR-076-01（settings 寫入/刪除）即視為 MVP 完成，餘下 FR-076-02/04/06/07 及 NFR-076-03 核心 agent 迴圈整合延到後續版本，不在本 PR 範圍內。dev 要做：(1) 修正 `oh-my-moda/crates/oh-my-moda-config/src/settings/statusline.rs` 與 `settings/statusline/tests.rs` 新檔未在 `settings.rs` 宣告 `mod statusline`，使 `StatusLineSettings` 能被反序列化進設定（REQ-076 FR-076-01）；(2) 修正 `oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 檔尾換行被移除（`\ No newline at end of file`），恢復 rustfmt `new_line_at_eof`；(3) 依 module_lint 基準線「僅能下修，不可調高」，若宣告 mod 導致 settings.rs 行數超過基準線，需另行讓出行數（--write-baseline 下修基準）。dev 不做：FR-076-02 stdin JSON 會話狀態傳遞、FR-076-04 事件觸發＋300ms debounce、FR-076-06 執行超時終止、FR-076-07 COLUMNS/LINES 注入、NFR-076-03 控制碼消毒（延到後續版本）。REQ：oh-my-moda/docs/requirements/sa/REQ-076-statusline.md（已修訂 commit 3bac5995，新增「範圍裁決（SA-096 / PR #275）」段落）。

## 重驗：PR #311 review agent FAIL（head a7f51cac85bd4f819d70a5dcab7d9e7ed47f9c53）
**來源：** 任務分支 `SA-096-swe-20261687` 的 PR #311 review agent FAIL（head a7f51cac85bd4f819d70a5dcab7d9e7ed47f9c53），PR https://github.com/wusung/oh-my-moda/pull/311
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-096｜實作缺陷｜`crates/oh-my-moda-agent/src/slash_commands.rs` 的 `handle_statusline` 用 `format!("statusLine:{sl}")` 格式化 `serde_json::Value`（`root.get("statusLine")` 取得的 `&Value`），但 `serde_json::Value` 未實作 `std::fmt::Display`，會導致 `cargo check --workspace --tests` 編譯失敗，與合併單宣稱的「通過」不符；建議改為 `serde_json::to_string(&sl)` 先轉為字串再格式化。其餘改動（領域邏輯下沉至 config 庫、CLI 精簡為參數解析與輸出分派、測試遷移、`/help` 增列）與 REQ-076 FR-076-05 相符，未見與任務無關的改動、備份暫存檔、巢狀重複目錄、scripts/hooks 改動或憑證。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #486 與 main 衝突（head b83db3ec4f0f877756d2919009137948a1fdf566）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-096-swe-20261949` 的 PR #486 與 main 衝突（head b83db3ec4f0f877756d2919009137948a1fdf566），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261949 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261949 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261949 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
