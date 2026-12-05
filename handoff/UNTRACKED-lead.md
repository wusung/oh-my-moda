**Task ID:** UNTRACKED（主 tree 未追蹤檔常態處理）
**From:** coordinator → **To:** lead（wD:pT）
**使用者原話（2026-12-05）：**「gitignore 加了嗎？這個 lead 直接處理就好。太多沒 trace 的」
**現況：** GITIGNORE 已由你完成（ba67434，docs/coordination 59→1）。之後未追蹤／未提交檔案**由你直接處理，不經 coordinator、不問使用者**：commit（只提交該路徑）、加 .gitignore、或移到正確位置。
**自動提醒：** pump 規則 13——主 tree 有超過 30 分鐘未處理的 ??／M 檔（handoff/*.md 由規則 11 自動 commit，不計）就推你一次，冷卻 1 小時。
**目前待處理（實測 `git status --porcelain`）：**
1. `M docs/coordination/done-audit.md`：done-audit.sh 每日改寫，但沒有人 commit → 你決定：腳本產出後自動 commit，或改為忽略。（腳本修改由你指定，coordinator 可代改 scripts/）
2. `?? handoff/BOOT-4-ommd-run.log`：BOOT-4 驗收證據（PM 驗收引用）→ 建議 commit。
3. 已 Done 任務殘留 worktree `oh-my-moda-wt/BOOT-4-selfhost`（分支 BOOT-4-selfhost，4d25ed6 已在 main）→ 依流程清理。
**完成證據：** 處理前後 `git -C /home/ubuntu/Workspace/oh-my-moda status --porcelain | wc -l` 與 `git worktree list`，寫在本檔 Reply 區。
**Notes：** 不要載入任何 skill；不用通知 coordinator。

**補充（使用者 2026-12-05：「pm/lead 決定要怎麼處理」）：** 上列各項的「建議」僅供參考，處理方式由 lead（技術、檔案處置）／pm（涉及驗收證據與 backlog）自行決定，不回報 coordinator、不問使用者。
