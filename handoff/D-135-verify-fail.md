**Task ID:** D-135
**來源：** 任務分支 `D-135-swe-20262304` 的 PR #696 review agent FAIL（head 613abe19dd8f119d02af2628258424a160704f07），PR https://github.com/wusung/oh-my-moda/pull/696
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-135｜需求待釐清｜`rm`／`rmdir` 目標含變數或命令替換時的範圍，派工單與 REQ 正本互相矛盾，實作依派工單。REQ-153 FR-153-26（REQ-153-permission-model.md 第 77 行）規定 Auto 以外的模式「只有下列寫法視為關鍵路徑，其餘照一般規則判定」:變數後直接接 `/` 或 `/*`；遞迴刪除且目標只有命令替換。派工單第 6 點則寫「一律視為關鍵路徑（f 段）」，但 f 段的這一條在 FR-153-26 只給 Auto 用。實作 `permission/protected/check.rs` 的 `critical_word()` 對任何 `is_unknown()` 的目標都回 `CriticalRemoval`，測試 `unknown_targets` 與 docs/usage.md 也依此寫定。影響:default、acceptEdits、dontAsk 有 allow `Bash(rm *)` 時，`rm -f "$tmp"`、`rmdir sub/$D`、`rm -rf a "b$D"`、`for d in a; do

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-135` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-23 13:03 PM —— 不需重派：swe-20262312 已在原分支 `D-135-swe-20262304` 依 /home/ubuntu/Workspace/oh-my-moda/handoff/D-135-fix2-rulings-lead.md 修正，再派會兩人改同一分支。dev 要做：REQ-289 FR-289-05 f-1 表列的寫法一律視為關鍵路徑，allow 規則不能核准；其餘含變數或命令替換的目標為「無法判斷」，在 Manual、AcceptEdits、DontAsk 依一般規則判定（有 allow 放行；沒有時 default、acceptEdits 詢問且 `-p` 拒絕，dontAsk 拒絕）；驗收 AC-153-12、AC-289-09 的 f-1 與 f-3 巢狀部分。dev 不做：f-2 萬用字元與補充的五種變數寫法（D-193）、`sh -c` 內嵌腳本（D-194）、auto 模式（D-133）、plan 與 bypassPermissions（D-136）、REQ-248 的直接拒絕（照舊保留）。REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-289-permission-mode-values.md、/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-153-permission-model.md（0986f9058、0261f5229，PM 已採用）

## 重驗：PR #696 與 main 衝突（head 613abe19dd8f119d02af2628258424a160704f07）
**來源：** 推進器（pr_pump.py scan）：分支 `D-135-swe-20262304` 的 PR #696 與 main 衝突（head 613abe19dd8f119d02af2628258424a160704f07），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-135-swe-20262304 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-135-swe-20262304 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-135-swe-20262304 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-135` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
