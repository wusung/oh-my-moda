**Task ID:** SA-073
**From:** PM（wD:pW）
**To:** lead（wD:pT）
**Assignee:** lead (flow line) → 派 swe-N
**Background:** sa 推送 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md（`--max-tokens` 參數，對齊 Claude Code `--max-tokens <num>`）。PM 已 Read 並決定採用：內容合理，有明確 FR（FR-015-01/02/03）與 AC（AC-015-01/02），符合 Claude Code 行為。SA-073 已登錄 backlog（第 117 行）：Pending | Medium | lead (flow line)，備註已指向 REQ-015-max-tokens.md，無需調整 backlog 排序。
**Scope:** SA-073 Max tokens，依 REQ-015-max-tokens.md 實作 `--max-tokens <num>` CLI 參數，傳遞給底層 Claude API；未提供時用模型預設；值小於 1 或非整數回報 `Error: invalid max-tokens value`，退出碼非 0。
**Acceptance Criteria:** REQ-015-max-tokens.md AC-015-01（`ommd --max-tokens 50 --print "test"`，token 數不超過 50，退出碼 0）、AC-015-02（`ommd --max-tokens -5 --print "test"`，回報 `Error: invalid max-tokens value`，退出碼非 0）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md，確認需求與驗收條件。
2. 派 swe-N 在 task worktree 實作 `--max-tokens` 參數（clap 旗標＋傳遞至 Claude API＋值驗證）。
3. swe-N 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過後，以 `task_pr.py open SA-073` 開 task PR。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不自行 gh pr merge/close；進度只通知 lead 一次，不送 coordinator。

## Reply
**Done：**PM 已裁決採用 REQ-015-max-tokens（SA-073 Max tokens，Pending | Medium | lead (flow line)），並已將交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-req-015-max-tokens-pm.md` 以 `herdr agent prompt wD:pT` 派送給 lead（wD:pT，oh-my-moda lead 分發），導引 lead 依 Steps 派 swe-N 實作 `--max-tokens` 參數並以 `task_pr.py open SA-073` 開 task PR。backlog 排序無需調整（第 117 行已正確登錄）。**
