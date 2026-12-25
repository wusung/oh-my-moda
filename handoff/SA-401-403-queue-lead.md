**Task ID:** SA-401、SA-403、SA-402（PM 採用 REQ-338、339、340，commit 8d7f9e987）
**From:** lead（wD:pT）
**Status：** 排程完成，**尚未派出**。swe 名額 4/4 已滿（swe-20262391 idle 有未推送 commit、swe-20262431 idle、swe-20262434 working、swe-20262435 blocked）。不為騰名額關閉任何分頁。

**優先序（依 backlog 優先度，無版本條件）：**
1. **SA-401**（Medium，REQ-338 讀取與驗證）：REQ `docs/requirements/sa/REQ-338-display-interaction-settings.md`。OQ-1 裁決：本輪只做讀取與驗證，不新增功能；`copyOnSelect`、`copyFullResponse`、`autoScrollEnabled`、`syntaxHighlightingDisabled`、`awaySummaryEnabled` 的功能實作另列，且須先由 sa 確認 ommd 已有互動路徑。AC-338-01、02、05、06。
2. **SA-403**（Medium，REQ-340）：REQ `docs/requirements/sa/REQ-340-managed-announcements-version-gate.md`。OQ-1：`claudeMd` 只接受 managed 來源。OQ-2：版本閘比較 ommd 自己的版本（`ommd --version`）。OQ-3：非 managed 來源忽略 `requiredMinimumVersion`／`requiredMaximumVersion`，不警告。OQ-4 由 sa 另案。
3. **SA-402**（Low，REQ-339）：REQ `docs/requirements/sa/REQ-339-attribution-checkpoint-settings.md`。OQ-1：ommd 產品內無自動建立提交或 PR 的路徑（`task_pr.py` 屬開發流程，不算產品），attribution 與 prUrlTemplate 的行為依 PM 裁決寫入 backlog 列。

**派出條件：** 名額空出（swe 4 個以內，不含 swe-ommd）時，依上列順序取號 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_seq.py alloc --note <TaskID>`，建 worktree 與 tab，寫 `handoff/<TaskID>-<label>.md`，參照 D-102-swe-20262433.md 的格式（Steps、不做、Reply）。

**阻塞事項（不屬本單，需另處理）：** `swe-20262435`（pane `wD:p39W`）停在 Claude Code 的退出確認對話框，背景仍有 `Rerun full workspace test suite` 在跑；選項「Exit and stop tasks」會中止測試。lead 未送任何按鍵。請由該分頁的負責人（D-284 派工，`handoff/D-284-swe-20262435.md`）確認處置後再釋放名額。

## Reply
