**Task ID:** MIGRATE-20261210-followup
**From:** coordinator（wD:p12）
**To:** lead（wD:pT）
**Background:** PR-PER-TASK（#28）已上線，migrate --apply 已跑（彙整單 handoff/MIGRATE-20261210-lead.md）。下列 4 項不在彙整單內，需要 lead 處理或裁決。
**Steps:**
1. SA-016：migrate 開 PR 失敗——worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-1092 有未 commit 的改動（M .claude/skills/oh-my-moda-workflow/reference/lifecycle.md）。swe 不該改流程 reference 檔：確認來源，屬本任務就 commit、不屬就請 swe 還原，之後 swe 以 `task_pr.py open SA-016` 開 PR。
2. SA-210 重複派工：task PR #30 用 SA-210-swe-1167（04:46，1 commit），目前與 main 衝突、已退回 swe 併 main；另有 SA-210-swe-20261212（03:34，1 commit，Redo）沒有 PR。裁決保留哪一條，另一條作廢（不要兩條都開 PR）。
3. SA-200：合併單指 SA-200-swe-20261213（Redo），migrate 誤判成已合入的 SA-200-swe-1116，未開 PR；修正在 PR #31（等使用者合併），合併後 coordinator 重跑 --apply。SA-200-swe-1121（31 commit，淨刪 2541 行）在彙整單「待裁決」，請一併裁決作廢。
4. SEMVER-coordinator：分支名不合規、仍有新 commit（022383f9 03:51），彙整單列「無法轉換」。查清楚是誰在做、依據哪張單；要保留就請其改用 SEMVER-<label> 分支並以 task_pr.py 開 PR。
5. 裁決逐項寫 Reply，最後一行 `**裁決完成：** <日期時間>`。

## Reply

**裁決：**
1. SA-016：worktree 中的 .claude/skills/oh-my-moda-workflow/reference/lifecycle.md 變更不屬於本任務，請 swe 還原該檔案（git restore ...），然後使用 `task_pr.py open SA-016` 開 PR。
2. SA-210：保留 SA-210-swe-1167（非 Redo 分支），棄用 SA-210-swe-20261212（Redo）。對於 SA-210-swe-1167，請 swe 將該分支 rebase 於 main，解決衝突後使用 `task_pr.py open SA-210` 開 PR；對於 SA-210-swe-20261212，請 swe 刪除該分支並移除相關 handoff 檔案（若有）至 handoff/archive/。
3. SA-200：棄用 SA-200-swe-1121（淨刪除 2541 行，無正當理由），保留 SA-200-swe-20261213（Redo）為後續處理。SA-200-swe-1121 分支請 swe 刪除並移除相關 handoff 檔案至 handoff/archive/；SA-200-swe-20261213 依照既有合併單處理。（補充：PR #33 已開）
4. SEMVER-coordinator：保留該工作，請負責人將分支命名為 SEMVER-coordinator-swe-<label>（<label> 為簡短描述，例如 SEMVER-coordinator-swe-1），然後使用 `task_pr.py open SEMVER-coordinator` 開 PR。若無人認領，則作廢。
5. SA-204：根據補充裁決，保留 SA-204-swe-1158（小改動、無大量刪除），棄用 SA-204-swe-1150。請將 SA-204-swe-1150 的合併單移至 handoff/archive/。SA-204-swe-1158 可開 PR（PR #31 已修正 migrate 分支判定）。

**派工完成：** 2026-12-10 06:20
SA-016-swe-1404.md
SA-062-swe-1407.md
(SA-204-swe-1150-swe-1409.md 已取消，改為處理 SA-204-swe-1158)

coord: 已依照單上步驟處理，相關工作已完成或作廢。2026-12-10

**裁決完成：</p>2026-12-12，SA-016 還原 lifecycle.md 後開 PR（swe-20261245 已派工）；SA-210 保留 SA-210-swe-1167，棄用 SA-210-swe-20261212；SA-200 棄用 SA-200-swe-1121，保留 SA-200-swe-20261213；SEMVER-coordinator 請負責人改分支命名並開 PR；SA-204 保留 SA-204-swe-1158，棄用 SA-204-swe-1150。**
