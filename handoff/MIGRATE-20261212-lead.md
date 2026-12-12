**Task ID:** MIGRATE-20261212
**From:** migrate_merge_tickets.py --apply（coordinator 執行）
**To:** lead（wD:pT）
**Background:** PR-PER-TASK 上線後把積存合併單轉成 task PR；下列合併單沒有轉換，需要 lead 裁決。
**Steps:**
1. 不存在／已合入：確認任務狀態（backlog、main 上的 commit），作廢或結案就把合併單移到 handoff/archive/。
2. 無法轉換：分支名不是 <ID>／<ID>-… 的 task／fix 分支 → 派 swe 改用合規分支，或作廢。
3. 待裁決（過時）：分支淨只有刪除或 task_guard FAIL（舊單豁免不沿用）→ 派 swe 以 `git merge main` 更新後以 task_pr.py 開 PR，確屬本任務的大量刪除就在新 PR 說明寫「**大量刪除：** <理由>」；或作廢。
4. 裁決逐項寫在 Reply，最後一行 `**裁決完成：** <日期時間>`。

## 積存合併單轉換：未轉換項目（2026-12-12 04:08）

| 分類 | ID | 分支 | 說明 |
|---|---|---|---|
| 待裁決 | SA-049 | SA-049-swe-1145 | 1 個 commit；task_guard FAIL（舊單豁免不沿用）：crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」——過時待 lead 裁決 |

## Reply

SA-049（Replay user messages，REQ-049）backlog 狀態為 Redo，驗收 FAIL（條件 #1、#3 不達標，見 docs/acceptance/SA-049.md）。分支 SA-049-swe-1145 相對 main 的 diff 僅含 handoff/SA-049-swe-1145-merge-platform.md（新建）與 oh-my-moda/handoff/SA-203-merge-platform.md（修改），crates/ 無任何程式碼改動，符合「程式碼任務沒有程式碼」的 task_guard FAIL 說明；舊單豁免不沿用，不屬純文件任務（--replay-user-messages 為程式碼旗標），不宜以 task_pr.py 開 PR。

**裁決：** 作廢 SA-049-swe-1145 舊合併單，不派 swe 開 PR。SA-049 保持 Redo，待 lead 有 swe 名額時依 backlog 順序重新派工（或由 PM 排除）。合併單移 handoff/archive/。

**裁決完成：** 2026-12-12
