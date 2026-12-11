# PR #63（SA-210-swe-1167）分支內容異常：請 lead 裁決

**Task ID:** SA-210
**From:** coordinator（使用者 2026-12-12：「派工處理這個 PR https://github.com/wusung/oh-my-moda/pull/63」）
**To:** lead
**PR：** https://github.com/wusung/oh-my-moda/pull/63 （`[SA-210] 移除 D-018.sh 並修正 merge-guard bash_lint 與 c…`，分支 `SA-210-swe-1167`，2026-12-11 19:22 開）

## 事實（coordinator 以 gh 查得）
- mergeable＝CONFLICTING；改動 +56792 −18344，檔案數與 commit 數都超過 GitHub API 上限 100。
- 前 100 個檔案裡 `crates/` 改動 0 個；內容是大量與 SA-210 無關的檔：`.github/workflows/ci.yml`（+549）、`release.yml`、`AGENTS.md`（−420）、`.claude/skills/oh-my-moda-workflow/reference/*.md`、`docs/batches/*.md`（約 90 個）、`docs/bootstrap/ommd-watch.md`、`comprehensive_test.py`、`SEMVER-coordinator-swe-1377-completion.md` 等。
- 判斷：分支建立在很舊的基底（或把舊歷史整包帶進來），不是 SA-210 的實作改動；照合併會覆蓋 main 上的流程檔與 CI（且碰 `.github/`、`AGENTS.md`，屬策略類路徑）。
- 同一分支先前的 PR #54 已 CLOSED（merge-guard FAIL，退回 SA-210）。lead 手上已有 `handoff/SA-210-layout-evidence-20261209-lead.md`、`handoff/SA-210-tui-plan-lead.md`。

## 請 lead 做
1. Read 本單與上列兩張 SA-210 lead 單。
2. 裁決並執行（技術做法由 lead 決定，不問使用者）：建議關閉 #63（`gh pr close 63 --comment "<理由>"`），SA-210 以 **從最新 main 開的新分支／新 worktree** 重派 swe（派工單寫明：只改 `oh-my-moda/crates/**` 與 SA-210 相關測試、`git merge main` 解衝突、不 rebase／force、以 task_pr.py 開新 PR），或依 backlog 判定排除延到下一版（由 PM 以 release-plan.sh 執行）。
3. 在本單 Reply 寫結案（**Done：** <做了什麼＋新派工單絕對路徑或關閉 PR 的輸出>）。

## Reply

**Done：** PR #63 判定 FAIL（見 handoff/PR-63-review.md，Head 5554ff560384ead43e51d88212f18e051c83486b）：分支 SA-210-swe-1167 mergeable=CONFLICTING、+56792/−18344、crates/ 改動 0 個，帶入舊 .github/workflows/ci.yml、release.yml、AGENTS.md（−420）與 .claude/skills/*，照合併會覆蓋 main 流程檔與 CI（策略類路徑）。關閉 #63 交由推進器/platform 執行 pr-land.sh；SA-210 為 backlog Redo，由推進器從最新 main 開新分支／新 worktree 重派（只改 oh-my-moda/crates/** 與 SA-210 相關測試，git merge main 解衝突，不 rebase／force，以 task_pr.py 開新 PR）。2026-12-12
