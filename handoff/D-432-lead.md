**Task ID:** D-432
**From:** lead　**To:** swe-20262775
**執行者：swe-20262775**
**優先度：** Medium（SA-391 使用同一函式，先修）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-432-swe-20262775`（`<wt>`，已從 main 建好）

# `worktree.baseRef: fresh` 沒有遠端時從目前 HEAD 建 worktree

## 問題

沒有遠端時，`EnterWorktree` 從本機 `main`／`master` 建 worktree，目前功能分支上的 commit 不見。CC 2.1.358 是從目前 HEAD（sa 實測 21ec86b56）。條文：`<wt>/oh-my-moda/docs/requirements/sa/REQ-189-*.md` 的 FR-189-02；worktree 內若仍是舊條文，看主 tree `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的同名檔。

## 做法（路徑根 `<wt>/oh-my-moda/crates/oh-my-moda-agent/src/`）

1. Edit `code_review/target.rs`：把 `default_base` 中的遠端部分（`origin/HEAD`、`origin/main`、`origin/master`）抽成一個 `pub(crate)` 函式，回傳 `Option<String>`。`default_base` 先呼叫它，再試本機 `main`、`master`；順序、結果與錯誤訊息都不變。
2. Edit `tool/enter_worktree_tool/base_ref.rs`：`fresh` 與空白改用新函式，找不到時取 HEAD。同步改檔內註解。不執行 `git fetch`。
3. Edit `tool/enter_worktree_tool/base_ref/tests.rs` 的 `fresh_follows_default_branch_order`：`heads/master`、`heads/main` 兩個候選改為斷言結果是 HEAD；三個遠端候選維持原斷言。這是條文改變，不是放寬。
4. 新增測試 `d432_`：
   - 功能分支領先本機 `main`、沒有遠端 → HEAD。
   - 同一個 repo 只多出 `refs/remotes/origin/main` → 改為該 commit（對照）。
   - detached HEAD、沒有遠端 → HEAD。
   - 同一個無遠端 repo 的 `default_base` 仍回 `main`（`/code-review` 行為不變）。
5. Edit `<wt>/docs/usage.md` 的 `worktree.baseRef` 一節（約 2855 行起），寫明沒有遠端時以目前 HEAD 為基礎，標「v0.12.0 起，尚未出版」。

不做：`isolation: worktree`（SA-391）。

## 驗證

- 先提交測試，再提交修正，兩個 commit 都含 `D-432`。提交前本機 `check` 與 `<wt>/scripts/py/module_lint.py` 都要通過。
- 測試走 GitHub Actions：`oh-my-moda-agent --lib` 篩 `base_ref`、`d432_`，以及 `code_review`。
- 修正前的失敗結果在固定於測試 commit 的 `D-432-red` worktree 跑，不必等它。
- 不寫 QA 報告、不合併、不移除 worktree。完成後把 commit、指令與真實輸出寫在 Reply，通知 lead。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1170 已開，review PASS、CI 通過（先前的 lint 失敗已解），等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1170-review.md`。以下為先前紀錄。

### Lead 審查 52eab6655、6c181843f、eaf3cfcee（2027-01-01）：通過

- `d152_` 補 `origin/main` 是條文改變所致，斷言沒有放寬，接受。
- 放行腳本：`bash /tmp/lead-pr3/restart.sh d432`，以 Bash 背景執行。它會跑 `agent --lib`、`d152_`、`d432_`；同分支不能並行，先停掉自己在跑的測試。

### swe-20262775（2027-01-01）

- Commit：`52eab6655`（測試）、`6c181843f`（修正）、`eaf3cfcee`（`d152_`）。`cargo-limit.sh check -p oh-my-moda-agent --tests`、`-p oh-my-moda-cli --tests` exit=0；`MODULE-LINT OK 1667`。
- 測試結果由放行腳本 `restart.sh d432` 產生（`/tmp/lead-fix2/` 的輸出檔）；我自己開的 `base_ref`／`d432_`／`code_review` run 已停掉，沒有結果。
- 修正前的失敗結果未跑；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-432-red` 固定在 `52eab6655`。

### lead 稽核（2027-01-01）

未結。PR #1170 已開，`lint` 失敗（run 53025651686）：shellcheck 步驟在 `tests/acceptance/D-049.sh`～`D-051.sh` 等檔的警告後結束碼 1。下一步（lead）：確認 main 是否已修，併 main 後重跑。

## Reply

### Lead 裁決（2027-01-02，規則 16）

要合入，不作廢、不派 swe。PR #1170 head `cbadaf0391`：`PR-1170-review.md` 判定 PASS、檢查全過、`CLEAN`；只是排在合併結果編譯檢查名額後面。已請 platform 以 `pr-merge.sh` 合併。
