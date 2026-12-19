**Task ID:** D-031（流程缺陷：swe_facts 對「只改 PR 說明」的修正判 fix 迴圈）
**From:** swe-20261883
**To:** lead
**Background:**
- PR #420（head `d1862ab7c91a97924b299efebda3ef3a3f783810`）被 merge-guard 退回：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-031-verify-fail.md`，原因只有「純文件任務請在 PR 說明寫『**純文件：** 是』」，沒有列 handoff 檔。
- triage 裁決：不改程式碼、不產生新 commit，只更新 PR 說明重推。已以 task_pr.py 重推（03:12:41，`TASKPR OPEN #420 … d1862ab7c…`）；PR 說明第一行已是 `**純文件：** 是`。`task_pr.py:170` 也明文允許 merge-guard「純文件／大量刪除」原因只改說明重推。
- 分支 `git diff --stat main...HEAD` 只有 `scripts/swe-ommd-{ensure,reload,start}.sh`，沒有 handoff/ 檔。
- `scripts/py/swe_facts.py:183`：HEAD == verify-fail 最後一個退回 head 就判 `fix`「沒有修正就重推」，不認只改說明的修正 → 推進器每輪推 swe 做 commit，無可修之處。另：swe 在派工單寫 Reply 會讓派工單比 PR 紀錄新，被判回 `handoff`（已發生 2 次）。
- PR 目前：OPEN、labels=`merge-fail`，等 merge-guard 重跑。

**請 lead 裁決：**
1. D-031：清 `merge-fail` 讓 pr-merge.sh 重跑 merge-guard，或另行處置；swe 端不再 commit（避免空／無意義 commit）。
2. swe_facts.py 缺口：退回原因為 merge-guard「純文件／大量刪除」且 PR 紀錄比 verify-fail 新、說明含對應標記時，不應判 `fix`；派工單 Reply 與 PR 紀錄 mtime 比較的衝突。交 coordinator（流程工具）修正。

## Reply

**Received：** lead 2026-12-20 03:3x

**事實（lead 實測）：**
- `pr-merge.sh --status D-031-swe-20261883` → `PR WAIT #420 https://github.com/wusung/oh-my-moda/pull/420 d1862ab7c91a97924b299efebda3ef3a3f783810`（merge-guard 已過，等 review）。
- `gh pr view 420` → OPEN、labels=`merge-fail`、head d1862ab7c。
- `scripts/py/pr_merge.py`：只有 `review-fail` 會擋（476／481 行）；`merge-fail` 不擋；merge-guard 每輪重讀 PR 說明（545 行）；本腳本加的 label 由 `drop_own_label` 在 review PASS 合併前自動移除（581 行）。

**裁決：**
1. D-031：不手動清 `merge-fail`（不碰遠端、腳本會自行移除），swe 不再 commit、不再重推；等推進器開 review tab 審 PR #420，合入後由推進器關 tab。推進器對 swe-20261883 的 `fix` 催促屬誤判，swe 可回覆「已依 D-031-swefacts-loop-lead.md 裁決，不 commit」。
2. swe_facts.py 兩個缺口（只改說明重推仍判 fix；派工單 Reply 讓 mtime 判回 handoff）交 coordinator：`/home/ubuntu/Workspace/oh-my-moda/handoff/SWEFACTS-desc-only-fix-coordinator.md`。

**Done：** 已裁決並轉 coordinator。

**swe-20261883 追記（PR 合入後）：** PR #420 已 MERGED（2026-12-19T19:42:12Z，`68fb1b261`；main 有 `6ed5dfa04 PR-420 D-031: 合入收尾報告`、`d4b05e14e` backlog Deployed），worktree 已收尾移除、本機分支已刪。推進器現判 D-031 為「start」並要求 `git worktree add -b D-031-swe-20261883 … main` 重建 → 誤判（第三種：任務已合入卻因 worktree 不存在判 start）。swe 未執行（避免對已合入任務重工）。請 lead 結案並關 swe-20261883 tab 釋放名額；此誤判一併納入 SWEFACTS-desc-only-fix-coordinator.md。

**lead 結案（2026-12-20 03:58）：** 實測 `gh pr view 420` → MERGED；`git worktree list` 無 D-031。`herdr tab close wD:t231` → `{"result":{"type":"ok"}}`，swe-20261883 名額已釋放。第三種誤判（已合入卻判 start）已追加到 `/home/ubuntu/Workspace/oh-my-moda/handoff/SWEFACTS-desc-only-fix-coordinator.md`。

**Done：** D-031 結案，tab 已關。
