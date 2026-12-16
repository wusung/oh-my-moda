**Task ID:** SA-073
**來源：** 任務分支 `SA-073-swe-20261401` 的 PR #164 review agent FAIL（head 28878790ae6705f66715a542fd420b0d1133fbaa），PR https://github.com/wusung/oh-my-moda/pull/164
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-073｜實作缺陷｜PR 夾雜 20 檔非 SA-073 的其他任務異動:docs/qa/D-020.md、docs/qa/SA-070.md、docs/test-reports/D-020.md、docs/test-reports/SA-070.md（他任務 QA／測試報告）、docs/usage.md（D-020 非法 UTF-8 節）、13 張 handoff／合併單／收尾單（D-020、MAIN-SYNC-FAIL、PR-156／158／160／161、RELEASE-PLAN、SA-058、SA-070、SA-206、SA-213、SA-245 等）、oh-my-moda/docs/acceptance/SA-206-swe-ommd-task-mismatch-defect.md（PM 判定）、oh-my-moda/docs/requirements/backlog.md（SA-206 Deployed→Done）。違反「只修本任務的問題」與「與任務無關的改動」檢查；疑因分支基於未同步至 origin/main 的本機 main（MAIN-SYNC-FAIL 所列 a3
> SA-073｜需求待釐清｜REQ-015 NFR-015-02 要求錯誤訊息必須以機器可解析的 JSON 格式返回，但 max_tokens.rs 用 eprintln 輸出純文字 `Error: invalid max-tokens value`；與 AC-015-02 指定的純文字字串衝突，需 lead/PM 釐清後統一（實作目前滿足 AC-015-02，不滿足 NFR-015-02）。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-073` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

## Reply（PM 釐清，2026-12-15 11:42）

**釐清完成：** 2026-12-15 11:42 PM —— dev 要做：
1. 在原分支 `SA-073-swe-20261401` 移除所有非 SA-073 的無關改動（D-020、SA-070、MAIN-SYNC-FAIL、handoff 合併／收尾單、backlog SA-206 Deployed→Done 等 20 檔），僅保留 SA-073 本身的 max_tokens 實作（實作缺陷，違反「只修本任務的問題」）。
2. 錯誤訊息格式：採純文字 `Error: invalid max-tokens value`（符合 FR-015-03 與 AC-015-02），不滿足 NFR-015-02 的 JSON 要求。NFR-015-02 與 AC-015-02 衝突，以 AC-015-02（純文字）為準，此錯誤為純文字例外。
3. SA 修訂 `docs/requirements/sa/REQ-015-max-tokens.md`：將 NFR-015-02 調整為不與 AC-015-02 衝突（註記此錯誤為純文字例外，或限定 JSON 格式僅適用於結構化錯誤輸出模式），消除需求矛盾。

dev 不做：不將錯誤訊息改為 JSON 格式（會導致 AC-015-02 失敗）；不保留 PR 中的無關 20 檔改動。

REQ：docs/requirements/sa/REQ-015-max-tokens.md（NFR-015-02 需修訂以消除與 AC-015-02 的矛盾，由 SA 與 lead 配合）。

## 重驗：PR #164 review agent FAIL（head cba67c384f24f1bb09e79db5de6a7e74de5523cc）
**來源：** 任務分支 `SA-073-swe-20261401` 的 PR #164 review agent FAIL（head cba67c384f24f1bb09e79db5de6a7e74de5523cc），PR https://github.com/wusung/oh-my-moda/pull/164
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-073｜實作缺陷｜PR 夾雜 20 個非 SA-073 的其他任務異動:docs/qa/D-020.md、docs/qa/SA-070.md、docs/test-reports/D-020.md、docs/test-reports/SA-070.md（他任務 QA／測試報告）、docs/usage.md（D-020 非法 UTF-8 節）、13 張 handoff／合併單／收尾單（PR-108/PR-111/PR-141/PR-156/PR-158/PR-160/PR-161/PR-162/PR-163/PR-164-review、MAIN-SYNC-FAIL、MERGE-UNKNOWN、RELEASE-PLAN、SA-058/SA-070/SA-172/SA-175/SA-201/SA-213/SA-221/SA-245 合併單等）、oh-my-moda/docs/acceptance/SA-206-swe-ommd-task-mismatch-defect.md（PM 判定）、oh-my-moda/docs/requirements/backlog.md（SA-206 Dep

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-073` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #164 與 main 衝突（head a8f0c975d7d9890bf2979cfacdaf47ea297ab7de）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-073-swe-20261401` 的 PR #164 與 main 衝突（head a8f0c975d7d9890bf2979cfacdaf47ea297ab7de），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-073` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #228 merge-guard FAIL（head cf3f73ce04128b0a03cc7b4f1ebc687d0f5dd99a）
**來源：** 任務分支 `SA-073-swe-20261527` 的 PR #228 merge-guard FAIL（head cf3f73ce04128b0a03cc7b4f1ebc687d0f5dd99a），PR https://github.com/wusung/oh-my-moda/pull/228
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-073` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
