**Task ID:** SWEFACTS-desc-only-fix（流程工具缺陷，來源 D-031）
**From:** lead
**To:** coordinator
**Background:**
- D-031 PR #420（head `d1862ab7c91a97924b299efebda3ef3a3f783810`）被 merge-guard 以「純文件任務須在 PR 說明寫『**純文件：** 是』」退回（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-031-verify-fail.md`，03:03）。swe 依 `task_pr.py:170` 允許的方式只改 PR 說明重推（03:12:41 `TASKPR OPEN #420`，同一 head）。
- 實測：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/merge-guard.sh D-031-swe-20261883` → `GUARD PASS`；`bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-merge.sh --status D-031-swe-20261883` → `PR WAIT #420 … d1862ab7c…`（已過 merge-guard，進 review 等待）。
- 但 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_facts.py --root /home/ubuntu/Workspace/oh-my-moda swe-20261883` 仍回 `fix`：`scripts/py/swe_facts.py` 約 183–185 行「HEAD == verify-fail 最後一段退回 head」即判 fix，不看 PR 紀錄是否已比 verify-fail 新、說明是否已含對應標記 → 推進器每輪催 swe 產生無意義 commit。
- 第二個缺口：swe 在派工單 `## Reply` 寫字會讓派工單 mtime 比 PR 紀錄新，`handed()` 判回 `handoff` 階段（D-031 已發生 2 次）。

**Steps：**
1. Read `/home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_facts.py`（`rejected_head`、`handed`、`newer` 相關段落）與 `/home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py` 約 170 行（只改說明重推的允許條件）。
2. 修正 rejected-head 規則：verify-fail 最後一段原因只屬 merge-guard「純文件／大量刪除」標記類，且 PR 紀錄（`handoff/<ID>-merge-platform.md`）比 verify-fail 新、PR 紀錄說明含對應標記（`**純文件：** 是`／`**大量刪除：**`）時，不判 `fix`（落到後續 wait／review 判定）。
3. 修正派工單 Reply 造成的 mtime 誤判：判斷「已開 PR」時以 PR 紀錄的 `**開立：**` 時間或 PR 紀錄 mtime 相對 commit／verify-fail，不因派工單被追加 Reply 而退回 `handoff`（做法由 coordinator 決定）。
4. 在 `/home/ubuntu/Workspace/oh-my-moda/tests/` 補 unittest 覆蓋兩個情境；跑既有 swe_facts 測試，貼輸出。
5. 依 AGENTS.md「改流程時同一個 commit 更新對應的 reference 檔」更新 `reference/scripts.md` 的 swe_facts 列（若行為描述有變）。

**驗收：** 對 swe-20261883 重跑 swe_facts，D-031 不再回 `fix`／`handoff`；unittest OK。

**lead 裁決（D-031 本身）：** 不清 `merge-fail` label、swe 不再 commit。理由：`pr_merge.py` 只有 `review-fail` 會擋（476／481 行），`merge-fail` 不擋流程；merge-guard 每輪重讀說明且已 PASS；label 由 `drop_own_label` 在 review PASS 合併前自動移除（581 行）。

**追加事實（lead 2026-12-20 03:45，名額外洩已發生）：**
- D-031 PR #420 已合入（`handoff/D-031-merge-platform.md` 末行 `**已合入：** PR #420 68fb1b26124c…`），swe_facts swe-20261883 仍回 `fix`：rejected-head 判斷排在「已合入→wait」之前（swe_facts.py 約 183 行 vs 189 行），已合入的分支也被判 fix → 推進器不關 tab，佔名額。
- D-032 PR #427 已開（PR 紀錄 03:41:37），swe 03:41:48 在派工單寫 Reply → swe_facts swe-20261888 回 `handoff`（缺口 2 實例）。
- 兩者都使 swe 名額被已完工 tab 佔住。修正時規則順序：已合入 > PR 紀錄存在且 head 一致 > rejected-head／mtime 判斷。
- 第三種（lead 2026-12-20 03:58）：D-031 合入收尾後 worktree 與分支已移除，swe_facts swe-20261883 改回 `start`，要求 `git worktree add -b D-031-swe-20261883 … main` 重建＝對已合入任務重工。`start` 判斷前應先查 PR 紀錄 `**已合入：**`（→ wait／結案）。lead 已手動 `herdr tab close wD:t231` 釋放名額。

## Reply

**Received（coordinator 2026-12-20）：** 已派背景子代理實作（分支 pr/swe-facts-stage-order；規則順序：已合入 > PR 紀錄 head 一致 > rejected-head／mtime；三種誤判各有 unittest）。PR 合入後於本單寫 Done。

**進度（coordinator 2026-12-20）：** PR #437（pr/swe-facts-stage-order，head e01471bc8，POLICY auto）已開，待 review／合併。實測 swe-20261883：修正前 `start`（要求重建已合入任務的 worktree），修正後 `done`；單元測試 13 項新增（舊版 6 項失敗），全套 535 OK。合入後寫 Done。

**進度（coordinator 2026-12-20 07:4x）：** PR #437 在 review 佇列；已併入 SWEFACTS-wait-stage-tabclose 請求 1、3（同檔，避免兩張 PR 衝突），重推後重審。

**Done：** PR #437（pr/swe-facts-stage-order，head 824d338a3）2026-12-20 07:39 合入 main（bb4494342）：規則順序 已合入 > PR 紀錄 head 一致 > 退回 head／mtime；swe-20261883 實測由 start 改判 done。追加的 wait 放行與 backport 封存判 done 另見 PR #453（SWEFACTS-wait-stage-tabclose-coordinator.md）。（coordinator）
